//! First-class class representation.
//!
//! [`Class`] represents instantiable object types in Telos. It inherits
//! from [`Behavior`] to provide method dictionary reflection, instantiation,
//! and member definition.

from .behavior import Behavior

/// First-class instantiable class in Telos.
native primitive class Class is Behavior {
  /// Dynamically attaches a member to this class definition.
  ///
  /// @param member — The member declaration or method to add.
  native +(_ member: Dynamic) -> Dynamic

  internal native primitive allocate() -> Dynamic

  /// Instantiates a new instance of this class without initializing custom fields.
  ///
  /// @returns A freshly allocated instance of this class.
  new() { allocate() }
}

export Class
