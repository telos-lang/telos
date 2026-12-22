---
ticket_code: T0025
---

# opt.data.lazy-materialization — Sink and cache transparent-product materialization at the first real boundary

## Live-tree reconciliation — 2026-12-21

**Lifecycle** PLANNED. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** compiler/lib/product_opt.rs::emit_virtual_materialization reconstructs products for whole-value uses.

**Remaining** Measure repeated whole-value uses first. Verify delayed materialization and reuse across branches and loops with identity, GC and dominance checks.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Rank: **11 of 26**  
Priority: **P1**  
Estimated effort: **M–L**  
Expected benefit: **High where whole-value uses remain**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Replace the current lifetime-wide decision:

```text
virtualize the product
OR
materialize it eagerly / reject virtualization
```

with a more precise state:

```text
keep scalar leaves live
materialize only when a real whole-value boundary executes
cache/reuse that materialized Value when profitable and semantically valid
continue using leaves for projections
```

This ticket is about **representation timing and reuse**, not changing the semantic value.

## Current concrete limitation

The current compiler has two coupled behaviors:

1. `decide_product_optimization` rejects transparent products with `MultipleWholeValueUses` or a `RepeatedLoopWholeUse` deeper than the construction loop;
2. when a whole read of an active transparent product does occur, `Expr::Var` calls `emit_virtual_materialization` immediately.

`emit_virtual_materialization` reconstructs Data/Tuple/Record recursively from the active leaf slots and emits the canonical construction bytecodes.

This makes the optimization conservative but leaves obvious allocation sinking/reuse opportunities unexploited.

## Semantic authority

TDR-0080 establishes that Data:

- is a semantic value, not an allocation;
- has no observable backing `ObjRef` identity;
- may be scalar-replaced, copied, flattened, shared, stack-allocated, or materialized compactly;
- must preserve exact type, `===`, `==`, and hash independent of physical representation.

This authorizes delayed and shared materialization.

The same ticket may cover transparent immutable Tuple/Record products where their value semantics provide equivalent authority.

Do not apply this mechanism to identity-bearing class instances.

## Important distinction: delayed materialization versus hoisting

The desired optimization is **sink to the executed boundary**, not merely move allocation somewhere convenient.

Unsafe/undesirable transformation:

```telos
let p = Money(10)
while condition {
  opaque(p)
}
```

becoming:

```text
materialize p before testing condition
```

because the loop may execute zero times. Even if allocation identity is unobservable, runtime allocation/resource accounting and error timing should not be changed gratuitously.

Prefer a representation that materializes only on a path that actually reaches the boundary.

## Product runtime states

Conceptually extend active virtual product state:

```rust
enum ProductRepresentationState {
    VirtualOnly,
    VirtualWithCachedMaterialization { cache: MaterializedValueRef },
    MaterializedOnly { value: MaterializedValueRef },
}
```

or equivalent compiler planning metadata.

`VirtualWithCachedMaterialization` is the important state: projections can continue reading leaves while opaque whole-value consumers reuse the materialized object.

## Materialization cache ownership

`opt.data.alias-propagation` should establish a root `VirtualProductStorage` shared by aliases.

The materialization cache belongs to that storage/value identity, not to one source alias.

Conceptually:

```text
VirtualProductStorage
  head leaf slot
  leaf count
  shape
  optional materialized cache

p -> storage
q -> storage
```

If both `p` and `q` cross opaque boundaries, they can reuse one cached materialized representation where a single semantic value suffices.

Nested subproducts may own separate nested caches when materializing the outer product is unnecessary.

## Cache storage strategies

Do not force one strategy for every control-flow shape.

### Strategy A — reuse head leaf after leaf death

If analysis proves that after first materialization no future projection needs the original leaves:

1. construct the product;
2. store materialized `Value` in the head slot;
3. mark trailing leaf slots dead/releasable;
4. future whole reads use the head value.

This avoids a new cache slot.

Use only with exact liveness proof.

### Strategy B — dedicated materialization cache slot

If projections must remain available after materialization, allocate one additional compiler-owned `Value` slot for the cached object.

Leaves remain unchanged.

Tradeoff:

- one extra root/local slot;
- avoids repeated object construction;
- allows mixed projection + whole-value use.

Do not reserve a cache slot for products that never reach a materialization boundary.

### Strategy C — branch-local one-shot materialization

If a boundary occurs in only one branch and no later use needs a shared cache, materialize directly in that branch without a persistent cache.

### Strategy D — no cache

If a whole-value use executes once and no reuse is possible, simply materialize at that use.

