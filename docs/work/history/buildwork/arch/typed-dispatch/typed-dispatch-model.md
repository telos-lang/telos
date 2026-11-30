# Typed Dispatch Model

**Status:** replacement implementation architecture specification  
**Suite:** Telos Typed Dispatch Architecture  
**Semantic authority:** normative architecture; repository-integration notes are explicitly non-normative  
**Repository integration baseline:** `next` at `670be33f2866eb512e8804f2260a2a579b901377` (2026-11-11 audit)  
**Supersedes:** the model, identity, recognition, declared-route, surface, module-function, snapshot-ownership, and related sections of `typed-dispatch-architecture.md`  
**Companion specifications:** `route-composition-and-application.md`, `typed-dispatch-artifacts-and-incrementality.md`, `typed-dispatch-lowering-and-planning.md`, `dispatch-worlds-and-runtime.md`  
**Research rationale:** `research-report-typed-route-sets-and-static-dispatch-planning.md`

This document defines the foundational semantic entities of typed dispatch: their identities, source recognition, route formation, declared route sets, surface representation, module ownership, source-callable/body relationships, and the boundary between semantic identities and executable bindings. It deliberately stops before receiver-relative route composition and call-site application.

The companion specifications consume the contracts defined here. They must not redefine them.

---

## 1. Normative vocabulary

The words **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** have their ordinary specification meanings:

- **MUST / MUST NOT** define semantic or architectural correctness.
- **SHOULD / SHOULD NOT** define the expected implementation unless measured evidence justifies another representation with identical semantics.
- **MAY** marks representation freedom.

Rust structures in this document are illustrative unless a paragraph explicitly calls their fields normative. The architecture fixes semantic identity and ownership, not `Box`, `Arc`, collection type, integer width, or memory layout.

---

## 2. Governing architectural axioms

### TD-MODEL-A1 — One selector entry, zero or more source callables, one or more admitted arms

A selector is one behavior/surface row. Multiple typed callable declarations may contribute to that row. The row remains one selector entry even when several typed arms are admitted.

```text
(owner, side, selector)
        |
        v
DispatchEntryId
        |
        +-- SourceCallableId 0 --\
        +-- SourceCallableId 1 ----> route formation --> RouteArmId ...
        +-- SourceCallableId n --/
```

A route arm is never a selector. An arm has no selector literal, symbol, runtime dictionary key, or independent surface row.

### TD-MODEL-A2 — Source identity, semantic route identity, and executable identity are distinct

The compiler needs to answer three different questions:

1. Which authored declaration/body is this?
2. Which semantic typed route domain is this?
3. Which executable implementation realizes that arm in a particular executable/runtime generation?

No single identifier may answer all three questions.

### TD-MODEL-A3 — Route recognition is structural

Repeated eligible callable declarations with the same exact selector, behavior owner, and dispatch side are route candidates. Typed domains decide admission. There is no `overload` keyword, contextual modifier, marker bit, or equivalent semantic opt-in.

This specification therefore supersedes the older `ROUTE-OVERLOAD-MARK` rule, including the inherited-arm marker case. Inheritance still classifies a declaration against the inherited selector as a whole; the classification is semantic and type-directed rather than syntax-directed.

### TD-MODEL-A4 — Route semantics are type semantics, not body/source-order semantics

Source ranges, source order, formatting, local parameter names, documentation, and method body bytes do not determine route-arm semantic identity.

### TD-MODEL-A5 — One-arm behavior remains ordinary behavior

The semantic model may represent every eligible callable entry uniformly as a declared route set, but an unconditional one-arm selector remains behaviorally and executably ordinary. No route head, argument discriminator, or multi-arm runtime cache is required merely because the semantic model uses route terminology.

### TD-MODEL-A6 — Current compiler authorities are extended, not duplicated

Typed dispatch SHOULD extend existing semantic authorities such as `CallableSignatureTable`, `SurfaceMap`, `ParentMap`, `OrderedMap`, `SurfaceDispatchResolver`, and `SemanticSnapshot`. It MUST NOT introduce a second independent callable-signature database, surface database, or dispatch-resolution authority.

---

## 3. Canonical architecture pipeline

The full suite uses this pipeline and terminology:

```text
SOURCE
------
parsed callable declaration
        |
        v
SourceCallableId
        |
        +-- canonical callable signature
        +-- body/provenance
        |
        v
RouteArmContract
        |
        v
RouteArmId

FORMATION
---------
all eligible source/imported contributions for one DispatchEntryId
        |
        v
DeclaredRouteSet

COMPOSITION                    [companion specification]
-----------
DeclaredRouteSet + inheritance + impl/trait/conditional contributions
        |
        v
EffectiveRouteTemplate
        |
        v
RouteInstantiation

APPLICATION                    [companion specification]
-----------
RouteInstantiation + caller argument region A + one fixed generic G
        |
        v
RouteApplication

LOWERING                       [companion specification]
--------
RouteApplication
        |
        v
DispatchPlanner
        |
        v
ExecutableSemanticPool / executable route metadata

RUNTIME                        [companion specification]
-------
captured immutable DispatchWorld
        |
        v
selector entry -> ordinary method OR runtime route head
        |
        v
exact executable arm binding
```

