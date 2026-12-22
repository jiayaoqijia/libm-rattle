// Copyright 2026 The libm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, through `crate::unary64`, `crate::binary64`, `crate::unary32` and `crate::binary32`, so
// what it writes says where they differ. A NaN is written as `nan`, whatever its bits.

pub const GROUPS: usize = 18;

pub const NAMES: [&str; 18] = [
    "fabs", "copysign", "sqrt", "fmin", "fmax", "fdim", "trunc", "floor", "ceil", "fabsf", "copysignf", "sqrtf", "fminf",
    "fmaxf", "fdimf", "truncf", "floorf", "ceilf",
];

// Whether the function takes two arguments.
const PAIR: [bool; 9] = [false, true, false, true, true, true, false, false, false];

// How many cases of each kind a function has.
pub const COUNT: usize = 60000;

const SPECIAL64: [u64; 26] = [
    0, 0x8000_0000_0000_0000, 0x7ff0_0000_0000_0000, 0xfff0_0000_0000_0000, 0x7ff8_0000_0000_0000,
    0xfff8_0000_0000_0000, 0x7ff0_0000_0000_0001, 0x3ff0_0000_0000_0000, 0xbff0_0000_0000_0000, 0x3fe0_0000_0000_0000,
    0xbfe0_0000_0000_0000, 0x3ff8_0000_0000_0000, 0xbff8_0000_0000_0000, 0x4330_0000_0000_0000, 0x4340_0000_0000_0000,
    0x432f_ffff_ffff_ffff, 0xc32f_ffff_ffff_ffff, 0x7fef_ffff_ffff_ffff, 1, 0x8000_0000_0000_0001,
    0x000f_ffff_ffff_ffff, 0x0010_0000_0000_0000, 0x3fef_ffff_ffff_ffff, 0xbfef_ffff_ffff_ffff, 0x4000_0000_0000_0001,
    0xc00f_ffff_ffff_ffff,
];

const SPECIAL32: [u32; 26] = [
    0, 0x8000_0000, 0x7f80_0000, 0xff80_0000, 0x7fc0_0000, 0xffc0_0000, 0x7f80_0001, 0x3f80_0000, 0xbf80_0000,
    0x3f00_0000, 0xbf00_0000, 0x3fc0_0000, 0xbfc0_0000, 0x4b00_0000, 0x4b80_0000, 0x4aff_ffff, 0xcaff_ffff, 0x7f7f_ffff,
    1, 0x8000_0001, 0x007f_ffff, 0x0080_0000, 0x3f7f_ffff, 0xbf7f_ffff, 0x4000_0001, 0xc07f_ffff,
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

    // Any pattern, or one whose value is near 1 to 2 ^ 60, where the whole part has most to do.
    fn pattern64(&mut self) -> u64 {
        let r = self.next();
        if r % 2 == 0 {
            self.next()
        } else {
            let field = 1000 + (self.next() % 90);
            (r & 0x8000_0000_0000_0000) | (field << 52) | (self.next() >> 12)
        }
    }

    fn pattern32(&mut self) -> u32 {
        let r = self.next();
        if r % 2 == 0 {
            (self.next() >> 32) as u32
        } else {
            let field = 110 + (self.next() % 50);
            ((r >> 32) as u32 & 0x8000_0000) | ((field as u32) << 23) | ((self.next() >> 41) as u32)
        }
    }
}

fn show64(x: f64) -> String {
    if x.is_nan() {
        String::from("nan")
    } else {
        format!("{}", x.to_bits())
    }
}

fn show32(x: f32) -> String {
    if x.is_nan() {
        String::from("nan")
    } else {
        format!("{}", x.to_bits())
    }
}

fn wide(lines: &mut Vec<String>, f: usize, a: u64, b: u64) {
    let x = f64::from_bits(a);
    let y = f64::from_bits(b);
    if PAIR[f] {
        lines.push(format!("{} {} {} {}", NAMES[f], a, b, show64(crate::binary64(f, x, y))));
    } else {
        lines.push(format!("{} {} {}", NAMES[f], a, show64(crate::unary64(f, x))));
    }
}

fn narrow(lines: &mut Vec<String>, f: usize, a: u32, b: u32) {
    let x = f32::from_bits(a);
    let y = f32::from_bits(b);
    if PAIR[f] {
        lines.push(format!("{} {} {} {}", NAMES[f + 9], a, b, show32(crate::binary32(f, x, y))));
    } else {
        lines.push(format!("{} {} {}", NAMES[f + 9], a, show32(crate::unary32(f, x))));
    }
}

// The lines of one function: the special values, every pair of them, and random patterns.
pub fn group(number: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut st = Stream::new(0x2545_f491_4f6c_dd1d + number as u64);
    if number < 9 {
        let f = number;
        let mut i = 0;
        while i < 26 {
            let mut j = 0;
            while j < 26 {
                if PAIR[f] || j == 0 {
                    wide(&mut lines, f, SPECIAL64[i], SPECIAL64[j]);
                }
                j += 1;
            }
            i += 1;
        }
        let mut c = 0;
        while c < COUNT {
            let a = st.pattern64();
            let b = if st.next() % 4 == 0 { a ^ 0x8000_0000_0000_0000 } else { st.pattern64() };
            wide(&mut lines, f, a, b);
            c += 1;
        }
    } else {
        let f = number - 9;
        let mut i = 0;
        while i < 26 {
            let mut j = 0;
            while j < 26 {
                if PAIR[f] || j == 0 {
                    narrow(&mut lines, f, SPECIAL32[i], SPECIAL32[j]);
                }
                j += 1;
            }
            i += 1;
        }
        let mut c = 0;
        while c < COUNT {
            let a = st.pattern32();
            let b = if st.next() % 4 == 0 { a ^ 0x8000_0000 } else { st.pattern32() };
            narrow(&mut lines, f, a, b);
            c += 1;
        }
    }
    lines
}
