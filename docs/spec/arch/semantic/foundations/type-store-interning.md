# Canonical type storage, interning and identity preservation

Status: **current implementation, source-verified and focused-test-qualified**. Baseline `50f88bba8`
(`feat/stable-tuples-closure`), reviewed 2026-12-15. See qualification for
executed regression witnesses and remaining limits.

This document extends [semantic identity](semantic-identity.md). It describes
the storage and representation contracts of the semantic type engine, not
language-level type equivalence, subtype checking or query publication.

## 1. Architectural purpose

The type store supplies compact canonical coordinates for structural type-level
forms and their supporting arenas. Checking, substitution, relation reduction,
snapshot publication and artifact reconstruction all consume those coordinates.
The store must allow newly discovered forms to be appended without changing
the meaning of existing coordinates retained by older products.

Three distinct operations must not be conflated:

| Operation | Responsibility |
|---|---|
| Formation | Establish admissibility of operands and the result kind; apply representation laws |
| Interning | Reuse or allocate a structural representation within the store |
| Semantic reasoning | Prove equivalence, subtyping, inhabitation or other contextual facts |

A successful intern operation establishes a canonical representation for its
key, not a proof that arbitrary supplied operands are admissible, or that
distinct canonical representations denote distinct sets of runtime values.
The language and relation layers own those stronger judgments.

## 2. Storage model and ownership

The implementation owner is [types/store.rs](../../../../../telos-semantic/src/types/store.rs).
A TypeStore owns a TypeStoreId, an optional shared immutable prefix, live
persistent arenas, reverse interning indices, a lambda arena, a paired static
value store and derived caches.

| Arena | Stored record | Coordinate |
|---|---|---|
| Types | TypeData | TypeId |
| Type kinds | KindId, aligned with type records | TypeId |
| Kinds | KindData | KindId |
| Parameters | TypeParameterData | TypeParameterId |
| Record rows | RecordRowData | RecordRowId |
| Surface rows | SurfaceRowData | SurfaceRowId |
| Families | FamilyType | FamilyTypeId |
| Variants | VariantId | VariantTypeId |
| Static domains | StaticDomainData | StaticDomainId |
| Static constructors | AlgebraicStaticConstructorData | AlgebraicStaticConstructorId |
| Lambda bodies | ScopedTypeData | ScopedTypeId |
| Lambdas | TypeLambdaData | TypeLambdaId |

TypeData contains references to other arenas rather than recursively embedding
every referenced representation. E.g. Record holds a RecordRowId, Family a
FamilyTypeId, Parameter a TypeParameterId, Exact a paired StaticValueId.
The meaning of such a node depends on the owning store and referenced records,
not just its Rust enum discriminant and scalar payload.

The live arenas use `im::Vector`; their reverse indices use
PersistentHashMapOverlay, described below. The frozen prefix uses boxed slices
and sorted coordinate indices. The two representations expose one logical
coordinate space **per arena**, not a single shared index space for all arenas.

## 3. Type interning: representation and kind

The complete type key is:

```rust
struct TypeInternKey {
    data: TypeData,
    kind: KindId,
}
```

Kind is an identity component, not merely a side annotation. In a retained
store, a nominal declaration can have a different constructor kind in a later
revision without overwriting the original type's kind. A type coordinate
therefore identifies both its stored representation and its assigned kind.

TypeInternKeyRef and TypeInternLookup implement borrowed hashing/equality
against the same (data, kind) pair. A lookup need not clone an allocating
TypeData payload just to query the live index. The owned key is constructed
on insertion. The frozen index instead compares the data and kind at each
indexed coordinate, using structural ordering.

### 3.1 Interning algorithm

TypeStore::intern_with_kind performs these steps:

1. Normalize a ConstInt payload using StaticInt::normalized; other payloads
   are passed through.
