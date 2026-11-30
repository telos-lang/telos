# Route Composition and Application

**Status:** replacement implementation architecture specification  
**Suite:** Telos Typed Dispatch Architecture  
**Semantic authority:** normative architecture; repository-integration notes are explicitly non-normative  
**Repository integration baseline:** `next` at `670be33f2866eb512e8804f2260a2a579b901377` (2026-11-11 audit)  
**Consumes:** `typed-dispatch-model.md`  
**Supersedes:** the effective-route, composition, relation, coherence, receiver-domain, route-subtyping, static-application, generic-instantiation, trait/conformance interaction, bilateral semantic boundary, and related sections of the former `typed-dispatch-architecture.md`  
**Companion specifications:** `typed-dispatch-artifacts-and-incrementality.md`, `typed-dispatch-lowering-and-planning.md`, `dispatch-worlds-and-runtime.md`

This document defines how declared route contributions become coherent receiver/module behavior and how a checked call applies that behavior. It is the semantic center of typed dispatch.

It owns:

- route contribution composition;
- inheritance and shadowing;
- inherent and conditional impl contributions;
- trait/protocol requirement route satisfaction;
- trait defaults and conformance-owned routes;
- specificity, overlap, disjointness, meet, and monotonicity;
- receiver-domain closure;
- route-set subtyping;
- family-wide generic instantiation/inference;
- caller coverage and result computation;
- `RouteApplication` and residual runtime dispatch.

It does **not** define artifact wire formats, executable decision graphs, bytecode, or runtime world storage.

---

## 1. Governing axioms

### TD-COMP-A1 — Receiver/world composition precedes argument arm selection

For receiver behavior, the receiver's nominal class locates behavior, the exact receiver specialization determines conditional applicability, and the linked semantic generation determines which global contributions exist. Only after that effective route is fixed do argument types select an arm.

Argument types never search superclass entries independently of the receiver's effective entry.

### TD-COMP-A2 — Route legality uses the canonical type relation

Specificity, overlap, disjointness, meets, result covariance, override compatibility, requirement satisfaction, and route subtyping MUST derive from the canonical Telos type relation and hierarchy/conformance authorities. There is no route-specific ad hoc nominal subtype system.

### TD-COMP-A3 — Unknown is not disjoint

A route pair is disjoint only when disjointness is proven. `Blocked`, unresolved/open evidence, budget exhaustion, cancellation, or internal failure never silently become `Disjoint`.

### TD-COMP-A4 — Coherence is established before executable dispatch

A multi-arm route becomes executable only after the semantic compiler/linker proves that every runtime state admitted by the route has a unique least arm under the language rules.

The VM does not repair ambiguity, choose source-order winners, or retry less-specific arms.

### TD-COMP-A5 — Generic arguments are fixed once before arm selection

For a multi-arm generic route, one generic argument pack `G` is explicit or inferred for the route family. `G` is substituted into every surviving arm before arm selection. No arm is retried with another `G`.

### TD-COMP-A6 — Static types prove and optimize; reified runtime types choose

Caller-static argument types determine coverage, result bounds, generic inference, and optimization opportunities. They do not alter the runtime least-admitting-arm semantics.

### TD-COMP-A7 — Composition, instantiation, and application are separate products

The architecture distinguishes:

```text
EffectiveRouteTemplate
        ↓ exact receiver/applicability specialization
RouteInstantiation
        ↓ caller A + fixed G
RouteApplication
```

The implementation MUST NOT materialize a fully duplicated effective route set for every receiver specialization if a template plus active-arm/evidence specialization represents the same semantics more precisely and compactly.

---

## 2. Inputs from the typed-dispatch model

This specification assumes the identities and products defined in `typed-dispatch-model.md`:

```text
DispatchEntryId
SourceCallableId
RouteBinderId
RouteDomainId
RouteArmId
RouteArm
DeclaredRouteSet
```

It also assumes:

- one selector entry;
- route arms are not selectors;
- source-callable and route-arm identities are distinct;
- trait/protocol requirements may be multi-arm;
- module-function route sets remain module-owned;
- source grouping requires no `overload` marker.

No rule in this document may collapse those identities.

---

## 3. Composition coordinates

A declared route set is ownership-relative. An effective route is behavior-subject-relative.

### TD-COMP-KEY — Effective route keys use behavior coordinates, not one contributing owner

For receiver dispatch, a route may contain arms originating from a superclass, the class body, inherent impls, conformances, defaults, and conditional contributions. Therefore a contributing `DispatchEntryId` cannot by itself identify the effective route.

Illustrative key:

```rust
pub enum EffectiveRouteKey {
    Receiver {
        receiver: DeclarationId,
        side: DispatchSide,
        selector: Selector,
    },
    Module {
        module: ModuleId,
        selector: Selector,
    },
}
```

A trait requirement route remains a declared requirement contract rather than a receiver runtime effective route.

### TD-COMP-ORIGIN — Every effective arm retains contribution origin

Composition records the source of each surviving arm, at least conceptually:

```rust
pub enum RouteContributionOrigin {
    Primary,
    Inherited { from: DeclarationId },
    Inherent { implementation: ImplId },
    ConditionalInherent { implementation: ImplId },
    Conformance { implementation: ImplId },
    TraitDefault { trait_id: DeclarationId },
    CompilerDerived,
}
```

Origin affects precedence, diagnostics, applicability, orphan checks, and executable binding. It does not create a second arm identity when the semantic domain is otherwise identical.

---

## 4. Effective route templates

### TD-COMP-TEMPLATE — EffectiveRouteTemplate is the canonical composed semantic authority before exact receiver applicability

Illustrative shape:

```rust
pub struct EffectiveRouteTemplate {
    pub key: EffectiveRouteKey,
    pub binder: RouteBinderId,
    pub candidates: Box<[EffectiveArmCandidate]>,
    pub route_type: TypeId,
    pub specificity: RouteSpecificitySummary,
    pub coherence: RouteCoherenceCertificate,
    pub contract: RouteContractFingerprint,
}
```

`EffectiveArmCandidate` may include an unconditional arm or a conditional contribution whose guard is retained for receiver specialization.

The template is semantic authority for the composed selector entry. Planner/runtime heads are derived later.

### TD-COMP-TEMPLATE-CANONICAL — Candidate order is canonical

Template candidate order MUST be independent of:

- source order;
- import order;
- hash iteration order;
- source-local callable IDs;
- source ranges;
- process-local pointers;
- process-local runtime class IDs.

Conditional candidates may be grouped for compact evaluation, but canonical identity/fingerprints must reflect their semantic contracts rather than representation order.

### TD-COMP-TEMPLATE-PORTABILITY — No process-local world number in semantic identity

The linked semantic generation determines which contributions are present, but portable template identity/fingerprints use stable semantic contribution identities and dependency fingerprints. A VM `DispatchWorldId` is never embedded into portable semantic identity.

---

## 5. Route instantiation

### TD-INST-EXACT — Exact receiver specialization determines active conditional contributions

A `RouteInstantiation` applies an effective route template to one exact semantic receiver specialization when receiver-sensitive applicability exists.

Illustrative shape:

```rust
pub struct RouteInstantiation {
    pub template: EffectiveRouteTemplateRef,
    pub receiver: ReceiverSpecialization,
    pub active_arms: ArmSet,
    pub receiver_substitution: TypeSubstitution,
    pub applicability_evidence: ApplicabilityEvidence,
    pub instantiated_contract: RouteContractFingerprint,
}
```

For an unconditional non-generic receiver route, instantiation may be a zero-cost/reference-equivalent projection of the template.

### TD-INST-NOMINAL-NOT-ENOUGH — Nominal class alone does not decide conditional behavior

Two values with the same nominal class but different reified receiver type arguments may have different active conditional contributions.

Therefore conditional applicability keys exact receiver specialization, not only `DeclarationId`/runtime class.

### TD-INST-GUARD — Guards are semantic predicates, not arbitrary user code

Conditional route guards are compiler-owned canonical applicability predicates derived from `where`/conformance evidence. Route selection does not invoke Telos user code to decide a guard.

### TD-INST-ONE-ARM — Conditional one-arm entries still instantiate applicability

A one-arm conditional entry may require a guard/applicability decision even though it requires no multi-arm argument selection head.

---

## 6. Inheritance composition

### TD-INHERIT-START — A subclass starts from the superclass effective entry

For a receiver selector, subclass composition begins with the superclass's effective route template for that selector, after superclass composition has completed.

A subclass declaration is then classified against the inherited entry as a whole. No syntax marker participates.

### TD-INHERIT-SHADOW — Local arms shadow inherited arms whose domains are subtypes of the local domain

For local arm:

```text
P -> R
```

and inherited arm:

```text
Q -> S
```

if:

```text
Q <: P
```

then the local arm shadows the inherited arm. The inherited arm is removed from the resulting effective set, and:

```text
R <: S
```

is required.

For one local arm `P`, define:

```text
Shadow(P) = { Q | Q is inherited and Q <: P }
```

All arms in `Shadow(P)` are removed before final coherence is checked.

### TD-INHERIT-COEXIST — More-specific, disjoint, and unresolved-overlap cases coexist subject to coherence

For local `P -> R` and inherited `Q -> S`:

| Relation | Composition effect |
|---|---|
| `Q <: P` | `P` shadows `Q`; require `R <: S` |
| `P <: Q` strictly | both remain; `P` is more specific |
| proven disjoint | both remain |
| overlapping and unordered | both remain only if resulting set has required explicit meet coverage |
| relation unresolved/budgeted-out | composition/admission fails conservatively |

### TD-INHERIT-REMOVE-FIRST — Shadowed arms leave before coherence is recomputed

A shadowed inherited arm is not considered when checking ambiguity among the resulting subclass arms. Result covariance against every removed arm is still required.

### TD-INHERIT-SET-SUBTYPE — Subclass effective entry must subtype inherited entry

After composition, the resulting subclass route contract MUST be a route subtype of the superclass route contract under §20.

This is the semantic guarantee behind override compatibility.

### TD-INHERIT-FINAL — Final entries cannot be extended or shadowed

If the inherited route entry is final, subclass composition MUST reject any contribution that adds, shadows, replaces, or otherwise changes that entry.

A subclass may establish finality for its resulting entry only according to the language's final-member rules. Finality and class hierarchy closure are separate facts.

### TD-INHERIT-SUPER — `super` selects within the superclass effective route

`super.f(args)` resolves the superclass's effective route for `f` and performs ordinary route application/selection in that set.

There is no “next less-specific arm” operation. Exact arm invocation uses exact method/arm reflection or compiler-owned direct invocation semantics.

---

## 7. Inherent implementation contributions

### TD-IMPL-ARM — Each admitted impl member contributes one arm

An inherent impl member is route-formed by the same domain rules as a primary declaration and contributes an arm to the target selector entry.

Unconditional inherent arms participate in ordinary composition. Conditional inherent arms remain guarded candidates until receiver specialization.

### TD-IMPL-FOREIGN — Foreign inherent extension obeys existing orphan/ownership rules

Typed routes do not create a new extension mechanism. An inherent impl of a foreign receiver remains illegal when existing ownership/orphan rules reject it.

### TD-IMPL-EXPLICIT-PRECEDENCE — Explicit receiver-owned/inherent arms may replace covered trait-provided arms

When an explicit receiver-owned or valid inherent arm covers the same semantic domain as a trait-provided/default arm, the explicit arm has precedence according to the language's member precedence rules.

Precedence is applied per semantic arm/domain, then the resulting route is re-certified.

### TD-IMPL-DUPLICATE — Two explicit declarations of one semantic domain are an error

If class-body and/or inherent impl contributions produce the same `RouteArmId` at one effective receiver layer without a defined shadowing relation from inheritance, composition fails as a duplicate explicit arm.

---

## 8. Conditional inherent contributions

### TD-COND-TEMPLATE — Conditional arms remain in the template with canonical applicability

The nominal effective route template retains conditional candidates together with canonical guard/evidence recipes. It does not eagerly duplicate the entire route for every possible receiver specialization.

### TD-COND-FILTER — Instantiation filters conditional contributions before arm selection

For an exact receiver specialization:

1. evaluate canonical applicability for each conditional contribution;
2. remove inapplicable conditional candidates;
3. retain inherited/unconditional fallbacks;
4. obtain the active arm set;
5. use the active set for route application/runtime selection.

### TD-COND-ABSENT — No applicable contribution may make the entry absent

If all contributions to a selector are conditional and all guards are false for an exact receiver specialization, the entry is absent for that specialization. This is a selector miss and may reach dNU under ordinary dispatch rules.

If at least one candidate entry remains but no arm admits the runtime arguments, that is an argument/type route miss, not a selector miss.

### TD-COND-UNIFORM — Static proof does not force a particular body

A typed send may prove a uniform route contract across a receiver region while runtime exact receiver specialization chooses among conditionally applicable contributions. Static proof authorizes the call; it does not force one body unless the `RouteApplication` proves one arm for all admitted runtime states.

---

## 9. Trait and protocol requirement route contracts

Trait/protocol requirements may be multi-arm. Their satisfaction is route-contract satisfaction, not one-callable-per-selector matching.

### TD-TRAIT-ENTRY — A trait requirement selector denotes one requirement route

Within a trait/protocol surface, all requirement arms for one exact selector form one declared requirement route contract.

The requirement entry may contain one or many arms.

### TD-TRAIT-REQUIREMENT-ID — Distinguish requirement entry from requirement arm

If the current `TraitRequirementId` is selector-entry-shaped, it may remain the requirement-entry identity. If it is currently per-callable, the implementation MUST introduce an explicit requirement-entry identity and a requirement-arm mapping.

Conceptually:

```text
TraitRequirementRouteId
    -> requirement RouteArmId...
```

No implementation may choose an arbitrary requirement arm merely because an old API expects one `TraitRequirementId -> CallableId` pair.

### TD-TRAIT-SATISFY — Requirement route satisfaction is route subtyping

For required route contract `Q` and implementation/witness route contract `P`:

```text
P satisfies Q  iff  P <:route Q
```

using the route-subtyping relation in §20.

This reduces to ordinary callable compatibility for a one-arm requirement and generalizes correctly to multi-arm requirements.

### TD-TRAIT-RESULT — Requirement result compatibility is checked per covered region

