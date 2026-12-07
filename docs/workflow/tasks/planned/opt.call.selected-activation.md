---
ticket_code: T0021
---

# opt.call.selected-activation — Activate already-selected callable targets without redundant dispatch

State: **PLANNED / NOT AUTHORIZED**  
Rank: **5 of 17**  
Priority: **P0**  
Estimated effort: **M–L**  
Expected benefit: **High / foundational for exact inlining**  
Plan: [evaluate-data-opt](../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../plans/evaluate-data-opt/tickets/README.md)

## Executive target

Create one runtime activation seam for a callable whose legal target has already been selected by semantic/executable authority.

The optimization removes **target discovery** work. It does not remove:

- checked argument/result boundaries;
- access/viewer authority;
- interception;
- route-arm selection where a route head remains world-sensitive;
- generic type environment;
- conformance environment;
- source-range diagnostics;
- dispatch-world/current-publication semantics.

The first bounded lane is an existing `InvokeTraitSelected` whose `ExecutableTraitSelectionTarget` is a callable.

## Current source state

### Semantic/executable target authority already exists

`ExecutableTraitInvocationSpec` and `ExecutableTraitSelectionTarget` already project checker-selected trait invocation authority into executable semantics.

`InvokeTraitSelected { selection, arity }` references that semantic row. This ticket must reuse that system rather than create a parallel direct-call subsystem.

### Current trait-selected execution still mixes preparation and activation

`telos-core/src/vm/dispatch.rs::invoke_trait_selected` currently performs roughly:

1. load/clone `ExecutableTraitInvocationSpec`;
2. locate receiver in the stack window;
3. capture the dispatch world for the source range;
4. `materialize_trait_environment_in_world`;
5. obtain a `WorldMethodBinding`;
6. encode/intern the requirement selector;
7. build invocation layout with `invocation_layout_for_selector`;
8. call `call_world_binding_with_selector_as_and_environments_at_site`.

Some of those operations are semantically required. Others are stable/preparable and should not be rebuilt at every invocation.

### Ordinary invoke already establishes the architectural precedent

The ordinary invoke path now has prepared invoke-site shape/layout plus an inline cache. A warm hit avoids selector decode/layout rebuild and ordinary hierarchy lookup.

Selected calls need equivalent preparation, but they should not route through an ordinary receiver-class inline cache when semantic authority already selected the callable.

## Required three-phase architecture

### Phase 1 — authority acquisition

Answers:

> Why is this callable the legal target?

Examples:

- closed installed callable;
- trait-selected callable;
- associated selected callable;
- assumed witness;
- current-world selected callable.

This phase may require semantic evidence and a dispatch-world capture.

### Phase 2 — executable target preparation

Answers:

> What VM-local target/layout should execute this authority in this VM and, if relevant, this world generation?

Prepared state may include:

- resolved method/binding;
- interned selector symbol;
- prepared argument layout;
- call-boundary metadata;
- world generation/owner guard where required.

### Phase 3 — selected activation

Answers:

> Given a legal selected target and prepared physical call metadata, enter it while preserving all language/runtime boundaries.

Only phase 3 should become the shared activation seam.

Do not merge acquisition logic merely because multiple call categories eventually activate a method.

## Proposed target model

Portable/stable concept:

```rust
struct ExecutableCallableTarget {
    stable_callable: StableCallableRef,
    authority: CallableTargetAuthority,
    // stable recipes only
}

enum CallableTargetAuthority {
    ClosedInstalledCallable,
    TraitSelectedCallable,
    AssociatedSelectedCallable,
    CurrentWorldSelectedCallable,
}
```

VM-local companion, conceptually:

```rust
struct PreparedCallableTarget {
    resolved: Option<PreparedWorldBindingOrMethod>,
    selector: Symbol,
    layout: PreparedInvocationLayout,
    world_guard: Option<WorldGuard>,
}
```

Exact names/types should reuse or generalize existing associated target caches and prepared invoke-site structures where that remains semantically clear.

Do **not** create a second `ExecutableSemanticPool`.

