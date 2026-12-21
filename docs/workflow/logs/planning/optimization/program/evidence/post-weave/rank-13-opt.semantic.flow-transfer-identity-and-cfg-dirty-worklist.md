# Rank 13 — opt.semantic.flow-transfer-identity + opt.semantic.cfg-dirty-worklist: Executable CFG Transfer Attachment & Dirty CFG Worklist Solver

- **Tickets:** `opt.semantic.flow-transfer-identity`, `opt.semantic.cfg-dirty-worklist` (`docs/workflow/plans/optimization/compiler/coordination/`)
- **Status:** `IMPLEMENTED / FOCUSED_TESTED`
- **Verified on:** `feat/const-data` (`7c441349ce+`)

## What Changed
1. **Rank 13A (`opt.semantic.flow-transfer-identity`):** Added `TransferOpId`, `LoopTransferKind`, `FlowTransferOp<'ast>`, `LoopRegionDescriptor`, `ExecutableFlowAttachment<'ast>`, and `FlowGraph::from_statements_with_transfers` in `telos-semantic/src/checker/flow/graph.rs`, keyed by `FlowNodeId` rather than `SourceRange` so colliding AST ranges get distinct transfer identities.
2. **Rank 13B (`opt.semantic.cfg-dirty-worklist`):** Created `telos-semantic/src/checker/flow/worklist.rs` with `TransferInputSnapshot` (comparing `FlowFixpointKey`, `poisoned`, `local_binding_types`, and `active_local_constraints`) and `CfgWorklistSolver` (dirty node queue, per-edge `FlowState`, edge retraction to `FlowState::unreachable()`, `Cancelled`/`BudgetExceeded` early exit, and `weaken_unstable_fixpoint_facts` at `MAX_LOOP_FIXPOINT_ITERATIONS = 8`). Delegated `loop_analysis::solve_loop_header_with_limit` to `CfgWorklistSolver::solve_loop_header_with_limit`.

## Verification
- `RUSTFLAGS='' cargo test -p telos-semantic --lib checker::` -> **154 passed, 0 failed** (including `checker::flow::graph::frozen_storage_tests::from_statements_with_transfers_assigns_distinct_transfer_ids_on_range_collisions`, `checker::flow::worklist::tests::worklist_retraction_reverts_backedge_to_unreachable`, `checker::flow::worklist::tests::worklist_graph_solver_skips_unchanged_nodes_and_converges_on_diamond`, and `checker::loop_analysis::tests::*`).
