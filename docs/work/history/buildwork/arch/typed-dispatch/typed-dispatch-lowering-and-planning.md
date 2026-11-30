# Typed Dispatch Lowering and Planning

**Status:** architectural specification  
**Suite:** Telos Typed Dispatch Architecture  
**Semantic authority:** normative for the semantic-to-executable boundary and dispatch-plan correctness; representation examples are non-normative unless marked otherwise  
**Repository integration baseline:** `next` at `670be33f2866eb512e8804f2260a2a579b901377`  
**Supersedes:** `dispatch-planning.md`  
**Companion specifications:** `typed-dispatch-model.md`, `route-composition-and-application.md`, `typed-dispatch-artifacts-and-incrementality.md`, `dispatch-worlds-and-runtime.md`  
**Research rationale:** `research-report-typed-route-sets-and-static-dispatch-planning.md`

This specification defines the executable projection of already-certified typed dispatch. It does not define source route formation, coherence, trait requirement satisfaction, route-wide generic inference, caller coverage, or runtime-world publication. Those are upstream semantic or downstream runtime responsibilities.

The keywords **MUST**, **MUST NOT**, **SHOULD**, **SHOULD NOT**, and **MAY** are normative in the usual RFC sense.

---

## 1. Governing rule

**TD-PLAN-AUTHORITY.** Dispatch planning is optimization over semantic dispatch products. A planner may reduce, encode, share, or specialize a dispatch function, but it MUST NOT establish a semantic fact that the checker has not already established.

The canonical flow is:

```text
EffectiveRouteTemplate
        │
        ├── receiver/evidence specialization
        ▼
RouteInstantiation
        │
        ├── caller argument region A
        ├── one fixed generic environment G
        └── semantic coverage/result proof
        ▼
RouteApplication
        │
        ▼
ModuleLoweringSemantics::RouteInvoke
        │
        ▼
DispatchPlanner
        │
        ├── Direct
        ├── SharedPlan
        ├── ResidualPlan
        ├── GuardedDirect
        ├── LiveEntry
        └── DynamicBoundary
        ▼
ExecutableSemanticPool
        │
        ▼
compact bytecode index
```

**TD-PLAN-NO-RESOLVE.** Lowering and planning MUST NOT rediscover route candidates, recompute coherence, infer a different generic environment, use expected result type to choose an arm, apply implicit conversions to make an arm viable, or break semantic ties by source order.

This mirrors the current bilateral lowering contract: semantic analysis publishes a complete semantic plan and lowering executes that plan instead of repeating viability/preference analysis.

---

## 2. Inputs owned by semantic analysis

The planner consumes the products defined by the companion semantic specifications.

### 2.1 Effective route template

An `EffectiveRouteTemplate` is the reusable semantic route contract after inheritance, inherent/conditional contribution composition, trait/conformance contribution composition, coherence, monotonicity, and runtime-testability certification.

The planner may read:

- canonical arm order;
- semantic specificity ordering;
- certified runtime-testable parameter regions;
- route contract fingerprint;
- receiver-independent conditional structure;
- source-to-arm/executable binding references needed for relocation.

The planner MUST NOT change any of those facts.

### 2.2 Route instantiation

A `RouteInstantiation` fixes receiver/evidence specialization and exposes the active arm subset for that specialization.

**TD-PLAN-INSTANTIATION.** Planner receiver specialization MUST consume a semantic `RouteInstantiation` or an equivalent checker-produced projection. It MUST NOT decide conditional inherent applicability, conformance evidence, or receiver generic specialization from runtime dictionaries or source syntax.

### 2.3 Route application

A `RouteApplication` is the primary send-site planning input. Conceptually it contains:

```rust
// Illustrative shape.
pub struct RouteApplication {
    pub instantiation: RouteInstantiationRef,
    pub caller_arguments: TypeId,
    pub fixed_generics: RouteGenericArguments,
    pub result: TypeId,
    pub coverage: RouteCoverageCertificate,
    pub statically_selected_arm: Option<RouteArmId>,
    pub residual: DispatchResidual,
}
```

The planner may trust that:

1. the effective template is coherent;
2. the route instantiation is semantically applicable to the receiver specialization;
3. `G` has already been fixed for a typed selecting send;
4. coverage has been established where the send contract requires it;
5. `result` is the caller-visible type;
6. `statically_selected_arm`, when present, is unique for every runtime state admitted by the application;
7. the residual contains only distinctions that remain genuinely runtime-dependent.

**TD-PLAN-APPLICATION-SEALED.** No planner optimization may widen the runtime region described by a `RouteApplication` or discard a residual state that the semantic application admits.

---

## 3. Lowering projection

The current compiler already carries checker-produced execution facts through `ModuleLoweringSemantics`, including bilateral plans, conditional invocations, trait invocations, certified type tests, detached methods, and resolved invocations.

Typed dispatch extends this architecture rather than creating a parallel lowering database.

### 3.1 Route invocation attachment

Add a route-selecting lowering attachment conceptually equivalent to:

```rust
// Illustrative shape.
pub struct RouteInvocationLoweringSpec {
    pub application: Arc<RouteApplication>,
    pub entry: DispatchEntryId,
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
}
```

and one lowering-site classification:

```rust
// Illustrative only.
enum LoweringSiteKind {
    // existing kinds ...
    RouteInvoke,
}
```

