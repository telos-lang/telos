---
ticket_code: T0070
---

# opt.call.statically-selected-direct-invoke — Reuse one executable-target pool for compiler-selected direct calls

Priority: **P1**  
State: **OPEN — exact target projections already exist**  
Depends on: opt.runtime.ecom-attribution and opt.call.predecoded-call-sites.  
Canonical precedents: `ExecutableSemanticPool`, `ExecutableTraitInvocationSpec`, associated-target cache, module-function `CallFunction` plan.

## Problem

Semantic analysis already proves exact executable targets for several call categories, but some runtime paths still rediscover or rematerialize target information.

The repository already contains the desired architectural pattern:

```text
stable semantic target identity
 -> executable semantic pool
 -> VM-local materialized target/cache
 -> selected activation
```

The module-function plan's `CallFunction` T6 applies the same rule.

opt.call.statically-selected-direct-invoke must consolidate those mechanisms, not introduce another direct-call subsystem.

## Recommended solution — normative

Create/reuse one **ExecutableCallableTarget** pool abstraction backed by stable callable identity and a disposable VM-local resolved-target cache.

Implement the first end-to-end slice for an existing:

```text
ExecutableTraitInvocationSpec {
    selection: ExecutableTraitSelectionTarget::Callable(...)
}
```

because the semantic proof and source-free projection already exist.

Do not start by trying to devirtualize ordinary nominal sends.

## Target representation

Conceptually:

```rust
struct ExecutableCallableTarget {
    stable_callable: StableCallableRef,
    authority: CallableTargetAuthority,
    cache: Cell<Option<ResolvedCallableTarget>>,
}

struct ResolvedCallableTarget {
    method: ObjRef,
    world_generation: u64,
    // optional compact route/current-world discriminator as required
}
```

If the existing associated/module-function target type can be generalized without semantic confusion, do that instead of creating the exact names above.

### Authority is explicit

The target record must classify why direct execution is legal.

Examples:

```text
ClosedInstalledCallable
CurrentWorldSelectedCallable
TraitSelectedCallable
AssociatedSelectedCallable
```

A frozen `BoundMethod` is not represented by this pool; it is a runtime capability owned by opt.call.bound-exact-call-fast-path.

A DataComponent target is not a callable and belongs to opt.data.component-field-access-specialization.

## Portable identity

Portable artifacts store:

- stable callable identity;
- stable owner/module/declaration identity needed to validate that callable;
- target category/authority.

They never store:

- `ObjRef`;
- `ClassId`;
- runtime method-table index;
- world generation.

Materialization resolves or lazily prepares the VM-local target.

## Cache policy

Use a **lazy cache by default**.

Why:

- some target owners are installed only during module/runtime initialization;
- unused direct sites should not force eager method materialization;
- the existing associated-target cache is already a precedent.

For categories whose target is permanently fixed after validated installation, the cache can omit a world guard.

For current-world/live categories, cache:

```text
resolved method/binding
world generation
receiver/owner behavior guard if needed
```

On guard miss, call the existing authoritative resolver and refill.

Do not use a global "all selected targets are frozen" rule.

## Direct instruction/site

The direct invocation should reference:

1. an opt.call.predecoded-call-sites prepared invocation site for physical lane/boundary/source information;
2. an executable callable target pool index.

Conceptually:

```text
InvokeSelected { site, target }
```

If current `InvokeTraitSelected` / `InvokeResolvedAssociated` bytecodes already encode equivalent information, evolve/reuse them rather than adding a redundant opcode.

The important property is that target discovery is skipped.

## Shared selected activation seam

Refactor toward one runtime helper that receives an already-selected method/binding plus prepared call metadata.

Conceptually:

```rust
activate_selected_callable(
    receiver,
    selected_binding,
    prepared_shape,
    source_range,
    caller_authority,
    type_environment,
    conformance_environment,
    send_boundary,
)
```

Ordinary IC hits, selected trait calls, associated direct calls, future `CallFunction`, and opt.call.bound-exact-call-fast-path cache hits should converge here where their activation semantics are actually identical.

Do **not** merge their authority/acquisition logic.

## Runtime environments

Direct target selection does not mean generic evidence is empty.

For each selected site classify its call-environment recipe:

- absent/closed -> use EMPTY IDs with no registry work;
- present but reusable -> intern/cache according to existing environment registry;
- invocation-dependent -> materialize exactly as today.

A separate counter must show whether Ecom/bench hot selected calls actually pay this cost.

Do not bypass conformance evidence to achieve the direct call.

## Checked/intercepted calls

The direct path preserves:

- `ExecutableSendSite::Checked` argument/result contract;
- caller access/viewer authority;
- interception semantics if the selected-call category is interceptable;
- route-arm semantics;
- source-range diagnostics.

opt.call.statically-selected-direct-invoke removes **resolution**, not semantic boundaries.

## First implementation sequence

### opt.call.statically-selected-direct-invoke (slice A) — normalize target pool/cache

Reuse/generalize the existing associated/trait target cache representation.

### opt.call.statically-selected-direct-invoke (slice B) — trait-selected callable direct activation

Take `ExecutableTraitSelectionTarget::Callable` through the selected activation seam with no hierarchy lookup.

### opt.call.statically-selected-direct-invoke (slice C) — source-free parity

Persist/reconstruct stable target identity and deny source/checker fallback.

### opt.call.statically-selected-direct-invoke (slice D) — broaden only after measurement

Candidate next categories:

1. associated exact callable;
2. module-function `CallFunction`;
3. conditional selected fallback;
4. only later ordinary nominal sites with sufficiently strong authority.

## Structural acceptance

For a direct selected hit:

```text
selector decode             -> 0
ordinary IC probe           -> 0
hierarchy/method lookup      -> 0
Family creation             -> 0
selected activation         -> 1
checked boundary            -> unchanged when required
environment materialization -> unchanged only when semantically required
```

## Correctness tests

- selected inherent callable;
- selected conformance callable;
- trait default;
- current-world override/publication where legal;
- route head;
- generic type environment;
- conformance environment;
- checked send;
- interception;
- access control;
- source-free artifact;
- malformed/forged target identity;
- forced GC retaining cached method.

## Performance gates

- exact selected-call microbenchmark;
- broader typed/trait workload;
- Ecom only if counters show these targets occur there.

Do not claim Ecom improvement from a mechanism the benchmark does not execute.

## Stop conditions

- Do not duplicate `ExecutableSemanticPool`.
- Do not create a direct-call target whose portable identity is a VM handle.
- Do not merge DataComponent into callable activation.
- If the chosen target still performs ordinary hierarchy lookup on every call, the ticket is not complete.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/chunk.rs::ExecutableSemanticPool, ExecutableTraitInvocationSpec and AssociatedTargetCache already carry selected authority. vm/dispatch.rs::invoke_trait_selected is a selected activation seam.

Audit remaining per-call resolution and cache ownership before consolidating targets. Establish one pool/cache contract and preserve world invalidation and checked-call behavior. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/data/evaluation/README.md) · [Ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
