# Telosdoc Implementation Architecture

**Status:** Proposed architecture contract

This document defines the compiler-level architecture for Telosdoc.

Normative language behavior is specified under:

```text
docs/specs/telosdoc/
```

---

## 1. Architecture objective

Telosdoc must become one compiler-owned presentation system whose source, native, and artifact inputs converge on one immutable query surface.

The target architecture is:

```text
source text
  │
  ├── ordinary compiler pipeline
  │       ↓
  │   canonical semantic identities
  │
  └── documentation trivia
          ↓
      RawDocBlock
          ↓
      Telosdoc parser
          ↓
      DocDocumentSyntax
          +
      SourceScopeIndex / semantic products
          ↓
      attachment + resolution + validation
          ↓
      DocumentationIndex
          ↓
      SemanticSnapshot
       ├── editor/LSP
       ├── CLI/docs
       ├── package PRESENTATION projection
       └── later runtime reflection
```

Artifact input follows:

```text
.telosc PRESENTATION
    ↓
bounded decode + stable identity validation
    ↓
ImportedDocumentationIndex
    +
workspace source DocumentationIndex
    ↓
snapshot DocumentationIndex
```

---

## 2. Component boundaries

### `phalcom-ast`

Responsibilities:

- shared lexical recognition of `///` and `//!`;
- comment trivia ranges;
- no semantic documentation parsing;
- no owner identity;
- no artifact logic.

Must remain ignorant of:

```text
DeclarationId
CallableId
DocumentationOwnerId
Stable*Ref
.telosc
```

### Telosdoc syntax crate/module

Recommended boundary:

```text
telos-doc/
```

or repository-equivalent naming.

Responsibilities:

- `RawDocBlock`;
- normalization;
- Markdown structure;
- summary extraction;
- directive syntax;
- reference syntax;
- example syntax;
- syntax-level diagnostics.

Must remain ignorant of semantic IDs and artifact identities.

### `phalcom-semantic`

Responsibilities:

- attachment;
- canonical owner identity;
- directive resolution;
- semantic link resolution;
- Telosdoc diagnostics requiring semantic facts;
- immutable `DocumentationIndex`;
- incremental publication;
- editor-facing read APIs.

### `phalcom-compiler-artifact`

Responsibilities:

- `PRESENTATION` schema v1 DTOs;
- deterministic encode/decode;
- bounded validation;
- portable stable owner/link identities.

Must remain independent of session-local semantic IDs.

### `phalcom-core`

Responsibilities:

- package presentation projection;
- stable identity mapping using the publishing context;
- artifact presentation loading/composition;
- external-project closure induced by documentation links.

---

## 3. Canonical product

The single consumer-facing compiler product is:

```rust
DocumentationIndex
```

It must be immutable once attached to a `SemanticSnapshot`.

Consumers should read:

```text
snapshot.documentation
```

rather than:

```text
raw source
native catalog directly
artifact wire DTO directly
```

Those are origins, not final query surfaces.

---

## 4. Snapshot integration

Add:

```rust
pub documentation: Arc<DocumentationIndex>,
```

to `SemanticSnapshot`.

The default/empty snapshot should use:

```rust
Arc::new(DocumentationIndex::default())
```

Add ergonomic read-only methods such as:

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

Do not attach documentation records to `SourceSemanticIndex`.

Artifact-backed documentation may have no source index.

---

## 5. Presentation gating

Initial v1 gating reuses:

```rust
PresentationLevel::{None, Full}
```

Required behavior:

### `None`

Must skip:

```text
comment trivia extraction for Telosdoc
RawDocBlock formation
Markdown/Telosdoc parsing
semantic link resolution
directive resolution
DocumentationRecord allocation
dependency presentation import
PRESENTATION decode
```

### `Full`

May perform complete Telosdoc publication.

A later:

```rust
PresentationLevel::Documentation
```

is optional and must not be introduced unless a concrete consumer/profile justifies it.

