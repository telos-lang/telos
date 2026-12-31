# MATCH001.C8.P3 Walkthrough — Follow-Up Closure, Interception Fixtures & Workspace Certification

- **Program / Plan:** `MATCH001.C8.P3`
- **Completion State:** `IMPLEMENTED`
- **Verification State:** `BASELINE_BLOCKED` (all `MATCH001` acceptance gates, workspace `--all-targets` build, 10-crate `clippy -D warnings`, `artifacts/universe.telosc` rebuild, and all 148 `patterns/` corpus fixtures PASS; workspace-wide `test` / `clippy` / `fmt --check` blocked only by pre-existing unrelated Class D dirty-tree WIP in `archon`, `packages/universe/src/iteration/*`, `telos-lsp/src/{backend,inlay_hints}.rs`, stateless-class constructor WIP, and `ObserveSite` opcode manifest)

## What Changed

1. **Stress-test matrix & coverage/guard fixes (`MATCH001.C8.P3` initial pass):**
   - **Unit exhaustiveness (`telos-semantic/src/checker/coverage/domain.rs`):** Closed single-constructor (`Tuple { arity: 0 }`) decomposition for `TypeData::Unit`.
   - **Symbolic `Vector<T, N>` blocked stickiness (`telos-semantic/src/checker/coverage/domain.rs`):** Non-constant `Vector<T, N>` extents return `DomainDecomposition::Blocked(BlockReason::ReflectionBoundary)` so trailing `_` preserves `match.coverage-blocked` (`R6`, `R14`).
   - **Guard mutation refinement invalidation (`telos-semantic/src/checker/flow/state.rs`, `checker/expression.rs`):** `FlowState::invalidate_binding_refinement` resets narrowed types on both arm-body flow and `before_flow` when a guard mutates an outer `mut` binding (`MC-GRD-05`).
   - **Ambiguous bare variant diagnostic (`telos-semantic/src/checker/pattern.rs`):** Emits `PatternAmbiguousVariant` (`pattern.ambiguous-variant`, `R3`).
   - **Polynomial scale stress test (`telos-semantic/tests/semantic/adts/matching/patterns.rs`):** Added `stress_thirty_optional_record_fields_polynomial_coverage_and_55_arms` (`MC-PROD-04`, passes in `3.93s`).
   - **Local destructured `const` & labeled-tuple `match` disambiguation:** Fixed `telos-core/src/compiler/lib/mod.rs` and `telos-ast/src/parser.rs::is_match_expression`.

2. **Follow-up closure & deferred items resolved:**
   - **`static_eval` destructuring `let`, `if let`, and record property reads (`telos-semantic/src/static_eval/machine.rs`):** Implemented `Work::StoreLocalPattern` (unified `PatternSiteKind::Declaration` + anonymous `Pattern::Tuple` fallback), `Work::AfterIfLet` (`PatternSiteKind::IfLet` + `Work::FinishMatchArm`), and `Work::AfterGetProperty` (`StaticValueData::Record` field lookup), bringing `patterns/static_eval/static_products_sequences_guards_matches.telos` to PASS.
   - **Guard mutation refinement fixture (`patterns/negative/guard_mutation_invalidates_outer_refinement.telos`):** Updated to pass `y` to `takeDog(y)` (expecting `"type.call.argument_mismatch"`) since gradual-typing `DispatchMissing` does not error on `y.bark`.
   - **`RecordFields` (`HigherKindedParameter`) runtime dispatch (`telos-core/src/typing/runtime_conformance.rs`, `telos-core/src/vm/send.rs`):** Added `callable_signature_requires_runtime_environment` to bypass runtime proper-type environment specialization for row-only unconstrained generic callables (`KindNode::RecordRow | KindNode::Row { .. }`), mirroring `compile.rs::runtime_type_root_for_static_argument`. Enabled live runtime `@expect` calls to `stripFieldGeneric` in `patterns/products/record_computed_keys_and_open_rows.telos` and updated 3 pre-`MATCH001` closed record patterns in `telos-core/tests/core/typing_integration/sources/rows/runtime.telos`.
   - **Interception example fixtures & 2 runtime/checker bugs fixed:**
     - Converted `examples/interception/c1.telos` and `c2.telos` into executable `@!phase.run` language fixtures: `telos-core/tests/fixtures/language/patterns/selectors/reactive_proxy_interception.telos` and `telos-core/tests/fixtures/language/patterns/selectors/ledger_proxy_interception.telos`.
     - Fixed `telos-core/src/typing/environment.rs` (`PackFromPacks` in `materialize_complete_pack_as_tuple`) and `telos-core/src/vm/interception.rs` (`message_argument_tuple_type` + `proven_interception_message_exact_type`) so `Site::Arguments` reduces to `Tuple`/`Unit` instead of retired `Pack<>` and `Invocation#selector` works at runtime.
     - Fixed `telos-semantic/src/checker/declaration_signature.rs` so `IndexAccessor::Set` honors explicit `index.return_annotation` rather than unconditionally returning the value parameter type.
   - **Cross-crate `MATCH001` lint & legacy test cleanup:**
     - Fixed 16 clippy lints across `telos-semantic`, `telos-core`, and `telos-lsp/src/code_actions.rs`.
     - Updated Class A legacy test assertions in `telos-compiler-artifact/src/module_world_v8.rs`, `telos-semantic/src/artifact/export/proof.rs`, `telos-semantic/tests/semantic/adts/matching/{diagnostics,resolution}.rs`, `telos-core/src/heap/selector_pattern.rs` (`test_exact_getter_setter_structural_arity`), and `telos-core/tests/fixtures/language/arithmetic/relations_sameness_matches_understands.telos` (`Selector.parse("+(_)").unwrap matches #+...`).
   - **Universe artifact & spec promotion:** Rebuilt `artifacts/universe.telosc` via `telos universe ensure`, promoted `docs/workflow/plans/language/matching/spec/*` → `docs/spec/lang/matching/` with errata `R3`, `R4`, `R6` and all 8 cross-spec amendments, and closed ticket `T0231`.

