# RTO-011 — Quantify and reduce Ecom allocation/GC pressure

Priority: **P1–P2**  
State: **OPEN / measurement-first**  
Existing owner: [OPT-013](../../optimization/tickets/OPT-013-guest-heap-allocation-and-collection.md), MEMM001  
Depends on: RTO-001 counters; informs RTO-009.

## Problem

Pricing's 10k -> 100k scaling shows a modest per-order slowdown and the source appears to create multiple `Money` values per iteration. This suggests allocation/GC pressure, but the fiscal benchmark proves allocation cannot explain all runtime cost.

RTO-011 is deliberately narrower than "replace the collector." It answers:

1. what does Ecom allocate?
2. which objects survive?
3. how much benchmark time is allocator/GC?
4. which pressure is removable through representation vs collector tuning?

## Required counters

Per benchmark and per order/application:

- heap object allocations by `Object` category;
- logical payload bytes;
- backing capacity where tracked;
- temporary Rust allocations on VM paths if profiler can attribute them;
- GC requested/serviced;
- roots and edges traced;
- live objects/bytes before/after;
- swept objects/bytes;
- mark/sweep duration;
- max pause;
- allocation-trigger threshold evolution.

Explicitly identify:

- `Data`/`Money`;
- bound Family object (should be one-time, not per order);
- lists/temporary collections;
- strings (should be near zero in hot pricing if RTO-002 succeeds);
- BigInt (fiscal common case should normally stay immediate unless overflow).

## Reconcile OPT-013 accounting

OPT-013 already owns continuous logical retained-byte accounting and byte-sensitive pressure.

RTO-011 should use that work rather than build Ecom-specific accounting.

Important known problems to preserve in scope:

- object-count GC trigger does not model large few-object pressure;
- mutable payload growth can leave live-byte estimate stale;
- full refresh is O(heap);
- collection can perform a separate survivor-byte pass.

Ecom evidence should help prioritize which of these matter to real application execution.

## Allocation lifetime analysis

For each high-frequency object category classify:

- dies before next GC;
- survives one collection;
- long-lived;
- shared/frozen;
- created solely as an intermediate value.

This determines the right optimization:

- intermediate one-field data -> RTO-009 / future scalar replacement;
- temporary call metadata -> RTO-002/RTO-005;
- collector scratch -> MEMM001;
- genuinely long-lived objects -> representation density, not nursery alone.

## Collector options — evidence order

### First: accounting and threshold

Implement OPT-013's O(1) mutation-aware logical byte gauge and byte pressure if not already landed.

### Second: remove unnecessary allocation

RTO-002/RTO-005/RTO-009 should reduce objects before tuning collection.

### Third: collector micro-cost

Measure root-vector allocation, mark scratch, sweep passes and retained-capacity behavior. Reuse scratch only with generational ObjRef correctness.

### Last: nursery/generational collector

Only open a generational/moving collector implementation if evidence shows:

- high short-lived allocation rate remains after representation work;
- mark/sweep pause/throughput is a material fraction;
- write barrier/root model can preserve semantics;
- expected gain justifies large complexity.

No automatic collector rewrite is authorized by this ticket.

## GC safety invariants

Preserve MEMM001:

- collection only at coherent safepoints;
- every live guest handle rooted;
- native reentry temp roots;
- open/closed upvalues;
- parked/running fibers;
- current and historical dispatch worlds;
- typing/conformance environments that retain handles;
- reflection/proxy/storage registries.

## Verification workloads

- Ecom pricing 10k/100k;
- fiscal as low-allocation control;
- small immutable data churn;
- mostly-live heap;
- large Buffer/Bytes;
- fiber churn;
- forced GC with captured closure/world.

## Decision thresholds

Do not hard-code a required GC percentage, but use findings to choose:

- if GC + allocation is small: prioritize execution core, defer collector work;
- if allocation is high but GC low: representation/allocation fast path first;
- if GC pause/trace dominates: execute OPT-013/MEMM001 improvements;
- if short-lived objects dominate after RTO-009: evaluate nursery design.

## Acceptance

The ticket closes with an attributable allocation/GC profile and either:

- implemented measured improvements under OPT-013/MEMM001; or
- an evidence-backed decision that collector changes are not currently a priority.

"GC is probably slow" is not an acceptable outcome.


## Separate guest-heap allocation from Rust host allocation

Ecom runtime cost can come from two allocation domains:

### Guest heap

Examples:

- Money/Data objects;
- Family/callable objects;
- closures;
- LargeInt;
- strings/lists created by guest semantics.

Owned by `Heap`/MEMM001.

### Rust host temporaries

