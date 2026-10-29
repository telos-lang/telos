//! Bounded typing, relation, and member lookup outcomes.
//!
//! Encapsulates bounded, non-panicking outcomes for type queries, relation checks,
//! and member lookup in the presence of incomplete or dynamic code.

/// Base outcome for typing queries.
class TypingResult {}

/// Indicates typing succeeded with a known static type.
class TypingKnown is TypingResult {}

/// Indicates the static type could not be determined.
class TypingUnknown is TypingResult {}

/// Indicates a static type error or invalid type formation.
class TypingInvalid is TypingResult {}

/// Indicates typing metadata was unavailable.
class TypingUnavailable is TypingResult {}

/// Indicates typing was cancelled before completing.
class TypingCancelled is TypingResult {}

/// Indicates typing exceeded its evaluation budget.
class TypingBudgetExceeded is TypingResult {}

/// Indicates an internal failure during typing.
class TypingInternalFailure is TypingResult {}

/// Base outcome for subtyping and relation queries.
class TypeRelationResult {}

/// Indicates the relation was successfully satisfied.
class RelationSatisfied is TypeRelationResult {}

/// Indicates the relation was rejected.
class RelationRejected is TypeRelationResult {}

/// Indicates relation evaluation hit a dynamic boundary.
class RelationDynamicBoundary is TypeRelationResult {}

/// Indicates relation checking was blocked on unresolved variables.
class RelationBlocked is TypeRelationResult {}

/// Indicates relation checking was cancelled.
class RelationCancelled is TypeRelationResult {}

/// Indicates relation checking exceeded evaluation budget.
class RelationBudgetExceeded is TypeRelationResult {}

/// Indicates an internal failure during relation check.
class RelationInternalFailure is TypeRelationResult {}

/// Base outcome for member lookup queries.
class MemberLookupResult {}

/// Indicates the member was found.
class MemberFound is MemberLookupResult {}

/// Indicates the member is absent.
class MemberMissing is MemberLookupResult {}

/// Indicates member lookup encountered a dynamic boundary.
class MemberDynamicBoundary is MemberLookupResult {}

/// Indicates member lookup is blocked on unresolved types.
class MemberBlocked is MemberLookupResult {}

/// Indicates member lookup was cancelled.
class MemberCancelled is MemberLookupResult {}

/// Indicates member lookup exceeded evaluation budget.
class MemberBudgetExceeded is MemberLookupResult {}

/// Indicates an internal failure during member lookup.
class MemberInternalFailure is MemberLookupResult {}
