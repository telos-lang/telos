# Stable Tuples: Branch Integration, Compiler Optimization, Unified Wire Schema Cutover, CI Hardening, & Release Qualification Plan

**Artifact Scope**: Complete, patch-grade engineering plan governing:
1. Zero-regression integration of `perf/compiler-optimization` (`9cb540c9c`) onto `feat/const-data` (`d839d843e`, merge-base `2419e4ca6`) across all 35 overlapping Rust files.
2. Full architectural triage and redesign of Compiler Optimization Tickets 01–28 + IDE declaration-product reuse (`074db0100`), including the zero-rot Ticket 21 intrinsic registry, permanent `checked_body_roundtrip.rs` fix, typed `PackageProductDemand` lattice, in-process retained-edit floor fixes, and canonical `StaticValueStore` slice-interning incremental parity.
3. Freeze-then-single-cutover wire schema consolidation (`SEMANTIC_WORLD_SCHEMA_V69` + `STATIC_VALUE_GRAPH_SCHEMA_V5` + `EXECUTABLE_SCHEMA_V45` + `PORTABLE_BYTECODE_ABI_V21` + hard `.telosc` rejection of `Bytecode::ObserveSite`) synchronized with sibling direct public Tuple natives and Pack retirement.
4. Workspace CI hygiene repairs (`ast.rs:28`, `lexer.rs:372`, `lib.rs:570`, `static_constants.rs`), four-lane CI feature-matrix expansion (Default / `runtime-counters` / `perf-observability` / TelosDoc + `validate_release_gate.py` + `validate_registry.py`), A/B/C/D broad-suite triage, G8 normative spec & TDR-0110/0111 reconciliation, and provenance-controlled release performance and memory qualification.

---

## 1. Goal & Full Architectural Authority Rulings

### 1.1 Engineering Goal
Deliver a single, deterministic, zero-regression release candidate for Stable Tuples that merges `perf/compiler-optimization` onto `feat/const-data`, eliminates silent fast-path rot and wire-schema churn, retires `Pack` and internal `raw*` Tuple wrappers in one coherent final schema cutover, closes the in-process retained-check latency floor, and proves release readiness under strict feature-separated CI and paired-sample performance qualification.

### 1.2 Explicit Architectural Rulings & Spec/Ticket Overrides
Under full architectural authority, the following legacy tickets, specifications, and workflow conventions are **explicitly overridden, redesigned, or cut**:

| Target | Original Plan / Spec Rule | Architectural Override & Engineering Rationale |
|---|---|---|
| **Ticket 21** ([runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs)) | Manually update hardcoded 32-byte `VERIFIED_REGISTRY_SOURCE`, 16-byte `VERIFIED_REGISTRY_CATALOG`, and `len() == 51` after every Universe edit; certify `Tuple::size` as a `rawSize` wrapper. | **REDESIGN (Zero-Rot Registry + Two-Phase Tuple Wrapper Retirement).** Hardcoded pins already silently rotted after `c18bdab7e` (51→53 intrinsics; silent 1.0–1.3 s `semantic-baseline` fallback). Replace `VERIFIED_ARTIFACT_SCOPE: Cell<bool>` with a scoped `Arc<RuntimeIntrinsicRegistry>` authenticated directly from `LoadedUniverseArtifact` (`< 0.5 ms`) plus dynamic `expected_catalog_intrinsic_count(&NATIVE_SURFACE_CATALOG)`. **Phase 1 (pre-direct-native merge)**: fix the single-`.find()` bug in `runtime_intrinsic_wrapper_target` so both `TupleSize` (`rawSize`) and `TuplePositionalSize` (`rawPositionalSize`) certify cleanly. **Phase 3 (post-direct-native cutover)**: delete `UniverseKey::Tuple` *entirely* from `wrapper_delegate_binding` and `runtime_intrinsic_wrapper_target` (bumping `WRAPPER_SEMANTIC_NORMALIZATION_VERSION` `3 → 4`), because `Tuple::size`, `positionalSize`, `labeledSize`, `positionals`, `labeled`, and `labelAt(_)` become direct public `native` methods (deleting `raw*`) and `RuntimeIntrinsicOperation::TupleAt` completes the 5 canonical public Tuple intrinsics (`TupleSize`, `TuplePositionalSize`, `TupleLabeledSize`, `TupleLabelAt`, `TupleAt`). |
| **[checked_body_roundtrip.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/artifact/export/checked_body_roundtrip.rs)** (`data_semantics: None` shim) | `perf` (`db20a0a21`) passed `None` at detached re-export to silence `E0061`; `feat/const-data` left `probe_package` uncompilable under `--features perf-observability`. | **PERMANENT FIX (Zero Shim + Mandatory CI Gate).** Pass `&snapshot.data_semantics` at publishing export (`L1177`), relocate referenced `DataDeclarationInfo` entries into `receiving` via `&relocation` before detached re-export (`L1231`), and tighten `export_callable_analysis_record`'s 6th parameter from `Option<&DataSemanticTable>` to non-optional `&DataSemanticTable` so omitted data-expansion authority is unrepresentable. Add `--features perf-observability` clippy/build to `.github/workflows/ci.yml`. |
| **Ticket 04** (`TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS`) | Raw env-var branching in `archon/src/cli.rs` with ad-hoc eligibility checks; original ticket suggests flipping default once leaf parity passes. | **REDESIGN & HARD-GATE.** Replace env-var routing with a typed monotone lattice `PackageProductDemand` (`CompilerOnly ⊑ FullExecutable`) in `telos-core/src/toolchain/plan.rs`. Keep `FullExecutable` as the CLI default until a formal **Emission-Diagnostic Parity Gate** proves zero discrepancy in register/bytecode emission errors and initializer effects across the full 9-package corpus. |
| **Tickets 01 / 02 / 18 / 19** (Retained Check Daemon/IPC) | Ticket 01 prescribes a persistent daemon/IPC worker after in-process retained hits. | **DEFER IPC / FIX IN-PROCESS FLOOR FIRST.** Release in-process medians on `perf` (`retained_check.rs`) are still **695 ms Ecom / 624 ms Measure** (vs 200 ms / 80 ms stretch targets), because `ResidentToolchain::current()` hashes the 43 MiB `universe.telosc` **twice per request** and `CheckClosure::resume()` parses every `.telos` file **twice**. Fix the double 43 MiB scan, double parse, and post-`074db0100` Ecom 272-checker fan-out *before* writing any IPC layer. |
| **Tickets 02 / 06 / 20 × `StaticValueStore`** ([store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L1257-L1305)) | Original incremental tests did not compare in-memory static Tuple slices against `.telosc` round-tripped static tuples. | **MANDATORY INCREMENTAL PARITY INVARIANT.** Live inspection confirmed `intern_tuple_slice` (`L1286–1304`) keyed `tuple_ids` on parent `backing` + slice offsets, assigning distinct `StaticTupleId`/`StaticValueRef` identities to `(1, 2, 3)[1..3]` vs `(2, 3)`, whereas compact artifact export collapsed them. Lock sibling's canonical `StaticValueStore` fix into Control A/D incremental tests: cold, retained, and `.telosc`-imported static Tuple slices and static-constant reverse-journal fan-in MUST yield identical `StaticValueRef` canonicality, fingerprints, and invalidation edges. |
| **Ticket 07** (Observed-producer body reordering) | Reorder body-checker worklist by observed producer graph. | **HOLD AT INSTRUMENTATION.** Commit `074db0100` (IDE declaration-product reuse) fundamentally changes body-invalidation fan-out. Re-measure Ecom retry attribution *after* `074db0100` lands; only open reordering if producer retries still exceed 15% of body-checking wall time. |
| **Ticket 10** (Parallel body checking) | Concurrent per-callable typechecking with ordered publication. | **CUT FROM STABLE TUPLES CLOSURE.** High nondeterminism risk across `TypeStore` relocation and dependency observation ordering; unproven residual critical path after Tickets 03/20/`074db0100`. |
| **Ticket 12** (Standalone concurrent deps) | Concurrently execute standalone check dependencies. | **KEEP WORKSPACE `library_prerequisites` ONLY; DEFER STANDALONE.** Standalone checks write artifacts during freeze; atomic staging + deterministic first-error replay adds high complexity for small gain once Ticket 04 matures. |
| **Ticket 14-T2** (Scope-independent wire validation replay) | Skip second validation pass on scope-independent subset of `SemanticWorldV4`. | **CUT T2; KEEP T1 (`V2Ordered` + `invocation_signature`).** T1 already achieves 2.67× speedup (85→32 ms) with full authority preserved; T2 creates scope-escalation risk for `< 20 ms`. |
| **Tickets 16 & 17** (Split installed Universe / mmap byte-backed Universe) | Ship a second compiler-only `universe.telosc` (T16) and mmap zero-copy reader (T17). | **CUT BOTH.** Violate single-artifact toolchain simplicity and require a new binary trust model. Resident/retained sessions eliminate repeated reloads cleanly. |
| **Specs 26–31** (Artifact Schema Evolution) | Per-feature incremental schema bumps (already consumed `V63→V68` and `V41→V44`). | **SCHEMA FREEZE ON MERGE + SINGLE FINAL CUTOVER.** Merge `perf` cleanly at `V68`/`V44`/`SV4`/`ABI20` (zero schema bump). Execute **one** atomic Phase 3 cutover to `SEMANTIC_WORLD_SCHEMA_V69` + `STATIC_VALUE_GRAPH_SCHEMA_V5` + `EXECUTABLE_SCHEMA_V45` + `PORTABLE_BYTECODE_ABI_V21` combining Pack retirement, compact visible-only static tuples, `TupleAt` (`48`), new verified Tuple/VirtualRest/ReflectTuple opcodes, and hard `.telosc` rejection of test-only `Bytecode::ObserveSite`. Never reuse retired wire tags. |
| **CI Feature & Witness Coverage** ([ci.yml](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/.github/workflows/ci.yml), [Cargo.toml](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/Cargo.toml#L45-L88)) | CI only builds default feature set; Tuple hot-path counters risked leaking into default VM dispatch. | **FOUR-LANE CI MATRIX.** Consolidate all Tuple VM counters (`metadata_element_reifications`, `virtual_rest_elisions`, etc.) strictly behind `#[cfg(feature = "runtime-counters")]`. CI and release qualification MUST validate: (1) default observer-off builds (zero counter overhead), (2) `--features runtime-counters` P01–P13 witness suite, (3) `--features perf-observability` build + clippy, and (4) 4-crate TelosDoc Expectations engine + `validate_release_gate.py` + `validate_registry.py`. |
| **Clippy [ast.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-ast/src/ast.rs#L28-L81)** (`large_enum_variant`) | Leave as baseline failure or suppress with `#[allow]`. | **HONEST FIX (Box Heavy Declaration Variants).** Box `ClassDef`, `AlgebraicDef`, `TraitDef`, `ProtocolDef`, `ImplDef`, `TypeDefinitionDef`, and `FunctionDef` inside `Statement`. Clears `clippy::large_enum_variant` honestly AND shrinks `Vec<Statement>` memory and recursive stack frames by ~3–4×. |
| **TDR Registry Split** ([README.md](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/decisions/README.md#L128)) | `docs/decisions/README.md:128` points to missing `./accepted/0110-class-subclassability-is-opt-in.md` while the file lives at `docs/spec/decisions/0001-class-subclassability-is-opt-in.md`. | **SINGLE CANONICAL TDR REGISTRY.** Restore `docs/decisions/accepted/0110-class-subclassability-is-opt-in.md`, retire/redirect the split `docs/spec/decisions/` duplicate, ratify **`TDR-0111`** (Stable Tuples, Pack Retirement, Direct Public Tuple Natives, & Zero-Pin Intrinsic Authority), and update [validate_registry.py](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/spec/lang/typing/tools/validate_registry.py#L131-L139) in lockstep with the 24 `Pack`-referencing specs. |
| **Workflow Ceremony** | Commit 87 duplicate debug JSON dumps (~180k lines) across `docs/workflow/logs/opt/results/` and `evidence/`. | **DEDUPLICATE & PRUNE ON MERGE.** Retain only compact canonical summaries (`CHECKPOINT.md`, `samples.json`, `matched.py`, provenance manifests); strip duplicate raw debug JSON dumps from integration commits. |

---

## 2. Branch Integration & Execution Topology

### 2.1 Dependency-Ordered Architecture Diagram

```mermaid
flowchart TD
    Base["feat/const-data (d839d843e)\nSchema V68 / V44 / SV4 / ABI20"] --> P0["Phase 0: Pre-Merge Hygiene\nFix lib.rs:570 + lexer.rs:372\nCapture G0 Baseline"]
    Perf["perf/compiler-optimization\n(db20a0a21 + 074db0100\nminus 180k-line JSON bloat)"] --> P1
    P0 --> P1["Phase 1: Core Merge (Frozen V68/V44)\n35-file matrix + Zero-Rot Ticket 21\n+ Permanent checked_body_roundtrip fix\n(Keep TupleSize + TuplePositionalSize wrappers)"]
    P1 --> P2["Phase 2: Latency Floor & Lattice\nTicket 04 PackageProductDemand lattice\nFix double 43 MiB read + double parse\nPost-074db0100 Ecom fan-out + StaticValueStore parity"]
    Sibling["Sibling Plans Ready:\nDirect Public Tuple Natives + Pack Retirement\n+ Canonical StaticValueStore + Verified Opcodes\n+ runtime-counters Consolidation + TelosDoc"] --> P3
    P2 --> P3["Phase 3: Single Final Wire Cutover\nSEMANTIC_WORLD_SCHEMA_V69 + SV5\nEXECUTABLE_SCHEMA_V45 + ABI21\nRemove UniverseKey::Tuple wrapper cert (v4)\nReject Bytecode::ObserveSite in .telosc\nSingle artifacts/universe.telosc rebuild"]
    P3 --> P4["Phase 4: CI Hardening & Broad Triage\nBox ast.rs:28 Statement variants + Miri\n4-Lane CI Matrix + A/B/C/D Triage"]
    P4 --> P5["Phase 5: G8 Normative Docs & TDRs\nRestore TDR-0110 + Ratify TDR-0111\n24 Spec Files + validate_registry.py"]
    P5 --> P6["Phase 6: Release Qualification\nControls A/B/C/D + Paired 7x2 Benchmarks\nPeak RSS + P01-P13 Witness + Release Gate"]
```

### 2.2 Integration Precedence Rules
- **Base Branch**: Branch `feat/stable-tuples-perf-integration` from `feat/const-data` (`d839d843e`).
- **Incoming Commits**: Replay/merge `db20a0a21` (Tickets 01–09, 11–15, 18–20, 22–28 + three real correctness fixes) and `074db0100` (IDE declaration-product reuse), excluding duplicate 180k-line debug JSON blobs from `0f954c0a2`/`9cb540c9c`.
- **Conflict Precedence**:
  1. **Semantic & Wire Authority**: `feat/const-data` (`V68`/`V44`, G6/G7 Tuple descriptors, `TupleSliceObject`/`MetadataTupleObject`, pre-V58 compat `86ad2f6a4`) ALWAYS wins on language semantics and wire layout.
  2. **Algorithmic & Correctness Wins from `perf`**: Retain ALL verified optimizations plus all four correctness/IDE improvements:
     - `SuppressedDependency` late-edge SCC reschedule in `telos-semantic/src/session.rs` (+ regression in `static_constants.rs`).
     - Deterministic reflection ordinal ordering via `FieldSignatureTable::iter_module` (`signature.rs` + `semantic_lowering.rs`).
     - Retained `EnumRequirements` bodyless callable replay validation (`session.rs`).
     - IDE declaration-product reuse (`074db0100`: `BaselineCallableContractFingerprintProof`, `CallableDeclarationContract::matches_effective_signature`, `CallableDeclarationContractView`).

---

## 3. Complete 35-File Branch Merge Matrix

### 3.1 Tier 1 — Critical Semantic & Architectural Conflict Surfaces (7 Files)

| # | File | Churn (`const` / `perf`) & Overlap Zones | Exact Conflict-Resolution Rule |
|---|---|---|---|
| **1** | [runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs) | `const` +19/-11, `perf` +18/-1; overlap `L388–397` | **Apply §4.1 Ticket 21 Redesign immediately.** Both branches have stale `VERIFIED_REGISTRY_SOURCE`/`CATALOG` pins and `== 51` (live `generated.rs` has 53 intrinsics post-`c18bdab7e`). Delete hardcoded pins and `== 51`; adopt scoped `Arc<RuntimeIntrinsicRegistry>` + dynamic catalog bijection. **Phase 1 wrapper bridge**: fix `runtime_intrinsic_wrapper_target` (`L163–172`) to iterate candidate operations for `owner` instead of `.find()` on owner alone, admitting both `(Tuple, TupleSize) => "rawSize"` and `(Tuple, TuplePositionalSize) => "rawPositionalSize"`. **Phase 3 cutover**: delete `UniverseKey::Tuple` completely from wrapper certification (see §4.1.2). |
| **2** | [checked_body_roundtrip.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/artifact/export/checked_body_roundtrip.rs) | `const` +518/-190, `perf` +4/-2; overlaps `L1175–1180`, `L1230–1236` | **Apply §4.2 Permanent Fix.** Keep `const-data` formatting; pass `&snapshot.data_semantics` at `L1177`; relocate referenced `DataDeclarationInfo` rows into `receiving` via `&relocation` before `L1231`; change 6th param of `export_callable_analysis_record` to non-optional `&DataSemanticTable`. Zero `None` shim. |
| **3** | [world.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/semantic/world.rs) | `const` +903/-245, `perf` +171/-13; 4 overlaps at base `L3580–3600`, `L5328–5359` | **Zone A (`StructuralValidationAuthority::generic_signature`)**: Keep `perf`'s `V2Ordered(&'a StructuralPrimaryContractsV2)` binary search with `const-data` formatting; assert `V2Ordered` is constructed *strictly after* `contracts.validate_with_allocation_budget(...)` proves sorted uniqueness. **Zone B (`SemanticWorldValidationView`)**: Retain all `const-data` `V64–V68` `CallableTupleAtRowsV1` / `RangeSlice` checks and pre-V58 compat, routing `callable_signatures` lookups through `perf`'s `self.invocation_signature(callable)`. |
| **4** | `telos-core/src/modules/package_executable.rs` | `const` +70/-16, `perf` +291/-47; overlaps base `L859–875`, `L940–957` | Keep `perf`'s `CheckClosure`, `build_compiler_only_package_telosc_from_resolved_graph`, `portable_decode::decode` (Ticket 05), and `AdmittedPackage::framework` tracking (Ticket 18) with `const-data` formatting. Wire `admit_package_set_with_target` to the redesigned Ticket 21 `VerifiedArtifactIntrinsicAuthority::scope(...)`. |
| **5** | `telos-core/src/modules/semantic_lowering.rs` | `const` +478/-230, `perf` +123/-14; overlap base `L3886–3904` | Retain ALL `const-data` G6/G7 Tuple-lowering structures (`+478/-230`). Graft `perf`'s Tickets 28/23 `index_binding_occurrences` / `ordered_binding_occurrences` + empty `formal_bindings` guard onto the formal-binding loop, and keep `snapshot.field_signatures.iter_module(module)` determinism fix at `L9238`. |
| **6** | `telos-semantic/src/session.rs` | `const` +335/-116, `perf` +603/-169; overlaps `L18–30`, `L14300–14313` | **Zone A (imports)**: Union both branches; keep `query_bootstrap_callable_signature_ref` (`074db0100`); drop unused `resolve_type_*` removed by Ticket 26. **Zone B (static constant SCC)**: Keep `const-data` formatting + insert `perf`'s `SuppressedDependency` late-edge SCC reschedule right after `merge_execution_frontier(&mut checked, frontier)`. Retain Ticket 06 `contribution_delta_for_modules`, Ticket 03 `NativeCheckingContextCache::for_semantic_phase`, Ticket 08 canonical body index, `EnumRequirements` retained replay validation, `074db0100` contract reuse, AND all `const-data` `StaticTupleBacking` / G6 tuple-slicing session hooks. |
| **7** | `telos-semantic/src/db/query.rs` | `const` +270/-284, `perf` +252/-52; 4 overlaps at base `L4873`, `L4889`, `L5419`, `L8020–8045` | Take `CheckingContext::new_with_scoped_native_dispatch(...)` (`L4873/4889/5419`) with `const-data` formatting. At `L8020–8045`, combine `perf`'s Ticket 07 attempt attribution tags + Ticket 20 `publish_recorded_product_ready` with `const-data`'s `checked_body_acquisition_enabled()` formatting. Verify no `const-data` caller invokes the old `callable_signature_from_contract_input_fingerprint` moved to `db/fingerprint.rs` by `074db0100`. |

### 3.2 Tier 2 — Textual Overlap, Low Semantic Risk (11 Files)

| File | Overlap Hunks | Exact Merge Resolution |
|---|---:|---|
| `telos-semantic/src/checker/flow/worklist.rs` | 5 | `const-data` edits (`+26/-59`) are 100% rustfmt. Take `perf`'s Ticket 11 `GraphSolveResult`, edge retraction, and `TransferInputSnapshot::matches` verbatim, then run `rustfmt`. |
| `telos-semantic/src/checker/context.rs` | 4 | `const-data` hunks (`L105`, `L8508`, `L8551`) are formatting; `observe_inhabitance_owner` (`L1064/L1259`) is disjoint. Take `perf`'s `NativeCheckingContextCache` rename + `for_semantic_phase` + tests. |
| `telos-semantic/src/db/mod.rs` | 1 | Take `perf`'s `validate_publication_target`, `checked_recorded_edges`, `publish_recorded_product_ready` (Ticket 20) + `074db0100` helpers. |
| `telos-compiler-artifact/src/query.rs` | 1 | Take `perf`'s Ticket 09 bounded 8192-slot evidence index; keep `const-data` formatting at `L1202`. |
| `telos-core/src/modules/telosc_compiler_wire.rs` | 1 | Take `perf`'s `&self` borrow in `stage_package_semantic_generation_into_shared_stores` (Ticket 05); keep `const-data` formatting at `L445`. |
| `archon/src/cli.rs` | 1 | Keep `const-data` formatting; replace raw env-var branch with §4.3 `PackageProductDemand` routing. |
| `archon/src/project_session.rs` | 1 | Take `perf`'s `resolve_standalone` extraction; keep `const-data` formatting. |
| `archon/src/scheduler.rs` | 2 | Take `perf`'s Ticket 12 `library_prerequisites`; keep `const-data` formatting. |
| `telos-core/src/toolchain/execute.rs` | 1 | Take `perf`'s `RetainedPackageCheck` hooks; keep `const-data` formatting. |
| `telos-core/src/toolchain/mod.rs` | 1 | Export `pub mod retained;` alongside `const-data` formatting. |
| `telos-semantic/tests/semantic/foundations/static_constants.rs` | 2 | Keep both `const-data` Stable Tuples static-constant tests AND `perf`'s `inferred_receiver_exposes_a_late_static_producer_before_evaluation`; run `rustfmt` to clear baseline `fmt` drift. |

### 3.3 Tier 3 — Disjoint-Hunk Overlap (17 Files) & 5 Mandatory Post-Merge Logical Audits
All 17 remaining overlapping Rust files have zero textual hunk collisions and 3-way merge cleanly. Before declaring Exit Gate G1, execute these **five mandatory post-merge logical audits**:
1. **`telos-semantic/src/artifact/import.rs`**: Confirm `validate_and_import_semantic_world_inner_scoped` (`L9482–9675` and `const-data`'s V64–V68 `tuple_at_source_observation` replay at `L9824–9920`) performs zero owned moves out of `world: Cow<'_, SemanticWorldV4>` when borrowed.
2. **`telos-semantic/src/db/fingerprint.rs`, `signature.rs`, `canonical_baseline.rs`** (`074db0100` IDE reuse): Confirm `CallableDeclarationContract::matches_effective_signature` and `CallableDeclarationContractView` destructure all `CallableDeclarationContract` / `CallableSemanticSignature` fields exhaustively and preserve `ParameterContract::derive_body_type` (`open_tuple`/`tuple_from_packs`, later Tuple-only in Phase 3).
3. **`telos-core/src/modules/materialize.rs` & `telos-core/src/typing/loader.rs`** (Tickets 22/24): Confirm Pool 0 lazy callable index keys cleanly on post-G6 `TupleShapeDescriptor` / `TupleElementDescriptor` / `TupleTailDescriptor` declarations and never probes retired `Pack*Descriptor` rows.
4. **`telos-compiler-artifact/tests/round_trip_test.rs`**: Confirm both pre-V58 (`V17`/`V40`/`V41`/`V55`) legacy `StaticTupleLaneRowsV1` tests AND Ticket 09 `indexed_structural_evidence` tests execute and pass together.
5. **`telos-semantic/src/static_value/store.rs` & incremental fan-in (`session.rs`)**: Confirm canonical Tuple-slice interning preserves `StaticValueRef` equality across cold evaluation, retained incremental edits, and `.telosc` import/re-export (detailed in §4.5).

---

## 4. Complete 28-Ticket Optimization Triage & Concrete Redesigns

### 4.1 Complete 28-Ticket (+ IDE `074db0100`) Disposition Matrix

| Ticket | Focus Area | Disposition | Architectural Ruling & Verification Owner |
|---|---|---|---|
| **01** | Retained check daemon / IPC service | **DEFER IPC** | Fix in-process 695/624 ms floor first (§4.4); defer IPC until post-Stable-Tuples release. |
| **02** | Retained session / incremental invalidation parity | **KEEP + HARDEN** | Retain closure reuse; eliminate double parse (§4.4); add `StaticValueStore` slice canonicality & static-constant fan-in parity tests (§4.5). |
| **03** | `NativeCheckingContextCache` scoped native dispatch | **KEEP** | Merge `for_semantic_phase` + `new_with_scoped_native_dispatch`; verify scan-vs-indexed Control B. |
| **04** | Compiler-only dependency check artifacts | **REDESIGN** | Replace raw env-var with typed `PackageProductDemand` lattice (`CompilerOnly ⊑ FullExecutable`); keep `FullExecutable` CLI default (§4.3). |
| **05** | `portable_decode::decode` + borrowed semantic staging | **KEEP** | Merge `portable_decode.rs` + `&self` staging; re-verify bounded 256 MiB cache & V69/V45 compatibility. |
| **06** | `contribution_delta_for_modules` incremental delta | **KEEP + HARDEN** | Merge delta tracking + validate against canonical `StaticValueStore` static-constant invalidation (§4.5). |
| **07** | Observed-producer body worklist reordering | **HOLD** | Keep attempt-attribution tags in `db/query.rs`; re-measure after `074db0100`; ship reordering ONLY if retry share > 15%. |
| **08** | Canonical source callable body index | **KEEP** | Merge in `session.rs`; verify `source_callable_index_matches`. |
| **09** | Bounded 8192-slot structural evidence index | **KEEP** | Merge in `telos-compiler-artifact/src/query.rs`; verify `indexed_structural_evidence`. |
| **10** | Parallel per-callable body checking | **CUT** | Cut from Stable Tuples closure (nondeterminism risk in `TypeStore` relocation & dependency observation). |
| **11** | Flow worklist `GraphSolveResult` & edge retraction | **KEEP** | Merge verbatim in `checker/flow/worklist.rs`; verify `worklist` unit tests. |
| **12** | Concurrent dependency checks | **PARTIAL KEEP** | Keep workspace `library_prerequisites` in `archon/src/scheduler.rs`; defer standalone concurrent deps. |
| **13** | Digest & validation reuse | **KEEP** | Wire-format-neutral; verify zero byte diff on Control B. |
| **14** | `V2Ordered` & `invocation_signature` (T1) / Scope-independent skip (T2) | **KEEP T1 / CUT T2** | Keep T1 binary-search validation (`world.rs`, 2.67× speedup); cut T2 scope-escalation skip. |
| **15** | Cold-path check plumbing & metadata indexing | **KEEP** | Merge cleanly; verify Control B byte-identity. |
| **16** | Split compiler-only `universe.telosc` | **CUT** | Reject dual-Universe distribution; resident sessions supersede split artifacts. |
| **17** | Zero-copy mmap byte-backed Universe | **CUT** | Reject new binary layout / attestation complexity; single `.telosc` container stands. |
| **18** | `ResidentToolchain` + `AdmittedPackage::framework` | **KEEP + FIX** | Fix double 43 MiB `universe.telosc` scan via stat-witness (§4.4). |
| **19** | `CheckClosure::resume` stability & rollback | **KEEP + FIX** | Replace second full AST parse with raw byte-inventory BLAKE3 stability check (§4.4). |
| **20** | `publish_recorded_product_ready` & recorded-edge journal | **KEEP + HARDEN** | Merge in `db/mod.rs` & `db/query.rs`; extend tests to static Tuple slices & fan-in invalidation (§4.5). |
| **21** | Zero-bootstrap `RuntimeIntrinsicRegistry` | **REDESIGN** | Kill manual byte pins & `== 51`; adopt artifact-authenticated `Arc<RuntimeIntrinsicRegistry>` + dynamic bijection + Phase 3 Tuple wrapper removal (§4.1). |
| **22** | Pool 0 lazy callable index (`typing/loader.rs`) | **KEEP** | Verify post-G6 `Tuple*Descriptor` indexing and post-V69 rebuild. |
| **23** | Lazy `BindingOccurrenceIndex` + ordinal replay | **KEEP** | Graft onto `semantic_lowering.rs` formal-binding loop; verify `optimization_binding_join_preserves_order_and_empty_inputs`. |
| **24** | VM-local Universe binding materialization (`materialize.rs`) | **KEEP** | Verify `optimization_universe_binding_identity_is_vm_local_and_gc_safe`. |
| **25** | Metadata / type-root indexing (`TELOS_PERF_SCAN_*`) | **KEEP** | Validate scan vs indexed parity in Control B. |
| **26** | Dead `resolve_type_*` cleanup | **KEEP** | Drop unused imports in `session.rs` cleanly. |
| **27** | Checked-body roundtrip probe (`checked_body_roundtrip.rs`) | **PERMANENT FIX** | Relocate `DataSemanticTable` into `receiving`, remove `Option` shim, gate in CI under `--features perf-observability` (§4.2). |
| **28** | Empty `formal_bindings` fast skip | **KEEP** | Graft alongside Ticket 23 in `semantic_lowering.rs`. |
| **IDE `074db0100`** | Declaration-product contract reuse | **KEEP** | Merge across `telos-modules`, `telos-semantic`, `telos-observability`, `tools/telos-vscode`; verify LSP p95 ≤ 100 ms & Ecom fan-out drop. |

---

### 4.2 Ticket 21 Redesign: Zero-Rot Authenticated Intrinsic Registry & Two-Phase Tuple Wrapper Lifecycle

**Root Cause Diagnosed on Live Tree**:
In [runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs#L390-L580), hardcoded `VERIFIED_REGISTRY_SOURCE`, `VERIFIED_REGISTRY_CATALOG`, and `registry.by_callable.len() == 51` silently fail whenever `packages/universe` or `telos-native-surface/src/generated.rs` changes (already rotted to 53 entries post-`c18bdab7e`), dropping every invocation onto the 1.0–1.3 s `semantic-baseline` path. Furthermore, `runtime_intrinsic_wrapper_target` (`L163–172`) uses `.find(|(key, _)| *owner == universe_declaration(*key))`, which silently breaks if a single `UniverseKey` maps to more than one wrapper operation!

#### 4.2.1 Zero-Rot Authenticated Registry Design (Land in Phase 1)
1. Replace `VERIFIED_ARTIFACT_SCOPE: Cell<bool>` with a thread-local `RefCell<Option<Arc<RuntimeIntrinsicRegistry>>>` leased from `LoadedUniverseArtifact` (constructed once during artifact validation in `< 0.5 ms`, strictly AFTER verifying `compatibility.native_catalog_fingerprint == telos_native_surface::catalog_fingerprint().0`).
2. Compute expected intrinsic cardinality dynamically: `expected_catalog_intrinsic_count(&NATIVE_SURFACE_CATALOG)`. Require exact 1:1 bijection across `by_native_key` and `by_callable` with zero duplicates and `expected > 0`.
3. Retain `&'static Self` compatibility for `RuntimeIntrinsicRegistry::canonical()` via a small bounded process-local cache (`OnceLock<Mutex<HashMap<(ArtifactDigest, [u8; 16]), &'static RuntimeIntrinsicRegistry>>>`, capped at ≤ 4 distinct Universe digests, 1 entry in production) while migrating internal callers to `with_canonical`.
4. For unscoped source-only runs, eliminate hardcoded `VERIFIED_REGISTRY_SOURCE` / `VERIFIED_REGISTRY_CATALOG` pins: verify `embedded_source_digest() == provider.source_digest()` AND confirm typed-arm ordinals (`Number` `Int`/`Float` arms) via a fast single-file parse of `packages/universe/src/number.telos` (~1 ms vs 1,300 ms full semantic bootstrap).

```rust
// telos-semantic/src/runtime_intrinsic.rs

thread_local! {
    static ARTIFACT_INTRINSIC_SCOPE: std::cell::RefCell<Option<Arc<RuntimeIntrinsicRegistry>>> =
        const { std::cell::RefCell::new(None) };
}

#[derive(Clone, Debug)]
pub struct VerifiedArtifactIntrinsicAuthority {
    source_digest: telos_compiler_artifact::digest::ArtifactDigest,
    catalog_fingerprint: [u8; 16],
    registry: Arc<RuntimeIntrinsicRegistry>,
}

pub struct VerifiedArtifactIntrinsicScope {
    previous: Option<Arc<RuntimeIntrinsicRegistry>>,
    _thread_bound: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl Drop for VerifiedArtifactIntrinsicScope {
    fn drop(&mut self) {
        ARTIFACT_INTRINSIC_SCOPE.with_borrow_mut(|slot| *slot = self.previous.take());
    }
}

impl VerifiedArtifactIntrinsicAuthority {
    /// Masks any enclosing receipt when `authority` is `None`.
    pub fn scope(authority: Option<Self>) -> VerifiedArtifactIntrinsicScope {
        let next = authority.map(|auth| auth.registry);
        let previous = ARTIFACT_INTRINSIC_SCOPE.with_borrow_mut(|slot| std::mem::replace(slot, next));
        VerifiedArtifactIntrinsicScope {
            previous,
            _thread_bound: std::marker::PhantomData,
        }
    }
}

impl RuntimeIntrinsicRegistry {
    /// Dynamic expected cardinality — never hardcode `51` or `53`.
    pub fn expected_catalog_intrinsic_count(catalog: &NativeSurfaceCatalog) -> usize {
        catalog.iter().filter(|record| record.runtime_intrinsic().is_some()).count()
    }

    /// Strict checked constructor requiring exact 1:1 bijection against `NATIVE_SURFACE_CATALOG`.
    pub fn from_catalog_and_signatures_checked(
        catalog: &NativeSurfaceCatalog,
        signatures: &CallableSignatureTable,
        expected_count: usize,
    ) -> Option<Self> {
        if expected_count == 0 {
            return None;
        }
        let mut by_callable = BTreeMap::new();
        let mut by_native_key = BTreeMap::new();
        for record in catalog.iter() {
            let Some(operation) = record.runtime_intrinsic() else { continue };
            let key = record.surface.key;
            let (supported_shapes, domain_representation) = runtime_intrinsic_shape_spec(operation, key)?;
            let binding = RuntimeIntrinsicBinding {
                operation,
                native_key: Some(key),
                supported_shapes,
                domain_representation,
            };
            if by_native_key.insert(key, binding).is_some() {
                return None;
            }
            let owner = CallableOwnerId::Declaration(universe_declaration(key.owner));
            let expected_native_id = record.id();
            let mut matched_for_key = 0usize;
            for (callable, signature) in signatures.iter_owner(&owner) {
                if signature.native_id == Some(expected_native_id) {
                    if by_callable.insert(callable.clone(), binding).is_some() {
                        return None;
                    }
                    matched_for_key += 1;
                }
            }
            if matched_for_key != 1 {
                return None;
            }
        }
        (by_native_key.len() == expected_count && by_callable.len() == expected_count)
            .then_some(Self { by_callable, by_native_key })
    }

    /// Authenticate a loaded canonical Universe image with zero manual byte pins.
    pub fn verified_artifact_authority(
        image: &crate::canonical_image::CanonicalUniverseFormalImage,
    ) -> Option<VerifiedArtifactIntrinsicAuthority> {
        use crate::canonical_image::CanonicalWorldProvenance;
        let CanonicalWorldProvenance::Artifact { source_digest, compatibility } = image.world().provenance() else {
            return None;
        };
        let host_catalog_fp = telos_native_surface::catalog_fingerprint().0;
        if compatibility.source_digest != *source_digest || compatibility.native_catalog_fingerprint != host_catalog_fp {
            return None;
        }
        let expected_count = Self::expected_catalog_intrinsic_count(&NATIVE_SURFACE_CATALOG);
        let registry = Self::from_catalog_and_signatures_checked(
            &NATIVE_SURFACE_CATALOG,
            &image.snapshot().callable_signatures,
            expected_count,
        )?;
        Some(VerifiedArtifactIntrinsicAuthority {
            source_digest: *source_digest,
            catalog_fingerprint: host_catalog_fp,
            registry: Arc::new(registry),
        })
    }

    pub fn with_canonical<R>(f: impl FnOnce(&Self) -> R) -> R {
        if let Some(scoped) = ARTIFACT_INTRINSIC_SCOPE.with_borrow(|slot| slot.clone()) {
            return f(&scoped);
        }
        f(Self::canonical_unscoped())
    }
}
```

#### 4.2.2 Two-Phase Tuple Wrapper Lifecycle (Cross-Domain Adjudication #1)
- **Phase 1 (Pre-Direct-Native Integration Bridge)**:
  `packages/universe/src/tuple.telos` still wraps `rawSize` and `rawPositionalSize` during Phase 1–2. In `wrapper_delegate_binding` (`L89–96`), add `(UniverseKey::Tuple, RuntimeIntrinsicOperation::TuplePositionalSize) => "rawPositionalSize"`, AND fix `runtime_intrinsic_wrapper_target` (`L163–172` and `L307`) to collect all candidate `(owner_key, operation)` pairs for `owner` and match `wrapper_delegate_binding(delegated, owner_key, op)` against the actual `delegated` callable instead of `.find()` on `owner` alone.
- **Phase 3 (Post-Direct-Native Cutover — Permanent Cleanup)**:
  Once sibling direct-native work promotes `Tuple::size`, `positionalSize`, `labeledSize`, `positionals`, `labeled`, and `labelAt(_)` directly to public `native` methods (deleting `rawSize`/`rawPositionalSize`/`rawLabelAt`/`rawPositionals`/`rawLabeled`/`rawSlice`) and adds `RuntimeIntrinsicOperation::TupleAt` (yielding the **5 canonical public Tuple intrinsics**: `TupleSize`, `TuplePositionalSize`, `TupleLabeledSize`, `TupleLabelAt`, `TupleAt`):
  1. **Remove `UniverseKey::Tuple` completely** from `wrapper_delegate_binding` (`L90`), `runtime_intrinsic_wrapper_target` (`L169` and the `expected_owner_key == UniverseKey::Tuple` `TypeData::Tuple(_)` branch at `L278`), and `wrapper_delegate_catalog_projection_matches_canonical_registry` (`L672`).
  2. Bump `WRAPPER_SEMANTIC_NORMALIZATION_VERSION` (`telos-semantic/src/runtime_intrinsic.rs:75`) from `3` to `4` so no stale V3 wrapper certificate claiming a retired `Tuple::raw*` delegate can ever verify against a Phase 3 Universe image.
  3. Update `runtime_intrinsic` unit tests to assert that direct public Tuple intrinsics resolve directly via `RuntimeIntrinsicRegistry::binding_for_callable` (direct intrinsic dispatch, zero wrapper indirection) and that `runtime_intrinsic_wrapper_target` returns `None` for all `Tuple` methods.

---

### 4.3 Permanent Fix for `checked_body_roundtrip.rs` (`E0061` & Zero `None` Shim)

In [checked_body_roundtrip.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/artifact/export/checked_body_roundtrip.rs#L1175-L1236):
1. At **`L1177`** (publishing store): pass `&snapshot.data_semantics`.
2. At **`L1231`** (detached `receiving` store): relocate all `DataDeclarationInfo` rows referenced by `recovered.associated_resolutions` into `receiving` using `&relocation` (`TypeRelocationMap`) before re-exporting:

```rust
fn relocate_probe_data_semantics(
    source_table: &crate::data_semantics::DataSemanticTable,
    recovered: &crate::checker::analysis::CallableAnalysis,
    relocation: &crate::artifact::import::TypeRelocationMap,
) -> Result<crate::data_semantics::DataSemanticTable, ArtifactError> {
    let mut relocated = crate::data_semantics::DataSemanticTable::default();
    for resolution in recovered.associated_resolutions.values() {
        if matches!(
            resolution.kind,
            crate::checker::associated::AssociatedResolutionKind::DataExpansionField { .. }
        ) && let Some(info) = source_table.data_info(&resolution.lookup_owner)
        {
            relocated.insert_relocated_probe_info(info, relocation)?;
        }
    }
    Ok(relocated)
}

// L1231 replacement:
let relocated_data = relocate_probe_data_semantics(&snapshot.data_semantics, &recovered, &relocation)?;
let recovered_base = export_callable_analysis_record(
    callable,
    &recovered,
    &relocated_bindings,
    &relocated_types,
    &receiving,
    &relocated_data,
    limits,
)?;
```
3. Change `export_callable_analysis_record`'s 6th parameter from `Option<&DataSemanticTable>` to non-optional **`&DataSemanticTable`**, eliminating the `None` escape hatch across the codebase.

---

### 4.4 Ticket 04 Redesign: Typed `PackageProductDemand` Lattice

Replace raw `TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS` env-var branching in `archon/src/cli.rs` with a monotone lattice in `telos-core/src/toolchain/plan.rs`:

```rust
/// Monotone artifact demand lattice: `CompilerOnly ⊑ FullExecutable`.
/// A `FullExecutable` artifact always satisfies `CompilerOnly`;
/// a `CompilerOnly` artifact NEVER satisfies `FullExecutable`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
pub enum PackageProductDemand {
    /// Semantic/module/query compiler authority only (no VM boot, no executable capture).
    /// Admitted strictly for opt-in check-only dependency graphs satisfying eligibility invariants.
    CompilerOnly,
    /// Full executable + compiler artifact (mandatory default for builds, runs, tests,
    /// frameworks, and default `archon check` until emission-diagnostic parity certification).
    #[default]
    FullExecutable,
}
```

- **Eligibility & Default Policy**:
  - Default `archon check` resolves `PackageProductDemand::FullExecutable`.
  - Opt-in `--experimental-compiler-only-deps` (or `TELOS_EXPERIMENTAL_COMPILER_ONLY_CHECK_DEPS=1`) selects `PackageProductDemand::CompilerOnly` strictly on dependency nodes where `eligible_for_compiler_only(...)` holds (no framework receipt issuance, no executable attribute publications, no test entrypoints).
  - Promotion to default is blocked on an explicit **Emission-Diagnostic Parity Gate** covering all 9 corpus packages (`testkit`, `hypothesis`, `measure`, `ecom`, etc.) verifying zero divergence in register/bytecode emission errors and initializer effects.

---

### 4.5 Tickets 01 / 02 / 18 / 19: Closing the 695 ms Ecom / 624 ms Measure In-Process Floor

Before designing any daemon/IPC process, eliminate three proven in-process hot-path costs in `archon/src/build/retained.rs` and `telos-core/src/toolchain/execute/retained.rs`:
1. **Double 43 MiB `universe.telosc` Read (`ResidentToolchain::current()`)**:
   - Currently hashes all 43 MiB of `universe.telosc` at request start AND again at request finish (~9.2 ms pure I/O + page-fault overhead on warm cache, far worse cold).
   - **Fix**: Store a `(dev, ino, size, mtime_nsec, blake3_digest)` stat-witness on `ResidentToolchain`. Re-hash full bytes ONLY if `(dev, ino, size, mtime_nsec)` changes OR `--strict-rehash-toolchain` is passed. *(User `.telos` source files remain byte-hashed on equal stat so same-stat overwrite detection stays airtight!)*
2. **Double Full Source Discovery + AST Parse (`CheckClosure::resume`)**:
   - Currently runs `self.root.discover(&self.base)` before `check_sources` AND a second time after `check_sources` (`sources.same_inputs(&current)`), parsing every `.telos` file in the package **twice** per retained edit.
   - **Fix**: Split `discover_raw_bytes()` (directory walk + raw UTF-8 read + BLAKE3 hash per file, ~1–2 ms) from `parse_discovered_sources()`. Perform the post-check stability check purely via `same_raw_inventory(&before_bytes, &after_bytes)` — 0 duplicate AST parses with mathematically identical detection of concurrent edits, same-stat overwrites, and mid-request reverts.
3. **Post-`074db0100` Ecom 272-Checker Fan-Out Audit**:
   - Re-run `standalone_check_` provider attribution after integrating `074db0100` (IDE declaration-product reuse).
   - Inspect top stale `QueryKey`s on a body-only edit in Ecom. If `PublicExport` or `DeclarationSurface` fingerprints still embed body-only source offsets/spans, strip body-only spans from signature/surface fingerprints.
   - Open Ticket 07 producer reordering ONLY if post-`074db0100` attribution shows producer retries still exceed 15% of body-checking time.

---

### 4.6 Tickets 02 / 06 / 20 × Canonical `StaticValueStore` Incremental Parity Contract (Cross-Domain Adjudication #4)

Live inspection of [store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L1257-L1305) confirmed a subtle incremental & artifact parity hazard:
- `StaticValueStore::intern_tuple_slice` previously created `StaticTupleData { backing: data.backing, positional_start: data.positional_start + pos_offset, ... }` and deduplicated `self.tuple_ids` by `(backing, offsets)`.
- Consequently, slicing `(1, 2, 3)[1..3]` produced a **different** `StaticTupleId` and `StaticValueRef` than constructing `(2, 3)` directly — even though both have identical visible lanes and collapse to the **same** `StaticValueRef` after `.telosc` compact visible-only tuple export/import (`STATIC_VALUE_GRAPH_SCHEMA_V5`).
- Under Tickets 02/06/20 retained checking and reverse-journal fan-in invalidation, non-canonical `StaticValueRef` IDs break cold-vs-retained-vs-artifact parity: a static constant derived via tuple slicing could carry a different fingerprint or trigger spurious (or missed!) fan-in invalidation when reloaded from `.telosc` vs evaluated in-process.

**Mandatory Incremental Qualification Requirements (Control D — Static Tuple Slice & Fan-In Parity)**:
1. Verify sibling's canonical `StaticValueStore::intern_tuple_slice` fix guarantees `intern_tuple_slice("(1, 2, 3)", 1..3) == intern_tuple("(2, 3)")` (identical `StaticValueRef` AND identical `compute_static_value_fingerprint`) across positional slices, labeled slices, empty slices (`Unit`), and chained slices (`t[1..4][0..2]`).
2. Add focused regression tests in `telos-semantic/tests/semantic/foundations/static_constants.rs` and `archon/tests/vertical.rs` exercising:
   - **Cold vs Retained vs Artifact Equivalence**: Package A defines `const BASE = (1, 2, 3, a: 10, b: 20)` and `const SLICE = BASE[1..3]` alongside `const LITERAL = (2, 3)`; Package B imports Package A from `.telosc` and evaluates static constants depending on `SLICE == LITERAL` and `SLICE.at(0)`. Verify bit-identical `StaticValueGraphV1` output, identical `StaticValueRef` canonicality, and identical diagnostics across cold build, retained edit, and artifact reload.
   - **Static-Constant Fan-In Invalidation**: Mutate an *unobserved* element of `BASE` (`1 → 99`, outside `1..3`) vs an *observed* element (`2 → 42`, inside `1..3`) in a retained `StandaloneCheck` session (Tickets 02/06/20 + `SuppressedDependency` late-edge SCC reschedule). Verify:
     - Editing the unobserved prefix recomputes `BASE`, yields the *exact same canonical* `SLICE` static value/fingerprint as cold analysis, and preserves downstream parity.
     - Editing the observed slice element invalidates all reverse-journal dependents of `SLICE` deterministically with zero stale cached constants.

---

## 5. Unified Final Wire Schema Evolution & Rollback Contract (`V69` / `V45` / `SV5` / `ABI21`)

### 5.1 Wire Schema & CI Qualification Topology

```mermaid
flowchart LR
    subgraph Freeze["Phases 1-2: Strict Wire Freeze (Zero Churn)"]
        F1["SEMANTIC_WORLD_SCHEMA_V68"]
        F2["STATIC_VALUE_GRAPH_SCHEMA_V4"]
        F3["EXECUTABLE_SCHEMA_V44"]
        F4["PORTABLE_BYTECODE_ABI_V20"]
    end

    subgraph Cutover["Phase 3: Single Atomic Final Cutover"]
        C1["SEMANTIC_WORLD_SCHEMA_V69\nRetire TypeV1::Pack (16), PackFromPacks (17)\nRetire ScopedTypeV1::Pack (9), PackFromPacks (16)\nRetire Tuple::Entries + IntrinsicPack + DynamicRestPack\nDataExpansionField owner: Pack -> Tuple"]
        C2["STATIC_VALUE_GRAPH_SCHEMA_V5\nCompact visible-only static tuples\nRetire StaticValueV1::Pack (14)\nForbid pack_backings / packs on V5+"]
        C3["EXECUTABLE_SCHEMA_V45 +\nPORTABLE_BYTECODE_ABI_V21\nAdd PortableRuntimeIntrinsicOperationV1::TupleAt (48)\nAdd TryGetTupleLabel, VirtualRest*, ReflectTuple* (160+)\nRetire BuildPack (115), BuildStaticPack (114), FinishPack (113)\nHARD REJECT Bytecode::ObserveSite in serializer & validator"]
        C4["Single Rebuild:\nartifacts/universe.telosc\nWRAPPER_SEMANTIC_NORMALIZATION_VERSION = 4\nZero-Rot Ticket 21 Auto-Admits"]
    end

    subgraph CI["Four-Lane CI & Release Qualification"]
        L1["Lane 1: Default Observer-Off\nZero hot-path counters\nWall-clock benchmarks + Miri + Clippy"]
        L2["Lane 2: --features runtime-counters\nP01-P13 Witness Suite\n(metadata_element_reifications, virtual_rest_elisions)"]
        L3["Lane 3: --features perf-observability\nchecked_body_roundtrip + Control B\n0 semantic-baseline fallbacks"]
        L4["Lane 4: Spec & Expectations Gate\n4-Crate TelosDoc Expectations\nvalidate_release_gate.py + validate_registry.py\nVS Code E2E"]
    end

    Freeze --> Cutover
    C1 --> C4
    C2 --> C4
    C3 --> C4
    C4 --> CI
```

### 5.2 Phase 1–2 Schema Freeze Invariant
During Phase 1 (branch merge) and Phase 2 (in-process latency floor + Ticket 04 lattice), **DO NOT bump any schema or ABI constant**:
- `SEMANTIC_WORLD_SCHEMA_CURRENT = SEMANTIC_WORLD_SCHEMA_V68` ([world.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/semantic/world.rs#L6529))
- `STATIC_VALUE_GRAPH_SCHEMA_V4` ([static_value.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/semantic/static_value.rs#L18))
- `EXECUTABLE_SCHEMA_CURRENT = EXECUTABLE_SCHEMA_V44` ([mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/executable/mod.rs#L114))
- `PORTABLE_BYTECODE_ABI_V20` ([mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/executable/mod.rs#L155))

All `perf/compiler-optimization` features (`V2Ordered`, `portable_decode`, Ticket 09 bounded evidence index, Ticket 13 digest reuse, Ticket 18/19 retained closures, IDE `074db0100`) are **100% wire-format-neutral**.

### 5.3 Phase 3 Single Atomic Final Wire Cutover Specification (Cross-Domain Adjudication #2)
Coordinate ALL sibling wire changes into **one single schema cutover** immediately after sibling direct-native, Pack-retirement, compact static-tuple, and verified-opcode patches land:

#### A. `STATIC_VALUE_GRAPH_SCHEMA_V5` ([static_value.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/semantic/static_value.rs))
- **Compact visible-only static tuples**: Encode canonical visible tuple elements + `tuple_lanes` directly without backing-slice indirection; preserve `StaticTupleLaneRowsV1` pre-V58 world compat (`86ad2f6a4`).
- **Retired Pack wire forms**:
  - `StaticValueV1::Pack` (tag `14`) and non-empty `StaticValueGraphV1::{pack_backings, packs}` are **forbidden** when encoding `V5` and **rejected** by `StaticValueGraphV1::decode` / `validate_inner` whenever `schema >= STATIC_VALUE_GRAPH_SCHEMA_V5`.
  - Keep `V1..=V4` decoders intact with dense tags unchanged (`14` is NEVER reused!) so legacy fixture decoding never corrupts reader offsets.

#### B. `SEMANTIC_WORLD_SCHEMA_V69` ([world.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/semantic/world.rs), [type_store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/semantic/type_store.rs), `aggregates.rs`, `presentation.rs`)
- **Retired Pack & `Tuple::Entries` forms (forbidden in V69+ encoders; rejected by validator on `schema >= V69`)**:
  - `TypeV1::Pack` (tag `16`) and `TypeV1::PackFromPacks` (tag `17`).
  - `ScopedTypeV1::Pack` (tag `9`) and `ScopedTypeV1::PackFromPacks` (tag `16`).
  - Retired `Tuple::Entries` type-member projection rows, `aggregates.rs` `IntrinsicPack` / `Pack`, and `presentation.rs` `DynamicRestPack`.
  - Embedded `StaticValueGraphV1` inside `V69` worlds MUST satisfy `STATIC_VALUE_GRAPH_SCHEMA_V5` constraints (zero `StaticValueV1::Pack` values, zero `pack_backings`/`packs`).
- **`DataExpansionField` Owner Migration** (`export.rs:3467` & `world.rs`):
  - On `schema >= V69`, require `StructuralDomainUniverseIds::canonical().tuple` (`"Tuple"`); accept legacy `"Pack"` owner strictly when `schema < V69`.
- **Legacy Decode Preservation (`V8..=V68`)**:
  - Retain all dense discriminant tags (`16`, `17`, `9`, `14`) strictly un-reassigned so legacy V8..V68 compatibility fixtures decode deterministically or return structured `UnsupportedLegacyPackSurface` diagnostics.

#### C. `EXECUTABLE_SCHEMA_V45` + `PORTABLE_BYTECODE_ABI_V21` ([mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/executable/mod.rs), [image.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/executable/image.rs#L676-L723), [semantic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/executable/semantic.rs#L1066-L1076), [instruction.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/executable/instruction.rs#L515-L585))
- **Strict ABI Pairing (`image.rs:validate_structure_inner`)**:
  - Add `super::EXECUTABLE_SCHEMA_V45 => self.compatibility.portable_bytecode_abi == super::PORTABLE_BYTECODE_ABI_V21`.
  - Reject any `V45` feature framed as `<= V44` (downgrade rejection) AND any retired `Pack` instruction framed as `V45` (upgrade rejection).
- **`PortableRuntimeIntrinsicOperationV1::TupleAt` (tag `48`)**:
  - Append `48 => TupleAt` right after `47 => TupleLabelAt` in `telos-compiler-artifact/src/executable/semantic.rs`, completing the 5 canonical public Tuple intrinsics (`38 TupleSize`, `45 TuplePositionalSize`, `46 TupleLabeledSize`, `47 TupleLabelAt`, `48 TupleAt`).
  - Reject tag `48` whenever `executable_schema < EXECUTABLE_SCHEMA_V45`.
- **Retired Pack Opcodes**:
  - `FinishPack` (tag `113`), `BuildStaticPack` (tag `114`), `BuildPack` (tag `115`) are **forbidden in `EXECUTABLE_SCHEMA_V45` / `PORTABLE_BYTECODE_ABI_V21` encoders and validators** (`telos-core/src/artifact/validate.rs` + `telos-compiler-artifact/src/executable/image.rs`). Keep tags `113..=115` reserved (never reused!) for `<= V44` / `<= ABI20` legacy fixture readers.
- **New Verified Tuple/Virtual-Rest/Reflection Opcodes (`PORTABLE_BYTECODE_ABI_V21`, tags `160+`)**:
  - Allocate dense sequential tags starting at **`160`** (immediately after existing max tag `159 => GetTupleSlot`) for sibling verified opcodes: `TryGetTupleLabel`, `VirtualRest*` family, `ReflectTupleCount`, `ReflectTupleLookup`.
  - Register every new opcode in `OPCODE_MANIFEST_V1` (compile-time tag-uniqueness `const` assertion at `instruction.rs:575` + `every_portable_opcode_variant_round_trips_and_matches_the_manifest` test) with explicit operand domain validation, relocation checks, and `>= EXECUTABLE_SCHEMA_V45` / `>= PORTABLE_BYTECODE_ABI_V21` gating.
- **HARD REJECTION of Test-Only `Bytecode::ObserveSite`**:
  - `Bytecode::ObserveSite` is a **test-only in-memory instrumentation opcode** and MUST **NEVER** enter a `.telosc` file.
  - Enforce defense-in-depth at three boundaries:
    1. **Wire Type Absence**: `PortableInstructionV1` has **NO** `ObserveSite` variant and reserves no wire tag for it.
    2. **Serializer Hard Error (`telos-core/src/artifact/instruction.rs`)**: `Bytecode::ObserveSite { .. } => return Err(ArtifactError::invalid("test-only Bytecode::ObserveSite cannot be serialized into a portable .telosc image"))` — never silently strip, convert to `Nop`, or `unreachable!()` panic.
    3. **Validator & Codec Test**: Add explicit negative tests proving (a) serializing a prototype containing `Bytecode::ObserveSite` returns an explicit `Err` with untouched transactional state, and (b) any unknown/forged opcode tag in `.telosc` decoding fails with `AllocationBudget::requested()` preserved!

### 5.4 Transactional Validation, Single Universe Rebuild, & Rollback Contract
- **Transactional `AllocationBudget` Invariant**: Every negative rejection path (V69/V45 downgrade, retired Pack tag on V69/V45, `TupleAt` on `<= V44`, `ObserveSite` serialization error, unknown opcode tag, malformed `StaticValueGraphV1` V5) MUST leave `budget.requested()` unchanged on error rollback.
- **Single Canonical `artifacts/universe.telosc` Rebuild**: Rebuild `artifacts/universe.telosc` **once** at Phase 3 completion, commit it alongside the V69/V45/SV5/ABI21 cutover, and prove strict source-denied reload (`TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1`) plus zero Ticket 21 `semantic-baseline` fallbacks.
- **Rollback Contract**: Because Phases 1–2 remain frozen on `V68`/`V44` and Phase 3 is isolated to a single atomic schema-cutover commit set on the integration branch, if Exit Gate G3 fails on any hostile-wire, downgrade, or source-denied reload check, the branch reverts cleanly to the Phase 2 checkpoint (frozen `V68`/`V44` with all `perf` wins intact) without touching any prior commits or corrupting `artifacts/universe.telosc`.

---

## 6. CI Hygiene Repairs, Four-Lane Feature Matrix, & Broad-Suite Triage

### 6.1 Exact Surgical Repairs for All 4 Pre-Existing CI Blockers

1. **[telos-native-surface/src/lib.rs:570](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-native-surface/src/lib.rs#L568-L574)** — `clippy::op_ref`:
   ```diff
   - if !matches!(record.returns(), TypeExprSpec::Applied { origin, arguments } if **origin == TypeExprSpec::Universe(UniverseKey::Option) && *arguments == &[TypeExprSpec::Universe(UniverseKey::Int)])
   + if !matches!(record.returns(), TypeExprSpec::Applied { origin, arguments } if **origin == TypeExprSpec::Universe(UniverseKey::Option) && *arguments == [TypeExprSpec::Universe(UniverseKey::Int)])
   ```
2. **[telos-ast/src/lexer.rs:372](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-ast/src/lexer.rs#L370-L401)** — `clippy::bind_instead_of_map`:
   ```diff
   - let res = self.scan_number_body(start).and_then(|token| {
   + let res = self.scan_number_body(start).map(|token| {
        ...
        if suffix.is_empty() {
   -        return Ok(token);
   +        return token;
        }
        ...
   -    Ok(match axis {
   +    match axis {
            Some(axis) => Token::Imaginary { coefficient, axis },
            None => Token::NumericSuffix { coefficient, suffix: suffix.to_string() },
   -    })
   +    }
     });
   ```
3. **[telos-ast/src/ast.rs:28](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-ast/src/ast.rs#L27-L81)** — `clippy::large_enum_variant` (Honest Boxing Fix):
   - Box heavy declaration payloads inside `Statement`:
     - `Class(Box<ClassDef>)`
     - `Data(Box<AlgebraicDef>)`
     - `Trait(Box<TraitDef>)`
     - `Protocol(Box<ProtocolDef>)`
     - `Impl(Box<ImplDef>)`
     - `TypeDefinition(Box<TypeDefinitionDef>)`
     - `TypeAlias(Box<TypeDefinitionDef>)`
     - `Function(Box<FunctionDef>)`
   - Update pattern matches across `telos-ast`, `telos-semantic`, `telos-core`, `telos-lsp`, `telos-doc` (mechanical deref/ref binding; zero behavioral change). Cuts `size_of::<Statement>()` by ~3–4× and verifies cleanly under `cargo +nightly-2026-07-10 miri test -p telos-ast --lib`.
4. **`telos-semantic/tests/semantic/foundations/static_constants.rs`** — `rustfmt`:
   - Run `cargo +nightly-2026-07-10 fmt -- telos-semantic/tests/semantic/foundations/static_constants.rs` after merging `perf`'s late-producer test and §4.6 static Tuple slice tests.

### 6.2 Four-Lane CI Feature Matrix (Cross-Domain Adjudication #3)

Update [ci.yml](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/.github/workflows/ci.yml) and local certification scripts so all four build configurations are enforced independently without polluting release timings:

| CI Lane | Cargo Flags / Tooling | Enforced Invariants |
|---|---|---|
| **Lane 1: Default Observer-Off Release & Workspace** | `--workspace --all-targets` (no `runtime-counters`, no `perf-observability`), `fmt`, `clippy -- -D warnings`, `miri -p telos-ast --lib` | Zero ungated Tuple hot-path counters in VM dispatch (audit confirms `metadata_element_reifications`, `virtual_rest_elisions`, and slice counters compile out completely under default features). Clean `fmt`, `clippy`, `miri`, and full workspace build/test with `TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_UNIVERSE_SOURCE=embedded`. |
| **Lane 2: Runtime Counter Witness Build** | `-p telos-core -p archon --features runtime-counters` | Compiles cleanly with zero warnings (`clippy ... --features runtime-counters -- -D warnings`) and executes the **P01–P13 runtime witness suite** asserting exact deterministic counter invariants (`metadata_element_reifications == 0` on `.size`, `== 1` on `.at(last)`; `virtual_rest_elisions >= 1` on rest-window `.size`/`.positionalSize`/`.labeledSize`; O(1) `TupleSliceObject` chain allocation counters). **NEVER publish wall-clock timings from this lane.** |
| **Lane 3: Compiler Perf-Observability Build** | `-p telos-semantic -p telos-core -p archon --all-targets --features perf-observability` | Compiles and passes `clippy -- -D warnings` (permanently preventing `checked_body_roundtrip.rs` rot). Runs Control B scan-vs-indexed toggle parity and asserts **0** `RuntimeIntrinsicRegistryInitialize` `semantic-baseline` fallbacks on `artifacts/universe.telosc`. |
| **Lane 4: TelosDoc Expectations, Spec Registry, Release Gate, & IDE** | 4-crate TelosDoc Expectations engine + `validate_release_gate.py` + `python3 docs/spec/lang/typing/tools/validate_registry.py` + VS Code E2E (`tools/telos-vscode`) | Validates all executable TelosDoc expectations across the 4 TelosDoc crates, passes `validate_release_gate.py` and Tuple-native `validate_registry.py`, and passes release `telos-lsp` VS Code extension-host E2E (`074db0100`). |

### 6.3 Disciplined Broad-Suite A/B/C/D Triage Protocol
When running broad suites (`telos-semantic --test semantic`, `telos-core --test core`) against the fresh Phase 3 `artifacts/universe.telosc`, classify every single failure truthfully:
- **Class A (Integration / Merge / Wire Regression)**: Active blocker; fix immediately (**must be 0**).
- **Class B-PackCutover (Stale `Pack`/`PositionalPack`/`raw*` Test Assertions)**: Update to Tuple-native semantics or delete obsolete Pack-era tests (**must be 0**).
- **Class C (Unclear)**: Single bounded causal investigation; reclassify definitively to A/B or D.
- **Class D (Pre-existing Unrelated Baseline — e.g., `numeric.complex`, `universe:random::Generator`, unrelated ADT body grammar)**: Record exact test name, crate, and root cause in a durable `BASELINE_FAILURES.md` manifest. Never weaken assertions, delete unrelated tests, or falsely claim `RELEASE_COMPLETE` while Class D failures exist (report `IMPLEMENTED` + `FOCUSED_TESTED` / `BASELINE_BLOCKED` truthfully per `AGENTS.md`).

---

## 7. G8 Normative Documentation & TDR Registry Reconciliation

1. **Fix TDR Registry Split (`TDR-0110`)**:
   - Place canonical `0110-class-subclassability-is-opt-in.md` at `docs/decisions/accepted/0110-class-subclassability-is-opt-in.md` (repairing broken link at [docs/decisions/README.md:128](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/decisions/README.md#L128)).
   - Replace/retire the split duplicate at `docs/spec/decisions/0001-class-subclassability-is-opt-in.md` with an explicit forwarding header pointing to `docs/decisions/accepted/0110-class-subclassability-is-opt-in.md` and `docs/spec/lang/objects/classes.md`.
2. **Ratify `TDR-0111`**:
   - Create `docs/decisions/accepted/0111-stable-tuples-pack-retirement-and-intrinsic-authority.md` and register it in `docs/decisions/README.md`.
   - Normatively record: Stable Tuples unification (`Tuple<> ≡ Unit ≡ ()`), public `Pack` retirement, direct public Tuple natives (`size`, `positionalSize`, `labeledSize`, `positionals`, `labeled`, `labelAt(_)`, `at(_)`) + 5 canonical public Tuple intrinsics (`TupleSize`, `TuplePositionalSize`, `TupleLabeledSize`, `TupleLabelAt`, `TupleAt`), `TupleSliceObject`/`MetadataTupleObject` carriers, virtual rest elision, compact canonical `StaticValueStore` visible-only tuple wire representation (`SV5`), zero-pin authenticated intrinsic registry authority (Ticket 21), and `.telosc` hard rejection of test-only `Bytecode::ObserveSite`.
   - Append concise supersession/amendment cross-links to `TDR-0081`, `TDR-0090`, `TDR-0095`, `TDR-0108`, and `TDR-0109`.
3. **Update [validate_registry.py](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/spec/lang/typing/tools/validate_registry.py#L131-L139)**:
   - Replace L131–134 (`Closure *rest -> positional Pack` and `Pack() != Unit` in `arguments.md` and `closures.md`) with Tuple-native rest capture assertions and `Tuple<> == Unit` consistency checks.
   - Update L136–140 (`domains`: `PositionalPack<Type>` / `CompletePack<Type>`) to match the migrated Tuple-native variadic lane domain terms in `docs/spec/lang/typing/type-level-domains.md`.
4. **Migrate All 24 `Pack`-Referencing Normative Spec Files**:
   - **Wave 1 (High Density — 10 files)**: `docs/spec/lang/callables/arguments.md` (51), `docs/spec/universe/README.md` (11), `docs/spec/lang/reflection/structural.md` (9), `docs/spec/lang/typing/type-level-domains.md` (9), `docs/spec/lang/product/recognized-products.md` (8), `docs/spec/lang/product/composition.md` (7), `docs/spec/lang/callables/closures.md` (5), `docs/spec/lang/typing/generic-constraints.md` (5), `docs/spec/lang/dispatch/typed-dispatch.md` (4), `docs/spec/lang/typing/static-evaluation.md` (4).
   - **Wave 2 (Low Density — 14 files, 1–3 refs each)**: `class-tower.md`, `type-members.md`, `callable-reflection.md`, `representation.md`, `route-sets.md`, `typed-callables.md`, `classes.md`, `ellipsis.md`, `source-declarations.md`, `product/README.md`, `authority.md`, `runtime-typing.md`, `collection-families.md`, plus any residual cross-links detected by `rg '\bPack\b' docs/spec/lang/ docs/spec/universe/`.
   - **Exit Check**: `rg '\bPack\b' docs/spec/lang/ docs/spec/universe/` returns **0** normative public-surface `Pack` occurrences (only explicitly tagged historical supersession callouts allowed), `python3 docs/spec/lang/typing/tools/validate_registry.py` passes, and every link in `docs/decisions/README.md` resolves on disk.

---

## 8. Dependency-Ordered Execution Phases & Hard Exit Gates

### Phase 0 — Pre-Merge Hygiene & Baseline Snapshot
- Branch `feat/stable-tuples-perf-integration` from `feat/const-data` (`d839d843e`).
- Land surgical Clippy fixes for `telos-native-surface/src/lib.rs:570` and `telos-ast/src/lexer.rs:372`.
- Record exact pre-merge baseline counts for `telos-compiler-artifact`, `telos-semantic` (`stable_tuple`, `tuple_slice`, `tuple_projection`), and `telos-core` (`stable_tuple_g4..g7`).
- **Gate G0**: Zero focused Stable Tuples regressions; `telos-native-surface` and `telos-ast::lexer` clippy-clean.

### Phase 1 — Core Merge of `perf/compiler-optimization` at Frozen Schema `V68`/`V44`
- Merge/cherry-pick `db20a0a21` + `074db0100` (pruning 180k-line duplicate JSON dumps) using the §3 35-file conflict matrix.
- Land §4.2.1 Zero-Rot Ticket 21 registry + Phase 1 multi-op wrapper bridge (`TupleSize` + `TuplePositionalSize`).
- Land §4.3 permanent `checked_body_roundtrip.rs` fix (zero `None` shim).
- Format touched files (`static_constants.rs` included) and run all 5 Tier-3 logical audits (§3.3).
- **Gate G1**:
  - `cargo +nightly-2026-07-10 clippy -p telos-semantic -p telos-core -p archon --all-targets --features perf-observability -- -D warnings`: **0 warnings, 0 errors**.
  - `telos-compiler-artifact` (208+ tests incl. pre-V58 compat, V43/V44 downgrade, Ticket 09/14): **100% PASS**.
  - `telos-semantic` (`runtime_intrinsic` asserting 53-entry bijection & 0 `semantic-baseline` fallback, `stable_tuple`, `tuple_slice`, `tuple_projection`, `worklist`, `inferred_receiver_exposes_a_late_static_producer_before_evaluation`, `reverse_journal_fan_in`, `source_callable_index_matches`, `scoped_native_dispatch`): **100% PASS**.
  - `telos-core` (`TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1` on `stable_tuple_g4..g7`, `optimization_binding_join_*`, `optimization_pool_callable_index_*`, `optimization_universe_binding_identity_*`, `portable_decode`): **100% PASS**.
  - `telos-modules` (37+ tests) and `archon` (`vertical` retained/stability/cancellation/rollback/receipt tests): **100% PASS**.

### Phase 2 — Ticket 04 Lattice, In-Process Retained-Edit Floor, & Incremental Static-Slice Parity
- Implement §4.4 typed `PackageProductDemand` lattice (`FullExecutable` default).
- Eliminate double 43 MiB `universe.telosc` scan (`ResidentToolchain` stat-witness) and double parse (`CheckClosure::resume` byte-inventory stability check) (§4.5).
- Run post-`074db0100` Ecom/Measure `standalone_check_` attribution; eliminate body-only fingerprint leaks; evaluate Ticket 07 gate (> 15% producer retry threshold).
- Add §4.6 `StaticValueStore` slice-canonicality & fan-in invalidation tests (staged to assert strict canonicality once sibling `StaticValueStore` fix lands, or verified immediately if already landed).
- **Gate G2**: Control A differential parity 100% green; Ecom retained later-edit median ≤ 350 ms hard floor (≤ 200 ms stretch); Measure ≤ 150 ms hard floor (≤ 80 ms stretch).

### Phase 3 — Single Coherent Final Wire Cutover (`V69` / `V45` / `SV5` / `ABI21`)
*(Executed immediately after sibling direct public Tuple natives, Pack retirement, canonical `StaticValueStore`, verified Tuple/VirtualRest/ReflectTuple opcodes, and `runtime-counters` consolidation land on top of Phase 2.)*
- Execute §5.3 atomic cutover across `STATIC_VALUE_GRAPH_SCHEMA_V5`, `SEMANTIC_WORLD_SCHEMA_V69`, `EXECUTABLE_SCHEMA_V45`, and `PORTABLE_BYTECODE_ABI_V21` (including `TupleAt` tag `48`, opcodes `160+`, retired Pack tags/opcodes forbidden on new schemas, and hard `.telosc` rejection of `Bytecode::ObserveSite`).
- Execute §4.2.2 Phase 3 cleanup: delete `UniverseKey::Tuple` completely from `wrapper_delegate_binding` / `runtime_intrinsic_wrapper_target` and bump `WRAPPER_SEMANTIC_NORMALIZATION_VERSION` to `4`.
- Rebuild `artifacts/universe.telosc` **once**.
- Verify Ticket 21 automatically admits the new V69/V45 `artifacts/universe.telosc` with zero manual pin edits and zero `semantic-baseline` fallbacks.
- Re-verify Ticket 22 (`typing/loader.rs` Pool 0 index), Ticket 05 (`portable_decode.rs`), and §4.6 Control D (`StaticValueStore` cold-vs-retained-vs-artifact parity).
- **Gate G3**: All V68/V69, V44/V45, SV4/SV5 downgrade/upgrade negative tests, `ObserveSite` hard-rejection tests, transactional `AllocationBudget` rollback tests, Control D static-slice parity tests, and strict source-denied `artifacts/universe.telosc` reload: **100% PASS**.

### Phase 4 — Workspace CI Greening (`ast.rs:28`, 4-Lane CI Matrix) & Broad-Suite A/B/C/D Triage
- Box heavy declaration variants in `telos-ast/src/ast.rs:28` (§6.1) and verify Miri (`telos-ast --lib`).
- Update `.github/workflows/ci.yml` to enforce all 4 feature lanes (§6.2).
- Audit all Tuple counters in `telos-core` to confirm 0 ungated increments outside `#[cfg(feature = "runtime-counters")]`.
- Execute broad-suite A/B/C/D triage (§6.3) and publish `BASELINE_FAILURES.md` if any Class D failures remain.
- **Gate G4**: `fmt`, `clippy` (default + `runtime-counters` + `perf-observability`), `miri`, 4-crate TelosDoc Expectations, and P01–P13 witness suite all **PASS**; **0** Class A or Class B failures across all workspace crates.

### Phase 5 — G8 Normative Documentation & TDR Registry Reconciliation
- Restore `TDR-0110`, ratify `TDR-0111`, update `validate_registry.py`, and migrate all 24 `Pack`-referencing spec files (§7).
- **Gate G5**: `validate_registry.py` **PASS**; `0` normative public-surface `Pack` refs in `docs/spec/lang/` & `docs/spec/universe/`; `0` broken links in `docs/decisions/README.md`.

### Phase 6 — Provenance-Controlled Release Qualification & Sign-Off
- Run full §9 command suite, Controls A/B/C/D, paired 7×2 release benchmarks, memory ceiling verification, `validate_release_gate.py`, and VS Code E2E.
- **Gate G6 (Release Sign-Off)**: All §9.3 latency, noise, memory, and witness gates satisfied and logged in the compact release provenance manifest.

---

## 9. Verification & Provenance-Controlled Release Qualification Protocol

### 9.1 Exact Local & CI Validation Commands
All validation commands clear `RUSTFLAGS` and `RUSTC_WRAPPER` to match [ci.yml](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/.github/workflows/ci.yml):

```sh
# Lane 1: Format, Default Clippy, and AST Miri (observer-off, zero runtime-counters)
cargo +nightly-2026-07-10 fmt --all -- --check
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 clippy --workspace --all-targets -- -D warnings
MIRIFLAGS=-Zmiri-disable-isolation RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 miri test -p telos-ast --lib

# Lane 2: Runtime Counter Witness Build (P01-P13 deterministic counters — NEVER used for wall-clock timings!)
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 clippy -p telos-core -p archon --all-targets --features runtime-counters -- -D warnings
RUSTFLAGS='' RUSTC_WRAPPER='' TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1 RUST_MIN_STACK=33554432 \
  cargo +nightly-2026-07-10 test -p telos-core --features runtime-counters --test core stable_tuple_g

# Lane 3: Perf-Observability Build & Focused Codec/Intrinsic/Incremental Suites
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 clippy -p telos-semantic -p telos-core -p archon --all-targets --features perf-observability -- -D warnings
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-compiler-artifact
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-semantic --lib runtime_intrinsic
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-semantic --lib worklist
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-semantic --lib dependency
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-semantic --test semantic stable_tuple
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-semantic --test semantic tuple_slice
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-semantic --test semantic static_constants
RUSTFLAGS='' RUSTC_WRAPPER='' TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 \
  cargo +nightly-2026-07-10 test -p telos-core --lib portable_decode
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-modules
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p archon --test vertical --features perf-observability -- standalone_check_ --include-ignored --test-threads=1

# Lane 4: TelosDoc Expectations, Normative Registry, Release Gate, & VS Code E2E
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 test -p telos-doc -p telos-doc-site --all-targets
python3 docs/spec/lang/typing/tools/validate_registry.py
python3 validate_release_gate.py
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 build --release -p telos-lsp
PATH="$PWD/target/release:$PATH" npm --prefix tools/telos-vscode test
```
*(Adjust `validate_release_gate.py` path and the additional 2 TelosDoc workspace crate `-p` flags to match the exact paths landed by the sibling TelosDoc Expectations plan.)*

### 9.2 Four Differential Correctness & Determinism Controls (A / B / C / D)
Every release candidate MUST pass all four differential oracles:
- **Control A (Fresh-Cold vs Retained)**: Compare diagnostics (codes, spans, ordering), inferred binding types, and emitted `.telosc` containers across (1) retained `StandaloneCheck` edit → bad edit → revert → broad edit and (2) fresh cold analysis of identical post-edit bytes. **Requirement**: 100% diagnostic & semantic equality; byte-for-byte identical `.telosc` containers.
- **Control B (Scan vs Indexed, `--features perf-observability`)**: Run matched toggle sweeps (`TELOS_PERF_FRESH_NATIVE_DISPATCH=1`, `TELOS_PERF_SCAN_METADATA_CALLABLES=1`, `TELOS_PERF_SCAN_TYPE_ROOTS=1`, `TELOS_PERF_SCAN_BINDING_OCCURRENCES=1`) vs all-indexed default on the Ecom closure (`testkit`, `hypothesis`, `measure`). **Requirement**: Byte-identical `MODULE_WORLD`, `SEMANTIC_WORLD`, `QUERY_IMAGE`, `EXECUTABLE`, `ATTRIBUTES`, and `METADATA` sections; **exactly 0** `RuntimeIntrinsicRegistryInitialize` `semantic-baseline` spans.
- **Control C (Source-Denied Reload + Hostile Wire + `ObserveSite` Rejection)**: Reload every emitted `.telosc` with `TELOS_DENY_SOURCE_BOOTSTRAP=1 TELOS_UNIVERSE_ARTIFACT_STRICT=1` and dependency source trees absent/`chmod 000`. Verify V69/V45/SV5/ABI21 downgrade/upgrade rejections and `ObserveSite` serialization rejections preserve `AllocationBudget::requested()` cleanly.
- **Control D (Canonical `StaticValueStore` Cold vs Retained vs Artifact Slice Parity)**: Verify static Tuple slices (`t[a..b]`, chained slices, empty slices) yield identical `StaticValueRef`, `compute_static_value_fingerprint`, and reverse-journal static-constant fan-in invalidation across cold builds, retained edits, and `.telosc` V5/V69 imports (§4.6).

### 9.3 Provenance-Controlled Release Performance & Memory Benchmark Protocol
- **Strict Binary Separation**:
  - **Wall-clock & RSS measurements**: Observer-OFF, counter-OFF release binaries ONLY (`RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 build --release -p archon --bin archon --example retained_check` and `-p telos-lsp`).
  - **Compiler span attribution**: Separate `--release --features perf-observability` binary (never mixed into wall-time medians).
  - **Runtime Tuple witness counts**: Separate `--features runtime-counters` binary (never mixed into wall-time medians).
- **Provenance Manifest**: Pin git SHA, clean `git status`, binary SHA-256, `artifacts/universe.telosc` SHA-256, host CPU/RAM/OS, and copied workload source-tree SHA-256 in one compact JSON manifest per qualification run.
- **Sampling Design**:
  - **7 alternating pairs** (`A, B, B, A, ...`) across **2 independent sessions** (14 paired samples/arm) for compiler/runtime promotion decisions.
  - **30 samples** for IDE p95 latency (`telos-lsp` stdio harness).
- **Workloads**:
  1. **Ecom**: cold, warm fresh process, full build, check→build, retained unchanged, retained body edit, bad edit, revert.
  2. **Measure**: cold, warm fresh process, retained unchanged, retained body edit.
  3. **IDE LSP**: 1-method edit, 64-sibling edit, `Rational.gcd`, `Semver`, plus full `Ecom`/`Measure` publication.
  4. **Stable Tuples Runtime Micro/Macro** (wall-clock on Lane 1 default release binary; witness counts verified on Lane 2 `--features runtime-counters` binary):
     - `TupleSliceObject` O(1) slicing (depth 1..1000 slice chains without linear copying).
     - `MetadataTupleObject` lazy reification (`metadata_element_reifications == 0` on `.size`, `== 1` on `.at(last)`).
     - Virtual rest elision (`virtual_rest_elisions >= 1` on rest-window `.size`/`.positionalSize`/`.labeledSize` vs baseline heap allocation).
     - Direct public Tuple intrinsics (`TupleSize`, `TuplePositionalSize`, `TupleLabeledSize`, `TupleLabelAt`, `TupleAt`) throughput vs legacy wrapper dispatch.
- **Adoption & No-Regression Gates**:
  - Report **paired median delta, paired MAD, min/max range, user+sys CPU, peak RSS (`/usr/bin/time -l` / `ru_maxrss`), and Lane 2 VM counters**.
  - **Statistical Significance**: Any claimed speedup requires `|paired_median_delta| > 2 × paired_MAD` in **both** independent sessions.
  - **Memory Ceiling**: Peak RSS regression **≤ +5%**, with `portable_decode.rs` retained cache strictly **≤ 256 MiB**.
  - **Zero Regressions**: Zero leaf-package, unchanged-control, or error-path wall regressions exceeding `2 × paired_MAD`.
  - **Target Latency Checkpoints (Observer-Off Release)**:
    - Ecom retained unchanged: **≤ 50 ms** (stretch) / **≤ 110 ms** (hard floor).
    - Ecom retained later edit: **≤ 200 ms** (stretch) / **≤ 350 ms** (hard floor; down from 695 ms).
    - Measure retained later edit: **≤ 80 ms** (stretch) / **≤ 150 ms** (hard floor; down from 624 ms).
    - IDE single-method inferred-type refresh: **≤ 100 ms median** (stretch **≤ 50 ms**).
    - `RuntimeIntrinsicRegistryInitialize` `semantic-baseline` fallbacks on pinned `artifacts/universe.telosc`: **exactly 0**.
