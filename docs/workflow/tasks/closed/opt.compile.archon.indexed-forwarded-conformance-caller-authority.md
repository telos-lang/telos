---
ticket_code: T0172
legacy_id: ACQ-018
---

# opt.compile.archon.indexed-forwarded-conformance-caller-authority — Index exact forwarding caller signature cardinality

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P1 fixed floor**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [executable-provenance-indexes.md](../../plans/optimization/compiler/archon/analysis/executable-provenance-indexes.md) · Result: [2026-12-08-executable-forwarded-conformance-caller-index.md](../../logs/opt/2026-12-08-executable-forwarded-conformance-caller-index.md)

## Problem and measured basis

Every distinct forwarded conformance caller repeatedly scanned all callable signatures and allocated stable identities before computing generic evidence.

## Implemented contract

telos-core/src/artifact/validate.rs::ForwardingCallerIndex lazily indexes requested exact activation identities, borrows keys/IDs, scans original parent/frozen signature iterator once, sorts/dedups request keys only. Missing/Unique/Ambiguous cardinality retains duplicate identical-ID rejection. Preserve ambient stable identity, typed ordinals, P7 caller/module checks and independent evidence/slot validation. 2 MiB optional scratch ceiling and fallible reference-scan fallback.

## Result and evidence

| Ecom detailed debug forwarded authority | Before ms | After ms |
|---|---:|---:|
| Cold build | 284.953 | 30.643 |
| Unchanged check | 290.903 | 29.283 |
| Private dependency edit | 285.337 | 29.884 |
| Reversion | 290.254 | 30.906 |

9.93x warm, single samples; combined with ACQ-019.

Source: Debug d554ffc3b5517266bf18ca6a927955bada82b9d3bf8f9e08c52ab29f4e36836e → b5bc10a306878e3e66169a897301bd64a74f42e1bc2f7b1615bd40e3569a1f6c. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [intrinsic-registry-20261208-063924](../../logs/planning/optimization/compiler/archon/evidence/intrinsic-registry-20261208-063924/) · [storage-admission-20261208-065034](../../logs/planning/optimization/compiler/archon/evidence/storage-admission-20261208-065034/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: forwarding_caller_index_preserves_exact_identity_and_cardinality passed (typed arms, duplicate IDs, missing, bounded fallback); 31 selected core cases ultimately pass with isolated producer-state rerun; four Ecom commands pass.
- [ ] Remaining gates: Full hostile/prefix/large-input/resource tests and repeated release; strict current-producer Universe state and embedded source-denied qualification still open.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
