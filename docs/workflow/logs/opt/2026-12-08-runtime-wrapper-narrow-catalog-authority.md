# Avoid canonical semantic bootstrap for six exact wrapper delegates

Date: 2026-12-08 (retrospective standalone record, recorded 2026-12-08)
Status: MEASURED_VERIFIED — focused debug; release qualification open
Subplan/task: [ACQ-011](../../plans/archon-check-performance-qualification/tickets/ACQ-011-narrow-wrapper-catalog-authority.md) · [opt.artifact.io-and-validation-reuse](../../tasks/open/opt.artifact.io-and-validation-reuse.md)
Source: Debug a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437 → 2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Analysis: [post-acq004-wrapper-bootstrap-provenance-availability.md](../../plans/archon-check-performance-qualification/analysis/post-acq004-wrapper-bootstrap-provenance-availability.md)

## Problem and baseline

Wrapper target validation initialized RuntimeIntrinsicRegistry::canonical, which built a full source-derived Universe semantic baseline on first use.

## Implemented change

telos-semantic/src/runtime_intrinsic.rs::wrapper_delegate_binding projects only Bytes.rawSize, List.rawLength, Array.rawLength, Vector.rawLength, Slice.rawLength and Tuple.rawSize from trusted sole-binding catalog metadata. Require exact declaration, primary local ID, instance getter, anchor, internal visibility, no params/generics, Int result, pure Value flow, shape/operation. Executable normalization uses stateless lane contracts; imported native_id is verified, not authority. Typed/general registry path remains intact.

## Verification and results

Five semantic unit tests (six-binding parity and hostile identity cases), 22 core tests, 26 integration tests and feature-off check pass for shared slice; 8/8 commands and strict attribution pass.

| WCA detailed debug | Before ms | After ms |
|---|---:|---:|
| Cold wrapper evidence | 1287.240 | 4.037 |
| Warm wrapper evidence | 1004.037 | 4.097 |

245.1x warm reduction. CLI/Measure/WCA no registry/baseline build spans; Ecom wrapper warm 3.426 ms but later registry initialization 1019.243 ms. ACQ-017 owns that remaining consumer.

Raw evidence: [2026-12-08-native-context-wrapper-index-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-native-context-wrapper-index-debug/) · [2026-12-08-wrapper-bootstrap-provenance-availability-debug](../../plans/archon-check-performance-qualification/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/). Detailed timing is diagnostic; no additive sum of overlapping parent/child spans. Unless explicitly identified as repeated release evidence, samples are fresh-process, isolated-state debug observations, with combined dirty-source changes and no dispersion estimate. Reproduction commands and provenance are retained in linked evidence and the [measurement protocol](../../plans/archon-check-performance-qualification/MEASUREMENT-PROTOCOL.md).

## Remaining risks and follow-up

Release and full artifact matrix; preserve narrow trust boundary and do not claim elimination of general registry. Earlier combined log remains historical evidence.

This standalone record splits or fills a previously missing result; it does not add a new measurement or certify a new release.

Original combined record: [wrapper bootstrap, provenance, availability](2026-12-08-check-wrapper-bootstrap-provenance-availability.md).
