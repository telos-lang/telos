# Collection source Telosdoc and comment standard

## Goal

Source-first collections are part of Telos's self-hosting story. Their source should be readable as a reference implementation, not merely executable.

Every production-bound draft in this workspace should explain **semantic contracts and algorithmic invariants**, while avoiding comments that narrate obvious syntax.

## Module documentation

Every `.telos` source file begins with `//!` module documentation describing:

- the type/family's role;
- whether representation is semantic or merely an implementation baseline;
- any important retained capability such as `FrozenOrder`;
- checkpoint/experimental status when the file is still a planning draft.

## Public type Telosdoc

Every exported class/data/trait receives `///` documentation immediately before its declaration.

Type documentation should state:

- ownership/value/identity character;
- ordering/equality/key-representative semantics where relevant;
- persistence or mutation behavior;
- asymptotic intent;
- major non-obvious invariants;
- generic parameter meaning.

## Public method Telosdoc

Document public operations whose behavior is not trivial from the selector.

At minimum include one or more of:

- complexity;
- representative/order semantics;
- whether the receiver is mutated or a persistent result is returned;
- semantic no-op behavior;
- iterator invalidation;
- boundary/error conditions;
- allocation/materialization boundary.

Use `@param`, `@returns`, `@raises`, and `@typeparam` where they improve clarity. Do not mechanically add tags that repeat the signature.

## Internal algorithm comments

Comments should explain **why** and **which invariant**, for example:

```telos
// Both adjacent children are minimal. Merging them through the separator
// produces exactly MAX_KEYS keys, so recursive descent cannot underflow.
```

Good comment targets:

- split geometry;
- borrow/merge ownership;
- persistent sharing boundaries;
- callback-free mechanical regions;
- mutation/failure commit points;
- stack traversal order;
- UTF-8 retention/copy choices;
- representation-dependent optimization hooks.

Do not comment:

```telos
i = i + 1 // increment i
```

## Complexity notation

Complexity is relative to logical collection size unless otherwise stated.

For B-trees, public docs may say `O(log n)` while architecture docs retain bounded node-search details.

For amortized structures such as Deque/List append, say `amortized O(1)` explicitly.

## Performance comments

Performance comments must not promise a representation that C05 may change.

Prefer:

> `lookup is O(log n)`

over:

> `lookup touches three FrozenStorage objects per level`.

The latter belongs in architecture/performance documentation.

## Native seam documentation

Native/internal storage declarations document:

- exact mechanical responsibility;
- bounds/capacity contract;
- alias/copy/freeze semantics;
- whether user behavior may run.

They must explicitly state when an operation is callback-free.

## Draft markers

Planning source may use module-level architectural-draft language.

Before promotion to production:

- remove checkpoint-specific prose;
- keep semantic/complexity documentation;
- convert implementation questions into architecture docs or tasks;
- make error types/names canonical.

## Automated gate

`scripts/check-source-docs.py` checks:

- every Telos source has module `//!` documentation;
- every exported class/data/trait has a nearby `///` documentation block;
- selected public collection classes have class Telosdoc.

The checker is intentionally conservative; human review remains responsible for documentation quality.
