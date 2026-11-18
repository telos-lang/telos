# Fixed-world mediation semantics

**Status (2026-11-18).** Rewritten for the dispatch suite ratified 2026-11-16. The calculus is stated in [paper.md](paper.md) Section 5 and mechanized in `probes/formal/TypedInterceptionMachine.v` (CHECKED_PROOF, run `probes/evidence/runs/2026-11-18-p3-ratified/`). This file records only what changed from the 14 November machine and why; it does not restate the rules.

## What the machine models

One mediation event: caller key `Site`, selected exposed arm `E`, source arm `A` (`E = A` for plain interception), site mode proven or checked. Control states `Stub`, `Handler`, `Target`, `Returned`, `Delivered`, `Rejected`. Handler instructions `return τ`, `proceed`, `returnLast`.

## Changes from the 14 November machine

| 14 November | Now | Reason |
|---|---|---|
| entry-time target selection classified finality; `STUB-FINAL` bypassed the handler | no finality input; every stub entry runs the handler | FINAL-INHERITANCE-ONLY, PROXY-FINAL-MEDIATED |
| progress assumed `final_direct_progress` for every contract | progress assumes only decidable subtyping | the old premise forced finality to be empty in any nontrivial model |
| mapped handler bound `Rekey<Arm_source,T>.Result` | handler bound is the selected exposed arm `E.Result` | XFORM-NO-REKEY, SOUND-XFORM-EXPOSED-SELECT |
| caller contract a downward-closed acceptance predicate | caller is an ordinary Site on the exposed surface, proven or checked | INT-CHECKED-SITE-RESULT; transformed callers are ordinary sites of the admitted exposed route set |
| `HProceed target` named its target in the program | `proceed` steps to any target a fresh selection may choose; its result is typed at `A.Result` | the VM, not the handler, selects; `proceed() -> Arm::Result` |
| `Done` was terminal and accepted by typing | `Returned` then `Delivered` (unchecked at proven sites) or `Rejected` (checked sites only) | proven sends need no check; checked boundaries test |
| preservation and progress only | plus strong normalization, termination, arm-contract integrity, proven-site no-rejection, identity transparency, continuation-result leakage | TI-P5, TI-P7 |

## Theorem index

`fixed_machine_preservation`, `fixed_machine_progress`, `fixed_machine_multi_step_preservation`, `fixed_machine_safety`, `fixed_machine_strongly_normalizing`, `fixed_machine_terminates`, `delivered_result_within_site_and_arm`, `boundary_rejection_is_checked_and_within_arm`, `proven_event_never_boundary_rejected`, `proven_event_delivers_within_arm`, `identity_program_typing`, `identity_program_well_typed_plain`, `mapped_identity_requires_inclusion`, `identity_handler_transparent`, `identity_handler_transparent_proven`, `mapped_event_handler_bound_is_mapped_source`.

Operational TI-N1 is `TypedInterceptionSiteOnlyMachine.v`; the finite instantiation is `TypedInterceptionExposedSelection.v`.

## Not modelled

Live publication (see `TypedInterceptionLiveProceed.v`), handler-body effects and exceptions, allocation, reflection, and the authority difference between `proceed` and `forward(to:)`.

## Reference model

`probes/model/interception_machine.py` implements the ratified machine (no bypass, exposed-arm bound with `MappedArmOf` source provenance, proven/checked sites, the six control states of `TypedInterceptionMachine.v`). Model evidence: `../probes/evidence/runs/2026-11-18-p3-model/`.
