# L3 plan: portable checked-body fingerprints

Companion to [`fingerprint-raw-id-ledger.md`](fingerprint-raw-id-ledger.md) (item L3).
Status: **plan, then sliced implementation**. Each slice lands as its own commit.

## Problem, restated

`checked_static_body_product_fingerprint` hashes `format!("{body:?}")`. The
body (`CheckedStaticBody`, `QueryKind::CheckedStaticBody`, `OpenWorld`, so it is
persisted) holds about twenty fields. Twelve are checker index types that
embed `TypeId`, `TypeParameterId`, `KindId` or `StaticDomainId`: arena slots
that are meaningful only in the store that allocated them.

The ledger called this "a structural walk with `StaticSemanticFingerprinter`".
That is wrong for most of the body: the fingerprinter only knows static values
and residuals. The checker indexes are exactly what
`callable_body_product_fingerprint` already walks, so **the walker is shared**,
and the callable path (also `OpenWorld`, listed under "Not yet audited") has the
same raw-id defects. Fixing it once fixes both.

## Principle

L3 changes *identity encoding*, not *coverage*. Where the current hash covers a
field, the new hash covers it, with arena ids replaced by meaning. Where the
current callable hash deliberately omits a field, the omission stays; gaps found
on the way are recorded below as findings, not silently fixed (a coverage change
alters invalidation behaviour and needs its own review).

Source ranges: the `Debug` form includes them, and the evaluator uses
`CheckedStaticApplication.source_range` for AST continuation lookup. The static
walker therefore keeps hashing ranges wherever `Debug` did. The callable walker
keeps excluding them where it does today.

## Machinery (reuse; do not add a third ontology)

`PortableIdentity` (`conformance_identity.rs`) already digests `ty`,
`type_parameter`, `trait_ref`, `type_term`, `generic_constraint`,
`type_substitution`, `generic_conformance_key`, `requirement_selection`, and
privately `kind`, `static_domain`, `static_argument(s)`, `type_knowledge`.
Slice 0 promotes the private ones to `pub(crate)` and adds the missing leaves:

- `local_type` / `local_constraint` for `LocalType<R, K>` (`Canonical(TypeId)`
  leaves; `Rigid(R)` stays a proof ordinal, as the existing comment says).
- `type_constraint` for `TypeConstraint` (`Equal`/`Subtype`/`HasMember`).
- `static_value_domain` for `StaticValueDomain { Kind, ValueType }`.

New walkers go in `db/analysis_fingerprint.rs`; existing `hash_*` helpers in
`fingerprint.rs` gain an `identity: &PortableIdentity` parameter in place.
`hash_type_knowledge`, `hash_denotation`, `hash_binding_*` have no callers
outside `fingerprint.rs`, so their signatures change freely.

## Inventory of raw carriers

"Callable" = reached from `callable_body_product_fingerprint` today.
"Static" = only in `CheckedStaticBody`.

| Carrier | Raw ids | Where | Slice |
|---|---|---|---|
| `TypeKnowledge` (`ty`) | `TypeId` | expressions, bindings, flow summary, exits, match, incidents | 1 |
| `BindingContract.ty`, `BindingContractSummary.ty` | `TypeId` | bindings, incidents | 2 |
| `BindingConsistency::Refuted{actual,expected}` | `TypeId` | bindings | 2 |
| `SemanticDenotation` (`TypeForm`, `Kind`, `StaticDomain`, `StaticTerm`, `AssociatedValue.owner_form`, `BehavioralFamily.receiver_*`) | `TypeId`, `KindId`, `StaticDomainId` | expressions, bindings | 2 |
| `TraitDispatchSite::Evidenced.exact_target/exact_trait_ref` | `TypeId`, `TraitRef` | expressions | 3 |
| `RequirementSelectionTemplate::DataComponent.specialized_type`, `inherent_specialization_fingerprint` | `TypeId` | expressions, candidates | 3 |
| `TraitEvidencedMemberCandidate.exact_trait_ref` | `TraitRef` | expressions | 3 |
| `ContextualRealization` (`source_type`, `target_type`, `basis_type`, `scalar_type`) | `TypeId` | expressions | 3 |
| `SemanticDependency::{GenericConformance, TraitDispatchBucket}` | `TypeId` inside keys | `analysis.dependencies` | 3 |
| `PatternSpaceSummary::{Opaque, Variant.exact_case}`, `CoverageWitness::Opaque`, `ResolvedVariantCandidate.exact_case` | `TypeId` | match | 4 |
| `BranchProofEnvironment.{bindings, equalities, local_bindings, local_equalities}` | `TypeParameterId`, `TypeId`, `LocalType` | match | 4 |
| `PatternBindingResolution.local_type` | `LocalType` | match, pattern sites | 4 |
| `For/Positional` lanes (`source_type`, `item_type`, `iterator_type`), known-invalid expansions | `TypeId` | callable | 5 |
| `SequenceLiteralResolution` (`result_type`, `element_type`, `extent`, `construction.extent`, `exact_expansions`) | `TypeId` | callable, static | 5 |
| `AssociatedResolutionKind::DataExpansionField.value_type` | `TypeId` | callable | 5 |
| `AssociatedResolution` (all 8 kinds, `owner_form`, `callable_type`, `result_type`, `StaticTerm.term`, `StaticDomain.domain`) | `TypeId`, `StaticDomainId` | **static only** (callable hashes one variant) | 5 |
| `CallableReferenceResolution` (`family_type`, member targets) | `TypeId` | callable | 5 |
| `FlowStateSummary`, `BodyExitFacts`, `NormalReturnFact` | via `TypeKnowledge` | callable | 1 (follows) |
| `CheckedStaticApplication` (`signature`, `Kinded.term`) | `TypeId` | static | 6 |
| `CheckedStaticConstruction.result_type` | `TypeId` | static | 6 |
| `MemberProjection` (`arguments`, `result_domain`) | `TypeId`, `KindId` | static | 6 |
| `StaticIterationLaneResolution.source_type`, `item_domain` | `TypeId` | static | 6 |
| `ProofPredicateResolution.result_type`, `goal` | `TypeId` | static | 6 |
| `CheckedStaticBody.kinded_parameters` | `TypeParameterId` | static | 6 |
| `CheckedStaticBody.result: StaticValueDomain` | `TypeId`, `KindId` | static | 6 |
| `CheckedStaticBody.root` (AST `Debug` without ranges) | none (AST) | static | policy, unchanged |

