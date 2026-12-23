use crate::machine::X;

pub type LaneFn = fn(X, X, u8) -> X;

macro_rules! ew {
    ($n:ident, $f:ident, |$a:ident, $b:ident| $e:expr) => {
        pub fn $n(x: X, y: X, _: u8) -> X {
            let mut r = X::Z;
            unsafe {
                for k in 0..x.$f.len() {
                    let $a = x.$f[k];
                    let $b = y.$f[k];
                    r.$f[k] = $e;
                }
            }
            r
        }
    };
}

ew!(paddb, b, |a, b| a.wrapping_add(b));
ew!(paddw, w, |a, b| a.wrapping_add(b));
ew!(paddd, d, |a, b| a.wrapping_add(b));
ew!(paddq, q, |a, b| a.wrapping_add(b));
ew!(psubb, b, |a, b| a.wrapping_sub(b));
ew!(psubw, w, |a, b| a.wrapping_sub(b));
ew!(psubd, d, |a, b| a.wrapping_sub(b));
ew!(psubq, q, |a, b| a.wrapping_sub(b));
ew!(paddsb, sb, |a, b| a.saturating_add(b));
ew!(paddsw, sw, |a, b| a.saturating_add(b));
ew!(paddusb, b, |a, b| a.saturating_add(b));
ew!(paddusw, w, |a, b| a.saturating_add(b));
ew!(psubsb, sb, |a, b| a.saturating_sub(b));
ew!(psubsw, sw, |a, b| a.saturating_sub(b));
ew!(psubusb, b, |a, b| a.saturating_sub(b));
ew!(psubusw, w, |a, b| a.saturating_sub(b));
ew!(pmullw, w, |a, b| a.wrapping_mul(b));
ew!(pmulld, d, |a, b| a.wrapping_mul(b));
ew!(pmulhw, sw, |a, b| ((a as i32 * b as i32) >> 16) as i16);
ew!(pmulhuw, w, |a, b| ((a as u32 * b as u32) >> 16) as u16);
ew!(pmulhrsw, sw, |a, b| ((((a as i32 * b as i32) >> 14) + 1) >> 1) as i16);
ew!(pavgb, b, |a, b| ((a as u16 + b as u16 + 1) >> 1) as u8);
ew!(pavgw, w, |a, b| ((a as u32 + b as u32 + 1) >> 1) as u16);
ew!(pminub, b, |a, b| a.min(b));
ew!(pmaxub, b, |a, b| a.max(b));
ew!(pminsw, sw, |a, b| a.min(b));
ew!(pmaxsw, sw, |a, b| a.max(b));
ew!(pminsb, sb, |a, b| a.min(b));
ew!(pmaxsb, sb, |a, b| a.max(b));
ew!(pminsd, sd, |a, b| a.min(b));
ew!(pmaxsd, sd, |a, b| a.max(b));
ew!(pminuw, w, |a, b| a.min(b));
ew!(pmaxuw, w, |a, b| a.max(b));
ew!(pminud, d, |a, b| a.min(b));
ew!(pmaxud, d, |a, b| a.max(b));
ew!(pcmpeqb, b, |a, b| if a == b { 0xff } else { 0 });
ew!(pcmpeqw, w, |a, b| if a == b { 0xffff } else { 0 });
ew!(pcmpeqd, d, |a, b| if a == b { u32::MAX } else { 0 });
ew!(pcmpeqq, q, |a, b| if a == b { u64::MAX } else { 0 });
ew!(pcmpgtb, sb, |a, b| if a > b { -1 } else { 0 });
ew!(pcmpgtw, sw, |a, b| if a > b { -1 } else { 0 });
ew!(pcmpgtd, sd, |a, b| if a > b { -1 } else { 0 });
ew!(pcmpgtq, sq, |a, b| if a > b { -1 } else { 0 });
ew!(pand, q, |a, b| a & b);
ew!(pandn, q, |a, b| !a & b);
ew!(por, q, |a, b| a | b);
ew!(pxor, q, |a, b| a ^ b);
ew!(psignb, sb, |a, b| if b < 0 { a.wrapping_neg() } else if b == 0 { 0 } else { a });
ew!(psignw, sw, |a, b| if b < 0 { a.wrapping_neg() } else if b == 0 { 0 } else { a });
ew!(psignd, sd, |a, b| if b < 0 { a.wrapping_neg() } else if b == 0 { 0 } else { a });
ew!(pabsb, sb, |_a, b| b.wrapping_abs());
ew!(pabsw, sw, |_a, b| b.wrapping_abs());
ew!(pabsd, sd, |_a, b| b.wrapping_abs());
ew!(vpsllvd, d, |a, b| if b < 32 { a << b } else { 0 });
ew!(vpsllvq, q, |a, b| if b < 64 { a << b } else { 0 });
ew!(vpsrlvd, d, |a, b| if b < 32 { a >> b } else { 0 });
ew!(vpsrlvq, q, |a, b| if b < 64 { a >> b } else { 0 });

