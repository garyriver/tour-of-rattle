use crate::machine::*;

pub trait Alu {
    const STORE: bool;
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64;
}

pub struct Add;
pub struct Or;
pub struct Adc;
pub struct Sbb;
pub struct And;
pub struct Sub;
pub struct Xor;
pub struct Cmp;
pub struct Test;

impl Alu for Add {
    const STORE: bool = true;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let r = S::tr(a.wrapping_add(b));
        m.set_fl(FOP_ADD, S::SH, a, b, r);
        r
    }
}
impl Alu for Sub {
    const STORE: bool = true;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let r = S::tr(a.wrapping_sub(b));
        m.set_fl(FOP_SUB, S::SH, a, b, r);
        r
    }
}
impl Alu for Cmp {
    const STORE: bool = false;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let r = S::tr(a.wrapping_sub(b));
        m.set_fl(FOP_SUB, S::SH, a, b, r);
        r
    }
}
impl Alu for Or {
    const STORE: bool = true;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let r = a | b;
        m.set_fl(FOP_LOGIC, S::SH, 0, 0, r);
        r
    }
}
impl Alu for And {
    const STORE: bool = true;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let r = a & b;
        m.set_fl(FOP_LOGIC, S::SH, 0, 0, r);
        r
    }
}
impl Alu for Test {
    const STORE: bool = false;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let r = a & b;
        m.set_fl(FOP_LOGIC, S::SH, 0, 0, r);
        r
    }
}
impl Alu for Xor {
    const STORE: bool = true;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let r = a ^ b;
        m.set_fl(FOP_LOGIC, S::SH, 0, 0, r);
        r
    }
}
impl Alu for Adc {
    const STORE: bool = true;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let c = m.cf() as u64;
        let t = a as u128 + b as u128 + c as u128;
        let r = S::tr(t as u64);
        let f = eager::<S>(
            (t >> S::BITS) & 1 != 0,
            (((a ^ r) & (b ^ r)) >> (S::BITS - 1)) & 1 != 0,
            (a ^ b ^ r) & 0x10 != 0,
            r,
        );
        m.set_eager(f);
        r
    }
}
impl Alu for Sbb {
    const STORE: bool = true;
    #[inline(always)]
    fn go<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
        let c = m.cf() as u64;
        let r = S::tr(a.wrapping_sub(b).wrapping_sub(c));
        let f = eager::<S>(
            (a as u128) < (b as u128 + c as u128),
            (((a ^ b) & (a ^ r)) >> (S::BITS - 1)) & 1 != 0,
            (a ^ b ^ r) & 0x10 != 0,
            r,
        );
        m.set_eager(f);
        r
    }
}

pub fn alu_rm_r<O: Alu, S: Sz>(m: &mut Machine, i: &Inst) {
    let b = S::rd(m, i.reg);
    if i.mem() {
        let ad = m.ea(i);
        let a = S::ld(m, ad);
        let r = O::go::<S>(m, a, b);
        if O::STORE {
            S::st(m, ad, r);
        }
    } else {
        let a = S::rd(m, i.rm);
        let r = O::go::<S>(m, a, b);
        if O::STORE {
            S::wr(m, i.rm, r);
        }
    }
}

pub fn alu_r_rm<O: Alu, S: Sz>(m: &mut Machine, i: &Inst) {
    let b = rm_rd::<S>(m, i);
    let a = S::rd(m, i.reg);
    let r = O::go::<S>(m, a, b);
    if O::STORE {
        S::wr(m, i.reg, r);
    }
}

pub fn alu_rm_i<O: Alu, S: Sz>(m: &mut Machine, i: &Inst) {
    let b = S::tr(i.imm as u64);
    if i.mem() {
        let ad = m.ea(i);
        let a = S::ld(m, ad);
        let r = O::go::<S>(m, a, b);
        if O::STORE {
            S::st(m, ad, r);
        }
    } else {
        let a = S::rd(m, i.rm);
        let r = O::go::<S>(m, a, b);
        if O::STORE {
            S::wr(m, i.rm, r);
        }
    }
}

pub fn nop(_m: &mut Machine, _i: &Inst) {}

