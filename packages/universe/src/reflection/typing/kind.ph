//! Kind descriptors for runtime type forms.
//!
//! Describes the classifications of types, higher-kinded type constructors,
//! and function kinds in the Telos type system.

/// Root descriptor for the kind of a type or type constructor.
class KindDescriptor {}

/// Kind for concrete, value-level types (`*`).
class AtomicKind is KindDescriptor {}

/// Kind for higher-kinded type constructors (`* -> *`).
class FunctionKind is KindDescriptor {}

/// The canonical atomic kind representing proper value types (`Type`).
class Type is AtomicKind {}

export KindDescriptor, AtomicKind, FunctionKind, Type
