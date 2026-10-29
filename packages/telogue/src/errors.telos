//! Recoverable goal-evaluation and search failures.
//! Logical failure produces no answer; these errors describe invalid operations
//! or an exhausted resource budget.

/// Recoverable failures produced while evaluating a Telogue goal.
class LogicError is Error {}

/// An arithmetic or term operation required a value that was still an
/// unbound logic variable.
class LogicInstantiationError is LogicError {}

/// A goal received a value of the wrong runtime kind.
class LogicTypeError is LogicError {}

/// A goal received a value outside its defined domain.
class LogicDomainError is LogicError {}

/// A numeric expression could not be evaluated, for example because of a zero
/// divisor or an invalid numeric operation.
class LogicArithmeticError is LogicError {}

/// Search exceeded a configured step or depth budget.
class LogicResourceError is LogicError {}

impl LogicError {
  /// Creates an error for an operation requiring an instantiated value.
  @class
  instantiation(_ message: String) -> LogicError { LogicInstantiationError.new(message) }

  /// Creates an error for an operand of the wrong runtime kind.
  @class
  typeError(_ message: String) -> LogicError { LogicTypeError.new(message) }

  /// Creates an error for a value outside the operation's valid domain.
  @class
  domain(_ message: String) -> LogicError { LogicDomainError.new(message) }

  /// Creates an error for a numeric operation that cannot be evaluated.
  @class
  arithmetic(_ message: String) -> LogicError { LogicArithmeticError.new(message) }

  /// Creates an error for an exhausted search resource budget.
  @class
  resource(_ message: String) -> LogicError { LogicResourceError.new(message) }
}

export (
  LogicError,
  LogicInstantiationError,
  LogicTypeError,
  LogicDomainError,
  LogicArithmeticError,
  LogicResourceError,
)
