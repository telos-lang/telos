# Static Value Architecture

**Status:** Draft implementation architecture  
**Repository:** `telos-lang/telos`  
**Observed revision:** `d70b637c841a82deff47f92c19f16b25e8ba805b` (`main`, 2026-10-31)  
**Implements:** [TDR-0098 — Static `data` is decided per value](../../decisions/accepted/0098-static-data-is-decided-per-value.md), [TDR-0100 — `const` is the static-call contract](../../decisions/accepted/0100-const-is-the-static-call-contract.md)  
**Normative owners:** [Static Evaluation](../../spec/lang/typing/static-evaluation.md), [`type.static-value`](../../spec/lang/typing/type/type.static-value.md), [`type.data`](../../spec/lang/typing/type/type.data.md), [Sequence Literals](../../spec/lang/collection/sequence-literals.md), [Type Tests](../../spec/lang/typing/type-tests.md), [Telosc](../../spec/compiler/telosc.md)
**Related implementation program:** [P2 — Static data and the `const` contract](plans/P2-static-data-and-const.md)

---

## 1. Purpose and authority

This document defines the compiler implementation architecture for **semantic static values**: values that exist during semantic analysis and static evaluation, may participate in generic/type-level computation, may be embedded in exact singleton types, may cross compiler-artifact boundaries, and may later be materialized as ordinary runtime values without rerunning their source initializer.

This document is **not** a language specification. The source-language and semantic rules are owned by `docs/specs/`. If this document disagrees with a normative specification, the normative specification wins and this document must be amended before implementation proceeds.

The architecture has five primary goals:

1. maintain one canonical semantic representation for compile-time values;
2. keep static values distinct from runtime VM objects and runtime allocation identity;
3. remove legacy “static terms disguised as types” from the type store;
4. make types refer to static values only through explicit, store-coupled identities such as `exact(v)` and value generic arguments;
5. support deterministic artifact persistence, incremental reuse, and runtime materialization without introducing a second language-level value model.

The central implementation law is:

> **Static values are semantic values. Types may refer to them; runtime values may materialize from them; neither the type store nor the VM heap owns them.**

---

## 2. Normative model summarized for implementation

The implementation must realize the following already-normative rules.

### 2.1 Staticness is per value

An ordinary `data` declaration is not globally “static” or “runtime”. A concrete construction is a static value when its constructor is statically eligible and every required argument is static.

This follows TDR-0098 and `type.data` T0864–T0875.

### 2.2 Static values are classified by ordinary types

A static integer is classified by `Int`; a static `Direction::North` is classified by `Direction`; a proper type value is classified by its `TypeForm<k>` universe. Static values do not require a parallel “static-domain type” hierarchy.

The singleton type of a static value is:

```text
exact(v)
```

not a fake type-level encoding of the value.

### 2.3 Static values are not VM values

The static evaluator operates over semantic values. It does not allocate the runtime heap object that the value may later denote.

The runtime boundary is:

```text
source/static expression
    -> semantic static evaluation
    -> StaticValue
    -> semantic materialization descriptor
    -> runtime lowering/materialization
```

The source initializer is not executed again at runtime.

### 2.4 Static identity is not runtime equality

`staticEquivalent` is the compile-time identity relation. It is distinct from overloadable runtime `==`.

The implementation must preserve that separation even when a runtime type defines a broader equality relation.

### 2.5 Closed structural values form immutable semantic graphs

Tuples, records, packs, sequences, data products, and enum variants are immutable semantic structures. Recursive semantic entities are represented through stable semantic references; static-value storage must not create recursively expanded host structures that destroy canonical identity or termination.

---

## 3. Architectural invariants

The implementation must preserve these invariants.

