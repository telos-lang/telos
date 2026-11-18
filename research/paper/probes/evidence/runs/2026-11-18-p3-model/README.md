# 2026-11-18 P3 model run: ratified mediation semantics

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | semantic/model (executable reference model + offline trace oracle) |
| claim_id | TI-P2, TI-P4, TI-P5, TI-P10 (rows previously "model BLOCKED"); also TI-N1, TI-P2P, TI-P3, TI-P5C, TI-P6, TI-P6T, TI-P7 model columns |
| revision | `be48d472e46a275d5d1d88ccee4612b5ca2353e2` (branch `claude/hopeful-leakey-0f9cd6`, on top of `3ba475ec9`) |
| dirty state | three markdown files modified, none read by any test; listed in `source-manifest.txt` |
| shared model revision | same revision (`model/core.py` digest in `source-manifest.txt`) |
| tool/runtime | Python 3.14.6, `python3 -I`, stdlib `unittest`, sequential (1 worker) |
| acquired | 2026-11-18T14:07:55Z to 2026-11-18T14:08:01Z |
| input manifest / seed | deterministic: fixed fixtures plus full enumeration, no random seed |
| reference calculus | `formal/TypedInterceptionMachine.v` (CHECKED_PROOF, run `../2026-11-18-p3-ratified/`) |
| status | CHECKED_MODEL |

Commands, run from `research/paper/probes`:

| Log | Command | Observed |
|---|---|---|
| `model-interception-tests.log` | `python3 -I evidence/runs/2026-11-18-p3-model/run_tests.py model.test_interception_machine model.test_interception_model model.test_interception_negative_example model.test_interception_result_representation model.test_interception_transformed_stack model.test_interception_transformed_stack_machine model.test_interception_live_proceed model.test_interception_production_bridge model.test_interception_runtime_rekey` | 100 tests, OK, exit 0 |
| `oracle-tests.log` | `python3 -I evidence/runs/2026-11-18-p3-model/run_tests.py runtime.test_interception_trace_oracle` | 48 tests, OK, exit 0 |
| `model-full-suite.log` | `python3 -I -m unittest discover -s model -t . -p test_*.py -v` | 256 tests, OK, exit 0 (shared and P1 model tests included) |
| `sweep-report.log` | `python3 -I evidence/runs/2026-11-18-p3-model/sweep_report.py` | `SWEEP PASS`, exit 0 |

Raw artifact and source digests are in `source-manifest.txt`. The logs are
force-added because `*.log` is ignored repo-wide.

## What changed in the model

The model and oracle no longer encode the pre-ratification design.

- **No final bypass** (FINAL-INHERITANCE-ONLY, PROXY-FINAL-MEDIATED). The
  machine has no finality input and no direct-target path: every stub entry
  steps to the handler. `FinalityIndex` survives only as declaration metadata
  that the machine carries and never reads.
- **Exposed-arm selection, no Rekey** (XFORM-NO-REKEY,
  SOUND-XFORM-EXPOSED-SELECT). `derive_transformed_surface` maps every source
  arm uniformly by `(FA, FR)` into an exposed route set that must pass
  ordinary formation (XFORM-ADMITTED) and records `MappedArmOf` provenance per
  generated arm. A transforming event selects the least arm in that exposed set
  and takes `ExposedArm::Source` from the provenance. The handler return bound
  is `ExposedArm.Result = FR(Source.Result)`, and a continuation result is
  typed at `Source.Result`.
- **Proven and checked sites.** A proven event requires
  `Exposed.Result <: Site.Result` at construction and delivers unchecked. A
  checked event invents no fact. Its delivery tests the value against
  `Site.Result` and may reach `BoundaryRejected`.
- **Coq control states.** `StubState`, `HandlerState`, `TargetState`,
  `ReturnedState`, `DeliveredState` and `BoundaryRejectedState` mirror
  `Control`. Steps carry no static checks. `program_well_typed` mirrors
  `ProgramWellTyped`, `well_typed_control` mirrors `WellTypedControl`,
  `event_well_formed` mirrors the `MediationEvent` record fields, and
  `control_measure` mirrors the termination measure. PROXY-TARGET-PROOF
  discharges `event_target_available`.
- **Stacks.** An inner layer's Site is the enclosing retained *source* arm
  (PROXY-STACK-SITE). The enclosing target surface is the inner proxy's exposed
  surface (PROXY-STACK-MAPPED), and the inner site is proven. A child delivers
  inside its own exposed arm, and that arm must refine the enclosing source
  arm.
- **Oracle schema 3.** The manifest carries `site_mode`, `exposed_arm`,
  `source_arm` and `transform`. The lifecycle is
  `interception_enter (proceed_select target_return)* handler_return (deliver | boundary_reject)`.
  The oracle rejects `final_bypass`, `rekey`, `source_preselect`, direct target
  returns to the caller, and schema-2 fields. It also fixes a v2 defect: v2
  re-normalized already-normalized keys, so every v2 fixture failed with
  `calls.outer.arm.arguments: expected array` (14 failures and 3 errors at
  `3ba475ec9`).

