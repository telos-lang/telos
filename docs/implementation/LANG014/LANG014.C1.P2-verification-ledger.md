---
id: LANG014.C1.P2
kind: verification-ledger
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# LANG014.C1.P2 Verification Ledger

## Passing evidence

| Surface | Command | Result | Evidence |
|---|---|---|---|
| Affected crates | `RUSTFLAGS='' cargo check -j 2 -p telos-ast -p telos-modules -p telos-semantic -p telos-core -p telos-lsp --lib --tests` | PASS | The P11-P13 Rust surfaces compile together. |
| CLI inspector | `RUSTFLAGS='' cargo check -j 2 -p telos-cli --lib --tests` | PASS | Inspection decodes module worlds through the schema-7 compatibility reader. |
| Runtime behavior | `RUSTFLAGS='' cargo test -j 2 -p telos-core --lib finalized_runtime_read_tests:: -- --nocapture` | PASS, 6 tests | Hidden receiver, resolved invocation, holder/projection dispatch, lazy constants, and GC survival. |
| Semantic module surface | `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib module_functions::tests -- --nocapture` | PASS, 7 tests | Exact selector identity, collisions, and shared classification. |
| Completeness | `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib module_function_completeness_is_implementation_kind_aware -- --nocapture` | PASS, 1 test | Telos/native/intrinsic/foreign completeness policy. |
| Exact route product | `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib public_route_product_ignores_body_edits_but_tracks_selector_and_export_edits -- --nocapture` | PASS, 1 test | Direct `PublicExport` product fingerprints. It does not prove workspace invalidation. |
| LSP import parsing | `RUSTFLAGS='' cargo test -j 2 -p telos-lsp --lib import_completion::tests -- --nocapture` | PASS, 4 tests | Import-context parsing; selector-aware route consumption compiles. |
| Dead-code gate | `rg "try_module_export_send|module_value_exports|resolve_module_export_symbol|project_package_module_world_v6" telos-modules/src telos-semantic/src telos-core/src telos-lsp/src` | PASS, 0 matches | Retired production paths are absent. |
| Diff hygiene | `git diff --check` | PASS | No whitespace errors in the work unit. |

## Active blockers

### G1: Schema-7 linked-route authority

`ModuleWorldV7` persists unlinked `ImportedLocal`, `ReExport`, and `Module`
recipes. `load_module_world_v7` needs canonical `LinkedModuleRouteTarget` values,
skips those variants, and then rejects route-map mismatch. Source-denied exact
aliases and re-exports are therefore not accepted.

Status: architectural consultation required. Do not infer a canonical target
from a base name or silently rerun source linking.

### G2: Workspace-level exact-route invalidation

The direct query test proves exact product fingerprint behavior only.
`contribution_delta` does not consume the separate module-function
signature/body fingerprint maps, and no provider/consumer session regression
proves invalidation for selector, export, alias, or newly appearing routes.

Status: semantic/incremental consultation required before changing roots or
widening invalidation.

## Deferred live-tree blockers

- `packages/universe/src/unsupported.telos` declares
  `export intrinsic unsupported() -> Never` without executable authority. The
  user explicitly requires that it remain unsupported.
- `packages/universe/src/message.telos` has conflicting `Message` declarations.
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib artifact::export:: --
  --nocapture` ran 25 tests: 16 passed and 9 failed on existing parser,
  canonical generic-kind, and constraint-order fixtures.
- `cargo fmt --all -- --check` reports pre-existing formatting drift outside
  LANG014, including `archon`.

## Classification

The current state is `PARTIAL` and `FOCUSED_TESTED`. G1 and G2 prevent an
`IMPLEMENTED` classification. The Universe and fixture failures prevent broad
certification but are not substitutes for resolving the active blockers.
