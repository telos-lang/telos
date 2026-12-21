# C1 continuation — runtime test carrier lowering, runtime-selected `is`, and V37/V22 transport (TASK-0458)

Date: 2026-12-01. Branch `feat/const-data`, worktree `const-data`.
Status: `IMPLEMENTED` + `FOCUSED_TESTED` for compiler-owned runtime `TestOf<B>` carrier operations, runtime-selected `is` / `is not`, expanded structural/exact target certification, and V37/V22 source-free artifact transport. `TASK-0458` and `C1` remain open for remaining boundaries below.

## Implementation

### 1. Canonical carrier identity and dispatch promotion (`telos-semantic`)

- `telos-semantic/src/core_surface/identity.rs`: added `RuntimeTestCarrierOperation` (`AsTest`, `Admits`, `Narrow`) and `runtime_test_carrier_operation(&CallableId)` recognizing strictly canonical `TypingBuiltins::shared()` declarations (`SubtypeOf#asTest`, `TestOf#admits(_)`, `TestOf#narrow(_)`) on `DispatchSide::Instance`. Spelling equality never grants intrinsic identity.
- `telos-semantic/src/checker/context.rs`: added acyclic `carrier_dispatch_supertype` (`ClassObject(C) -> Meta<C> -> TestOf<C> -> SubtypeOf<C>` for proper-kinded `C`; `TypeForm<Kind::Type> -> SubtypeOf<Any>`) in `resolve_dispatch_target_with_specialization` (for both missing dispatch owners like `Type` and `Missing` fallback after class-side/instance-side lookup). Checked carrier calls publish `expression.call_specialization` with parameter 0 bound to the exact upper bound `B`.

### 2. Checked runtime-selected `is` / `is not` and positive-only flow refinement (`telos-semantic`)

- `telos-semantic/src/checker/type_test.rs`:
  - Replaced overloaded `TypeTestAnalysis.target_type` with `CheckedMembershipTarget::{StaticType(TypeId), RuntimeBinding { binding, carrier_type, upper_bound }}` and added `TypeTestRuntimeEvidence::RuntimeCarrier { binding, carrier_type, bound, viewer }`.
  - Implemented `synthesize_runtime_carrier_type_test` for bare non-static lexical bindings carrying canonical `TestOf<B>`, `Meta<B>`, or proper-kinded `ClassObject<C>`, recording binding phase/capture/initialization checks and rejecting plain values, `Type`, `SubtypeOf<B>`, and `Dynamic` with `DiagnosticCode::TypeTestInvalidTargetKind`.
  - Updated `trusted_type_test_predicate` to establish positive-only upper-bound refinement (`FlowPredicate::IsInstance { binding, target: upper_bound }` when `truth != analysis.negated`, `None` otherwise) so negative branches of `value is target` never refine away `B` and `target.admits(value)` grants no compiler flow refinement.
- Updated `static_eval/machine.rs`, `static_callable.rs`, `artifact/operational.rs`, `artifact/roots.rs`, and `db/fingerprint.rs` so runtime-selected targets never leak into static-target paths, remain rooted, and participate in deterministic fingerprints.

### 3. V37 semantic world and V22 / ABI-12 executable transport (`telos-compiler-artifact`, `telos-semantic`, `telos-core`)

- `telos-compiler-artifact/src/semantic/world.rs` & `world/proof.rs`: bumped `SEMANTIC_WORLD_SCHEMA_CURRENT` to `SEMANTIC_WORLD_SCHEMA_V37 = 37`, added wire tag `5 => CallableTypeTestClassificationV1::RuntimeCarrier { binding, carrier_type, bound, viewer }` gated on `schema >= V37`, validated owner-local binding index and `bound == target_type`, and explicitly rejected `RuntimeCarrier` in `CallablePatternV1::TypeTest`.
- `telos-semantic/src/artifact/{export.rs, export/proof.rs, import.rs, import/proof.rs}`: exported and imported `RuntimeCarrier` with owner-local binding ordinals, rejecting forged or mismatched `carrier_type` / `bound` and rejecting `RuntimeCarrier` in static type patterns.
- `telos-compiler-artifact/src/{container.rs, executable/*}` & `telos-core/src/{bytecode.rs, chunk.rs, vm/dispatch.rs, modules/*, compiler/lib/*, artifact/*}`:
  - Added `EXECUTABLE_SCHEMA_V22 = 22`, `PORTABLE_BYTECODE_ABI_V12 = 12`, `OperandDomainV1::RuntimeTestCarrier`, `PortableRuntimeTestCarrierV1`, and 4 compiler-owned opcodes (`TypeTestRuntime`, `RuntimeTestAsTest`, `RuntimeTestAdmits`, `RuntimeTestNarrow`; `Bytecode::VARIANTS` = 151).
  - Wired `ModuleLoweringSemantics::runtime_test_carrier_ops`, live and package root censuses, pool remapping, capture/materialization, and executable validation (schema V22, carrier pool index bounds, viewer == prototype module, `RuntimeTestAsTest` requires `result_carrier.is_some()` while non-`asTest` carrier opcodes require `result_carrier.is_none()`, and exact stack effects).
  - Lowered `Expr::TypeTest` (`RuntimeCarrier`), `Expr::GetProperty` (`asTest`), and `Expr::MethodCall` (`admits`/`narrow`, arity 1) directly to carrier opcodes with left-to-right exactly-once operand evaluation and no selector dispatch.

