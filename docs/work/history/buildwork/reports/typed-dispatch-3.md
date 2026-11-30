# Typed dispatch implementation architecture: four-file specification

I inspected the current `next` branch at **`f34c8ca76daceab4d6a0f88a11de8e8015d0eda5`** (`lang014: advance bottom intrinsics and bilateral dispatch`) and traced the semantic identity, surface construction, inherent-impl composition, query/product database, artifact wire/import/export, lowering, bytecode, VM dispatch, runtime class representation, and incremental engine. [Inspected `next` commit](https://github.com/telos-lang/telos/commit/f34c8ca76daceab4d6a0f88a11de8e8015d0eda5?utm_source=chatgpt.com)

The four files should live under:

```text
docs/implementation-spec/typed-dispatch/
    typed-dispatch-architecture.md
    artifacts-and-incrementality.md
    dispatch-planning.md
    runtime-and-worlds.md
```

These should be **implementation architecture specifications**, not milestone plans. They should say what the implementation *is*, what products exist, where authority lives, which Rust structures must represent those products, and which existing symbols are replaced or extended. They should deliberately contain **no P0/P1/... execution sequence, checkpoint ordering, or implementation schedule**.

There is one immediate correction to the current future specification:

> **There is no `overload` keyword. Repeated callable declarations with the same exact selector are automatically recognized as typed route arms.**

The existing `route-sets.md` still contains `ROUTE-OVERLOAD-MARK`; that rule is now architecturally obsolete. The current parser and AST actually make this transition easier: neither `MethodDef` nor the parser's modifier model currently has an `overload` field or keyword. [Current route-set proposal](https://github.com/telos-lang/telos/blob/next/docs/work/history/buildwork/ratified/route-sets.md?utm_source=chatgpt.com) [AST definitions](https://github.com/telos-lang/telos/blob/next/telos-ast/src/ast.rs?utm_source=chatgpt.com) [Parser](https://github.com/telos-lang/telos/blob/next/telos-ast/src/parser.rs?utm_source=chatgpt.com)

The architectural rule should instead be:

```telos
class Builder {
    add(_ node: Expr) -> ExprId { ... }
    add(_ node: Stmt) -> StmtId { ... }
}
```

is recognized directly as:

```text
DispatchEntry
    owner    = Builder
    side     = Instance
    selector = #add(_)

RouteSet
    Expr -> ExprId
    Stmt -> StmtId
```

No declaration needs to announce that it is an overload. The *types are the routes*.

---

# 1. The central architectural finding from the current source

The most consequential current-code issue is not the dispatch algorithm. It is **identity**.

Today `CallableId` is selector-level:

```rust
pub struct CallableId {
    pub owner: CallableOwnerId,
    pub selector: Selector,
    pub side: DispatchSide,
}
```

and `CallableParameterId` is:

```rust
pub struct CallableParameterId {
    pub callable: CallableId,
    pub index: u32,
}
```

So these two declarations:

```telos
add(_ node: Expr) -> ExprId
add(_ node: Stmt) -> StmtId
```

produce the **same `CallableId`** today.

That affects not just lookup. `CallableId` currently keys signatures, source attachments, definitions, body analysis, artifact stable identities, lowering targets, and other products. [`identity.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/identity.rs?utm_source=chatgpt.com)

The stable artifact identity has the same problem:

```rust
pub struct StableCallableRef {
    pub owner: StableCallableOwnerRef,
    pub side: StableDispatchSide,
    pub selector: Box<str>,
}
```

so `.telosc` cannot distinguish those arms either. [`telos-type-meta/src/identity.rs`](https://github.com/telos-lang/telos/blob/next/telos-type-meta/src/identity.rs?utm_source=chatgpt.com)

This means typed routes require an identity-model refactoring **before the architecture can be considered correct**.

The correct split is:

```text
source declaration identity
        │
        ▼
semantic route-arm identity
        │
        └──────┐
               │
selector-level dispatch-entry identity
```

Those are three distinct things.

---

# 2. Cross-file architectural contract

The four specifications should agree on these concepts and never redefine them independently.

```rust
/// One selector entry on one behavioral owner.
///
/// This is the identity of the method-table/surface entry, not of an arm.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DispatchEntryId {
    pub owner: CallableOwnerId,
    pub selector: Selector,
    pub side: DispatchSide,
}

/// A syntactic callable contribution before typed-route admission.
///
/// Needed because two declarations can have the same selector before their
/// semantic parameter packs have been resolved.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceCallableId {
    pub entry: DispatchEntryId,
    pub origin: CallableSourceOrigin,
    pub declaration_key: CallableDeclarationKey,
}

/// Semantic identity of one admitted typed arm.
///
/// The domain, not the result/body/source position, distinguishes an arm.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RouteArmId {
    pub entry: DispatchEntryId,
    pub domain: RouteArmDomainId,
}
```

`RouteArmDomainId` should identify the canonical, alpha-normalized:

```text
generic binder
+
complete parameter pack
```

because the language distinguishes an arm by:

```text
(selector, arm pack)
```

and explicitly rejects two arms with the same pack regardless of their result/body.

The result type is part of the arm **contract**, but not arm identity.

The body is part of the arm **implementation**, but not arm identity.

The source range is provenance only.

This division gives us the core dependency structure:

```text
SourceCallableId
      │
      │ signature analysis
      ▼
RouteArm
      │
      │ grouped by
      ▼
DispatchEntryId
      │
      ▼
DeclaredRouteSet
      │
      │ hierarchy / impl / guards / world
      ▼
EffectiveRouteSet
      │
      │ caller static information
      ▼
RouteApplication
      │
      │ lowering optimization
      ▼
DispatchPlan
      │
      │ relocation
      ▼
RuntimeDispatchPlan
```

That pipeline should be the backbone of all four files.

---

# 3. Why `CallableId` should not simply gain parameter `TypeId`s

It is tempting to change current `CallableId` to:

```rust
pub struct CallableId {
    owner: CallableOwnerId,
    selector: Selector,
    side: DispatchSide,
    parameters: TypeId,
}
```

That would be architecturally wrong.

`CallableId` is created today **before** the canonical semantic signature has necessarily been resolved. `CallableSignatureTable` itself is keyed by `CallableId`, so making `CallableId` depend on its resulting signature creates a cyclic authority:

```text
need CallableId
    → query signature
        → need parameter TypeIds
            → produce new CallableId
```

Current signature authority is explicit in `CallableSignatureTable`, which is a `HashMap<CallableId, CallableSemanticSignature>` and is heavily reused across conformance and dispatch logic. [`signature.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/signature.rs?utm_source=chatgpt.com)

So the clean architecture is:

```text
SourceCallableId   exists before semantic type resolution
RouteArmId         exists after semantic type resolution/admission
DispatchEntryId    exists from owner + selector + side immediately
```

This is one of the most important decisions that `typed-dispatch-architecture.md` should record.

---

# 4. File 1 — `typed-dispatch-architecture.md`

This should be the **root architecture document**.

It owns the semantic object model and compiler boundaries. The other three documents consume its products.

Its opening authority statement should be approximately:

> This document defines the implementation architecture for typed route dispatch. It does not redefine the language's route-set semantics. It maps those semantics onto canonical semantic identities, products, surfaces, receiver-domain facts, and compiler-lowering contracts. Runtime execution, artifact representation, incremental persistence, and dispatch-plan optimization are delegated to the companion specifications.

## 4.1 Required top-level sections

I would specify this file with these sections:

```markdown
# Typed dispatch architecture

## 1. Authority and normative inputs
## 2. Architectural invariants
## 3. Identity model
## 4. Route recognition
## 5. Route-arm semantic model
## 6. Declared route sets
## 7. Effective route sets
## 8. Receiver domains and inheritance policy
## 9. Route coherence and relation authority
## 10. Static route application
## 11. Surface representation
## 12. Conditional and impl-provided arms
## 13. Module-function routes
## 14. Dispatch resolution API
## 15. Semantic snapshot ownership
## 16. Lowering boundary
## 17. Reflection/family/interception projections
## 18. Bilateral dispatch boundary
## 19. Current-source migration contract
## 20. Architectural invariants
```

---

# 5. `typed-dispatch-architecture.md`: no `overload` syntax

This should be one of the first explicit invariants:

### `TD-ROUTE-RECOGNIZED`

Two or more callable declarations contribute to one typed route set when they have the same:

```text
behavior owner
dispatch side
exact Selector
```

Their parameter types distinguish their arms.

No source modifier participates.

```rust
fn dispatch_entry_for(
    owner: CallableOwnerId,
    selector: Selector,
    side: DispatchSide,
) -> DispatchEntryId;
```

The parser never needs:

```rust
overload: bool
```

and semantic analysis must never ask:

```text
did the programmer write overload?
```

Instead it asks:

```text
what relation holds between the new arm domain
and the already effective arm domains?
```

This directly removes the stale `ROUTE-OVERLOAD-MARK` model.

---

# 6. Recognition occurs before duplicate-selector rejection

This is directly grounded in a current source conflict.

`ModuleBehaviorSurface` currently stores:

```rust
by_selector: BTreeMap<Selector, ModuleBehaviorRoute>
```

and `collect_module_behavior` treats two exact selector declarations as a duplicate-selector diagnostic before typed-arm semantics can even see their parameter types. There is already a test where:

```telos
fn parse(_ value: Int)
fn parse(_ value: Text)
```

