---
ticket_code: T0168
legacy_id: ACQ-014
---

# opt.compile.archon.capture-local-source-revision-identity — Reuse exact source-revision fingerprints during incremental graph capture

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P0 cold**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.incremental.source-revision-identity-reuse](../open/opt.incremental.source-revision-identity-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [ecom-check-critical-path.md](../../plans/optimization/compiler/archon/analysis/ecom-check-critical-path.md) · Result: [2026-12-08-incremental-graph-source-revision-reuse.md](../../logs/opt/2026-12-08-incremental-graph-source-revision-reuse.md)

## Problem and measured basis

Preserved release Ecom cold graph capture 9.128 s (48.2% command), dominated by repeated source fallback hashing during stable query/dependency conversion.

## Implemented contract

telos-semantic/src/metadata/stable_identity.rs::SourceRevisionReceipt and incremental/format.rs use capture-local exact fallback fingerprints, verify once per project at capture end and discard optional graph on detected persistent mutation. telos-modules/src/project.rs revision_fingerprint_with_stats preserves original digest and census. Keep publication/alias/immutable package precedence and separate node mapping from actual ordering.

## Result and evidence

| Ecom debug | Before | After |
|---|---:|---:|
| Graph capture ms | 24211.12 | 127.46 |
| Cold command ms | 58386.03 | 34559.13 |
| Warm command ms | 11862.82 | 11885.32 |

8917 fallback requests, 8914 hits, 3 initial + 3 verification scans; same 5280 key candidates, 5232 nodes and 3909 pre-dedup edges. 189.95x graph phase improvement, not release.

Source: Debug 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8 → d45e01a3d7036ea49f44c0dd6fbc53785994c1d7513e4111c1906388862b75ad. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [ecom-release-drilldown-20261208-020140](../../logs/planning/optimization/compiler/archon/evidence/ecom-release-drilldown-20261208-020140/) · [2026-12-08-wrapper-bootstrap-provenance-availability-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/) · [ecom-source-revision-reuse-20261208-020537](../../logs/planning/optimization/compiler/archon/evidence/ecom-source-revision-reuse-20261208-020537/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Ten focused tests (one differential/invalidation, two authority, seven graph integration) and both debug checks passed; both attribution validators passed.
- [ ] Remaining gates: T0154 remains open: source mutation during capture/unreadable/relocation coverage, no atomic source snapshot guarantee, release A/B and broader regressions. Do not prioritize key interning at residual size.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.

## Related planning proposal

[06-limit-structural-diffs-to-mutated-modules.md](../../plans/optimization/compiler/incremental/06-limit-structural-diffs-to-mutated-modules.md) is the supporting planning record. [Current scope and acceptance](../open/opt.semantic.retained-session-delta-floor.md) belong to T0113.


## Residual scope

- Proposal 06 follow-up and qualification are owned by [T0113](../open/opt.semantic.retained-session-delta-floor.md). The closed scope above remains unchanged.
