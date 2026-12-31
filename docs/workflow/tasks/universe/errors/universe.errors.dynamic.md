---
ticket_code: T0272
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 4
decisions: [D1, D6, D11]
depends_on: [T0268]
---

# Distinguish pack, type, mutation and declaration failures at their producers

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D6, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Migrate the test framework](universe.errors.testing.md).

## Scope

Classify remaining argument expansion, reflection, mutation, pattern and invalid program states where their origins are still known. Preserve compile-time rejection and avoid exposing malformed executables as guest errors.

## Implementation

1. Audit argument arity, computed and repeated labels, record keys, star expansions, associated-family and selector-pattern mismatches. Pair static failures with genuine Dynamic inputs. Preserve selector, slot and admitted type domain at checked boundaries.
2. Handle class allocation and reflective type checks including abstract class, non-class, non-instance and direct enum root misuse. Separate an exhausted match from a typed route refusal. Distinguish invalid compare and hash returns from ordinary argument failures.
3. Map concurrent, frozen and immutable-payload writes to MutationError before mutation. Reject layout, namespace, superclass, binding, variant and slot corruption at declaration, import or fatal owners according to reachability. Assign every Message and NotAllowed site to this ticket or a named remaining owner.

## Acceptance criteria

- [ ] A typed-away error stays a compile-time diagnostic. Its genuine dynamic counterpart crosses one check and emits the evidenced family with the correct descriptor, slot or reason. No argument is evaluated twice.
- [ ] Pattern failure retains the subject behind a safe Debug projection. Rejected mutations preserve all original contents and never give access to a frozen field.
- [ ] Malformed artifacts fail before publication. Proven internal faults cannot be recovered by a root handler. The disposition ledger names a test or reachability proof for every covered site and no blanket string translator exists.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Pair static, Dynamic and malformed-image fixtures. Save semantic diagnostics, instruction path, check counts, payload and host disposition. Exercise one edited pack shape incrementally.

## References

- Telos source · [`diagnostic/runtime.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/runtime.telos) · [`diagnostic/type_error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/type_error.telos) · [`diagnostic/argument.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/argument.telos) · [`feature/unsupported.telos`](../../../plans/universe/errors/source/universe/src/feature/unsupported.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Rust reference · [`bridge.rs · Checked`](../../../plans/universe/errors/source/rust/src/bridge.rs#L20) · [`bridge.rs · Dispatch`](../../../plans/universe/errors/source/rust/src/bridge.rs#L24) · [`flow.rs · Proof`](../../../plans/universe/errors/source/rust/src/flow.rs#L7) · [`control.rs · Stop`](../../../plans/universe/errors/source/rust/src/control.rs#L193) · [`flow.rs · a_dynamic_receiver_crosses_the_boundary_once_before_normal_dispatch`](../../../plans/universe/errors/source/rust/tests/flow.rs#L122)
- Integration points · [`telos-core/src/error.rs`](../../../../../telos-core/src/error.rs) · [`telos-core/src/compiler/lib/expr.rs`](../../../../../telos-core/src/compiler/lib/expr.rs) · [`telos-core/src/artifact/validate/pack_flow.rs`](../../../../../telos-core/src/artifact/validate/pack_flow.rs) · [`telos-core/src/product/mod.rs`](../../../../../telos-core/src/product/mod.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/pattern_ops.rs`](../../../../../telos-core/src/vm/pattern_ops.rs) · [`telos-core/src/vm/adt.rs`](../../../../../telos-core/src/vm/adt.rs) · [`telos-core/src/primitive/class.rs`](../../../../../telos-core/src/primitive/class.rs) · [`telos-core/src/primitive/object.rs`](../../../../../telos-core/src/primitive/object.rs) · [`telos-core/src/primitive/record.rs`](../../../../../telos-core/src/primitive/record.rs)
- Design and evidence · [VM disposition](../../../plans/universe/errors/migration.md#vm-disposition) · [existing structured errors](../../../plans/universe/errors/migration.md#existing-structured-errors) · [first experiment](../../../plans/universe/errors/verification.md#first-experiment)
