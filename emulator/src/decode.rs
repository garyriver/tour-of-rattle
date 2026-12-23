use crate::int::*;
use crate::lanes::*;
use crate::machine::*;
use crate::vec::*;

pub const U_UNKNOWN: u8 = 0;
pub const U_X87: u8 = 1;
pub const U_EVEX: u8 = 2;
pub const U_MMX: u8 = 3;
pub const U_SYSTEM: u8 = 4;
pub const U_STRING: u8 = 5;
pub const U_CRYPTO: u8 = 6;
pub const U_MASKED: u8 = 7;
pub const U_F16C: u8 = 8;
pub const U_INVALID64: u8 = 9;
pub const U_TRUNCATED: u8 = 10;
pub const U_RANDOM: u8 = 11;

pub fn unsupported_name(code: u8) -> &'static str {
    match code {
        U_X87 => "x87 floating point",
        U_EVEX => "AVX-512 (EVEX prefix)",
        U_MMX => "MMX",
        U_SYSTEM => "privileged or system instruction",
        U_STRING => "SSE4.2 string compare (pcmpestri/pcmpistri family)",
        U_CRYPTO => "AES-NI/SHA",
        U_MASKED => "masked move or gather",
        U_F16C => "F16C half-float conversion",
        U_INVALID64 => "opcode invalid in 64-bit mode",
        U_TRUNCATED => "instruction runs past mapped memory",
        U_RANDOM => "RDRAND/RDSEED",
        _ => "opcode not implemented",
    }
}

macro_rules! sz {
    ($s:expr, $f:ident $(, $t:tt)*) => {
        match $s {
            1 => $f::<$($t,)* B1> as Handler,
            2 => $f::<$($t,)* B2> as Handler,
            4 => $f::<$($t,)* B4> as Handler,
            _ => $f::<$($t,)* B8> as Handler,
        }
    };
}
macro_rules! cc {
    ($c:expr, $f:ident) => {
        match $c {
            0 => $f::<0> as Handler,
            1 => $f::<1> as Handler,
            2 => $f::<2> as Handler,
            3 => $f::<3> as Handler,
            4 => $f::<4> as Handler,
            5 => $f::<5> as Handler,
            6 => $f::<6> as Handler,
            7 => $f::<7> as Handler,
            8 => $f::<8> as Handler,
            9 => $f::<9> as Handler,
            10 => $f::<10> as Handler,
            11 => $f::<11> as Handler,
            12 => $f::<12> as Handler,
            13 => $f::<13> as Handler,
            14 => $f::<14> as Handler,
            _ => $f::<15> as Handler,
        }
    };
}
macro_rules! cmovcc {
    ($c:expr, $s:expr) => {
        match $c {
            0 => sz!($s, cmov, 0),
            1 => sz!($s, cmov, 1),
            2 => sz!($s, cmov, 2),
            3 => sz!($s, cmov, 3),
            4 => sz!($s, cmov, 4),
            5 => sz!($s, cmov, 5),
            6 => sz!($s, cmov, 6),
            7 => sz!($s, cmov, 7),
            8 => sz!($s, cmov, 8),
            9 => sz!($s, cmov, 9),
            10 => sz!($s, cmov, 10),
            11 => sz!($s, cmov, 11),
            12 => sz!($s, cmov, 12),
            13 => sz!($s, cmov, 13),
            14 => sz!($s, cmov, 14),
            _ => sz!($s, cmov, 15),
        }
    };
}
macro_rules! alu {
    ($op:expr, $s:expr, $f:ident) => {
        match $op {
            0 => sz!($s, $f, Add),
            1 => sz!($s, $f, Or),
            2 => sz!($s, $f, Adc),
            3 => sz!($s, $f, Sbb),
            4 => sz!($s, $f, And),
            5 => sz!($s, $f, Sub),
            6 => sz!($s, $f, Xor),
            _ => sz!($s, $f, Cmp),
        }
    };
}

struct D<'a> {
    c: &'a [u8],
    p: usize,
    pc: u64,
    rex: u8,
    has_rex: bool,
    osz: bool,
    rep: u8,
    seg: u8,
    riprel: bool,
    bad: bool,
    term: bool,
    rel: bool,
    i: Inst,
}

impl<'a> D<'a> {
    fn u8(&mut self) -> u8 {
        if self.p >= self.c.len() {
            self.bad = true;
            return 0;
        }
        let b = self.c[self.p];
        self.p += 1;
        b
    }
    fn i8(&mut self) -> i64 {
        self.u8() as i8 as i64
    }
    fn u16(&mut self) -> u64 {
        let a = self.u8() as u64;
        a | (self.u8() as u64) << 8
    }
    fn u32(&mut self) -> u64 {
        let a = self.u16();
        a | self.u16() << 16
    }
    fn i32(&mut self) -> i64 {
        self.u32() as u32 as i32 as i64
    }
    fn u64(&mut self) -> u64 {
        let a = self.u32();
        a | self.u32() << 32
    }
    fn immz(&mut self, size: u8) -> i64 {
        if size == 2 {
            self.u16() as u16 as i16 as i64
        } else {
            self.i32()
        }
    }
    fn modrm(&mut self) {
        let b = self.u8();
        let md = b >> 6;
        let rm = b & 7;
        self.i.reg = ((b >> 3) & 7) | ((self.rex & 4) << 1);
        if md == 3 {
            self.i.rm = rm | ((self.rex & 1) << 3);
            return;
        }
        self.i.flags |= F_MEM;
        self.i.seg = self.seg;
        if rm == 4 {
            let sib = self.u8();
            let idx = ((sib >> 3) & 7) | ((self.rex & 2) << 2);
            let base = sib & 7;
            if idx != 4 {
                self.i.index = idx;
                self.i.scale = sib >> 6;
            }
            if base == 5 && md == 0 {
                self.i.disp = self.i32();
            } else {
                self.i.base = base | ((self.rex & 1) << 3);
            }
        } else if rm == 5 && md == 0 {
            self.riprel = true;
            self.i.disp = self.i32();
        } else {
            self.i.base = rm | ((self.rex & 1) << 3);
        }
        if md == 1 {
            self.i.disp = self.i8();
        } else if md == 2 {
            self.i.disp = self.i32();
        }
    }
    fn fix8_rm(&mut self) {
        if !self.has_rex && !self.i.mem() && (4..8).contains(&self.i.rm) {
            self.i.rm += 16;
        }
    }
    fn fix8_reg(&mut self) {
        if !self.has_rex && (4..8).contains(&self.i.reg) {
            self.i.reg += 16;
        }
    }
    fn un(&mut self, code: u8) -> Handler {
        self.i.op = code;
        self.term = true;
        unsupported
    }
    fn lane(&mut self, f: LaneFn) -> Handler {
        self.i.aux = f as usize;
        v_bin
    }
    fn lane_imm(&mut self, f: LaneFn, shift: u8) -> Handler {
        self.i.aux = f as usize;
        self.i.imm = self.u8() as i64;
        self.i.op = shift;
        v_bin
    }
    fn shift_x(&mut self, f: LaneFn) -> Handler {
        self.i.aux = f as usize;
        v_shift_x
    }

