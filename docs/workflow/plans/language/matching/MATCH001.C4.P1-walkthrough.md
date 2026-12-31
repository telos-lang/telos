# MATCH001.C4.P1 Walkthrough — Recursive `P is T`, `is T`, `(P is T) is U` & Runtime `TestOf<B>` Carriers

## Changes Made
- **`telos-semantic/src/checker/type_test.rs`:**
  - Added `PatternTypeTestOutcome` (`Classified`, `Blocked`, `Invalid`) preserving exact `BlockReason` on terminal/blocked proofs instead of collapsing them to `None`.
  - Added `narrow_subject_intersection(ctx, subject, target)` (`S <: T -> S`, `T <: S -> T`, union member filtering, disjoint `Never`, and `store.intersection(&[S, T])`).
  - Added `classify_pattern_type_test_for_type(ctx, subject_type: Option<TypeId>, target: TypeId, range)` and updated `classify_pattern_type_test` to take `Option<TypeId>` and return `PatternTypeTestOutcome` (retaining `CheckedMembershipTarget::RuntimeBinding` for runtime `TestOf<B>` / `Meta<B>` / `ClassObject<C>` carriers).
- **`telos-semantic/src/checker/pattern.rs`:**
  - Replaced the flat `Pattern::Name` special case with recursive `resolve_type_test_pattern`, supporting `is T` (`Wildcard`), `n is T` (`Binding`), `(P is T) is U`, and structural inner patterns (`[head is Int, *tail] is List<Int>`, `{ a: x is Int, b: is String }`).
  - Preserved exact `CheckedMembershipTarget` instead of hardcoding `StaticType`, narrowed the inner subject via `narrow_subject_intersection`, and emitted `Warning: pattern.type-test-always-true` on `ProvenTrue`.
  - Updated `resolve_explicit_product` to certify `product.membership` via `classify_pattern_type_test_for_type` when the scrutinee is broader than the explicit nominal product target.
  - Updated `coverage_pattern_for_resolution` to recurse into `inner` for both `TypePredicate` and `BoundedTypePredicate`.
- **`telos-semantic/src/artifact/export/proof.rs`:**
  - Emitted `CallablePatternV1::GeneralTypeTest` (`tag 21`, V79) whenever `inner` is not a direct `Binding` or `subject_type` is `None`, keeping `CallablePatternV1::TypeTest` (`tag 11`) for direct `name is T` compatibility.
- **`telos-semantic/src/checker/expression.rs`:**
  - Updated `pattern_common_proof` to recurse through `PatternResolution::TypeTest.inner` so nested GADT proofs survive type-test wrappers.
- **`telos-semantic/src/checker/coverage/pattern.rs` & `usefulness.rs`:**
  - Added `inner: CoveragePatternId` to `CoveragePattern::TypePredicate` and `CoveragePattern::BoundedTypePredicate`.
  - Added `narrow_coverage_type`, updated `useful_internal` to narrow the subject and rewrite candidate/prior `TypePredicate` heads recursively, kept `BoundedTypePredicate` zero-space, wrapped column-0 witnesses in `CoverageWitness::TypeTest` when `inner` is non-wildcard, and extracted effective `inner` fields in `specialize_matrix`.
- **`telos-core/src/modules/semantic_lowering.rs` & `telos-core/src/compiler/lib/patterns.rs`:**
  - Generalized `ExecutablePattern::TypeTest` from `{ binding_index, target_binding, operation }` to `{ target_binding, operation, inner: Box<ExecutablePattern> }`, removing the direct-binding-only restriction in `project_pattern_resolution`.
  - Updated `count_pattern_temp_depth` and `emit_executable_pattern_at_depth` to emit the membership test and recurse into `inner` on match.
- **Fixtures & tests:**
  - Added 7 new fixtures under `telos-core/tests/fixtures/language/patterns/{type_tests,warnings,negative}/` (`recursive_type_tests.telos`, `grouped_intersection.telos`, `runtime_test_carrier.telos`, `type_test_always_true.telos`, `chained_type_test.telos`, `negated_type_test.telos`, `runtime_carrier_non_exhaustive.telos`) and updated `patterns/README.md` (`"patterns": 63`, 894 total drivers).
  - Updated `type_pattern_proven_true_is_irrefutable_for_coverage` in `telos-semantic/tests/semantic/adts/matching/patterns.rs` to assert the normative `PatternTypeTestAlwaysTrue` warning.

## Verification
- `cargo test -p telos-semantic --lib checker::type_test::tests` — **3 passed; 0 failed**.
- `cargo test -p telos-semantic --lib checker::coverage` — **11 passed; 0 failed**.
- `cargo test -p telos-semantic --lib static_eval::pattern::tests` — **passed** (exit 0).
- `cargo test -p telos-core --lib compiler::lib::patterns` — **3 passed; 0 failed**.
- `cargo test -p telos-semantic --test semantic capabilities::type_tests` — **5 passed; 0 failed**.
- `cargo test -p telos-semantic --test semantic adts::matching::patterns` — **42 passed; 1 failed** before updating `type_pattern_proven_true_is_irrefutable_for_coverage` to expect `Warning: pattern.type-test-always-true`; targeted rerun after fixing `case.diagnostics().collect()` — **1 passed; 0 failed**.
- `TELOS_UNIVERSE_ARTIFACT='' cargo test -p telos-core --test language-corpus corpus::corpus_inventory -- --exact --nocapture` — **passed** (`"patterns": 63` drivers, 894 total).
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_CORPUS_CASE=patterns/negative cargo test -p telos-core --test language-corpus corpus::patterns -- --exact --nocapture` — **26 passed; 1 failed** before adding `from universe.type import TestOf` to `runtime_carrier_non_exhaustive.telos`; targeted rerun of `runtime_carrier_non_exhaustive.telos` — **1 passed; 0 failed** (**27/27** negative cases pass).
- `TELOS_UNIVERSE_ARTIFACT='' TELOS_CORPUS_SINGLE=1 TELOS_CORPUS_CASE=patterns/warnings/type_test_always_true.telos ...` — emitted exact `[pattern.type-test-always-true]` warning (blocked only by pre-existing dirty-tree Universe WIP warnings/errors).
