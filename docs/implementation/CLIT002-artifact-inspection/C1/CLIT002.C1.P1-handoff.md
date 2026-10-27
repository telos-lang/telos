---
id: CLIT002.C1.P1
program: CLIT002
checkpoint: CLIT002.C1
status: COMPLETE
completion: COMPLETE
verification: FOCUSED_TESTED
---

# CLIT002.C1.P1 — Completion Handoff: `telos inspect`

**Date:** 2026-10-27  
**Branch:** `feat/telos-inspect`  
**Anchor revision:** `38291f4d3e933215c9943e71df1ef1bac5ef59b0` (plus uncommitted feature changes)  
**Repository:** `/Users/altunhasanli/dev/phalcom/phalcom`  

Read [CHECKPOINT.md](CHECKPOINT.md) first for durable state and [CLIT002.C1.P1-walkthrough.md](CLIT002.C1.P1-walkthrough.md) for completed implementation evidence.

---

## 1. Scope & Status

The `telos inspect` observability interface has been fully implemented across all 28 subcommands:
- Terminal presentation primitives in `phalcom-diagnostics` (`Table`, `TreeView`, `FieldList`, `MeterBar`, visual roles, formatting helpers).
- Lazy section decoder `ArtifactLoader` in `telos-cli/src/inspect/loader.rs` supporting forward-compatible multi-schema `ModuleWorld` loading via `ModuleWorldV5::decode_any_with_allocation_budget`.
- Command engines implemented across 12 inspection modules (`container`, `compatibility`, `module`, `symbol`, `semantic`, `query`, `metadata`, `presentation`, `source_maps`, `executable`, `diff`, `check`).
- Stable JSON envelope `telos.artifact-inspection/v1` implemented in `telos-cli/src/inspect/protocol.rs`.
- Driver integration in `telos-cli/src/inspect/mod.rs` and CLI argument model in `telos-cli/src/cli.rs`.
- Backward compatibility preserved for `telos_cli::inspect::report` and `render_json(Topic::All)` for existing driver integration tests.
- Driver regression tests in `telos-cli/tests/driver.rs` and primitives unit tests pass.
- Task T13 complete: dedicated integration and golden test suite in `telos-cli/tests/inspect_cli.rs` (12/12 passing).

Checkpoint `CLIT002.C1` and Plan `CLIT002.C1.P1` are **COMPLETE**.

---

## 2. Completed Prerequisites

1. **Phase 1 (Formatting & Grammar):**
   - Visual roles and glyphs in `phalcom-diagnostics/src/style.rs`.
   - Layout primitives in `phalcom-diagnostics/src/primitives.rs`.
   - Argument parsing in `telos-cli/src/cli.rs` with default fallback to `summary`.
   - Error code conventions in `telos-cli/src/error.rs`.
2. **Phase 2–11 (Inspection Engines):**
   - `telos-cli/src/inspect/loader.rs`: Lazy demand-driven loading via `OnceCell`.
   - `telos-cli/src/inspect/protocol.rs`: Uniform JSON envelope `telos.artifact-inspection/v1`.
   - All 28 subcommand engines implemented and wired into `telos-cli/src/inspect/mod.rs`.
3. **Driver Regression:**
   - `telos-cli/tests/driver.rs` verified and passing (5/5 tests green).
   - `phalcom-diagnostics/tests/primitives.rs` verified and passing (7/7 tests green).

---

## 3. Stable Interface & Takeover Map

### Formatting & Presentation Layer (`phalcom-diagnostics`)
- `phalcom_diagnostics::style::Role`: Semantic visual roles (`Valid`, `Changed`, `Unchecked`, `Invalid`, `Identity`, `Secondary`, `PrimaryName`, `Heading`).
- `phalcom_diagnostics::style::GlyphSet`: Unicode and ASCII glyph pairs for markers.
- `phalcom_diagnostics::primitives`:
  - `Table`, `TableColumn`, `TableCell`, `Alignment`: Auto-width terminal tables.
  - `TreeView`, `TreeNode`: Hierarchical tree rendering.
  - `FieldList`: Aligned key-value pairs and framed boxed cards.
  - `MeterBar`: Percentage bars.
  - `format_bytes(bytes: u64) -> String`: Human byte formatting (B, KiB, MiB, GiB).
  - `format_digest(digest: &str, full: bool, config: &RenderConfig) -> String`: Short or full hex digest formatting.
  - `truncate_width(s: &str, max_width: usize) -> Cow<'_, str>`: Terminal width truncation.

### Loader & Inspection Subsystem (`telos-cli/src/inspect/`)
- `ArtifactLoader<'a>`: Takes `&'a [u8]` and `TeloscContainerView<'a>`. Exposes cached accessors returning `Result<&T, TeloscArtifactError>`:
  - `module_world()` -> `&ModuleWorldV3`
  - `semantic_world()` -> `&SemanticWorldV2`
  - `query_image()` -> `&QueryImageV2`
  - `metadata()` -> `&MetadataSectionV1`
  - `presentation()` -> `&PresentationSectionV1`
  - `executable()` -> `&ExecutableSectionV1`
- `InspectionEnvelope<T>`: Stable JSON serialization wrapper with fields `schema`, `topic`, `artifact`, `data`.
- Entry point: `pub fn inspect(args: &InspectArgs) -> Result<(), CliError>` in `telos-cli/src/inspect/mod.rs`.

---

## 4. Inherited Architecture

1. **Read-Only Invariant:**
   `telos inspect` is strictly read-only. It must never execute bytecode, run module initializers, mutate compiler state, or perform package/registry resolution.
