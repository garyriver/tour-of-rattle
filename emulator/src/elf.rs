use crate::machine::Machine;

pub struct Loaded {
    pub entry: u64,
    pub base: u64,
    pub phdr: u64,
    pub phnum: u64,
    pub phent: u64,
    pub end: u64,
    pub exec: Vec<(u64, u64)>,
}

fn rd16(b: &[u8], o: usize) -> u64 {
    u16::from_le_bytes([b[o], b[o + 1]]) as u64
}
fn rd32(b: &[u8], o: usize) -> u64 {
    u32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) as u64
}
fn rd64(b: &[u8], o: usize) -> u64 {
    u64::from_le_bytes(b[o..o + 8].try_into().unwrap())
}

pub fn load(m: &mut Machine, elf: &[u8], pie_base: u64) -> Result<Loaded, String> {
    if elf.len() < 64 || &elf[0..4] != b"\x7fELF" {
        return Err("not an ELF file".into());
    }
    if elf[4] != 2 || elf[5] != 1 {
        return Err("not a 64-bit little-endian ELF".into());
    }
    let etype = rd16(elf, 16);
    let machine = rd16(elf, 18);
    if machine != 62 {
        return Err(format!("ELF machine {} is not x86-64", machine));
    }
    if etype != 2 && etype != 3 {
        return Err(format!("ELF type {} is not an executable", etype));
    }
    let entry = rd64(elf, 24);
    let phoff = rd64(elf, 32) as usize;
    let phent = rd16(elf, 54) as usize;
    let phnum = rd16(elf, 56) as usize;
    if phent < 56 || phoff + phent * phnum > elf.len() {
        return Err("program headers out of range".into());
    }
    let base = if etype == 3 { pie_base } else { 0 };
    let mut end = 0u64;
    let mut phdr_addr = 0u64;
    let mut exec = Vec::new();
    for k in 0..phnum {
        let o = phoff + k * phent;
        let ptype = rd32(elf, o);
        if ptype == 3 {
            return Err("dynamically linked executable (has PT_INTERP); only static executables run here".into());
        }
    }
    for k in 0..phnum {
        let o = phoff + k * phent;
        let ptype = rd32(elf, o);
        let flags = rd32(elf, o + 4);
        let off = rd64(elf, o + 8);
        let vaddr = rd64(elf, o + 16);
        let filesz = rd64(elf, o + 32);
        let memsz = rd64(elf, o + 40);
        if ptype == 6 {
            phdr_addr = base + vaddr;
        }
        if ptype != 1 {
            continue;
        }
        let addr = base.wrapping_add(vaddr);
        if off.checked_add(filesz).map_or(true, |e| e > elf.len() as u64) || filesz > memsz {
            return Err("segment outside the file".into());
        }
        let dst = match m.bytes(addr, memsz) {
            Some(d) => d,
            None => {
                return Err(format!(
                    "segment at {:#x}..{:#x} does not fit the {} MiB guest memory",
                    addr,
                    addr.wrapping_add(memsz),
                    m.size >> 20
                ))
            }
        };
        dst[..filesz as usize].copy_from_slice(&elf[off as usize..(off + filesz) as usize]);
        if phdr_addr == 0 && off <= phoff as u64 && (phoff as u64) < off + filesz {
            phdr_addr = addr + (phoff as u64 - off);
        }
        if flags & 1 != 0 {
            exec.push((addr, addr + memsz));
        }
        end = end.max(addr + memsz);
    }
    if end == 0 {
        return Err("no loadable segments".into());
    }
    Ok(Loaded {
        entry: base.wrapping_add(entry),
        base,
        phdr: phdr_addr,
        phnum: phnum as u64,
        phent: phent as u64,
        end,
        exec,
    })
}
