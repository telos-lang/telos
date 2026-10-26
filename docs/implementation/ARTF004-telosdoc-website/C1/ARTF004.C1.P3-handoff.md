# ARTF004.C1.P3 — Handoff

Recorded 2026-10-26, after commit `cb6f3bf6b`. This file replaces the earlier handoff. It describes the state at that commit. Re-check it against `git log` and `git status` before you rely on it.

## 1. Snapshot

- Branch `main`. HEAD `cb6f3bf6b docs(telosdoc): correct P3 status to partial`.
- Commit `862941cad feat(telosdoc): upgrade compiler-backed API documentation` is below it. It landed under the user's git identity and captures most of the P3 Rust work. Do not rewrite it.
- **Uncommitted work by another writer.** `telos-doc-site/src/bundle.rs` and `telos-doc-site/tests/acceptance.rs` were modified after `cb6f3bf6b`, and this agent did not make those edits. The change adds a `resolvable` set. A signature token keeps its `target` only when the bundle publishes that symbol, so unresolved external types become plain text. It adds the test `bundle_drops_signature_targets_it_cannot_resolve` and changes one existing assertion: `core.Int` is now unlinked. Do not stage, revert, or fold this change into your own commits. Ask the user who owns it (see section 11).
- Everything else is committed. Check with `git status --short`.

## 2. Goal and proposal essentials

P3 is the in-place upgrade of Telosdoc into a compiler-backed semantic API documentation system. The source is the Telosdoc 2.0 architecture proposal. That proposal was given in conversation and is **not in the repository**. Section numbers in this file (§8.4, §16.3, and so on) refer to it. If you need it durably, ask the user to commit it (section 11).

Invariants from the proposal that this work must keep:

- **API-I1 Enumeration completeness.** Every eligible declaration appears once, documented or not.
- **API-I2 Semantic authority.** Kinds, types, bounds, inheritance, and conformance come from the compiler. Never infer them from Markdown or display text.
- **API-I3 Stable identities.** Display names are never sufficient as identity.
- **API-I4 Source/artifact equivalence.** Source and a compatible `.telosc` give equivalent API documentation.
- **API-I5 Complete relationships.** Every edge has valid endpoints and an explicit kind.
- **API-I7 Link correctness.** No silent first-match. An unresolved link is an explicit state.
- **API-I9 Universe is toolchain-owned.** It is not an ordinary package claiming a reserved namespace.
- **Versioning.** The `PRESENTATION` payload version and the `ApiDocBundle` JSON version are separate numbers (§8.2).

## 3. Slice status

Full detail is in [CHECKPOINT.md](CHECKPOINT.md) under "P3 status".

| Slice | State | Remaining |
|---|---|---|
| 1. Universe authority | PARTIAL | `archon check packages/universe` fails (B1). |
| 2. Semantic API surface | PARTIAL | `ApiTypeExpr` tree, generic bounds and `where` clauses, `--private` visibility policy. |
| 3. Relationships and artifact schema | PARTIAL | `Overrides`, witness and member-origin edges, endpoint validation, `PRESENTATION` v2, source-free relationship parity, stable references (gap G3). |
| 4. Bundle v2 and renderer | PARTIAL | Bundle still schema 1. No Shiki Telos highlighting. Not checked in a browser. |
| 5. Universe and multi-package | PARTIAL | Default inclusion is implemented. The Universe artifact has no documentation (B2), so Universe is skipped with a warning. |
| 6. Completeness and performance | NOT STARTED | Search, coverage from the inventory, `doc.api.*` diagnostics, determinism proof, incremental invalidation, performance baselines. |

## 4. Verified state at handoff

Gate results from `cb6f3bf6b`. Re-run them before you trust them. The telos-doc-site counts predate the uncommitted change in section 1.

