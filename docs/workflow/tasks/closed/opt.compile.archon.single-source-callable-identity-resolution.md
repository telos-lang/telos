---
ticket_code: T0161
legacy_id: ACQ-007
---

# opt.compile.archon.single-source-callable-identity-resolution — Resolve declaration contract source identities once

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven**
Priority: **P1 semantic**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.compile.source-syntax-summaries](../open/opt.compile.source-syntax-summaries.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [post-acq004-universe-signature-priorities.md](../../plans/optimization/compiler/archon/analysis/post-acq004-universe-signature-priorities.md) · Result: [2026-12-08-semantic-single-source-callable-identity-resolution.md](../../logs/opt/2026-12-08-semantic-single-source-callable-identity-resolution.md)

## Problem and measured basis

Contract queries searched class members/module functions repeatedly for source identity and computed typed-route ordinal by rescanning preceding contributions; worst-case lookup was superlinear.

## Implemented contract

telos-semantic/src/db/query.rs source_callable_member/source_callable_function perform one linear exact owner/side/selector/ordinal scan. Pass the already resolved syntax and exact ID into computed-key detection, fingerprinting and semantic_contract_for_member_as; use batch identity enumeration at two session callsites. Preserve factory identity, computed Record keys, provenance and dispatch semantics. No new persistent cache.

## Result and evidence

| Warm detailed debug | CLI ms | Measure ms | WCA ms |
|---|---:|---:|---:|
| Combined source lookup | 2.34 | 0.01 | 11.53 |
| Signature phase | 2655.52 | 377.00 | 11421.31 |
| Combined formation (contract + field) | 2323.00 | 25.53 | 10155.22 |

No isolated before/after wall-time comparison; the residual identifies formation rather than source lookup as the next target.

Source: Candidate debug 8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c; no matched baseline for this slice.. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-08-post-acq004-priorities-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-post-acq004-priorities-debug/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Exact source ordinal equivalence regression and 26 selected integration tests passed; six detailed debug commands and strict interval checks passed.
- [ ] Remaining gates: Broader source reorder/overload/factory/computed-key and feature-off parity plus release A/B; do not claim whole signature gain from lookup alone. Existing T0091 pre-provider gates remain coordinated.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
