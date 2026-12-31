---
ticket_code: T0259
status: planned
priority: P1
work_unit: T6
gate: G6
decisions: [D1, D3, D4, D5, D6, D10]
depends_on: [T0256]
---

# Expose checked error facts to completion, rename, fixes and TelosDoc

Planned · P1 · [T6](../../../plans/universe/errors/implementation.md#t6-produce-one-diagnostic-per-chosen-sink) · [G6](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D1, D3, D4, D5, D6, D10](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Compose application reports](universe.errors.reports.md).

## Scope

Connect semantic facts to completion, signature help, hover, navigation, rename, code actions, formatting and TelosDoc. Avoid guessing from attribute spelling or executing a user formatter for previews.

## Implementation

1. Publish range-aware references for declaration fields, holes, cause symbols, formatter obligations and handler bindings. Offer valid remaining labels and authorized candidates in incomplete syntax.
2. Show domain codes and help separately from compiler diagnostic identifiers. Suggest exact targets, missing cases and explicit Result handling. Offer conversion and postfix actions only when the relevant feature and proof are available.
3. Apply atomic edits against the document revision. Preserve literal text and unrelated names. Document returned, raised and terminal outcomes separately and preserve recipe formatting across repeated runs.

## Acceptance criteria

- [ ] A typo in `actaul` highlights only the field token. Integer formatting completions require a valid witness. An interpolated cause and conflicting conversion are excluded from suggestions.
- [ ] Renaming the declaration updates both templates and `#field` without changing the prefix, prose, other owners or stable code. A stale edit is refused or recomputed.
- [ ] Source and imported public views agree on authorized references and handler types. Hidden cases and fields remain inaccessible. Formatting is idempotent and public documentation links reach the correct owner.

## Verification

Run focused JSON-RPC requests before and after rename, import change and removal of a witness. Compare cold results and apply the fixes to a disposable consumer. Use extension-host tests when extension behavior changes.

## References

- Telos source · [`diagnostic/attributes.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/attributes.telos) · [`diagnostic/search.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/search.telos) · [`callable/closure.telos`](../../../plans/universe/errors/source/universe/src/callable/closure.telos)
- Telos tests · [`errors/scenarios.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos)
- Rust reference · [`assist.rs · remaining_labels`](../../../plans/universe/errors/source/rust/src/assist.rs#L82) · [`assist.rs · rename_sites`](../../../plans/universe/errors/source/rust/src/assist.rs#L18) · [`assist.rs · hover`](../../../plans/universe/errors/source/rust/src/assist.rs#L124) · [`recipe.rs · references`](../../../plans/universe/errors/source/rust/src/recipe.rs#L116) · [`recipes.rs · bound_rename_edits_only_the_holes_and_symbol_name_and_refuses_stale_ranges`](../../../plans/universe/errors/source/rust/tests/recipes.rs#L309)
- Integration points · [`telos-semantic/src/source_index/occurrence.rs`](../../../../../telos-semantic/src/source_index/occurrence.rs) · [`telos-semantic/src/editor.rs`](../../../../../telos-semantic/src/editor.rs) · [`telos-lsp/src/completion.rs`](../../../../../telos-lsp/src/completion.rs) · [`telos-lsp/src/hover.rs`](../../../../../telos-lsp/src/hover.rs) · [`telos-lsp/src/code_actions.rs`](../../../../../telos-lsp/src/code_actions.rs) · [`telos-lsp/src/signature_help.rs`](../../../../../telos-lsp/src/signature_help.rs) · [`telos-lsp/src/format.rs`](../../../../../telos-lsp/src/format.rs) · [`telos-doc/src/reference.rs`](../../../../../telos-doc/src/reference.rs) · [`telos-lsp/tests/`](../../../../../telos-lsp/tests/)
- Design and evidence · [authoring assistance](../../../plans/universe/errors/reporting.md#authoring-assistance) · [proposed diagnostic set](../../../plans/universe/errors/reporting.md#proposed-diagnostic-set)
