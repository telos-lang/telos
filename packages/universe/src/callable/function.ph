//! Abstract function and callable representation.
//!
//! [`Function`] is the root class for invokable routines, methods, and closures.

/// Root abstract class for callable values in Telos.
///
/// Inherited by [`Closure`] and [`Method`]. Provides dynamic invocation, arity inspection,
/// and error-capturing helpers.
native primitive class Function is Object {
  /// Returns the number of positional parameters expected by this callable.
  native arity -> Int

  /// Returns the declared or reflected name of this callable.
  native name -> Symbol

  /// Invokes this callable with a single argument `value`.
  ///
  /// @param value — Positional argument passed to the callable.
  native callWith(_ value: Dynamic) -> Dynamic

  /// Invokes this callable with arbitrary positional arguments.
  ///
  /// @param args — Positional arguments passed to the callable.
  native primitive call(***args: Dynamic) -> Dynamic

  /// Executes this zero-argument callable, capturing any raised `Error` into a `Result`.
  ///
  /// Returns `Result::Ok(value)` upon successful completion, or `Result::Error(e)`
  /// if an error was raised.
  ///
  /// @returns Execution outcome as a `Result`.
  attempt() {
    return || { Result::Ok(self.call()) }.on(Error) |e| { Result::Error(e) }
  }
}
