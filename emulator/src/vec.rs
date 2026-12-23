use crate::lanes::*;
use crate::machine::*;

#[inline(always)]
fn lane_fn(i: &Inst) -> LaneFn {
    unsafe { core::mem::transmute::<usize, LaneFn>(i.aux) }
}
#[inline(always)]
fn vr(m: &Machine, r: u8) -> [X; 2] {
    unsafe { *m.cpu.v.get_unchecked((r & 15) as usize) }
}
#[inline(always)]
fn vset(m: &mut Machine, r: u8, v: [X; 2]) {
    unsafe { *m.cpu.v.get_unchecked_mut((r & 15) as usize) = v }
}
#[inline(always)]
fn lo(m: &Machine, r: u8) -> X {
    unsafe { m.cpu.v.get_unchecked((r & 15) as usize)[0] }
}
#[inline(always)]
fn set_lo(m: &mut Machine, i: &Inst, r: u8, v: X) {
    unsafe {
        let d = m.cpu.v.get_unchecked_mut((r & 15) as usize);
        d[0] = v;
        if i.vex() {
            d[1] = X::Z;
        }
    }
}
#[inline(always)]
fn src(m: &mut Machine, i: &Inst) -> [X; 2] {
    if i.mem() {
        let a = m.ea(i);
        let l = m.ldx(a);
        let h = if i.l() { m.ldx(a.wrapping_add(16)) } else { X::Z };
        [l, h]
    } else {
        vr(m, i.rm)
    }
}
#[inline(always)]
fn src_lo(m: &mut Machine, i: &Inst) -> X {
    if i.mem() {
        let a = m.ea(i);
        m.ldx(a)
    } else {
        lo(m, i.rm)
    }
}
#[inline(always)]
fn src32(m: &mut Machine, i: &Inst) -> u32 {
    if i.mem() {
        let a = m.ea(i);
        m.ld32(a) as u32
    } else {
        unsafe { lo(m, i.rm).d[0] }
    }
}
#[inline(always)]
fn src64(m: &mut Machine, i: &Inst) -> u64 {
    if i.mem() {
        let a = m.ea(i);
        m.ld64(a)
    } else {
        unsafe { lo(m, i.rm).q[0] }
    }
}

pub fn v_bin(m: &mut Machine, i: &Inst) {
    let op = lane_fn(i);
    let a = vr(m, i.vvvv);
    let b = src(m, i);
    let imm = i.imm as u8;
    let r0 = op(a[0], b[0], imm);
    if i.l() {
        let r1 = op(a[1], b[1], imm >> i.op);
        vset(m, i.reg, [r0, r1]);
    } else {
        set_lo(m, i, i.reg, r0);
    }
}

pub fn v_shift_imm(m: &mut Machine, i: &Inst) {
    let op = lane_fn(i);
    let a = vr(m, i.rm);
    let imm = i.imm as u8;
    let r0 = op(a[0], X::Z, imm);
    if i.l() {
        let r1 = op(a[1], X::Z, imm);
        vset(m, i.reg, [r0, r1]);
    } else {
        set_lo(m, i, i.reg, r0);
    }
}

pub fn v_shift_x(m: &mut Machine, i: &Inst) {
    let op = lane_fn(i);
    let a = vr(m, i.vvvv);
    let c = unsafe { src_lo(m, i).q[0] }.min(255) as u8;
    let r0 = op(a[0], X::Z, c);
    if i.l() {
        let r1 = op(a[1], X::Z, c);
        vset(m, i.reg, [r0, r1]);
    } else {
        set_lo(m, i, i.reg, r0);
    }
}

pub fn v_load(m: &mut Machine, i: &Inst) {
    if i.l() {
        let s = src(m, i);
        vset(m, i.reg, s);
    } else {
        let s = src_lo(m, i);
        set_lo(m, i, i.reg, s);
    }
}
pub fn v_store(m: &mut Machine, i: &Inst) {
    let s = vr(m, i.reg);
    if i.mem() {
        let a = m.ea(i);
        m.stx(a, s[0]);
        if i.l() {
            m.stx(a.wrapping_add(16), s[1]);
        }
    } else if i.l() {
        vset(m, i.rm, s);
    } else {
        set_lo(m, i, i.rm, s[0]);
    }
}

