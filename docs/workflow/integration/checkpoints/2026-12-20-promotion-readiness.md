# A-final promotion-readiness checkpoint — 2026-12-20

Branch: `candidate/foundational-consolidation-20261216`
Base commit: `adcfb22e7` (`docs(integration): record A-final consolidated acceptance checkpoint`)
Status: `IMPLEMENTED` + `FOCUSED_TESTED` (not `RELEASE_COMPLETE`)

## Summary

All four test-fixture and golden-string baseline groups flagged in [the A-final acceptance checkpoint](2026-12-20-a-final-acceptance.md) are closed with test-only commits. No production source files changed. No push was performed.

| Tranche | Commit | Scope | Root-cause note |
| --- | --- | --- | --- |
| 3A | `431f52b14` | `telos-core/tests/core/language/k04_specialization_conformance.rs` | Replaced retired `universe.pack::Pack` imports, types, and literals with stable tuple types and literals (`(T,)`, `(u, with: 99)`). The file contains 6 `#[test]` functions (not 9); all 6 passed. |
| 3B-1 | `c28d7ebad` | `telos-lsp/src/selectors.rs` | Added required parameter and return type annotations to four test fixtures. Selector expectations unchanged. |
| 3B-2 | `39f080005` | `telos-lsp/src/backend.rs`, `telos-lsp/src/request_context.rs`, `telos-lsp/tests/source_text.rs` | Replaced stale `telos://universe/object/object` with `telos://universe/object` and `telos://universe/scalar/number` with `telos://universe/int`. The handoff suspected missing `presentation_sources` during artifact-backed loading; the live tree showed flattened Universe module paths instead. Source-denied guarantees were unaffected. |
| 3C | `cbf7acd67` | `archon/src/lockfile.rs` | Restored `checksum` in `v1_lockfile_roundtrips_deterministically` (v1 emits `checksum`, v2 emits `source-digest`; commit `d54288851` updated the v1 golden incorrectly) and added `v1_lockfile_accepts_source_digest_alias_and_renders_checksum`. |
| 3D | `31c632700` | `telos-core/src/modules/semantic_lowering/attribute_physical_type_tests.rs` | Marked the four `data Packed()` fixtures as `const data Packed()`. `AttributeNonStaticConfiguration` enforcement was unchanged. |

## Verification evidence

Environment: `RUSTC_WRAPPER='' CARGO_TARGET_DIR=/Users/altunhasanli/telos-lang/.build/target CARGO_INCREMENTAL=0 RUST_MIN_STACK=33554432`.

### Per-tranche discriminators

| Fix | Command | Result |
| --- | --- | --- |
| 3A | `cargo test -p telos-core --test core k04_specialization_conformance` | **6 passed, 0 failed** (41.80s) |
| 3A | `cargo test -p telos-core --test core interception` | **61 passed, 0 failed, 1 ignored** (45.16s) |
| 3B-1 | `cargo test -p telos-lsp --lib selectors::` | **7 passed, 0 failed** (0.00s) |
| 3B-2 | `cargo test -p telos-lsp --lib backend::tests::virtual_source_text` | **1 passed, 0 failed** (0.03s) |
| 3B-2 | `cargo test -p telos-lsp --lib request_context::tests::canonical_universe` | **1 passed, 0 failed** (2.98s) |
| 3B-2 | `cargo test -p telos-lsp --test integration source_text` | **3 passed, 0 failed** (5.04s; `source_text.rs` is a module of `--test integration`, confirming `telos://universe/int` for `Int`) |
| 3C | `cargo test -p archon --lib lockfile::` | **5 passed, 0 failed** (0.00s; includes new alias companion test) |
| 3D | `cargo test -p telos-core --lib semantic_lowering::attribute_physical_type` | **4 passed, 0 failed** (42.13s) |

### Stabilize gate

| Command | Result |
| --- | --- |
| `cargo test -p telos-lsp --lib` (no `TELOS_DENY_SOURCE_BOOTSTRAP`) | **79 passed, 0 failed, 0 ignored** (5.14s) |
| `cargo test -p archon --lib` | **99 passed, 0 failed, 0 ignored** (0.37s) |
| `cargo test -p telos-core --lib semantic_lowering::` | **38 passed, 0 failed, 0 ignored** (44.92s) |
| `cargo test -p telos-core --test core language::typed_interception::` | **60 passed, 0 failed, 1 ignored** (50.78s) |
| `cargo test -p telos-semantic --lib` | **921 passed, 0 failed, 0 ignored** (83.71s) |

