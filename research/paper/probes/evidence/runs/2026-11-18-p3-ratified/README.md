# 2026-11-18 P3 formal run: ratified mediation semantics

Revision: `f4e063d60` (clean). Gates re-run at that commit; formal sources unchanged since `3ba475ec9`.

Tooling: Coq 8.20.1 (OCaml 5.2.1, opam switch `telos-coq`), python3.

| Log | Command | Observed |
|---|---|---|
| `coq-gate-base.log` | `formal/gate.sh` | 8/8 compile, 217/217 closed, exit 0 |
| `coq-gate-p3-core.log` | `formal/gate-p3.sh core` | 13/13 compile, 186/186 closed, exit 0 |
| `coq-gate-p3-ext.log` | `formal/gate-p3.sh ext` | 18/18 compile, 29/29 extension items closed, exit 0 |
| `coq-gate-p3-all.log` | `formal/gate-p3.sh all` | 18/18 compile, 215/215 closed, exit 0 |
| `mutation-controls.log` | scratch copies, see below | every mutation fails to compile; injected axiom fails the audit |

Supersedes `../2026-11-18-p3-formal/` for every P3 row.

## Why this run exists

The previous P3 chain (run `2026-11-18-p3-formal`) was certified against the
pre-ratification design. The dispatch suite ratified on 2026-11-16 changed
three things the formal model encoded:

1. **Finality.** `proxies.md` section 3 (FINAL-INHERITANCE-ONLY,
   PROXY-FINAL-MEDIATED): final target routes are mediated; there is no
   bypass branch. The old machine had `Step_StubFinal`.
2. **Rekey.** `transformers.md` (XFORM-NO-REKEY, SOUND-XFORM-EXPOSED-SELECT):
   the VM selects in the admitted exposed route set and projects
   `ExposedArm::Source` from the mapping derivation. The old machine typed
   mapped handlers by a rekeyed source Arm.
3. **Checked sites.** `interception.md` (INT-CHECKED-SITE-RESULT): a
   `CallSite<S>` that is not a proven `Call<S>` gets no
   `Arm::Result <: Site::Result` fact; the outer boundary checks the value.
   The old machine had only proven sites.

It also had a vacuity defect. The old Section premise
`final_direct_progress` quantified over **all** machine contracts: for every
contract whose entry target is final, the caller accepts the target's direct
result. Contracts with arbitrary downward-closed acceptance predicates are
constructible, so in any model with a final arm and a type not above its
result the premise forces that arm to be non-final. The final branch of
`fixed_machine_progress` was therefore vacuous in every nontrivial
instantiation, and no finite bridge discharged the premise.

## Changes

- `TypedInterceptionMachine.v` rewritten to the ratified semantics:
  mediation events carry Site / ExposedArm / Source keys and a
  proven/checked site mode; stub entry has no finality input; delivery is
  unchecked at proven sites and runs the boundary test at checked sites;
  Proceed is typed at the source arm result. Section premises are now only
  `subtype` reflexive, transitive, decidable (decidability is used by checked
  delivery only). Target availability is an event field, discharged by the
  finite bridge.
- New `TypedInterceptionExposedSelection.v`: selection naturality, result-only
  exposed selection equals the image of source selection, exposed-arm
  provenance, finite transformation theorem, finite machine instantiation with
  every machine premise discharged.
- New `TypedInterceptionSiteOnlyMachine.v`: TI-N1 replayed in the machine.
- `TypedInterceptionFiniteExtensions.v`: entry-target finality lemmas removed
  (they modelled the rejected bypass); the rest lemma
  `one_symbolic_rest_stub_has_selector_independent_identity` proved only
  `x = x` and is replaced by `rest_instantiations_differ_only_in_selector`.
- `TypedInterceptionFiniteMachineBridge.v`: `RekeyShape` bridge replaced by
  `finite_mapped_arm_to_machine_shape` (`MappedArmShape`, FA and FR).
