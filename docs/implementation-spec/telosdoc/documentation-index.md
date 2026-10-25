# Telosdoc Documentation Index

**Status:** Proposed implementation contract

This document defines the compiler-owned in-memory Telosdoc product and its `SemanticSnapshot` integration.

---

## 1. Design objective

All documentation origins must converge on one immutable query surface:

```rust
DocumentationIndex
```

Consumers must not query:

```text
raw source comments
artifact wire DTOs
native docs directly
legacy metadata directly
```

when a snapshot documentation product exists.

---

## 2. Owner type

Define a restricted owner enum containing only canonical semantic entities appropriate for documentation:

```rust
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DocumentationOwnerId {
    Module(ModuleId),

    Declaration(DeclarationId),
    Callable(CallableId),
    Field(FieldId),

    Variant(VariantId),
    VariantFamily(VariantFamilyId),
    VariantField(VariantFieldId),

    DataComponent(DataComponentId),

    StaticDomain(StaticDomainDeclarationId),
    StaticCase(StaticCaseId),

    AssociatedType(AssociatedTypeRequirementId),
    TypeMember(TypeMemberDeclarationId),
}
```

Exact variants may track the live identity vocabulary, but every variant must have canonical semantic identity.

Do not reuse all of `SemanticTargetId` indiscriminately because it includes targets such as snapshot-local bindings that are not appropriate durable documentation owners.

---

## 3. Owner gaps

### Top-level bindings/constants

`SourceSiteKind::BindingDeclaration` alone is insufficient for portable ownership.

If top-level constants have a canonical `StaticConstantId` suitable for documentation, use it deliberately.

Otherwise defer durable documentation for that construct.

Never serialize `SourceSiteId` as portable identity.

### `impl` blocks

Member docs attach to their canonical callables/members.

Prose documentation on the `impl` declaration itself should remain unsupported until the implementation identity contract is explicitly adopted.

---

## 4. Documentation record

Recommended core shape:

```rust
pub struct DocumentationRecord {
    pub owner: DocumentationOwnerId,

    pub summary: Option<Box<str>>,
    pub body_markdown: Box<str>,

    pub directives: Box<[ResolvedDocDirective]>,
    pub references: Box<[ResolvedDocReference]>,
    pub examples: Box<[ResolvedDocExample]>,

    pub origin: DocumentationOrigin,
}
```

Avoid storing renderer-specific Markdown event trees.

Store normalized Markdown plus resolved structured presentation.

---

## 5. Origin

Recommended:

```rust
pub enum DocumentationOrigin {
    Source {
        module: ModuleId,
        range: SourceRange,
    },

    Native,

    Artifact {
        project: StableProjectRef,
    },

    LegacyModuleMetadata,
}
```

Origin supports:

- diagnostics;
- precedence;
- debugging;
- migration visibility.

Origin is not owner identity.

---

## 6. Index

Recommended:

```rust
#[derive(Clone, Debug, Default)]
pub struct DocumentationIndex {
    by_owner: BTreeMap<DocumentationOwnerId, Arc<DocumentationRecord>>,
    by_module: BTreeMap<ModuleId, Arc<[DocumentationOwnerId]>>,
}
```

Required operations:

```rust
impl DocumentationIndex {
    pub fn get(
        &self,
        owner: &DocumentationOwnerId,
    ) -> Option<&DocumentationRecord>;

    pub fn owners_in_module(
        &self,
        module: &ModuleId,
    ) -> &[DocumentationOwnerId];
}
```

`by_module` is optional if another structure gives efficient module-shard replacement, but incremental rebuilds need a deterministic way to replace one module's records.

---

## 7. Immutability

A published `DocumentationIndex` is immutable for the lifetime of its `SemanticSnapshot`.

Updates produce a new index or a new index sharing immutable shards.

Do not mutate documentation records behind a published snapshot.

This matches the snapshot consistency model.

---

## 8. Snapshot integration

Add to `SemanticSnapshot`:

```rust
pub documentation: Arc<DocumentationIndex>,
```

Initialize empty snapshots with:

```rust
Arc::new(DocumentationIndex::default())
```

Add read-only accessors:

```rust
impl SemanticSnapshot {
    pub fn documentation(
        &self,
        owner: &DocumentationOwnerId,
    ) -> Option<&DocumentationRecord> {
        self.documentation.get(owner)
    }
}
```

Editor-specific ergonomic wrappers may be added later.

---

## 9. Manifest integration

Update:

```text
phalcom-semantic/src/artifact/manifest.rs
```

Add:

```text
field_name: "documentation"
disposition: PresentationOnly
```

Update exact field-count assertions.

The manifest row must not claim documentation is a semantic compiler reader input.

---

## 10. Source and artifact convergence

Source path:

```text
RawDocBlock
    ↓
parsed syntax
    ↓
resolved record
    ↓
DocumentationIndex
```

Artifact path:

```text
PortableDocumentationRecordV1
    ↓
validated stable identity import
    ↓
DocumentationRecord
    ↓
DocumentationIndex
```

After convergence, consumers use the same API.

---

## 11. Native convergence

Native docs should not require a permanently separate query type.

Two acceptable models:

1. native docs are converted into `DocumentationRecord` during snapshot publication; or
2. the documentation facade composes primary Telos records with native fallback and exposes one effective record/view.

The preferred long-term architecture is explicit record/view convergence.

---

## 12. Availability

Internal tooling may need:

```rust
pub enum DocumentationAvailability {
    Available,
    Undocumented,
    Stripped,
    Inaccessible,
}
```

This should not be conflated with `Option` too early.

For example:

```text
no record because source has no docs
```

is different from:

```text
artifact was published with docs stripped
```

---

## 13. No semantic query key

The index must not be exposed as:

```rust
QueryKey::Documentation(...)
```

or persisted through `QUERY_IMAGE`.

Direct snapshot access is sufficient.

---

## 14. Memory ownership

Prefer:

```text
Arc<DocumentationRecord>
Box<str>
Box<[T]>
BTreeMap
```

or equivalent deterministic immutable structures.

Avoid:

- duplicated source text;
- duplicated renderer ASTs;
- per-consumer copies;
- storing entire source files inside each record.

---

## 15. Required invariants

For every published index:

1. one owner has at most one direct authoritative record;
2. owner identity is canonical;
3. directives reference valid in-memory semantic identities or retain explicit unresolved diagnostics;
4. source-origin ranges belong to the declared source module;
5. artifact-origin records contain no source-path identity requirement;
6. record order is deterministic;
7. documentation is presentation-only.

---

## 16. Fast tests

Add focused tests for:

```text
owner identity distinction
duplicate owner rejection/diagnostic
module shard lookup
empty index behavior
snapshot accessor behavior
source/artifact record equivalence after normalization
manifest PresentationOnly classification
```

Avoid full-workspace builds for these gates.
