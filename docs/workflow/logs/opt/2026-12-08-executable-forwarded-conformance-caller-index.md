# Index exact forwarding caller signature cardinality

Date: 2026-12-08 (retrospective standalone record, recorded 2026-12-08)
Status: MEASURED_VERIFIED — focused debug; release qualification open
Subplan/task: [ACQ-018](../../plans/archon-check-performance-qualification/tickets/ACQ-018-indexed-forwarded-conformance-caller-authority.md) · [opt.artifact.io-and-validation-reuse](../../tasks/open/opt.artifact.io-and-validation-reuse.md)
Source: Debug d554ffc3b5517266bf18ca6a927955bada82b9d3bf8f9e08c52ab29f4e36836e → b5bc10a306878e3e66169a897301bd64a74f42e1bc2f7b1615bd40e3569a1f6c. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [executable-provenance-indexes.md](../../plans/archon-check-performance-qualification/analysis/executable-provenance-indexes.md)

## Problem and baseline

Every distinct forwarded conformance caller repeatedly scanned all callable signatures and allocated stable identities before computing generic evidence.

## Implemented change

telos-core/src/artifact/validate.rs::ForwardingCallerIndex lazily indexes requested exact activation identities, borrows keys/IDs, scans original parent/frozen signature iterator once, sorts/dedups request keys only. Missing/Unique/Ambiguous cardinality retains duplicate identical-ID rejection. Preserve ambient stable identity, typed ordinals, P7 caller/module checks and independent evidence/slot validation. 2 MiB optional scratch ceiling and fallible reference-scan fallback.

## Verification and results

forwarding_caller_index_preserves_exact_identity_and_cardinality passed (typed arms, duplicate IDs, missing, bounded fallback); 31 selected core cases ultimately pass with isolated producer-state rerun; four Ecom commands pass.

| Ecom detailed debug forwarded authority | Before ms | After ms |
|---|---:|---:|
| Cold build | 284.953 | 30.643 |
| Unchanged check | 290.903 | 29.283 |
| Private dependency edit | 285.337 | 29.884 |
| Reversion | 290.254 | 30.906 |

9.93x warm, single samples; combined with ACQ-019.

Raw evidence: [intrinsic-registry-20261208-063924](../../plans/archon-check-performance-qualification/evidence/intrinsic-registry-20261208-063924/) · [storage-admission-20261208-065034](../../plans/archon-check-performance-qualification/evidence/storage-admission-20261208-065034/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Full hostile/prefix/large-input/resource tests and repeated release; strict current-producer Universe state and embedded source-denied qualification still open.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.

Original combined record: [executable provenance indexes](2026-12-08-executable-provenance-indexes.md). Both indexes were measured together.
