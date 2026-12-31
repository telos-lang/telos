---
ticket_code: T0273
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 5
decisions: [D1, D6, D7, D10, D11]
depends_on: [T0269, T0270, T0271, T0272]
---

# Differentiate absent, inaccessible, mistyped and declined sends

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D6, D7, D10, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Classify numeric failures](universe.errors.numeric.md) · [Migrate time and random guards](universe.errors.domain-guards.md) · [Separate resource limits](universe.errors.limits.md) · [Classify dynamic boundaries](universe.errors.dynamic.md).

## Scope

Separate the sent message from legacy host kind and selector help. Resolve each public outcome at the actual dispatch decision and close the historical message-slot conflict.

## Implementation

1. Use the baseline to compare the object primitive's slot-one write with the old five-slot layout and JSON kind lookup. Replace positional reads and writes with MessageNotUnderstood carrying the actual receiver and reified sent message.
2. Classify genuine absence, denied access, typed no-applicable-arm, unavailable acquisition and final unsupported operation independently. Preserve private native decline. Avoid replaying the call or probing an inaccessible member for diagnostics.
3. Offer suggestions from visible selectors only and preserve explicit hint precedence. Translate supported legacy kinds at the classified producer using the existing symbol map. Retain an absent kind where appropriate.

## Acceptance criteria

- [ ] A true miss exposes the original receiver, selector and argument values to its authorized catch. No help or JSON path interprets those arguments as kind. Protected fiber, direct handler and host projections agree.
- [ ] Denied access, a rejected typed route, unavailable acquisition and bilateral decline never turn into an ordinary miss. An effect counter proves the send executed once.
- [ ] An inaccessible near-match never appears in suggestions, codes or output. A visible near-match is offered when appropriate, and an explicit help override wins.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Exercise a provider with public and private near-matches through a direct send, intercepted send, protected fiber and uncaught JSON. Archive typed fields separately from kind and help. Repeat after a visibility edit.

## References

- Telos source · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/runtime.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/runtime.telos) · [`diagnostic/method_acquisition_error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/method_acquisition_error.telos) · [`diagnostic/type_error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/type_error.telos) · [`feature/unsupported.telos`](../../../plans/universe/errors/source/universe/src/feature/unsupported.telos) · [`message.telos`](../../../plans/universe/errors/source/universe/src/message.telos) · [`selector.telos`](../../../plans/universe/errors/source/universe/src/selector.telos)
- Rust reference · [`bridge.rs · Dispatch`](../../../plans/universe/errors/source/rust/src/bridge.rs#L24) · [`bridge.rs · frozen_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L179) · [`render.rs · collect`](../../../plans/universe/errors/source/rust/src/render.rs#L234) · [`runtime.rs · misses_preserve_identity_and_only_an_outer_handler_sees_the_new_raise`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L72)
- Integration points · [`telos-core/src/primitive/object.rs`](../../../../../telos-core/src/primitive/object.rs) · [`telos-core/src/primitive/message.rs`](../../../../../telos-core/src/primitive/message.rs) · [`telos-core/src/vm/send.rs`](../../../../../telos-core/src/vm/send.rs) · [`telos-core/src/vm/dispatch.rs`](../../../../../telos-core/src/vm/dispatch.rs) · [`telos-core/src/vm/api.rs`](../../../../../telos-core/src/vm/api.rs) · [`telos-core/src/diagnostics/suggest.rs`](../../../../../telos-core/src/diagnostics/suggest.rs) · [`telos-core/src/diagnostics/traceback.rs`](../../../../../telos-core/src/diagnostics/traceback.rs) · [`telos-core/src/universe/invariants.rs`](../../../../../telos-core/src/universe/invariants.rs)
- Design and evidence · [source path from declaration to host](../../../plans/universe/errors/current-state.md#source-path-from-declaration-to-host) · [VM disposition](../../../plans/universe/errors/migration.md#vm-disposition) · [behavioral oracles that are easy to miss](../../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)
