<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">libm-rattle</h1>

<p align="center">
  <strong>The math functions of musl for programs without std, forty-two of them proved bit for bit</strong>
  <br />
  The Rust crate <a href="https://github.com/rust-lang/compiler-builtins/tree/master/libm"><code>libm</code></a>, in part, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20libm%200.2.16-73%2C109%2C756%20cases-blue" alt="tested against libm 0.2.16: 73,109,756 cases" /></a>
  <img src="https://img.shields.io/badge/port-partial-orange" alt="port: partial" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/rust-lang/compiler-builtins/tree/master/libm"><img src="https://img.shields.io/badge/port%20of-libm-dea584?logo=rust&amp;logoColor=white" alt="port of: libm" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **This is a research project, and it isn't ready for production. It is a partial port.** Rattle is itself a research
> preview, and nobody has audited this code for security.
>
> **Proved:** forty-two functions, all the exact ones, give the exact IEEE 754 result for every input: `fabs`,
> `copysign`, `sqrt`, `fmin`, `fmax`, `fdim`, `trunc`, `floor`, `ceil`, `rint`, `round`, `roundeven`, `modf`, `frexp`,
> `ilogb`, `scalbn`, `ldexp`, `fmod`, `remainder`, `remquo` and `nextafter`, and their `f32` forms.
>
> **Only tested:** `exp`, `exp2`, `expm1`, `log`, `log2`, `log10`, `log1p`, `pow`, `sin`, `cos`, `tan`, `sincos`,
> `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `hypot` and `cbrt`, each with its `f32` form. For these,
> neither the value nor the accuracy is proved, only that nothing panics and every call ends. They are the crate's code,
> operation by operation, and the tests find the crate's bits in 73,109,756 cases, and in all 2^32 inputs of nineteen
> `f32` functions. That the forty-two proved functions give the crate's bits is tested only too.
>
> **Missing:** `erf`, the gamma and Bessel functions, `exp10`, `logb`, `nexttoward`, `fma`, and the `f16` and `f128`
> forms. It runs on x86-64 Linux only. The rest is [missing](#what-is-missing).

Programs without an operating system or without `std` still need `floor` and `sqrt`, and the Rust crate `libm` gives
them, ported from musl's C library. Most of its exact functions work on the bits of the float: `floor` clears the bits
of the fraction below the point, and first adds a mask to them if the number is negative, which can carry into the
exponent. Such code is short and easy to get wrong at the edges, at -0, at 2^52, just below 1. Here it is proved, for
every input, that each function gives the float that Rattle's model of IEEE 754 defines.

The other functions, `exp`, `log`, `pow`, `sin` and the rest, compute a polynomial on a reduced argument, and their
value is only near the true one. Here they are the crate's code, operation by operation: the same constants, the same
order of each addition and multiplication, the same tests on the bits, and for `sin`, `cos` and `tan` of a large
argument the same reduction by 1,200 bits of 2/π. What is proved for them is that nothing panics and every call ends;
the tests compare their bits with those of the crate.

```rust
let a = libm::floor(-2.5);                  // -3.0, toward minus infinity
let b = libm::ceil(-0.5);                   // -0.0, with the sign kept
let c = libm::trunc(4503599627370495.5);    // 4503599627370495.0
let d = libm::fmin(f64::NAN, 1.0);          // 1.0: a NaN loses to a number
let e = libm::sqrtf(2.0);                   // rounded once, to nearest
let f = libm::sin(1e22);                    // the crate's bits; only that it ends is proved
let g = libm::pow(2.0, 0.5);                // 1.4142135623730951, as the crate gives it
```

| Claim | Basis |
|:--|:--|
| `trunc`, `floor` and `ceil` give the model's whole part toward zero, minus infinity and plus infinity, for every float | **Proved** |
| `sqrt` gives the model's square root, rounded once; `fdim` gives `+0` or `x - y`, rounded once | **Proved** |
| `fabs`, `copysign`, `fmin` and `fmax` give the float with that sign, or the lesser or greater one, with the crate's rules for NaNs and zeros | **Proved** |
| `rint` and `roundeven` give the model's whole number to nearest, ties to even, and `round` ties away from zero | **Proved** |
| `modf`, `frexp` and `ilogb` give the parts of a float that the definitions in `libm/specs` say, for every float | **Proved** |
| `scalbn` and `ldexp` give x times 2^n rounded once; `fmod` gives the model's `rem`, and `remainder` the remainder to nearest | **Proved** |
| `remquo` gives `remainder`'s result and the low 31 bits of the nearest whole quotient, with the sign of x / y | **Proved** |
| `nextafter` gives `y`, a NaN, or the next float toward `y` by the standard library's `next_up` and `next_down` | **Proved** |
| The same, for the `f32` forms | **Proved** |
| None of the 84 functions panics, and every call ends | **Proved** |
| `exp`, `log`, `pow`, `sin`, `cos`, `tan` and the other functions that approximate: their value, and its accuracy | **Not proved** |
| All 84 give the same bits as the Rust crate in 73,109,756 cases, with NaNs compared as NaNs | **Tested** |
| `expf`, `logf`, `sinf`, `cosf`, `tanf` and fourteen more `f32` functions give the crate's bits for all 2^32 inputs | **Tested** |
| How long a call takes | **Measured**, on one machine: see [benchmarks](#benchmarks) |
| `erf`, the gamma and Bessel functions, `fma` | **Missing** |

The Rust crate is very widely used. On 23 December 2026, crates.io counted 710 million downloads of it and 1,975
crates that depend on it. Among these are `num-traits`, `glam`, `kurbo` and `tiny-skia-path`.

## Features

- **Exact, proved.** Each contract is the result of Rattle's model of IEEE 754: `to_whole toward_negative binary64 x`
  for `floor`, `to_whole ties_even binary64 x` for `rint`, the model's `sqrt` and `rem` for `sqrt` and `fmod`, and so
  on. Every input is covered, the NaNs, infinities, zeros and subnormals too.
- **On the bits of the float**: masks, a shift by the exponent, and an addition that may carry. Most of it is the
  crate's code; where the crate uses a trick of floats, such as adding 2^52 for `rint`, the code here works on the bits
  instead (see [what is different](#what-is-different)).
- **The approximations of the crate**, `exp` to `cbrt`, operation by operation, so that they give its bits. Nothing
  about their value is proved.
- **`f64` and `f32`**, with the crate's names, 84 functions in all.
- **No allocation**, and no `unsafe`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/libm-rattle.git
cd libm-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case, about 50 MB. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/libm.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/libm.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more, and the oracle and the comparison a few minutes each.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "libm_rattle")
local_path_override(module_name = "libm_rattle", path = "../libm-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@libm_rattle//libm",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts are in
[`libm/src/exact.rt`](libm/src/exact.rt), [`rounding.rt`](libm/src/rounding.rt), [`parts.rt`](libm/src/parts.rt),
[`scale.rt`](libm/src/scale.rt) and [`remainders.rt`](libm/src/remainders.rt), stated in Rattle's model of IEEE 754,
where an `f64` is a `Float` of the format `binary64`:

```rattle
pub fn floor(x: f64) -> f64
    ensures { canonicalize result ≡ to_whole toward_negative binary64 x }

