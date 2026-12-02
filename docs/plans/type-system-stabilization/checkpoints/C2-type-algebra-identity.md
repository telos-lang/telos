# C2 — Type algebra and identity

## Objective

Certify semantic intersection/union, subtype/equivalence, normalization, TypeForm equality, and hashing as one lawful algebra.

## Required laws

Cover T0500–T0515 and normalization T0961–T0966, T0970–T0975.

At minimum:

```text
A & B == B & A
(A & B) & C == A & (B & C)
A & A == A
A & Any == A
A & Never == Never

A & B <: A
A & B <: B
L <: A and L <: B => L <: A & B
A <: B => A & B == A
```

Do not collapse an unproved sibling intersection to `Never`.

## Identity/hash property suite

Generate small bounded type graphs spanning:

- Any/Never;
- nominal inheritance;
- exact cases;
- applied generics;
- higher-kinded forms;
- tuples/records/callables;
- union/intersection nesting;
- structural permutations;
- duplicate members;
- imported/relocated forms.

Properties:

```text
equal(a,a)
equal(a,b) == equal(b,a)
equal(a,b) && equal(b,c) => equal(a,c)
equal(a,b) => hash(a) == hash(b)
normalize(a) == a semantically
normalize(normalize(a)) == normalize(a)
```

## Normalization performance

Audit antichain construction for repeated subtype calls. Add relation memoization or pair caching only where semantics/lifetime are correct.

Reject eager distributive normalization that can explode type size.

## Authority regressions

Add regressions for:

- user-defined `&`;
- user-defined `|`;
- user-defined `hash`;
- trait-provided overloads;
- bilateral/reflected routes;
- conditional implementation;
- dynamic/ambiguous dispatch.

Only the exact canonical callable may produce compiler-owned type op lowering.

## Exit criteria

- all algebra laws covered in supported fragments;
- equality/hash property suite green;
- deterministic/source-order-independent canonicalization;
- no semantic result depends on cache warmth or process-local IDs;
- ordinary user dispatch remains ordinary dispatch.
