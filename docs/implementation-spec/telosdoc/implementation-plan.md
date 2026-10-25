# Telosdoc Implementation Plan

**Status:** Proposed ordered implementation program  
**Baseline:** `main` at `ada585065dbb560620b2b0d75ccdca951203d45a`

This document orders implementation work.

The normative Telosdoc contract is already frozen under:

```text
docs/specs/telosdoc/
```

Do not redesign normative syntax while implementing these slices unless an actual contradiction is discovered.

---

## 1. Program invariants

Every slice must preserve:

```text
TLD-I1 presentation-only authority
TLD-I2 no documentation structural hashing
TLD-I3 no documentation QueryKind
TLD-I4 canonical owner identity
TLD-I5 one DocumentationIndex
TLD-I6 zero work under PresentationLevel::None
TLD-I7 stable portable identities only
TLD-I8 source-free retained documentation
TLD-I9 package-owned projection only
TLD-I10 stripping is execution-inert
```

---

## 2. Verification philosophy

Prefer fast gates:

```text
cargo check -p <affected crate>
focused unit tests
focused integration tests
small artifact fixtures
fresh-process source-denied proof only where required
```

Do not use long full-workspace builds as the default development loop.

---

## 3. Slice A — lexical extraction and syntax parser

### Scope

Implement:

```text
shared comment trivia classification
RawDocBlock formation
normalization/source mapping
Telosdoc Markdown structure
summary extraction
directives
semantic reference syntax
example syntax
syntax diagnostics
```

### Primary files/crates

Likely:

```text
phalcom-ast/src/lexer.rs
new telos-doc crate/module
workspace Cargo manifests
```

### Locked requirements

- no `Token::DocComment` in executable token semantics;
- `////` and `// !` remain ordinary comments;
- block comments remain ordinary trivia;
- `@typeparam` supported;
- whitespace directives accepted;
- parser is fence-aware.

### Fast gate

```text
cargo check -p phalcom-ast
cargo check -p <telos-doc-crate>
focused lexer/parser tests
```

### Exit condition

Given source and comment ranges, parser emits deterministic syntax structures with precise source maps and no semantic dependencies.

---

## 4. Slice B — canonical attachment and `DocumentationIndex`

### Scope

Implement:

```text
DocumentationOwnerId
DocumentationRecord
DocumentationIndex
module documentation ownership
attribute-aware attachment
source owner mapping
SemanticSnapshot::documentation
PresentationOnly manifest row
```

### Primary files

```text
phalcom-semantic/src/source_index/*
phalcom-semantic/src/snapshot.rs
phalcom-semantic/src/artifact/manifest.rs
new phalcom-semantic documentation module
```

### Fast gate

```text
cargo check -p phalcom-semantic --lib
focused source-index/documentation tests
manifest exhaustiveness test
```

### Exit condition

Source `///`/`//!` documentation is queryable by canonical owner in an immutable snapshot.

---

## 5. Slice C — semantic directive/link resolution

### Scope

Implement:

```text
@param -> CallableParameterId
@typeparam -> canonical generic parameter
@returns validation
@raises validation/cross-check
semantic link resolution
TelosDocDiagnostic
```

### Locked requirements

- compiler-owned resolution only;
- no name-only identity;
- ambiguity is diagnostic;
- partial documentation recovery allowed;
- prose cannot create semantic facts.

### Fast gate

```text
cargo check -p phalcom-semantic --lib
focused semantic-resolution tests
```

### Exit condition

All v1 structured documentation is resolved or explicitly diagnosed.

---

## 6. Slice D — incremental publication and observability

### Scope

Implement:

```text
module documentation shards
changed-module rebuild
immutable reuse
snapshot publication
PerfCounter additions
zero-work instrumentation
```

### Fast gate

```text
docs-only edit fixture
unchanged-module reuse fixture
PresentationLevel::None zero-work fixture
```

### Exit condition

Documentation-only edits update documentation without semantic-query churn.

---

## 7. Slice E — native documentation unification

### Scope

Implement:

```text
native docs -> common parser
native owner mapping
source-over-native precedence
native fallback records/views
legacy module metadata bridge
```

### Locked requirements

- Telos source wins;
- native prose remains presentation;
- native semantic metadata remains authoritative for machine facts.

### Fast gate

```text
source overrides native
native fallback appears
private native docs filtered later
```

### Exit condition

Consumers no longer need a separate raw native-documentation authority.

---

## 8. Slice F — LSP compiler-owned cutover

### Scope

Implement:

```text
EditorSemanticQuery documentation facade
hover
signature help
completion summary
artifact-backed dependency docs
```

