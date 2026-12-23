use crate::decode::{decode, unsupported_name};
use crate::elf;
use crate::machine::*;
use crate::sysnames::SYSCALL_NAMES;
use std::collections::{HashMap, VecDeque};

mod files;

pub trait Host {
    fn write(&mut self, fd: i32, data: &[u8]);
    fn mono_ns(&mut self) -> u64;
    fn wall_ns(&mut self) -> u64;
    fn random(&mut self, buf: &mut [u8]);
    /// Fills `into` from a mounted file. The range is always inside the file.
    fn read_file(&mut self, _id: u32, _offset: u64, _into: &mut [u8]) {}
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Budget,
    Wait { until: Option<u64>, input: bool },
    Exit(i32),
    Error(String),
}

#[derive(Clone, Copy, PartialEq)]
enum Wait {
    None,
    Sleep { until: u64 },
    Read,
    Poll { until: Option<u64> },
    Futex { addr: u64, until: Option<u64>, woken: bool },
}

struct Thread {
    tid: i32,
    cpu: Cpu,
    wait: Wait,
    dead: bool,
    clear_tid: u64,
}

#[derive(Clone, Copy)]
struct Slot {
    rip: u64,
    start: u32,
    n: u32,
    hot: u32,
    jit: u32,
}

pub type JitHook = fn(&[u8]) -> u32;


const TAB_BITS: usize = 16;
const TAB_MASK: usize = (1 << TAB_BITS) - 1;
const MAX_BLOCK: usize = 48;
const PAGE: u64 = 4096;

pub struct Code {
    insts: Vec<Inst>,
    tab: Vec<Slot>,
    map: HashMap<u64, (u32, u32)>,
    jitted: HashMap<u64, u32>,
    pub exec: Vec<(u64, u64)>,
    pub jit: Option<crate::jit::Jit>,
    pub hook: Option<JitHook>,
    pub wasm_bytes: u64,
    pub hist: Option<HashMap<u32, u64>>,
    pub entries: u64,
}

impl Code {
    fn new() -> Code {
        Code {
            insts: Vec::with_capacity(1 << 16),
            tab: vec![Slot { rip: u64::MAX, start: 0, n: 0, hot: 0, jit: 0 }; 1 << TAB_BITS],
            map: HashMap::new(),
            jitted: HashMap::new(),
            exec: Vec::new(),
            jit: None,
            hook: None,
            wasm_bytes: 0,
            hist: None,
            entries: 0,
        }
    }
    pub fn histogram(&self, m: &mut Machine) -> Vec<(u64, bool, Vec<u8>)> {
        let jit = crate::jit::Jit::new(0, m.lim);
        let mut out: HashMap<(bool, Vec<u8>), u64> = HashMap::new();
        let Some(h) = self.hist.as_ref() else {
            return Vec::new();
        };
        for (&(start, n), _) in self.map.values().map(|v| (v, ())) {
            let c = h.get(&start).copied().unwrap_or(0);
            if c == 0 {
                continue;
            }
            for i in &self.insts[start as usize..(start + n) as usize] {
                let other = jit.kind(i) == crate::jit::K::Other;
                let at = i.pc - i.len as u64;
                let bytes = m.bytes(at, i.len as u64).map(|b| b.to_vec()).unwrap_or_default();
                *out.entry((other, bytes)).or_insert(0) += c;
            }
        }
        let mut terms: HashMap<String, u64> = HashMap::new();
        let mut blocks = 0u64;
        for &(start, n) in self.map.values() {
            let c = h.get(&start).copied().unwrap_or(0);
            blocks += c;
            let last = &self.insts[(start + n - 1) as usize];
            let name = match jit.kind(last) {
                crate::jit::K::Jcc(_) => "jcc".to_string(),
                crate::jit::K::Other => "other".to_string(),
                k => format!("{:?}", k).split('(').next().unwrap().to_string(),
            };
            *terms.entry(name).or_insert(0) += c;
        }
        let mut t: Vec<(u64, String)> = terms.into_iter().map(|(k, c)| (c, k)).collect();
        t.sort_by(|a, b| b.0.cmp(&a.0));
        eprintln!("TERM blocks {} {:?}", blocks, t);
        let mut v: Vec<(u64, bool, Vec<u8>)> = out.into_iter().map(|((o, b), c)| (c, o, b)).collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        v
    }
    #[cold]
    #[inline(never)]
    fn compile(&mut self, m: &mut Machine, rip: u64) -> u32 {
        let (Some(_), Some(hook)) = (self.jit.as_ref(), self.hook) else {
            return 0;
        };
        let max_region = self.jit.as_ref().unwrap().max_region;
        let mut pcs = vec![rip];
        let mut k = 0;
        while k < pcs.len() {
            let pc = pcs[k];
            k += 1;
            let Some((start, n)) = self.lookup(m, pc) else {
                m.stop = 0;
                return 0;
            };
            let last = self.insts[(start + n - 1) as usize];
            let (a, b) = self.jit.as_ref().unwrap().successors(&last);
            for t in [a, b].into_iter().flatten() {
                if pcs.len() < max_region && !pcs.contains(&t) && self.map.contains_key(&t) {
                    pcs.push(t);
                }
            }
        }
        let mut succ: Vec<[Option<usize>; 2]> = Vec::with_capacity(pcs.len());
        for &pc in &pcs {
            let (start, n) = self.map[&pc];
            let last = self.insts[(start + n - 1) as usize];
            let (a, b) = self.jit.as_ref().unwrap().successors(&last);
            succ.push([a.and_then(|t| pcs.iter().position(|&x| x == t)), b.and_then(|t| pcs.iter().position(|&x| x == t))]);
        }
        let mut seen = vec![false; pcs.len()];
        let mut post: Vec<usize> = Vec::with_capacity(pcs.len());
        let mut stack: Vec<(usize, usize)> = vec![(0, 0)];
        seen[0] = true;
        while let Some(&(node, edge)) = stack.last() {
            if edge < 2 {
                stack.last_mut().unwrap().1 += 1;
                if let Some(t) = succ[node][edge] {
                    if !seen[t] {
                        seen[t] = true;
                        stack.push((t, 0));
                    }
                }
            } else {
                post.push(node);
                stack.pop();
            }
        }
        let pcs: Vec<u64> = post.iter().rev().map(|&k| pcs[k]).collect();
        let mut blocks = Vec::with_capacity(pcs.len());
        for &pc in &pcs {
            let (start, n) = self.map[&pc];
            let copy: &'static [Inst] = Box::leak(self.insts[start as usize..(start + n) as usize].to_vec().into_boxed_slice());
            blocks.push(crate::jit::RB { pc, insts: copy.as_ptr(), n: n as usize });
        }
        let bytes = self.jit.as_ref().unwrap().compile(&blocks);
        self.wasm_bytes += bytes.len() as u64;
        let idx = hook(&bytes);
        let j = self.jit.as_mut().unwrap();
        if idx == 0 {
            j.failed += 1;
        } else {
            j.regions += 1;
            self.jitted.insert(rip, idx);
        }
        idx
    }
    #[cold]
    #[inline(never)]
    fn lookup(&mut self, m: &mut Machine, rip: u64) -> Option<(u32, u32)> {
        let found = match self.map.get(&rip) {
            Some(&x) => x,
            None => {
                if !self.exec.iter().any(|&(lo, hi)| rip >= lo && rip < hi) {
                    m.stop = STOP_SEGV;
                    m.stop_addr = rip;
                    return None;
                }
                let start = self.insts.len() as u32;
                let mut pc = rip;
                let mut n = 0;
                loop {
                    let avail = (m.size.saturating_sub(pc)).min(15);
                    let bytes: &[u8] = if avail == 0 { &[] } else { m.bytes(pc, avail).map(|b| &*b).unwrap_or(&[]) };
                    let (inst, term) = decode(bytes, pc);
                    pc = inst.pc;
                    self.insts.push(inst);
                    n += 1;
                    if term || n >= MAX_BLOCK {
                        break;
                    }
                }
                self.map.insert(rip, (start, n as u32));
                (start, n as u32)
            }
        };
        let jit = self.jitted.get(&rip).copied().unwrap_or(0);
        self.tab[(rip as usize) & TAB_MASK] = Slot { rip, start: found.0, n: found.1, hot: 0, jit };
        Some(found)
    }
}

