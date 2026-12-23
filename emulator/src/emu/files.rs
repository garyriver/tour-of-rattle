//! Regular files for a guest program, added for Tour of Rattle. Upstream has none.
//!
//! A file that the page mounts is read-only and stays in JavaScript: `Host::read_file` copies the
//! ranges that the guest asks for. A file that the guest creates lives in memory here. There are no
//! folders: a path either names a file or answers ENOENT.

use super::*;

/// The kind that `Emu::fds` holds for a descriptor of a regular file.
const REGULAR: u8 = 3;

const EACCES: i64 = -13;
const EEXIST: i64 = -17;

const O_ACCMODE: u64 = 0o3;
const O_CREAT: u64 = 0o100;
const O_EXCL: u64 = 0o200;
const O_TRUNC: u64 = 0o1000;
const O_APPEND: u64 = 0o2000;
const AT_FDCWD: i32 = -100;
const AT_EMPTY_PATH: u64 = 0x1000;
const MADV_DONTNEED: u64 = 4;

enum File {
    Mounted { id: u32, size: u64 },
    Written(Vec<u8>),
}

struct Open {
    path: String,
    pos: u64,
    append: bool,
}

#[derive(Default)]
pub struct Files {
    files: HashMap<String, File>,
    open: HashMap<u64, Open>,
}

impl Files {
    /// Resolves `.` and `..`. A relative path starts at the root, which is the guest's folder.
    fn normalize(path: &str) -> String {
        let mut parts = Vec::new();
        for part in path.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop();
                }
                _ => parts.push(part),
            }
        }
        format!("/{}", parts.join("/"))
    }

    pub fn mount(&mut self, path: &str, id: u32, size: u64) {
        self.files.insert(Files::normalize(path), File::Mounted { id, size });
    }

    /// The bytes of a file that the guest wrote.
    pub fn written(&self, path: &str) -> Option<&[u8]> {
        match self.files.get(&Files::normalize(path)) {
            Some(File::Written(bytes)) => Some(bytes),
            _ => None,
        }
    }

    fn size(&self, path: &str) -> Option<u64> {
        self.files.get(path).map(|file| match file {
            File::Mounted { size, .. } => *size,
            File::Written(bytes) => bytes.len() as u64,
        })
    }

    fn read<H: Host>(&self, host: &mut H, path: &str, offset: u64, into: &mut [u8]) -> i64 {
        match self.files.get(path) {
            Some(File::Written(bytes)) => {
                let start = offset.min(bytes.len() as u64) as usize;
                let n = into.len().min(bytes.len() - start);
                into[..n].copy_from_slice(&bytes[start..start + n]);
                n as i64
            }
            Some(File::Mounted { id, size }) => {
                let n = (into.len() as u64).min(size.saturating_sub(offset)) as usize;
                if n > 0 {
                    host.read_file(*id, offset, &mut into[..n]);
                }
                n as i64
            }
            None => ENOENT,
        }
    }

    fn write(&mut self, path: &str, offset: u64, from: &[u8]) -> i64 {
        let Some(File::Written(bytes)) = self.files.get_mut(path) else {
            return EBADF;
        };
        let Some(end) = offset.checked_add(from.len() as u64).filter(|&end| end <= 1 << 30) else {
            return EINVAL;
        };
        if bytes.len() < end as usize {
            bytes.resize(end as usize, 0);
        }
        bytes[offset as usize..end as usize].copy_from_slice(from);
        from.len() as i64
    }
}

impl<H: Host> Emu<H> {
    fn guest_path(&mut self, mut address: u64) -> Option<String> {
        let mut bytes = Vec::new();
        while bytes.len() < 4096 {
            if !self.m.ok(address, 1) {
                return None;
            }
            match self.m.ld8(address) as u8 {
                0 => return String::from_utf8(bytes).ok().map(|path| Files::normalize(&path)),
                byte => bytes.push(byte),
            }
            address += 1;
        }
        None
    }