Delayed one-shot materialization is still better than rejecting virtualization for earlier projection uses.

## Control-flow planning

A source-order AST walk is not sufficient to decide whether one cache dominates all later uses.

Use existing flow information where possible, or introduce a small product materialization region analysis.

Each whole-value use should receive a plan such as:

```rust
enum MaterializationUsePlan {
    MaterializeOnce { cache: Option<CacheId> },
    Reuse(CacheId),
    MaterializeBranchLocal,
    CanonicalFallback,
}
```

## Straight-line first slice

Start with the easy high-confidence case:

```telos
let p = Product(...)
useProjection(p)
opaque(p)
opaqueAgain(p)
```

Target:

```text
leaves constructed
projection uses leaves
first opaque use -> materialize + cache
second opaque use -> GetLocal cache
```

No repeated construction.

## Branch semantics

### Same-branch repeated use

Cache within the branch.

### Separate branches, no post-join use

Materialize independently in whichever branch executes. Do not create a common eager materialization merely to share code.

### Branch materialization followed by post-join whole use

Requires knowledge of whether a cache is initialized on all incoming paths.

First implementation may conservatively:

- materialize at a safe common executed dominator if one exists;
- or decline cross-join cache reuse.

Do not read an uninitialized cache slot.

### Product-valued phi/join

Out of initial scope here unless all incoming paths refer to the same virtual storage and cache state can be proven. General same-shape leaf joins are owned by `opt.data.cfg-product-joins`; this ticket should preserve compatible cache/materialization state across those joins when that later ticket lands.

## Loop semantics

Loops are the main reason current `RepeatedLoopWholeUse` exists.

Distinguish:

### Construction inside the loop

Each iteration denotes a newly computed semantic value. Materialization may occur once per iteration when required; do not cache across iterations unless value equivalence is separately proven.

### Construction outside loop, whole-value use inside

Potentially high-value case: one semantic product reused many iterations.

Goal:

```text
first executed boundary in first entered iteration -> materialize/cache
later iterations -> reuse
```

Do not simply allocate before loop entry if the loop may not execute.

Implementation options include:

- first-iteration edge splitting;
- loop-carried initialized cache state;
- conservative loop peeling;
- dedicated compiler-internal lazy cache operation.

Choose the smallest mechanism justified by `opt.data.materialization-attribution` telemetry. The ticket should not add a new bytecode unless existing control-flow/local operations make the hot reused path too expensive.

### Construction and use at same loop depth

Cache lifetime is normally one iteration unless construction is loop-invariant and proven hoisted.

## Exact-type and representation correctness

Materialization must use the existing canonical `emit_virtual_materialization` recipes so it preserves:

- exact Data type recipe;
- generic/phantom arguments;
- logical component order;
- represented component behavior;
- nested product construction;
- runtime descriptor authority.

Do not synthesize Data by raw `ProductStorage` manipulation in the compiler.

## Represented components

A virtual leaf may itself represent a logical component whose canonical physical storage uses a representation contract.

Delayed materialization must still execute canonical representation initialization when constructing the materialized Data object.

Likewise, projections from the virtual leaf remain governed by the proof that the leaf already denotes the logical component value.

Do not confuse virtual logical values with final product storage words.

## Equality, hash, `===`, and reflection

Because Data representation is not observable:

- using a cached materialized object twice must produce the same semantic equality/hash/`===` result as independently materializing twice;
- reflection must recover the exact same semantic type/components;
- code must never expose the cache object's backing identity.

Any runtime primitive that still accidentally observes backing `ObjRef` identity is a correctness blocker, not a reason to disable this optimization silently.

## GC/rooting

A cached materialized `Value` is a normal GC root while live.

Requirements:

- dedicated cache slots are inside the frame's traced local window;
- head-slot reuse updates product state so later projections never interpret a materialized object as a scalar leaf;
- trailing leaf release closes/remaps upvalues correctly if used;
- forced GC after materialization preserves the cached product and nested references.

Do not keep cached `ObjRef`s only in untraced compiler/VM side structures.

## Interaction with aliases

`opt.data.alias-propagation` alias equivalence must feed one materialization owner.

Example:

```telos
let p = Money(10)
let q = p
opaque(p)
opaque(q)
```

Target: one materialization when both uses execute along the same reusable path.

## Interaction with exact inlining

Exact inlining plus `opt.data.inlined-call-scalarization` may expose whole-value boundaries inside an inline body.

Example:

```text
caller virtual Money
 -> inlined callee projections
 -> one opaque nested call needs Money Value
 -> materialize/cache
 -> later inlined projections still use leaves
```

