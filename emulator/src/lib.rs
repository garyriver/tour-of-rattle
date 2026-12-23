pub mod decode;
pub mod elf;
pub mod emu;
pub mod int;
pub mod jit;
pub mod lanes;
pub mod machine;
pub mod sysnames;
pub mod term;
pub mod vec;

#[cfg(target_arch = "wasm32")]
mod web {
    use crate::emu::{Config, Emu, Host, Status};
    use crate::term::Term;

    #[link(wasm_import_module = "env")]
    extern "C" {
        fn js_write(fd: i32, ptr: *const u8, len: usize);
        fn js_now() -> f64;
        fn js_wall() -> f64;
        fn js_random(ptr: *mut u8, len: usize);
        fn js_read_file(id: u32, offset: f64, ptr: *mut u8, len: usize);
        fn js_jit(ptr: *const u8, len: usize) -> u32;
    }

    fn jit_hook(bytes: &[u8]) -> u32 {
        unsafe { js_jit(bytes.as_ptr(), bytes.len()) }
    }

    #[no_mangle]
    pub unsafe extern "C" fn eib_jit_fault(m: *mut crate::machine::Machine, a: u64) {
        (*m).fault(a);
    }

    #[no_mangle]
    pub unsafe extern "C" fn eib_jit_cond(m: *mut crate::machine::Machine, cc: i32) -> i32 {
        (*m).cond(cc as u8) as i32
    }

    #[no_mangle]
    pub extern "C" fn eib_jit_regions() -> u32 {
        st().emu.as_ref().and_then(|e| e.code.jit.as_ref()).map(|j| j.regions).unwrap_or(0)
    }

    #[no_mangle]
    pub extern "C" fn eib_jit_region(n: u32) {
        if let Some(j) = st().emu.as_mut().and_then(|e| e.code.jit.as_mut()) {
            j.max_region = (n as usize).clamp(1, 4000);
        }
    }

    #[no_mangle]
    pub extern "C" fn eib_jit_threshold(n: u32) {
        if let Some(j) = st().emu.as_mut().and_then(|e| e.code.jit.as_mut()) {
            j.threshold = n.max(1);
        }
    }

    #[no_mangle]
    pub extern "C" fn eib_jit_entries() -> f64 {
        st().emu.as_ref().map(|e| e.code.entries as f64).unwrap_or(0.0)
    }

    #[no_mangle]
    pub extern "C" fn eib_jit_failed() -> u32 {
        st().emu.as_ref().and_then(|e| e.code.jit.as_ref()).map(|j| j.failed).unwrap_or(0)
    }

    struct WebHost {
        term: Term,
        forward: u32,
        out_bytes: u64,
    }

    impl Host for WebHost {
        fn write(&mut self, fd: i32, data: &[u8]) {
            self.term.feed(data);
            self.out_bytes += data.len() as u64;
            if self.forward & (1 << fd) != 0 {
                unsafe { js_write(fd, data.as_ptr(), data.len()) };
            }
        }
        fn mono_ns(&mut self) -> u64 {
            (unsafe { js_now() } * 1e6) as u64
        }
        fn wall_ns(&mut self) -> u64 {
            (unsafe { js_wall() } * 1e6) as u64
        }
        fn random(&mut self, buf: &mut [u8]) {
            unsafe { js_random(buf.as_mut_ptr(), buf.len()) };
        }
        fn read_file(&mut self, id: u32, offset: u64, into: &mut [u8]) {
            unsafe { js_read_file(id, offset as f64, into.as_mut_ptr(), into.len()) };
        }
    }

    struct State {
        emu: Option<Emu<WebHost>>,
        msg: String,
        until: f64,
        input: i32,
        code: i32,
    }

    static mut STATE: State = State { emu: None, msg: String::new(), until: -1.0, input: 0, code: 0 };

