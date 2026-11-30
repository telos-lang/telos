# Handoff: LANG013.C1.P3 -> LANG013.C1.P4 (Bool Sum & Exact Generic Sum Specialization)

**Date:** 2026-11-08  
**Worktree Directory:** `/Users/altunhasanli/telos-lang/.worktrees/next`  
**Specification Reference:** `docs/work/history/buildwork/impl/telos-buildwork-b2-corrected.md` (Section 24: LANG013.C1.P4)
**Owning Checkpoint Record:** `docs/implementation/LANG013-buildwork-b2-class-tower/C1-class-tower/CHECKPOINT.md`  
**Active Plan:** `LANG013.C1.P4`  
**Preceding Completed Plans:** `P0`, `P1`, `P2`, `P3` (all completed and focused-tested).  

---

## 1. Plan Progress Summary

- **Completed:** `LANG013.C1.P3` is 100% complete.
  - Category roots: `SumData <: Data <: Value`.
  - Product classes: `Tuple <: Data`, `Pack <: Data`, `Record <: Data`.
  - Sum roots: `Option <: SumData`, `Result <: SumData`, `Ordering <: SumData`.
  - User Collection Directive:
    - `Collection` completely removed.
    - Value collections: `Range`, `Vector`, `Bag`, `Bijection`, `RangeMap` inherit from `Value`.
    - Object collections: `List`, `Array`, `Map`, `Set`, `MutableBag`, `IndexedDict`, `OrderedSet`, `Bytes`, `Slice`, `Buffer` inherit from `Object`.
  - Metaclass Parallel Rule: Variant case classes wire parallel metaclass hierarchies (`variant.superclass == root` and `variant.class.superclass == root.class`) with `stratum == Value`.
  - All verified via unit and integration tests in `telos-native-meta`, `telos-semantic`, and `telos-core`.

---

## 2. Next Active Task: `LANG013.C1.P4` (Bool Sum & Exact Generic Sum Specialization)

### Core Goals of P4 (Section 24 of B2 Spec):
1. **Model `Bool` as a canonical 2-variant closed semantic sum:**
   - In static semantics (`telos-semantic`), `Bool` is represented as an enum/sum type with variants `True` and `False`.
   - Maintain the VM immediate layout (`Value::bool(true)` / `Value::bool(false)`) via `NativeBool` representation so unboxed performance is preserved.
2. **Variant construction exact type product:**
   - Contextual generic variant construction produces the exact case type (`TypeData::ExactCase`).
   - Match expressions specialize over exhaustive boolean branches (`True`, `False`).
3. **VM and Compiler Bool Integration:**
   - Connect `True` and `False` variant classes in VM `Universe` (`c.true_class`, `c.false_class`) such that `True.superclass == Bool`, `False.superclass == Bool`, and their metaclasses parallel `Bool.class`.
   - Verify boolean truthiness, conditional jumps (`BranchIfTrue`, `BranchIfFalse`), and pattern matching.

---

## 3. Important Context & Gotchas Discovered During P3

1. **`index_enum` in `telos-core/src/native/source.rs`:**
   Enums in the universe source scanner now lookup their superclass in `UNIVERSE_CLASS_RELATIONS` or fallback to `"SumData"` (instead of the legacy `"Object"`). Do not revert this.
2. **`create_class` Stratum Propagation:**
   In `telos-core/src/vm/api.rs`, `create_class` automatically assigns `stratum = Value` if `superclass` has `stratum == Value`.
3. **Constructor Calling Convention:**
   Remember that constructors in the Universe use `call(...)` rather than legacy `new(...)` (TDR-0105).
4. **Const Overrides on `==`:**
   In `packages/universe/src/typing/types.telos`, `==` is declared on `Any` as `const native ==(_ other: Dynamic) -> Bool`. Any class overriding `==` must declare it `const` or match its signature attributes.