#[cfg(target_arch = "wasm32")]
#[inline(always)]
fn enter(m: &mut Machine, idx: u32, left: &mut i64) {
    let f: extern "C" fn(*mut Machine, i32) -> i32 = unsafe { core::mem::transmute(idx as usize) };
    let fuel = (*left).min(1 << 30) as i32;
    let rest = f(m, fuel);
    *left -= (fuel - rest) as i64;
}
#[cfg(not(target_arch = "wasm32"))]
fn enter(_m: &mut Machine, _idx: u32, left: &mut i64) {
    *left = 0;
}

fn exec(m: &mut Machine, code: &mut Code, left: &mut i64) {
    let threshold = code.jit.as_ref().map(|j| j.threshold).unwrap_or(u32::MAX);
    while *left > 0 {
        let rip = m.cpu.rip;
        let at = (rip as usize) & TAB_MASK;
        let slot = unsafe { code.tab.get_unchecked_mut(at) };
        let (start, n) = if slot.rip == rip {
            if slot.jit != 0 {
                let idx = slot.jit;
                code.entries += 1;
                enter(m, idx, left);
                if m.stop != 0 {
                    return;
                }
                continue;
            }
            slot.hot += 1;
            if slot.hot == threshold {
                let idx = code.compile(m, rip);
                if let Some(s) = code.tab.get_mut(at) {
                    if s.rip == rip {
                        s.jit = idx;
                        s.hot = threshold + 1;
                    } else if idx != 0 {
                        continue;
                    }
                }
                continue;
            }
            (slot.start, slot.n)
        } else {
            match code.lookup(m, rip) {
                Some(x) => x,
                None => return,
            }
        };
        *left -= n as i64;
        if let Some(h) = code.hist.as_mut() {
            *h.entry(start).or_insert(0) += 1;
        }
        unsafe {
            let mut p = code.insts.as_ptr().add(start as usize);
            let end = p.add(n as usize);
            m.cpu.rip = (*end.sub(1)).pc;
            loop {
                let i = &*p;
                (i.f)(m, i);
                p = p.add(1);
                if m.stop != 0 {
                    if m.stop != STOP_SYSCALL {
                        m.cpu.rip = i.pc.wrapping_sub(i.len as u64);
                    }
                    return;
                }
                if p == end {
                    break;
                }
            }
        }
    }
}

pub struct Config {
    pub mem_mb: u64,
    pub cols: u16,
    pub rows: u16,
    pub args: Vec<Vec<u8>>,
    pub env: Vec<Vec<u8>>,
    pub lenient: bool,
    pub tty: u8,
}

pub struct Emu<H: Host> {
    pub m: Machine,
    pub host: H,
    pub code: Code,
    layout: std::alloc::Layout,
    threads: Vec<Thread>,
    cur: usize,
    next_tid: i32,
    brk_start: u64,
    brk: u64,
    brk_max: u64,
    mmap_lo: u64,
    mmap_hi: u64,
    pages: Vec<u8>,
    hint: usize,
    pub input: VecDeque<u8>,
    pub eof: bool,
    termios: [u8; 36],
    cols: u16,
    rows: u16,
    fds: Vec<u8>,
    pub files: files::Files,
    pub icount: u64,
    done: Option<Status>,
    lenient: bool,
    pub ignored: Vec<u64>,
    pub echo: Vec<u8>,
}

const EPERM: i64 = -1;
const ENOENT: i64 = -2;
const EBADF: i64 = -9;
const ECHILD: i64 = -10;
const EAGAIN: i64 = -11;
const ENOMEM: i64 = -12;
const EFAULT: i64 = -14;
const ENODEV: i64 = -19;
const EINVAL: i64 = -22;
const ENOTTY: i64 = -25;
const ESPIPE: i64 = -29;
const ENOSYS: i64 = -38;
const ETIMEDOUT: i64 = -110;

enum Sys {
    Ret(i64),
    Block,
    Gone,
}

