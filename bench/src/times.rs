// Copyright 2026 The libm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the functions. This file also compiles against the Rust crate `libm`, through `crate::unary64`,
// `crate::binary64` and `crate::unary32`, with which it compares: see README.md.

use std::hint::black_box;
use std::time::Instant;

// `best` is the time of all rounds together, each with `each` items.
fn report(name: &str, best: u64, rounds: usize, each: usize) {
    let hundredths = best * 100 / (rounds * each) as u64;
    println!("{:<18} {:>7}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 15;
const ROUNDS: usize = 200;
const COUNT: usize = 4096;

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 11
}

fn one(name: &str, f: usize, xs: &Vec<f64>) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for x in black_box(xs) {
                sum = sum.wrapping_add(crate::unary64(f, *x).to_bits());
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, ROUNDS, xs.len());
}

fn two(name: &str, f: usize, xs: &Vec<f64>, ys: &Vec<f64>) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            let mut i = 0;
            while i < xs.len() {
                sum = sum.wrapping_add(crate::binary64(f, black_box(xs[i]), black_box(ys[i])).to_bits());
                i += 1;
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, ROUNDS, xs.len());
}

pub fn all() {
    let mut state = 20261223;
    let mut xs: Vec<f64> = Vec::new();
    let mut ys: Vec<f64> = Vec::new();
    let mut zs: Vec<f32> = Vec::new();
    for _ in 0..COUNT {
        // Values from -1000 to 1000, most with a fraction.
        let a = (next(&mut state) % 2_000_000) as f64 / 1000.0 - 1000.0;
        let b = (next(&mut state) % 2_000_000) as f64 / 1000.0 - 1000.0;
        xs.push(a);
        ys.push(b);
        zs.push(a as f32);
    }
    one("floor", 7, &xs);
    one("ceil", 8, &xs);
    one("trunc", 6, &xs);
    one("sqrt", 2, &xs);
    two("fmin", 3, &xs, &ys);
    two("copysign", 1, &xs, &ys);
    one32("floorf", 7, &zs);
    // The functions that approximate, on values where they compute: |x| up to 10, from 0.5 to 1000.5 for log, and
    // powers from -10 to 10.
    let mut small: Vec<f64> = Vec::new();
    let mut positive: Vec<f64> = Vec::new();
    let mut exponents: Vec<f64> = Vec::new();
    let mut small32: Vec<f32> = Vec::new();
    let mut positive32: Vec<f32> = Vec::new();
    for _ in 0..COUNT {
        let s = (next(&mut state) % 2_000_000) as f64 / 100_000.0 - 10.0;
        let p = (next(&mut state) % 2_000_000) as f64 / 2000.0 + 0.5;
        let e = (next(&mut state) % 2_000_000) as f64 / 100_000.0 - 10.0;
        small.push(s);
        positive.push(p);
        exponents.push(e);
        small32.push(s as f32);
        positive32.push(p as f32);
    }
    one("exp", 9, &small);
    one("log", 10, &positive);
    two("pow", 16, &positive, &exponents);
    one("sin", 11, &small);
    one("cos", 12, &small);
    one("tan", 13, &small);
    one("atan", 14, &small);
    one("cbrt", 15, &xs);
    one32("expf", 9, &small32);
    one32("logf", 10, &positive32);
    one32("sinf", 11, &small32);
    // The exact functions written anew on the bits, on the values from -1000 to 1000, and for scalbn with powers from
    // -40 to 40.
    let mut ns: Vec<i32> = Vec::new();
    for _ in 0..COUNT {
        ns.push(((next(&mut state) % 81) as i32) - 40);
    }
    one("rint", 17, &xs);
    one("round", 18, &xs);
    one("frexp", 19, &xs);
    scaled("scalbn", &xs, &ns);
    two("fmod", 20, &xs, &ys);
    two("remainder", 21, &xs, &ys);
    two("remquo", 22, &xs, &ys);
}

fn scaled(name: &str, xs: &Vec<f64>, ns: &Vec<i32>) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            let mut i = 0;
            while i < xs.len() {
                sum = sum.wrapping_add(crate::scaled(black_box(xs[i]), black_box(ns[i])).to_bits());
                i += 1;
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, ROUNDS, xs.len());
}

fn one32(name: &str, f: usize, zs: &Vec<f32>) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for z in black_box(zs) {
                sum = sum.wrapping_add(crate::unary32(f, *z).to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, ROUNDS, zs.len());
}