pub fn movs_load<const W: usize>(m: &mut Machine, i: &Inst) {
    if i.mem() {
        let a = m.ea(i);
        let v = if W == 4 { m.ld32(a) } else { m.ld64(a) };
        unsafe {
            let d = m.cpu.v.get_unchecked_mut((i.reg & 15) as usize);
            d[0] = X { q: [v, 0] };
            if i.vex() {
                d[1] = X::Z;
            }
        }
    } else {
        let s = lo(m, i.rm);
        let mut r = lo(m, i.vvvv);
        unsafe {
            if W == 4 {
                r.d[0] = s.d[0];
            } else {
                r.q[0] = s.q[0];
            }
        }
        set_lo(m, i, i.reg, r);
    }
}
pub fn movs_store<const W: usize>(m: &mut Machine, i: &Inst) {
    let s = lo(m, i.reg);
    if i.mem() {
        let a = m.ea(i);
        unsafe {
            if W == 4 {
                m.st32(a, s.d[0] as u64);
            } else {
                m.st64(a, s.q[0]);
            }
        }
    } else {
        let mut r = lo(m, i.vvvv);
        unsafe {
            if W == 4 {
                r.d[0] = s.d[0];
            } else {
                r.q[0] = s.q[0];
            }
        }
        set_lo(m, i, i.rm, r);
    }
}

pub fn movlp_load(m: &mut Machine, i: &Inst) {
    let mut r = lo(m, i.vvvv);
    unsafe {
        if i.mem() {
            let a = m.ea(i);
            r.q[0] = m.ld64(a);
        } else {
            let s = lo(m, i.rm);
            r.q[0] = s.q[1];
        }
    }
    set_lo(m, i, i.reg, r);
}
pub fn movhp_load(m: &mut Machine, i: &Inst) {
    let mut r = lo(m, i.vvvv);
    unsafe {
        if i.mem() {
            let a = m.ea(i);
            r.q[1] = m.ld64(a);
        } else {
            let s = lo(m, i.rm);
            r.q[1] = s.q[0];
        }
    }
    set_lo(m, i, i.reg, r);
}
pub fn movlp_store(m: &mut Machine, i: &Inst) {
    let a = m.ea(i);
    let v = unsafe { lo(m, i.reg).q[0] };
    m.st64(a, v);
}
pub fn movhp_store(m: &mut Machine, i: &Inst) {
    let a = m.ea(i);
    let v = unsafe { lo(m, i.reg).q[1] };
    m.st64(a, v);
}
pub fn movddup128(m: &mut Machine, i: &Inst) {
    let v = src64(m, i);
    set_lo(m, i, i.reg, X { q: [v, v] });
}
pub fn movq_load(m: &mut Machine, i: &Inst) {
    let v = src64(m, i);
    set_lo(m, i, i.reg, X { q: [v, 0] });
}
pub fn movq_store(m: &mut Machine, i: &Inst) {
    let v = unsafe { lo(m, i.reg).q[0] };
    if i.mem() {
        let a = m.ea(i);
        m.st64(a, v);
    } else {
        set_lo(m, i, i.rm, X { q: [v, 0] });
    }
}
pub fn movd_to_x(m: &mut Machine, i: &Inst) {
    let v = if i.w() { rm_rd::<B8>(m, i) } else { rm_rd::<B4>(m, i) };
    set_lo(m, i, i.reg, X { q: [v, 0] });
}
pub fn movd_from_x(m: &mut Machine, i: &Inst) {
    let v = unsafe { lo(m, i.reg).q[0] };
    if i.w() {
        rm_wr::<B8>(m, i, v);
    } else {
        rm_wr::<B4>(m, i, v);
    }
}
pub fn movmskps(m: &mut Machine, i: &Inst) {
    let s = vr(m, i.rm);
    let mut r = 0u64;
    let n = if i.l() { 2 } else { 1 };
    unsafe {
        for h in 0..n {
            for k in 0..4 {
                r |= ((s[h].d[k] >> 31) as u64) << (h * 4 + k);
            }
        }
    }
    m.set(i.reg, r);
}
pub fn movmskpd(m: &mut Machine, i: &Inst) {
    let s = vr(m, i.rm);
    let mut r = 0u64;
    let n = if i.l() { 2 } else { 1 };
    unsafe {
        for h in 0..n {
            for k in 0..2 {
                r |= (s[h].q[k] >> 63) << (h * 2 + k);
            }
        }
    }
    m.set(i.reg, r);
}
pub fn pmovmskb(m: &mut Machine, i: &Inst) {
    let s = vr(m, i.rm);
    let mut r = 0u64;
    let n = if i.l() { 2 } else { 1 };
    unsafe {
        for h in 0..n {
            for k in 0..16 {
                r |= ((s[h].b[k] >> 7) as u64) << (h * 16 + k);
            }
        }
    }
    m.set(i.reg, r);
}

