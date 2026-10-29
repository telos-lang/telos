//! First-class closure capturing lexical scope.
//!
//! [`Closure`] represents an anonymous function or block that captures its
//! enclosing lexical environment, supporting invocation, error handling, and loops.

/// First-class closure value inheriting from [`Function`].
native primitive class Closure is Function {
  /// Returns the arity of this closure.
  native arity -> Int

  /// Returns the synthetic or debug name of this closure.
  native name -> Symbol

  /// Executes this closure repeatedly while evaluating `body`.
  ///
  /// @param body — Loop body closure to execute on each iteration.
  native whileTrue(_ body: Dynamic) -> Dynamic

  /// Executes this closure with an active error handler for `error`.
  ///
  /// @param error — Error class or pattern to catch.
  /// @param handler — Callback invoked with the caught error value.
  native on(_ error: Dynamic, _ handler: Dynamic) -> Dynamic

  /// Registers a guaranteed cleanup block that executes when this closure completes.
  ///
  /// @param cleanup — Zero-argument callable executed after completion or unwind.
  native ensure(_ cleanup: Dynamic) -> Dynamic
}
