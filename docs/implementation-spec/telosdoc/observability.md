# Telosdoc Observability

**Status:** Proposed implementation contract  
**Baseline:** `main` at `ada585065dbb560620b2b0d75ccdca951203d45a`

Telosdoc performance invariants must be measurable.

The repository already has stable aggregate counters in:

```text
telos-observability/src/metric.rs
```

via:

```rust
PerfCounter
```

Telosdoc should extend that mechanism rather than invent a private metrics system.

---

## 1. Observability goals

Instrumentation must answer:

```text
Did compiler-minimal mode do documentation work?
How many modules were scanned?
How many records were rebuilt/reused?
How many links were resolved?
How many PRESENTATION bytes were encoded/decoded?
Did source-free composition import documentation?
```

---

## 2. Required counters

Recommended stable counters:

```text
DocumentationModulesScanned
DocumentationBlocksParsed
DocumentationBytesParsed
DocumentationRecordsResolved
DocumentationLinksResolved
DocumentationRecordsReused
DocumentationRecordsRebuilt
DocumentationDiagnosticsEmitted

PresentationRecordsExported
PresentationLinksExported
PresentationExamplesExported
PresentationArtifactBytes

PresentationDecodeRequests
PresentationDecodedBytes
PresentationRecordsImported
PresentationImportFailures
```

Use repository naming conventions and serialized counter names consistent with existing `PerfCounter`.

---

## 3. Zero-work invariant

For:

```rust
SemanticProductRequest::runtime_minimal()
SemanticProductRequest::workspace_full()
SemanticProductRequest::canonical_compiler_image()
```

where:

```rust
presentation == PresentationLevel::None
```

the following must remain zero:

```text
DocumentationModulesScanned
DocumentationBlocksParsed
DocumentationRecordsResolved
DocumentationLinksResolved
PresentationDecodeRequests
PresentationDecodedBytes
PresentationRecordsImported
```

This is a release invariant.

---

## 4. Incremental counters

For documentation-only edits:

```text
DocumentationRecordsRebuilt > 0
semantic recomputation counters should remain unchanged where semantics are reusable
```

For unrelated unchanged modules:

```text
DocumentationRecordsReused > 0
```

or equivalent module-shard reuse counters.

Counters should expose whether incremental reuse actually occurs.

---

## 5. Artifact counters

Under artifact presentation policy `Ignore`:

```text
PresentationDecodeRequests == 0
PresentationDecodedBytes == 0
```

even when the artifact contains a large `PRESENTATION` section.

Under `Documentation`:

```text
PresentationDecodeRequests >= 1
PresentationDecodedBytes > 0
```

for a non-empty section.

---

## 6. Attribution

Use existing observability scope/phase attribution where available.

Useful attribution dimensions include:

```text
source module
artifact/package generation
compile/editor/doc consumer
projection/import phase
```

Do not place semantic owner identities directly into the shared stable counter enum.

---

## 7. Timing

Timing spans should be added only where existing observability infrastructure supports them cleanly.

Useful phases:

```text
documentation_extract
documentation_parse
documentation_resolve
presentation_project
presentation_encode
presentation_decode
presentation_import
```

Counters are mandatory; timing is secondary.

---

## 8. Memory

Artifact decode already uses allocation budgets.

Where useful, report:

```text
requested presentation allocation bytes
peak child-budget use
decoded section bytes
```

Do not introduce approximate heap estimates as correctness gates.

Use allocator/budget facts.

---

## 9. Diagnostic observability

Count Telosdoc diagnostics by total and, if existing attribution supports it, by stable code.

Do not explode the global `PerfCounter` enum with every diagnostic code unless that matches repository-wide practice.

A structured diagnostic report may provide per-code counts separately.

---

## 10. CLI inspection

`telos inspect ... presentation` may expose static artifact counts.

It must not be conflated with runtime/performance counters.

Artifact structure:

```text
record_count
link_count
example_count
bytes
```

is descriptive.

Perf counters measure compiler work.

---

## 11. Regression gates

Focused tests should assert exact zero/nonzero behavior rather than fragile wall-clock thresholds.

Examples:

```text
runtime_minimal -> zero doc counters
docs-only edit -> doc rebuild, semantic reuse
artifact Ignore -> zero presentation decode
artifact Documentation -> presentation decode occurs
```

Avoid timing assertions in normal CI.

---

## 12. Counter stability

Once emitted in machine-readable observability output, counter serialized names become tooling-facing API.

Choose stable names and avoid renaming without migration.

Do not use Rust `Debug` spelling as serialized identity.
