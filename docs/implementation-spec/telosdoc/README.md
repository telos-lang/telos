# Telosdoc Implementation Specification

**Status:** Proposed implementation specification  
**Baseline:** `aureat/phalcom-lang` `main` at `ada585065dbb560620b2b0d75ccdca951203d45a`

This directory translates the normative Telosdoc specification in:

```text
docs/specs/telosdoc/
```

into repository-specific implementation contracts.

Telosdoc is a **compiler-owned presentation product attached to canonical semantic identities**. It is not semantic authority, query-image authority, executable metadata, or a second attribute system.

> **Source, native, and artifact documentation converge on one `DocumentationIndex`; executable/semantic authority remains independent.**

---

## 1. Documentation authority

### Normative contract

```text
docs/specs/telosdoc/
```

owns externally meaningful syntax, ownership, directives, links, diagnostics, retention, and compatibility behavior.

### Implementation specification

```text
docs/implementation-spec/telosdoc/
```

owns:

```text
Rust interfaces
crate/module boundaries
lexical extraction
attachment algorithms
DocumentationIndex
semantic resolution
incremental publication
LSP/native integration
PRESENTATION wire schema
package projection
artifact loading/composition
CLI/tooling
validation/security
observability
implementation sequencing
acceptance tests
```

Implementation may refine mechanics but must not weaken normative behavior.

---

## 2. Core architecture

```text
Telos source docs ───────┐
                         │
native fallback docs ────┼─→ canonical DocumentationIndex
                         │         ↓
artifact PRESENTATION ───┘   SemanticSnapshot
                                   ├─ LSP
                                   ├─ telos doc
                                   ├─ package projection
                                   └─ later runtime reflection
```

Executable semantic authority follows its existing paths and does not read documentation as truth.

---

## 3. Locked invariants

```text
TLD-I1  presentation authority only
TLD-I2  no documentation structural hashing
TLD-I3  no Telosdoc semantic QueryKind
TLD-I4  canonical owner identity only
TLD-I5  one DocumentationIndex
TLD-I6  zero work under PresentationLevel::None
TLD-I7  stable portable identities only
TLD-I8  retained docs work source-free
TLD-I9  package projection emits package-owned records only
TLD-I10 stripping PRESENTATION is execution-inert
```

---

## 4. Document map

### Baseline and architecture

| File | Purpose |
|---|---|
| `current-tree-baseline.md` | Revision-specific repository integration facts |
| `architecture.md` | Overall compiler architecture and forbidden designs |
| `lexical-extraction.md` | Trivia capture, raw blocks, normalization, attachment inputs |
| `documentation-index.md` | Canonical owner/record/index/snapshot model |
| `semantic-resolution.md` | Parameters, type parameters, links, raises, diagnostics |
| `incremental-publication.md` | Rebuild/reuse and semantic-fingerprint isolation |

### Artifact persistence

| File | Purpose |
|---|---|
| `presentation-artifact.md` | `.telosc` `PRESENTATION` schema v1 and stable identities |
| `artifact-loading-and-composition.md` | Optional decode, import, composition, source-free docs |
| `validation-and-security.md` | Limits, integrity, security, deterministic validation |

### Consumers

| File | Purpose |
|---|---|
| `lsp-integration.md` | Retire raw-source Phaldoc rescanning |
| `native-documentation.md` | Source/native documentation precedence and unification |
| `cli-and-tooling.md` | `telos doc`, inspect presentation, verify, retention flags |
| `site-generation.md` | Multi-page static documentation site (`telos doc --format site`, ARTF004) |
| `observability.md` | Counters and zero-work invariants |

### Execution program

| File | Purpose |
|---|---|
| `implementation-plan.md` | Ordered implementation slices and gates |
| `acceptance-tests.md` | Fast invariant-based acceptance suite |

---

## 5. Existing repository seams to preserve

Current tree already provides:

```text
phalcom-ast lexer trivia
SourceScopeIndex
CallableParameterId
SemanticSnapshot
PresentationLevel
PresentationOnly artifact disposition
stable artifact identity contexts
SectionKind::Presentation
ValidationLimits + AllocationBudget
StagedTeloscCompilerWire
ComposedArtifactSemanticBase
EditorSemanticQuery
native documentation capture
telos inspect / verify command surfaces
telos-observability PerfCounter
```

Telosdoc should extend these seams rather than create parallel infrastructure.

---

## 6. Explicit retirements

The completed architecture requires eventual retirement of LSP raw-source documentation authority:

```text
PhaldocDoc
harvest_doc_for_declaration
harvest_pinned_doc_for_member
harvest_doc_for_selector
other declaration documentation rescanning
```

Historical `DOCS003-phaldoc` remains as implementation history and should later be marked superseded where it conflicts with Telosdoc.

Legacy `@!documentation(...)` remains until active runtime/reflection consumers migrate.

---

## 7. Deferred consumers

Not prerequisites for core v1:

```text
runtime Documentation reflection
inherited/effective documentation
executable doctests
```

Each should consume the same documentation architecture later rather than create a new store.

---

## 8. Completion definition

Core Telosdoc implementation is complete when:

```text
source docs -> DocumentationIndex
native fallback -> DocumentationIndex-compatible authority
artifact docs -> DocumentationIndex
LSP consumes compiler docs
PRESENTATION is bounded/deterministic/stable
compiler-only artifact use skips presentation
source-free dependency docs work
CLI can doc/inspect/verify
docs-only edits leave semantic/query fingerprints unchanged
stripping PRESENTATION leaves execution unchanged
```
