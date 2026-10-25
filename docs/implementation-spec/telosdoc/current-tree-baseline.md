# Telosdoc Current Tree Baseline

**Status:** Current-tree implementation baseline  
**Repository:** `aureat/phalcom-lang`  
**Branch:** `main`  
**Revision:** `ada585065dbb560620b2b0d75ccdca951203d45a`  
**Inspected:** 2026-10-25

This file records repository facts used by the Telosdoc implementation specification. It is intentionally revision-specific.

The normative language contract lives under `docs/specs/telosdoc/`.

---

## 1. Lexer baseline

Current file:

```text
phalcom-ast/src/lexer.rs
```

The lexer:

- is hand-written;
- skips `//` line comments as trivia;
- supports ordinary flat `/* ... */` block comments;
- emits newlines as tokens;
- does not emit documentation-comment tokens.

Current relevant behavior:

```rust
fn scan_line_comment(&mut self) {
    self.pos += 2;
    while let Some(c) = self.peek_at(0) {
        if c == b'\n'
            || (c == b'\r' && self.peek_at(1) == Some(b'\n'))
        {
            break;
        }
        self.pos += 1;
    }
}
```

and trivia classification treats:

```rust
b'/' if self.peek_at(1) == Some(b'/') => self.scan_line_comment(),
b'/' if self.peek_at(1) == Some(b'*') => self.scan_block_comment()?,
```

uniformly.

### Consequence

`///` and `//!` currently disappear before the ordinary parser sees them.

This is desirable for executable syntax.

Telosdoc must add compiler-owned trivia observation without adding documentation tokens to executable parser semantics.

---

## 2. Presentation request baseline

Current file:

```text
phalcom-semantic/src/request.rs
```

Current API:

```rust
pub enum PresentationLevel {
    None,
    Full,
}
```

Relevant requests:

```text
SemanticProductRequest::runtime_minimal()
    presentation = None

SemanticProductRequest::workspace_full()
    presentation = None

SemanticProductRequest::canonical_compiler_image()
    presentation = None

SemanticProductRequest::full()
    presentation = Full
```

### Consequence

The existing request boundary is sufficient for initial Telosdoc gating.

A new `Documentation` presentation level is optional future refinement, not required for v1.

---

## 3. Source index baseline

Current files:

```text
phalcom-semantic/src/source_index/scope.rs
phalcom-semantic/src/source_index/site.rs
```

`SourceScopeIndex` currently retains canonical source metadata including:

```rust
pub declaration_sources: BTreeMap<DeclarationId, DeclarationSourceInfo>,
pub callable_sources: BTreeMap<CallableId, CallableSourceInfo>,
pub field_sources: BTreeMap<FieldId, FieldSourceInfo>,
pub type_member_sources: BTreeMap<TypeMemberDeclarationId, TypeMemberSourceInfo>,
```

Relevant records include:

```rust
pub struct DeclarationSourceInfo {
    pub id: DeclarationId,
    pub declaration_site: SourceSiteId,
    pub name_range: SourceRange,
    pub declaration_range: SourceRange,
}
```

and:

```rust
pub struct CallableSourceInfo {
    pub id: CallableId,
    pub declaration_site: SourceSiteId,
    pub name_range: SourceRange,
    pub declaration_range: SourceRange,
    pub parameter_sites: BTreeMap<CallableParameterId, SourceSiteId>,
    pub has_explicit_return_annotation: bool,
}
```

`SourceSiteKind` already includes canonical categories such as:

```text
Module
Declaration
Callable
Field
Variant
StaticCase
StaticDomain
VariantFamily
VariantField
DataComponent
AssociatedType
TypeMember
```

### Consequence

The source index is the correct attachment substrate.

Telosdoc must not re-identify declarations by name.

---

## 4. Semantic snapshot baseline

Current file:

```text
phalcom-semantic/src/snapshot.rs
```

`SemanticSnapshot` already contains:

```rust
pub sources: Arc<BTreeMap<ModuleId, Arc<ParsedModuleUnit>>>,
pub presentation_sources: Arc<BTreeMap<ModuleId, Arc<str>>>,
pub source_index: Arc<SourceSemanticIndex>,
```

`presentation_sources` is explicitly documented as presentation/provenance material and not an analysis input.

### Required change

Add:

```rust
pub documentation: Arc<DocumentationIndex>,
```

and read-only accessors.

Imported artifact documentation may have no source file and no source index, so `DocumentationIndex` must not be embedded inside `SourceSemanticIndex`.

---

## 5. Snapshot manifest baseline

Current file:

```text
phalcom-semantic/src/artifact/manifest.rs
```

`ArtifactAuthorityDisposition` already includes:

```rust
PresentationOnly
```

and the current manifest classifies:

```text
presentation_sources -> PresentationOnly
```

The manifest currently states an exact field count for `SemanticSnapshot`.

### Required change

When `documentation` is added to `SemanticSnapshot`:

- add a manifest row;
- classify it as `PresentationOnly`;
- update the exact snapshot field count/tests.

It MUST NOT be classified as `Wire`, `DerivedOnLoad`, or semantic query authority.

---

## 6. Semantic query baseline

Current file:

```text
phalcom-semantic/src/db/key.rs
```

`QueryKind` is a closed, exhaustively mirrored semantic query family used by:

```text
db/key.rs
db/product.rs
artifact/query_policy.rs
artifact/query.rs
canonical_image.rs
artifact/manifest.rs
compiler artifact query schema
```

### Locked rule

Do not add:

```rust
QueryKind::Documentation
```

or equivalent in v1.

Documentation should be accessed directly from the immutable snapshot/index.

---

## 7. Artifact section baseline

Current file:

```text
phalcom-compiler-artifact/src/section.rs
```

Current known section tags:

```text
1 MODULE_WORLD
2 SEMANTIC_WORLD
3 QUERY_IMAGE
4 METADATA
5 PRESENTATION
6 SOURCE_MAPS
7 EXECUTABLE
```

`SectionKind::Presentation` already exists.

### Consequence

Telosdoc uses `PRESENTATION` schema v1.

No new top-level artifact section is required.

---

## 8. Artifact limits baseline

Current file:

```text
phalcom-compiler-artifact/src/limits.rs
```

`ValidationLimits` already contains general limits for:

```text
artifact bytes
total allocation bytes
section count
encoded/decoded section bytes
string bytes
semantic entry counts
query counts
metadata bytes
recursion depth
```

### Required change

Add presentation-specific limits rather than abusing metadata limits.

At minimum consider:

```rust
max_presentation_bytes
max_documentation_records
max_documentation_directives
max_documentation_links
max_documentation_examples
max_documentation_example_bytes
```

All decoding must charge the existing `AllocationBudget`.

---

## 9. Compiler wire baseline

Current file:

```text
phalcom-core/src/modules/telosc_compiler_wire.rs
```

`StagedTeloscCompilerWire` currently eagerly contains:

```rust
pub module_world: ModuleWorldV5,
pub semantic_world: SemanticWorldV4,
pub query_image: QueryImageV4,
pub metadata: MetadataSectionV1,
```

It does not currently hold decoded presentation.

### Locked rule

Do not make presentation an unconditional eagerly decoded field.

Introduce an optional presentation load policy or adjacent presentation staging path.

Compiler-only artifact import must remain presentation-free.

---

## 10. Composed artifact baseline

Current `telosc_compiler_wire.rs` defines:

```rust
ComposedArtifactSemanticBase
```

containing project/module/type/static/query semantic authority.

### Required direction

Add presentation composition adjacent to, not inside the semantic authority contract.

Conceptually:

```rust
pub struct ComposedArtifactPresentation {
    pub documentation: Arc<ImportedDocumentationIndex>,
}
```

or equivalent.

This may be held beside semantic composition or supplied to snapshot construction when presentation is requested.

---

## 11. Package projection baseline

Current package artifact construction lives primarily in:

```text
phalcom-core/src/modules/package_artifact.rs
```

Semantic projection already uses stable publishing identity machinery, including `StableIdentityContext`.

### Required direction

Presentation projection must:

- use the same publishing stable identity context;
- emit only package-owned documentation;
- preserve dependency references;
- contribute external projects referenced by retained documentation links to project closure.

No separate documentation identity translator is permitted.

---

## 12. Current historical Phaldoc baseline

Historical design remains under:

```text
docs/implementation/DOCS003-phaldoc/
```

Known stale assumptions include:

- class-inner `//!` as a supported inner-doc form;
- rationale that ordinary block comments were unsupported;
- earlier directive scope that did not treat existing `@typeparam` usage as mandatory.

Historical files remain useful records but are not normative Telosdoc authority.

---

## 13. Baseline summary

The current tree already provides most required foundations:

```text
raw source retention
SourceScopeIndex
canonical source ranges
CallableParameterId
SemanticSnapshot
PresentationLevel
PresentationOnly manifest classification
stable artifact identities
PRESENTATION section
allocation-budgeted artifact loading
composed artifact semantic base
```

The implementation should extend these boundaries rather than invent parallel infrastructure.