pub fn sqrt(x: f64) -> f64
    ensures { canonicalize result ≡ sqrt binary64 x }

pub fn copysign(x: f64, y: f64) -> f64
    ensures { result ≡ with_sign (is_sign_negative y) x }

pub fn rint(x: f64) -> f64
    ensures { canonicalize result ≡ to_whole ties_even binary64 x }

pub fn fmod(x: f64, y: f64) -> f64
    ensures { canonicalize result ≡ rem binary64 x y }
```

`to_whole` rounds the exact value of a float to a whole number, on the side that its first argument says, and gives
the float of that number with the sign of the argument; a NaN gives a NaN, and an infinity itself. `canonicalize` makes
every NaN one NaN, so a contract with it says nothing of the bits of a NaN, which differ between processors. `rem` is
the model's remainder toward zero, exact. The other definitions are in [`libm/specs/Lib.antt`](libm/specs/Lib.antt),
each on the float's value, with a case for NaNs, infinities and zeros. Those for `fmin`, `fmax` and `fdim`:

```
lesser x y = cond (is_nan x) y (cond (is_nan y) x (cond (lt x y) x y))       -- fmin
greater x y = cond (is_nan x) y (cond (is_nan y) x (cond (lt x y) y x))      -- fmax
difference f x y = cond (le x y) (fin false 0 (pos 0)) (sub f x y)           -- fdim: +0, or x - y
```

and for the others: `fraction` (`modf`: x less its whole part toward zero), `frexp_fraction` and `frexp_exponent`
(`fin s m e` is m times 2^e, so its fraction is `fin s m (-size m)`), `ilogb`, `scale` (`scalbn`: the model's `round`
of m times 2^e times 2^n), `remainder` (the model's `closest` of the quotient picks `P % Q` or `Q - P % Q`) and
`quotient` (`remquo`: that nearest whole number modulo 2^31, signed) and `NextAfter` (a NaN, `y`, or the standard
library's `IsNextUp` and `IsNextDown`).

```mermaid
flowchart LR
    src["<b>libm/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>libm/specs</b><br/>fmin, fmax, fdim"] --> rattle
    ieee["<b>Rattle's model</b><br/>of IEEE 754"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>libm/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `fabs`, `fabsf` | The float with its sign cleared |
| `copysign`, `copysignf` | `x` with the sign of `y`, a NaN's sign too |
| `sqrt`, `sqrtf` | The square root, rounded once to nearest; a NaN for a negative number |
| `fmin`, `fminf`, `fmax`, `fmaxf` | The lesser or the greater by `<`, or the one that isn't a NaN; of two equal ones, such as -0 and 0, the second for `fmin` and the first for `fmax`, as in the crate |
| `fdim`, `fdimf` | `+0` if `x ≤ y`, else `x - y` rounded once; a NaN if either is one |
| `trunc`, `truncf`, `floor`, `floorf`, `ceil`, `ceilf` | The whole part toward zero, minus infinity, or plus infinity, with the sign of the argument |
| `rint`, `rintf`, `roundeven`, `roundevenf`, `round`, `roundf` | The nearest whole number, ties to even, or for `round` away from zero, with the sign of the argument |
| `modf`, `modff` | The fraction, with the sign of `x`, and the whole part toward zero; `±0` and `±inf` for an infinity |
| `frexp`, `frexpf` | A fraction in [1/2, 1) with the sign of `x`, and the exponent; `x` and 0 for a zero, infinity or NaN |
| `ilogb`, `ilogbf` | The exponent, so that the size of `x` over 2^e is in [1, 2); `i32::MIN` for 0 and NaN, `i32::MAX` for an infinity |
| `scalbn`, `scalbnf`, `ldexp`, `ldexpf` | x times 2^n, rounded once to nearest, ties to even: a subnormal, a zero or an infinity where it has to be |
| `fmod`, `fmodf` | The model's `rem`: x less a whole multiple of y toward zero, with the sign of `x`; a NaN for an infinite `x` or a zero `y` |
| `remainder`, `remainderf` | x less n times y for the nearest whole n, ties to even; a NaN for an infinite `x` or a zero `y` |
| `remquo`, `remquof` | `remainder`'s result, and n modulo 2^31 with the sign of x / y; 0 where the remainder is a NaN or `y` is infinite |
| `nextafter`, `nextafterf` | A NaN if either is one, `y` if they are equal, else the next float after `x` toward `y` |

For these and for all the others, nothing panics and every call ends: the line `#![total]` in
[`libm/src/lib.rt`](libm/src/lib.rt) makes every function of the library total, the public ones and the helpers, so
each loop is proved to end, no `panic!` is reachable, and every index, shift, cast and addition of integers is proved
to stay in range. A contract's `ensures` therefore holds for every call, not only for those that return.

### What is only tested

| Functions, each with its `f32` form | What there is |
|:--|:--|
| `exp`, `exp2`, `expm1`, `log`, `log2`, `log10`, `log1p`, `pow` | The crate's code, operation by operation; no contract on the value |
| `sin`, `cos`, `tan`, `sincos`, with the reduction by π/2 for any argument | The same |
| `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `hypot`, `cbrt` | The same |

For all of them, neither the value nor its accuracy is proved. The [tests](#tests) compare their bits with the crate's.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`libm/src/exact.rt`](libm/src/exact.rt), and the definitions above.
- **Rattle's model of IEEE 754**, which says which float a pattern of bits is, and what the square root, subtraction,
  the remainder, the comparisons, the rounding of a fraction and the roundings to a whole number give. The contracts are
  stated in it, and `nextafter`'s in the standard library's `IsNextUp` and `IsNextDown`.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes. [SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `libm` | 4,140 | 154 | 12,268 |

`fabs`, `copysign`, `fmin`, `fmax` and `fdim` needed short proofs about the fields of a pattern of bits, and `sqrt`
none. Most of the proofs are for `trunc`, `floor` and `ceil`. They show which whole number over 2^1074 a pattern
stands for, that clearing the last bits of the fraction gives the whole part toward zero, and that adding the mask of
those bits first gives the next whole number away from zero, also when it carries into the exponent, as it does for
-1.5. Then that number, rounded by the model, is shown to be the float of the new pattern. One set of lemmas serves
`floor` and `ceil`, with a flag for the side; the `f32` proofs are those of `f64` with the constants of the format.

The other exact functions took most of the rest. For `rint`, `round` and `roundeven`, the lemmas show that the bits
below the point, compared with the half, pick the model's nearest whole number on each side and in each tie. `scalbn`
and `remainder` reuse what `fmod` needed: which pattern a significand times 2^e gives, with the hidden bit or as a
subnormal, and that the model's `round` of an exact value is that float. `scalbn` also proves the rounding of a
subnormal result by its last bits, and `remainder` that the remainder by twice the divisor gives the last bit of the
quotient; `remquo` adds a loop that keeps the low bits of the quotient. `nextafter` needed no proof beyond the tactic.
Here too, the `f32` proofs are those of `f64` with other constants.

The approximating functions needed no proofs: for each, Rattle's default tactic shows by itself that every step stays in
range, once the code says so plainly. That is most of the code's lines, with the tables of 2/π and of 2^(i/256) among
them. Where the crate counts on the range of a value, such as an index into a table of 20, the code checks it, and where
it lets an integer wrap, as Rust's release build does, the code says `wrapping_add` or `cast_signed`.

## Design

**The code is the crate's.** Each function takes the bits of the float, as the crate's generic code does:

```mermaid
flowchart LR
    x["x"] --> bits["the bits, and<br/>the field of<br/>the exponent e"]
    bits -- "e ≥ 52:<br/>already whole" --> same["x"]
    bits -- "0 ≤ e < 52" --> mask["m = the fraction's<br/>bits below the point"]
    mask -- "no bit of m set" --> same
    mask -- "away from zero:<br/>add m first" --> clear["clear the bits of m"]
    bits -- "e < 0" --> small["±0, or ±1,<br/>or x itself for ±0"]
    clear --> r["the result"]
    same --> r
    small --> r
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class bits,mask,clear,small step
    class r,same done
```

`sqrt` uses the processor's instruction, through the standard library's `MaybeNan::sqrt`, as the crate does on
x86-64. `fmin`, `fmax` and `fdim` use `<`, `<=` and `-` on floats, with the crate's tests for NaNs, and multiply the
result of `fmin` and `fmax` by 1, as the crate does to make a NaN quiet. NaNs are carried in `MaybeNan`, since the
plain float operators of Rattle require that no NaN comes out.

**The functions that approximate are the crate's too**, operation by operation. A float that may be a NaN is a
`MaybeNan<f64>` or `MaybeNan<f32>`, whose `+`, `-`, `*` and `/` are the processor's and round once, as Rust's do, so
each step gives the bits that the crate's step gives. The tests on the bits of the argument, the constants, the tables
and the order of the operations are the crate's. Where the code differs from the crate's text, the result does not:

- The crate's `force_eval!`, which only raises the flags of the processor, is left out. Rattle has no model of them.
- Rust's `as` between `u32` and `i32` is `cast_signed` or `cast_unsigned`, and its additions that may wrap are
  `wrapping_add`. Both give what Rust's release build gives.
- The loops of the reduction of a large argument by π/2 (`rem_pio2_large`) and those over leading zeros have a bound
  that they never reach, and the reads of its arrays are checked, so that they are proved to end and stay in range.
- `fmod` shifts and subtracts for every gap between the exponents, where the crate divides in a wider word above 32.
  Both give the exact remainder, and so the same float.
- `cbrt` uses `mul_add` where the crate uses `fma`; both round once.
- `rint`, `roundeven`, `round`, `modf`, `frexp`, `ilogb`, `scalbn`, `remainder` and `remquo`, and their `f32` forms,
  are written anew on the bits, as `floor` is, where the crate adds and subtracts 2^52 (`rint`), takes `trunc` of x
  plus a value just under 1/2 (`round`), multiplies by powers of two (`scalbn`, `frexp`) or runs musl's loop
  (`remquo`, which `remainder` calls). Each gives
  the exact result, so the same float, which the tests confirm.
- `fmod` returns `x` or `y` when one of them is a NaN, and one fixed NaN for an infinite `x` or a zero `y`, where the
  crate gives (x * y) / (x * y). Both are NaNs.
- `nextafter` uses the standard library's `next_up` and `next_down`, where the crate adds one to the bits.
## API

| Part | Available |
|:--|:--|
| Proved, `f64` | `fabs`, `copysign`, `sqrt`, `fmin`, `fmax`, `fdim`, `trunc`, `floor`, `ceil`, `rint`, `round`, `roundeven`, `modf`, `frexp`, `ilogb`, `scalbn`, `ldexp`, `fmod`, `remainder`, `remquo`, `nextafter` |
| Proved, `f32` | The same, ending in `f` |
| Tested, approximate | `exp`, `exp2`, `expm1`, `log`, `log2`, `log10`, `log1p`, `pow`, `sin`, `cos`, `tan`, `sincos`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `hypot`, `cbrt`, and their `f32` forms |

### What is missing

- Proofs of the value of the functions that approximate.
- `nexttoward`, `logb`, `exp10`, `asinh`, `acosh`, `atanh`, `erf`, `erfc`, `tgamma`, `lgamma`, the Bessel functions,
  and their `f32` forms.
- `fma`, `fmaximum` and `fminimum`, and the `f16` and `f128` forms.
- The struct `Libm` and the crate's other generic interfaces.

### What is different

- A NaN that a function gives is a NaN; the tests compare NaNs as NaNs, since the bits of a NaN differ between
  processors.
- The flags of the processor, such as inexact and underflow, may differ, since the crate's `force_eval!` is left out.
- The bodies that are written anew on the bits, listed under [design](#design), give the crate's floats by other
  steps.
- Nothing else, as far as the tests go.

## Use it with an AI model

[`skills/libm-rattle`](skills/libm-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/libm-rattle
/plugin install libm-rattle@libm-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/libm-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Write a function that gives the number of whole tiles that cover a length, and prove that it is the ceiling.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`libm/src`](libm/src) | The code, with its contracts |
| [`libm/specs`](libm/specs) | The definitions for `fmin`, `fmax` and `fdim` |
| [`libm/proofs`](libm/proofs) | The proofs |
| [`example`](example) | Whole tiles that cover a length, with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The same sources, [`cases.rs`](tests/vector_test/src/cases.rs) and [`approx.rs`](tests/vector_test/src/approx.rs),
are compiled with the Rust crate and with this library. Each writes a line for each case, with the bits of the result,
or `nan`, and the proved program compares its lines with those of the Rust crate 0.2.16. All 73,109,756 cases agree.

- **The eighteen functions of `exact.rt`**: 26 special values, every pair of them for the functions of two arguments,
  and 60,000 random patterns, half of them any bits and half with a value between 2^-23 and 2^67 for `f64` (2^-17 and
  2^33 for `f32`): 1,085,668 cases. The special values include both zeros, both infinities, quiet and signalling NaNs,
  ±0.5, ±1, ±1.5, 2^52, 2^53, the largest float, the smallest subnormal and the floats just below 1.
- **The other 66, counting each part of a pair such as `sincos` apart**, the 24 other proved ones among them: 40 special
  values for `f64` (32 for `f32`), every pair of them for the functions of two arguments, and 16 exponents for `scalbn`;
  then 1,000,000 random patterns. A third are any bits, a third have a value between 2^-10 and 2^11, and a third lie
  near 1. Of the second arguments, a quarter are the first with the other sign, and for `pow` and the other functions of
  two, another quarter are whole numbers from -40 to 40. The special values add the edges of the functions: the points
  where `exp` overflows and underflows, ln 2 and its halves, π/4, π/2, π, 3π/2 and a value near 10^22 for the reduction
  by π/2. The random cases come in chunks of 1,000, with one line for the digest of each chunk's results; `vector_test
  FILE GROUP CHUNK`, with the oracle run as `oracle GROUP CHUNK`, writes one chunk case by case.

Some `f32` functions were also run on all 2^32 inputs, with one digest each: `oracle every expf logf …` and
`vector_test every expf logf …` give the same lines for all nineteen that were run: `expf`, `exp2f`, `expm1f`, `logf`,
`log2f`, `log10f`, `log1pf`, `sinf`, `cosf`, `tanf`, `asinf`, `acosf`, `atanf`, `sinhf`, `coshf`, `tanhf`, `cbrtf`,
`rintf` and `roundf`.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Seventeen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `fabs` gives 1 for +0, and `fabsf` keeps the sign of -0
- `copysign` keeps the sign of `x` when `y` is +0, and `copysignf` when `y` is -0
- `sqrt` adds +0 to its argument first, so that the root of -0 is +0, and `sqrtf` gives 4 as the root of 4
- `fdim` tests `x < y` instead of `x <= y`, and `fdimf` gives `x` when `y` is +0, also for a negative `x`
- `fmin` gives `x` when the two are equal, and `fmax` gives `y`, which is wrong for -0 and +0
- `trunc` and `truncf` give `x` itself for the floats from 2^51 to 2^52 (2^22 to 2^23 for `f32`)
- `floor` and `floorf` give +0 for -0, and `floorf` takes the field 126 for one of the numbers from 1 up
- `ceil` and `ceilf` give 0 for 0.5

Each was refused because a contract was no longer proved: the code had a step whose goal stayed open, or, for the field
126 of `floorf`, the subtraction of 127 from it could go below zero. Ten more were refused too: a mask in `fabs`,
`fabsf` or `truncf` that is one bit off, the sign taken from bit 62 in `copysign`, `x <= y` in `fmin`, the NaN test on
the wrong argument in `fmax`, `trunc` taking the field 1074 as whole, -0 for the floor of a small negative number, 2 for
the ceiling of a small positive one, and `ceil` moving the wrong way. They aren't counted, because they were refused
only where a proof named a step that was no longer there or had another type. The sources were put back after each, and
those are the ones that build.

</details>

<details>
<summary><b>Thirty planted bugs in the other proved functions, and the build refused each of them</b></summary>

These were planted one at a time in the functions proved after the first eighteen, and in the helpers they call:

- `rint` rounds every tie down, and gives 0.5 for the numbers from 1/2 to 1; `rintf` reads the tie bit one place too
  high
- `round` rounds ties toward zero, `roundf` gives zero from 1/2 to 1, and `roundeven` calls `round`
- `frexp` takes the exponent of a normal number as the field less 1021, and `frexpf` shifts a subnormal by one too few
- `modf` clears one bit too few for the whole part, and `modff` keeps the lowest bit for a size below 1
- `fmod` leaves one bit too much room, so that the significand overflows into the field, `fmodf` returns `x` when the
  exponents are equal, and the loop of `fmod` subtracts only when the remainder is above the divisor
- `nextafter` swaps `next_up` and `next_down`; `nextafterf` returns `x` when either is a NaN, and `x` when they are
  equal, which is wrong for 0 and -0
- `ilogb` takes the field less 1022, `ilogbf` counts a subnormal's exponent from -127, and gives 0 for 0
- `scalbn` takes the half of a subnormal result one bit too high, and gives zero from 2^-53 down, one step too early;
  `scalbnf` overflows only from 2^278 units, so that 2^128 would be packed into the field of NaNs
- the helper `out` flips the lowest bit, and `of_bitsf` sets it
- `remainder` flips the sign with the wrong bit, and returns `x` as soon as the exponent of `y` is one above;
  `remainderf` rounds the quotient up one unit early
- `remquo` keeps 30 bits of the quotient, its loop adds 2 for each subtraction, and `remquof` takes the last bits of an
  odd quotient as 3

Each was refused: a goal stayed open, `omega` found values for which a step fails, or a proof step met a type that the
bug had changed, such as the bit of the sign. Some other bugs changed the shape of the code, so that a proof named a
step that was no longer there; they aren't counted. The sources were put back after each.

</details>

<details>
<summary><b>Fifteen more planted bugs, against the proof that nothing panics and every call ends, and the build refused each of them</b></summary>

The tested functions have no contract on their value, so a bug in a constant or a polynomial is for the tests to
find. What the build does check is that nothing panics and every call ends, and these twelve bugs, planted one at a
time, each broke that:

- `rem_pio2_large` reads the table of 2/π, or its array of 20 terms, without the bound, or adds terms without the
  guard on their count
- `rem_pio2` negates the quotient with `-`, which overflows for `i32::MIN`
- `pow` adds the exponent to the high word with `+`, and `powf` reads the bits of its argument with `as i32`
- `exp2f` takes the index into its table of 16 without the mask
- `expm1` makes 2^k from `0x3ff + k`, where `k` comes from a cast that saturates
- `ilogb` counts the leading zeros of a subnormal with `-=`, and `frexp` takes away 64 with `-`
- `fmod` shifts the remainder with `<<`, by an amount that it can't show is below 64
- `remquo` adds the last step of the quotient with `+=`

Each was refused with a goal that stayed open: an index out of range, an overflow, or a cast that may not fit. The
sources were put back after each.

Three more test the totality of the proved functions, now that `#![total]` covers the whole library:
`if x == 1.5 { panic!() }` at the top of `floor`, the same at the top of `rint`, and an endless `while` loop at the
start of `fmod`'s helper `reduce`, given the measure 1 - k, which never shrinks. The build left a goal open for each: that the `panic!`
can't be reached, twice, and that the loop's measure gets smaller.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `libm` 0.2.16, compiled by rustc 1.97 with LTO. Rattle always assumes
a processor with AVX2, and the last column lets rustc assume it too.

| Function | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `floor` | 4.89 ns | 4.53 ns | 3.79 ns |
| `ceil` | 4.52 ns | 4.53 ns | 4.53 ns |
| `trunc` | 3.77 ns | 3.38 ns | 3.75 ns |
| `sqrt` | 2.62 ns | 2.24 ns | 2.04 ns |
| `fmin` | 7.43 ns | 2.62 ns | 2.62 ns |
| `copysign` | 2.99 ns | 1.97 ns | 2.96 ns |
| `floorf` | 3.89 ns | 3.79 ns | 1.18 ns |
| `exp` | 17.25 ns | 14.79 ns | 14.57 ns |
| `log` | 11.97 ns | 11.52 ns | 11.04 ns |
| `pow` | 87.93 ns | 93.58 ns | 92.68 ns |
| `sin` | 27.46 ns | 24.68 ns | 23.73 ns |
| `cos` | 27.09 ns | 24.20 ns | 24.26 ns |
| `tan` | 30.45 ns | 29.24 ns | 28.66 ns |
| `atan` | 16.11 ns | 14.04 ns | 13.62 ns |
| `cbrt` | 26.51 ns | 24.35 ns | 23.10 ns |
| `expf` | 12.71 ns | 10.08 ns | 10.16 ns |
| `logf` | 9.11 ns | 8.09 ns | 7.58 ns |
| `sinf` | 20.64 ns | 15.26 ns | 15.66 ns |
| `rint` | 4.15 ns | 5.90 ns | 6.32 ns |
| `round` | 3.56 ns | 4.49 ns | 3.75 ns |
| `frexp` | 3.37 ns | 4.48 ns | 4.49 ns |
| `scalbn` | 7.46 ns | 1.88 ns | 1.88 ns |
| `fmod` | 18.70 ns | 12.36 ns | 13.79 ns |
| `remainder` | 23.34 ns | 27.04 ns | 30.16 ns |
| `remquo` | 32.65 ns | 27.31 ns | 30.18 ns |

The functions that approximate take about as long as in the Rust crate, up to a third longer for `sinf`, and `pow`
a little less: they do the same operations, and most of the time is in the multiplications and divisions of floats,
which are the same instructions. The exact functions take a few nanoseconds, so the loop around them and the choice of
the function by its number count as much as the function itself, and how well each compiler merges them with the call
decides most of the difference, as for `fmin` and `floorf` here.

The exact functions written anew on the bits are as fast as the crate's or faster for `rint`, `round`, `frexp` and
`remainder`. `scalbn` takes four times as long: the crate multiplies by a power of two, two or three multiplications of
floats, where the code here unpacks the significand, shifts it and rounds it by hand. `fmod` and `remquo` take up to
half as long again, since their loop shifts and subtracts one bit at a time.

Measured on an Intel Xeon at 2.2 GHz that other programs used too, with Rust 1.97.1. Each number is the least of 75
measurements, 15 in each of 5 runs, over 4,096 values, with the three programs in turn: values from -1000 to 1000 for
the exact functions and `cbrt`, with powers from -40 to 40 for `scalbn`, from -10 to 10 for `exp` and the trigonometric
functions, from 0.5 to 1000.5 for `log`, and these with powers from -10 to 10 for `pow`.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, this code has had no security audit and has no users yet, and only forty-two of
its functions have a proof of their value.

### Why is the accuracy of `exp` or `sin` not proved?

A proof of it would bound the error of a polynomial on an interval, and of each rounding on the way, which takes
interval arithmetic or a bound for every subinterval, and the reduction by π/2 needs a proof about the bits of π. That
is a project of its own. What is here gives the crate's bits, which the crate's own tests check against values of
higher precision, and the proof that no call panics or runs forever.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `libm` there.

### Why not `f64::floor`?

Rattle's standard library has `floor` and `sqrt` too. This library is the crate's code, for programs that port code
which uses `libm`, and it says in each contract which float comes out.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //libm:libm.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/libm-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

libm-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The code follows the Rust crate [`libm`](https://github.com/rust-lang/compiler-builtins/tree/master/libm), which is
under the MIT license and is a port of [musl](https://www.musl-libc.org)'s mathematics, also under the MIT license.
Their authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).