pub fn mov_r_r<S: Sz>(m: &mut Machine, i: &Inst) {
    let v = S::rd(m, i.rm);
    S::wr(m, i.reg, v);
}
pub fn mov_r_m<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = m.ea(i);
    let v = S::ld(m, a);
    S::wr(m, i.reg, v);
}
pub fn mov_m_r<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = m.ea(i);
    let v = S::rd(m, i.reg);
    S::st(m, a, v);
}
pub fn mov_rm_i<S: Sz>(m: &mut Machine, i: &Inst) {
    rm_wr::<S>(m, i, i.imm as u64);
}
pub fn lea<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = m.ea_noseg(i);
    S::wr(m, i.reg, a);
}
pub fn movzx<S: Sz, D: Sz>(m: &mut Machine, i: &Inst) {
    let v = rm_rd::<S>(m, i);
    D::wr(m, i.reg, v);
}
pub fn movsx<S: Sz, D: Sz>(m: &mut Machine, i: &Inst) {
    let v = rm_rd::<S>(m, i);
    D::wr(m, i.reg, S::sx(v) as u64);
}
pub fn xchg<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = S::rd(m, i.reg);
    if i.mem() {
        let ad = m.ea(i);
        let a = S::ld(m, ad);
        S::st(m, ad, b);
        S::wr(m, i.reg, a);
    } else {
        let a = S::rd(m, i.rm);
        S::wr(m, i.rm, b);
        S::wr(m, i.reg, a);
    }
}
pub fn cmpxchg<S: Sz>(m: &mut Machine, i: &Inst) {
    let acc = S::rd(m, RAX);
    let src = S::rd(m, i.reg);
    if i.mem() {
        let ad = m.ea(i);
        let d = S::ld(m, ad);
        Cmp::go::<S>(m, acc, d);
        if acc == d {
            S::st(m, ad, src);
        } else {
            S::st(m, ad, d);
            S::wr(m, RAX, d);
        }
    } else {
        let d = S::rd(m, i.rm);
        Cmp::go::<S>(m, acc, d);
        if acc == d {
            S::wr(m, i.rm, src);
        } else {
            S::wr(m, RAX, d);
        }
    }
}
pub fn cmpxchg16b(m: &mut Machine, i: &Inst) {
    let ad = m.ea(i);
    let mut f = m.flags() & !ZF;
    if i.w() {
        let lo = m.ld64(ad);
        let hi = m.ld64(ad.wrapping_add(8));
        if lo == m.r(RAX) && hi == m.r(RDX) {
            let (b, c) = (m.r(RBX), m.r(RCX));
            m.st64(ad, b);
            m.st64(ad.wrapping_add(8), c);
            f |= ZF;
        } else {
            m.set(RAX, lo);
            m.set(RDX, hi);
        }
    } else {
        let lo = m.ld32(ad);
        let hi = m.ld32(ad.wrapping_add(4));
        if lo == m.r(RAX) & 0xffff_ffff && hi == m.r(RDX) & 0xffff_ffff {
            let (b, c) = (m.r(RBX), m.r(RCX));
            m.st32(ad, b);
            m.st32(ad.wrapping_add(4), c);
            f |= ZF;
        } else {
            m.set(RAX, lo);
            m.set(RDX, hi);
        }
    }
    m.set_eager(f);
}
pub fn xadd<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = S::rd(m, i.reg);
    if i.mem() {
        let ad = m.ea(i);
        let a = S::ld(m, ad);
        let r = Add::go::<S>(m, a, b);
        S::wr(m, i.reg, a);
        S::st(m, ad, r);
    } else {
        let a = S::rd(m, i.rm);
        let r = Add::go::<S>(m, a, b);
        S::wr(m, i.reg, a);
        S::wr(m, i.rm, r);
    }
}

pub fn push_r(m: &mut Machine, i: &Inst) {
    let v = m.r(i.rm);
    m.push(v);
}
pub fn push_i(m: &mut Machine, i: &Inst) {
    m.push(i.imm as u64);
}
pub fn push_rm(m: &mut Machine, i: &Inst) {
    let v = rm_rd::<B8>(m, i);
    m.push(v);
}
pub fn pop_r(m: &mut Machine, i: &Inst) {
    let v = m.pop();
    m.set(i.rm, v);
}
pub fn pop_rm(m: &mut Machine, i: &Inst) {
    let v = m.pop();
    rm_wr::<B8>(m, i, v);
}
pub fn push16_r(m: &mut Machine, i: &Inst) {
    let sp = m.r(RSP).wrapping_sub(2);
    let v = m.r(i.rm);
    m.st16(sp, v);
    m.set(RSP, sp);
}
pub fn pop16_r(m: &mut Machine, i: &Inst) {
    let sp = m.r(RSP);
    let v = m.ld16(sp);
    B2::wr(m, i.rm, v);
    m.set(RSP, sp.wrapping_add(2));
}
pub fn leave(m: &mut Machine, _i: &Inst) {
    let bp = m.r(RBP);
    m.set(RSP, bp);
    let v = m.pop();
    m.set(RBP, v);
}
pub fn pushf(m: &mut Machine, _i: &Inst) {
    let f = m.rflags();
    m.push(f);
}
pub fn popf(m: &mut Machine, _i: &Inst) {
    let v = m.pop();
    m.set_rflags(v);
}
pub fn sahf(m: &mut Machine, _i: &Inst) {
    let ah = (m.r(RAX) >> 8) & (SF | ZF | AF | PF | CF);
    let f = (m.flags() & OF) | ah;
    m.set_eager(f);
}
pub fn lahf(m: &mut Machine, _i: &Inst) {
    let f = (m.flags() & (SF | ZF | AF | PF | CF)) | 2;
    B1::wr(m, R_AH, f);
}
pub fn cmc(m: &mut Machine, _i: &Inst) {
    let f = m.flags() ^ CF;
    m.set_eager(f);
}
pub fn clc(m: &mut Machine, _i: &Inst) {
    let f = m.flags() & !CF;
    m.set_eager(f);
}
pub fn stc(m: &mut Machine, _i: &Inst) {
    let f = m.flags() | CF;
    m.set_eager(f);
}
pub fn cld(m: &mut Machine, _i: &Inst) {
    m.cpu.df = false;
}
pub fn std(m: &mut Machine, _i: &Inst) {
    m.cpu.df = true;
}

