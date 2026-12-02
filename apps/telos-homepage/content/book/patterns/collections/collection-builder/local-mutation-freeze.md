# Local Mutation and Freeze

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Build a collection efficiently using local mutation, then expose a persistent value.

## Design

Keep a mutable builder under one owner, append or update until construction completes, then invoke the actual supported freeze operation to obtain an independent persistent collection representation. Do not leak the builder to consumers.

### Mutable builder and frozen snapshot

![Mutable builder and frozen snapshot](diagrams/storage-freeze-boundary.diagram.svg)

Illustrative freeze boundary: a builder has mutable storage, and a frozen value has stable storage. Later mutation must preserve the frozen value. The separate storage boxes do not assert the implementation always copies.

### Bounded and frozen storage contracts

![Bounded and frozen storage contracts](diagrams/universe-dense-storage-contract.diagram.svg)

Actual internal storage declarations. BoundedStorage owns mutable capacity and initialized elements; FrozenStorage exposes the stable read surface. Freeze copies initialized values without a deep freeze of payloads, according to the source documentation.

## Demonstration contract

After freezing, subsequent mutation of a retained builder must not change the frozen collection's structural observations according to its contract.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Freeze may be shallow: mutable referenced elements are not necessarily frozen. Use the current concrete mutable/persistent APIs rather than an invented universal freeze method.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/collection-capabilities.md)
- [Repository reference](../../../../../../../packages/universe/src/collection/mutable_map.telos).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
