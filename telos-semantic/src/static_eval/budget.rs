//! Deterministic resource accounting for one root static-evaluation execution.
//!
//! This meter is separate from [`crate::types::outcome::QueryBudget`]: it
//! accounts for guest static execution, while query budgets continue to bound
//! type relations and other semantic-query work. Nested evaluators should share
//! one meter for the lifetime of the root execution.

use crate::types::outcome::{BudgetKind, BudgetReport};

/// Resource limits for a root static-evaluation execution.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StaticEvalLimits {
    /// Logical guest work units. This is not a count of evaluator work items.
    pub max_fuel: u64,
    /// Cumulative semantic-shape bytes charged by the execution.
    pub max_semantic_bytes: u64,
    /// Maximum number of simultaneously active static calls.
    pub max_call_depth: u32,
    /// Maximum number of residual nodes produced by the execution.
    pub max_residual_nodes: u32,
}

impl Default for StaticEvalLimits {
    fn default() -> Self {
        Self {
            max_fuel: 1_000_000,
            max_semantic_bytes: 64 * 1024 * 1024,
            max_call_depth: 1_024,
            max_residual_nodes: 10_000,
        }
    }
}

/// Cumulative usage for one root static-evaluation execution.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StaticEvalUsage {
    pub fuel: u64,
    pub semantic_bytes: u64,
    pub residual_nodes: u32,
    pub current_call_depth: u32,
    pub peak_call_depth: u32,
}

/// Replayable semantic cost of a computation.
///
/// `max_additional_call_depth` is relative to the call depth at the start of
/// the computation. Replaying this cost checks the caller's current depth plus
/// this relative peak, then leaves the current depth unchanged because the
/// memoized calls have already returned.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StaticEvalCost {
    pub fuel: u64,
    pub semantic_bytes: u64,
    pub residual_nodes: u32,
    pub max_additional_call_depth: u32,
}

/// One root-scoped meter for guest static execution.
#[derive(Clone, Debug)]
pub struct StaticEvalBudget {
    limits: StaticEvalLimits,
    usage: StaticEvalUsage,
    cost_scopes: Vec<CostScopeFrame>,
}

#[derive(Clone, Copy, Debug)]
struct CostScopeFrame {
    starting_fuel: u64,
    starting_semantic_bytes: u64,
    starting_residual_nodes: u32,
    starting_call_depth: u32,
    max_additional_call_depth: u32,
}

impl Default for StaticEvalBudget {
    fn default() -> Self {
        Self::new(StaticEvalLimits::default())
    }
}

impl StaticEvalBudget {
    pub const fn new(limits: StaticEvalLimits) -> Self {
        Self {
            limits,
            usage: StaticEvalUsage {
                fuel: 0,
                semantic_bytes: 0,
                residual_nodes: 0,
                current_call_depth: 0,
                peak_call_depth: 0,
            },
            cost_scopes: Vec::new(),
        }
    }

    pub const fn limits(&self) -> StaticEvalLimits {
        self.limits
    }

    pub const fn usage(&self) -> StaticEvalUsage {
        self.usage
    }

    pub(crate) fn scope_depth(&self) -> usize {
        self.cost_scopes.len()
    }

    /// Discards unfinished nested scopes after a terminal evaluation outcome.
    pub(crate) fn unwind_to(&mut self, scopes: usize, call_depth: u32) {
        self.cost_scopes.truncate(scopes);
        self.usage.current_call_depth = call_depth;
    }

    /// Charges logical guest fuel. Failed charges leave usage unchanged.
    pub fn charge_fuel(&mut self, amount: u64) -> Result<(), BudgetReport> {
        self.charge_cost(StaticEvalCost {
            fuel: amount,
            ..StaticEvalCost::default()
        })
    }

    /// Charges semantic-shape bytes, independent of allocator or interning state.
    pub fn charge_semantic_bytes(&mut self, amount: u64) -> Result<(), BudgetReport> {
        self.charge_cost(StaticEvalCost {
            semantic_bytes: amount,
            ..StaticEvalCost::default()
        })
    }

    /// Charges one residual node.
    pub fn charge_residual_node(&mut self) -> Result<(), BudgetReport> {
        self.charge_residual_nodes(1)
    }

    /// Charges residual nodes produced by one semantic operation.
    pub fn charge_residual_nodes(&mut self, amount: u32) -> Result<(), BudgetReport> {
        self.charge_cost(StaticEvalCost {
            residual_nodes: amount,
            ..StaticEvalCost::default()
        })
    }

