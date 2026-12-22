// Copyright 2026 The libm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the functions that round an approximation, and of `scalbn`. Like `cases.rs`, this file compiles
// against this library and against the Rust crate, through `crate::approx64` and `crate::approx32`. Special values
// and the edges of each function get a line each, with the result's bits or `nan`. The random cases come in chunks
// of `CHUNK`, each with a line that holds a digest of its results; `detail` names a chunk to write case by case.

pub const NAMES64: [&str; 36] = [
    "exp", "log", "scalbn", "sin", "cos", "tan", "sincos.0", "sincos.1", "pow", "asin", "acos", "atan", "atan2",
    "hypot", "cbrt", "exp2", "expm1", "log2", "log10", "log1p", "sinh", "cosh", "tanh", "rint", "round",
    "roundeven", "fmod", "remainder", "remquo.0", "remquo.1", "frexp.0", "frexp.1", "modf.0", "modf.1", "ilogb",
    "nextafter",
];
pub const NAMES32: [&str; 36] = [
    "expf", "logf", "scalbnf", "sinf", "cosf", "tanf", "sincosf.0", "sincosf.1", "powf", "asinf", "acosf", "atanf",
    "atan2f", "hypotf", "cbrtf", "exp2f", "expm1f", "log2f", "log10f", "log1pf", "sinhf", "coshf", "tanhf",
    "rintf", "roundf", "roundevenf", "fmodf", "remainderf", "remquof.0", "remquof.1", "frexpf.0", "frexpf.1",
    "modff.0", "modff.1", "ilogbf", "nextafterf",
];

// 0: one argument, 1: two, 2: a float and an i32.
const KIND64: [usize; 36] = [
    0, 0, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1,
];
const KIND32: [usize; 36] = [
    0, 0, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 1,
];

pub const GROUPS: usize = 72;

pub const COUNT: usize = 1000000;
pub const CHUNK: usize = 1000;

const SPECIAL64: [u64; 40] = [
    0, 0x8000_0000_0000_0000, 0x7ff0_0000_0000_0000, 0xfff0_0000_0000_0000, 0x7ff8_0000_0000_0000,
    0xfff8_0000_0000_0000, 0x7ff0_0000_0000_0001, 0x3ff0_0000_0000_0000, 0xbff0_0000_0000_0000, 0x3fe0_0000_0000_0000,
    0xbfe0_0000_0000_0000, 0x4000_0000_0000_0000, 0xc000_0000_0000_0000, 0x4330_0000_0000_0000, 0x7fef_ffff_ffff_ffff,
    0xffef_ffff_ffff_ffff, 1, 0x8000_0000_0000_0001, 0x000f_ffff_ffff_ffff, 0x0010_0000_0000_0000,
    0x3fef_ffff_ffff_ffff, 0x3ff0_0000_0000_0001, 0x3fe6_2e42_fefa_39ef, 0x4086_2e42_fefa_39ef, 0x4086_232b_dd7a_bcd2,
    0xc086_232b_dd7a_bcd2, 0xc087_4910_d52d_3051, 0xc087_4910_d52d_3052, 0x3e30_0000_0000_0000, 0x3fd6_2e42_0000_0000,
    0x3ff0_a2b2_0000_0000, 0x3fe9_21fb_5444_2d18, 0x3ff9_21fb_5444_2d18, 0x4009_21fb_5444_2d18, 0x4012_d97c_7f33_72fe,
    0x4415_af1d_78b5_8c40, 0x7fe0_0000_0000_0000, 0x3fe6_a09e_667f_3bcd, 0x3ff6_a09e_667f_3bcd, 0x4024_0000_0000_0000,
];

const SPECIAL32: [u32; 32] = [
    0, 0x8000_0000, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0xffc0_0000, 0x7f80_0001, 0x3f80_0000, 0xbf80_0000,
    0x3f00_0000, 0xbf00_0000, 0x4000_0000, 0xc000_0000, 0x4b00_0000, 0x7f7f_ffff, 0xff7f_ffff, 1, 0x8000_0001,
    0x007f_ffff, 0x0080_0000, 0x3f7f_ffff, 0x3f80_0001, 0x42b1_7218, 0x42ae_ac50, 0xc2ae_ac50, 0xc2cf_f1b5, 0x3eb1_7218,
    0x3f85_1592, 0x3f49_0fdb, 0x3fc9_0fdb, 0x4049_0fdb, 0x4b80_0000,
];

const INTS: [i32; 16] = [
    0, 1, -1, 52, -52, 1023, 1024, -1022, -1023, -1074, -1075, 2046, -2098, 2147483647, -2147483648, 3000,
];

struct Stream {
    state: u64,
}

