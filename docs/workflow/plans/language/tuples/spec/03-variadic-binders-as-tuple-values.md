# Variadic binders as Tuple values

**Status:** Draft normative proposal  
**Depends on:** `02-tuple-type-shape-and-open-lanes.md`
**Owns:** Variadic binder semantics, proper classifiers and private kinded lane composition.

## Purpose

This document redefines the public semantic result of variadic binders after Pack retirement.

The syntax `*`, `**`, and `***` continues to identify positional, labeled, and complete variadic lanes. What changes is the first-class value family used to denote a captured lane: it is Tuple, not Pack.

## Binder semantics

A positional binder:

```telos
*Ts
```

captures an ordered positional Tuple value.

A labeled binder:

```telos
**Ls
```

captures an ordered labeled Tuple value.

A complete binder:

```telos
***Es
```

captures a complete Tuple value containing both lanes.

When the element classifier is `D`, the public classifier is conceptually:

```text
*Xs: D    ⦂ (*: D)
**Xs: D   ⦂ (**: D)
***Xs: D  ⦂ (***: D)
```

For type-valued binders:

```text
*Ts       ⦂ (*: Type)
**Ls      ⦂ (**: Type)
***Es     ⦂ (***: Type)
```

Captured sequences of types therefore remain values, but their public value type is now Tuple.

## Static versus runtime allocation

This semantic rule does not require heap allocation during generic checking.

A compiler may represent a captured variadic Tuple using:

- interned type-lane nodes;
- compact immutable arrays;
- symbolic concatenation nodes;
- borrowed canonical metadata;
- other static IR.

Those representations are compiler internals.

The rule is only that if the captured entity is reified as a first-class language value, its semantic type and behavior are Tuple.

## Binder mode remains useful

The compiler still needs to know which lane a binder owns.

An internal mode equivalent to:

```text
Single
Positional
Labeled
Complete
```

remains valid and useful.

The current names `PositionalPack`, `LabeledPack`, and `CompletePack` in `GenericParameterMode` are migration terminology and should eventually be renamed to lane-oriented names. The rename need not block semantic unification.

Lane ownership is not a second type family.

## Generic argument expansion

Variadic application continues to use expansion syntax to contribute captured Tuple lanes.

For example, conceptually:

```telos
Tuple<***Es>
```

or the canonical structural equivalent expands the complete captured lane into the target structural family.

The compiler may normalize the result without constructing a runtime Tuple.

## Symbolic shape preservation

Variadic concatenation must preserve encounter order and unresolved lane lengths. Specification 02 owns the proper-type prefix inference rule. Preserve exact symbolic composition while available; if a concrete proper prefix/tail bound is necessary, use that rule rather than reorder or invent a homogeneous exact sequence. Generic lookup preserves symbolic dependencies such as Tuple<***Es>::At<0> until substitution; a resolved open remainder is not itself an unresolved generic variable. See `25-tuple-lookup-and-slice-shape-calculus.md`.

## Proper classifier rule

A variadic binder classifier is a proper Tuple type, not a kind named TypePack.

This supersedes the public-facing rule that `*Ts` is classified by `PositionalPack<Type>`.

Internal kinded lane nodes may remain implementation detail while unresolved, but they must not leak into the public type of a first-class binder value.

## Type-level operations

Operations that currently accept public `PositionalPack<Type>`, `LabeledPack<Type>`, or `CompletePack<Type>` values should migrate to Tuple lane types.

For example, a generic constraint conceptually written today as:

```telos
P: PositionalPack<Type>
```

becomes:

```telos
P: (*: Type)
```

where the grammar and static-domain rules permit using the structural Tuple type as a classifier.

## Labeled binder order

Labeled variadic captures preserve encounter order.

The value captured by:

```telos
**Ls
```

is not an unordered Record row. It is an ordered labeled Tuple lane.

This preserves the existing ordered-product behavior of Pack while eliminating its separate identity.

## Complete binders preserve lane topology

A complete capture does not flatten labels away.

