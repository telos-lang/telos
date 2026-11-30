# Shared formal workspace

This directory contains the common Coq/Rocq research development.

## Dependency graph

1. `FiniteDispatchCore.v` — shared finite subtype/route/selection kernel.
2. `ExactCallEncoding.v` — structural-to-runtime key encoding layer.
3. `RegionRouteCore.v` — standalone set-theoretic region route core (union/intersection/complement domains over a finite exact-tag universe): decidable subtyping as emptiness, unique least arm under explicit-meet admission, coverage-selection-result, additive publication stability, `Proceed` reselection, checked-boundary delivery. Specified in `docs/spec/lang/dispatch/formal-core.md`.
4. `RegionMachine.v` — small-step machine over `RegionRouteCore.v` regions: proven and checked sends, live route dependencies, publication of any compatible world (arm removal and replacement included; additive publication derived), decidable compatibility, preservation, progress, safety, failure only at a checked boundary.
5. P1 extension: `BehaviorWorldSeed.v`, `SemanticProjection.v`, `MixedWorldMachineOutline.v`, `FirstResults.v`, `AssumptionAudit.v`.
6. P3 abstract/core extension: `TypedInterceptionSeed.v`, `TypedInterceptionNegative.v`, `TypedInterceptionCharacterization.v`, `TypedInterceptionRekey.v`, `TypedInterceptionMachine.v`, `TypedInterceptionSiteOnlyMachine.v`.
7. P3 concrete finite bridge: `TypedInterceptionFiniteBridge.v`, `TypedInterceptionFiniteMachineBridge.v`, `TypedInterceptionFiniteExtensions.v`, `TypedInterceptionExposedSelection.v`.
8. P3 representation/composition/authority layer: `TypedInterceptionResultRepresentation.v`, `TypedInterceptionFiniteStack.v`, `TypedInterceptionTransformedStack.v`, `TypedInterceptionLiveProceed.v`, `TypedInterceptionAuthority.v`.
9. Post-ratification authored extensions: `TypedInterceptionEvidenceRoles.v`, `TypedInterceptionLowerArguments.v`, `TypedInterceptionGenericFamilies.v`, `TypedInterceptionForwardAuthority.v`.

The behavior-world-specific README, historical first-results record, machine obligations, and architect handoff were moved under `research/paper/behavior-world-refinement/infrastructure/formal/`. Their historical status is unchanged.

## Formal boundary

The shared kernel should prove dispatch facts once. The P1 and P3 extensions may import those results but must not exchange desired conclusions as axioms.

For P3, the checked central development remains deliberately smaller than full Telos:

- finite route sets and a finite type universe;
- exact selectors, with symbolic rest represented by an extension lemma;
- already-ground generic descriptors in the central machine;
- fixed-world administrative mediation first;
- live-world escaped `Proceed` only through an explicit dependency on the certified P1 theorem;
- argument mapping represented by exposed/source arm correspondence, with user-defined lowering semantics outside the central soundness theorem.

`TypedInterceptionSeed.v` defines the abstract Site/Arm/Proceed vocabulary and structural refinement lemmas. `TypedInterceptionNegative.v` adds a hand-listed non-join-preserving witness (superseded by the derived witness in `TypedInterceptionCharacterization.v`). `TypedInterceptionRekey.v` makes the result-only MappedArmOf derivation functional (the file name is historical; there is no Rekey lookup). `TypedInterceptionMachine.v` is the fixed-world mediation machine of the ratified dispatch suite: events carry Site, selected ExposedArm and Source keys plus a proven/checked site mode; there is no finality branch; it proves preservation, progress, strong normalization, termination, arm-contract integrity, proven-site no-rejection and identity transparency. `TypedInterceptionSiteOnlyMachine.v` replays TI-N1 in that machine.

`TypedInterceptionFiniteBridge.v` derives Site/Arm construction, least-arm provenance, Proceed parameter/result refinement, mapped caller alternatives, and two-layer result composition from `FiniteDispatchCore`. `TypedInterceptionFiniteMachineBridge.v` converts those facts into the abstract machine vocabulary without defining a second selector. `TypedInterceptionFiniteExtensions.v` adds exact-selector rest instantiation and fixed-G lemmas. `TypedInterceptionExposedSelection.v` proves selection naturality, that result-only exposed selection is the image of source selection, exposed-arm provenance, the finite transformation theorem, and instantiates the machine with every premise discharged.

`TypedInterceptionResultRepresentation.v` separates preservation-safe concrete caller Result packaging from stronger exact/precision representation. `TypedInterceptionFiniteStack.v` generalizes the ordinary same-surface result chain to arbitrary-depth unwind. `TypedInterceptionTransformedStack.v` formalizes staged mapped-stack boundaries. `TypedInterceptionLiveProceed.v` composes a retained source Arm with the P1 publication registry. `TypedInterceptionAuthority.v` gives the checked scoped no-forgery model.

The post-ratification extensions add: evidence-role separation (`TypedInterceptionEvidenceRoles.v`), typed intrinsic pack-shape lowering without an inverse-law claim (`TypedInterceptionLowerArguments.v`), generic instantiation/mapping commutation under explicit pointwise premises (`TypedInterceptionGenericFamilies.v`), and the explicit-forward confused-deputy boundary (`TypedInterceptionForwardAuthority.v`), where `Proceed` may retain hidden-target creator authority but explicit `forward(to:)` requires an `ExplicitTargetGrant` for the named target and never promotes the hidden creator grant. They are registered in `_CoqProject` and `gate-p3.sh` and are **CHECKED_PROOF** as of run `../evidence/runs/2026-11-19-p3-extension-formal/` (scoped models; see that run's README).

The previously certified libraries through `TypedInterceptionAuthority.v`, plus `TypedInterceptionCharacterization.v`, were checked in the 2026-11-18 ratified run with `audit_p3.py` reporting every named theorem closed under the global context. The 2026-11-19 extension run re-checks those libraries and certifies the four extension files: `all` 22/22 compile, 236/236 closed across 20 audited libraries. Reproduce with `formal/gate-p3.sh [core|ext|all]` in the pinned Coq environment.

## Proof hygiene

No paper theorem may be promoted when it depends on `Admitted`, an unreviewed custom axiom, an oracle that states the desired selection/result property, or a production-correspondence assumption disguised as a calculus premise. `Print Assumptions` output belongs with every promoted theorem family.

## Executable counterparts for authored extensions

The Python counterparts for symbolic generic-family coherence, explicit-forward authority, `LowerArguments` pack topology, evidence-role separation, and portable artifact recipes have a bounded exact-source model run at `../evidence/runs/2026-11-19-p3-extension-model/` (37/37 tests passed). The Coq counterparts `TypedInterceptionEvidenceRoles.v`, `TypedInterceptionLowerArguments.v`, `TypedInterceptionGenericFamilies.v` and `TypedInterceptionForwardAuthority.v` are checked separately by run `../evidence/runs/2026-11-19-p3-extension-formal/`.