The boundaries are normative. A later layer may derive a compact representation, but it may not become a second source of semantic truth.

---

## 4. Precise terms

### 4.1 Dispatch entry

A **dispatch entry** is one behavior row keyed by:

```text
(owner, dispatch side, exact selector)
```

It is the identity visible to ordinary selector lookup, surface row uniqueness, module behavior routing, selector-level reflection, and runtime dictionary installation.

### 4.2 Source callable

A **source callable** is one authored or compiler-authored callable declaration/body. Several source callables may contribute arms to one dispatch entry.

A source callable owns source-local semantic facts such as:

- parameter declarations and parameter identities;
- source generic parameter declarations;
- body checking;
- source provenance;
- per-arm attributes;
- implementation kind;
- body/effect/control products;
- native implementation attachment where applicable.

### 4.3 Route domain

A **route domain** is the arm-selection domain after alpha-normalization of the route generic binder. It consists of the complete callable parameter pack that participates in route selection and route relation semantics.

The result type is not part of route-domain identity.

### 4.4 Route arm

A **route arm** is one admitted typed callable contract inside a dispatch entry. It combines:

- the dispatch entry;
- the alpha-normalized binder/domain;
- result contract;
- semantic modifiers that affect route behavior;
- applicability origin/guard metadata where relevant;
- a mapping to the source callable/body that realizes it.

### 4.5 Declared route set

A **declared route set** is the canonical set of route arms directly contributed by one ownership unit before receiver-relative inheritance, conditional specialization, conformance composition, or world/link composition.

### 4.6 Effective route template, route instantiation, route application

These are not formed in this document. Their identities and semantics are defined in `route-composition-and-application.md`.

### 4.7 Executable arm binding

An **executable arm binding** is the executable/runtime realization of one semantic route arm in one executable/runtime generation. It is derived from semantic arm authority and is never the identity of the semantic arm itself.

---

## 5. Identity hierarchy

### TD-ID-ENTRY — Dispatch entry identity

The current repository `CallableId` is structurally an entry identity: owner + selector + side. Typed dispatch makes this concept explicit.

Illustrative shape:

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DispatchEntryId {
    pub owner: CallableOwnerId,
    pub selector: Selector,
    pub side: DispatchSide,
}
```

`DispatchEntryId` is the canonical semantic identity for:

- one declaration-surface callable row;
- one trait/protocol requirement row;
- one conformance-owned callable row before composition;
- one module function behavior entry;
- one route-set key;
- one selector-level reflection entry;
- one runtime selector dictionary entry after relocation.

It deliberately contains no parameter or result type.

### TD-ID-OWNER — Existing callable-owner distinctions are preserved

Typed dispatch MUST preserve the current callable-owner distinctions, including at least:

```text
CallableOwnerId::Declaration
CallableOwnerId::Variant
CallableOwnerId::Conformance
```

A conformance-owned callable is not silently re-owned by its target declaration or trait. Ownership participates in source/provenance and composition rules even when the resulting effective route is later visible through a receiver surface.

### TD-ID-SOURCE — Source callable identity

A source callable needs a per-declaration identity distinct from the dispatch entry.

Illustrative shape:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CallableLocalId(pub u32);

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceCallableId {
    pub entry: DispatchEntryId,
    pub local: CallableLocalId,
}
```

The precise local disambiguator MAY use an existing deterministic member/contribution ordinal. Its required properties are:

1. uniqueness among source callables contributing to one owner/side/selector source contribution set;
2. determinism for one source/artifact generation;
3. sufficient portability to name the source callable in artifacts when needed;
4. no participation in semantic route-domain equality;
5. no participation in canonical arm ordering.

Reordering declarations MAY change `SourceCallableId`; it MUST NOT change `RouteArmId` when the canonical route contracts are otherwise identical.

### TD-ID-SOURCE-PORTABLE — Source identity may be portable without becoming route identity

A source-callable identity is not a stable route-semantic identity, but it MAY and often MUST have a portable artifact representation.

The suite therefore adopts a distinct portable source identity rather than overloading route identity:

```rust
pub struct StableSourceCallableRef {
    pub entry: StableDispatchEntryRef,
    pub local: StableSourceCallableDisambiguator,
}
```

This identity is allowed to change under source reordering. It exists so artifacts can identify:

- a callable body;
- a callable-owned generic parameter;
- source-level definition provenance;
- a detached executable method specification;
- a source-level native anchor;
- body/effect/control query products.

`StableSourceCallableRef` MUST NOT be used as the key for route semantic equality.

### TD-ID-PARAMETER — Callable parameters are source-callable-owned

The current repository keys `CallableParameterId` by `CallableId`. After the identity split, callable parameter identity MUST key the source callable, not the selector entry or route arm.

Illustrative shape:

```rust
pub struct CallableParameterId {
    pub callable: SourceCallableId,
    pub index: u32,
}
```

Parameter names and source ranges remain presentation metadata.

### TD-ID-TYPE-PARAMETER — Source generic ownership and route binder identity are separate

A source generic parameter belongs to its source callable or other existing lexical generic owner. Route comparison, however, uses an alpha-normalized route binder.

The architecture therefore distinguishes:

```text
source generic parameter identity
    !=
route binder position
```