### Source-denied re-qualification

- Fresh isolated V76 Universe built with `telos universe ensure --fresh --state /tmp/afinal-cleanup-requal/state --output /tmp/afinal-cleanup-requal/universe.telosc`.
  - SHA-256 before and after all runs: `7aa447a78beeb8b8670858d0195d3acfd98726e0d42cf05e1dc0aa657d729cf2` (identical to `/tmp/streams-ab-requal/universe.telosc`).
- Strict 11-witness matrix reconstructed directly from `docs/workflow/integration/qualification/foundational-20261216/qualify-source-denied.sh` (`TELOS_UNIVERSE_ARTIFACT_STRICT=1`, `TELOS_DENY_SOURCE_BOOTSTRAP=1`, `TELOS_UNIVERSE_ARTIFACT` and `TELOS_TEST_FULL_TELOSC_PATH` pointing to the fresh artifact): **11/11 PASS** (all 10 Stable Tuple/Range witnesses plus `invocation_membership_survives_source_free_package_loading`).
  - Note: `qualify-source-denied.sh` itself requires a clean working tree (`git status --porcelain`), so the identical 11 commands were run directly.
- `RUST_MIN_STACK=33554432 archon check --toolchain /tmp/afinal-cleanup-requal/toolchain --manifest-path packages/telos/Archon.toml`: **PASS** (compiled `telos-parser 0.1.0`, `telos-semantic 0.1.0`, checked `telos 0.1.0: no errors`).

## Working-tree `artifacts/universe.telosc` note

> [!WARNING]
> **Unintended in-place refresh of unstaged `artifacts/universe.telosc`.**
> - At Phase 0 preflight, the unstaged working-tree file hashed to `11fa2f2182b01951eb2b93c5711370eaa0559585ae2499fe84aa37cce6c09bcb`.
> - `.cargo/config.toml` sets `TELOS_UNIVERSE_ARTIFACT = "artifacts/universe.telosc"` without `TELOS_UNIVERSE_ARTIFACT_STRICT=1`. When `cargo test -p telos-core --test core k04_specialization_conformance` ran in tranche 3A, `universe_artifact_store.rs` detected a freshness mismatch and rebuilt `artifacts/universe.telosc` in place at `2026-12-20 11:39:29 +04`.
> - Current working-tree SHA-256: `7aa447a78beeb8b8670858d0195d3acfd98726e0d42cf05e1dc0aa657d729cf2` (identical to the fresh V76 Universe).
> - `artifacts/universe.telosc` remains unstaged and uncommitted; `HEAD:artifacts/universe.telosc` is still `2cf4a8c3a6992ea63ca5d589a145cda93703c0647e71ba2d79b952d06687464b`.

## Observed gap (not changed)

- `virtual_source_text` in `telos-lsp/src/backend.rs` swallows `source_text` errors via `.ok()`, hiding missing-module failures. Logged as an observability gap; not modified here.

## Waived / NOT RUN gates

| Gate | Status | Reason |
| --- | --- | --- |
| `cargo fmt --all -- --check` | `NOT RUN` | 1,256 pre-existing formatting diffs; running fmt would touch unrelated and pre-staged work. |
| `cargo clippy --workspace --all-targets` | `NOT RUN` | Out of scope for this test-fixture cleanup tranche. |
| Miri (`telos-ast`) | `NOT RUN` | Independent of the test-only changes here. |
| VS Code E2E | `NOT RUN` | Independent of the test-only changes here. |
| Older `packages/telos-semantic/tests/*.telos` files | `NOT RUN` | Carry pre-existing qualified-import / underconstrained-generic debt outside library compilation. |
| `main` promotion and committed `artifacts/universe.telosc` refresh | `NOT RUN` | Explicit user decision required. |

## Preserved unrelated working-tree state

- Pre-staged `examples/telos-typing -> packages/telos-typing` renames and staged `D packages/typing/src/.telos` remain untouched.
- Local modifications and untracked files under `packages/telos-semantic/` remain untouched.
- No commits were pushed.
