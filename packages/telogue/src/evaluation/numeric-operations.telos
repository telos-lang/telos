//! Exact integer paths, mixed numeric operators, and numeric relations.

from ..errors import LogicError

/// Evaluates numeric operators and comparisons without owning search state.
class NumericOperations {
  /// Evaluates a numeric unary operator.
  @class
  internal arithmeticUnary(
    _ operator: Symbol,
    _ value: Dynamic
  ) -> Result<Object, LogicError> {
    if value is Int {
      if operator == #positive {
        return Result<Object, LogicError>::Ok(value)
      }

      if operator == #negative {
        return Result<Object, LogicError>::Ok(-value)
      }
    }

    if value is Float {
      if operator == #positive {
        return Result<Object, LogicError>::Ok(value)
      }

      if operator == #negative {
        return Result<Object, LogicError>::Ok(-value)
      }
    }
    Result<Object, LogicError>::Error(LogicError.typeError("arithmetic unary operator requires a number"))
  }

  /// Evaluates binary arithmetic, retaining exact integer paths where available.
  @class
  internal arithmeticBinary(
    _ operator: Symbol,
    _ left: Dynamic,
    _ right: Dynamic
  ) -> Result<Object, LogicError> {
    if not (left is Int or left is Float) or not (right is Int or right is Float) {
      return Result<Object, LogicError>::Error(LogicError.typeError("arithmetic binary operator requires numbers"))
    }

    if operator == #floorDivide or operator == #modulo or operator == #remainder {
      if left is Int and right is Int {
        // Keep integer arithmetic exact instead of rounding through Float.

        if right == 0 {
          return Result<Object, LogicError>::Error(LogicError.domain("integer arithmetic division by zero"))
        }

        let floorQuotient = left ~/ right

        if operator == #floorDivide {
          return Result<Object, LogicError>::Ok(floorQuotient)
        }

        if operator == #modulo {
          return Result<Object, LogicError>::Ok(left % right)
        }

        let floorRemainder = left % right

        if floorRemainder == 0 {
          return Result<Object, LogicError>::Ok(0)
        }

        // Opposite signs separate floor division from truncation toward zero.
        let truncQuotient = if (left < 0 and right > 0) or (left > 0 and right < 0) {
          floorQuotient + 1
        } else {
          floorQuotient
        }

        return Result<Object, LogicError>::Ok(left - truncQuotient * right)
      }

      if (right is Int and right == 0) or (right is Float and right == 0.0) {
        return Result<Object, LogicError>::Error(LogicError.domain("numeric arithmetic division by zero"))
      }

      if operator == #floorDivide {
        if left is Int and right is Float {
          return Result<Object, LogicError>::Ok(left ~/ right)
        }

        if left is Float and right is Int {
          return Result<Object, LogicError>::Ok(left ~/ right)
        }

        return Result<Object, LogicError>::Ok(left ~/ right)
      }

      if operator == #modulo {
        if left is Int and right is Float {
          return Result<Object, LogicError>::Ok(left % right)
        }

        if left is Float and right is Int {
          return Result<Object, LogicError>::Ok(left % right)
        }

        return Result<Object, LogicError>::Ok(left % right)
      }

      let dividend = if left is Int { Float.new(left) } else { left }
      let divisor = if right is Int { Float.new(right) } else { right }
      let quotient = dividend / divisor

      if quotient.isNaN or quotient.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("non-finite remainder quotient"))
      }

      let truncated = quotient.truncated
      Result<Object, LogicError>::Ok(dividend - Float.new(truncated) * divisor)
    }

    if operator == #divide {
      let divisor = if right is Int { Float.new(right) } else { right }

      if divisor == 0.0 {
        return Result<Object, LogicError>::Error(LogicError.domain("arithmetic division by zero"))
      }

      let dividend = if left is Int { Float.new(left) } else { left }
      return Result<Object, LogicError>::Ok(dividend / divisor)
    }

    if left is Int and right is Int {
      if operator == #add {
        return Result<Object, LogicError>::Ok(left + right)
      }

      if operator == #subtract {
        return Result<Object, LogicError>::Ok(left - right)
      }

      if operator == #multiply {
        return Result<Object, LogicError>::Ok(left * right)
      }

      if operator == #power {
        if right < 0 {
          if left == 0 {
            return Result<Object, LogicError>::Error(LogicError.domain("zero cannot have a negative exponent"))
          }

          return Result<Object, LogicError>::Ok(Float.new(left) ** Float.new(right))
        }

        return Result<Object, LogicError>::Ok(left ** right)
      }
    }

    let floatLeft = if left is Int { Float.new(left) } else { left }
    let floatRight = if right is Int { Float.new(right) } else { right }

    if operator == #add {
      return Result<Object, LogicError>::Ok(floatLeft + floatRight)
    }

    if operator == #subtract {
      return Result<Object, LogicError>::Ok(floatLeft - floatRight)
    }

    if operator == #multiply {
      return Result<Object, LogicError>::Ok(floatLeft * floatRight)
    }

    if operator == #power {
      if floatLeft == 0.0 and floatRight < 0.0 {
        return Result<Object, LogicError>::Error(LogicError.domain("zero cannot have a negative exponent"))
      }

      return Result<Object, LogicError>::Ok(floatLeft ** floatRight)
    }
    Result<Object, LogicError>::Error(LogicError.arithmetic("unknown arithmetic operator"))
  }

  /// Tests a numeric relation, keeping integer pairs exact and handling NaN.
  @class
  internal numericRelation(_ operator: Symbol, _ left: Dynamic, _ right: Dynamic) -> Bool {
    if left is Float and left.isNaN or right is Float and right.isNaN {
      return operator == #notEqual
    }

    if left is Int and right is Int {
      if operator == #equal {
        return left == right
      }

      if operator == #notEqual {
        return left != right
      }

      if operator == #less {
        return left < right
      }

      if operator == #lessEqual {
        return left <= right
      }

      if operator == #greater {
        return left > right
      }

      return left >= right
    }

    let leftFloat = if left is Int { Float.new(left) } else { left }
    let rightFloat = if right is Int { Float.new(right) } else { right }

    if operator == #equal {
      return leftFloat == rightFloat
    }

    if operator == #notEqual {
      return leftFloat != rightFloat
    }

    if operator == #less {
      return leftFloat < rightFloat
    }

    if operator == #lessEqual {
      return leftFloat <= rightFloat
    }

    if operator == #greater {
      return leftFloat > rightFloat
    }
    leftFloat >= rightFloat
  }
}

export NumericOperations
