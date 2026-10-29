//! Distinct identity domains for predicates, variables, and invocation scopes.

from .identity_token import Id

/// Tags identities allocated to variable declarations.
data VariableIdentity()

/// The identity of a variable before qualification by an invocation scope.
type VariableId = Id<VariableIdentity>

/// Tags identities allocated to predicate declarations.
data PredicateIdentity()

/// The identity shared by calls to one predicate declaration.
type PredicateId = Id<PredicateIdentity>

/// Tags identities allocated to query and clause invocation scopes.
data VariableScopeIdentity()

/// The namespace used to standardize variable identities apart.
type VariableScopeId = Id<VariableScopeIdentity>

export (VariableId, PredicateId, VariableScopeId)
