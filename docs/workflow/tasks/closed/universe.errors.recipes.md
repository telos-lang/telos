---
ticket_code: T0253
status: closed
priority: P1
work_unit: T5
gate: G5
decisions: [D1, D4, D5]
depends_on: [T0244]
---

# Resolve the canonical error attribute and check deferred templates

Closed · P1 · [T5](../../plans/universe/errors/implementation.md#t5-generate-ordinary-evidence-and-tooling-metadata) · [G5](../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D4, D5](../../plans/universe/errors/decisions.md#ratification-register) · [Queue](../universe/errors/README.md)

## Dependencies

Requires [Run the first structured raise](universe.errors.raise-execution.md).

## Scope

Resolve one imported recipe per product or exact case. Bind deferred templates to logical components using the ordinary interpolation grammar and formatter obligations.

## Implementation

1. Preserve root and member call delimiters so bare `@error` differs from `@error()`. Resolve the attribute and member identities before staging. Keep equally named unrelated attributes on the ordinary path.
2. After layout, bind direct local names, positional payload names and `cause: #field` to component IDs and exact case owners. Retain raw format specs, typed obligations and ranges. Check constant code, labels and help independently.
3. Implement the declaration routes in the draft, including custom Display and `@error.forward`. Reject stacked error recipes on a single owner. Record conversion consent with its source component for G8. Keep generated conversions disabled until that gate.

## Acceptance criteria

- [x] An aliased import and an overloaded case base resolve correctly. Missing components, unknown or repeated labels, spreads, a second recipe and an empty call each produce a precise diagnostic.
- [x] Hexadecimal formatting requires the same proof as console interpolation. Debug holes, paths, calls, arithmetic, controls in help and interpolation of the selected cause fail at their offending fragment.
- [x] Direct, existential and single-Option causes preserve their exact selection. An unjustified generic bound, multiple option layers and a forwarding override are rejected. Checking never executes a formatter.

## Verification

Use the binary, HTTP and checkout declarations as positive inputs. Port negative recipe fixtures to the semantic harness with exact source ranges. Compare a same-named ordinary attribute and an explicit string concatenation against a genuine interpolation.

## References

- Telos source · [`diagnostic/attributes.telos`](../../plans/universe/errors/source/universe/src/diagnostic/attributes.telos) · [`diagnostic/type_error.telos`](../../plans/universe/errors/source/universe/src/diagnostic/type_error.telos)
- Telos tests · [`errors/scenarios.telos`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Guest fixtures · [`binaryFailureHasCoordinates`](../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L66)
- Rust reference · [`recipe.rs · bind`](../../plans/universe/errors/source/rust/src/recipe.rs#L191) · [`recipe.rs · Semantics`](../../plans/universe/errors/source/rust/src/recipe.rs#L42) · [`recipes.rs · reject_impure_unknown_ambiguous_and_incompatible_recipes`](../../plans/universe/errors/source/rust/tests/recipes.rs#L94)
- Integration points · [`telos-ast/src/ast.rs`](../../../../telos-ast/src/ast.rs) · [`telos-ast/src/parser.rs`](../../../../telos-ast/src/parser.rs) · [`telos-semantic/src/attribute_analysis.rs`](../../../../telos-semantic/src/attribute_analysis.rs) · [`telos-semantic/src/attribute_staging.rs`](../../../../telos-semantic/src/attribute_staging.rs) · [`telos-semantic/src/console_intrinsic.rs`](../../../../telos-semantic/src/console_intrinsic.rs) · [`telos-semantic/src/cli_derive_plan.rs`](../../../../telos-semantic/src/cli_derive_plan.rs)
- Design and evidence · [labels and validation](../../plans/universe/errors/declarations.md#labels-and-validation) · [templates are checked code with a narrow scope](../../plans/universe/errors/declarations.md#templates-are-checked-code-with-a-narrow-scope)

## Acceptance review

The parser keeps both delimiter spans. The semantic pass resolves the
Universe constructor, joins each case to its exact selector and binds
holes and cause symbols to checked component IDs. The original name and
format ranges feed diagnostics and navigation. Conversion consent stays
on the selected component for G8.

The two [semantic tests](../../../../telos-semantic/tests/semantic/capabilities/error_recipes.rs)
passed with the 47 parser tests and focused binary, HTTP and checkout
probes. The [G5 walkthrough](../../../implementation/DIAG001-result-error-surface/C1-result-errors/DIAG001.C1.P2-walkthrough.md#g5-error-recipes)
separates this evidence from execution and transport.
