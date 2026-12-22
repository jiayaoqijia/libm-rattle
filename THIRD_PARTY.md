# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `libm`, and musl

The Rust crate `libm` 0.2.16 is by Jorge Aparicio, Alex Crichton, Amanieu d'Antras, Trevor Gross and its other
contributors, as its `Cargo.toml` says, under the [MIT license](licenses/libm/LICENSE.txt). Its source is in
[rust-lang/compiler-builtins](https://github.com/rust-lang/compiler-builtins), in the folder `libm`. It is a port of
the mathematics of [musl libc](https://www.musl-libc.org), by Rich Felker and others, which is also under the MIT
license, and whose notices, with those of the code that musl took from FreeBSD and Sun, are in the same file.

| Files | Follow |
|:--|:--|
| `libm/src/exact.rt` | The crate's generic `fabs`, `copysign`, `fmin`, `fmax`, `fdim`, `trunc`, `floor` and `ceil`, and their `f32` forms, on the bits of the float; and its `sqrt` and `sqrtf`, which on x86-64 use the processor's instruction |
| `libm/src/exp.rt`, `exp2.rt`, `log.rt`, `logs.rt`, `pow.rt`, `powf.rt`, `hyperbolic.rt` | The crate's `exp`, `exp2`, `expm1`, `log`, `log2`, `log10`, `log1p`, `pow`, `sinh`, `cosh`, `tanh` and their `f32` forms, from FreeBSD's msun by way of musl. `exp2.rt` keeps the table of 2^(i/256) of `exp2.rs` |
| `libm/src/trig.rt`, `trigf.rt`, `reduce_large.rt`, `inverse.rt` | The crate's `sin`, `cos`, `tan`, `sincos`, their kernels, `rem_pio2`, `rem_pio2_large` with its table of the bits of 2/π, `asin`, `acos`, `atan`, `atan2`, and their `f32` forms |
| `libm/src/roots.rt` | The crate's `hypot` and `cbrt`, and their `f32` forms; `cbrt` is from CORE-MATH |
| `libm/src/scale.rt`, `rounding.rt`, `parts.rt`, `remainders.rt` | The crate's `scalbn`, `ldexp`, `rint`, `round`, `roundeven`, `frexp`, `modf`, `ilogb`, `nextafter`, `fmod`, `remquo` and `remainder`, and their `f32` forms |

Each of these files names the crate's files that it follows, with the copyright notices that they carry: those of Sun
Microsystems, whose terms ask that the notice be kept, of David Schultz for `exp2`, under a BSD license whose text the
file repeats, and of Alexei Sibidanov for CORE-MATH's `cbrt`, under the MIT license. All of them are also in
[`licenses/libm/LICENSE.txt`](licenses/libm/LICENSE.txt), the crate's own file of licenses.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. The constants and tables of the files
above are copies of the crate's; no other copy of its code is in this repository.

## Rattle's standard library

The contracts are stated in Rattle's model of IEEE 754, in `rattle/logic/semantics/ieee`, and `sqrt` calls the
standard library's `MaybeNan::sqrt`. Both are under the Apache License 2.0. The proofs cite the library's lemmas
`odd_sign`, `round_exact`, `same_value`, `same_quotient`, `rounded_same`, `round_same`, `of_bits-to_bits`,
`to_bits-lt`, `of_bits-fits`, `round-fits` and `to_whole_canonical`, and lemmas of AnTT's library on numbers and bits.
They copy no text from them.

## The random numbers of the tests and benchmarks

`tests/vector_test/src/cases.rs` has SplitMix64 by Guy Steele, Doug Lea and Christine Flood, and `bench/src/times.rs`
a linear congruential generator with the constants of Donald Knuth's MMIX. Both are in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
