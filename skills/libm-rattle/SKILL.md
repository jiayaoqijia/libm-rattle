---
name: libm-rattle
description: "Use libm-rattle, the math functions of the Rust crate `libm` for Rattle. Use when Rattle code (.rt files) needs exp, log, pow, sin, cos, tan, atan2, hypot, cbrt, fmod, round or another function of C's math.h on an f64 or f32, without std; when porting Rust code that uses the `libm` crate; or when a proof has to say which float fabs, copysign, sqrt, fmin, fmax, fdim, trunc, floor, ceil, rint, round, roundeven, modf, frexp, ilogb, scalbn, ldexp, fmod, remainder, remquo or nextafter gives. Only those forty-two (with the f32 forms) have contracts on their value."
license: GPL-3.0-only
---

# libm-rattle

84 functions of the Rust crate `libm`, each with the crate's name, and the `f32` forms ending in `f`.

- **Proved**, with a contract on the value that your proofs can use: `fabs`, `copysign`, `sqrt`, `fmin`, `fmax`,
  `fdim`, `trunc`, `floor`, `ceil`, `rint`, `round`, `roundeven`, `modf`, `frexp`, `ilogb`, `scalbn`, `ldexp`, `fmod`,
  `remainder`, `remquo` and `nextafter`, and their `f32` forms.
- **Only tested**, with no contract on the value: `exp`, `exp2`, `expm1`, `log`, `log2`, `log10`, `log1p`, `pow`, `sin`,
  `cos`, `tan`, `sincos`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `hypot`, `cbrt`, and their
  `f32` forms. They give the crate's bits in every test.
- Every function, proved or tested, is total (`#![total]` in `libm/src/lib.rt`): it never panics and always returns,
  so total code can call it, and each `ensures` holds for every call.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `libm-rattle`. If there is none, clone `https://github.com/jiayaoqijia/libm-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "libm_rattle")
   local_path_override(module_name = "libm_rattle", path = "../libm-rattle")
   ```

3. Add `"@libm_rattle//libm"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
let a = libm::floor(-2.5);            // -3.0
let b = libm::ceil(-0.5);             // -0.0
let c = libm::fmin(f64::NAN, 1.0);    // 1.0: a NaN loses to a number
let d = libm::copysign(3.0, -0.0);    // -3.0
let e = libm::fdim(1.0, 3.0);         // 0.0
let f = libm::sqrtf(2.0);             // rounded once, to nearest
let g = libm::pow(2.0, 10.0);         // 1024.0, as the crate gives it; no contract says so
let (s, c) = libm::sincos(0.5);       // the crate's bits for sin and cos
```

- **No contract on the value** of the tested functions: a proof can't use what `exp(x)` is, only that the call
  returns. If the user needs a claim about such a result, say so; don't write a stand-in that claims a proof.
- **Missing**: `erf`, `tgamma`, `lgamma`, the Bessel functions, `asinh`, `acosh`, `atanh`, `exp10`, `logb`,
  `nexttoward` and `fma`.
- A NaN result may be any NaN: the contracts say `canonicalize result ≡ …`, as the crate gives no fixed NaN bits.

## Prove with it

The contracts are in Rattle's model of IEEE 754 (`RattleIeee`), where an `f64` is a `Float` of the format `binary64`:

| Function | Contract |
|:--|:--|
| `fabs(x)` | `result ≡ with_sign false x` |
| `copysign(x, y)` | `result ≡ with_sign (is_sign_negative y) x` |
| `sqrt(x)` | `canonicalize result ≡ sqrt binary64 x` (`RattleIeee.Arithmetic.sqrt`) |
| `fmin(x, y)`, `fmax(x, y)` | `canonicalize result ≡ canonicalize (lesser x y)`, `… (greater x y)`, from `Rattle.libm.specs` |
| `fdim(x, y)` | `canonicalize result ≡ difference binary64 x y`: `+0` if `le x y`, else `sub binary64 x y` |
| `trunc(x)`, `floor(x)`, `ceil(x)` | `canonicalize result ≡ to_whole r binary64 x`, with `r` = `toward_zero`, `toward_negative`, `toward_positive` |
| `rint(x)`, `roundeven(x)`, `round(x)` | `canonicalize result ≡ to_whole ties_even binary64 x`, and `ties_away` for `round` |
| `modf(x)` | `canonicalize result.0 ≡ fraction binary64 x`, `canonicalize result.1 ≡ to_whole toward_zero binary64 x` |
| `frexp(x)` | `canonicalize result.0 ≡ canonicalize (frexp_fraction x)`, `result.1 ≡ frexp_exponent x` |
| `ilogb(x)` | `result ≡ ilogb x`, an `ℤ`: `frexp_exponent x -ℤ pos 1`, `negsuc 2147483647` for 0 and NaN, `pos 2147483647` for an infinity |
| `scalbn(x, n)`, `ldexp(x, n)` | `canonicalize result ≡ scale binary64 x n`: the model's `round` of x times 2^n |
| `fmod(x, y)` | `canonicalize result ≡ rem binary64 x y` (`RattleIeee.Arithmetic.rem`) |
| `remainder(x, y)` | `canonicalize result ≡ remainder binary64 x y`: x less the nearest whole multiple of y, ties to even |
| `remquo(x, y)` | `canonicalize result.0 ≡ remainder binary64 x y`, `result.1 ≡ quotient x y`: the nearest whole quotient modulo 2^31, negative when the signs differ |
| `nextafter(x, y)` | `NextAfter binary64 x y result`: `is_nan result ≡ true` if either is a NaN, `result ≡ y` if `eq x y`, else `IsNextUp` or `IsNextDown` of the standard library |

The definitions other than the model's are in `Rattle.libm.specs`. The `f32` forms say the same with `binary32`.
`lesser x y` is `y` if `x` is a NaN, `x` if `y` is, and else the one that `lt` says is less, with `y` when neither is;
`greater` is the same with the greater one, and `x` when neither is. So `fmin(-0.0, 0.0)` is `0.0` and
`fmax(-0.0, 0.0)` is `-0.0`, as in the crate.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
