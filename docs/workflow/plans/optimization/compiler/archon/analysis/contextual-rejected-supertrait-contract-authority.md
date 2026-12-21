# Contextual rejected supertrait contract observations

2026-12-08. ACQ-031, T0093/T0094. Dirty feat/const-data at 89fa9338f45d5be29527602568db8453853e3abb. [Evidence](../../../../../logs/planning/optimization/compiler/archon/evidence/acq-031-20261208/). Scope: existing trait surfaces consulted by ordinary contextual proof evaluation, not complete witness applicability or persistence certification.

## Reproduced defect and authority

`generic_evidence.rs::evaluate_conformance_goal` checks exact membership and then target-wide candidate heads. Each head's instantiated supertrait closure can reject implication before any nested proposition is attempted. ACQ-029 goal-owner catalogs and ACQ-030 discovery fingerprints do not see edits to an existing child contract in a third module. `traits.rs::instantiated_supertrait_closure` recursively reads existing surfaces, substitutes generic parameters and traverses direct supertrait applications; `db/fingerprint.rs::hash_trait_surface` already hashes direct and transitive supertrait edges and generic contracts. `db/query.rs::query_bootstrap_trait_surface` already owns this product; no new root or hash is needed.

Three-revision fixture keeps the same `impl Child for Subject` and adds/removes `Child |= Gate` at stable offsets. Gate, Subject, Child, Tagged provider and consumer are separate modules. The guarded `Tagged` route requires Gate. Baseline with edge assertion fails at revision 1 (index 0); temporarily skipping only the assertion exposes actual stale dispatch at revision 2 (index 1): retained 0, independent cold 1. Both raw failures are preserved. Candidate records the child surface; all three revisions agree with cold diagnostics/dispatch, preserve exact and wide membership and the two original catalog fingerprints, and advance affected body revision on contract changes. 23/23 focused incremental integration tests pass.

## Bounded implementation

`instantiated_supertrait_closure_observed` threads an optional deduplicated set of existing declaration identities through the same traversal. Original pure API delegates with None. The lexical-assumption branch records its existing surface before reading the generic contract, and the two implication branches observe closure traversal. `ContextualProofReads::trait_surfaces` is moved with the existing contextual read frontier and converted by `CheckingContext::record_contextual_dispatch_catalog_reads` into normal `SemanticDependency::TraitSurface` dependencies before borrowing the extra observations map. Existing publication/replay/tentative machinery handles the query key. No contextual proof product is published, no new wire tag, no persistence policy promotion, and coarse catalogs remain. Missing surfaces, global proof paths, direct resolver recursion and lexical equivalence constraints are outside the patch. First compilation missed the DeclarationId import; corrected before passing tests.

## Bounded remaining proof-read census

| Actual read family / source | Existing authority | Current disposition / certification test |
|---|---|---|
| Ordinary exact selector bucket, trait_dispatch.rs and checker/context.rs | TraitDispatchBucket | ACQ-025 scoped negative/emergence/ambiguity; structural/visibility and associated paths still unverified |
| Guarded selector/side, derived rule table | DerivedDispatchCandidates | ACQ-027/028 live only; certify nested rule reads (rule may not share outer selector) |
| Attempted normalized goals / memo, generic_evidence.rs::prove_conformance_with_context | ConformanceCandidateCatalog | ACQ-029 conservative; absent mutable catalog versus frozen authority unresolved |
| Exact and target-wide collectors, impls.rs | ConformanceDiscovery | ACQ-030 live native; verify combined, enum case, blanket, unclassified, structural and parent/overlay |
| Existing child/intermediate and lexical conformance contract, generic_evidence.rs::evaluate_conformance_goal | TraitSurface | ACQ-031 direct rejected implication test; transitive/generic/lexical, missing and retired products still require regression |
| Single exact head, plans.get before completeness and constraints | ConformanceDispatch; EffectiveWitnessRoute | Existing plan fingerprint includes completeness, requirements, associated plan, generic signature; selected dependency is insufficient for rejected head; distinguish absence, incomplete and provisional before observing |
| Exact resolver, impls.rs::resolve_conformance_evidence_with_surfaces | TraitSurface, ConformanceDispatch, EffectiveWitnessRoute | Repeated recursive exact/wide lookups, parent projection, deferred inherent specialization and source plan reads not all routed through contextual sink; audit before coarse edge removal |
| Rule antecedents and header contract, generic_evidence.rs::evaluate_conformance_goal | ConformanceDispatch(rule), TraitSurface | Recursive attempted goals covered; rejected nested rule and header contract source reads need mutation test |
| Projection normalization, generic_evidence.rs::normalize_term_in_context and guarded/exact header normalization | AssociatedSurface, TypeMemberDeclaration, conformance/witness authority | ProjectionNormalizationContext is constructed independently; trace actual reads, failure and memo cases; do not assume nested proof frontier propagated |
| Lexical equivalence branch, generic_evidence.rs::prove_constraint | Body-local assumptions, TraitSurface | Direct assumed contract read not in ACQ-031; same source identity may not certify all external contracts |
| Subtype branch / value fits / specialization | HierarchyEdge, DeclarationShell, signature products | Audit actual relation read sink and negative/unknown results; keep conservative fallback |
| Structural/Behavioral/Protocol, evaluate_conformance_goal | DataDeclaration, EnumDeclaration, structural classification | Verify exact case, target fallback and negative classification; no blanket certification |
| Memo / cancellation / budget / convergence | Existing proof session, query publication and tentative reads | Contextual set accumulates across candidates; verify memo and failed/parked paths never publish false Ready |