impl<H: Host> Emu<H> {
    pub fn boot(elf_bytes: &[u8], cfg: Config, mut host: H) -> Result<Emu<H>, String> {
        let size = cfg.mem_mb.max(16) << 20;
        if size > 0xf000_0000 {
            return Err("guest memory above 3840 MiB is not supported".into());
        }
        let layout = std::alloc::Layout::from_size_align(size as usize, 4096).map_err(|e| e.to_string())?;
        let mem = unsafe { std::alloc::alloc_zeroed(layout) };
        if mem.is_null() {
            return Err(format!("could not allocate {} MiB of guest memory", cfg.mem_mb));
        }
        let mut m = Machine {
            cpu: Cpu::new(),
            mem,
            size,
            lim: size - GUARD,
            stop: 0,
            stop_addr: 0,
            tsc: 0,
            scratch: [0; 8],
        };
        let loaded = match elf::load(&mut m, elf_bytes, 0x400000) {
            Ok(l) => l,
            Err(e) => {
                unsafe { std::alloc::dealloc(mem, layout) };
                return Err(e);
            }
        };
        let page_up = |v: u64| (v + PAGE - 1) & !(PAGE - 1);
        let stack_size = (8u64 << 20).min(size / 8);
        let brk_start = page_up(loaded.end);
        let brk_max = brk_start + size / 8;
        let mmap_lo = brk_max;
        let mmap_hi = size - stack_size - 16 * PAGE;
        if mmap_hi <= mmap_lo + (1 << 20) {
            unsafe { std::alloc::dealloc(mem, layout) };
            return Err(format!("{} MiB of guest memory is too small for this executable", cfg.mem_mb));
        }
        let mut code = Code::new();
        code.exec = loaded.exec.clone();

        let mut sp = size - PAGE;
        let mut push_bytes = |m: &mut Machine, b: &[u8]| -> u64 {
            sp -= b.len() as u64 + 1;
            let d = m.bytes(sp, b.len() as u64 + 1).unwrap();
            d[..b.len()].copy_from_slice(b);
            d[b.len()] = 0;
            sp
        };
        let mut rnd = [0u8; 16];
        host.random(&mut rnd);
        let execfn = push_bytes(&mut m, cfg.args.first().map(|a| a.as_slice()).unwrap_or(b"program"));
        let mut envs: Vec<u64> = cfg.env.iter().rev().map(|a| push_bytes(&mut m, a)).collect();
        envs.reverse();
        let mut args: Vec<u64> = cfg.args.iter().rev().map(|a| push_bytes(&mut m, a)).collect();
        args.reverse();
        let plat = push_bytes(&mut m, b"x86_64");
        let rnd_addr = push_bytes(&mut m, &rnd);
        let aux: [(u64, u64); 17] = [
            (3, loaded.phdr),
            (4, loaded.phent),
            (5, loaded.phnum),
            (6, PAGE),
            (7, 0),
            (8, 0),
            (9, loaded.entry),
            (11, 1000),
            (12, 1000),
            (13, 1000),
            (14, 1000),
            (15, plat),
            (16, 0x078b_f9ff),
            (17, 100),
            (23, 0),
            (25, rnd_addr),
            (31, execfn),
        ];
        let words = 1 + args.len() + 1 + envs.len() + 1 + aux.len() * 2 + 2;
        sp = (sp - words as u64 * 8) & !15;
        let mut w = sp;
        let mut put = |m: &mut Machine, v: u64| {
            m.st64(w, v);
            w += 8;
        };
        put(&mut m, args.len() as u64);
        for a in &args {
            put(&mut m, *a);
        }
        put(&mut m, 0);
        for e in &envs {
            put(&mut m, *e);
        }
        put(&mut m, 0);
        for (k, v) in aux.iter() {
            put(&mut m, *k);
            put(&mut m, *v);
        }
        put(&mut m, 0);
        put(&mut m, 0);
        m.cpu.regs[RSP as usize] = sp;
        m.cpu.rip = loaded.entry;

        let mut termios = [0u8; 36];
        termios[0..4].copy_from_slice(&0x0500u32.to_le_bytes());
        termios[4..8].copy_from_slice(&0x0005u32.to_le_bytes());
        termios[8..12].copy_from_slice(&0x00bfu32.to_le_bytes());
        termios[12..16].copy_from_slice(&0x8a3bu32.to_le_bytes());
        let cc: [u8; 19] = [3, 28, 127, 21, 4, 0, 1, 0, 17, 19, 26, 0, 18, 15, 23, 22, 0, 0, 0];
        termios[17..36].copy_from_slice(&cc);
        if cfg.tty != 0 {
            termios[0..4].copy_from_slice(&0u32.to_le_bytes());
            termios[12..16].copy_from_slice(&0x0a30u32.to_le_bytes());
            termios[17 + 6] = if cfg.tty == 2 { 0 } else { 1 };
            termios[17 + 5] = 0;
        }

        Ok(Emu {
            m,
            host,
            code,
            layout,
            threads: vec![Thread { tid: 1000, cpu: Cpu::new(), wait: Wait::None, dead: false, clear_tid: 0 }],
            cur: 0,
            next_tid: 1001,
            brk_start,
            brk: brk_start,
            brk_max,
            mmap_lo,
            mmap_hi,
            pages: vec![0; ((mmap_hi - mmap_lo) / PAGE) as usize],
            hint: 0,
            input: VecDeque::new(),
            eof: false,
            termios,
            cols: cfg.cols,
            rows: cfg.rows,
            fds: vec![0, 1, 2],
            files: files::Files::default(),
            icount: 0,
            done: None,
            lenient: cfg.lenient,
            ignored: Vec::new(),
            echo: Vec::new(),
        })
    }

    fn lflag(&self) -> u32 {
        u32::from_le_bytes(self.termios[12..16].try_into().unwrap())
    }
    fn iflag(&self) -> u32 {
        u32::from_le_bytes(self.termios[0..4].try_into().unwrap())
    }

    pub fn push_input(&mut self, data: &[u8]) {
        let lflag = self.lflag();
        let icrnl = self.iflag() & 0x100 != 0;
        for &b in data {
            let b = if icrnl && b == b'\r' { b'\n' } else { b };
            if lflag & 1 != 0 && b == 3 {
                self.done = Some(Status::Error("terminated by SIGINT (Ctrl-C while the terminal was in cooked mode)".into()));
                return;
            }
            if lflag & 2 != 0 && (b == 127 || b == 8) {
                if let Some(&last) = self.input.back() {
                    if last != b'\n' {
                        self.input.pop_back();
                        if lflag & 8 != 0 {
                            self.echo.extend_from_slice(b"\x08 \x08");
                        }
                    }
                }
                continue;
            }
            self.input.push_back(b);
            if lflag & 8 != 0 {
                if b == b'\n' {
                    self.echo.extend_from_slice(b"\r\n");
                } else if b >= 32 {
                    self.echo.push(b);
                }
            }
        }
        if !self.echo.is_empty() {
            let e = std::mem::take(&mut self.echo);
            self.host.write(1, &e);
        }
    }

    fn input_ready(&self) -> bool {
        if self.eof {
            return true;
        }
        if self.lflag() & 2 != 0 {
            self.input.iter().any(|&b| b == b'\n' || b == 4)
        } else {
            !self.input.is_empty()
        }
    }

    fn runnable(&self, k: usize, now: u64) -> bool {
        let t = &self.threads[k];
        if t.dead {
            return false;
        }
        match t.wait {
            Wait::None => true,
            Wait::Sleep { until } => now >= until,
            Wait::Read => self.input_ready(),
            Wait::Poll { until } => self.input_ready() || until.map_or(false, |u| now >= u),
            Wait::Futex { until, woken, .. } => woken || until.map_or(false, |u| now >= u),
        }
    }

