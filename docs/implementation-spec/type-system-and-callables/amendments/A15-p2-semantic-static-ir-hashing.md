# A15 — P2: Hash Static Bodies by Semantic IR, Not Source Provenance

**Status:** Temporary implementation amendment  
**Disposition:** Apply the changes below to P2 and the `.telosc` static-body layout, then delete this amendment file.  
**Primary target:** `docs/implementation-spec/type-system-and-callables/plans/P2-static-data-and-const.md` §5.6, §5.10, T8, T12  
**Secondary targets:** `docs/specs/compiler-artifacts/telosc.md` if its static-body hash contract is amended; semantic fingerprinting/incremental documentation  
**Primary implementation areas:** static IR lowering, operational codec, static-body artifact section, query/public API fingerprinting  
**Normative language semantics changed:** none

## 1. Purpose

Ensure dependency invalidation of `const` callables is based on **semantic executable
content**, not diagnostic/source-location provenance.

P2 currently proposes:

```text
StaticBodyEntryV1
  program: CanonicalStaticProgram
  hash: BLAKE3(... + program bytes)
```

while also requiring source ranges to be retained on operational nodes for diagnostics.

If source ranges are encoded inside the bytes being hashed, then edits such as:

```text
add a blank line
move the same function lower in the file
change comments before the function
reformat without semantic change
```

can change a `const` body's dependency hash and invalidate downstream static consumers.

That violates the intended incremental boundary.

Required rule:

> The static-body dependency hash commits only to executable semantic meaning and
> semantically relevant referenced identities. Source ranges and diagnostic provenance are
> transported separately and do not participate in the semantic body hash.

---

## 2. Separate semantic static IR from source mapping

Preferred architecture:

```rust
pub struct CanonicalStaticProgram {
    pub semantic: SemanticStaticProgram,
    pub source_map: StaticSourceMap,
}
```

or equivalent separate products:

```rust
SemanticStaticProgram
StaticSourceMap
```

The exact public type shape may follow existing code conventions.

The important ownership split is:

### Semantic program

Contains only information required to execute and identify the checked static computation:

- canonical operation/node kind;
- control-flow structure;
- local/parameter slots;
- canonical callable targets;
- canonical constructor/variant/member identities;
- canonical constants/static values;
- resolved pattern decisions;
- argument ordering and labels where semantically relevant;
- closure capture indices;
- loop/control structure;
- type-test plan reference or canonical membership semantics after P5;
- result/operation data that changes execution.

### Source map / provenance

Contains diagnostic-only information:

- `SourceRange`;
- file/range spans;
- source node IDs used only for diagnostics/navigation;
- call-site display ranges;
- notes/fix-it provenance;
- pretty-print source fragments;
- comments/whitespace;
- diagnostic chain presentation locations.

---

## 3. Do not make source ranges fields of semantic equality/hash

If current `OperationalNode` variants contain:

```rust
source_range: SourceRange
```

the implementation may temporarily retain them for lowering convenience, but the
canonical semantic hash must not derive from ordinary serialization of that full
structure.

Preferred final cleanup:

```text
semantic node graph
+
parallel node-id -> source-range table
```

This makes accidental hash inclusion structurally difficult.

A hash function that simply “skips fields named source_range” is acceptable only as an
intermediate step; the patch-grade target should separate the products.

---

## 4. Introduce stable semantic node IDs if needed

For diagnostic mapping, assign program-local node IDs:

```rust
pub struct StaticNodeId(u32);
```

Then:

```text
SemanticStaticProgram
    node IDs / graph

StaticSourceMap
    StaticNodeId -> SourceRange
```

Node IDs are program-local transport keys, not semantic identities.

The semantic hash must not depend on arbitrary node allocation order unless canonical
lowering guarantees that order from semantic structure.

Preferred:

```text
canonical program traversal order
    -> deterministic local ordinals
    -> deterministic semantic codec
```

---

## 5. Define the semantic hash explicitly

Replace P2 §5.10:

```text
hash = BLAKE3(domain + program bytes)
```

with:

```text
semantic_hash =
    BLAKE3(
        "telos.telosc.v1.static-body.semantic"
        + canonical semantic-program encoding
    )
```

The exact domain string may follow repository versioning conventions.

The canonical semantic-program encoding MUST exclude:

```text
SourceRange
file URI/path
line/column
comments
whitespace
diagnostic text
diagnostic note ordering
source-map entries
AST node identity
session-local arena IDs
query execution order
```

