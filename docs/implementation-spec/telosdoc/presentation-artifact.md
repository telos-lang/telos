# Telosdoc `.telosc` PRESENTATION V1

**Status:** Proposed implementation contract

This document defines the portable Telosdoc representation carried by the existing `.telosc` `PRESENTATION` section.

Normative retention behavior is specified in:

```text
docs/specs/telosdoc/artifact-retention.md
```

---

## 1. Existing container section

Use:

```rust
SectionKind::Presentation
```

whose current wire tag is:

```text
5
```

Do not add another top-level documentation section.

Initial schema:

```rust
pub const PRESENTATION_SCHEMA_V1: u32 = 1;
```

Use the repository's section schema-version integer width consistently.

---

## 2. File location

Recommended:

```text
phalcom-compiler-artifact/src/presentation.rs
```

The module owns portable DTOs, encode/decode, and local structural validation.

It must not depend on session-local semantic IDs.

---

## 3. Top-level schema

Conceptual shape:

```rust
pub struct PresentationSectionV1 {
    pub documentation: DocumentationImageV1,
}

pub struct DocumentationImageV1 {
    pub coverage: DocumentationCoverageV1,
    pub records: Vec<PortableDocumentationRecordV1>,
}

pub enum DocumentationCoverageV1 {
    Public,
    All,
}
```

Absence of the whole section represents `DocumentationRetention::None`.

Do not encode `None` as an empty required presentation section unless a later artifact compatibility rule requires it.

---

## 4. Portable owner identity

Use existing stable artifact identity types.

Conceptually:

```rust
pub enum PortableDocumentationOwnerV1 {
    Module(StableModuleRef),
    Declaration(StableDeclarationRef),
    Callable(StableCallableRef),
    Field(StableFieldRef),
    Variant(StableVariantRef),
    VariantField(StableVariantFieldRef),
    DataComponent(StableDataComponentRef),
    StaticDomain(StableStaticDomainDeclarationRef),
    StaticCase(StableStaticCaseRef), // exact live type
    TypeMember(StableTypeMemberRef),
    // additional variants only where stable identity already exists
}
```

Match exact live stable types.

Do not invent another ad-hoc owner namespace.

---

## 5. Forbidden portable identity

Never serialize:

```text
DeclarationId
CallableId
FieldId
ModuleId if session-local form
TypeId
SourceSiteId
memory address
Debug output
display-name path as identity
absolute source path
process-local ordinal without stable owner context
```

Human-readable names may be retained as presentation text, but not as referential authority.

---

## 6. Portable record

Recommended:

```rust
pub struct PortableDocumentationRecordV1 {
    pub owner: PortableDocumentationOwnerV1,

    pub summary: Option<Box<str>>,
    pub body_markdown: Box<str>,

    pub parameters: Box<[PortableParameterDocumentationV1]>,
    pub type_parameters: Box<[PortableTypeParameterDocumentationV1]>,
    pub returns: Option<Box<str>>,
    pub raises: Box<[PortableRaisesDocumentationV1]>,

    pub links: Box<[PortableDocumentationLinkV1]>,
    pub examples: Box<[PortableDocumentationExampleV1]>,
}
```

The exact DTO may use vectors for decoding and boxed slices after validation.

---

## 7. Parameter identity

Do not serialize parameter identity only by authored name.

For callable parameters, a stable representation may use:

```rust
pub struct PortableParameterDocumentationV1 {
    pub parameter_index: u32,
    pub authored_name: Box<str>,
    pub description: Box<str>,
}
```

The index is interpreted relative to the stable callable owner.

Validation must prove the index is in range.

If the repository already has a stable parameter-reference type, prefer it.

---

## 8. Type parameter identity

Apply the same rule to type parameters.

Use either:

- an existing stable generic parameter reference; or
- stable owner + validated ordinal.

Do not rely on `"T"` as identity.

Authored name may be preserved for display/migration diagnostics.

---

## 9. Semantic links

Recommended:

```rust
pub struct PortableDocumentationLinkV1 {
    pub markdown_range: Range<u32>,
    pub target: PortableDocumentationTargetV1,
}

pub enum PortableDocumentationTargetV1 {
    Semantic(PortableDocumentationOwnerV1),
    ExternalUrl(Box<str>),
}
```

If semantic references can target entities that are linkable but not documentable owners, introduce a separate stable portable target enum rather than falling back to strings.

---

## 10. Examples

Portable example representation should retain:

```text
language
mode
source
```

Conceptually:

```rust
pub enum PortableDocumentationExampleModeV1 {
    Run,
    NoRun,
    CompileFail,
    Ignore,
}

pub struct PortableDocumentationExampleV1 {
    pub mode: PortableDocumentationExampleModeV1,
    pub source: Box<str>,
}
```

Legacy `phalcom` syntax should already be normalized or explicitly tagged before artifact export.

Do not carry compatibility ambiguity into the wire format unnecessarily.

---

## 11. Markdown storage

Store normalized Markdown text.

