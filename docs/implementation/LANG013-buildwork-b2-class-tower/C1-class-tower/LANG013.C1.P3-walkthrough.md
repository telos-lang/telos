# Walkthrough: LANG013.C1.P3 — Product/Sum Placement, Collection Elimination, and Variant Metaclasses

**Date:** 2026-11-08  
**Worktree:** `/Users/altunhasanli/telos-lang/.worktrees/next`  
**Status:** COMPLETED  
**Verification:** FOCUSED_TESTED  

---

## 1. Objectives Accomplished

1. **Reparented Product Data (`Tuple`, `Pack`, `Record`) under `Data` (`Value` stratum):**
   - Configured `UniverseKey::Tuple`, `UniverseKey::Record`, `UniverseKey::Pack` with superclass `Some(UniverseKey::Data)`.
   - Wired VM bootstrap and `Universe::create_core_classes` so `Tuple`, `Pack`, `Record` inherit from `data_class`.
   - In static semantic queries (`canonical_baseline.rs`, `query.rs`), mapped data definitions to `Data`.

2. **Reparented Sum Roots (`Option`, `Result`, `Ordering`) under `SumData` (`Value` stratum):**
   - Configured `Option`, `Result`, `Ordering` with superclass `Some(UniverseKey::SumData)`.
   - Wired VM bootstrap so `Option`, `Result`, `Ordering` inherit from `sum_data_class`.
   - In static semantics (`canonical_baseline.rs`, `query.rs`), mapped enum and sum data definitions to `SumData`.

3. **User Directive: Collection Taxonomy & Elimination of `Collection`:**
   - Completely eliminated `Collection` class from `UniverseKey` enum, `UNIVERSE_BINDINGS`, and native surface.
   - Removed `packages/universe/src/collections/collection.telos` and its exports.
   - Reparented directly under `Value`: `Range`, `Vector`, `Bag`, `Bijection`, and `RangeMap`.
   - Reparented under `Object`: `List`, `Array`, `Slice`, `Buffer`, `Map`, `Set`, `MutableBag`, `IndexedDict`, `OrderedSet`, `Bytes`.

4. **Metaclass Parallel Rule for Variant Case Classes:**
   - In `telos-core/src/vm/adt.rs`, updated `allocate_general_variant_classes` to use `make_class_pair` so that:
     - `variant.superclass == sum_root`
     - `variant.class.superclass == sum_root.class`
     - `variant.stratum == InstanceStratum::Value`
   - In `telos-core/src/vm/adt.rs` and `telos-core/src/vm/data.rs`, ensured root classes have stratum `InstanceStratum::Value`.
   - In `telos-core/src/vm/api.rs`, ensured `create_class` inherits stratum `Value` if superclass is `Value`.

5. **Hardened Descriptor Recovery & Contract Verification:**
   - In `telos-core/src/value/mod.rs`, removed legacy fallbacks to `object_class` for ADT cases and Data singletons, replacing them with `.expect(...)`.
   - In `telos-core/src/native/source.rs`, updated `index_enum` to read the superclass from `UNIVERSE_CLASS_RELATIONS` or default to `"SumData"`, ensuring universe artifact verification passes.

---

## 2. Verification Evidence

1. **`telos-native-meta` tests:**
   - `cargo test -p telos-native-meta`: 3 passed, 0 failed.
   - Validated `b2_product_sum_placement_and_collection_elimination`.
2. **`telos-native-surface` generation:**
   - `cargo run -p telos-native-surface-gen`: 490 records generated cleanly.
3. **`telos-semantic` tests:**
   - `cargo test -p telos-semantic --test semantic b2_product_sum_placement_and_collection_elimination_subtyping`: passed.
   - Validated subtyping edges for products, sums, value collections, and object collections.
   - `cargo test -p telos-semantic --test semantic foundations::canonical_universe_source_hierarchy`: 8 passed, 0 failed.
4. **`telos-core` object model invariants:**
   - `cargo test -p telos-core --test core b2_variant_metaclass_parallel_rule`: passed.
   - Validated:
     - `Option` variants (`Some`, `None`) superclass and parallel metaclass links.
     - `Option`, `Result`, `Ordering` superclass == `SumData`.
     - `SumData` superclass == `Data`, `Data` superclass == `Value`.
     - `Tuple`, `Record`, `Pack` superclass == `Data`.
     - `Range`, `Vector`, `Bag`, `Bijection` superclass == `Value`.
     - `List`, `Array`, `Map`, `Set`, `MutableBag`, `IndexedDict`, `OrderedSet`, `Bytes` superclass == `Object`.
     - `Collection` absent from bindings.
     - General enum compilation and execution (`TrafficLight::Red`, `TrafficLight::Amber`), verifying root superclass `SumData`, variant superclasses, and parallel metaclass superclass rule.
