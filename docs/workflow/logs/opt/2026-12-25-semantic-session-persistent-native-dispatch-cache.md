# Semantic checker — session-persistent native dispatch cache

Date: 2026-12-25
Status: MEASURED_VERIFIED (profiled warm-edit slice on `packages/cli`; broader regression and observer-off release qualification pending)
Source: `consolidation-candidate` worktree (`candidate/foundational-consolidation-20261216`), HEAD `201284b75064508405a0c8715d63218a615f0d39` plus uncommitted implementation.

## Problem and implemented change

Even with per-phase `NativeCheckingContextCache` reuse, each semantic update revision constructed fresh `NativeCheckingContextCache` instances across trait-surface checking, callable-signature checking, conformance checking, and initial body checking. On warm edits to `packages/cli`, this triggered three full native dispatch registrations per edit (`CheckerNativeDispatch`: 7.11–7.89 ms).

- `telos-semantic/src/checker/context.rs`: Added `NativeDispatchCache` holding separate complete and incomplete `NativeDispatchSnapshot` entries and `NativeCheckingContextCache::with_shared_dispatch(&mut NativeDispatchCache)` so lookups reuse the cached native dispatch snapshot while retaining all existing store-ID, monotonic count, binder-replay, and availability-authority checks.
- `telos-semantic/src/session.rs`: Stored `native_dispatch_cache: NativeDispatchCache` on `SemanticWorkspaceSession`, wired it into all four `NativeCheckingContextCache` construction sites (`trait_surface`, `signature`, `conformance`, and initial body checking), and cleared the cache whenever `previous_snapshot.is_none()`, on transaction rollback, or whenever any `module.project.is_universe()` module appears in `input.sources`.

## Verification and measurements

Measured on `packages/cli` (19 files, 18 modules, 253 callables) using `--profile release-fast --features perf-observability` via `cli_warm_edit_phase_profile`.

| Metric | Before | After |
|---|---:|---:|
| `CheckerNativeDispatch` on `comment_only_cli` (ms, count) | 7.15 (3) | < 0.5 (not in top 25) |
| `CheckerNativeDispatch` on `method_body_command` (ms, count) | 7.89 (3) | < 0.5 (not in top 25) |
| `CheckerNativeDispatch` on `method_body_command_2` (ms, count) | 7.11 (3) | < 0.5 (not in top 25) |
| `comment_only_cli` total warm edit (ms) | 103.59 | 91.09* |
| `method_body_command_2` total warm edit (ms) | 92.64 | 81.27* |

\*Measured together with the source-index range indexing and initial provenance relocation changes before the publication-gating and copy-on-write static-value changes.

Reproduce:

```bash
cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture
```

## Remaining gates

Observer-off `--profile release-fast` LSP JSON-RPC median latency, full `telos-semantic` and `telos-lsp` regression suites, and outside-sandbox VS Code E2E verification.
