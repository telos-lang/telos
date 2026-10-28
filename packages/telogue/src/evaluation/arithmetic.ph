//! Arithmetic-expression evaluation against scoped substitutions.

from ..id import VariableScopeId
from ..variable import Variable
from ..scope import ScopedTerm
from ..substitution import Substitution
from ..arithmetic import ArithmeticExpr
from ..errors import LogicError
from .numeric_operations import NumericOperations
from .numeric_functions import NumericFunctions

/// Evaluates numeric expression trees using scoped variable bindings.
class ArithmeticEvaluator {
  /// Resolves a numeric leaf, reporting unbound or nonnumeric operands.
  @class
  internal arithmeticTerm(
    _ value: Dynamic,
    in substitution: Substitution,
    scope: VariableScopeId
  ) -> Result<Object, LogicError> {
    let resolved = substitution.dereference(ScopedTerm(value: value, scope: scope))

    if resolved.raw.is(Variable) {
      return Result<Object, LogicError>::Error(
        LogicError.instantiation("arithmetic expression contains an unbound variable")
      )
    }

    if resolved.raw is Int or resolved.raw is Float {
      return Result<Object, LogicError>::Ok(resolved.raw)
    }
    Result<Object, LogicError>::Error(LogicError.typeError("arithmetic expression requires a number"))
  }

  /// Evaluates an expression from left to right against the current bindings.
  @class
  internal evaluate(
    _ expression: ArithmeticExpr,
    in substitution: Substitution,
    scope: VariableScopeId
  ) -> Result<Object, LogicError> {
    match expression {
      ArithmeticExpr::Term(value) => {
        self.arithmeticTerm(value, in: substitution, scope: scope)
      }
      ArithmeticExpr::Unary(operator, operand) => {
        if not (operand.is(ArithmeticExpr)) {
          return Result<Object, LogicError>::Error(LogicError.typeError("invalid arithmetic operand"))
        }

        match self.evaluate(operand, in: substitution, scope: scope) {
          Result::Ok(value) => NumericOperations.arithmeticUnary(operator, value)
          Result::Error(error) => Result<Object, LogicError>::Error(error)
        }
      }
      ArithmeticExpr::Binary(operator, left, right) => {
        if not (left.is(ArithmeticExpr)) or not (right.is(ArithmeticExpr)) {
          return Result<Object, LogicError>::Error(LogicError.typeError("invalid arithmetic operand"))
        }

        match self.evaluate(left, in: substitution, scope: scope) {
          Result::Error(error) => Result<Object, LogicError>::Error(error)
          Result::Ok(leftValue) => {
            match self.evaluate(right, in: substitution, scope: scope) {
              Result::Ok(rightValue) => NumericOperations.arithmeticBinary(operator, leftValue, rightValue)
              Result::Error(error) => Result<Object, LogicError>::Error(error)
            }
          }
        }
      }
      ArithmeticExpr::Function(name, expressions) => {
        let values = List<Dynamic>.withCapacity(expressions.size)
        let mut index = 0

        while index < expressions.size {
          let expressionValue: Dynamic = expressions.at(index)

          if not (expressionValue.is(ArithmeticExpr)) {
            return Result<Object, LogicError>::Error(LogicError.typeError("invalid arithmetic function argument"))
          }

          match self.evaluate(expressionValue, in: substitution, scope: scope) {
            Result::Ok(value) => { values.append(value) }
            Result::Error(error) => {
              return Result<Object, LogicError>::Error(error)
            }
          }
          index = index + 1
        }
        NumericFunctions.arithmeticFunction(name, values)
      }
    }
  }
}

export ArithmeticEvaluator