**TD-PLAN-LOWERING-ATTACH.** A checked typed route send that still requires route semantics at execution MUST cross the checker/compiler boundary as an explicit route-invocation semantic attachment.

**TD-PLAN-RESOLVED-REUSE.** An invocation proven to one exact executable arm MAY project to the existing exact/resolved invocation path when doing so preserves all call-environment and world assumptions. The compiler SHOULD reuse the existing resolved-invocation machinery rather than wrapping an unconditional one-arm call in a one-node route plan.

### 3.2 Source ranges are attachment keys, not semantic identity

Current lowering structures commonly key attachments by `LoweringSite` or `SourceRange`. Typed route lowering may follow that pattern for AST-to-product attachment.

**TD-PLAN-SITE-NOT-IDENTITY.** A source range or lowering site MUST NOT become the semantic identity of a route, arm, plan contract, or executable binding. It is only an attachment coordinate within one compiled body.

---

## 4. Planner products

The architecture distinguishes a reusable **generic route plan** from a **send-site strategy**.

### 4.1 Generic route plan

A generic route plan represents the canonical executable selection function for one route template or one receiver-instantiated route family before call-site static pruning.

```rust
// Illustrative shape.
pub struct GenericDispatchPlan {
    pub route: RouteContractFingerprint,
    pub discriminating_slots: DispatchSlotSet,
    pub predicates: PackedPredicateTable,
    pub graph: PackedDispatchGraph,
    pub arm_bindings: RouteArmBindingTable,
    pub plan_fingerprint: DispatchPlanFingerprint,
}
```

**TD-PLAN-GENERIC-FIRST.** When several call sites share the same effective route semantics, the compiler SHOULD construct or intern one generic plan and derive site-specialized plans by partial evaluation rather than independently rebuilding equivalent decision graphs for every call site.

This is an optimization requirement, not a semantic requirement: a producer may choose not to share a tiny plan when measurement shows sharing costs more than duplication.

### 4.2 Send-site strategy

A send site stores a small strategy selecting how to execute its already-certified application.

```rust
// Illustrative shape.
pub enum DispatchStrategy {
    Direct {
        arm: ExecutableRouteArmIndex,
    },
    SharedPlan {
        plan: ExecutableDispatchPlanId,
        root: ExecutableDispatchNodeId,
    },
    ResidualPlan {
        plan: ExecutableDispatchPlanId,
    },
    GuardedDirect {
        arm: ExecutableRouteArmIndex,
        assumptions: Box<[ExecutableDispatchAssumption]>,
        fallback: ExecutableDispatchPlanId,
    },
    LiveEntry {
        entry: ExecutableDispatchEntryRef,
        fallback: ExecutableDispatchPlanId,
    },
    DynamicBoundary {
        contract: ExecutableDynamicDispatchContract,
    },
}
```

The exact enum is non-normative. The distinction among direct, planned, assumption-guarded, receiver-live, and dynamic-boundary execution is normative.

**TD-PLAN-STRATEGY-SEMANTICS.** Every strategy MUST implement the same semantic selector for every runtime state admitted by its `RouteApplication`.

---

## 5. Permanent reference selector

A deliberately simple selector is required as the executable correctness oracle.

```rust
// Illustrative API.
pub fn reference_select_arm(
    instantiation: &RouteInstantiation,
    fixed_generics: &RouteGenericArguments,
    runtime_arguments: &[RuntimeTypeRef],
) -> Result<RouteArmId, RouteSelectionFailure>;
```

Its abstract algorithm is:

1. use the already-fixed receiver instantiation and active-arm set;
2. substitute receiver specialization and fixed `G` into each active arm domain;
3. retain each arm whose complete parameter pack admits the reified runtime arguments;
4. choose the unique least admitting arm under semantic pointwise specificity;
5. for dynamic/probe boundaries only, produce the specified miss verdict if no arm admits.

**TD-PLAN-REFERENCE-SIMPLE.** The reference selector MAY be a linear scan and MAY use slower canonical semantic helpers. It exists for correctness and testing, not as the production fast path.

**TD-PLAN-REFERENCE-NO-AMBIGUITY.** For an ordinary certified selecting route, the reference selector MUST NOT contain a runtime ambiguity-resolution policy. A reachable ambiguity is an internal compiler/runtime defect because semantic certification forbids it.

---

## 6. Planner correctness equation

For every runtime state admitted by the semantic send contract:

```text
reference selector
    == generic route plan
    == partially evaluated site plan
    == cold-source executable
    == source-free reconstructed executable
    == warm-incremental reused/relowered executable
    == cached runtime selection
```

**TD-PLAN-CORRECTNESS-EQUATION.** Cache hits, plan sharing, branch ordering, table selection, and world guards may change cost only; they MUST NOT change the selected `RouteArmId` or dynamic-boundary failure verdict.

This equation is the primary executable verification contract.

---

## 7. Route-local executable arm indices