impl Stream {
    fn new(seed: u64) -> Stream {
        Stream { state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    // Any pattern; or one of 2^-10 to 2^11 in size, where most functions do most; or one near 1.
    fn pattern64(&mut self) -> u64 {
        let r = self.next();
        let k = r % 3;
        if k == 0 {
            self.next()
        } else if k == 1 {
            let field = 1013 + (self.next() % 22);
            (r & 0x8000_0000_0000_0000) | (field << 52) | (self.next() >> 12)
        } else {
            let field = 1020 + (self.next() % 5);
            (r & 0x8000_0000_0000_0000) | (field << 52) | (self.next() >> 12)
        }
    }

    fn pattern32(&mut self) -> u32 {
        let r = self.next();
        let k = r % 3;
        if k == 0 {
            (self.next() >> 32) as u32
        } else if k == 1 {
            let field = 117 + (self.next() % 22);
            ((r >> 32) as u32 & 0x8000_0000) | ((field as u32) << 23) | ((self.next() >> 41) as u32)
        } else {
            let field = 124 + (self.next() % 5);
            ((r >> 32) as u32 & 0x8000_0000) | ((field as u32) << 23) | ((self.next() >> 41) as u32)
        }
    }

    fn int(&mut self) -> i32 {
        let r = self.next();
        if r % 8 == 0 {
            (self.next() >> 32) as u32 as i32
        } else {
            ((self.next() % 4400) as i32) - 2200
        }
    }
}

fn bits64(x: f64) -> u64 {
    if x.is_nan() { 1 } else { x.to_bits() }
}

fn bits32(x: f32) -> u64 {
    if x.is_nan() { 1 } else { x.to_bits() as u64 }
}

fn show(bits: u64) -> String {
    if bits == 1 {
        String::from("nan")
    } else {
        format!("{}", bits)
    }
}

fn fold(digest: u64, bits: u64) -> u64 {
    (digest ^ bits).wrapping_mul(0x0000_0100_0000_01b3).rotate_left(17)
}

fn one64(f: usize, a: u64, b: u64, n: i32) -> u64 {
    bits64(crate::approx64(f, f64::from_bits(a), f64::from_bits(b), n))
}

fn one32(f: usize, a: u32, b: u32, n: i32) -> u64 {
    bits32(crate::approx32(f, f32::from_bits(a), f32::from_bits(b), n))
}

// For `every NAME…`: the digest of an f32 function of one argument over all 2^32 inputs, or None for another name.
pub fn every32(name: &str) -> Option<String> {
    let mut f = 0;
    while f < NAMES32.len() && (NAMES32[f] != name || KIND32[f] != 0) {
        f += 1;
    }
    if f == NAMES32.len() {
        return None;
    }
    let mut digest: u64 = 0;
    let mut a: u64 = 0;
    while a < 1 << 32 {
        digest = fold(digest, one32(f, a as u32, 0, 0));
        a += 1;
    }
    Some(format!("{} every {}", name, digest))
}

// The lines of one function. `detail` is the number of a chunk to write case by case, or anything larger.
pub fn group(number: usize, detail: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut st = Stream::new(0x6a09_e667_f3bc_c908 + number as u64);
    let wide = number < NAMES64.len();
    let f = if wide { number } else { number - NAMES64.len() };
    let name = if wide { NAMES64[f] } else { NAMES32[f] };
    let kind = if wide { KIND64[f] } else { KIND32[f] };
    let specials = if wide { SPECIAL64.len() } else { SPECIAL32.len() };
    let mut i = 0;
    while i < specials {
        let a = if wide { SPECIAL64[i] } else { SPECIAL32[i] as u64 };
        let mut j = 0;
        let others = if kind == 0 { 1 } else if kind == 1 { specials } else { INTS.len() };
        while j < others {
            let b = if kind == 1 { if wide { SPECIAL64[j] } else { SPECIAL32[j] as u64 } } else { 0 };
            let n = if kind == 2 { INTS[j] } else { 0 };
            let r = if wide { one64(f, a, b, n) } else { one32(f, a as u32, b as u32, n) };
            lines.push(format!("{} {} {} {} {}", name, a, b, n, show(r)));
            j += 1;
        }
        i += 1;
    }
    let mut chunk = 0;
    while chunk * CHUNK < COUNT {
        let mut digest: u64 = 0;
        let mut c = 0;
        while c < CHUNK {
            let (a, b) = if wide {
                let a = st.pattern64();
                let b = if st.next() % 4 == 0 { a ^ 0x8000_0000_0000_0000 } else { st.pattern64() };
                // Of two arguments, a quarter of the second are whole numbers, for pow of a negative x.
                let b = if kind == 1 && st.next() % 4 == 1 {
                    ((st.next() % 81) as f64 - 40.0).to_bits()
                } else {
                    b
                };
                (a, b)
            } else {
                let a = st.pattern32() as u64;
                let b = if st.next() % 4 == 0 { a ^ 0x8000_0000 } else { st.pattern32() as u64 };
                let b = if kind == 1 && st.next() % 4 == 1 {
                    ((st.next() % 81) as f32 - 40.0).to_bits() as u64
                } else {
                    b
                };
                (a, b)
            };
            let n = if kind == 2 { st.int() } else { 0 };
            let r = if wide { one64(f, a, b, n) } else { one32(f, a as u32, b as u32, n) };
            if chunk == detail {
                lines.push(format!("{} {} {} {} {}", name, a, b, n, show(r)));
            }
            digest = fold(digest, r);
            c += 1;
        }
        lines.push(format!("{} chunk {} {}", name, chunk, digest));
        chunk += 1;
    }
    lines
}
