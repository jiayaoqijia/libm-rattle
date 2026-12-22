// Copyright 2026 The libm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `libm` 0.2.16 gives for each case of `tests/vector_test/src/cases.rs`, one line for each
//! case.

use std::io::Write;

#[path = "../../vector_test/src/cases.rs"]
mod cases;

#[path = "../../vector_test/src/approx.rs"]
mod approx;

pub fn unary64(f: usize, x: f64) -> f64 {
    match f {
        0 => libm::fabs(x),
        2 => libm::sqrt(x),
        6 => libm::trunc(x),
        7 => libm::floor(x),
        _ => libm::ceil(x),
    }
}

pub fn binary64(f: usize, x: f64, y: f64) -> f64 {
    match f {
        1 => libm::copysign(x, y),
        3 => libm::fmin(x, y),
        4 => libm::fmax(x, y),
        _ => libm::fdim(x, y),
    }
}

pub fn unary32(f: usize, x: f32) -> f32 {
    match f {
        0 => libm::fabsf(x),
        2 => libm::sqrtf(x),
        6 => libm::truncf(x),
        7 => libm::floorf(x),
        _ => libm::ceilf(x),
    }
}

pub fn binary32(f: usize, x: f32, y: f32) -> f32 {
    match f {
        1 => libm::copysignf(x, y),
        3 => libm::fminf(x, y),
        4 => libm::fmaxf(x, y),
        _ => libm::fdimf(x, y),
    }
}

pub fn approx64(f: usize, x: f64, y: f64, n: i32) -> f64 {
    let _ = (y, n);
    match f {
        0 => libm::exp(x),
        1 => libm::log(x),
        2 => libm::scalbn(x, n),
        3 => libm::sin(x),
        4 => libm::cos(x),
        5 => libm::tan(x),
        6 => libm::sincos(x).0,
        7 => libm::sincos(x).1,
        8 => libm::pow(x, y),
        9 => libm::asin(x),
        10 => libm::acos(x),
        11 => libm::atan(x),
        12 => libm::atan2(x, y),
        13 => libm::hypot(x, y),
        14 => libm::cbrt(x),
        15 => libm::exp2(x),
        16 => libm::expm1(x),
        17 => libm::log2(x),
        18 => libm::log10(x),
        19 => libm::log1p(x),
        20 => libm::sinh(x),
        21 => libm::cosh(x),
        22 => libm::tanh(x),
        23 => libm::rint(x),
        24 => libm::round(x),
        25 => libm::roundeven(x),
        26 => libm::fmod(x, y),
        27 => libm::remainder(x, y),
        28 => libm::remquo(x, y).0,
        29 => libm::remquo(x, y).1 as f64,
        30 => libm::frexp(x).0,
        31 => libm::frexp(x).1 as f64,
        32 => libm::modf(x).0,
        33 => libm::modf(x).1,
        34 => libm::ilogb(x) as f64,
        _ => libm::nextafter(x, y),
    }
}

pub fn approx32(f: usize, x: f32, y: f32, n: i32) -> f32 {
    let _ = (y, n);
    match f {
        0 => libm::expf(x),
        1 => libm::logf(x),
        2 => libm::scalbnf(x, n),
        3 => libm::sinf(x),
        4 => libm::cosf(x),
        5 => libm::tanf(x),
        6 => libm::sincosf(x).0,
        7 => libm::sincosf(x).1,
        8 => libm::powf(x, y),
        9 => libm::asinf(x),
        10 => libm::acosf(x),
        11 => libm::atanf(x),
        12 => libm::atan2f(x, y),
        13 => libm::hypotf(x, y),
        14 => libm::cbrtf(x),
        15 => libm::exp2f(x),
        16 => libm::expm1f(x),
        17 => libm::log2f(x),
        18 => libm::log10f(x),
        19 => libm::log1pf(x),
        20 => libm::sinhf(x),
        21 => libm::coshf(x),
        22 => libm::tanhf(x),
        23 => libm::rintf(x),
        24 => libm::roundf(x),
        25 => libm::roundevenf(x),
        26 => libm::fmodf(x, y),
        27 => libm::remainderf(x, y),
        28 => libm::remquof(x, y).0,
        29 => libm::remquof(x, y).1 as f32,
        30 => libm::frexpf(x).0,
        31 => libm::frexpf(x).1 as f32,
        32 => libm::modff(x).0,
        33 => libm::modff(x).1,
        34 => libm::ilogbf(x) as f32,
        _ => libm::nextafterf(x, y),
    }
}

// With two numbers, a group and a chunk of `approx.rs`, it writes that chunk case by case.
fn main() {
    let every: Vec<String> = std::env::args().collect();
    if every.len() > 1 && every[1] == "every" {
        // All 2^32 inputs of the f32 functions named after `every`, one digest each, to compare with tests/oracle.
        for name in &every[2..] {
            match approx::every32(name) {
                Some(line) => println!("{}", line),
                None => println!("{}: no f32 function of one argument", name),
            }
        }
        return;
    }
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
        }
    }
    let args: Vec<String> = std::env::args().collect();
    let (group, chunk) = if args.len() == 3 {
        (args[1].parse().unwrap(), args[2].parse().unwrap())
    } else {
        (usize::MAX, usize::MAX)
    };
    for number in 0..approx::GROUPS {
        let detail = if number == group { chunk } else { usize::MAX };
        for line in approx::group(number, detail) {
            writeln!(out, "{}", line).unwrap();
        }
    }
}
