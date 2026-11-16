# Collection Literal Surface

## Authority

This document owns map and tuple literal syntax and the reserved Set and Range
sigils. Homogeneous bracket-sequence syntax and family selection are owned by
[Sequence Literals](../spec/lang/collection/sequence-literals.md). Collection
type contracts are indexed by
[Collection Families](../spec/universe/collection/collection-families.md);
structural Tuple and Record semantics remain in
[`structural-products.md`](structural-products.md).

An implementation plan cannot change these source rules. A change requires an
accepted superseding decision and an update to the specification that owns the
surface form.

## Sequence literals

`[...]` denotes a homogeneous sequence. Its selected family, element inference,
spread behavior, evaluation order, and runtime/static defaults are specified in
[Sequence Literals](../spec/lang/collection/sequence-literals.md). Bracket
construction remains separate from indexed access and assignment on arbitrary
expressions.

## Map literals

`{key: value, ...}` is a map literal when its contents are one or more
comma-separated key/value pairs. `{}` and brace groups containing statements or
block parameters remain blocks; construct an empty map with `Map()`.

A bare identifier key denotes the corresponding Symbol. String and numeric
literal keys denote those values. A parenthesized expression key is evaluated
as an expression. Keys and values evaluate left to right, and the expression
returns a fresh mutable `Map`.

## Tuple literals

`(a)` is a parenthesized expression. A comma marks a Tuple: `(a,b)`, `(a,b,c)`,
and `(a,)` are Tuple literals; `()` is the empty Tuple. Elements evaluate left
to right and the result is immutable.

## Reserved collection sigils

The `#{...}` Set sigil and `..` / `...` Range operators are reserved but
inactive. Their committed meanings and type contracts are recorded by
[`Set<T>`](../spec/lang/collection/Set.md) and
[`Range`](../spec/lang/collection/Range.md). Until activation, construct Set
and Range values through their explicit APIs.

## Array and Vector relationship

`Array<T>` and `Vector<T,N>` are selected by the accepted bracket-family rule
in [Sequence Literals](../spec/lang/collection/sequence-literals.md), which
supersedes the earlier List-only rule in TDR-0025 and TDR-0028.
