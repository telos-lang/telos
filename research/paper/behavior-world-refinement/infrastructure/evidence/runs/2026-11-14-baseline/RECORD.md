# Baseline execution record, 2026-11-14

Nothing repaired. Failures preserved as found.

- HEAD = origin/next = `8acd163dbffa05eb25d28109b900d6dd1d8fb698`
- Worktree DIRTY: 60 paths, 34 tracked files changed (+958/-3486). `git diff HEAD | sha256` = `27c5086416c9943f87195a4fd9c67b7c7287a2d372368f998044bd5152f1df1e`
- Tools: Coq 8.20.1 / OCaml 5.2.1 (opam switch `telos-coq`), Python 3.14.6, cargo 1.99.0-nightly (59800466c 2026-07-07), rustc 1.99.0-nightly (af3d95584 2026-07-09)
- Cargo limits: `-j 2`, `RUST_TEST_THREADS=2`
- Coq compiled in a scratch copy so `.vo` files do not pollute the tree.

Raw logs sit beside this file.

## Coq gate (`coq-gate.log`): FAIL at file 2 of 5

| file | result |
|---|---|
| FiniteDispatchCore.v | compiles |
| BehaviorWorldSeed.v | `Error: The reference encode_exact_call was not found` (line 179) |
| SemanticProjection.v, MixedWorldMachineOutline.v, FirstResults.v | not reached |

Class: implementation (source) defect. `encode_exact_call` is defined in
`SemanticProjection.v:43`, which imports `BehaviorWorldSeed`. Seed uses it at
lines 179/201/227/239. Circular. Fix = move encoder into `FiniteDispatchCore.v`
or a new leaf file. `AssumptionAudit.v` absent; audit not runnable. Older
`formal/execution-2026-11-14.log` references it and HEAD `1f291d1`, so source
moved after that log.

## Python (all unittest)

| suite | ran | result |
|---|---|---|
| model/ | 142 | 1 fail, 1 error |
| runtime/test_trace_oracle | 5 | OK |
| runtime/test_linearizability | 4 | OK |
| evidence/ | 22 | OK |
| analysis/ (5 modules) | 23 | 1 fail |

Failures:

1. `model.test_proxy_model...test_proxy_owner_retains_call_contract_after_old_caller_unloads`: `AttributeError: OwnerKind has no attribute PROXY` (`proxy.py:197` vs `retention.py:26`). Class: model defect (Proxy is out of first-paper scope but test is in suite).
2. `model.test_model_artifacts...test_generator_declaration_order_does_not_change_semantic_acceptance`: `left.certificate != right.certificate`; diff is `cert_id` `generated-cert-{seed}` (`generators.py:95`) for seeds 1 vs 2. Class: test defect (compares seed-derived id; should compare modulo id). Not repaired.
3. `analysis.test_summarize_corpus...test_wilson_interval_handles_boundary_counts`: `0.9999999999999999 != 1.0`. Class: implementation defect (upper bound unclamped) or test tolerance; unresolved.

## Rust

| command | result |
|---|---|
| `cargo test -p telos-core --lib` | 402 pass, 18 FAILED |
| `cargo test -p telos-compiler-artifact --test executable_image_codec_test` | 25 pass, 0 fail |

Named-topic tests that PASSED (lib): `vm::send::tests::dispatch_world_capture_retains_replaced_exact_binding`,
`..._freezes_route_arm_membership`, `retired_dispatch_world_is_weakly_rooted_only_while_capture_lives`,
`dispatch_world_currentness_only_controls_cache_publication`,
`vm::control::tests::fatal_does_not_resume_at_bilateral_candidate_decline`,
`artifact::validate::tests::bilateral_probe_shape_...`.
Codec: `prototype_send_site_contracts_round_trip_in_schema_seven_row_codec`,
`..._rejects_non_send_instruction`, `executable_schema_below_seven_rejects_send_site_contract_metadata`,
`executable_schema_seven_rejects_absent_send_site_construction`.

18 failures (none are dispatch-world tests). Causes seen: universe/metadata
schema mismatch (`schema 18 callable records require...` x4, `DeclarationForm::Class
is not registered` x2, `linked module prerequisite is missing ... iteration.chain`,
`ArgumentMismatch ... universe:random.generator` x2, `ClassNotBase`, descriptor
projection x2, route reflection `Some("Native")`), plus INV-12 slot size 56 != 48,
allocation census, bootstrap reuse, `s4_universe_warm_modes_match_cold`, contextual
realization. Class: UNCLASSIFIED against HEAD. Tree is dirty with in-flight
semantic/universe edits; failures may be WIP, not HEAD. Needs a clean worktree at
`8acd163` to separate.

Not covered / unavailable:
- No test found by name for "bilateral world leases" beyond the `control.rs` decline test, nor for "send-site contract relocation" (no relocation test in codec file).
- `tests/core`, `language-corpus`, `invariants` lanes not run (need `universe ensure` preflight; dirty tree).
- Full `cargo check`/clippy not run.

## Addendum: Coq repair (same day, uncommitted)

`formal/gate.sh` (new) = five-file compile in a temp copy + `formal/audit.sh`.
Result (`coq-gate-after-repair.log`): **GATE OK 5/5, AUDIT OK 144/144 closed under the global context**, Coq 8.20.1 / OCaml 5.2.1. Audit negative control (injected `Axiom`) is rejected.

