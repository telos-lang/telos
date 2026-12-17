# Stable Tuples: Code-Level Systems Engineering, Soundness, Memory, & Proper `Pack` Retirement Plan

Target branch: `feat/const-data` (audited against live repository tree at `d839d843e`).  
Authority: Full architectural authority — every legacy spec rule, data representation, compiler pass, runtime cache, and retirement boundary below is adjudicated directly against live code, memory layout proofs, GC invariants, and maintainability.

---

## 0. Goal & Architectural Authority Rulings (Explicit Spec & Codebase Overrides)

This plan completes **Stable Tuples** end-to-end across `telos-ast`, `telos-common`, `telos-type-meta`, `telos-native-meta`, `telos-native-surface`, `telos-compiler-artifact`, `telos-semantic`, `telos-core`, `packages/universe`, and all ecosystem packages — fixing every uncovered soundness, GC-rooting, optimizer, memory-bloat, and carrier-parity defect, delivering all physical performance invariants (`P05`, `P08`, `P09`, `P10`, `P11`, `P13`), and deleting legacy proper `Pack` completely.

### Master Table of Architectural Rulings & Overrides

| # | Legacy Spec / Live Implementation | Architectural Ruling / Override | Primary Engineering Justification |
|---|---|---|---|
| **R1** | `Object::Family(FamilyObject)` unboxed inline (~120 B) & `ProductStorage` = 32 B -> `size_of::<Object>() == 128 B` | **Box `Object::Family(Box<FamilyObject>)`** and fold `ProductLayoutId` into `ProductWords` (`ProductStorage` = **24 B**, `TupleObject` = **32 B**, `TupleSliceObject` = **24 B**, `MetadataTupleObject` = **16 B**) with compile-time `size_of::<Object>() <= 48` guards | **2.67× VM heap arena reduction** across every `SlotMap` slot in the VM while keeping `Tuple`, `TupleSlice`, `MetadataTuple`, `Range`, `Instance`, `Str`, `List`, `Array`, `Vector`, `Slice`, `Bytes` unboxed inline |
| **R2** | Spec 19: `StaticTupleBacking` + slice views inside `StaticValueStore` (`StaticValueRef` = 16 B/elem, 4 tables) | **Override Spec 19**: Replace with canonical content-interned **`StaticTupleNode`** (`Positional(Box<[StaticValueId]>)` / `Labeled(Box<StaticLabeledTuple>)`, 4 B/elem, `size_of == 24 B`) | Fixes **critical soundness bug** where `exact((10, 20, 30)[1..3]) <: exact((20, 30))` is refuted at `relation.rs:1295`, fixes cold-vs-artifact divergence, cuts static tuple RAM by **3.1×–3.9×**, halves store tables, adds missing `StaticEvalLimits` budget charging |
| **R3** | `VM::metadata_sequences: Vec<MetadataSequencePlans>` append-only side-table + `u32` ID + `pools().first()` bug (`descriptor_materialize.rs:385,407,424`) + deep `DescriptorPlan::clone()` | Embed **`Arc<MetadataSequence>`** directly in 16-byte `MetadataTupleObject`, carry explicit owning `MetadataPoolId` (deleting all `pools().first()` lookups), add **`CommittedPoolTypeArgs { pool, nodes: Box<[TypeNodeId]> }`**, add ABA-safe GC-weak `metadata_element_cache`, plus optional compiler-authenticated `ReflectTupleCount`/`ReflectTupleLookup` | Eliminates unbounded VM memory leak and `u32` exhaustion via automatic GC `Arc` drop, fixes cross-package reflection bug (`pools().first()`), avoids upfront `DescriptorPlan` allocation at acquisition, gives O(1) repeated reads with zero GC retention, and delivers true 0-carrier P10/P11 |
| **R4** | `ProductPlanner` baseline bugs **O-A01..O-A04** (`product_opt.rs`, `expr.rs:1955`) | Fix all four baseline defects before adding virtual-rest planning: shape-relative `0`-based `build_virtual_shape` (**O-A01**), exact-depth walk + `emit_virtual_projection` replacing `.unwrap_or(0)` (**O-A02**), `ProductOptimizationMode::Disabled` guard on `ephemeral_projections` (**O-A03**), and `has_represented_slots` rejection for root & nested `@Represent` `Data` constructors (**O-A04**) | Eliminates silent double-offset miscompilation, silent slot-0 type confusion on nested ephemeral projections, disabled-mode bypass, and skipped storage-representation hooks |
| **R5** | Ad-hoc bytecode peephole `VM::try_elide_virtual_rest_count` (`dispatch.rs:520-580`) | **Delete completely**; replace with chunk-materialized RIF-certified **`VirtualRestSummary`** (Layer 1) + **Pinned-Stack `ActiveRestWindow`** (Layer 2) using `RestLabels::Inline { len: u8, syms: [Symbol; 4] }` and `Vec::extend_from_within` | Fixes 4 live miscompilation bugs (`Complete` ignores `fixed_labels`, `Split` conflates lanes & misses labeled slot, raw selector matching, bypasses checked/env boundaries); pinned-stack layout eliminates `rotate_left` data movement (`O(1+F+L)` vs `O(1+F+P+L+K)`), keeps `CallFrame: Copy`, zero heap alloc for `<= 4` rest labels, and zero-alloc `ForwardVirtualRest` (P08) |
| **R6** | `FinishTuplePack` unrooted `take_parts()` + zip/unzip + `ProductLayoutSpec` rebuild (`product/mod.rs:225`) & `BuildStaticTuple` pop/reverse `Vec` (`dispatch.rs:6803`) | Introduce RAII **`TempRootGuard`**, sealed **`CompletedArguments`** token from `ArgumentBuilderObject::finish`, single-pass **`ProductStorage::from_two_lanes`**, O(1) `ProductLayoutRegistry::get_or_register_all_value(arity)`, and in-place stack-slice **`finish_tuple_from_spec_stack_slice`** | Guarantees GC rooting across all tuple construction & reflection boundaries, enforces label uniqueness via Rust's type system, eliminates intermediate `Vec` zip/unzip/concat/reverse allocations, and achieves P13 |
| **R7** | `InvokePack` / `SuperSendPack` / `InvokeSubscriptSetPack` selector string encode -> decode round-trip (`dispatch.rs:376-409, 6553-6734`) | Add bounded `VM::dynamic_selector_cache` keyed by `(base, kind, positionals, labels)` (with zero-alloc borrowed lookup) and construct `InvocationLayout` directly from lanes | Eliminates `encode_selector` -> `decode_selector` string allocation and parsing on every dynamic call (P09) |
| **R8** | Always-on ungated `VM::metadata_element_reifications` & `VM::virtual_rest_elisions` (`vm/mod.rs:610-613`) | Move all tuple/rest/metadata counters into `#[cfg(feature = "runtime-counters")] RuntimeCounters::tuple: TuplePhysicalCounters` | Restores zero-cost release-build contract (`RTO-001`) |
| **R9** | `tuple.telos` `raw*` wrapper layer, orphaned `TupleLabeledSize`, missing `TupleAt`, and 25-opcode pattern linear-search loop (`patterns.rs:615-674, 1121-1174`) | Promote `size`, `positionalSize`, `labeledSize`, `positionals`, `labeled`, `labelAt(_)` to **direct public natives**, add **`RuntimeIntrinsicOperation::TupleAt`** (P05/Spec 12), add **`Bytecode::TryGetTupleLabel { label: u16 }`**, and retire `Entries`, `rawFromList`, `rawSlice`, `rawAtChecked`, `access`, `[_:default:]`, `get(_:orElse:)`, `doesNotUnderstand` | Shrinks labeled tuple pattern matching from 25 opcodes to 2, removes `Tuple` from `CertifiedWrapper` ceremony, wires `TupleLabeledSize` + `TupleAt` directly into RIF fast lanes, and completes the final `Tuple` surface |
| **R10** | Ticket 21 hardcoded `VERIFIED_REGISTRY_SOURCE` / `VERIFIED_REGISTRY_CATALOG` / `== 51` (`runtime_intrinsic.rs:390-580`) & positional-only `MetadataValue::Tuple` (`metadata_value.telos:35`) | Replace hardcoded digest receipts with **dynamic catalog bijection** + `LoadedUniverseArtifact`-leased `Arc<RuntimeIntrinsicRegistry>`; upgrade `MetadataValue::Tuple` to `(*: MetadataTupleEntry)` (`Positional` / `Labeled`) | Zero-rot intrinsic registry that never breaks on Universe edits or new intrinsics while preserving strict artifact/host agreement and nested-world isolation; full labeled-tuple parity in source metadata reflection |
| **R11** | 710 Rust + 555 Telos residual references to proper `Pack` across 6 crates & 13 packages | Execute complete two-phase deletion of proper `Pack` (ecosystem `.telos` first, then core/semantic/type-meta/artifact Rust) while **strictly preserving** all private kinded lane machinery (`TypePack`, `LabeledTypePack`, `CompleteTypePack`, `PackRepr`, `ArgumentBuilderObject`) | Eliminates dual `Pack`/`Tuple` runtime/semantic/artifact surface cleanly; bumps `TYPE_METADATA_SCHEMA_VERSION` `27 -> 28`, `SEMANTIC_WORLD_SCHEMA` `V68 -> V69`, `EXECUTABLE_SCHEMA` `V44 -> V45` |

---

## 1. VM Heap Arena De-Bloat & Compact Product Storage Layout