    fn pp(&self) -> u8 {
        match self.rep {
            0xf3 => 2,
            0xf2 => 3,
            _ => self.osz as u8,
        }
    }

    fn lane_table(map: u8, op: u8) -> Option<LaneFn> {
        Some(match (map, op) {
            (1, 0x60) => punpcklbw,
            (1, 0x61) => punpcklwd,
            (1, 0x62) => punpckldq,
            (1, 0x63) => packsswb,
            (1, 0x64) => pcmpgtb,
            (1, 0x65) => pcmpgtw,
            (1, 0x66) => pcmpgtd,
            (1, 0x67) => packuswb,
            (1, 0x68) => punpckhbw,
            (1, 0x69) => punpckhwd,
            (1, 0x6a) => punpckhdq,
            (1, 0x6b) => packssdw,
            (1, 0x6c) => punpcklqdq,
            (1, 0x6d) => punpckhqdq,
            (1, 0x74) => pcmpeqb,
            (1, 0x75) => pcmpeqw,
            (1, 0x76) => pcmpeqd,
            (1, 0xd4) => paddq,
            (1, 0xd5) => pmullw,
            (1, 0xd8) => psubusb,
            (1, 0xd9) => psubusw,
            (1, 0xda) => pminub,
            (1, 0xdb) => pand,
            (1, 0xdc) => paddusb,
            (1, 0xdd) => paddusw,
            (1, 0xde) => pmaxub,
            (1, 0xdf) => pandn,
            (1, 0xe0) => pavgb,
            (1, 0xe3) => pavgw,
            (1, 0xe4) => pmulhuw,
            (1, 0xe5) => pmulhw,
            (1, 0xe8) => psubsb,
            (1, 0xe9) => psubsw,
            (1, 0xea) => pminsw,
            (1, 0xeb) => por,
            (1, 0xec) => paddsb,
            (1, 0xed) => paddsw,
            (1, 0xee) => pmaxsw,
            (1, 0xef) => pxor,
            (1, 0xf4) => pmuludq,
            (1, 0xf5) => pmaddwd,
            (1, 0xf6) => psadbw,
            (1, 0xf8) => psubb,
            (1, 0xf9) => psubw,
            (1, 0xfa) => psubd,
            (1, 0xfb) => psubq,
            (1, 0xfc) => paddb,
            (1, 0xfd) => paddw,
            (1, 0xfe) => paddd,
            (2, 0x00) => pshufb,
            (2, 0x01) => phaddw,
            (2, 0x02) => phaddd,
            (2, 0x03) => phaddsw,
            (2, 0x04) => pmaddubsw,
            (2, 0x05) => phsubw,
            (2, 0x06) => phsubd,
            (2, 0x07) => phsubsw,
            (2, 0x08) => psignb,
            (2, 0x09) => psignw,
            (2, 0x0a) => psignd,
            (2, 0x0b) => pmulhrsw,
            (2, 0x1c) => pabsb,
            (2, 0x1d) => pabsw,
            (2, 0x1e) => pabsd,
            (2, 0x28) => pmuldq,
            (2, 0x29) => pcmpeqq,
            (2, 0x2b) => packusdw,
            (2, 0x37) => pcmpgtq,
            (2, 0x38) => pminsb,
            (2, 0x39) => pminsd,
            (2, 0x3a) => pminuw,
            (2, 0x3b) => pminud,
            (2, 0x3c) => pmaxsb,
            (2, 0x3d) => pmaxsd,
            (2, 0x3e) => pmaxuw,
            (2, 0x3f) => pmaxud,
            (2, 0x40) => pmulld,
            _ => return None,
        })
    }

