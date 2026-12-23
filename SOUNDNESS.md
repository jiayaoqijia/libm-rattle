# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Forty-two functions, all the exact ones, give the exact result of Rattle's model of IEEE 754**, for every input, the
NaNs and the infinities included. The contracts are in [`libm/src/exact.rt`](libm/src/exact.rt),
[`rounding.rt`](libm/src/rounding.rt), [`parts.rt`](libm/src/parts.rt), [`scale.rt`](libm/src/scale.rt) and
[`remainders.rt`](libm/src/remainders.rt), and the definitions that they add in
[`libm/specs/Lib.antt`](libm/specs/Lib.antt).

- `fabs` and `copysign` give the float with the sign cleared, or with the sign of the second argument, by the model's
  `with_sign`. These are equal as floats, with the bits of a NaN kept.
- `sqrt` gives the model's square root, rounded once to nearest.
- `fmin` and `fmax` give the lesser or the greater float, by the model's `lt`, or the one that isn't a NaN.
- `fdim` gives `+0` if `x ≤ y`, and else `x - y`, rounded once.
- `trunc`, `floor` and `ceil` give the model's `to_whole` toward zero, toward minus infinity and toward plus infinity:
  the whole number next to the value on that side, with the sign of the argument, and the argument itself if it is
  whole, infinite or zero.
- `rint` and `roundeven` give `to_whole ties_even`, the nearest whole number with ties to even, and `round` gives
  `to_whole ties_away`.
- `modf` gives `fraction`, x less its whole part toward zero with the sign of `x`, and `to_whole toward_zero`.
- `frexp` gives `frexp_fraction` and `frexp_exponent`: for a finite nonzero `fin s m e`, the fraction
  `fin s m (-size m)` in [1/2, 1) and the exponent e + size m; a zero, an infinity or a NaN itself, with the exponent
  0. `ilogb` gives that exponent less one, `i32::MIN` for a zero and a NaN, and `i32::MAX` for an infinity.
- `scalbn` and `ldexp` give `scale`: the model's `round` of the value times 2^n, so to nearest with ties to even, a
  subnormal or a zero below the normal range, and an infinity above it.
- `fmod` gives the model's `rem`, the exact remainder toward zero. `remainder` gives the definition `remainder`: the
  model's `closest` of the quotient says whether the remainder is `P % Q` with the sign of `x`, or `Q - P % Q` with the
  other sign. Both give a NaN for an infinite `x` or a zero `y`, and `x` for an infinite `y`. `remquo` gives
  `remainder`'s result and `quotient`: that nearest whole number modulo 2^31, negative when the signs differ, and 0
  where the remainder is a NaN or `y` is infinite.
- `nextafter` gives a NaN if either argument is one, `y` if they are equal, and else a float that the standard library's
  `IsNextUp` or `IsNextDown` says is the next after `x` toward `y`.

Each holds for `f64` with `binary64`, and for the `f32` form with `binary32`. A result that is a NaN is said only to be
a NaN: the contracts compare `canonicalize result`, as the crate and the processor give NaNs of several patterns.

The proofs of `trunc`, `floor`, `ceil` and the other exact functions work from the bits, as the code does: they show
which float a pattern of bits stands for, as a whole number over 2^1074 (2^149 for `f32`), that clearing the last bits
of its fraction keeps the whole part, and that adding the mask first moves it one unit away from zero, also where that
carries into the field of the exponent. Then the model's rounding of that whole number is shown to give the same float.

**Nothing panics, and every call ends**, in all 84 functions. No shift goes past the width, no addition overflows, no
index leaves its array, and no cast loses a value. The line `#![total]` in `libm/src/lib.rt` makes every function of
the library total, the helpers too, so Rattle proves that each loop ends and that no `panic!` is reached. So the
contracts above hold for every call: a function that is not total may panic or never return, and its `ensures` would
then hold only when it returns.

**For the other 42 functions, nothing more is proved.** `exp`, `exp2`, `expm1`, `log`, `log2`, `log10`, `log1p`,
`pow`, `sin`, `cos`, `tan`, `sincos`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `hypot` and `cbrt`
approximate, each with its `f32` form. None of them has a contract on its value: neither the
value nor its accuracy is proved. They are the crate's code, operation by operation, and the tests compare their bits.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does it give the bits that the Rust crate gives? | The vector test compares every case, with NaNs compared as NaNs. The contracts say nothing of the crate |
| The value, and the accuracy, of `exp`, `log`, `pow`, `sin`, `cos`, `tan` and the other functions that approximate | The same tests, and for nineteen `f32` functions all 2^32 inputs, from `expf` to `roundf`. Their accuracy is the crate's, which the crate's own tests measure; nothing here measures it |
| The flags of the processor, such as inexact and underflow | Nothing. The crate's `force_eval!`, which only raises them, is left out |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **Rattle's model of IEEE 754**: which float a pattern of bits is, and what `sqrt`, `-`, `*`, `<`, `rem`, `round`,
  `closest` and the roundings to a whole number give. The contracts are stated in it, so it is part of what to review.
  The tests run the code on the real processor and compare with the Rust crate.
- **Rattle's standard library**, whose `MaybeNan` carries the arithmetic that may give a NaN, and whose contracts for
  `to_bits`, `from_bits`, `is_nan`, `is_sign_negative`, `next_up`, `next_down` and the comparisons say what they do in
  the model. `nextafter`'s contract is stated with `IsNextUp` and `IsNextDown`, so it is as good as those.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
