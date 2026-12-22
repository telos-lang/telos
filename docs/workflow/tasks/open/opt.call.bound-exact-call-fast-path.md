---
ticket_code: T0071
---

# opt.call.bound-exact-call-fast-path — Cache live exact Family resolution without changing capability semantics

Priority: **P1**  
State: **OPEN**
Primary workload: pricing.  
Depends on: opt.runtime.ecom-attribution and opt.call.predecoded-call-sites.  
Canonical owner: opt.runtime.dispatch-route-and-family-execution / callable-Family runtime semantics.

## Problem

Pricing creates:

```telos
let apply = &policy.apply(_)
```

once and then invokes it 10,000 or 100,000 times.

Current runtime semantics distinguish three capability families that must not be collapsed:

### Live `FamilyObject`

Retains:

- receiver;
- exact selector or pattern;
- access/origin authority;
- optional conditional/trait evidence;
- publication lease for patterns.

The source explicitly states that a live Family retains a **contract dependency, not an old Method or world**.

### Frozen `BoundMethodObject`

Retains:

- Method/route head;
- capture-time route-arm snapshot;
- receiver;
- conformance environment.

It already reconstructs a frozen `FrozenMethodBinding` and does not perform current-world method discovery.

### Captured `MethodFamilyObject` / `BoundMethodFamilyObject`

Retain an immutable family snapshot with separate semantics.

The first task is to prove which object `&policy.apply(_)` produces on the current branch.

## Recommended solution — normative

If Ecom produces the expected **live exact Family**, add:

1. one owned/prepared exact invocation shape;
2. one monomorphic **world-generation target cache** on the Family;
3. an exact fast path in `activate_function` / Family activation that avoids cloning/decoding the full Family state.

Do not convert the Family into a BoundMethod.

## Exact Family cache

A Family is already bound to one receiver, so the cache does not need a receiver-class polymorphism table.

Conceptually:

```rust
#[derive(Clone, Copy)]
struct ExactFamilyTargetCache {
    method: ObjRef,
    world_generation: u64,
}

struct FamilyObject {
    ...
    exact_shape: Option<Arc<PreparedInvocationShape>>,
    exact_cache: Cell<Option<ExactFamilyTargetCache>>,
}
```

Use the actual existing interior-mutability conventions. The important properties are:

- cache is VM-local and disposable;
- cache belongs to the heap Family object, not to a temporary clone;
- it stores no portable semantic authority;
- generation mismatch falls back to the current live resolver.

If `FamilyObject::Clone` remains necessary elsewhere, do not update a cache on a temporary cloned Family and lose the write. Read/write the cache on the heap object identified by its `ObjRef`.

## Prepared exact shape

Exact Family activation currently decodes its selector and reconstructs:

- invocation kind;
- positional count;
- label Symbols.

Do that once at acquisition.

Prefer sharing the opt.call.predecoded-call-sites `PreparedInvocationShape` type.

Because a Family can outlive the acquiring callable/chunk, the Family must own an `Arc` or equivalent independently rooted immutable shape; it must not borrow a chunk-local slice.

For an exact selector, shape preparation is bounded and deterministic.

## Hot exact-Family path

The exact path should run **before cloning the full `FamilyObject`**.

Conceptually:

```text
Function.call receives Family ObjRef
 -> inspect exact Family fields
 -> validate caller ArgumentView against prepared shape
 -> capture/read current dispatch world
 -> cache generation == world generation?
      yes:
        cached direct method?
          -> selected activation
        cached route head?
          -> re-associate head with this dispatch world's frozen route arms
          -> selected route activation
      no:
        -> existing live exact-Family resolver
        -> refill cache
        -> selected activation
```

No selector decode or label allocation occurs on a valid cache hit.

## Route heads

Do not cache a route head as though its mutable heap arm table were a self-contained direct method.

Current ordinary-send code already documents the rule:

- direct cached Method may execute under the captured matching generation;
- route head must be associated with the dispatch world's frozen arm array before arm selection.

opt.call.bound-exact-call-fast-path uses the same rule.

The cache may store the route-head `ObjRef`, but the hit path must recover the world-correct binding/arm view from the captured world.

## Cache refill

On generation mismatch:

1. run the existing live exact Family resolution;
2. preserve access/origin authority and trait/conditional semantics;
3. obtain the selected current-world Method/head;
4. set `ExactFamilyTargetCache { method, generation }`;
5. activate through the shared selected-activation seam.

Do not add a second method-lookup implementation.

## BoundMethod scope

A `BoundMethodObject` already has the target.

opt.runtime.ecom-attribution should benchmark it separately.

If BoundMethod call overhead is material, optimize only:

- avoid avoidable binding reconstruction/copies;
- reuse opt.call.predecoded-call-sites prepared lane information where applicable;
- reuse selected activation.

Do not add a current-world cache to BoundMethod.

## Pattern Family scope

Pattern Family remains out of scope for the first implementation.

It has:

- member inventory;
- publication lease;
- selector pattern;
- exact/rest routing.

A future shape-keyed cache can be considered only after the exact path is measured.

## Ecom trace gate

Before code, capture:

1. bytecode emitted for `&policy.apply(_)`;
2. heap object variant created;
3. whether exact or pattern `FamilySpec` is used;
4. bytecode emitted for `apply(...)`;
5. `activate_function` branch taken;
6. exact selector-decode count;
7. current-world lookup count.

If Ecom already uses `BoundMethod`, rewrite/narrow this ticket around measured activation cost instead of implementing the live-Family cache speculatively.

## Differential publication tests

### Live Family

```text
install M1
acquire exact Family F
call F -> M1
publish legal M2
call F -> current live-Family behavior (M2 when ordinary publication semantics select M2)
```

The second call must miss/refresh the stale cache.

### Frozen BoundMethod

```text
install M1
capture/bind B
publish M2
call B -> M1 frozen binding
```

These two tests are mandatory and should live beside each other.

## Other correctness tests

- exact labeled method;
- getter/call shape mismatch;
- private/protected method legally acquired;
- generic call-environment/evidence;
- trait-backed exact Family;
- route head;
- throwing method;
- forced GC between acquisition and invocation;
- fiber/reentry;
- source-free artifact acquisition and execution.

## Structural acceptance

For a repeated valid exact-Family hit:

```text
selector decode                 -> 0
label Vec construction          -> 0
hierarchy/method lookup          -> 0
target cache hit                 -> 1
world generation guard           -> 1
selected activation              -> 1
```

After publication:

```text
old cache accepted               -> 0
resolver/refill                  -> 1
new behavior observed            -> yes
```

## Performance gates

- live exact Family microbenchmark;
- frozen BoundMethod microbenchmark;
- pattern Family control;
- pricing 10k;
- pricing 100k.

## Stop conditions

- If Ecom's exact Family path is already lookup-free and selector decoding is negligible, close/narrow the ticket.
- Do not freeze a live Family target.
- Do not optimize pattern Family by pretending it is exact.
- Do not store an escaping Family shape as a borrowed chunk reference.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Exact Family acquisition retains selector/access/origin and live dispatch-world behavior. BoundMethod uses a captured binding. Inspect the live exact-family hot path before proposing cache changes; preserve pattern-family and live replacement behavior.

Source anchors: `telos-core/src/vm/send.rs::acquire_exact_family_authority, activate_acquired_exact_family, activate_bound_method`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
