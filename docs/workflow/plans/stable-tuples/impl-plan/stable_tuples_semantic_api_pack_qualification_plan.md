# Implementation Plan: Stable Tuples — Final Typed API, Compact Canonical Static Tuples, Complete `Pack` Retirement, TelosDoc Expectations Engine, & G8 Closure

**Domain Scope:** Specs 10–13, 19–20, 28, 31–35, 40–41, 43, `impl-spec/08`, and TelosDoc Expectations integration.  
**Live Baseline Verified:** `feat/const-data` @ `HEAD d839d843e` (post-G6/G7 commit `c18bdab7e`).  
**Mode:** Planning & Architecture Specification (patch-grade; zero speculative redesigns left to implementers).

---

## 1. Goal & Full Architectural Authority Rulings

This plan completes the final convergence of **Stable Tuples** in Telos: unifying `Tuple` as the single proper ordered product across source, static semantics, reflection, compiler lowering, runtime VM, and `.telosc` artifacts; eliminating every remaining `raw*` Tuple primitive and first-class `Pack` value/type identity; fixing live soundness and memory defects uncovered on `feat/const-data`; delivering a zero-production-overhead TelosDoc Expectations engine capable of executing the full 40-file / 505-directive corpus; and closing G8 with machine-verified evidence, repaired TDR governance, and reconciled normative specifications.

Exercising full architectural authority, the table below explicitly adjudicates live code defects, cross-domain tensions, and spec overrides:

| Ruling | Spec / Live Wart Overridden | Architectural Ruling | Engineering Justification |
| :--- | :--- | :--- | :--- |
| **OR-1** | **Spec 19** (`enum StaticTupleData`) + **Live `store.rs:170–185`** (16-byte `StaticValueRef` elements; `(backing, range)` interning causing `slice_id != direct_id` and `relation.rs:1296` refutation) + naive bit-31 split arena without content canonicalization | **Bit-31 Root/View Split Arena + 4-byte `StaticValueId` Backings + Content-Indexed Visible Canonicalization (`tuple_content_index` + lazy `BackingPrefixHashes`)**. | Simultaneously achieves **all four** goals without compromise: (1) guarantees **`slice_id == direct_id`** unconditionally so `exact((10, 20, 30)[1..3]) <: exact((20, 30))` proves in O(1) at `relation.rs:1296` with zero cold-vs-artifact divergence; (2) cuts backing child storage **4×** (`16 B -> 4 B`); (3) retains **0-byte root view tax** (`bit 31 = 0` indexes `tuple_backings` directly); (4) satisfies Spec 19 & Spec 42 P12 with **0 child copies** and **$O(1)$ slice misses** on large roots via lazy Mersenne-prime ($2^{61}-1$) prefix hashes. |
| **OR-2** | **Spec 19** (optional shared-backing cross-artifact export) & live `StaticValueGraphV1` | **Mandatory Boundary Compaction on Artifact Export (`STATIC_VALUE_GRAPH_SCHEMA_V5`)**. | Aligns with live visible-only `value_edges` (`store.rs:1941`), guarantees hidden backing entries never bloat `.telosc` or create hidden dependencies, eliminates `tuple_views` tables from `FrozenStaticValuePrefix` entirely, and guarantees cold-vs-artifact parity. |
| **OR-3** | **Live `telos-semantic/src/runtime_intrinsic.rs:390–580`** (hardcoded `VERIFIED_REGISTRY_SOURCE` / `VERIFIED_REGISTRY_CATALOG` bytes, hand-coded `verified_typed_local`, and stale `== 51` count — already silently broken at 53 on HEAD) | **Ticket 21 Zero-Rot Intrinsic Registry**: delete all manual digest/ordinal/count constants; compute `VerifiedArtifactIntrinsicAuthority(Arc<RuntimeIntrinsicRegistry>)` once on `LoadedUniverseArtifact` from `NATIVE_SURFACE_CATALOG` + `CanonicalUniverseFormalImage` with dynamic bijection count (`catalog.iter().filter(\|r\| r.runtime_intrinsic().is_some()).count()`). Remove `Tuple` from wrapper certification completely. | Makes registry rot structurally impossible across future Universe edits, eliminates per-compile/per-VM signature rescans, fixes the silently broken fast path on HEAD (53 -> 55 rows after `TupleLabeledSize` + `TupleAt`), and keeps nested `scope(None)` masking intact. |
| **OR-4** | **Spec 10 / 32 / 34** (transitional dual aliases for `Pack`, `Tuple::Entries`, `CallSite::Pack`, `[_:default:]`, `get(_:orElse:)`, `PositionalPackView` adapters) | **Single Clean-Cut Retirement (Zero Zombie Shims)** across `packages/universe` and all 30 in-repo packages. Retire proper `Pack` and obsolete Tuple shims atomically; keep legacy wire readers strictly behind historical `< V69`/`< V45` fail-closed gates (`ArtifactError::RetiredPackIdentity`). | All consumers live in-repo. Dual aliases double surface area, invite identity leaks between `Pack` and `Tuple`, and obscure mixed-indexing migration audits. |
| **OR-5** | **Live `telos-core/src/compiler/lib/patterns.rs:605–674, 1121–1174`** (25-instruction bytecode loops sending `rawPositionalSize`, `rawLabelAt`, `rawAt`) | **Introduce `Bytecode::TryGetTupleLabel(u16)`** with uniform stack effect `[tuple] -> [value_or_nil, found_bool]` (`-1 + 2 = +1`), replacing BOTH Tuple pattern loops with 6–7 straight-line instructions. Leave `emit_record_rest_temp` (`patterns.rs:763–815`, which operates on `Record`) untouched. | Strictly superior to `TupleFindLabelSlot`: eliminates the follow-up `[_]` send, eliminates second bounds/coordinate translation, eliminates the scratch `index_slot` local, handles `MetadataTuple`/`Unit` in O(1) with 0 reifications, keeps uniform static stack height for `validate.rs`, and unlocks total deletion of Tuple `raw*` primitives. |
| **OR-6** | **Fragmented per-feature schema increments** across Packs, Static Tuples, Residuals, `TupleAt`, and `TryGetTupleLabel` | **Single Consolidated Post-Pack-Retirement Schema Cutover**: `SEMANTIC_WORLD_SCHEMA_V69` (+ `STATIC_VALUE_GRAPH_SCHEMA_V5`) and `EXECUTABLE_SCHEMA_V45` (+ `PORTABLE_BYTECODE_ABI_V21`). | Ships one clean, atomic compatibility boundary covering Pack wire retirement, V5 boundary-compacted static tuples, source-ordered Tuple residuals, `PortableRuntimeIntrinsicOperationV1::TupleAt` (tag 48), and `PortableInstructionV1::TryGetTupleLabel` (tag 160). |
| **OR-7** | **Spec 20 / Live `residual.rs:198`** (lane-separated `StaticResidualData::Tuple { positionals, labels, labeled_values }`) | **Source-Ordered `StaticResidualData::Tuple { entries: Box<[StaticResidualTupleEntry]>, result_type: TypeId }`** retaining exact entry order (`Positional`, `FixedLabel`, `ComputedLabel`, `Expand { mode, source }`); delete `StaticResidualData::Pack`. | Lane-separated residuals cannot preserve Spec 18/20 evaluation order when a computed label fails or collides with an already-reserved label before a later payload expression runs. |
| **OR-8** | **TelosDoc Expectations `impl-spec/10–14`** (20-tranche waterfall coupling `@expect.*` to `@!timeout(900s)`, module-header policies, Release partitioning, and fiber stdout) | **Decoupled Core Expectations Engine across 4 Crates (`telos-doc`, `telos-ast`, `telos-semantic`, `telos-core`)** with opt-in, artifact-forbidden `Bytecode::ObserveSite(u32)` and immediate in-place GC-free `ExpectValuePattern` matching; deterministically migrate all 40 fixtures to canonical dotted `@expect.*` syntax. | Delivers immediate execution of all 40 fixtures / 505 directives in both opt-off and opt-on modes with zero production/benchmark overhead, zero guest `Value` retention across GC, non-vacuous execution (`count >= 1`), and zero throwaway code (Archon Phase 2 layers cleanly on top). |
| **OR-9** | **Spec 43 / Live `docs/decisions/README.md:128` + `docs/spec/lang/typing/tools/validate_registry.py:131–140`** (broken `0110` link, orphan `docs/spec/decisions/`, `validate_registry.py` asserting `Pack() != Unit` & `Closure *rest -> positional Pack`, 28 normative docs mentioning `Pack`) | **Atomic G8 Governance & Registry Closure**: promote orphan `0001` -> `docs/decisions/accepted/0110-class-subclassability-is-opt-in.md`, ratify **TDR-0111**, reconcile all 28 normative `docs/spec/lang/` docs, update `validate_registry.py` L131–140 to canonical Tuple laws, and gate release via `scripts/validate_release_gate.py`. | Eliminates broken normative links and stale Pack-era CI assertions, making G8 release sign-off machine-verifiable instead of manual prose inspection. |

---

## 2. Broad Context & Live Codebase Baseline

Auditing live `feat/const-data` (`HEAD d839d843e`) confirmed that core Stable Tuple machinery (G1–G7: ordered structural types, open lanes, `Tuple::At`/`Map`/`Positionals`/`Labeled`, `TupleObject`/`TupleSliceObject`/`MetadataTuple`, `GetTupleSlot`, `TypeDescriptor::Tuple`, checked lookup recipes, and `TupleSize`/`TuplePositionalSize`/`TupleLabelAt` intrinsics) is largely landed, while **five structural gaps** block completion and G8 release:

1. **Incomplete Direct-Native Tuple Surface & Broken Intrinsic Fast Path (Specs 10–13)**:
   - [tuple.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/tuple.telos#L44-L278) still retains `intrinsic type Entries`, 8 `internal native raw*` methods, `[_:default:]`, `get(_:orElse:)`, and `Tuple::doesNotUnderstand`.
   - [tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs#L992-L1037) implements `rawLabelAt` with `normalize_element_index` (silently accepting negative indices and `Float` and returning `RuntimeError::Internal` instead of guest `IndexError`), implements `rawPositionals`/`rawLabeled` via element-copying/materializing `finish_tuple` instead of O(1) views, and calls `BigInt::from_f64` directly in `range_slice_coordinate_big` (`L861–871`) even for `1e300`.
   - `TupleLabeledSize` exists in `telos-common`/`telos-core` VM executors but is NOT wired to a native `Tuple::labeledSize` primitive; `TupleAt` does not yet exist in `RuntimeIntrinsicOperation`.
   - [runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs#L390-L580) pins magic bytes and `== 51` while `generated.rs` already has 53 rows, silently disabling artifact fast-projection on HEAD.
   - [patterns.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs#L605-L674) and [patterns.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs#L1121-L1174) emit 25-instruction loops calling `rawPositionalSize`/`rawLabelAt`/`rawAt`, blocking `raw*` deletion.
2. **Static Tuple Canonical Identity Soundness Bug & 4× Backing Waste (Specs 19–20, 28)**:
   - [store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L170-L185) stores 16-byte `StaticValueRef`s inside `StaticTupleBacking` (4× larger than store-local 4-byte `StaticValueId`s), pays 20 B per root in `StaticTupleData`, and interns slices by `(backing, range)`.
   - Consequently [relation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1295-L1301) (`if sub_val == sup_val`) refutes `exact((10, 20, 30)[1..3]) <: exact((20, 30))`, splits canonical `TypeId`s, and causes cold-vs-artifact divergence.
   - [residual.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_eval/residual.rs#L192-L203) still carries `StaticResidualData::Pack` and lane-separated `StaticResidualData::Tuple`.
3. **20-Layer Proper `Pack` Footprint Still Alive (Specs 31–35)**:
   - `packages/universe/src/pack.telos`, `UniverseKey::Pack`, `TypeData::Pack`, `StaticPack*`, `Object::Pack`, `ValueTag::EmptyPack`, `Bytecode::{BuildPack, BuildStaticPack, FinishPack}`, `CallSite::Pack`, and downstream `PositionalPack`/`PositionalPackView`/`CompletePack` references remain active across Universe and ~12 downstream packages.
   - [metadata_value.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/reflect/metadata_value.telos#L35) represents `MetadataValue::Tuple(_ values: PositionalPack<MetadataValue>)`, silently dropping labels on labeled static Tuple attributes.
4. **No TelosDoc Expectations Runner (Spec 40 & `impl-spec/08`)**:
   - [directive.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-doc/src/directive.rs#L8-L32) only parses `@param`/`@typeparam`/`@returns`/`@raises`/`@see`. The 40 Stable Tuples `.telos` fixtures (505 legacy `@expect(...)` directives) cannot yet be executed end-to-end.
5. **Qualification & Normative Governance Gaps (Specs 41, 43)**:
   - `fixtures/artifact-roundtrip/consumer/src/main.telos` uses bare `export fn` imports (`row`, `firstOf`, ...) rather than TDR-0102 selector routes (`row(_)`, `firstOf(_)`), and top-level `export fn` source-denied artifact routing remains unverified since G1f.
   - 28 markdown docs under `docs/spec/lang/` still specify `Pack` (49 hits in `callables/arguments.md`), [validate_registry.py](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/spec/lang/typing/tools/validate_registry.py#L131-L140) asserts `Pack() != Unit` and `Closure *rest -> positional Pack`, and [README.md](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/decisions/README.md#L128) contains a broken link to `./accepted/0110-class-subclassability-is-opt-in.md`.

```mermaid
flowchart LR
    S1["Slice S1: Direct-Native Tuple API, 5 Intrinsics, Ticket 21 Zero-Rot Registry, TryGetTupleLabel"]
    S2["Slice S2: Canonical StaticTupleId (4B IDs + Content Index), Ordered Residuals, V5 Static Graph"]
    S3["Slice S3: 20-Layer Proper Pack Retirement, MetadataValue Labels, Consolidated V69/V45 Schema, Universe Rebuild"]
    S4["Slice S4: TelosDoc Expectations Engine (4 Crates), Fixture Migration, Dual-Mode 40-Fixture Corpus"]
    S5["Slice S5: Source-Free / Incremental / Hostile Matrices, validate_registry.py, TDR-0110/0111, G8 Gate"]

    S1 --> S3
    S2 --> S3
    S3 --> S4
    S3 --> S5
    S4 --> S5
```

---

## 3. Deep Technical Architecture & Designs

### 3.1 Pillar A: Final Typed Tuple API, Direct-Native Kernels, Ticket 21 Registry, & `TryGetTupleLabel`

#### A.1 Final Public Surface ([tuple.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/tuple.telos))
Retire `intrinsic type Entries: Type`, all 8 `internal native raw*` selectors (`rawFromList`, `rawSize`, `rawAt`, `rawPositionalSize`, `rawLabelAt`, `rawPositionals`, `rawLabeled`, `rawSlice`), `private rawAtChecked`, `private findLabel`, `private access`, `[_ key: Dynamic, default: Dynamic]`, `get(_ key: Dynamic, orElse:)`, and `Tuple::doesNotUnderstand`.

```telos
export intrinsic data Tuple<***Es>(***Es)

impl<***Es> Tuple<***Es> {
  intrinsic type Positionals: Type
  intrinsic type Labeled: Type
  intrinsic type Element: Type
  intrinsic type At<I: Int>: Type
  intrinsic type Map<F: Type -> Type>: Type

  native size -> Int
  native positionalSize -> Int
  native labeledSize -> Int

  native positionals -> Tuple<***Es>::Positionals
  native labeled -> Tuple<***Es>::Labeled
  native labelAt(_ index: Int) -> Symbol

  native at(_ index: Int) -> Option<Tuple<***Es>::Element>
  native get(_ label: Symbol) -> Option<Tuple<***Es>::Labeled::Element>

  native [_ index: Int] -> Self::Element
  native [_ label: Symbol] -> Self::Labeled::Element
  native [_ range: Range] -> (*: Self::Positionals::Element, **: Self::Labeled::Element)

  /// Honest typed List -> open positional Tuple conversion (replaces Dynamic rawFromList).
  native Self.fromList<T>(_ items: List<T>) -> (*: T)

  first -> Option<Tuple<***Es>::At<0>> = self.at(0)
  last -> Option<Tuple<***Es>::At<-1>> = self.at(-1)
  // toString, iter, zipped, ==, !=, hash rewritten strictly over size / positionalSize / labeledSize / labelAt / [_]
}
```

**In-Universe `raw*` Callers Migrated**:
- `packages/universe/src/collection/bytes.telos:208`: `Tuple.fromList<Int>(items)`.
- `packages/universe/src/tuple.telos:476` (`TupleZipIter::next`): `Tuple.fromList<Any>(items)` (yielding `(*: Any)`).
- `packages/universe/src/text/substring.telos` (16 call sites: `L64, 202, 212, 218, 238, 249, 260, 291–292, 427–428, 443–444, 475–476, 839–840`): replace `bounds.rawAt(0)` / `pair.rawAt(1)` with `.0` / `.1` (direct zero-dispatch `GetTupleSlot`).

#### A.2 Direct-Native Host Kernels & Bug Fixes ([tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs))

1. **Strict Non-Negative `labelAt(_ index: Int) -> Symbol` + Guest `IndexError`**:
   Replace `tuple_raw_label_at_immediate_kernel` and `tuple_raw_label_at` (which currently normalize negative indices and accept `Float`, raising `RuntimeError::Internal`) with:
   ```rust
   #[inline]
   pub(crate) fn tuple_label_at_immediate_kernel(vm: &mut VM, receiver: Value, index: i64) -> PhResult<Option<Value>> {
       if receiver.as_obj().and_then(|id| vm.heap.as_metadata_tuple(id)).is_some() {
           return Err(tuple_lookup_error(vm, "IndexError", "Tuple label index out of range").into());
       }
       let Some(tuple) = vm.tuple_view_value(receiver) else {
           return Ok(None);
       };
       let labels = tuple.labels();
       if index < 0 || (index as usize) >= labels.len() {
           return Err(tuple_lookup_error(vm, "IndexError", "Tuple label index out of range").into());
       }
       Ok(Some(Value::symbol(labels[index as usize])))
   }
   ```
   Public primitive `tuple_label_at` (`#[telos_native_macros::primitive(Tuple, "labelAt(_)", params = [Int], returns = Symbol, types = "(Int) -> Symbol", effects = pure, runtime_intrinsic = TupleLabelAt)]`):
   - Accepts strictly immediate `Int` or `LargeInt`.
   - Any negative `i64`, `i64 >= labels.len()`, or out-of-range `LargeInt` raises guest `IndexError("Tuple label index out of range")`.
   - Any non-`Int` (including `Float`) raises `RuntimeError::Type { expected: "Int", found }`.

2. **O(1) Zero-Copy `positionals` & `labeled` Views**:
   - `tuple_positionals` (`signature = abi_erased`, source-owned `Tuple<***Es>::Positionals`):
     - `MetadataTuple`: return `Ok(*receiver)` directly (**O(1), 0 element reifications!**).
     - `TupleView`: if `positional_len == 0` -> `Ok(Value::unit())`; if `labeled_len == 0` -> `Ok(*receiver)`; else `finish_tuple_slice(vm, *receiver, 0, positional_len as u32, 0, 0)` (**O(1) immutable `TupleSliceObject`, 0 copies!**).
   - `tuple_labeled` (`signature = abi_erased`, source-owned `Tuple<***Es>::Labeled`):
     - `MetadataTuple`: return `Ok(Value::unit())` (**O(1), 0 element reifications!**).
     - `TupleView`: if `labeled_len == 0` -> `Ok(Value::unit())`; if `positional_len == 0` -> `Ok(*receiver)`; else `finish_tuple_slice(vm, *receiver, 0, 0, 0, labeled_len as u32)` (**O(1) view!**).

3. **O(1) Zero-Allocation Clamping for Extreme `Float` Range Bounds**:
   In `normalize_range_slice_value` ([tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs#L861-L916)), fast-clamp finite integral `f64` values outside `[-size - 1, size]` *before* touching `BigInt::from_f64`:
   ```rust
   fn normalize_range_slice_value(vm: &VM, value: Value, size: usize, inclusive: bool) -> Option<usize> {
       if let Some(n) = value.as_int() {
           return Some(normalize_range_slice_bound_i64(n, size, inclusive));
       }
       if let Some(f) = value.as_float() {
           if !f.is_finite() || f.fract() != 0.0 {
               return None; // Preserve exact SliceError even on () or descending ranges
           }
           let n = size as f64;
           if f >= n {
               return Some(size);
           }
           if f < -n - 1.0 {
               return Some(0);
           }
           // Exact integer in [-n - 1, n): fits safely in i64/i128 with zero heap allocation.
           return Some(normalize_range_slice_bound_i64(f as i64, size, inclusive));
       }
       value
           .as_obj()
           .and_then(|id| vm.heap.as_large_int(id))
           .map(|big| normalize_range_slice_bound(big.clone(), size, inclusive))
   }
   ```
   *Result*: **O(1) time and 0 heap allocations** for all `f64` bounds including `±1e300`, while rejecting `NaN`, `±Inf`, and fractional floats with `SliceError` even on `()`.

4. **Complete 5-Op Mandatory Tuple Intrinsic Catalog (Zero `raw*` Bindings)**:

   | Public Selector | `RuntimeIntrinsicOperation` | `FastShape` | `may_allocate` | `may_raise` | `requires_call_environment` | `ignores_owner_specialization` |
   | :--- | :--- | :--- | :---: | :---: | :---: | :---: |
   | `Tuple::size` | `TupleSize` | `TupleValue` | `false` | `false` | `false` | `true` |
   | `Tuple::positionalSize` | `TuplePositionalSize` | `TupleValue` | `false` | `false` | `false` | `true` |
   | `Tuple::labeledSize` | `TupleLabeledSize` | `TupleValue` | `false` | `false` | `false` | `true` |
   | `Tuple::labelAt(_)` | `TupleLabelAt` | `TupleValueImmediateInt` | `false` | `true` (`IndexError`) | `false` | `true` |
   | `Tuple::at(_)` | `TupleAt` *(NEW, portable tag 48)* | `TupleValueImmediateInt` | `true` | `false` | `true` | `false` |

   - `TupleAt` executes `tuple_integer_lookup_immediate_kernel` + `construct_reified_tuple_at_result` using the call site's authenticated checked/declared `Option` specialization recipe (preserving `Option<Never>::None != Option<Int>::None` and `Some(None) != None`), bypassing `Invoke` frame setup completely. For `MetadataTuple`, `may_reenter` remains `false` (host-side descriptor materialization runs no guest code).

#### A.3 Ticket 21: Zero-Rot Intrinsic Registry (`Arc<RuntimeIntrinsicRegistry>` on `LoadedUniverseArtifact`)

Live [runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs#L390-L580) hardcodes `VERIFIED_REGISTRY_SOURCE` (32 bytes), `VERIFIED_REGISTRY_CATALOG` (16 bytes), `verified_typed_local`, and `== 51`, which silently failed as soon as G7 expanded `generated.rs` to 53 entries (and will expand to 55 entries after `TupleLabeledSize` + `TupleAt`).

**Replacement Architecture (Zero Magic Constants Forever)**:
1. **Delete** `VERIFIED_REGISTRY_SOURCE`, `VERIFIED_REGISTRY_CATALOG`, `verified_typed_local`, `from_verified_projection`, `verified_host_projection`, and the `== 51` assertion.
2. **Delete** `(UniverseKey::Tuple, RuntimeIntrinsicOperation::TupleSize)` from `wrapper_delegate_binding` (`L90`) and `runtime_intrinsic_wrapper_target` (`L169, L278`) — `Tuple::size` is now a direct `ExactCallable` native binding.
3. **Carry `Arc<RuntimeIntrinsicRegistry>` inside `VerifiedArtifactIntrinsicAuthority`**:
   ```rust
   #[derive(Clone, Debug)]
   pub struct VerifiedArtifactIntrinsicAuthority(Arc<RuntimeIntrinsicRegistry>);

   thread_local! {
       static SCOPED_INTRINSIC_REGISTRY: RefCell<Option<Arc<RuntimeIntrinsicRegistry>>> = const { RefCell::new(None) };
   }

   impl RuntimeIntrinsicRegistry {
       /// Builds and verifies the canonical intrinsic bijection from an admitted
       /// `CanonicalUniverseFormalImage` once per loaded Universe artifact.
       pub fn verified_artifact_authority(
           image: &crate::canonical_image::CanonicalUniverseFormalImage,
       ) -> Option<VerifiedArtifactIntrinsicAuthority> {
           use crate::canonical_image::CanonicalWorldProvenance;
           let CanonicalWorldProvenance::Artifact { compatibility, .. } = image.world().provenance() else {
               return None;
           };
           if compatibility.native_catalog_fingerprint != telos_native_surface::catalog_fingerprint().0 {
               return None;
           }
           let expected_count = NATIVE_SURFACE_CATALOG
               .iter()
               .filter(|record| record.runtime_intrinsic().is_some())
               .count();
           let registry = Self::from_catalog_and_signatures(&NATIVE_SURFACE_CATALOG, &image.snapshot().callable_signatures);
           if registry.by_callable.len() != expected_count || registry.by_native_key.len() != expected_count {
               return None;
           }
           Some(VerifiedArtifactIntrinsicAuthority(Arc::new(registry)))
       }

       /// Executes `f` against the active scoped artifact registry (zero refcount bump),
       /// falling back lazily to the process-shared semantic baseline outside artifact worlds.
       pub fn with_current<R>(f: impl FnOnce(&Self) -> R) -> R {
           SCOPED_INTRINSIC_REGISTRY.with(|cell| {
               if let Some(scoped) = cell.borrow().as_ref() {
                   return f(scoped);
               }
               f(Self::process_baseline())
           })
       }

       pub fn current() -> Arc<Self> {
           SCOPED_INTRINSIC_REGISTRY.with(|cell| {
               if let Some(scoped) = cell.borrow().as_ref() {
                   return Arc::clone(scoped);
               }
               Arc::clone(Self::process_baseline_arc())
           })
       }
   }
   ```
4. **Cache once on `LoadedUniverseArtifact`** ([canonical_artifact.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/modules/canonical_artifact.rs#L274)):
   - Add `intrinsic_authority: Option<VerifiedArtifactIntrinsicAuthority>` to `LoadedUniverseArtifact`, computed once during `finish_loaded_universe_telosc` (failing closed under strict Universe loads if `None`).
   - Clone that cheap `Arc` handle in `LoadedUniverseArtifact::compile_user_entry_with_options`, `bootstrap_vm`, `package_executable.rs`, and `VM.artifact_intrinsic_authority` (eliminating repeated signature-table scans on every compile/VM creation).
   - Migrate the 8 production callers (`validate.rs` [2], `semantic_materialize.rs` [2], `semantic.rs` [1], `vm/runtime_intrinsic.rs` [1], `semantic_lowering.rs` [2]) to `RuntimeIntrinsicRegistry::with_current(...)` / `current()`.
   - Preserve exact nested masking: `VerifiedArtifactIntrinsicAuthority::scope(None)` pushes `None` and masks any enclosing artifact receipt until dropped.

#### A.4 Pattern Matching Bytecode Adjudication: `TryGetTupleLabel` vs `TupleFindLabelSlot`

Live [patterns.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs#L605-L674) (`emit_labeled_tuple_value_temp_at_depth`) and [patterns.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs#L1121-L1174) (`emit_required_labeled_tuple_value`) currently emit a 25-instruction bytecode loop with a scratch local sending `size`, `rawPositionalSize`, `rawLabelAt`, and `rawAt`. *(Note: `patterns.rs:763–815` is `emit_record_rest_temp` for `Record`, NOT `Tuple`, and remains untouched.)*

| Metric | `Bytecode::TupleFindLabelSlot(u16)` | **`Bytecode::TryGetTupleLabel(u16)` (SELECTED)** |
| :--- | :--- | :--- |
| **Stack Effect** | `[tuple] -> [slot_int]` (`-1 + 1 = 0`) | **`[tuple] -> [value_or_nil, found_bool]` (`-1 + 2 = +1`, uniform)** |
| **Follow-up Read** | Requires `Dup`, `Const(0)`, `>=`, `JumpIfFalse`, `GetLocal(tuple)`, `Swap`, `Invoke([_])` (second bounds check + coordinate decode) | **None** — returns extracted element and hit bit in 1 host instruction |
| **Emitted Code Size (Match / Destructure)** | ~11 instructions + scratch/stack shuffle | **6 instructions (fallible) / 7 instructions (required)**, **0 loops**, **0 scratch index local** |
| **Host Lookup Complexity** | 2 lookups (`find_label_index` + `tuple_integer_lookup`) | **1 lookup**: `tuple.find_label_index(sym)` (O(1) warm hash map / O(L) small scan) -> direct `tuple.labeled_value_at(idx)` |
| **`MetadataTuple` / `Unit` Cost** | Returns `-1` | Pushes `[Value::nil(), Value::bool(false)]` in **O(1), 0 element reifications** |
| **Static Verifier (`validate.rs`)** | Uniform stack delta `0` | **Uniform stack delta `+1`** across both hit and miss paths; validates `u16` is `SymbolConstant` |

**Final `Bytecode::TryGetTupleLabel(u16)` Specification (Portable Tag `160`, `PORTABLE_BYTECODE_ABI_V21`)**:
- **Operand**: `label: u16` (`ConstantDomain::SymbolConstant`, verified by `telos-core/src/artifact/validate.rs`).
- **Execution (`telos-core/src/vm/dispatch.rs`)**:
  ```rust
  Bytecode::TryGetTupleLabel(label_idx) => {
      let receiver = self.pop()?;
      let label_sym = self.constant_symbol(label_idx)?;
      if receiver.is_unit()
          || receiver.as_obj().and_then(|id| self.heap.as_metadata_tuple(id)).is_some()
      {
          self.push(Value::nil())?;
          self.push(Value::bool(false))?;
      } else if let Some(tuple) = self.tuple_view_value(receiver) {
          if let Some(idx) = tuple.find_label_index(label_sym) {
              let value = tuple.labeled_value_at(idx);
              self.push(value)?;
              self.push(Value::bool(true))?;
          } else {
              self.push(Value::nil())?;
              self.push(Value::bool(false))?;
          }
      } else {
          return Err(RuntimeError::Type {
              expected: "Tuple",
              found: receiver.type_name(),
          });
      }
  }
  ```
- **Emitted Pattern Sequence (`emit_labeled_tuple_value_temp_at_depth`)**:
  ```text
  GetLocal(tuple_slot)              ; stack: [..., tuple]
  TryGetTupleLabel(label_const)     ; stack: [..., value_or_nil, found_bool]
  JumpIfFalse(miss)                 ; stack: [..., value_or_nil]
  SetLocal(value_slot)              ; store matched element (uses depth slot directly; -1 scratch local!)
  Pop                               ; stack: [...]
  Jump(done)
  miss:
  Pop                               ; pop nil; stack: [...]
  Jump(failure)                     ; recorded in `failures`
  done:
  ```

---

### 3.2 Pillar B: Complete 20-Layer Proper `Pack` Retirement & Consolidated Schema Cutover

#### B.1 Strict Classification Boundary (Retire vs Isolate vs Survive)

| Disposition | Exact Symbols & Modules | Contract |
| :--- | :--- | :--- |
| **RETIRE (Delete from Canonical Production)** | `packages/universe/src/pack.telos`, `UniverseKey::Pack`, `CoreDeclarationIds.pack`, `TypeData::Pack`, `PackType`, `PackFromPacks`, `ScopedTypeData::Pack*`, `StaticPackBacking`/`StaticPackData`/`StaticPackId`/`StaticValueData::Pack`, `StaticResidualData::Pack`, `Object::Pack`/`PackObject`/`PackSliceObject` (`heap/pack.rs`), `ValueTag::EmptyPack`, `finish_pack*`/`ProductShape::Pack`/`AnonymousProductKind::Pack`, `PackView`, `primitive/pack.rs`, `CALL_REQUIREMENT_PACK`, `CallSite::Pack`, `Bytecode::{BuildPack, BuildStaticPack, FinishPack}` | **Deleted** from Universe, semantic store, compiler lowering, and VM heap/value representation. Zero proper `Pack` values or types can exist at compile time or runtime. |
| **ISOLATE (Legacy Wire Readers Only)** | `telos-compiler-artifact`: `StaticValueV1::Pack` (tag 14), `StaticPackBackingV1`, `StaticPackSliceV1`, `TypeNode::Pack`, `ArtifactTypeData::Pack`, `ConstantV1::EmptyPack`, `PortableInstructionV1::{FinishPack (113), BuildStaticPack (114), BuildPack (115)}` | Discriminant numbers **permanently reserved**. Decodable ONLY under historical schema versions (`< V69` / `< V45` / `< V5`) for inspection tools. Writers NEVER emit; semantic import and executable admission **fail closed** with `ArtifactError::RetiredPackIdentity`. |
| **SURVIVE (Private Kinded Lane IR)** | `KindData::PackRepr { lane, element }`, `PackLane`, `GenericParameterMode`, `RestMode`, `TypeData::{TypePack, LabeledTypePack, CompleteTypePack, TypePackConcat, LabeledTypePackConcat, TupleFromPacks, CallableFromPacks}`, `ScopedTypeData::ScopedPackRemainder`, `KindV1::PackRepr`, `telos-type-meta::{PackLaneRef, GenericParameterModeRef, RestModeRef}` | **Preserved**. `classifier_of_kind` (`types/store.rs`) classifies `PackRepr { Positional/Labeled/Complete, elem }` strictly as canonical open `Tuple` (`(*: elem)`, `(**: elem)`, `(***: elem)`) — never `TypeData::Pack`. |
| **SURVIVE (Private Dynamic Call Assembly)** | `ArgumentPackBuilderObject` (`heap/pack_builder.rs`, `Object::PackBuilder`), `compile_dynamic_pack_items`, `InvocationLayout`, argument windows, `RuntimeCallKeyPack`, `NewArgumentPack`, `PackPushPositional`, `PackReserve*`, `PackFill*`, `PackExpand*`, `PackTryExpandTuplePositionals`, `InvokePack`, `SuperSendPack`, `FinishTuplePack` | **Preserved** strictly as private non-escaping runtime transport. `FinishTuplePack` finalizes directly to `Tuple`/`Unit`. |
| **OUT OF SCOPE** | Existential trait-witness packing (`Bytecode::PackExistential`) | **Untouched**. |

#### B.2 Lossless Labeled Reflection Upgrade ([metadata_value.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/reflect/metadata_value.telos))
Currently `MetadataValue::Tuple(_ values: PositionalPack<MetadataValue>)` silently drops labels from labeled static Tuple attributes! Upgrade atomically alongside Pack retirement:
```telos
export data MetadataLabeledEntry(
  label: Symbol,
  value: MetadataValue
)

export data MetadataValue {
  Unit
  Bool(_ value: Bool)
  Int(_ literal: String)
  Float(_ value: Float)
  String(_ value: String)
  Symbol(_ value: Symbol)
  Tuple(positionals: (*: MetadataValue), labeled: (*: MetadataLabeledEntry))
  Record(_ fields: (*: MetadataField))
}
```
Update `telos-core/src/vm/attribute.rs` and `telos-semantic/src/metadata/static_value.rs` atomically so attribute reflection preserves exact positional elements AND encounter-ordered labeled entries without loss.

#### B.3 Universe & 30-Package Downstream Migration Map
1. **Universe (`packages/universe/src/`)**:
   - Delete `pack.telos`; remove `pack` exports from `.telos`.
   - Migrate `message.telos` (`typeArguments: (*: TypeDescriptor)`, `argumentTypes -> (*: TypeDescriptor)`), `selector.telos` (`slots: (*: SelectorSlot)`, `labels -> (*: Symbol)`), `callable/method.telos` (`attributes<T>() -> (*: T)`), `callable/dispatch.telos` (`CallShape::Arguments: (***: Type)`, `Accepts<Sel, G: (*: Type)>`, `Applies<Sel, G: (*: Type), A: (***: Type)>`, `CallKey<S, Sel, G: (*: Type), A: (***: Type)>`, `CallSite::Generics: (*: Type)`, `CallSite::Arguments: (***: Type)`, delete `CallSite::Pack`), `attribute.telos`, `type/{domain,shape}.telos`, and `reflect/{generic_signature,type_parameter,type_descriptor,structural,metadata_attribute,module_metadata,attribute,routes,dynamic_route}.telos`.
2. **Downstream In-Repo Packages**:
   - `packages/testkit/src/registration.telos`: remove `from universe.pack import ...`; rewrite `L501–509` cursor loop over `0..args.positionalSize`.
   - `packages/telogue/src/{sequence,predicate,query,base,term}.telos`: replace `PositionalPackView` cursors with `t.positionals`, `t.positionalSize`, `t[i]` preserving `IndexError`.
   - `packages/weave/src/{support/packs,mirror/snapshot,mirror/method_index,mirror/type_text}.telos` & `packages/weave-composable-api/src/{support/packs,support/exact_route,mirror/type_text}.telos`: migrate `Pack*Descriptor` / `TypeDescriptor::Pack` matches to `TupleElementDescriptor` / `TupleTailDescriptor` / `TupleShapeDescriptor` / `TypeDescriptor::Tuple`; rewrite `Packs.typed<T>` over `Tuple`.
   - `packages/{cli,proto,attributes,hypothesis,telos-semantic,telos-parser,typing,attribute-lab}/`: migrate all `PositionalPack`/`CompletePack`/`Pack` types to `(*: T)`/`(***: T)`/`Tuple`.
   - **Mandatory Mixed-Indexing Audit**: Every migrated site indexing a mixed `Pack` via `p[i]` (especially `p[-1]`) MUST be audited and rewritten as `t.positionals[i]` unless total-order indexing is genuinely intended.

#### B.4 Consolidated Post-Pack-Retirement Schema Cutover (`V69` / `V45` / `ABI V21` / `Static V5`)

> [!IMPORTANT]
> All wire changes across Slices S1–S3 land under **one single consolidated compatibility cutover** to avoid fragmented schema churn (`V69/V70/V71`).

| Layer | Current Live Version | Consolidated Cutover | Atomic Contents | Historical `< Cutover` Rule |
| :--- | :--- | :--- | :--- | :--- |
| **Semantic World** | `SEMANTIC_WORLD_SCHEMA_V68` | **`SEMANTIC_WORLD_SCHEMA_V69`** | Retires `TypeNode::Pack` & `Tuple::Entries` from emission; encodes source-ordered `StaticResidualData::Tuple` (`Positional \| FixedLabel \| ComputedLabel \| Expand`); retires `StaticResidualData::Pack`; embeds `STATIC_VALUE_GRAPH_SCHEMA_V5`. | Legacy decoders inspect `< V69`; semantic import fails closed with `ArtifactError::RetiredPackIdentity` if any Pack node/residual/value is encountered. |
| **Static Value Graph** | `STATIC_VALUE_GRAPH_SCHEMA_V4` | **`STATIC_VALUE_GRAPH_SCHEMA_V5`** | Boundary-compacted visible-only `tuples` + `tuple_lanes`; omits `pack_backings`/`packs`; reserves `StaticValueV1::Pack` (tag 14) as invalid in V5. | V1–V4 decode retained strictly for inspection; V5 decode rejects tag 14 or non-empty Pack pools immediately. |
| **Executable Image** | `EXECUTABLE_SCHEMA_V44` | **`EXECUTABLE_SCHEMA_V45`** | Adds `PortableRuntimeIntrinsicOperationV1::TupleAt` (tag 48); retires `AnonymousProductKind::Pack`, `ConstantV1::EmptyPack`, and `Tuple` wrapper certificates; pairs strictly with `PORTABLE_BYTECODE_ABI_V21`. | Legacy readers inspect `< V45`; validator rejects Pack constants/products/opcodes and any `ObserveSite` probe before VM materialization. |
| **Portable Bytecode ABI** | `PORTABLE_BYTECODE_ABI_V20` | **`PORTABLE_BYTECODE_ABI_V21`** | Adds `PortableInstructionV1::TryGetTupleLabel { label: u16 => SymbolConstant }` (tag 160, stack delta `+1`); retires `FinishPack` (113), `BuildStaticPack` (114), `BuildPack` (115). | Tags 113–115 rejected under ABI `>= V21`; `Bytecode::ObserveSite` has NO portable tag and fails serialization unconditionally. |

---

### 3.3 Pillar C: Compact Canonical Static Tuples (`slice_id == direct_id`), Visible Identity, & Ordered Residuals

#### C.1 Solving the Static Tuple Canonical Identity Bug, 4× Memory Waste, & P12 Simultaneously

Live `feat/const-data` has two severe defects in [store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L170-L185):
1. **4× Memory Waste**: `StaticTupleBacking` stores `Box<[StaticValueRef]>` (16 bytes per element: `StaticValueStoreId(u64)` + `StaticValueId(u32)` + 4 B pad) despite Spec 19's Child-Store Invariant guaranteeing every child belongs to `self.id`.
2. **Canonical Identity Soundness Bug**: `StaticTupleData` (and a naive bit-31 split arena) interns views by `(backing_id, range)`. Therefore `intern_tuple_slice((10, 20, 30), 1, 2, 0, 0)` gets `StaticValueId(V2)` while `intern_tuple_lanes([20, 30], [])` gets `StaticValueId(V1 != V2)`. At [relation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1295-L1301):
   ```rust
   (TypeData::Exact(sub_val), TypeData::Exact(sup_val)) => {
       if sub_val == sup_val { RelationOutcome::proven(()) }
       else { RelationOutcome::Refuted(...) } // BUG: Refutes exact((10,20,30)[1..3]) <: exact((20,30))!
   }
   ```
   This also breaks `TypeId` uniqueness for `exact(...)`, breaks generic `Foo<(10,20,30)[1..3]> == Foo<(20,30)>`, and causes cold-vs-artifact divergence once boundary compaction turns views into roots.

**Final Architecture — Bit-31 Root/View Split Arena + 4-byte `StaticValueId` Backings + Content-Indexed Visible Canonicalization**:

```rust
/// Bit-31 tagged store-local Tuple handle (4 bytes).
/// - bit 31 == 0: compact root indexing `tuple_backings[idx]` directly (0 B view tax!)
/// - bit 31 == 1: sparse zero-copy sub-slice indexing `tuple_views[idx & 0x7FFF_FFFF]`
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticTupleId(u32);

impl StaticTupleId {
    const VIEW_BIT: u32 = 1 << 31;
    const INDEX_MASK: u32 = !Self::VIEW_BIT;

    #[inline] pub const fn root(backing: StaticTupleBackingId) -> Option<Self> {
        (backing.0 < Self::VIEW_BIT).then_some(Self(backing.0))
    }
    #[inline] pub const fn view(view: StaticTupleViewId) -> Option<Self> {
        (view.0 < Self::VIEW_BIT).then_some(Self(view.0 | Self::VIEW_BIT))
    }
    #[inline] pub const fn is_view(self) -> bool { (self.0 & Self::VIEW_BIT) != 0 }
    #[inline] pub const fn as_root(self) -> Option<StaticTupleBackingId> {
        (!self.is_view()).then_some(StaticTupleBackingId(self.0))
    }
    #[inline] pub const fn as_view(self) -> Option<StaticTupleViewId> {
        self.is_view().then_some(StaticTupleViewId(self.0 & Self::INDEX_MASK))
    }
}

/// Pure, compact complete backing storing 4-byte store-local IDs (4× smaller than `StaticValueRef`).
/// Inline header: 48 bytes (3 boxed slices). Zero view/range fields. Zero prefix-hash field.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticTupleBacking {
    pub positionals: Box<[StaticValueId]>,   // 4 B/elem (was 16 B StaticValueRef)
    pub labels: Box<[StaticSymbolId]>,        // 4 B/elem
    pub labeled_values: Box<[StaticValueId]>, // 4 B/elem (was 16 B StaticValueRef)
}

/// Sparse 20-byte sub-slice descriptor sharing an immutable `StaticTupleBacking` with 0 child copies.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticTupleView {
    pub backing: StaticTupleBackingId,
    pub positional_start: u32,
    pub positional_len: u32,
    pub labeled_start: u32,
    pub labeled_len: u32,
}

/// Compact content-hash bucket (99.999999% inline `One` = 8 bytes, zero heap allocation).
#[derive(Clone, Debug)]
enum StaticTupleBucket {
    One(StaticTupleId),
    Many(Box<[StaticTupleId]>),
}

/// Lazily allocated ONLY in `StaticValueStore::backing_prefix_hashes` when a large backing
/// (`positionals.len() + labels.len() > 64`) is actually sliced, yielding O(1) slice range hashes.
#[derive(Debug)]
struct BackingPrefixHashes {
    pos_prefix: Box<[u64]>,     // len = positionals.len() + 1, mod M = (1 << 61) - 1
    lab_sym_prefix: Box<[u64]>, // len = labels.len() + 1
    lab_val_prefix: Box<[u64]>, // len = labeled_values.len() + 1
}
```

**Canonical Visible Content Hash & O(1) Large-Slice Lookup Algorithm**:
- Define fixed 64-bit Mersenne prime $M = 2^{61} - 1$ (`0x1FFF_FFFF_FFFF_FFFF`) and fixed odd base $B$ (with shared global `POW_B` table extended lazily). All arithmetic uses branchless `u128` modular reduction `mod_m61(x) = ((x & M) + (x >> 61))` with one final conditional subtract — zero division instructions!
- For any visible tuple slices `(vis_pos: &[StaticValueId], vis_labels: &[StaticSymbolId], vis_lab_vals: &[StaticValueId])`:
  - `h_pos = poly_hash_u32(vis_pos)` (or `O(1)` `(P[end] + M - mul_m61(P[start], pow_b[len])) % M` from `BackingPrefixHashes` when slicing a backing with `> 64` entries!).
  - `h_lsym = poly_hash_u32(vis_labels)` (or `O(1)` prefix diff).
  - `h_lval = poly_hash_u32(vis_lab_vals)` (or `O(1)` prefix diff).
  - `content_hash = splitmix64(mix(vis_pos.len(), vis_labels.len(), h_pos, h_lsym, h_lval))` — **guaranteed bit-identical** whether computed directly on a root or via $O(1)$ prefix subtraction on a slice!

```mermaid
flowchart TD
    A["intern_tuple_lanes(pos, lab) OR intern_tuple_slice(ref, off, len)"] --> B{"Visible arity == 0?"}
    B -- "Yes" --> C["Return StaticValueData::Unit"]
    B -- "No (slice whole range)" --> D["Return existing StaticValueRef (O(1))"]
    B -- "No (new root or proper sub-slice)" --> E["Compute visible content_hash (O(1) via lazy prefix table if large slice)"]
    E --> F{"Hit in FrozenStaticValuePrefix::tuple_by_content_hash OR local tuple_content_index?"}
    F -- "Hit + exact visible slice match" --> G["Return EXISTING StaticTupleId -> GUARANTEES slice_id == direct_id"]
    F -- "Miss (root)" --> H["Push StaticTupleBacking (4B IDs), StaticTupleId::root(id) (0B view tax), insert content_hash"]
    F -- "Miss (sub-slice)" --> I["Normalize to ultimate backing, push 20B StaticTupleView (0 child copies), StaticTupleId::view(id), insert content_hash"]
```

**Why Every Store Invariant & Edge Case Holds**:
1. **Hard Canonical Identity Theorem (`slice_id == direct_id`)**:
   - Because `StaticSymbolId` and `StaticValueId` are strictly canonical within a store lineage (including exact `Float` bits and exact `result_type` on `Variant`/`Data`/`Sequence`), two static Tuples are observationally identical under `TypeData::Exact`, `StaticArgument::Value`, `===`, `==`, and `StaticSemanticFingerprinter` **if and only if** their visible `(vis_pos: &[StaticValueId], vis_labels: &[StaticSymbolId], vis_lab_vals: &[StaticValueId])` slices are equal.
   - Because BOTH `intern_tuple_lanes` AND `intern_tuple_slice` probe the exact same `FrozenStaticValuePrefix::tuple_by_content_hash` + local `tuple_content_index` before allocating, **creating `(20, 30)` directly or slicing `(10, 20, 30)[1..3]` in ANY order ALWAYS yields the exact same `StaticTupleId` and `StaticValueId`!**
   - [relation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1295-L1301) proves `exact((10, 20, 30)[1..3]) <: exact((20, 30))` in **O(1)** via `sub_val == sup_val` with zero structural recursion!
2. **Frozen Prefix Simplicity (`FrozenStaticValuePrefix`)**:
   - Because artifact export compacts views at the boundary (**OR-2**), `FrozenStaticValuePrefix` stores ONLY compact roots:
     - `tuple_backings: Box<[StaticTupleBacking]>` (4 B per element!)
     - `tuple_by_content_hash: Box<[(u64, StaticTupleBackingId)]>` (sorted by `(hash, id)`, binary searched in $O(\log F)$ with zero slice scan on miss!)
   - **Deletes** `tuples`, `tuple_to_id`, `pack_backings`, `pack_backing_to_id`, `packs`, `pack_to_id` (6 frozen tables collapsed to 2!).
3. **Zero-Copy Store Accessors**:
   - Expose zero-copy slice getters returning 4-byte IDs: `tuple_positional_ids(&self, id) -> Result<&[StaticValueId], _>`, `tuple_labels(&self, id) -> Result<&[StaticSymbolId], _>`, `tuple_labeled_value_ids(&self, id) -> Result<&[StaticValueId], _>`.
   - Expose zero-alloc `ExactSizeIterator<Item = StaticValueRef>` adapters (`tuple_positionals_iter`, `tuple_labeled_values_iter`) and direct indexers (`tuple_positional_at`, `tuple_labeled_value_at`, `tuple_total_at`, `tuple_get_by_label`, `tuple_lane_lens`). Only ~12 call-site files exist across `telos-semantic` and `telos-core`.
4. **Memory & Complexity Summary**:

| Metric | Live `feat/const-data` | New Architecture | Improvement |
| :--- | :--- | :--- | :--- |
| **Root Tuple backing per element** | 16 B (`StaticValueRef`) | **4 B (`StaticValueId`)** | **4.0× smaller** |
| **Root Tuple view-descriptor tax** | 20 B (`StaticTupleData`) + hash entry | **0 B** (`bit 31 = 0`) | **∞ (eliminated)** |
| **Proper sub-slice creation (miss)** | 20 B, O(1), **BROKEN `slice_id != direct_id`** | **20 B, 0 child copies, O(1) via lazy prefix hashes (large) / O(k) tiny ($k \le 64$)** | **Sound + P12 compliant** |
| **Exact type relation `exact(slice) <: exact(direct)`** | **REFUTED (BUG)** | **PROVEN in O(1)** (`sub_val == sup_val`) | **Soundness bug fixed** |
| **Frozen prefix tables for Tuple/Pack** | 8 tables (`tuple_backings`, `tuples`, `pack_backings`, `packs` + 4 indexes) | **2 tables** (`tuple_backings` + `tuple_by_content_hash`) | **4× fewer tables** |
| **Artifact `.telosc` hidden-entry bloat** | Can leak hidden Pack backings | **0 hidden entries** (V5 visible compaction) | **Zero bloat / leak** |

#### C.2 `semantic_eq` vs `language_exact_eq` & Canonical Fingerprinting
1. **`semantic_eq` (`==`)**: Compares visible `tuple_positional_ids`, visible `tuple_labels` (by symbol spelling), and visible `tuple_labeled_value_ids` recursively (using `static_float_eq` for `Float`). Remove `StaticValueData::Pack` branch.
2. **`language_exact_eq` (`===`)** *(NEW)*: Recursive exact equality distinct from `semantic_eq` on `Float` (IEEE-754 exactness law per Telos value spec: `-0.0 != +0.0`, canonical NaN), `Data`/`Variant` (exact `result_type` + variant + recursive `language_exact_eq`), and `Tuple` (visible lanes + recursive `language_exact_eq`, strictly independent of root/view). Note: for any two refs in the same store without `Float` NaN nuances, `left == right` short-circuits to `true` in O(1)!
3. **Eliminating `TypeId.0` Leak in `content_fingerprint` (`store.rs:2588–2650`)**:
   - Restrict `StaticValueStore::content_fingerprint` to `pub(crate) fn local_debug_hash` (never used as a persistent query or cross-snapshot cache key).
   - Ensure `StaticSemanticFingerprinter::value` (`db/static_fingerprint.rs`) hashes `StaticValueData::Tuple(id)` using ONLY visible `(pos_len, lab_len, recursive pos child fingerprints, (label spelling, recursive lab child fingerprint))` — preserving `MetadataExporter::type_fingerprint(result_type)` on child `Variant`/`Data`/`Sequence` so `Option<Never>::None` != `Option<Int>::None` with zero backing/view IDs.

#### C.3 Source-Ordered Checked Construction & Residuals ([residual.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_eval/residual.rs))
- Delete `StaticResidualData::Pack`.
- Replace lane-separated `StaticResidualData::Tuple` with exact source-ordered entries:
  ```rust
  #[derive(Clone, Debug, Eq, Hash, PartialEq)]
  pub enum StaticResidualTupleEntry {
      Positional(StaticEvalTerm),
      FixedLabel { label: Box<str>, value: StaticEvalTerm },
      ComputedLabel { label: StaticEvalTerm, value: StaticEvalTerm },
      Expand { mode: RestMode, source: StaticEvalTerm },
  }

  // In StaticResidualData:
  Tuple {
      entries: Box<[StaticResidualTupleEntry]>,
      result_type: TypeId,
  },
  ```
- **Evaluation & Specialization Timing Invariant (Specs 18 & 20)**:
  - `checker/tuple_literal.rs` publishes `CheckedTupleEntryPlan` (`Positional | FixedLabel | ComputedLabel | Expand`) in exact source order.
  - Both `static_eval/machine.rs` and `static_eval/specialize.rs` replay entries strictly left-to-right:
    - On `ComputedLabel`: reduce `label` BEFORE `value`. Non-`Symbol` -> fail `ComputedLabelNotSymbol` BEFORE evaluating `value`. Duplicate against already-reserved labels -> fail `DuplicateTupleLabel` BEFORE evaluating `value` or any later entry!
    - On `Expand`: stream directly from visible `StaticTupleId` lanes (`Unit` contributes 0 entries), validating label uniqueness in encounter order.
    - Call `intern_tuple_lanes` only once all entries reduce to concrete values.
  - Update `StaticSemanticFingerprinter::residual` (`db/static_fingerprint.rs`) and `SEMANTIC_WORLD_SCHEMA_V69` portable residual codec to serialize/hash `entries` in exact source order with per-variant discriminants.

---

### 3.4 Pillar D: TelosDoc Expectations Core Engine, Qualification Matrices, & G8 Closure

#### D.1 Decoupled 4-Crate TelosDoc Expectations Engine (Spec 40 & `impl-spec/08`)

```mermaid
flowchart LR
    Src["40 .telos Fixtures (Canonical Dotted @expect.*)"] --> Doc["1. telos-doc: Parse DocDirectiveSyntax::Expect + Multiline Blocks"]
    Doc --> Attach["2. telos-semantic: attach_module_expectations (OwnerId, ExprId)"]
    Attach --> Check["Ordinary SemanticSnapshot Check (UNMODIFIED, Zero Contextualization!)"]
    Check --> SemEval["3. telos-semantic: evaluate_semantic_expectations (@expect.type, .value.static, .tuple.lookup.*, .diagnostic)"]
    Check --> Lower["4. telos-core Compiler (observe_expectations: Some -> Bytecode::ObserveSite(u32))"]
    Lower --> VM["5. telos-core VM: Immediate In-Place GC-Free ExpectValuePattern & Canonical RuntimeType Matcher"]
    VM --> Gate["Non-Vacuous Finalize (executed_count >= 1) x Dual Mode (ProductOpt Off & On)"]
```

1. **Layer 1 — `telos-doc` ([directive.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-doc/src/directive.rs), `parser.rs`, `diagnostic.rs`)**:
   - Add `ExpectationNamespace` (`Value`, `ValueStatic`, `Type`, `TypeRuntime`, `TypeBinding`, `Class`, `Diagnostic`, `Error`, `Stdout`, `Stderr`, `TupleLookupPresence`, `TupleLookupSlot`), `ExpectationOption { name, value, range }`, and `DocDirectiveSyntax::{Expect, Msg, Issue, Note}`.
   - Parse `@expect` and `@expect.<seg>[.<seg>...]` ONLY at directive boundaries outside fenced code blocks / inline code. Reject legacy `@expect(type)` as non-canonical (`DocDiagnosticCode::UnknownExpectationNamespace`). Support single-line and triple-quoted (`"""..."""`) dedented payloads.
   - Ordinary compilation retains `DocDirectiveSyntax::Expect` silently with **zero warnings and zero semantic/hash effect**.
   - Provide `scripts/migrate_stable_tuple_expectations.py` (with `--check`) to deterministically migrate all 40 fixtures:
     - `@expect(type)` -> `@expect.type`, `@expect(runtimeType)` -> `@expect.type.runtime`, `@expect(staticValue)` -> `@expect.value.static`, `@expect(tuple.lookup.presence)` -> `@expect.tuple.lookup.presence`, `@expect(tuple.lookup.slot)` -> `@expect.tuple.lookup.slot`, bare `@expect` unchanged.
     - Add explicit `/// @expect.diagnostic "<exact_code>"` to the 14 `fixtures/negative/*.telos` files and `/// @expect.error(kind: "DuplicateProductLabel")` to the 2 `fixtures/runtime-failures/*.telos` files.
2. **Layer 2 — `telos-ast` ([parser.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-ast/src/parser.rs#L2664))**:
   - Expose `pub fn parse_type_fragment(source: &str) -> ParserResult<TypeAnnotation>` wrapping `Parser::parse_type_annotation` + strict EOF verification.
3. **Layer 3 — `telos-semantic` (`telos-semantic/src/expectations.rs` [NEW])**:
   - `attach_module_expectations`: binds contiguous outer `///` doc blocks (no blank-line separation) to the immediately following AST target: module `let`/`const`, local `let`/`const` (inside functions, methods, closures, generic bodies), or declaration/statement diagnostic targets by `(OwnerId, ExpressionId)`. Orphan or blank-line-separated directives produce explicit `ExpectationStatus::Fail`.
   - `evaluate_semantic_expectations`: executes **strictly AFTER** ordinary `SemanticSnapshot` analysis completes (zero bidirectional contextualization of the tested initializer!):
     - `@expect.type`: parses payload with `parse_type_fragment`, resolves in the attached binding's exact lexical & generic `TypeEnv` via read-only overlay, canonically normalizes both expected and actual `TypeId`, and compares **exact canonical `TypeId` equality** (proving `(*: Any) != (*)`!).
     - `@expect.type.binding`: compares declared binding type separately from initializer type.
     - `@expect.value.static`: inspects committed `StaticEvaluator` result (never optimizer-folded runtime values) against `ExpectValuePattern`.
     - `@expect.tuple.lookup.presence` & `@expect.tuple.lookup.slot`: unwraps ONLY transparent `Expr::Group` around `initializer` to obtain `root_expr_id`, reads committed `TupleLookupSiteFact` strictly at `root_expr_id` (NEVER scans child sub-expressions!), and fails/blocks if evidence is missing (never silently defaults to `None` or `Conditional`).
     - `@expect.diagnostic`: matches exact diagnostic code, severity, phase, and attached span; unexpected extra errors fail the fixture.
4. **Layer 4 — `telos-core` (`telos-core/src/vm/expectation_observer.rs` [NEW])**:
   - Restricted host-side `ExpectValuePattern` AST (`Unit | Bool | Int(BigInt) | Float { value, tolerance } | Char | String | Symbol | None | Some(Box<Self>) | Tuple { positionals, labeled } | Variant { owner, case, positionals, labeled } | List`) — zero guest code execution, zero overloaded `==`, zero stdout parsing.
   - Add `pub observe_expectations: Option<Arc<CompiledExpectationSites>>` to `ProgramCompilationOptions` (default `None`).
   - Add `Bytecode::ObserveSite(u32)` — emitted ONLY when `observe_expectations.is_some()`, immediately after lowering an attached binding initializer (peeks `stack.last()` without popping or re-evaluating!).
   - **Artifact Security Barrier**: `Bytecode::ObserveSite` has NO `PortableInstructionV1` encoding; `telos-core/src/artifact/{capture,instruction,validate}.rs` reject it unconditionally so test instrumentation can NEVER leak into `.telosc` artifacts or benchmarks!
   - At runtime (`vm/dispatch.rs`), `ObserveSite(site_id)`:
     1. Increments `site.executed_count += 1`.
     2. Evaluates every `@expect`/`@expect.value` pattern **immediately in-place** against the live stack `Value` (reads `tuple_view_value`, `MetadataTuple`, `Option` depth/specialization, `Symbol`, `BigInt`, `Variant` — **zero guest `Value` stored across GC!**).
     3. Evaluates every `@expect.type.runtime` by reconstructing exact canonical visible runtime type (`reconstruct_runtime_type(vm, value)`) and asserting `canonical_type_eq` against the pre-materialized expected `RuntimeTypeRef` under the active generic `RuntimeTypeEnvironment`.
   - `ExpectationObserver::finalize()` enforces `executed_count >= 1` for every required runtime site (catching vacuous dead branches!) and `mismatches.is_empty()`.
   - `telos-core/tests/stable_tuples_corpus.rs` runs all 40 fixtures TWICE (product optimization **disabled** and **enabled**) asserting identical pass outcomes, while Spec 42 P01–P13 counter/timing runs remain strictly uninstrumented.

#### D.2 Source-Free Artifact, Incremental Reuse, & Adversarial Qualification (Spec 41)

1. **Top-Level `export fn` Artifact Routing Verification & Fixture Alignment**:
   - Inspect [consumer/src/main.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/workflow/plans/stable-tuples/fixtures/artifact-roundtrip/consumer/src/main.telos#L5): per TDR-0102 (`0102-module-function-exports-are-selector-aware-routes.md`) and G4's finding, unary exported module functions require selector imports (`from stable_tuple_provider import Row, baseRow, row(_), firstOf(_), lastOf(_), nameOf(_), suffix(_)`).
   - Verify end-to-end top-level `export fn` linking in `telos-core/src/modules/package_executable.rs` under source-denied `.telosc` loading (fixing any linker export-route gap if reproduced with canonical selector imports!), and update `consumer/src/main.telos` so BOTH top-level `export fn` AND class-side routes execute cleanly from source-denied `.telosc` bytes.
2. **Hermetic Source-Denial Package-Chain Matrix (`telos-core/tests/core/modules/stable_tuple_qualification.rs` [NEW])**:
   - Build `provider` -> `.telosc` bytes -> delete `provider/src/` + install `DenySourceProvider` -> compile `consumer` with perturbed declaration/insertion order -> delete `consumer/src/` -> load into fresh `VM` -> verify exact parity with cold source control across open shapes, `Unit`, `(*: Any)` vs `(*)`, exact selector Symbols, const keys, generic `At`, named projection + behavioral miss, static views, rest capture, `TupleShapeDescriptor` reflection, `ATTRIBUTES` V2 pools (including labeled `MetadataValue::Tuple`), and optimized fast paths.
3. **10-Case Incremental Edit & Reuse Matrix (`telos-semantic/tests/semantic/incremental/stable_tuple_invalidation.rs` [NEW])**:
   - Measures 4 distinct assertions per edit via `telos_observability::Metric`: (1) cold parity, (2) stale authority exclusion, (3) positive reuse (`CallableBodyDirectReuse`/`CallableBodyAcquiredPriorValue > 0` on no-change, body-only, unrelated, and layout-only edits), (4) exact invalidation (`CallableBodyRecomputed > 0` on label/order/tail change, const key value change with identical type, adding applicable behavioral getter while preserving independent ordinal facts, binder/route change, native/calculus revision).
4. **8-Target Adversarial Mutation & Rollback Matrix (`telos-compiler-artifact/tests/stable_tuple_hostile_matrix.rs` [NEW])**:
   - Re-encodes outer container checksums so mutations penetrate to semantic/executable validators across Shape, Scope, Checked Site, Static Graph, Runtime Recipe, Executable, Compatibility, and Dependencies:
     - Rejects malformed structure (duplicate labels, view overflow, `StaticValueV1::Pack` under V5, `TypeNode::Pack` under V69, Pack opcodes under ABI V21, `ObserveSite` injection, future nested tags under old headers).
     - Rejects stale/forged relationships (reordered `(b: String, a: Int)` substituted under authenticated `(a: Int, b: String)`, forged `TupleAt` recipe).
     - Proves transactional rollback: zero poisoned entries survive in registries/caches and a subsequent valid load succeeds cleanly.

#### D.3 G8 Evidence Manifest, `validate_registry.py`, TDR Registry Repair, & Normative Docs (Spec 43)

1. **`docs/spec/lang/typing/tools/validate_registry.py` Update ([validate_registry.py](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/spec/lang/typing/tools/validate_registry.py#L131-L140))**:
   - Replace obsolete Pack assertions at lines 131–140:
     - `L131–132`: assert canonical Tuple rest capture (`Closure *rest -> positional Tuple`) in `callables/arguments.md` and `callables/closures.md`.
     - `L133–134`: replace `Pack() != Unit` assertions with `require_absent('no Pack() != Unit', ...)` and `require_match('empty rest capture is Unit', ...)`.
     - `L137–140`: update `domains` assertion from `PositionalPack<Type>`/`CompletePack<Type>` to canonical open Tuple binder domains `(*: Type)` / `(**: Type)` / `(***: Type)`.
   - Add negative regression assertions banning proper `PositionalPack`/`LabeledPack`/`CompletePack`/`Tuple::Entries`/`[_:default:]`/`get(_:orElse:)` across normative `docs/spec/lang/` files.
2. **TDR Registry Repair & TDR-0111 Ratification**:
   - Move/promote orphan `docs/spec/decisions/0001-class-subclassability-is-opt-in.md` -> `docs/decisions/accepted/0110-class-subclassability-is-opt-in.md` (repairing broken link at [README.md](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/docs/decisions/README.md#L128)) and remove empty orphan directory `docs/spec/decisions/`.
   - Update stale `docs/specs` paths in `docs/decisions/README.md` to `docs/spec/lang`.
   - Ratify `docs/decisions/accepted/0111-stable-tuples-single-ordered-product.md` upon G8 gate green:
     - `Amends`: TDR-0081, TDR-0084, TDR-0085, TDR-0087 (explicitly revoking §10 unconditional open/union `Map`/`At` law in favor of Spec 05/25 exact fixed-coordinate conditions), TDR-0088, TDR-0090 (retaining INC-P3-2 history), TDR-0095, TDR-0096, TDR-0101, TDR-0109.
     - `Preserves`: TDR-0048, TDR-0049, TDR-0075.
3. **All 28 Normative Spec Files under `docs/spec/lang/`** (live-verified count):
   - `callables/` (2): `arguments.md` (49 Pack hits), `closures.md`.
   - `dispatch/` (9): `callable-reflection.md`, `interception.md`, `representation.md`, `route-sets.md`, `selectors.md`, `surfaces.md`, `transformers.md`, `typed-callables.md`, `typed-dispatch.md`.
   - `objects/` (4): `class-tower.md`, `classes.md`, `ellipsis.md`, `source-declarations.md`.
   - `product/` (3): `README.md`, `composition.md`, `recognized-products.md`.
   - `reflection/` (3): `authority.md`, `runtime-typing.md`, `structural.md`.
   - `typing/` (7): `associated-types.md`, `generic-constraints.md`, `static-evaluation.md`, `type-level-domains.md`, `type-members.md`, `type-values.md`, `type/type.kind.md`.
4. **Machine-Verified G8 Release Gate (`scripts/validate_release_gate.py` [NEW])**:
   - Validates `qualification/g8-evidence-manifest-v1.json` against `qualification/evidence-manifest-v1.schema.json`, verifies live SHA-256 digests of all referenced logs/artifacts, enforces unique IDs, verifies Spec 42 `P01–P13` completeness, rejects any `Pass` derived from `Skipped`/`Ignored`/`Aborted`, enforces `gate.status == Pass` iff EVERY `mandatory: true` obligation is `Pass`, invokes `docs/spec/lang/typing/tools/validate_registry.py`, and verifies all `docs/decisions/README.md` links resolve on disk!

---

## 4. Dependency-Ordered Execution Slices

### Slice S1 — Direct-Native Tuple API, 5 Intrinsics, Ticket 21 Zero-Rot Registry, & `TryGetTupleLabel`
*Fixes live runtime/registry bugs, completes Specs 10–13, removes `raw*` Tuple primitives and `Tuple::Entries`.*
- `[MODIFY]` `telos-common/src/runtime_intrinsic.rs`: Add `RuntimeIntrinsicOperation::TupleAt` (`operands: 2, result_count: 1`, `FastShape::TupleValueImmediateInt`, `may_allocate = true`, `may_raise = false`, `requires_call_environment = true`, `ignores_owner_specialization = false`). Verify `TupleLabelAt` (`may_raise = true`).
- `[MODIFY]` `telos-core/src/primitive/tuple.rs`:
  - Fix `tuple_label_at_immediate_kernel` & `tuple_label_at` (strict `0 <= i < labeled_len`, guest `IndexError`, no negative indexing, no `Float`).
  - Rewrite `tuple_positionals` and `tuple_labeled` as O(1) zero-copy views (`MetadataTuple::positionals` -> `*receiver`, `MetadataTuple::labeled` -> `Unit`).
  - Fast-clamp finite integral `f64` bounds in `normalize_range_slice_value` before `BigInt` (0 heap allocs).
  - Add `tuple_labeled_size` (`runtime_intrinsic = TupleLabeledSize`), `tuple_from_list` (`Self.fromList<T>`), bind public `size`/`positionalSize`/`labeledSize`/`labelAt(_)`/`positionals`/`labeled`/`at(_)` directly (`TupleAt` on `at(_)`), and delete all 8 `tuple_raw_*` / `tuple_from_list_internal` primitives.
- `[MODIFY]` `telos-core/src/vm/{runtime_intrinsic,dispatch}.rs`: Wire `RuntimeIntrinsicExecutor::TupleAt` (using authenticated checked/declared `Option` recipe), updated `TupleLabelAt`, and `Bytecode::TryGetTupleLabel(u16)` (`[tuple] -> [value_or_nil, found_bool]`).
- `[MODIFY]` `telos-core/src/bytecode.rs` & `telos-core/src/compiler/lib/patterns.rs`: Add `Bytecode::TryGetTupleLabel(u16)` and replace BOTH Tuple pattern loops (`L605–674`, `L1121–1174`) with 6–7 straight-line instructions (leaving `emit_record_rest_temp` at `L763–815` untouched).
- `[MODIFY]` `telos-native-surface/src/{lib,generated}.rs` (regenerated via `telos-native-surface-gen`): Register public direct-native Tuple rows & `TupleLabeledSize`/`TupleAt`; remove obsolete Tuple `raw*` rows.
- `[MODIFY]` `telos-semantic/src/runtime_intrinsic.rs` & `telos-core/src/{modules/{canonical_artifact,package_executable,semantic_lowering},artifact/{materialize,semantic,semantic_materialize,validate},interpret,vm/{mod,runtime_intrinsic}}.rs`: Implement Ticket 21 Zero-Rot Registry (`VerifiedArtifactIntrinsicAuthority(Arc<RuntimeIntrinsicRegistry>)` cached once on `LoadedUniverseArtifact`, dynamic catalog bijection count, delete `VERIFIED_REGISTRY_SOURCE` / `VERIFIED_REGISTRY_CATALOG` / `verified_typed_local` / `== 51`, remove `Tuple` from wrapper certification).
- `[MODIFY]` `telos-semantic/src/types/{type_member,projection}.rs`: Retire `IntrinsicTypeOperation::TupleEntries`.
- `[MODIFY]` `packages/universe/src/{tuple.telos,text/substring.telos,collection/bytes.telos}`: Cut over to clean direct-native Tuple API; migrate 16 `substring.telos` `rawAt` calls to `.0`/`.1`; delete `Entries`, `raw*`, `rawAtChecked`, `private findLabel`, `private access`, `[_:default:]`, `get(_:orElse:)`, `doesNotUnderstand`.

### Slice S2 — Compact Canonical `StaticTupleId` (4B IDs + Content Index), Visible Identity, & Ordered Residuals
*Fixes live `relation.rs:1296` exactness bug and 4× memory waste; completes Specs 19–20 & 28.*
- `[MODIFY]` `telos-semantic/src/static_value/store.rs`:
  - Switch `StaticTupleBacking` to 4-byte `Box<[StaticValueId]>` (`positionals`, `labeled_values`) + `Box<[StaticSymbolId]>` (`labels`).
  - Implement bit-31 tagged `StaticTupleId(u32)` routing roots directly to `tuple_backings` and sparse sub-slices to `tuple_views: Vector<StaticTupleView>`.
  - Add `tuple_content_index: LazyHashMap<u64, StaticTupleBucket>`, lazy `backing_prefix_hashes: LazyHashMap<StaticTupleBackingId, Arc<BackingPrefixHashes>>` (Mersenne $2^{61}-1$ O(1) slice range hashes for backings `> 64`), and `FrozenStaticValuePrefix::tuple_by_content_hash: Box<[(u64, StaticTupleBackingId)]>`, guaranteeing `slice_id == direct_id` unconditionally.
  - Expose zero-copy ID slice accessors (`tuple_positional_ids`, `tuple_labeled_value_ids`, `tuple_labels`) and zero-alloc `StaticValueRef` iterators/indexers; update the ~12 caller files across `telos-semantic` and `telos-core`.
  - Add `StaticValueStore::language_exact_eq` (`===`); restrict `content_fingerprint` to `pub(crate) fn local_debug_hash`.
- `[MODIFY]` `telos-semantic/src/static_eval/{residual,machine,specialize}.rs` & `telos-semantic/src/db/static_fingerprint.rs`:
  - Replace lane-separated `StaticResidualData::Tuple` with source-ordered `StaticResidualData::Tuple { entries: Box<[StaticResidualTupleEntry]>, result_type: TypeId }`; delete `StaticResidualData::Pack`.
  - Wire `CheckedTupleEntryPlan` into `static_eval/machine.rs` and `specialize.rs` enforcing computed-label Symbol & duplicate-reservation checks strictly BEFORE payload evaluation.
  - Update `StaticSemanticFingerprinter` for visible-only Tuple hashing and source-ordered residual hashing.
- `[MODIFY]` `telos-semantic/src/static_value/artifact.rs`: Export visible-only compacted Tuples for V5 static value graphs.

### Slice S3 — Complete 20-Layer Proper `Pack` Retirement & Consolidated Schema Cutover (`V69` / `V45` / `ABI V21` / `Static V5`)
*Completes Specs 31–35 atomically with zero dual-identity shims and one unified wire cutover.*
- `[DELETE]` `packages/universe/src/pack.telos`, `telos-core/src/heap/pack.rs`, `telos-core/src/primitive/pack.rs`.
- `[MODIFY]` `packages/universe/src/{.telos,message.telos,selector.telos,attribute.telos,callable/{method,dispatch}.telos,type/{domain,shape}.telos,reflect/*.telos}`:
  - Replace all `PositionalPack`/`LabeledPack`/`CompletePack`/`Pack` types with `(*: T)`/`(**: T)`/`(***: T)`/`Tuple`; delete `CallSite::Pack`.
  - Upgrade `reflect/metadata_value.telos` (`MetadataLabeledEntry` + `MetadataValue::Tuple(positionals, labeled)`) alongside `telos-core/src/vm/attribute.rs` and `telos-semantic/src/metadata/static_value.rs`.
- `[MODIFY]` Downstream packages (`packages/{testkit,telogue,weave,weave-composable-api,cli,proto,attributes,hypothesis,telos-semantic,telos-parser,typing,attribute-lab}/`): Migrate all `Pack`/`PositionalPackView`/`Pack*Descriptor` references to `Tuple`, auditing mixed integer indexing (`t.positionals[i]`).
- `[MODIFY]` `telos-semantic/src/`: Remove `CoreDeclarationIds.pack`, `TypeData::Pack`, `PackType`, `PackFromPacks`, scoped Pack variants, `StaticPack*`, and `StaticValueData::Pack`; update `classifier_of_kind` (`KindData::PackRepr` -> canonical open Tuple); preserve private kinded lanes (`TypePack*`, `TupleFromPacks`, `CallableFromPacks`).
- `[MODIFY]` `telos-core/src/`: Remove `Object::Pack`/`PackObject`/`PackSliceObject`, `ValueTag::EmptyPack`, `finish_pack*`/`ProductShape::Pack`/`AnonymousProductKind::Pack`, `PackView`, `UniverseKey::Pack`, `CALL_REQUIREMENT_PACK`, `Bytecode::{BuildPack, BuildStaticPack, FinishPack}`, and proper Pack branches across `typing/`, `vm/`, `value/`, `artifact/`, and `compiler/`. Preserve `ArgumentPackBuilderObject` (`Object::PackBuilder`) and private call-assembly opcodes (`FinishTuplePack` -> `Tuple`/`Unit`).
- `[MODIFY]` `telos-compiler-artifact/src/` & `telos-core/src/artifact/{capture,instruction,semantic,semantic_materialize,validate}.rs`:
  - Land the single consolidated schema cutover: `SEMANTIC_WORLD_SCHEMA_V69` + `STATIC_VALUE_GRAPH_SCHEMA_V5` + `EXECUTABLE_SCHEMA_V45` + `PORTABLE_BYTECODE_ABI_V21`.
  - Add `PortableRuntimeIntrinsicOperationV1::TupleAt` (tag 48) and `PortableInstructionV1::TryGetTupleLabel` (tag 160).
  - Gate all legacy Pack wire tags (`StaticValueV1::Pack`, `TypeNode::Pack`, `ConstantV1::EmptyPack`, opcodes 113–115) as historical-decode-only (`< V69` / `< V45` / `< V5`), rejecting publication/admission with `ArtifactError::RetiredPackIdentity`.
- Rebuild and verify `artifacts/universe.telosc` atomically with `TELOS_UNIVERSE_ARTIFACT_STRICT=1`.

### Slice S4 — TelosDoc Expectations Core Engine & Dual-Mode 40-File / 505-Directive Corpus
*Completes Spec 40 & `impl-spec/08` with zero production overhead and zero throwaway code.*
- `[MODIFY]` `telos-doc/src/{directive,parser,diagnostic,lib}.rs`: Add `ExpectationNamespace`, `ExpectationOption`, `DocDirectiveSyntax::{Expect, Msg, Issue, Note}`, dotted `@expect.*` + dedented triple-quoted block parsing, and `UnknownExpectationNamespace`.
- `[NEW]` `scripts/migrate_stable_tuple_expectations.py`: Deterministically migrate all 40 Stable Tuples `.telos` fixtures to canonical dotted `@expect.*` syntax (adding `@expect.diagnostic` on 14 `negative/` files and `@expect.error` on 2 `runtime-failures/` files) with `--check` mode.
- `[MODIFY]` `telos-ast/src/parser.rs`: Expose `pub fn parse_type_fragment(source: &str) -> ParserResult<TypeAnnotation>` wrapping `parse_type_annotation` + EOF check.
- `[NEW]` `telos-semantic/src/expectations.rs`: Implement `attach_module_expectations` and post-check isolated `evaluate_semantic_expectations` (`@expect.type`, `@expect.type.binding`, `@expect.value.static`, `@expect.tuple.lookup.presence`, `@expect.tuple.lookup.slot`, `@expect.diagnostic`).
- `[NEW]` `telos-core/src/vm/expectation_observer.rs` + `[MODIFY]` `telos-core/src/{bytecode.rs,compiler/lib/{mod,expr}.rs,vm/{mod,dispatch}.rs,artifact/{capture,instruction,validate}.rs}`: Add `ProgramCompilationOptions::observe_expectations`, artifact-forbidden `Bytecode::ObserveSite(u32)`, `ExpectValuePattern` immediate GC-free matcher, canonical `@expect.type.runtime` check, and non-vacuous execution count (`>= 1`) finalizer.
- `[NEW]` `telos-core/tests/stable_tuples_corpus.rs`: Runs all 40 fixtures in BOTH product-opt-off and product-opt-on modes, plus G1/G3 Rust differential checks.

### Slice S5 — Source-Free / Incremental / Hostile Matrices, Registry Repair, & G8 Normative Closure
*Completes Specs 41 & 43.*
- `[MODIFY]` `telos-core/src/modules/package_executable.rs` (if top-level selector route defect confirmed) & `docs/workflow/plans/stable-tuples/fixtures/artifact-roundtrip/consumer/src/main.telos` (align callable imports to TDR-0102 selector syntax `row(_)`, `firstOf(_)`, `lastOf(_)`, `nameOf(_)`, `suffix(_)`).
- `[NEW]` `telos-core/tests/core/modules/stable_tuple_qualification.rs`: Hermetic source-denied package-chain matrix covering `provider`/`consumer` (both top-level `export fn` and class-side routes) across all G1–G7 contracts with perturbed insertion order.
- `[NEW]` `telos-semantic/tests/semantic/incremental/stable_tuple_invalidation.rs`: 10-case incremental edit matrix asserting cold parity, stale exclusion, positive reuse (`CallableBodyDirectReuse`/`AcquiredPriorValue > 0`), and exact invalidation (`CallableBodyRecomputed > 0`).
- `[NEW]` `telos-compiler-artifact/tests/stable_tuple_hostile_matrix.rs`: 8-target adversarial mutation + transactional rollback + retired-Pack & `ObserveSite` rejection matrix.
- `[NEW]` `scripts/validate_release_gate.py`: Machine-verifies `qualification/g8-evidence-manifest-v1.json` (schema + live SHA-256 + Spec 42 `P01–P13` + mandatory-all-pass rule), invokes `validate_registry.py`, and verifies TDR registry link/number integrity.
- `[MODIFY]` Governance & Normative Docs:
  - Move `docs/spec/decisions/0001-class-subclassability-is-opt-in.md` -> `docs/decisions/accepted/0110-class-subclassability-is-opt-in.md`; delete orphan `docs/spec/decisions/`.
  - Update `docs/decisions/README.md` (`docs/specs` -> `docs/spec/lang`, fix `0110`, register `TDR-0111`).
  - `[NEW]` `docs/decisions/accepted/0111-stable-tuples-single-ordered-product.md`.
  - `[MODIFY]` `docs/spec/lang/typing/tools/validate_registry.py` (update L131–140 from `Pack` to canonical `Tuple` + `Unit`, add retired-Pack negative checks).
  - `[MODIFY]` All 28 normative markdown files under `docs/spec/lang/` (`callables/` [2], `dispatch/` [9], `objects/` [4], `product/` [3], `reflection/` [3], `typing/` [7]).

---

## 5. Verification Plan

### 5.1 Serial Discriminating Validation Commands

```sh
# 0. Independent Python oracle & differential case checks
python3 -B docs/workflow/plans/stable-tuples/scripts/verify_tuple_shape_calculus.py --json
python3 -B docs/workflow/plans/stable-tuples/scripts/export_g1_production_cases.py --check
python3 -B docs/workflow/plans/stable-tuples/scripts/export_g3_production_cases.py --check

# 1. Slice S1: Direct natives, labelAt IndexError, O(1) views, 5 intrinsics, Ticket 21 registry, TryGetTupleLabel
RUSTFLAGS='' cargo test -p telos-common runtime_intrinsic
RUSTFLAGS='' cargo test -p telos-native-surface
RUSTFLAGS='' cargo test -p telos-semantic --lib runtime_intrinsic
RUSTFLAGS='' cargo test -p telos-core --lib primitive::tuple::tests
RUSTFLAGS='' cargo test -p telos-core --lib vm::runtime_intrinsic
RUSTFLAGS='' cargo test -p telos-core --test core language::pattern

# 2. Slice S2: Bit-31 StaticTupleId + 4B IDs + content index (slice_id == direct_id), ordered residuals, V5 static graph
RUSTFLAGS='' cargo test -p telos-semantic --lib static_value::
RUSTFLAGS='' cargo test -p telos-semantic --lib static_eval::
RUSTFLAGS='' cargo test -p telos-semantic --test semantic tuple_slice
RUSTFLAGS='' cargo test -p telos-semantic --test semantic exact_tuple_slice_identity
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test round_trip_test

# 3. Slice S3: Complete proper Pack retirement, consolidated V69/V45 cutover, strict Universe rebuild
TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' cargo test -p telos-core --lib typing::descriptor
TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' cargo test -p telos-semantic --test semantic stable_tuple_production_relation
TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' cargo test -p telos-core --lib stable_tuple_production_runtime
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test executable_image_codec_test
# Plus `archon check` / package tests across all migrated in-repo packages (testkit, telogue, weave, weave-composable-api, cli, proto, attributes, hypothesis, telos-semantic, telos-parser, typing, attribute-lab)

# 4. Slice S4: TelosDoc Expectations engine & 40-file / 505-directive corpus (opt-off & opt-on parity)
python3 -B scripts/migrate_stable_tuple_expectations.py --check
RUSTFLAGS='' cargo test -p telos-doc
RUSTFLAGS='' cargo test -p telos-ast --lib parse_type_fragment
RUSTFLAGS='' cargo test -p telos-semantic --lib expectations::
TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' cargo test -p telos-core --test stable_tuples_corpus -- --nocapture

# 5. Slice S5: Source-free artifacts, incremental reuse, hostile mutations, Spec 42 P01-P13, & registry validator
TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' cargo test -p telos-core --test core stable_tuple_qualification
RUSTFLAGS='' cargo test -p telos-semantic --test semantic incremental::stable_tuple_invalidation
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test stable_tuple_hostile_matrix
TELOS_UNIVERSE_ARTIFACT_STRICT=1 RUST_MIN_STACK=33554432 RUSTFLAGS='' cargo test -p telos-core --test core stable_tuple_g7
python3 -B docs/spec/lang/typing/tools/validate_registry.py

# 6. G8 Final Workspace Certification & Release Manifest Gate
python3 -B scripts/validate_release_gate.py --manifest qualification/g8-evidence-manifest-v1.json --check-tdrs
cargo fmt --all -- --check
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
```

### 5.2 Negative Authority Matrix (Mandatory Host & Source Regressions)

| Domain | Required Negative / Fail-Closed Assertion |
| :--- | :--- |
| **Static Canonical Identity** | `exact((10, 20, 30)[1..3]) <: exact((20, 30))` AND reverse both **PROVEN**; `slice_id == direct_id` across both creation orders (root-first and slice-first), nested slices, frozen prefixes, and artifact roundtrips; `Option<Never>::None` != `Option<Int>::None` in `StaticSemanticFingerprinter`; `StaticTupleBacking` child element size asserted `size_of::<StaticValueId>() == 4`. |
| **Retired Pack Wire Identity** | Injecting `StaticValueV1::Pack` (tag 14) under V5, `TypeNode::Pack` under V69, `ConstantV1::EmptyPack` or opcodes 113–115 under V45/ABI V21 -> rejected with `ArtifactError::RetiredPackIdentity` before publication; transactional rollback leaves 0 poisoned registry/cache entries. |
| **Native & Intrinsic Authority** | User class defining `size`, `positionalSize`, `labeledSize`, `labelAt(_)`, or `at(_)` NEVER acquires a `RuntimeIntrinsicOperation`; `Tuple::labelAt(-1)` raises guest `IndexError`; `t.at(1.0)`/`t[1.0]` rejected statically & raises `TypeError` dynamically; `()[0..1.5]` and `()[0..NaN]` raise `SliceError` even on `Unit`; `t[0..1e300]` clamps in O(1) with 0 `BigInt` allocations; `MetadataTuple::positionals` & `TryGetTupleLabel` perform 0 element reifications; Ticket 21 dynamic bijection rejects any forged/mismatched `native_catalog_fingerprint` or missing catalog binding. |
| **Static Ordering** | `(failLabel(): sideEffect())` and `(a: 1, duplicateA(): sideEffect())` fail BEFORE `sideEffect()` executes in both `static_eval` and VM runtime; source-ordered `StaticResidualData::Tuple` preserves failure order across generic specialization. |
| **Expectations Soundness** | `@expect.type` NEVER contextualizes its initializer (verified via AST/type diff with vs without directive); `(*: Any)` FAILS `@expect.type (*)` (canonical identity, not mutual subtype); unexecuted `@expect` inside dead `if false` branch FAILS (non-vacuous); `@expect.tuple.lookup.slot None` on a site without lookup evidence FAILS/BLOCKS; `Bytecode::ObserveSite` inside any `.telosc` artifact is rejected by serializer and validator. |

### 5.3 G8 Release Exit Criteria

1. **API, Pattern Bytecode, & Zero-Rot Intrinsics**: Zero `raw*` Tuple primitives, zero `Entries`, zero `[_:default:]`/`get(_:orElse:)`, zero `Tuple::doesNotUnderstand`, all 5 mandatory Tuple intrinsics (`TupleSize`, `TuplePositionalSize`, `TupleLabeledSize`, `TupleLabelAt`, `TupleAt`) active via Ticket 21 `Arc<RuntimeIntrinsicRegistry>` on `LoadedUniverseArtifact` (zero hardcoded digest/count constants), and `Bytecode::TryGetTupleLabel` active in `patterns.rs`.
2. **Compact Canonical Static Tuples**: Bit-31 `StaticTupleId` + 4-byte `StaticValueId` backings + visible content index active (`slice_id == direct_id` proven in `relation.rs:1296` with 0-byte root tax and O(1) zero-copy views), boundary-compacted V5 static graph active, source-ordered Tuple residuals active.
3. **Complete 20-Layer `Pack` Retirement & Consolidated Schema**: Zero proper `Pack` types, values, objects, primitives, or emissions across all 20 layers; lossless labeled `MetadataValue::Tuple` active; single consolidated `V69` / `V45` / `ABI V21` / `Static V5` schema cutover live; `artifacts/universe.telosc` rebuilt under `TELOS_UNIVERSE_ARTIFACT_STRICT=1`; all 30 in-repo packages green.
4. **Corpus & Qualification**: All 40 fixtures / 505 directives green in BOTH product-opt-off and product-opt-on modes; 13,659 Python oracle + Rust G1/G3 differential cases green; source-denied `provider`/`consumer` (including TDR-0102 top-level `export fn` selector routes), 10-case incremental reuse/invalidation matrix, 8-target hostile mutation/rollback matrix, and Spec 42 `P01–P13` witnesses green.
5. **Governance & Registry**: `validate_registry.py` (updated for canonical `Tuple`/`Unit`) and `validate_release_gate.py` pass on `g8-evidence-manifest-v1.json`; `TDR-0110` link repaired; `TDR-0111` ratified; all 28 `docs/spec/lang/` docs reconciled; full workspace `fmt`/`build`/`test`/`clippy -D warnings` green.