The cache must remain attached to the caller's virtual storage, not to a temporary callee alias.

## Planner changes

Current blanket rules:

```text
MultipleWholeValueUses -> Materialize
RepeatedLoopWholeUse  -> Materialize
```

should become more precise.

Do **not** simply delete those rejection checks.

Replace them with a materialization plan:

```text
virtualization eligibility
+
per-whole-use materialization strategy
+
cache/liveness plan
```

Candidates still materialize eagerly when:

- value mutability/escape makes virtualization unsafe;
- control flow cannot support a sound lazy plan;
- frame/local pressure exceeds budget;
- materialization itself is the only profitable use.

## Cost model

Lazy caching is not free.

Consider:

```text
number of projected uses before/after boundary
number of dynamic whole-value uses
loop multiplication
cache slot cost
extra branches/flags
object construction cost
leaf count
nested product cost
frame pressure
```

Do not add a cache slot for a one-leaf product with one one-shot whole use and no projections unless delayed materialization itself is beneficial.

## Detailed implementation sequence

### Phase A — attribution gate

Use `opt.data.materialization-attribution` to identify:

- `MultipleWholeValueUses` dynamic importance;
- `RepeatedLoopWholeUse` importance;
- actual whole-read materialization sites.

### Phase B — annotate materialization uses

Extend product plan with static whole-value site identity and cause.

### Phase C — straight-line delayed materialization

Allow a virtual product with one whole-value use after useful projections. Materialize at that use.

This alone removes `NoProfitableVirtualUse`/eager boundary cases without caching complexity.

### Phase D — straight-line cache reuse

Support several dominated whole-value uses with one cached materialization.

### Phase E — mixed projection + whole use

Use dedicated cache slot while preserving leaves.

### Phase F — alias sharing

Attach cache to `opt.data.alias-propagation` root storage.

### Phase G — branch-aware planning

Support branch-local caches and safe post-dominator reuse.

### Phase H — loop reuse where measured

Implement the smallest zero/low-overhead first-executed-boundary strategy for construction-outside-loop cases.

Do not expand into general loop invariant code motion.

## Telemetry contract

Report:

```text
product_materialization.sites
product_materialization.dynamic
product_materialization.cache_created
product_materialization.cache_hit
product_materialization.cache_miss
product_materialization.branch_local
product_materialization.repeated_construction_avoided
product_materialization.reason/cause
```

Also report frame-slot delta caused by caches.

## Correctness matrix

- one delayed whole use after projections;
- two straight-line whole uses -> one materialization;
- projection after cached materialization;
- root + alias whole uses;
- nested subproduct whole use;
- separate branches;
- post-join use;
- loop executes zero times;
- loop executes once;
- loop executes many times;
- construction inside loop;
- construction outside loop;
- represented component;
- generic/phantom Data exact type;
- equality/hash/`===` parity;
- reflection parity;
- forced GC after cache creation;
- scope exit/upvalue cleanup.

## Structural acceptance

For an eligible straight-line product:

```text
construction-time DataObject allocation = 0
projection before boundary               = leaf load
first opaque whole use                   = 1 materialization
later reusable whole use                 = cache load
later projection                         = leaf load
```

For a loop-reuse slice, repeated materialization count should fall from O(iterations) to O(1) per actual semantic product lifetime, without allocating on a zero-iteration path.

## Failure modes

- deleting `MultipleWholeValueUses` rejection without adding cache/liveness planning;
- reading cache before it is initialized on one branch;
- caching across iterations when the product is reconstructed each iteration;
- overwriting a leaf then later treating it as a scalar component;
- hoisting allocation onto a path that never executes the boundary;
- alias bindings creating separate caches for the same product;
- cached object not rooted for GC;
- bypassing canonical exact-type/represented-storage construction;
- frame-slot growth erasing the allocation win.

## Non-goals

- general escape analysis;
- general LICM;
- arbitrary object allocation sinking;
- mutable identity-bearing products/classes; reassigned transparent-product bindings are owned by `opt.data.mutable-local-scalarization`;
- universal SSA/phi construction; same-shape product joins are owned by `opt.data.cfg-product-joins`;
- unboxed interprocedural ABI;
- compact Data representation.

## Start/finish gate

Start only if `opt.data.materialization-attribution` shows whole-value policy is materially blocking useful virtualization, or `opt.data.inlined-call-scalarization` needs the mechanism for inline regions.

The first closure point is straight-line delayed/cached materialization with exact type/GC parity. Branch/loop sophistication should be added only when telemetry proves it pays.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
