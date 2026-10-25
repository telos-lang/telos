//! Reified method reflection and invocation.
//!
//! [`Method`] represents a compiled method stored within a class's method dictionary,
//! providing selector binding, attribute introspection, and dynamic invocation.

/// Reified method object belonging to a class's method dictionary.
native primitive class Method is Object {
  /// Reifies a method descriptor from a native or runtime value.
  ///
  /// @param value — Method descriptor or primitive reference.
  @class
  native new(_ value: Dynamic) -> Method

  /// Returns the arity of this method.
  native arity -> Int

  /// Returns the symbol name of this method.
  native name -> Symbol

  /// Invokes this method on `receiver` with positional arguments `args`.
  ///
  /// @param receiver — Target instance on which to invoke the method.
  /// @param args — Positional arguments supplied to the method.
  native primitive invokeOn(_ receiver: Dynamic, ***args: Dynamic) -> Dynamic

  /// Binds this method to a specific `receiver` instance, returning a [`BoundMethod`].
  ///
  /// @param receiver — Target instance to bind.
  native bind(_ receiver: Dynamic) -> BoundMethod

  /// Returns the canonical selector for this method.
  native selector -> Selector

  /// Returns the class or behavior defining this method.
  native holder -> Dynamic

  /// Indicates whether this method is implemented as a native host primitive.
  native isNative -> Bool

  /// Indicates whether this method is a compiler intrinsic.
  native isIntrinsic -> Bool

  /// Returns the implementation classification symbol of this method.
  native implementationKind -> Symbol

  internal native rawAttributes -> Dynamic

  /// Returns all metadata attributes attached to this method declaration.
  attributes { self.rawAttributes }

  /// Filters attached attributes by target class.
  ///
  /// @param cls — Target attribute class to filter by.
  /// @returns List of matching attached attributes.
  attributesOfType(_ cls) { self.rawAttributes.filter |a| { a.is(cls) } }
}

/// Method bound to a specific receiver instance, behaving as a [`Function`].
native primitive class BoundMethod is Function {}

export Method