| Invariant | Rule |
|---|---|
| **SV-SEMANTIC-NOT-RUNTIME** | A `StaticValueRef` never denotes a VM heap allocation or runtime `Value`. |
| **SV-ONE-VALUE-UNIVERSE** | Primitive, structural, data, variant, sequence, pack, and type-level static values share one canonical static-value universe. |
| **SV-NO-STATIC-TERMS-IN-TYPES** | The target `TypeStore` contains no value encodings such as `ConstInt` or algebraic `StaticData`; values live in `StaticValueStore`. |
| **SV-EXACT-BRIDGE** | A singleton type is `TypeData::Exact(StaticValueId)` in the type store paired with that value store. |
| **SV-PAIRED-LINEAGE** | A type store and the static-value store referenced by its `Exact` nodes and value generic arguments belong to one canonical lineage. |
| **SV-CANONICAL-REF** | Equality of store-local numeric IDs is meaningful only within the same canonical lineage. |
| **SV-APPEND-STABLE** | Extending a store never changes the meaning or identity of an existing canonical value. |
| **SV-STRUCTURAL-CANONICALITY** | Equal semantic static structures intern to one canonical node within a lineage. |
| **SV-NO-FOREIGN-CHILDREN** | A structural value cannot silently embed child refs from an unrelated static-value store. |
| **SV-TYPE-AUTHORITY** | The value store records semantic value structure; ordinary type identity remains owned by the paired `TypeStore` and semantic declaration products. |
| **SV-MATERIALIZE-ONCE-SEMANTICS** | Runtime materialization preserves the static semantic value; it does not reinterpret source syntax or rerun the initializer. |
| **SV-ARTIFACT-STABLE** | Artifact encoding is independent of process-local store IDs, allocation order, hash-map iteration, and raw arena IDs. |
| **SV-COLD-WARM-AGREEMENT** | Source-built, incrementally reused, and artifact-loaded static values have the same semantic identity and classification. |
| **SV-NO-DYNAMIC-RECOVERY** | `Dynamic`, unresolved inference, or recovery placeholders are never fabricated into a concrete static value. |

These invariants are implementation obligations, not new source-language semantics.

---

## 4. Current repository state

At the observed revision, the implementation is deliberately transitional.

### 4.1 Existing canonical value store

`telos-semantic/src/static_value/store.rs` already defines a store-qualified semantic value system:

```rust
pub struct StaticValueStoreId(...);
pub struct StaticValueId(pub u32);

pub struct StaticValueRef {
    store: StaticValueStoreId,
    value: StaticValueId,
}
```

and a canonical value enum approximately equivalent to:

```rust
pub enum StaticValueData {
    Unit,
    Bool(bool),
    Char(char),
    Int(StaticInt),
    Float(StaticFloat),
    String(StaticStringId),
    Symbol(StaticSymbolId),
    Type(TypeId),
    Tuple(StaticTupleId),
    Sequence(StaticSequenceId),
    Record(StaticRecordId),
    Data(StaticDataValueId),
    Variant(StaticVariantValueId),
    Pack(StaticPackId),
}
```

This is already the correct architectural direction. In particular:

- static data and enum values are real value nodes;
- strings and symbols are interned separately from their wrapper value nodes;
- structural values are stored through canonical side arenas;
- `StaticFloat` retains exact binary64 bits for representation-preserving materialization;
- `StaticValueRef` is store-qualified;
- the store is append-only and supports frozen artifact prefixes.

### 4.2 Existing paired type/value storage

`TypeStore` already owns a paired `StaticValueStore` and already has:

```rust
TypeData::Exact(StaticValueId)
StaticArgument::Value(StaticValueId)
```

This is the target bridge between types and values.

### 4.3 Remaining legacy type-store value encodings

The current `TypeStore` still contains transitional representations:

```rust
TypeData::ConstInt(...)
TypeData::StaticData(...)
StaticDomainData
AlgebraicStaticTerm
AlgebraicStaticConstructorData
StaticArgument::Term(...)
```

These are incompatible with the final TDR-0098 architecture when used as value encodings. Their presence is an implementation migration state, not the desired semantic model.

The target architecture removes value identity from these forms. A canonical integer generic argument is a static `Int` value; a static algebraic construction is a `StaticValueData::Data` or `Variant`; a singleton type is `Exact(value)`.

### 4.4 Frozen prefixes and lineage validation

The current store can retain a frozen immutable prefix loaded from artifacts and append new values on top of it. It also has structural prefix-validation support.

This mechanism should be retained and strengthened rather than replaced. It gives the compiler a natural model for:

```text
artifact-loaded canonical prefix
        +
current-query / current-project append-only extension
```

without changing IDs of imported values.

---

## 5. Target ownership model

The implementation has four distinct owners.

### 5.1 `StaticValueStore` owns semantic value identity

It owns:

- primitive static values;
- interned static strings and symbols;
- structural tuples and records;
- static homogeneous sequences;
- static `data` products;
- exact enum variants;
- packs;
- references to type-level static values.

It does **not** own:

- ordinary type formation;
- declaration identity;
- subtype semantics;
- runtime object allocation;
- static-call execution;
- source-expression identity.

### 5.2 `TypeStore` owns type identity and value references from types

It owns:

- `exact(v)`;
- applied types with static value arguments;
- classifier/kind identity;
- ordinary type normalization;
- type relations.

It references static values by the paired store's `StaticValueId`. It must not copy their semantic representation into type nodes.

### 5.3 The semantic checker owns construction authorization and typing

The checker decides:

- which constructor was selected;
- whether arguments satisfy the constructor;
- the exact specialized result type;
- sequence family and element type;
- variant/data payload mapping;
- whether a static construction is semantically valid.

The value store **validates and interns** that checked product. It must not redo source overload resolution or infer constructor meaning from spelling.

### 5.4 Runtime lowering owns physical materialization

`telos-core` or the runtime-facing materialization layer decides how a reduced semantic value becomes a runtime representation:

```text
immediate
shared immutable object
data object
enum singleton
frozen Array
immutable Vector
runtime type value
other canonical runtime form
```

Physical representation is not static semantic identity.

---

## 6. Store identity and canonical lineage

### 6.1 Store-qualified references

A raw `StaticValueId` is never globally meaningful.

Public APIs that can cross store boundaries should accept `StaticValueRef` or an equivalent store-qualified handle. A raw `StaticValueId` is acceptable only when the owning paired store is statically evident from the API.

This prevents accidental comparison of:

```text
store A, value 17
```

with:

```text
store B, value 17
```

as though those integers established semantic equality.

### 6.2 Canonical lineage

A store lineage is append-only.

Conceptually:

```text
V0
 |
 +-- V1 = V0 + new values
 |
 +-- V2 = V1 + new values
```

Existing indexes keep their meaning.

A clone used for snapshot/query branching may preserve the same lineage only while it preserves the complete canonical prefix. Two independently extended forks with the same nominal store identifier are not interchangeable unless their shared prefix is validated.

The existing `extends_canonical_prefix` concept is therefore architecturally important.

### 6.3 Cross-lineage import

Values from an independent store lineage cannot be adopted by copying the raw `StaticValueId`.

Import requires canonical relocation:

```text
source StaticValue graph
       +
source paired Type graph
       ↓
stable portable representation
       ↓
destination TypeStore + StaticValueStore
       ↓
relocated destination refs
```

Type-bearing static values make type/value relocation a coupled operation. The importer must not relocate the value graph while leaving embedded `TypeId`s referring to the source process.

### 6.4 No pair ID is required

The architecture does not require a separate `TypeValueStorePairId`.

The invariant is structural:

- a `TypeStore` owns one paired static-value store;
- `Exact` and value generic arguments refer only to that store;
- frozen artifact prefixes preserve the paired relationship;
- relocation rebuilds both graphs consistently.

If later implementation evidence shows that a pair identity is necessary for validation or diagnostics, adding one is an implementation refinement, not a language semantic change.

---

## 7. Canonical value representation

### 7.1 Primitive values

Primitive value nodes are direct canonical forms:

```text
Unit
Bool
Char
Int
Float
```

`Int` is arbitrary precision and must preserve exact mathematical value.

`Float` storage preserves the exact binary64 representation for materialization. Operations that need Telos semantic Float equivalence must use the dedicated semantic equality/hash rules rather than deriving language equality from `StaticFloat`'s representation-level `Eq`/`Hash`.

### 7.2 String and Symbol

String and Symbol contents are interned in the static-value store.

Required properties:

- UTF-8 contents are canonical;
- String and Symbol remain distinct value categories even for the same spelling;
- process-local symbol-table IDs are not semantic identity;
- artifact encoding uses contents or stable canonical references, never runtime intern IDs.

### 7.3 Type-level values

`StaticValueData::Type(TypeId)` represents a type-level semantic entity in the paired type store.

This includes any kind-correct type-level value admitted by the normative type system; the implementation must not incorrectly require every `Type(...)` payload to be a proper runtime type if the classifier is a higher `TypeForm<k>`.

Operations that specifically require a proper type must validate `kind == Type` at that API boundary.

A pack-representation node is not smuggled through `Type(...)`; first-class packs use the Pack representation.

### 7.4 Tuple

Tuple identity is ordered by element position.

```text
(a, b) != (b, a)
```

