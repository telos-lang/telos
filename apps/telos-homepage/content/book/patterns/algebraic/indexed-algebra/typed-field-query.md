# Typed Field Query

**Status: complete-source draft; syntax parsed; semantic and runtime verification pending.**

## Intent

Select a field using a value whose result type follows from the selected case.

## Scenario

A row contains an integer id and string name. Reading each field preserves its precise type.

## Design and breakdown

Field<T> is a result-indexed sum; the match arms refine T to the appropriate component type.

## Complete source

File: [main.telos](examples/typed-field-query/main.telos). Standalone loose-source example; requires the compatible Universe.

```telos
data Row(_ id: Int, _ name: String)

data Field<T: Type> {
  Id -> Field<Int>
  Name -> Field<String>
}

fn read<T: Type>(_ field: Field<T>, from row: Row) -> T {
  match field {
    Id => row.id
    Name => row.name
  }
}

let row = Row(7, "Ada")
let id: Int = read(Field<Int>::Id, from: row)
let name: String = read(Field<String>::Name, from: row)
System.print(id)
System.print(name)
```

## Demonstration

From the repository root:

```sh
target/debug/telos dev run apps/telos-homepage/content/book/patterns/algebraic/indexed-algebra/examples/typed-field-query/main.telos
```

Expected output (not observed execution):

```text
7
Ada
```

## Negative fixture

The integer-indexed field cannot produce a String result. File: [reject.telos](examples/typed-field-query/reject.telos).

```telos compile_fail
data Row(_ id: Int, _ name: String)

data Field<T: Type> {
  Id -> Field<Int>
  Name -> Field<String>
}

fn read<T: Type>(_ field: Field<T>, from row: Row) -> T {
  match field {
    Id => row.id
    Name => row.name
  }
}

let row = Row(7, "Ada")
let invalid: String = read(Field<Int>::Id, from: row)
```


```sh
target/debug/telos dev check apps/telos-homepage/content/book/patterns/algebraic/indexed-algebra/examples/typed-field-query/reject.telos
```

The intended semantic diagnostic remains to be verified independently of parse and bootstrap success.

## Guarantees and obligations

No dynamic downcast is needed under the specified indexed-sum semantics. Full compiler support must be verified.

## Alternatives and trade-offs

Use a normal named getter when the selection is statically fixed, or a typed query when field choice is itself data.

## Verification and references

Parse, semantic checking and execution are distinct gates. No semantic or runtime passing receipt is claimed here. [Syntax receipt](../../../verification/receipts/pattern-expansion-parse.json).

- [Semantic owner](../../../../../../../docs/spec/lang/product/sums-and-variants.md)
- [Related repository source](../../../../../../../examples/ecom/src/commands.telos) (provenance and broader use; not a passing receipt).
- [Family head](README.md)
- [Verification policy](../../../verification/README.md)
