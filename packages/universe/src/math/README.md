# Complex numerical backend

`packages/universe/src/math/complex.telos` contains source-authored Telos
module functions adapted from CPython 3.13.9's
`Modules/cmathmodule.c` (commit `8183fa5e3f78ca6ab862de7fb8b14f3d929421e0`).
The adaptation keeps CPython's scaled finite algorithms and signed-zero branch
selection while changing the boundary contract to Telos:

- explicit `Complex<Float>` inputs are required;
- no Python `ValueError`/`OverflowError` wrappers are introduced;
- poles, zero divisors, infinities, and indeterminate inputs produce IEEE
  component values;
- `universe.math.complex` exports module functions named `sqrt`, `exp`, `log`,
  `log1p`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `sinh`, `cosh`, `tanh`,
  `asinh`, `acosh`, `atanh`, `powInt`, and `pow`;
- final transcendental bits are backend-dependent within the documented finite
  accuracy tolerance.

The public branch contract is in `docs/specs/complex-numbers.md`:
negative-real cuts use the sign of the imaginary zero, inverse functions retain
their own cuts, and phase preserves both signed `-pi` and `+pi` endpoints.

`log1p` is a Telos extension: it uses a stable near-zero correction and keeps
zero input component signs. Integer powers use source exponentiation by squaring;
the separate principal complex power composes the logarithm and exponential.
The scalar-pair division helper in
`packages/universe/src/numeric/float_complex.telos` uses separately
normalized products rather than CPython's direct division formula.

Finite regression fixtures are independent mpmath 1.4.1 references for exact
binary64 inputs, rounded once after 100–700 decimal digits of evaluation. The
component comparison tolerance is 8e-15 relative plus four minimum subnormals;
zero signs and infinity signs are compared exactly and NaNs by classification.
This is focused acceptance evidence, not a global correctly-rounded guarantee.
