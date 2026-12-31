# Construction architecture

See [interfaces](interfaces.md) for exact public selectors and types, and
[source drafts](../source/README.md) for complete Telos definitions.

## Layered implementation

Cursor<T> owns private exhaustion state and final next. IndexedCursor<S,T>
owns private source and index; its final pull calls protected readAt and
advances only on presence. StatefulCursor<S,T> owns replacement state and
its final pull invokes protected step then commits a successful transition.
The latter is a selected candidate, subject to usefulness/performance gate.

PullIter stores only a producer; UnfoldIter stores only a transition callable;
IndexedSourceIter stores only a reader. SequentialIter has no own fields;
VersionedIter stores version, validator and reader. IterableSource is not a
cursor; it stores a factory and implements Iterate directly.

All three bases are abstract, subclassable, state-owning Object classes.
Use inherited behavior as the explicit concrete Iter witness initially; probe
whether coherent inherited evidence could remove explicit leaf declarations.
Do not assume associated type defaults, generic superclass projections or
final/protected behavior verified until C0/C1 tests.

## Construction ownership

Functions live beside their implementation (pull, unfold, indexed, sequential,
sources/factory). The iteration module re-exports exact selectors, following
existing math module conventions. No artificial nominal factory type or naked
trait dispatch. Ordinary module method ownership, hidden receiver, reflection
and dispatch apply. Keep generic names out of root prelude.

## Semantics and implementation ownership

Construction is lazy; nested Option exactness preserved. No sentinel values,
Dynamic erasure, native primitives or new VM opcode. Cursor state and policy
live in Universe. Semantic owns generic superclass specialization, associated
witness resolution, module export and typed callable dispatch. Core owns
super initialization, inherited field layout, abstract/final hook dispatch,
executable evidence and exact Option/product representation. Artifacts retain
all identities and selected evidence. Any blocker gets a reduced test/task at
its owning layer, not a special-case workaround.

## Extension and migration

A developer can use a function, implement SequentialSource, subclass a base,
or implement Iter directly. Do not force inheritance on optimized native
cursors. Adapter migration preserves names and own algorithm state; only
common exhaustion moves to base. Additional dispatch boundaries require
measurement. Finality does not bypass ordinary proxy/interceptor semantics.