The source identity is required for body checking and artifact provenance. The route binder erases source parameter names and source-callable local identity while preserving semantic bounds and constraints.

### TD-ID-BINDER — Route binder identity

Illustrative process-local representation:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RouteBinderId(pub u32);
```

A binder is interned from a canonical alpha-normalized generic contract. Two source callables whose generic parameters differ only in source names may share an equivalent binder.

For a non-generic arm, the binder is the canonical empty binder.

### TD-ID-DOMAIN — Route domain identity

Illustrative shape:

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RouteDomainId {
    pub binder: RouteBinderId,
    pub parameters: TypeId,
}
```

`parameters` denotes the canonical complete parameter-pack type, including every semantically relevant slot shape described in §8.

### TD-ID-ARM — Route arm identity

Illustrative shape:

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RouteArmId {
    pub entry: DispatchEntryId,
    pub domain: RouteDomainId,
}
```

The result type is deliberately excluded.

Two declarations with equivalent entry, alpha-normalized binder, and parameter pack are duplicate definitions of one arm. Different result types do not make them different arms.

### TD-ID-EXEC — Executable identity is derived

A runtime/executable arm binding MAY have an executable-local identity such as a dense index. That identity is not portable semantic identity.

Normative relation:

```text
RouteArmId
    --relocation/planning/world construction-->
ExecutableArmBinding
```

The reverse mapping MAY exist for reflection/debugging, but runtime executable identity MUST NOT redefine semantic route identity.

---

## 6. Stable identity direction

Portable identity wire details are owned by `typed-dispatch-artifacts-and-incrementality.md`; this document fixes the concepts that must be represented.

The portable hierarchy is:

```text
StableDispatchEntryRef
StableSourceCallableRef
StableRouteArmRef
```

with the following meanings:

| Portable identity | Logical meaning | Expected stability |
|---|---|---|
| `StableDispatchEntryRef` | owner + side + selector entry | stable across body/source-order edits |
| `StableSourceCallableRef` | one authored callable/body | may change under source reorder |
| `StableRouteArmRef` | entry + canonical route domain | stable across body/source-order edits |

The current `StableCallableRef` structurally matches dispatch-entry identity. New route-aware schemas SHOULD introduce explicit new types instead of silently changing the old type's meaning in-place.

---

## 7. Source contribution classification

### TD-FORM-SOURCE-FIRST — Typed route candidates must survive source/interface collection

Route formation cannot occur if an earlier module/interface layer rejects repeated callable selectors indiscriminately.

The source contribution classifier MUST distinguish callable/callable repetition from namespace collision before interface construction rejects duplicates.

For each exact selector within one module ownership context:

| Contributions | Classification |
|---|---|
| eligible callable + eligible callable | callable candidate group; preserve both |
| eligible callable + getter/binding/declaration route | hard behavior namespace collision |
| non-callable + non-callable | existing collision rules |
| invalid callable syntax/signature | existing invalid-function diagnostics |

The classifier MUST preserve source order/provenance for diagnostics without giving source order semantic route meaning.

### TD-FORM-GROUP — Candidate grouping key

The semantic grouping key is exactly:

```text
(owner, dispatch side, exact selector)
```

which is `DispatchEntryId`.

Different labels mean different selectors and therefore different entries. A lint may recommend labels when declarations appear to represent distinct operations, but labels never participate in arm selection because they have already selected a different selector entry.

### TD-FORM-MODULE-VIEWS — Module collection exposes entry and candidate views

The implementation SHOULD expose two conceptual views:

```rust
fn behavior_entries(...) -> Iterator<OneEntryPerSelector>;
fn callable_candidates(entry: &DispatchEntryId) -> Iterator<SourceCallableContribution>;
```

The exact API is non-normative. The required distinction is:

- module linking/namespace routing sees one selector entry;
- semantic route formation sees every eligible source callable contributing to that entry.

### TD-FORM-NO-MARK — No `overload` marker

Parser and AST layers MUST NOT gain an `overload` flag, modifier, contextual keyword, or compatibility marker for route formation.

This applies equally to:

- several arms in one declaration body;
- a subclass declaration that coexists with inherited arms;
- an impl/conformance contribution that extends an entry;
- module functions in one module;
- trait/protocol requirements.

The semantic composition rules decide coexistence and shadowing.

---

## 8. Complete route parameter packs

### TD-DOMAIN-COMPLETE — Arm identity uses the complete selection-relevant parameter pack

A route domain is not merely a vector of positional declared types. Canonical encoding MUST preserve every slot property that changes invocation shape or route comparison.

At minimum the domain representation must account for:

- selector slot order;
- positional versus labeled slots as already fixed by the selector;
- subscript get/set shape;
- explicit setter value lane;
- fixed positional parameter types;
- fixed labeled parameter types;
- rest parameter contract;
- labeled-rest contract;
- receiver-independent method generic binder references;
- receiver-generic type references appearing in parameters;
- canonical tuple/pack/record shapes as represented by the type system.

Selector labels themselves are part of `DispatchEntryId` through `Selector`; they need not be redundantly encoded into a domain if canonical parameter layout already follows the exact selector.

### TD-DOMAIN-REST — Rest slots do not discriminate

For multi-arm entries, rest and labeled-rest slots MUST have equivalent types across arms and MUST NOT be used to distinguish arms. At least one non-rest discriminating slot must differ.

This preserves the ratified `ROUTE-REST-FIXED` semantics.

### TD-DOMAIN-SETTER — Explicit setter value is a normal discriminating slot

An explicit setter may be multi-arm. The assigned value lane participates in the route domain and may discriminate arms.

### TD-DOMAIN-ZERO — Zero-slot selectors cannot be multi-arm

A zero-slot selector has at most one arm. Two declarations with the same zero-slot entry are duplicates/conflicts, not a route set.

### TD-DOMAIN-DEFAULT — Multi-arm parameters have no defaults

A default would need to be materialized before an arm is selected. A multi-arm entry therefore MUST NOT contain parameter defaults.

### TD-DOMAIN-RESULT — Result is excluded from arm identity and selection

The result type is a contract of the arm, but it is not part of `RouteDomainId` or `RouteArmId`. Expected result type MUST NOT distinguish equal parameter domains.

---

## 9. Eligible multi-arm callable kinds

The semantic architecture preserves the ratified route-kind boundary.

| Member kind | Multi-arm? | Architectural note |
|---|---:|---|
| instance method | yes | ordinary entry |
| class-side method | yes | ordinary class-side entry |
| subscript getter/setter | yes | complete pack participates |
| explicit setter | yes | assigned value discriminates |
| module function | yes | only within one module owner |
| trait/protocol requirement | yes | requirement route contract |
| ordinary getter | no | zero-slot |
| component getter/setter | no | component surface law |
| primary constructor | no | constructor identity rules remain separate |
| variant constructor | no | associated/variant constructor identity remains separate |
| `doesNotUnderstand` | no | canonical DNU form remains singular |
| final intrinsic selectors such as `is`, `===`, `Behavior#>>` | no | compiler-owned singular contract |