pub fn vpsravd(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.sd[k] = x.sd[k] >> y.d[k].min(31);
        }
    }
    r
}
pub fn pmuludq(x: X, y: X, _: u8) -> X {
    unsafe { X { q: [x.d[0] as u64 * y.d[0] as u64, x.d[2] as u64 * y.d[2] as u64] } }
}
pub fn pmuldq(x: X, y: X, _: u8) -> X {
    unsafe { X { sq: [x.sd[0] as i64 * y.sd[0] as i64, x.sd[2] as i64 * y.sd[2] as i64] } }
}
pub fn pmaddwd(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.sd[k] = (x.sw[2 * k] as i32 * y.sw[2 * k] as i32).wrapping_add(x.sw[2 * k + 1] as i32 * y.sw[2 * k + 1] as i32);
        }
    }
    r
}
pub fn pmaddubsw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..8 {
            let t = x.b[2 * k] as i32 * y.sb[2 * k] as i32 + x.b[2 * k + 1] as i32 * y.sb[2 * k + 1] as i32;
            r.sw[k] = t.clamp(-32768, 32767) as i16;
        }
    }
    r
}
pub fn psadbw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for h in 0..2 {
            let mut s = 0u64;
            for k in 0..8 {
                s += (x.b[h * 8 + k] as i32 - y.b[h * 8 + k] as i32).unsigned_abs() as u64;
            }
            r.q[h] = s;
        }
    }
    r
}
pub fn punpcklbw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..8 {
            r.b[2 * k] = x.b[k];
            r.b[2 * k + 1] = y.b[k];
        }
    }
    r
}
pub fn punpckhbw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..8 {
            r.b[2 * k] = x.b[8 + k];
            r.b[2 * k + 1] = y.b[8 + k];
        }
    }
    r
}
pub fn punpcklwd(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.w[2 * k] = x.w[k];
            r.w[2 * k + 1] = y.w[k];
        }
    }
    r
}
pub fn punpckhwd(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.w[2 * k] = x.w[4 + k];
            r.w[2 * k + 1] = y.w[4 + k];
        }
    }
    r
}
pub fn punpckldq(x: X, y: X, _: u8) -> X {
    unsafe { X { d: [x.d[0], y.d[0], x.d[1], y.d[1]] } }
}
pub fn punpckhdq(x: X, y: X, _: u8) -> X {
    unsafe { X { d: [x.d[2], y.d[2], x.d[3], y.d[3]] } }
}
pub fn punpcklqdq(x: X, y: X, _: u8) -> X {
    unsafe { X { q: [x.q[0], y.q[0]] } }
}
pub fn punpckhqdq(x: X, y: X, _: u8) -> X {
    unsafe { X { q: [x.q[1], y.q[1]] } }
}
pub fn packsswb(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..8 {
            r.sb[k] = x.sw[k].clamp(-128, 127) as i8;
            r.sb[8 + k] = y.sw[k].clamp(-128, 127) as i8;
        }
    }
    r
}
pub fn packuswb(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..8 {
            r.b[k] = x.sw[k].clamp(0, 255) as u8;
            r.b[8 + k] = y.sw[k].clamp(0, 255) as u8;
        }
    }
    r
}
pub fn packssdw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.sw[k] = x.sd[k].clamp(-32768, 32767) as i16;
            r.sw[4 + k] = y.sd[k].clamp(-32768, 32767) as i16;
        }
    }
    r
}
pub fn packusdw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.w[k] = x.sd[k].clamp(0, 65535) as u16;
            r.w[4 + k] = y.sd[k].clamp(0, 65535) as u16;
        }
    }
    r
}
pub fn pshufb(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..16 {
            r.b[k] = if y.b[k] & 0x80 != 0 { 0 } else { x.b[(y.b[k] & 15) as usize] };
        }
    }
    r
}
pub fn phaddw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.w[k] = x.w[2 * k].wrapping_add(x.w[2 * k + 1]);
            r.w[4 + k] = y.w[2 * k].wrapping_add(y.w[2 * k + 1]);
        }
    }
    r
}
pub fn phaddd(x: X, y: X, _: u8) -> X {
    unsafe { X { d: [x.d[0].wrapping_add(x.d[1]), x.d[2].wrapping_add(x.d[3]), y.d[0].wrapping_add(y.d[1]), y.d[2].wrapping_add(y.d[3])] } }
}
pub fn phaddsw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.sw[k] = x.sw[2 * k].saturating_add(x.sw[2 * k + 1]);
            r.sw[4 + k] = y.sw[2 * k].saturating_add(y.sw[2 * k + 1]);
        }
    }
    r
}
pub fn phsubw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.w[k] = x.w[2 * k].wrapping_sub(x.w[2 * k + 1]);
            r.w[4 + k] = y.w[2 * k].wrapping_sub(y.w[2 * k + 1]);
        }
    }
    r
}
pub fn phsubd(x: X, y: X, _: u8) -> X {
    unsafe { X { d: [x.d[0].wrapping_sub(x.d[1]), x.d[2].wrapping_sub(x.d[3]), y.d[0].wrapping_sub(y.d[1]), y.d[2].wrapping_sub(y.d[3])] } }
}
pub fn phsubsw(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.sw[k] = x.sw[2 * k].saturating_sub(x.sw[2 * k + 1]);
            r.sw[4 + k] = y.sw[2 * k].saturating_sub(y.sw[2 * k + 1]);
        }
    }
    r
}
pub fn phminposuw(_x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        let mut best = 0;
        for k in 1..8 {
            if y.w[k] < y.w[best] {
                best = k;
            }
        }
        r.w[0] = y.w[best];
        r.w[1] = best as u16;
    }
    r
}
pub fn pblendw(x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..8 {
            r.w[k] = if (imm >> k) & 1 != 0 { y.w[k] } else { x.w[k] };
        }
    }
    r
}
pub fn blendps(x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.d[k] = if (imm >> k) & 1 != 0 { y.d[k] } else { x.d[k] };
        }
    }
    r
}
pub fn blendpd(x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..2 {
            r.q[k] = if (imm >> k) & 1 != 0 { y.q[k] } else { x.q[k] };
        }
    }
    r
}
pub fn palignr(x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..16 {
            let idx = k + imm as usize;
            r.b[k] = if idx < 16 {
                y.b[idx]
            } else if idx < 32 {
                x.b[idx - 16]
            } else {
                0
            };
        }
    }
    r
}
pub fn pshufd(_x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.d[k] = y.d[((imm >> (2 * k)) & 3) as usize];
        }
    }
    r
}
pub fn pshufhw(_x: X, y: X, imm: u8) -> X {
    let mut r = y;
    unsafe {
        for k in 0..4 {
            r.w[4 + k] = y.w[4 + ((imm >> (2 * k)) & 3) as usize];
        }
    }
    r
}
pub fn pshuflw(_x: X, y: X, imm: u8) -> X {
    let mut r = y;
    unsafe {
        for k in 0..4 {
            r.w[k] = y.w[((imm >> (2 * k)) & 3) as usize];
        }
    }
    r
}
pub fn shufps(x: X, y: X, imm: u8) -> X {
    unsafe { X { d: [x.d[(imm & 3) as usize], x.d[((imm >> 2) & 3) as usize], y.d[((imm >> 4) & 3) as usize], y.d[((imm >> 6) & 3) as usize]] } }
}
pub fn shufpd(x: X, y: X, imm: u8) -> X {
    unsafe { X { q: [x.q[(imm & 1) as usize], y.q[((imm >> 1) & 1) as usize]] } }
}
pub fn vpermilps_var(x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.d[k] = x.d[(y.d[k] & 3) as usize];
        }
    }
    r
}
pub fn vpermilpd_var(x: X, y: X, _: u8) -> X {
    unsafe { X { q: [x.q[((y.q[0] >> 1) & 1) as usize], x.q[((y.q[1] >> 1) & 1) as usize]] } }
}
pub fn vpermilpd_imm(_x: X, y: X, imm: u8) -> X {
    unsafe { X { q: [y.q[(imm & 1) as usize], y.q[((imm >> 1) & 1) as usize]] } }
}
pub fn movsldup(_x: X, y: X, _: u8) -> X {
    unsafe { X { d: [y.d[0], y.d[0], y.d[2], y.d[2]] } }
}
pub fn movshdup(_x: X, y: X, _: u8) -> X {
    unsafe { X { d: [y.d[1], y.d[1], y.d[3], y.d[3]] } }
}
pub fn movddup(_x: X, y: X, _: u8) -> X {
    unsafe { X { q: [y.q[0], y.q[0]] } }
}
pub fn pclmulqdq(x: X, y: X, imm: u8) -> X {
    unsafe {
        let a = x.q[(imm & 1) as usize];
        let b = y.q[((imm >> 4) & 1) as usize];
        let mut r = 0u128;
        for k in 0..64 {
            if (b >> k) & 1 != 0 {
                r ^= (a as u128) << k;
            }
        }
        X { q: [r as u64, (r >> 64) as u64] }
    }
}

