---
ticket_code: T0092
---

# opt.compile.source-syntax-summaries — Introduce portable declaration/source summaries (ARTF003 S7)

Priority: **P0 incremental**  
State: **OPEN**
Dependencies: 002A shared gate interface; feeds 002B  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Repeated structural walks and module-granular invalidation impose work even on body-only edits. Existing inline structural hashes are a useful bridge but lack a reusable declaration-owned boundary.

## Source anchors

`telos-ast/src/structural_hash.rs`; `telos-modules/src/query.rs`; `telos-modules/src/source.rs`; `telos-semantic/src/session.rs`; `db/key.rs`; `db/fingerprint.rs`; `ARTF003 S7`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Define module, declaration, callable-signature, field and import syntax summaries using stable owner identities and versioned structural hashes. Split body text and signature input; distinguish range-insensitive semantic identity from range-sensitive diagnostics/source attachments. Produce summaries at parse/source product boundaries once per changed module, preserve unchanged entries, and consume them before semantic providers (002). Cover added/deleted declarations and overload ordering; use stable keys rather than arena addresses or source offsets. Avoid adding a second AST or parse cache.

## Invariants and acceptance

Body edit, whitespace/range movement, add/delete, overload reorder, import alias and edit/revert fixtures; unaffected summary fingerprints remain equal; affected providers see changed direct inputs; deterministic encoding and cold parity.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Product layout and change classification

Use [structural_hash.rs](../../../../telos-ast/src/structural_hash.rs), [module query products](../../../../telos-modules/src/query.rs), [source](../../../../telos-modules/src/source.rs) and [semantic session](../../../../telos-semantic/src/session.rs). Extend current portable fingerprint formulas; do not introduce a parallel syntax identity registry.

| Summary (proposed name) | Inputs | Excluded from semantic fingerprint |
|---|---|---|
| ModuleSourceSummary | identity, declaration membership, import topology, module-level syntax roles | individual callable body payload |
| DeclarationSyntaxSummary | owner key, kind, generic parameters, superclass/conformance/header, ordered members as semantically relevant | method bodies |
| CallableSyntaxSummary | stable owner + callable discriminator, signature/effective-definition inputs, attributes affecting semantics | body except inferred signature dependency via checked product |
| FieldSyntaxSummary | owner, name, modifiers, type annotation, lifecycle/initializer classification | unrelated member bodies |
| ImportSyntaxSummary | import path/alias/filter, visibility/ordering if semantically relevant | comments |

Keep body digest and attachment/range digest separately. A body edit can affect inferred return products despite unchanged signature syntax. Whitespace edits may shift every range: don't serve old diagnostic spans unless remapped or rebuilt. Include schema/producer version in durable encoding and distinguish absent optional value from empty. Use canonical stable identity even when overload insertion moves ordinal positions; if existing owner discriminator cannot disambiguate overloads safely, invalidate the affected owner bucket rather than guessing.

Build summaries in changed parse/link modules, compare previous by stable key, emit added/changed/retired sets. Wire to opt.compile.pre-provider-query-gates (slice B). Demonstrate declaration-local work on a wide module, not only modules without structural changes. Avoid persisting duplicate entire ASTs.

## 2026-12-08 — plan-local ACQ implementation record reconciliation

- [ACQ-007 — Resolve declaration contract source identities once](../closed/opt.compile.archon.single-source-callable-identity-resolution.md) · [result](../../logs/opt/2026-12-08-semantic-single-source-callable-identity-resolution.md) — STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven.

Existing lifecycle and acceptance gates remain unchanged; these are retrospective scoped records, not new global tasks.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Body-free signature hashing is present, with source anchors where provenance requires them. The functions still hash AST syntax; their comments identify S7 summaries as future work. ACQ-007 is a separate source-identity improvement.

Source anchors: `telos-semantic/src/db/fingerprint.rs::signature_direct_input_fingerprint, function_signature_direct_input_fingerprint`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.