It MUST include every input that can change execution or static result.

---

## 6. Identity encoding inside the semantic hash

Semantic IR must not hash session-local `CallableId`/`DeclarationId` allocation details
directly if those IDs are not durable.

Before hashing/exporting, referenced semantic identities must use the repository's stable
identity encoding, e.g.:

```text
StableCallableRef
StableDeclarationRef
canonical artifact-local references whose target stable identity is fixed
```

Use the existing artifact/fingerprint authority rather than pretty-printed names.

The hash may use deterministic artifact-local ordinals only when those ordinals are
derived from a canonical owner-ordered table whose contents are themselves stable.

---

## 7. Static values and types in hashes

When semantic IR embeds or references static values/types:

- use canonical stable fingerprints or canonical artifact graph references;
- do not hash raw `StaticValueId`, `TypeId`, `StaticValueStoreId`,
  `SemanticStorePairId`, or other process/session-local IDs;
- preserve distinctions required by semantic identity, including exact values,
  static arguments, and type-level entities.

A13's `SemanticStorePairId` is specifically excluded.

---

## 8. Amend `STATIC_BODIES`

Change the conceptual layout to:

```text
StaticBodiesV1
  public:   [StaticBodyEntryV1]
  internal: [StaticBodyEntryV1]

StaticBodyEntryV1
  owner:          StableCallableRef
  semantic:       SemanticStaticProgramV1
  source_map:     optional/diagnostic StaticSourceMapV1
  semantic_hash:  [u8; 32]
```

The physical codec may:

- interleave semantic program and source-map sections;
- store the source map in a parallel table;
- omit source maps for stripped artifacts if permitted by the artifact specification.

But the semantic hash is over the semantic program only.

If the existing `.telosc` specification requires source diagnostics from imported const
bodies, preserve the source map. This amendment does not require stripping diagnostics.

---

## 9. Public API fingerprint

Retain P2's rule that public declared `const` callable bodies affect the public API/static
dependency fingerprint.

Change the input to:

```text
owner stable identity
+
semantic_hash
```

not:

```text
full static body bytes
```

A source-only relocation/reformatting change therefore may alter:

```text
source fingerprint
debug/provenance payload
artifact bytes
```

without altering:

```text
public const-body semantic fingerprint
downstream static-use dependency hash
```

That is intentional.

---

## 10. `static_uses`

Keep:

```text
static_uses: [(StableCallableRef, [u8; 32])]
```

but define the recorded hash as the callee's `semantic_hash`.

Loader verification becomes:

```text
recorded semantic hash
    == loaded callee semantic hash
```

Source-map changes do not invalidate a dependent package whose static result consumed the
same semantic body.

---

## 11. Query fingerprints

Audit:

```text
QueryKey::CallableStaticProgram
db/fingerprint.rs
StaticSemanticFingerprinter
DeclarationSurface/public API fingerprinting
```

Required split:

```text
semantic program fingerprint
    changes only when executable static meaning changes

diagnostic/source-map fingerprint
    may change when source provenance changes
```

A query that produces diagnostics for the local source may still depend on the source
map. A downstream semantic/static dependency must not.

Do not force every query to use one universal fingerprint if its dependency semantics
differ.

---

## 12. Lowering determinism

`SemanticStaticProgram` must be deterministic for semantically identical checked input.

Audit unstable containers and iteration:

```text
HashMap
HashSet
declaration collection order not canonically sorted
source-table iteration
pointer/address ordering
```

Use:

- source-semantic order where order is meaningful;
- canonical stable identity order where source order is not semantic;
- deterministic `BTreeMap`/sorted collections where necessary.

Otherwise source-independent hashing can still be nondeterministic.

---

## 13. What counts as a semantic body change

The hash **must change** for changes such as:

```text
3 + 4            -> 3 + 5
callee A         -> callee B
if p { a }       -> if !p { a }
argument order changes
pattern target changes
loop body changes
captured closure variable changes
constructor/variant identity changes
static type-test target changes
return value changes
```

The hash **must not change solely because of**:

```text
blank lines
comments
line-number shifts
column shifts
formatting
file relocation when stable module/declaration identity is unchanged
diagnostic-note wording
source-map encoding order after canonicalization
```

Whether local variable renaming changes the hash depends on whether names survive semantic
lowering. Prefer slot-based IR so non-reflective local names do not affect execution or
the semantic hash.

---

## 14. Source map for static call chains

P2 requires `BlockingSite` and static execution diagnostics to show a call chain.

