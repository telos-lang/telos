//! Standard term-order and strict-identity fixtures.

from prolog.control import Goals
from prolog.engine import LogicEngine
from prolog.query import Query
from prolog.base import KnowledgeBase
from prolog.predicate import Predicate
from prolog.term import Structure, LogicList
from prolog.variable import Variable
from prolog.term_order import TermOrder
from .support import Test

let variableA = Variable<Int>.named(#variableA)
let variableB = Variable<Int>.named(#variableB)
Test.expect(TermOrder.compare(variableA, variableB) == Ordering::Less, "variables use identity order")
Test.expect(TermOrder.compare(1, 1.0) == Ordering::Equal, "integer and float numbers compare numerically")
let nan = Float.parse("NaN").unwrap
Test.expect(TermOrder.compare(nan, nan) == Ordering::Equal, "NaNs compare equal only for term order")
let negativeInfinity = Float.parse("-Infinity").unwrap
let positiveInfinity = Float.parse("Infinity").unwrap
Test.expect(TermOrder.compare(negativeInfinity, 0.0) == Ordering::Less, "negative infinity precedes finite numbers")
Test.expect(TermOrder.compare(0.0, positiveInfinity) == Ordering::Less, "finite numbers precede positive infinity")
Test.expect(TermOrder.compare(positiveInfinity, nan) == Ordering::Less, "positive infinity precedes NaN")
Test.expect(TermOrder.compare(#alpha, #beta) == Ordering::Less, "atoms compare lexically")

let leftArguments = List<Dynamic>.new()
leftArguments.append(1)
leftArguments.append(2)
let rightArguments = List<Dynamic>.new()
rightArguments.append(1)
rightArguments.append(3)
let leftPoint = Structure.fromList(#point, leftArguments)
let rightPoint = Structure.fromList(#point, rightArguments)
Test.expect(TermOrder.compare(leftPoint, rightPoint) == Ordering::Less, "compound arguments compare recursively")
Test.expect(TermOrder.compare(LogicList::Nil, LogicList::Cons(1, LogicList::Nil)) == Ordering::Less, "empty list is the list atom")

let firstPredicate = Predicate<*Int>.named(#same)
let secondPredicate = Predicate<*Int>.named(#same)
let firstRelationship = firstPredicate(1)
let secondRelationship = secondPredicate(1)
Test.expect(TermOrder.compare(firstRelationship, secondRelationship) == Ordering::Less, "predicate identity breaks relationship ties")

let engine = LogicEngine.new(KnowledgeBase.empty)
let compared = Variable<Symbol>.named(#compared)
let compareResult = engine.solve(Query.of(
  Goals.compare(compared, #left, #right)
)).unwrap
Test.expect(compareResult.size == 1, "compare/3 produces one answer")
Test.expect(compareResult.at(0).value(of: compared) == #less, "compare/3 reports the standard order")

let equalResult = engine.solve(Query.of(Goals.termEqual(1, 1))).unwrap
let notEqualResult = engine.solve(Query.of(Goals.termNotEqual(1, 1.0))).unwrap
Test.expect(equalResult.size == 1, "term equality succeeds without binding")
Test.expect(notEqualResult.size == 1, "term disequality succeeds without binding")

Test.pass("telogue-ordering")
