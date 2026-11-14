# First mechanized-results gate

**Status: HISTORICAL FIVE-FILE GATE CHECKED; CURRENT CONTINUATION UNEXECUTED.** Coq 8.20.1 accepted and assumption-audited the recorded historical source state described below. That evidence does **not** certify the current `next` continuation. The latest projection and mixed-world operational proof scripts were authored without running Coq, tests, syntax checks, or probes.

## Post-gate projection correspondence authoring (not yet checked)

The first checked gate above is historical evidence for the source state committed
at `0deac9ae9b1e2681f116d45d3dcc28853303392a`; it does **not** certify
subsequent changes.

The continuation authored on branch `next` through
`d59811cc9bb6145576f210e39ece1298444c8469` introduces:

- resolved-row lookup membership and unique-key completeness;
- `project_rows_complete` and `project_world_success_inv`;
- `project_world_selected_row`;
- `project_world_resolve_sound` and `project_world_resolve_complete`;
- `projected_call_point_correspondence`;
- `projected_forallb_correspondence`;
- `project_world_cert_domain_correspondence` and
  `project_world_call_correspondence`.

**Verification status:** AUTHORED, NOT COQ-EXECUTED for these new declarations.
The five-file compilation sequence, all old examples, any new theorem-backed
examples, and `Print Assumptions` remain to be checked for the continuation.
The new proof scripts may require correction; do not cite these declarations as
kernel-accepted results before a recorded successful run.

The success-conditioned correspondence argument uses the row projected from
the specific source call and the resolved table's unique-key invariant. It
does not assume global injectivity of `encode_exact_call`. The separate
global encoding theorem and production correspondence remain open.


## Post-audit operational continuation (source only; not checked)

The subsequent `next` continuation through operational source commit
`41badb747a219518fbfae2626f98061e88a4aa79` extends the seed,
projection bridge, and mixed-world machine without executing the probe chain.

Authored changes include:

- `CallCert` now retains both `cert_exact_domain` and its encoded key
  projection; body checking requires the structural domain to equal
  `generate_call_domain ...` and the encoded domain to equal
  `map encode_exact_call cert_exact_domain`;
- `BehaviorWorldSeed.call_cert_okb` now checks each structural exact call by
  resolving its encoded key and validating exact receiver provenance,
  selected-target argument admission, and result covariance;
- semantic projection correspondence is strengthened to the same receiver,
  argument, and result facts without assuming global
  `encode_exact_call` injectivity;
- `encoding_domain_complete` derives both structural-call and encoded-key
  membership for captured runtime values;
- `world_link_checker_sound` is authored for the executable
  `code_world_linkb`, while declarative `BindingLinked` remains monotone under
  retained body extension;
- capture, invocation, return-to-caller, and publication preservation are
  authored without adding safety premises to the operational rules;
- historical linkage and captured-control typing survive publication, and
  resolved body identity/admission is recovered from historical `WorldLinked`;
- unconditional `program_step_preservation`, combined `preservation`, and
  `preservation_decomposition` are authored;
- operand and operand-list evaluation completeness plus retained invocation
  existence support an authored `program_progress` over `ProgramStep` only;
- unconditional finite-prefix `mixed_world_safety` is authored from
  preservation.

**Architectural status:** the invocation provenance gap is closed in the
bounded model by retaining the structural exact-call domain in certificates.
`S_Invoke` still performs encoded-key lookup, but its preservation proof gets
receiver/argument admission from the checked structural call that produced the
key. No global key-injectivity theorem and no extra invocation safety premise
is used.

**Verification status:** all items in this section are authored source only. No Coq/Rocq command, test, syntax checker, or probe was run for this continuation. The next gate must compile the strengthened `CallCert` representation, the projection correspondence updates, the full preservation theorem, `program_progress`, and `mixed_world_safety`, then assumption-audit those declarations.

## Why these are useful