unless the elements themselves make the ordered sequences identical.

Tuple children must belong to the same canonical value lineage.

### 7.5 Record

Records use canonical `FieldKey` identity.

The interner must:

- reject duplicate keys after key reduction/canonicalization;
- preserve the normative distinction among String/Symbol/Int/Bool key domains;
- canonicalize field ordering according to the Record semantic contract;
- never treat source presentation order as identity when the language declares record-key order non-semantic.

A Record key computed statically must already have been reduced by the static evaluator before insertion.

### 7.6 Sequence

Static sequence storage represents the **checked family**, not merely a vector of elements.

At minimum it must retain enough information to distinguish:

```text
Array<T>
Vector<T, N>
```

because the language treats those as nominally distinct families even with equal contents.

For Vector:

- `N` must be a closed exact nonnegative static integer;
- `N` must equal the produced element count;
- symbolic extents do not produce a closed sequence value.

For static Array:

- the semantic value is frozen;
- runtime materialization yields the normative frozen constant-Array behavior rather than an ordinary mutable initializer rerun.

### 7.7 Data values

A static data value records:

```text
canonical data declaration / constructor identity
exact specialized result type
component identity -> child static value
```

Payload position alone is not sufficient where declaration components have canonical identities.

The store validates that the component set matches semantic declaration metadata. It does not infer the declaration from the apparent shape.

### 7.8 Variant values

A static enum/sum variant records:

```text
exact VariantId
exact specialized result type
variant field identity -> child static value
```

Variant payload validation is exact. Two variants with identical field shapes are not equivalent if their canonical variant identities differ.

### 7.9 Packs

First-class static Pack values remain distinct from type-store pack representations.

The static-value store owns:

- canonical pack backing;
- positional lane;
- labeled lane;
- whole/slice identity where the implementation needs efficient sharing.

A slice is a semantic view over canonical immutable backing, not a mutable runtime view.

---

## 8. Static equivalence and interning

### 8.1 Canonical refs as the fast path

Within one canonical store lineage:

```text
StaticValueRef equality
```

is the fast implementation path for static semantic identity because equal canonical values are interned.

That is an implementation consequence of canonicalization, not the language definition of `staticEquivalent`.

### 8.2 `staticEquivalent` remains semantic authority

The public semantic relation must continue to satisfy `type.static-value`.

This matters especially for values whose internal storage uses a representation finer than ordinary language equality.

For example, Float storage retains exact bits. The architecture must not infer the language's static-equivalence law merely from Rust-derived equality on the storage wrapper.

### 8.3 Hash-consing requirements

Interning must be deterministic with respect to semantic contents.

Hash-table insertion order may affect performance but must not affect:

- which values compare equivalent;
- artifact encoding;
- fingerprints;
- imported identities after relocation;
- result types.

Canonical artifact order is computed from stable semantic keys, not from the in-memory hash table.

---

## 9. Type/value bridge

### 9.1 `exact(v)`

The final singleton representation is:

```rust
TypeData::Exact(StaticValueId)
```

with the value id interpreted against the TypeStore's paired static-value store.

Formation requires that the value is a valid static value and that the resulting singleton is legal in the ordinary type algebra.

Examples:

```text
exact(3)
exact(#name)
exact(Direction::North)
```

### 9.2 Generic value arguments

Value-classified generic parameters use:

```rust
StaticArgument::Value(StaticValueId)
```

or the eventual equivalent.

Examples:

```telos
Vector<Float, 3>
Matrix<Layout::RowMajor>
```

The type store does not encode `3` as `TypeData::ConstInt(3)` in the target architecture.

### 9.3 Types as values

A type-level generic argument is still a static value, but the type algebra may use its direct `TypeId` where the parameter classifier is a `TypeForm<k>` and direct type identity is the canonical representation.

The implementation must preserve the semantic distinction between:

```text
a type argument T
```

and:

```text
a non-type static argument v
```

without reviving parallel static domains.

### 9.4 Membership

The canonical operation is conceptually:

```rust
static_value_in_type(value, ty) -> StaticMembership
```

It must use ordinary type hierarchy/relations plus value-specific structural knowledge.

Representative cases:

