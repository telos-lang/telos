# Wrapper bootstrap, executable provenance and native availability — debug qualification

Date: 2026-12-08
Worktree: `feat/const-data`, HEAD `89fa9338f45d5be29527602568db8453853e3abb` plus recorded uncommitted source. No release build or commit. [Candidate evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-wrapper-bootstrap-provenance-availability-debug/), [immediately preceding WCA/CLI debug evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/2026-12-08-native-context-wrapper-index-debug/).
Candidate SHA-256 `2116ba1688f4d24e5bdf801f07c0542dfe4dfe6583966ce00f490a2c00a94fd8`; baseline `a7bb7b4bb3c41542faf96e5d3105632c01909bbcad8e70d04d407d57b9424437`; same Universe `1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8`. Single cold/warm fresh-process debug samples; no dispersion estimate, no isolated clean-source A/B or production certification.

## 1. Remove source semantic bootstrap from narrow wrapper validation

`telos-semantic/src/runtime_intrinsic.rs::wrapper_delegate_binding` independently projects the six closed, catalog-backed forwarding delegates (Bytes.rawSize, List.rawLength, Array.rawLength, Vector.rawLength, Slice.rawLength, Tuple.rawSize) and verifies canonical declaration ownership (not variant/conformance lexical ownership), instance side, exact getter selector, primary local ID, native sole binding (no typed arms), required anchor, exact signature, internal visibility, zero parameters and generics, Int result, pure Value flow and trusted operation/shape. Imported native_id is checked by the existing semantic wrapper proof, not used to derive authority. All existing semantic and executable wrapper proof conditions remain. The complete source-backed registry is unchanged for arbitrary exact callable/typed-arm admission. The executable wrapper normalizer invokes the existing stateless lane contract rather than forcing registry initialization.

New detailed first-use spans `semantic.runtime_intrinsic.registry_initialize` and `semantic.canonical_universe_baseline.build` distinguish remaining bootstrap work. Wrapper candidate selection, activation matching and normalization are separate spans. Five semantic unit tests pass, including exact parity of all six bindings with the original full registry, unique canonical key binding, rejection of user owner, variant owner, class side and nonprimary local ID, and existing exact Number mul typed-arm tests. The targeted core wrapper/certificate suite passes.

WCA warm debug wrapper evidence 1004.037 -> 4.097 ms (245.1x, 99.59% reduction). Cold 1287.240 -> 4.037 ms. Current actual warm wrapper stages: 1.386 ms candidates, 0.764 ms activation matching, 1.943 ms normalization. CLI/Measure/WCA exhibit zero full registry or canonical-baseline build spans. Ecom's wrapper phase is likewise 3.426 ms warm, but the full registry still initializes later in `archon.root_action`: 1019.243 ms including 1017.150 ms canonical-baseline build. Cold Ecom 1017.117 ms including 1015.047 ms baseline build. This confirms the redundant-bootstrap cost hypothesis but is not a universal elimination of the full registry: Ecom genuinely uses another registry consumer. Current span ancestry only locates the root action; exact callsite is not yet established. Inspect package runtime-intrinsic admission, materialization and lowering consumers with callsite attribution before replacing full registry authority.

## 2. Executable provenance ownership and in-place joins

`telos-core/src/artifact/validate.rs::analyze_prototype_provenance` retains one working clone of each stored incoming state; stack transfer consumes it, and only conditional successor splitting needs an extra clone. SetLocal mutates the working copy. `merge_provenance_values` joins the retained stack elementwise without allocating a replacement vector, skipping equal facts and preserving the original lattice, exact height check and re-enqueue iff changed. No instruction validation or conservative failure branch removed. New detailed provenance stages isolate setup, dataflow, forwarded conformance authority and installation uniqueness/cycle checks. The new differential test enumerates Unknown, Conflict and distinct Exact facts; focused capture, scratch, cyclic CFG, method-installation, package and wrapper hostile tests pass (22 total core tests).

| WCA warm phase | Before ms | After ms |
|---|---:|---:|
| Entire provenance | 889.645 | 670.584 |
| Setup | — | 3.753 |
| Dataflow | — | 356.889 |
| Forwarded conformance authority | — | 283.965 |
| Installation check | — | 25.014 |
| Entire executable validation | 2047.027 | 827.353 |
| Universe loading | 3970.550 | 2561.665 |

Measured provenance reduction 24.62% warm; attribution is comparative single sample, not isolated evidence for each copy removal. Dataflow now owns ~53.2%; forwarded conformance authority ~42.3%. Remaining high-value source findings:
- `validate_forwarded_conformance_authority` scans all callable signatures and constructs stable identities per distinct caller on first slot-limit lookup; existing `limits` cache only amortizes repeated callers. Replace broad per-caller scans by a borrowed exact identity index preserving zero/one/ambiguous matches, budget scratch or fall back. Do not use legacy `from_stable_callable` blindly: inspected conversion does not split nonprimary source-callable local IDs; preserve exact relocation and ordinal. Verify canonical uniqueness and duplicate parent/frozen semantics.
- `captured_cell_may_change` repeatedly traverses all prototypes to find nested children by parent, then scans child upvalue descriptors; build a bounded child/capture adjacency index (retain conservative aliased-cell write and CFG reachability semantics). Assess repeated `captured_local_has_reachable_write` and `instruction_site_is_cyclic` traversal and repeated class recipe membership scans separately.
- Existing executable validation, source-free artifact trust, all terminal error conditions and hostile cases remain mandatory. Do not bypass validation for CheckOnly without explicit capability architecture.