pub fn inc<S: Sz>(m: &mut Machine, i: &Inst) {
    let c = m.cf() as u64;
    if i.mem() {
        let ad = m.ea(i);
        let r = S::tr(S::ld(m, ad).wrapping_add(1));
        S::st(m, ad, r);
        m.set_fl(FOP_INC, S::SH, 0, 0, r);
    } else {
        let r = S::tr(S::rd(m, i.rm).wrapping_add(1));
        S::wr(m, i.rm, r);
        m.set_fl(FOP_INC, S::SH, 0, 0, r);
    }
    m.cpu.fe = c;
}
pub fn dec<S: Sz>(m: &mut Machine, i: &Inst) {
    let c = m.cf() as u64;
    if i.mem() {
        let ad = m.ea(i);
        let r = S::tr(S::ld(m, ad).wrapping_sub(1));
        S::st(m, ad, r);
        m.set_fl(FOP_DEC, S::SH, 0, 0, r);
    } else {
        let r = S::tr(S::rd(m, i.rm).wrapping_sub(1));
        S::wr(m, i.rm, r);
        m.set_fl(FOP_DEC, S::SH, 0, 0, r);
    }
    m.cpu.fe = c;
}
pub fn not<S: Sz>(m: &mut Machine, i: &Inst) {
    if i.mem() {
        let ad = m.ea(i);
        let r = S::tr(!S::ld(m, ad));
        S::st(m, ad, r);
    } else {
        let r = S::tr(!S::rd(m, i.rm));
        S::wr(m, i.rm, r);
    }
}
pub fn neg<S: Sz>(m: &mut Machine, i: &Inst) {
    if i.mem() {
        let ad = m.ea(i);
        let a = S::ld(m, ad);
        let r = Sub::go::<S>(m, 0, a);
        S::st(m, ad, r);
    } else {
        let a = S::rd(m, i.rm);
        let r = Sub::go::<S>(m, 0, a);
        S::wr(m, i.rm, r);
    }
}

#[inline(always)]
fn imul_core<S: Sz>(m: &mut Machine, a: u64, b: u64) -> u64 {
    let p = (S::sx(a) as i128) * (S::sx(b) as i128);
    let r = S::tr(p as u64);
    let o = p != S::sx(r) as i128;
    let f = eager::<S>(o, o, false, r);
    m.set_eager(f);
    r
}
pub fn imul_r_rm<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = rm_rd::<S>(m, i);
    let a = S::rd(m, i.reg);
    let r = imul_core::<S>(m, a, b);
    S::wr(m, i.reg, r);
}
pub fn imul_r_rm_i<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    let r = imul_core::<S>(m, a, S::tr(i.imm as u64));
    S::wr(m, i.reg, r);
}
pub fn mul<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = rm_rd::<S>(m, i);
    let a = S::rd(m, RAX);
    let p = (a as u128) * (b as u128);
    let lo = S::tr(p as u64);
    let hi = S::tr((p >> S::BITS) as u64);
    if S::BITS == 8 {
        B2::wr(m, RAX, p as u64);
    } else {
        S::wr(m, RAX, lo);
        S::wr(m, RDX, hi);
    }
    let f = eager::<S>(hi != 0, hi != 0, false, lo);
    m.set_eager(f);
}
pub fn imul1<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = rm_rd::<S>(m, i);
    let a = S::rd(m, RAX);
    let p = (S::sx(a) as i128) * (S::sx(b) as i128);
    let lo = S::tr(p as u64);
    let hi = S::tr((p >> S::BITS) as u64);
    if S::BITS == 8 {
        B2::wr(m, RAX, p as u64);
    } else {
        S::wr(m, RAX, lo);
        S::wr(m, RDX, hi);
    }
    let o = p != S::sx(lo) as i128;
    let f = eager::<S>(o, o, false, lo);
    m.set_eager(f);
}
pub fn div<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = rm_rd::<S>(m, i) as u128;
    let n = if S::BITS == 8 {
        (m.r(RAX) & 0xffff) as u128
    } else {
        ((S::rd(m, RDX) as u128) << S::BITS) | S::rd(m, RAX) as u128
    };
    if b == 0 {
        m.stop = STOP_DIVIDE;
        return;
    }
    let q = n / b;
    let r = n % b;
    if q >> S::BITS != 0 {
        m.stop = STOP_DIVIDE;
        return;
    }
    if S::BITS == 8 {
        B2::wr(m, RAX, ((r as u64) << 8) | q as u64);
    } else {
        S::wr(m, RAX, q as u64);
        S::wr(m, RDX, r as u64);
    }
}
pub fn idiv<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = S::sx(rm_rd::<S>(m, i)) as i128;
    let n = if S::BITS == 8 {
        m.r(RAX) as i16 as i128
    } else {
        ((S::sx(S::rd(m, RDX)) as i128) << S::BITS) | S::rd(m, RAX) as i128
    };
    if b == 0 {
        m.stop = STOP_DIVIDE;
        return;
    }
    let q = n.wrapping_div(b);
    let r = n.wrapping_rem(b);
    if q != S::sx(S::tr(q as u64)) as i128 {
        m.stop = STOP_DIVIDE;
        return;
    }
    if S::BITS == 8 {
        B2::wr(m, RAX, (((r as u64) & 0xff) << 8) | (q as u64 & 0xff));
    } else {
        S::wr(m, RAX, q as u64);
        S::wr(m, RDX, r as u64);
    }
}

