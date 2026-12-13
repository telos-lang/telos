//! Dirty CFG worklist solver for bounded loop and branch stabilization (SCN-008).

use crate::types::LocalConstraint;
use crate::checker::context::CheckingContext;
use crate::checker::flow::graph::{ExecutableFlowAttachment, FlowGraph};
use crate::checker::flow::state::{FlowFixpointKey, FlowInvariantFailure, FlowState};
use crate::checker::loop_analysis::{LoopConvergence, LoopFixpoint, LoopStepResult};
use crate::identity::{BindingId, FlowEdgeId, FlowNodeId};
use crate::types::LocalType;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Loop-local snapshot used to detect whether a CFG node's incoming
/// abstract state (flow facts + local binding types + active local constraints) changed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TransferInputSnapshot {
    pub(crate) fixpoint_key: FlowFixpointKey,
    pub(crate) poisoned: bool,
    pub(crate) local_binding_types: BTreeMap<BindingId, LocalType>,
    pub(crate) active_local_constraints: Vec<LocalConstraint>,
}

impl TransferInputSnapshot {
    fn matches(&self, ctx: &CheckingContext<'_>, flow: &FlowState) -> bool {
        self.fixpoint_key == flow.fixpoint_key()
            && self.poisoned == flow.is_poisoned()
            && &self.local_binding_types == ctx.local_binding_types()
            && self.active_local_constraints == ctx.active_local_constraints
    }

    pub(crate) fn capture(ctx: &CheckingContext<'_>, flow: &FlowState) -> Self {
        Self {
            fixpoint_key: flow.fixpoint_key(),
            poisoned: flow.is_poisoned(),
            local_binding_types: ctx.local_binding_types().clone(),
            active_local_constraints: ctx.active_local_constraints.clone(),
        }
    }
}

/// A partial transfer traversal has no publishable output.
#[derive(Debug)]
pub(crate) enum GraphSolveResult<'solver> {
    Converged(&'solver BTreeMap<FlowEdgeId, FlowState>),
    Exhausted { steps: usize },
    Cancelled,
}

/// Dirty-worklist CFG solver tracking per-edge states and per-node input snapshots.
#[derive(Debug, Default)]
#[allow(dead_code)]
pub(crate) struct CfgWorklistSolver {
    node_snapshots: BTreeMap<FlowNodeId, TransferInputSnapshot>,
    edge_states: BTreeMap<FlowEdgeId, FlowState>,
    dirty_queue: VecDeque<FlowNodeId>,
    dirty_set: BTreeSet<FlowNodeId>,
    pub(crate) evaluations: usize,
    pub(crate) skipped_unchanged: usize,
    pub(crate) retracted_edges: usize,
}

impl CfgWorklistSolver {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn enqueue(&mut self, node: FlowNodeId) {
        if self.dirty_set.insert(node) {
            self.dirty_queue.push_back(node);
        }
    }

    pub(crate) fn pop_dirty(&mut self) -> Option<FlowNodeId> {
        let node = self.dirty_queue.pop_front()?;
        self.dirty_set.remove(&node);
        Some(node)
    }

    /// Updates the state flowing along `edge_id`. If `next_state` is unreachable
    /// when a prior state was reachable, counts an explicit edge retraction.
    /// Returns `true` when the edge state changed and the target node should be queued.
    pub(crate) fn update_edge_state(
        &mut self,
        edge_id: FlowEdgeId,
        target: FlowNodeId,
        next_state: FlowState,
    ) -> bool {
        let changed = match self.edge_states.get(&edge_id) {
            Some(prev) => {
                let was_reachable = prev.is_reachable();
                let now_reachable = next_state.is_reachable();
                if was_reachable && !now_reachable {
                    self.retracted_edges += 1;
                }
                prev.fixpoint_key() != next_state.fixpoint_key() || prev.is_poisoned() != next_state.is_poisoned()
            }
            None => true,
        };
        if changed {
            self.edge_states.insert(edge_id, next_state);
            self.enqueue(target);
        }
        changed
    }

