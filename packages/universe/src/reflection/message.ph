//! Reified message invocation object.
//!
//! [`Message`] represents an unhandled or dynamically captured invocation,
//! containing the message selector, string name, label components, and arguments.

/// Reified message invocation passed to fallback dispatchers like `doesNotUnderstand`.
native class Message is Object {
  /// The message selector symbol.
  native selector -> Symbol

  /// The string representation of this message selector.
  native name -> String

  /// The list of keyword or positional argument labels.
  native labels -> List<Symbol>

  /// Positional and labeled arguments supplied to this invocation.
  ///
  /// Runtime message arguments retain their call-site-selected shape.
  native args -> Dynamic
}

export Message