2. Probe the frozen type interner, if present.
3. Probe the live reverse index with a borrowed key.
4. On a miss, allocate TypeId(frozen type count + live type count).
5. Append TypeData and KindId to the aligned live arenas and insert the key
   into the live index.

```text
                  (TypeData, KindId)
                           |
                  frozen sorted index
                     | hit       | miss
                     v           v
                    ID      live hash index
                             | hit     | miss
                             v         v
                            ID    append data + kind
                                  insert key -> new ID
```

The count/offset calculation is arena-specific. An existing coordinate's
type record and kind are not rewritten by ordinary interning. The alignment
of the two vectors is checked by a debug assertion. Low-level callers must
supply established operands and a consistent kind: this API is not a general
type validator, and its compact u32 allocation is not a universal resource
budget. Artifact import and checked formation impose their own constraints.

TypeStore::find_interned_type is the non-mutating counterpart for an already
canonical key. It does not normalize ConstInt itself; callers must provide the
canonical representation. This makes it useful for immutable snapshot
projection, where synthesizing a missing type would change the published store.

### 3.2 Canonical IDs versus semantic equivalence

Within an established compatible store state, equal type keys reuse the same
coordinate. Different keys can denote semantically related or equivalent
forms. For example, a subtype may be absorbed by its supertype in a
hierarchy-aware normalization, yet the store can represent their structural
intersection without deciding that relation.

Numerical ordering is used for local deterministic set normalization, not
semantic specificity and not cross-process portable ordering.

## 4. Bootstrap and kinded representations

TypeStore::new allocates a fresh identity and initializes an empty live store,
then creates the built-in kind coordinates in their required order:

| Kind coordinate | Meaning |
|---|---|
| 0 | Type |
| 1 | row of Type |
| 2 | positional type-pack lane |
| 3 | labeled type-pack lane |
| 4 | complete type-pack lane |
| 5 | selector row |

The Type classifier is TypeForm(KindId::TYPE) at TypeId(0). The store also
interns the ConstInt static domain and the Never, Unit and Any forms and caches
their coordinates. Consumers should use the corresponding accessors rather
than infer arbitrary allocation positions from initialization order.

Kinds themselves are interned by KindData. KindId and TypeId belong to
different arenas. A TypeId can name a higher-kinded constructor, kinded pack
or static term rather than a proper type. ProperTypeId expresses an established
kind-Type invariant (see [semantic identity](semantic-identity.md)); public raw
construction does not enforce it.

Record rows are represented by RecordRowId, not a TypeData::Parameter of
record-row kind. The parameter_form entry point explicitly rejects that case.
A proper record type wraps a row coordinate; the row operand travels in
heterogeneous application as StaticArgument::RecordRow.

### 4.1 Application and partial application

TypeStore::apply_static_form delegates through the active lambda arena.
No arguments returns the origin. Lambda origins beta-reduce, yielding a
canonical form or a residual lambda with an appropriate result/arrow kind.
Other origins use classifier fitting to compute a residual kind; failure
produces TypeApplicationError. An existing Applied node is flattened by
combining its previous arguments with the supplied arguments before interning
under the residual kind. The type-only apply_type_form adapter wraps each
operand as StaticArgument::Term.

The store's representation for a value-classified application result currently
uses kind Type in this path; do not interpret this as a general proof that
static values themselves are proper runtime types. Full classifier fitting,
lambda reduction and dependent substitution belong to separate mechanisms.

## 5. Formation and representation normalization

The interner does not recursively canonicalize every possible TypeData payload.
Formation APIs are responsible for establishing the representation laws of
their respective forms.