- `Int(3)` is a member of `Int`, and therefore of appropriate supertypes;
- a `Data` value is a member of its exact specialized data type;
- a `Variant` value is a member of its case and enclosing enum/data domain as specified;
- `v` is a member of `exact(w)` iff `staticEquivalent(v, w)`;
- a type value is a member of `TypeForm<k>` when its type-level classifier has kind `k`;
- class instance types have no static class-instance inhabitants;
- unresolved or dynamic knowledge does not become positive membership evidence.

P5 may reuse this relation as part of the general membership kernel; P2 must not create a contradictory private membership semantics.

---

## 10. Static construction

### 10.1 Checker authority

A static constructor operation enters the value store only after ordinary checking has selected:

```text
exact constructor target
exact result type
exact payload/component mapping
checked arguments
```

The checked product is authoritative.

The static evaluator may evaluate the argument expressions, but it must not:

- rerun overload selection;
- guess variant identity from a name;
- infer generic result specialization from payload values independently;
- reconstruct data component identity from source ordering.

### 10.2 Construction eligibility

Eligibility is owned by Static Evaluation and the static-callable architecture.

The value-store layer only accepts a completed request to intern a semantically valid static value.

### 10.3 Failure separation

Different failure classes should stay distinct:

```text
checking failure
    -> no valid constructor product

static-evaluation failure
    -> constructor not reached / argument not static / invalid static path

store validation failure
    -> compiler invariant violation or stale/inconsistent semantic metadata
```

A `StaticValueStoreError` such as `InvalidDataIdentity` is not a normal replacement for a source diagnostic the checker should have emitted earlier.

---

## 11. Constant materialization

### 11.1 Descriptor boundary

Materialization should consume a semantic descriptor derived from the reduced static value.

The descriptor must contain stable semantic facts, not source AST.

Conceptually:

```text
StaticValueRef
    ↓
MaterializationRecipe
    ↓
runtime constant / runtime object graph
```

### 11.2 No initializer replay

The runtime must never implement a constant by re-executing the source initializer.

This is critical for:

- determinism;
- source-free dependency use;
- side-effect exclusion;
- static/runtime agreement;
- incremental correctness.

### 11.3 Structural graph sharing

Materialization may share runtime immutable subobjects where legal, but it must not expose static-store identity as runtime object identity.

Two equal static values may materialize according to any representation permitted by the runtime specification, provided observable language semantics are preserved.

### 11.4 Data and variants

Static `data` values materialize as ordinary immutable data instances.

Nullary variants may use canonical runtime singleton forms where already specified by the VM/data model.

Nested static graphs must remain reachable under GC after materialization.

### 11.5 Sequences

Static Vector materializes as immutable Vector.

Static Array materializes according to the frozen constant-Array contract. It must not become a normal mutable array merely because runtime `Array<T>` ordinarily supports element replacement.

### 11.6 Type values

A static type value materializes through the runtime type-value architecture, not through a bespoke static-value object.

The paired TypeStore remains semantic authority for the type being reified.

---

## 12. Artifact persistence

### 12.1 Portable value graph

A compiler artifact may persist static values needed by:

- exported constants;
- static bodies;
- type arguments;
- exact types;
- semantic-world products;
- materialization recipes.

The portable encoding must not contain:

```text
StaticValueStoreId
raw StaticValueId from another artifact without relocation context
raw TypeId
runtime ObjRef / Value
process symbol IDs
query IDs
AST IDs
```

### 12.2 Coupled type/value relocation

Because static values may refer to `TypeId`, and types may refer to `StaticValueId`, artifact import must treat the two graphs as a mutually referential semantic unit.

A valid loader either:

1. reconstructs both graphs under deterministic artifact-local ordinals and relocates them together; or
2. uses a validated staged load that guarantees every cross-reference is resolved before publication.

Partial publication is forbidden.

### 12.3 Frozen prefixes

Artifact-loaded stores should become immutable canonical prefixes when possible.

A current compilation may append to them without mutating the imported prefix. This supports:

- stable imported IDs within the local lineage;
- cheap snapshot cloning;
- incremental reuse;
- efficient equality by canonical index.

### 12.4 Referential integrity

Loaders must validate:

- all child static-value refs;
- all embedded type refs;
- data declaration/component identity;
- variant identity and field layout;
- sequence family/result type/extent;
- pack backing and slice ranges;
- exact-type references back into the value graph.

Malformed artifacts fail closed.

---

## 13. Incremental and query architecture

### 13.1 Query products use semantic refs

Incremental query keys and results should use canonical semantic references/fingerprints, not source positions.