An implementation route may use more-specific arms or additional arms. For every static atom of each required arm domain, the least implementation arm covering that atom must return a subtype of the requirement result for that region.

Expected call-site result type is not used to select the implementation arm.

---

## 10. Conformance-owned routes and defaults

### TD-CONF-OWNERSHIP — Conformance callables remain conformance-owned contributions

A conformance callable keeps its `CallableOwnerId::Conformance(ImplId)` source ownership. Requirement satisfaction does not rewrite its source identity to the receiver declaration or trait declaration.

### TD-CONF-ROUTE — Conformance requirement selection becomes route-aware

The current one-callable selection model must generalize conceptually from:

```text
RequirementSelectionTemplate -> CallableId
```

to route-capable selections such as:

```rust
pub enum RequirementSelectionTemplate {
    ConformanceRoute { entry: DispatchEntryId },
    InherentRoute {
        entry: EffectiveRouteKey,
        conditional_impl: Option<ImplId>,
        applicability: Option<InherentImplSpecialization>,
    },
    ConditionalInherent {
        candidate: EffectiveRouteWitness,
        pending: ConformanceCompleteness,
        fallback: Option<Box<RequirementSelectionTemplate>>,
    },
    DataComponent { /* singular synthesized contract */ },
    TraitDefaultRoute { entry: DispatchEntryId },
}
```

The exact enum shape is non-normative. The requirement is that a witness target may denote a route contract and later route application, not only one callable.

### TD-CONF-DEFAULT — Trait defaults contribute route arms

A trait default requirement arm may provide an executable contribution when the conformance does not provide a stronger explicit implementation for that domain.

Default contributions retain trait origin and are merged per arm/domain.

### TD-CONF-DEFAULT-CONFLICT — Unrelated default arms with equal domains require explicit disambiguation

If unrelated trait-provided/default contributions produce the same semantic arm domain for one receiver entry and no precedence relation makes one authoritative, composition fails unless the receiver supplies an explicit arm that resolves the domain according to the language's coherence rule.

### TD-CONF-EXPLICIT — Explicit arms shadow covered trait-provided arms

An explicit class/inherent/conformance arm that covers a trait-provided/default arm may replace it according to existing precedence, subject to result covariance and finality.

### TD-CONF-MULTI-APPLICATION — Separate generic trait applications remain separate evidence/contribution origins

`Tr<A>` and `Tr<B>` are distinct conformances even if they contribute to the same selector entry. Their arms are composed by semantic domain, and any overlap/equality is checked normally.

### TD-CONF-EVIDENCE — Exact conformance evidence remains explicit

A route selection authorized through conformance carries the exact evidence required by existing generic/existential dispatch. Route composition does not infer evidence from the selected method's holder at runtime.

---

## 11. Existential and generic trait dispatch

### TD-TRAIT-EXISTENTIAL — Existential witness slots may target route witnesses

An existential `any Tr` value carries conformance evidence. If a selected trait requirement is multi-arm, the packed witness must provide enough information to resolve the requirement route and select its arm for runtime arguments.

A witness slot cannot be permanently modeled as only one method pointer when the requirement contract is multi-arm.

### TD-TRAIT-GENERIC — Generic bound dispatch retains route contract authority

For a generic direct conformance bound, semantic analysis may retain an assumed requirement route contract plus generic evidence rather than one exact method. Lowering/runtime may specialize to one method only when route application proves that result.

### TD-TRAIT-OVERRIDE — Runtime dynamic witness override resolves an entry, not an arbitrary arm

Where current runtime semantics permit receiver subclasses to override witness behavior dynamically, override lookup resolves the applicable selector entry in the captured world. If that entry is multi-arm, ordinary route selection follows.

It MUST NOT lookup one selector method and treat that method as the final arm without argument selection.

---

## 12. Relation outcome discipline

### TD-REL-AUTHORITY — Route relations adapt the canonical bounded type relation

A route relation module SHOULD compose over `types::relation::check_subtype_bounded` and the canonical type/hierarchy/conformance authorities.

Recommended conceptual operations:

```rust
check_route_pack_subtype_bounded(...)
check_route_pack_overlap_bounded(...)
compute_route_pack_meet_bounded(...)
check_route_result_monotonicity_bounded(...)
check_route_subtyping_bounded(...)
```

The route layer is an adapter/composition layer, not a second type system.

### TD-REL-OUTCOME — Terminal/epistemic states remain visible

Route judgments must preserve bounded relation outcomes. A useful conceptual envelope is:

```rust
pub enum RouteRelationOutcome<T, R> {
    Proven(T),
    Refuted(R),
    Blocked(BlockReason),
    DynamicBoundary(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}
```

Specific route operations may use more precise names such as `Disjoint`, `Overlap`, or `Meet`, but they MUST preserve the epistemic distinction.

### TD-REL-UNKNOWN-NOT-DISJOINT — Failure to prove overlap is not proof of disjointness

Admission MUST fail conservatively when route well-formedness requires a decisive relation and the relation remains blocked/unknown or exhausts its deterministic budget.

### TD-REL-BUDGET — Route admission has deterministic semantic budgets

Route declaration/link/world admission uses fixed semantic relation budgets. The ratified baseline is:

| Budget dimension | Limit |
|---|---:|
| semantic relation/admission steps | 10,000 |
| distinct relation pairs per constituent subtype query | 1,000 |
| SCC/fixed-point iterations per recursive relation round | 100 |
| reified type depth | 128 |

If the canonical repository budget configuration centralizes these values, route admission MUST use that central authority rather than duplicate numeric constants.

Budget exhaustion rejects admission; it is neither `true` nor `false` for subtype/disjointness/coherence.

---

## 13. Specificity

### TD-SPEC-POINTWISE — Arm specificity is pointwise parameter-pack subtyping

For two instantiated arm domains `A` and `B`:

```text
A <=specific B
```

iff every corresponding discriminating/fixed parameter type of `A` is a subtype of the corresponding parameter type of `B`, respecting the complete canonical pack shape.

Rest lanes are equivalent by formation rule and do not discriminate.

### TD-SPEC-EQUIV — Equivalent packs identify one semantic arm domain

If `A <: B` and `B <: A` under equivalent binders, the domains are equivalent for route identity/coherence. Two explicit declarations of that domain are duplicates, not mutually specific alternatives.

### TD-SPEC-GRAPH — Specificity storage is derived and representation-neutral

An effective template may cache a Hasse-like graph, packed pair matrix, or other summary. The semantic relation is normative; the storage shape is not.

For small route sets a packed triangular pair matrix may be more compact/faster than object-heavy edge records. For larger sets a sparse graph may win. The implementation should measure.

---

## 14. Disjointness

### TD-DISJOINT-CONSERVATIVE — Only proven cases are disjoint

Disjointness is conservative. Types not covered by a sound disjointness theorem overlap for admission purposes.

At minimum the route relation preserves the ratified cases:

| Types | Proven disjoint when |
|---|---|
| two nominal classes/data types | neither head can inhabit the other according to hierarchy/stratum rules |
| `Object` vs `Value` strata | tower rules make them disjoint |
| exact variants of one sum | variants differ |
| sealed trait/type vs another type | complete closure proves no overlapping conformer/inhabitant |
| applied related heads | variance-aware argument relation proves disjointness |
| tuples/packs/closed records | shape differs or a required component is disjoint |
| unions | every relevant member pair is disjoint |
| open trait/protocol/callable type/`Any` | never assumed disjoint merely from current observations |

