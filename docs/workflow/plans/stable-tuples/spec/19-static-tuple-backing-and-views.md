# Static Tuple backing and views

**Status:** Draft implementation specification  
**Depends on:** `04-unit-nullary-tuple-identity.md`, `14-runtime-tuple-physical-representations.md`, `15-o1-tuple-views-and-slicing.md`
**Owns:** Static backing, visible typed identity, interning, hashing and representation dependencies.

## Purpose

This document defines the canonical static-value representation of Tuple after first-class Pack static values are retired.

The static value store must model the same semantic Tuple topology as runtime values:

- positional lane;
- labeled lane;
- Unit as the nullary value;
- O(1) immutable views over shared backing.

## Verified current implementation

The current static-value store has two different ordered-product representations.

Tuple is flat:

```rust
StaticValueData::Tuple(StaticTupleId)
```

where `StaticTupleId` indexes:

```text
Box<[StaticValueRef]>
```

There is no retained label array and no slice descriptor.

Pack is richer:

```rust
StaticPackBacking {
    positionals: Box<[StaticValueRef]>,
    labels: Box<[StaticSymbolId]>,
    labeled_values: Box<[StaticValueRef]>,
}

StaticPackData {
    backing: StaticPackBackingId,
    positional_start: u32,
    positional_len: u32,
    labeled_start: u32,
    labeled_len: u32,
}
```

The current Pack store already supports:

- backing interning;
- slice interning;
- O(1) slice composition;
- direct visible positional access;
- direct visible labeled-value access;
- shared backing across multiple static values.

Stable Tuples migrates those capabilities into the canonical static Tuple representation.

## Target static model

The final static store contains one ordered-product value family:

```text
StaticValueData::Tuple(StaticTupleId)
```

with an internal root/view representation.

Conceptually:

```rust
struct StaticTupleBacking {
    positionals: Box<[StaticValueRef]>,
    labels: Box<[StaticSymbolId]>,
    labeled_values: Box<[StaticValueRef]>,
}

enum StaticTupleData {
    Root {
        backing: StaticTupleBackingId,
    },
    View {
        backing: StaticTupleBackingId,
        positional_start: u32,
        positional_len: u32,
        labeled_start: u32,
        labeled_len: u32,
    },
}
```

Exact names/layout are implementation-defined. A design in which the root node *is* the backing and only view nodes reference it is equally valid.

The normative representation requirement is:

```text
ordinary root
    → immutable complete backing, no per-slice range tax

actual slice/view
    → backing identity + visible ranges
```

The common positive Tuple root must not carry four range fields merely because view support exists.

## No separate static Pack value

The completed static value algebra contains no:

```text
StaticValueData::Pack
StaticPackId
StaticPackData
StaticPackBacking
```

as a second semantic family.

Any temporary migration aliases must canonicalize into the Tuple tables before ordinary static operations observe the value.

## Nullary canonicalization

A static Tuple with no visible positional or labeled entries is canonical Unit:

```text
positional_len == 0
and
labeled_len == 0
    ⇒ StaticValueData::Unit
```

The store must not intern an empty Tuple view node merely to represent `()`.

## Root Tuple interning

Interning a positive-arity complete Tuple creates or reuses:

1. one complete immutable root backing containing all positional values, labels, and labeled values;
2. one canonical `StaticValueData::Tuple` root reference.

It does **not** need to allocate/intern a redundant full-range view descriptor.

Given:

```telos
(1, 2, name: "A")
```

the backing is logically:

```text
positionals    = [1, 2]
labels         = [#name]
labeled_values = ["A"]
```

The root's full visible ranges are implicit in the backing lengths. Explicit starts/lengths are introduced only if a proper subview is interned.

## Label uniqueness

Labels in one Tuple backing must be unique.

Static interning validates canonical exact Symbol identity and uniqueness before publication; spec 02 owns label normalization.

Duplicate labels are a malformed static value or an earlier semantic-checking defect and must fail closed.

The store must not silently keep the first or last duplicate.

## Label order

Static Tuple labels retain canonical Tuple encounter order.

The backing does not sort labels.

Static Tuple exactness, iteration, structural typing, and later runtime materialization observe the same positional-then-labeled order as runtime Tuple.

## Child-store invariant

Every child `StaticValueRef` retained by a Tuple backing belongs to the same static-value store lineage.

The existing append-only DAG rule remains in force:

- already-existing children may be shared;
- cycles are not introduced;
- cloned/frozen prefixes remain reference-stable.

## Static Tuple views

A static Tuple slice is interned by composing ranges against the backing.

For an existing Tuple view:

```text
new_pos_start = old_pos_start + pos_offset
new_lab_start = old_lab_start + lab_offset
```

with independently validated visible lengths and checked offset addition. Fixed projection coordinates are relative to the visible Tuple, never the backing.

The result references the same backing.

There is no slice-of-slice chain.

## Empty static slice

A zero-lane static slice returns the canonical Unit static value.

It does not allocate/intern a zero-length Tuple view.

## Whole static slice

A full-range static slice may return the existing Tuple reference.

Because static values are canonical semantic values, there is no reason to manufacture a second equivalent view node when the visible ranges are unchanged.

## Visible positional lane

The static store exposes a zero-copy borrowed slice for visible positionals:

```text
backing.positionals[
    positional_start
    ..
    positional_start + positional_len
]
```

No `Vec` allocation is required for read-only access.

## Visible labels and labeled values

The store exposes visible label/value ranges over:

```text
backing.labels
backing.labeled_values
```

using the same labeled start/length.

Hot read operations should provide indexed/iterator access without first collecting a `Vec<(label, value)>`.

A convenience allocating adapter may exist for non-hot callers, but it must not be the canonical primitive.

## Total-order indexing

Static total-order index `i` resolves as:

```text
if i < positional_len:
    positional(i)
else:
    labeled_value(i - positional_len)
```

and each lane coordinate translates into the backing range.

This mirrors runtime Tuple indexing for a normalized nonnegative coordinate. Source negative index normalization, errors and Option wrapping are evaluator contracts in specs 13/20/25, not a raw store operation.

## Label lookup

Dynamic/static Symbol lookup may initially search the visible label subsection linearly.

If a backing-level label index is added later, it must be shared by all views and the visible range must still be checked.

No per-view label hash map is required.

## Static Tuple ordinary type

The static value store must derive a Tuple type that preserves:

- every visible positional element type;
- every visible label;
- every visible labeled element type;
- closed lane tails for a concrete finite value.

A labeled static Tuple may no longer degrade into a positional-only static Tuple type. The concrete visible value type is distinct from the checked expression type (specs 20/25); the store must not retroactively refine an expression or reinterpret a broad reified Option result.

## Runtime materialization

Materializing a static Tuple into the VM produces the same semantic Tuple shape.

A root static Tuple may become:

- Unit when empty;
- a runtime compact Tuple root when positive.

A static view may become:

- Unit when empty;
- an equivalent runtime Tuple view when a stable reusable backing bridge exists;
- otherwise a compact runtime root containing only the visible entries.

Static representation sharing is not required to leak into runtime heap identity.

## Ordinary static equality and language exactness

The current static store exposes `semantic_eq` for Telos **ordinary equality**. It does not expose a separate generic static-store exactness API.

For unified Tuple, ordinary static equality compares only the visible:

- positional count;
- label sequence;
- corresponding child values under ordinary static equality.

Backing identity and view descriptor identity are irrelevant.

If the static evaluator evaluates language `===` for Tuple, that is a separate operation and must follow Tuple's recursive language exactness law from the values specification rather than aliasing `semantic_eq`. It is equally representation-independent: root versus view/backing identity cannot affect the result.

This permits separately represented/imported backing structures to denote the same Tuple value without turning representation identity into either `==` or `===`.

## Hashing and ordering inside the store

Internal Rust Eq/Hash for physical backing/view interning may include representation IDs as physical keys. They may stand in for semantic equality or semantic hashing only if the corresponding canonicalization guarantees semantic uniqueness; otherwise use visible-content comparison/hashing.

If independently represented equivalent Tuple views can exist during import/relocation, semantic static-value equality must compare visible contents rather than assume ID equality.

The semantic/content hash of a Tuple must include the same visible facts that equality observes:

```text
visible positional count
visible labeled count
ordered visible labels
recursive child semantic/content hashes
```

Current static Tuple hashing only sees its flat positional children, while current static Pack hashing already includes visible labels and labeled child hashes. Stable Tuples must migrate that richer labeled hash behavior into Tuple; it must not preserve the old positional-only Tuple hash for newly labeled Tuple values.

Hidden backing entries and backing/view IDs do not contribute to semantic hash.

Current static hashing also uses different family discriminator bytes for Tuple and Pack. Compatibility Pack values must therefore canonicalize to Tuple **before** new Stable Tuple semantic/content fingerprints are computed; the historical Pack family tag must not survive as a hidden identity distinction.

The artifact importer must not make representation IDs public semantic identity.

## Semantic children versus representation dependencies

Spec 40 separates an untyped static value pattern from a typed identity assertion; spec 42 P12 independently qualifies static backing reuse and visible typed identity. Neither changes the interning/dependency rules here.