## 3. Native-owner availability receipts

`NativeSignatureContextCache` now optionally borrows the exact `LinkedTypeResolver` for one signature phase. The per-module availability receipt is valid under the immutably borrowed declaration table, same live resolver data address, fixed linked/prelude/known-declaration and immutable external authority, plus the retained Arc of the current static-definition table. A changed Arc invalidates all receipts; unknown resolver scope falls back. `ProjectedRecordKeyResolver::resolve_type_name` delegates to its original parent, which the cached signature queries pass explicitly. This does not memoize all type-resolution calls or cache across revisions. The initial focused test detected false misses from wide trait-pointer equality due to vtable differences; corrected to compare the live borrowed resolver data address and reran. No unsafe pointer dereference. Retained Arc prevents allocation-address ABA. Tests cover module separation, changed static-definition table, alternate resolver rejection, binder replay and dispatch parity.

| Workload (warm) | Contexts | Misses | Hits | Availability ms | Signature ms |
|---|---:|---:|---:|---:|---:|
| CLI | 213 | 16 | 197 | 8.182 | 137.624 |
| Measure | 31 | 29 | 2 | 15.565 | 52.246 |
| Ecom | 227 | 39 | 188 | 21.107 | 171.992 |
| WCA | 769 | 45 | 724 | 26.811 | 527.884 |

WCA native availability warm 436.537 -> 26.811 ms (93.86% reduction); signature phase 927.573 -> 527.884 ms (43.09%). CLI signature 243.897 -> 137.624 ms. Ecom cold has four signature phases, four native constructions, 678 availability requests/558 hits/120 misses. One construction per phase remains. Measure has few contexts per module, so benefit is limited. Native availability is no longer a major bottleneck.

## 4. Complete debug matrix

| Package | State | Before ms | After ms | Reduction |
|---|---|---:|---:|---:|
| cli | cold | 7720.652 | 6496.208 | 15.86% |
| cli | warm | 7781.490 | 6593.878 | 15.26% |
| measure | cold | — | 7312.240 | — |
| measure | warm | — | 7270.494 | — |
| ecom | cold | — | 58555.070 | — |
| ecom | warm | — | 11938.609 | — |
| weave-composable-api | cold | 13470.885 | 11773.422 | 12.60% |
| weave-composable-api | warm | 13131.913 | 11830.260 | 9.91% |

All eight candidate command samples exited zero. All eight strict initial-body attribution checks pass; new wrapper/provenance stage intervals have zero detachment and overlap. Lifecycle request/recomputed/direct reuse/blocked counts: CLI 263/255/0/8, Measure 362/358/4/0, WCA 990/907/83/0, Ecom warm 379/362/17/0 and cold 1215/1181/32/2. These match prior respective workload evidence. No release comparisons from these debug walltimes. Measure and Ecom have no immediately preceding candidate matrix, so no matched before claim for those workloads.

## 5. Revised critical path

Warm debug measured inclusive phases (nested phases not additive):

| Workload | Initial bodies | Conformances | Static definitions | Universe load |
|---|---:|---:|---:|---:|
| CLI | 3120.427 | 202.125 | not ranked | 2528.667 |
| Measure | 1116.359 | 1656.592 | 896.366 | 2530.514 |
| Ecom | 2870.059 | 830.783 | 518.471 | 2548.980 |
| WCA | 5938.417 | 1132.626 | 63.716 | 2561.665 |

WCA whole-session pure checker 3707.271 ms, post-checker 1009.718 ms, convergence partition 2204.157 ms inclusive; do not sum convergence with checker. CLI checker 2593.876 ms. Repeated body convergence, checker subcomponent attribution and post-checker publication are now leading semantic targets; Measure conformance/static computation is a distinct workload-specific target. Ecom full registry first-use 1019.243 ms is the largest remaining identified avoidable bootstrap candidate, but needs exact callsite and trusted authority design. Cross-workload artifact import (callable-analysis import ~369–384 ms per Universe; Ecom total across 8 imports 897.658 ms), provenance dataflow (~335–371 ms) and forwarded authority (~281–288 ms warm) remain promising bounded algorithmic targets. Rank based on debug diagnostics pending release certification. Consider matched observer-off release A/B when the complete slice is committed and broader gates pass.

## 6. Qualification status

Instrumented build passed. Five selected semantic unit tests and 22 selected core tests passed; eight benchmarks and strict attribution passed. Initial availability test failure fixed; preserved initial log. Further selected integration and non-observability compilation results appended below. Existing legacy schema round-trip failures from prior iteration remain separately open. No full release or full suite certification. All changes local, no commit/push, preserved baseline binaries and incremental targets.

Final targeted verification: 5 semantic unit tests, 22 core hostile/differential tests, 26 semantic integration tests (50.50 s): 53 passed, zero final failures. Non-observability cargo check passed (42.61 s). No full suite or release certification. Prior initial receipt test failure is preserved and corrected.
