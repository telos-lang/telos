---
id: LANG009.C1.P7
kind: implementation-handoff
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# LANG009.C1.P7 handoff — explicit callable signatures and inferred stored-property heads

## State

P7 is `IN_PROGRESS / PARTIAL / UNVERIFIED`. The parser, the semantic
field-signature inference, the module-function public-signature rule
(AMEND-07), and maintained-source reconciliation are implemented. No tests,
builds, or formatters were run, so nothing here is verified or passing.
LANG009.C1 is not accepted. LANG009.C2 remains proposed.

## Established rule

Bare `name = expr` and `Self.name = expr` are inferred stored properties.
Typed storage is `name: T [= expr]`, a getter is `name -> T = expr`, and
methods, index accessors, and top-level module functions require explicit
typed signatures. Every module-function parameter is typed, and every
function or getter-form function declares `-> T`, including native and
intrinsic declarations. The full rule set is in
`LANG009.C1.P7-walkthrough.md`.

## Open items

1. Resolved: the user chose to retire the stale source-level test
   `direct_result_cycle_diagnostics_track_incremental_edges_and_match_cold_analysis`
   from `telos-semantic/tests/semantic/incremental/callable_dependencies.rs`.
   It relied on public methods with omitted result types and asserted
   inferred-result SCC behavior, which source can no longer express.
   `inferred_return_refresh_without_declared_result_is_rejected` covers
   rejection. The now-unused `DiagnosticCode` import and the test's entry in
   `telos-semantic/tests/semantic/COVERAGE_LEDGER.md` were removed. The SCC
   assertions were not moved to an internal query test. Historical evidence in
   `docs/implementation/LANG007/**` and
   `docs/implementation-spec/type-system-and-callables/evidence/` still names the
   test and is intentionally unchanged. Nothing was compiled or run.
2. The behavioral gate (build and tests) has not been run. It is separate from
   P7. C1 must be accepted before C2 starts.
3. Concurrent edits in `telos-semantic` `traits.rs` and `impls/queries.rs`
   (deletions) must not be restored wholesale. Neither file was edited in this
   pass.
4. `git status` showed about 986 entries at the start of the conversation. The
   tree must be preserved. Do not run reset, checkout, restore, stash, or clean,
   and do not commit.
5. `telos-ast/tests/lexer.rs:43` keeps an untyped module-function lexer input,
   because changing it requires regenerating an insta snapshot. Decide this
   together with the behavioral gate.
6. Markdown samples still show unsigned Telos-style `fn` examples. They were
   not edited, since docs are out of scope. The files are:
   - `docs/implementation/LANG005/LANG005.C1-data-and-unified-products/LANG005.C1.P2-representation-aware-product-optimizer-scalar-replacement-plan.md`
   - `docs/wiki/modules/linking-symbols.md`
   - `docs/wiki/modules/interfaces.md`
   - `docs/wiki/modules/dependency-graphs.md`
   - `docs/implementation/UNIV001-canonical-universe-surface/C1-canonical-universe-intrinsics/P1-print-family-intrinsic.md`

## Verification and next action

- Scoped `git diff --check` was run only on the paths edited in this pass.
  Verification remains `UNVERIFIED`. Nothing here claims a passing test or
  build.
- Next: run the behavioral gate when it is authorized, and decide open item 1.
  Keep C2 and Gate B inactive until C1 is accepted. Preserve the `.new(...)`
  call sites for Gate B.
