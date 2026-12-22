---
ticket_code: T0154
---

# opt.incremental.source-revision-identity-reuse — Eliminate repeated source-tree hashing in incremental evidence export

Priority: P0 cold check | State: OPEN | Parent: opt.compile.qualification-baseline; distinct from process-local QueryId storage and package scheduling.

## Evidence

Detailed preserved-release Ecom 1x1, source HEAD 89fa9338f plus dirty tree, 2026-12-08: cold 19,009 ms, warm 3,965 ms; package.incremental_graph 9,127.85 ms (3 spans, 48.2% of instrumented cold command). Stable node-key conversion 5,363.34 ms (5,280 samples); dependency conversion 3,452.82 ms (5,232 samples). Original canonicalization span consumed a lazy iterator and therefore measured conversion as well as ordering.

## Contract

Reuse the existing source revision fingerprint within one graph capture and exact project catalog. Preserve publishing override, aliases, resolver-authorized package identity and logical query fingerprint precedence; unknown project behavior unchanged. No path-keyed process-global cache. Preserve the original path ordering, bytes and unreadable marker. Recompute observed revisions at capture completion; discard optional graph evidence on a detected persistent change. This is a conservative boundary check, not an atomic filesystem snapshot or a replacement for source-generation authority.

## Acceptance

- Exact cached vs uncached graph bytes, including edges, under unchanged source.
- Independent captures observe content changes, additions, renames and deletions; persistent mid-capture changes reject cached evidence.
- Preserve authority tests, synthetic and relocation semantics, unreadable behavior. Establish broad regression and release certification separately.
- Report source revision misses, hits, verification reads, files and bytes; split lazy node capture from actual canonical ordering.
- Match preserved debug binary and Universe; use isolated-state Ecom before/after. Certify release performance only with a separately built release candidate and controlled observer-off repeats.

Evidence: ../../plans/optimization/compiler/archon/analysis/ecom-check-critical-path.md (relative to workflow root; see qualification plan).


## 2026-12-08 focused implementation result

Graph capture 24,211.12 -> 127.46 ms debug; cold command 58,386.03 -> 34,559.13 ms; 3 initial and 3 verification source scans for 8,917 fallback requests. Same graph node and edge counts. Ten focused tests and two candidate Ecom checks pass. Attribution validation passed. No release rebuild. See optimization log and critical-path analysis for exact provenance and remaining gates.

## 2026-12-08 — plan-local ACQ implementation record reconciliation

- [ACQ-014 — Reuse exact source-revision fingerprints during incremental graph capture](../closed/opt.compile.archon.capture-local-source-revision-identity.md) · [result](../../logs/opt/2026-12-08-incremental-graph-source-revision-reuse.md) — MEASURED_VERIFIED — focused debug; release qualification open.

Existing lifecycle and acceptance gates remain unchanged; these are retrospective scoped records, not new global tasks.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Capture-local reuse is implemented and focused debug evidence records the source-scan reduction. The receipt is verified at capture end and discarded on source changes. Broader regression/release qualification remains.

Source anchors: `telos-semantic/src/metadata/stable_identity.rs::SourceRevisionReceipt`; `telos-semantic/src/incremental/format.rs::source_revision_receipt_preserves_graph_bytes_and_invalidates_between_captures`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Related plan and evidence

[Archon critical-path analysis](../../plans/optimization/compiler/archon/analysis/ecom-check-critical-path.md). ACQ-014 records the focused capture-local implementation. T0154 retains the broader mutation/authority and release qualification gates.

[ACQ-014 result](../closed/opt.compile.archon.capture-local-source-revision-identity.md) · [Focused evidence](../../logs/opt/2026-12-08-incremental-graph-source-revision-reuse.md)

## Related planning proposal

[06-limit-structural-diffs-to-mutated-modules.md](../../plans/optimization/compiler/incremental/06-limit-structural-diffs-to-mutated-modules.md) is the supporting planning record. [Current scope and acceptance](opt.semantic.retained-session-delta-floor.md) belong to T0113.