```text
***Es
```

retains:

- positional entry order;
- labeled entry order;
- labels;
- the boundary between positional and labeled lanes.

This is necessary for structural application, call forwarding, reflection, and exact Tuple reconstruction.

## Invocation rest binders

Callable rest parameters use the same semantic model:

```telos
fn f(*rest) { ... }
fn g(**rest) { ... }
fn h(***rest) { ... }
```

The bound value denotes the corresponding Tuple lane shape.

The runtime may keep the capture as an invocation-window view until a durable Tuple value is required. That optimization is specified separately.

## Compatibility aliases

During migration:

```telos
PositionalPack<T>
LabeledPack<T>
CompletePack<T>
```

may remain accepted as deprecated aliases that elaborate to:

```telos
(*: T)
(**: T)
(***: T)
```

No new public APIs should be introduced using the compatibility aliases.

The aliases are removed after Universe and package source migration is complete.

## Internal TypePack nodes

The current compiler contains semantic IR such as:

```text
TypePack
LabeledTypePack
CompleteTypePack
TypePackConcat
LabeledTypePackConcat
```

Stable Tuples does not require these nodes to disappear in the first implementation slice.

They may remain as compact symbolic lane IR provided that:

1. they are not a separate first-class public value family;
2. reification produces Tuple semantics;
3. proper Tuple type normalization is unique;
4. artifact/public reflection does not expose them as Pack values.

A later consolidation may rename them to `TypeLane`, `LabeledTypeLane`, and related terminology. Specs 33 and 35 own the coordinated producer cutover and private machinery classification; do not remove legitimate kinded lane forms or public kind syntax by spelling alone.

## Canonical identity

Two captured variadic values with equal Tuple structure and equal elements are the same semantic kind of value regardless of whether they originated from:

- a generic binder;
- a rest parameter;
- explicit Tuple construction;
- reflection metadata;
- static evaluation.

Origin may affect representation and optimization, not semantic type identity.

## Required diagnostics

Diagnostics should use Tuple language after migration.

For example, errors should describe an incompatible positional Tuple lane rather than an incompatible Pack value.

Internal debug output may retain old names temporarily, but user-facing diagnostics are part of the migration completion criteria.

## Homogeneous and heterogeneous capture contracts

A homogeneous rest parameter such as *tail: String binds a value of proper type (*: String) in its ordinary checked body. A heterogeneous type-lane binder such as *Ts coupled to *values: *Ts binds a value of proper symbolic type Tuple<*Ts>; analogous labeled and complete binders use Tuple<**Ls> and Tuple<***Es>. Substitution with a resolved captured lane constructs the canonical proper Tuple shape, preserving labels and order. An empty resolved lane normalizes to Unit. This distinction is required even if both invocation paths use the same private transport.

The kinded lane term and the proper Tuple type must not be equated internally: one can participate in type application/expansion, the other is a value classifier. Reifying a type-valued captured lane yields the corresponding Tuple of Type values. Generic forwarding composes the original lane evidence and preserves exact shape when the evidence is exact; a homogeneous open bound remains open unless an ordinary, independently established substitution supplies a more precise proper shape. No runtime argument count may retroactively change the checked type of an ordinary generic body.

## Proper type / kinded expansion bridge

Positionals and Labeled are proper Tuple type results, not lane-kind terms. Generic expansion of a proper Tuple shape is a distinct checked conversion/extraction at the expansion site: validate the requested lane/mode, extract ordered fixed entries and the corresponding remainder or symbolic segments into internal kinded lane evidence; preserve open bounds and dependency identity. Reconstruct a proper Tuple only at the corresponding proper-type application boundary. A value-level Tuple of Type values used as a static expansion requires the existing static value/domain classifier proof, not reinterpretation of its proper classifier TypeId as a lane term. Unknown/incompatible inputs use the ordinary blocked/error outcome; no invented closed sequence, dropped remainder, or cast between kinds. This specifies the authority boundary for already admitted expansion syntax, not a new syntactic form.