pub fn psllw(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    if c < 16 {
        unsafe {
            for k in 0..8 {
                r.w[k] = x.w[k] << c;
            }
        }
    }
    r
}
pub fn psrlw(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    if c < 16 {
        unsafe {
            for k in 0..8 {
                r.w[k] = x.w[k] >> c;
            }
        }
    }
    r
}
pub fn psraw(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..8 {
            r.sw[k] = x.sw[k] >> c.min(15);
        }
    }
    r
}
pub fn pslld(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    if c < 32 {
        unsafe {
            for k in 0..4 {
                r.d[k] = x.d[k] << c;
            }
        }
    }
    r
}
pub fn psrld(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    if c < 32 {
        unsafe {
            for k in 0..4 {
                r.d[k] = x.d[k] >> c;
            }
        }
    }
    r
}
pub fn psrad(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.sd[k] = x.sd[k] >> c.min(31);
        }
    }
    r
}
pub fn psllq(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    if c < 64 {
        unsafe {
            r.q = [x.q[0] << c, x.q[1] << c];
        }
    }
    r
}
pub fn psrlq(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    if c < 64 {
        unsafe {
            r.q = [x.q[0] >> c, x.q[1] >> c];
        }
    }
    r
}
pub fn pslldq(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in (c as usize).min(16)..16 {
            r.b[k] = x.b[k - c as usize];
        }
    }
    r
}
pub fn psrldq(x: X, _y: X, c: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in (c as usize).min(16)..16 {
            r.b[k - c as usize] = x.b[k];
        }
    }
    r
}

