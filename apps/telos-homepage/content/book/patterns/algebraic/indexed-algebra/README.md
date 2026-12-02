# Indexed Algebra

**Status: substantive head draft; representative source unverified.**

## Central pattern

Preserve case-specific type relationships through an algebra.

The family groups distinct solutions to this problem; each linked recipe isolates its own design and verification obligations.

## Visual overview

![Command result index](diagrams/algebraic-indexed-algebra-overview.diagram.svg)

Illustrative constructors select their response type; a consumer of Command<R> preserves R.

## Representative design

Select a field using a value whose result type follows from the selected case.

Field<T> is a result-indexed sum; the match arms refine T to the appropriate component type.

### Complete miniature

From [the representative recipe](typed-field-query.md) and its [source](examples/typed-field-query/main.telos).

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

Expected behavior:

```text
7
Ada
```

### Design forces and selection

No dynamic downcast is needed under the specified indexed-sum semantics. Full compiler support must be verified. Use a normal named getter when the selection is statically fixed, or a typed query when field choice is itself data.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Typed Expression Tree | Parser AST with result index; evaluate exact result | [typed-expression-tree.md](typed-expression-tree.md) |
| Typed Field Query | OrderField<T>; query returns matching value type | [typed-field-query.md](typed-field-query.md) |
| Typed Command–Response | Command<R>; interpret returns R | [typed-command-response.md](typed-command-response.md) |
| Existential Case Package | Comparison query carries hidden element type and evidence | [existential-case-package.md](existential-case-package.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/commands.telos](../../../../../../../examples/ecom/src/commands.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/product/sums-and-variants.md](../../../../../../../docs/spec/lang/product/sums-and-variants.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: D07, A01, A02, A03.
