//! Compound construction, decomposition, and term-copy fixtures.

from prolog.control import Goals
from prolog.engine import LogicEngine
from prolog.query import Query
from prolog.base import KnowledgeBase
from prolog.term import Structure, LogicList
from prolog.variable import Variable
from .support import Test

let engine = LogicEngine.new(KnowledgeBase.empty)
let arguments = List<Dynamic>.new()
arguments.append(10)
arguments.append(20)
let point = Structure.fromList(#point, arguments)

let functor = Variable<Dynamic>.named(#functor)
let arity = Variable<Int>.named(#arity)
let functorResult = engine.solve(Query.of(Goals.functor(point, functor, arity))).unwrap
Test.expect(functorResult.size == 1, "functor/3 decomposes a structure")
Test.expect(functorResult.at(0).value(of: functor) == #point, "functor/3 returns the functor")
Test.expect(functorResult.at(0).value(of: arity) == 2, "functor/3 returns the arity")

let components = Variable<Dynamic>.named(#components)
let decomposeResult = engine.solve(Query.of(Goals.univ(point, into: components))).unwrap
Test.expect(decomposeResult.size == 1, "univ decomposes a structure")

let constructed = Variable<Dynamic>.named(#constructed)
let componentValues = List<Dynamic>.new()
componentValues.append(#point)
componentValues.append(10)
componentValues.append(20)
let constructResult = engine.solve(Query.of(
  Goals.univ(constructed, into: LogicList.from(componentValues))
)).unwrap
Test.expect(constructResult.size == 1, "univ constructs a symbolic structure")

let copied = Variable<Dynamic>.named(#copied)
let copyResult = engine.solve(Query.of(Goals.copyTerm(point, into: copied))).unwrap
Test.expect(copyResult.size == 1, "copy_term/2 succeeds for compounds")

let termVariable = Variable<Int>.named(#termVariable)
let variableArguments = List<Dynamic>.new()
variableArguments.append(termVariable)
variableArguments.append(termVariable)
let variableTerm = Structure.fromList(#pair, variableArguments)
let extracted = Variable<Dynamic>.named(#extracted)
let variableResult = engine.solve(Query.of(
  Goals.termVariables(variableTerm, into: extracted)
)).unwrap
Test.expect(variableResult.size == 1, "term_variables/2 extracts variables")

let varResult = engine.solve(Query.of(Goals.isVariable(termVariable))).unwrap
let atomResult = engine.solve(Query.of(Goals.isAtom(#atom))).unwrap
let numberResult = engine.solve(Query.of(Goals.isNumber(42))).unwrap
let compoundResult = engine.solve(Query.of(Goals.isCompound(point))).unwrap
let groundResult = engine.solve(Query.of(Goals.isGround(point))).unwrap
Test.expect(varResult.size == 1, "var/1 recognizes variables")
Test.expect(atomResult.size == 1, "atom/1 recognizes atoms")
Test.expect(numberResult.size == 1, "number/1 recognizes numbers")
Test.expect(compoundResult.size == 1, "compound/1 recognizes structures")
Test.expect(groundResult.size == 1, "ground/1 recognizes ground structures")

let emptyList = LogicList::Nil
let listFunctor = Variable<Dynamic>.named(#listFunctor)
let listFunctorResult = engine.solve(Query.of(Goals.functor(emptyList, listFunctor, 0))).unwrap
Test.expect(listFunctorResult.size == 1, "functor/3 recognizes the empty-list atom")
Test.expect(listFunctorResult.at(0).value(of: listFunctor) == Symbol.intern("[]"), "empty-list functor is []")

Test.pass("telogue-construction")
