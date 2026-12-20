# A-final consolidated acceptance checkpoint — 2026-12-20

Branch: `candidate/foundational-consolidation-20261216`
Base commit: `c3cf4fbd1` (2,691 commits ahead of `main` at `0caa5bfd1`)
Disk space (`/System/Volumes/Data`): ~20 GiB free (96% used)

## Artifact provenance

- **Fresh isolated V76 Universe:** `/tmp/streams-ab-requal/universe.telosc`
  - SHA-256: `7aa447a78beeb8b8670858d0195d3acfd98726e0d42cf05e1dc0aa657d729cf2` (verified identical before and after all acceptance runs).
- **Protected `artifacts/universe.telosc`:** untouched and unstaged.
  - SHA-256: `11fa2f2182b01951eb2b93c5711370eaa0559585ae2499fe84aa37cce6c09bcb`.

## Consolidated acceptance matrix

### Passing gates

| Gate | Command / Scope | Result |
| --- | --- | --- |
| AF1 | `cargo test -p telos-semantic --lib` (default) | **921 passed, 0 failed, 0 ignored** (37.51s) |
| AF2 | `cargo test -p telos-semantic --lib --features perf-observability` | **923 passed, 0 failed, 0 ignored** (38.01s) |
| AF3 | `cargo test -p telos-compiler-artifact --lib` | **76 passed, 0 failed, 1 ignored** (0.01s) |
| AF4 (Workstream C) | `telos-core --test core` `language::typed_interception::` | **60 passed, 0 failed, 1 ignored** (`emit_production_interception_traces`) |
| Strict source-denied matrix | 11-witness matrix (`TELOS_UNIVERSE_ARTIFACT_STRICT=1`, `TELOS_DENY_SOURCE_BOOTSTRAP=1`) against fresh V76 Universe | **11/11 PASS** (10 Stable Tuples/Range + `invocation_membership_survives_source_free_package_loading`) |
| Self-hosted semantic package | `archon check --manifest-path packages/telos/Archon.toml` against fresh V76 Universe | **PASS** (`telos-parser 0.1.0`, `telos-semantic 0.1.0` 68 modules, `telos 0.1.0`) |
| Release-gate validator | `scripts/validate_release_gate.py --check-tdrs --check-schemas` + `test_validate_release_gate.py` (`jsonschema>=4,<5`) | **PASS** (inventory V76 clean; 12/12 unit tests) |

### Failing / pre-existing baseline items surfaced in A-final

| Area | Failing tests | Root cause |
| --- | --- | --- |
| `telos-core --test core` (`k04_specialization_conformance`) | 1 (`interception_preserves_specialized_owner_and_conformance_evidence`) | Unmigrated test helper imports retired `from universe.pack import Pack` (`'pack' in project 'universe' is private`). |
| `telos-lsp --lib` (73/79) | 4 in `selectors::tests::*` | Pre-existing unannotated method/getter test fixtures (parser now requires explicit parameter and `-> Type` annotations). |
| `telos-lsp --lib` | 2 (`backend::tests::virtual_source_text_serves_canonical_builtin_module`, `request_context::tests::canonical_universe_presentation_text_is_an_exact_source`) | Canonical builtin presentation source unavailable in current snapshot publication path. |
| `archon --lib` (97/98) | 1 (`lockfile::tests::v1_lockfile_roundtrips_deterministically`) | v1 lockfile renderer emits `checksum` while the golden string expects `source-digest`. |
| `telos-core --lib` (`attribute_physical_type_tests`) | 4 fixtures | Pre-existing `data Packed` fixtures require `const data Packed` (`AttributeNonStaticConfiguration`). |

### Unexecuted before `main` promotion

- Workspace-wide `cargo fmt --all -- --check` (1,256 pre-existing diffs), workspace-wide `cargo clippy`, Miri (`telos-ast`), and VS Code E2E.
- Explicit user promotion decision for `main` (and canonical `artifacts/universe.telosc` refresh).