    fn st() -> &'static mut State {
        unsafe { &mut *core::ptr::addr_of_mut!(STATE) }
    }

    #[no_mangle]
    pub extern "C" fn eib_alloc(len: usize) -> *mut u8 {
        let mut v = Vec::<u8>::with_capacity(len.max(1));
        let p = v.as_mut_ptr();
        core::mem::forget(v);
        p
    }

    #[no_mangle]
    pub unsafe extern "C" fn eib_free(ptr: *mut u8, len: usize) {
        drop(Vec::from_raw_parts(ptr, 0, len.max(1)));
    }

    #[no_mangle]
    pub unsafe extern "C" fn eib_boot(elf: *const u8, elf_len: usize, args: *const u8, args_len: usize, mem_mb: u32, cols: u32, rows: u32, flags: u32) -> i32 {
        let s = st();
        s.emu = None;
        let elf = core::slice::from_raw_parts(elf, elf_len);
        let raw = core::slice::from_raw_parts(args, args_len);
        let mut argv = Vec::new();
        let mut env = Vec::new();
        let mut in_env = false;
        for part in raw.split(|&b| b == 0) {
            if part.is_empty() {
                in_env = true;
                continue;
            }
            if in_env {
                env.push(part.to_vec());
            } else {
                argv.push(part.to_vec());
            }
        }
        let host = WebHost { term: Term::new(cols as usize, rows as usize), forward: flags & 6, out_bytes: 0 };
        let cfg = Config { mem_mb: mem_mb as u64, cols: cols as u16, rows: rows as u16, args: argv, env, lenient: flags & 1 != 0, tty: ((flags >> 4) & 3) as u8 };
        match Emu::boot(elf, cfg, host) {
            Ok(mut e) => {
                if flags & 8 == 0 {
                    e.code.jit = Some(crate::jit::Jit::new(e.m.mem as u32, e.m.lim));
                    e.code.hook = Some(jit_hook);
                }
                s.emu = Some(e);
                0
            }
            Err(e) => {
                s.msg = e;
                1
            }
        }
    }

    /// Makes a file that JavaScript holds readable at `path`. Call it between boot and run.
    #[no_mangle]
    pub unsafe extern "C" fn eib_mount(path: *const u8, len: usize, id: u32, size: f64) {
        let path = String::from_utf8_lossy(core::slice::from_raw_parts(path, len));
        if let Some(e) = st().emu.as_mut() {
            e.files.mount(&path, id, size as u64);
        }
    }

    /// The length of a file that the guest wrote, or -1. `eib_written_ptr` gives its bytes.
    #[no_mangle]
    pub unsafe extern "C" fn eib_written_len(path: *const u8, len: usize) -> f64 {
        let path = String::from_utf8_lossy(core::slice::from_raw_parts(path, len));
        st().emu.as_ref().and_then(|e| e.files.written(&path)).map_or(-1.0, |bytes| bytes.len() as f64)
    }

    #[no_mangle]
    pub unsafe extern "C" fn eib_written_ptr(path: *const u8, len: usize) -> *const u8 {
        let path = String::from_utf8_lossy(core::slice::from_raw_parts(path, len));
        st().emu.as_ref().and_then(|e| e.files.written(&path)).map_or(core::ptr::null(), |bytes| bytes.as_ptr())
    }

    #[no_mangle]
    pub extern "C" fn eib_run(budget: f64) -> i32 {
        let s = st();
        let e = match s.emu.as_mut() {
            Some(e) => e,
            None => return 3,
        };
        let mut status = e.run(budget as u64);
        if !e.host.term.reply.is_empty() {
            let r = core::mem::take(&mut e.host.term.reply);
            e.push_input(&r);
            if matches!(status, Status::Wait { .. }) {
                status = e.run(budget as u64);
            }
        }
        match status {
            Status::Budget => 0,
            Status::Wait { until, input } => {
                s.until = until.map_or(-1.0, |u| u as f64 / 1e6);
                s.input = input as i32;
                1
            }
            Status::Exit(c) => {
                s.code = c;
                2
            }
            Status::Error(m) => {
                s.msg = m;
                3
            }
        }
    }

    #[no_mangle]
    pub extern "C" fn eib_wait_until() -> f64 {
        st().until
    }
    #[no_mangle]
    pub extern "C" fn eib_wait_input() -> i32 {
        st().input
    }
    #[no_mangle]
    pub extern "C" fn eib_exit_code() -> i32 {
        st().code
    }
    #[no_mangle]
    pub extern "C" fn eib_msg_ptr() -> *const u8 {
        st().msg.as_ptr()
    }
    #[no_mangle]
    pub extern "C" fn eib_msg_len() -> usize {
        st().msg.len()
    }
    #[no_mangle]
    pub unsafe extern "C" fn eib_input(ptr: *const u8, len: usize) {
        if let Some(e) = st().emu.as_mut() {
            e.push_input(core::slice::from_raw_parts(ptr, len));
        }
    }
    #[no_mangle]
    pub extern "C" fn eib_eof() {
        if let Some(e) = st().emu.as_mut() {
            e.eof = true;
        }
    }
    #[no_mangle]
    pub extern "C" fn eib_frames() -> u32 {
        st().emu.as_ref().map_or(0, |e| e.host.term.frames)
    }
    #[no_mangle]
    pub extern "C" fn eib_pix_w() -> u32 {
        st().emu.as_ref().map_or(0, |e| e.host.term.pw as u32)
    }
    #[no_mangle]
    pub extern "C" fn eib_pix_h() -> u32 {
        st().emu.as_ref().map_or(0, |e| e.host.term.ph as u32)
    }
    #[no_mangle]
    pub extern "C" fn eib_key_events() -> i32 {
        st().emu.as_ref().map_or(0, |e| e.host.term.key_events as i32)
    }
    #[no_mangle]
    pub extern "C" fn eib_dirty() -> i32 {
        st().emu.as_ref().map_or(0, |e| e.host.term.dirty as i32)
    }
    #[no_mangle]
    pub extern "C" fn eib_snapshot() {
        if let Some(e) = st().emu.as_mut() {
            e.host.term.snapshot();
        }
    }
    #[no_mangle]
    pub extern "C" fn eib_pix_ptr() -> *const u32 {
        st().emu.as_ref().map_or(core::ptr::null(), |e| e.host.term.pix.as_ptr())
    }
    #[no_mangle]
    pub extern "C" fn eib_text_ptr() -> *const u32 {
        st().emu.as_ref().map_or(core::ptr::null(), |e| e.host.term.text.as_ptr())
    }
    #[no_mangle]
    pub extern "C" fn eib_text_len() -> usize {
        st().emu.as_ref().map_or(0, |e| e.host.term.text.len())
    }
    #[no_mangle]
    pub extern "C" fn eib_icount() -> f64 {
        st().emu.as_ref().map_or(0.0, |e| e.icount as f64)
    }
    #[no_mangle]
    pub extern "C" fn eib_out_bytes() -> f64 {
        st().emu.as_ref().map_or(0.0, |e| e.host.out_bytes as f64)
    }
    #[no_mangle]
    pub extern "C" fn eib_ignored_len() -> usize {
        st().emu.as_ref().map_or(0, |e| e.ignored.len())
    }
    #[no_mangle]
    pub extern "C" fn eib_ignored(k: usize) -> f64 {
        st().emu.as_ref().and_then(|e| e.ignored.get(k)).map_or(-1.0, |&v| v as f64)
    }
}
