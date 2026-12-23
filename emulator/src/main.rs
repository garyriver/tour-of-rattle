use elfemu::emu::{Config, Emu, Host, Status};
use elfemu::term::Term;
use std::io::{Read, Write};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

struct Native {
    start: Instant,
    term: Option<Term>,
    quiet: bool,
    seed: u64,
}

impl Host for Native {
    fn write(&mut self, fd: i32, data: &[u8]) {
        if let Some(t) = self.term.as_mut() {
            if fd == 1 {
                t.feed(data);
            }
        }
        if fd == 2 {
            let _ = std::io::stderr().write_all(data);
        } else if !self.quiet {
            let mut o = std::io::stdout().lock();
            let _ = o.write_all(data);
            let _ = o.flush();
        }
    }
    fn mono_ns(&mut self) -> u64 {
        self.start.elapsed().as_nanos() as u64 + 1_000_000_000
    }
    fn wall_ns(&mut self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0)
    }
    fn random(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            self.seed ^= self.seed << 13;
            self.seed ^= self.seed >> 7;
            self.seed ^= self.seed << 17;
            *b = self.seed as u8;
        }
    }
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut mem_mb = 256;
    let mut cols = 160;
    let mut rows = 46;
    let mut quiet = false;
    let mut ppm: Option<String> = None;
    let mut lenient = false;
    let mut tty = 0u8;
    let mut stats = false;
    let mut hist = false;
    let mut stdin_file: Option<String> = None;
    while !args.is_empty() && args[0].starts_with("--") {
        let a = args.remove(0);
        match a.as_str() {
            "--mem" => mem_mb = args.remove(0).parse().unwrap(),
            "--cols" => cols = args.remove(0).parse().unwrap(),
            "--rows" => rows = args.remove(0).parse().unwrap(),
            "--quiet" => quiet = true,
            "--ppm" => ppm = Some(args.remove(0)),
            "--lenient" => lenient = true,
            "--tty-raw" => tty = 1,
            "--tty-raw0" => tty = 2,
            "--stats" => stats = true,
            "--hist" => hist = true,
            "--stdin" => stdin_file = Some(args.remove(0)),
            "--" => break,
            _ => {
                eprintln!("unknown option {}", a);
                std::process::exit(2);
            }
        }
    }
    if args.is_empty() {
        eprintln!("usage: elfemu [--mem MB] [--cols N] [--rows N] [--quiet] [--ppm FILE] [--lenient] [--tty-raw] [--tty-raw0] [--stats] [--hist] [--stdin FILE] ELF [ARGS...]");
        std::process::exit(2);
    }
    let elf = std::fs::read(&args[0]).expect("read ELF");
    let cfg = Config {
        mem_mb,
        cols,
        rows,
        args: args.iter().map(|s| s.as_bytes().to_vec()).collect(),
        env: vec![b"TERM=xterm-256color".to_vec(), b"COLORTERM=truecolor".to_vec(), b"HOME=/".to_vec(), b"PATH=/".to_vec()],
        lenient,
        tty,
    };
    let host = Native {
        start: Instant::now(),
        term: if ppm.is_some() { Some(Term::new(cols as usize, rows as usize)) } else { None },
        quiet,
        seed: 0x9e3779b97f4a7c15,
    };
    let mut emu = match Emu::boot(&elf, cfg, host) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("elfemu: {}", e);
            std::process::exit(126);
        }
    };
    if let Some(f) = &stdin_file {
        let data = std::fs::read(f).expect("read stdin file");
        emu.push_input(&data);
        emu.eof = true;
    }
    if hist {
        emu.code.hist = Some(std::collections::HashMap::new());
    }
    let t0 = Instant::now();
    let code = loop {
        match emu.run(50_000_000) {
            Status::Budget => {}
            Status::Wait { until, input } => {
                if input && stdin_file.is_none() {
                    let mut buf = [0u8; 4096];
                    if until.is_none() {
                        match std::io::stdin().read(&mut buf) {
                            Ok(0) | Err(_) => emu.eof = true,
                            Ok(n) => emu.push_input(&buf[..n]),
                        }
                        continue;
                    }
                }
                if let Some(u) = until {
                    let now = emu.host.mono_ns();
                    if u > now {
                        std::thread::sleep(Duration::from_nanos(u - now));
                    }
                }
            }
            Status::Exit(c) => break c,
            Status::Error(e) => {
                eprintln!("elfemu: {}", e);
                break 125;
            }
        }
    };
    if stats {
        let s = t0.elapsed().as_secs_f64();
        eprintln!("elfemu: {} instructions in {:.3} s = {:.1} MIPS", emu.icount, s, emu.icount as f64 / s / 1e6);
        if !emu.ignored.is_empty() {
            eprintln!("elfemu: syscalls answered with ENOSYS: {:?}", emu.ignored);
        }
    }
    if hist {
        let rows = emu.code.histogram(&mut emu.m);
        let total: u64 = rows.iter().map(|r| r.0).sum();
        let other: u64 = rows.iter().filter(|r| r.1).map(|r| r.0).sum();
        eprintln!("HIST total {} handler-calls {} ({:.2}%)", total, other, other as f64 * 100.0 / total.max(1) as f64);
        for (c, _, b) in rows.iter().filter(|r| r.1).take(60) {
            let hex: String = b.iter().map(|x| format!("{:02x}", x)).collect();
            eprintln!("H {} {}", c, hex);
        }
    }
    if let (Some(path), Some(t)) = (ppm, emu.host.term.as_mut()) {
        t.snapshot();
        let mut out = format!("P6\n{} {}\n255\n", t.cols, t.rows * 2).into_bytes();
        for p in &t.pix {
            out.extend_from_slice(&[*p as u8, (*p >> 8) as u8, (*p >> 16) as u8]);
        }
        std::fs::write(path, out).expect("write ppm");
    }
    std::process::exit(code);
}