    fn open_file(&mut self, path: String, flags: u64) -> i64 {
        let writes = flags & O_ACCMODE != 0;
        match self.files.files.get(&path) {
            None if flags & O_CREAT == 0 => return ENOENT,
            Some(_) if flags & (O_CREAT | O_EXCL) == O_CREAT | O_EXCL => return EEXIST,
            Some(File::Mounted { .. }) if writes => return EACCES,
            Some(_) if flags & O_TRUNC == 0 || !writes => {}
            _ => {
                self.files.files.insert(path.clone(), File::Written(Vec::new()));
            }
        }
        let fd = match self.fds.iter().skip(3).position(|&kind| kind == 255) {
            Some(k) => k + 3,
            None => {
                self.fds.push(255);
                self.fds.len() - 1
            }
        };
        self.fds[fd] = REGULAR;
        self.files.open.insert(fd as u64, Open { path, pos: 0, append: flags & O_APPEND != 0 });
        fd as i64
    }

    fn stat_file(&mut self, path: &str, address: u64, extended: bool) -> i64 {
        let Some(size) = self.files.size(path) else {
            return ENOENT;
        };
        let inode = path.bytes().fold(5381u64, |hash, byte| hash.wrapping_mul(33) ^ byte as u64) >> 1;
        let Some(out) = self.m.bytes(address, if extended { 256 } else { 144 }) else {
            return EFAULT;
        };
        out.fill(0);
        let mut put = |at: usize, value: &[u8]| out[at..at + value.len()].copy_from_slice(value);
        let mode = 0o100644u32;
        if extended {
            put(0, &0x7ffu32.to_le_bytes());
            put(4, &4096u32.to_le_bytes());
            put(16, &1u32.to_le_bytes());
            put(20, &1000u32.to_le_bytes());
            put(24, &1000u32.to_le_bytes());
            put(28, &(mode as u16).to_le_bytes());
            put(32, &inode.to_le_bytes());
            put(40, &size.to_le_bytes());
            put(48, &size.div_ceil(512).to_le_bytes());
        } else {
            put(8, &inode.to_le_bytes());
            put(16, &1u64.to_le_bytes());
            put(24, &mode.to_le_bytes());
            put(28, &1000u32.to_le_bytes());
            put(32, &1000u32.to_le_bytes());
            put(48, &size.to_le_bytes());
            put(56, &4096u64.to_le_bytes());
            put(64, &size.div_ceil(512).to_le_bytes());
        }
        0
    }

    /// Reads or writes at an offset, or at the descriptor's position if there is none.
    fn transfer(&mut self, fd: u64, address: u64, n: u64, offset: Option<u64>, writes: bool) -> i64 {
        let open = &self.files.open[&fd];
        let path = open.path.clone();
        let at = match offset {
            Some(offset) => offset,
            None if writes && open.append => self.files.size(&path).unwrap_or(0),
            None => open.pos,
        };
        let done = match self.m.bytes(address, n) {
            None => EFAULT,
            Some(bytes) if writes => self.files.write(&path, at, bytes),
            Some(bytes) => self.files.read(&mut self.host, &path, at, bytes),
        };
        if offset.is_none() && done > 0 {
            self.files.open.get_mut(&fd).unwrap().pos = at + done as u64;
        }
        done
    }

