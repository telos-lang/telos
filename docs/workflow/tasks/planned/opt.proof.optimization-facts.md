---
ticket_code: T0020
---

# opt.proof.optimization-facts — Project semantic authority into optimizer-consumable facts

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** compiler/lib/product_opt.rs::VirtualShapePlan and ActiveVirtualProduct already carry local shape information; they do not establish a portable optimization-fact contract.

**Remaining** Identify semantic owners for product and call projections, their identity and invalidation rules. Exercise unknown and stale facts and portable round trips without serializing VM handles.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Rank: **5 of 26**  
Priority: **P0**  
Estimated effort: **M–L**  
Expected benefit: **Strategic enabler**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Create a narrow projection layer that lets optimizers consume facts the semantic/compiler pipeline has already proven without re-running semantic lookup, guessing from syntax, or serializing VM-local state.

The facts answer:

> Is this transformation semantically authorized?

They do **not** answer:

> Is this transformation profitable?

Profitability remains owned by the optimizer/cost model.

## Architectural rule

```text
semantic/checker authority
        |
        v
stable lowering products
        |
        v
optimization-fact projection
        |
        +--> product optimizer
        +--> selected-call lowering
        +--> exact-call inliner
        +--> callable-capability virtualization
        +--> later numeric-range consumers
        |
        v
portable executable identities/recipes
        |
        v
VM-local preparation/cache/guards
```

No layer may smuggle `ObjRef`, runtime descriptor IDs, world generations, or process-local cache handles back into portable compiler authority.

## Existing authority to reuse

The repository already contains most required proof products.

### Static/exact call authority

`telos-semantic/src/static_callable.rs::StaticCallSite` already carries:

- checked target `CallableId`;
- specialization;
- `StaticCallDispatch` (`Exact` or assumed trait dispatch);
- conditional capability;
- result type;
- source range.

Expression/lowering analysis also records callable selection, trait dispatch, conditional capabilities, bilateral dispatch, and call-environment recipes.

### Trait-selected executable authority

`telos-core/src/chunk.rs` contains `ExecutableTraitInvocationSpec` and `ExecutableTraitSelectionTarget`, including callable versus Data-component selection and environment/evidence recipes.

### Product authority

`ModuleLoweringSemantics`, `DataConstructionLoweringSpec`, and `VirtualProductKind::Data` already identify exact construction and logical component mapping used by LANG005.

### Stable portable identity

Artifact validation already consumes stable identities such as:

- `StableCallableRef`;
- `StableDeclarationRef`;
- `StableDataComponentRef`;
- `StableImplRef`;
- `StableModuleRef`.

Reuse these identities. Do not create parallel optimizer-only IDs for the same semantic entities.

## Scope of the first version

First version should have two mature domains:

1. product facts;
2. call facts.

Numeric facts remain a later extension for `opt.proof.numeric-range`.

Do not create a generic property bag or one enormous fact struct attached to every expression.

## Proposed product facts

Conceptual shape:

```rust
struct ProductOptimizationFacts {
    identity: StableProductIdentity,
    construction: StableConstructionAuthority,
    transparent: bool,
    immutable: bool,
    shape: ProductShapeFacts,
    components: Box<[ComponentAccessFact]>,
}
```

Component access must distinguish passive storage from represented storage:

```rust
enum ComponentAccessFact {
    PassiveValueSlot { logical_component: u32 },
    Represented {
        logical_component: u32,
        representation: StableRepresentationRecipe,
    },
}
```

Exact semantic component identity does **not** prove that a raw slot load is legal. Represented components may require `Rep.read` or equivalent behavior.

Do not force VM-local physical layout into a portable fact. Carry stable layout/representation recipes and resolve runtime slots during executable preparation.

## Proposed call facts

Conceptual shape:

```rust
struct CallOptimizationFacts {
    target: StableCallableRef,
    authority: CallTargetAuthority,
    specialization: Option<StableCallEnvironmentRecipe>,
    boundary: CallBoundaryFacts,
    interception: InterceptionFacts,
    route: RouteFacts,
    result: ResultAuthority,
}
```

Provisional authority taxonomy:

```rust
enum CallTargetAuthority {
    ClosedInstalled,
    ExactSemanticSelection,
    TraitSelected,
    AssociatedSelected,
    AssumedWitness,
    CurrentWorldSelected,
}
```

The key field is **why** reuse/direct execution is legal, not a boolean `exact` flag.

For current-world authority, the fact authorizes a guarded runtime strategy. It does not freeze a method object.

## Fact availability semantics

Use explicit absence:

```text
Some(fact) -> sufficient authority exists
None       -> optimizer declines / canonical path
```

Do not infer a negative proof from missing metadata, and do not fill missing authority by spelling-based lookup inside an optimizer.

## Three-layer separation

### 1. Semantic authority

Stable claim such as:

```text
the checker selected callable X under authority Y
```

This can be persisted.

### 2. Executable recipe

Portable data needed to reconstruct execution:

```text
resolve stable callable X
materialize these type/conformance bindings
preserve this checked/intercepted boundary
```

This can be persisted.

### 3. VM-local prepared state

Examples:

- method `ObjRef`;
- runtime `ClassId`;
- runtime Data descriptor ID;
- interned selector `Symbol`;
- runtime type/conformance environment IDs;
- world generation;
- prepared cache entry.

This is never portable proof authority.

## Source ownership

Keep ownership layered:

- semantic layer owns canonical proof products;
- semantic/module lowering owns stable projection into compiler-readable recipes;
- compiler optimizer owns small read-only views/helpers;
- executable semantic pool owns portable recipes/indices;
- VM owns prepared runtime caches.

