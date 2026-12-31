# Walkthrough — `MATCH001.C1.P2` (Stack-Safe Coverage Core, Multi-Witness Reconstruction & Live-Matrix ORs)

- **Checkpoint:** `MATCH001.C1`
- **Plan:** `MATCH001.C1.P2`
- **Track References:** Track 3 (`plan/03-coverage-selectors-and-tooling.md`), Master Plan §3 Ruling `R14`
- **Status:** `IMPLEMENTED` / `FOCUSED_TESTED`

---

## 1. Summary of Changes

1. **Query-Local Domain Caching & Stack-Safe Evaluation Context (`telos-semantic/src/checker/coverage/subject.rs`, `usefulness.rs`)**
   - Derived `Hash` on `CoverageSubject` so subjects can serve as keys in the query-local decomposition cache.
   - Refactored `useful_internal` (previously taking 13 parameters) into `&mut CoverageEvalCtx<'_>` holding the query-local `domain_cache: HashMap<CoverageSubject, DomainDecomposition>`, preserving the `PlainEnumResidual` fast path.
   - Added an explicit recursion depth guard (`depth > max_type_depth`) returning `BlockReason::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, ...))` so deeply nested types fail closed without stack overflow on the default thread stack.

2. **Column-Aligned Multi-Witness Reconstruction (`usefulness.rs`)**
   - Changed `UsefulnessSearch::Useful` from `Option<CoverageWitness>` to column-aligned `Vec<CoverageWitness>` (`witnesses.len() == subjects.len()`) via `prepend_witness`.
   - Fixed `construct_case_witness` multi-column truncation for `Variant`, `Tuple`, and `ListCons` (unrolling nested `Sequence`).
   - Added multi-witness collection up to `MAX_COVERAGE_WITNESSES = 8` in `PlainEnumResidual::witnesses` and `finalize_exhaustiveness` via shared `useful_closed_case`.

3. **Sticky `Blocked` Invariant — Ruling `R14` (`usefulness.rs`)**
   - Removed the `!has_wildcard` bypass in `finalize_exhaustiveness` so `self.blocked` is unconditionally sticky even when a trailing wildcard arm is present.

4. **Live-Matrix OR Alternative Evaluation (`usefulness.rs`, `pattern.rs`, `expression.rs`)**
   - Added `CoverageEngine::check_arm_or_alternatives` to evaluate `Pattern::Or` alternatives left-to-right against the live `prior_matrix` (and `PlainEnumResidual` fast path).
   - Retired the isolated `CoverageEngine::new` in `telos-semantic/src/checker/pattern.rs` for `Pattern::Or` resolution.
   - Wired `engine.check_arm_or_alternatives(...)` in `synthesize_match_expr` (`telos-semantic/src/checker/expression.rs`) to populate `alt.usefulness` and emit `DiagnosticCode::MatchUnreachableArm` warnings for redundant or impossible OR alternatives.

5. **Unit Tests Added (`usefulness.rs`)**
   - `blocked_state_stays_sticky_even_with_trailing_wildcard`
   - `depth_limit_exceeded_returns_blocked_type_depth`
   - `live_matrix_or_alternative_covered_by_prior_arm_is_redundant`

---

## 2. Verification

- `cargo test -p telos-semantic --lib checker::coverage`: **11 passed; 0 failed** (includes all 3 new `C1.P2` unit tests).
- `cargo test -p telos-semantic --test semantic adts::matching::exhaustiveness`: **38 passed; 0 failed; 3 ignored** (passes on default thread stack without `RUST_MIN_STACK`).
- Selective `rustfmt --edition 2024 --config skip_children=true` on all 4 modified files: **exit 0**.
