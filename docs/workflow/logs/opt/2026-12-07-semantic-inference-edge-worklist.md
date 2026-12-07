# Semantic inference — subtype-edge worklist scheduling

Date: 2026-12-07

Subplan/task: [opt.semantic.inference-edge-worklist](../../tasks/open/opt.semantic.inference-edge-worklist.md)

Status: STRUCTURAL_VERIFIED

Source: `feat/const-data` (base `d5333c5f2`, uncommitted `telos-semantic/src/checker/inference.rs` and `telos-observability/src/metric.rs`).

## Problem and baseline

`InferenceSession::propagate_subtype_edges` cloned `self.subtype_edges` and scanned every edge whenever `subtype_edges_dirty` was set (`add_lower_bound`, `add_upper_bound`, `wake_variable`, and new edge insertion). New edge deduplication also ran an `O(E)` linear scan over `self.subtype_edges`. For `E` edges and `R` dirty rounds, propagation had an `O(R * E)` floor regardless of which component changed.

## Implemented change

- Added `EdgeId(u32)` and per-representative `edges_out` / `edges_in` adjacency lists, `edge_pairs` `HashSet` for `O(1)` deduplication, and `dirty_edges: BTreeSet<EdgeId>` in [inference.rs](../../../../telos-semantic/src/checker/inference.rs).
- Replaced global `subtype_edges_dirty` writes with directional scheduling: `add_lower_bound` queues outgoing edges, `add_upper_bound` queues incoming edges, `wake_variable` queues incident edges, new edges queue themselves, and representative merges move adjacency lists, update `edge_pairs`, and requeue moved edges.
- Replaced `(None, None)` `lower_bounds`/`upper_bounds` vector clones with indexed reads.
- Retained `propagate_subtype_edges_reference` under `#[cfg(test)]` as a quiescence oracle.
- Added `PerfCounter` variants (`InferenceEdgeEvaluations`, `InferenceEdgeQueuePushes`, `InferenceEdgeDedupSkips`, `InferenceBoundElementsCopied`) gated by `perf-observability`.

## Verification

- `RUSTFLAGS='' cargo test -p telos-semantic --features perf-observability --lib checker::inference` — **33 passed, 0 failed**.
- `edge_worklist_quiescence_oracle_and_differential_parity` verified diamond, cycle, duplicate, self-edge, and post-edge alias merge against `propagate_subtype_edges_reference` (`SolveEffect::Unchanged` after solve).
- `edge_worklist_disconnected_components_do_not_revisit_unrelated_edges` verified `evals_1 == evals_64 == 4` across 1 vs 64 disconnected 2-edge chains.
- `edge_worklist_cancellation_and_budget_parity` verified mid-wave `Cancelled` and `BudgetExceeded` outcomes.

No release timing or package-level benchmark (G3 / opt.compile.qualification-baseline) was measured.

## Remaining risks and follow-up

- Slice 1 schedules whole affected edges; per-edge bound-delta cursors are deferred.
- Edge queue mutations must be included in the undo inventory when `opt.semantic.candidate-transaction` is implemented.
