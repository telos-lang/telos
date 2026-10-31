# Diagnostics and Rendering Implementation Specification

**Status:** Proposed implementation specification
**Product contract:** [`docs/specs/toolchain/diagnostics-and-output.md`](../../specs/toolchain/diagnostics-and-output.md)

This document specifies the shared diagnostic data and rendering boundary for
toolchain-facing failures.

## Current implementation

The tree contains a reusable `telos-diagnostics` crate with source snippets,
labels, report sections, role-based styling, glyph selection, tables, and
terminal color configuration. `telos-core/src/diagnostics/toolchain.rs`
adapts compiler, artifact, and plan-execution failures into text or JSON.
Telos exposes global color/plain/detail/format options.

Archon has an `ArchonDiagnostic` adapter and uses the shared text renderer,
but it also builds JSON values in frontend code. Core JSON renderers produce
several typed or domain-specific shapes. `telos-diagnostics` currently owns
presentation primitives, not one canonical versioned diagnostic document.
The product schema `telos.diagnostic/v1` is therefore a target contract, not
an assertion about current output.

## Shared data model

Introduce a frontend-neutral DTO in the shared diagnostic layer, conceptually:

```rust
pub struct DiagnosticDocumentV1 {
    pub schema: &'static str,
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub family: Option<String>,
    pub location: Option<DiagnosticLocation>,
    pub labels: Vec<DiagnosticLabel>,
    pub context: Vec<String>,
    pub sections: Vec<DiagnosticSection>,
    pub help: Vec<String>,
    pub details: serde_json::Map<String, serde_json::Value>,
}
```

The final Rust decomposition may differ, but the serialized schema must match
`docs/specs/toolchain/diagnostics-and-output.md`. Domain errors remain typed
in their owning crates. Adapters preserve their stable codes and exact
structured fields; renderers do not inspect error strings to recover facts.

If adding the DTO to `telos-diagnostics` would pull domain dependencies into
that crate, keep the DTO in a small protocol module that depends only on
neutral data types. Do not make `telos-diagnostics` depend on Archon, the
compiler, or VM types.

## Rendering pipeline

```text
typed domain error + frontend context
        ↓
DiagnosticDocumentV1
        ├── human text via telos-diagnostics primitives/styles
        └── NDJSON serialization
```

The document is the canonical presentation input, not a replacement for the
typed domain error. Source snippets and labels retain source coordinates;
artifact and package context use explicit fields. Keep runtime stack/fiber
frames as structured subordinate data while sharing severity and style roles.

## Frontend adapters

Implement adapters at the owning frontend boundary:

- Telos maps parse, semantic, compiler, artifact, runtime, and toolchain
  failures to stable codes and structured details.
- Archon maps discovery, resolution, lockfile, registry, publication, cache,
  and orchestration failures while preserving the nested cause.
- `telos inspect` uses the diagnostic protocol for failures; successful report
  data remains under `telos.artifact-inspection/v1`.

Avoid another renderer in Archon. The existing `ArchonDiagnostic` can remain
as a temporary adapter during migration, but its JSON branch must construct
the shared document and serializer.

## Rendering rules

The shared renderer consumes a document plus `RenderConfig` and owns color,
plain glyphs, label layout, snippet rendering, and section order. Machine
serialization does not call the text renderer and contains no ANSI escapes.
The output layer writes diagnostics to stderr and preserves command exit
status.

Every JSON line includes `schema: "telos.diagnostic/v1"`. Field additions
within V1 are optional; incompatible changes require a new version. Codes and
field values are deterministic. Do not serialize `Debug`, `Display`, source
backtraces, or unstable Rust enum names as protocol fields.

## Migration and completion gates

1. Define and serialize the shared V1 document without changing typed error
   ownership.
2. Migrate core toolchain/compiler/semantic adapters.
3. Migrate Archon's custom JSON branch and preserve resolution details.
4. Route inspection failures through the same diagnostic adapter.
5. Confirm text and NDJSON contain equivalent stable codes and relevant
   context; confirm text honors terminal configuration and JSON has no ANSI.
6. Reconcile help text and product specs with actual supported fields.

The shared style substrate and substantial adapters already exist. The
canonical V1 data type, uniform serialization, Archon convergence, and
control-plane command coverage remain outstanding in the current tree. See
`current-tree-baseline.md` for the live source snapshot.
