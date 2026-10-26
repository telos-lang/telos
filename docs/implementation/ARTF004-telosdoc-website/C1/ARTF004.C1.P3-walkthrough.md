# ARTF004.C1.P3 — Walkthrough

Recorded 2026-10-26. Branch `main`, uncommitted working tree.

This walkthrough replaces an earlier one that described P3 as complete. P3 is
partial. The state, blockers, and next steps are in
[ARTF004.C1.P3-handoff.md](ARTF004.C1.P3-handoff.md) and
[CHECKPOINT.md](CHECKPOINT.md) "P3 status".

## What landed

| Area | Location | Change |
|---|---|---|
| Built-in Universe authority | `phalcom-modules/src/manifest.rs` | `ManifestAuthority` and `manifest_authority_for`. Only the compiler's own Universe root manifest is `CompilerBuiltin`. Reserved namespaces stay closed for everything else. |
| Authority use | `archon/src/build.rs`, `phalcom-modules/src/manifest.rs` | Archon and `Manifest::load_file` share one policy. |
| Semantic API surface | `phalcom-semantic/src/api_surface.rs` | Declarations and members enumerated from the semantic snapshot, independent of doc comments. Real kinds, typed signatures, `Inherits` and `ConformsTo` edges. |
| Presentation payload | `phalcom-compiler-artifact/src/presentation.rs` | Payload carries API symbols, signatures, and relationships. Still version 1. |
| Artifact projection | `phalcom-core/src/modules/package_artifact.rs` | Projects the API surface into the presentation section on package build. |
| Bundle | `telos-doc-site/src/bundle.rs` | Signature tokens with type links, relationship graph, and inverse `subclasses` and `implementedBy` lists. |
| React schema and routes | `apps/telos-docs/src/schema/api-docs.ts`, both `api.$symbol` routes | Optional-defaulted fields. Subclass and implementer lists render next to superclass and conformances. |
| Archon doc | `archon/src/cli.rs` | Toolchain Universe included by default. `--no-universe` opts out. A Universe artifact without documentation prints a warning and is skipped. |

## Verification (2026-10-26)

Commands run on the working tree, with results:

| Gate | Command | Result |
|---|---|---|
| G1 manifest authority | `cargo test -p phalcom-modules --test manifest_authority` | 7 passed |
| G2 API surface | `cargo test -p phalcom-semantic --test semantic api_surface` | 1 passed |
| Semantic documentation | `cargo test -p phalcom-semantic --test semantic documentation` | 5 passed |
| G3 presentation | `cargo test -p phalcom-compiler-artifact --test presentation_test` | 6 passed |
| G3 bundle | `cargo test -p telos-doc-site` | 45 + 37 passed, 1 ignored (scale probe), 7 passed; 0 failed |
| G4 source-free | `cargo test -p phalcom-core --test core package_documentation` | 1 passed (about 124 s) |
| G5 Archon doc | `cargo test -p archon --test vertical doc_` | 5 passed (about 126 s) |
| Frontend | `npm --prefix apps/telos-docs test` | 6 passed |
| Frontend types | `npm --prefix apps/telos-docs run typecheck` | No errors |
| Rustdoc | `cargo doc --no-deps` on touched crates | No missing-docs warnings in touched files |
| Clippy | `cargo clippy` on touched crates | `api_surface.rs` clean. Remaining warnings in touched files are pre-existing `Err`-variant size lints. |

Not verified:

- `archon check packages/universe`. Fails with a semantic lowering error (CHECKPOINT blocker 1).
- `archon doc` run from the Universe root.
- Rendered output in a browser. The new subclass and implementer lists are typechecked but not viewed.
- Relationship parity between source and artifact. G4 covers retained documentation only.

## Formatting

The earlier pass ran rustfmt with the wrong layout, which churned about 1,500 lines
in files that only needed small changes. The churn is reverted: each modified file
is rebuilt from HEAD and keeps only hunks that change meaning. `cargo fmt --check`
is not a usable gate here, since `main` already fails it in 151 places.

## Residual risks

- Live-mode builds read the Universe root from an environment override
  (`universe_source_root`). A developer who sets that override can point builtin
  authority at another manifest. The override exists for compiler development.
  Authority is still tied to the compiler's own root, not to a filename or working
  directory.
