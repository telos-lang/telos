# Current source and authority audit

- docs/spec/lang/traits/iteration.md: stateful Iter.next -> Option<Self::Item>,
  sticky None; Iterate Item/Cursor equality, canonical blanket Iter -> Iterate
  returning self; for evaluates source and obtains iter once. Static pack/row
  traversal is distinct.
- docs/spec/lang/typing/associated-types.md §20.1 explicitly disallows associated
  defaults; all conformance bindings must be established.
- docs/spec/lang/objects/traits.md: supertrait evidence, inherited requirements,
  no overlapping exact conformance or specificity resolution. Class-side
  requirements dispatch through conforming subject evidence.
- docs/spec/lang/traits/derivation.md supports explicit Eq/Hash, not arbitrary
  Iterate deriving. collection-capabilities.md defines Collect and Hash bounds.
- docs/spec/lang/callables/{closures,callable-values,references}.md and
  dispatch/typed-callables.md govern typed callability; Function is not all
  callable objects.
- packages/universe/src/iteration/{iter,iterate,map}.telos: existing adapters,
  exact associated types, blanket evidence, MappedIter callback and sticky guard.
  IndexedIter enumerates items, not positional retrieval.
- functional/state.telos has related StateStep<S,T>.

| Collection source | Inspected cursor mechanics |
|---|---|
| array / slice / vector | index + size/direct read; no explicit done flag in inspected bodies |
| list / bytes | index + bounds + sticky done |
| buffer | live initialized prefix, sticky done |
| ordered_set / indexed_dict | optional at/entryAt, sticky done; labeled entry product |
| mutable_map | captured mutationVersion, validation before bounds/read, done first |
| map / set | exported native specialized iterators |
| map / mutable_map | dedicated key/value projections |
| range | arithmetic progression, integer/lower-bound validation |
| bag | keys snapshot, multiplicity state |
| mutable_bag / mutable_set / bijection / range_map | dedicated cursors; inspect policy and complexity before migration |

COLL007 tracks D028 sticky exhaustion, D031 strict direct indexing, P17/P18
persistent/hash paths, and R005 MutableBag policy. Buffer is live; MutableBag
fail-fast change is separately gated. Do not regress or conflate policies.
Existing fixtures under telos-core/tests/fixtures/language/{iterator,iteration,
collections,sequence}; e.g. iterator_iter_is_lazy_and_idempotent,
iterator_take_zero_does_not_touch_source, for_iterable_evaluated_once, range
positive/negative tests. No packages/universe/tests directory at baseline.

## Revised design audit

objects/class-model.md distinguishes abstract and base; classes.md specifies
parent init on the same receiver; final-members.md prohibits replacing final
behavior but retains mediation. traits.md permits inherited behavior as a
witness; inherited conformance itself must not be assumed. callables/functions.md defines module functions and selector exports;
math/.telos demonstrates exports and telos-parser uses module aliases.