### TD-DISJOINT-OPEN — Absence of known overlap in an open world is not disjointness

“No current conformer/subclass is known” is not proof for an open trait, open hierarchy, or open extension universe.

### TD-DISJOINT-APPLIED — Applied-type overlap follows declared variance

For two related applied types projected to a common head:

- invariant argument positions are disjoint when their arguments are not equivalent;
- covariant positions do not become disjoint merely because arguments differ; their meet uses the argument meet;
- contravariant positions do not become disjoint merely because arguments differ; their meet uses the argument join.

This allows inhabited specializations such as `Option<Never>` to arise as required meet regions when the type's representation permits them.

---

## 15. Meets and overlap

### TD-MEET-PAIR — Unordered overlap requires an explicit meet arm

For two arm domains `A` and `B` that overlap but neither is a subtype of the other, the effective route must contain an arm whose domain is equivalent to their pointwise semantic meet over the callable pack.

That meet arm must itself satisfy all route rules.

### TD-MEET-DIAGONAL — Multi-parameter diagonal overlap follows the same rule

For domains such as:

```text
(A1, B)
(A, B1)
```

with `A1 <: A` and `B1 <: B`, the overlapping region `(A1, B1)` requires an explicit meet arm unless another existing arm is semantically equivalent to that meet.

### TD-MEET-EXPLICIT — Compiler does not synthesize user behavior for a missing meet

The compiler may compute a meet type to explain the error, but it does not invent a method body/arm for that meet region.

### TD-MEET-UNKNOWN — Uncomputable required meets reject admission

If overlap is possible but the relation engine cannot prove ordering, disjointness, or an equivalent explicit meet within the semantic budget, the set is not admitted.

---

## 16. Coherence theorem

### TD-COHERENCE — Every admitted effective route has a unique least arm for every admitted runtime argument state

For every pair of active arms in an effective route, certification establishes enough evidence such that whenever both admit one runtime argument tuple, the admitted set has one least arm under pointwise specificity.

Operationally, every pair must be:

1. ordered; or
2. proven disjoint; or
3. covered by an explicit meet arm whose domain is equivalent to the pair meet.

Together with transitive closure of the same property and duplicate-domain rejection, this ensures a unique least admitted arm.

### TD-COHERENCE-LINK — Coherence is rechecked after composition/linking changes the arm universe

Package-local correctness does not prove final linked correctness if independent packages may contribute arms. The composed linked semantic generation revalidates affected effective routes before they become executable/publishable.

### TD-COHERENCE-ACTIVE — Conditional specialization uses only active arms

A conditional candidate whose guard is false is not an active arm for that receiver specialization. Coherence of a template must still be strong enough that every possible admitted active subset permitted by its guards is well-formed, or the guard relationships themselves must certify mutually exclusive/problem-free subsets.

The implementation MUST NOT rely on a runtime ambiguity check after guards are evaluated.

---

## 17. Result monotonicity

### TD-MONOTONE — More-specific arms return subtypes of less-specific arms

If arm domain `A` is strictly more specific than `B`, with results `RA` and `RB`, then:

```text
RA <: RB
```

must be proven.

This is checked after inheritance/shadowing/composition and is part of the route coherence contract.

### TD-MONOTONE-UNORDERED — Unordered arms need no direct result relation

If two arms are disjoint or overlap only through a separate meet arm, their own results need not be subtypes of one another. Any required relationship is mediated by ordered edges/meet-arm ordering.

### TD-MONOTONE-SHADOW — Shadowing requires covariance against every removed arm

When one local arm shadows multiple inherited arms, its result must be a subtype of every shadowed arm's result contract.

---

## 18. Runtime testability

### TD-TESTABLE-AUTHORITY — Route testability reuses reified type-test semantics

A multi-arm discriminating parameter type is permitted only if runtime selection can apply the canonical Telos reified membership semantics without executing arbitrary user code.

The route layer queries the same type-test/reification authority used by `is` and other runtime membership operations.

### TD-TESTABLE-REJECT — Untestable discriminators reject the multi-arm set

The ratified baseline rejects as a whole discriminating slot type:

- `Dynamic` as an arm parameter discriminator;
- bare `Never`;
- singleton types where runtime membership lacks the required canonical test;
- refinements lacking reified decidable membership.

`Any` is a legal catch-all. `Never` may appear as an applied type argument when the containing applied type remains inhabited/testable.

### TD-TESTABLE-NO-VM-SUBTYPE — VM selection does not implement a second semantic subtype engine

Executable route predicates are lowering products of certified membership tests. Runtime route selection does not call a general compiler relation engine over semantic type graphs.

---

## 19. Coherence certificates

### TD-CERT-SEMANTIC — Coherence evidence is a semantic product

An admitted effective route carries or can deterministically reconstruct evidence for:

- candidate/arm contract fingerprint;
- binder;
- pair ordering/disjoint/meet facts;
- monotonicity facts;
- runtime testability facts;
- guard/applicability relationships required for conditional subsets;
- deterministic relation-policy/budget version;
- dependency fingerprints of type/hierarchy/conformance facts used.

Illustrative shape:

```rust
pub struct RouteCoherenceCertificate {
    pub route: RouteContractFingerprint,
    pub binder: RouteBinderId,
    pub pair_summary: RoutePairEvidence,
    pub monotonicity: RouteMonotonicityEvidence,
    pub testability: RouteTestabilityEvidence,
    pub applicability: RouteApplicabilityEvidence,
    pub relation_policy: RouteRelationPolicyVersion,
}
```

### TD-CERT-COMPACT — Proof summary, not proof trace

A coherence certificate need not persist a full derivation trace. It should retain the compact facts and dependency/version information required to validate or safely reuse the proof.

### TD-CERT-VALUE-EVIDENCE — Semantic result and proof representation are distinguishable

Artifact/incremental architecture may fingerprint the semantic coherence verdict separately from its proof encoding so a compiler proof-representation change does not unnecessarily invalidate semantic dependents.

---

## 20. Route-set subtyping

### TD-SUB-DEFINITION — Route subtype is coverage plus covariant result compatibility

Let implementation/derived route `P` and required/base route `Q` have equivalent generic binder contracts.

`P <:route Q` iff for every arm domain `D -> R` in `Q`:

1. split/project `D` into the same bounded semantic atoms used by route coverage;
2. for every atom, find the unique least covering arm in `P`;
3. require that arm's result to be a subtype of `R` for that atom.

`P` may contain additional arms so long as `P` itself is coherent and the required regions remain covered compatibly.

### TD-SUB-GENERIC — Generic route subtyping uses alpha-equivalent binders

Generic route sets compare under alpha-renamed binders with equal arity and equivalent bounds. Route subtyping does not infer one set's method generic arguments from the other.

### TD-SUB-USES — One route-subtyping implementation serves all semantic consumers

The same semantic relation is used for:

- subclass/override compatibility;
- trait/protocol requirement satisfaction;
- structural protocol/surface entry subtyping;
- proxy/interception contract compatibility;
- artifact/link validation;
- runtime-world static compatibility evidence.