is considered a duplicate. Under the new architecture, that is exactly the case that becomes a route set. [`module_functions.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/module_functions.rs?utm_source=chatgpt.com)

The architecture must therefore say:

```text
same selector + callable
    ≠ duplicate

same selector + callable
    → accumulate route candidate

same selector + non-callable namespace collision
    → ordinary conflict

same selector + semantically identical arm domain
    → duplicate route-arm error
```

The duplicate decision moves **after semantic signature construction**.

That is a fundamental relocation of responsibility.

---

# 7. Proposed semantic route types

I would place these in a new:

```text
telos-semantic/src/routes.rs
```

rather than overloading `dispatch.rs`.

```rust
#[derive(Clone, Debug)]
pub struct RouteArm {
    pub id: RouteArmId,

    /// Source declaration that supplies this arm's body/provenance.
    pub source: SourceCallableId,

    /// Alpha-normalized generic binder shared/coherent across the set.
    pub binder: CanonicalRouteBinder,

    /// Complete parameter pack in selector slot order.
    pub parameters: TypeId,

    /// Canonical result type after signature validation.
    pub result: TypeId,

    /// Conditional receiver applicability.
    pub applicability: RouteApplicability,

    pub visibility: MemberVisibility,
    pub is_final: bool,

    /// Body/implementation metadata is per arm.
    pub implementation: ImplementationKind,
}
```

with:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RouteApplicability {
    Unconditional,

    Conditional {
        impl_id: ImplId,
        specialization: InherentImplSpecialization,
    },
}
```

The current `InherentImplSpecialization` already carries substantial canonical specialization evidence—`impl_id`, receiver specialization, bindings/environment, conformance provenance—and should be reused rather than inventing a route-specific guard model. [`impls.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/impls.rs?utm_source=chatgpt.com)

---

# 8. Declared versus effective route sets

The architecture should make this distinction explicit.

```rust
#[derive(Clone, Debug)]
pub struct DeclaredRouteSet {
    pub entry: DispatchEntryId,
    pub arms: Box<[RouteArmId]>,
    pub route_type: TypeId,
    pub is_final: bool,
    pub fingerprint: RouteContractFingerprint,
}
```

`DeclaredRouteSet` contains the arms contributed by one semantic ownership unit.

An `EffectiveRouteSet` is receiver-relative:

```rust
#[derive(Clone, Debug)]
pub struct EffectiveRouteSet {
    pub key: EffectiveRouteSetKey,
    pub arms: Box<[RouteArmId]>,
    pub route_type: TypeId,

    pub specificity: RouteSpecificityGraph,
    pub certificate: RouteCoherenceCertificate,

    pub fingerprint: RouteContractFingerprint,
}
```

with:

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectiveRouteSetKey {
    pub receiver: ReceiverSpecialization,
    pub entry: DispatchEntryId,
}
```

The world is **not** embedded directly into portable semantic identity. A world determines which contributions compose into the effective product; the resulting semantic fingerprint identifies the composition.

---

# 9. Route-set ordering must be canonical, never source order

An arm set may be printed in source order for diagnostics, but all semantic products must canonicalize independently of:

- declaration order;
- file order;
- import order;
- `HashMap` iteration order;
- source ranges;
- transient `TypeId` allocation order.

The route product should retain explicit provenance separately if diagnostics need original order.

A good semantic representation is:

```rust
pub struct RouteSpecificityGraph {
    /// Canonical arm order.
    pub arms: Box<[RouteArmId]>,

    /// Immediate `more-specific -> less-specific` edges.
    pub edges: Box<[(u16, u16)]>,
}
```

The graph should preferably store a transitive reduction rather than every pair once the set has been certified.

---

# 10. Inherited routes become marker-free composition

The existing route proposal already has useful semantics for inherited arms; only the `overload` marker should disappear.

For a new local arm \(P \to R\), the effective-set builder computes its relation to every inherited arm \(Q \to S\).

The architecture should preserve the current semantic relationship:

```text
Q <: P
    local P shadows inherited Q
    require R <: S

P <: Q strictly
    P is a more-specific additional arm

P ⟂ Q
    coexist

P overlaps Q but neither orders the other
    coexist only with required meet-arm coherence
```

There is no syntax decision involved.

So `build_effective_surface` should not ask whether a declaration was marked as an overload. It computes the relationship itself.

---

# 11. `build_effective_surface` is the critical aggregation seam

Current `telos-semantic/src/impls.rs::build_effective_surface` takes:

```rust
pub fn build_effective_surface(
    owner: &DeclarationId,
    primary_surface: &DeclarationSurface,
    primary_signatures: &HashMap<CallableId, CallableSemanticSignature>,
    inherent_contributions: &[InherentImplContribution],
    data_info: Option<&DataInfo>,
    associated_surface: Option<&AssociatedSurface>,
) -> EffectiveSurfaceProduct
```

and maintains a selector reservation table through `EffectiveMemberOrigin`.

Today a same-selector inherent callable conflicts with the previous callable, except for existing specialized conditional machinery.

That is precisely where route accumulation should replace callable/callable conflict. [`build_effective_surface` in `impls.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/impls.rs?utm_source=chatgpt.com)

The target architecture should use something like:

```rust
enum EffectiveEntryAccumulator {
    Routes(RouteSetBuilder),

    NonCallable {
        origin: EffectiveMemberOrigin,
    },
}
```

and:

```rust
struct RouteSetBuilder {
    entry: DispatchEntryId,
    primary: Vec<RouteArmId>,
    inherited: Vec<RouteArmId>,
    inherent: Vec<RouteArmId>,
    conditional: Vec<RouteArmId>,
}
```

A callable/callable collision enters the builder.

A callable/property-or-constructor collision remains a namespace conflict.

A final route set rejects added arms.

This is cleaner than trying to teach the old `reserved_selectors` logic a long list of exceptions.

---

# 12. `surface.rs` should store one route entry per selector

Current `MemberSurface` has all of:

```rust
pub callables: SurfaceMap<CallableId, TypeKnowledge>,
pub callable_signatures: SurfaceMap<Selector, CallableSignature>,
pub callables_by_selector: SurfaceMap<Selector, CallableId>,
pub callable_visibility: SurfaceMap<Selector, MemberVisibility>,
```

which hard-codes:

\[
Selector \rightarrow CallableId
\]

rather than:

\[
Selector \rightarrow RouteSet
\]

[`surface.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/surface.rs?utm_source=chatgpt.com)

The target representation should be selector-entry based:

```rust
#[derive(Clone, Debug)]
pub struct RouteSurfaceEntry {
    pub entry: DispatchEntryId,
    pub route_set: EffectiveRouteSetRef,
    pub route_type: TypeId,
    pub visibility: MemberVisibility,
    pub is_final: bool,
}
```

and:

```rust
pub struct MemberSurface {
    pub fields: ...,

    pub routes_by_selector:
        SurfaceMap<Selector, RouteSurfaceEntry>,

    pub stored_properties: ...,
}
```

The route type is the callable intersection required by the route-set specification:

```text
((Expr) -> ExprId) & ((Stmt) -> StmtId)
```

The individual arms are no longer row keys.

That preserves the existing fundamental surface law:

> one exact selector = one surface row entry.

---

# 13. `SurfaceDispatchResolver` remains receiver-resolution authority

Do **not** introduce a second “overload resolver.”

Current `SurfaceDispatchResolver` already owns:

- declaration surfaces;
- conditional member sets;
- declaration typing;
- inherent impl domains;
- module surfaces;
- nominal dispatch lookup.

[`dispatch.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/dispatch.rs?utm_source=chatgpt.com)

That should evolve from returning a single callable:

```rust
pub struct ResolvedDispatch {
    pub callable: CallableId,
    ...
}
```

to resolving a route entry:

```rust
pub struct ResolvedRouteEntry {
    pub entry: DispatchEntryId,

    pub effective: EffectiveRouteSetRef,

    pub receiver_specialization: ReceiverSpecialization,

    pub visibility: MemberVisibility,
    pub access_denied: bool,

    pub visited_owners: Box<[DeclarationId]>,
}
```

This service answers:

> **Which effective selector entry applies to this receiver?**

It should **not** answer:

> Which runtime arm will these values select?

That second question belongs to the route-selection kernel.

This preserves `ROUTE-RECEIVER-FIRST`.

---

# 14. Class closure is a first-class semantic input

The user-directed class model should appear in this document as implementation input:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum InheritancePolicy {
    Final,
    Sealed,
    Base,
}
```

Plain:

```telos
class C
```

is `Final`.

```telos
sealed class S
```

is `Sealed`.

```telos
base class B
```

is `Base`.

The current semantic hierarchy product only stores:

```rust
pub struct HierarchyEdgeProduct {
    pub class_decl: DeclarationId,
    pub super_decl: Option<DeclarationId>,
    ...
}
```

and therefore has no permanent proof distinguishing “currently no subclasses” from “cannot ever be subclassed.” [`hierarchy_product.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/hierarchy_product.rs?utm_source=chatgpt.com)

Extend the semantic authority:

```rust
pub struct HierarchyEdgeProduct {
    pub class_decl: DeclarationId,
    pub super_decl: Option<DeclarationId>,
    pub policy: InheritancePolicy,
    ...
}
```

and add a separate transitive product:

```rust
pub struct SealedHierarchyProduct {
    pub root: DeclarationId,

    /// Canonical transitive descendant set.
    pub descendants: Box<[DeclarationId]>,

    /// Exact nominal regions that may contain instances.
    pub inhabitable_regions: Box<[DeclarationId]>,

    pub fingerprint: HierarchyFingerprint,
}
```

The transitive closure does **not** belong in every edge product.

---

# 15. Receiver domains

Add:

```text
telos-semantic/src/hierarchy_domain.rs
```

with:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReceiverDomain {
    Exact {
        class: DeclarationId,
    },

    Sealed {
        root: DeclarationId,
        hierarchy: Arc<SealedHierarchyProduct>,
    },

    Open {
        root: DeclarationId,
    },
}
```

This is intentionally distinct from `T::Surface`.

A final class has:

```text
Surface tail      = closed
ReceiverDomain    = Exact
```

A sealed class has:

```text
Surface tail      = open
ReceiverDomain    = finite
```

A base class has:

```text
Surface tail      = open
ReceiverDomain    = open
```

That distinction is necessary for dispatch planning.

The current accepted hierarchy decision already guarantees immutable superclass links and single inheritance, so receiver-domain products do not need to handle runtime reparenting. [TDR-0035 hierarchy stability](https://github.com/telos-lang/telos/blob/next/docs/decisions/accepted/0035-hierarchy-stability-policy.md?utm_source=chatgpt.com)

---

# 16. Shared route relation authority

Current `types/relation.rs` is already the bounded/cancellable authority for subtype judgments:

```rust
pub fn check_subtype_bounded(
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    sub: TypeId,
    sup: TypeId,
    budget: &mut QueryBudget,
    cancellation: &CancellationToken,
) -> RelationOutcome
```

[`types/relation.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/types/relation.rs?utm_source=chatgpt.com)

Typed routes need additional relations:

```text
ordered?
provably disjoint?
overlap?
pointwise meet?
runtime testable?
```

Those must not be independently reimplemented inside `build_effective_surface`.

I would add:

```text
telos-semantic/src/route_relation.rs
```

with proof-oriented outcomes:

```rust
pub enum RouteOverlapOutcome {
    Disjoint(RouteDisjointProof),
    Overlap(RouteOverlapWitness),
    Unknown(RouteRelationBlock),
    Cancelled,
    BudgetExceeded(BudgetReport),
}
```

and:

```rust
pub fn check_route_pack_subtype_bounded(...);
pub fn check_route_pack_overlap_bounded(...);
pub fn compute_route_pack_meet_bounded(...);
pub fn check_route_result_monotonicity_bounded(...);
```

Internally these reuse `types::relation`.

The important invariant is:

```text
Unknown != Disjoint
```

A route may be admitted only from actual positive proof.

---

# 17. Static route application becomes its own product

Do not make expression checking directly return “the selected callable.”

Introduce:

```rust
#[derive(Clone, Debug)]
pub struct RouteApplication {
    pub entry: DispatchEntryId,
    pub effective_route: EffectiveRouteSetRef,

    pub receiver_domain: ReceiverDomain,

    /// Caller-static argument pack A.
    pub caller_arguments: TypeId,

    /// One G fixed before arm selection.
    pub fixed_generics: RouteGenericArguments,

    /// Caller-static result.
    pub result: TypeId,

    pub coverage: RouteCoverageCertificate,

    /// Present only if every admitted runtime value reaches the same arm.
    pub statically_selected_arm: Option<RouteArmId>,

    /// Facts that remain genuinely runtime-dependent.
    pub residual: DispatchResidual,
}
```

And:

```rust
pub struct DispatchResidual {
    pub receiver_regions: Box<[ReceiverRegion]>,
    pub candidate_arms: Box<[RouteArmId]>,
    pub discriminating_slots: DispatchSlotSet,
}
```

This is the exact boundary between semantic analysis and optimization.

The semantic compiler answers:

> what may happen?

The planner answers:

> what is the cheapest executable discriminator for those possibilities?

---

# 18. `SemanticSnapshot` becomes the immutable semantic authority

Current `SemanticSnapshot` already owns:

```rust
pub surfaces: ...
pub dispatch: Arc<SurfaceDispatchResolver>,
pub callable_signatures: ...
pub callable_definitions: ...
pub hierarchy: Arc<MapTypeHierarchy>,
...
```

and source-free artifact snapshots require these canonical authorities. [`snapshot.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/snapshot.rs?utm_source=chatgpt.com)

The target snapshot should additionally own:

```rust
pub source_callable_signatures: Arc<SourceCallableSignatureTable>,

pub route_arms: Arc<RouteArmTable>,
pub declared_route_sets: Arc<DeclaredRouteSetTable>,
pub effective_route_sets: Arc<EffectiveRouteSetTable>,

pub inheritance_policies: Arc<InheritancePolicyTable>,
pub sealed_hierarchies: Arc<SealedHierarchyTable>,
```

`DispatchPlan` should **not** be canonical semantic snapshot authority.

That belongs to lowering and can be regenerated from the semantic products.

This distinction is crucial for incrementality.

---

# 19. `module_functions.rs` must use the same route algebra

Module functions should not gain their own overload model.

The current:

```rust
pub struct ModuleBehaviorSurface {
    module: ModuleId,
    by_selector: BTreeMap<Selector, ModuleBehaviorRoute>,
    by_base: BTreeMap<SelectorBase, Box<[Selector]>>,
}
```

should become selector-entry based.

Conceptually:

```rust
pub enum ModuleBehaviorEntry {
    Routes(DispatchEntryId),

    Value(ModuleBehaviorValueTarget),
}
```

with the synthetic `<module-behavior>` owner continuing to provide ordinary `DispatchEntryId` ownership.

Imports still never merge module function sets.

Everything else—arm identity, coherence, coverage, selection, artifacts, reflection—uses the same machinery as class methods.

That makes the current LANG014 work a foundation rather than a throwaway special case.

---

# 20. `typed-dispatch-architecture.md` code-deliverable contract

This is **not an implementation sequence**; it is the set of code surfaces this architecture document should require.

| Current source | Current authority/problem | Architectural target |
|---|---|---|
| `telos-semantic/src/identity.rs` | `CallableId = owner + selector + side` | split `SourceCallableId`, `DispatchEntryId`, `RouteArmId` |
| `telos-semantic/src/signature.rs` | signatures keyed selector-level callable | source-signature authority + admitted-arm projection |
| `telos-semantic/src/surface.rs` | selector → one `CallableId` | selector → `RouteSurfaceEntry` |
| `telos-semantic/src/impls.rs::build_effective_surface` | callable/callable conflict | callable route accumulation + semantic merge |
| `telos-semantic/src/dispatch.rs::SurfaceDispatchResolver` | returns one callable | resolve `EffectiveRouteSet` |
| `telos-semantic/src/module_functions.rs` | exact-selector duplicate rejection | same-selector callable aggregation |
| `telos-semantic/src/hierarchy_product.rs` | only superclass edge | inheritance policy + separate sealed closure |
| new `telos-semantic/src/hierarchy_domain.rs` | absent | `ReceiverDomain` authority |
| new `telos-semantic/src/routes.rs` | absent | route arms/sets/application |
| new `telos-semantic/src/route_relation.rs` | absent | coherence/overlap/meet authority |
| `telos-semantic/src/snapshot.rs` | no route/hierarchy closure products | canonical route/domain tables |

---

# 21. File 2 — `artifacts-and-incrementality.md`

This file should define how the semantic model survives:

- `.telosc`;
- separate compilation;
- source-free reconstruction;
- cross-package composition;
- incremental query persistence;
- body-only edits;
- hierarchy edits;
- lowering-only changes.

Its opening rule should be:

> `.telosc` persists semantic route authority, not runtime caches. Incremental state reuses that same authority; no second route database or cache-specific semantic format exists.

That aligns directly with the existing incremental-artifact decision that the previous `.telosc` is the semantic product store rather than introducing a second semantic CAS. [Incremental artifact decisions](https://github.com/telos-lang/telos/blob/next/docs/implementation-spec/incremental-artifacts/02-decisions.md?utm_source=chatgpt.com)

---

# 22. Required sections of `artifacts-and-incrementality.md`

```markdown
# Typed dispatch artifacts and incrementality

## 1. Authority model
## 2. Portable identities
## 3. Stable route-arm identity
## 4. Hierarchy records
## 5. Route-arm records
## 6. Route-set records
## 7. Coherence certificates
## 8. Package-local contributions
## 9. Linked effective sets
## 10. Source-free reconstruction
## 11. Query keys
## 12. Query products
## 13. Negative facts
## 14. Fingerprinting
## 15. Persistence policy
## 16. Incremental dependency graph
## 17. Edit invalidation contracts
## 18. Lowering/executable reuse
## 19. Artifact validation
## 20. Schema/version boundaries
```

---

# 23. Portable identity redesign

Current `StableCallableRef` suffers the same selector-only collision as `CallableId`. [Stable identities](https://github.com/telos-lang/telos/blob/next/telos-type-meta/src/identity.rs?utm_source=chatgpt.com)

The wire architecture should instead define:

```rust
pub struct StableDispatchEntryRef {
    pub owner: StableCallableOwnerRef,
    pub side: StableDispatchSide,
    pub selector: Box<str>,
}
```

and:

```rust
pub struct StableRouteArmRef {
    pub entry: StableDispatchEntryRef,

    /// Fingerprint of the alpha-normalized generic binder +
    /// canonical parameter pack.
    pub domain: Fingerprint128,
}
```

The stable arm identity must exclude:

```text
source range
file path within the same module identity
body bytes
result body inference
implementation address
process TypeId
runtime ClassId
source declaration order
```

The canonical parameter pack itself remains stored in the route-arm record, so `domain` is validated rather than trusted as the only semantic evidence.

---

# 24. Wire-level route records

Current artifact `CallableSignatureRecordV1` and `DispatchCallableFactV1` are one-callable-per-selector shaped. `DeclarationSurfaceRecordV1` contains vectors of those facts. [Semantic-world wire format](https://github.com/telos-lang/telos/blob/next/telos-compiler-artifact/src/semantic/world.rs?utm_source=chatgpt.com)

The route-aware schema should introduce records analogous to:

```rust
pub struct RouteArmRecordV1 {
    pub arm: StableRouteArmRef,

    pub binder: RouteBinderV1,
    pub parameters: ArtifactTypeId,
    pub result: ArtifactTypeId,

    pub applicability: RouteApplicabilityV1,

    pub visibility: VisibilityV1,
    pub is_final: bool,

    pub implementation: RouteImplementationRefV1,
}
```

and:

```rust
pub struct RouteSetRecordV1 {
    pub entry: StableDispatchEntryRef,

    /// Canonical order.
    pub arms: Vec<StableRouteArmRef>,

    pub route_type: ArtifactTypeId,
    pub is_final: bool,

    pub contract_fingerprint: Fingerprint128,
    pub coherence: RouteCoherenceCertificateV1,
}
```

Surface rows then reference entries:

```rust
pub struct DispatchRouteFactV1 {
    pub entry: StableDispatchEntryRef,
    pub route_set: StableDispatchEntryRef,
    pub knowledge: TypeKnowledgeV1,
    pub visibility: VisibilityV1,
}
```

The surface artifact should continue storing **one row per selector**, not one row per arm.

---

# 25. Hierarchy policy records

The semantic world also needs durable class closure information.

The existing structural hierarchy wire already persists hierarchy edges; extend that family rather than creating an unrelated artifact section.

Conceptually:

```rust
pub enum InheritancePolicyV1 {
    Final,
    Sealed {
        domain: StableSealDomainRef,
    },
    Base,
}
```

and:

```rust
pub struct SealedHierarchyRecordV1 {
    pub root: StableDeclarationRef,

    /// Canonical transitive descendants.
    pub descendants: Vec<StableDeclarationRef>,

    /// Regions capable of containing exact instances.
    pub inhabitable_regions: Vec<StableDeclarationRef>,

    pub fingerprint: Fingerprint128,
}
```

The seal-domain identity should be package-level rather than a runtime class ID.

---

# 26. Package artifacts should persist contributions, not mutable runtime worlds

This distinction should be explicit.

A package's semantic world exports:

```text
classes it owns
inheritance policy it owns
sealed closures it owns
route arms it owns
declared route sets it owns
coherence certificates valid for those owned products
```

It should **not** serialize:

```text
current runtime PIC contents
receiver ClassId mappings
world-local RouteHeadId values
live cache generation
raw MethodObject handles
```

When separately compiled packages are composed, the composed semantic generation reconstructs effective route sets and revalidates merged coherence.

The current artifact exporter already has the correct ownership model: `export_semantic_world_scoped` exports the primary rows a projection owns while retaining stable references to dependency-owned identities rather than copying their authority. [`artifact/export.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/artifact/export.rs?utm_source=chatgpt.com)

Typed routes should follow exactly that model.

---

# 27. Import should retain immutable sorted staging

`artifact/dispatch_import.rs` already deliberately reconstructs dispatch facts into immutable sorted rows under the artifact allocation budget, then materializes live semantic structures at the atomic publication boundary. [`dispatch_import.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/artifact/dispatch_import.rs?utm_source=chatgpt.com)

That is the correct pattern for route sets.

Target imported staging structures:

```rust
pub struct ImportedRouteArm {
    pub id: RouteArmId,
    pub contract: Arc<RouteArm>,
}
```

```rust
pub struct ImportedRouteSet {
    pub entry: DispatchEntryId,
    pub arms: Box<[RouteArmId]>,
    pub certificate: Arc<RouteCoherenceCertificate>,
}
```

```rust
pub struct ImportedDeclarationDispatchSurface {
    pub declaration: DeclarationId,
    pub routes: Box<[ImportedRouteSurfaceEntry]>,
    ...
}
```

All duplicate detection happens on canonical route/entry identities after stable-owner relocation.

---

# 28. Semantic versus lowering fingerprints

This file should define separate fingerprints explicitly.

At minimum:

```rust
pub struct HierarchyFingerprint(Fingerprint128);
pub struct RouteArmContractFingerprint(Fingerprint128);
pub struct RouteSetContractFingerprint(Fingerprint128);
pub struct RouteCoherenceFingerprint(Fingerprint128);
pub struct RouteApplicationFingerprint(Fingerprint128);
pub struct DispatchPlanFingerprint(Fingerprint128);
pub struct CallableBodyFingerprint(Fingerprint128);
```

The dependencies are intentionally different.

A body edit changes:

```text
CallableBodyFingerprint
Executable module product
```

but not:

```text
RouteArmContractFingerprint
RouteSetContractFingerprint
RouteCoherenceFingerprint
```

when its signature and applicability did not change.

A planner implementation change changes:

```text
DispatchPlanFingerprint / lowering producer family
```

without changing semantic route fingerprints.

This aligns with the current incremental engine's explicit `Relowered` disposition and the existing producer-family split where lowering changes can reuse semantic state. [Incremental engine](https://github.com/telos-lang/telos/blob/next/telos-core/src/incremental/engine.rs?utm_source=chatgpt.com) [Incremental-artifacts design](https://github.com/telos-lang/telos/blob/next/docs/implementation-spec/incremental-artifacts/03-design.md?utm_source=chatgpt.com)

---

# 29. Exact query keys

Current `QueryKey` already demonstrates the right fine-grained direction with:

```rust
ModuleBehaviorCatalog(ModuleId)
ModuleBehaviorRoute(ModuleId, Selector)
PublicExport(ModuleId, String)
HierarchyEdge(DeclarationId)
...
```

and `ModuleBehaviorRouteFact::{Absent, Present}` gives negative exact-route facts. [`db/key.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/db/key.rs?utm_source=chatgpt.com) [`db/product.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/db/product.rs?utm_source=chatgpt.com)

The architecture should define new keys along these lines:

```rust
pub enum QueryKey {
    ...

    SourceCallableSignature(SourceCallableId),

    RouteArm(SourceCallableId),

    DeclaredRouteSet(DispatchEntryId),

    EffectiveRouteSet(EffectiveRouteSetQueryKey),

    RouteCoherence(RouteSetQueryKey),

    RouteCoverage(RouteApplicationQueryKey),

    RouteSubtype(RouteSubtypeQueryKey),

    SealedHierarchy(DeclarationId),

    ReceiverDomain(ReceiverDomainQueryKey),
}
```

`DispatchPlan` should **not** be a semantic query kind if plan construction is classified as lowering. That is preferable because a planner-only compiler change should yield `Relowered`, not force semantic recomputation.

---

# 30. Exact negative facts

The architecture should require negative products rather than “missing cache entry means absent.”

Examples:

```rust
pub enum RouteEntryFact {
    Absent,
    Present(EffectiveRouteSetRef),
}
```

```rust
pub enum SealedHierarchyFact {
    NotSealed,
    Present(Arc<SealedHierarchyProduct>),
}
```

```rust
pub enum RouteArmFact {
    Rejected(RouteArmRejection),
    Present(RouteArmId),
}
```

The exact pattern already exists in `ModuleBehaviorRouteFact`. Reuse it.

Negative facts must include all semantic validity inputs in their dependency set.

A cached:

```text
NoRoute(C, #foo(_))
```

is valid only relative to the semantic generation/contributions that proved absence.

---

# 31. Dependency graph

The file should specify the dependency shape explicitly:

```text
Parsed callable declaration
        │
        ▼
SourceCallableSignature
        │
        ▼
RouteArm
        │
        ▼
DeclaredRouteSet(owner, selector)
        │
        ├──────── HierarchyEdge / InheritancePolicy
        │
        ├──────── Impl contribution
        │
        └──────── Conditional applicability contract
        │
        ▼
EffectiveRouteSet
        │
        ▼
RouteCoherence
        │
        ├──────────────┐
        ▼              ▼
RouteCoverage      RouteSubtype
        │
        ▼
RouteApplication
        │
        ▼
lowering input fingerprint
        │
        ▼
DispatchPlan
        │
        ▼
ModuleExecutableProduct
```

This is where exact invalidation semantics come from.

---

# 32. Required invalidation contract

The specification should contain a matrix like this:

| Edit | Arm contract | Route set | Coherence | Caller coverage | Dispatch plan | Body executable |
|---|---:|---:|---:|---:|---:|---:|
| body-only edit | green | green | green | green | green unless inlined | red |
| source movement only | green | green | green | green | green | ideally green |
| parameter type change | red | red | red | dependent | dependent | red |
| result type change | red | red | red | dependent | dependent | red |
| add arm to selector | new | red for selector | red | dependent | dependent | new |
| add unrelated selector | green | green | green | green | green | new only |
| add unrelated final class | green | green | green | green | green | — |
| add sealed descendant | arm unchanged | usually unchanged | usually unchanged | closure-dependent | closure-dependent | — |
| final class → `base` | hierarchy red | receiver-dependent | dependent | dependent | dependent | — |
| `sealed` → `base` | hierarchy red | receiver-dependent | dependent | dependent | dependent | — |
| planner algorithm edit | green | green | green | green | **relower** | affected module |
| VM implementation edit only | semantic green | semantic green | semantic green | semantic green | according producer boundary | executable/runtime |

“Green” means semantic fingerprint unchanged, not “query need never be revisited.”

---

# 33. Integration with current `.telosc` layout

Current package artifacts use:

- `ModuleWorldV8`;
- semantic world schema V8 at the package layer;
- Query Image V4;
- optional `IncrementalQueryGraphV1`.

`BuiltPackageTelosc` explicitly keeps the incremental graph separately from artifact bytes. [`package_artifact.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/modules/package_artifact.rs?utm_source=chatgpt.com)

The file should state:

```text
semantic route contracts
    → SEMANTIC world

query persistence/evidence
    → QUERY image / incremental graph

optimized dispatch plans
    → lowering/executable module product

runtime caches
    → nowhere persistent
```

This separation is essential.

---

# 34. Cross-package composition belongs at semantic-generation composition

`telosc_compiler_wire.rs` already stages package semantic generations and composes their module/query/type authority before publishing one compiler base. [`telosc_compiler_wire.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/modules/telosc_compiler_wire.rs?utm_source=chatgpt.com)

That is the correct seam for:

```text
dependency arm contributions
+
current package arm contributions
        ↓
merged effective route sets
        ↓
coherence/link validation
```

The loader/compiler must never discover a new route ambiguity lazily on first runtime invocation.

---

# 35. `artifacts-and-incrementality.md` code-deliverable contract

| Source | Required architecture |
|---|---|
| `telos-type-meta/src/identity.rs` | `StableDispatchEntryRef`, `StableRouteArmRef` |
| `telos-semantic/src/metadata/stable_identity.rs` | stable conversion for entry/arm identities |
| `telos-compiler-artifact/src/semantic/world.rs` | hierarchy policy, sealed closure, route arm/set wire records |
| `telos-semantic/src/artifact/export.rs` | scoped route/hierarchy export |
| `telos-semantic/src/artifact/dispatch_import.rs` | budgeted route-set reconstruction |
| `telos-semantic/src/db/key.rs` | exact route/hierarchy query keys |
| `telos-semantic/src/db/product.rs` | route products, negative facts |
| `telos-semantic/src/db/query.rs` | exact dependency-driven route queries |
| `telos-compiler-artifact/src/query.rs` | stable persisted query-key forms |
| `telos-core/src/modules/package_artifact.rs` | schema inclusion, not semantic redesign |
| `telos-core/src/modules/telosc_compiler_wire.rs` | merged route/hierarchy validation |
| `telos-core/src/incremental/*` | route fingerprints participate through existing graph/manifest architecture |

---

# 36. File 3 — `dispatch-planning.md`

This file owns **optimization**, not route legality.

That is a critical boundary.

Its opening principle should be:

> Dispatch planning consumes already-certified semantic products. It may partially evaluate, restructure, cache, or direct-bind dispatch, but it never decides whether an arm set is legal, whether arms overlap coherently, what generic arguments are valid, or what result type a call has.

That means a planner bug can make execution wrong, but it cannot become a second type checker.

---

# 37. Two distinct plans: route-head versus send-site plan

This should be explicit.

### Route-head plan

Attached to an effective multi-arm selector entry.

Receiver identity is already fixed by receiver lookup.

It answers:

```text
given fixed G
and runtime argument types
which arm executes?
```

### Send-site plan

Attached to a checked source call site.

It may already know:

- exact/final receiver;
- finite sealed receiver domain;
- static argument restrictions;
- fixed `G`;
- exact arm;
- world/route assumptions.

It can therefore bypass or specialize the generic route head.

Conceptually:

```rust
pub struct RouteHeadPlan {
    pub route: RouteContractFingerprint,
    pub graph: DispatchDecisionGraph,
}
```

versus:

```rust
pub struct SendDispatchPlan {
    pub site: LoweringSite,
    pub strategy: DispatchStrategy,
    pub result_contract: TypeId,
    pub assumptions: Box<[DispatchAssumption]>,
}
```

This distinction is important for both optimization and code size.

---

# 38. Semantic input to the planner

The planner should receive an already-complete:

```rust
pub struct RouteApplication {
    ...
    pub residual: DispatchResidual,
}
```

It must not inspect the AST to rediscover candidates.

This directly matches a pattern already established in current lowering: `ModuleLoweringSemantics::bilateral_plans` contains complete semantic bilateral plans, and its comment explicitly says lowering executes the plan rather than rediscovering candidate viability, preference, or result rules. [`semantic_lowering.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/modules/semantic_lowering.rs?utm_source=chatgpt.com)

Typed dispatch should follow that precedent.

---

# 39. Planner placement

I would deliberately split semantic analysis from plan generation:

```text
telos-semantic
    produces RouteApplication / DispatchResidual

telos-core lowering
    turns residual into executable DispatchPlan
```

Add:

```text
telos-core/src/modules/dispatch_planning.rs
```

rather than putting the optimizer into `telos-semantic`.

Why?

Because planner implementation changes should be classified as **lowering changes**.

That lets the existing incremental architecture produce:

```text
Relowered
```

instead of invalidating the semantic world.

This is a substantial architectural benefit.

---

# 40. Dispatch strategies

The architecture should use a small strategy enum rather than a separate bytecode opcode for every case.

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DispatchStrategy {
    Direct {
        arm: RouteArmId,
    },

    Planned {
        plan: DispatchPlanId,
    },

    GuardedDirect {
        arm: RouteArmId,
        assumptions: Box<[DispatchAssumption]>,
        fallback: DispatchPlanId,
    },

    Live {
        entry: DispatchEntryId,
        fallback: DispatchPlanId,
    },

    Dynamic {
        contract: DynamicSendContract,
    },
}
```

`Planned` covers:

- argument-only selection;
- sealed-receiver selection;
- fused receiver+argument selection.

The strategy need not expose those as separate VM concepts.

---

# 41. Dispatch assumptions

Direct binding must record **why** it is sound.

```rust
pub enum DispatchAssumption {
    ExactReceiver {
        class: DeclarationId,
    },

    SealedHierarchy {
        root: DeclarationId,
        fingerprint: HierarchyFingerprint,
    },

    FinalRoute {
        entry: DispatchEntryId,
        fingerprint: RouteContractFingerprint,
    },

    WorldRoute {
        entry: DispatchEntryId,
        fingerprint: RouteContractFingerprint,
    },
}
```

That lets later world publication validate only the assumptions actually relied upon.

It also avoids the weak architecture:

```text
the optimizer happened to see one target
therefore it emitted a direct call
```

---

# 42. Reference selector

The file should require one simple semantic oracle.

Conceptually:

```rust
pub fn reference_select_arm(
    set: &EffectiveRouteSet,
    fixed_generics: &RouteGenericArguments,
    runtime_arguments: &[RuntimeTypeRef],
) -> Result<RouteArmId, RouteSelectionFailure>;
```

Its meaning is simply:

1. substitute receiver/G into arm domains;
2. retain arms admitting every runtime argument;
3. choose the unique least arm.

No optimizer may change that result.

The reference implementation can be slow.

It should exist permanently for differential tests.

---

# 43. Decision DAG representation

The optimized runtime representation should be a DAG, not a linear arm loop.

Something like:

```rust
pub struct DispatchDecisionGraph {
    pub entry: DispatchNodeId,
    pub nodes: Box<[DispatchNode]>,
    pub arms: Box<[RouteArmId]>,
}
```

with:

```rust
pub enum DispatchNode {
    TestReceiver {
        predicate: RuntimeTypePredicate,
        yes: DispatchNodeId,
        no: DispatchNodeId,
    },

    TestArgument {
        slot: u16,
        predicate: RuntimeTypePredicate,
        yes: DispatchNodeId,
        no: DispatchNodeId,
    },

    Select {
        arm_index: u16,
    },
}
```

An admitted ordinary static send should not need:

```rust
NoMatchingArm
```

inside a fully covered plan.

Dynamic sends can have a terminal runtime miss/type-error node.

---

# 44. Do not create a second subtype implementation in the VM

`RuntimeTypePredicate` is an executable representation of the same reified membership semantics used by `is` and `REIFY-TYPETEST`.

The VM planner/executor must not invent:

```text
route-specific subclass semantics
```

parallel to existing runtime membership.

The planner should compile canonical type predicates into runtime recipes.

Portable conceptual form:

```rust
pub enum RuntimeTypePredicate {
    ExactNominal {
        class: StableDeclarationRef,
    },

    Membership {
        recipe: RuntimeMembershipRecipe,
    },
}
```

After relocation:

```rust
pub enum ExecutableTypePredicate {
    ExactClass(ClassId),
    Membership(ExecutableMembershipPlan),
}
```

This keeps route selection consistent with ordinary Telos type testing.

---

# 45. Final classes collapse receiver dispatch

For:

```telos
class Formatter {
    format(_ x: Int) -> String { ... }
    format(_ x: Float) -> String { ... }
}
```

`Formatter` is final by default.

Thus:

```text
ReceiverDomain = Exact(Formatter)
```

and a site with:

```telos
x: Number
formatter.format(x)
```

never needs receiver lookup.

Only argument discrimination remains.

The route head or specialized site plan can be:

```text
arg0 is Int?
    yes → Int arm
    no  → Float? ...
```

This should be described as **partial evaluation of dispatch**, not a special final-class invocation mechanism.

---

# 46. Sealed receiver domains become finite plans

For:

```telos
sealed class Processor
class FastProcessor is Processor
class SafeProcessor is Processor
```

the planner receives a finite receiver domain.

If each class has a different effective route set, the planner may generate:

```text
receiver FastProcessor?
    ├── yes → FastProcessor route subgraph
    └── no
         receiver SafeProcessor?
             ├── yes → SafeProcessor route subgraph
             └── exact Processor route subgraph
```

If several receiver regions resolve identically, the planner merges them.

No runtime hierarchy search is required for those branches.

---

# 47. Fused receiver and argument planning

This should be a first-class optimization.

Naively:

```text
receiver dispatch
    ↓
find route head
    ↓
argument dispatch
```

For a finite receiver domain, the planner may instead compile one graph over:

\[
ReceiverRegion \times ArgumentTypeRegion
\]

Example:

```text
FastProcessor × Int      → arm A
FastProcessor × Number   → arm B
SafeProcessor × Float    → arm C
SafeProcessor × Number   → arm B
```

A minimizing planner can share `arm B` leaves and redundant tests.

This is where default-final/sealed classes directly enhance typed dispatch.

---

# 48. Static argument-domain pruning

The generic route head may know:

```text
Int
Float
String
Any
```

while a particular call site has:

```text
Int | Float
```

The site-specific planner should remove `String` and general `Any` paths when the semantic `RouteApplication` proves they are unreachable.

Critically:

> The call site is partially evaluating the canonical dispatch function; it is not using a different arm-selection algorithm.

This preserves annotation invariance.

---

# 49. Skip non-discriminating slots

Given arms:

```text
f(Int, Context)
f(Float, Context)
```

the runtime type of `Context` never changes selection.

The semantic residual should include:

```rust
pub struct DispatchSlotSet {
    ...
}
```

so the planner never reads that type.

This matters for:

- labeled parameters;
- setter value positions;
- multi-argument routes;
- selection-cache keys.

The arm cache should include **only runtime types that can affect selection**.

---

# 50. Generic inference is not dispatch search

The plan must enforce:

```text
infer/fix G once
      ↓
substitute G into every arm
      ↓
arm selection
```

Never:

```text
try arm A with G1
try arm B with G2
```

The runtime generic-inference kernel already has a single-set-level model in the typed-dispatch proposal.

The planner can compile a generic-inference recipe separately from its arm discriminator.

Conceptually:

```rust
pub struct DynamicGenericInferencePlan {
    pub observations: Box<[GenericObservationSpec]>,
    pub aggregations: Box<[GenericAggregationSpec]>,
}
```

Once it yields `G`, normal route selection runs.

---

# 51. One-arm routes remain one-arm

The planner spec should strongly preserve:

```text
one route arm
→ no route head
```

Current ordinary method lookup remains the appropriate runtime representation.

The existence of route-set machinery must not make every Telos call pay a route-plan indirection.

---

# 52. Route heads are not synthesized source

A route head should be a compiler/runtime object, not fake Telos AST.

The lowering product can be:

```rust
pub struct RouteHeadLoweringSpec {
    pub entry: DispatchEntryId,
    pub plan: PortableDispatchPlan,
    pub arms: Box<[RouteArmId]>,
}
```

No generated:

```telos
match arg { ... }
```

needs to be inserted into a parsed module.

That avoids:

- synthetic lexical scopes;
- fake source ranges;
- body analysis for compiler-generated syntax;
- confusing reflection;
- unnecessary incremental dependencies.

---

# 53. Lowering integration

Current `ResolvedInvocationSpec` is:

```rust
pub struct ResolvedInvocationSpec {
    pub target: ExecutableInvocationTarget,
    pub arity: u8,
    pub call_environment_recipe:
        Option<Arc<RuntimeCallEnvironmentRecipe>>,
}
```

and `ModuleLoweringSemantics` already carries resolved invocation tables plus complete bilateral plans. [`semantic_lowering.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/modules/semantic_lowering.rs?utm_source=chatgpt.com)

Add a route-aware product:

```rust
pub struct ResolvedRouteInvocationSpec {
    pub application: RouteApplicationFingerprint,

    pub strategy: DispatchStrategy,

    pub caller_arguments: TypeId,
    pub result: TypeId,

    pub fixed_generics: RouteGenericArguments,

    pub call_environment_recipe:
        Option<Arc<RuntimeCallEnvironmentRecipe>>,
}
```

and in `ModuleLoweringSemantics`:

```rust
pub route_invocations:
    BTreeMap<LoweringSite, Arc<ResolvedRouteInvocationSpec>>;
```

The compiler consumes this without discovering route arms itself.

---

# 54. Bytecode strategy

Current bytecode already has:

```text
Invoke
InvokeSpecialized
InvokeTraitSelected
TryInvokeExact
JumpIfUnsupported
InvokeResolvedAssociated
```

[`bytecode.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/bytecode.rs?utm_source=chatgpt.com)

Do not create:

```text
InvokeFinalRoute
InvokeSealedRoute
InvokeFusedRoute
InvokeTwoArmRoute
...
```

Instead add one planned-dispatch operation, conceptually:

```rust
InvokePlanned {
    plan: u16,
    arity: u8,
}
```

or, if operand encoding conventions favor it:

```rust
InvokeRoute(u8, u16)
```

The plan object encodes whether execution is direct, fused, sealed, etc.

Direct static arms may also use/generalize the existing resolved-invocation machinery rather than invoke a plan at all.

---

# 55. Bilateral dispatch stays outside arm selection

The planner must not fuse semantics even if it fuses machine tests.

Current bilateral lowering already has explicit:

```text
TryInvokeExact
JumpIfUnsupported
```

and semantic bilateral plans. [VM/bytecode bilateral primitives](https://github.com/telos-lang/telos/blob/next/telos-core/src/bytecode.rs?utm_source=chatgpt.com)

The model remains:

```text
choose direct orientation's route
    ↓
select exactly one arm
    ↓
invoke
    ↓
unsupported?
    ↓ yes
choose reflected orientation's route
```

There is **never**:

```text
selected direct arm unsupported
    ↓
try a less-specific direct arm
```

A planner may optimize the physical graph, but the semantic boundary remains visible in its certified structure.

---

# 56. `dispatch-planning.md` code-deliverable contract

| Source | Target |
|---|---|
| new `telos-core/src/modules/dispatch_planning.rs` | route/send plan compiler |
| `telos-semantic/src/routes.rs` | supplies `RouteApplication` and residual |
| `telos-core/src/modules/semantic_lowering.rs` | `ResolvedRouteInvocationSpec`, route-head specs |
| `telos-core/src/chunk.rs` | semantic plan pool + executable relocated plan pool |
| `telos-core/src/bytecode.rs` | compact planned invocation operation |
| compiler invocation lowering | consume plans; no route rediscovery |
| existing bilateral lowering | route invocation as inner operation, bilateral stays outer |
| type-test/membership lowering | shared runtime type predicate semantics |

---

# 57. File 4 — `runtime-and-worlds.md`

This file should be the runtime architecture authority.

It must explicitly supersede the existing advisory dispatch-world amendment once adopted.

The current VM is **not yet** an immutable-world VM.

Current `VM::invoke_at`:

1. obtains receiver class;
2. checks an inline cache keyed by receiver class + selector + `method_cache_version`;
3. otherwise calls `lookup_method_in_hierarchy`;
4. caches the resulting method.

The actual behavior dictionaries still live mutably on `ClassObject`. [`vm/dispatch.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/vm/dispatch.rs?utm_source=chatgpt.com)

And `ClassObject` currently owns:

```rust
pub methods: IndexMap<Symbol, ObjRef>,
pub rest_methods: HashMap<Symbol, ObjRef>,
pub superclass: Option<ClassId>,
pub base_names: HashMap<Symbol, Vec<Symbol>>,
```

with `add_method` replacing existing bindings. [`heap/class.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/heap/class.rs?utm_source=chatgpt.com)

The existing advisory analysis already correctly notes that this is a generation-invalidated mutable table, **not** an immutable `DispatchWorld`. [Current dispatch-world architecture amendment](https://github.com/telos-lang/telos/blob/next/docs/implementation/BUILDWORK-P0/C1-architecture/dispatch-world-amendment.md?utm_source=chatgpt.com)

The new file should make the final architecture concrete.

---

# 58. Required sections of `runtime-and-worlds.md`

```markdown
# Typed dispatch runtime and worlds

## 1. Runtime authority
## 2. DispatchWorld identity
## 3. Immutable behavior tables
## 4. ClassObject responsibilities
## 5. Route heads
## 6. Arm executable representation
## 7. Send-world capture
## 8. Ordinary lookup
## 9. Planned sends
## 10. Dynamic sends
## 11. Generic inference
## 12. Entry cache
## 13. Arm-selection cache
## 14. Call-site PICs
## 15. World guards and direct bindings
## 16. Candidate-world construction
## 17. Publication compatibility
## 18. Sealed hierarchy compatibility
## 19. GC and old-world retention
## 20. Method/MethodFamily snapshots
## 21. Reflection and interception
## 22. Bilateral dispatch
## 23. Initialization/staging visibility
## 24. Runtime invariants
```

---

# 59. The world becomes sole published behavior authority

The target should be:

```rust
pub struct DispatchWorld {
    pub id: DispatchWorldId,

    pub semantic_fingerprint: Fingerprint128,

    class_tables: Arc<ClassDispatchTableSet>,
    route_heads: Arc<RouteHeadArena>,

    /// Non-class behavior authority required by dispatch.
    conditional: Arc<ConditionalDispatchAuthority>,
    traits: Arc<TraitDispatchAuthority>,
}
```

The semantic world is immutable.

Mutable caches live separately:

```rust
pub struct DispatchWorldRuntime {
    pub world: Arc<DispatchWorld>,
    pub caches: DispatchWorldCaches,
}
```

This distinction keeps `WORLD-IMMUTABLE` literal:

```text
semantic behavior data        immutable
performance caches            mutable, evictable, non-authoritative
```

---

# 60. Class behavior table

```rust
pub struct ClassDispatchTable {
    pub class: ClassId,

    pub exact: FrozenSelectorMap<RuntimeDispatchEntry>,
    pub rest: FrozenBaseMap<RuntimeDispatchEntry>,

    pub base_names: FrozenBaseNameIndex,
}
```

and:

```rust
pub enum RuntimeDispatchEntry {
    Method(ObjRef),
    RouteHead(ObjRef),
}
```

The method dictionary remains:

\[
Selector \rightarrow one\ runtime\ entry
\]

A route set does not turn it into:

\[
Selector \rightarrow Vec<Method>
\]

That is exactly why route heads fit the existing VM dispatch model well.

---

# 61. `ClassObject` should cease being a second behavior authority

The clean target is:

```text
ClassObject
    owns identity/layout/tower facts

DispatchWorld
    owns published behavior
```

`ClassObject` can continue to own immutable facts such as:

```text
name
class/metaclass handle
superclass
field layout
instance stratum
abstract/native-representation flags
```

because superclass identity is already immutable under TDR-0035.

But live sends should stop treating mutable:

```rust
ClassObject::methods
ClassObject::rest_methods
ClassObject::base_names
```

as authoritative once `DispatchWorld` is active.

During transition they may be construction/bootstrap mirrors, but the architecture specification should state that there is ultimately **one behavior authority**.

Otherwise `DispatchWorld` cannot actually guarantee atomic publication.

---

# 62. Runtime inheritance policy

`ClassObject` may retain a compact runtime policy for reflection/enforcement:

```rust
pub enum RuntimeInheritancePolicy {
    Final,
    Sealed(SealDomainRuntimeId),
    Base,
}
```

but this is not the source of the compiler's complete sealed closure.

The complete closure belongs to the semantic/artifact authority.

The runtime policy answers local questions such as:

```text
may a new class legally use this as a parent?
```

The semantic `SealedHierarchyProduct` answers:

```text
what complete finite receiver domain was compilation allowed to assume?
```

---

# 63. Route head runtime representation

Current `MethodObject` supports:

```rust
pub enum MethodKind {
    Closure(ObjRef),
    Primitive(PrimitiveFn),
    ModuleProjection(ModuleProjection),
}
```

[`method/object.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/method/object.rs?utm_source=chatgpt.com)

Add:

```rust
pub enum MethodKind {
    Closure(ObjRef),
    Primitive(PrimitiveFn),
    ModuleProjection(ModuleProjection),

    RouteHead(Arc<RuntimeRouteHead>),
}
```

where:

```rust
pub struct RuntimeRouteHead {
    pub contract: RouteContractFingerprint,

    pub plan: ExecutableDispatchPlan,

    /// Canonical plan-local arm table.
    pub arms: Box<[ObjRef]>,

    pub metadata: RuntimeRouteMetadata,
}
```

The `ObjRef`s refer to ordinary executable arm `MethodObject`s.

Individual arms are **not bound in `ClassDispatchTable.exact`**.

Only the head is.

---

# 64. Route heads must trace their arm methods

Because `RuntimeRouteHead` retains `ObjRef` arm bodies, `MethodObject` GC tracing must visit them.

This matters particularly for:

- old published worlds retained by in-flight sends;
- frozen `Method` handles;
- `MethodFamily` snapshots;
- candidate worlds not yet published.

The current advisory world document correctly notes that an `Rc`/`Arc` containing raw heap handles is insufficient unless those handles participate in root tracing. The new runtime document should make this a concrete invariant.

---

# 65. Send-world capture

The VM should hold:

```rust
pub struct PublishedWorld {
    pub world: Arc<DispatchWorld>,
    pub caches: Arc<DispatchWorldCaches>,
}
```

and an atomic/current pointer.

At send boundary:

```rust
let lease = self.dispatch_world.current();
```

Every behavior-sensitive operation for that send gets:

```rust
&SendWorldLease
```

explicitly.

Conceptually:

```rust
pub struct SendWorldLease {
    pub world: Arc<DispatchWorld>,
}
```

Do not make helper functions independently call:

```text
VM.current_world()
```

mid-send.

That is the implementation form of `WORLD-ONE-SEND`.

Nested ordinary sends capture independently.

---

# 66. Ordinary runtime lookup

Target:

```rust
fn resolve_entry(
    &mut self,
    world: &SendWorldLease,
    receiver: Value,
    selector: Symbol,
) -> Option<RuntimeDispatchEntry>;
```

The lookup path is:

```text
receiver exact ClassId
        ↓
captured world's ClassDispatchTable
        ↓
exact selector
        ↓ miss
rest resolution
        ↓ miss
dNU
```

No mutable class dictionary may be consulted after world lookup has begun.

---

# 67. Entry cache

Current receiver/selector inline caching is already conceptually useful, but the validity mechanism changes.

Current:

```text
(receiver ClassId, selector, method_cache_version)
    → method
```

Target world-local cache:

```text
(exact receiver ClassId, selector)
    → RuntimeDispatchEntry
```

because the cache belongs to one immutable world.

Or, for a global/shared cache:

```text
(world id, exact receiver ClassId, selector)
    → RuntimeDispatchEntry
```

A world-local cache is cleaner.

---

# 68. Arm-selection cache

The entry cache must **not** be reused as an arm cache.

For a route head:

```text
receiver + selector
```

only determines the route set.

Runtime arguments determine the arm.

A second cache is therefore:

```rust
pub struct ArmSelectionCacheKey {
    pub head: RuntimeRouteHeadKey,

    pub generics: RuntimeGenericKey,

    /// Only slots whose runtime type affects arm choice.
    pub argument_types: SmallTypeIdPack,
}
```

Value:

```rust
RouteArmIndex
```

or a dynamic failure verdict where appropriate.

This exactly matches the typed-dispatch specification's warning that a selected-arm cache must include the runtime argument types that distinguish arms. [Typed-dispatch specification](https://github.com/telos-lang/telos/blob/next/docs/work/history/buildwork/ratified/typed-dispatch.md?utm_source=chatgpt.com)

---

# 69. No heap `Message` on normal selecting sends

A normal typed route send should:

```text
evaluate arguments once
read runtime type identities needed by plan
execute plan
invoke arm
```

It should not allocate:

```telos
Message<A, R>
```

`Message` remains for:

- interception;
- dNU;
- explicit message APIs;
- other boundaries where it is observably needed.

This preserves the current typed-dispatch cost model.

---

# 70. Direct and guarded-direct calls

For a truly world-independent direct binding:

```rust
DispatchStrategy::Direct { arm }
```

the VM can bypass route lookup completely.

For a world-relative optimization:

```rust
DispatchStrategy::GuardedDirect {
    arm,
    assumptions,
    fallback,
}
```

runtime checks an assumption guard.

A simple initial representation can include:

```rust
pub struct RuntimeDispatchGuard {
    pub world_fingerprint: Fingerprint128,
}
```

although the architecture should distinguish:

```text
runtime opaque world identity
```

from:

```text
portable semantic compatibility fingerprint
```

They are not the same concept.

---

# 71. `method_cache_version` should not become `DispatchWorldId`

Current `method_cache_version` is an invalidation generation.

A world identity has stronger semantics.

Define:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DispatchWorldId(NonZeroU64);
```

for process-local identity, and separately:

```rust
pub struct DispatchWorldCompatibilityFingerprint(Fingerprint128);
```

for semantic compatibility.

Never rely on arithmetic:

```text
world 42 < world 43
```

to prove semantic relationships.

The only meaningful questions are:

```text
same world?
compatible world?
assumption preserved?
```

---

# 72. Candidate-world construction

The architecture should define:

```rust
pub struct DispatchWorldBuilder {
    base: Arc<DispatchWorld>,

    class_tables: MutableDispatchTables,
    route_heads: RouteHeadBuilder,

    semantic_inputs: ComposedSemanticAuthority,
}
```

Construction consumes:

- composed package semantic generations;
- hierarchy policies/closures;
- route arms;
- effective route contracts;
- executable arm implementations;
- finality metadata;
- proxy/interception metadata as required.

It produces a candidate:

```rust
pub struct CandidateDispatchWorld {
    pub world: Arc<DispatchWorld>,
    pub validation: WorldValidationEvidence,
}
```

No class dictionary is modified while this happens.

---

# 73. Publication compatibility

Before publication the runtime/linker checks every loaded assumption that may be invalidated.

Conceptually:

```rust
pub enum LoadedDispatchAssumption {
    SealedHierarchy {
        root: StableDeclarationRef,
        fingerprint: HierarchyFingerprint,
    },

    RouteContract {
        entry: StableDispatchEntryRef,
        fingerprint: RouteContractFingerprint,
    },

    DirectBinding {
        arm: StableRouteArmRef,
        basis: DispatchAssumptionSet,
    },

    FinalRoute {
        entry: StableDispatchEntryRef,
    },
}
```

Candidate-world validation evaluates these against the candidate.

It should not compare every old/new method table indiscriminately.

This makes compatibility proportional to actual loaded assumptions.

---

# 74. Sealed hierarchy publication

If loaded code compiled using:

```text
SealedHierarchy(Expr) = H17
```

and a candidate adds a new descendant, then:

```text
HierarchyFingerprint changes
```

Any plan or coverage proof depending on complete closure is invalid.

The conservative architectural policy should be:

> A changed sealed-hierarchy fingerprint invalidates every loaded assumption that explicitly relied on that closure. If compatible replacement code is unavailable, candidate publication is rejected.

It is not enough to say:

> adding a subclass doesn't change any existing class object.

The optimizer may have compiled a complete type switch.

---

# 75. Method and family snapshots

The route-set specification already distinguishes live sends from frozen `Method`/`MethodFamily` snapshots.

Runtime representation should support that naturally.

An exact `Method` for an arm retains:

```text
specific arm MethodObject
```

A snapshot `MethodFamily` retains:

```text
frozen route-arm descriptors + method refs
```

A live virtual family activation:

```text
captures latest DispatchWorld
→ resolves current effective route set
```

That means reflection should consume world route metadata, not rescan current class dictionaries.

---

# 76. Dynamic sends

The dynamic path remains:

```text
capture world
    ↓
resolve exact selector entry
    ↓
filter conditional applicability
    ↓
fix one G if generic
    ↓
select least arm
    ↓
invoke
    ↓
check result against caller R
```

Its cache can record:

```text
site + receiver exact TypeId + world
→ effective entry
```

and separately:

```text
entry + argument TypeIds
→ G + arm verdict
```

But this path uses the **same route set and selection kernel** as a typed send.

There is no separate “dynamic overload resolver.”

---

# 77. Bilateral runtime integration

Current bilateral VM primitives should remain an outer control mechanism.

`TryInvokeExact` should eventually interpret the target selector entry as:

```text
ordinary Method
or
RouteHead
```

identically.

If it is a `RouteHead`, route selection chooses exactly one arm.

If that arm returns the private unsupported sentinel:

```text
JumpIfUnsupported
```

performs the orientation fallback.

The route head itself never catches `unsupported()` and tries another arm.

---

# 78. Candidate initialization visibility must be resolved here

The existing dispatch-world amendment correctly identifies a remaining transaction question: staged behavior may be needed during class/module initialization, while arbitrary user side effects cannot be rolled back. [Dispatch-world amendment](https://github.com/telos-lang/telos/blob/next/docs/implementation/BUILDWORK-P0/C1-architecture/dispatch-world-amendment.md?utm_source=chatgpt.com)

This new file should not leave it vague.

The clean architecture is an explicit **candidate-world execution context**:

```rust
pub enum DispatchContext {
    LiveLatest,
    Candidate(Arc<DispatchWorld>),
}
```

During candidate initialization that is semantically part of loading:

```text
external program sends
    → old published world

loader-owned candidate initialization sends
    → candidate world
```

The candidate is never globally visible until validation succeeds.

If initialization fails:

```text
candidate world discarded
published world unchanged
```

but the architecture should explicitly retain the current semantic caveat:

> atomic behavior publication does not imply rollback of arbitrary external side effects performed by initializer code.

That closes the architectural hole without pretending transactional memory exists.

---

# 79. `runtime-and-worlds.md` code-deliverable contract

| Source | Architectural target |
|---|---|
| `telos-core/src/heap/class.rs::ClassObject` | identity/layout authority; behavior migrates to world tables |
| `lookup_method_in_hierarchy` | world-aware entry lookup replaces live authority |
| `ClassObject::add_method` | builder/bootstrap operation, not published mutation |
| `telos-core/src/method/object.rs::MethodKind` | add immutable `RouteHead` |
| `telos-core/src/vm/dispatch.rs::VM::invoke_at` | capture/pass `SendWorldLease` |
| `invoke_specialized` | same captured-world route semantics |
| resolved invocation path | validate route arm/entry identity |
| current inline cache | world-owned entry cache |
| new route cache | argument-type arm cache |
| VM world state | `Arc<DispatchWorld>` publication authority |
| GC tracer | trace current/candidate/leased worlds and route-head arms |
| class/module installation | stage into `DispatchWorldBuilder` |
| bilateral primitives | invoke ordinary entry/head, retain outer unsupported logic |

---

# 80. Precise responsibility split among the four files

This boundary should appear in all four documents, probably as the same short table.

| Question | Authoritative file |
|---|---|
| What are `DispatchEntryId`, `RouteArmId`, `RouteArm`, `EffectiveRouteSet`? | `typed-dispatch-architecture.md` |
| How are same-selector declarations recognized? | `typed-dispatch-architecture.md` |
| What does final/sealed/base mean to dispatch? | `typed-dispatch-architecture.md` |
| How is route legality/coherence represented? | `typed-dispatch-architecture.md` |
| What survives `.telosc`? | `artifacts-and-incrementality.md` |
| What is a stable route identity? | `artifacts-and-incrementality.md` |
| Which edits invalidate which route facts? | `artifacts-and-incrementality.md` |
| How is a certified route turned into a minimal discriminator? | `dispatch-planning.md` |
| When may the compiler direct-bind? | `dispatch-planning.md` |
| How are sealed receiver and argument selection fused? | `dispatch-planning.md` |
| What is the runtime route-head representation? | `runtime-and-worlds.md` |
| What is a `DispatchWorld` physically? | `runtime-and-worlds.md` |
| How are worlds published/cached/rooted? | `runtime-and-worlds.md` |
| How does bilateral `unsupported()` interact with a route head? | semantic boundary in architecture; execution in runtime file |

---

# 81. Source-reference index the specifications should include

The four documents should explicitly cite these existing source anchors so an implementer is never forced to rediscover the current architecture:

| Area | Current source |
|---|---|
| selector-level callable identity | [`telos-semantic/src/identity.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/identity.rs?utm_source=chatgpt.com) |
| callable signature authority | [`telos-semantic/src/signature.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/signature.rs?utm_source=chatgpt.com) |
| declaration surfaces | [`telos-semantic/src/surface.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/surface.rs?utm_source=chatgpt.com) |
| receiver/conditional dispatch | [`telos-semantic/src/dispatch.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/dispatch.rs?utm_source=chatgpt.com) |
| primary/impl surface composition | [`telos-semantic/src/impls.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/impls.rs?utm_source=chatgpt.com) |
| module behavior exact routes | [`telos-semantic/src/module_functions.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/module_functions.rs?utm_source=chatgpt.com) |
| source callable identity construction | [`checker/declaration_signature.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/checker/declaration_signature.rs?utm_source=chatgpt.com) |
| source attachment tables | [`source_index/mod.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/source_index/mod.rs?utm_source=chatgpt.com) |
| hierarchy product | [`hierarchy_product.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/hierarchy_product.rs?utm_source=chatgpt.com) |
| bounded subtype authority | [`types/relation.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/types/relation.rs?utm_source=chatgpt.com) |
| immutable semantic snapshot | [`snapshot.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/snapshot.rs?utm_source=chatgpt.com) |
| semantic query keys | [`db/key.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/db/key.rs?utm_source=chatgpt.com) |
| semantic products | [`db/product.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/db/product.rs?utm_source=chatgpt.com) |
| exact query implementation | [`db/query.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/db/query.rs?utm_source=chatgpt.com) |
| stable artifact identity | [`telos-type-meta/src/identity.rs`](https://github.com/telos-lang/telos/blob/next/telos-type-meta/src/identity.rs?utm_source=chatgpt.com) |
| stable identity conversion | [`metadata/stable_identity.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/metadata/stable_identity.rs?utm_source=chatgpt.com) |
| semantic world wire schema | [`telos-compiler-artifact/src/semantic/world.rs`](https://github.com/telos-lang/telos/blob/next/telos-compiler-artifact/src/semantic/world.rs?utm_source=chatgpt.com) |
| semantic artifact export | [`artifact/export.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/artifact/export.rs?utm_source=chatgpt.com) |
| dispatch artifact reconstruction | [`artifact/dispatch_import.rs`](https://github.com/telos-lang/telos/blob/next/telos-semantic/src/artifact/dispatch_import.rs?utm_source=chatgpt.com) |
| package `.telosc` | [`package_artifact.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/modules/package_artifact.rs?utm_source=chatgpt.com) |
| cross-artifact semantic composition | [`telosc_compiler_wire.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/modules/telosc_compiler_wire.rs?utm_source=chatgpt.com) |
| semantic→executable lowering | [`semantic_lowering.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/modules/semantic_lowering.rs?utm_source=chatgpt.com) |
| bytecode | [`bytecode.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/bytecode.rs?utm_source=chatgpt.com) |
| VM dispatch | [`vm/dispatch.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/vm/dispatch.rs?utm_source=chatgpt.com) |
| runtime class tables | [`heap/class.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/heap/class.rs?utm_source=chatgpt.com) |
| runtime methods | [`method/object.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/method/object.rs?utm_source=chatgpt.com) |
| incremental dispositions | [`incremental/engine.rs`](https://github.com/telos-lang/telos/blob/next/telos-core/src/incremental/engine.rs?utm_source=chatgpt.com) |

---

# 82. The resulting architecture

The four files should collectively specify this exact authority flow:

```text
                  SOURCE / IMPORTED SEMANTIC WORLD
                               │
                               ▼
                      SourceCallableId
                               │
                    semantic signature
                               │
                               ▼
                         RouteArmId
                               │
                 group by DispatchEntryId
                               │
                               ▼
                       DeclaredRouteSet
                               │
          inheritance + impl + conditional applicability
                               │
                               ▼
                       EffectiveRouteSet
                               │
                    coherence certificate
                               │
                               ▼
                        RouteApplication
                  ┌────────────┴────────────┐
                  │                         │
            semantic artifact         lowering boundary
                  │                         │
                  │                         ▼
                  │                  DispatchPlanner
                  │                         │
                  │                         ▼
                  │                   DispatchPlan
                  │                         │
                  │                 portable relocation
                  │                         │
                  ▼                         ▼
              `.telosc`               runtime plan
                  │                         │
                  └────────────┬────────────┘
                               ▼
                    candidate DispatchWorld
                               │
                     validate compatibility
                               │
                               ▼
                       atomic publication
                               │
                               ▼
                       live typed send
```

And, most importantly, the architecture has only **one semantic route authority**:

```text
EffectiveRouteSet
```

Everything after it is derivative.

`DispatchPlan` is not semantic truth.

`RouteHead` is not semantic truth.

A VM inline cache is not semantic truth.

A `MethodObject` dictionary entry is not semantic truth.

A `.telosc` executable plan is not semantic truth.

They are all representations of a certified route contract.

---

# 83. Four decisions I would make explicit at the top of the suite

These are important enough to be repeated as suite-level invariants.

**First, typed routes are recognized, never declared with an `overload` marker.** Same-selector callable contributions are collected, semantically typed, and admitted as arms based on their canonical parameter packs. The current parser therefore needs no overload concept at all.

**Second, selector identity and arm identity are different.** The present `CallableId = owner + selector + side` model cannot survive typed routes. The architecture should make that refactor foundational instead of patching around it in surfaces or artifacts.

**Third, hierarchy closure and behavior closure are separate proofs.** A final class proves an exact nominal receiver domain. A sealed class proves a finite receiver domain. Neither by itself proves that a selector's route set cannot gain legal impl-provided arms. Member/route finality and world compatibility remain separate.

**Fourth, semantic analysis should stop at a certified residual dispatch problem.** The lowering planner is then free to reduce that residual to direct calls, sealed switches, argument decision DAGs, fused receiver/argument plans, or live world lookup. That keeps semantic correctness stable while making the optimizer replaceable—and it fits the current incremental architecture's `Relowered` boundary extremely well.

That is the architecture I would encode in the four specification files before any implementation-plan document is written.