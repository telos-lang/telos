---
id: CLIT002.C1
program: CLIT002
status: COMPLETE
completion: COMPLETE
verification: FOCUSED_TESTED
---

# CLIT002.C1 — Read-Only Artifact Observability Interface (`telos inspect`)

## 1. Acceptance Objective

Deliver the complete read-only observability interface for `.telosc` artifacts across all 28 subcommands defined in the artifact inspection specification:
- `summary`, `header`, `sections`, `size`
- `compatibility`, `dependencies`, `composition`
- `modules`, `imports`, `exports`, `symbols`, `references`, `find`
- `semantic`, `types`, `conformances`, `statics`
- `queries`, `impact`
- `metadata`, `presentation`, `source-maps`
- `executable`, `disassemble`, `callgraph`
- `diff`, `api-diff`, `size-diff`
- `check`, `explain`

Strict constraints:
1. Strictly read-only; no code execution; no compilation or package mutation.
2. Demand-driven lazy section decoding via `OnceCell`.
3. Dual presentation: rich terminal UI formatted through native `phalcom-diagnostics` primitives and structured JSON under `telos.artifact-inspection/v1`.
4. Unified error handling adhering to existing CLI `ExitClass` codes (`Usage = 2`, `Artifact = 4`, `Io = 6`).

## 2. Plan Ledger

| Plan | Objective | Status | Completion | Verification |
| --- | --- | --- | --- | --- |
| `CLIT002.C1.P1` | Implementation of diagnostic primitives, lazy loader, all 28 subcommands, dual-mode renderers, and golden tests | COMPLETE | COMPLETE | FOCUSED_TESTED |

## 3. Established Architecture and Invariants

1. **`phalcom-diagnostics` visual substrate:**
   - Extended `RenderConfig` with semantic visual roles: `Valid`, `Changed`, `Unchecked`, `Invalid`, `Identity`, `Secondary`, `PrimaryName`, `Heading`.
   - Added unicode / ascii glyph pairs for status markers: `valid_marker` (●), `changed_marker` (~), `added_marker` (+), `removed_marker` (-), `unchecked_marker` (◌), `incompatible_marker` (×), `partial_marker` (◐), `check_marker` (✓).
   - Reusable primitives: `Table` (with alignment and auto-width calculation), `TreeView` (recursive tree layout), `FieldList` (aligned key-value and boxed blocks), `MeterBar` (percentage bar rendering), `format_bytes`, `format_digest`, and `truncate_width`.

2. **Lazy Demand-Driven Loader (`telos-cli/src/inspect/loader.rs`):**
   - Encapsulates `TeloscContainerView<'a>` and byte slice.
   - Decodes sections on-demand using `OnceCell`: `module_world()`, `semantic_world()`, `query_image()`, `metadata()`, `presentation()`, `executable()`.
   - Supports forward-compatible decoding of ModuleWorld schema versions via `ModuleWorldV5::decode_any_with_allocation_budget`.
   - Prevents decoding the entire multi-megabyte artifact when inspecting lightweight sections (such as `header`, `sections`, or `size`).

3. **Machine-Readable Protocol (`telos-cli/src/inspect/protocol.rs`):**
   - Uniform envelope `InspectionEnvelope<T>` containing:
     - `schema`: `"telos.artifact-inspection/v1"`
     - `topic`: Command name (e.g., `"summary"`, `"header"`, `"modules"`)
     - `artifact`: Object with `package` metadata and `artifact_digest`
     - `data`: Typed payload `T`

4. **CLI Contract and Backward Compatibility (`telos-cli/src/cli.rs` & `telos-cli/src/inspect/mod.rs`):**
   - `telos inspect <artifact>` defaults to `summary`.
   - Global flags: `--format human|json`, `--detail compact|normal|full`, `--color auto|always|never`, `--plain`, `--full-digests`.
   - Filters: `--owner`, `--module`, `--kind`, `--section`, `--top`, `--limit`, `--offset`, `--exact`, `--contains`.
   - Preserves `telos_cli::inspect::report(...)` and `InspectReport::render_json(Topic::All)` for existing driver integration tests.

5. **Exit Code Policy:**
   - Retains existing `telos-cli` `ExitClass` conventions: `Usage = 2`, `Artifact = 4`, `Io = 6`, `Internal = 70`. Missing files produce `ExitClass::Io` (6); consistency errors produce `ExitClass::Artifact` (4); unknown arguments produce `ExitClass::Usage` (2).

## 4. Verification Evidence

1. `cargo test -p phalcom-diagnostics --test primitives`:
   - 7 unit tests covering `Table`, `TreeView`, `FieldList`, `MeterBar`, `format_bytes`, `format_digest`, `truncate_width`. All 7 pass.
2. `cargo test -p telos-cli --test driver`:
   - All 5 integration tests (`compile_state_reuses_generation_and_preserves_output_on_failure`, `compile_check_inspect_verify_and_run_from_explicit_inputs`, `authority_and_usage_failures_have_distinct_statuses`, `doc_renders_from_artifact_without_source_and_from_source_with_checks`, `doc_check_reports_dangling_unknown_parameter_and_unclosed_fence`) pass.
3. `cargo test -p telos-cli --test inspect_cli`:
   - 12 comprehensive integration tests covering all 28 subcommands on `artifacts/universe.telosc` under both `--format human` and `--format json`, verifying `telos.artifact-inspection/v1` envelope schemas and exit codes (`ExitClass::Usage = 2`, `ExitClass::Io = 6`). All 12 pass.
4. Live manual CLI verification against `artifacts/universe.telosc`:
   - `telos inspect artifacts/universe.telosc` (defaults to `summary`)
   - `telos inspect artifacts/universe.telosc header --format json`
   - `telos inspect artifacts/universe.telosc check`
   - `telos inspect artifacts/universe.telosc explain Array`
   - `telos inspect artifacts/universe.telosc disassemble Array`
   - `telos inspect artifacts/universe.telosc diff artifacts/universe.telosc`
   - `telos inspect artifacts/universe.telosc api-diff artifacts/universe.telosc`
   - `telos inspect artifacts/universe.telosc size-diff artifacts/universe.telosc`

## 5. Status & Next Actions

Checkpoint `CLIT002.C1` is **COMPLETE** and verified under `FOCUSED_TESTED`. All 28 inspection subcommands, presentation primitives, demand-driven lazy loading, typed JSON schemas, error classification, and regression/integration tests are delivered.