Consumers MUST NOT implement specialized approximations with different acceptance semantics.

### TD-SUB-TAIL — A subtype may add arms

For an already-known route entry, a subtype may have more arms than the supertype contract, provided every required region remains covered with compatible results.

Optionality/presence applies to the whole selector entry, not to individual arms.

---

## 21. Hierarchy closure and receiver domains

### TD-HIER-POLICY — Class hierarchy closure is an explicit semantic fact

Typed-dispatch optimization distinguishes:

```rust
pub enum InheritancePolicy {
    Final,
    Sealed,
    Open,
}
```

or an equivalent canonical hierarchy product.

The source spelling and general class/finality semantics are owned by their language specification. Typed dispatch consumes the fact.

Until a class is proven final/sealed by canonical semantic authority, it is conservatively `Open`. “No subclass currently observed” is never enough.

### TD-HIER-SEPARATE — Hierarchy closure and route-entry finality are independent axes

A final class may still have route contracts affected by globally linked extensions if the language permits such contributions. A final route entry may live on an open class. Optimizations record whichever assumptions they actually need.

### TD-HIER-SEALED — Finite sealed closure is a separate canonical product

A sealed hierarchy product may contain:

```rust
pub struct SealedHierarchyProduct {
    pub root: DeclarationId,
    pub descendants: Box<[DeclarationId]>,
    pub inhabitable_regions: Box<[DeclarationId]>,
    pub fingerprint: HierarchyFingerprint,
}
```

The exact representation is non-normative. It MUST be complete for the semantic generation in which it is used.

### TD-HIER-DOMAIN — Caller receiver domains are proof products

Conceptually:

```rust
pub enum ReceiverDomain {
    Exact { class: DeclarationId },
    Sealed { root: DeclarationId, hierarchy: SealedHierarchyRef },
    Open { root: DeclarationId },
}
```

The planner/runtime consumes these facts. It does not infer closure from the current heap class graph.

---

## 22. Family-wide generic instantiation

Generic route application is intentionally defined at the route family level.

### TD-GENERIC-UNIFORM — All arms share one method-generic binder contract

Formation already rejects mixed arity/bounds. Composition MUST preserve binder equivalence across all surviving/contributed arms of one effective route.

### TD-GENERIC-EXPLICIT — Explicit `G` is fixed immediately

If the call supplies explicit method type arguments, validate them against the route binder/bounds, then substitute that single `G` into every active arm before coverage/selection.

### TD-GENERIC-NO-RESULT — Expected result type never constrains multi-arm `G`

For a multi-arm route, the expected result type may validate the completed call result but MUST NOT contribute constraints to route generic inference.

### TD-GENERIC-NO-ARM-BACKTRACK — No per-arm inference/backtracking

The compiler MUST NOT implement:

```text
infer G for arm 1
if call fails, infer another G for arm 2
...
```

and the runtime MUST NOT retry an arm with another `G`.

### TD-GENERIC-SYNTH — Arguments synthesize before family inference except consensus slots

At a multi-arm send, each argument is synthesized without an expected type unless every active arm agrees on the corresponding parameter type after receiver substitution. A consensus type may be supplied as the expected type for that argument.

An argument expression that cannot synthesize under this rule requires an explicit annotation rather than arm-by-arm contextual typing.

---

## 23. Shared route generic inference

The language requires one inferred `G` across the covering route family. This architecture makes that requirement an explicit semantic query rather than an emergent property of arm checking.

### TD-G-INFER-PRODUCT — Generic inference has an explicit bounded result

Conceptual result:

```rust
pub enum RouteGenericInference {
    Inferred(RouteGenericArguments),
    NotGeneric,
    NoSolution(RouteGenericInferenceFailure),
    Ambiguous(RouteGenericInferenceAmbiguity),
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}
```

A selecting typed call requires `Inferred`/`NotGeneric`. Dynamic dispatch may invoke the same inference semantics at runtime through a compiled recipe where the language permits absent carried `G`.

### TD-G-INFER-INPUTS — Multi-arm inference uses argument-side information only

Inputs are:

- route binder/bounds;
- receiver substitution;
- active route arm parameter domains;
- synthesized caller argument region `A`;
- explicit generic arguments if any.

Expected result type and arm body facts are excluded.

### TD-G-INFER-SEMANTIC — Correctness criterion for inferred `G`

An inferred generic pack `G` is valid iff:

1. `G` satisfies declared route-generic bounds;
2. substituting `G` into every active arm produces a well-formed monomorphic route;
3. every static atom/region of the caller argument pack that must be covered has at least one covering arm under that same `G`;
4. all argument-side generic constraints required by every potentially selected covering arm are satisfied by the same `G`;
5. there is one canonical/principal inference result under the language's ordinary generic inference rules, or all valid solutions are semantically equivalent.

If two static regions would require non-equivalent generic packs, inference fails rather than assigning a `G` per arm/region.

### TD-G-INFER-CONSTRAINTS — Constraint collection is family-wide

A practical solver SHOULD:

1. synthesize argument types/regions without arm-specific expected typing;
2. project receiver substitutions into all arm domains;
3. derive generic constraints from argument-to-parameter positions for all arms that can participate in coverage;
4. solve/normalize candidate binder constraints using the canonical generic inference/type relation;
5. require a single canonical `G` compatible with every covered region;
6. substitute that `G` once;
7. run ordinary route coverage on the monomorphic route.

The implementation MAY use pruning and symbolic constraint intersection. It MUST be observationally equivalent to the correctness criterion above and remain deterministic under canonical arm reordering.

### TD-G-INFER-AGREEMENT — Split-region inference must agree

When static argument splitting produces several regions and their covering arms constrain `G`, all regions must infer/equate to one `G`. Non-equivalent solutions are a compile-time ambiguity/error.

### TD-G-INFER-DYNAMIC — Dynamic route inference uses the same family semantics

When a Dynamic send carries no explicit/fixed type arguments, runtime generic inference uses a compiled family-wide inference recipe over the entire active effective route, then substitutes one `G`, then selects the least admitting arm.

A carried nonempty `G` bypasses inference and is validated/substituted directly.

### TD-G-INFER-BUDGET — Inference is bounded

Family-wide inference participates in semantic/runtime complexity budgets. Budget exhaustion is an explicit failure state and never authorizes arbitrary arm-local guesses.

---

## 24. Static argument regions and atomization

### TD-COVER-A — Caller arguments form a canonical static region `A`

After argument synthesis and receiver substitution, the checker constructs the complete caller-static argument pack/region `A` for the selector slots.

### TD-COVER-ATOM — Coverage semantics use bounded atoms

The ratified coverage semantics split unions and sealed sums into finite atoms, taking the product over discriminating slots. The semantic atom limit remains 64.

Implementations SHOULD construct atoms lazily/shared and MAY prove coverage symbolically without eagerly allocating a Cartesian list, provided they produce exactly the same acceptance/result semantics and enforce the same 64-atom semantic bound.

### TD-COVER-LIMIT — Atom explosion fails predictably

If the semantic split exceeds 64 atoms, typed application fails with the language's annotation/`match` guidance rather than silently widening, guessing, or falling back to dynamic dispatch.

### TD-COVER-DYNAMIC-ARG — Dynamic argument lanes are open runtime regions

