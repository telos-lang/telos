//! Named numeric function evaluation with arity and domain checks.

from ..errors import LogicError
import universe.math as math

/// Evaluates named numeric functions after checking arity and domain.
class NumericFunctions {
  /// Checks a named function's arity and numeric domain before evaluation.
  @class
  internal arithmeticFunction(
    _ name: Symbol,
    _ arguments: List<Dynamic>
  ) -> Result<Object, LogicError> {
    if arguments.size == 0 {
      return Result<Object, LogicError>::Error(LogicError.domain("arithmetic function requires arguments"))
    }

    let first: Dynamic = arguments.at(0)

    if name == #log {
      if arguments.size != 2 {
        return Result<Object, LogicError>::Error(LogicError.domain("log requires a value and a base"))
      }

      let base: Dynamic = arguments.at(1)

      if not (first.is(Int) or first.is(Float)) or not (base.is(Int) or base.is(Float)) {
        return Result<Object, LogicError>::Error(LogicError.typeError("log requires numeric arguments"))
      }

      let valueFloat = if first.is(Int) { Float.new(first) } else { first }
      let baseFloat = if base.is(Int) { Float.new(base) } else { base }

      if valueFloat <= 0.0 or baseFloat <= 0.0 or baseFloat == 1.0 or
        valueFloat.isNaN or valueFloat.isInfinite or baseFloat.isNaN or baseFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("log arguments are outside their domain"))
      }

      return Result<Object, LogicError>::Ok(math.log(valueFloat, baseFloat))
    }

    if arguments.size != 1 {
      return Result<Object, LogicError>::Error(LogicError.domain("arithmetic function has the wrong arity"))
    }

    if name == #abs {
      if first.is(Int) { return Result<Object, LogicError>::Ok(if first < 0 { -first } else { first }) }

      if first.is(Float) {
        return Result<Object, LogicError>::Ok(first.abs)
      }
    }

    if not (first.is(Int) or first.is(Float)) {
      return Result<Object, LogicError>::Error(LogicError.typeError("arithmetic function requires numbers"))
    }

    let firstFloat = if first.is(Int) { Float.new(first) } else { first }

    if name == #sqrt {
      if firstFloat < 0.0 or firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("sqrt argument is outside its domain"))
      }

      return Result<Object, LogicError>::Ok(math.sqrt(firstFloat))
    }

    if name == #cbrt {
      return Result<Object, LogicError>::Ok(math.cbrt(firstFloat))
    }

    if name == #exp {
      return Result<Object, LogicError>::Ok(math.exp(firstFloat))
    }

    if name == #ln {
      if firstFloat <= 0.0 or firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("ln argument is outside its domain"))
      }

      return Result<Object, LogicError>::Ok(math.ln(firstFloat))
    }

    if name == #log2 {
      if firstFloat <= 0.0 or firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("log2 argument is outside its domain"))
      }

      return Result<Object, LogicError>::Ok(math.log2(firstFloat))
    }

    if name == #log10 {
      if firstFloat <= 0.0 or firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("log10 argument is outside its domain"))
      }

      return Result<Object, LogicError>::Ok(math.log10(firstFloat))
    }

    if name == #sin {
      return Result<Object, LogicError>::Ok(math.sin(firstFloat))
    }

    if name == #cos {
      return Result<Object, LogicError>::Ok(math.cos(firstFloat))
    }

    if name == #tan {
      return Result<Object, LogicError>::Ok(math.tan(firstFloat))
    }

    if name == #asin {
      if firstFloat < -1.0 or firstFloat > 1.0 or firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("asin argument is outside its domain"))
      }

      return Result<Object, LogicError>::Ok(math.asin(firstFloat))
    }

    if name == #acos {
      if firstFloat < -1.0 or firstFloat > 1.0 or firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("acos argument is outside its domain"))
      }

      return Result<Object, LogicError>::Ok(math.acos(firstFloat))
    }

    if name == #atan {
      return Result<Object, LogicError>::Ok(math.atan(firstFloat))
    }

    if name == #floor {
      if firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("floor argument is not finite"))
      }

      return Result<Object, LogicError>::Ok(firstFloat.floor)
    }

    if name == #ceil {
      if firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("ceil argument is not finite"))
      }

      return Result<Object, LogicError>::Ok(firstFloat.ceil)
    }

    if name == #truncate {
      if firstFloat.isNaN or firstFloat.isInfinite {
        return Result<Object, LogicError>::Error(LogicError.domain("truncate argument is not finite"))
      }

      return Result<Object, LogicError>::Ok(firstFloat.truncated)
    }
    Result<Object, LogicError>::Error(LogicError.domain("unknown arithmetic function"))
  }
}

export NumericFunctions
