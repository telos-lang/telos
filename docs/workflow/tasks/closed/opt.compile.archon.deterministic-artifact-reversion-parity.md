---
ticket_code: T0169
legacy_id: ACQ-015
---

# opt.compile.archon.deterministic-artifact-reversion-parity — Restore history-independent portable artifact identity

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — STRUCTURAL_VERIFIED — exact byte parity and downstream work elimination; release timing open**
Priority: **P0 incremental**
Recorded: 2026-12-08 (retrospective registration of completed implementation, not a new activation).

Parent ticket: [opt.compile.package-build-scheduling-and-incrementality](../open/opt.compile.package-build-scheduling-and-incrementality.md). Do not duplicate or close the global lifecycle task on the strength of this focused record.

Analysis: [measure-artifact-reversion-parity.md](../../plans/optimization/compiler/archon/analysis/measure-artifact-reversion-parity.md) · Result: [2026-12-08-incremental-artifact-reversion-parity.md](../../logs/opt/2026-12-08-incremental-artifact-reversion-parity.md)

## Problem and measured basis

Measure A→B→A restored generation key but changed SEMANTIC_WORLD and METADATA bytes, invalidating Ecom exact dependency authority. Six static constants and nine callable analysis vectors differed by native-ID order; 69 runtime root→type fingerprints differed.

## Implemented contract

telos-compiler-artifact/src/semantic/world.rs::StaticSemanticDependencyV1::canonical_order_key uses exact portable encoding; semantic artifact export sorts relocated observations without dedup and import restores native order. telos-core/src/modules/compile.rs orders caller-surface/type-test-target root censuses by portable structural type fingerprint using a separate scratch exporter. Preserve root key namespace/rebinding and wire format.

## Result and evidence

Five candidate Measure builds: cold, unchanged, reverted and independently cold exact same object digest dfa9acd8984a73efd8e6ada345be0f83a023b34fcf21d39aa965815c2eac7f2f and file SHA-256 8189f6b8b88050c06d682c1f647a7b24b6c018be58f52180ada03a2f81e3af8c. Edited object distinct. Ecom restored root capture 0, semantic updates 1 and bodies 327 (Measure only), versus 689 on edit. Prior release and candidate debug timings are not comparable.

Source: Preserved release ad0f471f039532715f0dca34368423f9256013749e2795ca4f4c12257961cbfa; candidate debug 240b65e893ac337accf08c2494187e655ee5a9fa92f6429f9ea3d5b991774188. Universe SHA-256: `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.

Raw evidence: [measure-artifact-parity-20261208-060831](../../logs/planning/optimization/compiler/archon/evidence/measure-artifact-parity-20261208-060831/) · [measure-artifact-parity-candidate-20261208-061633](../../logs/planning/optimization/compiler/archon/evidence/measure-artifact-parity-candidate-20261208-061633/) · [ecom-dependency-reversion-candidate-20261208-061804](../../logs/planning/optimization/compiler/archon/evidence/ecom-dependency-reversion-candidate-20261208-061804/). Use recorded commands, raw logs/JSON, build/source fingerprints and measurement protocol; inclusive phase times are not additive.

## Verification and acceptance gates

- [x] Scoped implementation recorded.
- [x] Focused verification: Five strict parity builds and four Ecom commands passed; subsequent ACQ-016 eviction test confirms actual reconstruction parity rather than masking defect with history hit.
- [ ] Remaining gates: Full artifact schema/source-denied, metadata, collision/tie and cross-package parity, resource limits, release qualification. No claim all edits/packages are deterministic.

No blanket full-suite or current release certification is inferred from these results. Maintain canonical semantics, independent admission, exact resource terminals and deterministic publication. No new code change or measurement was performed for this retrospective ticket.
