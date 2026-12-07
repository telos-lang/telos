# Callable-body initial critical path — corrected debug attribution and next optimization targets

**Status:** ACQ-004 ready for implementation; debug cross-workload attribution and focused regressions complete. Broader qualification remains open (see gates). No release build or release benchmark was initiated during this investigation. All newly collected wall times are debug measurements, not certified speedups.

## Evidence provenance

- Pre-correction release reference: `archon.acq-0fb5d3f94e6b`, SHA-256 `7c1b75d0a8117181ae1e86226ddaefec50c83c86e27112136e8098b43446e65c`, existing evidence `2026-12-07-initial-body-attribution-release`.
- Corrected debug matrix: SHA-256 `30112c4a144360334c5e024163c4e4ba11892cf63600f2b61171224550797964`, preserved at `~/telos-perf-targets/archon-perf-observability-debug/debug/archon.callable-body-attribution-30112c4a1443`.
- Session drilldown debug matrix: SHA-256 `6e290931fff502a69143712f98f3c4d5e7836f93a9596c18e8227898b88bc4ea`, reusable debug target.
- Both debug evidence directories retain source status/diff and binary hash. Source state includes unrelated pre-existing working-tree changes; HEAD alone is not sufficient reproduction metadata.
- The harness title incorrectly says “Release” for debug inputs. Binary hashes and paths identify the actual profile.
- Each corrected matrix sample is one fresh process. Ecom state-cold contains four initial phases (three dependency sessions plus the root); state-warm contains one. The root is isolated by phase identity; never sum the cold dependency sessions and compare that to a root-only warm phase.

## 1. Corrected first-generation matrix (debug, state-warm)

All eight cold/warm detailed reports passed structural validation: zero sibling overlap, zero child time outside parent, conserved exclusive wall, and conserved terminal request counts. All signature clone spans succeeded. The first-generation matrix excludes snapshot destruction from its explicit cost categories. Milliseconds:


| Metric | CLI | Measure | Ecom root | WCA |
|---|---:|---:|---:|---:|
| Initial total | 4,717.50 | 1,494.02 | 7,059.18 | 11,301.59 |
| Signature construction | 941.85 | 225.32 | 2,483.98 | 3,581.19 |
| Pure checker | 2,659.61 | 383.50 | 1,818.95 | 3,559.46 |
| Post-checker / publication | 291.23 | 231.73 | 558.80 | 979.30 |
| Unclassified session orchestration | 716.05 | 588.11 | 2,068.63 | 2,615.25 |
| Session dependency replay | 20.32 | 11.79 | 25.13 | 128.89 |
| Query dependency replay | 13.78 | 8.40 | 15.55 | 81.85 |
| Formal input fingerprint | 13.77 | 8.97 | 13.00 | 53.28 |
| Contract acquisition | 2.29 | 0.06 | 0.00 | 13.11 |
| Contract currentness | 1.08 | 0.79 | 2.11 | 2.89 |


## 2. Second-generation session drilldown (debug, state-cold)

The drilldown adds measured snapshot destruction at the original scope exit, site and owned-entry tags, and nested session helper timing. The first-generation debug executable is preserved; the second-generation evidence is separate. All four state-cold commands succeeded, including all four initial phases of Ecom. Milliseconds:

| Metric | CLI | Measure | Ecom root | WCA |
|---|---:|---:|---:|---:|
| Initial total | 5,890.43 | 1,490.38 | 7,059.40 | 11,456.47 |
| Snapshot construction | 1,201.20 | 223.80 | 2,467.55 | 3,582.12 |
| Snapshot destruction | 682.30 | 130.54 | 1,383.52 | 1,867.34 |
| Pure checker | 3,389.33 | 384.02 | 1,824.10 | 3,629.82 |
| Post-checker / publication | 331.47 | 231.49 | 546.78 | 993.05 |
| Session body revalidation remainder | 47.46 | 6.86 | 34.41 | 167.06 |
| Session witness revalidation remainder | 0.22 | 1.51 | 0.55 | 14.50 |
| Witness plan construction/publication | 19.51 | 182.11 | 42.88 | 108.22 |
| Effective signature publication | 28.74 | 28.31 | 40.18 | 88.56 |
| Field lifecycle settlement | 1.75 | 0.04 | 0.02 | 10.07 |
| Generic conformance barrier | 0.90 | 1.75 | 4.25 | 4.11 |
| Unclassified session orchestration | 60.52 | 230.85 | 581.93 | 406.91 |

