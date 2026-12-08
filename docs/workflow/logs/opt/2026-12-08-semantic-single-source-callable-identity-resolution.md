# Resolve declaration contract source identities once

Date: 2026-12-08 (retrospective standalone record, recorded 2026-12-08)
Status: STRUCTURAL_VERIFIED — focused; isolated timing benefit unproven
Subplan/task: [ACQ-007](../../plans/archon-check-performance-qualification/tickets/ACQ-007-single-source-callable-identity-resolution.md) · [opt.compile.source-syntax-summaries](../../tasks/open/opt.compile.source-syntax-summaries.md)
Source: Candidate debug 8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c; no matched baseline for this slice.. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [post-acq004-universe-signature-priorities.md](../../plans/archon-check-performance-qualification/analysis/post-acq004-universe-signature-priorities.md)

## Problem and baseline

Contract queries searched class members/module functions repeatedly for source identity and computed typed-route ordinal by rescanning preceding contributions; worst-case lookup was superlinear.

## Implemented change

telos-semantic/src/db/query.rs source_callable_member/source_callable_function perform one linear exact owner/side/selector/ordinal scan. Pass the already resolved syntax and exact ID into computed-key detection, fingerprinting and semantic_contract_for_member_as; use batch identity enumeration at two session callsites. Preserve factory identity, computed Record keys, provenance and dispatch semantics. No new persistent cache.

## Verification and results

Exact source ordinal equivalence regression and 26 selected integration tests passed; six detailed debug commands and strict interval checks passed.

| Warm detailed debug | CLI ms | Measure ms | WCA ms |
|---|---:|---:|---:|
| Combined source lookup | 2.34 | 0.01 | 11.53 |
| Signature phase | 2655.52 | 377.00 | 11421.31 |
| Combined formation (contract + field) | 2323.00 | 25.53 | 10155.22 |

No isolated before/after wall-time comparison; the residual identifies formation rather than source lookup as the next target.

Raw evidence: [2026-12-08-post-acq004-priorities-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-post-acq004-priorities-debug/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Broader source reorder/overload/factory/computed-key and feature-off parity plus release A/B; do not claim whole signature gain from lookup alone. Existing T0091 pre-provider gates remain coordinated.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.