Stable semantic identities are too large and expensive to duplicate throughout executable decision nodes.

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ExecutableRouteArmIndex(pub u16);
```

A producer MAY widen this to `u32` when a route exceeds a 16-bit local index space.

**TD-PLAN-LOCAL-INDEX.** Decision-graph leaves, compact tables, PIC entries, and per-plan candidate sets SHOULD use dense route-local arm indices. `StableRouteArmRef` and `RouteArmId` remain at semantic/artifact boundaries and in diagnostics, not in every runtime node.

**TD-PLAN-LOCAL-INDEX-CANONICAL.** The mapping from canonical arm order to local executable index MUST be deterministic for a given executable producer/version and MUST be recorded in the plan's arm-binding table.

---

## 8. Exact arm executable binding

Route selection returns an arm, not a selector.

Conceptually:

```rust
pub struct ExecutableArmBinding {
    pub stable_arm: RuntimeStableRouteArmRef,
    pub target: ExecutableInvocationTarget,
    pub call_environment_recipe: Option<RuntimeCallEnvironmentRecipe>,
}
```

**TD-PLAN-ARM-BINDING.** Every executable route arm MUST have an exact executable binding reachable from its route-local arm index.

**TD-PLAN-NO-SELECTOR-RECOVERY.** After route selection has chosen an arm, execution MUST NOT recover that arm's implementation by performing selector lookup. Selector lookup identifies the route entry; exact arm binding identifies the implementation.

This requirement is necessary because multiple arm implementations deliberately share one selector entry.

---

## 9. Decision graph semantics

The general executable representation is a decision DAG, not source-order scanning and not an eagerly materialized Cartesian matrix.

A construction representation may be rich:

```rust
// Planning IR; non-normative.
pub enum BuildNode {
    Test {
        operand: DispatchOperand,
        predicate: RuntimeTypePredicatePlan,
        yes: BuildNodeId,
        no: BuildNodeId,
    },
    Select(ExecutableRouteArmIndex),
    DynamicFailure(DynamicRouteFailure),
}
```

where:

```rust
pub enum DispatchOperand {
    Receiver,
    Argument(u16),
}
```

**TD-PLAN-DAG.** Shared subproblems SHOULD be represented once. A planner SHOULD hash-cons or otherwise deduplicate equivalent residual candidate states when doing so reduces plan size.

**TD-PLAN-TYPED-NO-MISS.** A typed selecting plan with proven complete coverage MUST NOT contain an ordinary no-matching-arm terminal for an admitted state. Such a terminal is permitted only for dynamic/probe boundaries or as an unreachable corruption trap.

---

## 10. Rich construction IR versus packed executable IR

Planner implementation convenience must not force object-heavy runtime plans.

**TD-PLAN-PACKED-RUNTIME.** The final executable plan SHOULD use compact contiguous storage for nodes, predicates, leaves, and arm bindings. Rich enums, `Arc` graphs, hash maps, and proof objects used during construction SHOULD be removed or interned before publication to runtime code unless the runtime genuinely benefits from them.

An illustrative packed node might be:

```rust
#[repr(C)]
struct PackedDispatchNode {
    opcode_operand: u32,
    predicate: u32,
    yes: u32,
    no_or_leaf: u32,
}
```

No exact byte size or bit layout is normative.

**TD-PLAN-NO-HEAP-PER-NODE.** A published plan SHOULD NOT require one heap allocation per decision node.

---

## 11. Predicate authority

Route selection is a runtime membership problem over types whose testability was already certified semantically.

The current compiler publishes checker-certified `TypeTestLoweringSpec` / `TypeTestLoweringOperation` products for `is` / `is not` and explicitly prevents the compiler from rediscovering membership semantics.

**TD-PLAN-TEST-AUTHORITY.** Typed-route predicates MUST be derived from the same certified runtime type-membership authority. The planner and VM MUST NOT define a route-specific subtype/membership language with divergent semantics.

A portable planning predicate may distinguish cheap specialized cases:

```rust
pub enum RuntimeTypePredicatePlan {
    ExactNominal { declaration: StableDeclarationRef },
    NominalAncestry { declarations: Box<[StableDeclarationRef]> },
    VariantTag { /* stable variant identity */ },
    Membership { test: PortableTypeTestPlan },
}
```

After relocation, exact-class or tag predicates may use compact runtime IDs.

**TD-PLAN-PREDICATE-STRENGTHEN.** The planner MAY replace a general membership test with a cheaper predicate only when semantic equivalence over the current residual region is proven.

---

## 12. Discriminating slots

A runtime type is read only when it can affect selection.

**TD-PLAN-DISCRIMINATING-SLOTS.** The planner MUST restrict its cache keys and decision tests to receiver/argument slots that distinguish two or more still-possible semantic outcomes.

Examples:

```text
f(Int, Context)
f(Float, Context)
```

Only slot 0 discriminates.

```text
put(key: String, value: Int)
put(key: Symbol, value: Int)
```

Only `key` discriminates.

Under the ratified route rules, fixed rest/labeled-rest regions are not discriminators and MUST NOT be added to selection cache keys solely because the invocation physically carries them.

---

## 13. Static pruning and partial evaluation

Before publishing a send-site plan, the planner narrows the generic route plan to the already-certified application region.

It may remove:

- receiver regions excluded by the `RouteInstantiation`;
- arms excluded by the application residual;
- conditions already proven true or false;
- predicates implied by caller-static facts;
- slots whose remaining candidate parameter types are equivalent;
- fallback leaves that cannot be least for any admitted state.

**TD-PLAN-PRUNE-SOUND.** Pruning MUST preserve selection for every admitted runtime state.

**TD-PLAN-RESIDUAL-FIRST.** If `RouteApplication::residual` already publishes the surviving candidate arms and discriminating slots, the planner SHOULD consume those facts directly rather than rescan the entire effective route template and repeat semantic relation work.

---

## 14. Exact receiver specialization

When semantic analysis proves an exact receiver specialization, entry lookup can often be removed from the site plan.

**TD-PLAN-RECEIVER-EXACT.** Exact receiver specialization MAY eliminate live receiver-entry lookup only when all behavior facts required by the direct/plan target are protected by the application's explicit world/route assumptions.

If the argument residual also selects one arm, the site may be `Direct`.

If several arms remain, the site may execute an argument-only decision plan.

This is partial evaluation of the canonical dispatch function, not a separate call semantic.

---

## 15. Sealed receiver specialization

A finite sealed receiver domain permits fused receiver-and-argument planning.

For example:

```text
receiver exact FastProcessor?
    yes -> argument discriminator A
    no  -> receiver exact SafeProcessor?
              yes -> argument discriminator B
              no  -> ...
