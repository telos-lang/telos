# MATCH001.C7.P1 Walkthrough — Match Guards, T1077 Exhaustiveness, Rollback & `product_opt` Soundness

## Summary
- Added `is_effect_free_guard_subject`, `classify_guard` (`R9` pure-subject rule), and `collect_guard_effects` (`MC-GRD-05`) in `telos-semantic/src/checker/expression.rs`.
- Implemented immutable staged guard bindings, `match.guard-non-bool` / `match.guard-always-true` / `match.guard-always-false`, T1077 commit rules (only unguarded and `ProvenTrue` arms consume coverage space), `diagnose_open_runtime_proof_conditions` (`MC-GRD-06`), guard-to-body `refine_flow_for_condition(..., true)`, and mutation invalidation into arm body and subsequent arms.
- Added `ExecutableMatchArm.guard` in `telos-core/src/modules/semantic_lowering.rs` and implemented runtime guard execution, non-trivial `ProvenTrue` guard evaluation (`R9`), and `CloseUpvalue` rollback on guard failure in `telos-core/src/compiler/lib/match_expr.rs`.
- Updated `product_opt::visit_match_expr` to materialize scrutinees when any arm has a guard or non-simple pattern and to visit `guard.condition`.
- Implemented transactional `Work::AfterMatchGuard` rollback in `telos-semantic/src/static_eval/machine.rs`.
- Also fixed `CoveragePattern::TupleOpen`, `CoveragePattern::TupleLabeled`, ordered `labels` on `ConstructorHead::Tuple`, union-of-records usefulness splitting, and the missing `labeled` loop in `statement.rs::bind_declaration_pattern`.

## Verification
- `patterns/guards/rollback_and_order.telos`: **passed**
- `patterns/negative/{guarded_arms_non_exhaustive,match_guard_non_bool}.telos`: **2/2 passed**
- `patterns/warnings/{match_guard_always_true,match_guard_always_false}.telos`: **2/2 passed**
- `patterns/products/{record_optional_partitioning,record_closed_and_rest,tuple_two_lane_and_rest}.telos`: **3/3 passed**
- `semantic::adts::matching::`: **216 passed; 0 failed; 7 ignored**
- `compiler_product_optimization`: **9 passed; 9 failed** (Class D: `const.body-not-static` on tuple/closure)