| Workload | Clone + drop wall (ms) | Share of initial | Residual share | Snapshot lifecycle pairs |
|---|---:|---:|---:|---:|
| cli | 1,883.50 | 31.98% | 1.03% | 154 |
| measure | 354.34 | 23.78% | 15.49% | 35 |
| ecom | 3,851.06 | 54.55% | 8.24% | 241 |
| weave-composable-api | 5,449.46 | 47.57% | 3.55% | 391 |


The WCA and CLI residuals meet the 5% target. Ecom root and Measure do not. The remaining Measure residual includes setup/first-pass work and requires separate dispatch, witness-plan/field preparation and static/conformance investigation; Ecom requires first-pass/session source/resolver and signature publication attribution. These are computational residuals, not the near-zero phase-partition residual. Snapshot destruction is part of ACQ-004, not a separate optimization ticket. All clone/drop pairs balance at each site in the measured initial phases. All initial snapshot entries in the root workloads are owned map entries, not immutable parent/frozen entries.

## 3. Repeated checker work (first-generation warm debug)
| Workload | First recomputes | Repeat after ready | Repeat after non-ready | Repeat checker wall (ms) | Repeat post-checker wall (ms) |
|---|---:|---:|---:|---:|---:|
| cli | 160 | 95 | 8 | 1,498.11 | 117.78 |
| measure | 289 | 31 | 0 | 64.72 | 27.83 |
| ecom | 298 | 36 | 0 | 252.59 | 43.21 |
| weave-composable-api | 669 | 238 | 0 | 1,398.43 | 272.57 |


This is an exposure measurement, not proof that repeats are avoidable. Wake-root edge counts (not unique bodies or requests) are dominated by changed `CallableSignature` products: CLI 82, Measure 33, Ecom root 45, WCA 295. WCA's repeat-ready checker time is ~1.398 s plus ~0.273 s of post-checker work. CLI repeats include eight after non-ready attempts and are especially concentrated in `CliSchema.validateStructure`, `renderHelp`, `completionItems` and `CliSchema.validate`. WCA hot repeat keys include `Registry.discover`, `SurfaceCompat.compare`, `EventBus.install`, `Contracts.validate`, `Registry.find`. Use exact callable IDs in attribution.json, not selector-only identities.

## 4. ACQ-004 ratified implementation target

Eliminate temporary deep table copies and their destruction at all four callsites in `telos-semantic/src/session.rs`: module first pass, initial downstream, settled reanalysis, and module-value pass. The preserved release reports directly measure construction only (initial WCA 2,004.55 ms; Ecom root 1,312.00 ms; CLI 414.72 ms; Measure 90.15 ms). Destruction evidence is debug-only; do not extrapolate a release speedup from it.

Preferred implementation: separate downstream provider evaluation from mutable publication. Borrow the latest immutable signature table in both `FormalQueryInputs` and `ConformanceSemanticView`, end that borrow, then mutate the session table/dispatch and publish the outcome. Both ordinary and conformance witness revalidation helpers currently accept `DownstreamCallableBodyState` with mutable signature ownership while the formal view references a separate snapshot. Separate those stages explicitly; preserve the existing exact dependency observations, blocking/tentative reads, constructor factory/body identities and progress/disposition semantics. Do not hoist a stale snapshot across multiple body requests; subsequent requests must observe newly published effective signatures. Use shared immutable storage only if a true lifetime or ownership requirement remains. Verify all four clone sites disappear or are justified; compare semantic fingerprints, diagnostics, query admissions, terminal outcomes, and edited-source locality before performance qualification.

## 5. Ranked targets after ACQ-004

### 1. Declaration-contract and field-signature formation / source identity resolution

