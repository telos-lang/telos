# `Range`

`Range` is an immutable, lazy numeric interval. It stores optional lower and
upper bounds and whether the upper bound is included rather than eagerly
allocating members. Construction is explicit through
`Range(lower, upper, upperInclusive)`; either bound may be absent. Membership
uses the supplied numeric bounds, while iteration requires an integer lower
bound and, when present, an integer upper bound.

`contains`/`includes` test membership. `size` requires both bounds and returns
zero when the lower bound exceeds the upper bound; otherwise it is the numeric
difference between bounds, plus one when the upper bound is inclusive.
`at(index)` requires a lower bound and finite size; it accepts negative indices
relative to the end. `last` requires an upper bound and returns the upper
bound for an inclusive range, or that bound minus one for an exclusive range.
It queries the endpoint without checking whether the interval is empty.
Iteration produces ascending unit steps; a lower bound
greater than the upper bound is an error rather than a descending traversal.
`take` and iterator combinators can bound traversal without materializing the
whole range. `toList` is the explicit materialization operation on the
iterator.

The operators `a..b` and `a...b` are reserved but inactive. Their committed
future meanings are inclusive and exclusive upper bound respectively, but the
syntax is not part of the active source contract. Until activated, callers use
the Range constructors. A Range is immutable and value-equal; it is eligible
for value hashing under the shared collection rules.

An unbounded range has no finite `size`; an unbounded lower bound cannot be
indexed or iterated. An unbounded upper range can be infinite, so callers should
bound traversal with `take` before materializing it.

## Sequence slicing

When a Range selects a slice from a finite sequence of length `n`, its bounds
are interpreted as half-open sequence boundaries. An omitted lower bound is
`0`; an omitted upper bound is `n`. Supplied bounds must be finite integral
coordinates. Negative coordinates count from the end, and coordinates outside
the sequence are clamped to `[0, n]`. An inclusive upper bound is converted to
the corresponding exclusive boundary. If the normalized lower boundary is
after the upper boundary, the selected slice is empty at the lower boundary.

This normalization is separate from Range iteration and is shared by collection
slice operations. The accepted boundary contract is recorded in
[TDR-0075](../../../decisions/accepted/0075-range-slicing-floor-amendment.md).

## Iteration and slicing are separate uses

Range iteration is a lazy ascending numeric traversal. For integer endpoints
`2` and `5`, an inclusive upper bound yields four values, while an exclusive
upper bound yields three; neither form needs to allocate those values in
advance. When a Range is used for sequence slicing, the same bounds instead
name half-open positions after the separate slicing normalization rules are
applied. Do not infer a sequence's slice length from Range's iteration size.