The first gate is deliberately narrower than the full mixed-world preservation theorem. It tests the paper's central dispatch-refinement claim in a closed finite model and checks that the semantic model and resolved-row checker agree on a safe refinement.

The executable corpus lives in `FirstResults.v`.

## Expected checked declarations

| Declaration | Intended result | Paper relevance |
|---|---|---|
| `first_result_finite_type_universe_valid` | finite nominal universe accepted | establishes the closed test universe is internally valid |
| `first_result_baseline_world_valid` | baseline world accepted | establishes the starting dispatch world is coherent |
| `first_result_baseline_call_accepted` | old `Call` accepted | establishes the old typed call contract |
| `first_result_covariant_specialization_world_valid` | safe refined world accepted | tests result-monotone route refinement |
| `first_result_covariant_specialization_preserves_old_call` | old `Call` remains accepted | directly exercises the motivating live-refinement property |
| `first_result_covariant_specialization_selected` | exact Dog call selects the new Dog arm | confirms the intended runtime winner |
| `first_result_covariant_specialization_is_unique_least` | selected Dog arm satisfies `SelectedLeast` | theorem-backed unique-least evidence, not only computation |
| `first_result_widening_specialization_world_rejected` | widening candidate invalid | negative control for route result monotonicity |
| `first_result_widening_specialization_breaks_old_call` | old `Call` rejected | negative control for retained result contract |
| `first_result_incomparable_overlap_selects_ambiguous` | selector returns `Ambiguous` | negative control for unique-least selection |
| `first_result_ambiguous_world_rejected` | ambiguous world invalid | candidate coherence control |
| `first_result_safe_projection_succeeds` | semantic world projects to resolved rows | first representation-bridge execution |
| `first_result_projected_seed_checker_accepts_old_call` | projected seed checker accepts same old contract | first cross-layer semantic/checker result |
| `first_result_bad_projection_fails_closed` | invalid semantic world cannot be projected | fail-closed representation control |

## Foundational theorem declarations authored in the same slice

These are proof scripts, not merely executable examples:

- `finite_types_eqb_exact` in `FiniteDispatchCore.v`;
- `generate_call_domain_sound`, `generate_call_domain_complete`, and `generate_call_domain_exact` in `FiniteDispatchCore.v`;
- `select_arms_selected_least` and `route_result_monotoneb_sound` in `FiniteDispatchCore.v`;
- `semantic_call_okb_sound` in `FiniteDispatchCore.v`;
- `project_call_cert_exact_domain_sound` in `SemanticProjection.v`;
- `project_call_cert_encoded_domain_complete` in `SemanticProjection.v`;
- `projected_seed_call_okb_sound` in `SemanticProjection.v`;
- `project_arm_binding_sound`, `project_call_row_sound`, and `project_rows_sound` in `SemanticProjection.v`;
- `call_cert_eqb_exact` in `MixedWorldMachineOutline.v`;
- `expr_inference_sound` in `MixedWorldMachineOutline.v`;
- `body_checker_sound` in `MixedWorldMachineOutline.v`;
- `current_call_dependency_satisfied` in `MixedWorldMachineOutline.v`;
- `publication_body_extension` in `MixedWorldMachineOutline.v`.

If checked, these begin replacing named obligations with kernel-verified facts needed by preservation.

## First execution order

Use one pinned Rocq/Coq toolchain and record its exact version.

From `research/paper/probes/formal`:

```bash
coqc FiniteDispatchCore.v
coqc BehaviorWorldSeed.v
coqc SemanticProjection.v
coqc MixedWorldMachineOutline.v
coqc FirstResults.v
```

Stop on the first failure and retain the full diagnostic. Do not skip a failing dependency and report later examples as evidence.

After all five files check, inspect assumptions for the authored theorem declarations, for example:

```text
Print Assumptions finite_types_eqb_exact.
Print Assumptions generate_call_domain_exact.
Print Assumptions select_arms_selected_least.
Print Assumptions route_result_monotoneb_sound.
Print Assumptions semantic_call_okb_sound.
Print Assumptions project_call_cert_exact_domain_sound.
Print Assumptions projected_seed_call_okb_sound.
Print Assumptions project_call_row_sound.
Print Assumptions project_rows_sound.
Print Assumptions MixedWorldOutline.call_cert_eqb_exact.
Print Assumptions MixedWorldOutline.expr_inference_sound.
Print Assumptions MixedWorldOutline.body_checker_sound.
Print Assumptions MixedWorldOutline.current_call_dependency_satisfied.
Print Assumptions MixedWorldOutline.publication_body_extension.
```

The exact interactive/batch mechanism for saving those `Print Assumptions` outputs should be recorded with the pinned toolchain.

## Claims permitted after a successful first gate

A successful run would support only the following bounded statements:

1. In the checked finite model, the baseline call contract is accepted.
2. A more-specific specialization with a covariant result can preserve that old call contract.
3. A more-specific specialization with a disjoint/widening result is rejected by world validity and fails the old call contract.
4. An incomparable overlap can be detected as ambiguity and rejected.
5. For the closed example, projection into the resolved-row representation succeeds for the safe world and the resolved-row `Call` checker accepts the same old contract.
6. The generated `Call` domain is exact: membership is equivalent to being an exact runtime tuple under the declared receiver/argument bounds with the exact selector/generic descriptor.
7. When the selector returns `Selected winner`, that winner is an admitting unique least candidate among the admitting arms; the closed Dog specialization example derives this theorem-backed property.
8. The route result-monotonicity checker entails covariance for distinct comparable arms.
9. The semantic Call checker is sound for every tuple it enumerates: each checked tuple is within the exact domain, resolves to a selected arm, and returns below the promised bound.
10. Projected certificate domains inherit exact-domain soundness, and resolved-row Call acceptance implies the declarative `CallSatisfied` predicate.
11. Projected rows carry binding identity, receiver/argument-domain metadata, and result metadata originating from an actually selected semantic arm.
12. The listed foundational checker/typing lemmas are accepted by the proof kernel with whatever assumptions the audit reports.

A successful first gate does **not** establish:

- the general arm-addition theorem;
- exact-domain completeness in general is no longer open in source; `generate_call_domain_exact` is authored, but still unexecuted;
- encoder injectivity in general;
- semantic-projection soundness/completeness in general;
- preservation, progress, or mixed-world safety;
- compiler/runtime correspondence;
- concurrency/linearizability;
- production Telos route equivalence.

Those remain later gates.

## Failure interpretation

A failure is still research evidence if classified precisely:

- **syntax/type-formation failure:** repair source before semantic conclusions;
- **proof failure:** inspect whether the theorem statement is false, an invariant is missing, or only the tactic script is inadequate;
- **example computation mismatch:** treat as a semantic-model defect or mistaken expected result until diagnosed;
- **assumption audit failure:** narrow the claim or remove the dependency before describing the result as mechanized.

Do not weaken a negative control merely to get a green run.


## Execution record — 2026-11-14 / first checked gate

The five formal files compile with Coq 8.20.1 and OCaml 5.2.1. All 16 closed examples in `FirstResults.v`, including the widening and ambiguity negative controls, compile. The assumption audit printed `Closed under the global context` for all 19 audited declarations.

The run used branch `next` at HEAD `1f291d1e7823361924e75ea733ee975002ac6b47`, with local proof edits in four formal sources. The SHA-256 of the binary diff for those files is recorded in [`execution-2026-11-14.log`](execution-2026-11-14.log). The source files were copied to a temporary directory for compilation, leaving Coq build products out of the shared worktree. The log retains the commands, compiler version, warnings, and audit output.

Repairs made:

