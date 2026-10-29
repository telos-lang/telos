# Compile probes

## Pass

- `const-data-runtime-call.telos` — static data materialization preserves behavior.
- `semantic-product.telos` — associated output produces `Quantity<Length,Rational>`.
- `exact-unit-observation.telos` — exact observation is kind-constrained.
- `affine-difference.telos` — point subtraction projects `PointKind::Difference`.

## Fail

- `energy-plus-torque.telos` — same dimension does not erase semantic kind.
- `affine-unit-composition.telos` — affine units do not conform to UnitLike.
- `point-plus-point.telos` — affine points are not addable.
- `wrong-unit-observation.telos` — unit observation is kind-safe.
- `unsupported-semantic-product.telos` — missing semantic algebra is a type error.

- `const-prefix-runtime-call.telos` — package const Prefix materializes with behavior.
- `absorbed-plus-equivalent-dose.telos` — same dimension, distinct dose kinds.
- `frequency-plus-radioactivity.telos` — same inverse-time dimension, distinct kinds.
