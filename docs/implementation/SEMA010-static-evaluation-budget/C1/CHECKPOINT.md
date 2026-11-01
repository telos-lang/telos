---
id: SEMA010.C1
category: SEMA
program: SEMA010
checkpoint: SEMA010.C1
kind: checkpoint-record
status: COMPLETE
completion: IMPLEMENTED
verification: RELEASE_COMPLETE
---

# SEMA010.C1 — Static-Evaluation Resource Bounds & Deterministic Budgets

This checkpoint establishes bounded, deterministic resource accounting for Telos static evaluation (compile-time constant evaluation), ensuring that arbitrary user programs cannot cause unbounded host memory consumption or non-terminating host execution, and verifying that compiled packages execute with full fidelity under source-denied conditions.

---

## 1. Acceptance Objective

1. **Guest Execution & Fuel Metering**: All static guest loops, calls, pattern evaluations, and variable operations charge deterministic fuel against `StaticEvalBudget`.
2. **Deterministic Value Sizing**: Every static value created during static evaluation is sized according to its immediate shallow semantic shape and charged against `StaticSemanticBytes`.
3. **Record Pattern Binary Search**: Record patterns perform logarithmic binary search lookups over canonically sorted fields (`FieldKey::canonical_cmp`) with fuel charged per search step.
4. **Metered Structural Reflection**: `StructuralReflectionProjector` executes with cooperative cancellation checks and charges all interned products against `StaticEvalBudget`.
5. **Deterministic Memo Replay & Cache Independence**: Memo hits verify non-mutating capacity via `can_charge_cost(cost)`. When replay would exceed remaining budget, execution falls back to chronological cold execution, producing identical `BudgetReport` failure dimensions.
6. **Zero-Clone Nested Evaluators**: Nested evaluator invocations transfer parent execution state via zero-allocation `std::mem::take` and scoped restoration, eliminating $O(N)$ hash-map clones.
7. **Source-Denied Artifact Certification**: Cross-package static constants and callables evaluate successfully from compiled `.telosc` artifacts without source code access.

---

## 2. Plan Ledger

| Plan | Name | Status | Completion | Verification | Key Outcome |
|---|---|---|---|---|---|
| `SEMA010.C1.P1` | Complete Static-Evaluation Budget Architecture & Resource Invariant Enforcement | COMPLETE | IMPLEMENTED | RELEASE_COMPLETE | All unmetered bypasses closed; record patterns $O(\log n)$; structural reflection metered; memo cold fallback implemented; source-denied artifact suite passed. |

---

## 3. Established Architecture & Invariants

1. **INV-01 (Precharge Before Allocation)**: Variable-work operations (such as sequence expansion, residual record sorting, and value interning) charge fuel/bytes and check cancellation *before* host heap allocations occur.
2. **INV-02 (Canonical Record Ordering)**: Record fields in `StaticValueStore` and `StaticResidualStore` are canonically sorted via `FieldKey::canonical_cmp`. Lookups in pattern matching and structural reflection use `binary_search_by` with logarithmic fuel charges.
3. **INV-03 (Representation Invariance)**: Source-AST (`ApplyBinary`) and canonical operational static programs (`ApplyOperationalBinary`) share `charge_binary_operation`, consuming identical fuel and byte charges.
4. **INV-04 (Cache Independence & Cold Fallback)**: Replaying memoized results uses pure `can_charge_cost(cost)`. If charging would fail, execution drops through to cold execution so the exact first-exhausted chronological dimension is reported.
5. **INV-05 (Zero-Clone Re-entrancy)**: Nested static evaluator instances transfer memo tables and active application maps via `std::mem::take` instead of cloning.
6. **INV-06 (Metered Reflection & Cancellation Checkpoints)**: `StructuralReflectionProjector` consumes `StaticEvalBudget` and `CancellationToken`. All loops verify cancellation and all interning operations are charged.
7. **INV-07 (Source-Denied Parity)**: Static constants and callables compile to `.telosc` artifacts and execute with source denial, matching source-level evaluation values and budget usage.

---

## 4. Verified Gate Evidence

### 4.1 Unit & Subsystem Tests
- `telos-semantic::static_eval::const_native_cost`: 8/8 unit tests passed.
- `telos-semantic`: `static_callable_execution`: 21/21 integration tests passed.
- `telos-semantic`: `static_recursive_evaluation`: 24/24 non-baseline tests passed.

### 4.2 Source-Denied Artifact Certification Suite
Executed in `telos-core` (`tests/core/modules/static_callable_artifact.rs`):
- `parse_kernel_static_consumer_reduces_from_source_denied_provider_artifact`: **PASSED** (116.39s)
- `semver_static_consumer_reduces_from_source_denied_provider_artifact`: **PASSED** (117.60s)
- `measure_static_algebra_reduces_from_source_denied_provider_artifact`: **PASSED** (126.78s)

### 4.3 Published Toolchain & Reproducer Verification
Toolchain `0.1.0-dev` published with `universe.telosc`:
```text
static evaluation StaticConstantId(..., name: "staticResult" }): StaticEvalMetrics {
  usage: StaticEvalUsage {
    fuel: 24992,
    semantic_bytes: 8775,
    residual_nodes: 0,
    current_call_depth: 0,
    peak_call_depth: 7
  },
  memo_hits: 55,
  memo_replayed_fuel: 12870,
  const_native_fuel: 3277
}
checked parse-kernel-static-budget-reproducer 0.1.0: no errors
run parse-kernel-static-budget-reproducer: true
```
All static evaluation succeeded well within default limits (fuel 24,992 / 1,000,000; bytes 8,775 / 64 MiB; peak call depth 7 / 1,024).

---

## 5. Deferred & Baseline Failures

- `iterative_static_type_pack_algorithm_uses_checked_mode_and_finite_arguments`: Category D (Preexisting baseline failure documented in `P1-P5-Handoff-8-execution-handoff-1.md` as belonging to Step 2 of the P1–P5 program).
- `iterative_static_type_pack_count_scales_with_entry_count`: Category D (Preexisting baseline failure documented in `P1-P5-Handoff-8-execution-handoff-1.md` as belonging to Step 2 of the P1–P5 program).

---

## 6. Consultations & Plan Amendments

- Confirmed Option A for record pattern lookup: exploit canonical key ordering (`FieldKey::canonical_cmp`) for $O(\log n)$ binary search with fuel charges.
- Confirmed Option A for memo replay: pure non-mutating `can_charge_cost` check with fallback to cold execution upon resource exhaustion.
- Fixed syntax typo in `packages/semver/src/main.telos` (`"1.8.4-alpha..2+f39ca1"` $\to$ `"1.8.4-alpha.2+f39ca1"`) where invalid double-dot caused SemVer parsing failure.

---

## 7. Next Action

SEMA010.C1 is complete. Subsequent work may proceed to package catalog migration or compiler-level aggregate static resource governance.