#[inline(always)]
fn shift_core<S: Sz>(m: &mut Machine, op: u8, a: u64, count: u64) -> Option<u64> {
    let bits = S::BITS as u64;
    let c = count & if bits == 64 { 63 } else { 31 };
    if c == 0 {
        return None;
    }
    let top = bits - 1;
    let old = if op < 4 { m.flags() } else { 0 };
    let (r, cf, of) = match op {
        0 => {
            let k = c % bits;
            let r = if k == 0 { a } else { S::tr((a << k) | (a >> (bits - k))) };
            let cf = r & 1;
            (r, cf, ((r >> top) ^ cf) & 1)
        }
        1 => {
            let k = c % bits;
            let r = if k == 0 { a } else { S::tr((a >> k) | (a << (bits - k))) };
            (r, (r >> top) & 1, ((r >> top) ^ (r >> (top - 1))) & 1)
        }
        2 => {
            let k = c % (bits + 1);
            let wide = ((old & CF) as u128) << bits | a as u128;
            let w = if k == 0 {
                wide
            } else {
                ((wide << k) | (wide >> (bits + 1 - k))) & ((1u128 << (bits + 1)) - 1)
            };
            let r = S::tr(w as u64);
            let cf = ((w >> bits) & 1) as u64;
            (r, cf, ((r >> top) ^ cf) & 1)
        }
        3 => {
            let k = c % (bits + 1);
            let wide = ((old & CF) as u128) << bits | a as u128;
            let w = if k == 0 {
                wide
            } else {
                ((wide >> k) | (wide << (bits + 1 - k))) & ((1u128 << (bits + 1)) - 1)
            };
            let r = S::tr(w as u64);
            let cf = ((w >> bits) & 1) as u64;
            (r, cf, ((r >> top) ^ (r >> (top - 1))) & 1)
        }
        4 | 6 => {
            let r = if c >= bits { 0 } else { S::tr(a << c) };
            let cf = if c > bits { 0 } else { (a >> (bits - c)) & 1 };
            (r, cf, ((r >> top) ^ cf) & 1)
        }
        5 => {
            let r = if c >= bits { 0 } else { a >> c };
            let cf = if c > bits { 0 } else { (a >> (c - 1)) & 1 };
            (r, cf, (a >> top) & 1)
        }
        _ => {
            let s = S::sx(a);
            let r = S::tr((s >> c.min(63)) as u64);
            let cf = ((s >> (c - 1).min(63)) & 1) as u64;
            (r, cf, 0)
        }
    };
    if op < 4 {
        m.set_eager((old & !(CF | OF)) | cf | (of << 11));
    } else {
        m.set_res(S::SH, r, cf | (of << 11));
    }
    Some(r)
}

pub fn shift_rm<S: Sz>(m: &mut Machine, i: &Inst) {
    let count = if i.x != 0 { m.r(RCX) & 0xff } else { i.imm as u64 & 0xff };
    if i.mem() {
        let ad = m.ea(i);
        let a = S::ld(m, ad);
        if let Some(r) = shift_core::<S>(m, i.op, a, count) {
            S::st(m, ad, r);
        }
    } else {
        let a = S::rd(m, i.rm);
        match shift_core::<S>(m, i.op, a, count) {
            Some(r) => S::wr(m, i.rm, r),
            None => {
                if S::BITS == 32 {
                    S::wr(m, i.rm, a)
                }
            }
        }
    }
}