| Form | Formation behavior |
|---|---|
| Union | Flatten nested unions; sort and deduplicate coordinates; Any absorbs; remove Never when other members exist; empty -> Never |
| Intersection | Flatten, sort and deduplicate; Never absorbs; remove Any; empty -> Any |
| Either set form | Single remaining member -> that member |
| Nominal | Same declaration and kind share the key; Any proper form has a special accessor mapping |
| Tuple | Checked lane/label/kind formation; typed Never tails close; empty closed shape -> Unit |
| Packs | Preserve ordered positional/labeled contributions and lane kinds; formation owns validation |
| Record row | Checked fields/tail and duplicate handling through RecordRowData |
| Structural family | Validate callable members, sort by operation, deduplicate equal entries, reject conflicting operation shapes |
| Lambda | Intern alpha-normalized scoped representation including parameter kinds and modes |

Union and intersection require proper members (debug assertions at these
entry points). Neither makes arbitrary hierarchy or disjointness decisions.
Hierarchy-aware absorption belongs to relation authority. A raw
intern_with_kind call can bypass the shape normalization of these constructors.

For example, if A and B are proper types in the same store:

```text
union(B, A, A, Never) == union(A, B)
intersection(A, Any) == A
intersection(A, Never) == Never
```

These are representation-level equalities produced by the formation APIs.
They do not imply a complete normal form modulo every language type law.

### 5.1 Checked tuple example

try_open_tuple validates encoded arity, index availability, proper element
kinds, unique labels and positional-before-labeled order. It separately
validates and normalizes the two anonymous remainders. A typed Never remainder
becomes absent, and an empty closed shape becomes the canonical Unit node.
Only then does it intern a Tuple representation. Existing convenience methods
must be interpreted according to their own preconditions, not as replacements
for the checked entry point.

This is an example of the boundary between formation and storage. Full tuple
calculus, symbolic lanes and exact static-key lookup are not specified here.

## 6. Generic binder identity and historical selection

The logical binder slot (TypeParameterOwner, index) is distinct from its
interned meaning. TypeStore maintains three relevant structures:

| Structure | Purpose |
|---|---|
| type_parameters | immutable semantic versions, with live provenance refresh |
| parameter_to_id | current owner/index selection |
| parameter_history_to_id | semantic-key lookup of previously interned versions |

The semantic key includes owner, index, name, kind, optional value classifier,
variance and source binder mode. Source span is excluded. The borrowed live
lookup, owned key, and frozen sorted history comparison must agree on all
these fields.

intern_type_parameter updates the declaration variance mapping for
declaration-owned binders, reads the current selection, then tries:

- Current binder if its meaning matches.
- Frozen historical semantic key.
- Live historical semantic key.
- Append a new version only when no matching meaning exists.

A selected historical version becomes the current owner/index selection.
Existing TypeData::Parameter nodes continue referring to their original binder
IDs, so their kinded representation is not rewritten when the logical slot
changes. Returning to an earlier complete meaning can reselect its earlier
ID instead of manufacturing an equivalent binder.

```text
logical slot (Owner, 0)
        | current
        v
      P1 ------------------+
      P0 (historical)       |
        ^                  |
        +-- restore meaning
```

This is necessary when a resumed session first re-derives a bootstrap binder
then elaborates the final binder: retained products may still reference the
original final identity.

### 6.1 Provenance and frozen history

On a matching **live** binder, the source attachment is refreshed through the
persistent vector. Retained clones keep their previous provenance. A matching
frozen binder is not rewritten, even if new source metadata is supplied.
Selecting a frozen historical version may still update the live current-slot
index. This is a real implementation distinction; do not promise uniform
provenance refresh for all storage modes.

find_type_parameter_id probes live current selection before the frozen
selection. parameter_bindings suppresses shadowed frozen slots. Historical
lookup is separate and does not determine currentness by itself.

### 6.2 Variance and relation context

The current declaration/index variance map is separate from historical
binder data. get_parameter_variance gives the live override precedence.
set_parameter_variance increments variance_epoch (wrapping arithmetic).
The reconciliation routes declaration-binder interning through that setter
when the effective variance changes, including initial binding and historical
reselection. Reinterning an identical variance does not advance the epoch
through this path. Explicit setter calls still advance it unconditionally.
The epoch is not a universal counter of all store mutations.