    /// Checks whether charging `cost` would succeed under current limits without
    /// mutating usage or cost scopes.
    pub fn can_charge_cost(&self, cost: StaticEvalCost) -> Result<(), BudgetReport> {
        let fuel = self
            .usage
            .fuel
            .checked_add(cost.fuel)
            .ok_or_else(|| BudgetReport::new(BudgetKind::StaticFuel, self.limits.max_fuel, u64::MAX))?;
        if fuel > self.limits.max_fuel {
            return Err(BudgetReport::new(BudgetKind::StaticFuel, self.limits.max_fuel, fuel));
        }

        let semantic_bytes = self
            .usage
            .semantic_bytes
            .checked_add(cost.semantic_bytes)
            .ok_or_else(|| BudgetReport::new(BudgetKind::StaticSemanticBytes, self.limits.max_semantic_bytes, u64::MAX))?;
        if semantic_bytes > self.limits.max_semantic_bytes {
            return Err(BudgetReport::new(
                BudgetKind::StaticSemanticBytes,
                self.limits.max_semantic_bytes,
                semantic_bytes,
            ));
        }

        let residual_nodes = self
            .usage
            .residual_nodes
            .checked_add(cost.residual_nodes)
            .ok_or_else(|| BudgetReport::new(BudgetKind::ResidualNodes, self.limits.max_residual_nodes as u64, u64::MAX))?;
        if residual_nodes > self.limits.max_residual_nodes {
            return Err(BudgetReport::new(
                BudgetKind::ResidualNodes,
                self.limits.max_residual_nodes as u64,
                residual_nodes as u64,
            ));
        }

        let replay_peak_depth = self
            .usage
            .current_call_depth
            .checked_add(cost.max_additional_call_depth)
            .ok_or_else(|| BudgetReport::new(BudgetKind::StaticCallDepth, self.limits.max_call_depth as u64, u64::MAX))?;
        if replay_peak_depth > self.limits.max_call_depth {
            return Err(BudgetReport::new(
                BudgetKind::StaticCallDepth,
                self.limits.max_call_depth as u64,
                replay_peak_depth as u64,
            ));
        }

        Ok(())
    }

    /// Charges every resource dimension in a recorded cost atomically.
    ///
    /// The error priority is fuel, semantic bytes, residual nodes, then call
    /// depth. A failed charge does not partially update usage or cost scopes.
    pub fn charge_cost(&mut self, cost: StaticEvalCost) -> Result<(), BudgetReport> {
        self.can_charge_cost(cost)?;
        let fuel = self.usage.fuel + cost.fuel;
        let semantic_bytes = self.usage.semantic_bytes + cost.semantic_bytes;
        let residual_nodes = self.usage.residual_nodes + cost.residual_nodes;
        let replay_peak_depth = self.usage.current_call_depth + cost.max_additional_call_depth;

        self.usage.fuel = fuel;
        self.usage.semantic_bytes = semantic_bytes;
        self.usage.residual_nodes = residual_nodes;
        self.record_peak_depth(replay_peak_depth);
        Ok(())
    }

    /// Enters one guest static call, enforcing the root's shared depth limit.
    pub fn enter_call(&mut self) -> Result<(), BudgetReport> {
        let depth = self
            .usage
            .current_call_depth
            .checked_add(1)
            .ok_or_else(|| BudgetReport::new(BudgetKind::StaticCallDepth, self.limits.max_call_depth as u64, u64::MAX))?;
        if depth > self.limits.max_call_depth {
            return Err(BudgetReport::new(BudgetKind::StaticCallDepth, self.limits.max_call_depth as u64, depth as u64));
        }

        self.usage.current_call_depth = depth;
        self.record_peak_depth(depth);
        Ok(())
    }

    /// Leaves one active call. Returns `false` without changing state on underflow.
    pub fn leave_call(&mut self) -> bool {
        let Some(depth) = self.usage.current_call_depth.checked_sub(1) else {
            return false;
        };
        self.usage.current_call_depth = depth;
        true
    }

    /// Starts a nested LIFO cost scope for measuring replayable work.
    ///
    /// A scope records its own relative peak depth. This matters when an earlier
    /// operation already established a higher global peak: that prior peak must
    /// not inflate the cost of this computation. Finish scopes in reverse order.
    pub fn begin_cost_scope(&mut self) {
        self.cost_scopes.push(CostScopeFrame {
            starting_fuel: self.usage.fuel,
            starting_semantic_bytes: self.usage.semantic_bytes,
            starting_residual_nodes: self.usage.residual_nodes,
            starting_call_depth: self.usage.current_call_depth,
            max_additional_call_depth: 0,
        });
    }

