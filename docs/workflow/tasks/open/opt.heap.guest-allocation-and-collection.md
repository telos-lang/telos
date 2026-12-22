---
ticket_code: T0046
---

# opt.heap.guest-allocation-and-collection — Make guest heap accounting and GC proportional to memory pressure

Priority: P0 for budget correctness/performance; P1 collector tuning | State: OPEN | Evidence: source-confirmed scans, incomplete size estimates and object-count-only trigger | Dependencies: opt.runtime.metadata-memory-and-resource-lifetime typing metadata roots; opt.runtime.interpreter-safepoints-and-execution-control budget consumer. Ownership: MEMM001, PERF004.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings

heap/mod.rs::estimated_object_bytes (~198) charges size_of<Object> plus selected logical payload sizes. List/Array use len not capacity; several boxed objects/side tables and BigInt backing fall through to zero extra. Heap::insert (~350) adds estimate, GC threshold is object count, not bytes; mutation growth is not reflected by insert. refresh_live_estimated_bytes (~345) recomputes whole heap. Thus the gauge is neither exact host allocation nor continuously up to date for mutable payloads. Large buffers/strings/BigInts or list growth can cause different pressure for same object count.

Heap::collect (~856–914) allocates fresh SecondaryMap marks and gray Vec, traces each live object's side-table roots, retains objects and three side tables separately, then performs another pass to estimate live bytes. VM::force_gc (vm/gc.rs:253) allocates root Vec each time and prunes method descriptors. Mark/sweep and 4x backoff for low yield are intentional earlier improvements (source cites Skynet F11); don't replace them blindly. GC root safety is paramount. Distinguish live graph, slot-map capacity, retained Rust metadata, and actual RSS.

## Solution

Establish an explicit logical retained-byte accounting model. Audit allocation and every capacity-changing mutable collection operation (push/splice/clear/reserve/thaw/freeze, map rehash/compaction, buffers, fiber stack/frame storage, bigint limbs, object-specific boxed payload and side-table growth). Update a per-object or aggregate ledger by before/after retained capacity at mutation boundaries; count shared backing once under a documented ownership scheme. Keep guest heap and Rust-side runtime metadata separate (opt.runtime.metadata-memory-and-resource-lifetime). Do not label logical estimates exact allocator bytes; calibrate with allocation profiles.

Trigger GC on object pressure OR tracked byte pressure with minimum thresholds, live-size-aware growth and existing low-yield backoff. Check hard policy limits on guest-reachable allocation/resize before publication where required; do not force collection during heap allocation, because Rust locals may be unrooted. Latch and service at safepoint; reserve fallibly and return typed limit where existing resource contract demands. Integrate opt.runtime.interpreter-safepoints-and-execution-control gauge access. Include large object/resize cases and prevent a single enormous allocation bypassing policy simply because object count small.

During collection, accumulate survivor estimates in existing sweep/retain traversal or mark traversal as appropriate (ensure shared allocations not double counted). Avoid separate whole-heap recount if ledger exact. Reuse root/gray/mark scratch capacity across collections only if reset/generation safety is proven; SecondaryMap marks keyed by generational ObjRef, stale marks forbidden. Account retained scratch and cap capacity after high-water bursts. Prefer visitor-based tracing if it removes temporary root allocations without losing root coverage. Keep exhaustive VM destructure root audit. Do not introduce moving/generational GC until allocation/trace/sweep data establishes need and write barriers/root model proven.

## Acceptance

- Low-limit tests: mutate list/map capacity, allocate large bytes/bigints, many tiny objects, shared immutable backing, fiber stack growth; gauges match reference recompute under documented accounting and budget error is exact. No O(H) scans on ordinary mutations.
- Forced GC between native reentrant sends, closures/upvalues, captured worlds, constructor/evidence roots, persistent collections, fibers and reflection. Verify cycles reclaimed and all roots survive. Scratch reuse never marks stale generation.
- Measure allocation count/bytes, root count, edges traced, mark/sweep time, objects/bytes reclaimed, pause distributions, peak retained capacity/RSS for tiny-object churn, mostly-live Skynet/fiber case, large buffer few-object case, parser/ecom. Compare previous collector unchanged as reference; no reduced GC frequency by unbounded growth.
- Existing GC stress suite and MEMM001 invariants pass. Only consider nursery or incremental collector as later evidence-driven design; no automatic JIT or moving collector mandate.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED, with several accounting claims narrowed.**

The heap still updates `live_estimated_bytes` on object insertion, explicit full refresh and collection. No general mutation path maintains the gauge as mutable payload capacity changes. GC pressure is still latched by `self.objects.len() >= self.next_gc`, so object count rather than tracked bytes drives ordinary collection. `Heap::collect` performs a full live-object estimate pass after sweep.

The estimator is more complete than the original ticket implied: Buffer and BoundedStorage use capacity, persistent hash nodes account boxed payload, and mutable map/set receive an approximate payload charge. List and Array still use logical length rather than capacity, and the gauge remains stale across ordinary mutation until refresh/collection. Keep these existing improvements and audit remaining object variants before claiming a complete byte model.

The architectural issue therefore remains continuous mutation accounting plus byte-sensitive pressure, not merely a better `estimated_object_bytes` switch.

See `../audits/2026-12-03-architecture-verification/memory-and-resource-ownership.md`.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/heap/mod.rs::estimated_object_bytes, refresh_live_estimated_bytes, insert and collect provide partial estimates and full refresh. Mutable payload growth is not generally continuously accounted.

Retain existing estimator coverage and audit capacity changes and shared backing. Byte-sensitive pressure and hard limits require mutation accounting and safe safepoint service. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)
