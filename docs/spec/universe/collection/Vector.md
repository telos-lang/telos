# `Vector<T, N>`

Status: Proposed COLL006 type contract. The sequence-family and
bracket-selection rules are normative in
[`Sequence Literals`](../../lang/collection/sequence-literals.md).

`Vector<T, N>` is an immutable homogeneous sequence. `N` is an exact
nonnegative static integer, and every value of the applied type contains
exactly `N` elements. `Vector<T, 0>` is valid. The static extent is part of the
applied type, so vectors with different extents have different types.

## Operations

- `size` is exactly `N`.
- Elements preserve construction order. Indexed reads are bounds checked;
  optional reads may use negative indices relative to the end.
- No operation mutates a Vector. A changed sequence produces a new value or
  another collection type.
- `iter` traverses elements in increasing index order and conforms to the
  canonical [`Iterate` and `Iter` contracts](../../next/iteration/iterator.md).
- `slice(range)` returns a read-only [`Slice<T>`](Slice.md) view over the
  selected elements.
- Equality is structural and order-sensitive. Hashing follows the general
  value and collection hash rules.

## Construction and static values

The family-selection, element-inference, spread, and evaluation rules for
bracket literals are owned by [Sequence Literals](../../lang/collection/sequence-literals.md). An
explicit `<T, N>[...]`, a unique expected `Vector<T, N>`, or an otherwise
unselected static sequence literal can construct a Vector. The number of
produced elements must equal `N`.

The extent is a static type argument, not a runtime element. Static evaluation
and materialization follow
[`static-evaluation.md`](../../lang/typing/static-evaluation.md).

The source contract does not prescribe contiguous layout, structural sharing,
or copy-on-write strategy.

## Choosing a Vector

Use a Vector when the extent is known as part of the static type and the
sequence must not be mutated. `Vector<T, 3>` and `Vector<T, 4>` are distinct
applied types even when they happen to contain the same first three values. A
static bracket literal defaults to Vector; a runtime program can still select
one with an expected type or the explicit `<T, N>` head. Use Array when
runtime extent is sufficient and element replacement is required.