Repairs. No theorem/definition statement changed; only proof scripts and one definition move:
1. Cycle: `pair_nat`, `encode_type_list`, `encode_exact_call` moved `SemanticProjection.v` -> end of `FiniteDispatchCore.v`.
2. `BehaviorWorldSeed.call_point_okb_sound`: `exact Hresolve` -> `reflexivity` (destruct had already rewritten goal).
3. `MixedWorldMachineOutline.v`: `exact_call_eqb_exact`, `call_cert_eqb_exact` reverse direction (unification on unfolded goal); `apply forallb_forall/Forall_forall in H` -> `rewrite ... in H` (4 sites; iff-apply fails in 8.20); `captured_typing_publication` missing `rewrite Hcontrol`; `resume_let_step_preservation` hard-coded `H0` -> pattern match; `capture_step_preservation` bracketed `.` syntax error; `return_to_caller_step_preservation` missing `rewrite Hstack`; `program_progress` three stale `rewrite Hcontrol in HcontrolTyped` (destruct had already substituted).
4. New `AssumptionAudit.v` (generated by `audit.sh`) and `_CoqProject` entry. Audit scans comment-stripped sources for `Axiom/Admitted/admit/Abort/Parameter/Hypothesis/Conjecture`, then `Print Assumptions` for every Theorem/Lemma/Corollary.

Scope caveat. "Compiles and closed" does not mean the theorems say what the paper needs: several are obligations defined as `Prop` and discharged by proof here (e.g. `preservation`, `program_progress`, `mixed_world_safety`), but `FiniteDispatchCore.v` still lists open obligations (e.g. encoder injectivity) that are not theorems. Production correspondence is NOT shown by any of this.

## Addendum 2: clean-HEAD control, Python repairs, Coq restructure

- **Clean HEAD control** (detached worktree at `8acd163`, own target dir, same limits): `cargo test -p telos-core --lib` = 402 pass / 18 FAILED, **identical failure set** to the dirty tree (`rust-core-lib-clean-8acd163.log`). Classification: pre-existing failures on `origin/next`, not caused by the dirty tree or the Coq/Python repairs. Not repaired (out of research scope; belongs to the Universe/semantic work).
- **Python** (`py-model-after-repair.log`): model 142/142 OK; analysis `test_summarize_corpus` 6/6 OK. Fixes: `OwnerKind.PROXY` added (model defect); declaration-order test compares certificates modulo seed-derived `cert_id` (test defect); Wilson endpoints pinned exactly at 0/1 for boundary counts (implementation defect).
- **Coq**: encoder moved to leaf `ExactCallEncoding.v` (not into FiniteDispatchCore). New proofs: `pow2_odd_unique`, `pair_nat_injective`, `encode_type_list_injective`, `encode_exact_call_injective`. Gate 6/6 files, audit 148/148 closed. No safety theorem depends on injectivity (structural provenance remains authority).
- **Rust (new)**: `vm::control::tests::bilateral_dispatch_world_lease_pins_one_world_until_the_operation_ends` passes (W0 pinned across publication; child frame captures W1; lease end releases the pin).
- **Not done**: send-site-contract relocation integration test (needs a universe-backed compile + capture + materialize fixture; the Chunk -> artifact -> `Chunk::send_site_contract_at` path is `capture.rs:736`/`semantic.rs:205` -> `materialize.rs:564`). Only codec-level V7 evidence exists.

## Addendum 3: `core` integration target (PARTIAL, run stopped by user)

- Branch moved during the session: HEAD is now `2742a93ea` (3 commits over `8acd163`: `cbfb90352` system host/runtime hardening, `28815a70b` universe docs, `2742a93ea` research/Coq record). The `core` run below used the working tree at that point (HEAD `2742a93ea` + uncommitted: `artifacts/universe.telosc`, `packages/universe/src/{any,message}.telos`, `telos-core/src/primitive/object.rs`, `telos-native-surface/src/generated.rs`, plus my two test fixes). Those non-research edits are another workstream's, not mine.
- **Compile defect, reproduced on clean `8acd163`**: `cargo test -p telos-core --test core` did not compile (non-exhaustive `MethodKind::ProxyStub` in `tests/core/language/compiler/lowering_scenarios.rs:429` and `tests/core/execution/compiler_authority.rs:64`). The lane never ran before. Fixed by adding the arm in both (uncommitted).
- **Partial run** (`rust-core-integration.log`, killed before the summary line; `RUST_TEST_THREADS=2 -j 2`): 879 of 1130 tests reported: **471 ok, 381 failed** (remaining ~27 reported as neither at kill time; ~251 not started). Failures by group: `rust-core-integration-failures-by-group.txt` (top: language 92, audit_probes 58, outgoing_packs_completion 16, range_map 15, package_chain_matrix 14, declaration_dispatch 12, modules_universe 11, family_runtime 11, collections 11).
- **Cause: only one identified, by single probe.** Capturing the canonical Universe executable fails with `Codec("runtime class `Module<float>` has no canonical declaration authority")`. Failure groups (language corpus, modules_*, package_*) all need the Universe image, so a shared Universe/bootstrap cause is *likely* but **not verified per test**. Not compared against clean HEAD (clean-HEAD `core` run not done; it needs the ProxyStub fix applied to the control worktree).
- Same Universe cause blocks the planned **send-site-contract relocation test**: no Universe-free fixture exists for compile -> capture -> materialize -> `Chunk::send_site_contract_at`.
- New passing test (lib): `vm::control::tests::bilateral_dispatch_world_lease_pins_one_world_until_the_operation_ends`.

## Status table after this session

| item | status |
|---|---|
| Coq 6-file gate + audit (148/148 closed) | checked, committed `2742a93ea` |
| Python model/runtime/evidence/analysis | all green, committed |
| Rust lib, DispatchWorld + V7 codec tests | pass; 18 pre-existing lib failures identical on clean HEAD |
| Rust `core` integration lane | did not compile at HEAD; compiles with fix; 381+ failures unclassified |
| bilateral lease test | passes (committed in `cbfb90352` or earlier; verify) |
| relocation test | NOT written, blocked on Universe |
| production correspondence, Call publication, P08 | not started |
