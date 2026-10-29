//! Validated compound construction from a functor or univ components.

from ..variable import Variable
from ..term import (Structure, LogicList)
from ..errors import LogicError

/// Builds compound terms after validating their symbolic shape.
class TermConstruction {
  /// Checks functor and arity, then constructs a term with fresh arguments.
  @class
  internal constructedFunctor(
    _ functor: Dynamic,
    _ arity: Dynamic
  ) -> Result<Object, LogicError> {
    if not (arity is Int) {
      return Result<Object, LogicError>::Error(LogicError.typeError("arity must be an integer"))
    }

    if arity < 0 {
      return Result<Object, LogicError>::Error(LogicError.domain("arity must be non-negative"))
    }

    if arity == 0 {
      if functor is Symbol or functor is Int or functor is Float {
        return Result<Object, LogicError>::Ok(functor)
      }

      return Result<Object, LogicError>::Error(
        LogicError.typeError("zero-arity functor must be an atom or number")
      )
    }

    if not functor.is(Symbol) {
      return Result<Object, LogicError>::Error(LogicError.typeError("compound functor must be an atom"))
    }

    let args = List<Dynamic>.withCapacity(arity)
    let mut index = 0

    while index < arity {
      args.append(Variable<Dynamic>.anonymous)
      index = index + 1
    }
    Result<Object, LogicError>::Ok(Structure.fromList(functor, args))
  }

  /// Builds a term from a nonempty univ list, recognizing the ./2 list cell.
  @class
  internal constructedFromComponents(_ values: List<Dynamic>) -> Result<Object, LogicError> {
    if values.isEmpty {
      return Result<Object, LogicError>::Error(LogicError.domain("univ requires a non-empty list"))
    }

    let functor: Dynamic = values.at(0)

    if values.size == 1 {
      return Result<Object, LogicError>::Ok(functor)
    }

    if not functor.is(Symbol) {
      return Result<Object, LogicError>::Error(LogicError.typeError("univ compound functor must be an atom"))
    }

    let args = List<Dynamic>.withCapacity(values.size - 1)
    let mut index = 1

    while index < values.size {
      args.append(values.at(index))
      index = index + 1
    }

    if functor == Symbol.intern(".") and args.size == 2 {
      // Prolog's ./2 compound is the head/tail representation of a list cell.
      return Result<Object, LogicError>::Ok(LogicList::Cons(args.at(0), args.at(1)))
    }
    Result<Object, LogicError>::Ok(Structure.fromList(functor, args))
  }
}

export TermConstruction
