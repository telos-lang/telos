# `Array<T>`

Status: Proposed COLL006 type contract. The sequence-family and
bracket-selection rules are normative in
[`Sequence Literals`](../../lang/collection/sequence-literals.md).

`Array<T>` is a homogeneous sequence with a fixed runtime extent. Construction
determines its size; its extent is not part of the applied type `Array<T>`.
Elements remain assignable in an ordinary runtime Array, but the Array cannot
grow or shrink after construction.

## Operations

- `size` is the number of elements established at construction.
- Indexed reads are bounds checked. Optional reads may use negative indices
  relative to the end; direct reads and writes require a valid index.
- Element assignment changes only the selected value.
- `iter` traverses elements in increasing index order and conforms to the
  canonical [`Iterate` and `Iter` contracts](../../next/iteration/iterator.md).
- `slice(range)` returns a read-only [`Slice<T>`](Slice.md) view over the
  selected elements.
- Equality is structural and order-sensitive. Because an Array is mutable,
  its contents can change after comparison; it cannot be used as a `Map` key
  or `Set` member.

## Construction and static values

The family-selection, element-inference, spread, and evaluation rules for
bracket literals are owned by [Sequence Literals](../../lang/collection/sequence-literals.md). An
explicit `<T>[...]`, a unique expected `Array<T>`, or an otherwise unselected
runtime sequence literal can construct an Array. Construction produces exactly
the elements contributed by the literal.

An Array may also be formed as a static value where static evaluation permits
it. A const Array is frozen when materialized as a runtime value; static
evaluation owns that rule and prevents a mutable runtime alias from changing
the constant. See
[`static-evaluation.md`](../../lang/typing/static-evaluation.md).

The source contract does not prescribe a contiguous representation, allocation
strategy, or primitive.

## Choosing an Array

Use an Array when the number of elements is fixed after construction but
individual elements may be replaced. A `List<T>` supports later insertion and
removal; a `Vector<T, N>` also has a fixed extent, but is immutable and carries
that extent in its type. A bracket literal selects Array only through an
explicit head, a unique expected type, or the runtime default described by
[Sequence Literals](../../lang/collection/sequence-literals.md).