A source movement that preserves the value must not create a different static value merely because its AST identity changed.

### 13.2 Dependency tracking

A static value computation records dependencies on semantic inputs that can change the value:

```text
referenced constants
selected declarations/constructors
type identities
static callable execution identities
specialization/evidence where relevant
```

Source-only provenance belongs to diagnostics, not semantic cache identity.

### 13.3 Cold/warm parity

For the same certified program:

```text
cold source build
warm incremental build
artifact-backed build
```

must produce equivalent static values, ordinary result types, exact types, and materialization recipes.

A cache hit is never permission to reuse a value whose semantic dependencies changed.

---

## 14. Legacy retirement program

The target architecture requires explicit retirement of old value-in-type representations.

### 14.1 Remove `TypeData::ConstInt`

Migrate producers to:

```text
StaticValueData::Int
StaticArgument::Value
TypeData::Exact
```

depending on semantic use.

No code should reconstruct integer value semantics by inspecting a fake type node after migration.

### 14.2 Remove `TypeData::StaticData`

Migrate algebraic static terms to:

```text
StaticValueData::Data
StaticValueData::Variant
```

with exact specialized ordinary result types.

### 14.3 Remove static-domain arenas used only for retired value identity

Retire the old `StaticDomainData` / static-constructor machinery where it exists solely to support `type data` and value-as-type representation.

Do not remove genuinely required kind/classifier machinery merely because it historically shared names with static domains; each use must be classified before deletion.

### 14.4 Retire `StaticArgument::Term` where it carries retired static values

Kinded type terms and non-type static values must have distinct canonical representations.

Migration must preserve artifact compatibility only for explicitly supported old schemas. Readers must not silently reinterpret obsolete static-term payloads as current values without a schema-defined conversion.

### 14.5 Delete dead compatibility paths

After the last reader/migration boundary is retired, remove:

- old static-domain interning;
- old static constructor identities;
- conversion helpers that manufacture fake type terms;
- diagnostics referring to `type data` as a live feature;
- tests asserting obsolete representations.

---

## 15. Diagnostics and failure policy

This architecture does not invent a new diagnostics namespace. It implements diagnostics already owned by language specifications and P2.

Relevant user-facing failures include:

- `static.non-static-construction`;
- `data.retired-type-data`;
- invalid generic value arguments;
- impossible or mismatched static sequence extents;
- static formation cycles;
- failed static constant reduction.

Internal store errors should normally be converted to compiler-internal or artifact-validation failures when they indicate that a checked semantic product was inconsistent.

The implementation must not relabel:

```text
Unknown
Blocked
BudgetExceeded
Cancelled
InternalFailure
```

as ordinary “not a static value” type errors when the underlying analysis never established that conclusion.

---

## 16. Performance architecture

### 16.1 Canonical side arenas

Keep large or repeated structures out of the main `StaticValueData` enum by interning them into dedicated arenas.

This preserves compact value nodes and enables cheap structural sharing.

### 16.2 Append-only persistent storage

The current persistent-vector / frozen-prefix model is appropriate for semantic snapshots.

Do not replace it with mutable global tables that make query rollback, snapshot isolation, or artifact prefix validation ambiguous.

### 16.3 Fast equality

Within a validated lineage:

```text
StaticValueRef equality
```

should normally be O(1).

Cross-lineage comparison is a relocation/canonicalization concern, not a hot-path requirement.

### 16.4 Semantic-shape accounting

The static evaluator owns the resource policy. Static-value construction and inspection provide the deterministic shape information used by its semantic byte meter:

- integer bit or limb size;
- string and symbol byte lengths;
- immediate structural entries and child references;
- sequence and pack lengths;
- direct record-key and pack-label payloads.

Charges use fixed semantic-size units and ignore Rust layout and allocator overhead. The model accounts for a value and its immediate shape rather than recursively walking its child graph. That keeps charges independent of allocation behavior and avoids recounting canonical children for each parent.

Some shape measurements require visiting direct keys or labels. Charge the scan's fuel before measuring them and keep the scan cancellable. Do not use host allocation counts, object sizes, or elapsed time as semantic budget inputs.

### 16.5 Implementation status

The current working tree has shallow shape-cost helpers and charges at selected structure-construction and existing-value paths. Coverage of every StaticValue creation path is still unverified, and the semantic-byte model has not passed all implementation gates. The fixed logical units define an evaluation policy; they do not measure actual memory consumption.