Relation cache keys in checker/context.rs use the store identity, variance
epoch, hierarchy generation and exact lexical assumption token (see
[relation outcomes](relation-outcomes.md)). A changed effective
variance must not retain the same epoch within a checking context. The
declaration_binder_variance_changes_advance_relation_authority witness checks
changed and unchanged interning and reselection. Complete relation-cache
authority (including context lifetimes and proof identity) remains a separate
mechanism.

parameter_variance_bindings now enumerates effective bindings: the frozen
iteration suppresses keys shadowed by the live map. The earlier implementation
enumerated both layers. Export collected those entries into a BTreeMap, so
later live entries won; extends_canonical_prefix, however, compared each
supplied prefix binding to the receiver's effective lookup and could reject
a store against itself after a frozen variance override. Effective enumeration
aligns both consumers. The extended frozen binder artifact witness checks
one effective binding, reflexivity and compatible clone acceptance, and
rejection of an original prefix after a variance change.

## 7. Frozen prefixes and mutable overlays

FrozenTypeStorePrefix contains dense immutable arenas, sorted reverse indices,
current parameter selections, historical parameter index, variance map,
lambda prefix, built-in coordinates and paired values. It is shared via Arc.

TypeStore::from_frozen adopts prefix.id, initializes empty live arenas and
indices, binds a lambda arena to the frozen lambda prefix and clones paired
values. It starts with an empty derived dependency cache and variance epoch
zero. It is a constructor for an established prefix, not a validator of
arbitrary caller-constructed arrays.

For each arena with prefix length P and live suffix length L:

```text
logical coordinate i:
    i < P     -> frozen[i]
    P <= i    -> live[i - P] (if present)
new coordinate on miss = P + L
```

The prefix is never copied into live reverse hash maps by from_frozen.
Its reverse indices are arrays of IDs sorted by the corresponding record keys;
the storage array remains in coordinate order. Thus sorting the lookup index
does not renumber the payloads.

### 7.1 Lazy reverse indices

[PersistentHashMapOverlay](../../../../../telos-semantic/src/types/overlay.rs)
wraps Option<im::HashMap>. Default is None; read probes and iteration of an
empty map allocate no map root. The first insertion materializes the persistent
map. Clones of populated maps share persistent backing, with local mutations
copying affected structure as needed.

Lookup precedence is not uniform across all arena families. Type interning
probes frozen first; kind and lambda scoped interning probe live first.
Structural interning is expected not to duplicate an already canonical key
across prefix and suffix. Current binder and variance mappings intentionally
allow live overrides and therefore require live-first lookup.

The lazy map is a storage primitive, not an artifact owner validator, nor does
it decide whether two records are semantically interchangeable.

## 8. Persistent cloning, forks and retained snapshots

There are four important construction paths:

| Operation | Store ID | Existing coordinates | Local storage |
|---|---|---|---|
| new | fresh | bootstrap only | empty then initialized |
| from_frozen | prefix ID | frozen coordinates preserved | empty overlays |
| clone | retained | preserved | persistent backing shared |
| fork_from_baseline | fresh | source coordinates preserved | clone-backed independent extension |

A clone is useful to stage a candidate revision while retaining an immutable
published state. It keeps the namespace coordinate; the surrounding session
must not expose conflicting speculative extensions as one committed lineage.
A fork explicitly establishes a fresh type-store identity even when it
inherits identical numeric coordinates. Subsequent allocations can diverge.

```text
committed store S:       [ shared prefix / live root ]
                             /              \\
candidate clone S:       shared + X     retained snapshot S
independent fork S2:     shared + Y     (fresh store coordinate)
```

TypeStore derives Clone. Persistent vectors and persistent reverse maps share
backing; Arc shares the artifact prefix. This is not a proof that *every*
field clones in constant time: free_type_deps_cache is a standard HashMap,
and the paired static-value store has its own clone behavior. No timing or
allocation reduction claim is made here without measurement.

