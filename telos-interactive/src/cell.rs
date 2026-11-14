//! Structured interactive cell evaluation outcomes.

use crate::diagnostic::InteractiveFailure;
use telos_core::value::Value;

/// Presentation-neutral outcome of evaluating one interactive Telos cell.
#[derive(Debug)]
pub enum CellOutcome {
    /// An expression cell that produced a value.
    Value(Value),
    /// A statement cell that succeeded without yielding an expression result.
    Unit,
    /// A syntax, dependency, compiler, runtime, resource, or fatal failure.
    Failed(InteractiveFailure),
}
