# Semantic signatures — scoped native dispatch reuse

Date: 2026-12-08
Status: MEASURED_VERIFIED (focused debug phase only; release qualification open)
Subplan: [Archon check performance qualification](../../plans/archon-check-performance-qualification/STATUS.md).
Source: `feat/const-data`, `89fa9338f45d5be29527602568db8453853e3abb` plus recorded uncommitted source.
Evidence: [candidate](../../plans/archon-check-performance-qualification/evidence/2026-12-08-native-context-wrapper-index-debug/), [preceding WCA profile](../../plans/archon-check-performance-qualification/evidence/2026-12-08-context-executable-authority-debug/), [full investigation](../../plans/archon-check-performance-qualification/analysis/post-acq004-native-context-reuse-wrapper-index.md).

## Problem and solution

Signature providers repeatedly constructed native-only dispatch surfaces even when the declaration environment and native metadata were unchanged. WCA performed 769 native constructions per signature phase. A scoped cache now shares the exact native-only authority during one candidate semantic update's signature phase, with distinct-owner availability resolution, complete/incomplete separation, ordered native binder registration replay, store-prefix guards and borrowed context access. No revision-spanning cache or evolving dispatch substitution; ordinary public query APIs unchanged. No new semantic provider admission shortcut.

## Measurements and verification

WCA state-warm detailed debug: native setup 8572.140 -> 486.498 ms, signature phase 9673.285 -> 927.573 ms (90.41% reduction, 10.43x), 769 constructions -> 1 with 768 hits. Cold signature phase 9965.958 -> 932.818 ms. End-to-end warm 22280.571 -> 13131.913 ms (41.06% reduction). CLI warm signature phase 2655.521 -> 243.897 ms, 213 contexts -> 1 construction + 212 hits; CLI comparison includes earlier changes. Same Universe digest, single debug samples with no dispersion estimate; no production gain claimed.

Candidate SHA-256 `a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437`, WCA baseline `2f220fa4b978ce13e1b6fc4bc1a17bbccaa3949a56f8bd925807741e30844fd9`. Instrumented check/build and four commands pass, strict attribution passes; callable-body lifecycle counts unchanged. Focused cache test passes with 21 native binder registrations, altered mapping, fresh dispatch fingerprint parity and incomplete resolver isolation. Remaining native availability 436.537 ms warm WCA; potential exact resolver-scope reuse must preserve actual resolution authority. Full regression and release qualification remain open; see linked report and evidence.

## Follow-up

Wrapper candidate index was also implemented and passed differential/hostile focused tests, but the measured wrapper phase remains around one second; cold sample regressed. Do not claim a wrapper speedup. Investigate the first-use canonical native registry's source-derived Universe baseline before further activation indexing.

Subsequent targeted integration verification: 26 passed, 0 failed (49.79 s; 2818 filtered). Two new focused unit tests also passed; total 28. Full and release qualification remain open.

Plan-local retrospective implementation record: [ACQ-009](../../plans/archon-check-performance-qualification/tickets/ACQ-009-scoped-native-signature-dispatch-reuse.md). Global task ownership and original qualification limits unchanged.

## Standalone result records (retrospective)

- [ACQ-010 — Index eligible runtime wrapper body candidates](2026-12-08-artifact-index-wrapper-body-provenance.md)

Historical shared measurements are retained; do not double-count them as independent speedups.
