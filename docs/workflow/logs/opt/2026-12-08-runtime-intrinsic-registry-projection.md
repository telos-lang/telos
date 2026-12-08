# Canonical runtime intrinsic registry projection

Date: 2026-12-08 | IMPLEMENTED / FOCUSED DEBUG VERIFIED; broader and release gates open.

Exact first caller proven: executable artifact validation on Ecom check, semantic lowering on build. A source/catalog-stamped projection replaces full semantic baseline construction for the verified revision; exact typed arm ordinals preserved and all shapes/operations still catalog-derived. Unknown source/catalog uses original baseline. Embedded stamp generated at host build time; live stamp from actual immutable snapshot.

All 51 callable bindings and all native keys matched independent baseline on canonical source and comment-edited live fallback. Four Ecom debug scenarios passed, zero canonical baseline builds. D0-check registry 1041.336 -> 12.225 ms, wall 6632.844 -> 5972.440 ms. E2 restore registry 1089.313 -> 31.396 ms, wall 7768.504 -> 6017.827 ms, zero semantic updates or body recomputations and one historical restore. Cold build wall increased, single samples only; no release claim.

Initial matrix setup hit ENOSPC; fixed cold sandbox copy to exclude package-root generated state before copying. Candidate build and direct differential probe passed, embedded stamp generation verified. Cargo unit suite and embedded runtime untested due to storage pressure. Source/catalog receipt maintenance and producer-change qualification remain open.

Analysis: ../../plans/archon-check-performance-qualification/analysis/intrinsic-registry-bootstrap.md.
Evidence: qualification plan evidence/intrinsic-registry-20261208-063924/.

## Follow-up qualification

All four registry unit tests passed in the subsequent provenance-index turn, including complete verified projection parity and source/catalog mismatch rejection. Core hostile intrinsic tests passed (one round-trip rerun with isolated preserved Universe artifact/state after strict producer-manifest mismatch). Embedded runtime and release qualification remain open. Evidence: qualification plan evidence/storage-admission-20261208-065034/.

Plan-local retrospective implementation record: [ACQ-017](../../plans/archon-check-performance-qualification/tickets/ACQ-017-verified-runtime-intrinsic-registry-projection.md). Global task ownership and original qualification limits unchanged.