    fn vec(&mut self, map: u8, op: u8, pp: u8, vex: bool, l: bool, w: bool) -> Handler {
        if map == 1 && op == 0x77 {
            return if vex { vzero } else { self.un(U_MMX) };
        }
        self.modrm();
        if !vex {
            self.i.vvvv = self.i.reg;
        }
        let mem = self.i.mem();
        let gpr = |d: &mut D, s: u8| -> Handler {
            match (op, pp) {
                (0xf2, 0) => sz!(s, andn),
                (0xf3, 0) if (1..4).contains(&(d.i.reg & 7)) => {
                    d.i.op = d.i.reg & 7;
                    sz!(s, bls)
                }
                (0xf5, 0) => sz!(s, bzhi),
                (0xf5, 2) => sz!(s, pext),
                (0xf5, 3) => sz!(s, pdep),
                (0xf6, 3) => sz!(s, mulx),
                (0xf7, 0) => sz!(s, bextr),
                (0xf7, 1) => {
                    d.i.op = 0;
                    sz!(s, shiftx)
                }
                (0xf7, 2) => {
                    d.i.op = 2;
                    sz!(s, shiftx)
                }
                (0xf7, 3) => {
                    d.i.op = 1;
                    sz!(s, shiftx)
                }
                _ => d.un(U_UNKNOWN),
            }
        };
        match map {
            1 => match (op, pp) {
                (0x10, 0) | (0x10, 1) | (0x28, 0) | (0x28, 1) | (0x6f, 1) | (0x6f, 2) => v_load,
                (0xf0, 3) if mem => v_load,
                (0x11, 0) | (0x11, 1) | (0x29, 0) | (0x29, 1) | (0x7f, 1) | (0x7f, 2) => v_store,
                (0x2b, 0) | (0x2b, 1) | (0xe7, 1) if mem => v_store,
                (0x10, 2) => movs_load::<4>,
                (0x10, 3) => movs_load::<8>,
                (0x11, 2) | (0x11, 3) => {
                    if !vex && !mem {
                        self.i.vvvv = self.i.rm;
                    }
                    if pp == 2 {
                        movs_store::<4>
                    } else {
                        movs_store::<8>
                    }
                }
                (0x12, 0) => movlp_load,
                (0x12, 1) if mem => movlp_load,
                (0x12, 2) => self.lane(movsldup),
                (0x12, 3) => {
                    if l {
                        self.lane(movddup)
                    } else {
                        movddup128
                    }
                }
                (0x13, 0) | (0x13, 1) if mem => movlp_store,
                (0x14, 0) => self.lane(punpckldq),
                (0x14, 1) => self.lane(punpcklqdq),
                (0x15, 0) => self.lane(punpckhdq),
                (0x15, 1) => self.lane(punpckhqdq),
                (0x16, 0) => movhp_load,
                (0x16, 1) if mem => movhp_load,
                (0x16, 2) => self.lane(movshdup),
                (0x17, 0) | (0x17, 1) if mem => movhp_store,
                (0x2a, 2) => cvtsi2ss,
                (0x2a, 3) => cvtsi2sd,
                (0x2c, 2) | (0x2d, 2) => {
                    self.i.op = (op == 0x2c) as u8;
                    cvtss2si
                }
                (0x2c, 3) | (0x2d, 3) => {
                    self.i.op = (op == 0x2c) as u8;
                    cvtsd2si
                }
                (0x2e, 0) | (0x2f, 0) => comiss,
                (0x2e, 1) | (0x2f, 1) => comisd,
                (0x50, 0) if !mem => movmskps,
                (0x50, 1) if !mem => movmskpd,
                (0x51, 0) => self.lane(sqrtps),
                (0x51, 1) => self.lane(sqrtpd),
                (0x51, 2) => ss_bin::<FSqrt>,
                (0x51, 3) => sd_bin::<FSqrt>,
                (0x52, 0) => self.lane(rsqrtps),
                (0x52, 2) => ss_bin::<FRsqrt>,
                (0x53, 0) => self.lane(rcpps),
                (0x53, 2) => ss_bin::<FRcp>,
                (0x54, 0) | (0x54, 1) => self.lane(pand),
                (0x55, 0) | (0x55, 1) => self.lane(pandn),
                (0x56, 0) | (0x56, 1) => self.lane(por),
                (0x57, 0) | (0x57, 1) => self.lane(pxor),
                (0x58, 0) => self.lane(addps),
                (0x58, 1) => self.lane(addpd),
                (0x58, 2) => ss_bin::<FAdd>,
                (0x58, 3) => sd_bin::<FAdd>,
                (0x59, 0) => self.lane(mulps),
                (0x59, 1) => self.lane(mulpd),
                (0x59, 2) => ss_bin::<FMul>,
                (0x59, 3) => sd_bin::<FMul>,
                (0x5c, 0) => self.lane(subps),
                (0x5c, 1) => self.lane(subpd),
                (0x5c, 2) => ss_bin::<FSub>,
                (0x5c, 3) => sd_bin::<FSub>,
                (0x5d, 0) => self.lane(minps),
                (0x5d, 1) => self.lane(minpd),
                (0x5d, 2) => ss_bin::<FMin>,
                (0x5d, 3) => sd_bin::<FMin>,
                (0x5e, 0) => self.lane(divps),
                (0x5e, 1) => self.lane(divpd),
                (0x5e, 2) => ss_bin::<FDiv>,
                (0x5e, 3) => sd_bin::<FDiv>,
                (0x5f, 0) => self.lane(maxps),
                (0x5f, 1) => self.lane(maxpd),
                (0x5f, 2) => ss_bin::<FMax>,
                (0x5f, 3) => sd_bin::<FMax>,
                (0x5a, 0) => cvtps2pd,
                (0x5a, 1) => {
                    self.i.op = 0;
                    cvtpd2x
                }
                (0x5a, 2) => cvtss2sd,
                (0x5a, 3) => cvtsd2ss,
                (0x5b, 0) => self.lane(cvtdq2ps),
                (0x5b, 1) => self.lane(cvtps2dq),
                (0x5b, 2) => self.lane(cvttps2dq),
                (0x6e, 1) => movd_to_x,
                (0x70, 1) => self.lane_imm(pshufd, 0),
                (0x70, 2) => self.lane_imm(pshufhw, 0),
                (0x70, 3) => self.lane_imm(pshuflw, 0),
                (0x71, 1) | (0x72, 1) | (0x73, 1) if !mem => {
                    let f: LaneFn = match (op, self.i.reg & 7) {
                        (0x71, 2) => psrlw,
                        (0x71, 4) => psraw,
                        (0x71, 6) => psllw,
                        (0x72, 2) => psrld,
                        (0x72, 4) => psrad,
                        (0x72, 6) => pslld,
                        (0x73, 2) => psrlq,
                        (0x73, 3) => psrldq,
                        (0x73, 6) => psllq,
                        (0x73, 7) => pslldq,
                        _ => return self.un(U_UNKNOWN),
                    };
                    self.i.aux = f as usize;
                    self.i.imm = self.u8() as i64;
                    self.i.reg = if vex { self.i.vvvv } else { self.i.rm };
                    v_shift_imm
                }
                (0x7c, 1) => self.lane(haddpd),
                (0x7c, 3) => self.lane(haddps),
                (0x7d, 1) => self.lane(hsubpd),
                (0x7d, 3) => self.lane(hsubps),
                (0x7e, 1) => movd_from_x,
                (0x7e, 2) => movq_load,
                (0xc2, 0) => self.lane_imm(cmpps, 0),
                (0xc2, 1) => self.lane_imm(cmppd, 0),
                (0xc2, 2) => {
                    self.i.imm = self.u8() as i64;
                    cmpss
                }
                (0xc2, 3) => {
                    self.i.imm = self.u8() as i64;
                    cmpsd
                }
                (0xc4, 1) => {
                    self.i.imm = self.u8() as i64;
                    self.i.op = 2;
                    pinsr
                }
                (0xc5, 1) if !mem => {
                    self.i.imm = self.u8() as i64;
                    pextrw_r
                }
                (0xc6, 0) => self.lane_imm(shufps, 0),
                (0xc6, 1) => self.lane_imm(shufpd, 2),
                (0xd0, 1) => self.lane(addsubpd),
                (0xd0, 3) => self.lane(addsubps),
                (0xd1, 1) => self.shift_x(psrlw),
                (0xd2, 1) => self.shift_x(psrld),
                (0xd3, 1) => self.shift_x(psrlq),
                (0xe1, 1) => self.shift_x(psraw),
                (0xe2, 1) => self.shift_x(psrad),
                (0xf1, 1) => self.shift_x(psllw),
                (0xf2, 1) => self.shift_x(pslld),
                (0xf3, 1) => self.shift_x(psllq),
                (0xd6, 1) => movq_store,
                (0xd7, 1) if !mem => pmovmskb,
                (0xe6, 1) => {
                    self.i.op = 2;
                    cvtpd2x
                }
                (0xe6, 2) => cvtdq2pd,
                (0xe6, 3) => {
                    self.i.op = 1;
                    cvtpd2x
                }
                (0xf7, _) => self.un(U_MASKED),
                (_, 1) => match Self::lane_table(1, op) {
                    Some(f) => self.lane(f),
                    None => self.un(U_UNKNOWN),
                },
                (_, 0) if (0x60..=0x7f).contains(&op) || (0xd1..=0xfe).contains(&op) => self.un(U_MMX),
                _ => self.un(U_UNKNOWN),
            },
            2 => {
                if vex && (0xf2..=0xf7).contains(&op) {
                    return gpr(self, if w { 8 } else { 4 });
                }
                if pp != 1 {
                    return self.un(U_UNKNOWN);
                }
                match op {
                    0x10 | 0x14 | 0x15 if !vex => {
                        self.i.op = match op {
                            0x10 => 0,
                            0x14 => 1,
                            _ => 2,
                        };
                        self.i.x = 0;
                        blendv
                    }
                    0x17 => {
                        self.i.op = 0;
                        ptest
                    }
                    0x0e if vex => {
                        self.i.op = 1;
                        ptest
                    }
                    0x0f if vex => {
                        self.i.op = 2;
                        ptest
                    }
                    0x20..=0x25 => {
                        self.i.op = op - 0x20;
                        self.i.x = 1;
                        pmovx
                    }
                    0x30..=0x35 => {
                        self.i.op = op - 0x30;
                        self.i.x = 0;
                        pmovx
                    }
                    0x2a if mem => v_load,
                    0x41 if !l => self.lane(phminposuw),
                    0x0c if vex => self.lane(vpermilps_var),
                    0x0d if vex => self.lane(vpermilpd_var),
                    0x16 | 0x36 if vex && l => vpermd,
                    0x18 | 0x58 if vex => {
                        self.i.op = 4;
                        vbroadcast
                    }
                    0x19 | 0x59 if vex => {
                        self.i.op = 8;
                        vbroadcast
                    }
                    0x1a | 0x5a if vex && l && mem => {
                        self.i.op = 16;
                        vbroadcast
                    }
                    0x78 if vex => {
                        self.i.op = 1;
                        vbroadcast
                    }
                    0x79 if vex => {
                        self.i.op = 2;
                        vbroadcast
                    }
                    0x45 if vex => self.lane(if w { vpsrlvq } else { vpsrlvd }),
                    0x46 if vex && !w => self.lane(vpsravd),
                    0x47 if vex => self.lane(if w { vpsllvq } else { vpsllvd }),
                    0x96..=0xbf if vex && (op & 15) >= 6 => {
                        self.i.op = op;
                        fma
                    }
                    0x13 => self.un(U_F16C),
                    0x2c..=0x2f | 0x8c | 0x8e | 0x90..=0x93 => self.un(U_MASKED),
                    0xc8..=0xcd | 0xdb..=0xdf => self.un(U_CRYPTO),
                    _ => match Self::lane_table(2, op) {
                        Some(f) => self.lane(f),
                        None => self.un(U_UNKNOWN),
                    },
                }
            }
            _ => {
                if vex && op == 0xf0 && pp == 3 {
                    self.i.imm = self.u8() as i64;
                    return if w { rorx::<B8> } else { rorx::<B4> };
                }
                if pp != 1 {
                    return self.un(U_UNKNOWN);
                }
                match op {
                    0x08 => self.lane_imm(roundps, 0),
                    0x09 => self.lane_imm(roundpd, 0),
                    0x0a => {
                        self.i.imm = self.u8() as i64;
                        roundss
                    }
                    0x0b => {
                        self.i.imm = self.u8() as i64;
                        roundsd
                    }
                    0x0c => self.lane_imm(blendps, 4),
                    0x0d => self.lane_imm(blendpd, 2),
                    0x0e => self.lane_imm(pblendw, 0),
                    0x0f => self.lane_imm(palignr, 0),
                    0x14 | 0x15 | 0x16 | 0x17 => {
                        self.i.imm = self.u8() as i64;
                        self.i.op = match op {
                            0x14 => 1,
                            0x15 => 2,
                            0x16 if w => 8,
                            _ => 4,
                        };
                        pextr
                    }
                    0x20 | 0x22 => {
                        self.i.imm = self.u8() as i64;
                        self.i.op = if op == 0x20 {
                            1
                        } else if w {
                            8
                        } else {
                            4
                        };
                        pinsr
                    }
                    0x21 => {
                        self.i.imm = self.u8() as i64;
                        insertps
                    }
                    0x40 => self.lane_imm(dpps, 0),
                    0x41 if !l => self.lane_imm(dppd, 0),
                    0x44 => self.lane_imm(pclmulqdq, 0),
                    0x00 | 0x01 if vex && l && w => {
                        self.i.imm = self.u8() as i64;
                        vpermq
                    }
                    0x02 if vex => self.lane_imm(blendps, 4),
                    0x04 if vex => self.lane_imm(pshufd, 0),
                    0x05 if vex => self.lane_imm(vpermilpd_imm, 2),
                    0x06 | 0x46 if vex && l => {
                        self.i.imm = self.u8() as i64;
                        vperm2x128
                    }
                    0x18 | 0x38 if vex && l => {
                        self.i.imm = self.u8() as i64;
                        vinsert128
                    }
                    0x19 | 0x39 if vex && l => {
                        self.i.imm = self.u8() as i64;
                        vextract128
                    }
                    0x4a | 0x4b | 0x4c if vex => {
                        let b = self.u8();
                        self.i.x = b >> 4;
                        self.i.op = match op {
                            0x4a => 1,
                            0x4b => 2,
                            _ => 0,
                        };
                        blendv
                    }
                    0x1d => self.un(U_F16C),
                    0x60..=0x63 => self.un(U_STRING),
                    0xcc | 0xdf => self.un(U_CRYPTO),
                    _ => self.un(U_UNKNOWN),
                }
            }
        }
    }

