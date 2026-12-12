# O(1) Tuple views and slicing

**Status:** Draft implementation specification  
**Depends on:** `13-dynamic-tuple-access.md`, `14-runtime-tuple-physical-representations.md`
**Owns:** Visible runtime view coordinate algebra, lane/range operations and root retention.

## Purpose

This document defines Tuple lane projections and range slicing as O(1) immutable views over existing Tuple backing.

The target replaces today's copying Tuple slice/projection implementation with the already-proven range-composition model used by Pack, without retaining Pack as a public type.

## Verified current implementation

Current Tuple operations copy:

- `rawPositionals` calls `TupleView::positionals()`, producing a `Vec<Value>`, then rebuilds through `finish_tuple`;
- `rawLabeled` copies labeled entries and rebuilds;
- `rawSlice` obtains all Tuple values/labels, partitions the selected range, and rebuilds a new Tuple root.

Current Pack slicing instead stores independent positional/labeled ranges over one root, composes slice-of-slice offsets, and normalizes directly to the original root.

Pack tests already prove:

- direct-root normalization;
- independent lane range composition;
- hidden prefix exclusion;
- semantic equality between root and equivalent slice;
- GC retention through a slice.

Stable Tuples adopts the useful representation technique, not Pack identity.

## View coordinate model

A Tuple view is described by:

```text
root
positional_start
positional_len
labeled_start
labeled_len
```

All four coordinates are relative to the ultimate root's lanes.

A view's visible total order is:

```text
root.positionals[positional_start .. positional_start + positional_len]
++
root.labeled[labeled_start .. labeled_start + labeled_len]
```

The two ranges are independently contiguous.

## O(1) access

Given a valid view:

```text
Positional(i)
    → root positional_start + i

Labeled(i)
    → root labeled_start + i
```

The labeled value's dense root storage coordinate is then:

```text
root positional count
+
root labeled index
```

No selected value or label is copied merely to perform the read.

## Total-order dynamic index

Dynamic integer indexing still observes the view's visible concatenated order.

For:

```text
P = visible positional length
L = visible labeled length
N = P + L
```

after normalizing a dynamic index into `j ∈ [0, N)`:

```text
j < P
    → Positional(j)

j >= P
    → Labeled(j - P)
```

The view then translates that lane coordinate to the root.

## Range slicing

Range endpoint interpretation and errors are owned by spec 13 and canonical `Range.rawSliceBounds(size)`. The physical coordinate algorithm consumes only successfully normalized bounds.

That helper clamps/end-normalizes each coordinate but may return `start > end` for a descending interval. Tuple slicing then applies its existing empty-slice rule:

```text
if start > end:
    end = start
```

After that Tuple-specific canonicalization, slicing operates on half-open bounds satisfying:

```text
0 <= start <= end <= visible total size
```

and decomposes them into visible lane subranges.

Let:

```text
P = visible positional length
N = P + visible labeled length
```

Then:

```text
pos_begin = min(start, P)
pos_end   = min(end,   P)

lab_begin = max(start, P) - P
lab_end   = max(end,   P) - P
```

with each labeled bound clamped to the visible labeled length by the already-normalized total bounds.

The resulting lane lengths are:

```text
pos_len = pos_end - pos_begin
lab_len = lab_end - lab_begin
```

and the new ultimate-root starts are:

```text
new_root_pos_start = current_root_pos_start + pos_begin
new_root_lab_start = current_root_lab_start + lab_begin
```

This transformation is O(1) using checked coordinate arithmetic and validated visible/root ranges. It is not an authority for semantic result typing or unchecked bounds claims.

## Semantic slice typing

Physical view construction is independent of the checked slice type. Use the mandatory shape calculus in `25-tuple-lookup-and-slice-shape-calculus.md` for exact closed/determinate open slices and lane-preserving envelopes. Exact semantic type interning may require work proportional to selected fixed entries even when physical slice creation is O(1).

## Crossing the lane boundary

A contiguous total-order range may include both lanes.

Example:

```telos
let t = (10, 20, name: "A", ready: true)
```

A total range selecting coordinates `1..3` denotes:

```text
positional range: [20]
labeled range:    [name: "A"]
```

The physical view stores one positional subrange and one labeled subrange.

No interleaved or arbitrary index vector is necessary because Tuple topology guarantees all positionals precede all labeled entries.

## Slice-of-slice composition

Slicing an existing view composes its new local offsets into the ultimate-root offsets.

It does **not** create:

```text
new view
    → old view
        → root
```

It creates:

```text
new view
    → root
```

with composed starts and lengths.

This is the same asymptotic property currently tested for Pack.

## Empty slice

Any slice whose two lane lengths are zero canonicalizes to Unit.

No empty view object is allocated.

## Whole-range slice

A whole-range slice is semantically exact to its receiver.

Because Tuple exactness is representation-independent and structural, the runtime is permitted to return the receiver directly when the operation selects its complete visible shape.

This reuse is an optimization, not a source-visible identity rule.

## Positional projection

`tuple.positionals` is equivalent to selecting:

```text
same positional range
empty labeled range
```

It is O(1).

If the Tuple has no positional entries, the result is Unit.

If the Tuple is already positional-only, the runtime may return the receiver directly.

## Labeled projection

`tuple.labeled` is equivalent to selecting:

```text
empty positional range
same labeled range
```

It is O(1).

If the Tuple has no labeled entries, the result is Unit.

If the Tuple is already labeled-only, the runtime may return the receiver directly.

## Label access

A view's visible labels are:

```text
root.labels[
    labeled_start
    ..
    labeled_start + labeled_len
]
```

Therefore:

- `labeledSize` is stored O(1) metadata;
- `labelAt(i)` is O(1);
- structural `Labeled(i)` access is O(1);
- dynamic Symbol lookup scans or indexes only visible labels.

No view-specific copied label array is required.

## Dynamic Symbol lookup

The baseline implementation may linearly search the visible root label subsection.

If shape-level indexing is later enabled, an index may map:

```text
Symbol → root labeled index
```

and the view validates whether that root index falls in its visible labeled interval.

This permits sharing one root-shape index across all views.

A view must not allocate its own per-value hash table.

## Iteration

Tuple iteration over a view traverses:

1. visible positional values in order;
2. visible labeled values in order.

Iteration must not first materialize the view into a dense root.

A Tuple iterator may carry the Tuple value plus current total index, or an equivalent lane-aware cursor.

## Equality, exactness, and hash

All operations observe only the visible view shape.

Two views over different roots may be:

- `===` when their visible Tuple shapes and corresponding components are recursively exact;
- `==` when ordinary Tuple equality succeeds;
- hash-equal when ordinary Tuple hash semantics require it.

Hidden backing components never participate.

## GC and backing retention

A view retains its ultimate root.

Consequently, a small view of a large root keeps the complete root backing reachable.

This is required for the baseline zero-copy representation.

No operation may expose hidden retained values merely because they remain GC-live.

## Root detachment optimization

Spec 39 owns allocation and backing-retention tradeoffs; spec 37 owns optimizer composition of the visible transforms defined here.

A later optimization may detach a surviving view into a new compact root when:

- the view is much smaller than its backing;
- the view is proven or observed to outlive the backing's other users; and
- the copy cost is justified.

Such detachment must preserve all Tuple semantics.

It is not performed as part of ordinary slicing, whose required time complexity is O(1).

## Structural projection interaction

A static projection against a view consumes the canonical lane-relative slot from `08`/`09`.

For:

```text
Positional(i)
```

the VM adds the visible positional start.

For:

```text
Labeled(i)
```

the VM adds the visible labeled start and root positional count.

No label search or total-order recomputation is necessary for a fixed-slot proof. Explicit lookups lacking that proof use the visible runtime coordinate rules; do not assume an exact payload type supplies a slot.

## Virtual-product interaction

If the receiver remains compiler-virtual, slicing may either:

- remain a virtual subshape when bounds are statically known and profitable; or
- materialize a view/root only when the result must become a runtime Tuple value.

This specification does not require heap view allocation for an operation eliminated by scalar replacement.

## Dynamic construction is not slicing

A Tuple built from arbitrary runtime expansions may use the private argument/product builder and then publish a fresh root.

It must not create a view over unrelated source roots unless the compiler proves one stable backing can represent the entire result.

The baseline rule is:

```text
projection/slice of one stable Tuple backing
    → view candidate

assembly from independent contributors
    → fresh root
```

## Representation-independent helper API

The VM should expose a Tuple observation abstraction capable of representing Unit, root, and view without copying.

Conceptually it provides:

```text
total_len
positional_len
labeled_len

get_positional(i)
get_label(i)
get_labeled_value(i)

get_total(i)
get_by_label(symbol)

root/range metadata where internal lowering needs it
```

Unlike today's root-only `TupleView::positionals()` and `values()` convenience methods, hot primitive operations should not require temporary `Vec` allocation.

## Required tests

The test suite must cover:

- root positional-only slice;
- root labeled-only slice;
- mixed slice crossing the lane boundary;
- slice-of-slice direct-root normalization;
- repeated slicing with constant access cost;
- positional projection from root and view;
- labeled projection from root and view;
- empty projection/slice to Unit;
- labels retained exactly for visible labeled entries;
- hidden labels inaccessible by dynamic Symbol lookup;
- structural lane-slot reads through views;
- root/view `===`, `==`, and hash parity;
- view-only GC root keeping backing alive;
- full-range reuse if implemented;
- no element/label copy during ordinary slice creation.

## Performance gates

Spec 37 consumes the normalized lane transform defined here; spec 42 P04/P06/P07 require positive view/access witnesses, explicit temporary-buffer counts and chain-depth-independent work.

The implementation must demonstrate:

- slice creation O(1) in selected length;
- slice-of-slice O(1) independent of nesting history;
- positional/labeled projection O(1);
- indexed view read O(1);
- `labelAt` O(1);
- no dense Tuple root allocation merely to traverse/project a view;
- no intermediate `Vec<Value>` on hot size/index/projection paths.
