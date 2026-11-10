---
id: LANG014.C1.P2
kind: walkthrough
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# LANG014.C1.P2 Interim Walkthrough

## Outcome

P2 implemented module functions across exact selector authority, semantic
resolution, compiler lowering, runtime execution, dynamic dispatch, package
artifacts, reflection, LSP completion, and incremental query products.

Focused tests pass, but the plan is not complete. Final review found that schema
7 cannot reconstruct canonical linked targets for imported-local, re-exported,
or module routes, and the P13 regression does not prove workspace-level
invalidation. Canonical Universe bootstrap also remains blocked by the accepted
bodyless `unsupported()` intrinsic and conflicting `Message` declarations.

## Architecture

- TDR-0107 defines the hidden canonical module receiver and exact-selector
  collision rule.
- `LinkedModuleInterface.routes` is the public capability authority. Semantic
  consumers record `PublicExport(module, selector.encode())` dependencies.
- Static module calls lower through `ResolvedInvocationSpec` to
  `InvokeResolvedAssociated`. Module functions receive the canonical
  `ModuleObject` in hidden local slot 0; source `self` remains unavailable.
- Each module owns a synthetic behavior class. Authored module methods and
  generated binding, constant, module, and forwarding projections use ordinary
  class lookup and method activation for dynamic sends.
- Exact static reads bypass dynamic dispatch. Compound static constants are
  materialized on first read and then cached.
- Native declaration-only functions bind registered primitive methods by exact
  callable identity. Unregistered native, intrinsic, and foreign declarations
  remain incomplete.
- Package artifacts persist unlinked selector routes in `ModuleWorldV7`. The
  compiler artifact reader decodes schemas 2-7 through the V7 lifting path. It
  cannot yet reconstruct canonical linked targets for imported-local,
  re-exported, or module routes. The canonical Universe artifact schema was not
  changed.
- Package semantic worlds include module-behavior callable signatures and type
  roots.
- LSP selective import completion reads public routes and displays canonical
  selector spelling.
- Public route products ignore body-only edits and change for selector or export
  edits.

## P11-P14 Files

- `telos-core/src/modules/package_artifact.rs`
- `telos-core/src/modules/telosc_compiler_wire.rs`
- `telos-core/src/modules/package_documentation.rs`
- `telos-core/tests/core/modules/package_artifact.rs`
- `telos-core/tests/core/modules/package_acceptance.rs`
- `telos-core/tests/core/modules/package_chain_support.rs`
- `telos-core/tests/core/modules/package_documentation.rs`
- `telos-cli/src/inspect/loader.rs`
- `telos-modules/src/compiler_artifact.rs`
- `telos-modules/src/lib.rs`
- `telos-semantic/src/artifact/roots.rs`
- `telos-semantic/src/artifact/export.rs`
- `telos-semantic/src/db/query.rs`
- `telos-semantic/src/session.rs`

Earlier P2 tasks changed the semantic, compiler, VM, holder, projection,
reflection, static-constant, and artifact-capture paths listed in
`CHECKPOINT.md`.

## Test changes

- Fixed `module_function_completeness_is_implementation_kind_aware` to construct
  parser-recovery-only Telos and foreign declarations without relying on
  parser-invalid source text.
- Added
  `public_route_product_ignores_body_edits_but_tracks_selector_and_export_edits`.
- Reversed the package semantic export regression so module-behavior callable
  signatures are required.
- Updated the package artifact helper to require a schema 7 module section and
  decode `ModuleWorldV7`.

## Verification

Passed:

- `RUSTFLAGS='' cargo check -j 2 -p telos-ast -p telos-modules -p telos-semantic -p telos-core -p telos-lsp --lib --tests`
- `RUSTFLAGS='' cargo check -j 2 -p telos-lsp --lib --tests`
- `RUSTFLAGS='' cargo check -j 2 -p telos-cli --lib --tests`
- `RUSTFLAGS='' cargo test -j 2 -p telos-lsp --lib import_completion::tests -- --nocapture` (4 tests)
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib module_function_completeness_is_implementation_kind_aware -- --nocapture` (1 test)
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib public_route_product_ignores_body_edits_but_tracks_selector_and_export_edits -- --nocapture` (1 test)
- `RUSTFLAGS='' cargo test -j 2 -p telos-core --lib finalized_runtime_read_tests:: -- --nocapture` (6 tests)
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib module_functions::tests -- --nocapture` (7 tests)
- Production dead-code grep: zero matches.
- `git diff --check`

Blocked or deferred:

- Source-denied imported-local, alias, re-export, and module-route loading is an
  active implementation blocker. The current V7 wire carries unlinked recipes
  but no canonical linked target for those routes.
- Workspace-level exact route invalidation is unproven. The focused test covers
  the `PublicExport` query product, not provider/consumer session scheduling.
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib artifact::export:: -- --nocapture`: 16 passed, 9 failed on existing parser, canonical generic-kind, and constraint-order fixture failures. The changed package-export test stops on the shared canonical generic-kind failure before its assertions.
- Canonical Universe and source-denied package gates: blocked by
  `export intrinsic unsupported() -> Never` without executable authority and by
  the conflicting `Message` declarations in `packages/universe/src/message.telos`.
- `cargo fmt --all -- --check`: blocked by pre-existing workspace formatting
  drift outside LANG014. `git diff --check` is clean; no broad formatting was
  applied.

No performance benchmark suite was run. The focused runtime tests establish the
planned direct invocation, ordinary holder dispatch, lazy constant, and GC
behavior without claiming benchmark-level allocation evidence.

## Deviations

- The P11 reader migration required changing
  `telos-core/src/modules/telosc_compiler_wire.rs`, package documentation, test
  helpers, and `telos-cli/src/inspect/loader.rs` in addition to the named writer.
  Otherwise newly written schema 7 package artifacts could not be decoded by
  those consumers.
- The parser rejects foreign module functions. The completeness regression uses
  a synthetic recovered AST row to prove fail-closed behavior.
- No executable semantics, primitive, or sentinel mapping was added for
  `unsupported()`.

## Current state

`LANG014.C1.P2` remains `IN_PROGRESS`, `PARTIAL`, and `FOCUSED_TESTED` pending
architectural decisions for schema-7 linked-route authority and workspace-level
route invalidation. The independent Universe blockers remain deferred.
