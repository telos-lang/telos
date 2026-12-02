# Persistent Update

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Update a mapping without changing the previously observed value.

## Scenario

The key x maps to 1 in an original Map and 2 in a revised Map.

## Design and breakdown

Map.setting returns a Map<K,V> rather than mutating its receiver. Read both values through get.

![Persistent update preserves previous state](diagrams/collections-collection-builder-overview.diagram.svg)

### Persistent update and shared storage

![Persistent update and shared storage](diagrams/persistent-storage-sharing.diagram.svg)

Illustrative persistent tree update: a new root and changed branch coexist with the old version, while an unchanged leaf can be shared. This is a storage design illustration, not a claim about exact Map allocation or current implementation layout.

## Complete source

File: [main.telos](examples/persistent-update/main.telos). Requires a compatible Universe.

```telos
let original = Map<String, Int>().setting(1, for: "x")
let revised = original.setting(2, for: "x")
System.print(original.get("x").unwrap)
System.print(revised.get("x").unwrap)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/collections/collection-builder/examples/persistent-update/main.telos
```

Expected output (not observed):

```text
1
2
```

## Guarantees and obligations

Persistent collection structure does not deep-freeze arbitrary reference elements; key equivalence is governed by Hash.

## Alternatives and trade-offs

Use a MutMap for an explicitly owned build phase with a supported freeze boundary.

## Verification and references

No passing receipt is claimed here.

- [Normative owner](../../../../../../../docs/spec/lang/traits/collection-capabilities.md)
- [Related repository source](../../../../../../../packages/universe/src/collection/map.telos) — provenance, not verification.
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

[Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).
