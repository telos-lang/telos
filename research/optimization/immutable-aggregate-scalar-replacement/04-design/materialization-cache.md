# Materialization cache — provisional design

Status: DERIVED / SOURCE-GROUNDED / MEASUREMENT-GATED.

## Current state

LANG005 has no working materialization cache.

`ActiveVirtualProduct.materialization_spec: Option<u16>` is currently written as `None` at every construction site and has no reader. Whole-value use calls `emit_virtual_materialization` directly.

The planner therefore avoids repeated reconstruction by rejecting:
- `MultipleWholeValueUses`;
- `RepeatedLoopWholeUse` when the whole use is deeper than construction.

Those are conservative policy barriers, not cache semantics.

## Preconditions

Caching applies only after ordinary virtualization legality is established.

First cache slice excludes:
- represented Data (E009);
- generic variants requiring retained case state (E013);
- mutable captured multi-leaf products;
- identity-bearing objects;
- unknown/dynamic product shapes.

For transparent non-represented Data/Tuple/Record, reuse of one canonical materialized backing is semantically legal because backing object identity is not part of the value.

## Value ownership

Cache ownership follows semantic virtual value/version, not:
- source symbol;
- physical leaf storage alone;
- one alias;
- one materialization site.

Conceptually:

    VirtualProductValue {
        version
        leaves
        cache_state
    }

Immutable aliases of the same value can share one cache.

A mutable rebind creates a new value/version and invalidates the current-binding cache relation. Any previously materialized old value remains independently valid.

## First slice: straight-line dedicated cache

Use one compiler-owned Value local when static analysis proves at least two executed-or-potential whole-value uses on a common straight-line path and leaves remain needed.

Pseudo-lowering:

    reserve cache slot = UninitializedBinding

    first planned whole use:
        materialize from leaves
        SetLocal(cache)
        // leave value for consumer

    later planned use:
        GetLocal(cache)

The cache slot is a normal traced Value root.

Do not reserve it for candidates whose only whole-value use is one-shot.

## Branch-local cache

If repeated whole uses are confined to one branch:

- reserve cache within that branch scope if possible;
- materialize on first reached use;
- reuse later same-branch uses;
- do not create an eager pre-branch product.

No post-join cache fact is assumed unless every reaching predecessor establishes compatible cache state.

## Cross-branch state

A cache has an initialization lattice distinct from leaf availability:

    Absent
    Initialized(cache_slot)
    MaybeInitialized

At a join:
- Initialized + same Initialized -> reusable;
- Absent + Absent -> absent;
- any disagreement -> MaybeInitialized.

First implementation should decline reuse from MaybeInitialized rather than add a runtime initialization flag.

Leaves can still join/remain available independently.

## Loop outside-construction case

For:

    let p = Product(...)
    while cond {
        opaque(p)
    }

the desirable state is lazy-on-first-entered-iteration materialization.

Do not materialize before the loop solely to simplify caching because the loop may execute zero times.

Possible future implementations:
- explicit initialized flag + cache slot;
- loop peeling;
- first-use branch;
- dedicated lazy cache operation.

Do not choose until T0019 shows this cause is hot.

## Loop inside-construction case

If a new product value is constructed each iteration, cache state belongs to that iteration/version.

Do not carry a previous iteration's cache to the next merely because physical leaf slots are reused.

## Nested subproduct cache

A nested virtual subproduct can own a cache independently of its parent.

If only `outer.inner` crosses a whole-value boundary:
- materialize/cache `inner`;
- keep outer unmaterialized.

Materializing the parent may reuse an already materialized child only if the canonical builder can consume that child without changing representation effects/order and the cache corresponds to the same semantic child value.

First implementation may simply rebuild the child from leaves during parent materialization; optimize this only if measured.

## Cache slot placement

Persistent cache slots must obey the same local-slot ordering rule as virtual storage:
- reserve after persistent leaf storage;
- avoid insertion/removal below live virtual regions;
- release in reverse scope order.

A dedicated cache Value increases frame size by 16 bytes.

Profitability must compare that fixed live-root cost against avoided dynamic materializations.

## Whole-use planning

Replace a blanket count with explicit per-use plans:

    MaterializationUsePlan {
        OneShot,
        InitializeCache(CacheId),
        ReuseCache(CacheId),
        BranchLocal,
        CanonicalFallback,
    }

Diagnostic cause remains separate:
- ReturnValue;
- CallReceiver;
- CallArgument;
- StoreBoundary;
- etc.

A call boundary can be the reason; cache strategy says how representation is supplied.

## Interaction with exact inlining

Inlining may remove a whole-value boundary entirely.

Therefore cache planning should happen after, or be revisable by, the exact-inline plan for the same callable. Do not allocate a cache because a boundary exists in the pre-inline source when T0026 will consume leaves directly.

## Represented Data

Do not implement the current T0025 prose literally for represented components.

Under the live effectful `StorageRepresentation` contract, source construction/projection may require initialize/read at source-defined points. Delaying initialize until first whole use or omitting read is not equivalent.

Represented Data remains ineligible until an effect-preserving representation policy is separately qualified.

## Execution control

A cache changes allocation frequency and bytecode shape. Host resource budgets are an embedding control plane, not catchable guest semantics.

However, cache initialization must still leave VM state coherent at every dispatch safepoint. The materialized Value is placed on the traced stack/cache local before any later opcode can trigger collection.

## M3 decision metrics

For every virtual value with whole uses record:
- dynamic whole-use executions;
- distinct materialization site executions;
- same-value repeated uses;
- loop multiplier;
- branch/path distribution;
- leaf count;
- canonical physical words/boxes;
- extra cache slots required.

T0025 should be prioritized when the same semantic product is dynamically rematerialized more than once or when current rejection prevents profitable earlier projections.

## Acceptance order

1. straight-line two-use cache;
2. immutable alias sharing;
3. branch-local repeated use;
4. post-join cache state if measured;
5. lazy loop cache if measured.

Do not start with a general path-sensitive cache dataflow problem.
