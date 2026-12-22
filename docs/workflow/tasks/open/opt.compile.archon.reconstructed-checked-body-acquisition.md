---
ticket_code: T0192
legacy_id: ACQ-038
---

# opt.compile.archon.reconstructed-checked-body-acquisition — Reconstructed checked-body pre-provider acquisition

State: **OPEN / PARTIAL**

**Priority:** P0\
**Global tasks:** T0094 / T0095\
**Status:** **ACQ-038 B — SELECTED REAL-ECOM FRESH-STORE SHADOW ACQUISITION VERIFIED**

## Objective

Install a detached, validated `CallableBody` into a receiving `SemanticDb` before semantic provider execution, preserving the original checked value, exact observed dependency frontier, product fingerprint, source attachment requirements, and normal fail-closed fallback semantics.

ACQ-037 established portable/current dependency authority. ACQ-038 is the operational bridge from representation correctness to actual provider avoidance.

## ACQ-038 A — Pre-provider installation

The live implementation introduces an opt-in, compiler-private detached candidate path in `telos-semantic/src/db/query.rs`.

The normal query lifecycle now has a pre-provider acquisition point after ordinary Ready/revalidated reuse and before recomputation. A successfully validated candidate publishes through the existing `publish_observed_product_ready` authority and is classified as `AcquiredPriorValue`.

Focused regressions prove:

- valid detached candidate returns before the callable-body provider;
- `CallableBodyAcquiredPriorValue = 1`;
- no recompute lifecycle is recorded for the acquired request;
- invalid product fingerprints fail closed and fall back to the provider;
- missing dependency authority fails closed and falls back to the provider;
- failed acquisition does not install the invalid product.

The first diagnostic shadow receiver cloned producer dependency authority and installed the producer-owned analysis. That proves publication/frontier replay, but not receiving-store checked-value reconstruction.

## ACQ-038 B — Fresh receiving-store reconstructed value

This slice factors candidate validation/publication into `try_acquire_callable_body_candidate` so the same acquisition authority can validate either the process-local producer candidate or an independently reconstructed receiving-store value.

A new `qualify_reconstructed_callable_body_in_shadow_receiver` path:

1. retains the trusted producer input/product/source/frontier/dependency authority;
2. requires a complete reconstructed `CallableAnalysis`;
3. checks exact callable and body attachment;
4. recomputes the complete body product fingerprint against the **receiving** `TypeStore`;
5. rejects any mismatch before publication;
6. installs the reconstructed value through the same acquisition validator/publication path.

The checked-body Ecom roundtrip diagnostic is wired to pass its already reconstructed `recovered` analysis and fresh `receiving` store to this qualifier instead of using the producer analysis/store.

### TDD / focused qualification

RED:

- `reconstructed_candidate_from_independent_type_store_installs_in_shadow_receiver` initially failed because the fresh-store qualifier did not exist.

GREEN:

- acquisition regression suite: **4 passed / 0 failed**;
- independent producer/receiving `TypeStore` IDs are distinct;
- equivalent reconstructed body fingerprints are equal under their respective stores;
- reconstructed candidate installs into the shadow receiver;
- existing source-only fresh-store roundtrip regression: **1 passed / 0 failed**.

Evidence: `../../logs/planning/optimization/compiler/archon/evidence/acq-038b-20261208/`.

## ACQ-038 B — Selected real-Ecom qualification

The focused gates passed:

- Detached acquisition regressions: **4 passed / 0 failed**.
- Fresh-store source-facts roundtrip: **1 passed / 0 failed**.
- Debug Archon build with `perf-observability`: **passed**.
- W1 and E1: **6/6 probes passed**.

Each probe reported matching body fingerprints, exact frontier parity, source and formal attachment parity, matching expression and binding identities, and `differing_components=[]`. The exact frontier sizes were 55, 95, and 69 rows. Reconstructed values installed into the fresh shadow receiver through the acquisition publication path.

| Scenario | Callable | Frontier | Body fingerprint | Frontier parity | Fresh-store shadow acquisition |
|---|---|---:|---|---|---|
| W1 | `query.sortOrders(_,by)` | 55 | pass | pass | pass, 55 rows |
| W1 | `manufacturing.requirements(_,quantity)` | 95 | pass | pass | pass, 95 rows |
| W1 | `properties.reserveThenReleaseRestoresEverySmallStockState()` | 69 | pass | pass | pass, 69 rows |
| E1 | `query.sortOrders(_,by)` | 55 | pass | pass | pass, 55 rows |
| E1 | `manufacturing.requirements(_,quantity)` | 95 | pass | pass | pass, 95 rows |
| E1 | `properties.reserveThenReleaseRestoresEverySmallStockState()` | 69 | pass | pass | pass, 69 rows |

Candidate capture initially rejected valid observations because it used `is_current()`, which does not recognize aggregate-only immutable dependency evidence that has no query row. Capture now checks the current `dependency_fingerprint`, matching the authority used by observed publication. Missing or stale fingerprints still fail closed. The focused fallback tests passed after this change.

The debug binary SHA-256 is `583264936133313509021d44aef220536103f50d8d06a80bcbc9610d15e39a56`. The repository Universe artifact stayed at `d5b6d06fdc98dfbdf1febcb8c705aeb64b782d90ec56056d8c67a853b459743d` before and after the final build and Ecom matrix. The retained fixture stayed at `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

This diagnostic creates a separate shadow `SemanticDb` for each reconstructed body and seeds it with copies of the producer's dependency authority. It verifies body reconstruction and installation against that authority. It does not reconstruct the dependency products in a receiving generation. The probe exercises the acquisition publication helper before any provider call; the query-boundary provider counter is covered separately by ACQ-039. The selected real-Ecom shadow probes do not establish provider avoidance for an ordinary receiving query.

The W1 and E1 commands use separate Archon processes. Each process captures its own candidate, reconstructs it into an independent `TypeStore`, then exercises shadow installation in that process. This does not demonstrate candidate transport or persistent cross-process reuse. No release build or release performance measurement was run.

Evidence is retained in `../../logs/planning/optimization/compiler/archon/evidence/acq-038b-20261208/`, including focused test logs, the final debug build log, W1 and W1/E1 probe output, matrix reports, and Universe and binary hashes.

## Remaining acceptance gates

- Direct query-boundary provider invocation evidence is recorded by [ACQ-039](../closed/opt.compile.archon.provider-avoidance-and-acquisition-stabilization.md). The Ecom shadow helper remains distinct from an ordinary receiving query.
- Reconstruct dependency authority in the receiving generation instead of cloning producer `Ready` state for diagnostics.
- Complete source-only checked-value authority for unsupported fields.
- Define compact producer/source/payload authority for non-diagnostic reuse.
- Measure acquisition cost against provider cost and demonstrate positive net savings.
- Establish persistent cross-process transport before making a persistence claim.
- Expand eligibility and evaluate production policy only after the authority and cost gates pass.

T0094 and T0095 remain open. This qualification does not establish release latency improvement or persistent-cache readiness.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/db/query.rs::try_acquire_callable_body_candidate validates the reconstructed product and publishes through the shared authority. qualify_reconstructed_callable_body_in_shadow_receiver uses a fresh TypeStore but seeds the receiving database from producer dependency authority. Closed ACQ-039 proves provider avoidance for the process-local query path.

The reconstructed value has not been shown to satisfy an ordinary receiving query with independently reconstructed dependency products. Keep shadow qualification separate from that gate and ACQ-040/041/043 transport and economics. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/compiler/archon/README.md) · [Ticket register](../../plans/optimization/compiler/archon/tickets/README.md)
