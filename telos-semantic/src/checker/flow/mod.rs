//! Compiler-owned formal control-flow and path analysis (Spec 04.5).

pub mod graph;
pub mod predicate;
pub mod state;
pub mod transfer;
pub mod worklist;

pub use graph::{FlowEdge, FlowEdgeKind, FlowGraph, FlowNode, FlowNodeKind};
pub use predicate::{
    FlowPredicate, PredicateAuthority, PredicateEntry, TrustedFlowPredicate, extract_flow_proof_facts, extract_proof_facts, extract_trusted_predicate,
    open_proof_predicate_ranges, refine_flow_for_condition,
};
pub use state::{
    BindingReadSafety, FactSet, FieldContractValidity, FieldInitialization, FieldState, FlowInvariantFailure, FlowState, InitializationState,
    join_field_validity,
};

pub use transfer::{AppliedFlowRefinement, PredicateTransfer, apply_predicate, apply_predicate_with_control};
