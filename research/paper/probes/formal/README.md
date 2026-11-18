# Shared formal workspace

This directory contains the common Coq/Rocq research development.

## Dependency graph

1. `FiniteDispatchCore.v` — shared finite subtype/route/selection kernel.
2. `ExactCallEncoding.v` — structural-to-runtime key encoding layer.
3. `RegionRouteCore.v` — standalone set-theoretic region route core (union/intersection/complement domains over a finite exact-tag universe): decidable subtyping as emptiness, unique least arm under explicit-meet admission, coverage-selection-result, additive publication stability, `Proceed` reselection, checked-boundary delivery. Specified in `docs/formal/typed-dispatch-core.md`.
4. `RegionMachine.v` — small-step machine over `RegionRouteCore.v` regions: proven and checked sends, live route dependencies, publication of any compatible world (arm removal and replacement included; additive publication derived), decidable compatibility, preservation, progress, safety, failure only at a checked boundary.
5. P1 extension: `BehaviorWorldSeed.v`, `SemanticProjection.v`, `MixedWorldMachineOutline.v`, `FirstResults.v`, `AssumptionAudit.v`.
6. P3 abstract/core extension: `TypedInterceptionSeed.v`, `TypedInterceptionNegative.v`, `TypedInterceptionCharacterization.v`, `TypedInterceptionRekey.v`, `TypedInterceptionMachine.v`, `TypedInterceptionSiteOnlyMachine.v`.
7. P3 concrete finite bridge: `TypedInterceptionFiniteBridge.v`, `TypedInterceptionFiniteMachineBridge.v`, `TypedInterceptionFiniteExtensions.v`, `TypedInterceptionExposedSelection.v`.
8. P3 representation/composition/authority layer: `TypedInterceptionResultRepresentation.v`, `TypedInterceptionFiniteStack.v`, `TypedInterceptionTransformedStack.v`, `TypedInterceptionLiveProceed.v`, `TypedInterceptionAuthority.v`.

The behavior-world-specific README, historical first-results record, machine obligations, and architect handoff were moved under `research/paper/behavior-world-refinement/infrastructure/formal/`. Their historical status is unchanged.

## Formal boundary

The shared kernel should prove dispatch facts once. The P1 and P3 extensions may import those results but must not exchange desired conclusions as axioms.

For P3, the initial formal target is deliberately smaller than full Telos:

- result mapping, not argument mapping;
- finite route sets;
- already-ground generic descriptors;
- exact selectors, with rest dispatch as an extension lemma;
- fixed-world core semantics first;
- live-world escaped `Proceed` only through an explicit dependency on the certified P1 theorem.

`TypedInterceptionSeed.v` defines the abstract Site/Arm/Proceed vocabulary and structural refinement lemmas. `TypedInterceptionNegative.v` adds a hand-listed non-join-preserving witness (superseded by the derived witness in `TypedInterceptionCharacterization.v`). `TypedInterceptionRekey.v` makes the result-only MappedArmOf derivation functional (the file name is historical; there is no Rekey lookup). `TypedInterceptionMachine.v` is the fixed-world mediation machine of the ratified dispatch suite: events carry Site, selected ExposedArm and Source keys plus a proven/checked site mode; there is no finality branch; it proves preservation, progress, strong normalization, termination, arm-contract integrity, proven-site no-rejection and identity transparency. `TypedInterceptionSiteOnlyMachine.v` replays TI-N1 in that machine.

`TypedInterceptionFiniteBridge.v` derives Site/Arm construction, least-arm provenance, Proceed parameter/result refinement, mapped caller alternatives, and two-layer result composition from `FiniteDispatchCore`. `TypedInterceptionFiniteMachineBridge.v` converts those facts into the abstract machine vocabulary without defining a second selector. `TypedInterceptionFiniteExtensions.v` adds exact-selector rest instantiation and fixed-G lemmas. `TypedInterceptionExposedSelection.v` proves selection naturality, that result-only exposed selection is the image of source selection, exposed-arm provenance, the finite transformation theorem, and instantiates the machine with every premise discharged.

`TypedInterceptionResultRepresentation.v` separates preservation-safe concrete caller Result packaging from stronger exact/precision representation. `TypedInterceptionFiniteStack.v` generalizes the ordinary same-surface result chain to arbitrary-depth unwind, proving that an innermost result stays within every enclosing Arm and Site. `TypedInterceptionTransformedStack.v` formalizes the staged mapped-stack boundary and now generalizes it to arbitrary depth with one caller-visible result per frame: every child result refines the immediate parent's retained source Arm, while every frame's own result is accepted by that frame's mapped caller contract. Adjacent frame results are deliberately not equated. `TypedInterceptionLiveProceed.v` composes a retained P3 source Arm with the P1 publication registry by turning the Arm contract into a live `CallCert`; accepted later publication must continue satisfying that certificate before a fresh target result is admitted. `TypedInterceptionAuthority.v` gives a deliberately scoped no-forgery model: reflection actions produce descriptive facts and preserve capability possession exactly, while mixed traces prove every final Invocation/Proceed capability was either initially possessed or VM-minted. It does not model unsafe native/debugger authority or a future descriptor-to-capability inverse. All of these, plus `TypedInterceptionCharacterization.v` (TI-N1 Dual witness derived from a monotone F, general TI-N2 finite-join characterization, TI-N3 index precision), now compile under `gate-p3.sh` (`core`: fixed-world central result; `ext`: transformed stacks, live Proceed, authority) with `audit_p3.py` reporting every Theorem/Lemma/Corollary closed under the global context. Section `Hypothesis` premises are allowed only inside Sections and are discharged into statements; see the run record `../evidence/runs/2026-11-18-p3-ratified/` for the premise inventory and mutation controls. Run `formal/gate-p3.sh [core|ext|all]`.

## Proof hygiene

No paper theorem may be promoted when it depends on `Admitted`, an unreviewed custom axiom, an oracle that states the desired selection/result property, or a production-correspondence assumption disguised as a calculus premise. `Print Assumptions` output belongs with every promoted theorem family.
