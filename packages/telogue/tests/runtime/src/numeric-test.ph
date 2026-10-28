//! Arithmetic evaluation, numeric domains, and error fixtures.

from prolog.arithmetic import ArithmeticExpr
from prolog.control import Goals
from prolog.engine import LogicEngine
from prolog.query import Query
from prolog.base import KnowledgeBase
from prolog.variable import Variable
from prolog.errors import LogicDomainError, LogicTypeError
from .support import Test

let arithmeticEngine = LogicEngine.new(KnowledgeBase.empty)

let integerValue = Variable<Int>.named(#integerValue)
let integerResults = arithmeticEngine.solve(Query.of(
  Goals.is(
    integerValue,
    ArithmeticExpr.add(
      ArithmeticExpr.literal(2),
      ArithmeticExpr.multiply(ArithmeticExpr.literal(3), ArithmeticExpr.literal(4))
    )
  )
))
Test.expect(integerResults.isOk, "integer arithmetic should solve")
match integerResults {
  Result::Ok(solutions) => {
    Test.expectEqual(solutions.size, 1)
    Test.expectEqual(solutions.at(0).value(of: integerValue), 14)
  }
  Result::Error(_) => { Test.expect(false, "integer arithmetic returned an error") }
}

let mixedValue = Variable<Float>.named(#mixedValue)
let mixedResults = arithmeticEngine.solve(Query.of(
  Goals.is(
    mixedValue,
    ArithmeticExpr.divide(ArithmeticExpr.literal(7), ArithmeticExpr.literal(2))
  )
))
Test.expect(mixedResults.isOk, "true division should solve")

let comparisonResults = arithmeticEngine.solve(Query.of(
  Goals.numericLess(
    ArithmeticExpr.literal(2),
    ArithmeticExpr.literal(3)
  )
))
Test.expect(comparisonResults.isOk, "numeric comparison should solve")
match comparisonResults {
  Result::Ok(solutions) => { Test.expectEqual(solutions.size, 1) }
  Result::Error(_) => { Test.expect(false, "numeric comparison returned an error") }
}

let unbound = Variable<Int>.named(#unbound)
let errorResults = arithmeticEngine.solve(Query.of(
  Goals.numericLess(ArithmeticExpr.term(unbound), ArithmeticExpr.literal(1))
))
match errorResults {
  Result::Ok(_) => { Test.expect(false, "unbound arithmetic should fail with an error") }
  Result::Error(error) => {
    Test.expect(error.is(LogicInstantiationError), "unbound arithmetic error kind")
  }
}

let floorValue = Variable<Int>.named(#floorValue)
let floorResults = arithmeticEngine.solve(Query.of(
  Goals.is(floorValue, ArithmeticExpr.floorDivide(ArithmeticExpr.literal(-7), ArithmeticExpr.literal(2)))
)).unwrap
Test.expect(floorResults.at(0).value(of: floorValue) == -4, "floor division uses floor semantics")

let moduloValue = Variable<Int>.named(#moduloValue)
let moduloResults = arithmeticEngine.solve(Query.of(
  Goals.is(moduloValue, ArithmeticExpr.modulo(ArithmeticExpr.literal(-7), ArithmeticExpr.literal(2)))
)).unwrap
Test.expect(moduloResults.at(0).value(of: moduloValue) == 1, "modulo uses floor remainder semantics")

let remainderValue = Variable<Int>.named(#remainderValue)
let remainderResults = arithmeticEngine.solve(Query.of(
  Goals.is(remainderValue, ArithmeticExpr.remainder(ArithmeticExpr.literal(-7), ArithmeticExpr.literal(2)))
)).unwrap
Test.expect(remainderResults.at(0).value(of: remainderValue) == -1, "remainder uses truncation semantics")

let powerValue = Variable<Int>.named(#powerValue)
let powerResults = arithmeticEngine.solve(Query.of(
  Goals.is(powerValue, ArithmeticExpr.power(ArithmeticExpr.literal(2), ArithmeticExpr.literal(10)))
)).unwrap
Test.expect(powerResults.at(0).value(of: powerValue) == 1024, "integer powers remain exact")

let squareRootValue = Variable<Float>.named(#squareRootValue)
let squareRootArguments = List<Dynamic>.new()
squareRootArguments.append(9.0)
let squareRootResults = arithmeticEngine.solve(Query.of(
  Goals.is(squareRootValue, ArithmeticExpr.call(#sqrt, squareRootArguments))
)).unwrap
Test.expect(squareRootResults.at(0).value(of: squareRootValue) == 3.0, "math functions use universe math")

let typeErrorResults = arithmeticEngine.solve(Query.of(
  Goals.numericEqual(ArithmeticExpr.term(#notANumber), ArithmeticExpr.literal(1))
))
match typeErrorResults {
  Result::Ok(_) => { Test.expect(false, "nonnumeric arithmetic should fail") }
  Result::Error(error) => { Test.expect(error.is(LogicTypeError), "nonnumeric arithmetic error kind") }
}

let zeroResults = arithmeticEngine.solve(Query.of(
  Goals.is(
    Variable<Float>.named(#zeroResult),
    ArithmeticExpr.divide(ArithmeticExpr.literal(1), ArithmeticExpr.literal(0))
  )
))
match zeroResults {
  Result::Ok(_) => { Test.expect(false, "division by zero should fail") }
  Result::Error(error) => { Test.expect(error.is(LogicDomainError), "division by zero error kind") }
}

let invalidArguments = List<Dynamic>.new()
invalidArguments.append(-1.0)
let invalidDomainResults = arithmeticEngine.solve(Query.of(
  Goals.is(
    Variable<Float>.named(#invalidResult),
    ArithmeticExpr.call(#sqrt, invalidArguments)
  )
))
match invalidDomainResults {
  Result::Ok(_) => { Test.expect(false, "invalid math domain should fail") }
  Result::Error(error) => { Test.expect(error.is(LogicDomainError), "math domain error kind") }
}

let nanValue = Float.parse("NaN").unwrap
let nanEqual = arithmeticEngine.solve(Query.of(
  Goals.numericEqual(ArithmeticExpr.literal(nanValue), ArithmeticExpr.literal(nanValue))
)).unwrap
let nanUnequal = arithmeticEngine.solve(Query.of(
  Goals.numericNotEqual(ArithmeticExpr.literal(nanValue), ArithmeticExpr.literal(nanValue))
)).unwrap
Test.expect(nanEqual.size == 0, "NaN equality is false")
Test.expect(nanUnequal.size == 1, "NaN inequality is true")

Test.pass("telogue-numeric")
