# Executable call-site metadata contract

## Goal

Define one structured invocation-site concept that can be reused by ordinary sends, selected calls, bound exact calls and future native tiers.

This is an architectural contract, not an exact Rust schema.

## Current problem

The VM currently derives several immutable facts from selector text at execution time:

```text
selector symbol
 -> decode
 -> base name
 -> SignatureKind
 -> positional/label lanes
 -> InvocationLayout
 -> Family special-case classification
```

Those facts are properties of the executable site.

## Proposed logical split

### Invocation shape

Immutable and validated:

```text
selector identity
base selector
kind
fixed arity
positional count
ordered labels
setter-value lane
rest/family eligibility flags
```

### Caller boundary

Existing `ExecutableSendSite`:

```text
Proven / Checked / Unrecorded
caller surface
caller Message<A,R> contract
```

### Environment recipe

Optional existing `RuntimeCallEnvironmentRecipe`.

### Target hint/authority

Optional:

```text
none                     // ordinary dynamic
selected target          // RTO-004
bound/captured target    // RTO-005 representation owns this
conditional/associated target
```

### Runtime cache

Disposable:

```text
DispatchKey/ClassId
Method ObjRef
world generation
quickening state
```

Portable artifacts should not serialize current-VM ObjRefs or adaptive cache state.

## Conceptual schema

```rust
struct ExecutableInvocationSite {
    selector: Symbol,
    shape: InvocationShapeId,
    boundary: ExecutableSendSiteId,
    call_environment: Option<CallEnvironmentRecipeId>,
    target: Option<ExecutableTargetId>,
    flags: InvocationFlags,
}
```

`InvocationShape` can be deduplicated by selector structural identity.

A site may still carry source-range association through the existing instruction-span table.

## Portable form

Use stable/portable selector representation and stable target refs.

Materialization performs:

1. validate portable shape;
2. intern selector/base/labels;
3. build/deduplicate runtime InvocationShape;
4. relocate boundary recipes;
5. resolve target stable IDs or create lazy target cache;
6. initialize runtime caches empty.

## Validation invariants

- selector encoding and structural shape agree;
- `kind` agrees with positional/label/setter layout;
- arity fits opcode stack contract;
- labels are in exact invocation order;
- boundary index belongs to same prototype;
- call-environment recipe belongs to same semantic pool/prototype coordinate;
- selected target kind is legal for opcode;
- DataComponent target cannot be activated as callable;
- source-free reconstruction needs no source AST/checker state.

## Ordinary warm path

```text
site = invocation_sites[id]
receiver = stack[...]
key = receiver.dispatch_key/class
world = current/captured world token
cache = site.cache

if cache matches:
    activate(cache.method, site.shape, site.boundary, ...)
else:
    generic_resolve(site, receiver, world)
```

No selector parsing.

## Direct selected path

```text
site.target = selected exact target

validate target/world guard
activate selected target
```

No ordinary hierarchy lookup/IC probe.

## Bound exact path

The bound capability can retain/reference the same `InvocationShape`.

It should not own a duplicate label vector.

## Future native tier

Native code can refer to stable `InvocationSiteId` as its deoptimization/runtime helper identity.

This is why the site should be a durable executable concept rather than an optimization-only ad hoc struct.
