pub mod allocation;
pub mod application;
pub mod budget;
mod const_native_cost;
mod error;
pub mod machine;
pub(crate) mod pattern;
pub mod residual;
pub mod specialize;
pub(crate) mod value_cost;

pub use allocation::{StaticAllocationId, StaticAllocationState, StaticEvaluationRoot};
pub use application::{
    CanonicalStaticProofFact, StaticApplicationEnvironmentKey, StaticApplicationKey, StaticArgumentIdentity, StaticArgumentSummary, StaticCycle,
    StaticCycleFrame, StaticMemoResult, StaticSpecializationArgument, StaticSpecializationEnvironmentError, StaticSpecializationEnvironmentKey,
};
pub use error::{StaticEvalError, StaticEvalOutcome, StaticEvalTraceFrame};
pub use machine::{
    StaticApplicationMemoAuthority, StaticApplicationMemoKey, StaticArgument, StaticEvalMetrics, StaticEvaluator, StaticMemoEntry, StaticRootCall,
};
pub use residual::{
    StaticEvalTerm, StaticResidualApplication, StaticResidualData, StaticResidualId, StaticResidualMatch, StaticResidualMatchArm, StaticResidualParameter,
    StaticResidualRef, StaticResidualStore, StaticResidualStoreError, StaticResidualStoreId, StaticResidualTerm,
};
pub use specialize::specialize_residual;
