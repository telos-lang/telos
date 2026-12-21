# Validation-local executable provenance indexes

Date: 2026-12-08. Worktree feat/const-data, base 89fa9338f plus dirty work. Owner: T0050 opt.artifact.io-and-validation-reuse. Candidate debug SHA-256 b5bc10a306878e3e66169a897301bd64a74f42e1bc2f7b1615bd40e3569a1f6c; predecessor d554ffc3b5517266bf18ca6a927955bada82b9d3bf8f9e08c52ab29f4e36836e; same Universe 1821b335e90bcb324c4ec0bc1e107fd4fe3dd205fd7539987f1b0359467bd6a8.

## Storage reclamation

Prior available 1,623,952 KiB, after 13,534,872 KiB: 11,910,920 KiB (11.36 GiB) reclaimed. Stopped sccache server and removed only its 17 regenerable cache bucket directories (reported 5.0 GiB before); removed 43 unlinked older duplicate Cargo executable outputs from workspace and dedicated debug deps directories, 7.18 GiB allocated blocks. Kept newest output per basename, skipped nlink != 1, all .d files, all incremental directories, libraries, top-level executables, prior benchmark binaries, evidence and package/Universe generation stores. No cargo clean, no app cache or unrelated personal files. Removal manifest and before/after df in evidence; exact prior binary/release/Universe SHA-256 unchanged. Subsequent compilation restarted sccache with SCCACHE_CACHE_SIZE=1G; daemon reports 1 GiB limit, not a permanent environment/config modification.

## Implementation

In telos-core/src/artifact/validate.rs:
- NestedPrototypeIndex: collect all lexical nested (parent,child) coordinates, sort by pair, binary-search parent range; preserve child iteration order, include unexecuted siblings, continue same CFG reachability and alias mutation analysis. Replaces full prototype scans in captured_cell_may_change. 2 MiB scratch ceiling; fallible reserve and exact scan fallback.
- ForwardingCallerIndex: lazy per-validation requested exact activation callers, borrowed stable identities and borrowed native CallableId values, sorted deduplicated request keys, single scan of the original signature table including parent/frozen entries, to_stable_callable unchanged under ambient artifact identity. Explicit Missing/Unique/Ambiguous cardinality, rejects duplicates even when native IDs equal. No reverse identity decoding or changes to P7/slot/evidence validation. 2 MiB ceiling; scan fallback.
- Both indexes are transient, no persistence, schema or policy change. Allocation cap is optional scratch, not a replacement for existing wire/budget gates. Add differential tests against scan fallback, including source-local arms, duplicate identical native IDs, absent IDs, invalid prototype/site, sibling capture and forwarded upvalue mutation.

## Regression qualification

Debug instrumented Archon build 45.47s passed. Core test harness built; selected 31 tests initially 30 pass, 1 failed because strict Universe state producer fingerprints differed (preserved artifact intentionally not updated). The failed runtime_intrinsic_formal_admission_rejects_all_hostile_mutations_and_round_trips test passed in independent temporary state with an exact copy of the preserved Universe artifact and strict source/header validation; this does not certify current producer-freshness of the real Universe state. All 31 selected cases ultimately pass in these configurations. Registry semantic unit tests (4/4) passed, closing deferred focused unit gate from prior slice. Embedded runtime source-denied, full workspace suite, release A/B and current-producer Universe rebuild remain open.

## Ecom state matrix

Both comparison candidates were run in fresh isolated package closures, instrumented debug, sequential single samples, not observer-off release or repeated matched A/B. Phase times are inclusive when nested. Universe provenance is a single span; forwarded authority totals include package spans.

| Scenario | Prior wall ms | Candidate wall ms | Prior Universe provenance ms | Candidate Universe provenance ms | Prior forwarded ms (all spans) | Candidate forwarded ms (all spans) | Bodies |
|---|---:|---:|---:|---:|---:|---:|---:|
| D0-build | 44893.549 | 42953.825 | 653.850 | 285.968 | 284.953 | 30.643 | 1181 |
| D0-check | 5972.440 | 5275.923 | 674.376 | 284.881 | 290.903 | 29.283 | 0 |
| E2-private-dependency-body | 19408.860 | 20001.492 | 663.596 | 324.091 | 285.337 | 29.884 | 689 |
| E2-private-dependency-body-restored | 6017.827 | 5518.648 | 668.510 | 300.800 | 290.254 | 30.906 | 0 |

D0-check: Universe load 2614.939 -> 2248.662 ms. Universe provenance 674.376 -> 284.881 ms (-57.76%). Dataflow all spans 379.451 -> 249.028 ms. Forwarded authority 290.903 -> 29.283 ms (9.93x). Unchanged wall 5972.440 -> 5275.923 ms (-11.66%). Four commands passed; semantic update counts 4/0/2/0 and body recomputations 1181/0/689/0 unchanged; restored dependency generation exactly once with zero root capture. Edited-source wall increased, no general speedup claim.

## Next target: repeated semantic imports

D0-check callable-analysis import 9 spans totaling 980.825 ms: Universe 379.046 ms; 4 spans outside root package.check 238.552 ms; 4 inside package.check 363.226 ms (rounding). Candidate root action 2886.267 ms, package.check 1589.463 ms, Universe load 2248.662 ms. Source shows Archon build_libraries/freeze runs separate typed incremental operations for dependencies; execute.rs realize_graph authenticates artifact bytes but not admitted semantic products. package_executable.rs admit_package_set_with_target decodes each member and composes from Universe; telosc_compiler_wire.rs compose_artifact_semantic_base_impl starts fresh shared TypeStore/StaticValueStore from Universe, imports every ordered package. Repeated prefix admission is plausible and measured import multiplicity is real, but exact digest, publisher identity, dependency prefix, framework receipts, limits and relocation lineage are not attributed yet. No assumption that all repeated imports are redundant or all dependency sets are exact prefixes.

Next implement structured admission/import attribution (artifact raw/header digest, target/ordered dependency identities, prefix fingerprint, phase, native type/static store lineage, per-family counts and budgets). Then prove exact prefix extension reuse on a command-scoped typed authority; retain validation of all changed bytes, independent target-specific executable/proof checks, source-only testing-framework issuer, complete closure, allocation/recursion limits, atomic publication and rollback. A sibling that was validated in a larger set cannot automatically become independent prefix authority. Stable project IDs alone do not prove native TypeId/StaticValueId prefix compatibility. Existing reuse_dependency_prefix only retains dependency_projects when deps empty; do not generalize that guard blindly. Start with exact dependency-chain prefix; compare canonical full cold and reuse on diamonds, reorder, wrong dependency, stale receipts, changed limits and malformed bytes. T0050 owns this follow-up; do not duplicate closed T0104 typed prior receipt slice. T0134 lazy semantic import remains measure-first / planned. T0154 release qualification and ACQ-002 Phase B remain open.

Evidence: ../../../../../logs/planning/optimization/compiler/archon/evidence/storage-admission-20261208-065034/.