## Finite body-evidence certification backlog

This is a source-backed routing inventory, not a claim of exhaustive path certification. `checker/analysis.rs::SemanticDependency` and `db/query.rs::semantic_dependency_query_key` enumerate existing positive products. T0094 completion requires a per-provider certificate across the following groups; every row needs actual read, owner/key, observed value, negative branch, replay, portability and hostile mutation parity. Do not add a parallel cache for an already-owned root.

| Group | Existing roots / authority to audit | Gate |
|---|---|---|
| Body source and callable input | CallableBody input, callable definition/declared contract, signature, owner generic environment | source/parameter/span identity, source reversion, provisional/final parity |
| Name/module lookup | LinkedName, PublicExport, ResolvedImport, LinkedInterface | shadowing, visibility, missing names, import removal |
| Nominal/field/member access | DeclarationShell, DeclarationSurface, FieldSignature, CallableSignature | absent overload, inherited member, effective signature mutation |
| Type relation / structural forms | HierarchyEdge, DataDeclaration, EnumDeclaration | relation failure, classification and cross-store identity |
| Conformance/dispatch | preceding proof-read census | rejected/competing candidates, absent/missing plan, transitive and generic contracts |
| Associated member/type lookup | AssociatedSurface, TypeMemberDeclaration, TraitSurface | base-name overload and projection negative/currentness |
| Static and module values | StaticDomainCaseCatalog, StaticCaseSignature, StaticDefinition, StaticConstant, ModuleStaticBindingCatalog/Bindings | absent/static initializer change, reflection/case changes |
| Lifecycle/effects/control flow | ConstructorInitialization, callable contracts, body-local analysis | lifecycle, inferred raises/effects, proxy/attribute/native authority and SCC/parked reads |
| Module behavior routes | ModuleBehaviorCatalog, ModuleBehaviorRoute | negative route, competing selector, visibility |
| External authority and persistence | admitted producer/schema, dependency closure, relocated native IDs, live query policy | complete trusted evidence and checked value, malformed/corrupt or incompatible fallback |

Next bounded slice: use `combined_conformance.rs::negative_witness_route_becoming_present_replans_exact_conformance_head` as witness-plan baseline; introduce guarded consumer in a separate module and mutate an inherent witness while keeping head membership stable. Assert direct plan observation, exact/wide fingerprints, incomplete-to-complete-to-incomplete and cold parity. Existing plan fingerprint is suitable for present products, but `ensure_formal_semantic_dependency_current_with_policy` requires a current plan and missing/retired authority has distinct replay behavior; do not blindly use positive ConformanceDispatch for a missing plan. If source catalog already invalidates, report that rather than claiming stale results. Follow with the direct resolver and nested rule/projection read paths. Only then selectively retire coarse catalogs where replacement is complete. A narrow no-open-world body acquisition slice can proceed independently after body-local and signature/name/field/static dependencies are certified; ACQ-023 admission cost and T0095 actual provider avoidance remain separate gates. No task closure or persistent promotion.


## Final structural verification and Ecom smoke (wall time excluded)

23/23 incremental integration; 4/4 generic-conformance unit; 6/6 query-policy; 1/1 artifact-manifest; debug Archon build passed. Four Ecom detailed DEBUG fresh-process commands passed. Independent writable Universe and package state, pre/post binary SHA verified. External IASR probe and other Cargo/Rustc workloads overlapped both benchmark variants (competing-processes.txt); raw timings retained only as functional smoke, not a matched latency qualification.

| Workload | ACQ-030 ms | ACQ-031 ms |
|---|---:|---:|
| cold | 50461.46 | 48812.18 |
| warm | 16376.99 | 13056.11 |

| Counter | Cold pre → post | Warm pre → post |
|---|---:|---:|
| generic_conformance_proof_queries | 2728 → 2728 | 789 → 789 |
| generic_conformance_proof_attempts | 3086 → 3086 | 945 → 945 |
| conformance_bucket_reads | 23148 → 23148 | 9428 → 9428 |
| conformance_contributions_examined | 39516 → 39516 | 13333 → 13333 |
| trait_surfaces_examined | 1797 → 1797 | 76 → 76 |
| callable_body_recomputed | 1181 → 1181 | 362 → 362 |

No separate fingerprint-construction, exclusive read capture or replay measurement for this slice; query lifecycle metrics retained in matched-counter-comparison.json. The regression establishes correctness, not avoided provider execution. No release, feature-off, broad suite, or portable certification. Original Universe preserved; pre-slice debug executable preserved. No commits/pushes or global lifecycle closure.