- `FiniteDispatchCore.v`: made the mapped-call membership proof explicit with `in_map_iff`.
- `BehaviorWorldSeed.v`: used reflexive equalities after destructing resolved targets, and removed a redundant rewrite in the inline-digest proof.
- `SemanticProjection.v`: used reflexive equalities after destructing projection results and supplied the reduced equality to the recursive proof.
- `MixedWorldMachineOutline.v`: imported `FiniteDispatchCore` directly and changed `intro _` to the accepted `intros _` syntax.

`FirstResults.v` emitted two warnings that large natural-number literals are interpreted through `Init.Nat.of_num_uint`; both examples compiled. No active `Axiom`, `Admitted`, `admit`, or `Abort` declaration was found in the five-file chain.

This gate checks the finite-domain, selector, route-result, semantic-call, seed-checker, projection-provenance, typing, and body-checker declarations named in the audit. It does not prove general encoding injectivity, general projection resolve correspondence, mixed-world preservation, progress, or production correspondence. Those remain open.

Verification state: **FIVE-FILE CHAIN CHECKED; ASSUMPTION-AUDITED**. The local repairs are uncommitted; HEAD remains the source revision named above.


## Execution record — 2026-11-14 / first local probe

Environment reported by the user:

- opam switch: `telos-coq`
- Coq: **8.20.1**
- OCaml: **5.2.1**
- repository HEAD tested: `ff7e777850f3864b16ecc3ca5cc383550fb9c2ce`
- default user environment left unchanged

The probe reached the compiler and stopped at the first requested failure:

```text
FiniteDispatchCore.v:213:20-28
Error: Unexpected name (no introduction patterns were expected in the branch).
```

Classification: **proof-script compatibility/parsing issue** in the introduction pattern of `finite_types_eqb_exact`. This run did not establish that the theorem is false. No later formal file and no assumption audit was executed.

The source was subsequently repaired on `next` by replacing the nested `intros [...] ` destructuring at that location with explicit `intro` / `destruct` steps. The repair commit is:

```text
4a82f21bb0d8397f8f48cdbb34b5073f6f8ddb53
research: make finite type equality proof Coq 8.20 compatible
```

Next execution should restart from `FiniteDispatchCore.v` at or after that commit and again stop on the first failure.


## Execution record — 2026-11-14 / second local probe

Environment remained:

- opam switch: `telos-coq`
- Coq: **8.20.1**
- OCaml: **5.2.1**
- repository HEAD tested: `eddf0377f32addf4d91405f3883135be21299c1a`

The rerun again reached `FiniteDispatchCore.v` and stopped at the first failure:

```text
File "./FiniteDispatchCore.v", line 215, characters 4-40:
Warning: Unused introduction patterns: Hruntime Hpairs
[unused-intro-pattern,tactics,default]
File "./FiniteDispatchCore.v", line 216, characters 10-28:
Error: Unable to apply lemma of type
 "forall left right : list nat,
  nat_list_eqb left right = true <-> left = right" on hypothesis of type
 "nat_list_eqb left_types right_types =
  nat_pair_list_eqb left_pairs right_pairs /\
  nat_list_eqb left_runtime right_runtime =
  nat_pair_list_eqb left_pairs right_pairs".
```

Classification: **proof-script Boolean-rewrite issue**. The theorem was not shown false. The preceding global `repeat rewrite andb_true_iff` was rewriting the goal into an unintended equality/conjunction shape under Coq 8.20.

Repairs subsequently authored on `next`:

- make `finite_types_eqb` grouping explicit;
- replace global rewriting with local `apply andb_true_iff` decomposition;
- proactively remove the remaining `repeat rewrite andb_true_iff` uses from `MixedWorldMachineOutline.v`.

Relevant repair commits:

```text
d8d78711d5c609296e5a117bf2a0b0e604ae2ae1
research: avoid global boolean rewrite in finite type equality proof

4180368934727705ae890c0ce787b61712cdba69
research: remove remaining global boolean rewrites for Coq 8.20
```

No later formal file or assumption audit was executed in this run.


