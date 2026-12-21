# Dynamic Tuple access

**Status:** Draft normative and optimization proposal  
**Depends on:** `10-typed-tuple-public-api.md`, `12-runtime-intrinsic-tuple-members.md`
**Owns:** Concrete Int/Symbol/Range lookup and error semantics; 25 owns checked result calculus.

## Purpose

This document owns the runtime behavior and error contracts for explicit Tuple access operations, whether the key is static or dynamic. Spec 25 owns the mandatory static result refinement.

Dynamic access is intentionally separate from structural dot access.

Structural access uses compile-time shape proof. Dynamic access receives an Int, Symbol, or Range value and performs runtime coordinate handling while preserving a typed public API.

## Integer lookup

The non-raising form is:

```telos
at(_ index: Int) -> Option<Self::Element>
```

The raising subscript form is:

```telos
[_ index: Int] -> Self::Element
```

Both operate on Tuple's canonical total order, including labeled entries after the positional lane.

The public key type is `Int`. The current internal `rawAt` helper accepts finite integral Float values because it is reached through a Dynamic-era boundary; Stable Tuples intentionally removes that accidental widening from the typed public API.

## Negative integer indexes

Dynamic integer lookup preserves the existing convention:

```text
-1 = final total-order element
-2 = preceding element
...
```

Normalization is conceptually end-relative for negative keys, followed by bounds behavior. Use checked or wider arithmetic (including minimum Int); do not perform an unchecked signed addition or cast. The exact static payload/presence calculus is owned by spec 25.

Dot-ordinal access never uses negative coordinates.

## Non-raising integer result

`at(index)` returns:

```text
Some(value) when normalized index is in range
None        otherwise
```

Its static result for an unknown key is `Option<Self::Element>`. A statically known key I must produce `Option<Self::At<I>>`, even when no fixed slot exists; unresolved generic shapes retain the symbolic projection. Presence is separately proven. See `25-tuple-lookup-and-slice-shape-calculus.md`.

## Raising integer subscript

Integer subscript returns `Self::Element` for an unknown key and `Self::At<I>` for a static key I. It raises `IndexError` when the runtime normalized index is out of range; a statically impossible constant access is diagnosed during normative checking, not during incidental later optimization.

It must not return `Dynamic`.

## Symbol lookup

The non-raising form is:

```telos
get(_ label: Symbol) -> Option<Self::Labeled::Element>
```

The raising form is:

```telos
[_ label: Symbol] -> Self::Labeled::Element
```

Only the labeled lane participates in Symbol lookup.

A positional entry does not acquire a synthetic Symbol name from its ordinal.

## Missing Symbol behavior

`get(label)` returns None when no labeled entry has that Symbol.

Symbol subscript raises `KeyError`.

A missing dynamic Symbol is not a `doesNotUnderstand` event because the operation explicitly asked for data lookup rather than behavioral dispatch.

## Compile-time Symbol specialization

A static canonical Symbol key must specialize the successful payload using the shared lookup calculus. A fixed label gives its exact payload and guaranteed lane-relative slot; a non-fixed label in an open labeled tail gives the tail payload with conditional presence; a closed missing label gives Never/Impossible. A safe get wraps the payload in Option; a provably impossible raising constant subscript is diagnosed by normative checking. Explicit Symbol lookup is not subject to behavioral-name collisions.

Only exact canonical callable authority permits these refinements. Physical replacement by a slot load is a separate optimization preserving effects and operation semantics.

## Range access

Range subscript is a separate typed route:

```telos
[_ range: Range] -> (*: Self::Positionals::Element, **: Self::Labeled::Element)
```

The unknown-range result is a lane-preserving envelope with independent positional and labeled element bounds, closing empty lanes. A static range must use the deterministic slice-typing policy in `25-tuple-lookup-and-slice-shape-calculus.md`, including exact closed subshapes and determinate open transformations.

The runtime result retains original labels for labeled entries included by the slice.

Empty result is Unit.

Range bounds use the canonical `Range.rawSliceBounds(size)` semantics: omitted endpoints default to 0/size; coordinates must be integral Numbers accepted by that helper (nonintegral coordinates fail with its SliceError contract). Negative bounds are end-relative, out-of-range bounds clamp, inclusive upper bounds normalize to the corresponding half-open end (a coordinate strictly below -size remains zero even when inclusive), and normalized start > end produces the empty Tuple. Preserve Range coordinate failures, including conversion failures, instead of treating invalid ranges as empty. Spec 15 owns physical lane decomposition; spec 25 consumes this semantic contract for typing.

## O(1) range representation

Dynamic slicing should create an immutable Tuple view over the original backing rather than copying selected elements.

The view stores enough positional/labeled range information to preserve Tuple topology.

A slice crossing the positional/labeled boundary remains representable as two backing ranges.

## Dynamic label lookup representation

