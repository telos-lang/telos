# Hash Index

**Status: source-guided design draft; standalone demonstration pending.**

## Intent and scenario

Index values by canonical key equivalence instead of performing a linear search on every lookup.

## Design

Require the key domain's Hash evidence. Use persistent Map setting/get or a mutable builder as appropriate; rely on the witness's canonical key equivalence and verify collision behavior.

## Demonstration contract

Equivalent keys retrieve the same association; a nonmember Any query misses; colliding but unequal keys remain distinguishable.

The linked repository material is a reading reference for this mechanism, not a dedicated standalone source bundle or passing execution receipt.

## Guarantees, obligations and alternatives

Hash equality is not necessarily public ==. Never replace the defined key-equivalence relation with a raw hash comparison.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/traits/collection-capabilities.md)
- [Repository reference](../../../../../../../packages/universe/src/collection/map.telos); locate `export native class Map` (line 43).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
