//! Cyclic flow topology and bounded loop fixed-point analysis.

use crate::checker::context::CheckingContext;
use crate::checker::flow::state::{FlowInvariantFailure, FlowState};

pub(crate) const MAX_LOOP_FIXPOINT_ITERATIONS: usize = 8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LoopConvergence {
    Stable { iterations: u8 },
    Exhausted { iterations: u8 },
}

#[derive(Clone, Debug, Default)]
pub(crate) struct LoopStepResult {
    pub normal_backedge: Option<FlowState>,
    pub continues: Vec<FlowState>,
    #[allow(dead_code)]
    pub breaks: Vec<FlowState>,
}

impl LoopStepResult {
    pub(crate) fn backedge_states(&self) -> impl Iterator<Item = &FlowState> {
        self.normal_backedge.as_ref().into_iter().chain(self.continues.iter())
    }
}

#[derive(Clone, Debug)]
pub(crate) struct LoopFixpoint {
    pub header: FlowState,
    #[allow(dead_code)]
    pub convergence: LoopConvergence,
}

/// Solves loop cyclic flow facts to a bounded semantic fixed point.
pub(crate) fn solve_loop_header(
    ctx: &mut CheckingContext<'_>,
    entry: &FlowState,
    probe_iteration: impl FnMut(&mut CheckingContext<'_>, &FlowState) -> LoopStepResult,
) -> Result<LoopFixpoint, FlowInvariantFailure> {
    solve_loop_header_with_limit(ctx, entry, MAX_LOOP_FIXPOINT_ITERATIONS, probe_iteration)
}

/// Bounded fixed-point solver with custom iteration limit (used in production & tests).
pub(crate) fn solve_loop_header_with_limit(
    ctx: &mut CheckingContext<'_>,
    entry: &FlowState,
    limit: usize,
    probe_iteration: impl FnMut(&mut CheckingContext<'_>, &FlowState) -> LoopStepResult,
) -> Result<LoopFixpoint, FlowInvariantFailure> {
    crate::checker::flow::worklist::CfgWorklistSolver::new()
        .solve_loop_header_with_limit(ctx, entry, limit, probe_iteration)
}

pub(crate) fn record_flow_control_terminals(ctx: &mut CheckingContext<'_>, state: &FlowState) {
    for binding in state.bindings.values() {
        match &binding.consistency {
            crate::checker::binding::BindingConsistency::Cancelled => {
                ctx.record_terminal_status(crate::checker::analysis::AnalysisStatus::Cancelled);
            }
            crate::checker::binding::BindingConsistency::BudgetExceeded(report) => {
                ctx.record_terminal_status(crate::checker::analysis::AnalysisStatus::BudgetExceeded(report.clone()));
            }
            _ => {}
        }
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
    use telos_common::range::SourceRange;
    use telos_modules::identity::ModuleId;

    #[test]
    fn solver_converges_on_two_step_widening() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());

        let int_ty = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Int".into()));
        let string_ty = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "String".into()));

        let b_id = ctx.alloc_binding();
        let mut entry = FlowState::new();
        entry.declare(
            b_id,
            "x",
            SourceRange::default(),
            None,
            TypeKnowledge::established(int_ty, EvidenceOrigin::Flow),
            true,
        );

        let fixpoint = solve_loop_header(&mut ctx, &entry, |_probe_ctx, current_header| {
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
        })
        .expect("solver succeeds");

        assert!(matches!(fixpoint.convergence, LoopConvergence::Stable { .. }));
        let final_ty = fixpoint.header.get_binding(b_id).unwrap().current.ty().expect("final type");
        assert_ne!(final_ty, int_ty);
        assert_ne!(final_ty, string_ty);
    }

    #[test]
    fn breaks_do_not_feed_header() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());

        let int_ty = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "Int".into()));
        let string_ty = ctx.store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "String".into()));

        let b_id = ctx.alloc_binding();
        let mut entry = FlowState::new();
        entry.declare(
            b_id,
            "x",
            SourceRange::default(),
            None,
            TypeKnowledge::established(int_ty, EvidenceOrigin::Flow),
            true,
        );

        let fixpoint = solve_loop_header(&mut ctx, &entry, |_probe_ctx, current_header| {
            let mut brk = current_header.clone();
            brk.write(
                b_id,
                TypeKnowledge::established(string_ty, EvidenceOrigin::Flow),
                None,
                crate::checker::BindingConsistency::Unconstrained,
                crate::checker::CausalInvalidity::Clean,
            );
            LoopStepResult {
                normal_backedge: None,
                continues: Vec::new(),
                breaks: vec![brk],
            }
        })
        .expect("solver succeeds");

        assert_eq!(fixpoint.header.get_binding(b_id).unwrap().current.ty(), Some(int_ty));
    }

    #[test]
    fn unchanged_backedge_is_not_reported_as_progress() {
        let mut store = TypeStore::new();
        let hierarchy = MapTypeHierarchy::default();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let mut ctx = CheckingContext::new(&mut store, &hierarchy, &resolver, &declarations, ModuleId::universe_root());
        let entry = FlowState::new();
        let mut probes = 0;

        let fixpoint = solve_loop_header_with_limit(&mut ctx, &entry, 8, |_probe_ctx, current_header| {
            probes += 1;
            LoopStepResult {
                normal_backedge: Some(current_header.clone()),
                continues: Vec::new(),
                breaks: Vec::new(),
            }
        })
        .expect("solver succeeds");

        assert_eq!(probes, 1);
        assert_eq!(fixpoint.convergence, LoopConvergence::Stable { iterations: 1 });
    }
}