    fn switch_to(&mut self, k: usize) {
        if k == self.cur {
            return;
        }
        let old = std::mem::replace(&mut self.m.cpu, self.threads[k].cpu.clone());
        self.threads[self.cur].cpu = old;
        self.cur = k;
    }

    fn schedule(&mut self, rotate: bool) -> Option<Status> {
        let n = self.threads.len();
        let any_wait = self.threads.iter().any(|t| !t.dead && t.wait != Wait::None);
        let now = if any_wait { self.host.mono_ns() } else { 0 };
        let first = if rotate { 1 } else { 0 };
        for d in first..n + first {
            let k = (self.cur + d) % n;
            if self.runnable(k, now) {
                self.switch_to(k);
                return None;
            }
        }
        let mut until: Option<u64> = None;
        let mut input = false;
        let mut alive = false;
        for t in &self.threads {
            if t.dead {
                continue;
            }
            alive = true;
            let u = match t.wait {
                Wait::Sleep { until } => Some(until),
                Wait::Read => {
                    input = true;
                    None
                }
                Wait::Poll { until } => {
                    input = true;
                    until
                }
                Wait::Futex { until, .. } => until,
                Wait::None => None,
            };
            if let Some(u) = u {
                until = Some(until.map_or(u, |x: u64| x.min(u)));
            }
        }
        if !alive {
            return Some(Status::Exit(0));
        }
        if until.is_none() && !input {
            return Some(Status::Error("deadlock: every thread is blocked on a futex with no timeout".into()));
        }
        Some(Status::Wait { until, input })
    }

    pub fn run(&mut self, budget: u64) -> Status {
        if let Some(s) = &self.done {
            return s.clone();
        }
        let mut left = budget as i64;
        let mut rotate = false;
        loop {
            if let Some(s) = self.schedule(rotate) {
                if matches!(s, Status::Exit(_) | Status::Error(_)) {
                    self.done = Some(s.clone());
                }
                return s;
            }
            rotate = false;
            let multi = self.threads.len() > 1;
            let before = left;
            let mut slice = if multi { left.min(200_000) } else { left };
            let slice0 = slice;
            self.m.stop = 0;
            exec(&mut self.m, &mut self.code, &mut slice);
            left -= slice0 - slice;
            self.icount += (before - left) as u64;
            match self.m.stop {
                0 => {
                    if left <= 0 {
                        return Status::Budget;
                    }
                    rotate = true;
                }
                STOP_SYSCALL => {
                    self.m.stop = 0;
                    self.syscall();
                    if let Some(d) = &self.done {
                        return d.clone();
                    }
                    if left <= 0 {
                        return Status::Budget;
                    }
                }
                _ => {
                    let e = Status::Error(self.describe_stop());
                    self.done = Some(e.clone());
                    return e;
                }
            }
        }
    }

    fn describe_stop(&mut self) -> String {
        let rip = self.m.cpu.rip;
        match self.m.stop {
            STOP_SEGV => {
                if self.m.stop_addr == rip {
                    format!("jump to non-executable or unmapped address {:#x}", rip)
                } else {
                    format!(
                        "segmentation fault: access to address {:#x} by the instruction at {:#x} (guest memory spans {:#x}..{:#x})",
                        self.m.stop_addr, rip, GUARD, self.m.size
                    )
                }
            }
            STOP_UNSUPPORTED => {
                let avail = self.m.size.saturating_sub(rip).min(15);
                let bytes: Vec<u8> = self.m.bytes(rip, avail).map(|b| b.to_vec()).unwrap_or_default();
                let (inst, _) = decode(&bytes, rip);
                let n = (inst.len as usize).max(1).min(bytes.len());
                let hex: Vec<String> = bytes[..n.max(bytes.len().min(8))].iter().map(|b| format!("{:02x}", b)).collect();
                format!("unsupported instruction at {:#x}: {} (bytes {})", rip, unsupported_name(inst.op), hex.join(" "))
            }
            STOP_DIVIDE => format!("divide error (SIGFPE) at {:#x}", rip),
            STOP_TRAP => {
                let avail = self.m.size.saturating_sub(rip).min(2);
                let b = self.m.bytes(rip, avail).map(|b| b.to_vec()).unwrap_or_default();
                let what = match b.first() {
                    Some(0xf4) => "hlt",
                    Some(0xcc) => "int3 (breakpoint trap)",
                    _ => "ud2 (the program aborted itself with an illegal instruction)",
                };
                format!("{} at {:#x}", what, rip)
            }
            STOP_MXCSR => format!(
                "unsupported MXCSR value {:#x} at {:#x}: only round-to-nearest without FTZ/DAZ is emulated",
                self.m.stop_addr, rip
            ),
            other => format!("stopped with code {} at {:#x}", other, rip),
        }
    }

    fn syscall(&mut self) {
        let nr = self.m.r(RAX);
        let a = [self.m.r(RDI), self.m.r(RSI), self.m.r(RDX), self.m.r(10), self.m.r(8), self.m.r(9)];
        match self.sys(nr, a) {
            Sys::Ret(v) => {
                self.threads[self.cur].wait = Wait::None;
                self.m.set(RAX, v as u64)
            }
            Sys::Block => {
                self.m.cpu.rip = self.m.cpu.rip.wrapping_sub(2);
            }
            Sys::Gone => {}
        }
    }

    fn fd_kind(&self, fd: u64) -> Option<u8> {
        self.fds.get(fd as usize).copied().filter(|&k| k != 255)
    }

    fn timespec(&mut self, addr: u64) -> Option<u64> {
        if !self.m.ok(addr, 16) {
            return None;
        }
        let s = self.m.ld64(addr);
        let n = self.m.ld64(addr + 8);
        Some(s.saturating_mul(1_000_000_000).saturating_add(n))
    }

    fn do_read(&mut self, buf: u64, n: u64) -> Sys {
        if !self.m.ok(buf, n.max(1)) {
            return Sys::Ret(EFAULT);
        }
        if n == 0 {
            return Sys::Ret(0);
        }
        let canon = self.lflag() & 2 != 0;
        if !self.input_ready() {
            if !canon && self.termios[17 + 6] == 0 {
                return Sys::Ret(0);
            }
            self.threads[self.cur].wait = Wait::Read;
            return Sys::Block;
        }
        let mut k = 0u64;
        while k < n {
            match self.input.pop_front() {
                Some(b) => {
                    if canon && b == 4 {
                        break;
                    }
                    self.m.st8(buf + k, b as u64);
                    k += 1;
                    if canon && b == b'\n' {
                        break;
                    }
                }
                None => break,
            }
        }
        Sys::Ret(k as i64)
    }

