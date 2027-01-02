---
ticket_code: T0255
status: closed
priority: P1
work_unit: T5
gate: G5
decisions: [D1, D4, D5, D10]
depends_on: [T0254]
---

# Persist recipe identities, source references and invalidation dependencies

Closed · P1 · [T5](../../plans/universe/errors/implementation.md#t5-generate-ordinary-evidence-and-tooling-metadata) · [G5](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D4, D5, D10](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Generate ordinary witnesses](universe.errors.generation.md).

## Scope

Transport recipe and generated-method facts through the compiler's portable products and incremental database. Downstream tools must work with the provider source unavailable.

## Implementation

1. Export stable owner, exact variant, component, witness, callable, substitution, code owner, template, disclosure and source-map dependencies. Carry separate authorized public projections for documentation and host use.
2. Validate and remap all identities, ranges, selector shapes and segment limits before publication. Reject missing, private or foreign-world evidence. Version the affected owner at introduction.
3. Separate text and help invalidation from changes to field type, visibility, cause, formatter bound or conversion head. Keep unchanged proof and tooling products reusable.

## Acceptance criteria

- [x] A cold consumer and a fresh process with provider source denied agree on messages, causes, public metadata and exact witness dispatch. Private component names and source text stay inaccessible.
- [x] Changing only help refreshes executable presentation and documentation. Changing an obligation rechecks dependent typing. Removing and restoring a recipe produces the cold diagnostics at each step.
- [x] A damaged component reference, wrong case, stale witness or oversized segment list fails before any public entry appears. No live handle, frame token or inference variable is serialized.

## Verification

Extend attribute artifact equivalence with separate disposable packages. Inspect decoded IDs, negative imports and incremental product reuse. Save the source-denied process evidence separately from strict Universe loading.

## References

- Telos source · [`diagnostic/attributes.telos`](../../plans/universe/errors/source/universe/src/diagnostic/attributes.telos) · [`diagnostic/error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/error.telos) · [`text/errors.telos`](../../plans/universe/errors/source/universe/src/text/errors.telos)
- Telos tests · [`errors/scenarios.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Rust reference · [`recipe.rs · Plan`](../../plans/universe/errors/source/rust/src/recipe.rs#L104) · [`recipe.rs · references`](../../plans/universe/errors/source/rust/src/recipe.rs#L116) · [`bridge.rs · SafeValue`](../../plans/universe/errors/source/rust/src/bridge.rs#L150) · [`recipes.rs · real_utf8_attribute_projects_both_live_and_frozen_reports_from_the_decoder`](../../plans/universe/errors/source/rust/tests/recipes.rs#L228)
- Integration points · [`telos-semantic/src/artifact/attribute_export.rs`](../../../../telos-semantic/src/artifact/attribute_export.rs) · [`telos-semantic/src/artifact/attribute_import.rs`](../../../../telos-semantic/src/artifact/attribute_import.rs) · [`telos-semantic/src/source_index/occurrence.rs`](../../../../telos-semantic/src/source_index/occurrence.rs) · [`telos-compiler-artifact/src/`](../../../../telos-compiler-artifact/src/) · [`telos-core/src/artifact/semantic_materialize.rs`](../../../../telos-core/src/artifact/semantic_materialize.rs) · [`telos-core/tests/core/modules/attribute_artifact_equivalence.rs`](../../../../telos-core/tests/core/modules/attribute_artifact_equivalence.rs)
- Design and evidence · [templates are checked code with a narrow scope](../../plans/universe/errors/declarations.md#templates-are-checked-code-with-a-narrow-scope) · [authoring assistance](../../plans/universe/errors/reporting.md#authoring-assistance) · [behavioral oracles that are easy to miss](../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)

## Acceptance review

The [provider and consumer](../../../../telos-core/tests/fixtures/modules/error_recipes/)
exercise schema 3 with a complete overloaded sum, forwarding, optional
and conditional causes. The [package test](../../../../telos-core/tests/core/modules/package_acceptance.rs)
builds a consumer after deleting provider source and executes it in a
fresh process after deleting consumer source. It compares output, case
identities, public template text, host scalar coordinates and denial of
private disclosure. It independently rejects a corrupt component, wrong
case, wrong witness and oversized template.

The [edit test](../../../../telos-core/tests/core/language/error_recipes.rs)
checks executable and documentation changes with the same proof fingerprint,
cold parity for rejected edits and restoration. See the [portable receipts](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#t0255-portable-recipes).
