//! Answer-stream ordering, exhaustion, and resource-limit fixtures.

from prolog.control import Goals
from prolog.engine import LogicEngine, SearchLimits
from prolog.errors import LogicResourceError
from prolog.query import Query
from prolog.base import KnowledgeBase
from prolog.predicate import Predicate
from prolog.variable import Variable
from .support import Test

let choice = Predicate<*Int>.named(#streamChoice)
let firstFact = choice(1)
let secondFact = choice(2)
let database = KnowledgeBase.of(firstFact, secondFact)
let engine = LogicEngine.new(database)

let eagerValue = Variable<Int>.named(#eagerValue)
let eager = engine.solve(Query.of(choice(eagerValue))).unwrap
let lazyValue = Variable<Int>.named(#lazyValue)
let lazy = engine.stream(Query.of(choice(lazyValue))).collect.unwrap
Test.expect(eager.size == lazy.size, "lazy and eager collection have the same size")
Test.expect(eager.at(0).value(of: eagerValue) == lazy.at(0).value(of: lazyValue), "first answer order is preserved")
Test.expect(eager.at(1).value(of: eagerValue) == lazy.at(1).value(of: lazyValue), "second answer order is preserved")

let nextValue = Variable<Int>.named(#nextValue)
let stream = engine.stream(Query.of(choice(nextValue)))
match stream.next {
  Result::Ok(option) => {
    Test.expect(option.isSome, "first next returns a solution")
  }
  Result::Error(_) => { Test.expect(false, "first next should not fail") }
}
match stream.next {
  Result::Ok(option) => {
    Test.expect(option.isSome, "second next returns a solution")
  }
  Result::Error(_) => { Test.expect(false, "second next should not fail") }
}
match stream.next {
  Result::Ok(option) => {
    Test.expect(option.isNone, "exhausted stream returns None")
  }
  Result::Error(_) => { Test.expect(false, "exhaustion should not fail") }
}

let boundedValue = Variable<Int>.named(#boundedValue)
let bounded = engine.stream(
  Query.of(choice(boundedValue)),
  limits: SearchLimits.new(maxSteps: 0, maxDepth: 0, maxSolutions: 1)
).collect.unwrap
Test.expect(bounded.size == 1, "solution limit ends enumeration normally")

let limitedValue = Variable<Int>.named(#limitedValue)
let limited = engine.solve(
  Query.of(choice(limitedValue)),
  limits: SearchLimits.new(maxSteps: 1, maxDepth: 0, maxSolutions: 0)
)
match limited {
  Result::Ok(_) => { Test.expect(false, "step exhaustion should be an error") }
  Result::Error(error) => { Test.expect(error.is(LogicResourceError), "step exhaustion error kind") }
}

Test.pass("telogue-stream")
