# Artifact loading — indexed runtime execution-authority validation

Date: 2026-12-08
Task: [opt.artifact.io-and-validation-reuse (T0050)](../../tasks/open/opt.artifact.io-and-validation-reuse.md)
Status: MEASURED_VERIFIED (focused debug phase only; broader regression and release qualification remain open)
Source: `feat/const-data`, HEAD `89fa9338f45d5be29527602568db8453853e3abb` plus recorded uncommitted diff.
Evidence: [raw candidate reports and source provenance](../../plans/archon-check-performance-qualification/evidence/2026-12-08-context-executable-authority-debug/); [prior debug reports](../../plans/archon-check-performance-qualification/evidence/2026-12-08-post-acq004-priorities-debug/); [full investigation](../../plans/archon-check-performance-qualification/analysis/post-acq004-native-context-executable-authority.md).

## Problem and implemented change

`telos-compiler-artifact/src/module_world_v5.rs::validate_execution_authority` previously searched the module world and matched requirements against all availability witnesses in both directions. This admitted O(R × W) candidate enumeration plus repeated linear module lookup.

The new budgeted implementation builds sorted borrowed module-identity and witness indexes, keys candidates by importer, dependency and exact source range, and tracks which witnesses have matched requirements. The existing full witness predicate is unchanged. Eager dependency admission, reverse witness validation, source-import fallback, local/external identities and first-position resolution are retained. Candidate scanning can still be quadratic within a pathological single bucket. All three temporary vectors are charged to the allocation ledger; both the Universe loader and package compiler-wire loader pass their existing transaction. No validation bypass or persisted trust receipt is introduced.

## Measurement

Instrumented debug binaries, WCA (`packages/weave-composable-api/Archon.toml`), one state-cold and one state-warm fresh process per binary; same Universe SHA-256 `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`.
Prior binary SHA-256: `8a86209b82f1ea0c0e8f3b59d7c0cc848d40dd660821bf36f4832f87ce3a3d8c`.
Candidate: `2f220fa4b978ce13e1b6fc4bc1a17bbccaa3949a56f8bd925807741e30844fd9`.

| Phase (ms) | Before cold | After cold | Before warm | After warm |
|---|---:|---:|---:|---:|
| Runtime execution authority | 654.051 | 11.001 | 692.202 | 10.750 |
| Universe loading | 4374.262 | 3830.103 | 4605.407 | 3767.443 |
| End-to-end | 23622.029 | 23429.106 | 25601.246 | 22280.571 |

The directly measured phase improved 59.5× cold and 64.4× warm (98.3–98.4% reduction). Single samples do not estimate variation; different instrumentation and dirty source provenance preclude assigning all command-level changes to this index. No release gain is claimed.

Reproduce using the preserved debug binaries with `scripts/archon_check_benchmark.py --cold-runs 1 --warm-runs 1 --perf-reports --perf-level detailed`, then `scripts/analyze_callable_body_attribution.py --check` against raw reports. The evidence includes exact binary hashes, build logs, source diff/status, reports and computed phase attribution.

## Correctness and remaining gates

- Instrumented Archon check and debug build passed; both WCA commands exited 0 and both strict initial-phase attribution checks passed. Body request/recompute/direct-reuse counters remained 990/907/83.
- Focused V3/V5 differential test passes for valid, missing, range-mismatched and owner-mismatched authority, and zero-budget rejection. Initial test compared version-specific diagnostic payloads; corrected oracle compares rejection category.
- Full artifact round-trip suite: 22 passed, 2 failed. `legacy_world_decodes_class_instantiation_as_unavailable_not_concrete` fails on V17 item budget; `type_form_identity_operations_require_v41_and_round_trip` fails with 55 != 41. Neither was independently reproduced at baseline; do not mark the full suite passing.
- External references, multi-witness same-bucket cases, eager-edge witness matching, fallback, exact allocation-budget failure, hostile inputs, package admission, non-observability compilation and release qualification remain open. Keep T0050 open/partial.

## Follow-up: measured independent bottlenecks, not achieved optimizations

The new signature/native-context and executable-validation spans identify the following WCA warm debug costs. Native-context reuse and wrapper indexing are **not implemented** in this record.

| Target | Measured cost |
|---|---:|
| Native availability (769 constructions) | 2583.106 ms |
| Native dispatch construction (769 constructions) | 5989.034 ms |
| Actual signature formation | 437.694 ms |
| Signature phase total | 9673.285 ms |
| Wrapper-body evidence | 1045.362 ms |
| Executable provenance | 832.290 ms |
| Executable validation total | 2039.551 ms |

Native setup owns 88.61% of signature-phase wall; wrapper evidence and provenance own 92.1% of executable validation. Preserve native binder-currentness and exact resolution authority when sharing native-only dispatch; avoid substituting broader evolving session dispatch. Wrapper collection repeatedly scans activation provenance and clones stable identities; index exact method-body provenance, retain ambiguity and nested-closure exclusion, and keep normalization/certification unchanged. See the linked investigation for implementation requirements. Priority: native setup reuse, wrapper provenance indexing, executable provenance subdivision.

Plan-local retrospective implementation record: [ACQ-008](../../plans/archon-check-performance-qualification/tickets/ACQ-008-indexed-runtime-execution-authority.md). Global task ownership and original qualification limits unchanged.
