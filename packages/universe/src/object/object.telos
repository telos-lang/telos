//! Root object model and foundational class hierarchy for Telos.
//!
//! [`Object`] is the primordial superclass of all values and classes. It defines
//! reflection, identity, classification, and relational comparisons.

/// Primordial root class for all objects in Telos.
///
/// Provides basic object identity, string formatting, dynamic invocation, classification (`is`),
/// and relational comparison operators derived from bilateral comparison.
native primitive class Object {
  /// Returns the reflection name of this object's class.
  native name -> Dynamic

  /// Returns the class of this object.
  native primitive class -> Dynamic

  /// Rebinds the runtime class of this object.
  ///
  /// @param value — The target class.
  native class=(_ value: Dynamic) -> Unit

  /// Returns a human-readable string representation of this object.
  native toString -> String

  /// Returns an integer hash code for this object.
  native primitive hash -> Int

  /// Tests equality between this object and `other`.
  ///
  /// @param other — The value to compare against.
  /// @returns `true` if this object equals `other`; otherwise `false`.
  native ==(_ other: Dynamic) -> Bool

  /// Tests inequality between this object and `other`.
  ///
  /// @param other — The value to compare against.
  /// @returns `true` if this object is not equal to `other`; otherwise `false`.
  native !=(_ other: Dynamic) -> Bool

  /// Tests exact reference identity between this object and `other`.
  ///
  /// @param other — The value to compare against.
  /// @returns `true` if both operands refer to the exact same runtime object.
  native primitive ===(_ other: Dynamic) -> Bool

  /// Tests pattern or classification matching against `other`.
  ///
  /// @param other — The pattern or value to match against.
  /// @returns `true` if this object matches `other`.
  native matches(_ other: Dynamic) -> Bool

  /// Determines whether this object responds to the message identified by `selector`.
  ///
  /// @param selector — The message selector to inspect.
  /// @returns `true` if this object's class hierarchy implements `selector`.
  native understands(_ selector: Dynamic) -> Bool

  /// Dynamically invokes the method identified by `selector` with positional `args`.
  ///
  /// @param selector — The message selector to invoke.
  /// @param args — Variable arguments passed to the method.
  /// @returns The outcome of the method invocation.
  native primitive perform(_ selector: Dynamic, ***args: Dynamic) -> Dynamic

  /// Determines whether this object responds to `selector`.
  ///
  /// @param selector — The message selector to check.
  /// @returns `true` if this object handles `selector`.
  native respondsTo(_ selector: Dynamic) -> Bool

  /// Fallback handler invoked when dynamic dispatch fails to locate a method for `message`.
  ///
  /// @param message — The reified invocation message that failed to dispatch.
  /// @returns The fallback outcome or raises an error.
  native doesNotUnderstand(_ message: Dynamic) -> Dynamic

  /// Returns the reflected method object implementing `selector` on this object's class.
  ///
  /// @param selector — The message selector to look up.
  /// @returns The reified [`Method`] object, or `None` if not found.
  native primitive methodFor(_ selector: Dynamic) -> Dynamic

  internal native primitive invariantEnter() -> Dynamic

  internal native primitive invariantExit() -> Dynamic

  internal native rawAttributes -> Dynamic

  internal native attachAttribute(_ attribute: Dynamic) -> Dynamic

  internal native freezeAttributes() -> Dynamic

  /// Tests whether this object is an instance of `cls` or one of its subclasses.
  ///
  /// @param cls — The class to test against.
  /// @returns `true` if `cls` is found in the ancestor chain; otherwise `false`.
  is(_ cls) {
    let mut c = self.class
    while not (c === None) {
      if c === cls {
        return true
      }
      c = c.superclass
    }
    false
  }

  /// Tests whether this object is an exact, direct instance of `cls` (ignoring subclasses).
  ///
  /// @param cls — The class to test against.
  /// @returns `true` if direct class equals `cls`; otherwise `false`.
  is!(_ cls) { self.class === cls }

  /// Less-than comparison derived from `<=>`.
  ///
  /// @param other — The value to compare against.
  /// @returns `true` if `self <=> other` evaluates to [`Ordering::Less`].
  <(_ other) { (self <=> other) === Ordering::Less }

  /// Less-than-or-equal comparison derived from `<=>`.
  ///
  /// @param other — The value to compare against.
  /// @returns `true` if `self <=> other` is [`Ordering::Less`] or [`Ordering::Equal`].
  <=(_ other) {
    let mut order = (self <=> other)
    (order === Ordering::Less) or (order === Ordering::Equal)
  }

  /// Greater-than comparison derived from `<=>`.
  ///
  /// @param other — The value to compare against.
  /// @returns `true` if `self <=> other` evaluates to [`Ordering::Greater`].
  >(_ other) { (self <=> other) === Ordering::Greater }

  /// Greater-than-or-equal comparison derived from `<=>`.
  ///
  /// @param other — The value to compare against.
  /// @returns `true` if `self <=> other` is [`Ordering::Greater`] or [`Ordering::Equal`].
  >=(_ other) {
    let mut order = (self <=> other)
    (order === Ordering::Greater) or (order === Ordering::Equal)
  }
}

export Object