pub fn shld<S: Sz>(m: &mut Machine, i: &Inst) {
    let bits = S::BITS as u64;
    let count = (if i.x != 0 { m.r(RCX) } else { i.imm as u64 }) & if bits == 64 { 63 } else { 31 };
    let src = S::rd(m, i.reg);
    let ad = if i.mem() { m.ea(i) } else { 0 };
    let a = if i.mem() { S::ld(m, ad) } else { S::rd(m, i.rm) };
    if count == 0 || count > bits {
        if !i.mem() && bits == 32 {
            S::wr(m, i.rm, a);
        }
        return;
    }
    let r = if count == bits { src } else { S::tr((a << count) | (src >> (bits - count))) };
    let cf = (a >> (bits - count)) & 1;
    let of = ((r ^ a) >> (bits - 1)) & 1;
    let f = (m.flags() & AF) | eager::<S>(cf != 0, of != 0, false, r);
    m.set_eager(f);
    if i.mem() {
        S::st(m, ad, r)
    } else {
        S::wr(m, i.rm, r)
    }
}
pub fn shrd<S: Sz>(m: &mut Machine, i: &Inst) {
    let bits = S::BITS as u64;
    let count = (if i.x != 0 { m.r(RCX) } else { i.imm as u64 }) & if bits == 64 { 63 } else { 31 };
    let src = S::rd(m, i.reg);
    let ad = if i.mem() { m.ea(i) } else { 0 };
    let a = if i.mem() { S::ld(m, ad) } else { S::rd(m, i.rm) };
    if count == 0 || count > bits {
        if !i.mem() && bits == 32 {
            S::wr(m, i.rm, a);
        }
        return;
    }
    let r = if count == bits { src } else { S::tr((a >> count) | (src << (bits - count))) };
    let cf = (a >> (count - 1)) & 1;
    let of = ((r ^ a) >> (bits - 1)) & 1;
    let f = (m.flags() & AF) | eager::<S>(cf != 0, of != 0, false, r);
    m.set_eager(f);
    if i.mem() {
        S::st(m, ad, r)
    } else {
        S::wr(m, i.rm, r)
    }
}

pub fn bt<S: Sz>(m: &mut Machine, i: &Inst) {
    let bits = S::BITS as u64;
    let idx = if i.x != 0 { i.imm as u64 } else { S::rd(m, i.reg) };
    let bit = idx & (bits - 1);
    let (ad, a) = if i.mem() {
        let mut ad = m.ea(i);
        if i.x == 0 {
            let off = S::sx(idx) >> bits.trailing_zeros();
            ad = ad.wrapping_add((off as u64).wrapping_mul(S::BYTES));
        }
        (ad, S::ld(m, ad))
    } else {
        (0, S::rd(m, i.rm))
    };
    let f = (m.flags() & !CF) | ((a >> bit) & 1);
    m.set_eager(f);
    let r = match i.op {
        0 => return,
        1 => a | (1 << bit),
        2 => a & !(1 << bit),
        _ => a ^ (1 << bit),
    };
    if i.mem() {
        S::st(m, ad, r)
    } else {
        S::wr(m, i.rm, r)
    }
}

pub fn bsf<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    if a == 0 {
        let f = (m.flags() & !ARITH) | ZF | PF;
        m.set_eager(f);
    } else {
        let r = a.trailing_zeros() as u64;
        S::wr(m, i.reg, r);
        m.set_eager(parity(r));
    }
}
pub fn bsr<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    if a == 0 {
        let f = (m.flags() & !ARITH) | ZF | PF;
        m.set_eager(f);
    } else {
        let r = 63 - a.leading_zeros() as u64;
        S::wr(m, i.reg, r);
        m.set_eager(parity(r));
    }
}
pub fn tzcnt<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    let r = if a == 0 { S::BITS as u64 } else { a.trailing_zeros() as u64 };
    S::wr(m, i.reg, r);
    m.set_eager((a == 0) as u64 | if r == 0 { ZF } else { 0 });
}
pub fn lzcnt<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    let r = if a == 0 { S::BITS as u64 } else { (a << S::SH).leading_zeros() as u64 };
    S::wr(m, i.reg, r);
    m.set_eager((a == 0) as u64 | if r == 0 { ZF } else { 0 });
}
pub fn popcnt<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    S::wr(m, i.reg, a.count_ones() as u64);
    m.set_eager(if a == 0 { ZF } else { 0 });
}
pub fn bswap(m: &mut Machine, i: &Inst) {
    let v = m.r(i.rm);
    if i.w() {
        m.set(i.rm, v.swap_bytes());
    } else {
        m.set(i.rm, (v as u32).swap_bytes() as u64);
    }
}
pub fn movbe_load<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = m.ea(i);
    let v = S::ld(m, a);
    S::wr(m, i.reg, v.swap_bytes() >> S::SH);
}
pub fn movbe_store<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = m.ea(i);
    let v = S::rd(m, i.reg);
    S::st(m, a, v.swap_bytes() >> S::SH);
}
pub fn crc32<S: Sz>(m: &mut Machine, i: &Inst) {
    let v = rm_rd::<S>(m, i);
    let mut c = m.r(i.reg) as u32;
    for k in 0..S::BYTES {
        c ^= ((v >> (8 * k)) & 0xff) as u32;
        for _ in 0..8 {
            c = (c >> 1) ^ (0x82f63b78 & (0u32.wrapping_sub(c & 1)));
        }
    }
    m.set(i.reg, c as u64);
}

