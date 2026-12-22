---
ticket_code: T0171
legacy_id: ACQ-017
---

# opt.compile.archon.verified-runtime-intrinsic-registry-projection — Project exact canonical runtime intrinsic identities without semantic bootstrap

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P0 fixed floor**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [intrinsic-registry-bootstrap.md](../../plans/optimization/compiler/archon/analysis/intrinsic-registry-bootstrap.md) · Result: [2026-12-08-runtime-intrinsic-registry-projection.md](../../logs/opt/2026-12-08-runtime-intrinsic-registry-projection.md)

## Problem and measured basis

Full registry first use in executable validation or semantic lowering re-created canonical Universe semantic baseline solely for 51 exact native identities; eight Number typed arms depend on source-local ordinals.

## Implemented contract

telos-semantic/src/runtime_intrinsic.rs::RuntimeIntrinsicRegistry::build_canonical gates compact exact projection on complete source digest and native catalog fingerprint. Catalog derives operation/shape/contract; 43 primary and eight verified typed local IDs; unknown/duplicate/nonexact/rest/revision drift falls back. telos-modules build.rs/builtin.rs compute embedded stamp at build time or exact immutable live snapshot; shared digest framing with universe_artifact_store.rs. Keep imported authority independent.

## Result and evidence

| Ecom D0-check debug | Before | After |
|---|---:|---:|
| Registry ms | 1041.336 | 12.225 |
| Full baseline builds in 4 commands | 4 | 0 |
| Wall ms | 6632.844 | 5972.440 |

85.2x warm registry phase; all 51 callables/native-key lookups exact parity. Cold wall increased in this candidate.

Source: Debug d92bf968c06bffacfc107cfa58e9770fc293841c955e0fb43a44d2c22233ed27 → d554ffc3b5517266bf18ca6a927955bada82b9d3bf8f9e08c52ab29f4e36836e. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [historical-generation-reuse-20261208-062527](../../logs/planning/optimization/compiler/archon/evidence/historical-generation-reuse-20261208-062527/) · [intrinsic-registry-20261208-063924](../../logs/planning/optimization/compiler/archon/evidence/intrinsic-registry-20261208-063924/) · [storage-admission-20261208-065034](../../logs/planning/optimization/compiler/archon/evidence/storage-admission-20261208-065034/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Direct differential canonical + comment-edited live fallback pass; embedded stamp generation matched; four Ecom checks/builds passed. Subsequent 4/4 semantic registry unit tests and selected hostile core tests pass, one strict producer-state test rerun isolated.
- [ ] Remaining gates: Manual source/catalog stamp and typed ordinal maintenance; generate compiler-owned receipt; semantic producer drift, embedded runtime under source denial, hostile/round-trip/full and release gates. Source-denied live fallback not solved.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.

## Related planning proposal

[21-requalify-the-intrinsic-registry-receipt.md](../../plans/optimization/compiler/incremental/21-requalify-the-intrinsic-registry-receipt.md) is the supporting planning record. [Current scope and acceptance](../open/opt.artifact.io-and-validation-reuse.md) belong to T0050.


## Residual scope

- Proposal 21 follow-up and qualification are owned by [T0050](../open/opt.artifact.io-and-validation-reuse.md). The closed scope above remains unchanged.
