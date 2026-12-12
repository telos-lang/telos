# Canonical Tuple value semantics

**Status:** Draft normative proposal  
**Depends on:** `00-ratification-and-end-state.md`
**Owns:** Canonical visible value topology, ordered labels, equality, hashing, exactness and construction semantics.

## Purpose

This document defines the one first-class ordered-product value semantics retained by Stable Tuples.

A Tuple is an immutable ordered product with two independently meaningful lanes:

1. an ordered positional lane;
2. an ordered labeled lane.

The lanes form one canonical total indexing order: all positional entries precede all labeled entries, with encounter order retained within each lane. This is not a license to reorder expression evaluation. Labels remain attached to their labeled entries and participate in structural identity.

## Canonical declaration model

The recognized family remains conceptually:

```telos
intrinsic data Tuple<***Es>(***Es)
```

The complete variadic binder describes the shape accepted by the recognized family. It does not imply that runtime Tuple values are open or unbounded. Every runtime Tuple value has a finite exact shape.

The public language does not introduce a replacement `Sequence` family for Pack. Tuple itself is the ordered structural product.

## Value shape

A concrete Tuple value consists logically of:

```text
positionals: [v0, v1, ...]
labels:      [l0, l1, ...]
labeled:     [w0, w1, ...]
```

with the invariant:

```text
labels.len == labeled.len
```

and labels are unique within the labeled lane.

Its total order is:

```text
v0, v1, ..., l0:w0, l1:w1, ...
```

The runtime may store labels in an interned shape descriptor rather than in each value.

## Construction

These forms all construct Tuple values:

```telos
()
(1,)
(1, 2)
(name: "Altun")
(1, 2, name: "Altun")
```

Tuple construction may also contain positional, labeled, or complete expansions where the surrounding language grammar permits them.

Construction is semantically immutable. A compiler-owned mutable builder may be used before publication, but no mutable identity is observable after the Tuple value exists.

## Exactness

A concrete Tuple value has an exact finite runtime shape. For example:

```telos
(1, "x", ready: true)
```

has exactly two positional entries and one labeled entry.

An open Tuple *type* can describe a set of values with varying exact shapes. Openness belongs to type semantics, not to an individual runtime value.

## Equality

Tuple equality is structural and representation independent.

Two Tuple values are equal exactly when:

1. they have the same positional count;
2. they have the same labeled count;
3. corresponding labels are equal in the same labeled order;
4. corresponding values are equal in total order.

Therefore:

```text
(a: 1, b: 2) != (b: 2, a: 1)
```

because Tuple labels remain ordered.

This differs from Record, whose field topology is unordered.

A root-backed Tuple and a slice-backed or metadata-backed Tuple compare by logical Tuple contents, not by backing identity.

## Hashing

Tuple hashing must be consistent with equality and order sensitive. The hash includes lane topology, labels, and corresponding element hashes.

Physical representation, root identity, slice offsets, metadata pool identity, or whether the Tuple was scalar replaced must not affect the semantic hash.

## Immutability and representation freedom

Tuple is immutable by semantic contract. No public mutation operation may change an existing Tuple value.

The implementation may use:

- Unit immediates;
- compact product storage;
- immutable shared slices;
- metadata-backed views;
- virtual scalar slots;
- stack-window-backed ephemeral Tuple views;
- other non-observable representations.

Any representation that can implement the complete Tuple semantic contract is permitted.

## Total-order indexing

The logical total-order index is:

```text
0 .. positional_count - 1
    positional entries

positional_count .. size - 1
    labeled entries
```

Thus:

```telos
let t = ("a", "b", other: "c")
```

has:

```text
logical slot 0 = "a"
logical slot 1 = "b"
logical slot 2 = "c" with label #other
```

Total order is the user-facing indexing order, but it is not the canonical structural-access coordinate used by lowering. Canonical fixed-component projection is lane relative: `Positional(i)` or `Labeled(i)`. This matters for open positional tails, where a fixed labeled entry is guaranteed but its total runtime index may vary.

## Labels

A label is part of Tuple structure, not an ordinary method declaration. A fixed labeled entry establishes a required lane-relative prefix component. It can be selected statically by bare name after a definitive behavioral getter miss; explicit Symbol lookup remains available even when a behavior shadows that spelling.

Labels are exact canonical Symbols semantically even when source syntax uses identifier spelling; formation and encoding authority are owned by specification 02.

Duplicate labels are invalid Tuple construction/type formation.

## Expansion

Tuple supports structural expansion in the positional, labeled, and complete modes owned by the language's `*`, `**`, and `***` grammar.

Expansion appends logical contributions in source encounter order within each lane into the constructed Tuple value; it does not move evaluation across entries. Static prefix-safe inference is owned by specification 02. The implementation may avoid copying when immutability and representation authority permit sharing or views.

A Tuple is also a valid source of argument expansion when its lane shape satisfies the requested expansion mode. Argument expansion does not convert the Tuple into a second Pack value.

## Unit identity

The empty Tuple value is `()`; its canonical proper type is Unit (equivalently the nullary Tuple type). The type name is not a second empty value.

There is no second empty ordered-product value.

The VM may use an immediate Unit representation rather than an object.

## Tuple versus Record

Tuple remains distinct from Record.

Tuple:

```text
ordered positional lane
ordered labeled lane
total-order indexing
ordered labels
```

Record:

```text
unordered field topology
field keys determine identity
no positional lane
```

Labeled Tuple entries do not turn Tuple into a Record.

## Tuple versus runtime-sized collections

Tuple is a structural product, not a replacement for every ordered collection.

List, Array, Vector, Slice, String, and other runtime collections retain their own mutation, ownership, extent, storage, or element-homogeneity contracts.

An open homogeneous Tuple type such as `(*: Int)` describes arbitrary finite Tuple shapes of Int values, but that does not make Tuple and List semantically identical.

## Removed Pack identity

The following distinctions do not survive Stable Tuples:

```text
Tuple root versus Pack root
Tuple value versus Pack value
Tuple empty versus EmptyPack
Tuple ordered shape versus Pack ordered shape
```

Any useful Pack runtime behavior, such as O(1) slicing, becomes a Tuple representation feature.

## Required implementation properties

A conforming implementation must ensure that:

- all Tuple representations observe the same equality and hash;
- lane extraction preserves order and labels;
- total-order projection does not depend on representation;
- empty construction canonicalizes to Unit;
- no compatibility Pack spelling produces a distinct runtime or semantic identity;
- scalar replacement and lazy views are observationally equivalent to materialized Tuple values.
