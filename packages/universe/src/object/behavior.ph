//! Reflection surface for classes and metaclass behaviors.
//!
//! [`Behavior`] provides introspection capabilities for class hierarchy, methods,
//! selector binding, and attached attributes.

/// Abstract root class for class behaviors and metaclasses.
///
/// Implemented by [`Class`] and [`Metaclass`]. Supplies reflection for methods,
/// superclass navigation, and decorator attribute inspection.
native primitive class Behavior is Object {
  /// Returns the superclass of this behavior.
  native superclass -> Dynamic

  /// Sets the superclass of this behavior.
  ///
  /// @param value — The new superclass behavior.
  native superclass=(_ value: Dynamic) -> Dynamic

  /// Returns the name of this behavior.
  native name -> String

  /// Returns the dictionary of methods defined on this behavior.
  native methods -> Dynamic

  /// Binds or looks up the method family for `selector`.
  ///
  /// @param selector — The selector to bind.
  native >>(_ selector: Dynamic) -> Dynamic

  /// Returns all metadata attributes attached to this behavior.
  attributes { rawAttributes }

  /// Filters attributes by type or class.
  ///
  /// @param cls — Target attribute class.
  /// @returns List of matching attached attributes.
  attributesOfType(_ cls) { rawAttributes.filter(|a| a.is(cls)) }
}

export Behavior
