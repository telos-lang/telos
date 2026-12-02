# Heterogeneous Row

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Retain the types and arity of an arbitrary positional row.

## Scenario

A report row holds an Int, String and Bool without erasing to Any.

## Design and breakdown

ReportRow<*Ts> stores a Pack<*Ts>; reportRow captures the type sequence from its variadic arguments.

### Heterogeneous positional row

![Heterogeneous positional row](diagrams/heterogeneous-positional-row.diagram.svg)

Illustrative positional row: each coordinate retains its own type and position, rather than collapsing to an untyped homogeneous list.

## Complete source

File: [main.telos](examples/heterogeneous-row/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data ReportRow<*Ts>(_ cells: Pack<*Ts>)

fn reportRow<*Ts>(*cells: *Ts) -> ReportRow<*Ts> {
  ReportRow<*Ts>(cells)
}

let row: ReportRow<Int, String, Bool> = reportRow(7, "USD", true)
System.print(row.cells.size)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/structural/typed-variadics/examples/heterogeneous-row/main.telos
```

Expected output (not observed execution):

```text
3
```

## Negative fixture

The inferred pack arity is three, not two. File: [reject.telos](examples/heterogeneous-row/reject.telos).

```telos compile_fail
data ReportRow<*Ts>(_ cells: Pack<*Ts>)

fn reportRow<*Ts>(*cells: *Ts) -> ReportRow<*Ts> {
  ReportRow<*Ts>(cells)
}

let invalid: ReportRow<Int, String> = reportRow(7, "USD", true)
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/structural/typed-variadics/examples/heterogeneous-row/reject.telos
```

The intended semantic diagnostic remains to be verified independently of parse and bootstrap success.

## Guarantees and obligations

The type sequence is positional, not a collection of homogeneous elements. The compiler must preserve pack arity and order.

## Alternatives and trade-offs

Use List<T> for arbitrary-length homogeneous runtime collections.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/typing/type-level-domains.md)
- [Related repository source](../../../../../../../examples/ecom/src/report_packs.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
