# Exact historical generation restoration

Date: 2026-12-08 | State: IMPLEMENTED / FOCUSED DEBUG VERIFIED; release and broader gates open.
Owner: opt.compile.package-build-scheduling-and-incrementality.

The retained generation store already held exact prior BuildKeys, but the incremental engine only considered current/<profile>. After A → B → A, Measure unnecessarily reconstructed 327 bodies despite an exact artifact being available.

The shared typed validated builder now tries a direct historical key lookup before warm-start reconstruction, comparing full manifest identity, all producer fingerprints, source module digests, exact dependency tuples and object digest. Ordinary admission remains mandatory. On success it restores current/index/projection atomically, reports Restored, and bypasses compilation, query graph loading and new artifact publication. Rejected history falls through to current warm prior; force-cold bypasses history. No schema or retention change. New lookup/restore/reject counters.

15 incremental regression tests passed, including two new history tests; one configured Universe-writing test excluded. Ecom 4/4 debug matrix passed: reversion 14,656.40 → 7,768.50 ms, 327 → 0 bodies, 1 → 0 semantic updates, exactly one historical restore. This is a 47.0% single-sample debug wall reduction; no release or changed-input speed claim.

## History-independent reconstruction parity

Both five-stage Measure experiments passed all strict assertions (10 successful builds total). Retained history restoration: 4476.30 ms, 0 semantic updates, 0 recomputed bodies. With exact original manifest deliberately evicted: 12465.31 ms, 1 semantic update, 327 recomputed bodies. Same candidate, same source and Universe; 2.78× wall-time ratio. Every reverted and independent cold artifact has SHA-256 8189f6b8b88050c06d682c1f647a7b24b6c018be58f52180ada03a2f81e3af8c. The historical fast path does not mask the previously fixed serialization defect.

Evidence: qualification plan evidence/historical-generation-reuse-20261208-062527/.
Analysis: ../../plans/archon-check-performance-qualification/analysis/historical-generation-reuse.md.
Candidate Archon digest recorded in candidate-digests.txt. Preserved release and Universe unchanged. No cleanup or commit.

Plan-local retrospective implementation record: [ACQ-016](../../plans/archon-check-performance-qualification/tickets/ACQ-016-exact-historical-generation-restoration.md). Global task ownership and original qualification limits unchanged.