Preserve that capability by carrying:

```text
callee semantic program
+
node/call-site source map
```

The evaluator can record:

```text
(CallableId, StaticNodeId)
```

for stack frames and consult source maps when rendering diagnostics.

Do not embed source ranges into memoization keys or semantic execution identity.

---

## 15. Memoization

Static evaluator memoization should key by:

```text
canonical callable semantic identity
canonical arguments
relevant semantic environment
```

not source range.

If a new source version has the same semantic static-body hash, cached persistent
downstream static results may remain valid subject to the repository's ordinary
session/version safety rules.

Do not reuse in-memory objects across invalid semantic worlds solely because hashes match;
this amendment governs dependency/fingerprint semantics, not unsafe object lifetime.

---

## 16. Artifact validation

Validate separately:

### Semantic program

- node/reference bounds;
- control-flow validity;
- canonical callable/declaration references;
- static-value/type graph references;
- maximum node/depth limits;
- operation validity;
- recomputed `semantic_hash` equals stored hash.

### Source map

- every mapped node exists;
- source range encoding is valid;
- optional provenance does not alter semantic validation;
- duplicate map entries follow a deterministic rule or are rejected.

A corrupted source map should produce an artifact validation error if the section is
required, but it must not be able to alter the recomputed semantic body hash.

---

## 17. Amend P2 T8

T8 should lower checked bodies into:

```text
SemanticStaticProgram
StaticSourceMap
```

or equivalent.

Tests should assert:

```text
same semantics + shifted source ranges
    -> same semantic program hash

semantic operation changed
    -> different semantic program hash
```

---

## 18. Amend P2 T12

Replace tests:

```text
a declared const body edit changes public API fingerprint
```

with the more precise matrix:

```text
semantic declared-const body edit
    -> public semantic fingerprint changes

source-range/comment/format-only edit
    -> public const-body semantic fingerprint unchanged

internal helper semantic edit
    -> public API fingerprint unchanged directly,
       but dependents that recorded its static-use hash invalidate as appropriate

tampered semantic body/hash
    -> artifact rejected

tampered/invalid required source map
    -> artifact rejected as provenance corruption
       without redefining semantic hash
```

The exact public/internal dependency behavior should remain consistent with P2's
`static_uses` model.

---

## 19. Incremental tests

Add focused tests:

```text
const_body_blank_line_does_not_change_semantic_hash
const_body_comment_edit_does_not_change_semantic_hash
const_body_source_move_does_not_change_semantic_hash
const_body_local_nonsemantic_rename_does_not_change_hash_if_names_erased
const_body_operation_edit_changes_semantic_hash
const_body_callee_identity_edit_changes_semantic_hash
static_use_dependency_ignores_source_map_only_change
static_use_dependency_invalidates_on_semantic_hash_change
cold_and_incremental_semantic_hashes_match
artifact_round_trip_preserves_semantic_hash
```

Where the parser/source fingerprint necessarily invalidates the local module query,
assert that **downstream static semantic dependencies** remain green when the recomputed
semantic hash is unchanged.

---

## 20. Performance requirements

Hashing should be linear in semantic IR size:

```text
O(number of semantic nodes + referenced canonical operands)
```

Do not hash diagnostic/source strings.

The source-map split should also reduce the amount of data used by incremental semantic
fingerprinting.

If the artifact stores both semantic IR and source map, avoid duplicating large source
strings; use ordinary source-file/range tables.

---

## 21. Non-goals

This amendment does not:

- make source-only edits invisible to all compiler queries;
- remove source diagnostics from static evaluation;
- require debug/provenance data to be stripped from artifacts;
- define persistent cache lifetime by hash alone;
- change the static subset;
- change `const` language semantics;
- change callable identity;
- permit nondeterministic canonical encoding.

---

## 22. Completion checklist

- [ ] P2 separates executable static semantics from diagnostic/source provenance.
- [ ] source ranges are not semantic-hash inputs.
- [ ] `STATIC_BODIES` stores a `semantic_hash`, not a hash of provenance-bearing bytes.
- [ ] public const-body fingerprints use the semantic hash.
- [ ] `static_uses` record semantic hashes.
- [ ] raw session/store IDs are excluded from stable semantic hashing.
- [ ] canonical stable callable/declaration identities are used.
- [ ] source maps remain available for diagnostics.
- [ ] artifact validation recomputes semantic hashes independently of source maps.
- [ ] incremental tests prove source-only edits do not invalidate downstream static dependencies.
