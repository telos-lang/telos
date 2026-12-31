---
ticket_code: T0267
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 3
decisions: [D1, D6, D11]
depends_on: [T0265, T0266]
---

# Emit witnessed contract violations and keep attribute contexts sealed

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D6, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Migrate collection failures](universe.errors.collections.md) · [Qualify tuples and strict zip](universe.errors.iteration.md).

## Scope

Replace the three contract classes at compiler-generated checks without changing mode, guard ordering or which code may issue an attribute context.

## Implementation

1. Lower preconditions, postconditions and invariants to exact ContractViolation cases. Supply the declaring holder, real selector when available and condition text derived from the original expression, subject to the existing disclosure policy.
2. Preserve the configured contract modes. Check entry, fallthrough, explicit return, nested call, exceptional exit and receiver-specific invariant reentrancy. Keep return expressions single evaluation.
3. Keep compiler context issuance sealed. Use internal AttributeRejection only for executable rejection bodies. Preserve compile-time rejection of invalid authoring or forged authority, with no partial attribute products.

## Acceptance criteria

- [ ] Each case matches its exact handler and the root, and misses the other two handlers. The declaring descriptor and condition survive imported execution. Disabled checks have zero predicate effects.
- [ ] Enabled checks match prior predicate counts and order for both ordinary and explicit returns. Nested checks on a different receiver still run. Exceptional paths release any guard.
- [ ] Guest attempts to manufacture a context fail before execution. A rejected generation transaction leaves no new public member or witness and a valid subsequent revision succeeds.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Compare generated instructions and counters for paired enabled and disabled fixtures, then test invalid and repaired attribute packages. Include an imported contract.

## References

- Telos source · [`diagnostic/contracts.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/contracts.telos) · [`attribute.telos`](../../../plans/universe/errors/source/universe/src/attribute.telos) · [`diagnostic/attributes.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/attributes.telos)
- Rust reference · [`bridge.rs · raise`](../../../plans/universe/errors/source/rust/src/bridge.rs#L33) · [`control.rs · Exit`](../../../plans/universe/errors/source/rust/src/control.rs#L200) · [`recipe.rs · Package`](../../../plans/universe/errors/source/rust/src/recipe.rs#L335) · [`recipes.rs · atomic_publication_checks_completeness_uniqueness_and_removal`](../../../plans/universe/errors/source/rust/tests/recipes.rs#L138)
- Integration points · [`telos-core/src/compiler/attributes.rs`](../../../../../telos-core/src/compiler/attributes.rs) · [`telos-core/src/primitive/attribute.rs`](../../../../../telos-core/src/primitive/attribute.rs) · [`telos-core/src/primitive/attribute_capability.rs`](../../../../../telos-core/src/primitive/attribute_capability.rs) · [`telos-core/src/vm/attribute.rs`](../../../../../telos-core/src/vm/attribute.rs) · [`packages/universe/src/attribute.telos`](../../../../../packages/universe/src/attribute.telos) · [`packages/universe/src/diagnostic/contracts.telos`](../../../../../packages/universe/src/diagnostic/contracts.telos) · [`telos-core/tests/core/modules/attribute_artifact_equivalence.rs`](../../../../../telos-core/tests/core/modules/attribute_artifact_equivalence.rs)
- Design and evidence · [class ledger](../../../plans/universe/errors/migration.md#class-ledger) · [producers and callers](../../../plans/universe/errors/migration.md#producers-and-callers) · [test obligations by gate](../../../plans/universe/errors/verification.md#test-obligations-by-gate)
