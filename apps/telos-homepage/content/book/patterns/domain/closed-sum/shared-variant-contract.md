# Shared Variant Contract

**Status: spec-level complete-source draft; existing debug parser rejected the source; execution blocked.**

## Intent

Expose a common observation across differently shaped cases without moving their payloads into a shared constructor.

## Scenario

Two events have timestamps 10 and 20, with unrelated business payloads.

## Design and breakdown

The root declares occurredAt as a component contract. Each variant supplies its own matching component; consumers of the root may read it.

## Complete source

File: [main.telos](examples/shared-variant-contract/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Event {
  occurredAt: Int

  Opened(_ order: Int, _ occurredAt: Int)
  Closed(_ reason: String, _ occurredAt: Int)
}

fn timestamp(_ event: Event) -> Int = event.occurredAt

System.print(timestamp(Opened(42, 10)))
System.print(timestamp(Closed("done", 20)))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/domain/closed-sum/examples/shared-variant-contract/main.telos
```

Expected output (not observed execution):

```text
10
20
```

## Guarantees and obligations

A root contract is not an inherited extra constructor argument; case construction explicitly supplies its own payload and timestamp.

## Alternatives and trade-offs

Use a separate envelope product if all cases must share exactly the same independently owned metadata.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/authorization.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)

### Observed parser blocker

The existing debug binary returned:

```text
Error: data.mixed_body: algebraic declaration body cannot mix product components and sum cases (at bytes 11..121)
```

The authoritative owner describes the intended syntax; this receipt does not establish whether the latest compiler source has the same limitation.