Then retire:

```text
PhaldocDoc
harvest_doc_for_declaration
harvest_pinned_doc_for_member
harvest_doc_for_selector
raw-source documentation fallback
```

### Fast gate

```text
cargo check -p phalcom-lsp
focused hover/signature/completion tests
source-free dependency hover fixture
```

### Exit condition

No declaration documentation feature rescans raw source as authority.

---

## 9. Slice G — `PRESENTATION` V1 schema

### Scope

Implement in `phalcom-compiler-artifact`:

```text
PresentationSectionV1
DocumentationImageV1
stable portable owner enum
parameters/type parameters
links
examples
deterministic encoding
limits
validation
```

### Locked requirements

- `SectionKind::Presentation`;
- schema v1;
- existing stable refs;
- no session IDs;
- allocation-budgeted decode;
- deterministic bytes.

### Fast gate

```text
cargo check -p phalcom-compiler-artifact
round-trip tests
hostile/limit tests
determinism tests
```

### Exit condition

Presentation records can round-trip independently of source/compiler session IDs.

---

## 10. Slice H — package projection

### Scope

Implement:

```text
DocumentationRetention
Public/All filtering
StableIdentityContext::publishing reuse
external-project closure from links
PRESENTATION emission
capability binding
```

### Primary area

```text
phalcom-core/src/modules/package_artifact.rs
phalcom-semantic artifact projection helpers
```

### Fast gate

```text
package-owned record filtering
public reachability fixture
stable link projection
external closure fixture
```

### Exit condition

Package compilation can emit deterministic presentation with correct ownership.

---

## 11. Slice I — optional loading and composition

### Scope

Implement:

```text
ArtifactPresentationPolicy
optional presentation staging
validated import
ImportedDocumentationIndex
ComposedArtifactPresentation
snapshot composition
```

### Locked requirement

Compiler-only import must not decode presentation.

### Fast gate

```text
Ignore -> zero decode
Documentation -> decode
artifact absent presentation -> semantic load succeeds
malformed requested presentation -> fail closed
```

### Exit condition

Source-free dependency documentation composes with local source documentation.

---

## 12. Slice J — CLI tooling

### Scope

Implement:

```text
compile retention flag
telos doc
inspect presentation
verify presentation validation
human/markdown/json/html renderers
doc --check
```

### Fast gate

```text
clap parser tests
small artifact fixtures
structured JSON golden
HTML escaping test
```

### Exit condition

Users can generate/check/inspect retained documentation through Telos CLI surfaces.

---

## 13. Slice K — migration closure

### Scope

Perform repository migration only after all new consumers exist:

```text
mark DOCS003 design superseded
migrate remaining user-facing Phaldoc terminology
migrate @!documentation consumers
codemod module docs where safe
delete dead LSP harvest logic
remove redundant native doc adapters
```

### Important

Do not delete legacy `@!documentation(...)` until every active runtime/reflection consumer has migrated.

### Exit condition

No active user-facing documentation authority depends on historical Phaldoc rescanning or legacy metadata except explicitly retained compatibility bridges.

---

## 14. Deferred Slice L — runtime reflection

Runtime reflection is a consumer, not a prerequisite.

If implemented:

```text
DocumentationIndex / artifact presentation
    ↓
ordinary immutable Telos reflection data
```

It must not create a second store.

Stripped artifacts remain executable.

---

## 15. Deferred Slice M — executable doctests

A later specification must define:

```text
execution world
imports
sandboxing
budgets
timeouts
compile_fail semantics
runtime output expectations
isolation
```

Do not execute examples as part of core Telosdoc implementation.

---

## 16. Stop/consult conditions

Stop and resolve architecture rather than patching around it if implementation appears to require:

```text
documentation QueryKind
session-local artifact IDs
display-name owner identity
raw-source LSP fallback after cutover
eager PRESENTATION decode
docs in semantic structural hash
private docs serialized before filtering
runtime dependence on PRESENTATION
```

These are architecture violations, not local implementation inconveniences.

---

## 17. Final implementation completion criteria

Core Telosdoc v1 is complete when:

```text
source docs -> DocumentationIndex
native docs -> DocumentationIndex fallback
artifact docs -> DocumentationIndex
LSP reads compiler-owned docs
PRESENTATION is deterministic/bounded
compiler-only load skips PRESENTATION
source-free dependency docs work
CLI can doc/inspect/verify
docs-only edits preserve semantic fingerprints
stripping docs preserves execution
```

The acceptance-test document defines the concrete gates.
