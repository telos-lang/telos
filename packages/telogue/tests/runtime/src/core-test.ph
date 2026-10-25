//! Resolution, recursion, variable scoping, control, and dynamic-database fixtures.

from prolog.predicate import Predicate
from prolog.variable import Variable
from prolog.query import Query
from prolog.rule import Rule
from prolog.base import KnowledgeBase
from prolog.engine import LogicEngine
from prolog.control import Goals
from prolog.term import (Structure, LogicList)
from .support import Test

data Person {
  Alice
  Bob
  Charlie
  Diana
}

let parent = Predicate<*(Person, Person)>.named(#parent)
let grandparent = Predicate<*(Person, Person)>.named(#grandparent)
let ancestor = Predicate<*(Person, Person)>.named(#ancestor)
let choice = Predicate<*Person>.named(#choice)
let inner = Predicate<*Person>.named(#inner)
let outer = Predicate<*Person>.named(#outer)
let dynamic = Predicate<*Person>.named(#dynamic)

let grandparentFrom = Variable<Person>.named(#grandparentFrom)
let grandchild = Variable<Person>.named(#grandchild)
let middle = Variable<Person>.named(#middle)
let ancestorFrom = Variable<Person>.named(#ancestorFrom)
let ancestorDescendant = Variable<Person>.named(#descendant)
let recursiveAncestor = Variable<Person>.named(#recursiveAncestor)
let recursiveDescendant = Variable<Person>.named(#recursiveDescendant)
let recursiveMiddle = Variable<Person>.named(#recursiveMiddle)
let innerValue = Variable<Person>.named(#innerValue)
let outerValue = Variable<Person>.named(#outerValue)

let aliceParent = Rule {
  head: parent(Person::Alice, Person::Bob),
  body: (),
}

let bobParent = Rule {
  head: parent(Person::Bob, Person::Charlie),
  body: (),
}

let grandparentRule = Rule {
  head: grandparent(grandparentFrom, grandchild),
  body: (
    parent(grandparentFrom, middle),
    parent(middle, grandchild),
  ),
}

let ancestorDirectRule = Rule {
  head: ancestor(ancestorFrom, ancestorDescendant),
  body: (parent(ancestorFrom, ancestorDescendant),),
}

let ancestorRecursiveRule = Rule {
  head: ancestor(recursiveAncestor, recursiveDescendant),
  body: (
    parent(recursiveAncestor, recursiveMiddle),
    ancestor(recursiveMiddle, recursiveDescendant),
  ),
}

let choiceAlice = Rule {
  head: choice(Person::Alice),
  body: (),
}

let choiceBob = Rule {
  head: choice(Person::Bob),
  body: (),
}

let innerRule = Rule {
  head: inner(innerValue),
  body: (
    choice(innerValue),
    Goals.cut,
  ),
}

let outerFirstRule = Rule {
  head: outer(outerValue),
  body: (inner(outerValue),),
}

let outerSecondRule = Rule {
  head: outer(Person::Diana),
  body: (),
}

let knowledgeBase = KnowledgeBase.of(
  aliceParent,
  bobParent,
  grandparentRule,
  ancestorDirectRule,
  ancestorRecursiveRule,
  choiceAlice,
  choiceBob,
  innerRule,
  outerFirstRule,
  outerSecondRule
)

let engine = LogicEngine.new(knowledgeBase)

let aliasLeft = Variable<Person>.named(#aliasLeft)
let aliasRight = Variable<Person>.named(#aliasRight)
let aliasSolutions = engine.solve(Query.of(
  Goals.unify(aliasLeft, aliasRight),
  Goals.unify(aliasRight, Person::Alice)
)).unwrap
Test.expectEqual(aliasSolutions.size, 1)
Test.expectEqual(aliasSolutions.at(0).value(of: aliasLeft), Person::Alice)

let occursVariable = Variable<Person>.named(#occurs)
let recursiveArguments = List<Dynamic>.new()
recursiveArguments.append(occursVariable)
let recursiveTerm = Structure.fromList(#pair, recursiveArguments)
let occursSolutions = engine.solve(Query.of(Goals.unify(occursVariable, recursiveTerm))).unwrap
Test.expectEqual(occursSolutions.size, 0)

let listTail = Variable<Person>.named(#listTail)
let concreteValues = List<Dynamic>.new()
concreteValues.append(Person::Alice)
concreteValues.append(Person::Bob)
let listSolutions = engine.solve(Query.of(
  Goals.unify(
    LogicList.cons(Person::Alice, onto: listTail),
    LogicList.from(concreteValues)
  )
)).unwrap
Test.expectEqual(listSolutions.size, 1)
Test.expectEqual(listSolutions.at(0).value(of: listTail), LogicList.cons(Person::Bob, onto: LogicList::Nil))

let improperSolutions = engine.solve(Query.of(
  Goals.unify(
    LogicList.cons(Person::Alice, onto: Person::Bob),
    LogicList.cons(Person::Alice, onto: Person::Bob)
  )
)).unwrap
Test.expectEqual(improperSolutions.size, 1)

let grandchildQuery = Variable<Person>.named(#grandchildQuery)
let grandparentSolutions = engine.solve(Query.of(grandparent(Person::Alice, grandchildQuery))).unwrap
Test.expectEqual(grandparentSolutions.size, 1)
Test.expectEqual(grandparentSolutions.at(0).value(of: grandchildQuery), Person::Charlie)

let descendant = Variable<Person>.named(#ancestorQuery)
let ancestorSolutions = engine.solve(Query.of(ancestor(Person::Alice, descendant))).unwrap
Test.expectEqual(ancestorSolutions.size, 2)
Test.expectEqual(ancestorSolutions.at(0).value(of: descendant), Person::Bob)
Test.expectEqual(ancestorSolutions.at(1).value(of: descendant), Person::Charlie)

let disjunctionValue = Variable<Person>.named(#disjunctionValue)
let disjunction = Goals.either(
  Query.of(Goals.unify(disjunctionValue, Person::Alice)).goalList,
  alternative: Query.of(Goals.unify(disjunctionValue, Person::Bob)).goalList
)
let disjunctionSolutions = engine.solve(Query.of(disjunction)).unwrap
Test.expectEqual(disjunctionSolutions.size, 2)
Test.expectEqual(disjunctionSolutions.at(0).value(of: disjunctionValue), Person::Alice)
Test.expectEqual(disjunctionSolutions.at(1).value(of: disjunctionValue), Person::Bob)

let negatedValue = Variable<Person>.named(#negatedValue)
let negatedSolutions = engine.solve(Query.of(
  Goals.unify(negatedValue, Person::Alice),
  Goals.not(Query.of(Goals.unify(negatedValue, Person::Bob)))
)).unwrap
Test.expectEqual(negatedSolutions.size, 1)
Test.expectEqual(negatedSolutions.at(0).value(of: negatedValue), Person::Alice)

let isolatedValue = Variable<Person>.named(#isolatedValue)
let isolatedSolutions = engine.solve(Query.of(
  Goals.not(Query.of(Goals.unify(isolatedValue, Person::Alice)))
)).unwrap
Test.expectEqual(isolatedSolutions.size, 0)

let onceValue = Variable<Person>.named(#onceValue)
let onceSolutions = engine.solve(Query.of(Goals.once(Query.of(
  Goals.either(
    Query.of(Goals.unify(onceValue, Person::Alice)).goalList,
    alternative: Query.of(Goals.unify(onceValue, Person::Bob)).goalList
  )
)))).unwrap
Test.expectEqual(onceSolutions.size, 1)
Test.expectEqual(onceSolutions.at(0).value(of: onceValue), Person::Alice)

let cutValue = Variable<Person>.named(#cutValue)
let cutSolutions = engine.solve(Query.of(choice(cutValue), Goals.cut)).unwrap
Test.expectEqual(cutSolutions.size, 1)
Test.expectEqual(cutSolutions.at(0).value(of: cutValue), Person::Alice)

let calledValue = Variable<Person>.named(#calledValue)
let calledCutSolutions = engine.solve(Query.of(outer(calledValue))).unwrap
Test.expectEqual(calledCutSolutions.size, 2)
Test.expectEqual(calledCutSolutions.at(0).value(of: calledValue), Person::Alice)
Test.expectEqual(calledCutSolutions.at(1).value(of: calledValue), Person::Diana)

let dynamicBase = KnowledgeBase.of(dynamic(Person::Alice))
let dynamicEngine = LogicEngine.new(dynamicBase)
Test.expect(dynamicEngine.proves(Query.of(dynamic(Person::Alice))).unwrap, "initial dynamic fact")
dynamicBase.assertFirst(dynamic(Person::Bob))
Test.expect(dynamicEngine.proves(Query.of(dynamic(Person::Bob))).unwrap, "assertFirst")
let retracted = dynamicBase.retractFirst(where: |clause| { clause == dynamic(Person::Bob) })
match retracted {
  None => { Test.expect(false, "retractFirst should return the removed clause") }
  Some(clause) => { Test.expect(clause == dynamic(Person::Bob), "retractFirst result") }
}
Test.expect(not dynamicEngine.proves(Query.of(dynamic(Person::Bob))).unwrap, "retractFirst")
dynamicBase.clear
Test.expect(not dynamicEngine.proves(Query.of(dynamic(Person::Alice))).unwrap, "clear")

Test.pass("telogue-core")
