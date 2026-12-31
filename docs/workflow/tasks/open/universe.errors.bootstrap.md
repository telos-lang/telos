---
ticket_code: T0241
status: open
priority: P0
work_unit: T2
gate: G2
decisions: [D1, D2, D9, D11]
depends_on: [T0239, T0240]
---

# Bootstrap Error as a trait and keep transitional classes distinct

Open · P0 · [T2](../../plans/universe/errors/implementation.md#t2-prove-one-structured-error-from-source-to-runtime) · [G2](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D2, D9, D11](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Freeze the existing behavior](../closed/universe.errors.baseline.md) · [Reconcile the owning specifications](../closed/universe.errors.authority.md).

## Scope

Make the trait and alias available during Universe bootstrap without interpreting a class layout as trait evidence.

## Implementation

1. Inventory native class keys, implicit imports, object layout assumptions and generated registrations. Register the canonical `Error` trait and `AnyError` alias once. Preserve the existing Result variants and compatibility alias.
2. Stage nominal headers before validating the Display, writer, builder, Option and Result bodies. Keep reporting and I/O out of the bootstrap dependency of the minimal Error surface.
3. If an old class layout is needed, assign it a private transitional identity. Isolate its native allocations and arrange explicit witnesses for every remaining raisable class before client admission.

## Acceptance criteria

- [x] Cold bootstrap and a matching strict image resolve the same trait, existential and final member identities. A user declaration with the same name cannot satisfy bootstrap lookup.
- [x] A corrupt or stale class-key registration fails before any callable is published. Diagnosing bootstrap failure needs no guest Error allocation.
- [x] `Result<Int, String>` loads with its original cases. The binding of qualified `Result::Error` survives an import of the Error trait.

## Verification

Extend core Universe invariant checks at the smallest viable bootstrap tier and add a full-Universe smoke fixture. Record the registration and schema changes, the dependency order and the deliberately mismatched image diagnostic.

## References

- Telos source · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/.telos`](../../plans/universe/errors/source/universe/src/diagnostic/.telos) · [`src/.telos`](../../plans/universe/errors/source/universe/src/.telos) · [`result.telos`](../../plans/universe/errors/source/universe/src/result.telos)
- Rust reference · [`flow.rs · Proof`](../../plans/universe/errors/source/rust/src/flow.rs#L7) · [`bridge.rs · Dispatch`](../../plans/universe/errors/source/rust/src/bridge.rs#L24)
- Integration points · [`telos-native-meta/src/universe.rs`](../../../../telos-native-meta/src/universe.rs) · [`telos-semantic/src/core_surface/`](../../../../telos-semantic/src/core_surface) · [`telos-semantic/src/prelude.rs`](../../../../telos-semantic/src/prelude.rs) · [`telos-core/src/universe/core_classes.rs`](../../../../telos-core/src/universe/core_classes.rs) · [`telos-core/src/vm/bootstrap.rs`](../../../../telos-core/src/vm/bootstrap.rs) · [`telos-core/src/universe/invariants.rs`](../../../../telos-core/src/universe/invariants.rs)
- Design and evidence · [a small public contract](../../plans/universe/errors/declarations.md#a-small-public-contract) · [source path from declaration to host](../../plans/universe/errors/current-state.md#source-path-from-declaration-to-host)
