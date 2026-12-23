pub const CF: u64 = 1;
pub const PF: u64 = 4;
pub const AF: u64 = 0x10;
pub const ZF: u64 = 0x40;
pub const SF: u64 = 0x80;
pub const DF: u64 = 0x400;
pub const OF: u64 = 0x800;
pub const ARITH: u64 = CF | PF | AF | ZF | SF | OF;

pub const FOP_EAGER: u8 = 0;
pub const FOP_ADD: u8 = 1;
pub const FOP_SUB: u8 = 2;
pub const FOP_LOGIC: u8 = 3;
pub const FOP_INC: u8 = 4;
pub const FOP_DEC: u8 = 5;
pub const FOP_RES: u8 = 6;

pub const RAX: u8 = 0;
pub const RCX: u8 = 1;
pub const RDX: u8 = 2;
pub const RBX: u8 = 3;
pub const RSP: u8 = 4;
pub const RBP: u8 = 5;
pub const RSI: u8 = 6;
pub const RDI: u8 = 7;
pub const R_ZERO: u8 = 16;
pub const R_FS: u8 = 17;
pub const R_GS: u8 = 18;
pub const R_AH: u8 = 20;

pub const F_MEM: u8 = 1;
pub const F_VEX: u8 = 2;
pub const F_L: u8 = 4;
pub const F_A32: u8 = 8;
pub const F_W: u8 = 16;
pub const F_REP: u8 = 32;
pub const F_REPNE: u8 = 64;

pub const STOP_BUDGET: u32 = 1;
pub const STOP_SYSCALL: u32 = 2;
pub const STOP_SEGV: u32 = 3;
pub const STOP_UNSUPPORTED: u32 = 4;
pub const STOP_DIVIDE: u32 = 5;
pub const STOP_TRAP: u32 = 6;
pub const STOP_MXCSR: u32 = 7;

pub const GUARD: u64 = 0x10000;

pub type Handler = fn(&mut Machine, &Inst);

#[derive(Clone, Copy)]
#[repr(C)]
pub struct Inst {
    pub f: Handler,
    pub aux: usize,
    pub imm: i64,
    pub disp: i64,
    pub pc: u64,
    pub reg: u8,
    pub rm: u8,
    pub base: u8,
    pub index: u8,
    pub scale: u8,
    pub seg: u8,
    pub vvvv: u8,
    pub flags: u8,
    pub len: u8,
    pub op: u8,
    pub cc: u8,
    pub x: u8,
}