A caller argument of static type `Dynamic` does not eliminate arms by static coverage at that lane. All active candidates compatible with the other static lanes remain possible for result/residual computation, and runtime selection performs admission checking.

---

## 25. Coverage theorem

### TD-COVER — Typed selecting application proves coverage

For fixed receiver instantiation and fixed `G`, every static atom of `A` that represents a statically guaranteed call region MUST have a covering arm whose parameter pack is a supertype of that atom.

Where Dynamic lanes deliberately admit runtime uncertainty, the application records that uncertainty explicitly rather than claiming impossible static coverage.

### TD-COVER-LEAST — Each atom has a unique least covering arm

Coherence guarantees that the set of arms covering one atom has one least arm under pointwise specificity.

### TD-COVER-EVIDENCE — Coverage is a semantic proof product

A coverage certificate records or can reconstruct:

- route/template/instantiation contract fingerprint;
- fixed `G`;
- caller argument region fingerprint;
- bounded atom/region decomposition or equivalent proof summary;
- least covering arm/result per region where statically decidable;
- Dynamic/open residual regions;
- dependency/version information for the relations used.

### TD-COVER-NO-CARTESIAN-STORAGE — Coverage need not store the full product explicitly

The semantic definition is finite atom coverage. Physical representation SHOULD exploit symbolic sharing, interval/union structure, decision diagrams, or compact region tries when that reduces memory/compile time without changing semantics.

---

## 26. Caller-visible result type

### TD-RESULT — Static call result is the union of least-covering results

For each static atom/region, take the result type of its least covering arm after receiver and `G` substitution. The caller-visible result type is their canonical union.

Monotonicity makes this sound even when runtime behavior contains a more-specific arm introduced by a subtype or compatible linked extension.

### TD-RESULT-DYNAMIC — Dynamic argument regions contribute all semantically possible candidate results

For an open `Dynamic` lane, the result bound includes the results of all active candidate arms that runtime selection may choose, normalized under ordinary union/type rules.

Runtime entry/result boundary checking for fully Dynamic sends remains governed by the typed-dispatch/Dynamic contract; expected result never selects the arm.

### TD-RESULT-NEVER-SELECT — Expected type may check, never select

After computing the route result, ordinary contextual/result compatibility may validate it against an expected type. That validation cannot change `G`, the covering arm, or runtime arm selection.

---

## 27. Route application product

### TD-APP-PRODUCT — `RouteApplication` is the semantic lowering contract

Illustrative shape:

```rust
pub struct RouteApplication {
    pub key: EffectiveRouteKey,
    pub instantiation: RouteInstantiationRef,
    pub receiver_domain: ReceiverDomain,
    pub caller_arguments: TypeId,
    pub fixed_generics: RouteGenericArguments,
    pub result: TypeId,
    pub coverage: RouteCoverageCertificate,
    pub statically_selected_arm: Option<RouteArmId>,
    pub residual: DispatchResidual,
}
```

The fields are semantic facts; physical storage may intern/share them.

### TD-APP-FIXED-G — `fixed_generics` is final

By the time a typed `RouteApplication` is published, multi-arm generic inference is complete. Lowering/planning is not allowed to infer a different `G`.

### TD-APP-STATIC-ARM — Static arm selection requires uniformity over the entire admitted runtime region

`statically_selected_arm = Some(arm)` only when every runtime receiver/argument state admitted by the checked call and its required world assumptions selects that same arm.

It is insufficient that the current static type's nominal head or one representative atom selects the arm.

### TD-APP-RESIDUAL — Residual contains only genuine runtime uncertainty

The residual may identify:

- remaining receiver regions;
- candidate arm local IDs/semantic IDs;
- discriminating argument slots;
- required conditional applicability tests;
- Dynamic-boundary failure possibilities;
- world/finality assumptions needed for optimization.

It MUST NOT contain unresolved semantic ambiguity in an ordinary admitted route.

---

## 28. Dispatch residual representation

Illustrative semantic shape:

```rust
pub struct DispatchResidual {
    pub receiver_regions: Box<[ReceiverRegion]>,
    pub candidate_arms: ArmSet,
    pub discriminating_slots: DispatchSlotSet,
    pub conditional_guards: Box<[RouteGuardRef]>,
    pub dynamic_failure: Option<DynamicRouteFailureContract>,
}
```

### TD-RESIDUAL-MINIMAL — Residual should be semantically minimal enough to prevent lowering rediscovery

Lowering should not need to rescan all route arms to determine which slots or receiver regions matter. The checker publishes the candidate/residual facts it already proved.

### TD-RESIDUAL-STORAGE — Residual may use dense route-local indices

Within one `RouteApplication`, candidate sets MAY use compact bitsets/u16/u32 route-local arm indices with stable `RouteArmId` retained at semantic/artifact boundaries.

---

## 29. Selecting sends

### TD-SELECTING — A proven multi-arm typed send is a selecting send

The checker proves the route contract, fixes `G`, computes coverage/result, and publishes a `RouteApplication`. Runtime performs only the residual selection that static analysis could not eliminate.

### TD-SELECTING-NO-RECHECK — Runtime does not recheck static route legality

The VM does not redo:

- route coherence;
- static coverage;
- result union computation;
- route-generic type inference for already-fixed typed sends;
- trait requirement satisfaction.

It executes the certified residual plan against reified runtime receiver/argument types.

---

## 30. Dynamic sends and probing

### TD-DYNAMIC-ENTRY — Dynamic entry uses the same effective route

A Dynamic send resolves the same receiver/world effective entry as a typed send on the same exact runtime value.

### TD-DYNAMIC-G — Dynamic generic state is explicit

If the Dynamic message/call carries type arguments, they are fixed `G`. If absent and the destination route is generic, shared family inference in §23 determines one `G` before arm selection.

### TD-DYNAMIC-MISS — Distinguish selector absence from argument non-admission

After conditional filtering:

- if no entry/candidate contribution remains, selector lookup misses and may reach dNU;
- if an entry remains but no arm admits runtime arguments, the send raises the route argument `TypeError` required by the language, except in explicit probe contexts that map this condition to “decline/unsupported.”

### TD-DYNAMIC-NO-FALLTHROUGH — Selected arm behavior does not fall through to a less-specific arm

Once the least admitting arm is selected, an operator/probe `unsupported()` result or other body behavior does not cause dispatch to retry a less-specific arm of the same route set.

---

## 31. Reflection and interception semantic projection

### TD-REFLECT-FIXED-G — Fixed-G reflective resolution substitutes before arm testing

A reflection API resolving a route under explicit type arguments uses the same fixed-`G` instantiation and least-arm semantics.

### TD-REFLECT-DYNAMIC-G — Dynamic reflective resolution shares family inference

If reflective Dynamic resolution permits absent `G`, it uses the same family-wide inference semantics as Dynamic sends rather than a reflection-specific overload algorithm.

### TD-INTERCEPT-A-R — Typed interception preserves caller argument/result contracts

`Message<A, R>` or equivalent interception products preserve the caller's static `A/R`. `A` is proof/boundary information and never selects the runtime arm. A carried `G` fixes route instantiation; absent Dynamic `G` invokes the same shared inference semantics.