Stable already and hashed directly: `ExpressionId`, `BindingId`, flow node/edge
ids (body-local source-order ordinals), `CallableId`, `DeclarationId`, `ImplId`,
`VariantId`, `InvocationTargetId`, `SymbolId`, `Selector`, `FieldKey`,
`RigidTypeVariableId`/`RigidScopeId` (proof ordinals).

## Slices

Each slice: change, `cargo check --lib/--tests`, add the shift pair for what it
covers with a negative control, commit.

- **S0 Leaves.** Promote/add `PortableIdentity` leaf digests. No hash change.
- **S1 Knowledge.** `hash_type_knowledge_portable`; thread `identity` through
  flow summary, exit facts, normal-return facts, incidents. Covers every
  `TypeKnowledge` site at once.
- **S2 Bindings and denotation.** `BindingContract`, `BindingConsistency`,
  `SemanticDenotation`.
- **S3 Expression dispatch.** Trait dispatch site/candidates, requirement
  selection, contextual realization, `analysis.dependencies`.
- **S4 Match and patterns.** Generic `hash_*` over `<R,S,K>` gain `identity`;
  proof environments, local types, spaces, witnesses.
- **S5 Iteration, sequences, associated.** Lanes, expansions, sequence literals,
  full `AssociatedResolutionKind` walker, callable references.
  After S5 `callable_body_product_fingerprint` has no raw `TypeId` left.
- **S6 Static body.** `db/analysis_fingerprint.rs::checked_static_body`:
  exhaustive destructuring of `CheckedStaticBody` (no `..`, so a new field is a
  compile error), shared walkers for the checker indexes, static-only walkers
  for applications, constructions, projections, lanes, predicates, parameters,
  result domain. Signature becomes
  `checked_static_body_product_fingerprint(body, store)`. Thread the store into
  `static_definition_product_fingerprint` (3 callers in `db/query.rs`, 2 in
  `tests/.../pack_types.rs`); delete the `Debug` line.
- **S7 Land.** Ledger (L3 fixed; callable-body entry moved out of "not yet
  audited"), regenerate `artifacts/universe.telosc`, cherry-pick.

## Durability guard

`ExpressionAnalysis` and `CheckedStaticBody` are destructured exhaustively in
their walkers. Fields intentionally omitted are bound to `_name` with a one-line
reason, so adding a field fails the build until someone classifies it.

## Tests

- Unit style, no session: hand-built `TypeStore`, `shifted_types(bool)` from
  `tests/semantic/incremental/fingerprints.rs`, a `CallableAnalysis` /
  `CheckedStaticBody` with one id-bearing entry per index.
- Per slice: allocation shift gives equal; changed type gives different;
  negative control (revert the slice's leaf to raw, test must fail).
- Pre-existing `callable_body_product_*` tests use an empty store with raw
  `TypeId(n)`. A dangling id still hashes as `unresolved(id)`, so they stay in
  their current failing/passing state; diff FAILED lists at the base SHA.

## Findings (recorded, not fixed here)

- F1. `callable_body_product_fingerprint` omits `ExpressionAnalysis.call_specialization`,
  `.call`, `.explanation`, `.binding_write`. `call_specialization` is "the
  canonical generic arguments selected for this call site" which lowering must
  not redo; omitting it means a changed specialization can leave the product
  fingerprint equal. Needs a coverage decision.
- F2. `BranchProofEnvironment`-bearing `ResolvedVariantCandidate.case_instantiation`
  is not hashed.
- F3. `hash_debug_without_source_ranges` over AST (`StaticDefinitionBodyRepr`
  arms) is still Debug text; ledger item "needs a policy decision".
- F4. L2 (`hash_canonical_static_program`) is a separate defect in the same
  function chain and needs a `StaticValueStore`; out of scope here.

## Risks

- Invalidation behaviour: every digest changes once. V4 has not shipped, so no
  ABI bump; if anything ships with V4 first, bump to V5.
- `PortableIdentity` caches per `TypeId`; one instance per fingerprint call.
- Cost: `ty()` is memoized; body walks are linear in the analysis size.
