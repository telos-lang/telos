# Remaining implementation/verification gates

Gates are verified through Archon for package claims and through
`telos-core/tests/core/modules/measure_probes.rs` for compiler claims. See
[docs/testing.md](docs/testing.md) for the commands. A gate is not passed by
process exit status alone.

## G0 — compile the project
`archon check` and `archon build` against `packages/measure/Archon.toml`, run
through `scripts/verify.sh`. Repair syntax only where current repository grammar
requires it.

## G1 — Rational runtime
Archon runtime cases `rational::*`: exact arithmetic and arbitrary-precision
values.

## G2 — Dimension runtime
Archon runtime cases `dimension::*`: cancellation, powers, order-independent
equivalence, persistence, and absence of mutable backing state.

## G3 — generic unit observation
Runtime cases `quantity::*` and `standard::*` verify
`Quantity<Length,Rational>.in(LinearUnit<Length>)`. The compile-fail fixture
`wrong-unit-observation` must report its exact diagnostic code over its exact
primary range.

## G4 — associated-output semantic algebra
Runtime case `quantity::velocity times time` checks the value. The compile-pass
fixture `semantic-product` must analyze with no error diagnostics. Exact
`Quantity<Length,Rational>` result-type proof is not yet in the harness; it
belongs with the associated-output static probe (F05 Tier 3).

## G5 — affine associated difference
Runtime cases `temperature::*` verify point subtraction and named translation.
The compile-pass fixture `affine-difference` must analyze cleanly; the
compile-fail fixture `point-plus-point` must report its exact diagnostic.

## G6 — cross-project evidence
`tests/projects/custom-units` and `tests/projects/custom-units-consumer` build
through Archon as declared dependencies. Exact generic type identity across the
boundary is not yet asserted by the harness.

## G7 — const materialization
`const thousand = Scale(1000)` in `tests/compile/pass/const-data-runtime-call.telos`
must reduce statically: the `measure_const_data_reduces_statically_without_dynamic_boundary`
probe asserts the exact `Reduced` outcome. Runtime materialization agreement is
not yet asserted; a value that loses its runtime behavior after materialization
is a compiler/runtime incident.