This is the strongest independently measured release-phase candidate after snapshot removal. The pre-correction warm release signature phase is 2,106.88 ms in WCA, 521.94 ms in Ecom, 484.14 ms in CLI, and 73.04 ms in Measure. WCA declaration-contract recompute lifecycle is 1,401.55 ms (844 recomputations) and field signatures 418.19 ms (157). Ecom contracts are 421.05 ms (680); CLI contracts 325.69 ms (222). These are inclusive lifecycle totals, not isolated provider or disjoint phase subtotals. The corresponding corrected warm debug signature phase is 9,694.66 ms WCA, 2,856.98 ms Ecom, 2,711.00 ms CLI, 408.15 ms Measure. WCA's debug contract lifecycle is 6,888.99 ms and field signature lifecycle 1,762.07 ms.

**Concrete source hypothesis:** `telos-semantic/src/db/query.rs::query_callable_declaration_contract_with_inputs` searches class members/module statements for the source callable both while computing direct input fingerprint and again on a miss. Each candidate calls `checker/declaration_signature.rs::callable_id_for_member_in` or `module_functions.rs::callable_id_for_function_in`. The former locates the member by pointer identity and scans the preceding list to compute the typed-route ordinal; the latter scans prior statements. A per-callable scan using an O(N) ordinal helper is O(N²) worst-case per lookup and potentially O(N³) over a large single owner/module; this is a source-derived complexity bound, not measured ownership. There is an existing linear batch helper `callable_ids_for_members`. Formation via `semantic_contract_for_member_in` reconstructs the ID again, then builds owner/side-specific generic environments, local binders, type annotations, evidence and dependency snapshots.

**Investigation:** measure source lookup and ordinal construction separately from actual contract formation, field initializer inference, type resolution/normalization, generic evidence, product fingerprinting and publication. Count scanned source members/statements and allocations. If significant, reuse exact source summaries/indexed identities and pass the already identified syntax/ID to the provider rather than rescan. Preserve typed route ordinals, initializer identities, generated/effective definitions, projection authority, native bindings, source provenance and overload insertion invalidation. Reuse existing `opt.compile.source-syntax-summaries` / `opt.compile.pre-provider-query-gates`; avoid duplicate global tickets.

### 2. Convergence locality / effective signature transition qualification

The corrected repeated-work totals justify a separate investigation even after all snapshot lifecycle cost is removed. Prioritize CLI and WCA. Audit each changed `CallableSignature` root and downstream body admission with the old/new full product fingerprint, actual consumed contract/return evidence, changed dependency edge, and outcome. `db/fingerprint.rs` hashes `return_validation` and inferred return knowledge as part of the full effective signature; `signature.rs::published_return_knowledge` upgrades annotated return evidence to Established only for the relevant certified state. The checker records whole CallableSignature dependencies in multiple read paths. Some full-product transitions might leave the exact projection a consumer used unchanged, but Assumed→Established is real semantic evidence, and cannot be ignored merely because TypeId is equal. Measure projection equality, not just type equality. Preserve proof/diagnostic/cancellation semantics; never suppress necessary fixed-point iterations. Coordinate with `opt.compile.incremental-query-locality`, `opt.semantic.callable-body-evidence` and existing convergence ownership.

### 3. Post-checker dependency reconciliation and publication

WCA warm debug 979.30 ms, Ecom 558.80 ms, CLI 291.23 ms, Measure 231.73 ms. Split product hashing, semantic-dependency augmentation, conformance-index filtering, tentative read capture, dependency materialization/revalidation, and final publication. Inspect the full conformance index/rule scans inside body post-processing and the source-derived dependency Vec copying. First measure these, then reuse exact owner indexes and avoid unnecessary traversal/allocation. Keep range-free semantic product fingerprints distinct from source attachments.

### 4. Workload-specific Measure conformance/static execution

Warm release conformance phase 398.55 ms and static definitions 217.25 ms, against a 424.38 ms initial body phase. Corrected warm debug conformance phase 2,235.53 ms and static definitions 911.93 ms. Drilldown initial witness-plan construction/publication ~182.11 ms; computational residual 230.85 ms (15.49%). Investigate conformance candidate/index and witness-plan formation, static definition evaluation and typed evidence rather than prioritizing generic body checker work. Use existing `opt.semantic.open-world-candidate-buckets`, `opt.compile.inference-and-proof-work`, `opt.compile.static-evaluation-reuse-and-cost`.

