//! Method family reference produced by selector binding.
//!
//! Supports dispatch over multi-method families and dynamic selector shapes.

from .method import Method

/// First-class method family callable produced by dynamic selector binding.
native primitive class Family is Function {
  /// Target receiver instance bound to this family.
  native receiver -> Dynamic

  /// Canonical selector identifying this method family.
  native selector -> Selector

  /// Selector pattern for family member lookup.
  native pattern -> SelectorPattern

  /// Indicates whether this family resolution was exact.
  native isExact -> Bool

  /// Invokes the family zero-argument getter.
  native get() -> Dynamic

  /// Invokes the family setter with `method`.
  ///
  /// @param method — Method or value to assign.
  native set(_ method: Dynamic) -> Dynamic

  /// Reads the current value from this family.
  native value -> Dynamic

  /// Sets the value on this family.
  ///
  /// @param newValue — Value to assign.
  native value=(_ newValue: Dynamic) -> Dynamic

  /// Invokes the family getter using a dynamic call shape.
  ///
  /// The call shape is selected at runtime and has no fixed Tuple specialization here.
  ///
  /// @param shape — Runtime argument shape descriptor.
  native get(_ shape: Dynamic) -> Dynamic

  /// Invokes the family setter using a dynamic call shape.
  ///
  /// The call shape is selected at runtime and has no fixed Tuple specialization here.
  ///
  /// @param shape — Runtime argument shape descriptor.
  /// @param value — Value to assign.
  native set(_ shape: Dynamic, _ value: Dynamic) -> Dynamic
}

/// Method family dictionary holding methods sharing a base name across selectors.
native primitive class MethodFamily is Object {
  /// Binds this method family to `receiver`, returning a [`BoundMethodFamily`].
  ///
  /// @param receiver — Target instance to bind.
  native bind(_ receiver: Dynamic) -> BoundMethodFamily

  /// Returns the list of selectors registered in this family.
  native selectors -> List<Selector>

  /// Returns the number of distinct selectors in this family.
  native size -> Int

  /// Looks up the specific method registered for `selector`.
  ///
  /// @param selector — The exact selector to look up.
  /// @returns The [`Method`] object corresponding to `selector`.
  native methodFor(_ selector: Selector) -> Method
}

/// Method family bound to a concrete receiver instance.
native primitive class BoundMethodFamily is Function {}
