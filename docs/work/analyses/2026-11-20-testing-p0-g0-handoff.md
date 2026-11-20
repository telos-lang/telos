# Handoff: `feat/testing-p0` G0 closure, remaining failures

**Worktree:** `/Users/altunhasanli/telos-lang/.worktrees/testing-p0`. **Branch:** `feat/testing-p0`. **Do not merge into `next`.**
**HEAD:** `2a26afa4d`. Tree clean. `next` is already merged (`307de28d4`).

## RULES FOR THE NEXT AGENT (read first)
- **Do NOT run full suites.** No `cargo test` without a filter, no `scripts/test.sh full|workspace|core`, no bare `cargo test -p telos-core --test core`. The relevant full results are already recorded below. A full run costs minutes and tells you nothing new.
- Use **targeted runs only**: one test name filter at a time, or the single `archon test` case set below.
- Cargo thread limit: `-j 2`, `RUST_TEST_THREADS=2` (max 4). Do not run `cargo fmt` (it rewrites ~200 unrelated files).
- Test commands (all verified working):
  - Core filter: `RUSTFLAGS='' cargo test -j 2 -p telos-core --test core <name_substring>`
  - Hypothesis suite (20 cases, about 1 minute): `target/debug/archon test --toolchain . --manifest-path packages/hypothesis/Archon.toml`
  - Rebuild first when Rust changed: `cargo build -j 2 -p archon -p telos-cli`, then `target/debug/telos universe ensure --state .telos --output artifacts/universe.telosc` (rebuilds the Universe artifact; run it after any compiler, schema or semantic change).
- Fix at the owning layer. Never edit tests to hide a compiler defect.

## Current evidence (all measured this session)
`archon test` for `packages/hypothesis`: **11 passed, 9 failed** (was 4 passed, 16 failed at handoff start).
All 5 `strategies.combinators` cases and `integration.outcome_mapping` now pass.

### Failing cases (complete list, 9)
`integration.certification`:
1. `P0-X1: assume(false)-heavy property maps to TestOutcome::Failed(PropertyGaveUp)`: `expected PropertyGaveUp`
2. `P0-X2: distinct AssertionRaised sites produce distinct TestOutcome origins`: `Assertion(A) != Assertion(B)`

`property.accounting`:
3. `B-G1: accounting with no discards`: `expected Passed`
4. `B-G2/G4: 900 discards and 100 valid examples`: `B-G2: expected Passed`
5. `B-G3: discard then falsify counts falsifier as valid before shrink`: `attemptedExamples`
6. `B-G5: discard limit boundary limit-1, limit, limit+1`: `B-G5 minus1: expected Passed`
7. `B-G6: stricter maxAttempts triggers AttemptsExhausted`: `expected GaveUp`
8. `B-G7/G8: explicit examples do not touch counters; edge examples count as valid`: `expected Passed`
9. `B-G9/G10/G11: shrink evaluations, accepted shrinks, and verification replays`: `expected minimal falsifier 10`

Test sources: `packages/hypothesis/tests/runtime/src/integration/certification-test.telos` and `.../property/accounting-test.telos`.

### Cases that now pass (do not re-investigate)
`integration.outcome_mapping`; `strategies.combinators` C-G1, C-G2, C-G3/G4, C-G5, C-G6..G11, C-G12/G13; `choices` (choice_copy, choice_variants, buffer_snapshot, example_snapshot); `core.failure_origin`, `settings_defaults`, `status_match`, `complexity_ordering`; certification P0-X3, P0-X4 and the integer-replay case (the suite listed 11 passes; the first run printed only failures).

### Core tests: NOT fully run
A full `telos-core --test core` run was started and **deliberately stopped** (no result). Treat these as unverified regressions risks, and run them **only by the filters named here**:
- Known passing (filtered): `module_function_call_inside_closure_resolves_and_runs`, `module_function_call_in_match_arm_inside_closure_resolves_and_runs`, `module_function_call_with_unknown_argument_type_is_statically_lowered`, `trait_impl_with_impl_generic_trait_argument_dispatches_on_concrete_receiver`, `generic_data_conditional_impl_dispatches_generic_trait_method` (all in `telos-core/tests/core/language/compiler/lowering.rs`), and `module_function_called_from_closure_run_in_another_module` (`telos-core/tests/core/modules/runtime.rs`).
- Unverified after the merge and the dispatch changes: nothing else was run. For regression confidence run **only** these filters: `impl_witness_environment`, `family_runtime`, `existential_runtime`, `artifact_side_tables` (all under `telos-core/tests/core/execution/`), `module_function`, `trait_`. Add `-p telos-compiler-artifact --test executable_image_codec_test` for the V13 codec. If one fails, check whether it fails on `next` first by reading the test; do not run everything.