    fn two_byte(&mut self, osz: u8) -> Handler {
        let op = self.u8();
        let pp = self.pp();
        match op {
            0x05 => {
                self.term = true;
                syscall
            }
            0x0b => {
                self.term = true;
                self.i.op = 2;
                trap
            }
            0x01 => {
                let b = self.u8();
                if b == 0xd0 {
                    xgetbv
                } else {
                    self.un(U_SYSTEM)
                }
            }
            0x0d | 0x18..=0x1f => {
                self.modrm();
                nop
            }
            0x31 => rdtsc,
            0xa2 => cpuid,
            0x38 => {
                let op2 = self.u8();
                if op2 == 0xf0 || op2 == 0xf1 {
                    self.modrm();
                    if self.rep == 0xf2 {
                        if op2 == 0xf0 {
                            self.fix8_rm();
                            crc32::<B1>
                        } else {
                            sz!(osz, crc32)
                        }
                    } else if !self.i.mem() {
                        self.un(U_UNKNOWN)
                    } else if op2 == 0xf0 {
                        sz!(osz, movbe_load)
                    } else {
                        sz!(osz, movbe_store)
                    }
                } else {
                    self.vec(2, op2, pp, false, false, self.rex & 8 != 0)
                }
            }
            0x3a => {
                let op2 = self.u8();
                self.vec(3, op2, pp, false, false, self.rex & 8 != 0)
            }
            0x40..=0x4f => {
                self.modrm();
                self.i.cc = op & 15;
                cmovcc!(op & 15, osz)
            }
            0x80..=0x8f => {
                let rel = self.i32();
                self.i.cc = op & 15;
                self.i.imm = rel;
                self.rel = true;
                self.term = true;
                self.i.x = 1;
                cc!(op & 15, jcc)
            }
            0x90..=0x9f => {
                self.modrm();
                self.fix8_rm();
                self.i.cc = op & 15;
                cc!(op & 15, setcc)
            }
            0xa3 | 0xab | 0xb3 | 0xbb => {
                self.modrm();
                self.i.op = (op >> 3) & 3;
                self.i.x = 0;
                sz!(osz, bt)
            }
            0xba => {
                self.modrm();
                let r = self.i.reg & 7;
                if r < 4 {
                    return self.un(U_UNKNOWN);
                }
                self.i.op = r - 4;
                self.i.x = 1;
                self.i.imm = self.u8() as i64;
                sz!(osz, bt)
            }
            0xa4 | 0xac => {
                self.modrm();
                self.i.imm = self.u8() as i64;
                self.i.x = 0;
                if op == 0xa4 {
                    sz!(osz, shld)
                } else {
                    sz!(osz, shrd)
                }
            }
            0xa5 | 0xad => {
                self.modrm();
                self.i.x = 1;
                if op == 0xa5 {
                    sz!(osz, shld)
                } else {
                    sz!(osz, shrd)
                }
            }
            0xae => {
                self.modrm();
                if !self.i.mem() {
                    if self.rep != 0 {
                        return self.un(U_SYSTEM);
                    }
                    return nop;
                }
                match self.i.reg & 7 {
                    2 => ldmxcsr,
                    3 => stmxcsr,
                    7 => nop,
                    _ => self.un(U_SYSTEM),
                }
            }
            0xaf => {
                self.modrm();
                sz!(osz, imul_r_rm)
            }
            0xb0 => {
                self.modrm();
                self.fix8_rm();
                self.fix8_reg();
                cmpxchg::<B1>
            }
            0xb1 => {
                self.modrm();
                sz!(osz, cmpxchg)
            }
            0xb6 => {
                self.modrm();
                self.fix8_rm();
                sz!(osz, movzx, B1)
            }
            0xb7 => {
                self.modrm();
                sz!(osz, movzx, B2)
            }
            0xbe => {
                self.modrm();
                self.fix8_rm();
                sz!(osz, movsx, B1)
            }
            0xbf => {
                self.modrm();
                sz!(osz, movsx, B2)
            }
            0xb8 if self.rep == 0xf3 => {
                self.modrm();
                sz!(osz, popcnt)
            }
            0xbc => {
                self.modrm();
                if self.rep == 0xf3 {
                    sz!(osz, tzcnt)
                } else {
                    sz!(osz, bsf)
                }
            }
            0xbd => {
                self.modrm();
                if self.rep == 0xf3 {
                    sz!(osz, lzcnt)
                } else {
                    sz!(osz, bsr)
                }
            }
            0xc0 => {
                self.modrm();
                self.fix8_rm();
                self.fix8_reg();
                xadd::<B1>
            }
            0xc1 => {
                self.modrm();
                sz!(osz, xadd)
            }
            0xc7 => {
                self.modrm();
                match (self.i.reg & 7, self.i.mem()) {
                    (1, true) => {
                        if self.rex & 8 != 0 {
                            self.i.flags |= F_W;
                        }
                        cmpxchg16b
                    }
                    (6, false) | (7, false) => self.un(U_RANDOM),
                    _ => self.un(U_SYSTEM),
                }
            }
            0xc8..=0xcf => {
                self.i.rm = (op & 7) | ((self.rex & 1) << 3);
                if self.rex & 8 != 0 {
                    self.i.flags |= F_W;
                }
                bswap
            }
            0x00 | 0x02 | 0x03 | 0x06..=0x09 | 0x20..=0x23 | 0x30 | 0x32..=0x35 => self.un(U_SYSTEM),
            0x0e | 0x0f => self.un(U_MMX),
            _ => {
                let w = self.rex & 8 != 0;
                if w {
                    self.i.flags |= F_W;
                }
                self.vec(1, op, pp, false, false, w)
            }
        }
    }