A new language feature MAY extend this table only through an explicit language-spec amendment. Implementation convenience is not sufficient reason to make another member category multi-arm.

---

## 10. Source callable semantic signatures

### TD-SIG-AUTHORITY — `CallableSignatureTable` remains source-callable signature authority

After identity migration, `CallableSignatureTable` SHOULD continue to own canonical semantic signatures, keyed by `SourceCallableId` rather than selector-entry identity.

It MUST be able to contain multiple signatures whose `entry` is equal.

Conceptually:

```text
CallableSignatureTable
    SourceCallableId A -> signature A
    SourceCallableId B -> signature B

DeclaredRouteSetTable
    DispatchEntryId -> { RouteArmId(A), RouteArmId(B) }
```

The route layer MUST NOT duplicate complete pre-route callable signatures in a separate database merely to group them.

### TD-SIG-COMPLETE — Signature completion precedes route-domain admission

Route formation consumes semantically completed callable signatures. It does not compare raw parser type syntax.

At minimum route formation must have canonical facts for:

- generic binder arity/bounds;
- parameter contracts/types;
- declared result contract;
- visibility/access;
- finality;
- static/const semantics where relevant;
- implementation kind;
- conditional/conformance origin metadata where owned by the contribution.

Body-inferred return facts MUST NOT alter route arm identity. If language rules require a declared result for multi-arm entries, that requirement is checked before route admission.

---

## 11. Alpha-normalized route binders

### TD-BINDER-UNIFORM — One route set has one generic binder shape

Every arm of one multi-arm entry MUST have the same method-generic arity and semantically equivalent bounds, position by position.

Examples of invalid mixed sets include:

```telos
add(_ value: List<Int>) -> A
add<U>(_ value: List<U>) -> B
```

The route layer alpha-normalizes equivalent source binders:

```telos
f<T>(_ x: Box<T>) -> T
f<U>(_ x: Sequence<U>) -> U
```

may share one route binder if their bounds are equivalent and all other route rules hold.

### TD-BINDER-SOURCE-SEPARATE — Binder normalization does not rewrite source ownership

Source callable generic parameter identities remain available for body checking and diagnostics. The route binder is a semantic projection used for arm equality, route relations, route fingerprints, and application.

### TD-BINDER-RIGID — Formation is valid for every instantiation

Route well-formedness treats method binders and receiver type parameters as rigid. A set may not depend on choosing a convenient instantiation to become coherent.

Detailed overlap/rigidity semantics are owned by `route-composition-and-application.md`.

---

## 12. Route-arm formation

### TD-ARM-FORM — Canonical arm formation

For each completed source callable candidate:

1. identify its `DispatchEntryId`;
2. obtain the canonical source-callable signature;
3. project and alpha-normalize its route binder;
4. construct the canonical complete parameter-pack type;
5. intern/identify the resulting `RouteDomainId`;
6. form `RouteArmId(entry, domain)`;
7. reject a duplicate if the same `RouteArmId` already has an explicit declaration in the same contribution ownership context;
8. create the arm contract and map it to its source callable.

Illustrative shape:

```rust
pub struct RouteArm {
    pub id: RouteArmId,
    pub source_callable: SourceCallableId,
    pub signature: Arc<CallableSemanticSignature>,
    pub result: TypeId,
    pub applicability: RouteApplicability,
    pub visibility: MemberVisibility,
    pub finality: RouteArmFinality,
    pub implementation: ImplementationKind,
    pub provenance: RouteArmProvenance,
}
```