A Tuple view has two different dependency notions and the implementation must not conflate them.

### Semantic children

Operations whose meaning is the Tuple value itself observe only visible children:

- semantic equality/exactness;
- semantic hash/content identity;
- ordinary Tuple type derivation;
- iteration;
- indexing;
- source-visible structural fingerprints.

Hidden prefix/suffix values retained only because a view shares a larger backing do not participate in those semantics.

### Representation dependencies

Copying, frozen-prefix validation, artifact export, or any operation that preserves the shared backing may need every child referenced by that backing, including children outside the visible ranges.

The current `StaticValueStore::value_edges` is used as such a dependency-closure mechanism by store copying and metadata/artifact reachability; current Pack therefore walks the whole backing.

Stable Tuples must **not** redefine that existing dependency API to visible-only unless all physical-backing consumers are changed with it.

The target artifact/static-store implementation may choose either of two valid strategies:

1. **preserve shared backing** — serialize/relocate the backing and therefore include hidden backing children as representation dependencies while keeping semantic hashes/equality visible-only; or
2. **compact at the boundary** — export/relocate only the visible Tuple into a fresh compact backing, forfeiting cross-boundary backing sharing but avoiding hidden dependencies.

Whichever strategy is selected, representation dependency closure must remain acyclic/complete and must never change the semantic identity of the visible Tuple.

## Import/relocation

Importing a Tuple view across static-value stores must:

1. recursively relocate every child needed by the backing representation;
2. intern/reconstruct the backing;
3. reconstruct the validated view ranges;
4. return Unit for an empty visible value;
5. return `StaticValueData::Tuple` for positive visible arity.

Migration from an older Pack-bearing artifact may use the same path only after spec 31 admits the conversion. Spec 28 owns portable static graph encoding and representation closure.

## Selector normalization

Current static Pack machinery contains a special normalization path for Selector's Pack-valued slots.

When public Selector metadata migrates to Tuple, the normalization rule must migrate with the semantic field:

- visible positional slot sequence is canonical;
- hidden backing prefixes/suffixes must not alter Selector identity;
- canonical serialization must not depend on view backing accidents.

This is a consumer migration, not a reason to retain StaticPack.

## Frozen-prefix compatibility

The static store supports frozen artifact prefixes plus session-local append-only overlays.

Tuple backing/view tables must preserve the same property:

- existing frozen IDs remain stable;
- local additions append;
- lookup checks local interning maps and frozen tables;
- cloning a store does not rewrite existing refs.

## Required store API

The target store needs representation-neutral operations equivalent to:

```text
intern_tuple(positionals, labeled)
intern_tuple_slice(tuple, pos_offset, pos_len, lab_offset, lab_len)

tuple_data(id)
tuple_backing(id)

tuple_positionals(id)
tuple_label_at(id, i)
tuple_labeled_value_at(id, i)
tuple_get_by_label(id, symbol)
tuple_total_at(id, i)
```

The API should not expose Pack terminology.

## Required tests

Tests must cover:

- empty Tuple → Unit;
- positional-only static Tuple;
- labeled-only static Tuple;
- mixed static Tuple;
- duplicate-label rejection;
- root backing interning;
- Tuple-view interning;
- slice-of-slice direct backing normalization;
- empty slice → Unit;
- whole-range slice reuse;
- hidden backing values excluded from visible semantic graph edges;
- visible labels preserved through import/relocation;
- equivalent root/view exactness;
- static-to-runtime materialization preserving labels/order;
- frozen-prefix sharing;
- no `StaticValueData::Pack` produced by new semantic producers.

## Migration rule

The safe implementation sequence is:

1. introduce richer Tuple backing/view tables;
2. migrate static Tuple construction and reads;
3. canonicalize migrated current producers and explicitly admitted legacy static values into Tuple; reject/rebuild incompatible artifacts under 31;
4. migrate consumers that explicitly expect Pack;
5. remove Pack static tables and error variants;
6. version the artifact graph accordingly.

The richer representation must exist before deleting StaticPack, otherwise Pack functionality would be lost rather than unified.

## Typed static identity versus language equality

Ordinary semantic equality/hash are not sufficient interning or semantic-query reuse keys when a supported static operation can distinguish equal values by exact typed identity, reified specialization or canonical type authority. Preserve these identities in the physical interning key or in a distinct authenticated semantic dependency/fingerprint product. Visible-child content identity must be independent of backing representation, but must retain any observable child distinction. Keep the exactness, language ordinary equality/hash, physical interning and query fingerprint contracts distinct. Runtime Tuple immutability does not imply deeply immutable child objects; a cached content hash requires separate proof of stable child hash observations.
