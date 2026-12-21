---
ticket_code: T0173
legacy_id: ACQ-019
---

# opt.compile.archon.indexed-nested-prototype-capture-adjacency — Index lexical child prototypes for captured-cell mutation proof

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P1 fixed floor**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [executable-provenance-indexes.md](../../plans/optimization/compiler/archon/analysis/executable-provenance-indexes.md) · Result: [2026-12-08-executable-nested-prototype-capture-adjacency.md](../../logs/opt/2026-12-08-executable-nested-prototype-capture-adjacency.md)

## Problem and measured basis

captured_cell_may_change scanned every prototype repeatedly when following possible aliases through nested children.

## Implemented contract

telos-core/src/artifact/validate.rs::NestedPrototypeIndex builds sorted parent/child pairs and binary-searches each parent range. Includes all lexical children, including unreachable siblings; preserves order, conservative mutation and backward CFG reachability. 2 MiB optional scratch ceiling and fallible exact scan fallback. No memoized mutation conclusion.

## Result and evidence

| Ecom unchanged detailed debug | Before ms | After ms |
|---|---:|---:|
| Dataflow (all spans) | 379.451 | 249.028 |
| Universe provenance (shared with ACQ-018) | 674.376 | 284.881 |
| Combined wall (shared) | 5972.440 | 5275.923 |

No isolated A/B of adjacency alone; both indexes in same candidate. Edit wall rose 19408.860 → 20001.492 ms.

Source: Debug d554ffc3b5517266bf18ca6a927955bada82b9d3bf8f9e08c52ab29f4e36836e → b5bc10a306878e3e66169a897301bd64a74f42e1bc2f7b1615bd40e3569a1f6c. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [intrinsic-registry-20261208-063924](../../logs/planning/optimization/compiler/archon/evidence/intrinsic-registry-20261208-063924/) · [storage-admission-20261208-065034](../../logs/planning/optimization/compiler/archon/evidence/storage-admission-20261208-065034/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: nested_capture_index_matches_scan_including_sibling_and_forwarded_writes passed, including invalid parent/site and local/upvalue differential. Core selected 31 eventual passes, four Ecom commands, unchanged semantic work counts and exact historical restoration.
- [ ] Remaining gates: Broader cyclic/large hostile cases and resource accounting; profile repeated reachable-write/cyclic traversal before further work; release A/B, embedded source denial and producer freshness open.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