Not every field above belongs in arm identity.

### TD-ARM-DUPLICATE — Equal domains are duplicate definitions

If two explicit declarations have equivalent:

```text
entry + alpha-normalized binder + complete parameter pack
```

they are duplicate definitions of one arm.

Different result type, implementation kind, source body, attributes, `const`, or source range does not make a second arm.

### TD-ARM-BODY — One semantic arm has one explicit source implementation per ownership layer

Within one direct declaration/conformance contribution layer, a `RouteArmId` maps to exactly one explicit source callable body, except where an explicit compiler/native sharing mechanism deliberately maps several semantic arms to the same native implementation.

Shared native implementation does not collapse semantic arm identity.

### TD-ARM-PROVENANCE — Provenance is non-identifying

Diagnostics retain:

```rust
pub struct RouteArmProvenance {
    pub module: ModuleId,
    pub callable: SourceCallableId,
    pub declaration_range: SourceRange,
    pub parameter_ranges: Box<[SourceRange]>,
}
```

or equivalent information.

Source provenance MUST NOT enter route-domain equality, canonical arm order, or semantic route fingerprints except in explicitly presentation-sensitive diagnostic products.

---

## 13. Declared route sets

### TD-DECLARED-KEY — Declared route sets are keyed by dispatch entry

```rust
pub struct DeclaredRouteSet {
    pub entry: DispatchEntryId,
    pub binder: RouteBinderId,
    pub arms: Box<[RouteArmId]>,
    pub route_type: TypeId,
    pub contract_fingerprint: RouteContractFingerprint,
}
```

The physical shape is illustrative. The semantic key and contents are normative.

### TD-DECLARED-CANONICAL — Arm order is canonical and source-order independent

Declared route arms MUST be stored or exposed in a deterministic canonical order independent of:

- source spelling;
- source declaration order;
- formatting;
- source-local callable IDs;
- hash-table iteration order.

A canonical order may use stable domain encodings/fingerprints with full-domain tie validation. It MUST NOT use source ordinal as semantic tie-breaker.

### TD-DECLARED-ACCESS — Access is uniform across one route entry

All arms of an admitted set have the same access/visibility contract at the entry level. A surface must not expose only some arms because of access filtering.

Viewer-relative surface rules operate on the whole entry contract.

### TD-DECLARED-FINAL — Finality is entry-uniform

`final` applies to the route entry as a whole. A final entry admits no new arm and no shadowing/replacement arm in a later composition layer.

Per-arm source metadata may record where `final` was written, but the admitted route contract must have a uniform entry-finality fact.

### TD-DECLARED-CONST — `const` remains per arm

`const`/static-evaluation eligibility is not part of arm selection identity and may differ per arm. A const-context send must satisfy the language's requirement over every candidate arm relevant to that call.

### TD-DECLARED-METADATA — Attributes, implementation kind, and holder remain per arm

Route grouping does not erase per-arm reflective metadata or executable provenance.

---

## 14. Route type

### TD-TYPE-INTERSECTION — One entry's type is a callable intersection

A route set has one surface-row type equivalent to the callable intersection of its arms.

For:

```telos
add(_ node: Expr) -> ExprId
add(_ node: Stmt) -> StmtId
```

the entry type is conceptually:

```text
((Expr) -> ExprId) & ((Stmt) -> StmtId)
```

The canonical type-store representation MAY use a dedicated route type node or an existing callable-intersection representation if it can preserve every route invariant and reification contract.

### TD-TYPE-ONE-ARM — One arm projects as an ordinary callable

A one-arm entry is callable in the ordinary sense and should not require a multi-arm wrapper type merely for implementation symmetry.

Multi-arm `CallShape`/ordinary function projections follow the language rules: only projections that are semantically valid are exposed. Route family/function adaptation is not inferred by erasing arm distinctions.

### TD-TYPE-NO-RESULT-IDENTITY — Route equality is not result-directed overload identity

The route type contains results, because they matter to subtyping and caller result computation, but the existence of two different results for equal parameter domains is a duplicate-definition error, not an intersection with two equal-domain branches.

---

## 15. Surface representation

### TD-SURFACE-ROW — One selector maps to one route-aware surface row

The current `MemberSurface` maps:

```text
Selector -> CallableId
Selector -> CallableSignature
```

which assumes one callable per selector. The target model is conceptually:

```rust
pub struct RouteSurfaceEntry {
    pub entry: DispatchEntryId,
    pub route: DeclaredOrEffectiveRouteRef,
    pub route_type: TypeKnowledge,
    pub visibility: MemberVisibility,
    pub finality: EntryFinality,
}
```

and:

```text
Selector -> RouteSurfaceEntry
```

The exact table split is implementation-specific.

### TD-SURFACE-SOURCE — Source callable signatures remain separately indexable

A route-aware surface row does not eliminate the source-callable signature table. Body checking, diagnostics, exact `Method` reflection, native mapping, and artifact body products still need per-source-callable facts.

### TD-SURFACE-LEGACY — Single-callable projections are compatibility-only

