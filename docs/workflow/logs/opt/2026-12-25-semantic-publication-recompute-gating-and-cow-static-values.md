# Semantic publication — recompute-gated reuse, CoW static values, and lazy post-check scans

Date: 2026-12-25
Status: MEASURED_VERIFIED (profiled warm-edit slice on `packages/cli`; broader regression and observer-off release qualification pending)
Source: `consolidation-candidate` worktree (`candidate/foundational-consolidation-20261216`), HEAD `201284b75064508405a0c8715d63218a615f0d39` plus uncommitted implementation.

## Problem and implemented change

On warm single-body edits where zero callable signatures changed, `callable_signature_work` still contained read-prerequisite signatures of the edited body (63–76 entries on `packages/cli`). Gating snapshot publication and initial-pass reuse on `callable_signature_work.is_empty()` defeated structural publication reuse, forcing rebuilds of `trait_dispatch_index`, `class_instantiation`, and `callable_declaration_contracts` (`SemanticSnapshotPublication`: 15.30–15.98 ms). In addition, incremental static-callable lowering called `Arc::make_mut(&mut self.static_values)` unconditionally—cloning `StaticValueStore` and breaking `Arc::ptr_eq(&self.static_values, &prev.static_values)` even when every lowered literal was already interned—while post-check passes unconditionally collected `source_classes` across all modules and scanned all `callable_analyses` before checking whether any route-pruning candidates existed.

- `telos-semantic/src/session.rs`:
  - Computed `any_callable_signature_recomputed_pre_body` and `any_callable_signature_recomputed_pub` from `self.db.revision_recomputed_keys()` (`QueryKey::CallableSignature` | `QueryKey::CallableDeclarationContract`), updating `can_reuse_structural_pub` and `callable_declaration_contracts` reuse to require `!any_callable_signature_recomputed_pub && contribution_delta.callable_signatures.is_empty()` and updating the three initial-pass body reuse guards to allow `!any_callable_signature_recomputed_pre_body && self.db.validate_ready(&query_key)` followed by `publish_callable_body_validation`.
  - Switched incremental static-callable lowering from `StaticCallableProgramTable::build(..., Arc::make_mut(&mut self.static_values))` to `StaticCallableProgramTable::build_cow(..., &mut self.static_values)`.
  - Deferred `collect_source_classes` into `source_classes_opt` so it runs only when `ModuleInitialization` attribute constructions are present or `class_instantiation` cannot be reused from `previous_snapshot`.
  - Pre-filtered `route_pruning_candidates` to `PublicExport` / `ModuleBehaviorRoute` keys with no active database dependents before scanning `callable_analyses` to build `active_route_dependencies`.
- `telos-semantic/src/static_value/store.rs`: Added read-only lookup helpers (`lookup_bool`, `lookup_char`, `lookup_int`, `lookup_float`, `lookup_string`, `lookup_symbol`) checking both the active interner and frozen base store without mutating `StaticValueStore`.
- `telos-semantic/src/static_callable.rs`: Added `StaticValueSink::Cow(&mut Arc<StaticValueStore>)` and `StaticCallableProgramTable::build_cow`, which looks up existing interned literals before falling back to `Arc::make_mut`.

## Verification and measurements

Measured on `packages/cli` (19 files, 18 modules, 253 callables) using `--profile release-fast --features perf-observability` via `cli_warm_edit_phase_profile` (cumulative with session-persistent native dispatch caching).

| Metric | Pre-session baseline | After these changes | Delta |
|---|---:|---:|---:|
| `SemanticSnapshotPublication` on `method_body_command_2` (ms) | 15.98 | 9.76 | -6.22 ms (-38.9%) |
| `SemanticSnapshotPublication` on `method_body_command` (ms) | 15.30 | 9.96 | -5.34 ms (-34.9%) |
| `method_body_command_2` total warm edit (ms) | 92.64 | 78.89 | -13.75 ms (-14.8%) |
| `method_body_command` total warm edit (ms) | 96.25 | 80.37 | -15.88 ms (-16.5%) |
| `comment_only_cli` total warm edit (ms) | 103.59 | 94.88 | -8.71 ms (-8.4%) |

Negative finding recorded during development: replacing `!callable_signature_work.is_empty()` directly inside the downstream module-body convergence loop (`SemanticUpdateCallableBodiesDownstream`) caused `BudgetExceeded(SccIterations)` on the first warm edit after cold load (`warmup_comment`), because non-participating callables depended on stale-edge validation on iteration 1. That loop filter was left intact.

Reproduce:

```bash
cargo test --profile release-fast -p telos-semantic --features perf-observability --test semantic-product-request cli_warm_edit_phase_profile -- --ignored --nocapture
```

## Remaining gates

Observer-off `--profile release-fast` LSP latency, full `telos-semantic` and `telos-lsp` regression suites, and outside-sandbox VS Code E2E verification. Remaining warm-edit hotspots include `SemanticUpdateCallableBodiesDownstream` on comment-only edits, `CallableBodySessionDependencyReplay` in `FirstPass`, and unconditional table cloning in `SemanticUpdateCallableSignatures`.