Runtime Symbol lookup must not scan Tuple values by repeatedly reconstructing label metadata.

Labels belong to the interned Tuple shape/descriptor.

The baseline lookup may use a linear scan for small label counts because that is often faster and smaller than a hash table.

For larger shapes, the descriptor may lazily or eagerly maintain a shared Symbol-to-labeled-index map.

The index is shape-level, not value-level.

## Shape-level lookup policy

The exact threshold is an implementation tuning parameter, but the semantic constraints are:

- lookup result depends only on labels;
- all values of the same exact Tuple shape share the index;
- no per-value hash table is required;
- constructing a Tuple with labels does not require a hash table for small shapes;
- duplicate labels are rejected before publication.

Performance evidence should determine the small-shape threshold.

## Root access

For a materialized Tuple root, dynamic integer access performs:

```text
normalize index
→ product storage logical slot load
```

Dynamic Symbol access performs:

```text
shape label lookup
→ labeled-lane index
→ runtime root/view coordinate
→ product storage/backing load
```

## Slice/view access

For a Tuple slice:

```text
normalize view-relative index/label
→ translate to backing coordinate
→ load backing value
```

No rematerialization is required.

The slice may reuse the backing shape or a compact derived view shape depending on implementation.

## Metadata-backed access

A metadata-backed Tuple may:

- obtain size directly from metadata;
- map integer coordinates directly to metadata entries;
- use known metadata labels for Symbol lookup;
- reify only the requested element.

A dynamic access does not require eager reification of all metadata entries.

## Unit access

Unit has size zero.

Therefore:

```text
().at(i)       = None
().get(label)  = None
()[i]          raises IndexError
()[label]      raises KeyError
()[range]      may produce Unit for a valid empty slice
```

subject to canonical Range semantics. Here i and label denote runtime keys; static impossible raising keys are diagnosed under spec 25. Safe Unit results have Option<Never>.

## Typed route selection

The checker should resolve integer, Symbol, and Range routes from their argument types.

It must not lower the public API through:

```telos
[_ key: Dynamic] -> Dynamic
```

with runtime type tests.

If the key expression itself is Dynamic, ordinary dynamic dispatch/overload semantics apply at that boundary rather than contaminating the Tuple API.

## Host implementation

The direct native members may share internal kernels such as:

```text
normalize_tuple_index
tuple_value_at
tuple_find_label
tuple_slice_view
```

These are implementation helpers, not public raw selectors.

## Relationship to structural access

The checked operation identity determines lowering (specs 08/09/25): admitted dot access is structural; a canonical explicit access with a static key first receives mandatory refined typing, then may lower to a fixed read, guaranteed variable-coordinate read or checked lookup. An unknown runtime key uses the typed native/runtime-intrinsic contract. A folded explicit access retains its Option/raise semantics and evaluation order; it is not a synthesized dot projection.

No layer should fall back to Tuple-specific DNU for data lookup.

## Performance gates

Benchmarks and VM counters should verify:

- integer access is O(1);
- slice-relative integer access is O(1);
- small-label lookup does not allocate;
- large-label lookup reuses a shape-level index;
- range slicing does not copy elements;
- metadata-backed access reifies only requested elements;
- no dynamic Tuple access creates a Pack value.

## Exact coordinate normalization

The source range forms are start..end (exclusive upper), start..=end (inclusive upper), ..end, ..=end, start.. and .. . The spelling ..< is not a half-open range operator in Telos. Numeric endpoint validation and failure authority belong to Range.rawSliceBounds; the following integer equations describe successful integral-coordinate normalization.

For visible size N >= 0 and integral coordinate x, define B_N(x) as max(0, min(N, N+x)) when x < 0 and min(N,x) otherwise. For an inclusive upper endpoint define E_N(x):
- x < -N: 0;
- -N <= x < 0: N+x+1;
- 0 <= x < N: x+1;
- x >= N: N.

Omitted lower and upper endpoints become 0 and N respectively. Normalize lower first, then upper, preserving the Range helper's validation/conversion failures. A valid normalized start greater than end selects Unit. Use lossless Int comparisons and arithmetic, not a lossy conversion to a machine coordinate before clamping; only successfully bounded coordinates are converted to physical indexes. Arbitrary-precision Int endpoints that lie outside the visible range clamp without attempting to allocate or iterate by magnitude. Fractional or otherwise invalid coordinates must still fail even for an empty receiver or an otherwise descending range.

Integer element lookup first compares a nonnegative index with N; a negative key succeeds exactly when -N <= I < 0, mapping to N+I. Do not take an overflowing machine absolute value of the smallest signed Int. Safe misses return None with the checked result contract; dynamic raising misses raise IndexError. Symbol lookup is exact and visible-lane-only. labelAt is nonnegative labeled-lane introspection (10), not end-relative element lookup. These contracts apply equally to Unit, roots, views and metadata-backed values.