    fn vex(&mut self, three: bool) -> Handler {
        let b1 = self.u8();
        let (map, w, b2) = if three {
            let b2 = self.u8();
            self.rex = ((!b1 >> 5) & 7) | if b2 & 0x80 != 0 { 8 } else { 0 };
            (b1 & 0x1f, b2 & 0x80 != 0, b2)
        } else {
            self.rex = ((!b1 >> 7) & 1) << 2;
            (1, false, b1)
        };
        self.has_rex = true;
        let vvvv = (!b2 >> 3) & 15;
        let l = b2 & 4 != 0;
        let pp = b2 & 3;
        let op = self.u8();
        self.i.vvvv = vvvv;
        self.i.flags |= F_VEX;
        if l {
            self.i.flags |= F_L;
        }
        if w {
            self.i.flags |= F_W;
        }
        if !(1..=3).contains(&map) {
            return self.un(U_UNKNOWN);
        }
        if map == 1 && op == 0xae {
            self.modrm();
            return match (self.i.reg & 7, self.i.mem()) {
                (2, true) => ldmxcsr,
                (3, true) => stmxcsr,
                _ => self.un(U_UNKNOWN),
            };
        }
        let h = self.vec(map, op, pp, true, l, w);
        let gpr_op = (map == 2 && (0xf2..=0xf7).contains(&op)) || (map == 3 && op == 0xf0);
        if gpr_op {
            self.i.flags &= !(F_L | F_VEX);
        }
        h
    }