| Gate | Command | Result |
|---|---|---|
| G1 manifest authority | `cargo test -p phalcom-modules --test manifest_authority` | 7 passed |
| G2 API surface | `cargo test -p phalcom-semantic --test semantic api_surface` | 1 passed |
| Semantic documentation | `cargo test -p phalcom-semantic --test semantic documentation` | 5 passed |
| G3 presentation | `cargo test -p phalcom-compiler-artifact --test presentation_test` | 6 passed |
| G3 bundle | `cargo test -p telos-doc-site` | 45 + 37 passed (1 ignored, scale probe) + 7 passed |
| G4 source-free | `cargo test -p phalcom-core --test core package_documentation` | 1 passed (about 2 min) |
| G5 Archon doc | `cargo test -p archon --test vertical doc_` | 5 passed (about 2 min) |
| Frontend | `npm --prefix apps/telos-docs test` | 6 passed |
| Frontend types | `npm --prefix apps/telos-docs run typecheck` | No errors |

Rustdoc is clean on touched crates. Clippy is clean on `phalcom-semantic/src/api_surface.rs`. Other clippy findings in touched files are pre-existing (`Err`-variant size lints).

## 5. Blockers

### B1. Semantic lowering rejects a variadic type form in an alias

**Symptom.** `archon check packages/universe` passes manifest validation and then fails:

```text
archon: universe: portable executable validation error: semantic update failed: failed to publish canonical static program for DeclarationId { ... name: "CompletePack" }: Validation(ReferentialIntegrity("unresolved type form expression"))
```

**Minimal repro.** Not Universe-specific. This reproduces from an ordinary package. Create the three files below in a scratch directory, then run the command.

`Archon.toml`:

```toml
[package]
name = "repro"
namespace = "repro"
version = "0.1.0"

[lib]
root = "repro"
```

`src/package.ph`:

```text
expose .repro

from .repro import Pack2, CompletePackProbe

export Pack2, CompletePackProbe
```

`src/repro.ph`:

```text
data Pack2<***Es>(***Es)

type CompletePackProbe<T: Type> = Pack2<***: T>

export Pack2, CompletePackProbe
```

```bash
./target/debug/archon check --toolchain . --manifest-path <dir>/Archon.toml
```

Expected today: the `unresolved type form expression` error above. Re-verified at handoff time.

**Control.** This checks clean. The alias uses an imported `Pack`, with `from universe.collections.pack import Pack` and `type CompletePackProbe<T: Type> = Pack<***: T>`. The trigger is a variadic data type declared in the same module as the alias.

**Where the error comes from.**

- `phalcom-semantic/src/artifact/operational.rs` (about line 257), the `Expr::TypeForm` arm of lowering. It looks up the body's recorded expression analysis by `analysis.range == expr.range()`. If nothing matches, it returns `unresolved type form expression`. `checked_application_for_range` also returns nothing for this range.

**Leads. Unverified.** This agent did not confirm any of them.

- `phalcom-semantic/src/checker/expression.rs` (about line 1159), the checker's `Expr::TypeForm` arm. It tries `analyze_checked_static_application` first (line 1635). That returns `None` when `resolve_static_definition_name` does not resolve the name. It then tries `analyze_checked_proof_predicate` and `resolve_type_form`.
- `phalcom-semantic/src/checker/static_body.rs` (about line 711). Alias bodies are rebuilt as `Expr::TypeForm(Box::new(annotation.clone()))` and passed to `analyze_expression`. First check whether the range recorded there matches the range lowering queries. Check `annotation.range` against the `Expr`'s range.
- Dump `body.expressions` for the `CompletePackProbe` body during lowering. That settles which range is recorded and which is queried.

**Acceptance.** The repro checks clean. `archon check packages/universe` checks clean. `archon doc --manifest-path packages/universe/Archon.toml --toolchain .` succeeds from the Universe root.

### B2. The committed Universe artifact has no documentation