    /// Finishes the innermost cost scope and returns its semantic cost.
    ///
    /// Returns `None` if there is no open scope. Nested calls and replayed costs
    /// are included in every active parent scope, while the returned peak is
    /// relative to this scope's entry depth.
    pub fn finish_cost_scope(&mut self) -> Option<StaticEvalCost> {
        let frame = self.cost_scopes.pop()?;
        let cost = StaticEvalCost {
            fuel: self.usage.fuel - frame.starting_fuel,
            semantic_bytes: self.usage.semantic_bytes - frame.starting_semantic_bytes,
            residual_nodes: self.usage.residual_nodes - frame.starting_residual_nodes,
            max_additional_call_depth: frame.max_additional_call_depth,
        };

        // Propagate a child scope's absolute peak into its parent once. This
        // keeps call entry/replay constant-time even for deeply nested scopes.
        if let Some(parent) = self.cost_scopes.last_mut() {
            let absolute_peak = frame.starting_call_depth + frame.max_additional_call_depth;
            let parent_additional_depth = absolute_peak.saturating_sub(parent.starting_call_depth);
            parent.max_additional_call_depth = parent.max_additional_call_depth.max(parent_additional_depth);
        }

        Some(cost)
    }

    fn record_peak_depth(&mut self, absolute_peak: u32) {
        self.usage.peak_call_depth = self.usage.peak_call_depth.max(absolute_peak);
        if let Some(frame) = self.cost_scopes.last_mut() {
            let additional_depth = absolute_peak.saturating_sub(frame.starting_call_depth);
            frame.max_additional_call_depth = frame.max_additional_call_depth.max(additional_depth);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits() -> StaticEvalLimits {
        StaticEvalLimits {
            max_fuel: 20,
            max_semantic_bytes: 100,
            max_call_depth: 8,
            max_residual_nodes: 5,
        }
    }

    #[test]
    fn defaults_are_separate_and_sized_for_static_execution() {
        let limits = StaticEvalLimits::default();
        assert_eq!(limits.max_fuel, 1_000_000);
        assert_eq!(limits.max_semantic_bytes, 64 * 1024 * 1024);
        assert_eq!(limits.max_call_depth, 1_024);
        assert_eq!(limits.max_residual_nodes, 10_000);
    }

    #[test]
    fn accepts_exact_limit_and_reports_the_first_excess() {
        let mut budget = StaticEvalBudget::new(limits());
        budget.charge_fuel(20).unwrap();
        let error = budget.charge_fuel(1).unwrap_err();
        assert_eq!(error, BudgetReport::new(BudgetKind::StaticFuel, 20, 21));
        assert_eq!(budget.usage().fuel, 20, "failed charges are transactional");
    }

    #[test]
    fn cost_charge_is_atomic_across_all_dimensions() {
        let mut budget = StaticEvalBudget::new(limits());
        budget.charge_fuel(19).unwrap();
        let error = budget
            .charge_cost(StaticEvalCost {
                fuel: 2,
                semantic_bytes: 50,
                residual_nodes: 1,
                max_additional_call_depth: 2,
            })
            .unwrap_err();
        assert_eq!(error, BudgetReport::new(BudgetKind::StaticFuel, 20, 21));
        assert_eq!(
            budget.usage(),
            StaticEvalUsage {
                fuel: 19,
                ..StaticEvalUsage::default()
            }
        );
    }

    #[test]
    fn replay_checks_relative_call_depth_without_changing_current_depth() {
        let mut budget = StaticEvalBudget::new(limits());
        budget.enter_call().unwrap();
        budget.enter_call().unwrap();
        let error = budget
            .charge_cost(StaticEvalCost {
                max_additional_call_depth: 7,
                ..StaticEvalCost::default()
            })
            .unwrap_err();
        assert_eq!(error, BudgetReport::new(BudgetKind::StaticCallDepth, 8, 9));
        assert_eq!(budget.usage().current_call_depth, 2);

        budget
            .charge_cost(StaticEvalCost {
                max_additional_call_depth: 6,
                ..StaticEvalCost::default()
            })
            .unwrap();
        assert_eq!(budget.usage().current_call_depth, 2);
        assert_eq!(budget.usage().peak_call_depth, 8);
    }

    #[test]
    fn cost_scopes_track_relative_peaks_independently_of_prior_global_peak() {
        let mut budget = StaticEvalBudget::new(limits());
        for _ in 0..6 {
            budget.enter_call().unwrap();
        }
        for _ in 0..6 {
            assert!(budget.leave_call());
        }
        assert_eq!(budget.usage().peak_call_depth, 6);

        budget.begin_cost_scope();
        budget.charge_fuel(3).unwrap();
        budget.enter_call().unwrap();
        budget.enter_call().unwrap();
        assert!(budget.leave_call());
        assert!(budget.leave_call());
        let cost = budget.finish_cost_scope().unwrap();

        assert_eq!(cost.fuel, 3);
        assert_eq!(cost.max_additional_call_depth, 2);
        assert_eq!(budget.usage().peak_call_depth, 6);
    }

    #[test]
    fn nested_scopes_include_replayed_cost_and_keep_their_own_depth_peaks() {
        let mut budget = StaticEvalBudget::new(limits());
        budget.begin_cost_scope();
        budget.enter_call().unwrap();
        budget.begin_cost_scope();
        budget
            .charge_cost(StaticEvalCost {
                fuel: 4,
                semantic_bytes: 12,
                residual_nodes: 1,
                max_additional_call_depth: 2,
            })
            .unwrap();
        let inner = budget.finish_cost_scope().unwrap();
        assert_eq!(inner.max_additional_call_depth, 2);
        assert_eq!(budget.usage().current_call_depth, 1, "replay models completed calls");
        assert!(budget.leave_call());
        let outer = budget.finish_cost_scope().unwrap();

        assert_eq!(outer.fuel, 4);
        assert_eq!(outer.semantic_bytes, 12);
        assert_eq!(outer.residual_nodes, 1);
        assert_eq!(outer.max_additional_call_depth, 3);
    }

    #[test]
    fn residual_and_semantic_byte_limits_report_distinct_dimensions() {
        let mut bytes = StaticEvalBudget::new(limits());
        let byte_error = bytes.charge_semantic_bytes(101).unwrap_err();
        assert_eq!(byte_error, BudgetReport::new(BudgetKind::StaticSemanticBytes, 100, 101));

        let mut residuals = StaticEvalBudget::new(limits());
        residuals.charge_residual_nodes(5).unwrap();
        let residual_error = residuals.charge_residual_node().unwrap_err();
        assert_eq!(residual_error, BudgetReport::new(BudgetKind::ResidualNodes, 5, 6));
    }

    #[test]
    fn arithmetic_overflow_never_wraps_or_allows_a_charge() {
        let mut fuel = StaticEvalBudget::new(StaticEvalLimits {
            max_fuel: u64::MAX,
            ..limits()
        });
        fuel.charge_fuel(u64::MAX).unwrap();
        assert_eq!(fuel.charge_fuel(1).unwrap_err(), BudgetReport::new(BudgetKind::StaticFuel, u64::MAX, u64::MAX),);
        assert_eq!(fuel.usage().fuel, u64::MAX);

        let mut bytes = StaticEvalBudget::new(StaticEvalLimits {
            max_semantic_bytes: u64::MAX,
            ..limits()
        });
        bytes.charge_semantic_bytes(u64::MAX).unwrap();
        assert_eq!(
            bytes.charge_semantic_bytes(1).unwrap_err(),
            BudgetReport::new(BudgetKind::StaticSemanticBytes, u64::MAX, u64::MAX),
        );

        let mut residuals = StaticEvalBudget::new(StaticEvalLimits {
            max_residual_nodes: u32::MAX,
            ..limits()
        });
        residuals.usage.residual_nodes = u32::MAX;
        assert_eq!(
            residuals.charge_residual_node().unwrap_err(),
            BudgetReport::new(BudgetKind::ResidualNodes, u32::MAX as u64, u64::MAX),
        );

        let mut depth = StaticEvalBudget::new(StaticEvalLimits {
            max_call_depth: u32::MAX,
            ..limits()
        });
        // Constructing this state through the public API would take billions of steps.
        depth.usage.current_call_depth = u32::MAX;
        assert_eq!(
            depth.enter_call().unwrap_err(),
            BudgetReport::new(BudgetKind::StaticCallDepth, u32::MAX as u64, u64::MAX),
        );
        assert_eq!(
            depth
                .charge_cost(StaticEvalCost {
                    max_additional_call_depth: 1,
                    ..StaticEvalCost::default()
                })
                .unwrap_err(),
            BudgetReport::new(BudgetKind::StaticCallDepth, u32::MAX as u64, u64::MAX),
        );
        assert_eq!(depth.usage().current_call_depth, u32::MAX);
    }

    #[test]
    fn call_depth_underflow_is_reported_without_wrapping() {
        let mut budget = StaticEvalBudget::new(limits());
        assert!(!budget.leave_call());
        assert_eq!(budget.usage().current_call_depth, 0);
    }
}