The existing persistent-root test checks actual shared backing for the type
vector, type interner and lambda arena, and verifies local provenance refresh
and append isolation. Ordinary workspace revisions retain type-store identity
and previously interned denotations in the tested lifecycle. Old snapshots
may lack coordinates allocated later.

## 9. Lambda and paired value arenas

[TypeLambdaArena](../../../../../telos-semantic/src/types/type_lambda.rs)
has its own frozen scoped/lambda arrays and live persistent overlays.
ScopedTypeId is local to that arena. intern_lambda_with_modes aligns parameter
kind and mode arrays; TypeLambdaData includes parameter kinds, modes, scoped
body and result kind. Provenance is stored separately and appended on a miss,
not used as the interning key. The wrapper TypeData::Lambda has its own type
key including kind. Lambda-prefix compatibility compares scoped and lambda
records, not provenance.

The paired [static value store](../../../../../telos-semantic/src/static_value/store.rs)
owns values referenced by TypeData::Exact and StaticArgument::Value. A value
coordinate cannot be copied from an unrelated value store without relocation.
TypeStore::paired_value checks a same-lineage reference by lookup, or imports
the value from its source store into the paired store. value_argument and
exact use this boundary. This is distinct from the type arena; type-store
prefix compatibility does not alone validate paired values.

validate_paired_values checks type/value references at the reconstruction
boundary. Static-value graph validation, evaluation, resource accounting and
full value relocation are separate mechanisms.

## 10. Derived summaries and read-only consumers

free_type_deps_cache is a derived store-local map from TypeId to FreeTypeDeps.
Its result is Closed, Params (sorted/deduplicated parameter coordinates where
computed), or Unknown. Unknown is conservative: it is not evidence of a
closed form. [Substitution](../../../../../telos-semantic/src/types/substitution.rs)
uses Closed or a disjoint parameter summary to avoid rebuilding a type; Unknown
falls through to the ordinary substitution algorithm. The cache is not a
portable type identity index or a substitute for proof of semantic currentness.

get and kind_of use arena indexing and require valid local coordinates.
try_get checks availability but cannot detect a foreign coordinate with the
same number. Immutable projection should use find_interned_type and
find_parameter_form when it needs a previously interned representation rather
than allocate into a published snapshot.

## 11. Reader binding and canonical prefix compatibility

TypeStore::extends_canonical_prefix is an asymmetric reader-binding check.
The receiver must have at least the prefix's arena counts and matching
records at every compared index. It compares:

| Checked region | Contract |
|---|---|
| Types and type kinds | same stored form and associated kind |
| Kinds | same kind records |
| Parameters | full TypeParameterData equality, including source provenance |
| Rows, surfaces, families | same record at each coordinate |
| Variants, static domains and constructors | same owner/structural records |
| Lambda arena | equal prefix scoped and lambda records |
| Variance bindings | each supplied prefix binding matches receiver effective lookup |

This check does not require equal TypeStoreId. A compatible extension of a
finalized prefix can pass while the converse fails. It is not merely a
length check, nor a complete comparison of every mutable field or a test of
current binder selection maps. It does not independently compare paired
static values.

[CanonicalSemanticQueryImage::reader](../../../../../telos-semantic/src/canonical_image.rs)
requires exact semantic world identity, then pointer equality or a compatible
type prefix, then pointer equality or compatible static-value prefix. These
are distinct checks. Passing them establishes the reader's arena binding,
not that arbitrary live query results are current.

This check can be expensive; it is not intended as a hot-path replacement
for query or relation validation.

## 12. Artifact reconstruction

[types/artifact.rs](../../../../../telos-semantic/src/types/artifact.rs) owns
the type graph wire/native conversion. The frozen reconstruction path decodes
and checks graph records under the allocation budget, then constructs sorted
reverse index arrays over relocated native coordinates. Current parameter
selection is checked for duplicate slots and missing selections; historical
ordering uses the semantic key plus ID tie-breaker. Variance overrides are
sorted and checked for duplicate keys.

