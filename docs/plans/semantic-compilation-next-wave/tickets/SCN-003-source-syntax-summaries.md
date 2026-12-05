# SCN-003 — Introduce portable declaration/source summaries (ARTF003 S7)

Priority: **P0 incremental**  
State: **PLANNED / not implemented by this program**  
Dependencies: 002 foundation; may co-develop  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [OPT-005-compiler-incremental-query-locality](../../optimization/tickets/OPT-005-compiler-incremental-query-locality.md)

[Program](../README.md) · [Verification](../verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Repeated structural walks and module-granular invalidation impose work even on body-only edits. Existing inline structural hashes are a useful bridge but lack a reusable declaration-owned boundary.

## Source anchors

`telos-ast structural hashing`; `telos-modules source products`; `telos-semantic/src/session.rs`; `db/key.rs`; `db/fingerprint.rs`; `ARTF003 S7`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Define module, declaration, callable-signature, field and import syntax summaries using stable owner identities and versioned structural hashes. Split body text and signature input; distinguish range-insensitive semantic identity from range-sensitive diagnostics/source attachments. Produce summaries at parse/source product boundaries once per changed module, preserve unchanged entries, and consume them before semantic providers (002). Cover added/deleted declarations and overload ordering; use stable keys rather than arena addresses or source offsets. Avoid adding a second AST or parse cache.

## Invariants and acceptance

Body edit, whitespace/range movement, add/delete, overload reorder, import alias and edit/revert fixtures; unaffected summary fingerprints remain equal; affected providers see changed direct inputs; deterministic encoding and cold parity.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../STATUS.md). Do not mark measured closure without matched release evidence.