A compatibility API that returns one callable for a selector MAY remain temporarily, but it is semantically valid only when the selected route entry has exactly one unconditional arm and the projection is unambiguous.

It MUST NOT silently choose the first arm of a multi-arm entry.

### TD-SURFACE-STORAGE — Reuse frozen/budgeted surface containers

The implementation SHOULD reuse `SurfaceMap` and existing allocation-budgeted frozen map conventions rather than introducing a parallel route-specific map implementation unless profiling demonstrates a concrete deficiency.

---

## 16. Module-function route sets

### TD-MODULE-ENTRY — Module namespace routing remains entry-shaped

A module function route is one module behavior entry identified by module + exact selector. Several source functions may form one semantic route set without producing multiple module namespace routes.

Conceptually:

```text
ModuleWorld:
    module + selector -> Function entry

SemanticWorld:
    StableDispatchEntryRef -> RouteArm records...
```

### TD-MODULE-OWNED — Module route sets do not merge across modules

Imports, re-exports, and route patterns expose or rename an existing module entry. They do not merge arms from different module owners into one route set.

An imported route set remains owned by the defining module.

### TD-MODULE-LINK — Module link records do not identify individual arms

The module linker resolves one exact public selector route to one function entry. Semantic arm identity is resolved through semantic route authority after the entry is known.

Typed arms alone therefore do not require multiplying `ModuleRouteV1`/`LinkedModuleRouteV1` records.

### TD-MODULE-BODY — Detached module-function bodies key source-callable identity

Any lowering/artifact table that currently keys a detached module function body by selector-entry-shaped `CallableId` must migrate to source-callable identity so several same-selector function bodies can coexist.

---

## 17. Trait and protocol requirement entries at the model layer

Traits/protocols may declare multi-arm requirements. This document defines only their formation; satisfaction and conformance composition are defined in `route-composition-and-application.md`.

### TD-TRAIT-FORM — Requirements form route sets by the same entry/domain rules

Repeated eligible trait/protocol requirements with one owner/side/selector form a declared requirement route set.

They use:

- one `DispatchEntryId` for the requirement entry;
- per-requirement source callable identities where source-level declarations need them;
- `RouteArmId` for each semantic requirement arm;
- the same binder/domain canonicalization as ordinary methods.

### TD-TRAIT-NO-SPECIAL-OVERLOAD — Trait requirements are not a second overload mechanism

Trait route formation uses the same route-domain identity, duplicate rules, generic-uniformity rules, and canonical ordering as ordinary route sets.

Conformance satisfaction MUST NOT fall back to one-callable-per-selector matching when the requirement is multi-arm.

---

## 18. Semantic table ownership

The target `SemanticSnapshot` owns or references canonical route products in addition to existing semantic authorities.

Conceptual additions:

```rust
pub struct SemanticSnapshot {
    // existing authorities ...
    pub callable_signatures: Arc<CallableSignatureTable>,
    pub route_binders: Arc<RouteBinderTable>,
    pub route_arms: Arc<RouteArmTable>,
    pub declared_routes: Arc<DeclaredRouteSetTable>,
    // composition/application tables are specified elsewhere
}
```

### TD-STORAGE-REUSE — Reuse parent/frozen semantic storage

`RouteArmTable` and `DeclaredRouteSetTable` SHOULD use repository-standard parent/frozen storage patterns such as `ParentMap`, `SurfaceMap`, `OrderedMap`, and `BudgetedSortedMap` where appropriate.

Illustrative aliases:

```rust
pub type RouteArmTable = ParentMap<RouteArmId, Arc<RouteArm>>;
pub type DeclaredRouteSetTable = ParentMap<DispatchEntryId, Arc<DeclaredRouteSet>>;
```

The aliases are non-normative. The important requirements are:

- immutable parent authority can be shared;
- imported/frozen rows are allocation-budgeted;
- iteration is deterministic where serialization/fingerprints require it;
- canonical identities are not shadowed inconsistently.

### TD-STORAGE-NO-DUP — No parallel signature authority

Route tables may cache compact derived domain information, but the source-callable signature authority remains `CallableSignatureTable`. A route cache must not become an independently mutable signature database.

---

## 19. Reflection identity model

### TD-REFLECT-METHOD — `Method` denotes one arm

An exact reflected `Method` or `DynamicMethod` denotes one executable/semantic arm, not a multi-arm selector family.

Its stable semantic identity is route-arm-based, with source/executable metadata as required by the reflection API.

### TD-REFLECT-FAMILY — Route/family reflection denotes one entry plus its admitted arms

A route-set or method-family reflection object denotes one dispatch entry and a frozen or live view of its applicable arms according to the language's snapshot/live-family rules.

### TD-REFLECT-SELECTOR — Selector-level reflection stays selector-level

`respondsTo`/`understands` answer whether the entry exists/applicability permits it; they do not require a particular argument arm to admit a hypothetical later call.

Argument-specific resolution is a separate operation such as method-table/family resolution.

### TD-REFLECT-NO-DISCOVERY — Reflection does not define route semantics

The compiler/runtime MUST NOT discover semantic arms by enumerating reflection wrappers or heap `Method` objects. Reflection is a projection of canonical route authority.

---

## 20. Exact arm/body mapping

