# Check — eliminate narrow wrapper bootstrap, reduce provenance copies, reuse native availability

Date: 2026-12-08
Status: MEASURED_VERIFIED (targeted debug evidence, release qualification open)
Task: [opt.artifact.io-and-validation-reuse](../../tasks/open/opt.artifact.io-and-validation-reuse.md); semantic scope: [native signature context reuse](2026-12-08-semantic-reuse-native-signature-context.md).
Source: `feat/const-data`, `89fa9338f45d5be29527602568db8453853e3abb` plus recorded local diff.
[Full report](../../plans/archon-check-performance-qualification/analysis/post-acq004-wrapper-bootstrap-provenance-availability.md) · [Candidate evidence](../../plans/archon-check-performance-qualification/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/) · [Preceding debug evidence](../../plans/archon-check-performance-qualification/evidence/2026-12-08-native-context-wrapper-index-debug/).

## Changes

- Restrict wrapper delegate binding to six exact trusted sole-binding catalog getters; verify exact owner kind, primary callable, selector, side, anchor, visibility and native shape/contract independently of imported claims. Preserve full source-backed registry for general/typed-arm resolution. Stateless lane-contract lookup avoids implicit canonical registry build in executable wrapper normalization.
- Consume the working abstract provenance state in linear transfers; join facts in place and preserve original conservative lattice/error semantics.
- Reuse native availability receipts only per module and phase, with exact linked resolver/declaration authority and invalidation when static-definition table Arc changes. Retain original native binder replay and fallback.

## Evidence

WCA warm debug (immediately preceding binary versus candidate, same Universe, single samples): wrapper evidence 1004.037 -> 4.097 ms (99.59%, 245.1x), provenance 889.645 -> 670.584 ms (24.62%), native availability 436.537 -> 26.811 ms (93.86%), signature phase 927.573 -> 527.884 ms, Universe load 3970.550 -> 2561.665 ms. WCA 724/769 availability hits; CLI 197/213. Full registry and canonical baseline initialization absent in WCA/CLI/Measure; Ecom still incurs 1019.243 ms registry initialization in root action warm (1017.150 ms source baseline), despite wrapper phase falling to 3.426 ms. Do not claim elimination of all canonical registry initialization.

Candidate SHA-256 `2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8`; previous `a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437`. Eight successful four-workload debug samples, strict attribution 8/8, new-stage intervals zero overlap/detachment, lifecycle counter parity. Instrumented build, 5 semantic units and 22 core regressions pass. Single sample variation, dirty source and cumulative instrumentation prohibit production speedup claims. Further integration/feature-off results recorded in full report.

## Follow-up

Instrument exact Ecom full-registry consumers before designing artifact-authenticated exact native identity receipt (including typed arms). Remaining provenance split: WCA dataflow 356.889 ms, forwarded authority 283.965 ms; optimize exact callable identity lookup with ambiguity preservation and nested capture adjacency traversal, without weakening trust. WCA initial bodies 5938.417 ms, Measure conformances 1656.592 ms and static definitions 896.366 ms are leading semantic targets. Callable-analysis import ~370 ms per Universe and repeated package imports warrant drilldown. Keep full qualification and task closure open.

Final targeted verification: 53 tests passed (5 semantic unit + 22 core + 26 integration), feature-off cargo check passed, 8/8 detailed debug samples. Full release qualification remains open.

## Standalone result records (retrospective)

- [ACQ-011 — Avoid canonical semantic bootstrap for six exact wrapper delegates](2026-12-08-runtime-wrapper-narrow-catalog-authority.md)
- [ACQ-012 — Consume working provenance state and join in place](2026-12-08-executable-provenance-in-place-transfer.md)
- [ACQ-013 — Reuse native-owner availability under exact resolver scope](2026-12-08-semantic-native-owner-availability-receipts.md)

Historical shared measurements are retained; do not double-count them as independent speedups.