    /// Executes a dirty-worklist pass over a `FlowGraph` + `ExecutableFlowAttachment`
    /// using a user-supplied node transfer function returning successor `(edge_id, FlowState)` pairs.
    pub(crate) fn solve_graph_with_transfers<'ast>(
        &mut self,
        ctx: &mut CheckingContext<'_>,
        graph: &FlowGraph,
        _attachment: &ExecutableFlowAttachment<'ast>,
        entry_state: &FlowState,
        max_steps: usize,
        mut eval_node: impl FnMut(&mut CheckingContext<'_>, FlowNodeId, &FlowState) -> Vec<(FlowEdgeId, FlowState)>,
    ) -> Result<GraphSolveResult<'_>, FlowInvariantFailure> {
        // Snapshots are local to this solve. A new graph can reuse node IDs.
        self.node_snapshots.clear();
        self.edge_states.clear();
        self.dirty_queue.clear();
        self.dirty_set.clear();
        let Some(entry_node) = graph.entry() else {
            return Ok(GraphSolveResult::Converged(&self.edge_states));
        };

        self.enqueue(entry_node);

        let mut steps = 0usize;
        loop {
            if ctx.is_cancelled() {
                return Ok(GraphSolveResult::Cancelled);
            }
            if ctx.has_terminal_control_status() {
                return Ok(GraphSolveResult::Exhausted { steps });
            }
            let Some(node_id) = self.pop_dirty() else {
                return Ok(GraphSolveResult::Converged(&self.edge_states));
            };
            if steps >= max_steps {
                self.enqueue(node_id);
                return Ok(GraphSolveResult::Exhausted { steps });
            }
            let Some(node) = graph.node(&node_id) else {
                continue;
            };

            let incoming_states: Vec<FlowState> = if node_id == entry_node {
                vec![entry_state.clone()]
            } else {
                node.predecessors
                    .iter()
                    .filter_map(|eid| self.edge_states.get(eid))
                    .filter(|s| s.is_reachable())
                    .cloned()
                    .collect()
            };

            let joined_in = if incoming_states.is_empty() {
                FlowState::unreachable()
            } else if incoming_states.len() == 1 {
                incoming_states.into_iter().next().expect("single incoming state")
            } else {
                ctx.control.relation(|budget, cancel| {
                    FlowState::join_with_hierarchy_with_control(&incoming_states, ctx.store, &ctx.hierarchy, budget, cancel)
                })?
            };

            let snapshot = TransferInputSnapshot::capture(ctx, &joined_in);
            if self.node_snapshots.get(&node_id) == Some(&snapshot) {
                self.skipped_unchanged += 1;
                continue;
            }
            self.node_snapshots.insert(node_id, snapshot);

            steps += 1;
            self.evaluations += 1;
            let outgoing = if joined_in.is_reachable() {
                eval_node(ctx, node_id, &joined_in)
            } else {
                Vec::new()
            };
            // A previously active successor can disappear on a later transfer.
            // Explicitly retract it so the old contribution cannot survive a join.
            for &id in &node.successors {
                if self.edge_states.get(&id).is_some_and(FlowState::is_reachable)
                    && !outgoing.iter().any(|(edge, _)| *edge == id)
                    && let Some(edge) = graph.edge(&id)
                {
                    self.update_edge_state(id, edge.target, FlowState::unreachable());
                }
            }
            for (edge_id, edge_flow) in outgoing {
                if let Some(edge) = graph.edge(&edge_id)
                    && edge.source == node_id
                {
                    self.update_edge_state(edge_id, edge.target, edge_flow);
                }
            }
        }
    }

    /// Bounded loop-header fixed-point solver using `TransferInputSnapshot` stability
    /// checks, edge retraction to `FlowState::unreachable()`, and cancellation/budget early exit.
    pub(crate) fn solve_loop_header_with_limit(
        &mut self,
        ctx: &mut CheckingContext<'_>,
        entry: &FlowState,
        limit: usize,
        mut probe_iteration: impl FnMut(&mut CheckingContext<'_>, &FlowState) -> LoopStepResult,
    ) -> Result<LoopFixpoint, FlowInvariantFailure> {
        if !entry.is_reachable() {
            return Ok(LoopFixpoint {
                header: entry.clone(),
                convergence: LoopConvergence::Stable { iterations: 0 },
            });
        }

        let mut header = entry.clone();
        let mut iterations = 0u8;
        let mut last_snapshot: Option<TransferInputSnapshot> = None;
        let mut had_reachable_backedge = false;

        for iter_idx in 1..=limit {
            if ctx.has_terminal_control_status() {
                return Ok(LoopFixpoint {
                    header,
                    convergence: LoopConvergence::Exhausted { iterations },
                });
            }

            iterations = iter_idx as u8;
            let current_snapshot = TransferInputSnapshot::capture(ctx, &header);
            if last_snapshot.as_ref() == Some(&current_snapshot) {
                self.skipped_unchanged += 1;
                return Ok(LoopFixpoint {
                    header,
                    convergence: LoopConvergence::Stable { iterations },
                });
            }

            #[cfg(feature = "perf-observability")]
            telos_observability::PerfContext::current_thread()
                .record_counter(telos_observability::PerfCounter::FlowLoopProbes, 1);

            self.evaluations += 1;
            let mut step_res = None;
            let _ = ctx.run_flow_probe(header.clone(), |probe_ctx| {
                step_res = Some(probe_iteration(probe_ctx, &header));
            });
            let step = step_res.expect("probe must execute");

            let mut reachable_backedges = step.backedge_states().filter(|s| s.is_reachable()).peekable();
            let Some(first) = reachable_backedges.next() else {
                if had_reachable_backedge {
                    // Retract backedges to FlowState::unreachable(): loop header now receives only entry.
                    self.retracted_edges += 1;
                    had_reachable_backedge = false;
                    if entry.fixpoint_key() != header.fixpoint_key() {
                        last_snapshot = Some(current_snapshot);
                        header = entry.clone();
                        continue;
                    }
                }
                return Ok(LoopFixpoint {
                    header,
                    convergence: LoopConvergence::Stable { iterations },
                });
            };

            had_reachable_backedge = true;
            if reachable_backedges.peek().is_none() && current_snapshot.matches(ctx, first) {
                return Ok(LoopFixpoint {
                    header,
                    convergence: LoopConvergence::Stable { iterations },
                });
            }

            let mut candidate_states = vec![entry.clone(), first.clone()];
            candidate_states.extend(reachable_backedges.cloned());

            let candidate = ctx.control.relation(|budget, cancel| {
                FlowState::join_with_hierarchy_with_control(
                    &candidate_states,
                    ctx.store,
                    &ctx.hierarchy,
                    budget,
                    cancel,
                )
            })?;
            let next_header = ctx.control.relation(|budget, cancel| {
                FlowState::widen_loop_state_with_hierarchy_with_control(
                    &header,
                    &candidate,
                    ctx.store,
                    &ctx.hierarchy,
                    budget,
                    cancel,
                )
            })?;
            crate::checker::loop_analysis::record_flow_control_terminals(ctx, &next_header);

            if next_header.fixpoint_key() == header.fixpoint_key()
                && next_header.is_poisoned() == header.is_poisoned()
            {
                return Ok(LoopFixpoint {
                    header: next_header,
                    convergence: LoopConvergence::Stable { iterations },
                });
            }

            last_snapshot = Some(current_snapshot);
            header = next_header;
        }

        // Limit exhausted: run one more probe and weaken unstable dimensions
        #[cfg(feature = "perf-observability")]
        telos_observability::PerfContext::current_thread()
            .record_counter(telos_observability::PerfCounter::FlowLoopProbes, 1);

        self.evaluations += 1;
        let mut step_res = None;
        let _ = ctx.run_flow_probe(header.clone(), |probe_ctx| {
            step_res = Some(probe_iteration(probe_ctx, &header));
        });
        let step = step_res.expect("probe must execute");
        let reachable_backedges: Vec<FlowState> =
            step.backedge_states().filter(|s| s.is_reachable()).cloned().collect();

        let next_header = if !reachable_backedges.is_empty() {
            let mut candidate_states = vec![entry.clone()];
            candidate_states.extend(reachable_backedges);
            let candidate = ctx.control.relation(|budget, cancel| {
                FlowState::join_with_hierarchy_with_control(
                    &candidate_states,
                    ctx.store,
                    &ctx.hierarchy,
                    budget,
                    cancel,
                )
            })?;
            let widened_next = ctx.control.relation(|budget, cancel| {
                FlowState::widen_loop_state_with_hierarchy_with_control(
                    &header,
                    &candidate,
                    ctx.store,
                    &ctx.hierarchy,
                    budget,
                    cancel,
                )
            })?;
            crate::checker::loop_analysis::record_flow_control_terminals(ctx, &widened_next);
            widened_next
        } else {
            header.clone()
        };

        let weakened = FlowState::weaken_unstable_fixpoint_facts(&header, &next_header);
        Ok(LoopFixpoint {
            header: weakened,
            convergence: LoopConvergence::Exhausted { iterations },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::DeclarationTypeTable;
    use crate::identity::DeclarationId;
    use crate::types::annotation::SimpleTypeResolver;
    use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
    use crate::types::relation::MapTypeHierarchy;
    use crate::types::store::TypeStore;
    use telos_ast::ast::{Expr, Statement};
    use telos_common::range::SourceRange;
    use telos_modules::identity::ModuleId;

    #[test]
    fn worklist_retraction_reverts_backedge_to_unreachable() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());

        let int_ty = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Int".into()));
        let string_ty = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "String".into()));
        let b_id = ctx.alloc_binding();

        let mut entry = FlowState::new();
        entry.declare(b_id, "x", SourceRange::default(), None, TypeKnowledge::established(int_ty, EvidenceOrigin::Flow), true);

        let mut solver = CfgWorklistSolver::new();
        let mut iter_count = 0usize;
        let fixpoint = solver
            .solve_loop_header_with_limit(&mut ctx, &entry, 8, |_probe_ctx, current_header| {
                iter_count += 1;
                if iter_count == 1 {
                    let mut back = current_header.clone();
                    back.write(
                        b_id,
                        TypeKnowledge::established(string_ty, EvidenceOrigin::Flow),
                        None,
                        crate::checker::BindingConsistency::Unconstrained,
                        crate::checker::CausalInvalidity::Clean,
                    );
                    LoopStepResult {
                        normal_backedge: Some(back),
                        continues: Vec::new(),
                        breaks: Vec::new(),
                    }
                } else {
                    // Second iteration sees widened type and produces unreachable backedge -> retract!
                    LoopStepResult::default()
                }
            })
            .expect("solver succeeds");

        assert_eq!(solver.retracted_edges, 1);
        assert_eq!(fixpoint.header.get_binding(b_id).unwrap().current.ty(), Some(int_ty));
        assert!(matches!(fixpoint.convergence, LoopConvergence::Stable { .. }));
    }

    #[test]
    fn worklist_graph_solver_skips_unchanged_nodes_and_converges_on_diamond() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());

        let r = SourceRange { start: 0, end: 10 };
        let statements = vec![Statement::Expr {
            range: r,
            expr: Expr::If(Box::new(telos_ast::ast::IfExpr {
                condition: Expr::Boolean { value: true, range: r },
                then_branch: Expr::Boolean { value: true, range: r },
                else_branch: Some(Expr::Boolean { value: false, range: r }),
                range: r,
            })),
        }];
        let (graph, attachment) = FlowGraph::from_statements_with_transfers(&statements);
        let entry = FlowState::new();
        let mut solver = CfgWorklistSolver::new();

        let outputs = solver
            .solve_graph_with_transfers(&mut ctx, &graph, &attachment, &entry, 32, |_ctx, node_id, state| {
                graph
                    .node(&node_id)
                    .map(|n| n.successors.iter().map(|eid| (*eid, state.clone())).collect())
                    .unwrap_or_default()
            })
            .expect("diamond converges");

        let GraphSolveResult::Converged(outputs) = outputs else { panic!("expected a complete solution") };
        assert!(!outputs.is_empty());
        assert_eq!(solver.evaluations, graph.node_count());

        let mut limited = CfgWorklistSolver::new();
        let terminal = limited.solve_graph_with_transfers(&mut ctx, &graph, &attachment, &entry, 0, |_, _, _| unreachable!()).unwrap();
        assert!(matches!(terminal, GraphSolveResult::Exhausted { steps: 0 }));
        assert_eq!(limited.evaluations, 0);

        let mut cancelled = CfgWorklistSolver::new();
        let result = cancelled.solve_graph_with_transfers(&mut ctx, &graph, &attachment, &entry, 32, |ctx, _, _| {
            ctx.control.cancellation.cancel();
            Vec::new()
        }).unwrap();
        assert!(matches!(result, GraphSolveResult::Cancelled));
    }
}