impl Inst {
    #[inline(always)]
    pub fn mem(&self) -> bool {
        self.flags & F_MEM != 0
    }
    #[inline(always)]
    pub fn vex(&self) -> bool {
        self.flags & F_VEX != 0
    }
    #[inline(always)]
    pub fn l(&self) -> bool {
        self.flags & F_L != 0
    }
    #[inline(always)]
    pub fn w(&self) -> bool {
        self.flags & F_W != 0
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub union X {
    pub q: [u64; 2],
    pub d: [u32; 4],
    pub w: [u16; 8],
    pub b: [u8; 16],
    pub sq: [i64; 2],
    pub sd: [i32; 4],
    pub sw: [i16; 8],
    pub sb: [i8; 16],
    pub f: [f32; 4],
    pub g: [f64; 2],
}

impl X {
    pub const Z: X = X { q: [0, 0] };
}

#[derive(Clone)]
#[repr(C)]
pub struct Cpu {
    pub regs: [u64; 24],
    pub rip: u64,
    pub fa: u64,
    pub fb: u64,
    pub fr: u64,
    pub fe: u64,
    pub fop: u8,
    pub fsh: u8,
    pub df: bool,
    pub mxcsr: u32,
    pub v: [[X; 2]; 16],
}

impl Cpu {
    pub fn new() -> Cpu {
        Cpu {
            regs: [0; 24],
            rip: 0,
            fa: 0,
            fb: 0,
            fr: 0,
            fe: 0,
            fop: FOP_EAGER,
            fsh: 0,
            df: false,
            mxcsr: 0x1f80,
            v: [[X::Z; 2]; 16],
        }
    }
}

pub struct Machine {
    pub cpu: Cpu,
    pub mem: *mut u8,
    pub size: u64,
    pub lim: u64,
    pub stop: u32,
    pub stop_addr: u64,
    pub tsc: u64,
    pub scratch: [u64; 8],
}

#[inline(always)]
pub fn parity(v: u64) -> u64 {
    if (v as u8).count_ones() & 1 == 0 {
        PF
    } else {
        0
    }
}

impl Machine {
    #[inline(always)]
    pub fn r(&self, i: u8) -> u64 {
        unsafe { *self.cpu.regs.get_unchecked(i as usize) }
    }
    #[inline(always)]
    pub fn set(&mut self, i: u8, v: u64) {
        unsafe { *self.cpu.regs.get_unchecked_mut(i as usize) = v }
    }
    #[inline(always)]
    pub fn ea(&self, i: &Inst) -> u64 {
        let a = (i.disp as u64).wrapping_add(self.r(i.base)).wrapping_add(self.r(i.index) << i.scale);
        let a = if i.flags & F_A32 != 0 { a as u32 as u64 } else { a };
        a.wrapping_add(self.r(i.seg))
    }
    #[inline(always)]
    pub fn ea_noseg(&self, i: &Inst) -> u64 {
        let a = (i.disp as u64).wrapping_add(self.r(i.base)).wrapping_add(self.r(i.index) << i.scale);
        if i.flags & F_A32 != 0 {
            a as u32 as u64
        } else {
            a
        }
    }
    #[cold]
    #[inline(never)]
    pub fn fault(&mut self, a: u64) -> *mut u8 {
        if self.stop == 0 {
            self.stop = STOP_SEGV;
            self.stop_addr = a;
        }
        self.scratch = [0; 8];
        self.scratch.as_mut_ptr() as *mut u8
    }
    #[inline(always)]
    pub fn p(&mut self, a: u64, n: u64) -> *mut u8 {
        if a.wrapping_sub(GUARD) > self.lim - n {
            return self.fault(a);
        }
        unsafe { self.mem.add(a as usize) }
    }
    pub fn ok(&self, a: u64, n: u64) -> bool {
        n <= self.lim && a.wrapping_sub(GUARD) <= self.lim - n
    }
    #[inline(always)]
    pub fn ld8(&mut self, a: u64) -> u64 {
        unsafe { *self.p(a, 1) as u64 }
    }
    #[inline(always)]
    pub fn ld16(&mut self, a: u64) -> u64 {
        unsafe { (self.p(a, 2) as *const u16).read_unaligned() as u64 }
    }
    #[inline(always)]
    pub fn ld32(&mut self, a: u64) -> u64 {
        unsafe { (self.p(a, 4) as *const u32).read_unaligned() as u64 }
    }
    #[inline(always)]
    pub fn ld64(&mut self, a: u64) -> u64 {
        unsafe { (self.p(a, 8) as *const u64).read_unaligned() }
    }
    #[inline(always)]
    pub fn st8(&mut self, a: u64, v: u64) {
        unsafe { *self.p(a, 1) = v as u8 }
    }
    #[inline(always)]
    pub fn st16(&mut self, a: u64, v: u64) {
        unsafe { (self.p(a, 2) as *mut u16).write_unaligned(v as u16) }
    }
    #[inline(always)]
    pub fn st32(&mut self, a: u64, v: u64) {
        unsafe { (self.p(a, 4) as *mut u32).write_unaligned(v as u32) }
    }
    #[inline(always)]
    pub fn st64(&mut self, a: u64, v: u64) {
        unsafe { (self.p(a, 8) as *mut u64).write_unaligned(v) }
    }
    #[inline(always)]
    pub fn ldx(&mut self, a: u64) -> X {
        unsafe { (self.p(a, 16) as *const X).read_unaligned() }
    }
    #[inline(always)]
    pub fn stx(&mut self, a: u64, v: X) {
        unsafe { (self.p(a, 16) as *mut X).write_unaligned(v) }
    }
    pub fn bytes(&mut self, a: u64, n: u64) -> Option<&mut [u8]> {
        if n == 0 {
            return Some(&mut []);
        }
        if !self.ok(a, n) {
            return None;
        }
        unsafe { Some(core::slice::from_raw_parts_mut(self.mem.add(a as usize), n as usize)) }
    }
    #[inline(always)]
    pub fn push(&mut self, v: u64) {
        let sp = self.r(RSP).wrapping_sub(8);
        self.st64(sp, v);
        self.set(RSP, sp);
    }
    #[inline(always)]
    pub fn pop(&mut self) -> u64 {
        let sp = self.r(RSP);
        let v = self.ld64(sp);
        self.set(RSP, sp.wrapping_add(8));
        v
    }

    #[inline(always)]
    pub fn set_fl(&mut self, op: u8, sh: u32, a: u64, b: u64, r: u64) {
        let c = &mut self.cpu;
        c.fop = op;
        c.fsh = sh as u8;
        c.fa = a << sh;
        c.fb = b << sh;
        c.fr = r << sh;
    }
    #[inline(always)]
    pub fn set_eager(&mut self, f: u64) {
        self.cpu.fop = FOP_EAGER;
        self.cpu.fe = f;
    }
    pub fn flags(&self) -> u64 {
        let c = &self.cpu;
        let sh = c.fsh as u32;
        let (fa, fb, fr) = (c.fa, c.fb, c.fr);
        let common = (if fr == 0 { ZF } else { 0 }) | ((fr >> 63) << 7) | parity(fr >> sh);
        match c.fop {
            FOP_EAGER => c.fe,
            FOP_ADD => {
                common
                    | (fr < fa) as u64
                    | ((((fa ^ fr) & (fb ^ fr)) >> 63) << 11)
                    | ((((fa ^ fb ^ fr) >> sh) & 0x10) as u64)
            }
            FOP_SUB => {
                common
                    | (fa < fb) as u64
                    | ((((fa ^ fb) & (fa ^ fr)) >> 63) << 11)
                    | ((((fa ^ fb ^ fr) >> sh) & 0x10) as u64)
            }
            FOP_LOGIC => common,
            FOP_RES => common | c.fe,
            FOP_INC => {
                common
                    | (c.fe & CF)
                    | (if fr == 1u64 << 63 { OF } else { 0 })
                    | (if (fr >> sh) & 0xf == 0 { AF } else { 0 })
            }
            _ => {
                common
                    | (c.fe & CF)
                    | (if fr == (u64::MAX >> 1) >> sh << sh { OF } else { 0 })
                    | (if (fr >> sh) & 0xf == 0xf { AF } else { 0 })
            }
        }
    }
    #[inline(always)]
    pub fn cf(&self) -> bool {
        let c = &self.cpu;
        match c.fop {
            FOP_ADD => c.fr < c.fa,
            FOP_SUB => c.fa < c.fb,
            FOP_LOGIC => false,
            FOP_EAGER | FOP_RES => c.fe & CF != 0,
            _ => c.fe & CF != 0,
        }
    }
    #[inline(always)]
    pub fn cond(&self, cc: u8) -> bool {
        let c = &self.cpu;
        let r = match c.fop {
            FOP_SUB => match cc >> 1 {
                1 => c.fa < c.fb,
                2 => c.fr == 0,
                3 => c.fa <= c.fb,
                4 => (c.fr as i64) < 0,
                6 => (c.fa as i64) < (c.fb as i64),
                7 => (c.fa as i64) <= (c.fb as i64),
                _ => return self.cond_slow(cc),
            },
            FOP_LOGIC => match cc >> 1 {
                0 | 1 => false,
                2 | 3 => c.fr == 0,
                4 | 6 => (c.fr as i64) < 0,
                7 => (c.fr as i64) <= 0,
                _ => return self.cond_slow(cc),
            },
            FOP_EAGER => {
                let f = c.fe;
                match cc >> 1 {
                    0 => f & OF != 0,
                    1 => f & CF != 0,
                    2 => f & ZF != 0,
                    3 => f & (CF | ZF) != 0,
                    4 => f & SF != 0,
                    5 => f & PF != 0,
                    6 => ((f >> 7) ^ (f >> 11)) & 1 != 0,
                    _ => f & ZF != 0 || ((f >> 7) ^ (f >> 11)) & 1 != 0,
                }
            }
            FOP_ADD => match cc >> 1 {
                0 => ((c.fa ^ c.fr) & (c.fb ^ c.fr)) >> 63 != 0,
                1 => c.fr < c.fa,
                2 => c.fr == 0,
                3 => c.fr < c.fa || c.fr == 0,
                4 => (c.fr as i64) < 0,
                6 => ((c.fr ^ ((c.fa ^ c.fr) & (c.fb ^ c.fr))) >> 63) != 0,
                7 => c.fr == 0 || ((c.fr ^ ((c.fa ^ c.fr) & (c.fb ^ c.fr))) >> 63) != 0,
                _ => return self.cond_slow(cc),
            },
            FOP_INC | FOP_DEC => {
                let top = if c.fop == FOP_INC { 1u64 << 63 } else { (u64::MAX >> 1) >> c.fsh << c.fsh };
                let of = c.fr == top;
                let sf = (c.fr as i64) < 0;
                match cc >> 1 {
                    0 => of,
                    1 => c.fe & CF != 0,
                    2 => c.fr == 0,
                    3 => c.fe & CF != 0 || c.fr == 0,
                    4 => sf,
                    6 => sf != of,
                    7 => c.fr == 0 || sf != of,
                    _ => return self.cond_slow(cc),
                }
            }
            FOP_RES => match cc >> 1 {
                0 => c.fe & OF != 0,
                1 => c.fe & CF != 0,
                2 => c.fr == 0,
                3 => c.fe & CF != 0 || c.fr == 0,
                4 => (c.fr as i64) < 0,
                _ => return self.cond_slow(cc),
            },
            _ => return self.cond_slow(cc),
        };
        r ^ (cc & 1 != 0)
    }
    #[inline(always)]
    pub fn set_res(&mut self, sh: u32, r: u64, cf_of: u64) {
        let c = &mut self.cpu;
        c.fop = FOP_RES;
        c.fsh = sh as u8;
        c.fr = r << sh;
        c.fe = cf_of;
    }
    #[cold]
    #[inline(never)]
    pub fn cond_slow(&self, cc: u8) -> bool {
        let f = self.flags();
        let r = match cc >> 1 {
            0 => f & OF != 0,
            1 => f & CF != 0,
            2 => f & ZF != 0,
            3 => f & (CF | ZF) != 0,
            4 => f & SF != 0,
            5 => f & PF != 0,
            6 => (f & SF != 0) != (f & OF != 0),
            _ => f & ZF != 0 || (f & SF != 0) != (f & OF != 0),
        };
        r ^ (cc & 1 != 0)
    }
    pub fn rflags(&self) -> u64 {
        (self.flags() & ARITH) | 0x202 | if self.cpu.df { DF } else { 0 }
    }
    pub fn set_rflags(&mut self, v: u64) {
        self.set_eager(v & ARITH);
        self.cpu.df = v & DF != 0;
    }
}

pub trait Sz {
    const BYTES: u64;
    const BITS: u32;
    const SH: u32;
    fn rd(m: &Machine, r: u8) -> u64;
    fn wr(m: &mut Machine, r: u8, v: u64);
    fn ld(m: &mut Machine, a: u64) -> u64;
    fn st(m: &mut Machine, a: u64, v: u64);
    fn tr(v: u64) -> u64;
    fn sx(v: u64) -> i64;
}

pub struct B1;
pub struct B2;
pub struct B4;
pub struct B8;

impl Sz for B1 {
    const BYTES: u64 = 1;
    const BITS: u32 = 8;
    const SH: u32 = 56;
    #[inline(always)]
    fn rd(m: &Machine, r: u8) -> u64 {
        if r < 16 {
            m.r(r) & 0xff
        } else {
            (m.r(r - R_AH) >> 8) & 0xff
        }
    }
    #[inline(always)]
    fn wr(m: &mut Machine, r: u8, v: u64) {
        if r < 16 {
            let o = m.r(r);
            m.set(r, (o & !0xff) | (v & 0xff));
        } else {
            let o = m.r(r - R_AH);
            m.set(r - R_AH, (o & !0xff00) | ((v & 0xff) << 8));
        }
    }
    #[inline(always)]
    fn ld(m: &mut Machine, a: u64) -> u64 {
        m.ld8(a)
    }
    #[inline(always)]
    fn st(m: &mut Machine, a: u64, v: u64) {
        m.st8(a, v)
    }
    #[inline(always)]
    fn tr(v: u64) -> u64 {
        v & 0xff
    }
    #[inline(always)]
    fn sx(v: u64) -> i64 {
        v as i8 as i64
    }
}

impl Sz for B2 {
    const BYTES: u64 = 2;
    const BITS: u32 = 16;
    const SH: u32 = 48;
    #[inline(always)]
    fn rd(m: &Machine, r: u8) -> u64 {
        m.r(r) & 0xffff
    }
    #[inline(always)]
    fn wr(m: &mut Machine, r: u8, v: u64) {
        let o = m.r(r);
        m.set(r, (o & !0xffff) | (v & 0xffff));
    }
    #[inline(always)]
    fn ld(m: &mut Machine, a: u64) -> u64 {
        m.ld16(a)
    }
    #[inline(always)]
    fn st(m: &mut Machine, a: u64, v: u64) {
        m.st16(a, v)
    }
    #[inline(always)]
    fn tr(v: u64) -> u64 {
        v & 0xffff
    }
    #[inline(always)]
    fn sx(v: u64) -> i64 {
        v as i16 as i64
    }
}

impl Sz for B4 {
    const BYTES: u64 = 4;
    const BITS: u32 = 32;
    const SH: u32 = 32;
    #[inline(always)]
    fn rd(m: &Machine, r: u8) -> u64 {
        m.r(r) & 0xffff_ffff
    }
    #[inline(always)]
    fn wr(m: &mut Machine, r: u8, v: u64) {
        m.set(r, v & 0xffff_ffff);
    }
    #[inline(always)]
    fn ld(m: &mut Machine, a: u64) -> u64 {
        m.ld32(a)
    }
    #[inline(always)]
    fn st(m: &mut Machine, a: u64, v: u64) {
        m.st32(a, v)
    }
    #[inline(always)]
    fn tr(v: u64) -> u64 {
        v & 0xffff_ffff
    }
    #[inline(always)]
    fn sx(v: u64) -> i64 {
        v as i32 as i64
    }
}

impl Sz for B8 {
    const BYTES: u64 = 8;
    const BITS: u32 = 64;
    const SH: u32 = 0;
    #[inline(always)]
    fn rd(m: &Machine, r: u8) -> u64 {
        m.r(r)
    }
    #[inline(always)]
    fn wr(m: &mut Machine, r: u8, v: u64) {
        m.set(r, v);
    }
    #[inline(always)]
    fn ld(m: &mut Machine, a: u64) -> u64 {
        m.ld64(a)
    }
    #[inline(always)]
    fn st(m: &mut Machine, a: u64, v: u64) {
        m.st64(a, v)
    }
    #[inline(always)]
    fn tr(v: u64) -> u64 {
        v
    }
    #[inline(always)]
    fn sx(v: u64) -> i64 {
        v as i64
    }
}

#[inline(always)]
pub fn rm_rd<S: Sz>(m: &mut Machine, i: &Inst) -> u64 {
    if i.mem() {
        let a = m.ea(i);
        S::ld(m, a)
    } else {
        S::rd(m, i.rm)
    }
}

#[inline(always)]
pub fn rm_wr<S: Sz>(m: &mut Machine, i: &Inst, v: u64) {
    if i.mem() {
        let a = m.ea(i);
        S::st(m, a, v)
    } else {
        S::wr(m, i.rm, v)
    }
}

#[inline(always)]
pub fn eager<S: Sz>(cf: bool, of: bool, af: bool, r: u64) -> u64 {
    (cf as u64)
        | ((of as u64) << 11)
        | ((af as u64) << 4)
        | (if r == 0 { ZF } else { 0 })
        | (((r >> (S::BITS - 1)) & 1) << 7)
        | parity(r)
}