```

**TD-PLAN-RECEIVER-SEALED.** A sealed-domain plan MUST depend on the semantic sealed-hierarchy fingerprint/assumption that justified finite enumeration. Runtime observation that “no other subclasses currently exist” is never sufficient.

**TD-PLAN-FUSE.** Receiver and argument tests MAY be fused into one DAG when that reduces work. The fused graph still implements receiver-first semantic dispatch: it must be observationally equivalent to first selecting the effective receiver route and then selecting the least admitting argument arm.

---

## 16. Open receiver specialization

Open receiver domains cannot generally be enumerated.

**TD-PLAN-RECEIVER-OPEN.** For an open receiver region, a site plan MUST retain live entry resolution unless another independently valid semantic fact (for example final entry identity plus compatible world assumption) proves the same entry for all admitted receivers.

The planner MUST NOT infer closure from the current heap, current package graph, or lack of observed subclasses.

---

## 17. Fixed generic environment

For typed selecting sends, semantic analysis has already established one generic environment `G` before arm selection.

**TD-PLAN-FIXED-G.** The planner MUST treat `G` as input. It MUST NOT infer or retry `G` per candidate arm.

A plan may specialize predicates after substituting `G` into arm domains.

**TD-PLAN-G-CACHE-KEY.** If different runtime generic environments can reach the same shared route-head plan and change arm admission, the relevant canonical runtime generic-environment identity MUST participate in plan/cache discrimination. If `G` is compile-time fixed for a site, it SHOULD be compiled into the site plan and omitted from the hot cache key.

---

## 18. Dynamic generic inference

A dynamic send may cross a boundary where `G` is absent and must be inferred from reified runtime inputs according to the semantic dynamic-generic-inference contract.

**TD-PLAN-DYNAMIC-G-SEPARATE.** Runtime generic inference is a distinct executable stage from arm selection. It computes one `G`, after which ordinary route selection proceeds under that `G`.

**TD-PLAN-DYNAMIC-G-NO-BACKTRACK.** Dynamic inference MUST NOT try one generic assignment for one arm and a different assignment for another arm.

A runtime may cache successful or failed inference by the exact semantic inputs defined by the dynamic contract.

---

## 19. Conditional applicability

Conditional inherent contributions are filtered by exact receiver specialization before argument arm selection.

**TD-PLAN-CONDITIONAL-ORDER.** A plan MUST preserve this semantic order even if it fuses guard and argument tests physically.

**TD-PLAN-CONDITIONAL-PROOF.** A send-site application that has already proven a conditional contribution applicable or inapplicable MAY remove the corresponding runtime guard. A planner MUST NOT independently prove applicability from source constraints or ad hoc runtime checks.

---

## 20. Trait and existential dispatch

Trait/conformance dispatch may select a route witness rather than one callable.

**TD-PLAN-TRAIT-WITNESS.** Lowering of a route-valued trait requirement MUST carry the semantic witness route identity/evidence into the executable projection; it MUST NOT collapse the witness to one arbitrary callable before runtime argument selection.

An ordinary one-arm witness continues to use the existing trait invocation path.

Existential dispatch may carry conformance evidence and a route witness in its packed runtime environment. The route head/plan selected from that evidence obeys the same reference selector and exact-arm binding rules as inherent routes.

---

## 21. Route-head planning

A multi-arm entry installed in a runtime world needs an executable route head that covers every runtime argument state admitted by that effective entry.

**TD-PLAN-HEAD-COMPLETE.** A generic route-head plan MUST be complete for its published route contract, not only for the static region of one caller.

A route head may point directly at a generic plan plus arm-binding table, or it may embed an equivalent compact decision representation. There MUST be only one executable authority for a particular head in a published world.

---

## 22. One-arm preservation

**TD-PLAN-SINGLE-UNCHANGED.** An unconditional one-arm route MUST compile through the existing ordinary exact/method invocation path when no other route-specific runtime work remains.

It MUST NOT allocate a route-head object, perform argument type discrimination, or populate route-selection cache state merely because the source callable participates in the generalized route semantic model.

A conditional one-arm entry may still require conditional applicability machinery, but it does not require a multi-arm selection graph.

This is a release-level performance invariant.

---

## 23. Direct binding

A direct strategy is valid when the semantic application proves every admitted runtime state reaches one exact arm and any receiver/world assumptions required for that conclusion are represented explicitly.

**TD-PLAN-DIRECT-PROOF.** A planner MUST NOT direct-bind merely because one arm is statistically likely, currently first, or currently the only observed implementation.

**TD-PLAN-DIRECT-BINDING-WORLD.** Proving one semantic `RouteArmId` for a call site eliminates *arm selection*; it does not automatically freeze that arm's executable body across future dispatch worlds. A direct site MUST either (a) resolve the selected stable arm through the captured world's exact arm-binding authority, or (b) use an already-relocated executable target protected by an explicit exact-world/arm-binding assumption whose invalidation is checked before a newer world is published. A body-only replacement that preserves the route contract must therefore be visible to new sends unless the language operation is explicitly a frozen exact-method invocation.

This distinction is especially important for module-function routes and devirtualized class routes: semantic directness and executable-binding permanence are separate properties.

A direct strategy may depend on assumptions such as:

```text
ExactReceiver(C)
SealedHierarchy(H)
FinalEntry(E)
RouteContractFingerprint(F)
ConditionalApplicability(P)
```

The runtime-world specification defines how loaded assumptions remain valid across publication.

---

## 24. Guarded direct binding

A guarded direct strategy optimizes the common case while retaining a semantically complete fallback.

**TD-PLAN-GUARDED-DIRECT.** Every guard MUST correspond to an explicit semantic/world assumption with a precise runtime validation mechanism. Failure of the guard MUST transfer to a fallback plan that implements the same `RouteApplication` contract.

A raw pointer equality or `world_version` check MAY be used as an implementation of a validated world assumption, but it is not itself the semantic assumption.

---

## 25. Live-entry strategy

A live-entry strategy retains receiver/selector resolution in the captured `DispatchWorld` and then executes the returned ordinary method or route head.

**TD-PLAN-LIVE-ENTRY.** Open-world receiver behavior that cannot be statically fixed MUST use the captured runtime world's entry authority. It MUST NOT consult mutable `ClassObject::methods` as a second behavior database in the target runtime architecture.

---

## 26. Dynamic-boundary strategy

Dynamic sends may admit failure states that typed selecting sends rule out statically.

A dynamic executable contract must retain:

- selector-entry contract;
- runtime generic inference recipe when `G` is absent;
- argument membership/selection plan;
- expected result boundary check where required by dynamic typing;
- route-miss versus selector-miss behavior;
- interception/proxy obligations defined by the language.

**TD-PLAN-DYNAMIC-NO-RESULT-SELECT.** Expected result type may validate a selected dynamic result, but MUST NOT participate in choosing the route arm.

---

## 27. Bilateral dispatch integration

Bilateral dispatch remains an outer semantic protocol. A bilateral candidate may itself resolve to an ordinary multi-arm route.

Conceptually:

```text
bilateral candidate selection
        ↓