### TD-INTERCEPT-TARGET — Forward/proceed starts a target send that reselects in the target world

Interception/proxy forwarding does not pin the source arm as the target arm. Each live target send resolves the target entry and performs ordinary route selection in its captured world unless an exact method/arm handle is explicitly invoked.

---

## 32. Bilateral dispatch boundary

### TD-BILATERAL-ORDINARY — Bilateral candidate entries are ordinary route entries

Bilateral operator orchestration does not create another overload mechanism. Each direct/reflected candidate is an ordinary selector entry with an ordinary route contract.

### TD-BILATERAL-PROBE — Candidate route selection uses ordinary least-arm semantics

For an orientation candidate:

1. resolve its effective route;
2. filter exact receiver applicability;
3. apply fixed/shared generic semantics;
4. select the least admitting arm;
5. if no arm admits in the bilateral probe frame, decline that orientation;
6. if a selected arm returns the explicit unsupported sentinel, decline the orientation as a whole without retrying a less-specific arm.

### TD-BILATERAL-LOWERING — Semantic bilateral plan may contain route applications

The existing bilateral architecture already establishes semantic plans before lowering. Typed routes should enrich those plans with route application/entry semantics rather than make compiler lowering rediscover candidate viability.

---

## 33. Module-function application

### TD-MODULE-COMP — Module functions have no inheritance composition

A module-owned route set composes only contributions owned by that module under its language rules. Imports/re-exports expose the resulting entry but do not merge arms from another module.

### TD-MODULE-APP — Module route application otherwise uses the same arm algebra

Once a module function entry is resolved, generic inference, coverage, least-arm semantics, result computation, Dynamic behavior, and planner lowering use the same route application model.

---

## 34. Reference semantic selector

The planner specification defines the executable correctness oracle, but the semantic selection function is fixed here.

### TD-SELECT-SEMANTICS — Runtime arm choice is least admitting arm after instantiation

Given one captured effective route instantiation, fixed `G`, exact receiver specialization, and reified runtime argument types `V...`:

1. evaluate/consume already-defined applicability for the exact receiver;
2. substitute receiver type arguments and fixed `G` into every active arm domain;
3. retain each arm whose parameter pack admits the corresponding runtime argument types under canonical reified membership;
4. if no arm admits, produce the send-kind-specific argument miss/decline behavior;
5. otherwise choose the unique least arm under pointwise specificity.

Ordinary admitted routes cannot produce runtime ambiguity.

### TD-SELECT-NO-USER-CODE — Selection executes no Telos user code

Membership tests, guard predicates, and route plan nodes are compiler/runtime semantic operations. User-defined conversions, equality, coercions, or arbitrary methods do not run to choose an arm.

### TD-SELECT-NO-CONVERSION — Implicit conversion never admits an arm

An argument reaches an arm only through actual subtype/membership semantics. Conversion APIs such as `convert<T>` or `as` may themselves invoke routes, but conversion is not part of route selection.

---

## 35. Incremental/query boundaries

This document defines semantic dependencies, while persistence policy is owned by the artifact specification.

The natural dependency graph is:

```text
RouteArm contracts
      |
      v
DeclaredRouteSet
      |
      +-- superclass route contract
      +-- inherent contributions
      +-- trait/conformance contributions
      +-- conditional applicability
      +-- hierarchy closure facts
      v
EffectiveRouteTemplate
      |
      v
RouteCoherence
      |
      v
RouteInstantiation(receiver/evidence)
      |
      +-- shared G inference
      +-- caller argument region A
      v
RouteCoverage / Result
      |
      v
RouteApplication
```

A query implementation SHOULD depend on the exact entries/arms/hierarchy facts it reads rather than whole-module catalogs merely used for iteration convenience.

---

## 36. Compile-time scaling requirements

### TD-SCALE-PAIR — Pairwise certification is instrumented and bounded

Naive coherence is `O(n²)` in arm pairs. For realistic small route sets this may be acceptable, but the implementation MUST expose counters for relation pairs/overlap/meet checks so pathological growth is visible.

Recommended counters include:

```text
RouteRelationPairs
RouteOverlapChecks
RouteMeetComputations
RouteCoherencePairs
RouteCoverageRegions
RouteGenericConstraintSets
```

### TD-SCALE-CACHE — Relation results may be memoized under exact semantic keys

Within a semantic query/generation, repeated pack subtype/overlap/meet judgments SHOULD reuse canonical relation caches subject to existing bounded/evictable relation-cache policy.

### TD-SCALE-SYMBOLIC — Coverage should avoid materializing redundant Cartesian products

The 64-atom semantic limit is retained, but implementation may represent product decomposition as a shared DAG/trie and enumerate only distinct semantic regions required for least-covering/result proofs.

### TD-SCALE-TEMPLATE — Receiver specialization should share templates

Conditional generic classes may have many exact `TypeId` specializations. Store one `EffectiveRouteTemplate` plus compact `RouteInstantiation` active-arm/evidence data rather than duplicate every arm/certificate record per specialization when semantics permit sharing.

---

## 37. Diagnostics

### TD-DIAG-PAIR — Coherence errors name the conflicting domains and missing theorem

Diagnostics should distinguish:

- unordered overlap with missing meet arm;
- duplicate equivalent domain;
- monotonicity/result covariance failure;
- untestable discriminator;
- unresolved relation/budget exhaustion;
- generic binder mismatch;
- final-entry extension;
- trait/default equal-domain conflict.

### TD-DIAG-MEET — Missing-meet diagnostics report the computed/approximated meet

When the relation can compute the required meet domain, report it and point to both source arms. For multi-parameter overlap, show the complete pack.

### TD-DIAG-G — Generic-inference errors explain family disagreement

When different static regions imply incompatible `G`, report:

- the route selector;
- the relevant argument regions/arms;
- the conflicting inferred/required generic bindings;
- guidance to provide explicit type arguments or annotations.

Do not report this as an arbitrary “no overload” failure.

### TD-DIAG-LINK — Cross-package/link errors retain both stable origins

If independently compiled contributions become incoherent only after composition, the link/load error names both packages/stable arm origins and the failed route relation.

---

## 38. Current repository integration map

**Status:** non-normative mapping to `next` at the pinned baseline.

| Current authority | Current assumption | Typed-route requirement |
|---|---|---|
| `build_effective_surface` | selector conflict reservation plus one callable | replace callable/callable reservation with arm-aware route accumulator while preserving fields/data components/stored-property/native-anchor side products |
| `SurfaceDispatchResolver` | resolves receiver/selector to callable/surface facts | remain receiver-resolution authority; return route template/instantiation entry rather than assemble arm lists in lowering/runtime |
| conditional inherent products | select one `CallableId` | conditional applicability may activate a route/arm subset |
| `RequirementSelectionTemplate` | `ConformanceCallable`, `InherentCallable`, `TraitDefault` each name one callable | generalize to route-capable selection targets |
| `TraitDispatchSelection` | `callable: Option<CallableId>` plus one signature | carry requirement route/selected route application or exact arm only when semantically proven |
| `dynamic_witness_override` | selector lookup returns one method | route-aware override resolves entry then performs route selection |
| `HierarchyEdgeProduct` | superclass relationship | add/consume separate final/sealed/open policy and sealed closure authority |
| `types::relation::check_subtype_bounded` | canonical bounded subtype relation | reuse as primitive for route relation adapters |
| `SemanticSnapshot` | canonical immutable semantic generation | add effective template, instantiation/evidence, hierarchy-domain, route certificate/application tables as appropriate |