- `artifacts/universe.telosc` has no `PRESENTATION` section. `load_artifact_presentation` (`phalcom-core/src/modules/package_documentation.rs`, line 43) returns `None`.
- The canonical Universe build, `build_full_universe_telosc` (`phalcom-core/src/modules/canonical_artifact.rs`, line 483), does not project API documentation. Package builds do (`phalcom-core/src/modules/package_artifact.rs`). Use that as the model.
- Regeneration goes through `build_universe_artifact` and `regenerate_universe_artifact` (`phalcom-core/src/modules/universe_artifact_store.rs`, lines 142 and 343). The store's own hint is `telos universe ensure --state <dir> --output artifacts/universe.telosc`. `artifacts/universe.telosc.lock` exists and is empty.
- **Today's effect.** `archon doc` prints a warning and leaves Universe out of the site. The text is in `archon/src/cli.rs`, in `doc_build`. The test `doc_no_universe_omits_the_toolchain_universe` in `archon/tests/vertical.rs` covers `--no-universe`. The default-path test asserts only the package bundle, because the artifact has no documentation.
- **After the fix.** Regenerating a committed binary needs a review of the artifact diff. Add a positive vertical test that the default build writes `universe-0.1.0.json`. Re-run the `doc_` suite and G4.

## 6. Gaps not yet started

- **G1. Relationship targets are display names.** Edges use `module.Name` strings. Proposal §8.4 forbids this for cross-package links. Needs a stable reference design before any cross-package navigation.
- **G2. Source-free parity for relationships.** G4 covers retained documentation only. Proposal §16.3 needs a source-versus-artifact equivalence test that includes inheritance and conformance edges.
- **G3. Stable symbol references.** Proposal §8.4. Blocks G1 and cross-package links.
- **G4. Relationship kinds.** `Overrides`, witness, and member-origin edges are not emitted.
- **G5. Schema versions.** `PRESENTATION` v2 and `ApiDocBundle` schema 2 are not implemented.
- **G6. Slice 6.** Search, coverage from the inventory, diagnostics, determinism, incremental invalidation, performance baselines.
- **G7. Browser check.** Subclass and implementer lists typecheck but have not been viewed. Start a dev server for `apps/telos-docs` and check both symbol routes.
- **G8. Residual risk.** `universe_source_root` honors a live-mode environment override. See section 7.

## 7. Decisions already taken (do not redo)

- **Universe documentation missing: warn and skip, do not fail.** A hard error would break `archon doc` on the committed toolchain, which is a regression against `main`.
- **Built-in authority is canonical path equality** with the compiler's own Universe root, in `manifest_authority_for` (`phalcom-modules/src/manifest.rs`). It is not based on a directory name, a working directory, or a manifest flag. Archon and the project loader share it. A copy of the manifest elsewhere stays `Ordinary` and is rejected. Residual risk: in live mode, the environment override moves that root. This is accepted for now. Revisit it (section 11).
- **Inverse `subclasses` and `implementedBy` are derived in the bundle** (`telos-doc-site/src/bundle.rs`, `sorted_ids`), not stored by the compiler. The relationship list stays the source of truth.
- **No `cargo fmt`.** `main` is hand-formatted and fails `cargo fmt --check` in 151 places. An earlier pass re-wrapped whole files and churned about 1,500 lines. The reflow was reverted by comparing hunks with whitespace and trailing commas normalized. Keep new code in the file's own style.
- **Relationship targets stay display strings for now.** This is a known gap (G1), not a hidden one.

## 8. Working rules

- **Verify against git, not notes.** This file, the checkpoint, and the walkthrough all go stale. Run `git log --oneline -3` and `git status --short` first.
- **Commit narrowly.** Run `git diff --cached --stat` before every commit, and always commit with `git commit -- <paths>`. Never use `git add -A` or `git commit -a`. Other writers in this tree stage and commit on their own schedule.
- **Stay on `main`.** Do not create branches or worktrees in this checkout. Concurrent sessions share the tree. See the memory note `phalcom-concurrent-session-hazards`.
- **Rustdoc is mandatory.** Every public item needs `///`, and every crate and module needs `//!`. See `docs/workflow/rust-documentation-guidelines.md`. CLAUDE.md cites the old path, so it is out of date.
- **Graphify.** After code edits, run `graphify update .` (CLAUDE.md). A commit hook may also rebuild the graph in the background.
- **Long gates.** G4 and the `doc_` suite each take about 2 minutes. Run them in the background if they will exceed that.
- **Docs in full prose.** Chat can be terse. Files under `docs/` are not.

