# Master Implementation Plan: Complete Stable Tuples Closure, Branch Integration, Physical Optimization, & G8 Ratification

**Target Repository:** `telos-lang/telos` ([feat/const-data](file:///Users/altunhasanli/telos-lang/.worktrees/const-data) @ `d839d843e` × `perf/compiler-optimization` @ `9cb540c9c`; merge-base `2419e4ca6`)  
**Authority:** Full architectural authority exercised to override, simplify, or redesign existing draft specs (Specs 00–43, Impl-Specs 00–08, Compiler Optimization Tickets 01–28, TelosDoc Expectations `impl-spec/10–14`) wherever live codebase inspection established superior soundness, memory density, cache/CPU efficiency, GC safety, or maintainability.  
**Physical Planning Directory Note:** Per directive, this plan ignores the proposed nested `docs/workflow/plans/language/tuples/implementation/completion/` directory hierarchy and stands as a single self-contained master blueprint synthesized from four specialist architect plans.

---

## 1. Goal Description & Constituent Architect Plans

Stable Tuples has reached `IMPLEMENTED` / `FOCUSED_TESTED` across G1–G7 slices on `feat/const-data`, but direct live-tree inspection confirmed that release completion requires resolving **concrete production soundness, memory, GC, API, integration, and qualification defects** — not merely running tests or updating documentation:

1. **Live Correctness & Memory-Safety Bugs**:
   - **Static Tuple canonical identity refutation**: [store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L170-L185) interns slices by `(backing_id, range)`, causing `(10, 20, 30)[1..3]` and `(20, 30)` to receive distinct `StaticValueId`s (`V1 != V2`). Consequently [relation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1295-L1301) refutes `exact((10, 20, 30)[1..3]) <: exact((20, 30))` and diverges from cross-store/artifact imports.
   - **GC rooting hazard in `MetadataTupleObject` exactness**: [exactness.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/exactness.rs#L203-L229) holds unrooted `lhs_vals: Vec<Value>` across an allocating `materialize_metadata_tuple_all(rhs)` call and eagerly reifies both sides before checking length/label mismatches.
   - **12 broken `MetadataTupleObject` VM paths + unbounded leak + cross-pool bug**: `GetTupleSlot`, `check_structural_product`, `value_matches_static_value_node`, `*`/`**`/`***` expansions, `Function::call(with:)`, `TypeTestAnyOf`, `artifact/capture.rs`, `Value::to_string`, `labelAt`, `rawSlice`, and eager `positionals` all fail or over-materialize on `MetadataTupleObject`; `VM::metadata_sequences` leaks forever with zero GC reclamation; [descriptor_materialize.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/descriptor_materialize.rs#L385-L424) hardcodes `pools().first()` instead of the owning `MetadataPoolId`.
   - **4 live bugs in `try_elide_virtual_rest_count`**: [dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L520-L580) miscomputes `Complete` rest slots when `fixed_labels > 0` (silently returning rest count for a fixed labeled parameter!), conflates `Split` positional/labeled counts and misses the labeled capture slot, matches raw selector strings instead of canonical operation authority, and bypasses checked call/environment boundaries.
   - **4 baseline product-optimizer bugs (O-A01..O-A04)**: double-offset recursion in `build_virtual_shape`, silent `.unwrap_or(0)` type confusion at [expr.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/expr.rs#L1955), `ProductOptimizationMode::Disabled` bypass on `ephemeral_projections`, and unguarded `@Represent` `Data` constructors/children.
   - **Silently rotted intrinsic fast path & broken `perf-observability` build**: [runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs#L390-L580) hardcodes `len() == 51` while post-G7 `generated.rs` has 53 rows (silently falling back to 1.0–1.3 s `semantic-baseline` bootstrap on every unscoped process); [checked_body_roundtrip.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/artifact/export/checked_body_roundtrip.rs#L1177-L1231) fails to compile (`E0061`) under `--features perf-observability`.
2. **Severe Structural Memory & Runtime Waste**:
   - Unboxed `Object::Family(FamilyObject)` (~120 B) in [object.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/object.rs#L198) inflates `size_of::<Object>()` to **128 B** across every heap slot in the VM; unaligned `ProductStorage` (32 B) inflates `TupleObject` to **40 B**.
   - `StaticTupleBacking` stores 16-byte `StaticValueRef` elements instead of 4-byte `StaticValueId`s (4× bloat) plus 20 B per unsliced root.
   - `FinishTuplePack` zips/unzips labeled lanes and re-runs a redundant `HashSet` uniqueness scan; `BuildStaticTuple` pops into a `Vec` and reverses it; `InvokePack` encodes a heap selector `String` only for `invoke_dynamic_selector` to immediately decode it back into `InvocationLayout`; `patterns.rs` emits 25-instruction linear-search loops for labeled Tuple patterns; `VM::metadata_element_reifications` and `VM::virtual_rest_elisions` execute unconditionally in release builds.
3. **Unfinished Mandatory Contracts**:
   - **710 Rust + 555 Telos proper `Pack` references** remain live across 6 crates and 13 packages; `packages/universe/src/tuple.telos` still exposes `Entries`, 8 `raw*` primitives, `[_:default:]`, `get(_:orElse:)`, and `Tuple::doesNotUnderstand`; `TupleLabeledSize` is unwired and `TupleAt` does not exist yet; `MetadataValue::Tuple` silently drops labels on labeled static Tuple attributes.
   - **Branch divergence**: `perf/compiler-optimization` (`db20a0a21` + `074db0100`, 35 overlapping Rust files, 18 with overlapping hunks) must converge cleanly onto `feat/const-data` without regressing V68/V44 semantics.
   - **Qualification & G8 governance**: `telos-doc` / `telos-semantic` / `telos-core` lack the `@expect.*` runner for the 40-file / 505-directive corpus; P01–P13 positive witnesses are incomplete; 4 pre-existing CI blockers (`lib.rs:570`, `lexer.rs:372`, `ast.rs:28`, `static_constants.rs`) block green CI; 28 normative docs + `validate_registry.py` (asserting `Pack() != Unit`) + broken `TDR-0110` link block G8 ratification.

### Constituent Specialist Implementation Plans (Synthesized Here)

This Master Plan synthesizes and adjudicates four standalone, patch-grade specialist plans authored by our four architect subagents:

| # | Specialist Role | Standalone Plan Artifact | Domain Ownership |
| :--- | :--- | :--- | :--- |
| **1** | Semantic & API Architect | [stable_tuples_semantic_api_pack_qualification_plan.md](file:///Users/altunhasanli/.gemini/antigravity/brain/4b85ac01-6f8e-4e7d-bef9-12b8da768daf/stable_tuples_semantic_api_pack_qualification_plan.md) | Final typed Tuple API (Specs 10–13), bit-31 + Mersenne61 static tuples, source-ordered residuals, 4-crate TelosDoc Expectations engine, Spec 40/41/43 & G8 governance |
| **2** | Physical & Optimizer Architect | [stable_tuples_physical_runtime_fusion_optimizer_plan.md](file:///Users/altunhasanli/.gemini/antigravity/brain/d9c73461-f937-4d63-ae28-af346b6a88b1/stable_tuples_physical_runtime_fusion_optimizer_plan.md) | 48 B heap layout, checked views, shape binary search, pinned-stack `ActiveRestWindow`, `SmallLabelSlice`, `MetadataSequenceBacking`, O-A01..O-A04, `CompletedArguments`, P01–P13 harness |
| **3** | Systems & Soundness Architect | [stable_tuples_codebase_soundness_memory_retirement_plan.md](file:///Users/altunhasanli/.gemini/antigravity/brain/7ae08434-80eb-4db9-bfb1-a1190a29d294/stable_tuples_codebase_soundness_memory_retirement_plan.md) | `ProductStorage` 32 B→24 B folding, ABA-safe `uid` weak cache, `TempRootGuard`, all 12 `MetadataTuple` + `exactness.rs` fixes, `TryGetTupleLabel`, 710-Rust/555-Telos Pack deletion census |
| **4** | Integration & Perf Architect | [stable_tuples_integration_perf_schema_release_plan.md](file:///Users/altunhasanli/.gemini/antigravity/brain/a8b48eb6-d259-47c3-a96b-7f495506e7db/stable_tuples_integration_perf_schema_release_plan.md) | 35-file `feat/const-data` × `perf/compiler-optimization` merge matrix, 28-ticket triage, zero-rot Ticket 21, `checked_body_roundtrip` fix, single `V69`/`V45`/`SV5`/`ABI21` cutover, 4-lane CI & benchmarks |

---

## 2. User Review Required

> [!CAUTION]
> **Single Clean-Cut Retirement of Proper `Pack` & Transitional Tuple APIs (Breaking Internal/Ecosystem Change):**
> Rather than maintaining zombie compatibility aliases (`Pack`, `CallSite::Pack`, `Tuple::Entries`, `[_:default:]`, `get(_:orElse:)`, `raw*` Tuple methods, `Tuple::doesNotUnderstand`), this plan deletes them atomically across `packages/universe` and all 12 affected in-repo packages (`weave-composable-api`, `weave`, `telogue`, `attribute-lab`, `testkit`, `cli`, `attributes`, `hypothesis`, `proto`, `typing`, `telos-parser`, `universe`). Historical `.telosc` wire tags remain isolated behind fail-closed `< V69`/`< V45`/`< V5` decoders (`ArtifactError::RetiredPackIdentity`) and are never emitted by new producers. Private kinded lanes (`TypePack`, `LabeledTypePack`, `CompleteTypePack`, `KindData::PackRepr`) and private dynamic argument assembly (`ArgumentBuilderObject`) are preserved.

> [!IMPORTANT]
> **Explicit Architectural Overrides of Draft Specs & Optimization Tickets:**
> 1. **VM Arena De-Bloat (`Object` 128 B → 48 B)**: Overrides Spec 14's suggestion to box `TupleView`; instead keeps `TupleObject` (32 B via `ProductStorage` folding), `TupleSliceObject` (24 B), and `MetadataTupleObject` (16 B) **unboxed inline**, and boxes `Object::Family(Box<FamilyObject>)`.
> 2. **Static Tuple Content-Addressed Backing-Shared Arena + Mandatory Export Compaction**: Overrides Spec 19's inline 4-field `StaticTupleData` and optional shared-backing `.telosc` export. Uses bit-31 `StaticTupleId`, 4-byte `StaticValueId` backings, lazy Mersenne61 rolling-hash visible canonicalization (`slice_id == direct_id`), and mandatory visible-only boundary compaction on `STATIC_VALUE_GRAPH_SCHEMA_V5`.
> 3. **Ticket 21 Zero-Rot Intrinsic Registry**: Deletes hardcoded `VERIFIED_REGISTRY_SOURCE`/`CATALOG` pins and magic `== 51` forever, deriving `Arc<RuntimeIntrinsicRegistry>` directly from `LoadedUniverseArtifact` with dynamic 1:1 catalog bijection validation.
> 4. **Decoupled 4-Crate TelosDoc Expectations Engine**: Overrides `telosdoc-expectations/impl-spec/10–14`'s 20-tranche waterfall so all 40 Stable Tuples fixtures (505 directives) execute immediately on the canonical dotted `@expect.*` engine with artifact-forbidden `Bytecode::ObserveSite(u32)` while Archon `@!test`/`@!mode`/fiber-stdout layers cleanly on top later.
> 5. **Pruned Compiler Optimization Scope**: Cuts Tickets **10** (parallel body checking), **14-T2** (scope-independent wire skip), **16** (split installed Universe), and **17** (mmap byte-backed Universe) from Stable Tuples closure; defers Ticket **01** daemon/IPC until the in-process 695 ms Ecom / 624 ms Measure edit floor is fixed; holds Ticket **07** reordering behind post-`074db0100` retry measurement (> 15% threshold); keeps Ticket **04** (`PackageProductDemand::CompilerOnly`) opt-in until Emission-Diagnostic Parity passes.

> [!WARNING]
> **Coordinated Single Final Wire Schema Cutover & G8 Governance Repair:**
> Wire schemas stay frozen at `V68`/`V44`/`SV4`/`ABI20` throughout the `perf` merge and soundness phases, then advance **once** atomically in Phase 4 to **`TYPE_METADATA_SCHEMA_VERSION = 28` + `STATIC_VALUE_GRAPH_SCHEMA_V5` + `SEMANTIC_WORLD_SCHEMA_V69` + `EXECUTABLE_SCHEMA_V45` + `PORTABLE_BYTECODE_ABI_V21`** + single `artifacts/universe.telosc` rebuild. G8 closure also moves orphan `docs/spec/decisions/0001-class-subclassability-is-opt-in.md` to `docs/decisions/accepted/0110-class-subclassability-is-opt-in.md` (repairing broken link `docs/decisions/README.md:128`) and ratifies **`TDR-0111`** amending 10 existing TDRs.

---

## 3. Open Questions

> [!NOTE]
> All items below have a strongly recommended architectural default already encoded in this plan. Confirm only if you wish to deviate:
> 1. **`PositionalPack<T>` / `LabeledPack<T>` / `CompletePack<T>` source aliases**: Recommended default is **clean deletion** alongside `packages/universe/src/pack.telos`, rewriting all in-repo callers to canonical `(*: T)` / `(**: T)` / `(***: T)` (zero zombie aliases). Prefer retaining deprecated aliases in `tuple.telos` for one release instead?
> 2. **`telos-ast/src/ast.rs:28` (`clippy::large_enum_variant` on `Statement`)**: Recommended default is the **honest structural fix** (boxing heavy declaration variants `ClassDef`, `AlgebraicDef`, `TraitDef`, `ProtocolDef`, `ImplDef`, `TypeDefinitionDef`, `FunctionDef`, shrinking `Vec<Statement>` 3–4× and verified under Miri). Prefer landing a scoped `#[allow(clippy::large_enum_variant)]` first to avoid touching ~300 mechanical match arms during Stable Tuples closure?
> 3. **Backward decoding of legacy `< V69` proper `Pack` `.telosc` files**: Recommended default is **preserve isolated legacy decoders for inspection tests, fail closed at semantic import & executable admission** (`ArtifactError::RetiredPackIdentity`, forcing clean rebuild). Need runtime compatibility translation of pre-V69 Pack artifacts?

---

## 4. Master Architectural Adjudications & Quality/Efficiency Standards

This section resolves every subtle cross-plan divergence among the 4 specialist artifacts into one unified engineering contract.

### 4.1 Cross-Plan Adjudication Ledger

| # | Cross-Plan Tension | Competing Proposals | Final Master Ruling | Verified Impact |
| :--- | :--- | :--- | :--- | :--- |
| **A1** | **`StaticValueStore` Representation & Canonical Identity** | Plan 3: pure `StaticTupleNode` (deletes shared backing; O(k) slice copy). Plans 1 & 2: 4 B `StaticValueId` backings + zero-tax root/view + Mersenne61 rolling-hash visible interner. | **Adopt Plan 1 + Plan 2 Hybrid + Plan 3 Lookup/Budget Fixes:** Bit-31 tagged `StaticTupleId(u32)` (`0` = `StaticTupleBackingId`, `1` = `StaticTupleViewId`) + 4 B `StaticValueId` elements inside `Arc<StaticTupleBacking>` + lazy `OnceLock<Box<TuplePrefixHashes>>` (Mersenne61, built only when sliced and `len > 64`) + unified visible-content interner (`slice_id == direct_id`) + boundary compaction on `.telosc` V5 + zero-alloc `StaticSymbolId` scan in `FinishStaticTupleLookup` + `StaticEvalLimits` charge. | Proves `exact((10,20,30)[1..3]) <: exact((20,30))` in O(1) (`relation.rs:1296`), cuts element storage **4×** (16 B → 4 B), pays **0 B root range tax**, satisfies **P12** (0 child copies on slice, O(1) amortized), and guarantees zero cold-vs-artifact divergence. |
| **A2** | **VM Heap Layout & `ProductStorage` Padding** | Plan 2: box `Object::Family` (`Object <= 48 B`), keep `Tuple`/`TupleSlice`/`MetadataTuple` unboxed. Plan 3: *also* fold `ProductLayoutId` inside `ProductStorageInner`. | **Adopt BOTH:** Box `Object::Family(Box<FamilyObject>)` AND fold `ProductLayoutId` into `ProductStorageInner` (`Inline { layout, len, words: [u64; 2] } | Heap { layout, words: Box<[u64]> }`). | `ProductStorage`: 32 B → **24 B**; `TupleObject`: 40 B → **32 B** (+ 8 B off `DataObject`/`RecordObject`); `TupleSliceObject`: **24 B**; `MetadataTupleObject`: **16 B**; **`size_of::<Object>()`**: 128 B → **48 B** (**2.67× VM-wide heap savings!**). |
| **A3** | **`MetadataTupleObject` Backing, Caching & Parity** | Plan 2: `MetadataSequenceBacking` (`CommittedPoolTypeArgs`, `OwnedDescriptors`, `OwnedRuntime`, `FrozenRouteArms`) + `viewer_module` tracing + GC-weak cache. Plan 3: monotonic `uid: u64` ABA-safety + all 12 parity sites + `TempRootGuard`. | **Adopt Complete Union:** Delete `VM::metadata_sequences`. Embed 16-B `Arc<MetadataSequence>` (`uid: u64`, `pool: MetadataPoolId`, `viewer_module: Option<ObjRef>`, `backing: MetadataSequenceBacking` with all 4 variants). Post-sweep GC-weak `metadata_element_cache` keyed by `(uid, abs_index)` (ABA-safe, zero GC retention). Close all **12 broken ops** + **`exactness.rs:208` GC bug** via `TempRootGuard` + lazy streaming worklist + `ReflectTupleCount`/`ReflectTupleLookup` (0-carrier P10/P11). | Eliminates permanent memory leak, `u32` overflow, `pools().first()` imported-type bug, deep `DescriptorPlan::clone()`, `exactness.rs` use-after-GC hazard, and carrier leakage in `Value::to_string`; delivers true 0-carrier P10 & exact-k P11. |
| **A4** | **Virtual Rest Stack Layout & Dynamic Call Dispatch** | Plan 3 draft used `rotate_left`; Plan 2 & Plan 3 final converged on **Pinned-Stack `[R..S)` `ActiveRestWindow`**; Plan 2 unified 24-B `SmallLabelSlice` across `InvocationLayout`/`ActiveRestWindow`/`DynamicSelectorKey`. | **Adopt Pinned-Stack `ActiveRestWindow` + Unified `SmallLabelSlice` + `DynamicSelectorCache`:** Delete `try_elide_virtual_rest_count`. Layer 1: RIF-certified `Chunk::rest_plan::DirectLeafCount`. Layer 2: pinned-stack `[R..S)` `ActiveRestWindow` (`Option<NonZeroU32>` on `Copy` `CallFrame`, per-fiber `Vec<ActiveRestWindow>` swapped on fiber switch, 5 unwind sites audited), `Vec::extend_from_within` in `VirtualRestForwardDirect`, and unified 24-B `SmallLabelSlice` + bounded `VM::dynamic_selector_cache` (2048 entries) shared by P08 & P09. | Fixes all 4 live `try_elide_virtual_rest_count` bugs; `O(1+F+L)` activation; zero raw pointers; automatic stack GC rooting; **0 bytes/iteration** on loop-repeated forwarding (P08) and zero string encode→decode round-trip on dynamic calls (P09). |
| **A5** | **Labeled Tuple Pattern Matching Opcode** | Plan 1 draft: `TupleFindLabelSlot`. Plans 1 final & 3: `TryGetTupleLabel(u16)`. | **Adopt `Bytecode::TryGetTupleLabel(u16)` (tag `160`):** Uniform stack effect `[tuple] -> [value_or_nil, found_bool]` (`+1`). Replace BOTH 25-opcode loops in `patterns.rs:605–674` & `1121–1174` (leaving `Record` loop at `L763–815` untouched). | Cuts labeled Tuple pattern matching from 25 opcodes + loop + scratch local + second lookup down to **6–7 straight-line instructions**, handles `MetadataTuple`/`Unit` in O(1) with 0 reifications, and unlocks complete `raw*` Tuple deletion. |
| **A6** | **Two-Phase Intrinsic Wrapper Lifecycle & Unified Wire Schema Cutover** | Plan 1/3 jump straight to direct public Tuple natives; Plan 4 merges `perf` first before Pack retirement. | **Frozen `V68`/`V44` Merge → Single Atomic `TM28`/`SV5`/`V69`/`V45`/`ABI21` Cutover:** During Phase 1 merge, land zero-rot Ticket 21 (`Arc<RuntimeIntrinsicRegistry>` on `LoadedUniverseArtifact`, dynamic bijection) and fix `.find()` in `runtime_intrinsic_wrapper_target` for `TupleSize` + `TuplePositionalSize`. In Phase 3/4, promote public Tuple natives + `TupleLabeledSize` + `TupleAt` (tag 48), remove `UniverseKey::Tuple` completely from wrapper certification (`WRAPPER_SEMANTIC_NORMALIZATION_VERSION` `3 → 4`), and cut ONE atomic wire schema bump (`TM28`/`SV5`/`V69`/`V45`/`ABI21`) with three-layer rejection of `Bytecode::ObserveSite`. | Zero mid-flight schema churn, zero silent `== 51` rot on any Universe rebuild, single `artifacts/universe.telosc` cutover with clean rollback to Phase 2 checkpoint. |

### 4.2 Consolidated Wire Schema & Opcode Allocation Contract (Phase 4 Cutover)

All wire changes land atomically in **one** coordinated cutover after Phase 1–3 stabilize on `V68`/`V44`:

| Artifact Dimension | Pre-Cutover | Final Cutover | Exact Delta & Rejection Contract |
| :--- | :---: | :---: | :--- |
| `TYPE_METADATA_SCHEMA_VERSION` | `27` | **`28`** | Delete `TypeNode::{Pack, PackFromPacks}`, `ScopedTypeNode::{Pack, PackFromPacks}`, `StaticValueNode::Pack` |
| `STATIC_VALUE_GRAPH_SCHEMA` | `V4` | **`V5`** | Boundary-compacted visible-only static Tuples; `StaticValueV1::Pack` (`14`) & `pack_backings`/`packs` reserved & rejected on V5+; V1–V4 decoders preserved read-only |
| `SEMANTIC_WORLD_SCHEMA` | `V68` | **`V69`** | Reject `TypeV1::{Pack(16), PackFromPacks(17)}`, `ScopedTypeV1::{Pack(9), PackFromPacks(16)}`, `TupleEntries`, `IntrinsicPack`, `DynamicRestPack` on V69+; rename `ScopedPackV1 → ScopedOpenTupleV1`; `DataExpansionField` owner `"Pack" → "Tuple"` on V69+; source-ordered `StaticResidualData::Tuple`; `WRAPPER_SEMANTIC_NORMALIZATION_VERSION` `3 → 4` |
| `EXECUTABLE_SCHEMA` | `V44` | **`V45`** | Reject `FinishPack(113)`, `BuildStaticPack(114)`, `BuildPack(115)` on V45+; add `PortableRuntimeIntrinsicOperationV1::TupleAt` (`48`); add `Chunk::rest_plan` / `ExecutableReflectionFusionSpec` metadata |
| `PORTABLE_BYTECODE_ABI` | `V20` | **`V21`** | Allocate verified opcodes `160..=167`: `160 TryGetTupleLabel`, `161 VirtualRestCount`, `162 VirtualRestGetSlot`, `163 VirtualRestExpandToBuilder`, `164 VirtualRestForwardDirect`, `165 MaterializeVirtualRest`, `166 ReflectTupleCount`, `167 ReflectTupleLookup`. **Three-layer hard rejection of test-only `Bytecode::ObserveSite(u32)`** (absent from `PortableInstructionV1`, explicit serializer `Err`, `AllocationBudget`-preserving codec rejection). |

---

## 5. End-to-End Execution Topology

```mermaid
flowchart TD
    Base["feat/const-data (d839d843e)\nFrozen V68 / V44 / SV4 / ABI20"] --> P0["Phase 0: Pre-Merge Hygiene\nFix lib.rs:570 + lexer.rs:372\nCapture G0 Baseline"]
    Perf["perf/compiler-optimization (9cb540c9c)\ndb20a0a21 + 074db0100\n(minus 180k-line JSON bloat)"] --> P1
    P0 --> P1["Phase 1: Zero-Regression Branch Merge (Frozen V68/V44)\n35-file merge + Zero-Rot Ticket 21 Registry\n+ Permanent checked_body_roundtrip Fix"]
    P1 --> P2A["Phase 2A: Canonical Static Tuples\nBit-31 StaticTupleId + 4B StaticValueId\n+ Mersenne61 Content Index + Ordered Residuals"]
    P1 --> P2B["Phase 2B: Heap De-Bloat & Carrier Soundness\n48B Object + 24B ProductStorage\n16B Arc MetadataTuple + 12 Fixes + exactness GC Fix\n+ Checked Views & Shape Binary Search"]
    P1 --> P2C["Phase 2C: Optimizer O-A01..O-A04, P09/P13 & Counters\nDelete buggy try_elide_virtual_rest_count\nCompletedArguments + from_two_lanes + Stack BuildStaticTuple\nSmallLabelSlice + DynamicSelectorCache + Gated Counters"]
    P1 --> P2D["Phase 2D: Compiler Latency Floor & Ticket 04 Lattice\nPackageProductDemand + Single 43 MiB Read + Single Parse\nPost-074db0100 Ecom Fan-Out + Control D Parity"]
    P2A --> P3
    P2B --> P3
    P2C --> P3
    P2D --> P3["Phase 3: Direct Public Tuple API & Verified Opcodes\nDirect Natives + TupleLabeledSize + TupleAt(48)\nTryGetTupleLabel(160) + ActiveRestWindow(161-165)\nReflectTupleCount/Lookup(166-167) + Retire Wrapper Cert"]
    P3 --> P4["Phase 4: 20-Layer Proper Pack Deletion & Single Wire Cutover\n555 Telos + 710 Rust Pack Refs -> Canonical Tuple\nLossless Labeled MetadataValue::Tuple\nAtomic TM28/SV5/V69/V45/ABI21 + Single universe.telosc Rebuild"]
    P4 --> P5["Phase 5: Expectations Engine & Spec 40/41 Qualification\n4-Crate @expect.* Engine + 40 Fixtures (505 Directives)\nTop-Level export fn Route Fix + Source-Denied / Incremental / Hostile"]
    P5 --> P6["Phase 6: 4-Lane CI, P01-P13 Release Benchmarks & G8 Ratification\nBox ast.rs:28 Statement + Miri + A/B/C/D Triage\n7x2 Release Benchmarks + Peak RSS + P01-P13 Ledger\nTDR-0110 Repair + TDR-0111 + 28 Spec Docs + validate_release_gate.py"]
```

---

## 6. Proposed Changes (Dependency-Ordered Master Phases)

### Phase 0 — Pre-Merge Hygiene & Baseline Snapshot
*Prepares a clean integration branch and eliminates two trivial pre-existing clippy failures before merging.*
- **Branch setup**: Create `feat/stable-tuples-closure` from `feat/const-data` (`d839d843e`).
- #### [MODIFY] `telos-native-surface/src/lib.rs` (L570)
  Fix `clippy::op_ref`: change `*arguments == &[TypeExprSpec::Universe(UniverseKey::Int)]` to `*arguments == [TypeExprSpec::Universe(UniverseKey::Int)]`.
- #### [MODIFY] `telos-ast/src/lexer.rs` (L372)
  Fix `clippy::bind_instead_of_map`: replace `self.scan_number_body(start).and_then(|token| { ... Ok(...) })` with `.map(|token| { ... })`.
- Capture pre-merge baseline pass counts on `feat/const-data` for `telos-compiler-artifact`, `telos-semantic` (`stable_tuple`, `tuple_slice`, `tuple_projection`), and `telos-core` (`stable_tuple_g4`/`g5`/`g6`/`g7`).

---

### Phase 1 — Zero-Regression Merge of `perf/compiler-optimization` at Frozen `V68`/`V44`
*Integrates `db20a0a21` (Tickets 01–09, 11–15, 18–20, 22–28 + 3 real correctness fixes) and `074db0100` (IDE declaration reuse) cleanly at frozen `V68`/`V44` without importing 180k-line debug JSON blobs.*

- **Precedence rule**: `feat/const-data` wins on all language semantics, V64–V68 `RangeSlice`/`TupleAt`, pre-V58 compatibility (`86ad2f6a4`), and G6/G7 Tuple descriptors; `perf` contributes algorithmic indexes, retained sessions, IDE declaration-product reuse (`074db0100`), Ecom `SuppressedDependency` late-edge SCC reschedule, `FieldSignatureTable::iter_module` determinism, and `EnumRequirements` retained replay validation.
- **Tier 1 Critical Merge Files (7 files — full hunk-by-hunk matrix in [Plan 4 §3.1](file:///Users/altunhasanli/.gemini/antigravity/brain/a8b48eb6-d259-47c3-a96b-7f495506e7db/stable_tuples_integration_perf_schema_release_plan.md))**:
  - #### [MODIFY] `telos-semantic/src/runtime_intrinsic.rs`
    Implement **Ticket 21 Zero-Rot Intrinsic Registry** immediately:
    - Delete hardcoded `VERIFIED_REGISTRY_SOURCE`, `VERIFIED_REGISTRY_CATALOG`, `verified_typed_local`, `from_verified_projection`, and magic `== 51`.
    - Replace `VERIFIED_ARTIFACT_SCOPE: Cell<bool>` with thread-local `RefCell<Option<Arc<RuntimeIntrinsicRegistry>>>` leased from `VerifiedArtifactIntrinsicAuthority(Arc<RuntimeIntrinsicRegistry>)`, constructed once per `LoadedUniverseArtifact` in `< 0.5 ms` after verifying `compatibility.native_catalog_fingerprint == telos_native_surface::catalog_fingerprint().0` and dynamic 1:1 catalog bijection (`expected_count = NATIVE_SURFACE_CATALOG.iter().filter(|r| r.runtime_intrinsic().is_some()).count()`). Keep a bounded `<= 4`-entry verified-digest table behind `canonical() -> &'static Self` so zero existing callers break while migrating internal callers to `with_current`.
    - During Phase 1 (pre-direct-native cutover), fix the live single-`.find()` bug in `runtime_intrinsic_wrapper_target` (`L163–172`) to admit both `(Tuple, TupleSize) => "rawSize"` and `(Tuple, TuplePositionalSize) => "rawPositionalSize"`.
  - #### [MODIFY] `telos-semantic/src/artifact/export/checked_body_roundtrip.rs` & `telos-semantic/src/artifact/export.rs`
    **Permanent `E0061` / `data_semantics` fix**: pass `&snapshot.data_semantics` at publishing export (`L1177`), relocate referenced `DataDeclarationInfo` entries into `receiving` via `&relocation` before detached re-export (`L1231`), and tighten `export_callable_analysis_record`'s 6th parameter from `Option<&DataSemanticTable>` to non-optional `&DataSemanticTable` (zero `None` shim).
  - #### [MODIFY] `telos-compiler-artifact/src/semantic/world.rs`
    Keep `perf`'s Ticket 14-T1 `StructuralValidationAuthority::V2Ordered` binary search (strictly constructed post-validation) and `self.invocation_signature(callable)` while preserving all `feat/const-data` V64–V68 `CallableTupleAtRowsV1`/`RangeSlice` validation and pre-V58 `StaticTupleLaneRowsV1` compatibility. **Cut Ticket 14-T2**.
  - #### [MODIFY] `telos-core/src/modules/package_executable.rs` & `telos-core/src/modules/telosc_compiler_wire.rs`
    Accept `perf`'s `portable_decode::decode` (Ticket 05, 256 MiB / 128-entry bounded cache), `CheckClosure`, `AdmittedPackage::framework` (Ticket 18), and wire `admit_package_set_with_target` to `VerifiedArtifactIntrinsicAuthority::scope(...)`.
  - #### [MODIFY] `telos-core/src/modules/semantic_lowering.rs`
    Keep all `feat/const-data` G6/G7 Tuple lowering (`+478/-230`), graft Tickets 23/28 (`BindingOccurrenceIndex` + empty `formal_bindings` guard) onto the formal-binding loop, and keep `snapshot.field_signatures.iter_module(module)` determinism (`L9238`).
  - #### [MODIFY] `telos-semantic/src/session.rs` & `telos-semantic/src/db/query.rs` & `telos-semantic/src/db/mod.rs`
    Combine `perf`'s late-edge SCC reschedule, Ticket 03 (`NativeCheckingContextCache::for_semantic_phase` + `new_with_scoped_native_dispatch`), Ticket 06 (`contribution_delta_for_modules`), Ticket 07 attempt-attribution tags (**hold reordering**), Ticket 08 body index, Ticket 20 (`publish_recorded_product_ready` + `ReverseUndo` edge journaling), `EnumRequirements` replay, and `074db0100` contract reuse with `feat/const-data` Tuple session hooks.
- **Tier 2 (11 overlapping files) & Tier 3 (17 disjoint files)**: Apply exact resolutions from [Plan 4 §3.2–3.3](file:///Users/altunhasanli/.gemini/antigravity/brain/a8b48eb6-d259-47c3-a96b-7f495506e7db/stable_tuples_integration_perf_schema_release_plan.md), including running `rustfmt` on `static_constants.rs` (clearing baseline `fmt` drift) and auditing `import.rs` for zero owned moves out of `Cow<'_, SemanticWorldV4>`.

---

### Phase 2 — Immediate Soundness, Memory/GC Hardening & In-Process Latency Floor *(Schema-Neutral `V68`/`V44`)*

#### 2A. Canonical 4-Byte Content-Addressed Static Tuples & Ordered Residuals ([Plan 1 §3.2](file:///Users/altunhasanli/.gemini/antigravity/brain/4b85ac01-6f8e-4e7d-bef9-12b8da768daf/stable_tuples_semantic_api_pack_qualification_plan.md), [Plan 2 §3.1.2](file:///Users/altunhasanli/.gemini/antigravity/brain/d9c73461-f937-4d63-ae28-af346b6a88b1/stable_tuples_physical_runtime_fusion_optimizer_plan.md))
- #### [MODIFY] `telos-semantic/src/static_value/store.rs`
  - Replace 16-byte `Box<[StaticValueRef]>` in `StaticTupleBacking` with 4-byte `Box<[StaticValueId]>` (**4× element RAM cut**), stored inside `Arc<StaticTupleBacking>` alongside `root_visible_hash: u64` and `prefix_hashes: OnceLock<Box<TuplePrefixHashes>>` (Mersenne61 $2^{61}-1$ deterministic polynomial rolling hash; **0 heap bytes unless sliced and `len > 64`**).
  - Replace `StaticTupleData` (20 B/root) with **bit-31 tagged `StaticTupleId(u32)`**: bit 31 = `0` indexes `tuple_backings` directly (**0 B root range tax**, 1-hop access); bit 31 = `1` indexes sparse `tuple_views: Vector<StaticTupleView>` (20 B paid only by proper sub-slices, always normalized against ultimate backing — zero view chains).
  - Intern **both** `intern_tuple_lanes` and `intern_tuple_slice` through one canonical `tuple_visible_interner` keyed by 64-bit visible content hash and verified by exact `&[StaticValueId]`/`&[StaticSymbolId]` slice equality — guaranteeing **`slice_id == direct_id`** unconditionally so `exact((10, 20, 30)[1..3]) <: exact((20, 30))` proves in O(1) at `relation.rs:1296`!
  - Add `StaticValueStore::language_exact_eq` (`===`) distinct from `semantic_eq` (`==`), zero-alloc ID-slice accessors (`tuple_positional_ids`, `tuple_labels`, `tuple_labeled_value_ids`), and ensure persistent query fingerprints thread `StaticSemanticFingerprinter` (never raw local `TypeId.0` or backing/view IDs).
- #### [MODIFY] `telos-semantic/src/static_eval/machine.rs`, `residual.rs`, `specialize.rs`, `db/static_fingerprint.rs`
  - In `Work::FinishStaticTupleSlice` (`machine.rs:5250`): add missing `self.charge_value_size(...)` DoS budget accounting.
  - In `Work::FinishStaticTupleLookup` (`machine.rs:5285–5298`): delete the `Vec` allocation via `tuple_labeled(id)` and `String` clone; scan `self.values.tuple_labels(id)?.iter().position(|&l| l == *sym)` directly (**0 allocations**).
  - Replace lane-separated `StaticResidualData::Tuple` (`residual.rs:198`) with source-ordered `StaticResidualData::Tuple { entries: Box<[StaticResidualTupleEntry]>, result_type: TypeId }` (`Positional | FixedLabel | ComputedLabel | Expand`) so computed-label errors/duplicates fire strictly BEFORE later payload evaluation.

#### 2B. VM Heap Arena De-Bloat (`Object` 128 B → 48 B), `MetadataTuple` Parity/GC Hardening & Checked Views ([Plan 2 §3.1/3.3](file:///Users/altunhasanli/.gemini/antigravity/brain/d9c73461-f937-4d63-ae28-af346b6a88b1/stable_tuples_physical_runtime_fusion_optimizer_plan.md), [Plan 3 §1/3](file:///Users/altunhasanli/.gemini/antigravity/brain/7ae08434-80eb-4db9-bfb1-a1190a29d294/stable_tuples_codebase_soundness_memory_retirement_plan.md))
- #### [MODIFY] `telos-core/src/heap/object.rs`, `heap/mod.rs`, `heap/accessors.rs`, `heap/trace.rs`, `heap/tuple.rs`, `product/storage.rs`
  - Box `Object::Family(Box<FamilyObject>)` (`object.rs:198`) — cutting `size_of::<Object>()` from **128 B → 48 B** (**2.67× reduction across every VM heap slot**).
  - Fold `layout: ProductLayoutId` into `ProductStorageInner` (`Inline { layout, len, words: [u64; 2] } | Heap { layout, words: Box<[u64]> }`) — cutting `ProductStorage` from **32 B → 24 B** and `TupleObject` from **40 B → 32 B** (also saving 8 B per `DataObject`/`RecordObject`).
  - Keep `TupleObject` (32 B), `TupleSliceObject` (24 B), and `MetadataTupleObject` (16 B) **unboxed inline**, locked by compile-time assertions:
    ```rust
    const _: () = assert!(std::mem::size_of::<crate::product::ProductStorage>() == 24);
    const _: () = assert!(std::mem::size_of::<TupleObject>() == 32);
    const _: () = assert!(std::mem::size_of::<TupleSliceObject>() == 24);
    const _: () = assert!(std::mem::size_of::<MetadataTupleObject>() == 16);
    const _: () = assert!(std::mem::size_of::<Object>() <= 48);
    ```
- #### [MODIFY] `telos-core/src/typing/descriptor_materialize.rs`, `vm/mod.rs`, `vm/gc.rs`, `vm/exactness.rs`, `vm/dispatch.rs`, `typing/membership.rs`, `typing/reify.rs`, `typing/descriptor_project.rs`, `primitive/block.rs`, `artifact/capture.rs`, `value/render.rs`
  - **Delete `VM::metadata_sequences`** (`vm/mod.rs:609`, `bootstrap.rs`, `gc.rs:176`). Embed `Arc<MetadataSequence>` (`uid: u64`, `pool: MetadataPoolId`, `viewer_module: Option<ObjRef>`, `backing: MetadataSequenceBacking::{CommittedPoolTypeArgs, OwnedDescriptors, OwnedRuntime, FrozenRouteArms}`) inline in 16-byte `MetadataTupleObject` (automatic GC reclamation on `Arc::drop`, fixes live `pools().first()` bug at `descriptor_materialize.rs:385,407,424`, zero `DescriptorPlan` allocation at acquisition for committed pool args, zero deep `DescriptorPlan::clone()` on read).
  - Trace `meta.sequence.viewer_module` in `heap/trace.rs`; add ABA-safe monotonic `uid`-keyed GC-weak `VM::metadata_element_cache` (bounded 4096 entries, pruned post-sweep in `vm/gc.rs`, never traced as root).
  - Add RAII **`TempRootGuard<'vm>`** in `vm/gc.rs` (auto-truncating `temp_roots` on `Drop`).
  - **Close ALL 12 broken `MetadataTupleObject` sites + `exactness.rs:208` GC corruption bug**:
    1. `vm/exactness.rs:203–229`: O(1) `tuple_lane_lens` short-circuit + O(1) same-`Arc`/`start`/`len` shortcut + `TempRootGuard`-protected lazy element-by-element streaming worklist (fixes unrooted `lhs_vals` GC hazard!).
    2. `vm/dispatch.rs:5649` (`GetTupleSlot`), `L114–132` (`positional_lane`), `L283/342` (`snapshot_labeled_lane`/`snapshot_record_fields` → `Ok(Vec::new())` with 0 reifications), `L6481/6504` (`PackExpandComplete`), `L7339` (`TypeTestAnyOf`).
    3. `typing/membership.rs:555–582` (`check_structural_product`) & `L814–852` (`value_matches_static_value_node`): O(1) shape short-circuit + `TempRootGuard` lazy element checks.
    4. `primitive/block.rs:152–191` (`Function::call(with:)`), `artifact/capture.rs:1011,1167`, `value/render.rs:130–132` (pure `&VM` formatter eliminating `(<metadata-tuple len=...>)` carrier leak), `typing/descriptor_project.rs:131–147` (retire `positionals_imm`), and `primitive/tuple.rs` (`positionals` returns `*receiver` in O(1) with 0 reifications; `labeled` returns `Unit`; `labelAt` raises `IndexError`).
- #### [MODIFY] `telos-core/src/product/shape.rs`, `product/view.rs`, `product/mod.rs`, `primitive/tuple.rs`, `primitive/index.rs`, `typing/reify.rs`
  - Replace O(L²) `TupleProductShape::new` with checked `try_new` / `try_new_trusted_unique` + sorted `Box<[(Symbol, u32)]>` binary-search table for `labels.len() >= 12` (zero `HashMap`/SipHash overhead, validated against `[lab_start .. lab_start + lab_len)`).
  - Implement error-preserving `BorrowedTupleView` (`load_slot_checked`, `load_total_checked`, `find_label_offset`) + `StableTupleSource` + `TupleReadError` (eliminating silent `.ok()`/`filter_map` truncation).
  - Unify O(1) `slice_tuple_half_open` & `project_tuple_lane` (validating source BEFORE empty-`Unit` shortcut; fixing dense copies in `positionals`/`labeled`), strict non-negative `labelAt` raising guest `IndexError`, lossless `Int`/`BigInt` `normalize_tuple_int_key`, O(1) extreme-`f64` clamping before `BigInt::from_f64` in `range_slice_coordinate_big`, and deferred visible runtime-type slicing in `typing/reify.rs`.

#### 2C. Product Optimizer O-A01..O-A04 Repair, Direct P13/P09 Transfers, Safe Rest Count, & Feature-Gated Counters ([Plan 2 §3.4/3.5](file:///Users/altunhasanli/.gemini/antigravity/brain/d9c73461-f937-4d63-ae28-af346b6a88b1/stable_tuples_physical_runtime_fusion_optimizer_plan.md), [Plan 3 §4/5](file:///Users/altunhasanli/.gemini/antigravity/brain/7ae08434-80eb-4db9-bfb1-a1190a29d294/stable_tuples_codebase_soundness_memory_retirement_plan.md))
- #### [MODIFY] `telos-core/src/modules/semantic_lowering.rs`, `compiler/lib/product_opt.rs`, `compiler/lib/expr.rs`
  - Fix **O-A01** (strict 0-based child-local offsets in `build_virtual_shape` + `VirtualShapePlan::validate_invariants`), **O-A02** (exhaustive `ProjectionPlan::{Scalar, VirtualSubshape, MaterializedLeaf, Unsupported}` replacing `.unwrap_or(0)` at `expr.rs:1955`), **O-A03** (strict `ProductOptimizationMode::Disabled` gating suppressing `ephemeral_projections` + walking `GetTupleSlot` + validating all paths before emission), and **O-A04** (`source_to_logical` & `has_computed_keys` on `AnonymousProductConstructionKind::Tuple`; `has_represented_storage` guard keeping nested `@Represent` `Data` children materialized with exact adapter effects).
- #### [MODIFY] `telos-core/src/vm/dispatch.rs`, `vm/send.rs`, `chunk.rs`
  - **Immediately delete buggy `VM::try_elide_virtual_rest_count`** (`dispatch.rs:520–580`). Replace with non-serialized RIF-certified `Chunk::rest_plan::DirectLeafCount` verifying exact `RestMode` slots (`Complete => 1 + fp + fl`, `Split => (1 + fp, 1 + fp + 1 + fl)`), canonical `TupleSize`/`TuplePositionalSize`/`TupleLabeledSize` executors (zero raw selector string matching!), and full activation guards (`product_optimization_mode == Enabled`, no attribute chain, no checked boundary/envs).
- #### [MODIFY] `telos-core/src/heap/pack_builder.rs`, `product/storage.rs`, `product/registry.rs`, `product/mod.rs`, `vm/dispatch.rs`
  - Add irreversible `BuilderLifecycle::{Open, Consumed}` + sealed `CompletedArguments` + `TempRootGuard`-rooted `finish_tuple_from_completed` + single-pass `ProductStorage::from_two_lanes` + O(1) `ProductLayoutRegistry::all_value_layouts: [Option<ProductLayoutId>; 17]` cache (eliminating `FinishTuplePack`'s zipped `Vec`, label re-split, redundant `HashSet`, and unrooted GC window — **P13**).
  - Rewrite `BuildStaticTuple` (`dispatch.rs:6795`) to encode directly from `&vm.stack[base..base+count]` in place (0 `Vec`, 0 `reverse()`, stack-rooted across `materialize_exact_type`).
  - Introduce unified 24-byte `SmallLabelSlice` (`Empty | Inline { len: u8, syms: [Symbol; 4] } | Heap(Arc<[Symbol]>)`) across `InvocationLayout`, `ActiveRestWindow`, and `DynamicSelectorKey`, plus bounded `VM::dynamic_selector_cache` (2048 entries) dispatching directly to `dispatch_selector_window_as_at_site` (eliminating `InvokePack` string encode→decode round-trip — **P09**).
- #### [MODIFY] `telos-core/src/vm/runtime_counters.rs`, `vm/mod.rs`, `vm/bootstrap.rs`, `vm/gc.rs`
  - Delete ungated `VM::metadata_element_reifications` and `VM::virtual_rest_elisions`; consolidate all P01–P13 physical counters under `#[cfg(feature = "runtime-counters")] RuntimeCounters::tuple: TuplePhysicalCounters` with zero-cost `record_tuple_counter!` macro.

#### 2D. Compiler Latency Floor & Ticket 04 Lattice ([Plan 4 §4.3–4.5](file:///Users/altunhasanli/.gemini/antigravity/brain/a8b48eb6-d259-47c3-a96b-7f495506e7db/stable_tuples_integration_perf_schema_release_plan.md))
- #### [MODIFY] `telos-core/src/toolchain/plan.rs` & `archon/src/cli.rs`
  Replace Ticket 04 raw env-var branching with typed `PackageProductDemand::{CompilerOnly, FullExecutable}` lattice (`CompilerOnly ⊑ FullExecutable`), keeping `FullExecutable` as CLI default.
- #### [MODIFY] `archon/src/build/retained.rs` & `telos-core/src/toolchain/execute/retained.rs`
  1. Replace double 43 MiB `universe.telosc` scan in `ResidentToolchain::current()` with a `(dev, ino, size, mtime_nsec, blake3_digest)` witness for the read-only installed toolchain artifact (keeping strict byte-hashing on mutable user `.telos` sources).
  2. Replace double full AST parse in `CheckClosure::resume()` with a raw file-inventory + BLAKE3 byte-hash stability check.
  3. Re-measure Ecom/Measure retained-edit provider attribution after `074db0100`; fix any remaining body-only fingerprint churn so Ecom later edit drops `< 200 ms` (hard floor `<= 350 ms`) and Measure drops `< 80 ms` (`<= 150 ms`). Only consider Ticket 07 reordering if producer retries still exceed 15% of body checking time.

---

### Phase 3 — Final Direct-Native Tuple API, Complete 5-Op Intrinsics, & Verified Physical Opcodes
*Completes Specs 10–13, P05/P07/P08/P10/P11 execution machinery, and unlocks clean `Pack` deletion.*

- #### [MODIFY] `packages/universe/src/tuple.telos`, `collection/bytes.telos`, `text/substring.telos`
  - Promote `size`, `positionalSize`, `labeledSize`, `positionals`, `labeled`, and `labelAt(_)` directly to public `native` methods; add `native Self.fromList<T>(_ items: List<T>) -> (*: T)`.
  - Delete `intrinsic type Entries: Type`, all 8 `internal native raw*` methods (`rawSize`, `rawPositionalSize`, `rawLabelAt`, `rawAt`, `rawPositionals`, `rawLabeled`, `rawSlice`, `rawFromList`), `private rawAtChecked`, `private findLabel`, `private access`, `[_:default:]`, `get(_:orElse:)`, and `Tuple::doesNotUnderstand`.
  - Migrate `bytes.telos:208` and `TupleZipIter::next` (`tuple.telos:476`) to `Tuple.fromList`, and all 16 `substring.telos` `rawAt(0)`/`rawAt(1)` sites to `.0`/`.1`.
- #### [MODIFY] `telos-common/src/runtime_intrinsic.rs`, `telos-native-surface/src/{lib,generated}.rs`, `telos-semantic/src/runtime_intrinsic.rs`, `telos-core/src/primitive/tuple.rs`, `telos-core/src/vm/runtime_intrinsic.rs`
  - Wire public `Tuple::labeledSize` (`TupleLabeledSize`) and `Tuple::at(_)` (**NEW `RuntimeIntrinsicOperation::TupleAt`**, tag `48`, `TupleValueImmediateInt`, `may_allocate = true`, `requires_call_environment = true`, preserving exact checked/declared `Option` recipe without `Invoke` frame setup — **P05**).
  - **Remove `UniverseKey::Tuple` completely** from `wrapper_delegate_binding` and `runtime_intrinsic_wrapper_target` (bumping `WRAPPER_SEMANTIC_NORMALIZATION_VERSION` `3 → 4`).
  - Retire `IntrinsicTypeOperation::TupleEntries` across `telos-semantic/src/types/{type_member,projection}.rs` and `artifact/*`.
- #### [MODIFY] `telos-core/src/bytecode.rs`, `compiler/lib/patterns.rs`, `vm/dispatch.rs`
  - Implement **`Bytecode::TryGetTupleLabel(u16)`** (tag `160`, `[tuple] -> [value_or_nil, found_bool]`) and replace BOTH 25-instruction loops in `patterns.rs:605–674` & `1121–1174` (leaving `Record` loop `L763–815` untouched).
- #### [NEW] `telos-core/src/vm/rest_window.rs` & [MODIFY] `frame.rs`, `heap/fiber.rs`, `vm/{mod,control,dispatch}.rs`, `compiler/lib/product_opt.rs`
  - Implement **Pinned-Stack `ActiveRestWindow`** (incoming args untouched in `[restore_stack_top .. frame.stack_offset)`, 4-byte `Option<NonZeroU32>` on `Copy` `CallFrame`, per-fiber `rest_windows: Vec<ActiveRestWindow>` swapped in `switch_fiber`, audited across all 5 frame unwind paths, 24-B `SmallLabelSlice` labels).
  - Implement 5 verified opcodes (`161..=165`): `VirtualRestCount`, `VirtualRestGetSlot`, `VirtualRestExpandToBuilder`, `VirtualRestForwardDirect` (overlap-safe `Vec::extend_from_within` + `DynamicSelectorCache` → **0 bytes/iteration** on loop forwarding — **P08**), and `MaterializeVirtualRest` (lazy cached realization on escape branches).
- #### [MODIFY] `telos-core/src/bytecode.rs`, `compiler/lib/product_opt.rs`, `vm/dispatch.rs`, `artifact/validate.rs`
  - Implement compiler-authenticated **`ReflectTupleCount(u16)`** (tag `166`, **0-carrier / 0-reification P10**) and **`ReflectTupleLookup(u16)`** (tag `167`, **0-carrier / subset-k P11**) with full acquisition validation parity and checked fallback.

---

### Phase 4 — Complete 20-Layer Proper `Pack` Deletion & Single Consolidated Wire Cutover (`TM28`/`SV5`/`V69`/`V45`/`ABI21`)
*Retires proper `Pack` across 555 Telos lines + 710 Rust references, fixes `MetadataValue::Tuple` labels, cuts one atomic schema revision, and performs one canonical `artifacts/universe.telosc` rebuild.*

- **Ecosystem `.telos` Migration (555 lines across 13 packages — exact file inventory in [Plan 3 §4.2](file:///Users/altunhasanli/.gemini/antigravity/brain/7ae08434-80eb-4db9-bfb1-a1190a29d294/stable_tuples_codebase_soundness_memory_retirement_plan.md))**:
  - #### [DELETE] `packages/universe/src/pack.telos`
  - #### [MODIFY] `packages/universe/src/.telos`, `message.telos`, `selector.telos`, `attribute.telos`, `callable/{dispatch,method}.telos`, `type/{domain,shape}.telos`, `reflect/*.telos`
    Remove `expose .pack` and `CallSite::Pack`; replace `PositionalPack`/`LabeledPack`/`CompletePack` with `(*: T)`/`(**: T)`/`(***: T)`. Upgrade `reflect/metadata_value.telos` (`MetadataValue::Tuple`) to preserve positional + encounter-ordered labeled entries (`MetadataTupleEntry::Positional | Labeled`, synced with `vm/attribute.rs` and `metadata/static_value.rs`).
  - #### [MODIFY] Downstream packages (`attributes`, `hypothesis`, `testkit`, `cli`, `telogue`, `attribute-lab`, `weave`, `weave-composable-api`, `proto`, `typing`, `telos-parser`)
    Migrate all proper `Pack`, `PositionalPackView`, and stale `TypeDescriptor::Pack` / `PackShapeDescriptor` usages to canonical `Tuple` / `TupleShapeDescriptor` (auditing every mixed `p[i]` / `p[-1]` site to `t.positionals[i]` where positional semantics apply). Preserve `packages/telos-semantic` self-hosted AST `TypeParameterMode` enum names.
- **Core VM, Native Surface, Semantic, Type-Meta & Artifact Deletion (710 Rust refs)**:
  - #### [DELETE] `telos-core/src/heap/pack.rs`, `telos-core/src/primitive/pack.rs`
  - #### [MODIFY] `telos-core/src/` (`heap/{object,mod,trace,accessors}`, `value/{repr,mod,render}`, `product/{mod,shape,view}`, `universe/core_classes`, `bytecode`, `compiler/lib/expr`, `vm/{attribute,interception,dispatch,send,bootstrap}`, `typing/*`, `artifact/*`, `modules/semantic_lowering`)
    Delete `Object::Pack`, `ValueTag::EmptyPack`, `pack_class`, `finish_pack*`, `ProductShape::Pack`, `AnonymousProductKind::Pack`, `PackView`, `ProductSeqView`, `CALL_REQUIREMENT_PACK`, `Bytecode::{BuildPack, BuildStaticPack, FinishPack}`, and `compile_pack_construction`. Migrate `vm/attribute.rs:999` and `vm/interception.rs` to `snapshot_any_tuple_lanes`. Preserve `ArgumentPackBuilderObject` (optionally rename internals to `ArgumentBuilderObject`).
  - #### [MODIFY] `telos-native-meta/src/universe.rs` & `telos-native-surface/src/generated.rs`
    Delete `UniverseKey::Pack` and regenerate `generated.rs`.
  - #### [MODIFY] `telos-semantic/src/` (`static_value/*`, `types/*`, `checker/*`, `artifact/*`, `metadata/*`, `static_eval/*`, `core_surface/*`, `api_surface*`, `impls`, `conformance_identity`, `db/static_fingerprint`, etc.)
    Delete `CoreDeclarationIds.pack`, `TypeData::{Pack, PackFromPacks}`, `PackType`, scoped Pack forms, `StaticPack*`, `StaticResidualData::Pack`, and `selector_slots_to_flatten` (`store.rs:2130` — migrate `Selector::slots` directly to canonical `StaticValueData::Tuple`). Update `classifier_of_kind` (`KindData::PackRepr` → canonical open Tuple). **Strictly preserve** private kinded lane machinery (`KindData::PackRepr`, `TypePack`, `LabeledTypePack`, `CompleteTypePack`, `TupleFromPacks`, `CallableFromPacks`).
  - #### [MODIFY] `telos-type-meta/src/` & `telos-compiler-artifact/src/`
    Execute the **single consolidated wire schema cutover** from §4.2 (`TM28` / `SV5` / `V69` / `V45` / `ABI21`), keeping pre-cutover decoders isolated read-only and rejecting retired Pack tags at semantic import / executable admission with `ArtifactError::RetiredPackIdentity` and transactional `AllocationBudget` preservation.
  - **Rebuild `artifacts/universe.telosc` once** and verify strict source-denied reload (`TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1`) with **0** `semantic-baseline` fallbacks (Ticket 21 zero-rot verification!).

---

### Phase 5 — 4-Crate TelosDoc Expectations Engine, 40-Fixture Corpus, & Spec 41 Qualification
*Executes all 40 Stable Tuples `.telos` fixtures (505 directives) and satisfies Specs 40–41 without waiting on unrelated Archon tranches ([Plan 1 §3.4](file:///Users/altunhasanli/.gemini/antigravity/brain/4b85ac01-6f8e-4e7d-bef9-12b8da768daf/stable_tuples_semantic_api_pack_qualification_plan.md)).*

- #### [MODIFY] `telos-doc/src/{directive,parser,diagnostic,lib}.rs`
  Add `ExpectationNamespace` (`Value`, `ValueStatic`, `Type`, `TypeRuntime`, `TypeBinding`, `Class`, `Diagnostic`, `Error`, `Stdout`, `Stderr`, `TupleLookupPresence`, `TupleLookupSlot`), `ExpectationOption`, `DocDirectiveSyntax::{Expect, Msg, Issue, Note}`, dotted `@expect.*` + triple-quoted block parsing, and `UnknownExpectationNamespace` (silently retained with zero warnings or hash changes in ordinary compilation).
- #### [MODIFY] `telos-ast/src/parser.rs`
  Expose `pub fn parse_type_fragment(source: &str) -> Result<TypeExpr, ParseError>` (consuming to EOF).
- #### [NEW] `telos-semantic/src/expectations.rs`
  Implement `attach_module_expectations` (contiguous outer `///` blocks → module/local/generic-body `let`/`const` initializers & diagnostic targets by `(OwnerId, ExpressionId)`) and strictly post-check `evaluate_semantic_expectations`:
  - `@expect.type`: resolves in exact lexical/generic `TypeEnv` post-check (ZERO contextualization of tested initializer!), compares canonical `TypeId` identity (`(*: Any)` != `(*)`).
  - `@expect.value.static`, `@expect.tuple.lookup.presence`, `@expect.tuple.lookup.slot` (bound strictly to root op after transparent `Expr::Group`; missing evidence fails, never defaults to `None`/`Conditional`), `@expect.diagnostic`.
- #### [NEW] `telos-core/src/vm/expectation_observer.rs` & [MODIFY] `telos-core/src/{bytecode,compiler/lib/{mod,expr},vm/{mod,dispatch},artifact/{instruction,validate}}.rs`
  Add opt-in `ProgramCompilationOptions::observe_expectations`, `Bytecode::ObserveSite(u32)` (**strictly forbidden in `.telosc` serialization & validation**), restricted `ExpectValuePattern` parser & immediate in-place GC-free matcher (no guest execution, no overloaded `==`, no cached guest `Value`s), canonical `@expect.type.runtime` verifier, and non-vacuous execution enforcement (`executed_count >= 1`, all occurrences matching).
- #### [NEW] `scripts/migrate_stable_tuple_expectations.py` & [NEW] `telos-core/tests/stable_tuples_corpus.rs`
  Deterministically migrate all 40 fixtures / 505 directives from legacy `@expect(...)` to canonical dotted `@expect.*` (plus `@expect.diagnostic` on 14 `negative/` files and `@expect.error` on 2 `runtime-failures/` files) and run all 40 fixtures in **BOTH `ProductOptimizationMode::Disabled` and `Enabled` modes** plus G1/G3 Rust oracle differential suites.
- #### [MODIFY] `telos-core/src/modules/package_executable.rs` & `fixtures/artifact-roundtrip/consumer/src/main.telos`
  Fix top-level `export fn` source-denied route admission (closing G1f's `Link MissingRoute admit` bypass) and align consumer imports with TDR-0102 selector syntax (`row(_)`, `firstOf(_)`).
- #### [NEW] `telos-core/tests/core/modules/stable_tuple_qualification.rs`, `telos-semantic/tests/semantic/incremental/stable_tuple_invalidation.rs`, `telos-compiler-artifact/tests/stable_tuple_hostile_matrix.rs`
  Deliver full Spec 41 hermetic source-denied package-chain matrix (perturbed insertion order), 10-case incremental edit/reuse/invalidation matrix (asserting positive `CallableBodyDirectReuse`/`AcquiredPriorValue` + Control D canonical static-tuple parity), and 8-target adversarial mutation + rollback visibility matrix.

---

### Phase 6 — 4-Lane CI Hardening, Broad-Suite Triage, Release Benchmarks, & G8 Normative Ratification
*Closes CI blockers, delivers provenance-controlled P01–P13 + compiler benchmarks, and ratifies G8 ([Plan 1 §3.4.3](file:///Users/altunhasanli/.gemini/antigravity/brain/4b85ac01-6f8e-4e7d-bef9-12b8da768daf/stable_tuples_semantic_api_pack_qualification_plan.md), [Plan 2 §3.5](file:///Users/altunhasanli/.gemini/antigravity/brain/d9c73461-f937-4d63-ae28-af346b6a88b1/stable_tuples_physical_runtime_fusion_optimizer_plan.md), [Plan 4 §6–7](file:///Users/altunhasanli/.gemini/antigravity/brain/a8b48eb6-d259-47c3-a96b-7f495506e7db/stable_tuples_integration_perf_schema_release_plan.md)).*

- #### [MODIFY] `telos-ast/src/ast.rs` (L28) & AST match consumers
  Box heavy declaration variants (`ClassDef`, `AlgebraicDef`, `TraitDef`, `ProtocolDef`, `ImplDef`, `TypeDefinitionDef`, `FunctionDef`) inside `Statement`, eliminating `clippy::large_enum_variant` honestly, shrinking `Vec<Statement>` 3–4×, and passing `cargo miri test -p telos-ast --lib`.
- #### [MODIFY] `.github/workflows/ci.yml`
  Expand CI into **4 strict lanes**: (1) Default observer-off/counter-off build + test + fmt + clippy + Miri; (2) `--features runtime-counters` P01–P13 witness lane; (3) `--features perf-observability` clippy/build + Control B scan-vs-indexed determinism; (4) 4-crate TelosDoc corpus + `validate_registry.py` + `validate_release_gate.py` + VS Code E2E (`074db0100`).
- **Broad-Suite A/B/C/D Triage**: Run full `telos-semantic --test semantic` and `telos-core --test core` against fresh `V69`/`V45` `artifacts/universe.telosc`; repair 100% of Class A (regressions) and Class B (`Pack`-era test assertions); record independently reproduced pre-existing Class D defects in a durable baseline manifest without weakening assertions.
- #### [NEW] `telos-core/tests/core/compiler/stable_tuples_physical.rs` & release benchmark harness
  Qualify all **13 mandatory positive witnesses (P01–P13)** + contrasting negative controls + forced-GC stress + geometric scaling (`N ∈ {4, 32, 256, 2048}`, slice depth `D ∈ {1, 8, 64, 512}`) under `--features runtime-counters`, then execute observer-off release benchmarks (`7×2` paired alternating sessions, `|delta| > 2 × MAD`, Peak RSS ≤ +5% / ≤ 256 MiB decode cache).
- **G8 Normative Docs, TDR Governance & Release Gate Validator**:
  - Move `docs/spec/decisions/0001-class-subclassability-is-opt-in.md` → `docs/decisions/accepted/0110-class-subclassability-is-opt-in.md` (fixing broken link at `docs/decisions/README.md:128`); delete orphan `docs/spec/decisions/`.
  - #### [NEW] `docs/decisions/accepted/0111-stable-tuples-single-ordered-product.md`
    Ratify Stable Tuples end-state (`Amends`: TDR-0081, 0084, 0085, 0087 [explicitly revoking §10 unconditional open/union `Map`/`At` law], 0088, 0090, 0095, 0096, 0101, 0109; `Preserves`: TDR-0048, 0049, 0075).
  - #### [MODIFY] `docs/spec/lang/typing/tools/validate_registry.py` (L131–140)
    Update from `Pack() != Unit` / `Closure *rest -> positional Pack` to canonical `Tuple<> == Unit` and Tuple rest capture.
  - #### [MODIFY] All 28 canonical normative docs under `docs/spec/lang/` (`product/`, `callables/`, `dispatch/`, `objects/`, `reflection/`, `typing/`) and `docs/spec/universe/README.md`
    Reconcile all `Pack` references (51 hits in `callables/arguments.md`, etc.) to canonical `Tuple`/`Unit` + retained private kinded lanes.
  - #### [NEW] `scripts/validate_release_gate.py`
    Enforces JSON schema (`evidence-manifest-v1.schema.json`), live SHA-256 verification of raw evidence logs, complete mandatory obligation coverage (including P01–P13), zero `Pass` from `Skipped`/`Ignored`/`Aborted`, and zero broken TDR registry links.

---

## 7. Verification Plan

### 7.1 Discriminating Automated Verification Commands (Run Serially per Phase)

```sh
# 0. Independent Python oracle & differential corpus exports
python3 -B docs/workflow/plans/language/tuples/scripts/verify_tuple_shape_calculus.py --json
python3 -B docs/workflow/plans/language/tuples/scripts/export_g1_production_cases.py --check
python3 -B docs/workflow/plans/language/tuples/scripts/export_g3_production_cases.py --check

# 1. Phase 1: Zero-regression branch merge & zero-rot Ticket 21 (including perf-observability!)
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 build --workspace --all-targets --features perf-observability
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-compiler-artifact
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-semantic --lib runtime_intrinsic
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-semantic --lib worklist
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-semantic --lib dependency
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-modules
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --lib portable_decode
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p archon --test vertical --features perf-observability -- standalone_check_ --include-ignored --test-threads=1

# 2. Phase 2: Canonical Static Tuples (relation.rs:1295 reproducer), 48B Object asserts, 12 MetadataTuple fixes, O-A01..O-A04, P09/P13
RUSTFLAGS='' cargo test -p telos-semantic --lib static_value::
RUSTFLAGS='' cargo test -p telos-semantic --lib static_eval::
RUSTFLAGS='' cargo test -p telos-semantic --test semantic foundations::tuple_slice
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --lib heap::
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --lib product::
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --lib primitive::tuple::
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core compiler::product_optimization

# 3. Phase 3–4: Direct Public Tuple Natives, 5 Intrinsics, Pack Deletion Zero-Residue, V69/V45/SV5 Strict Reload
RUSTFLAGS='' cargo test -p telos-common runtime_intrinsic
RUSTFLAGS='' cargo test -p telos-native-surface
TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' \
  cargo test -p telos-core --lib typing::descriptor
TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' \
  cargo test -p telos-core --features runtime-counters --test core stable_tuple_g
# Zero-residue static check for retired proper Pack identifiers across production crates & packages:
rg -n "TypeData::Pack\b|TypeData::PackFromPacks|Object::Pack\b|ValueTag::EmptyPack|UniverseKey::Pack\b|StaticPackBacking|StaticPackData" \
  telos-semantic/src telos-core/src telos-native-meta/src telos-type-meta/src

# 4. Phase 5: TelosDoc Expectations Engine (40 fixtures / 505 directives, opt-off & opt-on) + Spec 41 Matrices
python3 -B scripts/migrate_stable_tuple_expectations.py --check
RUSTFLAGS='' cargo test -p telos-doc
RUSTFLAGS='' cargo test -p telos-semantic --lib expectations::
TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' \
  cargo test -p telos-core --test stable_tuples_corpus -- --nocapture
TELOS_UNIVERSE_ARTIFACT_STRICT=1 TELOS_DENY_SOURCE_BOOTSTRAP=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' \
  cargo test -p telos-core --test core stable_tuple_qualification
RUSTFLAGS='' cargo test -p telos-semantic --test semantic incremental::stable_tuple_invalidation
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test stable_tuple_hostile_matrix

# 5. Phase 6: P01–P13 Physical Witnesses, 4-Lane CI, Miri, Normative Registry & G8 Release Gate
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core compiler::stable_tuples_physical
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --release -p telos-core --test core compiler::stable_tuples_physical
MIRIFLAGS=-Zmiri-disable-isolation RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 miri test -p telos-ast --lib
cargo +nightly-2026-07-10 fmt --all -- --check
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 clippy --workspace --all-targets -- -D warnings
RUSTFLAGS='' RUSTC_WRAPPER='' cargo +nightly-2026-07-10 clippy -p telos-semantic -p telos-core -p archon --all-targets --features perf-observability -- -D warnings
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --release -p telos-lsp && PATH="$PWD/target/release:$PATH" npm --prefix tools/telos-vscode test
python3 docs/spec/lang/typing/tools/validate_registry.py
python3 -B scripts/validate_release_gate.py --manifest qualification/g8-evidence-manifest-v1.json --check-tdrs
```

### 7.2 Mandatory Differential Controls & Positive Witness Gates

| Control / Gate | Requirement |
| :--- | :--- |
| **Control A (Cold vs Retained)** | Identical diagnostics (codes, spans, order), inferred types, and byte-identical `.telosc` containers across edit, bad-edit, revert, and broad-edit sequences. |
| **Control B (Scan vs Indexed)** | Byte-identical `MODULE_WORLD`, `SEMANTIC_WORLD`, `QUERY_IMAGE`, `EXECUTABLE`, `ATTRIBUTES`, `METADATA` sections with `--features perf-observability` scan toggles vs default; **exactly 0** `semantic-baseline` intrinsic registry fallbacks. |
| **Control C (Optimizer Off vs On)** | Bit-exact parity of `(checked_type, runtime_value, runtime_type, side_effect_trace, error_kind)` across `ProductOptimizationMode::Disabled` and `Enabled` for all 40 fixtures, O-A01..O-A04 regressions, and all 4 rest modes (`Positional`, `Labeled`, `Split`, `Complete` × `fixed_labels > 0` × fiber yield × forced GC). |
| **Control D (Static Slice Canonicality)** | `exact((10, 20, 30)[1..3]) <: exact((20, 30))` proves `Proven`, identical `StaticValueId` / `TypeId` / `StaticSemanticFingerprinter` across cold evaluation, retained edits, and V5/V69 `.telosc` reload, plus exact static-constant reverse-journal fan-in invalidation. |
| **Mandatory P01–P13 Positive Witnesses** | Every one of **P01–P13** ([Plan 2 §3.5.2](file:///Users/altunhasanli/.gemini/antigravity/brain/d9c73461-f937-4d63-ae28-af346b6a88b1/stable_tuples_physical_runtime_fusion_optimizer_plan.md)) MUST select its target fast path under `--features runtime-counters` (fallback pass = Fail!) AND pass its contrasting negative control; forced-GC stress verifies `Arc<MetadataSequence>` reclamation (`strong_count == 0`), weak-cache sweep, and `TupleSliceObject` root collection. |
| **Release Performance & Memory Gates** | Observer-off/counter-off release binaries; 7×2 paired alternating sessions (`|delta| > 2 × MAD` in both sessions); Peak RSS regression ≤ `+5%` (decode cache ≤ `256 MiB`); Ecom retained later-edit ≤ `200 ms` stretch / `350 ms` hard floor; Measure later-edit ≤ `80 ms` stretch / `150 ms` hard floor; IDE single-method refresh ≤ `100 ms` median; `size_of::<Object>() <= 48`. |
| **Negative Authority Matrix** | Retired `Pack` wire tags / opcodes rejected on V69/V45/V5 with `AllocationBudget` preserved; `Bytecode::ObserveSite` rejected in `.telosc`; non-canonical user `size`/`at` methods never gain intrinsic authority; `labelAt(-1)` raises guest `IndexError`; `t.at(1.0)` raises `TypeError`; `()[0..1.5]` raises `SliceError`; unexecuted `@expect` fails non-vacuously; `@expect.type` never contextualizes its initializer. |

### 7.3 Manual Verification & Release Sign-Off
1. Review the architectural override decisions in §2 and confirm answers to the 3 defaults in §3 before implementation begins.
2. At Phase 4 completion, manually inspect `git diff --stat` across `packages/universe/` and the 12 downstream packages to confirm every mixed-Tuple indexing migration preserves intended positional vs total-order semantics.
3. At Phase 6 completion, review `docs/decisions/accepted/0111-stable-tuples-single-ordered-product.md`, the `BASELINE_FAILURES.md` Class-D manifest, and the signed `g8-evidence-manifest-v1.json` output from `validate_release_gate.py` prior to final ratification and merge to `main`.
