# Incremental graph source revision identity reuse

Date: 2026-12-08 | Ticket: T0154 | Status: IMPLEMENTED / FOCUSED DEBUG VERIFIED; RELEASE QUALIFICATION OPEN

Detailed release Ecom cold/warm 19.009/3.965 s, both pass; graph capture 9.128 s / 48.2% of instrumented cold command, absent warm. Stable key conversion 5.363 s and edge conversion 3.453 s. The graph's prior canonicalization span included lazy node mapping and did not isolate ordering.

Implementation: capture-local lazy SourceRevisionReceipt, existing exact revision fingerprint once per fallback project, one end-of-capture verification scan per project. Publishing, alias, immutable package and logical query identity precedence unchanged. Detected persistent mutation discards optional graph evidence; this is not an atomic source snapshot. File count and successful-read byte count use the same revision algorithm. Detailed node capture and actual ordering spans now separate.

Sources: telos-semantic/src/{metadata/stable_identity.rs,incremental/format.rs}, telos-modules/src/project.rs, telos-observability/src/phase.rs. Tests cover byte parity and revision invalidation; focused verification passed (1 new differential/invalidation test, 2 authority tests, 7 graph integration tests).

Raw baseline: ../../plans/archon-check-performance-qualification/evidence/ecom-release-drilldown-20261208-020140/. Candidate: ../../plans/archon-check-performance-qualification/evidence/ecom-source-revision-reuse-20261208-020537/. Release candidate not rebuilt. See ../../plans/archon-check-performance-qualification/analysis/ecom-check-critical-path.md for details.


## Measured debug before/after

Cold process wall 58,555.07 -> 34,744.76 ms; instrumented command 58,386.03 -> 34,559.13 ms (-40.81%). Graph capture 24,211.12 -> 127.46 ms (-99.47%, 189.95x). Warm command 11,862.82 -> 11,885.32 ms. Same 5,280 stable key samples, 5,232 completed nodes, 3,909 pre-dedup edges. New node capture 114.25 ms, ordering 4.98 ms. 8,917 fallback requests: 8,914 reused, 3 initial scans, 3 verification scans, 198 file entries / 598,118 successfully read bytes. Both candidate checks pass, both attribution validators pass. Prior request count is inferred from candidate requests plus prior code, not separately measured. Release preserved, not rebuilt. Candidate debug binary SHA-256 d45e01a3d7036ea49f44c0dd6fbc53785994c1d7513e4111c1906388862b75ad.

Do not prioritize graph interning or B-tree replacement at this residual size. Next: exact no-op root authority (ACQ-002 Phase B), warm Universe/registry/dependency admission, and measured edited-source locality. Keep T0154 open for remaining regression and release qualification.

Plan-local retrospective implementation record: [ACQ-014](../../plans/archon-check-performance-qualification/tickets/ACQ-014-capture-local-source-revision-identity.md). Global task ownership and original qualification limits unchanged.