selected receiver + selector entry
        ↓
route selection for that entry
        ↓
exact arm activation
```

**TD-PLAN-BILATERAL-OUTER.** Route planning MUST NOT fold bilateral candidate viability/preference back into route-arm specificity. The two semantic layers remain separate even when their executable control flow is fused.

A `TryInvokeExact`/unsupported-sentinel style bilateral probe may invoke a route plan internally, but a route miss that is semantically a bilateral decline must remain distinguishable from an ordinary typed route error.

---

## 28. ExecutableSemanticPool integration

The current `Chunk` already owns a typed `ExecutableSemanticPool` for executable semantic side tables. Typed dispatch extends it.

Conceptually:

```rust
pub struct ExecutableSemanticPool {
    // existing fields ...
    pub route_plans: Vec<ExecutableDispatchPlan>,
    pub route_heads: Vec<ExecutableRouteHeadSpec>,
    pub route_invocations: Vec<ExecutableRouteInvocation>,
    pub route_arm_bindings: Vec<ExecutableArmBinding>,
    pub route_predicates: Vec<ExecutableTypePredicate>,
}
```

The exact split of vectors is implementation-specific.

**TD-PLAN-POOL.** Executable route metadata SHOULD live in the existing typed executable semantic side-table architecture, not in a parallel untyped plan registry.

**TD-PLAN-POOL-INDEX.** Bytecode SHOULD refer to route execution metadata by compact pool index rather than embedding semantic proof objects or stable route identities inline at every call site.

---

## 29. Bytecode integration

The bytecode surface should remain small.

A conceptual instruction is:

```rust
Bytecode::InvokeRoute { spec: u16 }
```

The referenced executable spec determines direct/planned/guarded/live/dynamic execution.

**TD-PLAN-OPCODE-MINIMAL.** The compiler SHOULD prefer one or a very small number of route invocation opcodes over separate opcodes for every optimization strategy.

**TD-PLAN-OPCODE-NO-SEMANTICS.** Bytecode opcode choice MUST NOT become semantic authority. Different compiler versions may choose different executable strategies for the same `RouteApplication`.

---

## 30. Ordinary inline-cache preservation

Current ordinary `Bytecode::Invoke` sites have a compact monomorphic `InlineCache { class, method, version }`, and `Chunk` deliberately keeps global caches in a separate parallel table rather than widening every cache slot.

Typed routes should preserve that discipline.

**TD-PLAN-CACHE-SEPARATE.** Route-specific cache entries MUST NOT widen every ordinary method inline-cache slot. Route sends SHOULD use a separate cache table or route-executable side table paid only by sites that need it.

**TD-PLAN-ORDINARY-IC.** The one-arm ordinary method path MUST remain eligible for the existing compact ordinary cache strategy during migration and for an equally compact world-aware strategy in the target runtime.

---

## 31. Route-selection caches

A route-selection cache records only information that can affect arm selection.

A conceptual key may include:

```text
route-head/plan identity
exact runtime receiver specialization when not already fixed
exact runtime type IDs for discriminating argument slots
fixed/runtime generic-environment identity when relevant
conditional applicability generation/identity when not implicit in world/head
```

**TD-PLAN-CACHE-EXACT.** Cache key equality MUST imply identical route-selection semantics for the cached plan.

**TD-PLAN-CACHE-MINIMAL.** Values that cannot affect selection SHOULD NOT be part of the key.

**TD-PLAN-CACHE-MISS.** Dynamic route misses MAY be cached only when the captured world and dynamic generic/argument state make the miss stable.

---

## 32. Call-site polymorphic inline caches

A route call-site PIC may memoize a small number of frequently observed receiver/argument type states.

**TD-PLAN-PIC-DERIVED.** PIC entries are runtime performance state. They are not semantic products, are not persisted in `.telosc`, and MUST validate against the captured world/plan identity that authorizes them.

A PIC hit may jump directly to an exact arm binding when its key proves the same selection as the plan.

A PIC miss falls through to the generic/residual plan and may refill the PIC.

---

## 33. Dense tables and finite domains

Small sealed domains can sometimes use a compact table or switch instead of a decision DAG.

**TD-PLAN-REPRESENTATION-CHOICE.** Table, switch, DAG, linear tiny-plan, and direct representations are interchangeable executable encodings only when they implement the same reference selector.

**TD-PLAN-NO-CARTESIAN-DEFAULT.** The planner MUST NOT materialize the full Cartesian product of receiver and argument runtime types by default. Finite table expansion is appropriate only when bounded domain size and measured representation cost justify it.

The 64-atom semantic coverage limit does not imply that the runtime must allocate 64 table rows; coverage proof structure and executable plan structure are distinct.

---

## 34. Predicate cost model

Planner branch ordering may use a deterministic cost model.

Useful relative predicate categories include:

```text
exact runtime type/class identity
variant tag
small nominal ancestry test
sealed-domain tag/table lookup
conformance witness identity
applied-generic specialization check
general reified membership test
```

**TD-PLAN-COST-NONSEMANTIC.** Predicate cost affects only plan shape. It MUST NOT affect semantic arm precedence.

**TD-PLAN-COST-DETERMINISTIC.** For reproducible builds, the planner's cost/tie-break policy MUST be deterministic for a fixed producer version and semantic input. Source declaration order MUST NOT be the tie-breaker.

---

## 35. Plan construction algorithm

A recommended planner algorithm is:

1. obtain the canonical active candidate set from semantic input;
2. if one arm is statically selected, emit `Direct` or `GuardedDirect` according to assumptions;
3. substitute fixed receiver and `G` information into certified arm predicates;
4. remove semantically impossible arms/tests using the application residual;
5. compute discriminating slots;
6. choose a canonical candidate predicate whose true/false branches reduce the residual candidate state;
7. recursively build both states;
8. hash-cons equivalent states/subgraphs;
9. convert leaves to dense arm indices;
10. pack/intern predicates and nodes;
11. validate the plan against the reference selector over available finite/exhaustive test regions and structural invariants;
12. publish the plan in the executable semantic pool.

This algorithm is advisory except where separately normed.

**TD-PLAN-NO-SEMANTIC-BACKTRACK.** Search over executable plan shapes may backtrack for optimization, but MUST NOT backtrack over semantic arm viability, generic inference, or result typing.

---

## 36. Plan fingerprints

Dispatch plan fingerprints belong to the executable layer.

A plan fingerprint should include:

```text
semantic input fingerprint
planner producer/version fingerprint
plan representation version
portable predicate representation version
arm-binding relocation basis
```

It should exclude process-local cache contents and runtime object handles.

**TD-PLAN-FINGERPRINT-ONEWAY.** A dispatch plan fingerprint may depend on semantic fingerprints; semantic route fingerprints MUST NOT depend on a dispatch plan fingerprint.

This preserves the one-way semantic-to-executable architecture.

---

## 37. Artifact relationship

Executable plans may be stored in executable artifacts when the artifact format supports their portable predicates/bindings.

**TD-PLAN-ARTIFACT-OPTIONAL.** Source-free compilation correctness MUST NOT depend on persisting a particular plan. If a compatible plan is unavailable, the compiler may deterministically regenerate one from reconstructed semantic route products.

**TD-PLAN-ARTIFACT-VALIDATE.** A persisted plan may be reused only when its semantic input fingerprint, producer/representation versions, and relocation dependencies validate.

A stale planner version causes relowering/replanning, not semantic rechecking unless semantic dependencies are also stale.

---

## 38. Planner budgets

Plan construction must be bounded independently of semantic admission budgets.

Recommended deterministic limits include:

- maximum construction states;
- maximum published nodes;
- maximum distinct predicates;
- maximum recursive planning depth;
- maximum dense-table cells;
- maximum optimization work before falling back to a simpler correct representation.

**TD-PLAN-BUDGET-FALLBACK.** Exhausting an optimization budget MUST NOT turn a semantically valid route into a compile error if a simpler bounded correct plan (for example canonical linear predicate selection over the certified arm set) is available.

**TD-PLAN-BUDGET-NO-RUNTIME-AMBIGUITY.** A fallback plan still relies on prior semantic coherence; it may be slower but MUST NOT introduce runtime ambiguity handling.

---

## 39. Memory and allocation requirements

**TD-PLAN-COMPILE-MEMORY.** Planning SHOULD avoid O(number of call sites × full route graph) memory growth by sharing generic plans and partially evaluating via compact roots/residuals where profitable.

**TD-PLAN-RUNTIME-ALLOC.** A warmed selecting route send SHOULD perform arm selection without heap allocation. Runtime argument type inspection, cache probing, decision-graph traversal, and exact arm binding should operate on existing runtime values and compact plan state.

**TD-PLAN-PREDICATE-INTERN.** Repeated executable predicates SHOULD be interned or otherwise shared within a plan/pool when their representation cost is material.

---

## 40. Diagnostics and failures

Planner failures fall into three categories:

1. **semantic inconsistency** — semantic input claims impossible facts, e.g. a covered typed application whose reference selector finds no arm;
2. **executable unsupported** — a certified semantic runtime predicate has no executable lowering implementation;
3. **optimization exhaustion** — preferred plan construction exceeds a planner budget.

**TD-PLAN-FAILURE-CLASSIFY.** These categories MUST remain distinct. Semantic inconsistency is an internal compiler error; executable unsupported is an implementation completeness failure; optimization exhaustion should use a correct fallback when available.

User-facing route ambiguity, generic disagreement, uncovered typed calls, and non-testable discriminators belong upstream in semantic diagnostics, not in the planner.

---

## 41. Differential verification

Every optimized representation is tested against the reference selector.

Required test classes include:

- one-arm ordinary routes;
- ordered chains (`Any`, `Number`, `Int`);
- disjoint siblings;
- explicit multi-parameter meets;
- generic routes under multiple fixed `G` values;
- conditional contribution activation/deactivation;
- exact, sealed, and open receiver domains;
- route-valued trait witnesses;
- dynamic misses;
- source build versus source-free artifact reconstruction;
- cold versus warm incremental relowering;
- cache cold/hit/eviction states.

**TD-PLAN-DIFFERENTIAL.** For every generated runtime state in a test, optimized selection and reference selection MUST agree on exact `RouteArmId` or exact dynamic failure class.

**TD-PLAN-FINITE-EXHAUSTIVE.** Small sealed products SHOULD be exhaustively enumerated in tests because they provide especially strong coverage of decision-DAG/table transformations.

---

## 42. Determinism

**TD-PLAN-DETERMINISTIC.** Given identical canonical semantic input, planner producer version, and target configuration, plan construction MUST produce deterministic executable semantics independent of hash iteration order, source arm order, thread scheduling, or cache history.

Determinism requires canonical ordering of:

- arm binding tables;
- predicate interning;
- equal-cost predicate choices;
- graph serialization;
- assumption arrays;
- plan-pool publication.

Byte-for-byte artifact determinism remains subject to the artifact specification's broader deterministic encoding contract.

---

## 43. Performance observability

Typed dispatch should expose counters sufficient to distinguish semantic cost from planning and runtime cost.

Recommended planner counters:

```text
RoutePlansBuilt
RoutePlansReused
RoutePlanPartialEvaluations
RoutePlanDirectSites
RoutePlanGuardedDirectSites
RoutePlanNodesBuilt
RoutePlanNodesPublished
RoutePlanPredicatesPublished
RoutePlanHashConsHits
RoutePlanBudgetFallbacks
```

Recommended runtime counters are owned by the runtime specification but should distinguish entry-cache, route-selection-cache, PIC, generic-inference, and plan traversal behavior.

**TD-PLAN-METRICS-NONSEMANTIC.** Observability instrumentation MUST NOT participate in selection semantics or persisted semantic fingerprints.

---

## 44. Repository integration map

This section is an implementation mapping for the audited baseline and is not timeless language semantics.

| Current seam | Target use |
|---|---|
| `telos-core/src/modules/semantic_lowering.rs::ModuleLoweringSemantics` | add route invocation/application attachments; retain existing no-rediscovery discipline |
| `ResolvedInvocationSpec` | reuse for exact selected arm/direct call when assumptions permit |
| `ConditionalInvocationSpec` | migrate from single `CallableId` to route-aware conditional invocation when multiple arms can remain |
| `TraitInvocationSpec` | permit route-valued requirement witness projection |
| `TypeTestLoweringSpec` | canonical source for executable membership predicates |
| `bilateral_plans` | precedent and outer integration boundary |
| `detached_methods: BTreeMap<CallableId, ...>` | migrate source-body key to `SourceCallableId` |
| `resolved_invocations` | remain exact-call path |
| `telos-core/src/chunk.rs::ExecutableSemanticPool` | own route plans/heads/invocations/bindings/predicates |
| `Chunk::caches` | retain compact ordinary invoke cache; do not widen for routes |
| bytecode invocation machinery | add compact route invocation index, not semantic rediscovery |

---

## 45. Required executable data relationships

The target executable graph contains these relationships:

```text
RouteInvocationSpec
    │
    ├── DispatchStrategy
    │       ├── direct arm index
    │       └── plan/root index
    │
    ▼
