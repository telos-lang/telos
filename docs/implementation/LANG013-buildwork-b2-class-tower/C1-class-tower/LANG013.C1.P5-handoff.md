# Engineering Handoff: Plan `LANG013.C1.P4` Completed -> `LANG013.C1.P5`

**Date:** 2026-11-08  
**Worktree Directory:** `/Users/altunhasanli/telos-lang/.worktrees/next`  
**Specification:** [`docs/work/history/buildwork/impl/telos-buildwork-b2-corrected.md`](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/work/history/buildwork/impl/telos-buildwork-b2-corrected.md) (Section 25: `LANG013.C1.P5`)
**Owning Checkpoint Record:** [`docs/implementation/LANG013-buildwork-b2-class-tower/C1-class-tower/CHECKPOINT.md`](file:///Users/altunhasanli/telos-lang/.worktrees/next/docs/implementation/LANG013-buildwork-b2-class-tower/C1-class-tower/CHECKPOINT.md)  
**Completed Plan:** `LANG013.C1.P4` (`Bool Sum & Exact Generic Sum Specialization`)  
**Next Active Plan:** `LANG013.C1.P5` (`Complete VALUE-EGAL and Intrinsic Exact Sameness`)  

---

## 1. Executive Summary of What Was Delivered in P4

Plan `LANG013.C1.P4` has been fully implemented, stabilized, and verified:
1. **`Bool` Algebraic Sum & Unboxed Representation:**
   - Transformed `Bool` in `packages/universe/src/scalar/bool.telos` to `native data Bool { True False }` with `impl Bool` and `export Bool`.
   - Reparented `Bool` under `SumData` in `telos-native-meta/src/universe.rs` and reclassified `True` and `False` as `RuntimeSupportClass`.
   - Generated 490 native surface records via `telos-native-surface-gen`.
   - In static semantics, registered core declarations `True` and `False` and verified 2-variant closed sum properties.
   - At runtime, preserved unboxed immediate `Value::bool(true | false)` (`NativeBool`). Case classes `True` and `False` have `superclass == Bool`, metaclasses subclass `Bool.class`, and stratum is `Value`.
2. **Exact Generic Sum Specialization (`RuntimeSumSpecializationId`):**
   - Variant construction (`Option::Some(42)`, `Option::None`, etc.) resolves exact type recipes (`VariantConstructionLoweringSpec`) and binds `RuntimeSumSpecializationId`.
   - Lowering specs and specialization caches are stored on `Chunk` keyed by instruction offset (`ip`), cleanly isolating multiple calls to the same variant with different generic arguments (e.g. `Option::Some(42)` vs `Option::Some("hello")`).
   - `ExecutableSemanticPool::add_variant_target` strictly deduplicates `VariantId`s, maintaining artifact integrity and validation.
   - Constructor thunks (`&Option<Int>::Some(_)`) unpack the return type from `TypeData::Callable` when building the construction spec, guaranteeing identical specialization IDs between direct and thunk construction.
   - `artifacts/universe.telosc` was regenerated from scratch and validated cleanly.

---

## 2. Focused Verification Evidence

All tests ran in `/Users/altunhasanli/telos-lang/.worktrees/next` with `RUSTFLAGS=''` and passed:
- **`telos-native-meta`:**
  `cargo test -p telos-native-meta`: **3 passed, 0 failed**.
- **`telos-semantic`:**
  `cargo test -p telos-semantic --test semantic adts::native_core`: **9 passed, 0 failed** (`b2_bool_is_canonical_sum`, `b2_bool_has_exact_two_variants`, etc.).
- **`telos-core`:**
  `cargo test -p telos-core --test core language::option`: **6 passed, 0 failed**.
  `cargo test -p telos-core --test core b2_`: **14 passed, 0 failed** (all B2 invariant tests pass).

---

## 3. Key Findings & Invariants for the Next Agent (P5)

1. **Stratum-Aware Equality Architecture (`VALUE-EGAL`):**
   - In [`telos-core/src/vm/walk.rs`](file:///Users/altunhasanli/telos-lang/.worktrees/next/telos-core/src/vm/walk.rs) (or wherever `VM::semantic_same` is implemented), `semantic_same` must enforce:
     - Cross-stratum comparison between `Value` and `Object` is always `false`.
     - `Object` stratum uses allocation identity (`lhs.is(rhs)`).
     - `Value` stratum uses exact semantic type first, then category-specific structural comparison.
2. **Auditing Early `lhs.same_as(&rhs)` / Fast Path:**
   - Raw pointer or immediate comparison must NOT bypass exact generic type checking! For example, `Option<Int>::None` and `Option<String>::None` share the same raw bit pattern if unspecialized, but have distinct `RuntimeSumSpecializationId`s and must compare `false` under `===`.
3. **Kernel Value Comparison:**
   - `Int`: small immediate int === heap BigInt if content matches.
   - `Float`: IEEE bit-pattern (`+0.0 !== -0.0`, `NaN` bits identical -> `true`, distinct payload -> `false`).
   - `String`: canonical character content (not allocation identity).
   - `Symbol`: canonical symbol ID.
   - `Char`: Unicode scalar value.
   - `Nil`: internal sentinel equals itself.
4. **Data and Product Structural Recursion:**
   - `Data`: same exact `RuntimeTypeRef`, same logical shape, recursive component `===`.
   - `Tuple`: exact product shape, recursive values `===`.
   - `Record`: canonical logical key set/order, recursive values `===`.
   - `Pack`: exact lane/label structure, recursive values `===`.
   - `Sums`: exact variant + exact specialization ID + recursive payload `===`.
   - `Object` fields terminate structural recursion with allocation identity (e.g. `data BoxedRef(value: SomeObject)`).

---

## 4. Next Implementation Step: Plan `LANG013.C1.P5`

The next agent should take over at **`LANG013.C1.P5`** (*Complete VALUE-EGAL and Intrinsic Exact Sameness*):
1. **Audit & Refactor `VM::semantic_same` in `telos-core`:**
   - Check stratum before performing equality.
   - Ensure `Value` equality checks `RuntimeSumSpecializationId` or `RuntimeDataDescriptorId` before comparing payloads.
   - Implement IEEE bit comparison for floats (`to_bits()`).
2. **Add Focused Tests for `VALUE-EGAL`:**
   - Cross-stratum `===` returns `false`.
   - Distinct generic sum specializations (`Option<Int>::None === Option<String>::None`) return `false`.
   - Float `+0.0 === -0.0` is `false`.
   - Object components terminate recursion by allocation identity.
3. **Certify non-reflective nature of `===`:**
   - Confirm no dynamic method dispatch or user override can intercept `===`.
