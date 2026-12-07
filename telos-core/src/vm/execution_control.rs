//! Cooperative execution budget, deadline, and cancellation control for VM cells.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// Resource limits applied to a single bounded VM execution attempt.
#[derive(Debug, Clone, Default)]
pub struct ExecutionBudget {
    pub max_steps: Option<u64>,
    pub max_allocated_bytes: Option<u64>,
    pub deadline: Option<Instant>,
}

/// Cooperative cancellation token checked at VM dispatch safepoints.
#[derive(Debug, Clone, Default)]
pub struct ExecutionCancellation {
    cancelled: Arc<AtomicBool>,
}

impl ExecutionCancellation {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    #[inline]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

/// Active host execution-control state owned by a [`super::VM`] while driving a cell.
#[derive(Debug, Clone)]
pub struct ExecutionControl {
    budget: ExecutionBudget,
    cancellation: ExecutionCancellation,
    steps: u64,
    allocation_baseline: u64,
}

impl ExecutionControl {
    pub fn new(budget: ExecutionBudget, cancellation: ExecutionCancellation, allocation_baseline: u64) -> Self {
        Self {
            budget,
            cancellation,
            steps: 0,
            allocation_baseline,
        }
    }

    pub fn budget(&self) -> &ExecutionBudget {
        &self.budget
    }

    pub fn cancellation(&self) -> &ExecutionCancellation {
        &self.cancellation
    }

    pub fn steps(&self) -> u64 {
        self.steps
    }

    pub fn allocation_baseline(&self) -> u64 {
        self.allocation_baseline
    }

    #[inline]
    pub(crate) fn charge_step(&mut self, deadline_clock_read: &mut bool) -> Result<(), crate::error::VmResourceTermination> {
        if self.cancellation.is_cancelled() {
            return Err(crate::error::VmResourceTermination::Cancelled);
        }
        self.steps = self.steps.saturating_add(1);
        if let Some(limit) = self.budget.max_steps
            && self.steps > limit
        {
            return Err(crate::error::VmResourceTermination::StepBudgetExceeded { limit, used: self.steps });
        }
        if let Some(deadline) = self.budget.deadline {
            *deadline_clock_read = true;
            if Instant::now() >= deadline {
                return Err(crate::error::VmResourceTermination::DeadlineExceeded);
            }
        }
        Ok(())
    }

    #[inline]
    pub(crate) fn allocation_limit(&self) -> Option<u64> {
        self.budget.max_allocated_bytes
    }
}