### 5. Checker algorithm work after admission is understood

The isolated pure checker is material, but repeat reductions and contract formation are better initial targets. Existing detailed counters show WCA 505 loop probes, 1,827 flow joins, 24,099 visited bindings and 17,978 fixpoint-key entries; CLI 187 loop probes and 8,690 bindings; Ecom 1,690 inference solves and 9,652 conformance bucket reads. Counters alone do not establish wall ownership. Measure exclusive flow/typing/relation/inference/proof costs by body family and hot key, then select the existing optimization ticket with demonstrated ownership.

### 6. ACQ-005 and duplicate formal fingerprint cleanup — defer

WCA corrected warm debug session+query dependency replay totals 210.75 ms; Ecom 40.68 ms, CLI 34.10 ms, Measure 20.18 ms. This is far below the dominant costs. Edge totals are retained frontier lengths, not proof of exact double traversal. Preserve typed currentness receipts if eventually consolidating. No provisional/refined/relocation fingerprints appeared in the four-package release matrix. The duplicate formal fingerprint code is a real source-level cleanup candidate, but not the observed critical-path driver. Declaration-contract acquisition/currentness within body requests is small, unlike the earlier independent signature phase.

Ecom dependency admission (~440.75 ms warm release) is a separate package-level investigation after semantic improvements.

## 6. Qualification and remaining gates

- `cargo check -p archon --features perf-observability` and both debug builds passed.
- Two new focused regression tests in `semantic_product_request.rs` pass: successful recompute, direct reuse, cross-revision revalidation, cancellation, budget exhaustion, relocation, Off/Summary/Detailed mode gating and parent interval validity.
- Full targeted product-request test executable: 8 passed, 1 failed; the same constructor class-side identity assertion was reproduced using the prior existing test executable. See logs in the first-generation evidence directory. The older executable's exact source provenance is not independently certified. Do not classify the constructor bug as fixed.
- `scripts/analyze_callable_body_attribution.py --check --json <reports...>` validates structural accounting, request terminal conservation, successful clone outcomes, per-site construction/destruction balance and exclusive wall. Reports contain the raw repeat-key work and costs by partition. The check does not enforce computational residual <= 5%; that is a separate investigation gate.
- Legacy DB recompute timers remain an independent observability caveat: the current callable-body reuse branch can short-circuit `validate_reuse_timed` when definition observations differ, so the DB timer start inside `validate_reuse` may be skipped. Measure's warm debug DB lifecycle total (188.77 ms) is smaller than its measured pure initial checker (383.50 ms), demonstrating incomplete comparability. Audit timer starts/finishes on every actual provider admission/terminal path and avoid stale session-preflight timestamps. Use the scoped request/checker spans for this report; do not treat legacy DB durations as exhaustive.
- No ACQ-004 semantic implementation, no release qualification, no Q3 edited-source locality matrix or ACQ-002 Phase B implementation in this slice.
- Complete Ecom/Measure residual attribution, verify remaining failure/blocked paths and broader semantic tests when disk space permits. Do not reintroduce per-body clones or alter authority merely to improve counters.

## 7. Reproduction

Use the existing debug target and `scripts/archon_check_benchmark.py` with the binary path, one cold/warm detailed sample for structural validation and `scripts/analyze_callable_body_attribution.py --check --json` for the raw reports. Preserve binary hash, source diff/status, and package state protocol. Run release observer-off repetitions only after an actual optimization implementation is ready for certification.


## 8. Debug collection-mode smoke

All three isolated state-cold CLI commands exited 0 with the same drilldown binary. Summary retained 52 broad spans and zero new detailed callable-body/snapshot/session-helper spans or counters; Off produced no performance report. Single samples, not overhead certification:

| Mode | End-to-end ms |
|---|---:|
| detailed | 14,088.50 |
| summary | 13,441.47 |
| off | 13,269.68 |