---

## 17. Required verification

Implementation is not complete until the following categories are covered.

### 17.1 Primitive identity

Verify:

- large Int canonicalization;
- signed zero Float retention;
- NaN representation handling according to the adopted static-equivalence law;
- UTF-8 String;
- Symbol/String distinction;
- Type values of different kinds.

### 17.2 Structural interning

Verify:

- tuple order;
- canonical record key ordering;
- duplicate Record key rejection;
- nested structural DAG sharing;
- pack slices;
- no foreign child refs.

### 17.3 Data and variant identity

Verify:

- exact specialized result type;
- canonical component/field identity;
- generic data arguments;
- wrong payload rejection;
- distinct variants with equal payload shape remain distinct.

### 17.4 Sequence identity

Verify:

- static default Vector;
- contextual Array;
- exact Vector extent;
- symbolic extent remains unreduced;
- extent mismatch fails;
- runtime materialization preserves selected family.

### 17.5 Type/value bridge

Verify:

- `exact(v)` membership;
- `Vector<Float, 3>` value argument identity;
- `Matrix<Layout::RowMajor>` ordinary data value argument;
- artifact round trip of types that refer to static values;
- artifact round trip of static values that refer to types.

### 17.6 Materialization and GC

Verify:

- nested data values materialize;
- enum singletons retain canonical behavior;
- nested references survive GC;
- exact runtime generic type is retained;
- initializer is not rerun.

### 17.7 Cold/warm/artifact parity

Run the same semantic probes from:

```text
fresh source
warm incremental state
artifact-loaded provider
source-free dependency
```

and compare canonical semantic results.

---

## 18. Migration sequencing

Recommended implementation sequencing for the value architecture:

```text
SV1  inventory all remaining producers/consumers of ConstInt/StaticData/static domains
SV2  make StaticValueStore the sole producer of non-type static value identity
SV3  migrate generic value arguments to StaticArgument::Value
SV4  migrate singleton types to Exact(value)
SV5  migrate data/variant construction and membership
SV6  migrate artifact type/value graph codecs together
SV7  complete materialization descriptors and runtime readers
SV8  delete retired static-term/static-domain value machinery
SV9  run cold/warm/source-free agreement gates
```

Each landing that changes an encoded representation follows the repository's schema-version policy and regenerates committed artifacts where required.

---

## 19. Ownership boundary with static callables

This document deliberately does not define executable callable semantics.

The boundary is:

```text
static-callable architecture
    evaluates program
        ↓
Reduced(StaticValueRef)
        ↓
this architecture owns identity, typing bridge, persistence, materialization
```

Conversely, when a static callable constructs a data value, tuple, record, sequence, or pack, it must use the canonical constructors/interners defined here rather than inventing evaluator-local value representations.

Evaluator-local closures, frames, residuals, and control-flow state are **not** static values and must never be inserted into `StaticValueStore`.

---

## 20. Deferred and separately owned topics

The following are not settled by this document:

- authored `const` trait requirements;
- arbitrary runtime object identity at compile time;
- automatic promotion of runtime `let` bindings into static values;
- unrestricted closure values as static values;
- the public surface syntax of `exact(v)`;
- runtime type-value physical representation;
- final Float `staticEquivalent` law if the normative type registry still marks it deferred;
- deterministic transcendental Float kernels;
- static callable IR and evaluator frame layout;
- numeric suffix literals.

Those topics require their owning specifications/architecture documents.

---

## 21. Completion criteria

The static-value architecture is implemented when all of the following are true:

1. no live semantic path needs `TypeData::ConstInt` or `TypeData::StaticData` to represent a value;
2. ordinary data/variant values are the only algebraic static-value representation;
3. value generic arguments use canonical static values;
4. singleton types use `Exact(value)`;
5. the TypeStore/static-value-store pairing is validated across cloning and artifact import;
6. structural static values are canonical and store-qualified;
7. static values round-trip through compiler artifacts without process-local identity;
8. nested values materialize without rerunning source initializers;
9. materialized values retain exact ordinary runtime type metadata and survive GC;
10. cold, warm, and source-free builds agree on static value identity and result typing.

At that point, `StaticValueStore` is the single semantic value substrate shared by type-level value arguments, `const` evaluation, static data, structural static computation, and artifact-backed static execution.
