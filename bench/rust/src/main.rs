// Copyright 2026 The libm-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

pub fn unary64(f: usize, x: f64) -> f64 {
    match f {
        0 => libm::fabs(x),
        2 => libm::sqrt(x),
        6 => libm::trunc(x),
        7 => libm::floor(x),
        9 => libm::exp(x),
        10 => libm::log(x),
        11 => libm::sin(x),
        12 => libm::cos(x),
        13 => libm::tan(x),
        14 => libm::atan(x),
        15 => libm::cbrt(x),
        17 => libm::rint(x),
        18 => libm::round(x),
        19 => libm::frexp(x).0,
        _ => libm::ceil(x),
    }
}

pub fn binary64(f: usize, x: f64, y: f64) -> f64 {
    match f {
        1 => libm::copysign(x, y),
        3 => libm::fmin(x, y),
        4 => libm::fmax(x, y),
        16 => libm::pow(x, y),
        20 => libm::fmod(x, y),
        21 => libm::remainder(x, y),
        22 => libm::remquo(x, y).0,
        _ => libm::fdim(x, y),
    }
}

pub fn unary32(f: usize, x: f32) -> f32 {
    match f {
        0 => libm::fabsf(x),
        2 => libm::sqrtf(x),
        6 => libm::truncf(x),
        7 => libm::floorf(x),
        9 => libm::expf(x),
        10 => libm::logf(x),
        11 => libm::sinf(x),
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

pub fn scaled(x: f64, n: i32) -> f64 {
    libm::scalbn(x, n)
}

fn main() {
    times::all();
}
