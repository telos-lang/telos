# A13 — P2: Construction-Time Pairing of Type and Static-Value Stores

**Status:** Temporary implementation amendment  
**Disposition:** Apply the changes below to P2 and the shared architecture README, then delete this amendment file.  
**Primary targets:**
- `docs/implementation-spec/type-system-and-callables/plans/P2-static-data-and-const.md`
- `docs/implementation-spec/type-system-and-callables/README.md` — AD-2
**Primary implementation areas:** `telos-semantic/src/types/store.rs`, `telos-semantic/src/static_value/store.rs`, semantic snapshot/image construction, artifact import/relocation  
**Normative language semantics changed:** none

## 1. Purpose

Replace P2's proposed **first-use lineage binding**:

```rust
static_lineage: Option<StaticValueStoreId>
```

with an explicit construction-time relationship between the `TypeStore` and
`StaticValueStore`.

The current P2 text says the `TypeStore` learns its paired static-value lineage on the
first value argument. That creates an unnecessary temporal invariant:

```text
before first value argument
    TypeStore is unpaired

after first value argument
    TypeStore is permanently paired to whichever store happened to be used first
```

The semantic architecture is stronger and simpler if the sibling stores are paired when
the semantic world/snapshot is created.

Required invariant:

> A `TypeStore` and the `StaticValueStore` whose values may appear inside its types belong
> to one semantic store pair from construction. Pairing is never established lazily by a
> mutation caused by the first `exact(v)` or generic value argument.

---

## 2. Introduce `SemanticStorePairId`

Add an opaque process-local identity equivalent to:

```rust
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SemanticStorePairId(/* opaque integer */);
```

Properties:

- allocated when a semantic Type/static-value store pair is created;
- copied when a snapshot/store is cloned in a way that preserves semantic lineage;
- fresh for an independently created semantic world;
- never serialized as durable semantic identity;
- never included directly in stable artifact fingerprints;
- used only as an in-memory compatibility/ownership guard.

The exact integer width and allocation mechanism are implementation details. A monotonic
process-local counter is acceptable.

`SemanticStorePairId` is **not**:

- a type identity;
- a static-value identity;
- a project identity;
- an artifact identity;
- a replacement for stable fingerprints;
- a value that can be compared across processes.

---

## 3. Preserve `StaticValueStoreId`

The repository already uses:

```rust
StaticValueStoreId
StaticValueRef { store, value }
```

to qualify static-value references.

Keep that mechanism.

The two identities have different responsibilities:

| Identity | Responsibility |
|---|---|
| `StaticValueStoreId` | proves which concrete static-value store lineage owns a `StaticValueRef` |
| `SemanticStorePairId` | proves that one `TypeStore` and one `StaticValueStore` are compatible siblings for cross-store references |

Do not overload `StaticValueStoreId` to mean both unless a later implementation audit
proves the two concepts are intentionally identical everywhere.

---

## 4. Store the pair identity in both stores

The target architecture should be equivalent to:

```rust
pub struct TypeStore {
    pair_id: SemanticStorePairId,
    // ...
}

pub struct StaticValueStore {
    id: StaticValueStoreId,
    pair_id: SemanticStorePairId,
    // ...
}
```

Expose read-only accessors:

```rust
impl TypeStore {
    pub const fn pair_id(&self) -> SemanticStorePairId;
}

impl StaticValueStore {
    pub const fn pair_id(&self) -> SemanticStorePairId;
}
```

The pair ID is immutable for the lifetime of a store lineage.

---

## 5. Construct the stores together

P2 should stop treating independent:

```rust
TypeStore::new()
StaticValueStore::new()
```

calls as the preferred construction path for a semantic world that permits static values
inside types.

Preferred architecture:

```rust
pub struct SemanticStores {
    pub types: TypeStore,
    pub values: StaticValueStore,
}

impl SemanticStores {
    pub fn new() -> Self {
        let pair = SemanticStorePairId::fresh();
        // construct both stores with `pair`
    }
}
```

or equivalent factory functions:

```rust
let pair = SemanticStorePairId::fresh();
let types = TypeStore::new_in_pair(pair);
let values = StaticValueStore::new_in_pair(pair);
```

Use the repository's existing snapshot/image construction pattern; the exact owner type
does not have to be named `SemanticStores`.

### 5.1 Compatibility constructors

If tests or lower-level utilities genuinely need standalone stores, low-level constructors
may remain, but they must make pairing explicit.

Do not permit an ordinary code path where:

```text
TypeStore A
StaticValueStore B
```