## Selected activation contract

Prefer extracting/generalizing the activation portion beneath existing helpers such as `call_world_binding_with_selector_as_and_environments_at_site` instead of building another call engine.

Conceptual contract:

```text
activate_selected_callable(
    receiver/argument window,
    selected binding or resolved method,
    prepared layout,
    source range,
    caller authority,
    type environment,
    conformance environment,
    checked/interception/send boundary,
    optional trait/selection context
)
```

The seam may accept a `WorldMethodBinding` when route/current-world behavior still requires binding resolution, and an already-resolved method for categories proven permanently fixed. Do not force both into one weaker representation.

## Authority classes and cache policy

### Closed installed callable

If validated installation guarantees the target is immutable for the executable lifetime, prepare it once and invoke without a world-generation guard.

This authority must be explicit. Do not infer it merely because semantic analysis produced an exact callable ID.

### Trait-selected callable

The checker selected the semantic callable/witness relation. Runtime may still require:

- dispatch-world capture;
- type/conformance environment materialization;
- trait-default requirement slots;
- current installed method corresponding to the stable selection.

Cache only what the world model permits.

### Associated selected callable

Reuse existing associated target/cache precedent. If post-preparation activation semantics are identical, converge on the shared seam.

### Current-world selected callable

Cache target plus the necessary generation/owner guard.

On guard miss:

1. capture a coherent current world;
2. invoke the existing authoritative resolver;
3. refill the cache;
4. activate through the same selected seam.

Never freeze a live/publication-dependent target.

## First implementation sequence

### Slice A — prepare selector/layout once

For `InvokeTraitSelected`, eliminate per-invocation selector encoding/interning and layout reconstruction where selector/arity are statically fixed.

The portable artifact stores stable selector/requirement identity. The VM may cache the interned symbol and prepared layout locally.

### Slice B — normalize callable target preparation

For `ExecutableTraitSelectionTarget::Callable`, introduce/reuse a VM-local prepared target/cache keyed by stable callable authority.

The cache contract must specify whether the target is:

- permanently stable;
- world-generation guarded;
- always re-resolved because the authority is invocation-dependent.

### Slice C — separate environment materialization from target discovery

`materialize_trait_environment_in_world` currently yields:

- conformance environment;
- selected `WorldMethodBinding`;
- type environment.

Refactor only enough to make target preparation reusable. Do not bypass evidence construction to obtain a direct method.

A useful end-state decomposition is:

```text
prepare call environment/evidence
prepare/resolve selected target
activate selected target
```

rather than one helper that proves, resolves, and activates.

### Slice D — shared selected activation

Route the trait-selected callable through the common activation seam.

Warm structural target:

```text
selector decode             = 0
selector intern/encode      = 0
layout build                = 0
ordinary invoke-site IC     = 0
receiver hierarchy lookup   = 0  # for categories whose prepared target is valid
Family allocation           = 0
selected activation         = 1
```

Environment work remains only where semantics require it.

### Slice E — source-free parity

A loaded executable must have enough stable authority to prepare exactly the same target without checker/source fallback.

Malformed stable target/evidence must fail closed during artifact validation or executable preparation.

### Slice F — broaden only after measurement

Candidate order:

1. associated exact callable;
2. module/direct function target when its plan is ready;
3. guarded current-world selected categories;
4. ordinary nominal sends only after a later ticket proves sufficiently strong authority.

Do not expand simply to increase opcode coverage.

## Prepared invocation metadata

Selected calls need the same physical call facts ordinary prepared invoke sites benefit from:

- arity;
- selector shape;
- label/rest layout;
- call boundary;
- source span;
- family-gateway semantics where applicable.

Prefer a shared prepared layout type. `InvokeTraitSelected` should not execute `invocation_layout_for_selector` on every call when its selector/arity are fixed.

## Runtime environments

Direct target selection does **not** imply empty type/conformance environments.

Classify sites:

### Closed/empty

Use `RuntimeTypeEnvironmentId::EMPTY` / `RuntimeConformanceEnvironmentId::EMPTY` with no registry work.

