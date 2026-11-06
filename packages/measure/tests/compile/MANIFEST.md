# Compile probes

## Pass

- `const-data-runtime-call.telos` — static data materialization preserves behavior.
- `semantic-product.telos` — associated output produces `Quantity<Length,Rational>`.
- `exact-unit-observation.telos` — exact observation is kind-constrained.
- `affine-difference.telos` — point subtraction projects `PointKind::Difference`.
- `const-prefix-runtime-call.telos` — package const Prefix materializes with behavior.
- `semantic-kind-laws.telos` — product results commute and quotients invert the declared products.

## Fail

- `energy-plus-torque.telos` — same dimension does not erase semantic kind.
- `affine-unit-composition.telos` — affine units do not conform to UnitLike.
- `point-plus-point.telos` — affine points are not addable.
- `wrong-unit-observation.telos` — unit observation is kind-safe.
- `unsupported-semantic-product.telos` — missing semantic algebra is a type error.
- `absorbed-plus-equivalent-dose.telos` — same dimension, distinct dose kinds.
- `frequency-plus-radioactivity.telos` — same inverse-time dimension, distinct kinds.
- `static-proof-wrong-value.telos` — static expectation mismatch raises at compile time.
- `static-proof-wrong-law.telos` — dimensionally invalid semantic law throws at compile time.
- `static-proof-missing-law.telos` — missing semantic product law causes unsatisfied generic constraint.
