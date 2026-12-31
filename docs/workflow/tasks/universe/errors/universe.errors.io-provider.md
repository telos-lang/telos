---
ticket_code: T0276
status: planned
priority: P2
work_unit: T7
gate: G7
wave: 5
decisions: [D2, D4, D10, D11]
depends_on: [T0275]
---

# Bind portable IoError to a provider with real failure information

Planned · P2 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D4, D10, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Protect buffered stream state](universe.errors.streams.md).

## Scope

Commission this extension only for a concrete platform provider. The overlay defines a portable IoError product. A host I/O diagnostic alone supplies insufficient evidence for a guest operation or path.

## Implementation

1. Name the provider, operation entry points, native registration and documented failure channels in the implementation record. Map actual provider outcomes to portable kinds and operations, retaining unknown real OS codes apart from portable classification.
2. Capture only an authorized path snapshot. Keep missing paths and codes absent. Separate interruption retry, would-block behavior, timeout and host cancellation according to the adapter's contract.
3. Expose the product through the provider's public boundary with complete Error evidence. Keep protocol-specific grouping on its own conforming type and preserve the existing buffered stream protocol cases.

## Acceptance criteria

- [ ] The candidate identifies the real provider and demonstrates at least one genuine failed operation through its native boundary. A mock-only demonstration cannot enable this feature.
- [ ] Known and unknown platform errors, a missing code, an interrupted operation and a private path have explicit expected results. Debug and host output contain no unauthorized path. No conditional conformance depends on a runtime kind.
- [ ] Guest I/O failures use the declared channel. Host loading, compiler diagnostics, cancellation and stream protocol checks retain separate outcomes. A fresh imported provider yields the same typed failure.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Run provider-specific integration fixtures and adapter fault injection. Record the platform, operation, raw versus approved fields and retry count. If the release omits this provider, leave the ticket planned and mark the feature absent in the manifest.

## References

- Telos source · [`io/.telos`](../../../plans/universe/errors/source/universe/src/io/.telos) · [`io/error.telos`](../../../plans/universe/errors/source/universe/src/io/error.telos) · [`collection/bytes.telos`](../../../plans/universe/errors/source/universe/src/collection/bytes.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos)
- Rust reference · [`native.rs · box_result`](../../../plans/universe/errors/source/rust/src/native.rs#L87) · [`bridge.rs · SafeValue`](../../../plans/universe/errors/source/rust/src/bridge.rs#L150) · [`bridge.rs · frozen_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L179) · [`control.rs · Stop`](../../../plans/universe/errors/source/rust/src/control.rs#L193)
- Integration points · [`telos-core/src/primitive/resource.rs`](../../../../../telos-core/src/primitive/resource.rs) · [`telos-core/src/error.rs`](../../../../../telos-core/src/error.rs) · [`telos-core/src/vm/api.rs`](../../../../../telos-core/src/vm/api.rs) · [`packages/universe/src/collection/bytes.telos`](../../../../../packages/universe/src/collection/bytes.telos) · [`docs/spec/lang/diagnostic/planned-taxonomy.md`](../../../../../docs/spec/lang/diagnostic/planned-taxonomy.md)
- Design and evidence · [I/O extensions](../../../plans/universe/errors/migration.md#io-extensions) · [VM disposition](../../../plans/universe/errors/migration.md#vm-disposition) · [evidence and integration boundaries](../../../plans/universe/errors/source/README.md#evidence-and-integration-boundaries)