- Comment/terminology updates in Rekey, TransformedStack,
  ResultRepresentation, LiveProceed; status headers point here.

## New theorems

`TypedInterceptionMachine.v`:
`fixed_machine_preservation`, `fixed_machine_progress`,
`fixed_machine_multi_step_preservation`, `fixed_machine_safety`,
`fixed_machine_strongly_normalizing`, `fixed_machine_terminates`,
`delivered_result_within_site_and_arm`,
`boundary_rejection_is_checked_and_within_arm`,
`proven_event_never_boundary_rejected`, `proven_event_delivers_within_arm`,
`identity_program_typing`, `identity_program_well_typed_plain`,
`mapped_identity_requires_inclusion`, `identity_handler_transparent`,
`identity_handler_transparent_proven`,
`mapped_event_handler_bound_is_mapped_source`.

`TypedInterceptionExposedSelection.v`:
`select_arms_natural`,
`result_only_exposed_selection_is_mapped_source_selection`,
`result_only_exposed_winner_has_mapped_result`,
`exposed_selected_arm_has_source`, `finite_transformation_theorem`,
`finite_plain_event_delivers_within_arm`,
`finite_mapped_event_delivers_within_arm`, `finite_mapped_event_bound`,
`finite_identity_handler_transparent`.

`TypedInterceptionSiteOnlyMachine.v`:
`site_only_handler_bound_breaks_proven_delivery`,
`site_only_bound_violates_proven_event_invariant`.

## Premise inventory (Section hypotheses discharged into statements)

| File / Section | Premises |
|---|---|
| Machine / FixedSurfaceMachine | `subtype` reflexive, transitive, decidable |
| ExposedSelection / SelectionNaturality | arm map preserves admission and domain order (discharged for FA = id) |
| ExposedSelection / FiniteMediation | `finite_types_validb g = true` |
| Characterization / JoinBoundary | `sub` reflexive, transitive; `join` is a finite least upper bound |
| Characterization / SemanticWitness | `sub` sound for `denotes` |
| Characterization / IndexPrecision | `sub` transitive |
| Seed | `subtype` transitive |

No `Axiom`, `Parameter`, `Admitted`, `admit`, `Abort`, or top-level
`Variable`/`Hypothesis` in any audited library. `final_direct_progress` and
`target_final_dec` no longer exist.

## Mutation controls (`mutation-controls.log`)

Each mutation edits a scratch copy of `TypedInterceptionMachine.v` and must
fail to compile.

| ID | Mutation | Fails at |
|---|---|---|
| M1 | proven-delivery step without the `ProvenSite` premise (checked sites delivered unchecked) | `fixed_machine_preservation` |
| M2 | handler return bounded by FR(Site.Result) instead of ExposedArm.Result (site-only rule) | `fixed_machine_preservation` |
| M3 | continuation result typed at ExposedArm.Result instead of Source.Result | `fixed_machine_preservation` |
| M4 | proven-site field weakened to `True` | `plain_event` (structural: constructors no longer typecheck) |
| A1 | `Axiom bogus : False.` appended to a library | `audit_p3.py`: "AUDIT FAIL: 1 escape(s)" |

## Exclusions

No production, Python model, trace, mutation-suite or benchmark evidence was
acquired. The Python reference model (`model/interception_machine.py`) and
the v2 trace oracle still encode final bypass and Rekey; they disagree with
the ratified semantics and with this formal model until updated. Production
code changed in `70371773a` (proxy synthesis and interception VM paths); it
was not re-audited, so every production row in the claim ledger predates that
commit.

Later runs (the exclusions above describe this run only): the Python model and
trace oracle were realigned with the ratified semantics in
[`2026-11-18-p3-model`](../2026-11-18-p3-model/README.md), and the production
path was re-audited at `70371773a` in
[`2026-11-19-p3-production-audit`](../2026-11-19-p3-production-audit/README.md).
