# HOF/fusion effect and control constraints

Initial source/test-backed checkpoint, `feat/const-data` HEAD `89fa9338f45d`, 2026-12-08.

## Lazy iterator obligations

Existing passing fixtures establish behavior that fusion must preserve:

- constructing an iterator map pipeline does not invoke the mapper;
- `take(0)` does not touch upstream or execute prior mapper callbacks;
- map/filter order is pipeline order;
- terminal `find`/predicate operations stop at the first decisive item;
- iterator `iter` is idempotent for iterator values.

The adapter source additionally makes exhaustion sticky through `_done` fields.

## Block/control obligations

Collection callbacks are ordinary Telos blocks. They may:

- mutate captured state;
- raise errors;
- yield/suspend through fiber operations;
- perform non-local return when lexical semantics permit.

Passing fixtures exist for `each` across fiber yield and for non-local return from blocks used by collection iteration.

A fused traversal therefore cannot assume callbacks are pure or ordinary local functions.

## Eager/lazy boundary

Direct collection `map` is explicitly tested as eager. Iterator `.iter.map` is explicitly lazy.

Moving callbacks across this boundary can change observable side-effect, failure and termination timing even if the final collection values would be equal.

## Required legality dimensions

Fusion analysis must preserve independently:

- callback evaluation count;
- callback order;
- source consumption count;
- early termination;
- mutation visibility;
- suspension/reentry behavior;
- error ordering;
- non-local return target;
- iterator exhaustion state.

Purity may allow stronger transformations later, but the baseline architecture must remain correct for effectful callbacks.