    fn one(&mut self) -> Handler {
        loop {
            let b = self.u8();
            match b {
                0x66 => self.osz = true,
                0x67 => self.i.flags |= F_A32,
                0xf2 | 0xf3 => self.rep = b,
                0x2e | 0x36 | 0x3e | 0x26 | 0xf0 => {}
                0x64 => self.seg = R_FS,
                0x65 => self.seg = R_GS,
                _ => {
                    self.p -= 1;
                    break;
                }
            }
            if self.bad || self.p > 14 {
                return self.un(U_TRUNCATED);
            }
        }
        let mut op = self.u8();
        if op & 0xf0 == 0x40 {
            self.rex = op & 15;
            self.has_rex = true;
            op = self.u8();
        }
        let w = self.rex & 8 != 0;
        let osz: u8 = if w {
            8
        } else if self.osz {
            2
        } else {
            4
        };
        match op {
            0x00..=0x3f if op & 7 < 6 => {
                let a = op >> 3;
                match op & 7 {
                    0 => {
                        self.modrm();
                        self.fix8_rm();
                        self.fix8_reg();
                        alu!(a, 1, alu_rm_r)
                    }
                    1 => {
                        self.modrm();
                        alu!(a, osz, alu_rm_r)
                    }
                    2 => {
                        self.modrm();
                        self.fix8_rm();
                        self.fix8_reg();
                        alu!(a, 1, alu_r_rm)
                    }
                    3 => {
                        self.modrm();
                        alu!(a, osz, alu_r_rm)
                    }
                    4 => {
                        self.i.rm = RAX;
                        self.i.imm = self.i8();
                        alu!(a, 1, alu_rm_i)
                    }
                    _ => {
                        self.i.rm = RAX;
                        self.i.imm = self.immz(osz);
                        alu!(a, osz, alu_rm_i)
                    }
                }
            }
            0x0f => self.two_byte(osz),
            0x50..=0x57 => {
                self.i.rm = (op & 7) | ((self.rex & 1) << 3);
                if self.osz {
                    push16_r
                } else {
                    push_r
                }
            }
            0x58..=0x5f => {
                self.i.rm = (op & 7) | ((self.rex & 1) << 3);
                if self.osz {
                    pop16_r
                } else {
                    pop_r
                }
            }
            0x62 => self.un(U_EVEX),
            0x63 => {
                self.modrm();
                if w {
                    movsx::<B4, B8>
                } else if self.i.mem() {
                    sz!(osz, mov_r_m)
                } else {
                    sz!(osz, mov_r_r)
                }
            }
            0x68 => {
                self.i.imm = self.immz(if self.osz { 2 } else { 4 });
                push_i
            }
            0x6a => {
                self.i.imm = self.i8();
                push_i
            }
            0x69 => {
                self.modrm();
                self.i.imm = self.immz(osz);
                sz!(osz, imul_r_rm_i)
            }
            0x6b => {
                self.modrm();
                self.i.imm = self.i8();
                sz!(osz, imul_r_rm_i)
            }
            0x70..=0x7f => {
                let rel = self.i8();
                self.i.cc = op & 15;
                self.i.imm = rel;
                self.rel = true;
                self.i.x = 1;
                self.term = true;
                cc!(op & 15, jcc)
            }
            0x80 | 0x81 | 0x83 => {
                self.modrm();
                let a = self.i.reg & 7;
                if op == 0x80 {
                    self.fix8_rm();
                    self.i.imm = self.i8();
                    alu!(a, 1, alu_rm_i)
                } else {
                    self.i.imm = if op == 0x81 { self.immz(osz) } else { self.i8() };
                    alu!(a, osz, alu_rm_i)
                }
            }
            0x84 => {
                self.modrm();
                self.fix8_rm();
                self.fix8_reg();
                alu_rm_r::<Test, B1>
            }
            0x85 => {
                self.modrm();
                sz!(osz, alu_rm_r, Test)
            }
            0x86 => {
                self.modrm();
                self.fix8_rm();
                self.fix8_reg();
                xchg::<B1>
            }
            0x87 => {
                self.modrm();
                sz!(osz, xchg)
            }
            0x88 | 0x89 => {
                self.modrm();
                let s = if op == 0x88 {
                    self.fix8_rm();
                    self.fix8_reg();
                    1
                } else {
                    osz
                };
                if self.i.mem() {
                    sz!(s, mov_m_r)
                } else {
                    core::mem::swap(&mut self.i.reg, &mut self.i.rm);
                    sz!(s, mov_r_r)
                }
            }
            0x8a | 0x8b => {
                self.modrm();
                let s = if op == 0x8a {
                    self.fix8_rm();
                    self.fix8_reg();
                    1
                } else {
                    osz
                };
                if self.i.mem() {
                    sz!(s, mov_r_m)
                } else {
                    sz!(s, mov_r_r)
                }
            }
            0x8d => {
                self.modrm();
                if !self.i.mem() {
                    return self.un(U_UNKNOWN);
                }
                sz!(osz, lea)
            }
            0x8f => {
                self.modrm();
                if self.i.reg & 7 != 0 {
                    return self.un(U_UNKNOWN);
                }
                self.i.x = 8;
                pop_rm
            }
            0x90 => {
                if self.rex & 1 != 0 {
                    self.i.reg = RAX;
                    self.i.rm = 8;
                    sz!(osz, xchg)
                } else {
                    nop
                }
            }
            0x91..=0x97 => {
                self.i.reg = RAX;
                self.i.rm = (op & 7) | ((self.rex & 1) << 3);
                sz!(osz, xchg)
            }
            0x98 => {
                self.i.op = osz;
                cbw
            }
            0x99 => {
                self.i.op = osz;
                cwd
            }
            0x9c => pushf,
            0x9d => popf,
            0x9e => sahf,
            0x9f => lahf,
            0xa0..=0xa3 => {
                self.i.disp = if self.i.flags & F_A32 != 0 { self.u32() as i64 } else { self.u64() as i64 };
                self.i.flags = (self.i.flags & !F_A32) | F_MEM;
                self.i.seg = self.seg;
                self.i.reg = RAX;
                let s = if op & 1 == 0 { 1 } else { osz };
                if op < 0xa2 {
                    sz!(s, mov_r_m)
                } else {
                    sz!(s, mov_m_r)
                }
            }
            0xa4..=0xa7 | 0xaa..=0xaf => {
                let s = if op & 1 == 0 { 1 } else { osz };
                self.i.seg = self.seg;
                match self.rep {
                    0xf3 => self.i.flags |= F_REP,
                    0xf2 => self.i.flags |= F_REPNE,
                    _ => {}
                }
                match op & 0xe {
                    0x4 => sz!(s, movs),
                    0x6 => sz!(s, cmps),
                    0xa => sz!(s, stos),
                    0xc => sz!(s, lods),
                    _ => sz!(s, scas),
                }
            }
            0xa8 => {
                self.i.rm = RAX;
                self.i.imm = self.i8();
                alu_rm_i::<Test, B1>
            }
            0xa9 => {
                self.i.rm = RAX;
                self.i.imm = self.immz(osz);
                sz!(osz, alu_rm_i, Test)
            }
            0xb0..=0xb7 => {
                self.i.rm = (op & 7) | ((self.rex & 1) << 3);
                self.fix8_rm();
                self.i.imm = self.u8() as i64;
                mov_rm_i::<B1>
            }
            0xb8..=0xbf => {
                self.i.rm = (op & 7) | ((self.rex & 1) << 3);
                self.i.imm = match osz {
                    8 => self.u64() as i64,
                    2 => self.u16() as i64,
                    _ => self.u32() as i64,
                };
                sz!(osz, mov_rm_i)
            }
            0xc0 | 0xc1 | 0xd0..=0xd3 => {
                self.modrm();
                self.i.op = self.i.reg & 7;
                let s = if op & 1 == 0 {
                    self.fix8_rm();
                    1
                } else {
                    osz
                };
                match op {
                    0xc0 | 0xc1 => self.i.imm = self.u8() as i64,
                    0xd0 | 0xd1 => self.i.imm = 1,
                    _ => self.i.x = 1,
                }
                sz!(s, shift_rm)
            }
            0xc2 => {
                self.i.imm = self.u16() as i64;
                self.term = true;
                ret
            }
            0xc3 => {
                self.term = true;
                ret
            }
            0xc6 | 0xc7 => {
                self.modrm();
                if self.i.reg & 7 != 0 {
                    return self.un(U_UNKNOWN);
                }
                if op == 0xc6 {
                    self.fix8_rm();
                    self.i.imm = self.u8() as i64;
                    mov_rm_i::<B1>
                } else {
                    self.i.imm = self.immz(osz);
                    sz!(osz, mov_rm_i)
                }
            }
            0xc9 => leave,
            0xcc => {
                self.term = true;
                self.i.op = 3;
                trap
            }
            0xd8..=0xdf => self.un(U_X87),
            0xe0..=0xe2 => {
                let rel = self.i8();
                self.i.imm = rel;
                self.rel = true;
                self.i.x = 1;
                self.i.op = op - 0xe0;
                self.term = true;
                loopcc
            }
            0xe3 => {
                let rel = self.i8();
                self.i.imm = rel;
                self.rel = true;
                self.i.x = 1;
                self.term = true;
                jrcxz
            }
            0xe8 => {
                let rel = self.i32();
                self.i.imm = rel;
                self.rel = true;
                self.i.x = 1;
                self.term = true;
                call
            }
            0xe9 => {
                let rel = self.i32();
                self.i.imm = rel;
                self.rel = true;
                self.i.x = 1;
                self.term = true;
                jmp
            }
            0xeb => {
                let rel = self.i8();
                self.i.imm = rel;
                self.rel = true;
                self.i.x = 1;
                self.term = true;
                jmp
            }
            0xf4 => {
                self.term = true;
                self.i.op = 1;
                trap
            }
            0xf5 => cmc,
            0xf8 => clc,
            0xf9 => stc,
            0xfc => cld,
            0xfd => std,
            0xf6 | 0xf7 => {
                self.modrm();
                let s = if op == 0xf6 {
                    self.fix8_rm();
                    1
                } else {
                    osz
                };
                match self.i.reg & 7 {
                    0 | 1 => {
                        self.i.imm = if s == 1 { self.i8() } else { self.immz(s) };
                        sz!(s, alu_rm_i, Test)
                    }
                    2 => sz!(s, not),
                    3 => sz!(s, neg),
                    4 => sz!(s, mul),
                    5 => sz!(s, imul1),
                    6 => sz!(s, div),
                    _ => sz!(s, idiv),
                }
            }
            0xfe => {
                self.modrm();
                self.fix8_rm();
                match self.i.reg & 7 {
                    0 => inc::<B1>,
                    1 => dec::<B1>,
                    _ => self.un(U_UNKNOWN),
                }
            }
            0xff => {
                self.modrm();
                match self.i.reg & 7 {
                    0 => sz!(osz, inc),
                    1 => sz!(osz, dec),
                    2 => {
                        self.term = true;
                        call_rm
                    }
                    4 => {
                        self.term = true;
                        jmp_rm
                    }
                    6 => push_rm,
                    _ => self.un(U_UNKNOWN),
                }
            }
            0xc4 => self.vex(true),
            0xc5 => self.vex(false),
            0x06 | 0x07 | 0x0e | 0x16 | 0x17 | 0x1e | 0x1f | 0x27 | 0x2f | 0x37 | 0x3f | 0x60 | 0x61 | 0x82 | 0x9a | 0xce | 0xd4 | 0xd5 | 0xd6 | 0xea => self.un(U_INVALID64),
            0x6c..=0x6f | 0xe4..=0xe7 | 0xec..=0xef | 0xfa | 0xfb | 0xcf | 0xcd => self.un(U_SYSTEM),
            _ => self.un(U_UNKNOWN),
        }
    }
}