### TD-BODY-MAP — Semantic arm maps to exact source implementation

Every admitted executable arm needs an unambiguous mapping:

```text
RouteArmId
    -> SourceCallableId
    -> body/native implementation products
```

Composition may choose which arm contribution survives/shadows another, but it never recovers a body by selector alone once an entry contains multiple arms.

### TD-BODY-SHARED-NATIVE — Semantic arms may share executable implementation deliberately

If several native arms share one implementation, the mapping may be many-to-one at the executable body level:

```text
RouteArmId A --\
RouteArmId B ----> NativeSurface/primitive implementation
RouteArmId C --/
```

The semantic contracts remain separate and each native arm must satisfy its own declared result and calling contract.

### TD-BODY-EDIT — Body edits do not redefine arm identity

A body-only edit may invalidate:

- body checking;
- effects/control/termination products;
- executable code;
- debug/source metadata;

without changing `RouteArmId` or the route contract if the declared semantic signature is unchanged.

This separation is a required basis for precise incremental compilation.

---

## 21. Current repository integration map

**Status of this section:** non-normative mapping to `next` at `670be33f2866eb512e8804f2260a2a579b901377`. If the repository changes while the architecture remains valid, update this section without changing normative rules above.

| Current location | Current shape | Required migration |
|---|---|---|
| `telos-semantic/src/identity.rs::CallableId` | owner + selector + side | introduce explicit entry identity and per-source-callable identity |
| `CallableParameterId` | keyed by `CallableId` | key by source callable |
| `telos-type-meta/src/identity.rs::StableCallableRef` | stable owner + side + selector | treat as legacy entry-shaped identity; add explicit stable entry/source/arm types |
| `telos-modules/src/interface.rs::ModuleSourceContributionCollection` | exact-selector collisions are globally ambiguous | preserve callable/callable groups; retain hard non-callable collisions |
| `InterfaceBuilder::build` | rejects first collision before semantic analysis | reject only hard collisions at this layer; route duplicates/coherence later |
| `CallableSignatureTable` | keyed by entry-shaped `CallableId` | key source-callable signatures separately from route entry |
| `MemberSurface` | `Selector -> CallableId` and one signature | `Selector -> RouteSurfaceEntry`; keep source signatures separately |
| `build_effective_surface` | reserved selector map rejects callable/callable conflicts | route-aware accumulation is handled in composition spec |
| `SemanticSnapshot` | owns callable signatures/surfaces/dispatch and many canonical products | add route binders/arms/declared sets using existing parent/frozen conventions |
| module world V7/V8 | one function route per public selector | preserve entry shape; no per-arm module route records |
| `ModuleLoweringSemantics::detached_methods` | keyed by `CallableId` | key by source callable identity |

---

## 22. Formation diagnostics

### TD-DIAG-DUPLICATE — Duplicate-arm errors name both declarations

An equal-domain duplicate error should report:

- the selector entry;
- the canonical/equivalent arm domain;
- both source callable locations;
- generic binder equivalence when relevant;
- a note that differing result/metadata does not form a separate arm.

### TD-DIAG-COLLISION — Source namespace collisions remain distinct from route duplicates

Diagnostics must distinguish:

```text
function + function same selector
    -> route candidates; semantic analysis decides later

function + binding/getter same selector
    -> namespace/behavior collision now

function + function equal semantic domain
    -> duplicate arm after signature analysis
```

### TD-DIAG-GENERIC — Generic-uniformity diagnostics compare normalized contracts

When binder arity/bounds differ, diagnostics should show the conflicting normalized generic contracts and both declarations rather than report a generic duplicate-selector error.

### TD-DIAG-SOURCE-ORDER — Diagnostics may mention source order; semantics may not depend on it

Presentation may identify “first declaration” and “conflicting declaration.” This does not authorize source order as a semantic tie-breaker.

---

## 23. Performance and memory requirements at the model layer

### TD-PERF-NO-ARM-HEAP-MANDATE — Semantic identity does not require one heap allocation per identity component

The implementation MAY intern binders/domains and store compact records in frozen tables. `RouteArmId` MAY be a compact interned handle internally if stable equality/fingerprinting preserves the normative identity relation.

### TD-PERF-DENSE-LOCAL — Dense local indices are allowed below semantic boundaries

Once a route set is canonicalized, internal algorithms MAY map its arms to route-local dense indices. Stable `RouteArmId` remains the external semantic identity.

### TD-PERF-SHARE — Canonical binders and parameter-pack types should be shared

Equivalent generic binders and existing canonical `TypeId` products SHOULD be interned/reused rather than copied into every route arm.

### TD-PERF-PARENT — Imported semantic route state should share parent/frozen authorities

A new snapshot SHOULD avoid cloning every imported route record into mutable maps. Existing parent/frozen semantic storage patterns are the preferred baseline.

---

## 24. Model invariants

