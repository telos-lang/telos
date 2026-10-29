//! Persistent-container, interface, branch-isolation, and control regressions.

from prolog.predicate import Predicate
from prolog.variable import Variable
from prolog.query import Query
from prolog.base import KnowledgeBase
from prolog.control import Goals
from prolog.term import (Structure, LogicList)
from prolog.engine import (LogicEngine, Substitution, ScopedTerm, SearchLimits)
from prolog.id import VariableScopeId
from prolog.errors import LogicResourceError
from prolog.sequence import LogicSequence
from .support import Test

// Published sequences and terms do not retain their callers' mutable lists.
let input = List<Dynamic>.new()
input.append(1)
let sequence = LogicSequence<Dynamic>.fromList(input)
let structure = Structure.fromList(#point, input)
input.clear
Test.expectEqual(sequence.size, 1)
Test.expectEqual(structure.arity, 1)
Test.expectEqual(structure.argument(at: 0), 1)
Test.expectEqual(Structure.named(#point, 1, 2).toString, "point(1, 2)")
Test.expectEqual(LogicList.of(1, 2, 3).toString, "[1, 2, 3]")
Test.expectEqual(LogicList.of().toString, "[]")
Test.expectEqual(LogicList.cons(1, onto: 2).toString, "[1 | 2]")
let exported = sequence.toList
exported.clear
Test.expectEqual(sequence.size, 1)

let empty = LogicSequence<Int>.empty
let suffix = empty.prepending(3)
let combined = empty.prepending(2).prepending(1).followedBy(suffix)
Test.expectEqual(combined.at(0), 1)
Test.expectEqual(combined.at(1), 2)
Test.expectEqual(combined.rest.rest.first, 3)
Test.expectEqual(suffix.size, 1)
Test.expect(empty.isEmpty, "persistent operations preserve their inputs")

let query = Query.of(Goals.succeed)
let exportedGoals = query.goalList
exportedGoals.clear
Test.expectEqual(query.size, 1)
Test.expect(LogicEngine.new(KnowledgeBase.empty).proves(query).unwrap, "query survives list mutation")
Test.expect(LogicEngine.new(KnowledgeBase.empty).proves(Query.of()).unwrap, "empty conjunction succeeds")

// Facts are relationships; a tuple spells the ordered body of a Horn rule.
let parent = Predicate<*(Symbol, Symbol)>.named(#parent)
let grandparent = Predicate<*(Symbol, Symbol)>.named(#grandparent)
let x = Variable<Symbol>.named(#X)
let y = Variable<Symbol>.named(#Y)
let z = Variable<Symbol>.named(#Z)
let family = KnowledgeBase.of(
  parent(#alice, #bob),
  parent(#bob, #charlie),
  grandparent(x, z).when((parent(x, y), parent(y, z)))
)
let who = Variable<Symbol>.named(#Who)
let answers = LogicEngine.new(family).solve(Query.of(grandparent(#alice, who))).unwrap
Test.expectEqual(answers.size, 1)
Test.expectEqual(answers.at(0).value(of: who), #charlie)

let choice = Predicate<*Int>.named(#choice)
let first = choice(1)
let second = choice(2)
let third = choice(3)
let database = KnowledgeBase.of(first, second)
let frozen = database.snapshot
let extended = database.withClause(third)
let preferred = database.withFirstClause(third)
Test.expectEqual(database.size, 2)
Test.expectEqual(extended.size, 3)
Test.expectEqual(preferred.clause(at: 0), third)
database.clear
Test.expectEqual(frozen.size, 2)
Test.expectEqual(extended.size, 3)
Test.expectEqual(extended.clause(at: 2), third)

// Both existing and future answers belong to the stream's initial database.
let live = KnowledgeBase.of(first, second)
let engine = LogicEngine.new(live)
let value = Variable<Int>.named(#Value)
let stream = engine.stream(Query.of(choice(value)))
live.assertLast(choice(4))
let firstAnswer = stream.next.unwrap.unwrap
Test.expectEqual(firstAnswer.value(of: value), 1)
live.assertFirst(third)
let secondAnswer = stream.next.unwrap.unwrap
Test.expectEqual(secondAnswer.value(of: value), 2)
Test.expect(stream.next.unwrap.isNone, "stream does not replay against changed clauses")
Test.expectEqual(firstAnswer.value(of: value), 1)
Test.expectEqual(engine.solve(Query.of(choice(value))).unwrap.size, 4)

let either = Goals.either(
  Query.of(Goals.unify(value, with: 10)),
  alternative: Query.of(Goals.unify(value, with: 20))
)
let alternatives = engine.solve(Query.of(either)).unwrap
Test.expectEqual(alternatives.size, 2)
Test.expectEqual(alternatives.at(0).value(of: value), 10)
Test.expectEqual(alternatives.at(1).value(of: value), 20)

// A compound can bind its first argument before a later argument disagrees.
// Failure must roll back the entire attempt, including those early bindings.
let scope = VariableScopeId.fresh
let unbound = Variable<Int>.named(#Unbound)
let state = Substitution.new()
Test.expect(not state.unify(
  ScopedTerm(value: Structure.named(#pair, unbound, 1), scope: scope),
  with: ScopedTerm(value: Structure.named(#pair, 2, 3), scope: scope)
), "compound mismatch fails")
Test.expect(state.dereference(ScopedTerm(value: unbound, scope: scope)).raw.is(Variable), "failed unification rolls back")
let sibling = state.copy
Test.expect(state.unify(
  ScopedTerm(value: unbound, scope: scope),
  with: ScopedTerm(value: 4, scope: scope)
), "unification after failure can bind")
Test.expect(sibling.dereference(ScopedTerm(value: unbound, scope: scope)).raw.is(Variable), "forks share history without sharing writes")

// A cut commits its predicate's clauses, including when its suffix fails.
let committed = Predicate<*Int>.named(#committed)
let cutValue = Variable<Int>.named(#CutValue)
let cutBase = KnowledgeBase.of(
  committed(cutValue).when((choice(cutValue), Goals.cut, Goals.fail)),
  committed(99),
  first,
  second
)
Test.expectEqual(LogicEngine.new(cutBase).solve(Query.of(committed(value))).unwrap.size, 0)

// Nested control forwards resource errors to the caller.
let loop = Predicate<*Int>.named(#loop)
let recursive = KnowledgeBase.of(loop(value).when((loop(value),)))
let nested = Goals.not(Query.of(loop(1)))
let limited = LogicEngine.new(recursive).solve(
  Query.of(nested),
  limits: SearchLimits.new(maxSteps: 8, maxDepth: 0, maxSolutions: 0)
)
match limited {
  Result::Ok(_) => { Test.expect(false, "nested search must return exhaustion") }
  Result::Error(error) => { Test.expect(error.is(LogicResourceError), "nested error kind") }
}

Test.pass("telogue-ergonomics")