pub fn round32(x: f32, mode: u8) -> f32 {
    if x.is_nan() {
        return f32::from_bits(x.to_bits() | 0x0040_0000);
    }
    match mode & 3 {
        0 => x.round_ties_even(),
        1 => x.floor(),
        2 => x.ceil(),
        _ => x.trunc(),
    }
}
pub fn round64(x: f64, mode: u8) -> f64 {
    if x.is_nan() {
        return f64::from_bits(x.to_bits() | 0x0008_0000_0000_0000);
    }
    match mode & 3 {
        0 => x.round_ties_even(),
        1 => x.floor(),
        2 => x.ceil(),
        _ => x.trunc(),
    }
}
pub fn f32_i32(x: f32) -> i32 {
    if x.is_nan() || x >= 2147483648.0 || x < -2147483648.0 {
        i32::MIN
    } else {
        x as i32
    }
}
pub fn f32_i64(x: f32) -> i64 {
    if x.is_nan() || x >= 9223372036854775808.0 || x < -9223372036854775808.0 {
        i64::MIN
    } else {
        x as i64
    }
}
pub fn f64_i32(x: f64) -> i32 {
    if x.is_nan() || x >= 2147483648.0 || x < -2147483648.0 {
        i32::MIN
    } else {
        x as i32
    }
}
pub fn f64_i64(x: f64) -> i64 {
    if x.is_nan() || x >= 9223372036854775808.0 || x < -9223372036854775808.0 {
        i64::MIN
    } else {
        x as i64
    }
}
pub fn f32_f64(x: f32) -> f64 {
    if x.is_nan() {
        let b = x.to_bits() as u64;
        f64::from_bits(((b >> 31) << 63) | 0x7ff8_0000_0000_0000 | ((b & 0x003f_ffff) << 29))
    } else {
        x as f64
    }
}
pub fn f64_f32(x: f64) -> f32 {
    if x.is_nan() {
        let b = x.to_bits();
        f32::from_bits((((b >> 63) as u32) << 31) | 0x7fc0_0000 | ((b >> 29) as u32 & 0x003f_ffff))
    } else {
        x as f32
    }
}