ExecutableDispatchPlan
    │
    ├── predicate table
    ├── packed decision nodes
    └── route-local arm indices
             │
             ▼
      ExecutableArmBinding
             │
             ├── exact target
             └── call-environment recipe
```

**TD-PLAN-BINDING-COMPLETE.** Every leaf reachable from a published plan MUST reference an executable arm binding present in the same executable authority or a validated relocation target.

---

## 46. Interaction with reflection

Planner representation is not reflective language semantics.

**TD-PLAN-REFLECTION-HIDDEN.** Reflection may expose route contracts, arms, signatures, and stable semantic metadata, but MUST NOT expose decision-node ordering, cache entries, predicate costs, or planner heuristics as semantic route structure.

A debugging/profiling API may expose plan diagnostics explicitly as implementation data, provided users cannot depend on it as dispatch meaning.

---

## 47. Interaction with interception/proxies

Typed interception receives the semantic invocation contract selected by the language's interception rules.

**TD-PLAN-INTERCEPTION-BOUNDARY.** A planner MUST NOT bypass an interception/proxy boundary merely because it can prove the eventual route arm, unless the language/interception specification explicitly proves that such bypass is observationally equivalent.

When interception forwards/proceeds to an ordinary target send, that target send uses its own planned route execution in the captured world described by the runtime specification.

---

## 48. Security and robustness of executable plans

Portable or reconstructed executable plans are untrusted artifact input until validated.

Validation MUST check at least:

- node indices in bounds;
- predicate indices in bounds;
- arm indices in bounds;
- no invalid opcode/tag;
- graph traversal cannot access arbitrary memory;
- dynamic failure terminals only where allowed;
- executable target relocation is authorized;
- collection sizes respect artifact allocation limits;
- fingerprints/producer versions match reuse policy.

**TD-PLAN-VALIDATE-STRUCTURE.** The VM MUST NOT execute malformed artifact plan bytes without structural validation or trusted reconstruction into validated in-memory form.

---

## 49. Normative invariants

An implementation conforming to this specification preserves all of the following:

1. **TD-PLAN-AUTHORITY:** planning optimizes certified semantics.
2. **TD-PLAN-NO-RESOLVE:** no second overload/route solver exists in lowering or runtime planning.
3. **TD-PLAN-CORRECTNESS-EQUATION:** every executable form agrees with the reference selector.
4. **TD-PLAN-LOCAL-INDEX:** hot executable structures use dense local arm identities where practical.
5. **TD-PLAN-NO-SELECTOR-RECOVERY:** exact selected arms execute through exact bindings.
6. **TD-PLAN-TEST-AUTHORITY:** route tests reuse certified runtime membership semantics.
7. **TD-PLAN-FIXED-G:** typed selecting sends never infer `G` per arm.
8. **TD-PLAN-SINGLE-UNCHANGED:** ordinary one-arm sends remain ordinary.
9. **TD-PLAN-CACHE-SEPARATE:** route caches do not bloat ordinary inline-cache slots.
10. **TD-PLAN-POOL:** executable route metadata extends the existing typed semantic pool.
11. **TD-PLAN-BUDGET-FALLBACK:** planner optimization exhaustion prefers a correct bounded fallback over rejecting valid semantics.
12. **TD-PLAN-RUNTIME-ALLOC:** route selection is designed to be allocation-free on warmed paths.

---

## 50. Explicitly rejected designs

### 50.1 Source-order arm chain

Rejected. Source order is not semantic specificity and must not determine selection.

### 50.2 Per-arm generic inference

Rejected. One `G` is fixed before arm selection.

### 50.3 Expected-result-directed arm choice

Rejected. Result context checks the result; it does not select the route.

### 50.4 Planner-owned coherence

Rejected. The planner never repairs or resolves incoherent route sets.

### 50.5 Selector lookup after arm selection

Rejected. Several arms intentionally share one selector; exact arm binding is required.

### 50.6 One heap object per decision node

Rejected as the default runtime architecture. Construction IR may be rich; published plans should be compact.

### 50.7 Full Cartesian matrix by default

Rejected. Finite dense tables are a representation choice for small domains, not the universal model.

### 50.8 Route fields added to every ordinary inline cache

Rejected. Route-only state belongs in separate route cache structures.

### 50.9 Persisted PIC state as semantic artifact data

Rejected. PICs are process-local runtime performance state.

### 50.10 Planner version in semantic route fingerprint

Rejected. Executable optimization fingerprints depend on semantic input, never the reverse.

---

## 51. Verification gate for implementation

Before a typed-route planner is considered complete, the implementation must demonstrate:

```text
semantic attachment present
    ✓ lowering never scans source to rediscover arms

reference selector
    ✓ permanent correctness oracle

one-arm path
    ✓ same ordinary method lowering/cache class as non-route methods

multi-arm generic head
    ✓ compact executable plan
    ✓ exact arm binding
    ✓ no heap allocation on warmed selection

site specialization
    ✓ direct or smaller residual when semantically justified
    ✓ explicit assumptions when world-relative

artifacts
    ✓ source-free replan/reuse parity
    ✓ invalid plan cannot execute

caches
    ✓ cache hit equals reference selection
    ✓ ordinary cache footprint not widened

trait/conformance
    ✓ route-valued witness remains route-valued until selection

bilateral
    ✓ outer candidate semantics remain distinct from arm semantics
```

A performance optimization that cannot satisfy the reference-selector equation is not an optimization; it is a semantic defect and must be removed or fixed.