pub trait FOp {
    fn s(a: f32, b: f32) -> f32;
    fn d(a: f64, b: f64) -> f64;
}
macro_rules! fop {
    ($n:ident, $f:ident) => {
        pub struct $n;
        impl FOp for $n {
            #[inline(always)]
            fn s(a: f32, b: f32) -> f32 {
                s::$f(a, b)
            }
            #[inline(always)]
            fn d(a: f64, b: f64) -> f64 {
                dd::$f(a, b)
            }
        }
    };
}
fop!(FAdd, add);
fop!(FSub, sub);
fop!(FMul, mul);
fop!(FDiv, div);
fop!(FMin, min);
fop!(FMax, max);
fop!(FSqrt, sqrt);

pub struct FRcp;
impl FOp for FRcp {
    fn s(_a: f32, b: f32) -> f32 {
        s::div(1.0, b)
    }
    fn d(_a: f64, b: f64) -> f64 {
        dd::div(1.0, b)
    }
}
pub struct FRsqrt;
impl FOp for FRsqrt {
    fn s(_a: f32, b: f32) -> f32 {
        s::div(1.0, s::sqrt(0.0, b))
    }
    fn d(_a: f64, b: f64) -> f64 {
        dd::div(1.0, dd::sqrt(0.0, b))
    }
}