It allocates a fresh TypeStoreId for FrozenTypeStorePrefix, attaches the
decoded paired values, uses from_frozen, validates paired values and scoped
roots, then constructs TypeRelocation. The relocation records destination
store identity and the maps for types, kinds, parameters, rows, families,
variants, domains, constructors, scoped nodes, lambdas and values. See the
actual relocation struct for its complete field set.

Wire IDs are not native store IDs. Neither freezing nor deterministic
numbering authorizes reuse of a raw source TypeId in the destination.
Portable identities and owner validation are described in
[semantic identity](semantic-identity.md). Artifact graph completeness,
referential validation and resource budgets belong to artifact architecture.

## 13. Invariants and source ownership

These labels are local documentation anchors, not new diagnostic codes.

| Invariant | Contract |
|---|---|
| SEM-STORE-KEY | A type interning key is (TypeData, KindId). |
| SEM-STORE-FORMATION | Checked formation and contextual semantic proof are not raw interning. |
| SEM-STORE-ALIGNMENT | Type records and kind assignments share coordinate alignment. |
| SEM-STORE-APPEND | Ordinary interning preserves previously allocated type meaning. |
| SEM-STORE-OFFSET | Each arena appends after its own frozen prefix. |
| SEM-STORE-OVERLAY | Structural lookup reuses existing keys; current-slot maps may shadow. |
| SEM-STORE-BINDER-HISTORY | Binder semantic versions are distinct from current selection. |
| SEM-STORE-PROVENANCE | Live provenance refresh does not change binder key; frozen records remain immutable. |
| SEM-STORE-VARIANCE | Effective variance enumeration agrees with lookup; changed binder variance advances its epoch. |
| SEM-STORE-FORK | Clone retains namespace; baseline fork assigns fresh store identity. |
| SEM-STORE-PAIRED | Exact/value coordinates resolve through the paired static-value authority. |
| SEM-STORE-SUMMARY | Unknown dependency summary cannot justify substitution elision. |
| SEM-STORE-READER | Prefix compatibility is directional and separate from query currentness. |
| SEM-STORE-RELOCATION | Portable graph coordinates require destination reconstruction. |

| Source | Principal entry points |
|---|---|
| [store.rs](../../../../../telos-semantic/src/types/store.rs) | TypeData, TypeStore, FrozenTypeStorePrefix, TypeInternKey, intern_with_kind |
| [overlay.rs](../../../../../telos-semantic/src/types/overlay.rs) | PersistentHashMapOverlay |
| [parameter.rs](../../../../../telos-semantic/src/types/parameter.rs) | TypeParameterOwner, TypeParameterData |
| [type_lambda.rs](../../../../../telos-semantic/src/types/type_lambda.rs) | TypeLambdaArena, FrozenTypeLambdaPrefix |
| [row.rs](../../../../../telos-semantic/src/types/row.rs) | record and surface row representations |
| [artifact.rs](../../../../../telos-semantic/src/types/artifact.rs) | graph import, frozen reconstruction, TypeRelocation |
| [substitution.rs](../../../../../telos-semantic/src/types/substitution.rs) | free dependency summary consumer |
| [canonical_image.rs](../../../../../telos-semantic/src/canonical_image.rs) | CanonicalSemanticQueryImage::reader |
| [session.rs](../../../../../telos-semantic/src/session.rs) | workspace store lifecycle |
| [static value store](../../../../../telos-semantic/src/static_value/store.rs) | paired value authority |

## 14. Regression witnesses

Existing source witnesses include:

| Source | Test |
|---|---|
| types/store.rs | nominal_interning_is_canonical |
| types/store.rs | union_normalization_flattens_deduplicates_and_sorts |
| types/store.rs | empty_tuple_normalizes_to_unit |
| types/store.rs | open_kinded_lane_bottom_tail_normalizes_closed |
| types/store.rs | reinterning_a_historical_parameter_meaning_reselects_its_binder |
| types/store.rs | persistent_root_clone_shares_type_store_and_refreshes_provenance_locally |
| types/store.rs | type_parameter_value_classifier_participates_in_semantic_identity |
| types/store.rs | declaration_binder_variance_changes_advance_relation_authority (new) |
| types/artifact.rs | type_graph_import_rejects_duplicate_relocated_type_identity |
| types/artifact.rs | parameter_value_classifiers_survive_type_graph_round_trip |
| types/artifact.rs | frozen_parameter_selections_reexport_and_retire_by_reachability |
| types/artifact.rs | frozen_family_roots_survive_reexport_and_overlay_extension |
| types/artifact.rs | intersection_round_trip_is_relocation_stable_and_rejects_noncanonical_wire_forms |
| canonical_image.rs | type_store_and_static_value_store_prefix_and_fork_invariants |
| [incremental revisions](../../../../../telos-semantic/tests/semantic/incremental/type_store_revisions.rs) | retained_old_snapshot_preserves_type_denotation_after_later_revisions |
| Same | generic_parameter_semantic_edits_version_ids_and_preserve_old_denotations |
| Same | aggregate_where_kind_edit_reselects_historical_parameter_and_nominal_identity |

### Initial qualification receipt — 2026-12-15

Twelve focused library witnesses were executed against the existing debug
executable `target/debug/deps/telos_semantic-e71e97d55eec2a77` with
`RUST_MIN_STACK=33554432`. All twelve passed: the seven store tests and five
artifact tests named in the table above. The prefix/fork witness and the
listed revision witnesses have earlier executable receipts in
[semantic identity](semantic-identity.md); they were not rerun in this slice.

These binaries predate this documentation patch and may predate concurrent
implementation changes. No fresh build or Rustdoc generation was attempted:
approximately 2 GiB remained free at inspection, and this is a shared
worktree with ongoing implementation. No release build was run.

The Rust source diffs were checked to contain documentation changes only,
and relative Markdown links and whitespace were validated. Final fresh-build
qualification should rerun focused tests with the repository's stack setting
and generate private-item Rustdoc with broken intra-doc links denied.

```sh
cargo test -p telos-semantic --lib types::store::tests
cargo test -p telos-semantic --lib frozen_parameter_selections_reexport_and_retire_by_reachability
cargo test -p telos-semantic --lib frozen_family_roots_survive_reexport_and_overlay_extension
RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -p telos-semantic --no-deps --document-private-items
```

### Final focused qualification — 2026-12-15

The combined reconciliation of DOC-SEM-01 through DOC-SEM-03 passed all
54 freshly compiled debug witnesses (31 library, 23 integration), and
private-item Rustdoc generation with broken intra-doc links denied. See the
[qualification ledger](../qualification.md) for exact witness names, build
receipts and remaining scope limitations. The initial receipts above are
historical, not the current qualification status.

## 15. Limits and follow-up mechanisms

This document intentionally does not certify arbitrary direct raw interning
as well-formed. Nor does it promise general canonicality modulo subtyping,
complete source-provenance refresh for frozen binders, a global mutation
epoch, or constant-time copying of all store fields. The effective variance
enumeration and missing epoch transition defects were addressed by the
reconciliation in section 6.2. See the [tranche qualification ledger](../qualification.md)
for current execution evidence. Complete relation-cache lifetime and
assumption-authority review remains necessary before stronger reuse
guarantees can be made.

The [dependency observation](../queries/dependency-observation.md) and
[query publication](../queries/query-publication.md) mechanisms own query
authority. Subsequent documents should own relation-cache authority, kinded
formation, substitution, tuple calculus and artifact persistence. They should reuse the identity and storage contracts
established here.
