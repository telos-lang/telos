---
ticket_code: T0264
status: planned
priority: P1
work_unit: T7
gate: G7
wave: 2
decisions: [D4, D6, D11]
depends_on: [T0261, T0262, T0263]
---

# Migrate argument guards and preserve interval and overlap catch sets

Planned · P1 · [T7](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves) · [G7](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D4, D6, D11](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Migrate structured conditions](universe.errors.structured.md) · [Preserve decoding facts](universe.errors.text.md) · [Return selector failures](universe.errors.selectors.md).

## Scope

Move the ArgumentError hierarchy to explicit products and grouping witnesses. Supply factories and migration rules that domain owners can use without manufacturing a selector or argument slot.

## Implementation

1. Inventory broad annotations, constructors, subclass checks and the overlay's ArgumentError.at calls. Rewrite broad catches to ArgumentFailure and preserve plain ArgumentError construction. Resolve exact selectors and zero-based slots at guards with a unique argument.
2. Use the selector-only route for joint constraints. Keep missing metadata absent and preserve guard order. Convert interval validation, overlap, range-bound failures, take/skip checks and message argument producers.
3. Give IntervalError an explicit reason and both actual endpoints. Keep RangeOverlapError as its own product with both group witnesses. Publish the shared IndexingError and CollectionConflict declarations and diagnostic re-exports here so tuple and collection producers can migrate independently. Recheck negative memberships before changing any public alias.

## Acceptance criteria

- [ ] Plain argument, interval and overlap errors all match the historical broad set. Only overlap also matches CollectionFailure among those three. A duplicate key misses ArgumentFailure.
- [ ] Unordered, empty and reversed endpoints, open bounds and absent sizes retain distinct reasons or products and the original values where defined. Rejected inserts leave the map unchanged.
- [ ] Overloads select the correct selector and slot. A joint guard names no arbitrary slot. Two consumers can construct and catch the intended family after import without granting all arguments collection membership.

## Verification

Include the [shared family checks](README.md#shared-family-checks) in the evidence for this wave.

Record the constructor and catch matrix plus a guard census by declaring selector. Run an interval ordering fixture, overlap rejection, negative adapter counts and a cross-module group catch.

## References

- Telos source · [`diagnostic/indexing.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/indexing.telos) · [`diagnostic/argument.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/argument.telos) · [`collection/interval.telos`](../../../plans/universe/errors/source/universe/src/collection/interval.telos) · [`collection/range.telos`](../../../plans/universe/errors/source/universe/src/collection/range.telos) · [`collection/range_map.telos`](../../../plans/universe/errors/source/universe/src/collection/range_map.telos) · [`iteration/adapters/skip.telos`](../../../plans/universe/errors/source/universe/src/iteration/adapters/skip.telos) · [`iteration/adapters/take.telos`](../../../plans/universe/errors/source/universe/src/iteration/adapters/take.telos) · [`message.telos`](../../../plans/universe/errors/source/universe/src/message.telos)
- Rust reference · [`bridge.rs · Checked`](../../../plans/universe/errors/source/rust/src/bridge.rs#L20) · [`flow.rs · handler`](../../../plans/universe/errors/source/rust/src/flow.rs#L69) · [`recipe.rs · bind`](../../../plans/universe/errors/source/rust/src/recipe.rs#L191)
- Integration points · [`packages/universe/src/diagnostic/argument.telos`](../../../../../packages/universe/src/diagnostic/argument.telos) · [`packages/universe/src/collection/interval.telos`](../../../../../packages/universe/src/collection/interval.telos) · [`packages/universe/src/collection/range_map.telos`](../../../../../packages/universe/src/collection/range_map.telos) · [`telos-core/src/primitive/range.rs`](../../../../../telos-core/src/primitive/range.rs) · [`telos-core/src/primitive/message.rs`](../../../../../telos-core/src/primitive/message.rs) · [`telos-core/src/primitive/mod.rs`](../../../../../telos-core/src/primitive/mod.rs)
- Design and evidence · [class ledger](../../../plans/universe/errors/migration.md#class-ledger) · [producers and callers](../../../plans/universe/errors/migration.md#producers-and-callers) · [universe source](../../../plans/universe/errors/inventory.md#universe-source)
