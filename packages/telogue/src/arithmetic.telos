//! Arithmetic expression values evaluated against the current substitution.
//! Expressions describe computation; constructing one does not evaluate it.

from .variable import Variable

/// Explicit arithmetic syntax for the typed Telogue API. The evaluator lives
/// in the engine so expressions can read the current scoped substitution.
data ArithmeticExpr {
  /// A numeric value or a variable read through the current substitution.
  Term(_ value: Dynamic)

  /// A unary operator applied to another arithmetic expression.
  Unary(_ operator: Symbol, _ operand: Dynamic)

  /// A binary operator whose operands are evaluated left to right.
  Binary(_ operator: Symbol, _ left: Dynamic, _ right: Dynamic)

  /// A named numeric function with expression-valued arguments.
  Function(_ name: Symbol, _ arguments: List<Dynamic>)
}

impl ArithmeticExpr {
  /// Wraps a number or variable to be resolved when the goal executes.
  @class
  term(_ value: Dynamic) -> Self { ArithmeticExpr::Term(value) }

  /// Wraps a numeric literal without evaluating it.
  @class
  literal(_ value: Dynamic) -> Self { self.term(value) }

  /// Wraps a typed variable whose numeric binding will be read at execution.
  @class
  variable<T>(_ value: Variable<T>) -> Self { self.term(value) }

  /// Describes a unary arithmetic operation.
  @class
  unary(_ operator: Symbol, _ operand: ArithmeticExpr) -> Self {
    ArithmeticExpr::Unary(operator, operand)
  }

  /// Describes unary plus.
  @class
  positive(_ operand: ArithmeticExpr) -> Self { self.unary(#positive, operand) }

  /// Describes arithmetic negation.
  @class
  negative(_ operand: ArithmeticExpr) -> Self { self.unary(#negative, operand) }

  /// Describes a binary arithmetic operation.
  @class
  binary(_ operator: Symbol, _ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    ArithmeticExpr::Binary(operator, left, right)
  }

  /// Describes addition.
  @class
  add(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    self.binary(#add, left, right)
  }

  /// Describes subtraction.
  @class
  subtract(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    self.binary(#subtract, left, right)
  }

  /// Describes multiplication.
  @class
  multiply(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    self.binary(#multiply, left, right)
  }

  /// Describes floating-point division.
  @class
  divide(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    self.binary(#divide, left, right)
  }

  /// Describes division rounded toward negative infinity.
  @class
  floorDivide(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    self.binary(#floorDivide, left, right)
  }

  /// Describes modulo using the floor-division quotient.
  @class
  modulo(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    self.binary(#modulo, left, right)
  }

  /// Describes remainder using a quotient truncated toward zero.
  @class
  remainder(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    self.binary(#remainder, left, right)
  }

  /// Describes exponentiation.
  @class
  power(_ left: ArithmeticExpr, _ right: ArithmeticExpr) -> Self {
    self.binary(#power, left, right)
  }

  /// Describes a named arithmetic function over expression arguments.
  @class
  call(_ name: Symbol, _ arguments: List<Dynamic>) -> Self {
    ArithmeticExpr::Function(name, arguments)
  }
}

export ArithmeticExpr