pub fn setcc<const CC: u8>(m: &mut Machine, i: &Inst) {
    let v = m.cond(CC) as u64;
    rm_wr::<B1>(m, i, v);
}
pub fn cmov<const CC: u8, S: Sz>(m: &mut Machine, i: &Inst) {
    let v = rm_rd::<S>(m, i);
    if m.cond(CC) {
        S::wr(m, i.reg, v);
    } else if S::BITS == 32 {
        let o = S::rd(m, i.reg);
        S::wr(m, i.reg, o);
    }
}
pub fn cbw(m: &mut Machine, i: &Inst) {
    let a = m.r(RAX);
    match i.op {
        2 => B2::wr(m, RAX, a as i8 as i64 as u64),
        4 => B4::wr(m, RAX, a as i16 as i64 as u64),
        _ => m.set(RAX, a as i32 as i64 as u64),
    }
}
pub fn cwd(m: &mut Machine, i: &Inst) {
    let a = m.r(RAX);
    match i.op {
        2 => B2::wr(m, RDX, ((a as i16) >> 15) as u64),
        4 => B4::wr(m, RDX, ((a as i32) >> 31) as u64),
        _ => m.set(RDX, ((a as i64) >> 63) as u64),
    }
}

pub fn jmp(m: &mut Machine, i: &Inst) {
    m.cpu.rip = i.imm as u64;
}
pub fn jcc<const CC: u8>(m: &mut Machine, i: &Inst) {
    if m.cond(CC) {
        m.cpu.rip = i.imm as u64;
    }
}
pub fn jmp_rm(m: &mut Machine, i: &Inst) {
    m.cpu.rip = rm_rd::<B8>(m, i);
}
pub fn call(m: &mut Machine, i: &Inst) {
    m.push(i.pc);
    m.cpu.rip = i.imm as u64;
}
pub fn call_rm(m: &mut Machine, i: &Inst) {
    let t = rm_rd::<B8>(m, i);
    m.push(i.pc);
    m.cpu.rip = t;
}
pub fn ret(m: &mut Machine, i: &Inst) {
    let t = m.pop();
    let sp = m.r(RSP).wrapping_add(i.imm as u64);
    m.set(RSP, sp);
    m.cpu.rip = t;
}
pub fn loopcc(m: &mut Machine, i: &Inst) {
    let c = m.r(RCX).wrapping_sub(1);
    m.set(RCX, c);
    let ok = match i.op {
        0 => m.flags() & ZF == 0,
        1 => m.flags() & ZF != 0,
        _ => true,
    };
    if c != 0 && ok {
        m.cpu.rip = i.imm as u64;
    }
}
pub fn jrcxz(m: &mut Machine, i: &Inst) {
    let c = if i.flags & F_A32 != 0 { m.r(RCX) & 0xffff_ffff } else { m.r(RCX) };
    if c == 0 {
        m.cpu.rip = i.imm as u64;
    }
}
pub fn syscall(m: &mut Machine, i: &Inst) {
    let f = m.rflags();
    m.set(RCX, i.pc);
    m.set(11, f);
    m.cpu.rip = i.pc;
    m.stop = STOP_SYSCALL;
}
pub fn unsupported(m: &mut Machine, _i: &Inst) {
    m.stop = STOP_UNSUPPORTED;
}
pub fn trap(m: &mut Machine, _i: &Inst) {
    m.stop = STOP_TRAP;
}

pub fn cpuid(m: &mut Machine, _i: &Inst) {
    let leaf = m.r(RAX) as u32;
    let sub = m.r(RCX) as u32;
    let (a, b, c, d): (u32, u32, u32, u32) = match leaf {
        0 => (7, 0x756e6547, 0x6c65746e, 0x49656e69),
        1 => (
            0x000306c3,
            0x00010800,
            (1 << 0) | (1 << 1) | (1 << 9) | (1 << 12) | (1 << 13) | (1 << 19) | (1 << 20) | (1 << 22) | (1 << 23) | (1 << 26) | (1 << 27) | (1 << 28),
            (1 << 0) | (1 << 4) | (1 << 8) | (1 << 11) | (1 << 15) | (1 << 19) | (1 << 23) | (1 << 24) | (1 << 25) | (1 << 26),
        ),
        7 if sub == 0 => (0, (1 << 3) | (1 << 5) | (1 << 8) | (1 << 9), 0, 0),
        0xd if sub == 0 => (7, 832, 832, 0),
        0x80000000 => (0x80000004, 0, 0, 0),
        0x80000001 => (0, 0, (1 << 0) | (1 << 5), (1 << 11) | (1 << 20) | (1 << 29)),
        0x80000002 => (0x2d666c65, 0x622d6e69, 0x73776f72, 0x65207265),
        0x80000003 => (0x616c756d, 0x20726f74, 0x20555043, 0x00000000),
        _ => (0, 0, 0, 0),
    };
    m.set(RAX, a as u64);
    m.set(RBX, b as u64);
    m.set(RCX, c as u64);
    m.set(RDX, d as u64);
}
pub fn rdtsc(m: &mut Machine, _i: &Inst) {
    m.tsc = m.tsc.wrapping_add(1000);
    let t = m.tsc;
    m.set(RAX, t & 0xffff_ffff);
    m.set(RDX, t >> 32);
}
pub fn xgetbv(m: &mut Machine, _i: &Inst) {
    m.set(RAX, 7);
    m.set(RDX, 0);
}
pub fn ldmxcsr(m: &mut Machine, i: &Inst) {
    let a = m.ea(i);
    let v = m.ld32(a) as u32;
    if v & 0x6040 != 0 {
        m.stop = STOP_MXCSR;
        m.stop_addr = v as u64;
        return;
    }
    m.cpu.mxcsr = v;
}
pub fn stmxcsr(m: &mut Machine, i: &Inst) {
    let a = m.ea(i);
    let v = m.cpu.mxcsr as u64;
    m.st32(a, v);
}