pub fn ss_bin<O: FOp>(m: &mut Machine, i: &Inst) {
    let b = f32::from_bits(src32(m, i));
    let mut r = lo(m, i.vvvv);
    unsafe {
        r.f[0] = O::s(r.f[0], b);
    }
    set_lo(m, i, i.reg, r);
}
pub fn sd_bin<O: FOp>(m: &mut Machine, i: &Inst) {
    let b = f64::from_bits(src64(m, i));
    let mut r = lo(m, i.vvvv);
    unsafe {
        r.g[0] = O::d(r.g[0], b);
    }
    set_lo(m, i, i.reg, r);
}
pub fn cmpss(m: &mut Machine, i: &Inst) {
    let b = f32::from_bits(src32(m, i));
    let mut r = lo(m, i.vvvv);
    unsafe {
        r.d[0] = if fcmp(i.imm as u8, r.f[0], b) { u32::MAX } else { 0 };
    }
    set_lo(m, i, i.reg, r);
}
pub fn cmpsd(m: &mut Machine, i: &Inst) {
    let b = f64::from_bits(src64(m, i));
    let mut r = lo(m, i.vvvv);
    unsafe {
        r.q[0] = if fcmp(i.imm as u8, r.g[0], b) { u64::MAX } else { 0 };
    }
    set_lo(m, i, i.reg, r);
}
pub fn roundss(m: &mut Machine, i: &Inst) {
    let b = f32::from_bits(src32(m, i));
    let mut r = lo(m, i.vvvv);
    let mode = if i.imm & 4 != 0 { 0 } else { i.imm as u8 & 3 };
    unsafe { r.f[0] = round32(b, mode); }
    set_lo(m, i, i.reg, r);
}
pub fn roundsd(m: &mut Machine, i: &Inst) {
    let b = f64::from_bits(src64(m, i));
    let mut r = lo(m, i.vvvv);
    let mode = if i.imm & 4 != 0 { 0 } else { i.imm as u8 & 3 };
    unsafe { r.g[0] = round64(b, mode); }
    set_lo(m, i, i.reg, r);
}
pub fn cvtss2sd(m: &mut Machine, i: &Inst) {
    let b = f32::from_bits(src32(m, i));
    let mut r = lo(m, i.vvvv);
    unsafe { r.g[0] = f32_f64(b); }
    set_lo(m, i, i.reg, r);
}
pub fn cvtsd2ss(m: &mut Machine, i: &Inst) {
    let b = f64::from_bits(src64(m, i));
    let mut r = lo(m, i.vvvv);
    unsafe { r.f[0] = f64_f32(b); }
    set_lo(m, i, i.reg, r);
}
pub fn cvtsi2ss(m: &mut Machine, i: &Inst) {
    let v = if i.w() { rm_rd::<B8>(m, i) as i64 as f32 } else { rm_rd::<B4>(m, i) as i32 as f32 };
    let mut r = lo(m, i.vvvv);
    unsafe { r.f[0] = v; }
    set_lo(m, i, i.reg, r);
}
pub fn cvtsi2sd(m: &mut Machine, i: &Inst) {
    let v = if i.w() { rm_rd::<B8>(m, i) as i64 as f64 } else { rm_rd::<B4>(m, i) as i32 as f64 };
    let mut r = lo(m, i.vvvv);
    unsafe { r.g[0] = v; }
    set_lo(m, i, i.reg, r);
}
pub fn cvtss2si(m: &mut Machine, i: &Inst) {
    let b = f32::from_bits(src32(m, i));
    let b = if i.op != 0 { b } else { b.round_ties_even() };
    if i.w() {
        m.set(i.reg, f32_i64(b) as u64);
    } else {
        m.set(i.reg, f32_i32(b) as u32 as u64);
    }
}
pub fn cvtsd2si(m: &mut Machine, i: &Inst) {
    let b = f64::from_bits(src64(m, i));
    let b = if i.op != 0 { b } else { b.round_ties_even() };
    if i.w() {
        m.set(i.reg, f64_i64(b) as u64);
    } else {
        m.set(i.reg, f64_i32(b) as u32 as u64);
    }
}
fn comi_flags<T: PartialOrd>(m: &mut Machine, a: T, b: T) {
    use core::cmp::Ordering::*;
    let f = match a.partial_cmp(&b) {
        None => ZF | PF | CF,
        Some(Less) => CF,
        Some(Equal) => ZF,
        Some(Greater) => 0,
    };
    m.set_eager(f);
}
pub fn comiss(m: &mut Machine, i: &Inst) {
    let b = f32::from_bits(src32(m, i));
    let a = unsafe { lo(m, i.reg).f[0] };
    comi_flags(m, a, b);
}
pub fn comisd(m: &mut Machine, i: &Inst) {
    let b = f64::from_bits(src64(m, i));
    let a = unsafe { lo(m, i.reg).g[0] };
    comi_flags(m, a, b);
}

