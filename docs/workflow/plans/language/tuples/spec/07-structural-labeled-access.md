# Structural labeled Tuple access

**Status:** Draft normative proposal  
**Depends on:** `01-canonical-tuple-value-semantics.md`, `06-structural-ordinal-access.md`
**Owns:** Named dot resolution, behavioral precedence and fixed-label projection admission.

## Purpose

This document defines named dot access to statically known labeled Tuple entries.

Given:

```telos
let t = ("a", "b", other: "c")
```

```telos
t.other
```

is a structural component projection with exact result type String.

It is not a fallback message send.

## Structural property rule

A fixed labeled Tuple entry supplies a structural projection candidate with the same bare source name where its exact Symbol is representable by named dot syntax. It introduces no getter declaration and is admitted only after definitive behavioral miss as specified below.

For:

```telos
type T = (id: Int, name: String)
```

a value `x: T` has structural properties:

```telos
x.id
x.name
```

with exact result types Int and String.

## Verified current implementation delta

The current checker has a direct structural-property path for Record and for **closed Pack** values, but no Tuple branch. The Pack branch is guarded by `pack.is_closed()` because its existing lowering records a total `logical_index`. Stable Tuples intentionally goes further: a fixed Tuple label remains structurally projectable with open tails whenever its labeled-lane coordinate is fixed. This requires the lane-relative projection model specified below.

## Proof requirement

Named structural projection is available only after the behavioral miss rule and when spec 25 proves guaranteed presence at one fixed labeled-lane coordinate. Merely proving label presence or payload type is not enough across differently ordered union alternatives.

For:

```telos
value: (name: String, **: Any)
```

`value.name` is valid because `name` is a required fixed entry.

For:

```telos
value: (**: String)
```

`value.name` is not structurally established. The open labeled remainder says that additional labels may exist; it does not prove that a specific label is present.

The checker must not turn this uncertainty into an implicit runtime label search.

Dynamic lookup remains available through an explicit Symbol-based operation.

## Exact result type

The result type of an admitted fixed labeled access is the declared component type, or the canonical join of corresponding declared payloads on admitted union alternatives (25).

It is not widened to `Tuple::Element` and is not `Dynamic`.

## Canonical lane-relative slot

The analyzer resolves a fixed label to its **labeled-lane index**, not to a total-order runtime index.

For:

```telos
(Int, String, name: Symbol, ready: Bool)
```

the canonical structural coordinates are:

```text
Positional(0) → Int
Positional(1) → String
Labeled(0)    → name: Symbol
Labeled(1)    → ready: Bool
```

The user-facing total-order indexes are still 0, 1, 2, 3. Because this example has a closed positional lane, `.2` resolves to `Labeled(0)`, exactly the same canonical projection as `.name`.

Lane-relative identity is required for open positional tails. In:

```telos
value: (*: Int, name: String)
```

`name` is a guaranteed fixed labeled entry even though an unknown number of runtime positional entries precede it. Its canonical projection remains `Labeled(0)`; no fixed total-order index exists.

## No runtime label search

For an admitted structural label projection, code generation must not call a helper equivalent to `findLabel`.

The label exists in the static Tuple shape. The compiler knows the slot.

The required lowering is:

```text
static receiver shape
    ↓
label → fixed labeled-lane index
    ↓
direct Tuple projection
```

not:

```text
runtime labels
    ↓
linear/hash lookup
    ↓
value
```

## No `doesNotUnderstand`

Tuple-specific `doesNotUnderstand` is not part of structural access semantics.

The current `Tuple.doesNotUnderstand` implementation that interprets an unknown getter selector as a Tuple label is transitional behavior and is removed after structural label resolution is complete.

A dynamic behavioral miss remains an ordinary language dispatch miss; it is not secretly a Tuple field lookup.

This is an intentional compatibility break. If a receiver is typed only as `Any`/`Dynamic`, `value.someLabel` is not authorized merely because the runtime value happens to be a Tuple with that label. Code must refine the receiver to a Tuple type that proves the fixed label or use explicit runtime Symbol lookup such as `value[#someLabel]` through the appropriate typed/dynamic boundary.

## Property precedence

Resolve ordinary applicable bare-property behavioral getters first. Only a definitive behavioral miss permits fixed structural label lookup. Ambiguity, inaccessible members, unresolved constraints, or dynamic behavioral resolution do not authorize structural fallback. Method selectors with arguments do not by themselves shadow a bare getter selector.

For:

```telos
t: (size: String)
t.size       // Int, behavioral getter
t[#size]     // String, explicit data lookup
t.0          // String, structural ordinal
```

The full Symbol namespace remains available for data. Explicit Symbol lookup ignores behavioral-name collisions. Record precedence is unchanged by this Tuple rule. Generic substitution must not change an already resolved structural/callable identity; retain unresolved obligations rather than prematurely publishing evidence. A union receiver requires a common fixed coordinate and definitive behavioral miss on every applicable inhabited alternative.

## Open-lane stability

Adding an open labeled remainder does not change the identity of a fixed property.

For:

```telos
(name: String)
(name: String, **: Any)
```

`.name` resolves to the fixed `name` slot in both types.

Additional dynamic labels cannot replace or duplicate a fixed label because Tuple labels are unique.

## Virtual-product interaction

When the Tuple is scalar replaced, a named projection directly loads the scalar slot corresponding to the proven labeled-lane coordinate.

No Tuple materialization or label table is required.

## Slice/view interaction

A Tuple slice retains the labels of labeled entries included in the slice. If the static result type proves a label, named access translates through the view to the backing root in O(1).

## Metadata-backed interaction

A metadata-backed Tuple may resolve a fixed named entry from its static shape and reify only that element.

No eager sequence materialization is required.

## Dynamic Symbol lookup

Dynamic lookup such as:

```telos
t[symbol]
```

or a typed `get(symbol)` operation is distinct.

That operation receives a runtime Symbol and may require a shape-level label lookup. Its API and optimization rules are specified in `13-dynamic-tuple-access.md`.

## Diagnostics

When a statically typed Tuple lacks the requested fixed label, diagnostics should describe a missing structural Tuple label rather than a missing method or `doesNotUnderstand` route.

When an open remainder prevents proof of presence, diagnostics should explain that the label is not statically guaranteed and point to explicit dynamic Symbol lookup where appropriate.

## Conformance tests

Tests must cover:

- positional + labeled mixed Tuple;
- labeled-only Tuple;
- fixed label plus open labeled tail;
- open labeled tail without fixed label;
- label colliding with a Tuple behavior name;
- alternate equality of `.label` and the corresponding `.ordinal`;
- virtual product projection;
- generated bytecode containing no ordinary Invoke/DNU at a proved label site.
