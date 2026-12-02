# Optional Outcome

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Model absence explicitly when callers do not need a reason.

## Scenario

A lookup finds a code for id 7 and returns no result for id 8.

## Design and breakdown

lookup returns Option<Int>; display exhaustively handles Some and None.

## Complete source

File: [main.telos](examples/optional-outcome/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
fn lookup(_ id: Int) -> Option<Int> {
  if id == 7 { return Some(42) }
  None
}

fn display(_ value: Option<Int>) -> String {
  match value {
    Some(code) => "\(code)"
    None => "missing"
  }
}
System.print(display(lookup(7)))
System.print(display(lookup(8)))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/errors/typed-failure/examples/optional-outcome/main.telos
```

Expected output (not observed execution):

```text
42
missing
```

## Guarantees and obligations

Option does not distinguish missing, denied and unavailable. Do not collapse those outcomes if callers must react differently.

## Alternatives and trade-offs

Use Result<T,E> or a domain sum when failure categories have meaning.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/diagnostic/result.md)
- [Related repository source](../../../../../../../examples/ecom/src/workflows.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