## Verification Performed

- `CARGO_INCREMENTAL=0 RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets` — **PASS (exit 0)**.
- `CARGO_INCREMENTAL=0 RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy -p telos-common -p telos-ast -p telos-type-meta -p telos-diagnostics -p telos-modules -p telos-compiler-artifact -p telos-semantic -p telos-core -p telos-cli -p telos-repl --all-targets -- -D warnings` — **PASS (exit 0)**.
- `./target/debug/telos universe ensure --state packages/universe/.telos --output artifacts/universe.telosc` — **PASS (exit 0)**.
- `telos-core --test language-corpus corpus::patterns` — **148 / 148 PASS** (**97/97** positive/warning including `ledger_proxy_interception.telos` and `reactive_proxy_interception.telos`, **51/51** negative).
- `telos-semantic --test semantic adts::matching::` — **221 / 221 PASS** (7 ignored); `incremental::match_analysis` — **4 / 4 PASS**.
- `telos-compiler-artifact --lib` — **84 / 84 PASS** (1 ignored).
- `telos-core`:
  - `heap::selector_pattern::tests` — **7 / 7 PASS**.
  - `typing_integration::rows::runtime` — **1 / 1 PASS**.
  - `modules_static_callable_artifact::mc_art_01_full_pattern_matrix_executes_from_source_denied_provider` — **1 / 1 PASS**.
  - `canonical_bootstrap_stack` — **1 / 1 PASS**; `diagnostic_transport` — **1 / 1 PASS**; `incremental` — **18 / 18 PASS**.
  - `language::typed_interception` — **46 / 46** runnable PASS (14 Class D stateless-class `call()` failures).
- `telos-common`, `telos-type-meta`, `telos-diagnostics` — **100% PASS**.

## Residual Unrelated Class D Baseline Failures (Preserved Dirty-Tree WIP)

- `cargo fmt --all -- --check`: formatting diffs in unrelated dirty-tree `archon/` WIP (preserved untouched).
- `telos-lsp` clippy: 15+ pre-existing warnings in dirty-tree `telos-lsp/src/{backend,inlay_hints}.rs` (`code_actions.rs` is clean).
- `telos-ast`: 9 stale `insta` snapshots + 2 unrelated parser tests.
- `telos-compiler-artifact --test tuple_hostile_matrix`: 8 tests asserting schema V29 against dirty-tree V30.
- `telos-modules`: 2 Universe/Snowflake package tests (`packages/universe/src/iteration/*` WIP).
- `telos-semantic`: 7 non-matching `--lib` tests + `ordinary-expression-stack-regression` + `LineMap::new` constructor WIP.
- `telos-core --lib`: 21 Class D failures (stateless-class `call()`, `Bytecode::ObserveSite` manifest count 184 vs 185, `RangeIterator`, `semantic_normalization_version`, `s4_universe_warm_modes_match_cold`, etc.).
- `telos-cli` / `telos-lsp` / `telos-repl`: stateless-class `call()`, `const.body-not-static`, private Universe module exposure, and dirty-tree `telos-lsp` analyzer WIP.
- `corpus::arithmetic/relations_sameness_matches_understands.telos`: all `@expect` assertions pass; only `stdout` `"..."` vs `"Ellipsis"` fails (unrelated dirty-tree `Ellipsis#toString` change).