#[inline(always)]
fn rep_count(m: &Machine, i: &Inst) -> u64 {
    if i.flags & (F_REP | F_REPNE) == 0 {
        1
    } else if i.flags & F_A32 != 0 {
        m.r(RCX) & 0xffff_ffff
    } else {
        m.r(RCX)
    }
}
#[inline(always)]
fn rep_done(m: &mut Machine, i: &Inst, left: u64) {
    if i.flags & (F_REP | F_REPNE) != 0 {
        if i.flags & F_A32 != 0 {
            B4::wr(m, RCX, left);
        } else {
            m.set(RCX, left);
        }
    }
}
#[inline(always)]
fn sidx(m: &Machine, i: &Inst, r: u8) -> u64 {
    if i.flags & F_A32 != 0 {
        m.r(r) & 0xffff_ffff
    } else {
        m.r(r)
    }
}
#[inline(always)]
fn set_sidx(m: &mut Machine, i: &Inst, r: u8, v: u64) {
    if i.flags & F_A32 != 0 {
        B4::wr(m, r, v);
    } else {
        m.set(r, v);
    }
}

pub fn movs<S: Sz>(m: &mut Machine, i: &Inst) {
    let n = rep_count(m, i);
    if n == 0 {
        return;
    }
    let mut si = sidx(m, i, RSI);
    let mut di = sidx(m, i, RDI);
    let seg = m.r(i.seg);
    let total = n.wrapping_mul(S::BYTES);
    if !m.cpu.df && seg == 0 && n < (1 << 40) && m.ok(si, total) && m.ok(di, total) && (di < si || di >= si.wrapping_add(total)) {
        unsafe {
            core::ptr::copy(m.mem.add(si as usize), m.mem.add(di as usize), total as usize);
        }
        si = si.wrapping_add(total);
        di = di.wrapping_add(total);
    } else {
        let step = if m.cpu.df { (S::BYTES as i64).wrapping_neg() as u64 } else { S::BYTES };
        let mut k = 0;
        while k < n && m.stop == 0 {
            let v = S::ld(m, si.wrapping_add(seg));
            S::st(m, di, v);
            si = si.wrapping_add(step);
            di = di.wrapping_add(step);
            k += 1;
        }
    }
    set_sidx(m, i, RSI, si);
    set_sidx(m, i, RDI, di);
    rep_done(m, i, 0);
}
pub fn stos<S: Sz>(m: &mut Machine, i: &Inst) {
    let n = rep_count(m, i);
    if n == 0 {
        return;
    }
    let mut di = sidx(m, i, RDI);
    let v = S::rd(m, RAX);
    let total = n.wrapping_mul(S::BYTES);
    if !m.cpu.df && S::BYTES == 1 && n < (1 << 40) && m.ok(di, total) {
        unsafe {
            core::ptr::write_bytes(m.mem.add(di as usize), v as u8, total as usize);
        }
        di = di.wrapping_add(total);
    } else {
        let step = if m.cpu.df { (S::BYTES as i64).wrapping_neg() as u64 } else { S::BYTES };
        let mut k = 0;
        while k < n && m.stop == 0 {
            S::st(m, di, v);
            di = di.wrapping_add(step);
            k += 1;
        }
    }
    set_sidx(m, i, RDI, di);
    rep_done(m, i, 0);
}
pub fn lods<S: Sz>(m: &mut Machine, i: &Inst) {
    let n = rep_count(m, i);
    if n == 0 {
        return;
    }
    let mut si = sidx(m, i, RSI);
    let seg = m.r(i.seg);
    let step = if m.cpu.df { (S::BYTES as i64).wrapping_neg() as u64 } else { S::BYTES };
    let mut k = 0;
    while k < n && m.stop == 0 {
        let v = S::ld(m, si.wrapping_add(seg));
        S::wr(m, RAX, v);
        si = si.wrapping_add(step);
        k += 1;
    }
    set_sidx(m, i, RSI, si);
    rep_done(m, i, 0);
}
pub fn scas<S: Sz>(m: &mut Machine, i: &Inst) {
    let mut n = rep_count(m, i);
    if n == 0 {
        return;
    }
    let mut di = sidx(m, i, RDI);
    let a = S::rd(m, RAX);
    let step = if m.cpu.df { (S::BYTES as i64).wrapping_neg() as u64 } else { S::BYTES };
    while n > 0 && m.stop == 0 {
        let v = S::ld(m, di);
        Cmp::go::<S>(m, a, v);
        di = di.wrapping_add(step);
        n -= 1;
        if i.flags & F_REP != 0 && a != v {
            break;
        }
        if i.flags & F_REPNE != 0 && a == v {
            break;
        }
    }
    set_sidx(m, i, RDI, di);
    rep_done(m, i, n);
}
pub fn cmps<S: Sz>(m: &mut Machine, i: &Inst) {
    let mut n = rep_count(m, i);
    if n == 0 {
        return;
    }
    let mut si = sidx(m, i, RSI);
    let mut di = sidx(m, i, RDI);
    let seg = m.r(i.seg);
    let step = if m.cpu.df { (S::BYTES as i64).wrapping_neg() as u64 } else { S::BYTES };
    while n > 0 && m.stop == 0 {
        let a = S::ld(m, si.wrapping_add(seg));
        let b = S::ld(m, di);
        Cmp::go::<S>(m, a, b);
        si = si.wrapping_add(step);
        di = di.wrapping_add(step);
        n -= 1;
        if i.flags & F_REP != 0 && a != b {
            break;
        }
        if i.flags & F_REPNE != 0 && a == b {
            break;
        }
    }
    set_sidx(m, i, RSI, si);
    set_sidx(m, i, RDI, di);
    rep_done(m, i, n);
}