Do not serialize a renderer-specific CommonMark event tree.

Reasons:

- artifact schema must not depend on one Rust Markdown library;
- renderer evolution should not force wire-schema churn;
- Markdown text plus structured links/directives is sufficient.

---

## 12. Source paths

`PRESENTATION` must remain path-free as semantic identity.

Store:

```text
normalized docs
stable owner identities
stable semantic link targets
presentation-local markdown ranges
```

Do not store machine-local absolute source paths.

If artifact source locations are later required, coordinate with `SOURCE_MAPS`.

---

## 13. Deterministic encoding

Encoding must be byte deterministic for the same logical input.

Required ordering:

- records sorted by portable owner identity;
- directive/reference/example arrays preserve canonical source order where semantically meaningful;
- API symbols and their members use a stable semantic order, never source hash-map iteration order;
- unordered maps converted to deterministic sequences;
- no process hash iteration;
- no pointer/debug-derived values.

Tests must assert byte-identical encoding.

### API entity identity

API symbols, members, relationship endpoints, and signature-token targets carry a distinct
PortableApiEntityRefV1. It is composed from existing stable artifact refs
(StableModuleRef, StableDeclarationRef, StableCallableRef,
StableFieldRef, StableDataComponentRef, or StableVariantRef). The
human-readable id and anchor fields remain route/display keys; they are not
semantic identity. API refs must use the same StableIdentityContext as the
rest of artifact publication, and their project owners participate in the
artifact's external-project closure. Signature tokens may retain a readable
route key for display, but the renderer resolves links from the stable target
identity across the package collection. Common applied, union, tuple, and
callable type forms are currently emitted as ordered signature spans, with a
stable entity target on each nominal component. PRESENTATION also owns a
separately projected portable type graph and mappings from retained API owners,
signature roles, and ordinals to graph-local references. Graph references are
not semantic identities. Decode validates each mapping and graph before use;
project references in graph nodes participate in project admission and closure.
The graph projection and bundle type-expression model remain incomplete: declared
state and basis, inference origin, parameter contracts, and constraints still
need representation and source-free rendering.

The API bundle joins directive, example, `@see`, and semantic Markdown records
to API symbols and members through their shared stable owner identities. A
renderer must not join those records by display name or route slug.

Do not make API identity depend on documentation ownership or reconstruct it
from the display key.

---

## 14. Retention filtering

Projection receives:

```rust
DocumentationRetention::{Public, All}
```

or equivalent.

Filtering happens before serialization.

`Public` requires:

```text
artifact ownership
+
module/export reachability
+
declaration/member visibility
```

Visibility alone is insufficient.

---

## 15. Stable identity context

Package projection MUST use the same:

```rust
StableIdentityContext::publishing(...)
```

already used by semantic/query/metadata projection.

Do not construct a second project/declaration translation map.

This ensures cross-section identity coherence.

---

## 16. External project closure

A retained semantic documentation link may target a dependency.

Every stable external project referenced by a documentation link, API entity,
or signature-token target must be included in the artifact's admitted
external-project closure.

Package projection must extend existing closure calculation to inspect presentation links.

This is presentation portability, not executable semantic dependency authority.

---

## 17. Capability consistency

When presentation is emitted:

```text
PRESENTATION capability set
PRESENTATION section present
```

When not emitted:

```text
PRESENTATION capability absent
PRESENTATION section absent
```

Validation must reject disagreement.

No top-level container schema bump is required solely to add Telosdoc because section/capability already exist.

---

## 18. Limits

Extend `ValidationLimits` with presentation-specific bounds, e.g.:

```rust
pub max_presentation_bytes: u64,
pub max_documentation_records: usize,
pub max_documentation_directives: usize,
pub max_documentation_links: usize,
pub max_documentation_examples: usize,
pub max_documentation_example_bytes: usize,
```

All decode allocations must charge `AllocationBudget`.

Also respect:

```text
max_decoded_section_bytes
max_string_bytes
max_recursion_depth
max_total_allocation_bytes
```

---

## 19. Referential validation

Reject presentation where:

```text
record owner does not exist
duplicate record owner exists
parameter index is invalid
type parameter index is invalid
semantic link target is not admitted
markdown range is out of bounds
example mode is invalid
external project is missing from closure
```

Portable identity import should reuse the same stable identity machinery as other artifact sections.

---

## 20. Digest behavior

When documentation is retained, a docs-only edit changes:

```text
PRESENTATION section digest
whole artifact digest
source/content digest
```

It must not change semantic/query digests simply because docs became semantic inputs.

Current package identity may still change because source/content digests participate in package identity.

Tests must encode the actual ABI, not an aspirational invariant.

---

## 21. Fast artifact tests

Add focused tests for:

```text
round trip
deterministic bytes
duplicate owner rejection
unknown owner rejection
invalid parameter index
invalid semantic link target
oversized section
allocation budget
capability mismatch
absent presentation
public filtering
external-project closure
```

These belong primarily in `phalcom-compiler-artifact` and focused `phalcom-core` projection tests.
