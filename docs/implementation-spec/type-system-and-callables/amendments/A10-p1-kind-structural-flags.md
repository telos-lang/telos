# A10 — P1: Cache Structural Properties on Interned Kinds

**Status:** Temporary amendment instruction  
**Disposition:** Apply the changes below to P1 only; this is an implementation amendment, not a normative language change. Delete this file after application.  
**Primary target:** `docs/implementation-spec/type-system-and-callables/plans/P1-classifiers-kinds-and-packs.md`  
**Primary code targets named by P1:** `telos-semantic/src/types/kind.rs`, `telos-semantic/src/types/store.rs`, bound abstraction/substitution code in P1 T11/T12  
**Normative behavior preserved:** `DOM-BOUND-CLOSED`, `DOM-FIRST-ORDER`

## 1. Purpose

Avoid repeated recursive walks over interned `KindData` graphs for operations that need to
know whether a kind contains:

- `KindData::Bound`;
- body-scope `KindData::Parameter`;
- the maximum referenced bound level.

P1 introduces dependent arrow kinds and later performs:

- closure validation;
- abstraction of body-scope parameters to `Bound`;
- bound substitution on application;
- export validation;
- kind-value conversion checks.

Kinds are hash-consed and immutable. This makes small cached structural summaries a
natural fit: compute once when the kind is interned and reuse them.

This is a performance/cleanliness amendment. It must not change kind equality or semantic
identity.

---

## 2. Add a cached summary to the kind arena

P1 should add an implementation concept equivalent to:

```rust
#[derive(Clone, Copy, Debug, Default)]
pub struct KindProperties {
    /// True when this kind transitively contains `KindData::Bound`.
    pub contains_bound: bool,

    /// True when this kind transitively contains an internal body-scope
    /// `KindData::Parameter`.
    pub contains_parameter: bool,

    /// Maximum bound level transitively referenced, if any.
    pub max_bound_level: Option<u32>,
}
```

A more compact bit-packed representation is acceptable.

For example:

```rust
struct KindFlags(u32);
```

with a separately stored maximum level is also valid.

The plan should specify semantics, not force this exact Rust layout.

---

## 3. Where the properties live

The properties should belong to the canonical interned kind entry, not be recomputed by
callers.

Conceptually:

```rust
struct InternedKind {
    data: KindData,
    properties: KindProperties,
}
```

or parallel vectors:

```text
kind_data[kind_id]
kind_properties[kind_id]
```

are both acceptable.

The invariant is:

```text
properties(k) is immutable and derived solely from canonical KindData(k)
```

It must not depend on:

- source location;
- declaration owner;
- current generic environment;
- artifact load order;
- query cache state.

---

## 4. Property derivation rules

Specify the recursive summary rules.

### `Type`

```text
contains_bound      = false
contains_parameter  = false
max_bound_level     = none
```

### `Row { field }`

The `KindData` node itself contains no child `KindId`, only a classifier `TypeId`.

For the initial summary, do **not** recursively inspect arbitrary `TypeId` graphs unless
required by the operation. The kind summary should describe the `KindData` graph.

If bound references can occur inside the row field classifier and an operation needs that
fact, expose a separate classifier/type summary rather than silently giving
`KindProperties` mixed ownership.

### `Bound { level }`

```text
contains_bound      = true
contains_parameter  = false
max_bound_level     = Some(level)
```

### `Parameter(_)`

```text
contains_bound      = false
contains_parameter  = true
max_bound_level     = none
```

### `Arrow { parameters, result }`

Derive from:

- any nested `KindId` reached through `TypeForm` classifier children when the store can
  observe them cheaply; and/or
- the canonical classifier summary owned by the type store.

P1 should avoid an ambiguous partial implementation. If Arrow children are classifiers
(`TypeId`) that can contain `TypeForm<KindId>` / `BoundType`, add a companion summary for
classifier/type terms as needed.

Recommended split:

```rust
KindProperties
TypeDependencyProperties
```

where `TypeDependencyProperties` can include:

```text
contains_bound_type
contains_kind_bound
contains_parameter
max_bound_level
```

The exact organization may be adjusted to current store architecture.

The key requirement is that repeated substitution/closure checks do not re-traverse the
same immutable graphs unnecessarily.

### Internal `PackRepr` / `StaticDomain`

These contain no bound-level semantics unless their classifier children do. Treat them
according to the same internal classifier-summary rule and keep them out of public
kind-value conversion as P1 already requires.

---

## 5. Fast paths required in P1 T11/T12

### 5.1 Bound abstraction

Before recursively abstracting a kind:

```text
if !properties(kind).contains_parameter:
    return kind
```

Likewise for classifier/type terms, use the equivalent type summary.

This makes the overwhelmingly common non-dependent kind path O(1).

### 5.2 Bound substitution

Before substituting:

```text
if !properties(kind).contains_bound:
    return kind
```

For classifier/type terms:

```text
if !type_properties(type_id).contains_bound:
    return type_id
```

### 5.3 Bound validation

For an arrow with `n` parameters:

- if no child summary contains a bound reference, skip the recursive bound-level walk;
- if `max_bound_level` proves all possible levels are below the relevant outer bound,
  use that as a fast precheck;
- retain precise positional validation where parameter `i` requires `level < i`.

`max_bound_level` alone is not sufficient for parameter-position legality. It is a fast
rejection/acceptance aid, not a replacement for the exact `DOM-BOUND-CLOSED` rule.

### 5.4 Artifact export

If a kind has:

```text
contains_parameter == false
```

the exporter need not run the parameter-abstraction walk over that kind.

If it has:

```text
contains_parameter == true
```

the exporter must abstract before emitting; `Parameter` must never reach metadata as P1
already specifies.

---

## 6. Do not place mutable semantic caches inside identity keys

Kind properties are derived immutable metadata and are safe to store beside an interned
kind.

Do not include them in:

- `Eq`;
- `Hash`;
- interning key equality;
- stable fingerprints as an independent field.

The stable fingerprint is derived from canonical structure. The cached properties can be
recomputed from that structure and therefore must not affect identity.

Correct:

```text
hash key = KindData
properties = derived after/before intern
```

Wrong:

```text
hash key = (KindData, cached flags)
```

---

## 7. Artifact representation

Do not serialize these summaries as normative metadata unless measurement proves it is
worthwhile.

Preferred initial design:

```text
artifact stores canonical KindNode structure
runtime/compiler reader recomputes cheap properties while interning
```

Reasons:

- the flags are derived;
- they should not create schema obligations;
- kind graphs are relatively small;
- construction is one-time.

If later profiling proves artifact-side summaries valuable, add them as validated
redundant acceleration metadata in a separate schema change.

---

## 8. Suggested APIs

P1 may add:

```rust
impl TypeStore {
    pub fn kind_properties(&self, kind: KindId) -> KindProperties;
    pub fn kind_contains_bound(&self, kind: KindId) -> bool;
    pub fn kind_contains_parameter(&self, kind: KindId) -> bool;
}
```

and corresponding type/classifier helpers if necessary.

Avoid public methods that expose internal `Parameter` kinds outside semantic
implementation modules.

---

## 9. Correctness tests

Add property tests over representative kinds:

```text
Kind::Type
Kind::Row(Type)
Type -> Type
(K: Kind, T: K) dependent arrow after abstraction
nested arrow classifiers
PackRepr internal kind
```

Tests should compare:

```text
cached_properties(kind)
```

against a slow recursive reference implementation in test code.

Add:

```text
kind_properties_match_recursive_reference
kind_properties_do_not_affect_kind_identity
nondependent_substitution_returns_same_id_without_reintern
nondependent_abstraction_returns_same_id_without_reintern
dependent_arrow_still_validates_parameter_local_bound_levels
parameter_kind_never_exports
```

---

## 10. Performance tests / measurements

P1's ≤5% Universe build regression gate remains.

Additionally, add a microbenchmark or counter-based test for:

```text
substitute_bound on non-dependent kinds
abstract_kind on non-dependent kinds
```

Expected result:

```text
no recursive descent when the summary says no relevant references
```

Do not require a particular nanosecond threshold in the specification; use allocation/
visit counters where possible.

---

## 11. Non-goals

This amendment does not:

- change `KindData`;
- change the source `Kind` data type;
- change bound-level semantics;
- introduce higher-rank kinds;
- serialize optimization flags as language metadata;
- make properties part of canonical fingerprints;
- replace exact closure validation with `max_bound_level`;
- require one exact memory layout.

---

## 12. Completion checklist

- [ ] P1 defines cached structural summaries for interned kinds and, where required, classifier/type terms.
- [ ] summaries are immutable derived metadata.
- [ ] identity/hash/fingerprint ignore cached summaries.
- [ ] abstraction has an O(1) non-parameter fast path.
- [ ] substitution has an O(1) non-bound fast path.
- [ ] exact `DOM-BOUND-CLOSED` validation remains authoritative.
- [ ] `Parameter` kinds still cannot escape to metadata.
- [ ] tests compare cached summaries with a slow recursive reference.
- [ ] performance measurements show repeated recursive walks are avoided.