#[inline(always)]
pub fn fcmp<T: PartialOrd>(pred: u8, a: T, b: T) -> bool {
    use core::cmp::Ordering::*;
    let o = a.partial_cmp(&b);
    let (lt, eq, gt, un) = (o == Some(Less), o == Some(Equal), o == Some(Greater), o.is_none());
    match pred & 15 {
        0 => eq,
        1 => lt,
        2 => lt || eq,
        3 => un,
        4 => !eq,
        5 => !lt,
        6 => !(lt || eq),
        7 => !un,
        8 => eq || un,
        9 => lt || un,
        10 => lt || eq || un,
        11 => false,
        12 => lt || gt,
        13 => gt || eq,
        14 => gt,
        _ => true,
    }
}

macro_rules! fl {
    ($m:ident, $t:ty, $u:ty, $quiet:expr, $indef:expr) => {
        pub mod $m {
            #[inline(always)]
            pub fn quiet(a: $t) -> $t {
                <$t>::from_bits(a.to_bits() | $quiet)
            }
            #[inline(always)]
            pub fn fix(r: $t, a: $t, b: $t) -> $t {
                if r.is_nan() {
                    if a.is_nan() {
                        quiet(a)
                    } else if b.is_nan() {
                        quiet(b)
                    } else {
                        <$t>::from_bits($indef)
                    }
                } else {
                    r
                }
            }
            #[inline(always)]
            pub fn add(a: $t, b: $t) -> $t {
                fix(a + b, a, b)
            }
            #[inline(always)]
            pub fn sub(a: $t, b: $t) -> $t {
                fix(a - b, a, b)
            }
            #[inline(always)]
            pub fn mul(a: $t, b: $t) -> $t {
                fix(a * b, a, b)
            }
            #[inline(always)]
            pub fn div(a: $t, b: $t) -> $t {
                fix(a / b, a, b)
            }
            #[inline(always)]
            pub fn min(a: $t, b: $t) -> $t {
                if a < b {
                    a
                } else {
                    b
                }
            }
            #[inline(always)]
            pub fn max(a: $t, b: $t) -> $t {
                if a > b {
                    a
                } else {
                    b
                }
            }
            #[inline(always)]
            pub fn sqrt(_a: $t, b: $t) -> $t {
                if b.is_nan() {
                    quiet(b)
                } else if b < 0.0 {
                    <$t>::from_bits($indef)
                } else {
                    b.sqrt()
                }
            }
            #[inline(always)]
            pub fn fma(a: $t, b: $t, c: $t, neg_mul: bool, neg_add: bool) -> $t {
                let x = if neg_mul { -a } else { a };
                let z = if neg_add { -c } else { c };
                let r = x.mul_add(b, z);
                if r.is_nan() {
                    if a.is_nan() {
                        quiet(a)
                    } else if b.is_nan() {
                        quiet(b)
                    } else if c.is_nan() {
                        quiet(c)
                    } else {
                        <$t>::from_bits($indef)
                    }
                } else {
                    r
                }
            }
            pub fn mask(v: bool) -> $t {
                <$t>::from_bits(if v { <$u>::MAX } else { 0 })
            }
        }
    };
}
fl!(s, f32, u32, 0x0040_0000, 0xffc0_0000);
fl!(dd, f64, u64, 0x0008_0000_0000_0000, 0xfff8_0000_0000_0000);

macro_rules! fpk {
    ($n:ident, $f:ident, $m:ident, $op:ident) => {
        pub fn $n(x: X, y: X, _: u8) -> X {
            let mut r = X::Z;
            unsafe {
                for k in 0..x.$f.len() {
                    r.$f[k] = $m::$op(x.$f[k], y.$f[k]);
                }
            }
            r
        }
    };
}
fpk!(addps, f, s, add);
fpk!(subps, f, s, sub);
fpk!(mulps, f, s, mul);
fpk!(divps, f, s, div);
fpk!(minps, f, s, min);
fpk!(maxps, f, s, max);
fpk!(sqrtps, f, s, sqrt);
fpk!(addpd, g, dd, add);
fpk!(subpd, g, dd, sub);
fpk!(mulpd, g, dd, mul);
fpk!(divpd, g, dd, div);
fpk!(minpd, g, dd, min);
fpk!(maxpd, g, dd, max);
fpk!(sqrtpd, g, dd, sqrt);