`build_effective_surface` must retain its existing responsibilities beyond callable collision handling, including stored-property relationships, native anchors, conditional members, accepted definition provenance, and diagnostics. Typed-route migration must not drop those side products.

---

## 39. Semantic invariants

| ID | Statement |
|---|---|
| `TD-COMP-A1` | effective receiver/world route is fixed before argument arm selection |
| `TD-COMP-A2` | route legality reuses canonical type relations |
| `TD-COMP-A3` | unknown/budgeted relation is never disjointness |
| `TD-COMP-A4` | ambiguity is rejected before runtime execution |
| `TD-COMP-A5` | one `G` is fixed before selection |
| `TD-COMP-A7` | template, instantiation, and application are distinct semantic products |
| `TD-COMP-KEY` | effective routes key behavior subject/selector, not one contributing owner |
| `TD-INST-EXACT` | conditional applicability keys exact receiver specialization |
| `TD-INHERIT-SHADOW` | local broader/equal domain shadows inherited subtype domains with covariant result |
| `TD-INHERIT-REMOVE-FIRST` | shadowed inherited arms leave before coherence recheck |
| `TD-INHERIT-SET-SUBTYPE` | subclass effective route subtypes superclass route |
| `TD-INHERIT-SUPER` | `super` applies the superclass route; it does not mean next arm |
| `TD-IMPL-ARM` | each impl member contributes one semantic arm |
| `TD-COND-FILTER` | guards filter contributions before argument selection |
| `TD-TRAIT-SATISFY` | implementation route satisfies requirement route iff it is a route subtype |
| `TD-CONF-ROUTE` | conformance witness selection may target routes, not only callables |
| `TD-TRAIT-EXISTENTIAL` | existential witnesses can represent multi-arm requirement routes |
| `TD-REL-OUTCOME` | blocked/dynamic/cancelled/budget/internal outcomes remain visible |
| `TD-SPEC-POINTWISE` | specificity is pointwise pack subtyping |
| `TD-DISJOINT-CONSERVATIVE` | only proven disjointness removes overlap obligations |
| `TD-MEET-PAIR` | unordered overlap requires an explicit meet arm |
| `TD-COHERENCE` | every admitted runtime state has one least arm |
| `TD-MONOTONE` | more-specific arm results subtype less-specific results |
| `TD-TESTABLE-AUTHORITY` | discriminators reuse canonical runtime membership semantics |
| `TD-SUB-DEFINITION` | route subtyping is per-required-region coverage plus result covariance |
| `TD-HIER-POLICY` | final/sealed/open is explicit semantic hierarchy authority |
| `TD-HIER-SEPARATE` | hierarchy closure and route finality are independent |
| `TD-GENERIC-NO-RESULT` | result expectations never infer multi-arm `G` |
| `TD-GENERIC-NO-ARM-BACKTRACK` | no per-arm generic inference/retry |
| `TD-G-INFER-SEMANTIC` | family inference yields one `G` satisfying all covered regions |
| `TD-COVER-LIMIT` | coverage atomization retains the 64-atom semantic limit |
| `TD-RESULT` | static result is union of least-covering arm results |
| `TD-APP-FIXED-G` | `RouteApplication` contains final generic arguments |
| `TD-APP-STATIC-ARM` | direct arm is recorded only when uniform over all admitted runtime states |
| `TD-DYNAMIC-MISS` | selector absence and argument non-admission are distinct |
| `TD-SELECT-NO-CONVERSION` | conversions never choose/admit route arms |

---

## 40. Explicitly rejected semantic architectures

### 40.1 Java/C++-style compile-time overload resolution

Rejected. Static argument types prove coverage and optimize; exact reified runtime argument types choose the arm.

### 40.2 Per-arm generic inference

Rejected. One route-family `G` is fixed once before arm selection.

### 40.3 Expected-result-directed arm selection or generic inference

Rejected. Results validate/describe the call; they never choose the arm or infer multi-arm `G`.

### 40.4 Source-order tie breaking

Rejected. Incoherent unordered overlap is a compile/link error unless an explicit meet arm exists.

### 40.5 Runtime ambiguity repair

Rejected. Ordinary runtime selection only sees admitted coherent routes.

### 40.6 “No current subclass/conformer” as disjointness or sealed closure

Rejected for open domains. Closure requires explicit final/sealed authority.

### 40.7 One-callable trait witness model for multi-arm requirements

Rejected. Requirement satisfaction is route subtyping, and runtime existential/generic witness execution must retain route semantics when needed.

### 40.8 Fully materialized effective set per receiver specialization by default

Rejected as the architectural baseline. Templates plus compact instantiations preserve sharing and make conditional/generic specialization explicit.

### 40.9 VM-side semantic subtype engine

Rejected. Runtime plan predicates are compiled projections of certified membership semantics.

### 40.10 Implicit conversion as route admission

Rejected. Conversion is an explicit operation/API and may itself dispatch; it never participates in route arm choice.

---

## 41. Boundary to artifacts and planning

The following are now semantic facts available to later specifications:

```text
EffectiveRouteTemplate
RouteCoherenceCertificate
RouteInstantiation
ReceiverDomain
RouteGenericInference / fixed G
RouteCoverageCertificate
RouteApplication
DispatchResidual
route-subtyping evidence
trait/conformance route satisfaction evidence
```

`typed-dispatch-artifacts-and-incrementality.md` decides which of these are serialized/reused and how their identities/fingerprints remain source-free.

`typed-dispatch-lowering-and-planning.md` consumes `RouteApplication`/templates to build executable plans and is forbidden from re-solving any semantic question above.

`dispatch-worlds-and-runtime.md` relocates admitted route authority into immutable world entries and executes only certified residual behavior.

---

## 42. Repository and language references

Repository integration was audited against:

- `telos-semantic/src/impls.rs`
- `telos-semantic/src/trait_dispatch.rs`
- `telos-semantic/src/dispatch.rs`
- `telos-semantic/src/types/relation.rs`
- `telos-semantic/src/hierarchy_product.rs`
- `telos-semantic/src/snapshot.rs`
- `telos-core/src/modules/semantic_lowering.rs`
- `telos-core/src/vm/dispatch.rs`

Language semantics were cross-checked against the `route-sets.md` and typed-dispatch material embedded in `TELOS-NEXT.md`, including `ROUTE-RECEIVER-FIRST`, `ROUTE-SPECIFIC`, `ROUTE-UNAMBIGUOUS`, `ROUTE-MONOTONE`, `ROUTE-TESTABLE`, `ROUTE-RIGID`, `ROUTE-INSTANTIATE-FIRST`, `ROUTE-G-NO-RESULT-INFER`, `ROUTE-COVER`, `ROUTE-RESULT`, `ROUTE-INFER-SYNTH`, `ROUTE-IMPL-ARMS`, `ROUTE-SUB`, and the fixed admission budgets. The inherited `ROUTE-OVERLOAD-MARK` syntax requirement remains intentionally superseded by structural route recognition from `typed-dispatch-model.md`.
