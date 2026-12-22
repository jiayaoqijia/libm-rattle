// Copyright 2026 The libm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Goes over the cases and compares each line with that of the file named on the command line, which tests/oracle
// wrote. Two more numbers, a group of `approx.rs` and a chunk, write that chunk case by case, as the oracle does.

mod approx;
mod cases;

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

// The number that the text is made of, or 0.
fn number_of(text: &str) -> usize {
    let mut n: usize = 0;
    for b in text.bytes() {
        if b >= b'0' && b <= b'9' && n < 100000000 {
            n = n * 10 + (b - b'0') as usize;
        }
    }
    n
}

// Whether a line is the digest of a chunk: its second word is `chunk`.
fn is_chunk(line: &[u8]) -> bool {
    let mut i = 0;
    while i < line.len() && line[i] != b' ' {
        i += 1;
    }
    i + 6 < line.len() && &line[i + 1..i + 6] == b"chunk"
}

// The end of the line that starts at `from`.
fn line_end(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b'\n' {
        i += 1;
    }
    i
}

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
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let (group, chunk) = match (std::env::args().nth(2), std::env::args().nth(3)) {
        (Some(g), Some(c)) => (number_of(&g), number_of(&c)),
        _ => (usize::MAX, usize::MAX),
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut from = 0;
    let mut number = 0;
    while number < cases::GROUPS + approx::GROUPS {
        let (lines, name) = if number < cases::GROUPS {
            (cases::group(number), cases::NAMES[number])
        } else {
            let g = number - cases::GROUPS;
            let detail = if g == group { chunk } else { usize::MAX };
            let wide = approx::NAMES64.len();
            let name = if g < wide { approx::NAMES64[g] } else { approx::NAMES32[g - wide] };
            (approx::group(g, detail), name)
        };
        let mut wrong = 0;
        let mut count = 0;
        for line in &lines {
            // A line of a chunk stands for that many cases.
            let weight = if is_chunk(line.as_bytes()) { approx::CHUNK } else { 1 };
            count += weight;
            let end = line_end(&data, from);
            if from < data.len() && line.as_bytes() == &data[from..end] {
                passed += weight;
            } else {
                failed += weight;
                wrong += weight;
                if wrong <= 3 * approx::CHUNK {
                    println!("wrong: {}", line);
                    if from < data.len() {
                        println!("   not: {}", String::from_utf8_lossy(&data[from..end]));
                    }
                }
            }
            from = end + 1;
        }
        println!("{:<10} {:>8} cases, {} wrong", name, count, wrong);
        number += 1;
    }
    if from < data.len() {
        println!("the file has more lines than there are cases");
        failed += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
