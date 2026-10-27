# CLIT002.C1.P1 — Artifact Inspection Suite Implementation Plan

**Program:** CLIT002 — Telos Artifact Inspection & Observability Interface  
**Checkpoint:** CLIT002.C1 — Read-Only Artifact Observability Interface (`telos inspect`)  
**Patch:** P1  
**Baseline:** `38291f4d3e933215c9943e71df1ef1bac5ef59b0`  
**Plan Type:** Patch-Grade Implementation Plan  
**Primary Goal:** Implement the read-only observability interface for `.telosc` artifacts across all 28 subcommands, shared diagnostics primitives, lazy section loader, typed JSON protocol, and golden integration testing.

---

## 1. Work Breakdown

- **Task T1: Shared Terminal Presentation Primitives (`phalcom-diagnostics`)**
  - Add visual roles and glyph markers to `style.rs`.
  - Implement reusable layout primitives in `primitives.rs`: `Table`, `TreeView`, `FieldList`, `MeterBar`, `format_bytes`, `format_digest`, `truncate_width`.
  - Add unit tests in `phalcom-diagnostics/tests/primitives.rs`.
  - *Status:* COMPLETED.

- **Task T2: CLI Command Grammar & Exit Status Protocol (`telos-cli`)**
  - Define `InspectArgs` and `InspectCommand` enum covering all subcommands.
  - Implement fallback from empty command to `summary`.
  - Define `v1` JSON envelope in `inspect/protocol.rs`.
  - Retain `ExitClass` error classification aligned with existing repo conventions.
  - *Status:* COMPLETED.

- **Task T3: Container Overview & Sizing Engine**
  - Implement `summary`, `header`, `sections`, `size` in `inspect/container.rs`.
  - Dual human and JSON renderers.
  - *Status:* COMPLETED.

- **Task T4: Compatibility, Dependencies, & Composition Engine**
  - Implement `compatibility`, `dependencies`, `composition` in `inspect/compatibility.rs`.
  - *Status:* COMPLETED.

- **Task T5: Module Topology, Imports, & Exports Engine**
  - Implement `modules`, `imports`, `exports` in `inspect/module.rs`.
  - *Status:* COMPLETED.

- **Task T6: Symbol Declaration, Reference Graph, & Search Engine**
  - Implement `symbols`, `references`, `find` in `inspect/symbol.rs`.
  - *Status:* COMPLETED.

- **Task T7: Retained Semantic Authority Engine**
  - Implement `semantic`, `types`, `conformances`, `statics` in `inspect/semantic.rs`.
  - *Status:* COMPLETED.

- **Task T8: Reusable Queries & Impact Analysis Engine**
  - Implement `queries`, `impact` in `inspect/query.rs`.
  - *Status:* COMPLETED.

- **Task T9: Runtime Metadata & Presentation Engine**
  - Implement `metadata` in `inspect/metadata.rs`.
  - Implement `presentation` in `inspect/presentation.rs`.
  - Implement `source-maps` in `inspect/source_maps.rs`.
  - *Status:* COMPLETED.

- **Task T10: Executable Code, Disassembly, & Callgraph Engine**
  - Implement `executable`, `disassemble`, `callgraph` in `inspect/executable.rs`.
  - *Status:* COMPLETED.

- **Task T11: Cross-Artifact Diffing Engine**
  - Implement `diff`, `api-diff`, `size-diff` in `inspect/diff.rs`.
  - Dynamic comparison of digests, sections, sizes, and module exports.
  - *Status:* COMPLETED.

- **Task T12: Consistency Checking & Consolidated Entity Dossier**
  - Implement `check`, `explain` in `inspect/check.rs`.
  - Central dispatcher in `inspect/mod.rs`.
  - *Status:* COMPLETED.

- **Task T13: Golden Verification & Subsystem Integration Tests**
  - Integration tests in `telos-cli/tests/inspect_cli.rs`.
  - Verification of human and JSON outputs against `artifacts/universe.telosc`.
  - Verification of error exit codes for absent files and invalid arguments.
  - *Status:* COMPLETED (12/12 integration tests passing in `telos-cli/tests/inspect_cli.rs`).