Examples:

- selector-decoding `String`/`Vec`;
- temporary label vectors;
- route viable-arm vectors;
- argument/environment copies;
- profiler/metrics storage.

These may not appear in guest heap counters but still affect runtime.

RTO-001 plus an allocator/profile tool should distinguish them. RTO-002 may reduce host allocation without changing guest object counts.

## Ecom allocation hypothesis table

Before measurement, record hypotheses explicitly:

| Source expression | Expected category | Frequency hypothesis |
|---|---|---|
| `Money(1000 + ...)` | Data | 1/order |
| `DiscountPolicy.apply -> Money(...)` | Data | up to 1/order |
| `total.plus -> Money(...)` | Data | 1/order |
| bound `apply` | Family/callable | once/benchmark |
| ordinary arithmetic | immediate Int | no guest alloc unless overflow |
| selector/layout | Rust host temp | potentially per call today |

Then compare actual counters. Any discrepancy is valuable architecture evidence.

## Allocation-site attribution

For high-frequency guest object categories, add an optional coarse allocation-site ID or descriptor ID.

Avoid storing full source spans per allocation. A small enum/category is enough:

```text
DataConstruction
Closure
FamilyAcquisition
LargeIntPromotion
Message/DNU
RuntimeMetadata
Other
```

For Data, descriptor ID can reveal Money specifically.

## Survivor analysis implementation

At GC, optionally count survivors/reclaimed by category.

This can be done during sweep without storing per-object lifetime histories.

For example:

```text
Money allocated 300k
Money survived GC 2
Money reclaimed 299,998
```

would strongly support compact representation or nursery/scalar replacement.

If most Money objects are reclaimed before a GC because heap threshold is large, allocation cost may dominate more than tracing.

## GC trigger analysis

Record each collection's trigger:

- object-count threshold;
- explicit force;
- allocation/resource limit;
- test/host request.

Once byte-sensitive pressure lands, record byte threshold separately.

This prevents attributing an explicit benchmark teardown GC to steady-state pressure.

## Collector phase timing

If practical, split:

```text
root enumeration
mark
sweep
post-accounting
side-table pruning
```

Use one timestamp per phase, not per object.

This identifies whether OPT-013's extra accounting pass or root construction is material.

## RTO-009 decision example

Suppose pricing stress shows:

```text
~300k Money objects
<1% survive
15% wall time in GC
significant time in Heap::alloc
```

Then RTO-009 has strong evidence.

If instead:

```text
~300k Money objects
GC <2% wall
call/operator profile dominates
```

RTO-009 may still help allocation throughput, but RTO-003/005/007 should remain ahead.

## Nursery decision evidence

A nursery is justified only if, after representation work:

- short-lived heap allocation remains high;
- survivor ratio is low;
- mark/sweep traverses many old/live objects repeatedly;
- write barrier overhead is likely smaller than saved tracing.

Create a dedicated design ticket/program at that point. Do not implement a nursery inside RTO-011 as an unreviewed extension.

## Memory correctness

Logical byte accounting must distinguish:

- object header/slot storage;
- owned capacity;
- shared backing counted once;
- runtime metadata outside guest heap.

Document approximation error. The project does not need allocator-exact bytes to make pressure proportional, but it must not label logical estimates as exact RSS.


## Add virtual-product attribution

Because LANG005 P2 is the preferred first product optimization, allocation evidence should include compiler/runtime materialization decisions.

For each relevant Data constructor site report:

```text
source constructions
virtualized constructions
materializations
heap allocations
```

Where possible classify materialization reason:

- call argument;
- call result;
- capture/storage;
- reflection;
- dynamic/unknown use;
- represented storage;
- optimizer-disabled fallback.

This tells us whether remaining allocation is a GC problem or a call/escape-analysis problem.

## ProductStorage-specific allocation accounting

A materialized Data value can incur:

- `Vec<Value>`/argument collection in `ConstructData`;
- mapping into component slots;
- `ProductStorage::from_values`;
- DataObject allocation;
- Heap slot allocation.

Guest-heap object counters alone may miss temporary Rust allocations used during construction.

Use profiler/allocator attribution to determine whether reducing DataObject count also eliminates the dominant host allocation.

## Construction path structural target

For a closed Data constructor whose descriptor cache is warm:

```text
descriptor resolution:
  cache hit

then either:
  virtual product -> no runtime construction
or
  materialized -> minimal ProductStorage + DataObject
```

Repeated exact-type metadata/descriptor composition should not occur for a closed cached construction.

If RTO-001 observes otherwise, that becomes a concrete subtask under LANG005/data runtime rather than a generic GC issue.