### Stable reusable recipe

Intern/cache according to existing environment-registry semantics.

### Invocation-dependent

Materialize exactly as today.

Add counters so profiling can distinguish dispatch work removed from environment construction that remains.

## Checked boundary

If the selected call is checked, preserve the same argument/result contract and ordering.

Do not bypass:

- runtime type checks;
- generic product admission;
- foreign receiver guards;
- result validation;
- access authorization.

The optimization is legal only if those checks occur in the same semantic order relative to callee entry.

## Interception and route semantics

### Interception

If a selected category remains interceptable, activation must use the interception-aware boundary or decline the optimization.

### Route head

A cached route-head method object is not sufficient when arm selection is current-world/mutable. Preserve world-sensitive arm selection exactly as the ordinary invoke path does.

## Dispatch-world semantics

Selected activation must preserve one coherent send-world snapshot.

Rules:

- capture at the same semantic send boundary;
- do not resolve target/evidence under one generation and activate under another;
- world-dependent cache entries record the necessary generation/owner guard;
- guard miss re-resolves under one fresh capture.

## Telemetry contract

Report or reuse counters for:

```text
selected.attempt
selected.prepared_target_hit
selected.prepared_target_miss
selected.selector_prepare
selected.layout_build
selected.world_capture
selected.target_resolve
selected.hierarchy_lookup
selected.environment_materialize
selected.activation
selected.guard_miss
```

Avoid double counting when existing send counters already represent the same work.

## Correctness matrix

| Case | Required property |
|---|---|
| inherent callable selected via trait machinery | exact target |
| conformance callable | witness/evidence preserved |
| trait default | requirement slots preserved |
| assumed generic witness | active caller evidence used |
| generic type bindings | identical environment |
| call-environment recipe | validated/materialized |
| checked call | checks unchanged |
| access-controlled method | same authorization |
| interception-capable target | same interception semantics |
| route head | current-world arm semantics |
| world mutation/republication | guard/re-resolution correct |
| source-free artifact | no checker fallback |
| forged stable callable | rejected |
| wrong conformance owner | rejected |
| forced GC | cached target remains valid/rooted |

## Performance acceptance

### Microbenchmark

Use a tight trait-selected call with fixed selector/arity and a tiny body so resolution overhead is visible.

### Structural acceptance

On a warm prepared hit:

```text
selector encode/intern = 0
layout build           = 0
ordinary IC probe      = 0
hierarchy lookup       = 0 for stable prepared categories
Family creation        = 0
selected activation    = 1
```

Environment counters may remain non-zero only where semantically required.

### Ecom relevance

Do not claim an Ecom speedup unless rank 3/call attribution proves this selected-call category executes in the workload.

Rank 5 may still be retained as foundational infrastructure for rank 6 exact inlining even if immediate Ecom coverage is low.

## Failure modes

- treating exact semantic identity as immutable runtime method identity;
- caching a route head without world-sensitive arm handling;
- skipping conformance environment because the target is known;
- storing `ObjRef` or world generation in portable artifacts;
- re-encoding/interning selector on every supposedly prepared call;
- creating a second activation engine with different access/check/interception ordering;
- freezing live Family/current-world semantics;
- resolving under one world and activating under another;
- source-free load falling back to source/checker state.

## Non-goals

- general nominal devirtualization;
- exact-call body inlining (rank 6);
- virtualizing first-class callable capabilities (rank 7);
- changing Family/BoundMethod semantics;
- eliminating all environment construction;
- merging Data-component access into callable activation;
- JIT/native-tier work.

## Start/finish gate

Start after rank 4 ratifies the required authority projection.

The first implementation is deliberately narrow: one `ExecutableTraitSelectionTarget::Callable` lane end-to-end.

The ticket closes when that selected callable reaches a shared activation seam with no redundant selector/layout/ordinary-dispatch discovery on a warm prepared hit, while evidence, world, checked-boundary, access, interception, route, and source-free semantics remain intact.
