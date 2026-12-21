# `universe.functional`

This package provides typed values for composing stateful computations,
environment-dependent computations, logs, validation, and effects. Its APIs
include `State`, `Reader`, `Writer`, `Journal`, `Either`, and `Validation`;
persistent `Chain` and `NonEmpty` sequences; `Semigroup` and `Monoid` helpers;
fold and traversal utilities; kind-indexed effect contexts; and `Lens`, `Iso`,
`Optional`, and `Prism` optics.

`State` and `Reader` defer work until `run`. `Writer` combines logs through a
`Semigroup`; `Validation` combines independent errors, while `Result` supports
dependent fail-fast computation. `Chain` and `Journal` retain persistent
structure. Callback purity and algebraic laws remain caller obligations.

```telos
from universe.functional import State, StateStep, Reader, Validation
```
