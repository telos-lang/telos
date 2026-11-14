//! Shared presentation-neutral interactive cell evaluation kernel for Telos.

pub mod cell;
pub mod diagnostic;
pub mod session;

pub use cell::CellOutcome;
pub use diagnostic::{CellDiagnostic, CellDiagnosticPhase, InteractiveFailure};
pub use session::InteractiveSession;