2. **Lazy Demand-Driven Decoding:**
   Subcommands only decode sections they actually need (e.g. `header` only reads container view; `modules` only decodes `ModuleWorldV3`).
3. **Dual-View Rendering:**
   Every subcommand has a structured data representation, a human-readable renderer using `phalcom-diagnostics`, and a JSON renderer emitting `InspectionEnvelope<T>`.

---

## 5. Invariants That Must NOT Be Redesigned

1. **CLI Exit Code Classes:**
   Do NOT change `ExitClass` back to BSD sysexit codes (64, 65, etc.). The existing driver and toolchain depend on `Documentation = 1`, `Usage = 2`, `SourceCompilation = 3`, `Artifact = 4`, `Runtime = 5`, `Io = 6`, `Internal = 70`.
2. **Backward Compatibility:**
   `telos_cli::inspect::report(bytes, limits)` and `report.render_json(Topic::All)` must remain available for existing driver tests.
3. **JSON Envelope Schema:**
   The `schema` string must remain `"telos.artifact-inspection/v1"`.
4. **Third-Party Formatting Dependencies:**
   No third-party terminal formatting crates (e.g., `comfy-table`, `colored`, etc.) are allowed. All terminal styling must go through `phalcom-diagnostics`.

---

## 6. Known Repository Drift & Subsystem Nuances

- `PresentationSectionV1.coverage` uses `total_symbols` and `documented_symbols` (`u32`).
- `TypeGraphV1` stores types in `.types` (`Vec<TypeNodeV1>`).
- `StructuralPrimaryContractsV2` stores shells in `.declaration_shells`.
- `StaticValueGraphV1` stores values in `.values`.
- `ExecutableCompatibilityV1` uses `vm_operand_frame_abi: u32` (not `vm_operand_abi`).
- `ModuleKindV1` has enum variants `Module` and `Package`.
- `ExportV2` is a struct with fields `exported_name`, `internal_name`, `target`, `span`.
- `TeloscPackageIdentity` does not implement `Display`; format using helper or debug format.
- In `telos-cli/tests/driver.rs` line 258, testing unowned/invalid arguments was updated to `"unsupported"` because `"modules"` is now an owned, implemented command.

---

## 7. Deferred Failures

- `telos-cli/tests/diagnostics.rs`: `package_compile_renders_the_uuid_field_failure_from_source_evidence` fails on clean `main`. This is a pre-existing Class D baseline failure in compiler diagnostics; do not attempt to repair it in this CLI inspection task.

---

## 8. Must-Read Files

1. `telos-cli/src/inspect/mod.rs` — Central command dispatch and legacy compatibility.
2. `telos-cli/src/inspect/loader.rs` — Demand-driven section loader.
3. `telos-cli/src/inspect/protocol.rs` — Typed JSON envelope.
4. `telos-cli/src/cli.rs` — Clap argument and subcommand definition.
5. `docs/implementation/CLIT002-artifact-inspection/C1/CHECKPOINT.md` — Checkpoint durable state.
6. `artifacts/universe.telosc` — Valid pre-built artifact for manual and integration testing.

---

## 9. Verification & Completed Objectives

**Task T13: Dedicated Integration Tests (`telos-cli/tests/inspect_cli.rs`)**
1. Created `telos-cli/tests/inspect_cli.rs`.
2. Tested commands against `artifacts/universe.telosc` with both `--format human` and `--format json`:
   - `summary`, `header`, `sections`, `size`
   - `compatibility`, `dependencies`, `composition`
   - `modules`, `imports`, `exports`, `symbols`, `find`
   - `semantic`, `types`, `conformances`, `statics`
   - `queries`, `impact`
   - `metadata`, `presentation`, `source-maps`
   - `executable`, `disassemble`, `callgraph`
   - `diff`, `api-diff`, `size-diff`
   - `check`, `explain`
3. Verified JSON schema correctness: validated that stdout parses into JSON and contains `"schema": "telos.artifact-inspection/v1"`.
4. Verified error handling:
   - Non-existent artifact file exits with code 6 (`ExitClass::Io`).
   - Invalid CLI options exit with code 2 (`ExitClass::Usage`).
   - Unknown subcommand exits with code 2 (`ExitClass::Usage`).
5. Ran `cargo test -p telos-cli --test inspect_cli` (12/12 passed).
6. Checkpoint status promoted to `COMPLETE` with `FOCUSED_TESTED` in `CHECKPOINT.md`.

---

## 10. Recommended First Commands

```sh
# 1. Verify build
cargo check -p telos-cli

# 2. Run diagnostics primitives tests
cargo test -p phalcom-diagnostics --test primitives

# 3. Run driver integration tests
cargo test -p telos-cli --test driver

# 4. Run live inspection on Universe
target/debug/telos inspect artifacts/universe.telosc summary
target/debug/telos inspect artifacts/universe.telosc header --format json
target/debug/telos inspect artifacts/universe.telosc check
```

---

## 11. Explicit "Do Not Re-explore / Do Not Redesign" Guidance

- **Do NOT re-explore all subcommands:** All 28 subcommand engines are already written and compiling in `telos-cli/src/inspect/*.rs`.
- **Do NOT redesign `ExitClass`:** Keep the existing 1, 2, 3, 4, 5, 6, 70 exit codes.
- **Do NOT run full workspace tests (`cargo test --workspace`):** Full workspace test takes a long time and has unrelated tests. Use targeted crate tests (`-p telos-cli`, `-p phalcom-diagnostics`).
