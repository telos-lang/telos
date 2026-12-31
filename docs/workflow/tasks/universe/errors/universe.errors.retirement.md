---
ticket_code: T0281
status: planned
priority: P1
work_unit: T9
gate: G9
decisions: [D1, D2, D3, D7, D9, D11]
depends_on: [T0280]
---

# Retire class keys, ordinal reads and legacy entry points in a paired image

Planned · P1 · [T9](../../../plans/universe/errors/implementation.md#t9-version-and-retire) · [G9](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D3, D7, D9, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Reject stale or malformed artifacts](universe.errors.portability.md).

## Scope

Remove the temporary class adapter and the old positional layout in one candidate with a rebuilt canonical Universe. Retain the previous working toolchain and image as a rollback pair.

## Implementation

1. Reconcile native metadata, class and trait registrations, prelude exceptions, bootstrap invariants, exports and serialized keys. Retire ErrorObject where introduced, class-only Error layout, old ordinals, message mutation, duplicate raise paths and renderer probes. Keep BaseError as the opt-in user class.
2. Audit resolved declarations, call sites, wrappers, constructors and re-exports against the ledger. Distinguish type tests and Result::Error from inheritance and obsolete root construction. Preserve the chosen host compatibility symbol policy without instance-slot reads.
3. Rebuild through the owning image producer and repeat the strict load, fresh source-denied consumer and negative mixed-version trials against the actual post-removal candidate. Restore the previous pair in an isolated rollback trial.

## Acceptance criteria

- [ ] All standard raisable conditions are immutable data with Error evidence and an explicit Debug policy. No standard declaration derives from Error, ErrorObject or BaseError. A user class with explicit evidence still works through the intended base.
- [ ] No producer, renderer or native binding uses the retired slot positions, root constructors or mutable selectors. Exact case handlers, group catches and qualified result construction still work. A stale client receives the documented diagnostic.
- [ ] The rebuilt pair passes the portability checks, mixed pairs reject before execution and the preserved prior pair reproduces the baseline. Rollback restores both components together.

## Verification

Attach the final resolved-use audit, native catalog diff, canonical image identity, post-removal package and guest results and rollback transcript. Keep removal private until the evidence matches the exact candidate.

## References

- Telos source · [`.telos`](../../../plans/universe/errors/source/universe/src/.telos) · [`diagnostic/.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/runtime.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/runtime.telos) · [`result.telos`](../../../plans/universe/errors/source/universe/src/result.telos) · [`testing/.telos`](../../../plans/universe/errors/source/universe/src/testing/.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Rust reference · [`bridge.rs · raise`](../../../plans/universe/errors/source/rust/src/bridge.rs#L33) · [`bridge.rs · frozen_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L179) · [`control.rs · Raised`](../../../plans/universe/errors/source/rust/src/control.rs#L46) · [`flow.rs · resolve`](../../../plans/universe/errors/source/rust/src/flow.rs#L42) · [`flow.rs · raise_uses_exact_member_and_keeps_mediation`](../../../plans/universe/errors/source/rust/tests/flow.rs#L16)
- Integration points · [`telos-native-meta/src/universe.rs`](../../../../../telos-native-meta/src/universe.rs) · [`telos-semantic/src/prelude.rs`](../../../../../telos-semantic/src/prelude.rs) · [`telos-core/src/universe/core_classes.rs`](../../../../../telos-core/src/universe/core_classes.rs) · [`telos-core/src/universe/invariants.rs`](../../../../../telos-core/src/universe/invariants.rs) · [`telos-core/src/vm/bootstrap.rs`](../../../../../telos-core/src/vm/bootstrap.rs) · [`telos-core/src/vm/api.rs`](../../../../../telos-core/src/vm/api.rs) · [`telos-core/src/primitive/error.rs`](../../../../../telos-core/src/primitive/error.rs) · [`telos-core/src/diagnostics/traceback.rs`](../../../../../telos-core/src/diagnostics/traceback.rs) · [`telos-core/src/modules/canonical_artifact.rs`](../../../../../telos-core/src/modules/canonical_artifact.rs)
- Design and evidence · [retiring the class root](../../../plans/universe/errors/migration.md#retiring-the-class-root) · [source path from declaration to host](../../../plans/universe/errors/current-state.md#source-path-from-declaration-to-host) · [t9 version and retire](../../../plans/universe/errors/implementation.md#t9-version-and-retire)
