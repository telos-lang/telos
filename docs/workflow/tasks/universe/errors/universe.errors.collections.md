---
ticket_code: T0265
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 2
decisions: [D2, D3, D6, D11]
depends_on: [T0264]
---

# Preserve rejected indices, keys, slice bounds and atomic mutation

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D2, D3, D6, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Retain argument coordinates](universe.errors.arguments.md).

## Scope

Align source and native collection failures with the requested coordinate and the pre-operation state. Preserve which operations return Option, return Result or raise a concrete failure.

## Implementation

1. Migrate sequence, map, text index and rawSliceBounds producers. Capture the requested index before normalization, count, bounds including non-integral and open endpoints, and text-boundary reason. Forward the same value through get where the surface raises.
2. Check list insert, remove, swap and replace, indexed dictionary move and insert, ordered set duplicates, mutable keys and both bijection directions. Preserve the existing capacity refusal until the limits ticket migrates its producer. Capture the first duplicate by iteration order and preserve the old ordered-set argument catch.
3. Prove assignment and callback compatibility before narrowing any public Result. Select a closed union only with portable evidence, otherwise use the narrowest witnessed group covering all old members or document the heterogeneous AnyError set. Keep capacity evidence available for the limits ticket.

## Acceptance criteria

- [ ] Negative indices, each bad swap operand, invalid slice endpoints and a non-boundary string index report the requested coordinates. A missing optional key still yields None and the strict lookup retains its actual key.
- [ ] Duplicate and bijection failures preserve typed key/value access while Debug and host output hide sensitive entries. A rejected write leaves sequence, cursor, order and both dictionary directions unchanged.
- [ ] Each public Result has a compiled assignment and callback fixture. Its error survives get with the exact original case. Positive and negative group catches agree after import.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Use table-driven source and native fixtures with before/after snapshots, including mutable keys and a failed slice replacement. Save result signatures and source-denied catch evidence.

## References

- Telos source · [`diagnostic/indexing.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/indexing.telos) · [`diagnostic/argument.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/argument.telos) · [`collection/.telos`](../../../plans/universe/errors/source/universe/src/collection/.telos) · [`collection/array.telos`](../../../plans/universe/errors/source/universe/src/collection/array.telos) · [`collection/buffer.telos`](../../../plans/universe/errors/source/universe/src/collection/buffer.telos) · [`collection/bytes.telos`](../../../plans/universe/errors/source/universe/src/collection/bytes.telos) · [`collection/indexed_dict.telos`](../../../plans/universe/errors/source/universe/src/collection/indexed_dict.telos) · [`collection/list.telos`](../../../plans/universe/errors/source/universe/src/collection/list.telos) · [`collection/map.telos`](../../../plans/universe/errors/source/universe/src/collection/map.telos) · [`collection/mutable_map.telos`](../../../plans/universe/errors/source/universe/src/collection/mutable_map.telos) · [`collection/ordered_set.telos`](../../../plans/universe/errors/source/universe/src/collection/ordered_set.telos) · [`collection/range_map.telos`](../../../plans/universe/errors/source/universe/src/collection/range_map.telos) · [`collection/vector.telos`](../../../plans/universe/errors/source/universe/src/collection/vector.telos) · [`string.telos`](../../../plans/universe/errors/source/universe/src/string.telos) · [`string_index.telos`](../../../plans/universe/errors/source/universe/src/string_index.telos) · [`text/substring.telos`](../../../plans/universe/errors/source/universe/src/text/substring.telos)
- Guest fixtures · [`collectionFailureRetainsTheRequestedIndex`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L136)
- Rust reference · [`native.rs · box_result`](../../../plans/universe/errors/source/rust/src/native.rs#L87) · [`flow.rs · ResultShape`](../../../plans/universe/errors/source/rust/src/flow.rs#L81) · [`bridge.rs · frozen_node`](../../../plans/universe/errors/source/rust/src/bridge.rs#L179)
- Integration points · [`telos-core/src/primitive/index.rs`](../../../../../telos-core/src/primitive/index.rs) · [`telos-core/src/primitive/slice.rs`](../../../../../telos-core/src/primitive/slice.rs) · [`telos-core/src/primitive/list.rs`](../../../../../telos-core/src/primitive/list.rs) · [`telos-core/src/primitive/buffer.rs`](../../../../../telos-core/src/primitive/buffer.rs) · [`telos-core/src/primitive/indexed_dict.rs`](../../../../../telos-core/src/primitive/indexed_dict.rs) · [`telos-core/src/primitive/ordered_set.rs`](../../../../../telos-core/src/primitive/ordered_set.rs) · [`telos-core/src/primitive/bijection.rs`](../../../../../telos-core/src/primitive/bijection.rs) · [`telos-core/src/primitive/mod.rs`](../../../../../telos-core/src/primitive/mod.rs) · [`telos-core/src/primitive/string.rs`](../../../../../telos-core/src/primitive/string.rs) · [`packages/universe/src/collection/list.telos`](../../../../../packages/universe/src/collection/list.telos)
- Design and evidence · [class ledger](../../../plans/universe/errors/migration.md#class-ledger) · [producers and callers](../../../plans/universe/errors/migration.md#producers-and-callers) · [behavioral oracles that are easy to miss](../../../plans/universe/errors/verification.md#behavioral-oracles-that-are-easy-to-miss)
