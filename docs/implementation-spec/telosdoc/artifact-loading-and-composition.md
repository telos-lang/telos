# Telosdoc Artifact Loading and Composition

**Status:** Proposed implementation contract

This document defines optional `PRESENTATION` loading, source-free dependency documentation, and composition with workspace source documentation.

---

## 1. Core requirement

Compiler-only artifact use must not pay Telosdoc decoding cost.

Current staged compiler wire eagerly holds:

```rust
ModuleWorldV5
SemanticWorldV4
QueryImageV4
MetadataSectionV1
```

Do not add an unconditional eagerly decoded:

```rust
PresentationSectionV1
```

field to the ordinary compiler path.

---

## 2. Load policy

Introduce an explicit policy or equivalent:

```rust
pub enum ArtifactPresentationPolicy {
    Ignore,
    Documentation,
}
```

Semantics:

### `Ignore`

- do not decode `PRESENTATION`;
- do not allocate imported documentation records;
- semantic compiler import remains unchanged.

### `Documentation`

- validate and decode `PRESENTATION` when present;
- reconstruct imported documentation owners/links;
- retain documentation for snapshot/editor composition.

Exact API placement may differ.

---

## 3. Staging options

Two acceptable shapes:

### Adjacent optional staging

```rust
pub struct StagedArtifactPresentation {
    pub documentation: DocumentationImageV1,
}
```

kept separate from `StagedTeloscCompilerWire`.

### Optional staged field under explicit policy

```rust
pub presentation: Option<PresentationSectionV1>
```

is acceptable only if construction proves the field is never decoded under `Ignore`.

The first shape more strongly preserves semantic/presentation authority separation.

---

## 4. Imported documentation index

After validation/import, build an immutable imported product:

```rust
pub struct ImportedDocumentationIndex {
    // canonical session owner -> record
}
```

or reuse `DocumentationIndex` directly when project/session identity relocation is complete.

The important boundary is:

```text
wire DTO
    ↓ validation/import
canonical in-memory documentation
```

Consumers must not query wire DTOs.

---

## 5. Semantic base separation

Current:

```rust
ComposedArtifactSemanticBase
```

is compiler semantic authority.

Do not make documentation part of what proves semantic authority valid.

Prefer an adjacent product:

```rust
pub struct ComposedArtifactPresentation {
    pub documentation: Arc<ImportedDocumentationIndex>,
}
```

or equivalent optional field owned by a higher-level composed artifact bundle.

If presentation is absent, semantic base composition must remain valid.

---

## 6. Project identity relocation

Portable owners/links use existing stable project/owner references.

On import:

1. validate project identities against the trusted project universe/resolver;
2. relocate stable owner identities to canonical in-memory IDs;
3. validate owner existence;
4. validate dependency/external targets;
5. build imported documentation records.

Do not resolve portable owners by display names.

---

## 7. Composition model

Editor/full-presentation session construction should conceptually compose:

```text
Universe retained documentation
+
dependency package retained documentation
+
workspace source documentation
+
native fallback where needed
        ↓
snapshot DocumentationIndex
```

Project ownership must remain explicit.

Workspace source records override only where the architecture defines the same logical owner as source authority.

Dependencies do not copy records into local package ownership.

---

## 8. Source-free guarantee

Required proof:

```text
compile package with docs
    ↓
write PRESENTATION
    ↓
remove/deny package source
    ↓
fresh process
    ↓
load Universe/dependency/package artifacts with Documentation policy
    ↓
resolve canonical declaration
    ↓
snapshot.documentation(owner)
    ↓
summary/directives/links/examples available
```

No source reads are allowed after artifact loading.

---

## 9. Dependency documentation

A workspace may use source for the local package while dependencies are artifact-only.

The editor must still be able to show dependency documentation.

Do not fall back to:

```text
search filesystem for dependency source
rescan package cache source
guess docs from metadata display names
```

when retained presentation exists.

---

## 10. Stripped documentation

If a dependency artifact has no `PRESENTATION` section:

```text
semantic import succeeds
documentation availability = Stripped or Undocumented as derivable
```

Do not treat missing presentation as semantic artifact corruption.

The distinction between `Stripped` and `Undocumented` may depend on coverage metadata.

---

## 11. Coverage

`DocumentationCoverageV1` should allow importers to distinguish:

```text
Public
All
```

This affects expectations about missing private/internal owner records.

The importer must not infer that every absent owner is undocumented if the artifact retained only public docs.

---

## 12. External link validation

Portable semantic links may target:

- owned artifact targets;
- targets in admitted external projects.

Validation must reject links to fabricated/unadmitted stable projects.

Do not require the linked target's documentation record to exist.

A valid semantic target may be undocumented.

---

## 13. Allocation budget

All presentation decode/import must use the existing artifact allocation-budget framework.

The policy path should resemble:

```text
container section bounds
    ↓
presentation-specific child budget
    ↓
decode
    ↓
referential validation
    ↓
canonical import
```

On failure, no partially imported documentation product should become visible.

---

## 14. Failure atomicity

Presentation import should be all-or-nothing for one artifact generation.

If `Documentation` policy is requested and the section exists but is malformed:

- reject the presentation load;
- do not publish partially decoded records.

Whether the entire artifact load fails or the consumer may explicitly downgrade to semantic-only use is a caller policy decision that must be explicit.

Never silently ignore malformed presentation while claiming documentation was successfully loaded.

---

## 15. Universe presentation

The canonical Universe artifact may optionally carry `PRESENTATION`.

Loading Universe for compiler-only use must still permit ignoring presentation.

Editor/full-doc composition may load Universe presentation through the same path as package dependencies.

Do not create a Universe-specific documentation identity scheme.

---

## 16. Snapshot construction

When presentation is requested:

```text
imported artifact DocumentationIndex
        +
workspace source documentation shards
        ↓
new snapshot.documentation
```

When presentation is not requested:

```text
snapshot.documentation = empty
```

or equivalent inert product, and no artifact presentation decode occurs.

---

## 17. Source index independence

Artifact documentation must not require:

```text
SourceSemanticIndex
source ranges
ParsedModuleUnit
source path
```

to be useful.

Artifact-origin records may lack source provenance and still provide:

```text
summary
body
directives
semantic links
examples
owner identity
```

This is intentional.

---

## 18. Compiler/source-free completeness

Existing semantic source-free completeness checks currently require source/presentation-source text to be empty.

Adding `DocumentationIndex` must not accidentally cause semantic completeness checks to treat retained presentation as semantic compiler authority.

If completeness helpers need adjustment, preserve the semantic meaning:

```text
source-free compiler authority
```

does not imply:

```text
all optional presentation must be absent from every adjacent product
```

Keep semantic and presentation completeness predicates separate.

---

## 19. Fast tests

Required focused tests:

```text
Ignore policy performs no presentation decode
Documentation policy loads valid section
malformed presentation rejects presentation load
artifact without PRESENTATION imports semantically
source-free docs query works in fresh process
dependency docs compose with local source docs
Universe docs compose without source
external link to admitted project resolves
external link to unadmitted project rejects
stripped artifact does not break execution/compiler import
```

Avoid long runtime/build tests except the single high-value fresh-process source-denied proof.
