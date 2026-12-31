---
ticket_code: T0280
status: planned
priority: P1
work_unit: T9
gate: G9
decisions: [D1, D4, D6, D7, D11]
depends_on: [T0277]
conditional_dependencies:
  postfix_propagation: T0279
  platform_io: T0276
---

# Qualify clean imports, version changes and source-denied execution

Planned · P1 · [T9](../../../plans/universe/errors/implementation.md#t9-version-and-retire) · [G9](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D4, D6, D7, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Migrate clients and exports](universe.errors.clients.md).

If the candidate enables postfix propagation, also require [Lower postfix propagation](universe.errors.propagation.md). If it ships the new platform provider, also require [Qualify a platform I/O provider](universe.errors.io-provider.md). Record the feature set in the candidate manifest.

## Scope

Verify the actual wire, semantic import, executable materializer and loader changes accumulated across the preceding tickets. Freeze the included features and version set before removing any compatibility key.

## Implementation

1. Inventory the fields and version changes already owned by each slice. Check remapping of stable declaration, variant, component, selector, requirement, callable and witness identities, type applications, source ranges, visibility, codes and recipe dependencies. Use the current schema and catalog owners to allocate any missing version changes.
2. Build a provider and independent consumer. Compare cold and edited source with a strict matching Universe image and a new process denied provider source. Prove denial with a control that fails on attempted fallback. Exercise each included feature through the public consumer.
3. Corrupt one dimension at a time, including version, catalog, owner, selector, witness, field reference, lengths, segment counts and ranges. Verify validation before publication or execution. Assert that no live heap, frame, occurrence, unresolved inference variable or transfer state crosses the artifact boundary.

## Acceptance criteria

- [ ] Each included family agrees on payload, membership, trace, code lookup, visibility, help, typed conversion when enabled and rendered output. The fresh consumer performs no provider rebuild or source access.
- [ ] A stale or malformed image fails deterministically with no partial declarations, executable work or fallback. Replacing it with the valid image restores the same result. The frozen older toolchain still accepts its own image.
- [ ] Edits to text, help, field identity, field type, cause, conversion and visibility each produce the expected invalidations. Unaffected proofs survive. Diagnostics, editor ranges and output converge with a cold run after removal and restoration.

## Verification

Attach the candidate manifest, schema and catalog versions, strict-image and separately source-denied commands, access log, negative corruption matrix and cold versus incremental comparisons. Any failed denial control or stale-image acceptance holds retirement.

## References

- Telos source · [`.telos`](../../../plans/universe/errors/source/universe/src/.telos) · [`diagnostic/.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/.telos) · [`diagnostic/error.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`diagnostic/attributes.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/attributes.telos) · [`diagnostic/report.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/report.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos) · [`errors/scenarios.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Rust reference · [`lib.rs · MemberId`](../../../plans/universe/errors/source/rust/src/lib.rs#L19) · [`lib.rs · Witness`](../../../plans/universe/errors/source/rust/src/lib.rs#L17) · [`recipe.rs · Plan`](../../../plans/universe/errors/source/rust/src/recipe.rs#L104) · [`recipe.rs · Package`](../../../plans/universe/errors/source/rust/src/recipe.rs#L335) · [`flow.rs · Test`](../../../plans/universe/errors/source/rust/src/flow.rs#L60) · [`bridge.rs · Dispatch`](../../../plans/universe/errors/source/rust/src/bridge.rs#L24) · [`recipes.rs · atomic_publication_checks_completeness_uniqueness_and_removal`](../../../plans/universe/errors/source/rust/tests/recipes.rs#L138)
- Integration points · [`docs/spec/compiler/telosc.md`](../../../../../docs/spec/compiler/telosc.md) · [`telos-compiler-artifact/src/`](../../../../../telos-compiler-artifact/src/) · [`telos-semantic/src/artifact/`](../../../../../telos-semantic/src/artifact/) · [`telos-core/src/artifact/semantic_materialize.rs`](../../../../../telos-core/src/artifact/semantic_materialize.rs) · [`telos-core/src/modules/package_artifact.rs`](../../../../../telos-core/src/modules/package_artifact.rs) · [`telos-core/src/modules/universe_artifact_store.rs`](../../../../../telos-core/src/modules/universe_artifact_store.rs) · [`telos-core/tests/core/modules/package_acceptance.rs`](../../../../../telos-core/tests/core/modules/package_acceptance.rs) · [`telos-core/tests/core/modules/attribute_artifact_equivalence.rs`](../../../../../telos-core/tests/core/modules/attribute_artifact_equivalence.rs)
- Design and evidence · [t9 version and retire](../../../plans/universe/errors/implementation.md#t9-version-and-retire) · [test obligations by gate](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [where to add evidence](../../../plans/universe/errors/verification.md#where-to-add-evidence)