pub fn cvtps2pd(m: &mut Machine, i: &Inst) {
    let s = if i.l() {
        src_lo(m, i)
    } else {
        X { q: [src64(m, i), 0] }
    };
    unsafe {
        let r0 = X { g: [f32_f64(s.f[0]), f32_f64(s.f[1])] };
        if i.l() {
            let r1 = X { g: [f32_f64(s.f[2]), f32_f64(s.f[3])] };
            vset(m, i.reg, [r0, r1]);
        } else {
            set_lo(m, i, i.reg, r0);
        }
    }
}
pub fn cvtdq2pd(m: &mut Machine, i: &Inst) {
    let s = if i.l() {
        src_lo(m, i)
    } else {
        X { q: [src64(m, i), 0] }
    };
    unsafe {
        let r0 = X { g: [s.sd[0] as f64, s.sd[1] as f64] };
        if i.l() {
            let r1 = X { g: [s.sd[2] as f64, s.sd[3] as f64] };
            vset(m, i.reg, [r0, r1]);
        } else {
            set_lo(m, i, i.reg, r0);
        }
    }
}
pub fn cvtpd2x(m: &mut Machine, i: &Inst) {
    let s = src(m, i);
    let mut r = X::Z;
    let n = if i.l() { 4 } else { 2 };
    unsafe {
        for k in 0..n {
            let v = s[k / 2].g[k % 2];
            match i.op {
                0 => r.f[k] = f64_f32(v),
                1 => r.sd[k] = f64_i32(v.round_ties_even()),
                _ => r.sd[k] = f64_i32(v),
            }
        }
    }
    vset(m, i.reg, [r, if i.vex() { X::Z } else { vr(m, i.reg)[1] }]);
}

pub fn pmovx(m: &mut Machine, i: &Inst) {
    let (sb, db): (usize, usize) = match i.op {
        0 => (1, 2),
        1 => (1, 4),
        2 => (1, 8),
        3 => (2, 4),
        4 => (2, 8),
        _ => (4, 8),
    };
    let total = if i.l() { 32 } else { 16 };
    let n = total / db;
    let mut buf = [0u8; 16];
    if i.mem() {
        let a = m.ea(i);
        match m.bytes(a, (n * sb) as u64) {
            Some(s) => buf[..n * sb].copy_from_slice(s),
            None => {
                m.fault(a);
                return;
            }
        }
    } else {
        buf = unsafe { lo(m, i.rm).b };
    }
    let mut out = [0u8; 32];
    for k in 0..n {
        let mut v: u64 = 0;
        for j in 0..sb {
            v |= (buf[k * sb + j] as u64) << (8 * j);
        }
        if i.x != 0 {
            let sh = 64 - 8 * sb as u32;
            v = (((v << sh) as i64) >> sh) as u64;
        }
        for j in 0..db {
            out[k * db + j] = (v >> (8 * j)) as u8;
        }
    }
    let mut r = [X::Z; 2];
    unsafe {
        r[0].b.copy_from_slice(&out[..16]);
        r[1].b.copy_from_slice(&out[16..]);
    }
    if i.l() {
        vset(m, i.reg, r);
    } else {
        set_lo(m, i, i.reg, r[0]);
    }
}

pub fn blendv(m: &mut Machine, i: &Inst) {
    let a = vr(m, i.vvvv);
    let b = src(m, i);
    let k = vr(m, i.x);
    let mut r = [X::Z; 2];
    let n = if i.l() { 2 } else { 1 };
    unsafe {
        for h in 0..n {
            match i.op {
                0 => {
                    for e in 0..16 {
                        r[h].b[e] = if k[h].b[e] & 0x80 != 0 { b[h].b[e] } else { a[h].b[e] };
                    }
                }
                1 => {
                    for e in 0..4 {
                        r[h].d[e] = if k[h].d[e] >> 31 != 0 { b[h].d[e] } else { a[h].d[e] };
                    }
                }
                _ => {
                    for e in 0..2 {
                        r[h].q[e] = if k[h].q[e] >> 63 != 0 { b[h].q[e] } else { a[h].q[e] };
                    }
                }
            }
        }
    }
    if i.l() {
        vset(m, i.reg, r);
    } else {
        set_lo(m, i, i.reg, r[0]);
    }
}

pub fn ptest(m: &mut Machine, i: &Inst) {
    let a = vr(m, i.reg);
    let b = src(m, i);
    let n = if i.l() { 2 } else { 1 };
    let mask: u64 = match i.op {
        0 => u64::MAX,
        1 => 0x8000_0000_8000_0000,
        _ => 0x8000_0000_0000_0000,
    };
    let mut z = 0u64;
    let mut c = 0u64;
    unsafe {
        for h in 0..n {
            for e in 0..2 {
                z |= a[h].q[e] & b[h].q[e] & mask;
                c |= !a[h].q[e] & b[h].q[e] & mask;
            }
        }
    }
    m.set_eager(if z == 0 { ZF } else { 0 } | if c == 0 { CF } else { 0 });
}