pub fn rcpps(_x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.f[k] = s::div(1.0, y.f[k]);
        }
    }
    r
}
pub fn rsqrtps(_x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.f[k] = s::div(1.0, s::sqrt(0.0, y.f[k]));
        }
    }
    r
}
pub fn cmpps(x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.d[k] = if fcmp(imm, x.f[k], y.f[k]) { u32::MAX } else { 0 };
        }
    }
    r
}
pub fn cmppd(x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..2 {
            r.q[k] = if fcmp(imm, x.g[k], y.g[k]) { u64::MAX } else { 0 };
        }
    }
    r
}
pub fn addsubps(x: X, y: X, _: u8) -> X {
    unsafe { X { f: [s::sub(x.f[0], y.f[0]), s::add(x.f[1], y.f[1]), s::sub(x.f[2], y.f[2]), s::add(x.f[3], y.f[3])] } }
}
pub fn addsubpd(x: X, y: X, _: u8) -> X {
    unsafe { X { g: [dd::sub(x.g[0], y.g[0]), dd::add(x.g[1], y.g[1])] } }
}
pub fn haddps(x: X, y: X, _: u8) -> X {
    unsafe { X { f: [s::add(x.f[0], x.f[1]), s::add(x.f[2], x.f[3]), s::add(y.f[0], y.f[1]), s::add(y.f[2], y.f[3])] } }
}
pub fn hsubps(x: X, y: X, _: u8) -> X {
    unsafe { X { f: [s::sub(x.f[0], x.f[1]), s::sub(x.f[2], x.f[3]), s::sub(y.f[0], y.f[1]), s::sub(y.f[2], y.f[3])] } }
}
pub fn haddpd(x: X, y: X, _: u8) -> X {
    unsafe { X { g: [dd::add(x.g[0], x.g[1]), dd::add(y.g[0], y.g[1])] } }
}
pub fn hsubpd(x: X, y: X, _: u8) -> X {
    unsafe { X { g: [dd::sub(x.g[0], x.g[1]), dd::sub(y.g[0], y.g[1])] } }
}
pub fn dpps(x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        let mut t = [0f32; 4];
        for k in 0..4 {
            if (imm >> (4 + k)) & 1 != 0 {
                t[k] = s::mul(x.f[k], y.f[k]);
            }
        }
        let sum = s::add(s::add(t[0], t[1]), s::add(t[2], t[3]));
        for k in 0..4 {
            if (imm >> k) & 1 != 0 {
                r.f[k] = sum;
            }
        }
    }
    r
}
pub fn dppd(x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    unsafe {
        let mut t = [0f64; 2];
        for k in 0..2 {
            if (imm >> (4 + k)) & 1 != 0 {
                t[k] = dd::mul(x.g[k], y.g[k]);
            }
        }
        let sum = dd::add(t[0], t[1]);
        for k in 0..2 {
            if (imm >> k) & 1 != 0 {
                r.g[k] = sum;
            }
        }
    }
    r
}
pub fn roundps(_x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    let mode = if imm & 4 != 0 { 0 } else { imm & 3 };
    unsafe {
        for k in 0..4 {
            r.f[k] = round32(y.f[k], mode);
        }
    }
    r
}
pub fn roundpd(_x: X, y: X, imm: u8) -> X {
    let mut r = X::Z;
    let mode = if imm & 4 != 0 { 0 } else { imm & 3 };
    unsafe {
        for k in 0..2 {
            r.g[k] = round64(y.g[k], mode);
        }
    }
    r
}
pub fn cvtdq2ps(_x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.f[k] = y.sd[k] as f32;
        }
    }
    r
}
pub fn cvtps2dq(_x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.sd[k] = f32_i32(y.f[k].round_ties_even());
        }
    }
    r
}
pub fn cvttps2dq(_x: X, y: X, _: u8) -> X {
    let mut r = X::Z;
    unsafe {
        for k in 0..4 {
            r.sd[k] = f32_i32(y.f[k]);
        }
    }
    r
}