    /// Answers a system call about regular files, or `None` to leave it to `sys`.
    pub(super) fn file_call(&mut self, nr: u64, a: [u64; 6]) -> Option<i64> {
        let is_open = |files: &Files, fd: u64| files.open.contains_key(&fd);
        Some(match nr {
            // open, openat
            2 | 257 => {
                let (path, flags) = if nr == 2 { (a[0], a[1]) } else { (a[1], a[2]) };
                match self.guest_path(path) {
                    Some(path) => self.open_file(path, flags),
                    None => EFAULT,
                }
            }
            // close
            3 if is_open(&self.files, a[0]) => {
                self.files.open.remove(&a[0]);
                self.fds[a[0] as usize] = 255;
                0
            }
            // read, write, pread64, pwrite64
            0 if is_open(&self.files, a[0]) => self.transfer(a[0], a[1], a[2], None, false),
            1 if is_open(&self.files, a[0]) => self.transfer(a[0], a[1], a[2], None, true),
            17 if is_open(&self.files, a[0]) => self.transfer(a[0], a[1], a[2], Some(a[3]), false),
            18 if is_open(&self.files, a[0]) => self.transfer(a[0], a[1], a[2], Some(a[3]), true),
            // lseek
            8 if is_open(&self.files, a[0]) => {
                let open = &self.files.open[&a[0]];
                let base = match a[2] {
                    0 => 0,
                    1 => open.pos,
                    2 => self.files.size(&open.path).unwrap_or(0),
                    _ => return Some(EINVAL),
                };
                match base.checked_add_signed(a[1] as i64) {
                    Some(pos) => {
                        self.files.open.get_mut(&a[0]).unwrap().pos = pos;
                        pos as i64
                    }
                    None => EINVAL,
                }
            }
            // fstat, stat, lstat
            5 if is_open(&self.files, a[0]) => {
                let path = self.files.open[&a[0]].path.clone();
                self.stat_file(&path, a[1], false)
            }
            4 | 6 => match self.guest_path(a[0]) {
                Some(path) => self.stat_file(&path, a[1], false),
                None => EFAULT,
            },
            // newfstatat, statx
            262 | 332 => {
                let (flags, out) = if nr == 262 { (a[3], a[2]) } else { (a[2], a[4]) };
                if flags & AT_EMPTY_PATH != 0 && a[0] as i32 != AT_FDCWD {
                    if !is_open(&self.files, a[0]) {
                        return if nr == 262 { None } else { Some(ENOSYS) };
                    }
                    let path = self.files.open[&a[0]].path.clone();
                    self.stat_file(&path, out, nr == 332)
                } else {
                    match self.guest_path(a[1]) {
                        Some(path) => self.stat_file(&path, out, nr == 332),
                        None => EFAULT,
                    }
                }
            }
            // rename, renameat, renameat2
            82 | 264 | 316 => {
                let (from, to) = if nr == 82 { (a[0], a[1]) } else { (a[1], a[3]) };
                let (Some(from), Some(to)) = (self.guest_path(from), self.guest_path(to)) else {
                    return Some(EFAULT);
                };
                if nr == 316 && a[4] & 1 != 0 && self.files.size(&to).is_some() {
                    return Some(EEXIST);
                }
                match self.files.files.remove(&from) {
                    Some(file) => {
                        self.files.files.insert(to.clone(), file);
                        for open in self.files.open.values_mut().filter(|open| open.path == from) {
                            open.path = to.clone();
                        }
                        0
                    }
                    None => ENOENT,
                }
            }
            // unlink, unlinkat
            87 | 263 => match self.guest_path(if nr == 87 { a[0] } else { a[1] }) {
                Some(path) if self.files.files.remove(&path).is_some() => 0,
                Some(_) => ENOENT,
                None => EFAULT,
            },
            // madvise: the next read of a dropped anonymous page gives zeros. Upstream ignores the call.
            28 if a[2] == MADV_DONTNEED && a[0] >= self.mmap_lo && a[0] < self.mmap_hi => {
                let n = a[1].min(self.mmap_hi - a[0]);
                if let Some(bytes) = self.m.bytes(a[0], n) {
                    bytes.fill(0);
                }
                0
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Memory;
    impl Host for Memory {
        fn write(&mut self, _: i32, _: &[u8]) {}
        fn mono_ns(&mut self) -> u64 {
            0
        }
        fn wall_ns(&mut self) -> u64 {
            0
        }
        fn random(&mut self, bytes: &mut [u8]) {
            bytes.fill(7);
        }
        fn read_file(&mut self, id: u32, offset: u64, into: &mut [u8]) {
            for (k, byte) in into.iter_mut().enumerate() {
                *byte = id as u8 + offset as u8 + k as u8;
            }
        }
    }

    /// A 64-bit ELF with one page that no test runs.
    fn guest() -> Emu<Memory> {
        let mut elf = vec![0u8; 120];
        elf[..6].copy_from_slice(b"\x7fELF\x02\x01");
        elf[16] = 2;
        elf[18] = 62;
        elf[32] = 64;
        elf[54] = 56;
        elf[56] = 1;
        elf[64] = 1;
        elf[80..88].copy_from_slice(&0x40_0000u64.to_le_bytes());
        elf[96..104].copy_from_slice(&120u64.to_le_bytes());
        elf[104..112].copy_from_slice(&4096u64.to_le_bytes());
        let config = Config { mem_mb: 32, cols: 80, rows: 24, args: vec![], env: vec![], lenient: false, tty: 0 };
        Emu::boot(&elf, config, Memory).unwrap_or_else(|e| panic!("{e}"))
    }

    fn call(emu: &mut Emu<Memory>, nr: u64, a: &[u64]) -> i64 {
        let mut all = [0; 6];
        all[..a.len()].copy_from_slice(a);
        match emu.sys(nr, all) {
            Sys::Ret(value) => value,
            _ => panic!("call {nr} did not return"),
        }
    }

    const TEXT: u64 = 0x40_0200;
    const OTHER: u64 = 0x40_0300;
    const DATA: u64 = 0x40_0400;

    fn put(emu: &mut Emu<Memory>, at: u64, text: &str) -> u64 {
        let bytes = emu.m.bytes(at, text.len() as u64 + 1).unwrap();
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        bytes[text.len()] = 0;
        at
    }

    #[test]
    fn reads_a_mounted_file_and_refuses_to_write_it() {
        let mut emu = guest();
        emu.files.mount("/lib/core.rti", 10, 5);
        let path = put(&mut emu, TEXT, "/lib/./x/../core.rti");
        assert_eq!(call(&mut emu, 257, &[AT_FDCWD as u64, path, 1]), EACCES);
        let fd = call(&mut emu, 257, &[AT_FDCWD as u64, path, 0]) as u64;
        assert_eq!(fd, 3);
        assert_eq!(call(&mut emu, 17, &[fd, DATA, 100, 3]), 2);
        assert_eq!(emu.m.bytes(DATA, 2).unwrap(), [13, 14]);
        assert_eq!(call(&mut emu, 17, &[fd, DATA, 100, 9]), 0);
        assert_eq!(call(&mut emu, 0, &[fd, DATA, 4]), 4);
        assert_eq!(call(&mut emu, 0, &[fd, DATA, 4]), 1);
        assert_eq!(call(&mut emu, 0, &[fd, DATA, 4]), 0);
        assert_eq!(call(&mut emu, 5, &[fd, DATA]), 0);
        assert_eq!(emu.m.ld64(DATA + 48), 5);
        assert_eq!(call(&mut emu, 3, &[fd]), 0);
        assert_eq!(call(&mut emu, 0, &[fd, DATA, 4]), EBADF);
    }

    #[test]
    fn writes_renames_and_exports_a_file() {
        let mut emu = guest();
        let (partial, done) = (put(&mut emu, TEXT, "/out.partial"), put(&mut emu, OTHER, "/out"));
        assert_eq!(call(&mut emu, 2, &[partial, 0]), ENOENT);
        let fd = call(&mut emu, 2, &[partial, 1 | O_CREAT | O_EXCL]) as u64;
        assert_eq!(call(&mut emu, 2, &[partial, 1 | O_CREAT | O_EXCL]), EEXIST);
        put(&mut emu, DATA, "abc");
        assert_eq!(call(&mut emu, 18, &[fd, DATA, 3, 2]), 3);
        assert_eq!(call(&mut emu, 1, &[fd, DATA, 1]), 1);
        assert_eq!(call(&mut emu, 316, &[0, partial, 0, done, 0]), 0);
        assert_eq!(emu.files.written("/out"), Some(&b"a\0abc"[..]));
        assert_eq!(emu.files.written("/out.partial"), None);
        assert_eq!(call(&mut emu, 332, &[AT_FDCWD as u64, partial, 0, 0, DATA]), ENOENT);
        assert_eq!(call(&mut emu, 332, &[AT_FDCWD as u64, done, 0, 0, DATA]), 0);
        assert_eq!(emu.m.ld64(DATA + 40), 5);
        assert_eq!(call(&mut emu, 87, &[done]), 0);
        assert_eq!(call(&mut emu, 87, &[done]), ENOENT);
    }

    #[test]
    fn dropped_pages_read_as_zero() {
        let mut emu = guest();
        let page = call(&mut emu, 9, &[0, 4096, 3, 0x22]) as u64;
        emu.m.st64(page, 99);
        assert_eq!(call(&mut emu, 28, &[page, 4096, MADV_DONTNEED]), 0);
        assert_eq!(emu.m.ld64(page), 0);
    }

    #[test]
    fn standard_streams_are_not_files() {
        let mut emu = guest();
        assert_eq!(call(&mut emu, 1, &[1, DATA, 3]), 3);
        assert_eq!(call(&mut emu, 8, &[1, 0, 0]), ESPIPE);
        assert_eq!(call(&mut emu, 5, &[1, DATA]), 0);
    }
}
