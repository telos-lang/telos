//! A family-relations example using facts, a Horn rule, and an answer variable.

from prolog.predicate import Predicate
from prolog.variable import Variable
from prolog.query import Query
from prolog.base import KnowledgeBase
from prolog.engine import LogicEngine

// parent(alice, bob). parent(bob, charlie).
let parent = Predicate<*(Symbol, Symbol)>.named(#parent)
let grandparent = Predicate<*(Symbol, Symbol)>.named(#grandparent)
let x = Variable<Symbol>.named(#X)
let y = Variable<Symbol>.named(#Y)
let z = Variable<Symbol>.named(#Z)

// grandparent(X, Z) :- parent(X, Y), parent(Y, Z).
let family = KnowledgeBase.of(
  parent(#alice, #bob),
  parent(#bob, #charlie),
  grandparent(x, z).when((
    parent(x, y),
    parent(y, z),
  ))
)

// ?- grandparent(alice, Who).
let who = Variable<Symbol>.named(#Who)
let answers = LogicEngine.new(family).solve(Query.of(grandparent(#alice, who))).unwrap
let mut index = 0

while index < answers.size {
  System.print("Who = \(answers.at(index).value(of: who))")
  index = index + 1
}