pub fn pextr(m: &mut Machine, i: &Inst) {
    let s = lo(m, i.reg);
    let imm = i.imm as usize;
    unsafe {
        match i.op {
            1 => {
                let v = s.b[imm & 15] as u64;
                if i.mem() {
                    let a = m.ea(i);
                    m.st8(a, v)
                } else {
                    m.set(i.rm, v)
                }
            }
            2 => {
                let v = s.w[imm & 7] as u64;
                if i.mem() {
                    let a = m.ea(i);
                    m.st16(a, v)
                } else {
                    m.set(i.rm, v)
                }
            }
            4 => {
                let v = s.d[imm & 3] as u64;
                if i.mem() {
                    let a = m.ea(i);
                    m.st32(a, v)
                } else {
                    m.set(i.rm, v)
                }
            }
            _ => {
                let v = s.q[imm & 1];
                if i.mem() {
                    let a = m.ea(i);
                    m.st64(a, v)
                } else {
                    m.set(i.rm, v)
                }
            }
        }
    }
}
pub fn pextrw_r(m: &mut Machine, i: &Inst) {
    let s = lo(m, i.rm);
    let v = unsafe { s.w[(i.imm & 7) as usize] } as u64;
    m.set(i.reg, v);
}
pub fn pinsr(m: &mut Machine, i: &Inst) {
    let mut r = lo(m, i.vvvv);
    let imm = i.imm as usize;
    match i.op {
        1 => {
            let v = rm_rd::<B1>(m, i);
            unsafe { r.b[imm & 15] = v as u8; }
        }
        2 => {
            let v = if i.mem() {
                let a = m.ea(i);
                m.ld16(a)
            } else {
                m.r(i.rm)
            };
            unsafe { r.w[imm & 7] = v as u16; }
        }
        4 => {
            let v = rm_rd::<B4>(m, i);
            unsafe { r.d[imm & 3] = v as u32; }
        }
        _ => {
            let v = rm_rd::<B8>(m, i);
            unsafe { r.q[imm & 1] = v; }
        }
    }
    set_lo(m, i, i.reg, r);
}
pub fn insertps(m: &mut Machine, i: &Inst) {
    let imm = i.imm as u8;
    let v = if i.mem() {
        let a = m.ea(i);
        m.ld32(a) as u32
    } else {
        unsafe { lo(m, i.rm).d[(imm >> 6) as usize] }
    };
    let mut r = lo(m, i.vvvv);
    unsafe {
        r.d[((imm >> 4) & 3) as usize] = v;
        for k in 0..4 {
            if (imm >> k) & 1 != 0 {
                r.d[k] = 0;
            }
        }
    }
    set_lo(m, i, i.reg, r);
}