## What was fixed this session (commits on this branch)
- H1 (`9e1421a54`): `telos-core/src/modules/semantic_lowering.rs`: module-fn calls with `Blocked(UnknownType)` or `DynamicBoundary` status keep their `ResolvedInvoke` site (`module_function_call_is_statically_bound`). Also `Module.Type(...)` lowering in `compiler/lib/expr.rs`.
- H2 checker (`34133f5f0`): `telos-semantic/src/trait_dispatch.rs`: `resolve_trait_evidenced_candidates` instantiates impl-generic trait arguments (`impl<A> Tr<A> for D<A>`) before forming the proof goal. Before this the call silently became a dynamic send.
- H2 compile (`e82ed5876`, `2a26afa4d`) in `telos-core/src/modules/compile.rs`: for `Evidenced` trait calls, bind the impl parameters from `derived.impl_bindings` and derive impl-antecedent bindings from the selection's nested proofs (`evidenced_selection_binding`); `callable_method_generic_evidence` falls back to the trait surface member's generics so a method bound such as `P |= Source` gets a layout slot.
- Merge of `next` (`307de28d4`): combined executable schema V13 (variant constructions plus trait-requirement call environments); `telos-core/src/artifact/validate.rs` accepts abstract trait requirements (`context.trait_requirements`) in call-environment validation.

## Instructions for the fixing agent
Goal: make all 9 failing hypothesis cases pass, with focused tests only.

1. **Triage first (no code).** Read the two test files and the code they exercise: `packages/hypothesis/src/property/` (`search.telos`, `evaluator.telos`, `specification.telos`), `src/core/result.telos`, `src/core/health.telos`, `src/core/assume.telos`, `src/integration/outcome.telos`. The accounting cases B-G1..G11 all expect `Passed`/`Falsified`/`GaveUp` and likely share one cause. P0-X1/P0-X2 are about `assume(false)` mapping and distinct failure origins.
2. **Classify each failure** as (a) a still-open compiler/VM defect (a message like `does not understand`, `undefined variable`, `no active conformance target`, or an `Errored` result hiding a raised error), or (b) missing Stage 1 product behaviour (see the plan below). For (a), reproduce in a **small inline core test** in `telos-core/tests/core/language/compiler/lowering.rs` (pattern: `compile_inline`, `vm.entry_module()`, `vm.run_in_module`, read the global) before fixing. For (b), implement it in the Telos package, with a test.
3. **First diagnostic to run:** make one accounting case print the underlying `Errored` reason. Add a temporary `System.print` of the `PropertyResult` variant inside the failing test, run only `archon test`, read it, and remove it. The expectation messages (`expected Passed`) hide what actually came back.
4. After each fix: rebuild (`cargo build -j 2 -p archon -p telos-cli`), run `telos universe ensure ...`, run the hypothesis suite, and run only the core filters affected by the touched layer.
5. When the suite is green, run the **targeted** regression filters listed under "Core tests" above, then commit in layered commits (schema/artifact, core compile and lowering, VM dispatch, hypothesis source/tests). Record exact commands and results in `CHECKPOINT.md`.
6. Then continue the Stage 1 plan in order: B2 (stop shrinking explicit examples), B3 (structured `PropertyFailureOrigin`, `FailureOrigin::Raised`), B1 (`assume()` plus swallow latch), B4 (`GenerationErrors` health check), C1–C3 (weighted `OneOf`, shared list size budget, real `RecursiveStrategy`), D9 (generic `EngineDetail`), T4 (`--workspace --lane`), certification and record reconciliation. B1–B3 likely own several of the 9 failures above.
7. G0 stays `UNVERIFIED` until the hypothesis suite is green **and** the targeted core filters pass.

## Constraints
Keep `Strategy<T>`, `ChoiceProvider`, `DrawData<P>` and the `P`-typed architecture intact. Keep `Suite`, `Harness`, `##archon-test` and `packages/hypothesis/scripts/run_runtime_tests.py`. AGENTS.md BUILD mode: sparse, discriminating tests.

## Known debugging aids
- Temporary env-gated `eprintln!` probes worked well (remove before commit; `grep -rn DBG telos-core/src telos-semantic/src` must be empty).
- The compile.rs error `missing runtime conformance recipe` now names the caller and call site.
- `telos dev run` fails on the Universe-from-source compile (baseline); do not use it. Use inline core tests or `archon test`.
