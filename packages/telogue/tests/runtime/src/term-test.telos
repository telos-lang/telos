//! Compound arguments, kind predicates, and logic-list fixtures.

from prolog.control import Goals
from prolog.engine import LogicEngine
from prolog.query import Query
from prolog.base import KnowledgeBase
from prolog.term import Structure, LogicList
from prolog.variable import Variable
from .support import Test

let engine = LogicEngine.new(KnowledgeBase.empty)
let variable = Variable<Int>.named(#variable)
let structureArguments = List<Dynamic>.new()
structureArguments.append(1)
structureArguments.append(2)
let structure = Structure.fromList(#point, structureArguments)

let orderResults = engine.solve(Query.of(
  Goals.termLess(1, structure)
))
match orderResults {
  Result::Ok(solutions) => { Test.expectEqual(solutions.size, 1) }
  Result::Error(_) => { Test.expect(false, "standard term ordering should solve") }
}

let varResults = engine.solve(Query.of(Goals.isVariable(variable)))
let nonvarResults = engine.solve(Query.of(Goals.isNonVariable(structure)))
Test.expect(varResults.isOk, "var/1 should solve")
Test.expect(nonvarResults.isOk, "nonvar/1 should solve")

let argument = Variable<Int>.named(#argument)
let argResults = engine.solve(Query.of(
  Goals.arg(2, structure, into: argument)
))
match argResults {
  Result::Ok(solutions) => {
    Test.expectEqual(solutions.size, 1)
    Test.expectEqual(solutions.at(0).value(of: argument), 2)
  }
  Result::Error(_) => { Test.expect(false, "arg/3 should solve") }
}

let copied = Variable<Dynamic>.named(#copied)
let copiedResults = engine.solve(Query.of(
  Goals.copyTerm(structure, into: copied)
))
Test.expect(copiedResults.isOk, "copy_term/2 should solve")

let listResult = LogicList.from(List<Dynamic>.new())
Test.expect(listResult == LogicList::Nil, "empty logic list construction")
Test.pass("telogue-terms")