pub fn vzero(m: &mut Machine, i: &Inst) {
    for k in 0..16 {
        m.cpu.v[k][1] = X::Z;
        if i.l() {
            m.cpu.v[k][0] = X::Z;
        }
    }
}
pub fn vbroadcast(m: &mut Machine, i: &Inst) {
    let r = unsafe {
        match i.op {
            1 => {
                let v = if i.mem() {
                    let a = m.ea(i);
                    m.ld8(a) as u8
                } else {
                    lo(m, i.rm).b[0]
                };
                X { b: [v; 16] }
            }
            2 => {
                let v = if i.mem() {
                    let a = m.ea(i);
                    m.ld16(a) as u16
                } else {
                    lo(m, i.rm).w[0]
                };
                X { w: [v; 8] }
            }
            4 => X { d: [src32(m, i); 4] },
            8 => X { q: [src64(m, i); 2] },
            _ => src_lo(m, i),
        }
    };
    if i.l() {
        vset(m, i.reg, [r, r]);
    } else {
        set_lo(m, i, i.reg, r);
    }
}
pub fn vextract128(m: &mut Machine, i: &Inst) {
    let s = vr(m, i.reg)[(i.imm & 1) as usize];
    if i.mem() {
        let a = m.ea(i);
        m.stx(a, s);
    } else {
        vset(m, i.rm, [s, X::Z]);
    }
}
pub fn vinsert128(m: &mut Machine, i: &Inst) {
    let s = src_lo(m, i);
    let mut r = vr(m, i.vvvv);
    r[(i.imm & 1) as usize] = s;
    vset(m, i.reg, r);
}
pub fn vperm2x128(m: &mut Machine, i: &Inst) {
    let a = vr(m, i.vvvv);
    let b = src(m, i);
    let imm = i.imm as u8;
    let pick = |s: u8| -> X {
        if s & 8 != 0 {
            X::Z
        } else {
            match s & 3 {
                0 => a[0],
                1 => a[1],
                2 => b[0],
                _ => b[1],
            }
        }
    };
    vset(m, i.reg, [pick(imm), pick(imm >> 4)]);
}
pub fn vpermq(m: &mut Machine, i: &Inst) {
    let s = src(m, i);
    let imm = i.imm as usize;
    let g = |k: usize| unsafe { s[(k >> 1) & 1].q[k & 1] };
    vset(m, i.reg, [X { q: [g(imm & 3), g((imm >> 2) & 3)] }, X { q: [g((imm >> 4) & 3), g((imm >> 6) & 3)] }]);
}
pub fn vpermd(m: &mut Machine, i: &Inst) {
    let idx = vr(m, i.vvvv);
    let s = src(m, i);
    let mut r = [X::Z; 2];
    unsafe {
        for k in 0..8 {
            let j = (idx[k / 4].d[k % 4] & 7) as usize;
            r[k / 4].d[k % 4] = s[j / 4].d[j % 4];
        }
    }
    vset(m, i.reg, r);
}

pub fn fma(m: &mut Machine, i: &Inst) {
    let op = i.op;
    let form = op >> 4;
    let kind = op & 15;
    let scalar = kind >= 8 && kind & 1 != 0;
    let (neg_mul, neg_add, alt) = match kind {
        6 => (false, false, 1),
        7 => (false, false, 2),
        8 | 9 => (false, false, 0),
        10 | 11 => (false, true, 0),
        12 | 13 => (true, false, 0),
        _ => (true, true, 0),
    };
    let x1 = vr(m, i.reg);
    let x2 = vr(m, i.vvvv);
    let x3 = if scalar {
        if i.w() {
            [X { q: [src64(m, i), 0] }, X::Z]
        } else {
            [X { d: [src32(m, i), 0, 0, 0] }, X::Z]
        }
    } else {
        src(m, i)
    };
    let (a, b, c) = match form {
        9 => (x1, x3, x2),
        10 => (x2, x1, x3),
        _ => (x2, x3, x1),
    };
    let mut r = [X::Z; 2];
    let lanes = if i.l() && !scalar { 2 } else { 1 };
    unsafe {
        if i.w() {
            let n = if scalar { 1 } else { 2 };
            for h in 0..lanes {
                for k in 0..n {
                    let na = match alt {
                        1 => neg_add ^ (k % 2 == 0),
                        2 => neg_add ^ (k % 2 == 1),
                        _ => neg_add,
                    };
                    r[h].g[k] = dd::fma(a[h].g[k], b[h].g[k], c[h].g[k], neg_mul, na);
                }
            }
            if scalar {
                r[0].q[1] = x1[0].q[1];
            }
        } else {
            let n = if scalar { 1 } else { 4 };
            for h in 0..lanes {
                for k in 0..n {
                    let na = match alt {
                        1 => neg_add ^ (k % 2 == 0),
                        2 => neg_add ^ (k % 2 == 1),
                        _ => neg_add,
                    };
                    r[h].f[k] = s::fma(a[h].f[k], b[h].f[k], c[h].f[k], neg_mul, na);
                }
            }
            if scalar {
                r[0].d[1] = x1[0].d[1];
                r[0].q[1] = x1[0].q[1];
            }
        }
    }
    vset(m, i.reg, r);
}