silently become compatible because B happened to be used first.

---

## 6. Amend P2 §5.1

Delete the proposed field:

```rust
/// Lineage of the paired static-value store, fixed on first value argument.
static_lineage: Option<StaticValueStoreId>,
```

Replace it conceptually with:

```rust
/// Construction-time identity of the semantic type/static-value store pair.
pair_id: SemanticStorePairId,
```

Do **not** carry an `Option`. A semantic store is either constructed in a valid pair or
construction itself is invalid.

---

## 7. Amend cross-store APIs

The current proposed methods:

```rust
pub fn value_argument(
    &mut self,
    value: StaticValueRef,
) -> Result<StaticArgument, LineageError>;

pub fn exact(
    &mut self,
    value: StaticValueRef,
) -> Result<TypeId, LineageError>;
```

cannot by themselves verify a `SemanticStorePairId`, because `StaticValueRef` currently
carries only `StaticValueStoreId`.

Change the API so the paired static-value store participates in validation.

Preferred form:

```rust
pub fn value_argument(
    &mut self,
    values: &StaticValueStore,
    value: StaticValueRef,
) -> Result<StaticArgument, StorePairError>;

pub fn exact(
    &mut self,
    values: &StaticValueStore,
    value: StaticValueRef,
) -> Result<TypeId, StorePairError>;
```

Validation order:

```text
1. value.store_id() == values.id()
2. self.pair_id() == values.pair_id()
3. only then accept value.value_id() into TypeData / StaticArgument
```

An equivalent façade owned by the paired semantic snapshot is also acceptable:

```rust
semantic_stores.exact(value)
semantic_stores.value_argument(value)
```

and is preferable if it reduces repeated plumbing.

### 7.1 Do not enlarge `StaticValueRef` merely for pairing

Do not add `SemanticStorePairId` to every `StaticValueRef` unless measurement and a wider
ownership review justify the memory cost.

The owning `StaticValueStore` already provides the pair identity.

---

## 8. Error model

Replace `LineageError` where it specifically refers to cross-store compatibility with a
more precise error such as:

```rust
pub enum StorePairError {
    ForeignStaticValue {
        expected_store: StaticValueStoreId,
        actual_store: StaticValueStoreId,
    },
    MismatchedSemanticPair {
        type_pair: SemanticStorePairId,
        value_pair: SemanticStorePairId,
    },
}
```

Exact names are implementation-specific.

Diagnostics exposed to users should remain semantic and should not print opaque process
IDs. These errors are primarily compiler/artifact integrity errors.

---

## 9. Snapshot, cloning, and canonical image rules

The applying agent must audit:

```text
SemanticSnapshot
CanonicalSemanticQueryImage
ExternalSemanticSessionSeed
ComposedArtifactSemanticBase
TypeStore::clone / fork
StaticValueStore::clone / fork
```

Required rules:

### Clone preserving one semantic lineage

When both stores are cloned as one semantic snapshot lineage:

```text
pair_id remains the same
```

Existing canonical indices/prefixes remain compatible according to the repository's
current clone-on-write rules.

### Independent semantic world

When constructing an independent world/session that must not accept raw cross-world IDs:

```text
pair_id is fresh
```

even if both stores begin from equivalent semantic content.

### Fork from canonical baseline

If the compiler intentionally creates a fresh extension world over a validated canonical
prefix, the implementation must decide whether the fork remains one compatible semantic
pair or receives a new pair plus explicit relocation.

Do not leave this implicit. The existing canonical-image/prefix invariants should decide
the correct behavior.

The crucial rule is:

> Pair identity follows raw-ID compatibility, not merely semantic equivalence.

Two independently reconstructed stores may contain semantically equivalent values and
types yet still require relocation rather than raw-ID interchange.

---

## 10. Frozen prefixes

P2 currently says `FrozenTypeStorePrefix` carries `static_lineage`.

Remove that requirement.

A frozen prefix should retain whatever pair compatibility witness is necessary for raw
cross-store IDs, but it must not establish pairing on first use.

Preferred:

```rust
FrozenTypeStorePrefix {
    pair_id: SemanticStorePairId,
    // ...
}
```

if frozen prefixes are reused only within one in-memory semantic lineage.

If frozen prefixes are durable/artifact-derived, do not serialize a process-local pair
ID; assign a fresh pair during reconstruction and validate/relocate both graphs into it.

---

## 11. Artifact import and relocation

Replace P2's current rule:

```text
the importer assigns the fresh value store's lineage before relocating type nodes
```

with:

```markdown
Artifact import creates or receives one destination semantic store pair before either
graph is relocated. Static-value nodes are relocated into the destination
`StaticValueStore`; type nodes containing static-value IDs are then relocated against that
same destination pair. Raw artifact IDs never acquire authority merely because their
integer values match local IDs.
```

Recommended import ordering:

```text
1. construct destination TypeStore + StaticValueStore with one fresh pair id
2. import static-value graph, producing ArtifactStaticValueId -> StaticValueRef
3. import type graph
4. when a type node references a static value, resolve through relocation map
5. validate destination pair compatibility
6. publish snapshot only after both graphs validate
```

The pair ID is not serialized.

---

## 12. Static membership and other consumers

Audit every API taking both:

```rust
&mut TypeStore
&StaticValueStore
```

or:

```rust
&TypeStore
&StaticValueStore
```

where raw IDs cross between them.

At minimum:

- `static_value_in_type`;
- exact-type construction;
- generic static value arguments;
- structural reflection returning static values referenced from types;
- static evaluator type/value conversions;
- metadata export/import;
- query fingerprinting;
- P4 type-value materialization if it consumes static arguments.

The pair check should occur at a small number of ownership boundaries, not redundantly in
every inner loop.

---

## 13. Amend shared architecture decision AD-2

Replace the current first-use wording in
`docs/implementation-spec/type-system-and-callables/README.md`:

```text
A TypeStore records the lineage of its paired value store on first use...
```

with:

```markdown
### AD-2. Type and static-value stores are construction-time paired siblings

After P2, the `TypeStore` holds no static terms. A static value argument in a type
(`Vector<Float, 3>`, `Matrix<Layout::RowMajor>`, `exact(v)`) is a `StaticValueId` into the
paired `StaticValueStore`.

The two stores receive one opaque `SemanticStorePairId` when their semantic world is
constructed. Pairing is never inferred from first use. `StaticValueRef` continues to
carry `StaticValueStoreId` to prove ownership by a concrete static-value lineage.
Cross-store operations validate both reference ownership and semantic-pair compatibility
before embedding a value ID in a type.

Both stores hash-cons, so ID equality is canonical only within the compatible in-memory
lineage/pair. Artifact loading relocates both graphs into one freshly constructed
destination pair. `SemanticStorePairId` is process-local guard metadata and is not a
durable semantic identity or fingerprint input.
```

---

## 14. Amend P2 risks

Replace:

```text
Two-way references between type and value stores break relocation
    -> AD-2 lineage check; importer assigns lineage first
```

with:

```text
Two-way references between type and value stores break relocation
    -> construction-time pair id; explicit two-graph relocation into one destination pair;
       no first-use pairing mutation
```

---

## 15. Tests

Add/replace P2 T2/T5/T6 tests with:

```text
semantic_store_pair_created_atomically
type_and_value_store_share_pair_id
independent_semantic_worlds_have_distinct_pair_ids
store_clone_preserves_pair_when_raw_ids_remain_compatible
foreign_static_value_store_id_is_rejected
mismatched_semantic_store_pair_is_rejected
exact_accepts_only_value_from_paired_store
value_argument_accepts_only_value_from_paired_store
artifact_import_relocates_both_graphs_into_one_fresh_pair
artifact_round_trip_does_not_serialize_process_pair_id
equivalent_values_in_distinct_pairs_require_relocation
```

Retain the existing size invariant:

```rust
size_of::<StaticArgument>() == 8
```

This amendment must not enlarge `StaticArgument`.

---

## 16. Non-goals

This amendment does not:

- make `SemanticStorePairId` a durable identity;
- remove `StaticValueStoreId`;
- require `StaticValueRef` to carry a pair ID;
- change static-value semantic identity;
- change artifact stable fingerprints;
- change P2 language semantics;
- prescribe one exact snapshot container type.

---

## 17. Completion checklist

- [ ] P2 contains no `static_lineage: Option<...>` first-use pairing.
- [ ] both stores receive one construction-time `SemanticStorePairId`.
- [ ] `StaticValueStoreId` remains the owner qualifier of `StaticValueRef`.
- [ ] cross-store APIs validate both concrete store ownership and pair compatibility.
- [ ] semantic snapshots construct/fork the two stores with explicit pair semantics.
- [ ] artifact import creates a destination pair before relocating either graph.
- [ ] pair IDs are not serialized or hashed as semantic identity.
- [ ] AD-2 is rewritten to match the construction-time model.
- [ ] tests cover independent worlds, clones, relocation, and mismatches.
