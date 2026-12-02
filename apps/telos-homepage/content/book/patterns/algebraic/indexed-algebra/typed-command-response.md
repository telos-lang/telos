# Typed Command–Response

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Encode the response type in the command algebra, not in a cast at the caller.

## Scenario

Count returns Int; Label returns String.

## Design and breakdown

Command<R> chooses R at construction. interpret eliminates the indexed cases and yields the corresponding result.

## Complete source

File: [main.telos](examples/typed-command-response/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Command<R: Type> {
  Count -> Command<Int>
  Label(_ value: String) -> Command<String>
}

fn interpret<R: Type>(_ command: Command<R>) -> R {
  match command {
    Count => 3
    Label(value) => value
  }
}

let count: Int = interpret(Command<Int>::Count)
let label: String = interpret(Command<String>::Label("ready"))
System.print(count)
System.print(label)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/algebraic/indexed-algebra/examples/typed-command-response/main.telos
```

Expected output (not observed execution):

```text
3
ready
```

## Negative fixture

The Count command determines Int, not String. File: [reject.telos](examples/typed-command-response/reject.telos).

```telos compile_fail
data Command<R: Type> {
  Count -> Command<Int>
  Label(_ value: String) -> Command<String>
}

fn interpret<R: Type>(_ command: Command<R>) -> R {
  match command {
    Count => 3
    Label(value) => value
  }
}

let invalid: String = interpret(Command<Int>::Count)
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/algebraic/indexed-algebra/examples/typed-command-response/reject.telos
```

The intended semantic diagnostic remains to be verified independently of parse and bootstrap success.

## Guarantees and obligations

Indexed matching must restore the result index in each arm. It does not prove that an interpreter performed the intended effect.

## Alternatives and trade-offs

Use a callable for immediate execution; use a command when requests need recording, inspection or alternative interpretation.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/commands.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
