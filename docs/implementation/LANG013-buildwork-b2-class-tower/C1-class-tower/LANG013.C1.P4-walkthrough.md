# Walkthrough: Plan `LANG013.C1.P4` Completed

**Date:** 2026-11-08  
**Worktree Directory:** `/Users/altunhasanli/telos-lang/.worktrees/next`  
**Specification:** [`docs/work/history/buildwork/impl/telos-buildwork-b2-corrected.md`](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/work/history/buildwork/impl/telos-buildwork-b2-corrected.md) (Section 24: `LANG013.C1.P4`)
**Owning Checkpoint Record:** [`docs/implementation/LANG013-buildwork-b2-class-tower/C1-class-tower/CHECKPOINT.md`](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation/LANG013-buildwork-b2-class-tower/C1-class-tower/CHECKPOINT.md)  
**Status:** `IMPLEMENTED` / `FOCUSED_TESTED`  

---

## 1. Summary of Changes Delivered in P4

### A. Bool 2-Variant Closed Semantic Sum with Immediate Layout
- **Universe Source (`packages/universe/src/scalar/bool.telos`):**
  Migrated definition to `native data Bool { True False }` with `impl Bool` and `export Bool`.
- **`telos-native-meta` & Surface:**
  - Reparented `Bool` under `SumData`.
  - Reclassified `True` and `False` as `RuntimeSupportClass` belonging to `SumData` stratum.
  - Regenerated 490 native surface records cleanly via `telos-native-surface-gen`.
- **Static Semantics (`telos-semantic`):**
  - Registered core declaration IDs for `True` and `False` (`CoreDeclarationIds`).
  - Added baseline declarations in `canonical_baseline.rs`, `checker/context.rs`, and `session.rs`.
  - Verified static semantics treats `Bool` as a closed sum with exact variants `True` and `False` without breaking exhaustiveness checking.
- **Runtime Representation & Metaclass Hierarchy (`telos-core`):**
  - Maintained zero-allocation immediate unboxed representation (`Value::bool(true | false)` / `NativeBool`).
  - Pre-registered canonical `Bool` and `Option` enum descriptors in kernel bootstrap (`ensure_canonical_universe_enum_registered`).
  - Created runtime case classes `True` and `False`:
    - `True.superclass == Bool`, `False.superclass == Bool`
    - `True.class.superclass == Bool.class`, `False.class.superclass == Bool.class`
    - Stratum is `InstanceStratum::Value`.

### B. Exact Generic Sum Specialization & Call-Site Cache Resolution
- **Call-Site Instruction Indexing:**
  - Placed `variant_constructions: HashMap<usize, Arc<VariantConstructionLoweringSpec>>` and `variant_construction_caches: HashMap<usize, Cell<Option<RuntimeSumSpecializationId>>>` directly on `Chunk`, indexed by instruction pointer (`ip`).
  - Restored `ExecutableSemanticPool::add_variant_target` to strictly deduplicate `VariantId`s, preventing duplicates in `.telosc` artifacts and resolving artifact validation panics.
  - When emitting `ConstructVariant` or `LoadVariantSingleton`, the compiler registers lowering specs at the emitted instruction's `ip`.
- **Constructor Thunk Specialization Parity:**
  - In `telos-core/src/modules/semantic_lowering.rs`, updated `InvocationTargetId::VariantConstructor` to unpack the return type from `TypeData::Callable(call)` when building the variant construction spec.
  - Ensured both direct construction (`Option::Some(42)`) and constructor thunk reference (`&Option<Int>::Some(_)`) share the exact constructed result type and bind identical `RuntimeSumSpecializationId`s.
- **Centralized Construction Dispatch:**
  - Updated `LoadVariantSingleton` in `telos-core/src/vm/dispatch.rs` and `telos-core/src/vm/send.rs` to route through `construct_variant_value_with_specialization`, correctly preserving immediate representations for both `NativeOption` (retaining specialization on `Option<T>::None`) and `NativeBool`.

---

## 2. Verification Evidence

All tests ran in `/Users/altunhasanli/telos-lang/.worktrees/next` with `RUSTFLAGS=''` and passed:

1. **`telos-native-meta` Unit Tests:**
   `cargo test -p telos-native-meta`
   - 3 passed, 0 failed.

2. **`telos-semantic` Core ADT Tests:**
   `cargo test -p telos-semantic --test semantic adts::native_core`
   - 9 passed, 0 failed (including `b2_bool_is_canonical_sum`, `b2_bool_has_exact_two_variants`).

3. **`telos-core` Language Option Tests:**
   `cargo test -p telos-core --test core language::option`
   - 6 passed, 0 failed.

4. **`telos-core` Object Model & B2 Invariants:**
   `cargo test -p telos-core --test core b2_`
   - 14 passed, 0 failed:
     - `object_model_invariants::any_has_no_superclass_and_b2_root_topology ... ok`
     - `object_model_invariants::b2_bool_variant_classes_obey_parallel_meta ... ok`
     - `object_model_invariants::b2_bool_construct_does_not_allocate ... ok`
     - `object_model_invariants::b2_kernel_values_reparenting_and_universal_surface ... ok`
     - `object_model_invariants::b2_same_cannot_be_declared_in_impl ... ok`
     - `object_model_invariants::b2_same_cannot_be_overridden ... ok`
     - `object_model_invariants::b2_same_has_no_dispatch_target ... ok`
     - `object_model_invariants::b2_generic_sum_direct_and_family_construction_agree ... ok`
     - `object_model_invariants::b2_option_none_int_differs_from_string_specialization ... ok`
     - `object_model_invariants::b2_generic_result_retains_exact_application ... ok`
     - `object_model_invariants::b2_bool_immediate_is_registered_variant ... ok`
     - `object_model_invariants::b2_option_none_retains_int_specialization ... ok`
     - `object_model_invariants::b2_some_retains_exact_application ... ok`
     - `object_model_invariants::b2_variant_metaclass_parallel_rule ... ok`

---

## 3. Key Architecture & Invariants Established

1. **`Chunk` Call-Site Specialization Model:**
   Bytecode instruction operands for `ConstructVariant` and `LoadVariantSingleton` index into the deduplicated `variant_targets` pool, while construction type recipes and runtime caches are keyed by the instruction index `ip` on `Chunk`.
2. **`None` and `Bool` Immediate Specialization:**
   `Option::None` maintains an immediate unboxed representation while carrying an optional `RuntimeSumSpecializationId` (e.g. `Value::none_with_specialization(s)`). `Bool` values remain immediate `Value::bool(b)`.
3. **Parity Between Thunk and Direct Construction:**
   Constructor thunk references (`&Option<Int>::Some(_)`) build their variant construction spec using the return type of the callable signature, ensuring exact agreement with direct call expressions (`Option::Some(42)`).
