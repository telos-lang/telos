# Capability Segregation

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Constrain a consumer to the smallest capability required by its task.

## Scenario

A report reads a balance without requiring a writer.

## Design and breakdown

Readable and Writable are independent traits. report requires evidence only for Readable; the provider supplies its conformance.

## Complete source

File: [main.telos](examples/capability-segregation/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
trait Readable {
  read -> Int
}
trait Writable {
  write(_ value: Int) -> Unit
}

data Snapshot(_ balance: Int)

impl Readable for Snapshot {
  read -> Int = balance
}

fn report<T>(_ source: T) -> Int where T |= Readable {
  source.read
}

System.print(report(Snapshot(42)))
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/capabilities/capability-contract/examples/capability-segregation/main.telos
```

Expected output (not observed execution):

```text
42
```

## Negative fixture

The provider has no Readable conformance. File: [reject.telos](examples/capability-segregation/reject.telos).

```telos compile_fail
trait Readable {
  read -> Int
}
trait Writable {
  write(_ value: Int) -> Unit
}

data Snapshot(_ balance: Int)

impl Readable for Snapshot {
  read -> Int = balance
}

fn report<T>(_ source: T) -> Int where T |= Readable {
  source.read
}

data Unreadable()
let invalid = report(Unreadable())
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/capabilities/capability-contract/examples/capability-segregation/reject.telos
```

The intended semantic diagnostic remains to be verified independently of parse and bootstrap success.

## Guarantees and obligations

Trait evidence admits operations; it does not prove authorization or prevent the original provider from exposing other operations.

## Alternatives and trade-offs

Use an authority-confined surface when omitted operations must be inaccessible, not merely absent from a generic bound.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/objects/traits.md)
- [Related repository source](../../../../../../../examples/ecom/src/capability_workflow.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
