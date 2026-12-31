---
ticket_code: T0269
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 4
decisions: [D1, D2, D11]
depends_on: [T0268]
---

# Preserve arithmetic and numerical operation identity across native paths

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Migrate the test framework](universe.errors.testing.md).

## Scope

Separate arithmetic domain failures from numerical range and evaluation failures. Preserve exact operation and type evidence across primitives, reductions and higher-level numeric APIs.

## Implementation

1. Inventory divide by zero, overflow, conversion, nonfinite, invalid shift, invalid bit index, undefined operation and numeric-limit producers. Construct each ArithmeticError case before the selector, source/target descriptors or integer operands are lost.
2. Migrate NumericalRangeError and NumericalEvaluationError to the appropriate NumericalError cases. Require a real iteration count for nonconvergence and preserve an evaluation reason otherwise. Check exported construction even when a case has few callers.
3. Add NumericFailure evidence and retain narrower catches. Audit integer helpers, sum and mean, rational and complex operations for argument guards versus out-of-range results. Leave parsing with the text products and hard limits with the host.

## Acceptance criteria

- [ ] Boundary operands and the next invalid inputs prove the exact operation, target, count, index or limit for each supported case. A failed numeric conversion is distinguishable from rejected textual input.
- [ ] Finite reduction overflow, a genuine convergence failure where supported and an evaluation failure stay distinguishable. No iteration count is guessed. Existing valid reductions and their evaluation counts agree.
- [ ] Each arithmetic and numerical product matches the numeric group and its intended exact handler. A host budget breach bypasses both. Public imports and rewritten constructors compile with documented breaks.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Run native operation vectors and guest reduction fixtures through direct and imported callers. Include zero, extreme finite values, negative counts and a mismatched target. Record dispositions for unreachable variants.

## References

- Telos source · [`math/.telos`](../../../plans/universe/errors/source/universe/src/math/.telos) · [`math/errors.telos`](../../../plans/universe/errors/source/universe/src/math/errors.telos) · [`math/integer.telos`](../../../plans/universe/errors/source/universe/src/math/integer.telos) · [`math/reduction.telos`](../../../plans/universe/errors/source/universe/src/math/reduction.telos) · [`int.telos`](../../../plans/universe/errors/source/universe/src/int.telos) · [`float.telos`](../../../plans/universe/errors/source/universe/src/float.telos) · [`numeric/complex.telos`](../../../plans/universe/errors/source/universe/src/numeric/complex.telos) · [`numeric/rational.telos`](../../../plans/universe/errors/source/universe/src/numeric/rational.telos)
- Rust reference · [`bridge.rs · raise`](../../../plans/universe/errors/source/rust/src/bridge.rs#L33) · [`bridge.rs · SafeValue`](../../../plans/universe/errors/source/rust/src/bridge.rs#L150) · [`control.rs · Stop`](../../../plans/universe/errors/source/rust/src/control.rs#L193) · [`native.rs · box_result`](../../../plans/universe/errors/source/rust/src/native.rs#L87)
- Integration points · [`telos-core/src/primitive/int.rs`](../../../../../telos-core/src/primitive/int.rs) · [`telos-core/src/primitive/float.rs`](../../../../../telos-core/src/primitive/float.rs) · [`telos-core/src/primitive/number.rs`](../../../../../telos-core/src/primitive/number.rs) · [`telos-core/src/primitive/math.rs`](../../../../../telos-core/src/primitive/math.rs) · [`telos-core/src/error.rs`](../../../../../telos-core/src/error.rs) · [`packages/universe/src/math/errors.telos`](../../../../../packages/universe/src/math/errors.telos) · [`packages/universe/src/math/reduction.telos`](../../../../../packages/universe/src/math/reduction.telos)
- Design and evidence · [class ledger](../../../plans/universe/errors/migration.md#class-ledger) · [VM disposition](../../../plans/universe/errors/migration.md#vm-disposition) · [test obligations by gate](../../../plans/universe/errors/verification.md#test-obligations-by-gate)
