# Checked-body acquisition — provider avoidance and stabilization

| Field | Value |
|---|---|
| Date | 2026-12-08 |
| Qualification | [ACQ-039](../../plans/archon-check-performance-qualification/tickets/ACQ-039-provider-avoidance-and-acquisition-stabilization.md); T0094/T0095 remain open. |
| Qualification-run state | No commit or push occurred during the test slice. The qualified changes were later committed as `626f25011616379a8d161a4b21bd8d47f01e6470` and `8a6f3070267a750cb7d5448fd75d1e62504b2790`. |
| Evidence | [ACQ-039 run files](../../plans/archon-check-performance-qualification/evidence/acq-039-20261208/README.md) |

## Milestone chain

ACQ-037 established portable dependency fingerprints and an exact observed callable-body frontier. ACQ-038 reconstructed checked bodies in a fresh `TypeStore` and installed them through the acquisition publication path in selected Ecom shadow receivers. ACQ-039 adds a counter at the actual semantic body provider boundary and proves both bypass and fallback through normal `CallableBody` query requests.

## Provider avoidance and fallback

Seven focused detached-candidate tests passed. A valid candidate produced one acquired-prior-value event, zero provider calls, and zero recomputes. Invalid product, missing authority, changed query input, and stale aggregate-only authority each produced one provider call and one recompute, without partial acquisition publication. Current aggregate-only authority remained eligible.

The changed-source test edits the body literal from `1` to `2`. This changes the query input fingerprint while leaving the semantic body product fingerprint equal. The regression therefore checks stale input rejection without assuming a product difference.

The fresh-store roundtrip passed after its source-only fields were restored. The stored fingerprint equals a fresh recomputation over the completed recovered body and the producer fingerprint.

## Real Ecom evidence

The W1 build and E1 root-body edit build passed all six reconstruction probes. Exact frontiers were 55 for `query.sortOrders(_,by)`, 95 for `manufacturing.requirements(_,quantity)`, and 69 for `properties.reserveThenReleaseRestoresEverySmallStockState()`. Fingerprint-only authority counts were 45, 51, and 33, respectively. Body fingerprints, source and formal attachments, expression and binding identities, frontier parity, and shadow publication matched.

The whole W1 and E1 processes reported 1183 and 329 actual provider invocations. Those process totals include all Ecom queries and do not show whether the shadow-installed candidate avoided a provider. The focused `CallableBody` query tests provide that proof.

## Stabilization and limits

The feature-off semantic check, feature-off Archon check, debug perf-observability Archon build, ordinary Ecom check with acquisition diagnostics unset, full semantic library suite (811 passed), scoped diff check, and Universe integrity checks passed. No release build or latency qualification ran.

This milestone does not establish persistent storage, cross-process transport, receiving-generation dependency reconstruction, acquisition economics, or production policy. ACQ-040 through ACQ-044 track those next gates. T0094/T0095 remain open.
