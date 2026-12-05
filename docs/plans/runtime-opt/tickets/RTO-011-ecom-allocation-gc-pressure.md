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