A thin facade may expose domain-specific queries such as:

```text
product_facts(site) -> Option<ProductOptimizationFactsRef>
call_facts(site)    -> Option<CallOptimizationFactsRef>
```

without copying large semantic structures for every expression.

## Detailed implementation plan

### Phase A — authority/duplication inventory

For selected activation, exact inlining, virtual callable capability, and product-virtualization consumers, list every fact currently derived manually.

At minimum inspect:

- trait-selected lowering;
- associated-call lowering;
- exact/static call tables;
- `ProductPlanner::build_virtual_shape`;
- call-environment lookup;
- represented Data component lowering;
- bilateral intrinsic eligibility as a precedent for consuming semantic authority.

Produce a table:

| Required fact | Existing canonical owner | Stable? | Portable? | VM-local? |
|---|---|---:|---:|---:|

No new field should be added until its authoritative owner is identified.

### Phase B — product projection

Start with exact Data construction already consumed by LANG005.

Expose:

- exact constructor/declaration identity;
- transparent immutable classification;
- logical component order;
- nested/flattened shape authority;
- represented versus passive component access;
- exact-type recovery recipe where needed.

Refactor `ProductPlanner::build_virtual_shape` only where the projection removes duplicated semantic interpretation. Do not rewrite a working optimizer wholesale.

### Phase C — call projection

Start with trait-selected callable invocation, because it already has strong semantic/executable authority.

Project:

- stable callable target;
- authority category;
- requirement/selector identity;
- call-environment recipe;
- conformance evidence requirement;
- checked boundary;
- interception/route semantics;
- source range.

This is a direct input to `opt.call.statically-selected-direct-invoke`.

### Phase D — persistence classification

For every fact field explicitly classify:

```text
compile-only
portable stable recipe
VM-local prepared/cache
```

If the executable semantic pool already stores equivalent data, reuse/generalize it instead of introducing a competing side table.

### Phase E — fail-closed consumer API

Consumers follow:

```text
facts sufficient -> optimize
facts absent     -> canonical behavior
facts conflict   -> compiler/validation failure when conflict means corruption
```

An optimizer must not run method lookup or conformance proof to compensate for missing facts.

### Phase F — migrate first consumers

Required first consumers:

1. `opt.call.statically-selected-direct-invoke`;
2. one existing product-planner construction/representation path.

Then verify `opt.call.exact-inline` can consume the same call facts without prematurely expanding the model.

## Validity and invalidation rules

### Immutable semantic facts

Stable declaration/callable identity and language-level transparency/immutability are valid for the compiled semantic generation.

### Current-world facts

A current-world selection is not a frozen target. It must cause VM preparation to preserve a world-generation/owner guard or authoritative re-resolution.

### Generic environments

Persist recipes/bindings, not interned runtime environment IDs.

### Product layout

Persist semantic shape/layout recipes. Resolve runtime descriptor/product-slot details locally in the VM where necessary.

## Portable artifact prohibition list

Portable facts/recipes must never contain:

```text
ObjRef
ClassId
RuntimeDataDescriptorId
RuntimeTypeEnvironmentId
RuntimeConformanceEnvironmentId
world generation
raw pointer
unowned process-local cache index
```

A portable table index is valid only if the owning table is itself persisted and validated.

## Correctness requirements

### P1 — optimizer is not a semantic resolver

No optimizer decides trait coherence, access, interception, represented-storage semantics, or callable legality independently.

### P2 — facts are authority, not hints

If a fact claims `TraitSelected`, target/evidence identity must validate against canonical metadata. A mismatch is invalid state, not a cache miss.

### P3 — profitability is separate

Do not encode `inline = true`, `virtualize = true`, or similar policy in proof facts.

### P4 — unknown remains safe

Missing facts decline to canonical behavior.

### P5 — live remains live

No fact can convert live Family/current-world semantics into a frozen callable merely because a stable declaration is known.

## Verification matrix

### Fact projection

Test:

- exact local/inherent call;
- conformance callable;
- trait default;
- assumed witness;
- conditional selection;
- exact Data construction;
- represented Data component;
- anonymous product;
- unresolved/dynamic call -> no exact fact.

### Cross-layer round trip

For portable consumers verify:

```text
semantic authority
-> lowering projection
-> artifact encoding
-> artifact validation/load
-> VM preparation
```

preserves exact identity and authority category.

### Hostile artifact cases

Reject:

- unknown stable callable;
- callable owned by wrong module/impl;
- forged trait selection;
- represented component claimed passive;
- invalid environment recipe reference.

### Consumer regression

Run existing product-optimization and trait-selected invocation tests before/after migration. This ticket itself should not alter runtime semantics.

## Runtime cost requirement

The fact system must not introduce a per-opcode semantic lookup.

Expected cost placement:

- semantic/projection work at compile time;
- validation at artifact load;
- target/descriptor preparation at load or first use;
- steady-state fast path reads prepared metadata/cache directly.

If a hot selected call now performs a BTreeMap/hash lookup solely to fetch optimization facts, the design is incomplete.

## Non-goals

- a theorem prover;
- replacing semantic analysis;
- public reflection API;
- serializing runtime caches;
- numeric range inference in this ticket;
- deciding inlining profitability;
- a monolithic fact object for all optimizations.

## Start/finish gate

Start after `opt.data.materialization-attribution` identifies the first materialization boundaries and confirms the highest-value fact consumers.

The ticket closes when `opt.call.statically-selected-direct-invoke` and at least one product-optimizer path consume projected authority without re-deriving semantics, and source-free artifacts preserve the required stable recipes without VM-local state.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