## 9. Verification commands

```bash
cargo test -p phalcom-modules --test manifest_authority
cargo test -p phalcom-semantic --test semantic api_surface
cargo test -p phalcom-semantic --test semantic documentation
cargo test -p phalcom-compiler-artifact --test presentation_test
cargo test -p telos-doc-site
cargo test -p archon --test vertical doc_
cargo test -p phalcom-core --test core package_documentation
npm --prefix apps/telos-docs test
npm --prefix apps/telos-docs run typecheck
cargo build -p archon
./target/debug/archon check --toolchain . --manifest-path packages/universe/Archon.toml
```

The last command reproduces B1 for the Universe root.

## 10. Next steps, in order

1. **B1.** Find which range the alias body records and which range lowering queries (section 5 leads). Fix the mismatch. Acceptance: the repro checks clean, and so does `archon check packages/universe`. Then `archon doc` from the Universe root succeeds.
2. **B2.** Project API documentation into the canonical Universe build. Regenerate `artifacts/universe.telosc`. Add the positive default-inclusion test. Acceptance: default `archon doc` on the repo toolchain includes `universe-0.1.0.json` with no warning.
3. **Settle the uncommitted `telos-doc-site` change** (section 1) with its owner. Land it or drop it.
4. **Design stable symbol references** (G3) before any cross-package work. Write the design down first.
5. **Source-free relationship parity** (G2). Extend G4 to cover inheritance and conformance edges.
6. **Schema versions** (G5). Separate `PRESENTATION` v2 and bundle schema 2 with independent version numbers.
7. **Browser check** (G7).
8. **Slice 6** (G6).

## 11. Open questions for the user

- Who owns the uncommitted `telos-doc-site` change? Is the `core.Int` unlink (an existing assertion now changed) acceptable?
- Should the regenerated `artifacts/universe.telosc` ship in the B2 change, or in its own commit?
- Keep the live-mode environment override for the Universe root, or remove it?
- Commit this handoff? It is uncommitted as written.
- Should the Telosdoc 2.0 proposal be committed to the repo, so its section references resolve for future agents?

## 12. Files that carry P3

| Area | File |
|---|---|
| Manifest authority | `phalcom-modules/src/manifest.rs`, `phalcom-modules/src/lib.rs`, `phalcom-modules/tests/manifest_authority.rs`, `archon/src/build.rs` |
| API surface | `phalcom-semantic/src/api_surface.rs`, `phalcom-semantic/src/lib.rs`, `phalcom-semantic/tests/semantic/documentation.rs` |
| Presentation | `phalcom-compiler-artifact/src/presentation.rs`, `phalcom-compiler-artifact/tests/presentation_test.rs`, `phalcom-core/src/modules/package_artifact.rs` |
| Bundle | `telos-doc-site/src/bundle.rs` (uncommitted, see section 1), `telos-doc-site/tests/acceptance.rs` |
| Archon | `archon/src/cli.rs`, `archon/src/build.rs`, `archon/Cargo.toml`, `archon/tests/vertical.rs` |
| React | `apps/telos-docs/src/schema/api-docs.ts`, `apps/telos-docs/src/routes/api.$symbol.tsx`, `apps/telos-docs/src/routes/packages.$package.$version.api.$symbol.tsx` |
| Status | `C1/CHECKPOINT.md`, `STATUS.md`, `C1/ARTF004.C1.P3-telosdoc-2.0-in-place-upgrade.md`, `C1/ARTF004.C1.P3-walkthrough.md`, this file |
