---
ticket_code: T0047
---

# opt.data.collections-text-and-iterator-allocation — Eliminate avoidable collection, text and iteration allocation

Priority: P1 (P0 if parser profile implicates) | State: OPEN / PARTIAL — string and join borrowing is closed under [opt.data.borrowed-string-primitive-access](../closed/opt.data.borrowed-string-primitive-access.md); other collection and iterator costs remain | Evidence: remaining per-entry products and repeated hash traversal | Dependencies: opt.call.preparation-and-conformance-reuse call prep, opt.heap.guest-allocation-and-collection accounting. Ownership: COLL004/COLL007 and reusable iterator modernization.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings

- primitive/mod.rs::expect_string (~299) returns owned String by string.value(), which clones immutable backing (heap/string.rs:49). primitive/string.rs::string_add (~49) clones both operands then appends, allocates new StringObject and recomputes content hash. Unavoidable result copy is different from avoidable operand copies. StringObject eagerly calculates djb2 on every creation. string_class_raw_join (~383) copies entire List<Value> with to_vec despite only reading list and string bytes before final allocation; raw_slice (~208) owns selected substring. Do not alter Unicode byte/character/boundary semantics.
- primitive/map.rs::map_iter_next (~179) obtains cached persistent leaf (already optimized), builds labeled key/value tuple with Vec, interns labels and wraps Some for each item. This is public product semantics, not automatically removable; internal iteration consumption can avoid materialization only under exact nonescaping observation and protocol semantics.
- map_hash (~114) walks every entry and invokes value hash under user callbacks, even though key hashes stored. Caching whole hash is only sound for stable value/equality contracts; mutable components or effectful hash disallow it. Existing allocation-free collision lookup, bulk HAMT and cached leaf traversal should not be redone.
- primitive/tuple.rs::tuple_from_list_internal (~65) copies elements before immutable tuple construction, tuple slice copies labels; freeze/thaw in heap/mod.rs deliberately copies to preserve alias isolation. Audit unnecessary intermediate copies, not correctness-required mutable→immutable copies.

## Solution

Add borrowed string access helper returning &str tied to VM borrow; migrate read-only primitives and concatenation in lexical scope ending before VM allocation/reentry. For add, checked total len, reserve one output, push both borrowed operands, then allocate owned result; no cloned operands. Join borrow list directly for checked two-pass total len + copy, then release borrow before allocation; maintain type validation and numeric/byte limits. Use native builder for repeated concatenation/join when public builder contract permits; do not silently fuse observable overridden + operations or expose mutable immutable String backing. Eager hash could be deferred via immutable cached OnceCell or computed during construction when proven beneficial; benchmark short vs long strings; same djb2 hash semantics. Avoid substring copies for internal reads through existing Substring/view with owner retention; materialize String only when requested. Test huge source retention by small slice and UTF-8.

For collections, profile guest allocation per item and hash callback count. Prebind static key/value label symbols and product layout for MapIter; build product directly into canonical storage without temporary vectors if exact shape. For trusted internal fold/scan or compiler-proven nonescaping iterator paths, consume native cursor without allocating transient Some/tuple, but preserve generic iterator contract, sticky exhaustion, callback ordering, effect and mutation visibility. Do not introduce special native loops bypassing overridable iterate/next or witnesses. Keep public Option and tuple observable where required.

Persistent hash: inspect map literal repeated persistent updates vs existing build_distinct/prepare_insert_distinct; choose builder bulk path only after sequential duplicate detection, hash/equality callbacks, failure order and reentry roots preserved. Cache aggregate hashes only for values whose hash/equality are certified stable and effect-free; otherwise retain traversal. Use existing cached leaf/ordinal compaction, test collisions and insertion order; never cache by object address alone. Optimize temporary allocations before changing persistent representation.

## Acceptance

- Counters: copied UTF-8 bytes, operand/result allocations, hash bytes/callbacks, iterator per-element products, temporary vectors and retained backing. One concat output allocation (excluding wrapper) and zero operand clones, join no full input-vector copy; maintain identical output/hash/error/Unicode behavior.
- Run ASCII/Unicode, many tiny tokens, large joins, repeated append builder, substring boundaries, overflow and GC/reentry tests. Map/set/list/array/pack/tuple and mutation/alias/duplicate-key tests, sticky exhaustion and custom iterator/effect tests. Source-denied collections behavior same.
- Bench 1k/10k/100k elements, parser lex/parse workload and ecom map/record workloads with matched semantic outputs. Retain historical persistent versions, forced GC and adversarial collision cases. No assertion that immutable collections are free of allocation or hashes universally cacheable.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED for specific avoidable copies; broader iterator/product impact needs measurement.**

`expect_string` returns an owned `String` by calling `StringObject::value()`, which clones the complete UTF-8 buffer. `String::+(_)` therefore clones both operands before allocating the concatenated result. This is source-confirmed avoidable operand copying because the immutable heap strings can be borrowed for the duration of result construction.

`String.class::rawJoin(_)` still copies the entire input `List<Value>` with `to_vec()` before two read-only passes over its elements and one final result allocation. `tuple_from_list_internal` and tuple label slicing also copy, but some mutable-to-immutable/product copies are semantic and need separate escape/alias analysis.

Keep public iterator `Option`/tuple product materialization out of the "obviously redundant" category until a nonescaping internal path is demonstrated. The first safe implementation slice is borrowed string operands plus removal of the read-only join list copy, with GC/reentry borrows ending before VM allocation.

See `../audits/2026-12-03-architecture-verification/performance-attribution.md`.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/heap/mod.rs contains product and collection allocation paths; vm/runtime_counters.rs::StringPrimitiveCounters and ProductCounters expose scoped observations. Existing borrowed string work has its own closed owner.

Profile remaining collection construction, hash traversal and iterator allocation by operation. Preserve rooted values across reentry; no blanket removal of argument buffers. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)
