//! Variable traversal and fresh-variable copying for supported term forms.

from ..id import VariableScopeId
from ..scope import (ScopedVariable, ScopedTerm)
from ..substitution import Substitution
from ..variable import Variable
from ..predicate import Relationship
from ..term import (Structure, ResolvedStructure, LogicList)

/// Traverses variables and copies terms while preserving variable sharing.
class TermCopy {
  /// Visits arguments in order and collects distinct unbound variable occurrences.
  @class
  internal appendTermVariables(
    _ value: Dynamic,
    in scope: VariableScopeId,
    substitution: Substitution,
    into variables: List<Dynamic>,
    seen: Set<ScopedVariable>
  ) -> Unit {
    let term = substitution.dereference(ScopedTerm(value: value, scope: scope))

    if term.raw.is(Variable) {
      let key = ScopedVariable(
        identity: term.raw.identity,
        scope: term.scope,
        name: term.raw.symbol
      )

      if not seen.contains(key) {
        seen.add(key)
        variables.append(Variable<Dynamic>.named(term.raw.symbol))
      }

      return
    }

    if term.raw.is(Relationship) or term.raw is Structure or term.raw is ResolvedStructure {
      let mut index = 0

      while index < term.raw.arity {
        self.appendTermVariables(
          term.raw.argument(at: index),
          in: term.scope,
          substitution: substitution,
          into: variables,
          seen: seen
        )
        index = index + 1
      }

      return
    }

    if term.raw is LogicList {
      let list: LogicList = term.raw

      if not list.isNil {
        self.appendTermVariables(
          list.head,
          in: term.scope,
          substitution: substitution,
          into: variables,
          seen: seen
        )
        self.appendTermVariables(
          list.tail,
          in: term.scope,
          substitution: substitution,
          into: variables,
          seen: seen
        )
      }
    }
  }

  /// Builds a term copy using one fresh variable per original scoped identity.
  @class
  internal copyTerm(
    _ value: Dynamic,
    in scope: VariableScopeId,
    substitution: Substitution,
    mappings: Map<ScopedVariable, Variable<Dynamic>>
  ) -> Object {
    let term = substitution.dereference(ScopedTerm(value: value, scope: scope))

    if term.raw.is(Variable) {
      let key = ScopedVariable(
        identity: term.raw.identity,
        scope: term.scope,
        name: term.raw.symbol
      )

      // Repeated occurrences share one fresh variable in the copied term.

      if mappings.contains(key) {
        return mappings[key]
      }

      let fresh = Variable<Dynamic>.named(term.raw.symbol)
      mappings.insert(fresh, for: key)
      return fresh
    }

    if term.raw is Structure {
      let args = List<Dynamic>.withCapacity(term.raw.arity)
      let mut index = 0

      while index < term.raw.arity {
        args.append(self.copyTerm(
          term.raw.argument(at: index),
          in: term.scope,
          substitution: substitution,
          mappings: mappings
        ))
        index = index + 1
      }

      return Structure.fromList(term.raw.functor, args)
    }

    if term.raw is LogicList {
      let list: LogicList = term.raw

      if list.isNil {
        return LogicList::Nil
      }

      return LogicList::Cons(
        self.copyTerm(list.head, in: term.scope, substitution: substitution, mappings: mappings),
        self.copyTerm(list.tail, in: term.scope, substitution: substitution, mappings: mappings)
      )
    }
    term.raw
  }
}

export TermCopy
