---
name: libm-rattle
description: "Use libm-rattle, the math functions of the Rust crate `libm` for Rattle. Use when Rattle code (.rt files) needs exp, log, pow, sin, cos, tan, atan2, hypot, cbrt, fmod, round or another function of C's math.h on an f64 or f32, without std; when porting Rust code that uses the `libm` crate; or when a proof has to say which float fabs, copysign, sqrt, fmin, fmax, fdim, trunc, floor or ceil gives. Only those eighteen have contracts on their value."
license: GPL-3.0-only
---

# libm-rattle

84 functions of the Rust crate `libm`, each with the crate's name, and the `f32` forms ending in `f`.

- **Proved**, with a contract on the value that your proofs can use: `fabs`, `copysign`, `sqrt`, `fmin`, `fmax`,
  `fdim`, `trunc`, `floor` and `ceil`, and their `f32` forms.
- **Only tested**, with no contract on the value: `exp`, `exp2`, `expm1`, `log`, `log2`, `log10`, `log1p`, `pow`,
  `sin`, `cos`, `tan`, `sincos`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `hypot`, `cbrt`, `rint`,
  `round`, `roundeven`, `fmod`, `remainder`, `remquo`, `scalbn`, `ldexp`, `frexp`, `modf`, `ilogb`, `nextafter`, and
  their `f32` forms. They give the crate's bits in every test. Each is `#[total]`: it never panics and always ends, so
  total code can call it.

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

The `f32` forms say the same with `binary32`. `lesser x y` is `y` if `x` is a NaN, `x` if `y` is, and else the one that
`lt` says is less, with `y` when neither is; `greater` is the same with the greater one, and `x` when neither is. So
`fmin(-0.0, 0.0)` is `0.0` and `fmax(-0.0, 0.0)` is `-0.0`, as in the crate.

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
