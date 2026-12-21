---
ticket_code: T0165
legacy_id: ACQ-011
---

# opt.compile.archon.narrow-wrapper-catalog-authority — Avoid canonical semantic bootstrap for six exact wrapper delegates

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED — focused debug; release qualification open**
Priority: **P0 fixed floor**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.artifact.io-and-validation-reuse](../open/opt.artifact.io-and-validation-reuse.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [post-acq004-wrapper-bootstrap-provenance-availability.md](../../plans/optimization/compiler/archon/analysis/post-acq004-wrapper-bootstrap-provenance-availability.md) · Result: [2026-12-08-runtime-wrapper-narrow-catalog-authority.md](../../logs/opt/2026-12-08-runtime-wrapper-narrow-catalog-authority.md)

## Problem and measured basis

Wrapper target validation initialized RuntimeIntrinsicRegistry::canonical, which built a full source-derived Universe semantic baseline on first use.

## Implemented contract

telos-semantic/src/runtime_intrinsic.rs::wrapper_delegate_binding projects only Bytes.rawSize, List.rawLength, Array.rawLength, Vector.rawLength, Slice.rawLength and Tuple.rawSize from trusted sole-binding catalog metadata. Require exact declaration, primary local ID, instance getter, anchor, internal visibility, no params/generics, Int result, pure Value flow, shape/operation. Executable normalization uses stateless lane contracts; imported native_id is verified, not authority. Typed/general registry path remains intact.

## Result and evidence

| WCA detailed debug | Before ms | After ms |
|---|---:|---:|
| Cold wrapper evidence | 1287.240 | 4.037 |
| Warm wrapper evidence | 1004.037 | 4.097 |

245.1x warm reduction. CLI/Measure/WCA no registry/baseline build spans; Ecom wrapper warm 3.426 ms but later registry initialization 1019.243 ms. ACQ-017 owns that remaining consumer.

Source: Debug a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437 → 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [2026-12-08-native-context-wrapper-index-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-native-context-wrapper-index-debug/) · [2026-12-08-wrapper-bootstrap-provenance-availability-debug](../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Five semantic unit tests (six-binding parity and hostile identity cases), 22 core tests, 26 integration tests and feature-off check pass for shared slice; 8/8 commands and strict attribution pass.
- [ ] Remaining gates: Release and full artifact matrix; preserve narrow trust boundary and do not claim elimination of general registry. Earlier combined log remains historical evidence.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
