# MATCH001.C6.P2 Walkthrough — Static Eval & Runtime Lowering for `Expr::MatchTest`

## Summary
- Added `LoweringSiteKind::MatchTest`, `MatchTestLoweringSpec`, and `ModuleLoweringSemantics.match_tests` in `telos-core/src/modules/semantic_lowering.rs`.
- Added `match_test_spec` in `telos-core/src/compiler/lib/patterns.rs` and lowered `Expr::MatchTest` in `telos-core/src/compiler/lib/expr.rs` with guaranteed single scrutinee evaluation even when `constant_result: Some(bool)` (`MATCH-I02`).
- Threaded `match_test_resolutions` across `static_definition.rs`, `static_constant.rs`, `checker/static_body.rs`, `db/fingerprint.rs`, and implemented `Work::AfterMatchTest` in `static_eval/machine.rs`.
- Removed artificial `ExecutablePattern::Product`-only guard in `compile_certified_product_binding` (`patterns.rs`) enabling unified `let (Result::Ok(x) | Result::Error(x)) = r`.

## Verification
- `patterns/predicate/single_eval_constant.telos`, `basic_matches.telos`, `flow_refinement.telos`, `if_let_else_refinement.telos`: **4/4 passed**
- `patterns/sites/let_const_destructuring.telos` & `for_lane_patterns.telos`: **2/2 passed**
- `semantic::incremental::match_analysis`: **3 passed; 0 failed**