    fn do_write(&mut self, fd: i32, buf: u64, n: u64) -> i64 {
        if n == 0 {
            return 0;
        }
        let p = match self.m.bytes(buf, n) {
            Some(b) => b as *mut [u8],
            None => return EFAULT,
        };
        self.host.write(fd, unsafe { &*p });
        n as i64
    }

    fn alloc_pages(&mut self, n: usize) -> Option<usize> {
        let total = self.pages.len();
        if n == 0 || n > total {
            return None;
        }
        for pass in 0..2 {
            let (mut k, end) = if pass == 0 { (self.hint, total) } else { (0, self.hint.min(total)) };
            let mut run = 0;
            while k < end {
                if self.pages[k] == 1 {
                    run = 0;
                } else {
                    run += 1;
                    if run == n {
                        let start = k + 1 - n;
                        self.hint = k + 1;
                        return Some(start);
                    }
                }
                k += 1;
            }
        }
        None
    }

    fn claim(&mut self, start: usize, n: usize) {
        for k in start..start + n {
            if self.pages[k] != 0 {
                let a = self.mmap_lo + k as u64 * PAGE;
                unsafe { core::ptr::write_bytes(self.m.mem.add(a as usize), 0, PAGE as usize) };
            }
            self.pages[k] = 1;
        }
    }

    fn release(&mut self, addr: u64, len: u64) {
        let lo = addr.max(self.mmap_lo);
        let hi = addr.saturating_add(len).min(self.mmap_hi);
        if lo >= hi {
            return;
        }
        let s = ((lo - self.mmap_lo) / PAGE) as usize;
        let e = ((hi - self.mmap_lo + PAGE - 1) / PAGE) as usize;
        for k in s..e.min(self.pages.len()) {
            if self.pages[k] == 1 {
                self.pages[k] = 2;
            }
        }
        if s < self.hint {
            self.hint = s;
        }
    }

    fn mmap(&mut self, addr: u64, len: u64, prot: u64, flags: u64) -> i64 {
        if len == 0 {
            return EINVAL;
        }
        if flags & 0x20 == 0 {
            return ENODEV;
        }
        let n = ((len + PAGE - 1) / PAGE) as usize;
        let bytes = n as u64 * PAGE;
        let at = if flags & 0x10_0010 != 0 {
            if addr & (PAGE - 1) != 0 {
                return EINVAL;
            }
            if addr >= self.mmap_lo && addr + bytes <= self.mmap_hi {
                let s = ((addr - self.mmap_lo) / PAGE) as usize;
                if flags & 0x10_0000 != 0 && self.pages[s..s + n].iter().any(|&p| p == 1) {
                    return -17;
                }
                for k in s..s + n {
                    if self.pages[k] == 1 {
                        self.pages[k] = 2;
                    }
                }
                self.claim(s, n);
                addr
            } else if addr >= GUARD && addr + bytes <= self.mmap_lo {
                unsafe { core::ptr::write_bytes(self.m.mem.add(addr as usize), 0, bytes as usize) };
                addr
            } else {
                return ENOMEM;
            }
        } else {
            match self.alloc_pages(n) {
                Some(s) => {
                    self.claim(s, n);
                    self.mmap_lo + s as u64 * PAGE
                }
                None => return ENOMEM,
            }
        };
        if prot & 4 != 0 {
            self.code.exec.push((at, at + bytes));
        }
        at as i64
    }

    fn futex_wake(&mut self, addr: u64, max: u64) -> i64 {
        let mut n = 0;
        for t in self.threads.iter_mut() {
            if n >= max {
                break;
            }
            if let Wait::Futex { addr: a, until, woken: false } = t.wait {
                if a == addr && !t.dead {
                    t.wait = Wait::Futex { addr: a, until, woken: true };
                    n += 1;
                }
            }
        }
        n as i64
    }

    fn thread_exit(&mut self) {
        let ct = self.threads[self.cur].clear_tid;
        self.threads[self.cur].dead = true;
        self.threads[self.cur].wait = Wait::None;
        if ct != 0 && self.m.ok(ct, 4) {
            self.m.st32(ct, 0);
            self.futex_wake(ct, 1);
        }
    }