### 4. Expanded total-target admission (`telos-core`)

- `telos-core/src/typing/membership.rs`: added `RuntimeTestCarrierSpec`, viewer-forwarding `admits_with_viewer` / `runtime_test_admits_with_viewer` / `runtime_test_narrow_with_viewer`, and frame-aware `value_as_test_carrier` / `value_admits_carrier` / `value_narrow_carrier`.
- Expanded `certify_total_target` (with nominal GC root capture preserved via `persist_test_witness`) to certify closed/open `Tuple`, closed/open `Pack`, closed/anonymous/general `Record` (excluding `Parameter` tails), and scalar/pure-structural `Exact` values while cleanly refusing uncertified targets (`OpenRecord`, `Exact(Type)`, `Callable`, `Applied`) with `None`.

## Verification

All commands ran in `/Users/altunhasanli/telos-lang/.worktrees/const-data` on branch `feat/const-data` with `RUSTFLAGS=''`:

- `cargo test -p telos-compiler-artifact --lib`: **51 passed, 0 failed** (0.01s), including 151-opcode manifest round-trip and `runtime_carrier_type_test_tag_is_gated_at_v37_and_rejected_in_patterns`.
- `cargo test -p telos-compiler-artifact --test executable_image_codec_test runtime_test_carrier`: **1 passed, 0 failed** (0.00s).
- `cargo test -p telos-semantic --lib -- runtime_test_carrier_operation_requires_canonical_identity types::relation::tests`: **25 passed, 0 failed** (0.16s).
- `cargo test -p telos-semantic --test semantic -- capabilities::type_tests capabilities::dynamic_boundaries static_membership static_type_ type_pattern`: **38 passed, 0 failed** (29.22s).
- `cargo test -p telos-core --lib -- runtime_test_carrier_validation_enforces_schema_v22_result_carrier_and_viewer runtime_test_carrier_instructions_round_trip typing::membership::tests`: **14 passed, 0 failed** (includes `runtime_test_carriers_admit_structural_and_exact_targets_and_refuse_uncertified`).
- `TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-v37-carrier-universe.telosc cargo test -p telos-core --test core -- runtime_test_carriers_and_runtime_is_execute_from_source_denied_provider runtime_carrier_negative_refinement_and_non_testable_targets_are_rejected portable_static_membership_executes_from_source_denied_provider static_family_public_getter_survives_source_free_loading --test-threads=1`: **4 passed, 0 failed** (36.09s).
- `git diff --check` across all modified files: clean.
- `artifacts/universe.telosc` was refreshed automatically to V37 by `VM::new()` during `telos-core` unit tests and remains unstaged. All pre-existing staged files (including the 14 CLI test renames) were preserved untouched; no commits were made.

## Deliberately deferred / remaining boundaries

- Full workspace/release certification (`cargo test --workspace`, `cargo clippy --workspace`) and package verification suites (`examples/ecom`, `packages/http`, `packages/telos-parser`) were not run in this tranche.
- `const native` static evaluation of `SubtypeOf<B>.asTest`, `TestOf<B>.admits(_)`, and `TestOf<B>.narrow(_)` remains open: `StaticValueData::Type` has no separate certified-testable witness representation and `MaterializationDescriptor` does not yet re-admit `TestOf<B>` evidence across the static-to-runtime boundary.
- Runtime-selected type patterns (`name is target` in `match`/`if let`) remain explicitly rejected in static `CallablePatternV1::TypeTest`.
- `certify_total_target` does not yet certify behavioral/surface, applied/generic, callable, `Exact(Type)`/`Exact(Data)`/`Exact(Variant)`, or foreign-context overlay targets; generic class-object instance-family bounds remain conservative.
- Static-definition operational match portability and `TASK-0457` (value-domain static applications in type annotations) remain open.
