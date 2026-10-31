# Artifact Inspection Implementation Specification

**Status:** Proposed implementation specification
**Product contract:** [`docs/specs/toolchain/artifact-inspection.md`](../../specs/toolchain/artifact-inspection.md)

This document defines the implementation boundary for typed `.telosc`
inspection reports and their human and JSON projections.

## Current implementation

The live tree has a modular inspector under `telos-cli/src/inspect/`:

```text
loader.rs       bounded artifact loading and typed section access
protocol.rs     InspectionEnvelope and telos.artifact-inspection/v1
container.rs    summary, header, section, and size reports
module.rs       module and import/export reports
semantic.rs     semantic identity and graph reports
query.rs        query evidence reports
metadata.rs     runtime/reflection metadata reports
executable.rs   portable executable reports and disassembly
diff.rs         artifact and API comparisons
```

`InspectCommand` in `telos-cli/src/cli.rs` also exposes compatibility,
dependency/composition, symbols/references/search, conformances/statics,
presentation, source maps, call graphs, impact, and consistency checks.

There is also a legacy report path in `telos-cli/src/inspect/mod.rs`. It
formats package identity, capabilities, and section-kind values with Rust
`Debug`. That path is not a stable representation and MUST NOT be extended as
the V1 protocol. Preserve it only as an explicitly legacy human interface or
route it through typed formatting before claiming the no-`Debug` guarantee
for all inspection output.

## Report architecture

Keep three layers distinct:

```text
validated artifact loader
        ↓
typed topic report
        ├── human renderer (telos-diagnostics primitives/styles)
        └── V1 JSON envelope (serde DTO)
```

The loader owns artifact-local validation and bounded decoding. Topic
functions borrow decoded authority where possible and return report DTOs;
renderers do not perform decoding or infer missing semantic authority.
Composition checks accept explicit external artifact paths and report their
digests as inputs.

The protocol envelope is `InspectionEnvelope<T>` with schema
`telos.artifact-inspection/v1`. Topic DTOs are the wire schema: fields must
have deliberate serde names and enum spelling. Do not serialize internal
compiler structs directly when that would expose private IDs, unstable debug
forms, or incidental collection ordering.

## Safety and resource limits

All entry points use the standard artifact validation limits. Each new decoder
or graph traversal must have a count/depth/byte bound derived from those
limits. Inspection must not materialize a VM, execute prototypes, initialize
modules, or query a registry. Explicit composition inputs go through the
ordinary validation path.

If an optional section is absent, the report uses the protocol's explicit
unavailable representation. If a required section is malformed, inspection
returns a typed artifact diagnostic rather than a partial success unless the
topic contract explicitly defines independent-section behavior.

## Stable and legacy output boundary

Stable JSON is emitted only through `InspectionEnvelope` and topic DTOs. It
must preserve full digest values, deterministic sorting, explicit optional
values, and schema-version semantics. Human output may abbreviate digests but
must honor color/plain configuration.

Audit every legacy `InspectReport` consumer before changing its shape. The
legacy JSON implementation hand-escapes a small fixed set of strings and
does not include the V1 envelope; do not treat it as protocol-compatible with
the modular inspector. Prefer sharing typed formatters or retiring the legacy
entry point after callers are migrated.

## Implementation tasks and gates

1. Inventory all inspection entry points and classify them as V1, legacy
   human, or internal.
2. Ensure every documented topic has a typed report DTO and explicit behavior
   for absent sections, corruption, filters, and limits.
3. Ensure every stable JSON path uses the V1 envelope and contains no `Debug`
   strings or ANSI sequences.
4. Keep human output on `telos-diagnostics` styles/primitives and ensure plain
   output is ASCII-only.
5. Confirm inspection does not execute code or discover external authority.
6. Reconcile CLI help and `telos-cli.md` with the implemented topic names and
   filters.

The current source already provides a broad typed inspection subsystem. The
remaining work is protocol-scope reconciliation, legacy-path containment,
and verification of the complete topic/safety contract. This status is based
on source inspection in `current-tree-baseline.md`; it is not a test result.