    fn sys(&mut self, nr: u64, a: [u64; 6]) -> Sys {
        if let Some(r) = self.file_call(nr, a) {
            return Sys::Ret(r);
        }
        let cur = self.cur;
        let r: i64 = match nr {
            0 => match self.fd_kind(a[0]) {
                Some(0) => return self.do_read(a[1], a[2]),
                Some(_) => EBADF,
                None => EBADF,
            },
            1 => match self.fd_kind(a[0]) {
                Some(k @ 1) | Some(k @ 2) => self.do_write(k as i32, a[1], a[2]),
                _ => EBADF,
            },
            19 | 20 => {
                let kind = self.fd_kind(a[0]);
                if !self.m.ok(a[1], (a[2] * 16).max(1)) || a[2] > 1024 {
                    EINVAL
                } else if nr == 20 {
                    match kind {
                        Some(k @ 1) | Some(k @ 2) => {
                            let mut total = 0i64;
                            let mut err = 0;
                            for v in 0..a[2] {
                                let base = self.m.ld64(a[1] + v * 16);
                                let len = self.m.ld64(a[1] + v * 16 + 8);
                                let w = self.do_write(k as i32, base, len);
                                if w < 0 {
                                    err = w;
                                    break;
                                }
                                total += w;
                            }
                            if total == 0 && err != 0 {
                                err
                            } else {
                                total
                            }
                        }
                        _ => EBADF,
                    }
                } else {
                    match kind {
                        Some(0) => {
                            let mut first = None;
                            for v in 0..a[2] {
                                let base = self.m.ld64(a[1] + v * 16);
                                let len = self.m.ld64(a[1] + v * 16 + 8);
                                if len != 0 {
                                    first = Some((base, len));
                                    break;
                                }
                            }
                            match first {
                                Some((b, l)) => return self.do_read(b, l),
                                None => 0,
                            }
                        }
                        _ => EBADF,
                    }
                }
            }
            2 | 257 | 437 | 4 | 6 | 21 | 269 | 439 | 332 | 89 | 267 | 87 | 263 | 83 | 258 | 84 | 82 | 264 | 316 | 137 | 80 | 161 => ENOENT,
            262 => {
                if a[3] & 0x1000 != 0 && self.m.ok(a[1], 1) && self.m.ld8(a[1]) == 0 {
                    return self.sys(5, [a[0], a[2], 0, 0, 0, 0]);
                }
                ENOENT
            }
            3 => {
                if (a[0] as usize) < self.fds.len() && self.fds[a[0] as usize] != 255 {
                    if a[0] > 2 {
                        self.fds[a[0] as usize] = 255;
                    }
                    0
                } else {
                    EBADF
                }
            }
            5 => match self.fd_kind(a[0]) {
                Some(k) => match self.m.bytes(a[1], 144) {
                    Some(st) => {
                        st.fill(0);
                        st[0..8].copy_from_slice(&24u64.to_le_bytes());
                        st[8..16].copy_from_slice(&(3 + k as u64).to_le_bytes());
                        st[16..24].copy_from_slice(&1u64.to_le_bytes());
                        st[24..28].copy_from_slice(&0o020620u32.to_le_bytes());
                        st[28..32].copy_from_slice(&1000u32.to_le_bytes());
                        st[32..36].copy_from_slice(&5u32.to_le_bytes());
                        st[40..48].copy_from_slice(&0x8800u64.to_le_bytes());
                        st[56..64].copy_from_slice(&1024u64.to_le_bytes());
                        0
                    }
                    None => EFAULT,
                },
                None => EBADF,
            },
            7 | 271 => {
                let n = a[1];
                if n > 256 || !self.m.ok(a[0], (n * 8).max(1)) {
                    EINVAL
                } else {
                    let ready_in = self.input_ready();
                    let mut count = 0;
                    for k in 0..n {
                        let p = a[0] + k * 8;
                        let fd = self.m.ld32(p) as i32;
                        let ev = self.m.ld16(p + 4);
                        let mut rev = 0u64;
                        if fd >= 0 {
                            match self.fd_kind(fd as u64) {
                                Some(0) => {
                                    if ev & 1 != 0 && ready_in {
                                        rev |= 1;
                                    }
                                    if self.eof && self.input.is_empty() {
                                        rev |= 0x10;
                                    }
                                }
                                Some(_) => rev |= ev & 4,
                                None => rev |= 0x20,
                            }
                        }
                        self.m.st16(p + 6, rev);
                        if rev != 0 {
                            count += 1;
                        }
                    }
                    if count > 0 {
                        count
                    } else {
                        let now = self.host.mono_ns();
                        let until = match self.threads[cur].wait {
                            Wait::Poll { until } => until,
                            _ => {
                                if nr == 7 {
                                    let t = a[2] as i32;
                                    if t < 0 {
                                        None
                                    } else {
                                        Some(now + t as u64 * 1_000_000)
                                    }
                                } else if a[2] == 0 {
                                    None
                                } else {
                                    match self.timespec(a[2]) {
                                        Some(d) => Some(now.saturating_add(d)),
                                        None => return Sys::Ret(EFAULT),
                                    }
                                }
                            }
                        };
                        if until.map_or(false, |u| now >= u) {
                            0
                        } else {
                            self.threads[cur].wait = Wait::Poll { until };
                            return Sys::Block;
                        }
                    }
                }
            }
            8 | 17 | 18 => ESPIPE,
            9 => self.mmap(a[0], a[1], a[2], a[3]),
            10 => {
                if a[2] & 4 != 0 {
                    self.code.exec.push((a[0], a[0].saturating_add(a[1])));
                }
                0
            }
            11 => {
                self.release(a[0], a[1]);
                0
            }
            12 => {
                if a[0] >= self.brk_start && a[0] <= self.brk_max {
                    if a[0] > self.brk {
                        unsafe { core::ptr::write_bytes(self.m.mem.add(self.brk as usize), 0, (a[0] - self.brk) as usize) };
                    }
                    self.brk = a[0];
                }
                self.brk as i64
            }
            25 => {
                let (old, old_len, new_len, flags) = (a[0], a[1], a[2], a[3]);
                let on = (old_len + PAGE - 1) / PAGE;
                let nn = (new_len + PAGE - 1) / PAGE;
                if old < self.mmap_lo || old + on * PAGE > self.mmap_hi || nn == 0 || old & (PAGE - 1) != 0 {
                    EINVAL
                } else if nn <= on {
                    self.release(old + nn * PAGE, (on - nn) * PAGE);
                    old as i64
                } else {
                    let s = ((old - self.mmap_lo) / PAGE) as usize;
                    let (on, nn) = (on as usize, nn as usize);
                    if s + nn <= self.pages.len() && self.pages[s + on..s + nn].iter().all(|&p| p != 1) {
                        self.claim(s + on, nn - on);
                        old as i64
                    } else if flags & 1 == 0 {
                        ENOMEM
                    } else {
                        match self.alloc_pages(nn) {
                            Some(ns) => {
                                self.claim(ns, nn);
                                let dst = self.mmap_lo + ns as u64 * PAGE;
                                unsafe { core::ptr::copy(self.m.mem.add(old as usize), self.m.mem.add(dst as usize), on * PAGE as usize) };
                                self.release(old, on as u64 * PAGE);
                                dst as i64
                            }
                            None => ENOMEM,
                        }
                    }
                }
            }
            28 | 26 | 27 | 149 | 150 | 151 | 152 | 325 => 0,
            13 => {
                if a[2] != 0 && self.m.ok(a[2], 32) {
                    self.m.bytes(a[2], 32).unwrap().fill(0);
                }
                0
            }
            14 => {
                if a[1] != 0 && !self.m.ok(a[1], 8) {
                    return Sys::Ret(EFAULT);
                }
                if a[2] != 0 && !self.m.ok(a[2], 8) {
                    return Sys::Ret(EFAULT);
                }
                if a[2] != 0 {
                    self.m.st64(a[2], 0);
                }
                if a[1] != 0 && a[0] > 2 {
                    EINVAL
                } else {
                    0
                }
            }
            131 => {
                if a[1] != 0 && self.m.ok(a[1], 24) {
                    self.m.st64(a[1], 0);
                    self.m.st64(a[1] + 8, 2);
                    self.m.st64(a[1] + 16, 0);
                }
                0
            }
            16 => match self.fd_kind(a[0]) {
                None => EBADF,
                Some(_) => match a[1] {
                    0x5401 => match self.m.bytes(a[2], 36) {
                        Some(b) => {
                            let t = self.termios;
                            b.copy_from_slice(&t);
                            0
                        }
                        None => EFAULT,
                    },
                    0x5402 | 0x5403 | 0x5404 => match self.m.bytes(a[2], 36) {
                        Some(b) => {
                            let mut t = [0u8; 36];
                            t.copy_from_slice(b);
                            self.termios = t;
                            0
                        }
                        None => EFAULT,
                    },
                    0x5413 => match self.m.bytes(a[2], 8) {
                        Some(b) => {
                            let (r, c) = (self.rows, self.cols);
                            b[0..2].copy_from_slice(&r.to_le_bytes());
                            b[2..4].copy_from_slice(&c.to_le_bytes());
                            b[4..8].fill(0);
                            0
                        }
                        None => EFAULT,
                    },
                    0x5414 => 0,
                    0x541b => {
                        if self.m.ok(a[2], 4) {
                            let n = self.input.len() as u64;
                            self.m.st32(a[2], n);
                            0
                        } else {
                            EFAULT
                        }
                    }
                    0x540f => {
                        if self.m.ok(a[2], 4) {
                            self.m.st32(a[2], 1000);
                            0
                        } else {
                            EFAULT
                        }
                    }
                    _ => ENOTTY,
                },
            },
            24 => {
                self.m.set(RAX, 0);
                if self.threads.len() > 1 {
                    let n = self.threads.len();
                    let now = self.host.mono_ns();
                    for d in 1..n {
                        let k = (cur + d) % n;
                        if self.runnable(k, now) {
                            self.switch_to(k);
                            break;
                        }
                    }
                }
                return Sys::Gone;
            }
            32 | 33 | 292 => match self.fd_kind(a[0]) {
                Some(k) => {
                    if nr == 32 {
                        let slot = self.fds.iter().position(|&f| f == 255).unwrap_or(self.fds.len());
                        if slot == self.fds.len() {
                            self.fds.push(k);
                        } else {
                            self.fds[slot] = k;
                        }
                        slot as i64
                    } else if a[1] < 1024 {
                        while self.fds.len() <= a[1] as usize {
                            self.fds.push(255);
                        }
                        self.fds[a[1] as usize] = k;
                        a[1] as i64
                    } else {
                        EBADF
                    }
                }
                None => EBADF,
            },
            35 | 230 => {
                let now = self.host.mono_ns();
                match self.threads[cur].wait {
                    Wait::Sleep { until } => {
                        if now >= until {
                            0
                        } else {
                            return Sys::Block;
                        }
                    }
                    _ => {
                        let (req, abs) = if nr == 35 { (a[0], false) } else { (a[2], a[1] & 1 != 0) };
                        match self.timespec(req) {
                            None => EFAULT,
                            Some(d) => {
                                let until = if abs {
                                    if nr == 230 && a[0] == 0 {
                                        let wall = self.host.wall_ns();
                                        now.saturating_add(d.saturating_sub(wall))
                                    } else {
                                        d
                                    }
                                } else {
                                    now.saturating_add(d)
                                };
                                if until <= now {
                                    0
                                } else {
                                    self.threads[cur].wait = Wait::Sleep { until };
                                    return Sys::Block;
                                }
                            }
                        }
                    }
                }
            }
            39 => 1000,
            110 => 1,
            186 => self.threads[cur].tid as i64,
            102 | 104 | 107 | 108 => 1000,
            111 | 121 | 124 => 1000,
            56 => {
                let flags = a[0];
                if flags & 0x10100 != 0x10100 {
                    ENOSYS
                } else {
                    let tid = self.next_tid;
                    self.next_tid += 1;
                    let mut cpu = self.m.cpu.clone();
                    cpu.regs[RAX as usize] = 0;
                    cpu.regs[RSP as usize] = a[1];
                    if flags & 0x80000 != 0 {
                        cpu.regs[R_FS as usize] = a[4];
                    }
                    if flags & 0x100000 != 0 && self.m.ok(a[2], 4) {
                        self.m.st32(a[2], tid as u64);
                    }
                    if flags & 0x1000000 != 0 && self.m.ok(a[3], 4) {
                        self.m.st32(a[3], tid as u64);
                    }
                    let clear_tid = if flags & 0x200000 != 0 { a[3] } else { 0 };
                    self.threads.push(Thread { tid, cpu, wait: Wait::None, dead: false, clear_tid });
                    tid as i64
                }
            }
            435 | 334 | 57 | 58 | 59 | 322 | 424 | 425 | 426 | 427 => ENOSYS,
            60 => {
                self.thread_exit();
                if self.threads.iter().all(|t| t.dead) {
                    self.done = Some(Status::Exit(a[0] as i32 & 0xff));
                }
                return Sys::Gone;
            }
            231 => {
                self.done = Some(Status::Exit(a[0] as i32 & 0xff));
                return Sys::Gone;
            }
            61 | 247 => ECHILD,
            62 | 200 | 234 => {
                let sig = if nr == 234 { a[2] } else { a[1] };
                if sig == 0 {
                    0
                } else {
                    let name = match sig {
                        6 => "SIGABRT",
                        11 => "SIGSEGV",
                        4 => "SIGILL",
                        8 => "SIGFPE",
                        9 => "SIGKILL",
                        15 => "SIGTERM",
                        2 => "SIGINT",
                        13 => "SIGPIPE",
                        _ => "signal",
                    };
                    self.done = Some(Status::Error(format!("the program sent itself signal {} ({}); signals are not delivered here, so it is terminated", sig, name)));
                    return Sys::Gone;
                }
            }
            63 => match self.m.bytes(a[0], 390) {
                Some(b) => {
                    b.fill(0);
                    for (k, s) in ["Linux", "elf-in-browser", "6.8.0", "#1 emulated", "x86_64", "(none)"].iter().enumerate() {
                        b[k * 65..k * 65 + s.len()].copy_from_slice(s.as_bytes());
                    }
                    0
                }
                None => EFAULT,
            },
            72 => match self.fd_kind(a[0]) {
                Some(_) => match a[1] {
                    3 => 2,
                    1 | 2 | 4 => 0,
                    _ => EINVAL,
                },
                None => EBADF,
            },
            79 => {
                if a[1] >= 2 && self.m.ok(a[0], 2) {
                    self.m.st8(a[0], b'/' as u64);
                    self.m.st8(a[0] + 1, 0);
                    2
                } else {
                    -34
                }
            }
            96 => {
                if a[0] != 0 {
                    if !self.m.ok(a[0], 16) {
                        return Sys::Ret(EFAULT);
                    }
                    let w = self.host.wall_ns();
                    self.m.st64(a[0], w / 1_000_000_000);
                    self.m.st64(a[0] + 8, (w % 1_000_000_000) / 1000);
                }
                0
            }
            201 => {
                let t = self.host.wall_ns() / 1_000_000_000;
                if a[0] != 0 && self.m.ok(a[0], 8) {
                    self.m.st64(a[0], t);
                }
                t as i64
            }
            228 => {
                if !self.m.ok(a[1], 16) {
                    EFAULT
                } else {
                    let t = match a[0] {
                        0 | 8 | 11 => self.host.wall_ns(),
                        1 | 2 | 3 | 4 | 5 | 6 | 7 | 9 => self.host.mono_ns(),
                        _ => return Sys::Ret(EINVAL),
                    };
                    self.m.st64(a[1], t / 1_000_000_000);
                    self.m.st64(a[1] + 8, t % 1_000_000_000);
                    0
                }
            }
            229 => {
                if a[1] != 0 {
                    if !self.m.ok(a[1], 16) {
                        return Sys::Ret(EFAULT);
                    }
                    self.m.st64(a[1], 0);
                    self.m.st64(a[1] + 8, 1);
                }
                0
            }
            97 | 302 => {
                let (res, new, old) = if nr == 97 { (a[0], 0, a[1]) } else { (a[1], a[2], a[3]) };
                let _ = new;
                if old != 0 {
                    if !self.m.ok(old, 16) {
                        return Sys::Ret(EFAULT);
                    }
                    let v = if res == 3 { (8u64 << 20).min(self.m.size / 8) } else if res == 7 { 1024 } else { u64::MAX };
                    self.m.st64(old, v);
                    self.m.st64(old + 8, v);
                }
                0
            }
            99 => match self.m.bytes(a[0], 112) {
                Some(b) => {
                    b.fill(0);
                    let size = self.m.size;
                    self.m.st64(a[0] + 32, size);
                    self.m.st64(a[0] + 40, size / 2);
                    self.m.st32(a[0] + 104, 1);
                    0
                }
                None => EFAULT,
            },
            158 => match a[0] {
                0x1002 => {
                    self.m.set(R_FS, a[1]);
                    0
                }
                0x1001 => {
                    self.m.set(R_GS, a[1]);
                    0
                }
                0x1003 | 0x1004 => {
                    if self.m.ok(a[1], 8) {
                        let v = self.m.r(if a[0] == 0x1003 { R_FS } else { R_GS });
                        self.m.st64(a[1], v);
                        0
                    } else {
                        EFAULT
                    }
                }
                _ => EINVAL,
            },
            202 => {
                let op = a[1] & 0x7f;
                match op {
                    0 | 9 => {
                        if !self.m.ok(a[0], 4) {
                            return Sys::Ret(EFAULT);
                        }
                        let now = self.host.mono_ns();
                        match self.threads[cur].wait {
                            Wait::Futex { woken, until, .. } => {
                                if woken {
                                    0
                                } else if until.map_or(false, |u| now >= u) {
                                    ETIMEDOUT
                                } else {
                                    return Sys::Block;
                                }
                            }
                            _ => {
                                if self.m.ld32(a[0]) != a[2] & 0xffff_ffff {
                                    EAGAIN
                                } else {
                                    let until = if a[3] == 0 {
                                        None
                                    } else {
                                        match self.timespec(a[3]) {
                                            None => return Sys::Ret(EFAULT),
                                            Some(d) => {
                                                if op == 9 {
                                                    if a[1] & 256 != 0 {
                                                        let wall = self.host.wall_ns();
                                                        Some(now.saturating_add(d.saturating_sub(wall)))
                                                    } else {
                                                        Some(d)
                                                    }
                                                } else {
                                                    Some(now.saturating_add(d))
                                                }
                                            }
                                        }
                                    };
                                    self.threads[cur].wait = Wait::Futex { addr: a[0], until, woken: false };
                                    return Sys::Block;
                                }
                            }
                        }
                    }
                    1 | 10 => self.futex_wake(a[0], a[2] & 0x7fff_ffff),
                    3 | 4 => {
                        if op == 4 && self.m.ok(a[0], 4) && self.m.ld32(a[0]) != a[5] & 0xffff_ffff {
                            EAGAIN
                        } else {
                            let woke = self.futex_wake(a[0], a[2] & 0x7fff_ffff);
                            let mut moved = 0;
                            let max = a[3];
                            for t in self.threads.iter_mut() {
                                if moved >= max {
                                    break;
                                }
                                if let Wait::Futex { addr, until, woken: false } = t.wait {
                                    if addr == a[0] {
                                        t.wait = Wait::Futex { addr: a[4], until, woken: false };
                                        moved += 1;
                                    }
                                }
                            }
                            woke + moved as i64
                        }
                    }
                    _ => ENOSYS,
                }
            }
            203 => 0,
            204 => {
                let n = a[1].min(8);
                if n == 0 || !self.m.ok(a[2], n) {
                    EINVAL
                } else {
                    self.m.bytes(a[2], n).unwrap().fill(0);
                    self.m.st8(a[2], 1);
                    n as i64
                }
            }
            218 => {
                self.threads[cur].clear_tid = a[0];
                self.threads[cur].tid as i64
            }
            273 | 105 | 106 | 109 | 112 | 113 | 114 | 117 | 119 | 157 | 160 | 141 | 144 | 142 | 143 | 145 | 146 | 147 | 148 | 95 | 15 | 127 | 130 | 162 | 74 | 75 | 77 | 285 => {
                if nr == 15 {
                    self.done = Some(Status::Error("rt_sigreturn without a delivered signal".into()));
                    return Sys::Gone;
                }
                if nr == 95 {
                    0o22
                } else {
                    0
                }
            }
            318 => match self.m.bytes(a[0], a[1]) {
                Some(b) => {
                    let p = b as *mut [u8];
                    self.host.random(unsafe { &mut *p });
                    a[1] as i64
                }
                None => EFAULT,
            },
            309 => {
                if a[0] != 0 && self.m.ok(a[0], 4) {
                    self.m.st32(a[0], 0);
                }
                if a[1] != 0 && self.m.ok(a[1], 4) {
                    self.m.st32(a[1], 0);
                }
                0
            }
            _ => {
                if self.lenient {
                    if !self.ignored.contains(&nr) {
                        self.ignored.push(nr);
                    }
                    ENOSYS
                } else {
                    let name = SYSCALL_NAMES.get(nr as usize).copied().filter(|s| !s.is_empty()).unwrap_or("unknown");
                    let rip = self.m.cpu.rip.wrapping_sub(2);
                    self.done = Some(Status::Error(format!(
                        "unsupported syscall {} ({}) at {:#x}, arguments {:#x} {:#x} {:#x}",
                        nr, name, rip, a[0], a[1], a[2]
                    )));
                    return Sys::Gone;
                }
            }
        };
        let _ = EPERM;
        Sys::Ret(r)
    }
}

impl<H: Host> Drop for Emu<H> {
    fn drop(&mut self) {
        unsafe { std::alloc::dealloc(self.m.mem, self.layout) };
    }
}
