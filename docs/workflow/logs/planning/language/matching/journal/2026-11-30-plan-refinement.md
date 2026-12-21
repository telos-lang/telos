# 2026-11-30 — plan refinement

## Purpose

Improve the matching-completion workspace from a high-level architecture plan into an implementation-grade program with consistent terminology, explicit invariants, concrete source ownership, checkpoint patch decomposition, and verification gates.

## Material improvements

- Added a 20-invariant matching contract.
- Added canonical terminology for Pattern / PatternResolution / CoveragePattern / ExecutablePattern / pattern sites.
- Added requirements traceability.
- Added concrete source ownership map.
- Added explicit pattern-site failure semantics.
- Added persistence/incremental/tooling architecture.
- Split C0–C5 into detailed checkpoint files.
- Added implementation patch map.
- Added diagnostics contract.
- Added full pattern-by-layer verification matrix.
- Rewrote README, STATUS, DECISIONS, QUESTIONS, current-state, gap-ledger, and checkpoint index for consistency.

## New audit findings promoted to blockers

1. Semantic List patterns admit List/Array/Vector while runtime ExecutablePattern::List exact-tests List.
2. Record **rest is present in AST and recursively resolved, but the resolved/executable Record pattern product does not retain the rest child.
3. Static Map matching returns NoMatch unconditionally.
4. Static List rest supports only wildcard rest.
5. Static Data values are currently accepted under Variant matching, which conflicts with the newer nominal Product model.
6. Existing for lane-pattern mismatch raises; it is not filtering.
7. Tooling emits placeholder-like list witness syntax that must be replaced with canonical round-tripping Telos syntax.

## Integrity

- No normative spec was changed.
- No implementation source was changed.
- No unrelated dirty file was touched.
- Plan-local Markdown link audit reports zero broken links.