### 1.1 Exact Live Bloat Diagnosis
In [`telos-core/src/heap/object.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/object.rs#L198-L289), `Object::Family(FamilyObject)` is the **only** large object left unboxed inline in `enum Object`. Every peer (`Class`, `Method`, `Module`, `Closure`, `BoundMethod`, `Fiber`, `UnboundFamily`, `SelectorPattern`, `MethodFamily`, `Record`, `Data`, `AdtCase`, `Typing`, `Existential`) is `Box<...>`.

`FamilyObject` holds `receiver: Value` (16 B) + `spec: FamilySpec` (16 B) + `restricted_scope: Option<Arc<_>>` (8 B) + `exact_authority: Option<ExactFamilyAuthority>` (24 B) + `pattern_authority: Option<PatternFamilyAuthority>` (24 B) + `conditional: Arc<[_]>` (16 B) + `trait_dispatch: Option<Arc<_>>` (8 B) ≈ **112–120 B**, inflating `size_of::<Object>()` to **128 B** for EVERY single `SlotMap` entry in the entire VM heap!

Meanwhile, in [`telos-core/src/product/storage.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/storage.rs#L7-L52), `ProductStorage { layout: ProductLayoutId, words: ProductWords }` pays 4 B of alignment padding (`4 + 4 pad + 24 = 32 B`), which in turn forces [`TupleObject`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/tuple.rs#L25-L28) `{ descriptor: RuntimeAnonymousProductDescriptorId, storage: ProductStorage }` to `4 + 4 pad + 32 = 40 B`.

### 1.2 Surgical Layout Compression
1. **Box `Object::Family(Box<FamilyObject>)`** in [`telos-core/src/heap/object.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/object.rs#L198):
   - Update [`telos-core/src/heap/mod.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/mod.rs) (`alloc_family`), [`accessors.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/accessors.rs) (`as_family`), [`trace.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/trace.rs), and `Object::Family(family)` matches (mechanical deref `family.as_ref()` / `Box::new(...)`).
2. **Fold `ProductLayoutId` into `ProductWords`** in [`telos-core/src/product/storage.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/storage.rs#L7-L52):
   ```rust
   #[derive(Debug, Clone)]
   enum ProductStorageInner {
       /// 1 B tag + 1 B len + 2 B pad + 4 B layout + 16 B words = 24 B total.
       Inline {
           layout: ProductLayoutId,
           len: u8,
           words: [u64; 2],
       },
       /// 1 B tag + 3 B pad + 4 B layout + 16 B fat pointer = 24 B total.
       Heap {
           layout: ProductLayoutId,
           words: Box<[u64]>,
       },
   }

   /// Word-packed storage buffer for one product instance (24 bytes exact).
   #[derive(Debug, Clone)]
   pub struct ProductStorage {
       inner: ProductStorageInner,
   }
   ```
   - `ProductStorage::layout_id(&self)` reads `layout` directly from either arm; `PartialEq`, `Eq`, and `Hash` compare `(self.layout_id(), self.words())` identically to today.
   - Zero API breakage for `TupleObject`, `DataObject`, or `RecordObject`, while shrinking `ProductStorage` from **32 B -> 24 B** and `TupleObject` from **40 B -> 32 B** (also shrinking boxed `DataObject` and `RecordObject` by 8 B each!).

### 1.3 Verified `size_of` Budget & Compile-Time Assertions (64-bit)

| Type | Before | After | Status |
|---|---|---|---|
| `ProductStorage` | 32 B | **24 B** | Inline (`TupleObject`, `DataObject`, `RecordObject`) |
| `TupleObject` | 40 B | **32 B** | Unboxed inline in `Object` |
| `TupleSliceObject` | 24 B | **24 B** | Unboxed inline in `Object` |
| `MetadataTupleObject` | 12 B (+ leaked VM side-table) | **16 B** (`Arc<MetadataSequence>` inline) | Unboxed inline in `Object` |
| `RangeObject` | 40 B | **40 B** | Largest remaining unboxed variant (`2 × Value + bool`) |
| `InstanceObject` / `StringObject` / `BlockObject` / `BufferObject` / `LargeInt` | 32 B | **32 B** | Unboxed inline in `Object` |
| `Object::Family` payload | ~120 B (unboxed!) | **8 B** (`Box<FamilyObject>`) | Boxed (matching `UnboundFamily`/`MethodFamily`) |
| **`size_of::<Object>()`** | **128 B** | **48 B** | **2.67× reduction across entire VM heap!** |

Add hard compile-time guards in [`telos-core/src/heap/tuple.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/tuple.rs) and [`telos-core/src/heap/object.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/object.rs):
```rust
const _: () = assert!(std::mem::size_of::<crate::product::ProductStorage>() == 24);
const _: () = assert!(std::mem::size_of::<TupleObject>() == 32);
const _: () = assert!(std::mem::size_of::<TupleSliceObject>() == 24);
const _: () = assert!(std::mem::size_of::<MetadataTupleObject>() == 16);
const _: () = assert!(std::mem::size_of::<Object>() <= 48);
```

---

## 2. Canonical `StaticTupleNode` Arena in `StaticValueStore` (Spec 19 Override)

### 2.1 Root Cause of Live Soundness & Memory Failures
1. **Broken canonical `StaticValueId` identity**: In [`telos-semantic/src/static_value/store.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L178-L184), `StaticTupleData` derives `Eq, Hash, Ord` over `{ backing: StaticTupleBackingId, positional_start, positional_len, labeled_start, labeled_len }`. `intern_tuple_slice` ([`store.rs:1257-1305`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L1257-L1305)) retains parent `backing: B0` yielding `StaticValueId(V1)`, while `intern_tuple_lanes` ([`store.rs:1195-1251`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L1195-L1251)) creates `backing: B1` yielding `StaticValueId(V2)` with **`V1 != V2`**.
2. **Type-system refutation**: `TypeStore::exact` ([`types/store.rs:2047-2055`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/store.rs#L2047-L2055)) interns `TypeData::Exact(V1)` != `TypeData::Exact(V2)`. Subtyping at [`types/relation.rs:1295-1301`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1295-L1301) compares `sub_val == sup_val` and **falsely refutes `exact((10, 20, 30)[1..3]) <: exact((20, 30))`** and splits generic instantiations `Foo<(10, 20, 30)[1..3]>` != `Foo<(20, 30)>`.
3. **Cold-vs-artifact divergence**: `import_value_metered` ([`store.rs:807-820`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L807-L820)) and artifact loading ([`static_value/artifact.rs:1020-1026`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/artifact.rs#L1020-L1026)) flatten slices into fresh dense backings, making incremental/imported/artifact builds disagree with cold analysis.
4. **4× element bloat & missing DoS budget**: `StaticTupleBacking` stores 16-byte `StaticValueRef`s (duplicating the parent store's own `StaticValueStoreId` in every element!) across 4 arena/map tables, and `Work::FinishStaticTupleSlice` ([`static_eval/machine.rs:5250`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_eval/machine.rs#L5250)) omits `self.charge_value_size(...)`.

### 2.2 Canonical `StaticTupleNode` Design & Memory Proof

Delete `StaticTupleBackingId`, `StaticTupleBacking`, `StaticTupleData`, and all four backing tables (`tuple_backings`, `tuple_backing_ids`, `frozen.tuple_backings`, `frozen.tuple_backing_to_id`) in [`telos-semantic/src/static_value/store.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L153-L195). Replace with:

```rust
/// Canonical immutable labeled static tuple payload (heap-allocated only when `labels.len() > 0`).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticLabeledTuple {
    /// Count of leading positional elements in `values`.
    /// Invariant: `positional_len as usize + labels.len() == values.len()` and `!labels.is_empty()`.
    pub positional_len: u32,
    /// Contiguous store-local element IDs: `[pos_0..pos_{p-1}, lab_val_0..lab_val_{l-1}]`.
    pub values: Box<[StaticValueId]>,
    /// Encounter-ordered unique label symbol IDs matching the labeled suffix of `values`.
    pub labels: Box<[StaticSymbolId]>,
}

/// Canonical immutable static tuple node stored in `StaticValueStore::tuples`.
/// Structural equality <=> canonical `StaticTupleId` <=> canonical `StaticValueId`.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaticTupleNode {
    /// Positional-only tuple (`labels` empty, `!values.is_empty()`).
    /// Single contiguous allocation of 4-byte `StaticValueId`s; zero label allocation.
    Positional(Box<[StaticValueId]>),
    /// Tuple with >= 1 labeled components (and >= 0 positional components).
    Labeled(Box<StaticLabeledTuple>),
}
const _: () = assert!(std::mem::size_of::<StaticTupleNode>() == 24);
```

#### Concrete Memory Comparison (64-bit)

| Structure / Scenario | Before (`StaticTupleBacking` + `StaticTupleData`) | After (`StaticTupleNode`) | Savings |
|---|---|---|---|
| Per-element footprint | `StaticValueRef` = 16 B | `StaticValueId` = **4 B** | **4.0× smaller** |
| Inline arena slot | `Backing` (48 B) + `Data` (20 B) = **68 B** | `StaticTupleNode` = **24 B** | **2.83× smaller** |
| Store tables | 2 `im::Vector` + 2 `LazyHashMap` + 4 frozen slices | 1 `im::Vector` + 1 `LazyHashMap` + 2 frozen slices | **50% fewer tables** |
| Positional 2-tuple `(1, 2)` | 68 B inline + 32 B heap = **100 B** (2 map entries) | 24 B inline + 8 B heap = **32 B** (1 map entry) | **3.1× smaller** |
| Positional 8-tuple | 68 B inline + 128 B heap = **196 B** | 24 B inline + 32 B heap = **56 B** | **3.5× smaller** |
| Positional 64-tuple | 68 B inline + 1,024 B heap = **1,092 B** | 24 B inline + 256 B heap = **280 B** | **3.9× smaller** |
| Mixed `(1, 2, a: 3, b: 4)` | 68 B inline + 72 B heap (3 allocs) = **140 B** | 24 B inline + 64 B heap = **88 B** | **1.6× smaller** |

#### Canonical Identity Proof
1. **Bijection**: Every non-empty static tuple has a unique `(positional_values: &[StaticValueId], labels: &[StaticSymbolId], labeled_values: &[StaticValueId])` representation; empty `(0, 0)` always normalizes to `StaticValueData::Unit`.
2. **Uniform interning**: `intern_tuple_lanes`, `intern_tuple_slice`, `import_value_metered`, `import_value_nested`, and `artifact::load` ALL construct `StaticTupleNode` from visible elements only and intern via the single `(frozen.find_tuple, self.tuple_ids)` table.
3. **Slice invariants**:
   - `pos_len == 0 && lab_len == 0` -> O(1) `self.intern_unit()`.
   - `pos_offset == 0 && pos_len == orig_pos && lab_offset == 0 && lab_len == orig_lab` -> O(1) return original `tuple_ref` (zero alloc).
   - Partial slice -> O(k) 4-byte/elem slice copy (skipping label-uniqueness recheck since parent labels are already unique!) + canonical interning. Because `StaticTupleNode` depends strictly on visible contents, `intern_tuple_slice((10, 20, 30), 1, 2, 0, 0) == intern_tuple_lanes([20, 30], [])` produces the **exact same `StaticTupleId` and `StaticValueId`** across direct construction, slicing, cross-store import, and artifact reload.
4. **DoS Budget & Zero-Alloc Static Lookup**:
   - In [`telos-semantic/src/static_eval/machine.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_eval/machine.rs#L5250) (`Work::FinishStaticTupleSlice`): call `self.charge_value_size(crate::static_eval::value_cost::tuple_shallow_bytes(new_arity))?` before `intern_tuple_slice`.
   - In [`machine.rs:5285-5298`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_eval/machine.rs#L5285-L5298) (`Work::FinishStaticTupleLookup`): delete the `Vec` allocation via `tuple_labeled(id)` and `String` clone; compare `StaticSymbolId` directly via `self.values.tuple_labels(id)?.iter().position(|&l| l == *sym)` (**zero allocations!**).
   - Provide zero-allocation ID-slice accessors on `StaticValueStore`: `tuple_positional_ids`, `tuple_labels`, `tuple_labeled_value_ids`, `tuple_value_id_at`, plus iterator adapters `tuple_positional_refs` / `tuple_labeled_refs` attaching `self.id` in registers.
   - Keep element recursion in `semantic_eq` (`store.rs:2452`) so IEEE `Float::NaN != Float::NaN` remains exact, while `TypeData::Exact` identity uses canonical `StaticValueId` equality.

---

## 3. 16-Byte `MetadataTupleObject`, `MetadataSequenceBacking`, Weak Cache, 0-Carrier P10/P11, & All 12 Parity/GC Fixes

### 3.1 Reclaimable 16-Byte `MetadataTupleObject` + Fixing the `pools().first()` Bug
Live defects in [`telos-core/src/typing/descriptor_materialize.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/descriptor_materialize.rs#L385-L506) and [`telos-core/src/vm/mod.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/mod.rs#L609):
1. `VM::metadata_sequences: Vec<MetadataSequencePlans>` is append-only, never deduplicated, never reclaimed by GC (`trace.rs:424` is a no-op), and overflows at `u32::MAX`.
2. `reify_descriptor_plan` (`line 407`), `reify_runtime_plan` (`line 424`), and `reify_runtime_type_callable_signature` (`line 385`) all hardcode `vm.typing_registry.pools().first()` — **always resolving pool 0 (Universe) instead of the metadata pool owning the reflected imported/user type!**
3. `materialize_metadata_tuple_element` (`lines 466-476`) deep-clones `DescriptorPlan` / `RuntimePlan` on every element read and re-materializes from scratch on repeated reads of the same index.

#### New Representation
In [`telos-core/src/typing/descriptor_materialize.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/descriptor_materialize.rs):
```rust
/// Committed immutable backing for lazy `MetadataTupleObject`s.
/// Every variant carries its owning `MetadataPoolId` — `pools().first()` is DELETED.
pub(crate) enum MetadataSequenceBacking {
    /// Zero-plan fast path for committed `TypeNode::Applied` / `Existential` arguments
    /// directly inside a loaded metadata pool (`4 B/arg`, ZERO `DescriptorPlan` build at acquisition!).
    CommittedPoolTypeArgs {
        pool: MetadataPoolId,
        nodes: Box<[TypeNodeId]>,
    },
    /// Pre-planned descriptor sequence (synthetic/specialized descriptors).
    Descriptors {
        pool: MetadataPoolId,
        plans: Box<[DescriptorPlan]>,
    },
    /// Pre-planned runtime descriptor sequence (`Generated`/`Surface`/`SurfaceOf`).
    Runtime {
        pool: MetadataPoolId,
        plans: Box<[RuntimePlan]>,
    },
}

/// Arc-shared immutable sequence with monotonic VM-local `uid` (prevents raw-pointer ABA aliasing
/// in the GC-weak `metadata_element_cache`).
pub(crate) struct MetadataSequence {
    pub(crate) uid: u64,
    pub(crate) backing: MetadataSequenceBacking,
}
```
In [`telos-core/src/heap/tuple.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/tuple.rs#L94-L103):
```rust
#[derive(Clone)]
pub struct MetadataTupleObject {
    pub(crate) sequence: std::sync::Arc<crate::typing::descriptor_materialize::MetadataSequence>,
    pub start: u32,
    pub len: u32,
}
const _: () = assert!(std::mem::size_of::<MetadataTupleObject>() == 16);
```
- **Delete `VM::metadata_sequences`** (`vm/mod.rs:609`, `bootstrap.rs`, `gc.rs:176`). GC sweeping the last `Object::MetadataTuple` drops the `Arc<MetadataSequence>` automatically!
- **Eager Validation without `DescriptorPlan` Allocation (`CommittedPoolTypeArgs`)**:
  - When reifying `TypeNode::Applied { arguments, .. }` / `Existential { arguments, .. }` directly from a committed `LoadedSemanticMetadata` pool, run a lightweight zero-allocation `validate_pool_type_node(vm, &loaded.bundle, node_id, &mut in_progress)` check directly against the pool tables. If all argument nodes validate, allocate `MetadataTupleObject` backed by `MetadataSequenceBacking::CommittedPoolTypeArgs { pool, nodes: arguments.into() }` (**zero `DescriptorPlan` allocations at acquisition**, identical eager-error contract if any argument is `Blocked` or `CyclicConstructor`!).
  - When a `DescriptorPlan` or `RuntimePlan` sequence is already constructed, store `Descriptors { pool, plans }` / `Runtime { pool, plans }` carrying the exact owning `pool: MetadataPoolId` (resolved via `vm.typing_registry.get_pool(pool)`).
  - Fix `reify_descriptor_plan(vm, pool, plan)`, `reify_runtime_plan(vm, pool, plan)`, and `reify_runtime_type_callable_signature(vm, handle)` to pass the owning `MetadataPoolId` (from `handle`'s pool or declaration's owning pool via `lookup_declaration_metadata`, NEVER `pools().first()`!).
- **ABA-Safe GC-Weak `metadata_element_cache` (O(1) Repeated Reads, Zero GC Retention)**:
  - On `VM`:
    - `next_metadata_sequence_uid: u64` (monotonic counter starting at 1).
    - `metadata_element_cache: HashMap<(u64, u32), Value>` (capped at 4096 entries; cleared or evicted when over capacity).
    - Optional weak-value sequence dedup table on `RuntimeTypingRegistry`: `HashMap<(MetadataPoolId, TypeNodeId), Weak<MetadataSequence>>` so repeated `reflect<Map<String, Int>>()` shares one `Arc<MetadataSequence>` until GC collects all holders!
  - In `materialize_metadata_tuple_element(vm: &mut VM, seq: &Arc<MetadataSequence>, abs_index: u32) -> PhResult<Value>`:
    1. Check `vm.metadata_element_cache.get(&(seq.uid, abs_index))`: if present AND `val.gc_obj_ref().is_none_or(|id| vm.heap.contains(id))`, increment `vm_counter!(vm, tuple.metadata_element_cache_hits)` and return `Ok(val)` in **O(1)** (0 allocations, 0 reifications!).
    2. On miss: `let seq = Arc::clone(seq);` (8-byte refcount bump, **zero deep clone**!), increment `vm_counter!(vm, tuple.metadata_element_reifications)`, materialize according to `seq.backing`:
       - `CommittedPoolTypeArgs { pool, nodes }` -> `reify_pool_type_node(vm, *pool, nodes[abs_index as usize])`
       - `Descriptors { pool, plans }` -> `reify_descriptor_plan(vm, *pool, &plans[abs_index as usize])`
       - `Runtime { pool, plans }` -> `reify_runtime_plan(vm, *pool, &plans[abs_index as usize])`
    3. Cache `(seq.uid, abs_index) -> val` in `vm.metadata_element_cache` (if `< 4096`) and return `val`.
  - **GC Sweep Integration ([`telos-core/src/vm/gc.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/gc.rs))**:
    - **NEVER** trace `metadata_element_cache` in `collect_roots`.
    - Immediately after `self.heap.sweep(...)`, execute:
      `self.metadata_element_cache.retain(|_, v| v.gc_obj_ref().is_none_or(|id| self.heap.contains(id)));`
    - Because keys use monotonic `uid: u64` (never reused!), a freed-and-reallocated `Arc` address can **never** alias a stale cached entry.

### 3.2 Compiler-Authenticated True 0-Carrier P10 / P11 (`ReflectTupleCount` & `ReflectTupleLookup`)
`MetadataTupleObject` + `CommittedPoolTypeArgs` + weak cache already gives 0 element reifications for P10 and 1 (cached O(1)) for P11 across *arbitrary* reflection expressions. To achieve **true 0-carrier P10/P11** (not even allocating `TypeDescriptor::Applied` or `MetadataTupleObject` on direct reflect-and-project idioms):
- Add two compiler-authenticated bytecodes in [`telos-core/src/bytecode.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/bytecode.rs) (gated on `ProductOptimizationMode::Enabled` and authenticated strictly by semantic lowering's `RuntimeTypeReflectionSpec`, NEVER by source spelling!):
  1. `Bytecode::ReflectTupleCount { recipe: u16 }`: instantiates `recipe` in the active frame's `type_environment`; if the resulting `RuntimeTypeRef` is `TypeNode::Applied { arguments, .. }` (or `Existential` / `RuntimeOverlayTypeNode::Applied`), pushes `Value::int(arguments.len() as i64)` directly (**0 heap allocations, 0 carriers, 0 reifications!**); otherwise falls back to error/deopt path.
  2. `Bytecode::ReflectTupleLookup { recipe: u16 }`: pops `index: Int`, instantiates `recipe`, resolves the `index`-th argument `RuntimeTypeRef` directly (supporting negative indexing & raising `IndexError` identically to `Tuple#[_: Int]`), and calls `reify_runtime_type` ONLY on that single argument (**0 `TypeDescriptor::Applied` / `MetadataTupleObject` carriers!**).
- Compiler emission (only when semantic lowering certifies that `TypeDescriptor.reflect<T>()` feeds directly into a non-escaping `match ... { TypeDescriptor::Applied(_, args) => args.size | args[idx] }` with `T` statically known to be an `Applied` constructor or with a checked fallback arm).

### 3.3 RAII `TempRootGuard` & All 12 `MetadataTupleObject` Parity / GC-Rooting Fixes

First, add RAII `TempRootGuard<'vm>` in [`telos-core/src/vm/gc.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/gc.rs) (auto-restoring `truncate_temp_roots(saved_depth)` on `Drop`, panic-safe and early-`?`-safe) and shared carrier helpers in [`telos-core/src/product/view.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/view.rs):
- `VM::tuple_lane_lens(&self, value: Value) -> Option<(usize, usize)>` — O(1), 0 reifications for `Unit`, `TupleObject`, `TupleSliceObject`, `MetadataTupleObject`.
- `VM::snapshot_any_tuple_lanes(&mut self, value: Value) -> PhResult<Option<(Vec<Value>, Vec<(Symbol, Value)>)>>` — uniform materialization across all 4 carriers; caller protects returned values with `TempRootGuard` whenever any subsequent allocation/re-entry occurs.

Surgical fixes for all **12 broken sites**:

| # | File & Live Site | Live Bug | Exact Fix |
|---|---|---|---|
| **1** | [`vm/exactness.rs:203-229`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/exactness.rs#L203-L229) | Unrooted `lhs_vals` across `rhs` materialization (GC hazard!) + eager materialization on length/label mismatch | 1) Compare `tuple_lane_lens` FIRST (0 reifications on mismatch); 2) If both `MetadataTuple` with `Arc::ptr_eq(&l.sequence, &r.sequence) && l.start == r.start && l.len == r.len` -> O(1) `Ok(true)` (0 reifications); 3) Compare labels before elements; 4) Wrap in `TempRootGuard`, materialize element-by-element lazily via `Work::CompareTupleAt { lhs, rhs, index, len }` so mismatch at index 0 reifies only index 0 with every live `Value` rooted! |
| **2** | [`vm/dispatch.rs:5649-5663`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L5649-L5663) (`GetTupleSlot`) | Rejects `MetadataTupleObject` | Handle `as_metadata_tuple(id)`: reject `labeled || index as u32 >= meta.len`, else `materialize_metadata_tuple_element(self, &meta.sequence, meta.start + index as u32)?` (1 reification, cached O(1) on repeat -> preserves P11!) |
| **3** | [`typing/membership.rs:555-582`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/membership.rs#L555-L582) (`check_structural_product`) | Rejects `MetadataTupleObject` | Check O(1) shape (`actual_pos = meta.len`, `actual_lab = 0`) FIRST -> immediate `NotMember` (0 reifications) on label/arity mismatch; wrap in `TempRootGuard` and lazily materialize & check element-by-element, short-circuiting on first `NotMember` |
| **4** | [`typing/membership.rs:814-852`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/membership.rs#L814-L852) (`value_matches_static_value_node`) | Rejects `MetadataTupleObject` | Check length / empty-labeled shape FIRST (0 reifications on mismatch), then lazy element-by-element matching under `TempRootGuard` |
| **5** | [`vm/dispatch.rs:114-132`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L114-L132) (`positional_lane` for `*`) | Falls back to slow `iter` path | Change receiver to `&mut self` (or handle directly in `try_append_tuple_positionals`), materialize via `materialize_metadata_tuple_all` under `TempRootGuard` |
| **6** | [`vm/dispatch.rs:283, 342`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L283) (`snapshot_labeled_lane` / `snapshot_record_fields` for `**`) | Rejects `MetadataTupleObject` | `Object::MetadataTuple(_) => Ok(Vec::new())` (**0 reifications!**) |
| **7** | [`vm/dispatch.rs:6481, 6504`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L6481-L6514) (`PackExpandComplete` for `***`) | Rejects `MetadataTupleObject` with `InvalidStarStarStarOperand` | Root `builder` & `operand` in `TempRootGuard`, accept `Object::MetadataTuple(_)`: 0 labeled entries, push `materialize_metadata_tuple_all(self, id)?` positionals into builder |
| **8** | [`primitive/block.rs:152-191`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/block.rs#L152-L191) (`Function::call(with:)`) | Only checks `Object::Tuple \| Object::TupleSlice` | Replace with `vm.snapshot_any_tuple_lanes(packed)?` under `TempRootGuard` (rooting `receiver` and `packed`) |
| **9** | [`vm/dispatch.rs:7339-7383`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L7339-L7383) (`Bytecode::TypeTestAnyOf`) | Rejects `MetadataTupleObject` | Use `snapshot_any_tuple_lanes` under `TempRootGuard` (rooting `subject`) |
| **10** | [`artifact/capture.rs:1011, 1167-1198`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/artifact/capture.rs#L1167-L1198) (`capture_product`) | Rejects `MetadataTupleObject` | Materialize via `materialize_metadata_tuple_all` under `TempRootGuard` and capture `ConstantRecipeV1::Tuple { positionals, labels: vec![], labeled_values: vec![] }` |
| **11** | [`value/render.rs:130-132`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/value/render.rs#L130-L132) & [`typing/descriptor_project.rs:131-147`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/descriptor_project.rs#L131-L147) | Leaks `(<metadata-tuple len={}>)` & `positionals_imm` rejects `MetadataTuple` | Add non-allocating `format_metadata_sequence_element(vm, &meta.sequence, idx)` in `render.rs`; audit & delete `positionals_imm` or route all callers through `positionals(&mut VM)` |
| **12** | [`primitive/tuple.rs:1003-1076`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs#L1003-L1076) (`positionals`, `labeled`, `labelAt`, `rawSlice`) | `positionals`/`labeled` eagerly clone `Vec` & reject `MetadataTuple`; `labelAt` misreports `TypeError`; `rawSlice` is dead | `positionals`: O(1) `*receiver` for `MetadataTuple` (**0 reifications**), O(1) `finish_tuple_slice(vm, *receiver, 0, pos_len, 0, 0)` for `Tuple`/`TupleSlice`; `labeled`: O(1) `Value::unit()` for `Unit`/`MetadataTuple`, O(1) `finish_tuple_slice(..., 0, 0, 0, lab_len)` for `Tuple`/`TupleSlice`; `labelAt`: explicit `MetadataTuple` arm raising `IndexError("Tuple label index out of range")`; **delete `tuple_raw_slice`** |

---

## 4. Product Optimizer Fixes (O-A01..O-A04), Virtual Rest (`ActiveRestWindow`), `CompletedArguments`, `InvokePack`, & Gated Counters

### 4.1 Product Optimizer Baseline Fixes (O-A01..O-A04)

Before extending [`telos-core/src/compiler/lib/product_opt.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/product_opt.rs) with virtual rest planning, fix all four verified live miscompilation defects:

1. **O-A01 — Nested Virtual Product Double-Offset Bug** ([`product_opt.rs:287, 337, 419, 466, 509`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/product_opt.rs#L287-L539)):
   - *Live defect*: `build_virtual_shape(&self, expr, current_leaf_offset, depth)` passes parent `leaf_offset` into recursive calls, storing absolute offsets inside child `VirtualComponentPlan`s, while `scalar_offset_for_path` (`line 92`), `subshape_offset_for_path` (`line 128`), `compile_virtual_constructor_into_slots` (`lines 1168, 1208, 1258, 1324, 1384`), and `emit_virtual_materialization` (`lines 1447, 1506, 1555`) ALSO add `parent_leaf_offset + child_offset` -> **every nested product at offset `k > 0` reads/writes slot `2*k + sub`!**
   - *Fix*: Remove `current_leaf_offset: u16` from `build_virtual_shape(&self, expr: &Expr, depth: usize)` completely! Every `VirtualShapePlan` starts its local `leaf_offset` at `0`, making `parent_leaf_offset + child_relative_offset` exact at all nesting depths.

2. **O-A02 — Ephemeral Projection `.unwrap_or(0)` Silent Type Confusion & Unbounded Walk** ([`compiler/lib/expr.rs:1943-1959`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/expr.rs#L1943-L1959)):
   - *Live defect*: `shape.scalar_offset_for_path(&path).unwrap_or(0)` silently emits `GetLocal(head_slot + 0)` whenever `path` projects a `NestedProduct` subshape (returning a scalar leaf instead of the nested product!), and `while let Expr::GetProperty(gp) = curr` walks past non-data receiver `GetProperty` expressions.
   - *Fix*: Walk **exactly `path.len()`** `Expr::GetProperty` steps to reach the constructor root `curr`. Replace `scalar_offset_for_path(&path).unwrap_or(0)` with `self.emit_virtual_projection(&ActiveVirtualProduct { binding: None, head_slot, leaf_count: shape.leaf_count, shape, materialization_spec: None }, &path, get_prop.range)?` — handling both scalar leaves and nested-product rematerialization, and returning `Err(CompilerError)` if a path is ever invalid.

3. **O-A03 — `ProductOptimizationMode::Disabled` Bypass on Ephemeral Projections** ([`product_opt.rs:568, 757-761`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/product_opt.rs#L756-L762)):
   - *Live defect*: `ephemeral_projections` is recorded and exported even when `self.mode == ProductOptimizationMode::Disabled`.
   - *Fix*: Guard recording at `product_opt.rs:757` with `if self.mode == ProductOptimizationMode::Enabled` AND force `ephemeral_projections: BTreeMap::new()` in `finish_plan` when `self.mode == ProductOptimizationMode::Disabled`.

4. **O-A04 — Unguarded Represented (`@Represent`) `Data` Constructors & Nested Children** ([`product_opt.rs:303-365, 402-447`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/product_opt.rs#L303-L448), [`modules/semantic_lowering.rs:408-423`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/modules/semantic_lowering.rs#L408-L423)):
   - *Live defect*: Scalar replacement skips `Bytecode::ConstructData` (`start_represented_data_build`) and `Bytecode::GetDataComponent` (`start_represented_data_slot_read`) for `data` types with `@Represent` storage hooks — both at the root and as nested children inside tuples/records/data!
   - *Fix*: Add `pub has_represented_slots: bool` to `DataConstructionLoweringSpec` (computed canonically in `semantic_lowering.rs` from declaration representation metadata and serialized in `ExecutableImage` V45). In `ProductPlanner::build_virtual_shape` (both `AssociatedInvoke`/`MethodCall` and `RecordConstruction`), immediately `if construction.has_represented_slots { return None; }`.

---

### 4.2 Two-Layer Virtual Rest Architecture: Certified `VirtualRestSummary` + Pinned-Stack `ActiveRestWindow`

**Delete** `VM::try_elide_virtual_rest_count` ([`telos-core/src/vm/dispatch.rs:520-580`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L520-L580)) and both ad-hoc call sites (`dispatch.rs:499-503`, `send.rs:3676-3684`).

#### Layer 1: Zero-Frame Count Fast Path (`Chunk::virtual_rest_summary`)
In [`telos-core/src/chunk.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/chunk.rs), compute non-serialized runtime overlay `virtual_rest_summary: Option<VirtualRestSummary>` during `materialize_runtime_overlays` / method compilation:
```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VirtualRestLane { Positional, Labeled, Complete }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VirtualRestCountOp { Size, PositionalSize, LabeledSize }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct VirtualRestSummary {
    pub lane: VirtualRestLane,
    pub op: VirtualRestCountOp,
}
```
- **Certification Rules (`Chunk::compute_virtual_rest_summary(&self, rest: &RestLayout)`)**:
  1. Exact slot-to-lane mapping verified against `RestMode`:
     - `RestMode::Positional { param_index }` -> `[(1 + fp, Positional)]` (assert `param_index as usize == fp`).
     - `RestMode::Labeled { param_index }` -> `[(1 + fp + fl, Labeled)]` (assert `param_index as usize == fp + fl`).
     - `RestMode::Complete { param_index }` -> **`[(1 + fp + fl, Complete)]`** (fixes Bug 1 where `fixed_labels` was omitted!).
     - `RestMode::Split { positional_param_index, labeled_param_index }` -> **`[(1 + fp, Positional), (1 + fp + 1 + fl, Labeled)]`** (fixes Bug 2: recognizes BOTH slots with independent lanes!).
  2. Match **ONLY** RIF-certified bytecode (NEVER `GetLocalChecked`, NEVER `InvokeSpecialized`, NEVER raw selector names — fixes Bugs 3 & 4!):
     - `[Bytecode::GetLocal(slot), Bytecode::RuntimeIntrinsic { site, operands: 1 } | Bytecode::TryRuntimeIntrinsic { site, operands: 1, .. }, Bytecode::Return]` (allowing dead cold fallback after `Return` when `TryRuntimeIntrinsic` jumps past `Return`) where `self.resolved_runtime_intrinsic(site)` has executor `TupleSize | TuplePositionalSize | TupleLabeledSize`.
     - Verify `self.executable_semantics.send_sites` has no checked boundary at the call IP.
  3. Dispatch-site guard (in `call_rest_method_as_with_environments_at_site` and `send.rs:3676`):
     - Require `self.product_optimization_mode == Enabled`, `rest.accepts(positional_count, labels)`, `method.attribute_chain.is_none()`, `send_site.is_none()`, `type_environment.is_empty()`, `conformance_environment.is_empty()`, `existential_erase_evidence.is_none()`.
     - Compute `(res_pos, res_lab)` strictly from `summary.lane`, truncate to `receiver_idx`, push `Value::int(count as i64)`, record `vm_counter!(self, tuple.virtual_rest_elisions)`.

#### Layer 2: Pinned-Stack `ActiveRestWindow` for Immediate & Repeated Forwarding (P08)
**Adjudication vs `rotate_left`**: Keeping incoming rest arguments **pinned in place** below `frame.stack_offset` strictly dominates `rotate_left`:
- `rotate_left` moves `O(1 + F + P + L + K)` 16-byte `Value`s (and requires two rotations when `L > 0`).
- **Pinned-Stack `ActiveRestWindow`** moves **0 bytes of rest arguments** (`O(1 + F + L)` — copying only `self` + fixed params above `incoming_end`), preserves 100% standard local-slot numbering for `self`/fixed params/body locals, keeps `CallFrame: Copy`, traces all rest values automatically via `VM::stack`, and enables overlap-safe zero-allocation forwarding via `Vec::extend_from_within`!

```text
Incoming stack at receiver_idx (= caller_truncate_to):
  [ self_in,  fp_0..fp_{F-1},  rp_0..rp_{P-1},  fl_0..fl_{L-1},  rl_0..rl_{K-1} | self, fp_0..fp_{F-1}, <unit>, fl_0..fl_{L-1}, <unit?> ]
    ^                          ^                                 ^                ^
    caller_truncate_to         pos_start (pinned!)               lab_start        frame.stack_offset (= incoming_end)
                               len = P                           len = K          (normal callee locals start here!)
```

- **Data Structures**:
  1. In [`telos-core/src/frame.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/frame.rs#L104): add 1 `Copy` field `pub(crate) virtual_rest_window: u32` (`u32::MAX` = none) — `CallFrame` remains `Copy`.
  2. In [`telos-core/src/vm/mod.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/mod.rs) and mirrored in [`telos-core/src/heap/fiber.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/fiber.rs#L74) (swapped O(1) on fiber park/resume alongside `stack`/`frames`/`open_upvalues`):
     ```rust
     /// Compact inline-first storage for rest labels; zero heap alloc for <= 4 rest labels.
     #[derive(Clone, Debug)]
     pub(crate) enum RestLabels {
         Inline { len: u8, syms: [Symbol; 4] },
         Heap(Box<[Symbol]>),
     }

     #[derive(Clone, Debug)]
     pub(crate) struct ActiveRestWindow {
         pub frame_index: usize,
         pub caller_truncate_to: usize,
         pub pos_start: usize,
         pub pos_len: u32,
         pub lab_start: usize,
         pub labels: RestLabels,
     }
     ```
- **Exact Unwind Integration (Audited Across All 5 Live Frame-Pop Sites)**:
  - Add helper `VM::release_virtual_rest_window(&mut self, popped: &CallFrame) -> usize` (pops matching `ActiveRestWindow` if `popped.virtual_rest_window != u32::MAX` and returns `window.caller_truncate_to`, else `popped.stack_offset`) and `VM::unwind_virtual_rest_windows_to(&mut self, target_frames_len: usize) -> Option<usize>`.
  - Wire into all 5 runtime unwind sites:
    1. [`dispatch.rs:6181-6187`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L6181-L6187) (`Bytecode::Return`): `let truncate_to = self.release_virtual_rest_window(&popped); self.close_upvalues_from(truncate_to); self.stack.truncate(truncate_to);`
    2. [`dispatch.rs:1588`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L1588) (exception handler unwind to `frames_len`): pop windows with `frame_index >= frames_len`.
    3. [`dispatch.rs:1602-1604`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L1602-L1604) (`ReturnNonLocal` unwind to `token.frame_index`): pop windows with `frame_index >= token.frame_index` and truncate to the outermost popped window's `caller_truncate_to` (or `home.stack_offset`).
    4. [`dispatch.rs:1814, 1939`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L1814) (fiber termination/failure): `virtual_rest_windows.clear()`.
    5. Fiber context switch (`park_current_fiber` / `resume_fiber` in `primitive/fiber.rs` / `vm/mod.rs`): `std::mem::swap(&mut self.virtual_rest_windows, &mut fiber.virtual_rest_windows)`.
- **GC & Upvalue Soundness Proof**:
  - Pinned rest values occupy `stack[caller_truncate_to..frame.stack_offset]` on the owning fiber's stack for the frame's entire lifetime (and park inside `FiberObject::stack`), so `collect_roots` ([`gc.rs:190-194`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/gc.rs#L190-L194)) traces every single rest argument automatically across fiber yields and GCs.
  - `ProductPlanner` forbids `virtual_rest_abi` whenever any rest parameter is captured by a closure (`captured == true`), so open upvalues only ever target slots `>= frame.stack_offset`, and `close_upvalues_from(truncate_to)` closes all frame upvalues cleanly on return/unwind.
- **4 Verified Bytecodes** (`telos-core/src/bytecode.rs` + `telos-compiler-artifact/src/executable/instruction.rs`):
  1. `VirtualRestCount { lane: u8, op: u8 }` -> pushes `Value::int(...)` in O(1), 0 alloc.
  2. `PackExpandVirtualRest { lane: u8 }` -> splits `&self.stack` and `&mut self.heap` to push pinned `pos`/`lab` slices straight into `ArgumentBuilderObject` (0 intermediate `Vec`, 0 `TupleObject`, supports **arbitrary repeated and mixed forwarding** `g(1, ***rest); h(***rest, k: 2)`!).
  3. `ForwardVirtualRest { base_name: u16, kind: DynamicSendKind, access: DynamicSendAccess, lane: u8 }` -> super-instruction for pure forwarding `target.g(***rest)` / `target.g(*rest)` / `target.g(**rest)`: copies pinned slices onto the top of `self.stack` via **`self.stack.extend_from_within(pos_start..pos_start + pos_len)`** and **`self.stack.extend_from_within(lab_start..lab_start + lab_len)`** (overlap-safe, zero `Vec` alloc, zero `ArgumentBuilder`, zero `TupleObject`!), resolves `selector` via `DynamicSelectorKey` cache, constructs `InvocationLayout` directly, and dispatches!
  4. `MaterializeVirtualRest { lane: u8 }` -> lazily constructs a `Tuple` on cold escape paths via `finish_tuple_prevalidated_lanes` + `TempRootGuard`.
- **Compiler Planning & Verifier**:
  - Extend `ProductPlanner` (`product_opt.rs`) to classify rest parameters (`!captured && virtual_uses > 0 && escaping_uses <= 1` outside loops -> enable `chunk.virtual_rest_abi = true`).
  - Artifact validator (`artifact/validate.rs`) verifies no `VirtualRest*` opcode appears unless `chunk.virtual_rest_abi` is set and the method carries a compatible `RestLayout`.

---

### 4.3 Sealed `CompletedArguments`, `ProductStorage::from_two_lanes`, `all_value_layouts`, Stack-Slice `BuildStaticTuple`, & Zero-Round-Trip `InvokePack`

1. **Sealed `CompletedArguments` Token** ([`telos-core/src/heap/pack_builder.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/pack_builder.rs) -> rename to `argument_builder.rs`):
   - Rename `ArgumentPackBuilderObject` -> `ArgumentBuilderObject` (still GC-traced in `Object::ArgumentBuilder(Box<ArgumentBuilderObject>)`).
   - Add `pub(crate) struct CompletedArguments { positionals: Vec<Value>, labels: Vec<Symbol>, labeled_values: Vec<Value> }` (private fields, constructible ONLY via `ArgumentBuilderObject::finish(&mut self) -> Result<CompletedArguments, ArgumentBuilderError>`, which rejects `has_pending()`).
   - Type-system guarantee: `labels.len() == labeled_values.len()` AND all `labels` are unique (already enforced on every `reserve_label`/`append_labeled`).
2. **Single-Pass `ProductStorage::from_two_lanes`** ([`telos-core/src/product/storage.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/storage.rs#L73)):
   - Encodes `positionals: &[Value]` then `labeled_values: &[Value]` directly into `ProductStorageInner::Inline` or `Heap` in one pass — **zero `positionals.extend(labeled_values)` reallocation, zero zip/unzip!**
3. **O(1) `ProductLayoutRegistry::get_or_register_all_value(arity)`** ([`telos-core/src/product/registry.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/registry.rs)):
   - Cache `all_value_layouts: Vec<Option<ProductLayoutId>>` for arity `0..=64` (eliminating per-tuple `Vec<ProductComponentSpec>` + `ProductLayoutSpec::build_layout()`).
4. **GC-Safe `finish_tuple_prevalidated_lanes(vm: &mut VM, completed: CompletedArguments)`** ([`telos-core/src/product/mod.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/mod.rs#L210)):
   - Wraps `completed.positionals()` and `completed.labeled_values()` in `TempRootGuard`, checks empty -> `Ok(Value::unit())`, looks up `get_or_register_all_value(total)`, encodes via `ProductStorage::from_two_lanes`, increments `vm_counter!(vm, tuple.builder_direct_transfers)`, and allocates `TupleObject`!
   - Wire `Bytecode::FinishTuplePack` ([`dispatch.rs:6525-6538`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L6525-L6538)) to call `builder.finish()` -> `finish_tuple_prevalidated_lanes`.
5. **Zero-Alloc, GC-Rooted `BuildStaticTuple` & `BuildStaticRecord`** ([`dispatch.rs:6795-6825`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L6795-L6825)):
   - Replace the pop-and-reverse `Vec<Value>` with `finish_tuple_from_spec_stack_slice(self, spec, base, count)` reading directly from `&self.stack[base..base + count]` (already in source order AND already GC-rooted across `materialize_exact_type` and `alloc_tuple_nonempty`!) followed by `self.stack.truncate(base); self.stack.push(product);`.
   - Also use `get_or_register_all_value` when `spec.layout` is all-`Value` (the common tuple literal case!).
6. **Zero-String-Round-Trip `InvokePack` / `InvokeSubscriptSetPack` / `SuperSendPack` (P09)** ([`dispatch.rs:376-409, 6553-6734`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L6553-L6734)):
   - Add bounded `VM::dynamic_selector_cache: HashMap<DynamicSelectorKey, Symbol>` (cap 4096 entries; clear on overflow) with a borrowed lookup key `(base: Symbol, kind: DynamicSendKind, positionals: u8, labels: &[Symbol])` via custom `Equivalent`/`Borrow` so **cache hits allocate ZERO bytes!**
   - Build `InvocationLayout` directly from `(pos_len, labels)` — NEVER call `invocation_layout_for_selector(selector, arity)` (zero `encode_selector` -> `decode_selector` round-trip in steady state!).

### 4.4 Feature-Gated `TuplePhysicalCounters` (`runtime_counters.rs`)
- **Delete** ungated `VM::metadata_element_reifications` and `VM::virtual_rest_elisions` ([`vm/mod.rs:610-613`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/mod.rs#L610-L613), `bootstrap.rs:153-154`, `gc.rs:177-178`).
- Add `pub tuple: TuplePhysicalCounters` inside `#[cfg(feature = "runtime-counters")] pub struct RuntimeCounters` in [`telos-core/src/vm/runtime_counters.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/runtime_counters.rs):
  `metadata_element_reifications`, `metadata_element_cache_hits`, `metadata_slice_allocations`, `reflect_zero_carrier_hits`, `tuple_slice_allocations`, `tuple_slice_zero_copy_hits`, `virtual_rest_elisions`, `virtual_rest_window_entries`, `virtual_rest_direct_forwards`, `virtual_rest_lazy_materializations`, `builder_direct_transfers`, `dynamic_selector_cache_hits`, `dynamic_selector_cache_misses`.
- Gate counter assertions in [`telos-core/tests/core/modules/package_chain.rs:5371-5420`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/tests/core/modules/package_chain.rs#L5371-L5420) behind `#[cfg(feature = "runtime-counters")]` while keeping all behavioral assertions always active.

---

## 5. Direct Public `Tuple` Natives, `TryGetTupleLabel`, `TupleAt` (P05), Ticket 21 Zero-Rot Intrinsic Registry, & `MetadataValue::Tuple`

### 5.1 `Bytecode::TryGetTupleLabel` (Replaces 25-Opcode Pattern Matching Loops)
- Add `Bytecode::TryGetTupleLabel { label: u16 }` to [`telos-core/src/bytecode.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/bytecode.rs), [`vm/dispatch.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs), and [`telos-compiler-artifact/src/executable/instruction.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-compiler-artifact/src/executable/instruction.rs):
  - Pops `tuple`, resolves `sym` from chunk constants, runs `tuple_symbol_lookup(self, tuple, Value::symbol(sym))` (O(1) miss on `Unit`/`MetadataTuple`, direct symbol scan on `Tuple`/`TupleSlice`), pushes `(value, TRUE)` on hit or `FALSE` on miss (matching existing refutable-pattern stack convention!).
- Replace BOTH 25-opcode linear-search loops in [`telos-core/src/compiler/lib/patterns.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs#L615-L674) (`emit_tuple_label_lookup_at_depth`) and [`patterns.rs:1121-1174`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs#L1121-L1174) (`emit_required_labeled_tuple_value`) with `TryGetTupleLabel` (**25 opcodes -> 2 opcodes**, zero dependency on `rawPositionalSize`/`rawLabelAt`/`rawAt`!).
- Leave `patterns.rs:765-815` (`Record`) untouched.

### 5.2 Direct Public `Tuple` Natives, `RuntimeIntrinsicOperation::TupleAt` (P05), & Transitional Member Retirement
1. **Add `RuntimeIntrinsicOperation::TupleAt`** in [`telos-common/src/runtime_intrinsic.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-common/src/runtime_intrinsic.rs#L54-L64) (`operands: 2`, `result_count: 1`, `FastShape::TupleValueImmediateInt`, `DomainRepresentation::Variable` [since `Int` admits `LargeInt`], `totality: Partial`, `may_allocate: true` [for `MetadataTuple` element reification], `may_raise: true` [`IndexError`], `ignores_owner_specialization: true`, `supports_input_quickening: true`).
   - Wire into `telos-native-surface/src/lib.rs`, `telos-compiler-artifact`, and [`telos-core/src/vm/runtime_intrinsic.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/runtime_intrinsic.rs) calling `tuple_at_immediate_kernel(vm, receiver, index)` (handling `Unit`, `TupleObject`, `TupleSliceObject`, `MetadataTupleObject`, including negative indexing and `IndexError`).
2. **Promote `Tuple` Operations to Direct Public Natives** in [`telos-core/src/primitive/tuple.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs) & [`packages/universe/src/tuple.telos`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/tuple.telos):
   - `native size -> Int` (`runtime_intrinsic = TupleSize`)
   - `native positionalSize -> Int` (`runtime_intrinsic = TuplePositionalSize`)
   - `native labeledSize -> Int` (**NEW** primitive wiring previously orphaned `runtime_intrinsic = TupleLabeledSize`!)
   - `native [_ index: Int] -> ...` (`runtime_intrinsic = TupleAt`)
   - `native labelAt(_ index: Int) -> Symbol` (`runtime_intrinsic = TupleLabelAt`; unify `tuple_raw_label_at_immediate_kernel` and primitive to raise `IndexError("Tuple label index out of range")` consistently across all 4 carriers)
   - `native positionals -> Tuple<***Es>::Positionals` (O(1) `finish_tuple_slice` / `*receiver` for `MetadataTuple`)
   - `native labeled -> Tuple<***Es>::Labeled` (O(1) `finish_tuple_slice` / `Value::unit()` for `MetadataTuple`)
   - Keep `internal native rawAt(_ index: Int)` ONLY if profiled necessary for `TupleIter`; otherwise route `TupleIter`/`toString`/`==`/`hash` through RIF-accelerated `self[i]` (`TupleAt`).
3. **Retire Transitional `Tuple` Members** from [`packages/universe/src/tuple.telos`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/tuple.telos) & `telos-semantic` / `telos-core`:
   - Delete `intrinsic type Entries: Type` (`tuple.telos:44`) + retire `IntrinsicTypeOperation::TupleEntries` across `telos-semantic/src/types/{type_member.rs, projection.rs}`, `artifact/{export,import,associated_import}.rs`, `type_member_closure.rs:276`, and `telos-compiler-artifact/src/semantic/world.rs:3158`.
   - Delete `rawFromList(_)` (`tuple.telos:56`) + `tuple_from_list_internal` (`primitive/tuple.rs:64`): migrate `TupleZipIter::next` (`tuple.telos:476`) to `(*items)`.
   - Delete `rawSize`, `rawPositionalSize`, `rawLabelAt`, `rawPositionals`, `rawLabeled`, `rawSlice` (`tuple_raw_slice`), `rawAtChecked`, `access`, `[_:default:]`, `get(_:orElse:)`, and `doesNotUnderstand<...>`.
   - Remove `UniverseKey::Tuple` from `wrapper_delegate_binding` (`runtime_intrinsic.rs:90`) and `runtime_intrinsic_wrapper_target` (`runtime_intrinsic.rs:169`) — direct public natives execute via exact-callable RIF with zero wrapper ceremony!

### 5.3 Ticket 21: Zero-Rot Dynamic-Bijection `RuntimeIntrinsicRegistry`
In [`telos-semantic/src/runtime_intrinsic.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs#L384-L580):
1. **Delete** `VERIFIED_REGISTRY_SOURCE`, `VERIFIED_REGISTRY_CATALOG`, `verified_typed_local`, `from_verified_projection`, and the hardcoded `== 51` count assertion!
2. Replace `VERIFIED_ARTIFACT_SCOPE: Cell<bool>` with:
   ```rust
   thread_local! {
       static LEASED_ARTIFACT_REGISTRY: std::cell::RefCell<Option<std::sync::Arc<RuntimeIntrinsicRegistry>>> =
           const { std::cell::RefCell::new(None) };
   }
   #[derive(Clone, Debug)]
   pub struct VerifiedArtifactIntrinsicAuthority(std::sync::Arc<RuntimeIntrinsicRegistry>);
   ```
3. **`RuntimeIntrinsicRegistry::verified_artifact_authority(image: &CanonicalUniverseFormalImage) -> Option<VerifiedArtifactIntrinsicAuthority>`**:
   - Check `image.world().provenance()` is `CanonicalWorldProvenance::Artifact { compatibility, .. }` AND `compatibility.native_catalog_fingerprint == telos_native_surface::catalog_fingerprint().0`.
   - Build `registry = Self::from_catalog_and_signatures(&NATIVE_SURFACE_CATALOG, &image.snapshot().callable_signatures)`.
   - Enforce **dynamic exact 1-to-1 catalog bijection**:
     - `let expected = NATIVE_SURFACE_CATALOG.iter().filter(|r| r.runtime_intrinsic().is_some()).count();`
     - Require `registry.by_native_key.len() == expected && registry.by_callable.len() == expected` AND every `record` with `runtime_intrinsic().is_some()` resolves cleanly in `by_native_key` and maps to exactly one `CallableId` on `universe_declaration(key.owner)` whose `signature.native_id == Some(record.id())`.
   - Cache `VerifiedArtifactIntrinsicAuthority` directly on `LoadedUniverseArtifact` at artifact load time (avoiding rebuilding per call!), and lease its `Arc<RuntimeIntrinsicRegistry>` via `VerifiedArtifactIntrinsicAuthority::scope(Option<Self>)` (still masking enclosing leases on `None`).
4. Update `RuntimeIntrinsicRegistry::canonical() -> std::sync::Arc<Self>` (only ~12 callers across `telos-core`/`telos-semantic`!): returns `Arc::clone` of the leased artifact registry when active, otherwise `Arc::clone` of the `OnceLock<Arc<Self>>` built from `canonical_universe_semantic_baseline()` (also verified by the same dynamic catalog bijection check!).

### 5.4 `MetadataValue::Tuple` Labeled-Entry Fix
In [`packages/universe/src/reflect/metadata_value.telos`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/reflect/metadata_value.telos#L1-L41):
- Remove `from universe.pack import PositionalPack`.
- Add `data MetadataTupleEntry { Positional(_ value: MetadataValue); Labeled(label: Symbol, value: MetadataValue) }` (mirroring `TupleElementDescriptor` in `reflect/type_descriptor.telos`).
- Update `MetadataValue::Tuple(_ entries: (*: MetadataTupleEntry))` and `MetadataValue::Record(_ fields: (*: MetadataField))`; export `MetadataValue, MetadataField, MetadataTupleEntry`.
- Update `telos-ast/src/ast.rs:285` (`MetadataLiteral::Tuple(Vec<MetadataTupleLiteralEntry>)`), `telos-ast/src/parser/`, `telos-modules/src/metadata.rs`, and [`telos-core/src/modules/reflection_cache.rs:147-154`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/modules/reflection_cache.rs#L147-L154) (and migrate `Self::pack_value` to `finish_tuple`!).

---

## 6. Complete Proper `Pack` Deletion Campaign (710 Rust + 555 Telos References)

### 6.1 Strict Preservation Boundary (DO NOT DELETE)
Private kinded lane machinery is the foundation of variadic generics and tuples — **keep intact**:
- **Universe**: `TypePack`, `LabeledTypePack`, `CompleteTypePack` ([`packages/universe/src/tuple.telos:16-34`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/tuple.telos#L16-L34)).
- **`telos-semantic`**: `KindData::PackRepr`, `KindId::{TYPE_PACK, LABELED_TYPE_PACK, COMPLETE_TYPE_PACK}`, `TypeData::{TypePack, OpenTypePack, LabeledTypePack, OpenLabeledTypePack, CompleteTypePack, TypePackConcat, LabeledTypePackConcat, TupleFromPacks, CallableFromPacks, PackProjection}`.
- **`telos-type-meta`**: `PackLaneRef`, `KindRef::{PackRepr, TypePack, LabeledTypePack, CompleteTypePack}`, `TypeNode` & `ScopedTypeNode` kinded pack/concat/from-packs variants.
- **`telos-compiler-artifact`**: Rename `ScopedPackV1` -> `ScopedOpenTupleV1` (retained for `ScopedTypeV1::OpenTuple` at `type_store.rs:487`).
- **`telos-core`**: Keep outgoing dynamic call/tuple assembly renamed cleanly (`ArgumentPackBuilderObject` -> `ArgumentBuilderObject`, `PackSendKind` -> `DynamicSendKind`, `PackAccess` -> `DynamicSendAccess`).
- **`packages/telos-semantic`**: Keep self-hosted AST `TypeParameterMode::{PositionalPack, LabeledPack, CompletePack}` (10 lines).

### 6.2 Phase A — Universe & Ecosystem `.telos` Migration (555 Lines Across 13 Packages)
1. **`packages/universe/src/` (138 lines)**:
   - Replace `PositionalPack<T>` / `LabeledPack<T>` / `CompletePack<T>` across all 18 files (`message.telos`, `selector.telos`, `attribute.telos`, `module.telos`, `callable/{dispatch,method}.telos`, `type/{domain,shape}.telos`, `reflect/{attribute,dynamic_route,generic_signature,metadata_attribute,metadata_value,module_metadata,routes,structural,type_descriptor,type_parameter}.telos`) with `(*: T)` / `(**: T)` / `(***: T)`.
   - **[DELETE]** `packages/universe/src/pack.telos` (`Pack`, `PositionalPackView`, `LabeledPackView`, `PositionalTypePackView`, `LabeledTypePackView`).
   - Remove `expose .pack` and `.pack` re-exports from `packages/universe/src/.telos:45, 279-288`.
   - Migrate `Selector::slots` static representation in [`telos-semantic/src/static_value/store.rs:2130-2167`](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L2130-L2167) from `StaticValueData::Pack` to `StaticValueData::Tuple`, deleting `selector_slots_to_flatten` (since `StaticTupleNode` is already canonically flat!).
2. **Ecosystem packages (dependency order)**:
   - `packages/attributes/src/{counted,deprecated,dynamic_trace,route,trace}.telos` (14 lines): `CompletePack<Type>` -> `(***: Type)`.
   - `packages/hypothesis/` (5 lines): `property.telos:12`, `structural.telos`, `shapes-test.telos`.
   - `packages/testkit/src/registration.telos` (8 lines): `Pack<*: DynamicMethod>` -> `(*: DynamicMethod)`, `Pack<>` -> `Unit`, `Pack()` -> `()`, `.positionalView` -> `for m in tuple` / indexed loop.
   - `packages/cli/src/catalog.telos` (6 lines): `Pack<*: PublishedRegistration<...>>` -> `(*: PublishedRegistration<...>)`, `.positionalView` -> `for` / indexed loop.
   - `packages/telogue/src/{base,predicate,query,sequence,term}.telos` (20 lines): `Pack<*(Ts::Map<Term>)>` -> `(*(Ts::Map<Term>))`, `PositionalPackView` -> `Tuple` indexing/slicing (`t[0]`, `t[1..]`).
   - `packages/attribute-lab/{src/main.telos, examples/http/src/main.telos}` (12 lines): `Pack<Int>` -> `(Int)`, `Pack(x)` -> `(x,)`, `PositionalPackView` -> `invocation.arguments[0]`.
   - `packages/weave/` (136 lines, 27 files) & `packages/weave-composable-api/` (203 lines, 34 files): `Pack<...>` -> tuple types `(...)`/`(*: Any)`/`(***: Any)`, `Pack(...)` -> `(...)`, `Pack()` -> `()`, `PositionalPackView` -> `Tuple` indexing/slicing, stale `TypeDescriptor::Pack` / `PackShapeDescriptor` in `multimethod.telos` -> `TypeDescriptor::Tuple` / `TupleShapeDescriptor`.
   - `packages/proto/intercept.telos` (1 line), `packages/typing/src/.telos` (1 line), `packages/telos-parser/tests/declaration_test.telos` (1 line: `Pack<*: Int>` -> `(*: Int)`).

### 6.3 Phase B — Core VM, Primitives, & Native Metadata Deletion (282 Rust Refs)
- `telos-core/src/vm/{attribute.rs:998-1016, interception.rs}`: migrate rest attribute & interception carriers from `pack_view_value` to `snapshot_any_tuple_lanes` (`Tuple`/`Unit`).
- **[DELETE]** `telos-core/src/primitive/pack.rs` (7 primitives) & `telos-core/src/heap/pack.rs`; remove `Object::Pack(Box<PackObject>)` (`heap/object.rs:182`), `trace.rs:436-448`, `alloc_pack_root`/`alloc_pack_slice`, `as_pack`, `expect_pack_view`.
- `telos-core/src/value/{repr.rs, mod.rs, render.rs}`: delete `ValueTag::EmptyPack = 12`, `Value::empty_pack()`, `Value::is_empty_pack()`, `pack_class` dispatch, and `Object::Pack` rendering.
- `telos-core/src/product/{mod.rs, shape.rs, view.rs}`: delete `finish_pack*`, `AnonymousProductKind::Pack`, `ProductShape::Pack`, `PackProductShape`, `PackView`; simplify `ProductSeqView` directly to `TupleView`.
- `telos-core/src/universe/core_classes.rs` & `telos-native-meta/src/universe.rs`: delete `pack_class` & `UniverseKey::Pack`; regenerate `telos-native-surface/src/generated.rs`.
- `telos-core/src/{bytecode.rs, compiler/lib/expr.rs, vm/dispatch.rs, modules/semantic_lowering.rs, typing/*.rs, artifact/*.rs}`: delete `Bytecode::{BuildPack, BuildStaticPack, FinishPack}`, `compile_pack_construction` (`expr.rs:1151-1206`), `ProductKind::Pack`, and all `RuntimeOverlayTypeNode::Pack*` / `TypeNode::Pack*` arms.

### 6.4 Phase C — Semantic, Type-Meta, & Artifact Deletion (428 Rust Refs + Schema Bumps)
- **`telos-semantic/src/` (400 refs)**:
  - `static_value/{store,artifact,membership,testability,mod}.rs`: delete `StaticPackBackingId`, `StaticPackId`, `StaticPackBacking`, `StaticPackData`, `StaticValueData::Pack`, `intern_pack*`, `get_pack*`, `pack_positionals`, `pack_labeled*`, `DuplicatePackLabel`, `selector_slots_to_flatten`, and all 4 frozen pack tables.
  - `types/{store,relation,substitution,annotation,artifact,type_lambda,environment,specialization,row,projection,instantiation,type_form_identity,type_member,native}.rs`: delete `PackType`, `PackTypeElement`, `TypeData::Pack`, `TypeData::PackFromPacks`, `open_pack`, `TypeStore::pack`, `TypeStore::pack_from_packs` (keeping all kinded `TypePack`/`LabeledTypePack`/`CompleteTypePack`/`PackRepr` untouched!).
  - Clean residual `Pack` arms across `checker/*.rs`, `conformance_identity.rs`, `impls.rs`, `metadata/*.rs`, `artifact/*.rs`, `static_eval/*.rs`, `structural*.rs`, `attribute_*.rs`, `advisory/formal.rs`, `core_surface/*.rs`, `api_surface*`, `db/static_fingerprint.rs`, `data_semantics.rs`, `materialization.rs`, `export.rs`.
- **`telos-type-meta/src/` (8+ refs)**:
  - **Bump `TYPE_METADATA_SCHEMA_VERSION`: `27 -> 28`** (`telos-type-meta/src/header.rs:40`).
  - Delete `PackTypeRef`, `TypeNode::Pack`, `TypeNode::PackFromPacks`, `ScopedPackTypeRef`, `ScopedTypeNode::Pack`, `ScopedTypeNode::PackFromPacks`, `StaticValueNode::Pack`, and their validators (`validate.rs`).
- **`telos-compiler-artifact/src/` (20+ refs)**:
  - **Bump `SEMANTIC_WORLD_SCHEMA_CURRENT`: `V68 -> V69`** (`semantic/world.rs:6529`) and **`EXECUTABLE_SCHEMA`: `V44 -> V45`** (`executable/mod.rs:114`).
  - Remove retired `Pack` & `TupleEntries` tags across `semantic/{type_store,static_value,aggregates,world}.rs`, `attribute.rs`, and `executable/{instruction,constant,semantic}.rs`; rename `ScopedPackV1` -> `ScopedOpenTupleV1`; add `has_represented_slots: bool` to `DataConstructionLoweringSpec` wire format and new opcodes (`TryGetTupleLabel`, `VirtualRestCount`, `PackExpandVirtualRest`, `ForwardVirtualRest`, `MaterializeVirtualRest`, `ReflectTupleCount`, `ReflectTupleLookup`).

---

## 7. Dependency-Ordered Surgical Execution Slices

Every slice leaves the workspace compiling cleanly with targeted discriminating tests before advancing to the next slice.

### Slice 1 — VM Heap Arena De-Bloat (`Object <= 48 B`) & Canonical `StaticTupleNode` (`telos-core` + `telos-semantic`)
- `[MODIFY]` `telos-core/src/heap/{object.rs, mod.rs, accessors.rs, trace.rs}` + `Object::Family` match sites — box `Object::Family(Box<FamilyObject>)`; add `size_of` compile-time asserts (`Object <= 48`, `ProductStorage == 24`, `TupleObject == 32`, `TupleSliceObject == 24`).
- `[MODIFY]` `telos-core/src/product/storage.rs` — fold `ProductLayoutId` into `ProductStorageInner` (32 B -> 24 B) and add `ProductStorage::from_two_lanes`.
- `[MODIFY]` `telos-semantic/src/static_value/{store.rs, artifact.rs, membership.rs, testability.rs}` — replace `StaticTupleBacking`/`StaticTupleData` with `StaticTupleNode`/`StaticLabeledTuple` (4-byte `StaticValueId`, `size_of == 24 B`); delete all 4 backing tables; canonical `intern_tuple_slice`; zero-alloc ID-slice accessors.
- `[MODIFY]` `telos-semantic/src/static_eval/machine.rs` — charge `value_cost` in `FinishStaticTupleSlice` (`line 5250`); zero-alloc `StaticSymbolId` scan in `FinishStaticTupleLookup` (`line 5294`).

### Slice 2 — `TempRootGuard`, 16-Byte `MetadataTupleObject`, `pools().first()` Fix, Weak Element Cache, & All 12 Parity/GC Fixes
- `[MODIFY]` `telos-core/src/vm/gc.rs` — add RAII `TempRootGuard<'vm>`, remove `VM::metadata_sequences`, add post-sweep weak pruning of `VM::metadata_element_cache`.
- `[MODIFY]` `telos-core/src/heap/{tuple.rs, mod.rs}` — 16-byte `MetadataTupleObject { sequence: Arc<MetadataSequence>, start: u32, len: u32 }` (assert `size_of == 16`).
- `[MODIFY]` `telos-core/src/typing/{descriptor_materialize.rs, registry.rs}` — implement `MetadataSequence` (`uid`, `CommittedPoolTypeArgs`/`Descriptors`/`Runtime`), delete all `pools().first()` lookups in favor of explicit `MetadataPoolId`, add zero-plan `validate_pool_type_node`, ABA-safe GC-weak `metadata_element_cache`, optional weak sequence dedup table, and `TempRootGuard` in `materialize_metadata_tuple_all`.
- `[MODIFY]` `telos-core/src/product/view.rs` — add `tuple_lane_lens` & `snapshot_any_tuple_lanes`.
- `[MODIFY]` `telos-core/src/vm/exactness.rs` — O(1) lane-len & `Arc::ptr_eq` short-circuits + lazy element-by-element comparison under `TempRootGuard`.
- `[MODIFY]` `telos-core/src/vm/dispatch.rs` — fix `GetTupleSlot`, `positional_lane`, `snapshot_labeled_lane`, `snapshot_record_fields`, `PackExpandComplete`, `TypeTestAnyOf`.
- `[MODIFY]` `telos-core/src/typing/{membership.rs, descriptor_project.rs}` — O(1) shape short-circuits + lazy element checks in `check_structural_product` & `value_matches_static_value_node`; remove `positionals_imm` bypass.
- `[MODIFY]` `telos-core/src/primitive/{tuple.rs, block.rs}` — O(1) `finish_tuple_slice` / `*receiver` / `Value::unit()` for `positionals`/`labeled`, `IndexError` for `labelAt` on `MetadataTuple`, delete `tuple_raw_slice`, fix `Function::call(with:)`.
- `[MODIFY]` `telos-core/src/artifact/capture.rs` & `telos-core/src/value/render.rs` — full `MetadataTupleObject` support without `<metadata-tuple>` leak.

### Slice 3 — Product Optimizer Baseline Fixes (O-A01..O-A04), Virtual Rest (`ActiveRestWindow`), `CompletedArguments`, P09/P13, 0-Carrier P10/P11, & Gated Counters
- `[MODIFY]` `telos-core/src/modules/semantic_lowering.rs` & `telos-core/src/compiler/lib/{product_opt.rs, expr.rs}` — fix **O-A01** (0-based `build_virtual_shape`), **O-A02** (exact `path.len()` walk + `emit_virtual_projection` replacing `.unwrap_or(0)`), **O-A03** (`Disabled` guard on `ephemeral_projections`), **O-A04** (`has_represented_slots` on `DataConstructionLoweringSpec`).
- `[MODIFY]` `telos-core/src/vm/runtime_counters.rs` & `vm/{mod.rs, bootstrap.rs, gc.rs}` — add `#[cfg(feature = "runtime-counters")] TuplePhysicalCounters`; remove ungated `VM` counter fields.
- `[MODIFY]` `telos-core/src/heap/pack_builder.rs` (rename -> `argument_builder.rs`), `product/{registry.rs, mod.rs}`, `vm/dispatch.rs` — add sealed `CompletedArguments`, `get_or_register_all_value`, `finish_tuple_prevalidated_lanes`, stack-slice `finish_tuple_from_spec_stack_slice` (for `BuildStaticTuple`/`BuildStaticRecord`), and `DynamicSelectorKey` cache + direct `InvocationLayout` in `InvokePack`/`InvokeSubscriptSetPack`/`SuperSendPack` (P09/P13).
- `[MODIFY]` `telos-core/src/{frame.rs, heap/fiber.rs, chunk.rs, bytecode.rs, vm/dispatch.rs, vm/send.rs, primitive/fiber.rs, compiler/lib/product_opt.rs}` & `telos-compiler-artifact/src/executable/instruction.rs`:
  - Delete buggy `try_elide_virtual_rest_count`.
  - Implement RIF-certified `Chunk::virtual_rest_summary` (`Complete` with `fixed_labels`, `Split` both lanes independently).
  - Implement pinned-stack `ActiveRestWindow` (`RestLabels::Inline`, `CallFrame::virtual_rest_window`, fiber mirror, all 5 unwind sites) + `VirtualRestCount` / `PackExpandVirtualRest` / `ForwardVirtualRest` (`Vec::extend_from_within`) / `MaterializeVirtualRest` (P08).
  - Add compiler-authenticated `ReflectTupleCount` / `ReflectTupleLookup` (0-carrier P10/P11).

### Slice 4 — Ticket 21 Zero-Rot Intrinsic Registry, Direct Public `Tuple` Natives, `TupleAt` (P05), `TryGetTupleLabel`, & `MetadataValue::Tuple`
- `[MODIFY]` `telos-semantic/src/runtime_intrinsic.rs` & `telos-core/src/{modules/canonical_artifact.rs, artifact/materialize.rs, modules/package_executable.rs, vm/mod.rs, ...}` — delete `VERIFIED_REGISTRY_SOURCE`/`CATALOG`/`== 51`; implement dynamic catalog bijection + `LoadedUniverseArtifact`-leased `Arc<RuntimeIntrinsicRegistry>`.
- `[MODIFY]` `telos-common/src/runtime_intrinsic.rs`, `telos-native-surface/src/{lib.rs, generated.rs}`, `telos-core/src/vm/runtime_intrinsic.rs`, `telos-compiler-artifact` — add `RuntimeIntrinsicOperation::TupleAt` (P05/Spec 12) and remove `UniverseKey::Tuple` from `CertifiedWrapper` tables.
- `[MODIFY]` `telos-core/src/{bytecode.rs, vm/dispatch.rs, compiler/lib/patterns.rs}` & `telos-compiler-artifact/src/executable/instruction.rs` — add `Bytecode::TryGetTupleLabel { label: u16 }` and replace both 25-opcode linear loops in `patterns.rs`.
- `[MODIFY]` `telos-core/src/primitive/tuple.rs` & `packages/universe/src/tuple.telos` — promote `size`/`positionalSize`/`labeledSize`/`positionals`/`labeled`/`labelAt(_)`/`[_: Int]` to direct public natives; migrate `TupleZipIter::next` to `(*items)`; delete `Entries`, `rawFromList`, `rawSize`, `rawPositionalSize`, `rawLabelAt`, `rawPositionals`, `rawLabeled`, `rawSlice`, `rawAtChecked`, `access`, `[_:default:]`, `get(_:orElse:)`, `doesNotUnderstand`.
- `[MODIFY]` `telos-semantic/src/types/{type_member.rs, projection.rs}`, `artifact/{export,import,associated_import}.rs`, `type_member_closure.rs`, `telos-compiler-artifact/src/semantic/world.rs` — retire `IntrinsicTypeOperation::TupleEntries`.
- `[MODIFY]` `packages/universe/src/reflect/{metadata_value.telos, metadata_attribute.telos}`, `telos-ast/src/{ast.rs, parser/*}`, `telos-modules/src/metadata.rs`, `telos-core/src/modules/reflection_cache.rs` — add `MetadataTupleEntry::{Positional, Labeled}` support for labeled tuples in metadata literals.

### Slice 5 — Ecosystem & Universe `.telos` Migration Off Proper `Pack`
- `[DELETE]` `packages/universe/src/pack.telos`.
- `[MODIFY]` `packages/universe/src/.telos` + 18 universe `.telos` files (replace `PositionalPack`/`LabeledPack`/`CompletePack` with `(*: T)`/`(**: T)`/`(***: T)`).
- `[MODIFY]` `packages/{attributes, hypothesis, testkit, cli, telogue, attribute-lab, weave, weave-composable-api, proto, typing, telos-parser}/**/*.telos` (all 555 lines migrated to `Tuple`!).

### Slice 6 — Total Rust Deletion of Proper `Pack` & Schema Bumps
- `[DELETE]` `telos-core/src/heap/pack.rs`, `telos-core/src/primitive/pack.rs`.
- `[MODIFY]` `telos-core`, `telos-native-meta`, `telos-native-surface`, `telos-semantic`, `telos-type-meta` (`TYPE_METADATA_SCHEMA_VERSION 27 -> 28`), and `telos-compiler-artifact` (`SEMANTIC_WORLD_SCHEMA V68 -> V69`, `EXECUTABLE_SCHEMA V44 -> V45`) per Section 6.3–6.4; migrate `Selector::slots` static representation to `StaticValueData::Tuple` and delete `selector_slots_to_flatten`.

---

## 8. Verification Plan (Exact Discriminating Reproducer Matrix)

Run each gate serially at the narrowest owning crate immediately after completing its slice; run the workspace certification gate ONLY at Slice 6 completion.

### Gate 1 — Slice 1 (`Object <= 48 B` & `StaticTupleNode`)
```sh
RUSTFLAGS='' cargo test -p telos-core --lib heap::
RUSTFLAGS='' cargo test -p telos-semantic --test semantic foundations::tuple_slice
RUSTFLAGS='' cargo test -p telos-semantic static_value::store::persistent_root_tests
```
- **R1-A (`size_of` compile-time layout gate)**: `size_of::<Object>() <= 48`, `size_of::<ProductStorage>() == 24`, `size_of::<TupleObject>() == 32`, `size_of::<TupleSliceObject>() == 24`, `size_of::<MetadataTupleObject>() == 16`, `size_of::<StaticTupleNode>() == 24`.
- **R1-B (Critical `TypeData::Exact` slice bug)**:
  - `store.intern_tuple_slice(root, 1, 2, 0, 1) == store.intern_tuple_lanes([b, c], [(ready, true)])` (exact `StaticValueRef` equality, not just `semantic_eq`).
  - `check_subtype(exact((10, 20, 30)[1..3]), exact((20, 30)))` == **`Proven`**, AND `Foo<(10, 20, 30)[1..3]> == Foo<(20, 30)>` (identical `TypeId`).
  - Cold analysis vs portable artifact round-trip yield identical `StaticValueId` and `TypeId` for sliced static tuples.
- **R1-C (`const` slice DoS budget)**: Large recursive `const` slicing hits `StaticEvalLimits::max_value_bytes` cleanly instead of OOMing.

### Gate 2 — Slice 2 (`MetadataTupleObject` Parity, `pools().first()`, GC Stress, Weak Cache)
```sh
RUSTFLAGS='' cargo test -p telos-core --lib primitive::tuple::tests
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core modules::package_chain::stable_tuple_g7
```
- **R2-A (Cross-package `pools().first()` regression)**: Package B defines `class Box<T>` and `class LocalItem`; Package A reflects `TypeDescriptor.reflect<Box<LocalItem>>()` and indexes `args[0]` — MUST materialize `LocalItem` from Package B's pool (not fail/misresolve via pool 0!).
- **R2-B (12-site `MetadataTupleObject` parity)**: For `args = match TypeDescriptor.reflect<Map<String, Int>>() { TypeDescriptor::Applied(_, a) => a }`:
  - `GetTupleSlot`: `let (k, v) = args` returns `String`, `Int` (`metadata_element_reifications == 2`, repeated read of `args[0]` hits `metadata_element_cache_hits >= 1` with **0 new reifications**).
  - `is` membership: `args is (TypeDescriptor, TypeDescriptor)` == `true`, `args is (*: TypeDescriptor)` == `true`, `args is (TypeDescriptor,)` == `false` (**0 reifications**), `args is (a: TypeDescriptor)` == `false` (**0 reifications**).
  - `*`/`**`/`***` expansions: `(*args)`, `(**args) == ()` (**0 reifications**), `(***args)`, `{ **args } == {}` (**0 reifications**).
  - `Function::call(with:)`: `(|a, b| a == b).call(with: args)` succeeds.
  - `args.positionals` returns identical `MetadataTupleObject` (**0 reifications**); `args.labeled == ()` (**0 reifications**); `args.labelAt(0)` raises `IndexError` (not `TypeError`).
  - `(1, 2, a: 3).positionals` allocates O(1) `TupleSliceObject` (`tuple_slice_allocations >= 1`); `(1, 2).positionals` & `(a: 1).labeled` hit `tuple_slice_zero_copy_hits >= 1`.
  - `Value::to_string` on `MetadataTupleObject` never contains `<metadata-tuple`.
- **R2-C (`exactness.rs` GC stress & short-circuit)**:
  - 2-elem `MetadataTuple` vs 3-elem `Tuple` -> `false` (**0 reifications**); `args` vs same-`Arc` slice -> `true` (**0 reifications**).
  - Force GC on every allocation during `semantic_same` between two distinct `MetadataTupleObject`s -> zero dangling `ObjRef`s.
- **R2-D (GC reclamation & ABA-safe weak cache eviction)**:
  - Hold `Weak::downgrade(&meta.sequence)`, materialize `args[0]`, drop all Telos refs, call `vm.force_gc()`: assert `weak.strong_count() == 0` AND `vm.metadata_element_cache.is_empty()`!

### Gate 3 — Slice 3 (O-A01..O-A04, Virtual Rest Soundness, Pinned-Stack P08, P09/P13, 0-Carrier P10/P11, Counters)
```sh
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core modules::package_chain::stable_tuple_g7
RUSTFLAGS='' cargo test -p telos-core --test core modules::package_chain::stable_tuple_g7
RUSTFLAGS='' cargo test -p telos-core --test core language::data_e2e
```
- **R3-A (O-A01..O-A04 discriminating tests)**:
  - **O-A01**: `data Inner(a: Int, b: Int); data Outer(x: Int, inner: Inner); let o = Outer(10, Inner(20, 30)); assert(o.x == 10 && o.inner.a == 20 && o.inner.b == 30)` AND nested tuple `(10, (20, 30))` virtual projection — verifies zero double-offset corruption!
  - **O-A02**: Ephemeral nested projection `Outer(10, Inner(20, 30)).inner` returns `Inner(20, 30)` (NOT `10`!) and `mod.Outer(10, Inner(20, 30)).x` returns `10`.
  - **O-A03**: Compile with `ProductOptimizationMode::Disabled` -> assert `plan.ephemeral_projections.is_empty()` and bytecode emits full constructor + `GetDataComponent`.
  - **O-A04**: `@Represent` `data` type (both standalone `let r = RepData(x); r.v` AND nested inside a tuple `let t = (1, RepData(x)); t[1].v`) ALWAYS executes its representation encode/decode hooks and never virtualizes away!
- **R3-B (`Complete` rest with `fixed_labels > 0` bug)**:
  - `class C { m(_ a: Int, tag: String, ***rest: Any) -> Int = tag.size }`: `C().m(1, tag: "hello", 2, 3, x: 4)` == **`5`** (NOT `3`!).
  - `class C2 { m(_ a: Int, tag: String, ***rest: Any) -> Int = rest.size }`: returns **`3`** with `virtual_rest_elisions >= 1`.
- **R3-C (`Split` rest lane-conflation bug)**:
  - `class S { posSize(*p: Int, **k: Int) = p.size; posLab(*p: Int, **k: Int) = p.labeledSize; labSize(*p: Int, **k: Int) = k.size; labPos(*p: Int, **k: Int) = k.positionalSize }`: on `(1, 2, a: 10, b: 20, c: 30)` returns `2, 0, 3, 0` with `virtual_rest_elisions == 4`.
- **R3-D (Pinned-Stack P08 Immediate & Repeated Forwarding + Fiber Yield + Exception/NLR Unwind + GC Stress)**:
  - `fn fwd(***args) = target.accept(***args)`: 0 `TupleObject` allocations, `virtual_rest_direct_forwards >= 1` (test both `<= 4` inline labels AND `> 4` heap labels!).
  - `fn both(***args) = { let a = target.a(***args); Fiber.yield(a); target.b(***args) }`: 0 `TupleObject` allocations, `virtual_rest_window_entries >= 1`, survives `Fiber.yield` + `force_gc()` between calls!
  - Throw exception and execute non-local `return` out of a frame holding an active `ActiveRestWindow` -> caller stack length and `vm.virtual_rest_windows.len()` restore to exact pre-call values!
- **R3-E (P09, P13, `BuildStaticTuple` GC stress, 0-Carrier P10/P11, Release Counter Check)**:
  - Repeated `recv.m(1, *xs, **ys)` -> `dynamic_selector_cache_hits > 0`.
  - `(1, *xs, a: 2, **ys)` -> `builder_direct_transfers >= 1`, rejects duplicate labels, survives `force_gc()` stress during `FinishTuplePack` and `BuildStaticTuple`.
  - Direct `match TypeDescriptor.reflect<Map<String, Int>>() { TypeDescriptor::Applied(_, a) => a.size }` records `reflect_zero_carrier_hits >= 1` and 0 heap allocations.
  - Default build (without `--features runtime-counters`) compiles cleanly with zero counter fields on `VM`.

### Gate 4 — Slice 4 (Ticket 21, `TupleAt`, `TupleLabeledSize`, `TryGetTupleLabel`, `MetadataValue::Tuple`)
```sh
RUSTFLAGS='' cargo test -p telos-native-surface
RUSTFLAGS='' cargo test -p telos-semantic runtime_intrinsic
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core language::data_e2e
```
- **R4-A (Ticket 21 zero-rot bijection)**: `LoadedUniverseArtifact` builds `VerifiedArtifactIntrinsicAuthority` dynamically without any hardcoded source/catalog digest; nested `scope(None)` still masks outer lease; mismatched catalog fingerprint returns `None`.
- **R4-B (`TupleAt` & `TupleLabeledSize` RIF hits)**: Under `--features runtime-counters`, assert `by_operation["TupleAt"].fast_hits > 0` and `by_operation["TupleLabeledSize"].fast_hits > 0`; verify `TupleAt` negative indexing (`t[-1]`), out-of-bounds `IndexError`, and `MetadataTupleObject` lazy read.
- **R4-C (`TryGetTupleLabel`)**: `let (a, ready: b) = (1, ready: true)` compiles to `Bytecode::TryGetTupleLabel` (assert chunk bytecode contains zero `rawPositionalSize`/`rawLabelAt`/`rawAt` sends), succeeds on `Tuple`/`TupleSlice`, and fails refutably on `MetadataTuple`/missing label.
- **R4-D (`MetadataValue::Tuple` labeled entries)**: Module metadata attribute `@meta((1, ready: true))` reflects as `MetadataValue::Tuple((MetadataTupleEntry::Positional(Int("1")), MetadataTupleEntry::Labeled(#ready, Bool(true))))`.
- **R4-E (Retired `Tuple` surface)**: `Tuple::Entries`, `rawSlice`, `rawFromList`, `[_:default:]`, `get(_:orElse:)`, and `Tuple::doesNotUnderstand` fail resolution as absent.

### Gate 5 — Slices 5 & 6 (Zero-Residue `Pack` Census & Workspace Certification)
1. **Static zero-residue census (MUST return 0 matches)**:
   ```sh
   rg "TypeData::Pack\b|TypeData::PackFromPacks|PackType\b|UniverseKey::Pack\b|Object::Pack\b|PackObject|is_empty_pack|StaticValueData::Pack\b|StaticPackData|finish_pack|BuildPack|BuildStaticPack|FinishPack|PackView|TypeNode::Pack\b|StaticValueV1::Pack|pack_class|TupleEntries" telos-*/src/
   rg "universe\.pack|\bPack\b|PositionalPackView|LabeledPackView|PackShapeDescriptor" packages/
   ```
2. **Full workspace & ecosystem certification gate**:
   ```sh
   cargo fmt --all -- --check
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-core --features runtime-counters --test core modules::package_chain::stable_tuple_g7
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
   ```
   Plus package check/test runs across all migrated ecosystem packages (`universe`, `testkit`, `hypothesis`, `attributes`, `telogue`, `cli`, `attribute-lab`, `weave`, `weave-composable-api`).
