#![allow(function_casts_as_integer)]
use crate::int::*;
use crate::lanes::*;
use crate::machine::*;
use crate::vec::*;
use core::mem::offset_of;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum K {
    AluRmR(u8, u8),
    AluRRm(u8, u8),
    AluRmI(u8, u8),
    MovRR(u8),
    MovRM(u8),
    MovMR(u8),
    MovRmI(u8),
    Lea(u8),
    Rorx(u8),
    Shiftx(u8),
    Mulx(u8),
    Movzx(u8, u8),
    Movsx(u8, u8),
    Inc(u8),
    Dec(u8),
    Neg(u8),
    Not(u8),
    Shift(u8),
    Imul2(u8),
    Imul3(u8),
    PushR,
    PushI,
    PopR,
    Call,
    Ret,
    Jmp,
    Jcc(u8),
    JmpRm,
    CallRm,
    Setcc(u8),
    Cmov(u8, u8),
    Cbw,
    Cwd,
    Nop,
    VLoad,
    VStore,
    MovsLoad(u8),
    MovsStore(u8),
    SBin(u8, u8),
    Comi(u8),
    VBin,
    Cvtsi2s(u8),
    Cvtts2si(u8),
    Cvtss2sd,
    Cvtsd2ss,
    VShiftImm,
    MovdToX,
    MovdFromX,
    MovqLoad,
    MovqStore,
    VBroadcast,
    MovLp(u8),
    Other,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum P {
    Bin(u32, u8, bool),
    Andn,
    Shuf(u8),
    Cmp(u8),
    Un(u32),
    Shift(u8, u8),
}

#[derive(Clone, Copy, PartialEq)]
enum Prod {
    Mem,
    Dead,
    Add(u8),
    Sub(u8),
    Logic(u8),
    Inc(u8),
    Dec(u8),
    Shl(u8, u8),
    Shr(u8, u8),
    Sar(u8, u8),
    ComiS,
    ComiD,
    Mul(u8),
}

const M: u32 = 0;
const FUEL: u32 = 1;
const REG0: u32 = 2;
const TA: u32 = 18;
const T1: u32 = 19;
const T2: u32 = 20;
const T3: u32 = 21;
const T4: u32 = 22;
const T5: u32 = 23;
const T6: u32 = 24;
const T7: u32 = 25;
const PA: u32 = 26;
const PB: u32 = 27;
const PR: u32 = 28;
const PCF: u32 = 29;
const STATE: u32 = 30;
const FA32: u32 = 34;
const FB32: u32 = 35;
const FR32: u32 = 36;
const FA64: u32 = 38;
const FB64: u32 = 39;
const FR64: u32 = 40;
const XT: u32 = 42;
const XT2: u32 = 43;
const XMM0: u32 = 44;

const CPU: usize = offset_of!(Machine, cpu);
const O_REGS: u32 = (CPU + offset_of!(Cpu, regs)) as u32;
const O_RIP: u32 = (CPU + offset_of!(Cpu, rip)) as u32;
const O_FA: u32 = (CPU + offset_of!(Cpu, fa)) as u32;
const O_FB: u32 = (CPU + offset_of!(Cpu, fb)) as u32;
const O_FR: u32 = (CPU + offset_of!(Cpu, fr)) as u32;
const O_FE: u32 = (CPU + offset_of!(Cpu, fe)) as u32;
const O_FOP: u32 = (CPU + offset_of!(Cpu, fop)) as u32;
const O_FSH: u32 = (CPU + offset_of!(Cpu, fsh)) as u32;
const O_V: u32 = (CPU + offset_of!(Cpu, v)) as u32;
const O_STOP: u32 = offset_of!(Machine, stop) as u32;

pub struct RB {
    pub pc: u64,
    pub insts: *const Inst,
    pub n: usize,
}

pub struct Jit {
    kinds: HashMap<usize, K>,
    packs: HashMap<usize, P>,
    pub membase: u32,
    pub lim: u64,
    pub threshold: u32,
    pub max_region: usize,
    pub regions: u32,
    pub failed: u32,
}

macro_rules! k4 {
    ($m:ident, $f:ident, [$($g:ty),*], $k:expr) => {
        $m.insert($f::<$($g,)* B1> as usize, $k(1));
        $m.insert($f::<$($g,)* B2> as usize, $k(2));
        $m.insert($f::<$($g,)* B4> as usize, $k(4));
        $m.insert($f::<$($g,)* B8> as usize, $k(8));
    };
}
macro_rules! each_cc {
    ($m:ident, $($c:literal),*) => {
        $(
            $m.insert(jcc::<$c> as usize, K::Jcc($c));
            $m.insert(setcc::<$c> as usize, K::Setcc($c));
            $m.insert(cmov::<$c, B2> as usize, K::Cmov($c, 2));
            $m.insert(cmov::<$c, B4> as usize, K::Cmov($c, 4));
            $m.insert(cmov::<$c, B8> as usize, K::Cmov($c, 8));
        )*
    };
}

impl Jit {
    pub fn new(membase: u32, lim: u64) -> Jit {
        let mut m: HashMap<usize, K> = HashMap::new();
        k4!(m, alu_rm_r, [Add], |s| K::AluRmR(0, s));
        k4!(m, alu_rm_r, [Or], |s| K::AluRmR(1, s));
        k4!(m, alu_rm_r, [And], |s| K::AluRmR(4, s));
        k4!(m, alu_rm_r, [Sub], |s| K::AluRmR(5, s));
        k4!(m, alu_rm_r, [Xor], |s| K::AluRmR(6, s));
        k4!(m, alu_rm_r, [Cmp], |s| K::AluRmR(7, s));
        k4!(m, alu_rm_r, [Test], |s| K::AluRmR(8, s));
        k4!(m, alu_r_rm, [Add], |s| K::AluRRm(0, s));
        k4!(m, alu_r_rm, [Or], |s| K::AluRRm(1, s));
        k4!(m, alu_r_rm, [And], |s| K::AluRRm(4, s));
        k4!(m, alu_r_rm, [Sub], |s| K::AluRRm(5, s));
        k4!(m, alu_r_rm, [Xor], |s| K::AluRRm(6, s));
        k4!(m, alu_r_rm, [Cmp], |s| K::AluRRm(7, s));
        k4!(m, alu_rm_i, [Add], |s| K::AluRmI(0, s));
        k4!(m, alu_rm_i, [Or], |s| K::AluRmI(1, s));
        k4!(m, alu_rm_i, [And], |s| K::AluRmI(4, s));
        k4!(m, alu_rm_i, [Sub], |s| K::AluRmI(5, s));
        k4!(m, alu_rm_i, [Xor], |s| K::AluRmI(6, s));
        k4!(m, alu_rm_i, [Cmp], |s| K::AluRmI(7, s));
        k4!(m, alu_rm_i, [Test], |s| K::AluRmI(8, s));
        k4!(m, mov_r_r, [], K::MovRR);
        k4!(m, mov_r_m, [], K::MovRM);
        k4!(m, mov_m_r, [], K::MovMR);
        k4!(m, mov_rm_i, [], K::MovRmI);
        k4!(m, lea, [], K::Lea);
        m.insert(rorx::<B4> as usize, K::Rorx(4));
        m.insert(rorx::<B8> as usize, K::Rorx(8));
        m.insert(shiftx::<B4> as usize, K::Shiftx(4));
        m.insert(shiftx::<B8> as usize, K::Shiftx(8));
        m.insert(mulx::<B4> as usize, K::Mulx(4));
        m.insert(mulx::<B8> as usize, K::Mulx(8));
        k4!(m, inc, [], K::Inc);
        k4!(m, dec, [], K::Dec);
        k4!(m, neg, [], K::Neg);
        k4!(m, not, [], K::Not);
        k4!(m, shift_rm, [], K::Shift);
        k4!(m, imul_r_rm, [], K::Imul2);
        k4!(m, imul_r_rm_i, [], K::Imul3);
        k4!(m, movzx, [B1], |d| K::Movzx(1, d));
        k4!(m, movzx, [B2], |d| K::Movzx(2, d));
        k4!(m, movsx, [B1], |d| K::Movsx(1, d));
        k4!(m, movsx, [B2], |d| K::Movsx(2, d));
        m.insert(movsx::<B4, B8> as usize, K::Movsx(4, 8));
        each_cc!(m, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
        m.insert(push_r as usize, K::PushR);
        m.insert(push_i as usize, K::PushI);
        m.insert(pop_r as usize, K::PopR);
        m.insert(call as usize, K::Call);
        m.insert(ret as usize, K::Ret);
        m.insert(jmp as usize, K::Jmp);
        m.insert(jmp_rm as usize, K::JmpRm);
        m.insert(call_rm as usize, K::CallRm);
        m.insert(cbw as usize, K::Cbw);
        m.insert(cwd as usize, K::Cwd);
        m.insert(nop as usize, K::Nop);
        m.insert(v_load as usize, K::VLoad);
        m.insert(v_store as usize, K::VStore);
        m.insert(movs_load::<4> as usize, K::MovsLoad(4));
        m.insert(movs_load::<8> as usize, K::MovsLoad(8));
        m.insert(movs_store::<4> as usize, K::MovsStore(4));
        m.insert(movs_store::<8> as usize, K::MovsStore(8));
        m.insert(ss_bin::<FAdd> as usize, K::SBin(0, 4));
        m.insert(ss_bin::<FSub> as usize, K::SBin(1, 4));
        m.insert(ss_bin::<FMul> as usize, K::SBin(2, 4));
        m.insert(ss_bin::<FDiv> as usize, K::SBin(3, 4));
        m.insert(ss_bin::<FMin> as usize, K::SBin(4, 4));
        m.insert(ss_bin::<FMax> as usize, K::SBin(5, 4));
        m.insert(ss_bin::<FSqrt> as usize, K::SBin(6, 4));
        m.insert(sd_bin::<FAdd> as usize, K::SBin(0, 8));
        m.insert(sd_bin::<FSub> as usize, K::SBin(1, 8));
        m.insert(sd_bin::<FMul> as usize, K::SBin(2, 8));
        m.insert(sd_bin::<FDiv> as usize, K::SBin(3, 8));
        m.insert(sd_bin::<FMin> as usize, K::SBin(4, 8));
        m.insert(sd_bin::<FMax> as usize, K::SBin(5, 8));
        m.insert(sd_bin::<FSqrt> as usize, K::SBin(6, 8));
        m.insert(comiss as usize, K::Comi(4));
        m.insert(comisd as usize, K::Comi(8));
        m.insert(v_bin as usize, K::VBin);
        m.insert(cvtsi2ss as usize, K::Cvtsi2s(4));
        m.insert(cvtsi2sd as usize, K::Cvtsi2s(8));
        m.insert(cvtss2si as usize, K::Cvtts2si(4));
        m.insert(cvtsd2si as usize, K::Cvtts2si(8));
        m.insert(cvtss2sd as usize, K::Cvtss2sd);
        m.insert(cvtsd2ss as usize, K::Cvtsd2ss);
        m.insert(v_shift_imm as usize, K::VShiftImm);
        m.insert(movd_to_x as usize, K::MovdToX);
        m.insert(movd_from_x as usize, K::MovdFromX);
        m.insert(movq_load as usize, K::MovqLoad);
        m.insert(movq_store as usize, K::MovqStore);
        m.insert(vbroadcast as usize, K::VBroadcast);
        m.insert(movlp_load as usize, K::MovLp(0));
        m.insert(movhp_load as usize, K::MovLp(1));
        m.insert(movlp_store as usize, K::MovLp(2));
        m.insert(movhp_store as usize, K::MovLp(3));
        let mut pk: HashMap<usize, P> = HashMap::new();
        let bins: [(LaneFn, u32, u8, bool); 40] = [
            (pand, 0x4e, 0, false),
            (por, 0x50, 0, false),
            (pxor, 0x51, 0, false),
            (addps, 0xe4, 4, false),
            (subps, 0xe5, 4, false),
            (mulps, 0xe6, 4, false),
            (divps, 0xe7, 4, false),
            (minps, 0xea, 0, true),
            (maxps, 0xeb, 0, true),
            (addpd, 0xf0, 8, false),
            (subpd, 0xf1, 8, false),
            (mulpd, 0xf2, 8, false),
            (divpd, 0xf3, 8, false),
            (minpd, 0xf6, 0, true),
            (maxpd, 0xf7, 0, true),
            (paddb, 0x6e, 0, false),
            (psubb, 0x71, 0, false),
            (paddw, 0x8e, 0, false),
            (psubw, 0x91, 0, false),
            (paddd, 0xae, 0, false),
            (psubd, 0xb1, 0, false),
            (paddq, 0xce, 0, false),
            (psubq, 0xd1, 0, false),
            (pmulld, 0xb5, 0, false),
            (pmullw, 0x95, 0, false),
            (pcmpeqb, 0x23, 0, false),
            (pcmpeqw, 0x2d, 0, false),
            (pcmpeqd, 0x37, 0, false),
            (pcmpeqq, 0xd6, 0, false),
            (pcmpgtb, 0x27, 0, false),
            (pcmpgtw, 0x31, 0, false),
            (pcmpgtd, 0x3b, 0, false),
            (pcmpgtq, 0xd9, 0, false),
            (pminsd, 0xb6, 0, false),
            (pminud, 0xb7, 0, false),
            (pmaxsd, 0xb8, 0, false),
            (pmaxud, 0xb9, 0, false),
            (pminub, 0x77, 0, false),
            (pmaxub, 0x79, 0, false),
            (paddusb, 0x70, 0, false),
        ];
        for (f, o, n, sw) in bins {
            pk.insert(f as usize, P::Bin(o, n, sw));
        }
        pk.insert(pandn as usize, P::Andn);
        pk.insert(shufps as usize, P::Shuf(0));
        pk.insert(pshufd as usize, P::Shuf(1));
        pk.insert(punpckldq as usize, P::Shuf(2));
        pk.insert(punpckhdq as usize, P::Shuf(3));
        pk.insert(punpcklqdq as usize, P::Shuf(4));
        pk.insert(punpckhqdq as usize, P::Shuf(5));
        pk.insert(shufpd as usize, P::Shuf(6));
        pk.insert(cmpps as usize, P::Cmp(4));
        pk.insert(cmppd as usize, P::Cmp(8));
        pk.insert(cvtdq2ps as usize, P::Un(0xfa));
        let shifts: [(LaneFn, u8, u8); 8] = [(psllw, 16, 0), (psrlw, 16, 2), (psraw, 16, 1), (pslld, 32, 0), (psrld, 32, 2), (psrad, 32, 1), (psllq, 64, 0), (psrlq, 64, 2)];
        for (f, w, k) in shifts {
            pk.insert(f as usize, P::Shift(w, k));
        }
        Jit { kinds: m, packs: pk, membase, lim, threshold: 30, max_region: 128, regions: 0, failed: 0 }
    }

    pub fn kind(&self, i: &Inst) -> K {
        let k = self.kinds.get(&(i.f as usize)).copied().unwrap_or(K::Other);
        if self.native(k, i) {
            k
        } else {
            K::Other
        }
    }

    fn native(&self, k: K, i: &Inst) -> bool {
        if i.flags & F_A32 != 0 {
            return false;
        }
        let hi = i.reg >= 16 || (!i.mem() && i.rm >= 16);
        let simd_ok = !i.l() && i.reg < 16 && i.vvvv < 16 && (i.mem() || i.rm < 16);
        match k {
            K::AluRmR(_, 1) | K::AluRRm(_, 1) | K::AluRmI(_, 1) | K::MovRR(1) | K::MovRM(1) | K::MovMR(1) | K::MovRmI(1) | K::Inc(1) | K::Dec(1) | K::Neg(1) | K::Not(1) | K::Movzx(1, _) | K::Movsx(1, _) | K::Setcc(_) => !hi,
            K::Shift(sz) => {
                let c = (i.imm as u64) & if sz == 8 { 63 } else { 31 };
                if i.x == 0 && i.op >= 4 {
                    c > 0 && c < sz as u64 * 8 && !(sz == 1 && hi)
                } else if i.x == 0 {
                    sz >= 4 && i.op < 2 && c % (sz as u64 * 8) != 0
                } else {
                    sz >= 4 && (i.op < 2 || i.op >= 4)
                }
            }
            K::MovLp(_) => simd_ok,
            K::Imul2(sz) | K::Imul3(sz) => sz >= 4,
            K::Cwd => i.op != 2,
            K::VLoad | K::VStore | K::SBin(..) | K::Comi(_) | K::Cvtss2sd | K::Cvtsd2ss => simd_ok,
            K::Cvtsi2s(_) => !i.l() && i.reg < 16 && i.vvvv < 16,
            K::MovsLoad(_) => simd_ok,
            K::MovsStore(_) => simd_ok && i.mem(),
            K::Cvtts2si(_) => !i.l() && i.op != 0 && (i.mem() || i.rm < 16),
            K::VBin => {
                simd_ok
                    && match self.packs.get(&i.aux) {
                        Some(P::Cmp(_)) => (i.imm as u8) < 8,
                        Some(P::Shift(..)) => false,
                        Some(_) => true,
                        None => false,
                    }
            }
            K::VShiftImm => simd_ok && matches!(self.packs.get(&i.aux), Some(P::Shift(..))),
            K::MovdToX | K::MovqLoad => simd_ok,
            K::MovdFromX | K::MovqStore => !i.l() && i.reg < 16 && (i.mem() || i.rm < 16),
            K::VBroadcast => simd_ok && (i.op == 4 || i.op == 8),
            _ => true,
        }
    }

    fn fx(&self, i: &Inst) -> u8 {
        match self.kind(i) {
            K::Shift(_) => {
                if i.x == 0 && i.op >= 4 {
                    1
                } else {
                    2
                }
            }
            K::AluRmR(..) | K::AluRRm(..) | K::AluRmI(..) | K::Neg(_) | K::Comi(_) => 1,
            K::Imul2(_) | K::Imul3(_) => 1,
            K::Inc(_) | K::Dec(_) | K::Jcc(_) | K::Setcc(_) | K::Cmov(..) | K::Other => 2,
            _ => 0,
        }
    }

    fn dead_from(&self, blocks: &[RB], bi: usize, from: usize, depth: u32) -> bool {
        let b = &blocks[bi];
        for k in from..b.n {
            let i = unsafe { &*b.insts.add(k) };
            match self.fx(i) {
                1 => return true,
                2 => return false,
                _ => {}
            }
        }
        if depth == 0 {
            return false;
        }
        let last = unsafe { &*b.insts.add(b.n - 1) };
        let next = match self.kind(last) {
            K::Jmp => last.imm as u64,
            K::Call | K::Ret | K::JmpRm | K::CallRm | K::Other | K::Jcc(_) => return false,
            _ => last.pc,
        };
        match blocks.iter().position(|x| x.pc == next) {
            Some(t) => self.dead_from(blocks, t, 0, depth - 1),
            None => false,
        }
    }

    pub fn successors(&self, last: &Inst) -> (Option<u64>, Option<u64>) {
        match self.kind(last) {
            K::Jmp => (Some(last.imm as u64), None),
            K::Jcc(_) => (Some(last.imm as u64), Some(last.pc)),
            K::Call => (Some(last.pc), Some(last.imm as u64)),
            K::CallRm => (Some(last.pc), None),
            K::Ret | K::JmpRm | K::Other => (None, None),
            _ => (Some(last.pc), None),
        }
    }

    pub fn compile(&self, blocks: &[RB]) -> Vec<u8> {
        let mut preds = vec![0u32; blocks.len()];
        let mut any_ret = false;
        let find = |pc: u64| blocks.iter().position(|b| b.pc == pc);
        for b in blocks {
            let last = unsafe { &*b.insts.add(b.n - 1) };
            let targets: [Option<u64>; 2] = match self.kind(last) {
                K::Jmp | K::Call => [Some(last.imm as u64), None],
                K::Jcc(_) => [Some(last.imm as u64), Some(last.pc)],
                K::Ret => {
                    any_ret = true;
                    [None, None]
                }
                K::JmpRm | K::CallRm | K::Other => [None, None],
                _ => [Some(last.pc), None],
            };
            for t in targets.into_iter().flatten() {
                if let Some(k) = find(t) {
                    preds[k] += 1;
                }
            }
        }
        if any_ret {
            for b in blocks {
                let last = unsafe { &*b.insts.add(b.n - 1) };
                if matches!(self.kind(last), K::Call | K::CallRm) {
                    if let Some(k) = find(last.pc) {
                        preds[k] += 2;
                    }
                }
            }
        }
        let mut single: Vec<bool> = preds.iter().map(|&c| c == 1).collect();
        single[0] = false;
        let mut g = Gen { w: Vec::new(), j: self, blocks, used: 0, written: 0, cu: 0, cw: 0, xused: 0, xwritten: 0, cxu: 0, cxw: 0, uz: 0, dead: false, single: single.clone(), inherit: vec![None; blocks.len()], back: vec![false; blocks.len()], table: (0..blocks.len()).collect(), prod: Prod::Mem, nest: 0, outer: 0, this_pc: 0, cur: 0 };
        g.body();
        let (u, w, xu, xw) = (g.cu | g.cw, g.cw, g.cxu | g.cxw, g.cxw);
        let mut table: Vec<usize> = vec![0];
        for k in 1..blocks.len() {
            if g.back[k] {
                table.push(k);
            }
        }
        let mut g = Gen { w: Vec::new(), j: self, blocks, used: u, written: w, cu: 0, cw: 0, xused: xu, xwritten: xw, cxu: 0, cxw: 0, uz: 0, dead: false, single: single.clone(), inherit: vec![None; blocks.len()], back: vec![false; blocks.len()], table, prod: Prod::Mem, nest: 0, outer: 0, this_pc: 0, cur: 0 };
        g.body();
        let body = g.w;
        let mut out: Vec<u8> = vec![0, 0x61, 0x73, 0x6d, 1, 0, 0, 0];
        let types: &[u8] = &[3, 0x60, 2, 0x7f, 0x7f, 0, 0x60, 2, 0x7f, 0x7f, 1, 0x7f, 0x60, 2, 0x7f, 0x7e, 0];
        section(&mut out, 1, types);
        let mut imp = vec![4u8];
        name(&mut imp, "env");
        name(&mut imp, "memory");
        imp.extend_from_slice(&[2, 0, 0]);
        name(&mut imp, "env");
        name(&mut imp, "table");
        imp.extend_from_slice(&[1, 0x70, 0, 0]);
        name(&mut imp, "env");
        name(&mut imp, "fault");
        imp.extend_from_slice(&[0, 2]);
        name(&mut imp, "env");
        name(&mut imp, "cond");
        imp.extend_from_slice(&[0, 1]);
        section(&mut out, 2, &imp);
        section(&mut out, 3, &[1, 1]);
        let mut ex = vec![1u8];
        name(&mut ex, "f");
        ex.extend_from_slice(&[0, 2]);
        section(&mut out, 7, &ex);
        let mut f: Vec<u8> = vec![5, 28, 0x7e, 4, 0x7f, 4, 0x7d, 4, 0x7c, 18, 0x7b];
        f.extend_from_slice(&body);
        let mut code = vec![1u8];
        leb(&mut code, f.len() as u64);
        code.extend_from_slice(&f);
        section(&mut out, 10, &code);
        out
    }
}

fn leb(o: &mut Vec<u8>, mut v: u64) {
    loop {
        let b = (v & 0x7f) as u8;
        v >>= 7;
        if v == 0 {
            o.push(b);
            break;
        }
        o.push(b | 0x80);
    }
}
fn name(o: &mut Vec<u8>, s: &str) {
    leb(o, s.len() as u64);
    o.extend_from_slice(s.as_bytes());
}
fn section(o: &mut Vec<u8>, id: u8, data: &[u8]) {
    o.push(id);
    leb(o, data.len() as u64);
    o.extend_from_slice(data);
}

struct Gen<'a> {
    w: Vec<u8>,
    j: &'a Jit,
    blocks: &'a [RB],
    used: u16,
    written: u16,
    cu: u16,
    cw: u16,
    xused: u16,
    xwritten: u16,
    cxu: u16,
    cxw: u16,
    uz: u16,
    dead: bool,
    single: Vec<bool>,
    inherit: Vec<Option<Prod>>,
    back: Vec<bool>,
    table: Vec<usize>,
    prod: Prod,
    nest: u32,
    outer: u32,
    this_pc: u64,
    cur: usize,
}

fn mask_of(sz: u8) -> u64 {
    if sz == 8 {
        u64::MAX
    } else {
        (1u64 << (sz as u32 * 8)) - 1
    }
}

impl<'a> Gen<'a> {
    fn op(&mut self, b: u8) {
        self.w.push(b);
    }
    fn u(&mut self, v: u64) {
        leb(&mut self.w, v);
    }
    fn s(&mut self, mut v: i64) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if (v == 0 && b & 0x40 == 0) || (v == -1 && b & 0x40 != 0) {
                self.w.push(b);
                break;
            }
            self.w.push(b | 0x80);
        }
    }
    fn i32c(&mut self, v: i32) {
        self.op(0x41);
        self.s(v as i64);
    }
    fn i64c(&mut self, v: u64) {
        self.op(0x42);
        self.s(v as i64);
    }
    fn lget(&mut self, i: u32) {
        self.op(0x20);
        self.u(i as u64);
    }
    fn lset(&mut self, i: u32) {
        self.op(0x21);
        self.u(i as u64);
    }
    fn ltee(&mut self, i: u32) {
        self.op(0x22);
        self.u(i as u64);
    }
    fn ma(&mut self, opc: u8, off: u32) {
        self.op(opc);
        self.u(0);
        self.u(off as u64);
    }
    fn simd(&mut self, sub: u32) {
        self.op(0xfd);
        self.u(sub as u64);
    }
    fn vload(&mut self, off: u32) {
        self.simd(0);
        self.u(0);
        self.u(off as u64);
    }
    fn vstore(&mut self, off: u32) {
        self.simd(11);
        self.u(0);
        self.u(off as u64);
    }
    fn if_(&mut self) {
        self.op(0x04);
        self.op(0x40);
        self.nest += 1;
    }
    fn else_(&mut self) {
        self.op(0x05);
    }
    fn end(&mut self) {
        self.op(0x0b);
        self.nest -= 1;
    }
    fn br_exit(&mut self) {
        self.op(0x0c);
        self.u((self.nest + self.outer + 1) as u64);
    }
    fn br_loop(&mut self) {
        self.op(0x0c);
        self.u((self.nest + self.outer) as u64);
    }
    fn rget(&mut self, r: u8) {
        self.cu |= 1 << r;
        self.lget(REG0 + r as u32);
    }
    fn rset(&mut self, r: u8) {
        self.cw |= 1 << r;
        self.lset(REG0 + r as u32);
    }
    fn xget(&mut self, r: u8) {
        self.cxu |= 1 << r;
        self.lget(XMM0 + r as u32);
    }
    fn xset(&mut self, r: u8) {
        self.cxw |= 1 << r;
        self.lset(XMM0 + r as u32);
    }
    fn vconst(&mut self, b: [u8; 16]) {
        self.simd(0x0c);
        self.w.extend_from_slice(&b);
    }
    fn shuffle(&mut self, d: [u8; 4]) {
        self.simd(0x0d);
        for x in d {
            for k in 0..4 {
                self.w.push(x * 4 + k);
            }
        }
    }
    fn lane(&mut self, sub: u32, lane: u8) {
        self.simd(sub);
        self.w.push(lane);
    }
    fn src128(&mut self, i: &Inst) {
        if i.mem() {
            self.addr(i, 16);
            self.gaddr();
            let mb = self.j.membase;
            self.vload(mb);
        } else {
            self.xget(i.rm);
        }
    }
    fn mask(&mut self, sz: u8) {
        if sz < 8 {
            self.i64c(mask_of(sz));
            self.op(0x83);
        }
    }
    fn rd(&mut self, r: u8, sz: u8) {
        self.rget(r);
        self.mask(sz);
    }
    fn wr(&mut self, r: u8, sz: u8) {
        if sz >= 4 {
            self.rset(r);
        } else {
            self.lset(T7);
            self.rget(r);
            self.i64c(!mask_of(sz));
            self.op(0x83);
            self.lget(T7);
            self.op(0x84);
            self.rset(r);
        }
    }
    fn sext(&mut self, sz: u8) {
        match sz {
            1 => self.op(0xc2),
            2 => self.op(0xc3),
            4 => self.op(0xc4),
            _ => {}
        }
    }
    fn ea(&mut self, i: &Inst, seg: bool) {
        self.i64c(i.disp as u64);
        if i.base != R_ZERO {
            self.rget(i.base);
            self.op(0x7c);
        }
        if i.index != R_ZERO {
            self.rget(i.index);
            if i.scale != 0 {
                self.i64c(i.scale as u64);
                self.op(0x86);
            }
            self.op(0x7c);
        }
        if seg && i.seg != R_ZERO {
            self.lget(M);
            self.ma(0x29, O_REGS + i.seg as u32 * 8);
            self.op(0x7c);
        }
    }
    fn set_rip(&mut self, pc: u64) {
        self.lget(M);
        self.i64c(pc);
        self.ma(0x37, O_RIP);
    }
    fn check(&mut self, n: u64) {
        self.lget(TA);
        self.i64c(GUARD);
        self.op(0x7d);
        self.i64c(self.j.lim - n);
        self.op(0x56);
        self.if_();
        self.lget(M);
        self.lget(TA);
        self.op(0x10);
        self.u(0);
        let pc = self.this_pc;
        self.set_rip(pc);
        self.br_exit();
        self.end();
    }
    fn addr(&mut self, i: &Inst, n: u64) {
        self.ea(i, true);
        self.lset(TA);
        self.check(n);
    }
    fn gaddr(&mut self) {
        self.lget(TA);
        self.op(0xa7);
    }
    fn gload(&mut self, sz: u8) {
        self.gaddr();
        let opc = match sz {
            1 => 0x31,
            2 => 0x33,
            4 => 0x35,
            _ => 0x29,
        };
        let mb = self.j.membase;
        self.ma(opc, mb);
    }
    fn gstore(&mut self, sz: u8) {
        let opc = match sz {
            1 => 0x3c,
            2 => 0x3d,
            4 => 0x3e,
            _ => 0x37,
        };
        let mb = self.j.membase;
        self.ma(opc, mb);
    }
    fn rm_read(&mut self, i: &Inst, sz: u8) {
        if i.mem() {
            self.addr(i, sz as u64);
            self.gload(sz);
        } else {
            self.rd(i.rm, sz);
        }
    }
    fn st8(&mut self, off: u32, v: i32) {
        self.lget(M);
        self.i32c(v);
        self.ma(0x3a, off);
    }
    fn st_shifted(&mut self, local: u32, sh: u32, off: u32) {
        self.lget(M);
        self.lget(local);
        if sh != 0 {
            self.i64c(sh as u64);
            self.op(0x86);
        }
        self.ma(0x37, off);
    }
    fn emit_flush(&mut self, p: Prod) {
        let shof = |sz: u8| 64 - sz as u32 * 8;
        match p {
            Prod::Mem | Prod::Dead => {}
            Prod::Mul(sz) => {
                self.st8(O_FOP, FOP_RES as i32);
                self.st8(O_FSH, shof(sz) as i32);
                self.st_shifted(PR, shof(sz), O_FR);
                self.lget(M);
                self.lget(PA);
                self.i64c(0x801);
                self.op(0x7e);
                self.ma(0x37, O_FE);
            }
            Prod::Add(sz) | Prod::Sub(sz) => {
                self.st8(O_FOP, if matches!(p, Prod::Add(_)) { FOP_ADD } else { FOP_SUB } as i32);
                self.st8(O_FSH, shof(sz) as i32);
                self.st_shifted(PA, shof(sz), O_FA);
                self.st_shifted(PB, shof(sz), O_FB);
                self.st_shifted(PR, shof(sz), O_FR);
            }
            Prod::Logic(sz) => {
                self.st8(O_FOP, FOP_LOGIC as i32);
                self.st8(O_FSH, shof(sz) as i32);
                self.st_shifted(PR, shof(sz), O_FR);
            }
            Prod::Inc(sz) | Prod::Dec(sz) => {
                self.st8(O_FOP, if matches!(p, Prod::Inc(_)) { FOP_INC } else { FOP_DEC } as i32);
                self.st8(O_FSH, shof(sz) as i32);
                self.st_shifted(PR, shof(sz), O_FR);
                self.st_shifted(PCF, 0, O_FE);
            }
            Prod::Shl(sz, c) | Prod::Shr(sz, c) | Prod::Sar(sz, c) => {
                let bits = sz as u64 * 8;
                self.st8(O_FOP, FOP_RES as i32);
                self.st8(O_FSH, shof(sz) as i32);
                self.st_shifted(PR, shof(sz), O_FR);
                self.lget(M);
                match p {
                    Prod::Shl(..) => {
                        self.lget(PA);
                        self.i64c(bits - c as u64);
                        self.op(0x88);
                        self.i64c(1);
                        self.op(0x83);
                        self.ltee(T6);
                        self.lget(PR);
                        self.i64c(bits - 1);
                        self.op(0x88);
                        self.lget(T6);
                        self.op(0x85);
                        self.i64c(1);
                        self.op(0x83);
                        self.i64c(11);
                        self.op(0x86);
                        self.op(0x84);
                    }
                    Prod::Shr(..) => {
                        self.lget(PA);
                        self.i64c(c as u64 - 1);
                        self.op(0x88);
                        self.i64c(1);
                        self.op(0x83);
                        self.lget(PA);
                        self.i64c(bits - 1);
                        self.op(0x88);
                        self.i64c(1);
                        self.op(0x83);
                        self.i64c(11);
                        self.op(0x86);
                        self.op(0x84);
                    }
                    _ => {
                        self.lget(PA);
                        self.sext(sz);
                        self.i64c(c as u64 - 1);
                        self.op(0x87);
                        self.i64c(1);
                        self.op(0x83);
                    }
                }
                self.ma(0x37, O_FE);
            }
            Prod::ComiS | Prod::ComiD => {
                let (a, b, gt, eq, lt) = if p == Prod::ComiS { (FA32, FB32, 0x5e, 0x5b, 0x5d) } else { (FA64, FB64, 0x64, 0x61, 0x63) };
                self.st8(O_FOP, FOP_EAGER as i32);
                self.lget(M);
                self.i64c(1);
                self.i64c(0x40);
                self.i64c(0);
                self.i64c(0x45);
                self.lget(a);
                self.lget(b);
                self.op(gt);
                self.op(0x1b);
                self.lget(a);
                self.lget(b);
                self.op(eq);
                self.op(0x1b);
                self.lget(a);
                self.lget(b);
                self.op(lt);
                self.op(0x1b);
                self.ma(0x37, O_FE);
            }
        }
    }
    fn flush(&mut self) {
        let p = self.prod;
        self.emit_flush(p);
        self.prod = Prod::Mem;
    }
    fn sign(&mut self, local: u32, sz: u8) {
        self.lget(local);
        if sz == 8 {
            self.i64c(0);
            self.op(0x53);
        } else {
            self.i64c(1u64 << (sz as u32 * 8 - 1));
            self.op(0x83);
            self.i64c(0);
            self.op(0x52);
        }
    }
    fn top_bit(&mut self, sz: u8) {
        if sz == 8 {
            self.i64c(0);
            self.op(0x53);
        } else {
            self.i64c(1u64 << (sz as u32 * 8 - 1));
            self.op(0x83);
            self.i64c(0);
            self.op(0x52);
        }
    }
    fn overflow(&mut self, add: bool, sz: u8) {
        self.lget(PA);
        self.lget(if add { PR } else { PB });
        self.op(0x85);
        self.lget(if add { PB } else { PA });
        self.lget(PR);
        self.op(0x85);
        self.op(0x83);
        self.top_bit(sz);
    }
    fn cmp2(&mut self, a: u32, b: u32, opc: u8) {
        self.lget(a);
        self.lget(b);
        self.op(opc);
    }
    fn scmp(&mut self, sz: u8, opc: u8) {
        self.lget(PA);
        self.sext(sz);
        self.lget(PB);
        self.sext(sz);
        self.op(opc);
    }
    fn cond(&mut self, cc: u8) {
        let base = cc >> 1;
        let mut done = true;
        match self.prod {
            Prod::Mul(sz) => match base {
                0 | 1 => {
                    self.lget(PA);
                    self.op(0xa7);
                }
                2 => {
                    self.lget(PR);
                    self.op(0x50);
                }
                4 => self.sign(PR, sz),
                _ => done = false,
            },
            Prod::Sub(sz) => match base {
                0 => self.overflow(false, sz),
                1 => self.cmp2(PA, PB, 0x54),
                2 => self.cmp2(PA, PB, 0x51),
                3 => self.cmp2(PA, PB, 0x58),
                4 => self.sign(PR, sz),
                6 => self.scmp(sz, 0x53),
                7 => self.scmp(sz, 0x57),
                _ => done = false,
            },
            Prod::Logic(sz) => match base {
                0 | 1 => self.i32c(0),
                2 | 3 => {
                    self.lget(PR);
                    self.op(0x50);
                }
                4 | 6 => self.sign(PR, sz),
                7 => {
                    self.lget(PR);
                    self.sext(sz);
                    self.i64c(0);
                    self.op(0x57);
                }
                _ => done = false,
            },
            Prod::Add(sz) => match base {
                0 => self.overflow(true, sz),
                3 => {
                    self.cmp2(PR, PA, 0x54);
                    self.lget(PR);
                    self.op(0x50);
                    self.op(0x72);
                }
                6 | 7 => {
                    self.sign(PR, sz);
                    self.overflow(true, sz);
                    self.op(0x73);
                    if base == 7 {
                        self.lget(PR);
                        self.op(0x50);
                        self.op(0x72);
                    }
                }
                1 => self.cmp2(PR, PA, 0x54),
                2 => {
                    self.lget(PR);
                    self.op(0x50);
                }
                4 => self.sign(PR, sz),
                _ => done = false,
            },
            Prod::Inc(sz) | Prod::Dec(sz) if base == 0 => {
                let top = 1u64 << (sz as u32 * 8 - 1);
                self.lget(PR);
                self.i64c(if matches!(self.prod, Prod::Inc(_)) { top } else { top.wrapping_sub(1) });
                self.op(0x51);
            }
            Prod::Inc(sz) | Prod::Dec(sz) if base == 6 || base == 7 || base == 1 || base == 3 => {
                let top = 1u64 << (sz as u32 * 8 - 1);
                if base >= 6 {
                    self.sign(PR, sz);
                    self.lget(PR);
                    self.i64c(if matches!(self.prod, Prod::Inc(_)) { top } else { top.wrapping_sub(1) });
                    self.op(0x51);
                    self.op(0x73);
                } else {
                    self.lget(PCF);
                    self.op(0xa7);
                }
                if base == 7 || base == 3 {
                    self.lget(PR);
                    self.op(0x50);
                    self.op(0x72);
                }
            }
            Prod::Sar(sz, _) if base == 6 || base == 7 => {
                if base == 6 {
                    self.sign(PR, sz);
                } else {
                    self.lget(PR);
                    self.sext(sz);
                    self.i64c(0);
                    self.op(0x57);
                }
            }
            Prod::Shl(sz, c) | Prod::Shr(sz, c) | Prod::Sar(sz, c) if base == 1 || base == 3 => {
                let bits = sz as u64 * 8;
                self.lget(PA);
                match self.prod {
                    Prod::Shl(..) => {
                        self.i64c(bits - c as u64);
                        self.op(0x88);
                    }
                    Prod::Shr(..) => {
                        self.i64c(c as u64 - 1);
                        self.op(0x88);
                    }
                    _ => {
                        self.sext(sz);
                        self.i64c(c as u64 - 1);
                        self.op(0x87);
                    }
                }
                self.op(0xa7);
                self.i32c(1);
                self.op(0x71);
                if base == 3 {
                    self.lget(PR);
                    self.op(0x50);
                    self.op(0x72);
                }
            }
            Prod::Inc(sz) | Prod::Dec(sz) | Prod::Shl(sz, _) | Prod::Shr(sz, _) | Prod::Sar(sz, _) => match base {
                2 => {
                    self.lget(PR);
                    self.op(0x50);
                }
                4 => self.sign(PR, sz),
                _ => done = false,
            },
            Prod::ComiS | Prod::ComiD => {
                let s = self.prod == Prod::ComiS;
                let (a, b) = if s { (FA32, FB32) } else { (FA64, FB64) };
                let (lt, gt, ge, ne) = if s { (0x5d, 0x5e, 0x60, 0x5c) } else { (0x63, 0x64, 0x66, 0x62) };
                match base {
                    0 | 4 | 6 => self.i32c(0),
                    1 => {
                        self.cmp2(a, b, ge);
                        self.op(0x45);
                    }
                    2 | 7 => {
                        self.cmp2(a, b, lt);
                        self.cmp2(a, b, gt);
                        self.op(0x72);
                        self.op(0x45);
                    }
                    3 => {
                        self.cmp2(a, b, gt);
                        self.op(0x45);
                    }
                    _ => {
                        self.cmp2(a, a, ne);
                        self.cmp2(b, b, ne);
                        self.op(0x72);
                    }
                }
            }
            Prod::Mem | Prod::Dead => done = false,
        }
        if !done {
            self.flush();
            self.lget(M);
            self.i32c((base << 1) as i32);
            self.op(0x10);
            self.u(1);
        }
        if cc & 1 != 0 {
            self.op(0x45);
        }
    }
    fn carry(&mut self) {
        match self.prod {
            Prod::Sub(_) => {
                self.cmp2(PA, PB, 0x54);
                self.op(0xad);
            }
            Prod::Add(_) => {
                self.cmp2(PR, PA, 0x54);
                self.op(0xad);
            }
            Prod::Logic(_) => self.i64c(0),
            Prod::Mul(_) => self.lget(PA),
            Prod::Inc(_) | Prod::Dec(_) => self.lget(PCF),
            _ => {
                self.flush();
                self.lget(M);
                self.i32c(2);
                self.op(0x10);
                self.u(1);
                self.op(0xad);
            }
        }
    }
    fn store_regs(&mut self) {
        for r in 0..16u32 {
            if self.written & (1 << r) != 0 {
                self.lget(M);
                self.lget(REG0 + r);
                self.ma(0x37, O_REGS + r * 8);
            }
            if self.xwritten & (1 << r) != 0 {
                self.lget(M);
                self.lget(XMM0 + r);
                self.vstore(Self::voff(r as u8, 0));
            }
        }
    }
    fn load_regs(&mut self) {
        for r in 0..16u32 {
            if self.used & (1 << r) != 0 {
                self.lget(M);
                self.ma(0x29, O_REGS + r * 8);
                self.lset(REG0 + r);
            }
            if self.xused & (1 << r) != 0 {
                self.lget(M);
                self.vload(Self::voff(r as u8, 0));
                self.lset(XMM0 + r);
            }
        }
    }
    fn reload_x(&mut self, r: u8) {
        self.lget(M);
        self.vload(Self::voff(r, 0));
        self.xset(r);
    }
    fn call_handler(&mut self, i: &Inst) {
        self.lget(M);
        self.i32c(i as *const Inst as usize as i32);
        self.i32c(i.f as usize as i32);
        self.op(0x11);
        self.u(0);
        self.u(0);
    }
    fn stop_check(&mut self) {
        self.lget(M);
        self.ma(0x28, O_STOP);
        self.if_();
        self.br_exit();
        self.end();
    }
    fn slow(&mut self, i: &Inst) {
        self.store_regs();
        let pc = self.this_pc;
        self.set_rip(pc);
        self.call_handler(i);
        self.stop_check();
        self.uz = 0;
    }
    fn fallback(&mut self, i: &Inst, last: bool) {
        self.uz = 0;
        self.flush();
        self.store_regs();
        if last {
            self.set_rip(i.pc);
            self.call_handler(i);
            self.load_regs();
            self.lget(M);
            self.ma(0x28, O_STOP);
            self.ltee(STATE + 1);
            self.if_();
            self.lget(STATE + 1);
            self.i32c(STOP_SYSCALL as i32);
            self.op(0x47);
            self.if_();
            let pc = self.this_pc;
            self.set_rip(pc);
            self.end();
            self.end();
            self.br_exit();
        } else {
            let pc = self.this_pc;
            self.set_rip(pc);
            self.call_handler(i);
            self.load_regs();
            self.stop_check();
        }
    }
    fn goto(&mut self, pc: u64) {
        match self.blocks.iter().position(|b| b.pc == pc) {
            Some(k) if k > self.cur => {
                self.op(0x0c);
                self.u((self.nest + (k - self.cur - 1) as u32) as u64);
            }
            Some(k) => {
                self.lget(FUEL);
                self.i32c(0);
                self.op(0x48);
                self.if_();
                self.set_rip(pc);
                self.br_exit();
                self.end();
                self.back[k] = true;
                let slot = self.table.iter().position(|&x| x == k).unwrap_or(0);
                self.i32c(slot as i32);
                self.lset(STATE);
                self.br_loop();
            }
            None => {
                self.set_rip(pc);
                self.br_exit();
            }
        }
    }
    fn leave_to(&mut self, pc: u64) {
        let live = match self.blocks.iter().position(|b| b.pc == pc) {
            Some(k) if k > self.cur && self.single[k] => {
                self.inherit[k] = Some(self.prod);
                false
            }
            Some(k) => !self.j.dead_from(self.blocks, k, 0, 1),
            None => true,
        };
        if live {
            let p = self.prod;
            self.emit_flush(p);
        }
        self.goto(pc);
    }
    fn alu_op(&mut self, op: u8, sz: u8) {
        match op {
            0 => {
                self.op(0x7c);
                self.mask(sz);
                self.prod = Prod::Add(sz);
            }
            5 | 7 => {
                self.op(0x7d);
                self.mask(sz);
                self.prod = Prod::Sub(sz);
            }
            1 => {
                self.op(0x84);
                self.prod = Prod::Logic(sz);
            }
            6 => {
                self.op(0x85);
                self.prod = Prod::Logic(sz);
            }
            _ => {
                self.op(0x83);
                self.prod = Prod::Logic(sz);
            }
        }
    }
    fn alu_rm(&mut self, i: &Inst, op: u8, sz: u8, imm: bool) {
        let store = op != 7 && op != 8;
        if i.mem() {
            self.addr(i, sz as u64);
            if store {
                self.gaddr();
            }
            self.gload(sz);
        } else {
            self.rd(i.rm, sz);
        }
        self.ltee(PA);
        if imm {
            self.i64c(i.imm as u64 & mask_of(sz));
        } else {
            self.rd(i.reg, sz);
        }
        self.ltee(PB);
        self.alu_op(op, sz);
        if store {
            self.ltee(PR);
            if i.mem() {
                self.gstore(sz);
            } else {
                self.wr(i.rm, sz);
            }
        } else {
            self.lset(PR);
        }
    }
    fn unary(&mut self, i: &Inst, sz: u8, f: fn(&mut Gen, u8)) {
        if i.mem() {
            self.addr(i, sz as u64);
            self.gaddr();
            self.gload(sz);
            f(self, sz);
            self.gstore(sz);
        } else {
            self.rd(i.rm, sz);
            f(self, sz);
            self.wr(i.rm, sz);
        }
    }
    fn push64(&mut self, f: fn(&mut Gen, &Inst), i: &Inst) {
        self.rget(RSP);
        self.i64c(8);
        self.op(0x7d);
        self.lset(TA);
        self.check(8);
        self.gaddr();
        f(self, i);
        self.gstore(8);
        self.lget(TA);
        self.rset(RSP);
    }
    fn voff(r: u8, lane: u32) -> u32 {
        O_V + r as u32 * 32 + lane * 16
    }
    fn zero_upper(&mut self, i: &Inst, r: u8) {
        if i.vex() && self.uz & (1 << r) == 0 {
            self.uz |= 1 << r;
            for k in 0..2 {
                self.lget(M);
                self.i64c(0);
                self.ma(0x37, Self::voff(r, 1) + k * 8);
            }
        }
    }
    fn fsrc(&mut self, i: &Inst, w: u8) {
        if i.mem() {
            self.addr(i, w as u64);
            self.gaddr();
            let mb = self.j.membase;
            self.ma(if w == 4 { 0x2a } else { 0x2b }, mb);
        } else {
            self.xget(i.rm);
            self.lane(if w == 4 { 0x1f } else { 0x21 }, 0);
        }
    }
    fn fstore_low(&mut self, i: &Inst, w: u8, local: u32) {
        self.xget(i.vvvv);
        self.lget(local);
        self.lane(if w == 4 { 0x20 } else { 0x22 }, 0);
        self.xset(i.reg);
    }
    fn nan_guard(&mut self, i: &Inst, w: u8) {
        self.ltee(XT);
        self.lget(XT);
        self.simd(if w == 4 { 0x42 } else { 0x48 });
        self.simd(0x53);
        self.if_();
        self.slow(i);
        self.reload_x(i.reg);
        self.else_();
        self.lget(XT);
        self.xset(i.reg);
        self.end();
    }
    fn pack(&mut self, i: &Inst, p: P) {
        match p {
            P::Bin(op, nan, swap) => {
                if swap {
                    self.src128(i);
                    self.xget(i.vvvv);
                } else {
                    self.xget(i.vvvv);
                    self.src128(i);
                }
                self.simd(op);
                if nan != 0 {
                    self.nan_guard(i, nan);
                } else {
                    self.xset(i.reg);
                }
            }
            P::Andn => {
                self.src128(i);
                self.xget(i.vvvv);
                self.simd(0x4f);
                self.xset(i.reg);
            }
            P::Un(op) => {
                self.src128(i);
                self.simd(op);
                self.xset(i.reg);
            }
            P::Shuf(kind) => {
                let m = i.imm as u8;
                if kind == 1 {
                    self.src128(i);
                    self.ltee(XT);
                    self.lget(XT);
                    self.shuffle([m & 3, (m >> 2) & 3, (m >> 4) & 3, (m >> 6) & 3]);
                } else {
                    self.xget(i.vvvv);
                    self.src128(i);
                    let d = match kind {
                        0 => [m & 3, (m >> 2) & 3, 4 + ((m >> 4) & 3), 4 + ((m >> 6) & 3)],
                        2 => [0, 4, 1, 5],
                        3 => [2, 6, 3, 7],
                        4 => [0, 1, 4, 5],
                        5 => [2, 3, 6, 7],
                        _ => {
                            let a = (m & 1) * 2;
                            let b = 4 + ((m >> 1) & 1) * 2;
                            [a, a + 1, b, b + 1]
                        }
                    };
                    self.shuffle(d);
                }
                self.xset(i.reg);
            }
            P::Cmp(w) => {
                let (eq, ne, lt, le) = if w == 4 { (0x41, 0x42, 0x43, 0x45) } else { (0x47, 0x48, 0x49, 0x4b) };
                self.xget(i.vvvv);
                self.lset(XT2);
                self.src128(i);
                self.lset(XT);
                let pred = i.imm as u8 & 7;
                match pred {
                    3 | 7 => {
                        self.lget(XT2);
                        self.lget(XT2);
                        self.simd(eq);
                        self.lget(XT);
                        self.lget(XT);
                        self.simd(eq);
                        self.simd(0x4e);
                        if pred == 3 {
                            self.simd(0x4d);
                        }
                    }
                    _ => {
                        self.lget(XT2);
                        self.lget(XT);
                        self.simd(match pred {
                            0 => eq,
                            1 | 5 => lt,
                            2 | 6 => le,
                            _ => ne,
                        });
                        if pred == 5 || pred == 6 {
                            self.simd(0x4d);
                        }
                    }
                }
                self.xset(i.reg);
            }
            P::Shift(width, kind) => {
                let c = i.imm as u8;
                let base = match width {
                    16 => 0x8b,
                    32 => 0xab,
                    _ => 0xcb,
                };
                if c >= width && kind != 1 {
                    self.vconst([0; 16]);
                } else {
                    self.xget(i.rm);
                    self.i32c(c.min(width - 1) as i32);
                    self.simd(base + kind as u32);
                }
                self.xset(i.reg);
            }
        }
        self.zero_upper(i, i.reg);
    }

    fn inst(&mut self, i: &Inst, k: K) {
        match k {
            K::AluRmR(op, sz) => self.alu_rm(i, op, sz, false),
            K::AluRmI(op, sz) => self.alu_rm(i, op, sz, true),
            K::AluRRm(op, sz) => {
                self.rd(i.reg, sz);
                self.ltee(PA);
                self.rm_read(i, sz);
                self.ltee(PB);
                self.alu_op(op, sz);
                if op != 7 {
                    self.ltee(PR);
                    self.wr(i.reg, sz);
                } else {
                    self.lset(PR);
                }
            }
            K::MovRR(sz) => {
                self.rd(i.rm, sz);
                self.wr(i.reg, sz);
            }
            K::MovRM(sz) => {
                self.addr(i, sz as u64);
                self.gload(sz);
                self.wr(i.reg, sz);
            }
            K::MovMR(sz) => {
                self.addr(i, sz as u64);
                self.gaddr();
                self.rget(i.reg);
                self.gstore(sz);
            }
            K::MovRmI(sz) => {
                if i.mem() {
                    self.addr(i, sz as u64);
                    self.gaddr();
                    self.i64c(i.imm as u64 & mask_of(sz));
                    self.gstore(sz);
                } else {
                    self.i64c(i.imm as u64 & mask_of(sz));
                    self.wr(i.rm, sz);
                }
            }
            K::Lea(sz) => {
                self.ea(i, false);
                self.mask(sz);
                self.wr(i.reg, sz);
            }
            K::Rorx(sz) => {
                self.rm_read(i, sz);
                self.i64c((i.imm as u64) & (sz as u64 * 8 - 1));
                if sz == 8 {
                    self.op(0x8a);
                } else {
                    self.lset(T1);
                    self.ltee(T2);
                    self.lget(T1);
                    self.op(0x88);
                    self.lget(T2);
                    self.i64c(32);
                    self.lget(T1);
                    self.op(0x7d);
                    self.op(0x86);
                    self.op(0x84);
                    self.mask(4);
                }
                self.wr(i.reg, sz);
            }
            K::Shiftx(sz) => {
                self.rm_read(i, sz);
                if i.op >= 2 {
                    self.sext(sz);
                }
                self.rget(i.vvvv);
                self.i64c(sz as u64 * 8 - 1);
                self.op(0x83);
                self.op(match i.op {
                    0 => 0x86,
                    1 => 0x88,
                    _ => 0x87,
                });
                self.mask(sz);
                self.wr(i.reg, sz);
            }
            K::Mulx(sz) => {
                self.rm_read(i, sz);
                self.lset(T2);
                self.rd(RDX, sz);
                self.lset(T1);
                if sz == 4 {
                    self.lget(T1);
                    self.lget(T2);
                    self.op(0x7e);
                    self.ltee(T3);
                    self.mask(4);
                    self.rset(i.vvvv);
                    self.lget(T3);
                    self.i64c(32);
                    self.op(0x88);
                    self.rset(i.reg);
                } else {
                    let lo = |g: &mut Gen, l: u32| {
                        g.lget(l);
                        g.i64c(0xffff_ffff);
                        g.op(0x83);
                    };
                    let hi = |g: &mut Gen, l: u32| {
                        g.lget(l);
                        g.i64c(32);
                        g.op(0x88);
                    };
                    hi(self, T1);
                    lo(self, T2);
                    self.op(0x7e);
                    lo(self, T1);
                    lo(self, T2);
                    self.op(0x7e);
                    self.i64c(32);
                    self.op(0x88);
                    self.op(0x7c);
                    self.lset(T3);
                    lo(self, T1);
                    hi(self, T2);
                    self.op(0x7e);
                    lo(self, T3);
                    self.op(0x7c);
                    self.lset(T4);
                    hi(self, T1);
                    hi(self, T2);
                    self.op(0x7e);
                    hi(self, T3);
                    self.op(0x7c);
                    hi(self, T4);
                    self.op(0x7c);
                    self.lset(T3);
                    self.lget(T1);
                    self.lget(T2);
                    self.op(0x7e);
                    self.rset(i.vvvv);
                    self.lget(T3);
                    self.rset(i.reg);
                }
            }
            K::Movzx(s, d) => {
                self.rm_read(i, s);
                self.wr(i.reg, d);
            }
            K::Movsx(s, d) => {
                self.rm_read(i, s);
                self.sext(s);
                self.mask(d);
                self.wr(i.reg, d);
            }
            K::Inc(sz) | K::Dec(sz) => {
                self.carry();
                self.lset(PCF);
                let inc = matches!(k, K::Inc(_));
                self.unary(i, sz, if inc {
                    |g: &mut Gen, sz: u8| {
                        g.i64c(1);
                        g.op(0x7c);
                        g.mask(sz);
                        g.ltee(PR);
                    }
                } else {
                    |g: &mut Gen, sz: u8| {
                        g.i64c(1);
                        g.op(0x7d);
                        g.mask(sz);
                        g.ltee(PR);
                    }
                });
                self.prod = if inc { Prod::Inc(sz) } else { Prod::Dec(sz) };
            }
            K::Neg(sz) => {
                self.unary(i, sz, |g: &mut Gen, sz: u8| {
                    g.lset(PB);
                    g.i64c(0);
                    g.ltee(PA);
                    g.lget(PB);
                    g.op(0x7d);
                    g.mask(sz);
                    g.ltee(PR);
                });
                self.prod = Prod::Sub(sz);
            }
            K::Not(sz) => self.unary(i, sz, |g: &mut Gen, sz: u8| {
                g.i64c(mask_of(sz));
                g.op(0x85);
            }),
            K::Shift(sz) => {
                let c = ((i.imm as u64) & if sz == 8 { 63 } else { 31 }) as u8;
                let kind = i.op;
                let plain = i.x == 0 && kind >= 4;
                if i.mem() {
                    self.addr(i, sz as u64);
                    self.gaddr();
                    self.gload(sz);
                } else {
                    self.rd(i.rm, sz);
                }
                if plain {
                    self.ltee(PA);
                }
                if kind == 7 {
                    self.sext(sz);
                }
                if kind < 2 && sz == 4 {
                    self.op(0xa7);
                }
                if i.x != 0 {
                    self.rget(RCX);
                    self.i64c(if sz == 8 { 63 } else { 31 });
                    self.op(0x83);
                    if kind < 2 && sz == 4 {
                        self.op(0xa7);
                    }
                } else if kind < 2 && sz == 4 {
                    self.i32c(c as i32);
                } else {
                    self.i64c(c as u64);
                }
                match kind {
                    0 => self.op(if sz == 4 { 0x77 } else { 0x89 }),
                    1 => self.op(if sz == 4 { 0x78 } else { 0x8a }),
                    5 => self.op(0x88),
                    7 => self.op(0x87),
                    _ => self.op(0x86),
                }
                if kind < 2 && sz == 4 {
                    self.op(0xad);
                } else if kind != 5 {
                    self.mask(sz);
                }
                if plain {
                    self.ltee(PR);
                }
                if i.mem() {
                    self.gstore(sz);
                } else {
                    self.wr(i.rm, sz);
                }
                if plain {
                    self.prod = match kind {
                        5 => Prod::Shr(sz, c),
                        7 => Prod::Sar(sz, c),
                        _ => Prod::Shl(sz, c),
                    };
                }
            }
            K::Imul2(sz) | K::Imul3(sz) => {
                let two = matches!(k, K::Imul2(_));
                if self.dead {
                    if two {
                        self.rd(i.reg, sz);
                        self.rm_read(i, sz);
                    } else {
                        self.rm_read(i, sz);
                        self.i64c(i.imm as u64 & mask_of(sz));
                    }
                    self.op(0x7e);
                    self.mask(sz);
                    self.wr(i.reg, sz);
                    self.prod = Prod::Dead;
                } else if sz == 4 {
                    if two {
                        self.rd(i.reg, 4);
                        self.sext(4);
                        self.rm_read(i, 4);
                        self.sext(4);
                    } else {
                        self.rm_read(i, 4);
                        self.sext(4);
                        self.i64c(i.imm as i32 as i64 as u64);
                    }
                    self.op(0x7e);
                    self.ltee(T1);
                    self.mask(4);
                    self.ltee(PR);
                    self.rset(i.reg);
                    self.lget(T1);
                    self.lget(T1);
                    self.op(0xc4);
                    self.op(0x52);
                    self.op(0xad);
                    self.lset(PA);
                    self.prod = Prod::Mul(4);
                } else {
                    if two {
                        self.rget(i.reg);
                        self.lset(T2);
                        self.rm_read(i, 8);
                        self.lset(T3);
                    } else {
                        self.rm_read(i, 8);
                        self.lset(T2);
                        self.i64c(i.imm as u64);
                        self.lset(T3);
                    }
                    let m32 = 0xffff_ffffu64;
                    self.lget(T2);
                    self.i64c(32);
                    self.op(0x87);
                    self.lget(T3);
                    self.i64c(m32);
                    self.op(0x83);
                    self.op(0x7e);
                    self.lget(T2);
                    self.i64c(m32);
                    self.op(0x83);
                    self.lget(T3);
                    self.i64c(m32);
                    self.op(0x83);
                    self.op(0x7e);
                    self.i64c(32);
                    self.op(0x88);
                    self.op(0x7c);
                    self.lset(T4);
                    self.lget(T4);
                    self.i64c(m32);
                    self.op(0x83);
                    self.lget(T2);
                    self.i64c(m32);
                    self.op(0x83);
                    self.lget(T3);
                    self.i64c(32);
                    self.op(0x87);
                    self.op(0x7e);
                    self.op(0x7c);
                    self.lset(T5);
                    self.lget(T2);
                    self.lget(T3);
                    self.op(0x7e);
                    self.ltee(PR);
                    self.rset(i.reg);
                    self.lget(T2);
                    self.i64c(32);
                    self.op(0x87);
                    self.lget(T3);
                    self.i64c(32);
                    self.op(0x87);
                    self.op(0x7e);
                    self.lget(T4);
                    self.i64c(32);
                    self.op(0x87);
                    self.op(0x7c);
                    self.lget(T5);
                    self.i64c(32);
                    self.op(0x87);
                    self.op(0x7c);
                    self.lget(PR);
                    self.i64c(63);
                    self.op(0x87);
                    self.op(0x52);
                    self.op(0xad);
                    self.lset(PA);
                    self.prod = Prod::Mul(8);
                }
            }
            K::PushR => self.push64(|g, i| g.rget(i.rm), i),
            K::PushI => self.push64(|g, i| g.i64c(i.imm as u64), i),
            K::PopR => {
                self.rget(RSP);
                self.lset(TA);
                self.check(8);
                self.gload(8);
                self.lset(T1);
                self.lget(TA);
                self.i64c(8);
                self.op(0x7c);
                self.rset(RSP);
                self.lget(T1);
                self.rset(i.rm);
            }
            K::Call => {
                self.push64(|g, i| g.i64c(i.pc), i);
                self.leave_to(i.imm as u64);
            }
            K::Ret => {
                self.rget(RSP);
                self.lset(TA);
                self.check(8);
                self.gload(8);
                self.lset(T1);
                self.lget(TA);
                self.i64c(8u64.wrapping_add(i.imm as u64));
                self.op(0x7c);
                self.rset(RSP);
                let mut sites: Vec<u64> = Vec::new();
                for b in self.blocks {
                    let l = unsafe { &*b.insts.add(b.n - 1) };
                    if matches!(self.j.kind(l), K::Call | K::CallRm) && self.blocks.iter().any(|x| x.pc == l.pc) && !sites.contains(&l.pc) && sites.len() < 8 {
                        sites.push(l.pc);
                    }
                }
                for pc in sites {
                    self.lget(T1);
                    self.i64c(pc);
                    self.op(0x51);
                    self.if_();
                    self.leave_to(pc);
                    self.end();
                }
                self.flush();
                self.lget(M);
                self.lget(T1);
                self.ma(0x37, O_RIP);
                self.br_exit();
            }
            K::Jmp => self.leave_to(i.imm as u64),
            K::JmpRm => {
                self.rm_read(i, 8);
                self.lset(T1);
                self.lget(M);
                self.lget(T1);
                self.ma(0x37, O_RIP);
                self.flush();
                self.br_exit();
            }
            K::CallRm => {
                self.rm_read(i, 8);
                self.lset(T1);
                self.push64(|g, i| g.i64c(i.pc), i);
                self.lget(M);
                self.lget(T1);
                self.ma(0x37, O_RIP);
                self.flush();
                self.br_exit();
            }
            K::Jcc(cc) => {
                self.cond(cc);
                self.if_();
                self.leave_to(i.imm as u64);
                self.end();
                self.leave_to(i.pc);
            }
            K::Setcc(cc) => {
                if i.mem() {
                    self.addr(i, 1);
                    self.gaddr();
                    self.cond(cc);
                    self.op(0xad);
                    self.gstore(1);
                } else {
                    self.cond(cc);
                    self.op(0xad);
                    self.wr(i.rm, 1);
                }
            }
            K::Cmov(cc, sz) => {
                self.rm_read(i, sz);
                self.rd(i.reg, sz);
                self.cond(cc);
                self.op(0x1b);
                self.wr(i.reg, sz);
            }
            K::Cbw => {
                self.rget(RAX);
                match i.op {
                    2 => {
                        self.op(0xc2);
                        self.mask(2);
                        self.wr(RAX, 2);
                    }
                    4 => {
                        self.op(0xc3);
                        self.mask(4);
                        self.rset(RAX);
                    }
                    _ => {
                        self.op(0xc4);
                        self.rset(RAX);
                    }
                }
            }
            K::Cwd => {
                self.rget(RAX);
                if i.op == 4 {
                    self.op(0xc4);
                }
                self.i64c(63);
                self.op(0x87);
                if i.op == 4 {
                    self.mask(4);
                }
                self.rset(RDX);
            }
            K::Nop => {}
            K::VLoad => {
                self.src128(i);
                self.xset(i.reg);
                self.zero_upper(i, i.reg);
            }
            K::VStore => {
                if i.mem() {
                    self.addr(i, 16);
                    self.gaddr();
                    self.xget(i.reg);
                    let mb = self.j.membase;
                    self.vstore(mb);
                } else {
                    self.xget(i.reg);
                    self.xset(i.rm);
                    self.zero_upper(i, i.rm);
                }
            }
            K::MovsLoad(w) => {
                if i.mem() {
                    self.addr(i, w as u64);
                    self.gaddr();
                    self.simd(if w == 4 { 0x5c } else { 0x5d });
                    self.u(0);
                    let mb = self.j.membase;
                    self.u(mb as u64);
                } else {
                    self.xget(i.vvvv);
                    self.xget(i.rm);
                    self.lane(if w == 4 { 0x1f } else { 0x21 }, 0);
                    self.lane(if w == 4 { 0x20 } else { 0x22 }, 0);
                }
                self.xset(i.reg);
                self.zero_upper(i, i.reg);
            }
            K::MovsStore(w) => {
                self.addr(i, w as u64);
                self.gaddr();
                self.xget(i.reg);
                self.lane(if w == 4 { 0x1f } else { 0x21 }, 0);
                let mb = self.j.membase;
                self.ma(if w == 4 { 0x38 } else { 0x39 }, mb);
            }
            K::SBin(op, w) => {
                let s = w == 4;
                let (fa, fb, fr) = if s { (FA32, FB32, FR32) } else { (FA64, FB64, FR64) };
                self.xget(i.vvvv);
                self.lane(if s { 0x1f } else { 0x21 }, 0);
                self.lset(fa);
                self.fsrc(i, w);
                self.lset(fb);
                match op {
                    0..=3 => {
                        self.lget(fa);
                        self.lget(fb);
                        let base = if s { 0x92 } else { 0xa0 };
                        self.op(base + op);
                    }
                    4 | 5 => {
                        self.lget(fa);
                        self.lget(fb);
                        self.lget(fa);
                        self.lget(fb);
                        self.op(match (s, op) {
                            (true, 4) => 0x5d,
                            (true, _) => 0x5e,
                            (false, 4) => 0x63,
                            (false, _) => 0x64,
                        });
                        self.op(0x1b);
                    }
                    _ => {
                        self.lget(fb);
                        self.op(if s { 0x91 } else { 0x9f });
                    }
                }
                self.lset(fr);
                if op == 4 || op == 5 {
                    self.fstore_low(i, w, fr);
                } else {
                    self.cmp2(fr, fr, if s { 0x5c } else { 0x62 });
                    self.if_();
                    self.slow(i);
                    self.reload_x(i.reg);
                    self.else_();
                    self.fstore_low(i, w, fr);
                    self.end();
                }
                self.zero_upper(i, i.reg);
            }
            K::Comi(w) => {
                let s = w == 4;
                let (fa, fb) = if s { (FA32, FB32) } else { (FA64, FB64) };
                self.xget(i.reg);
                self.lane(if s { 0x1f } else { 0x21 }, 0);
                self.lset(fa);
                self.fsrc(i, w);
                self.lset(fb);
                self.prod = if s { Prod::ComiS } else { Prod::ComiD };
            }
            K::VBin => {
                let p = self.j.packs[&i.aux];
                self.pack(i, p);
            }
            K::VShiftImm => {
                let p = self.j.packs[&i.aux];
                self.pack(i, p);
            }
            K::Cvtsi2s(w) => {
                let s = w == 4;
                let fr = if s { FR32 } else { FR64 };
                if i.w() {
                    self.rm_read(i, 8);
                    self.op(if s { 0xb4 } else { 0xb9 });
                } else {
                    self.rm_read(i, 4);
                    self.op(0xa7);
                    self.op(if s { 0xb2 } else { 0xb7 });
                }
                self.lset(fr);
                self.fstore_low(i, w, fr);
                self.zero_upper(i, i.reg);
            }
            K::Cvtts2si(w) => {
                let s = w == 4;
                let fb = if s { FB32 } else { FB64 };
                self.fsrc(i, w);
                self.lset(fb);
                let lim: f64 = if i.w() { 9223372036854775808.0 } else { 2147483648.0 };
                for (v, cmp) in [(-lim, if s { 0x60 } else { 0x66 }), (lim, if s { 0x5d } else { 0x63 })] {
                    self.lget(fb);
                    if s {
                        self.op(0x43);
                        self.w.extend_from_slice(&(v as f32).to_le_bytes());
                    } else {
                        self.op(0x44);
                        self.w.extend_from_slice(&v.to_le_bytes());
                    }
                    self.op(cmp);
                }
                self.op(0x71);
                self.if_();
                self.lget(fb);
                if i.w() {
                    self.op(if s { 0xae } else { 0xb0 });
                } else {
                    self.op(if s { 0xa8 } else { 0xaa });
                    self.op(0xad);
                }
                self.rset(i.reg);
                self.else_();
                self.slow(i);
                self.lget(M);
                self.ma(0x29, O_REGS + i.reg as u32 * 8);
                self.rset(i.reg);
                self.end();
            }
            K::Cvtss2sd | K::Cvtsd2ss => {
                let s = k == K::Cvtss2sd;
                let (fb, fr) = if s { (FB32, FR64) } else { (FB64, FR32) };
                self.fsrc(i, if s { 4 } else { 8 });
                self.lset(fb);
                self.cmp2(fb, fb, if s { 0x5c } else { 0x62 });
                self.if_();
                self.slow(i);
                self.reload_x(i.reg);
                self.else_();
                self.lget(fb);
                self.op(if s { 0xbb } else { 0xb6 });
                self.lset(fr);
                self.fstore_low(i, if s { 8 } else { 4 }, fr);
                self.end();
                self.zero_upper(i, i.reg);
            }
            K::MovdToX => {
                self.vconst([0; 16]);
                self.rm_read(i, if i.w() { 8 } else { 4 });
                self.lane(0x1e, 0);
                self.xset(i.reg);
                self.zero_upper(i, i.reg);
            }
            K::MovdFromX => {
                let sz = if i.w() { 8 } else { 4 };
                if i.mem() {
                    self.addr(i, sz as u64);
                    self.gaddr();
                    self.xget(i.reg);
                    self.lane(0x1d, 0);
                    self.gstore(sz);
                } else {
                    self.xget(i.reg);
                    self.lane(0x1d, 0);
                    self.mask(sz);
                    self.rset(i.rm);
                }
            }
            K::MovqLoad => {
                if i.mem() {
                    self.addr(i, 8);
                    self.gaddr();
                    self.simd(0x5d);
                    self.u(0);
                    let mb = self.j.membase;
                    self.u(mb as u64);
                } else {
                    self.vconst([0; 16]);
                    self.xget(i.rm);
                    self.lane(0x1d, 0);
                    self.lane(0x1e, 0);
                }
                self.xset(i.reg);
                self.zero_upper(i, i.reg);
            }
            K::MovqStore => {
                if i.mem() {
                    self.addr(i, 8);
                    self.gaddr();
                    self.xget(i.reg);
                    self.lane(0x1d, 0);
                    self.gstore(8);
                } else {
                    self.vconst([0; 16]);
                    self.xget(i.reg);
                    self.lane(0x1d, 0);
                    self.lane(0x1e, 0);
                    self.xset(i.rm);
                    self.zero_upper(i, i.rm);
                }
            }
            K::MovLp(kind) => {
                if kind >= 2 {
                    self.addr(i, 8);
                    self.gaddr();
                    self.xget(i.reg);
                    self.lane(0x1d, kind - 2);
                    self.gstore(8);
                } else {
                    self.xget(i.vvvv);
                    if i.mem() {
                        self.addr(i, 8);
                        self.gload(8);
                    } else {
                        self.xget(i.rm);
                        self.lane(0x1d, 1 - kind);
                    }
                    self.lane(0x1e, kind);
                    self.xset(i.reg);
                    self.zero_upper(i, i.reg);
                }
            }
            K::VBroadcast => {
                if i.mem() {
                    self.addr(i, i.op as u64);
                    self.gaddr();
                    self.simd(if i.op == 4 { 0x09 } else { 0x0a });
                    self.u(0);
                    let mb = self.j.membase;
                    self.u(mb as u64);
                } else {
                    self.xget(i.rm);
                    self.ltee(XT);
                    self.lget(XT);
                    self.shuffle(if i.op == 4 { [0, 0, 0, 0] } else { [0, 1, 0, 1] });
                }
                self.xset(i.reg);
                self.zero_upper(i, i.reg);
            }
            K::Other => {}
        }
    }

    fn body(&mut self) {
        let n = self.blocks.len() as u32;
        self.load_regs();
        self.op(0x02);
        self.op(0x40);
        self.op(0x03);
        self.op(0x40);
        for _ in 0..n {
            self.op(0x02);
            self.op(0x40);
        }
        self.lget(STATE);
        self.op(0x0e);
        let table = self.table.clone();
        self.u(table.len() as u64 - 1);
        for k in &table {
            self.u(*k as u64);
        }
        for bi in 0..n as usize {
            self.op(0x0b);
            self.outer = n - 1 - bi as u32;
            self.nest = 0;
            self.cur = bi;
            self.uz = 0;
            self.prod = if self.single[bi] { self.inherit[bi].unwrap_or(Prod::Mem) } else { Prod::Mem };
            let b = &self.blocks[bi];
            let (insts, cnt) = (b.insts, b.n);
            self.lget(FUEL);
            self.i32c(cnt as i32);
            self.op(0x6b);
            self.lset(FUEL);
            for k in 0..cnt {
                let i = unsafe { &*insts.add(k) };
                self.this_pc = i.pc.wrapping_sub(i.len as u64);
                let last = k + 1 == cnt;
                let mut kind = self.j.kind(i);
                self.dead = false;
                if matches!(kind, K::Imul2(_) | K::Imul3(_)) {
                    self.dead = self.j.dead_from(self.blocks, bi, k + 1, 1);
                }
                if let K::Shift(_) = kind {
                    if !(i.x == 0 && i.op >= 4) && !self.j.dead_from(self.blocks, bi, k + 1, 1) {
                        kind = K::Other;
                    }
                }
                if kind == K::Other {
                    self.fallback(i, last);
                } else {
                    self.inst(i, kind);
                    if last && !matches!(kind, K::Call | K::Ret | K::Jmp | K::JmpRm | K::CallRm | K::Jcc(_)) {
                        self.leave_to(i.pc);
                    }
                }
            }
        }
        self.op(0x00);
        self.op(0x0b);
        self.op(0x0b);
        self.store_regs();
        self.lget(FUEL);
        self.op(0x0b);
    }
}