pub fn andn<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = rm_rd::<S>(m, i);
    let a = S::rd(m, i.vvvv);
    let r = !a & b;
    S::wr(m, i.reg, r);
    let f = eager::<S>(false, false, false, r) & !PF;
    m.set_eager(f);
}
pub fn bls<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    let (r, cf) = match i.op {
        1 => (a & a.wrapping_sub(1), a == 0),
        2 => (S::tr(a ^ a.wrapping_sub(1)), a == 0),
        _ => (S::tr(a & a.wrapping_neg()), a != 0),
    };
    S::wr(m, i.vvvv, r);
    let f = eager::<S>(cf, false, false, r) & !PF;
    m.set_eager(f);
}
pub fn bzhi<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    let n = S::rd(m, i.vvvv) & 0xff;
    let r = if n < S::BITS as u64 { a & ((1u64 << n) - 1) } else { a };
    S::wr(m, i.reg, r);
    let f = eager::<S>(n > S::BITS as u64 - 1, false, false, r) & !PF;
    m.set_eager(f);
}
pub fn bextr<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    let c = S::rd(m, i.vvvv);
    let start = c & 0xff;
    let len = (c >> 8) & 0xff;
    let t = if start < S::BITS as u64 { a >> start } else { 0 };
    let r = if len < 64 { t & ((1u64 << len) - 1) } else { t };
    S::wr(m, i.reg, r);
    m.set_eager(if r == 0 { ZF } else { 0 });
}
pub fn pdep<S: Sz>(m: &mut Machine, i: &Inst) {
    let mut mask = rm_rd::<S>(m, i);
    let src = S::rd(m, i.vvvv);
    let mut r = 0u64;
    let mut k = 0;
    while mask != 0 {
        let low = mask & mask.wrapping_neg();
        if (src >> k) & 1 != 0 {
            r |= low;
        }
        mask ^= low;
        k += 1;
    }
    S::wr(m, i.reg, r);
}
pub fn pext<S: Sz>(m: &mut Machine, i: &Inst) {
    let mut mask = rm_rd::<S>(m, i);
    let src = S::rd(m, i.vvvv);
    let mut r = 0u64;
    let mut k = 0;
    while mask != 0 {
        let low = mask & mask.wrapping_neg();
        if src & low != 0 {
            r |= 1 << k;
        }
        mask ^= low;
        k += 1;
    }
    S::wr(m, i.reg, r);
}
pub fn mulx<S: Sz>(m: &mut Machine, i: &Inst) {
    let b = rm_rd::<S>(m, i);
    let a = S::rd(m, RDX);
    let p = (a as u128) * (b as u128);
    S::wr(m, i.vvvv, S::tr(p as u64));
    S::wr(m, i.reg, S::tr((p >> S::BITS) as u64));
}
pub fn shiftx<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    let c = S::rd(m, i.vvvv) & (S::BITS as u64 - 1);
    let r = match i.op {
        0 => S::tr(a << c),
        1 => a >> c,
        _ => S::tr((S::sx(a) >> c) as u64),
    };
    S::wr(m, i.reg, r);
}
pub fn rorx<S: Sz>(m: &mut Machine, i: &Inst) {
    let a = rm_rd::<S>(m, i);
    let c = (i.imm as u64) & (S::BITS as u64 - 1);
    let r = if c == 0 { a } else { S::tr((a >> c) | (a << (S::BITS as u64 - c))) };
    S::wr(m, i.reg, r);
}
