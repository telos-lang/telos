//! Runtime type-form descriptors and applications.
//!
//! Provides structured descriptors for various type shapes: applied types,
//! union types, tuples, records, callable signatures, and lambda types.

/// Base class for all structured runtime type descriptors.
class TypeDescriptor {}

/// Generic type application (e.g. `List<Int>`).
class AppliedType is TypeDescriptor {}

/// Union type descriptor (e.g. `Int | String`).
class UnionType is TypeDescriptor {}

/// Fixed-shape tuple type descriptor.
class TupleType is TypeDescriptor {}

/// Structural record type descriptor.
class RecordType is TypeDescriptor {}

/// Callable function type descriptor.
class CallableType is TypeDescriptor {}

/// Type-level lambda abstraction.
class TypeLambda is TypeDescriptor {}

/// Special or sentinel type descriptor (e.g. `Never`, `Dynamic`).
class SpecialType is TypeDescriptor {}

/// Self-referential type binding (`Self`).
class SelfType is TypeDescriptor {}