## Execution record — 2026-11-14 / third local probe

Environment:

- opam switch: `telos-coq`
- Coq: **8.20.1**
- OCaml: **5.2.1**
- repository HEAD tested: `785e0d5be54be8b799fa3fe25a20c6a190ce99b1`

`FiniteDispatchCore.v` progressed past the previous Boolean-rewrite issue and stopped at the selector uniqueness proof:

```text
File "./FiniteDispatchCore.v", line 458, characters 12-15:
...
Heq : winner = candidate
The term "Heq" has type "winner = candidate"
while it is expected to have type "candidate = winner".
```

Classification: **proof-script equality-orientation issue**. The proof had already established uniqueness membership; only the final equality direction was reversed.

Repair:

```text
edabc31bb87393a47fd80e04b642983b5561998b
research: correct selector uniqueness equality orientation
```

The branch now uses `symmetry; exact Heq` in that branch. No later formal file or assumption audit was executed in this run.


## Execution record — 2026-11-14 / fourth local probe

Environment:

- opam switch: `telos-coq`
- Coq: **8.20.1**
- OCaml: **5.2.1**
- repository HEAD tested: `7e731bd27bb80eb760d1fb43c3da2ead731f898f`

`FiniteDispatchCore.v` progressed further and stopped in `call_result_okb_sound`:

```text
File "./FiniteDispatchCore.v", line 615, characters 24-34:
Error: No such assumption.
```

Classification: **proof-script rewrite-state issue**. After destructing `select_arms`, Coq had already rewritten the goal selector occurrence to `Selected winner`, so the first conjunct was reflexive equality and no matching assumption remained.

Repairs:

```text
8d2981174cf52975cb6c1d7db00d685f12ee7aac
research: fix call result soundness rewritten selector equality

19d872fc1acd93ef389ced8f2d385b316c7be27f
research: harden semantic call point soundness proof for Coq rewrites
```

The first proof now discharges the selector-equality conjunct with `reflexivity` and the result conjunct with the explicit result hypothesis. The same pattern was proactively repaired in `semantic_call_point_okb_sound`.

No later formal file or assumption audit was executed in this run.


## Execution record — 2026-11-14 / fifth local probe

Environment:

- opam switch: `telos-coq`
- Coq: **8.20.1**
- OCaml: **5.2.1**
- repository HEAD tested: `7d4f3e137f0974144fbd32e0366933e7062fbe47`

`FiniteDispatchCore.v` progressed to the exact-call-domain soundness proof and stopped at:

```text
File "./FiniteDispatchCore.v", line 845, characters 4-15:
Error:
 The relation (Forall2
                 (fun actual bound : TypeId =>
                  runtime_typeb g actual = true /\
                  subtypeb g actual bound = true)) is not a declared reflexive relation. Maybe you need to require the Coq.Classes.RelationClasses library
```

Classification: **proof-script over-application of `repeat split`**. The tactic descended beyond the intended conjunction fields into the final `Forall2` proposition, so the subsequent `reflexivity` bullet was applied to the wrong goal. This does not establish a defect in `generate_call_domain_sound`.

Repairs subsequently authored:

```text
a71e5e57ca4db53919d7841963c14e87d2afbaa6
research: make exact call domain soundness conjunction proof explicit

508f9f69d06e9ccb5101181882fbf0e6ddbf0f5d
research: make direct binding soundness conjunction proof explicit

7a40c1f024a86efdbeedce1e51228e8f6ea58325
research: remove aggressive repeat split tactics from projection proofs

da0d80fc6a165f8bb6946c785276411ff435006c
research: stabilize direct checker proof structure for Coq 8.20

4ba838629eba146dde2aa45a7d34a2c86074f652
research: stabilize projection conjunction proofs for Coq 8.20
```

All remaining `repeat split` occurrences were removed from the five-file formal chain before the next run. No later formal file or assumption audit was executed in this run.