## Observed results (`sweep-report.log`)

The sweep explores every program `Proceed^k ; (Return r | ReturnLast)` with
`k < 3` over eleven event families: plain/mapped/argument-mapped (FA = Thunk)
× proven/checked, Expr/Stmt calls, and a broad source arm narrowed by Proceed.
It covers all nondeterministic target returns. For each admitted program it
checks preservation of `well_typed_control`, progress, strict decrease of
`control_measure`, and the terminal conditions.

| Rule set | Admitted programs | States | Findings | Killed on |
|---|---|---|---|---|
| ratified | 141 / 913 | 996 | 0 (114 delivered, 27 checked rejections, 0 proven rejections) | none |
| M1 proven delivery at checked sites | 141 | 996 | 54 | checked events whose exposed arm leaves the Site |
| M2 handler bound = Site result (site-only FR(Site.Result)) | 223 | 1548 | 327 | 9 of 11 families |
| M3 continuation typed at ExposedArm.Result | 165 | 1172 | 96 | the four mapped FR = Box families |
| M4 proven event without `Exposed.Result <: Site.Result` | ratified build refused (`RESULT_WIDENING`); mutant event fails `EVENT_PROVEN_RESULT_FACT_MISSING` | | Delivered `StmtId` outside Site `ExprId` | |
| M5 removed `Step_StubFinal` bypass | | | plain: not mediated (type-safe but skips the handler); mapped: delivers raw `ExprId` outside exposed arm `BoxExprId` | |

M1 to M3 correspond to the Coq mutations in
`../2026-11-18-p3-ratified/mutation-controls.log`. Each is "rejected" because
the fixed reference conditions of `well_typed_control` for
Returned/Delivered/BoundaryRejected fail on a reachable state, which is the
model analogue of `fixed_machine_preservation` failing to compile. M2 replaces
the exposed-arm bound with the caller Site result. For the canonical
result-only fixture the exposed Site result `BoxResult` equals FR of the
source Site result `Result`, so this is the Coq "FR(Site.Result)" mutation.
M4 corresponds to Coq M4. M5 is the rejected bypass rule. It is implemented
only in the test module (`pre_ratification_final_bypass_run`) and is killed by
the mediation-completeness check (`MachineRun.mediated`) and, for transformers,
by the reference invariant. The same mutants serialized as oracle traces are
rejected by the oracle (`ModelDifferentialTests`), and every ratified model run
validates.

## Named controls (in the logs)

- TI-P2 / XFORM: `ExposedArmSelectionTests.*`,
  `test_exposed_arm_is_selected_not_derived_from_site_result`,
  `test_every_exposed_arm_has_retained_source_provenance`,
  `test_exposed_selection_is_image_of_source_selection_for_identity_fa`
  (model check of `result_only_exposed_selection_is_mapped_source_selection`),
  `test_nonidentity_argument_map_needs_explicit_source_arguments`
  (XFORM-NO-SOURCE-PRESELECT, no zero-argument proceed under FA ≠ id),
  `test_inadmissible_mapped_route_set_refuses_proxy_construction`.
- TI-P4 / TI-P5: `RatifiedSweepTests.*`, `PlainInterceptionTests.*`,
  `test_states_follow_the_mechanized_control_sequence`.
- TI-P5C: `SiteModeTests.*`, `test_checked_site_construction_invents_no_result_fact`.
- TI-P7: `test_identity_handler_is_transparent_for_plain_events`,
  `test_identity_program_typable_iff_source_result_below_exposed`.
- TI-N1 (operational): `SiteOnlyOperationalTests.*`, the canonical-example tests.
- TI-P6 / TI-P6T: `StackTests.*`, `TransformedStackBoundaryTests.*`,
  `TransformedStackMachineTests.*`.
- TI-P10: `FinalRouteNegativeControlTests.*` (model and oracle): final target
  arms still enter the handler, finality metadata changes no run, a mapped
  final route is transformed rather than returned raw, and bypass traces are
  rejected.

## Reviewer interpretation

The executable model now agrees with the mechanized calculus on every
observable the sweep exercises. The ratified rules produced no counterexample
in the bounded finite space. Each mutation the Coq gate rejects is also
rejected here by the same reference invariant. This is bounded model evidence
over finite fixtures. It is not a proof and not production evidence.

## Exclusions

- No production compiler/VM trace was acquired. The oracle ran only on
  synthetic fixtures and model-generated traces. Every production row of the
  claim ledger is unchanged.
- The bounds are programs of at most three instructions over the fixed finite
  graphs above. Live publication, escaped Proceed beyond the existing
  `interception_live_proceed` controls, effects and exceptions are excluded.
- `model/interception_production_bridge.py` and
  `model/interception_runtime_rekey.py` still model the pre-ratification
  production Rekey obligation. They are unchanged, their tests still pass, and
  they provide no evidence for the ratified rows.
- `typed-interception/trace-contract.md` still describes schema 2 under its
  pre-ratification banner. `runtime/README.md` describes schema 3.
