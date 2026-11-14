# `universe.math`

This package provides binary64 mathematical functions, constants, exact
integer algorithms, compensated floating-point summation, and complex-number
operations. The public surface includes exponential and logarithmic
functions, trigonometric and hyperbolic functions, angle conversion, `gcd`,
`lcm`, `factorial`, `sum`, and constants such as `pi`, `tau`, and `e`.

`NumericalRangeError` and `NumericalEvaluationError` represent numerical
failures. Complex functions are in `math/complex.telos`; implementation notes
are in [`src/math/README.md`](../src/math/README.md).

```telos
from universe.math import sqrt, sin, pi
```