pub fn blank(pc: u64) -> Inst {
    Inst {
        f: nop,
        aux: 0,
        imm: 0,
        disp: 0,
        pc,
        reg: 0,
        rm: 0,
        base: R_ZERO,
        index: R_ZERO,
        scale: 0,
        seg: R_ZERO,
        vvvv: 0,
        flags: 0,
        len: 0,
        op: 0,
        cc: 0,
        x: 0,
    }
}

pub fn decode(code: &[u8], pc: u64) -> (Inst, bool) {
    let mut d = D {
        c: &code[..code.len().min(15)],
        p: 0,
        pc,
        rex: 0,
        has_rex: false,
        osz: false,
        rep: 0,
        seg: R_ZERO,
        riprel: false,
        bad: false,
        term: false,
        rel: false,
        i: blank(pc),
    };
    let mut f = d.one();
    if d.bad {
        f = d.un(U_TRUNCATED);
    }
    let rel = d.rel && !d.bad;
    d.i.f = f;
    d.i.len = d.p as u8;
    d.i.pc = d.pc.wrapping_add(d.p as u64);
    if d.riprel {
        d.i.disp = d.i.disp.wrapping_add(d.i.pc as i64);
        if d.i.flags & F_A32 != 0 {
            d.i.disp &= 0xffff_ffff;
        }
    }
    if rel {
        d.i.imm = d.i.imm.wrapping_add(d.i.pc as i64);
        d.i.x = 0;
    }
    (d.i, d.term)
}