| ID | Statement |
|---|---|
| `TD-ID-ENTRY` | one `(owner, side, selector)` has one dispatch-entry identity |
| `TD-ID-OWNER` | declaration, variant, and conformance callable owners remain distinct |
| `TD-ID-SOURCE` | each authored callable/body has a per-source-callable identity distinct from the entry |
| `TD-ID-SOURCE-PORTABLE` | source-callable identity may be serialized but never defines route equality |
| `TD-ID-PARAMETER` | parameter identities are source-callable-owned |
| `TD-ID-TYPE-PARAMETER` | source generic identity is separate from alpha-normalized route binder identity |
| `TD-ID-ARM` | arm identity is entry + canonical binder/parameter domain; result is excluded |
| `TD-ID-EXEC` | executable arm identity is derived and world/executable-generation local |
| `TD-FORM-SOURCE-FIRST` | same-selector callable candidates survive source/interface classification |
| `TD-FORM-GROUP` | grouping key is exact dispatch entry |
| `TD-FORM-NO-MARK` | typed routes require no `overload` marker anywhere |
| `TD-DOMAIN-COMPLETE` | arm domains use the complete selection-relevant parameter pack |
| `TD-DOMAIN-REST` | rest lanes do not discriminate multi-arm selection |
| `TD-DOMAIN-ZERO` | zero-slot selectors are never multi-arm |
| `TD-DOMAIN-RESULT` | result type cannot distinguish/select arms |
| `TD-SIG-AUTHORITY` | `CallableSignatureTable` remains source-callable signature authority |
| `TD-BINDER-UNIFORM` | all arms share equivalent route-generic arity/bounds |
| `TD-ARM-DUPLICATE` | equal domains are duplicate definitions, regardless of result/body metadata |
| `TD-DECLARED-CANONICAL` | arm order ignores source order/local IDs |
| `TD-DECLARED-ACCESS` | access is uniform across a route entry |
| `TD-DECLARED-FINAL` | finality is entry-uniform |
| `TD-TYPE-INTERSECTION` | one route entry has one callable-intersection type |
| `TD-SURFACE-ROW` | one selector surface row represents the route entry, not one arbitrary arm |
| `TD-MODULE-ENTRY` | module routing remains one route per selector entry |
| `TD-MODULE-OWNED` | module-function route sets never merge across modules |
| `TD-TRAIT-FORM` | multi-arm trait/protocol requirements use the same route model |
| `TD-STORAGE-NO-DUP` | typed dispatch does not create a parallel callable-signature authority |
| `TD-REFLECT-NO-DISCOVERY` | reflection projects route authority; it does not discover it |
| `TD-BODY-MAP` | exact arm bodies are mapped by arm/source identity, never by selector alone |
| `TD-BODY-EDIT` | body-only edits do not change route arm identity |

---

## 25. Explicitly rejected model architectures

### 25.1 One `CallableId` for entry, body, and arm

Rejected because same-selector arms collide, body products cannot distinguish declarations, and exact arm execution becomes ambiguous.

### 25.2 Source-order overload identity

Rejected because reordering source would change semantic route identity and artifact fingerprints despite identical route contracts.

### 25.3 Result-directed arm identity

Rejected because results never select arms and equal parameter domains are duplicate definitions.

### 25.4 Hidden selector per arm

Rejected because arms are not selectors and must not create dictionary entries, symbols, mangled selector keys, or independently discoverable method names.

### 25.5 Parser-level `overload` marker

Rejected. Route coexistence is a semantic type property. The same rule applies to direct declarations, inherited coexistence, impl contributions, module functions, and trait requirements.

### 25.6 Parallel route signature database

Rejected because it would duplicate `CallableSignatureTable` semantic authority and create source/artifact divergence risk.

### 25.7 Per-arm module routes

Rejected because module namespaces route by selector entry. Arm multiplicity belongs to semantic dispatch, not module path/link routing.

### 25.8 Reflection-driven route discovery

Rejected because runtime/reflection allocation order and wrapper existence are not semantic authority.

---

## 26. Boundary to the composition specification

This document intentionally stops after declared route formation.

The following questions are owned by `route-composition-and-application.md`:

- which inherited arms survive or are shadowed;
- how subclass route sets satisfy superclass route contracts;
- how inherent and conditional impl contributions compose;
- how conformance callables and trait defaults contribute;
- how multi-arm trait requirements are satisfied;
- overlap, disjointness, meet, specificity, and monotonicity;
- final/open/sealed receiver-domain facts;
- route-set subtyping;
- route-wide generic inference;
- call-site coverage and result type;
- `RouteApplication` and runtime residual dispatch.

No implementation should answer those questions inside source grouping or declared-route formation merely because data is already available there.

---

## 27. Repository source references

Repository facts in this document were audited against `next` at `670be33f2866eb512e8804f2260a2a579b901377`, especially:

- `telos-semantic/src/identity.rs`
- `telos-semantic/src/signature.rs`
- `telos-semantic/src/surface.rs`
- `telos-semantic/src/snapshot.rs`
- `telos-semantic/src/impls.rs`
- `telos-modules/src/interface.rs`
- `telos-type-meta/src/identity.rs`
- `telos-compiler-artifact/src/module_world_v7.rs`
- `telos-compiler-artifact/src/module_world_v8.rs`
- `telos-core/src/modules/semantic_lowering.rs`

Language-level route rules were cross-checked against the `route-sets.md` section embedded in `TELOS-NEXT.md`, with `ROUTE-OVERLOAD-MARK` intentionally superseded by `TD-FORM-NO-MARK` as already established by the prior replacement architecture direction.