---

## 6. No semantic query integration

Do not add:

```rust
QueryKind::Documentation
QueryKey::Documentation(...)
```

Documentation is not part of canonical semantic query authority.

This avoids propagating presentation through:

```text
query key/product enums
query persistence policy
QUERY_IMAGE
canonical query import
artifact query schema
query manifest
```

The index may use its own internal incremental caching if future profiling justifies it.

---

## 7. Snapshot artifact manifest

When `SemanticSnapshot::documentation` is introduced:

```text
disposition = PresentationOnly
```

The snapshot manifest must remain exhaustive.

Documentation must not become:

```text
Wire semantic authority
DerivedOnLoad semantic authority
SourceOnly
```

Portable documentation is carried separately through `PRESENTATION`.

---

## 8. Ownership architecture

In-memory ownership uses `DocumentationOwnerId`.

Portable ownership uses an artifact-specific stable owner enum built only from existing stable references.

The relationship is:

```text
session canonical owner
    ↓ publishing stable identity context
portable stable owner
```

and on load:

```text
portable stable owner
    ↓ validated artifact identity import
session canonical owner
```

Never:

```text
display name → guessed owner
debug string → guessed owner
```

---

## 9. Origin model

A documentation record should retain provenance:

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

Exact shape may evolve.

Origin affects diagnostics, precedence, and tooling.

Origin must not change owner identity.

---

## 10. Source/native/artifact precedence

For a source-visible Telos declaration with native implementation documentation:

```text
Telos source Telosdoc
    ↓ fallback
native documentation
    ↓
undocumented
```

Artifact import reconstructs the already-selected portable presentation.

Legacy module metadata is a migration fallback, not permanent equal authority.

---

## 11. Diagnostics architecture

Telosdoc diagnostics should use a dedicated type family, e.g.:

```rust
pub struct TelosDocDiagnostic {
    pub code: TelosDocDiagnosticCode,
    pub severity: TelosDocDiagnosticSeverity,
    pub module: ModuleId,
    pub range: SourceRange,
    pub message: Box<str>,
    pub labels: Box<[TelosDocDiagnosticLabel]>,
}
```

Do not add Telosdoc codes to semantic diagnostic authority merely for convenience.

LSP/CLI adapters may merge presentation.

---

## 12. Performance architecture

The implementation must make zero-work modes mechanically observable.

Core expectation:

```text
runtime_minimal:
    0 documentation modules scanned
    0 blocks parsed
    0 links resolved
    0 PRESENTATION bytes decoded
```

Documentation-only edits should rebuild documentation presentation without forcing semantic query recomputation.

---

## 13. Security architecture

Treat `.telosc` presentation as untrusted input.

Required properties:

```text
bounded decode
allocation-budget charging
string/count limits
referential validation
deterministic parsing
path-free portable owner identity
no executable behavior from docs
```

HTML/URL rendering security is a later consumer concern but must be built on inert stored Markdown rather than executable HTML.

---

## 14. Rejected architectures

### Documentation AST fields everywhere

Rejected because they:

- contaminate parser/AST ownership;
- risk structural hashing;
- allocate in compiler-minimal modes;
- do not solve artifact-origin docs.

### LSP-owned parsing

Rejected because it:

- requires source;
- creates a second authority;
- cannot naturally serve artifact dependencies.

### `QUERY_IMAGE` documentation

Rejected because it makes presentation part of semantic compiler authority.

### metadata stuffing

Rejected because documentation has distinct ownership, portability, size, and lazy-loading requirements.

### eager artifact decode

Rejected because compiler-only consumers should not pay presentation cost.

---

## 15. Architecture completion condition

The core architecture is established when:

```text
source docs
    → DocumentationIndex

artifact docs
    → DocumentationIndex

native fallback
    → DocumentationIndex-compatible view
```

and all consumers can operate without parsing raw documentation source themselves.
