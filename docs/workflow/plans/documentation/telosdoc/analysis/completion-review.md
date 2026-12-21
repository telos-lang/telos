# Completion review — first-wave Telosdoc plan

Status: scope-complete planning review after P0, P1, and developer-surface drafts.

## What “complete” means here

The plan now covers the declarations needed for a developer to build a coherent mental model of:

- values, identity, classes, metaclasses, and the class tower;
- type forms, kinds, runtime membership, and gradual boundaries;
- runtime type reflection versus runtime class reflection;
- absence, recoverable failure, raised errors, and basic ordering laws;
- iteration and traversal state;
- first-class callables, selectors, messages, methods, families, and interception;
- structural products and argument packs;
- the primary sequence/keyed collection choices;
- futures, producer-side completion, and low-level fibers.

That is the appropriate first-wave boundary. Continuing into every specialized Universe module would increase volume without improving the foundational developer model proportionally.

## P2 editorial review findings

### Dispatch: describe capabilities, not proof machinery

The current dispatch sources often lead with compiler-derived evidence, semantic ownership, VM authentication, hidden receivers, or world publication. Those facts matter to implementers, but they obscure the developer model.

The planned comments instead establish this progression:

```text
Selector
  exact message identity

Message
  one typed invocation value

Method / BoundMethod
  one reflected implementation / one receiver-bound callable

Protocol
  a typed callable surface

Family
  live capability over a selector domain

Invocation
  typed context for one intercepted call
```

The formal `CallSite`/`Responds`/`Understands`/`Accepts`/`Applies` layer remains documented, but it is no longer the entry point.

### Keyed collections: hash is not equality

A review against the authoritative hashing model corrected a potential documentation trap: a `Hash` conformance carries canonical key equivalence **and** a compatible hash function. Public `==`, exact sameness `===`, and key equivalence are distinct relations.

The revised `Hash`, `KeyEq`, `Map`, `Set`, `MutMap`, and `MutSet` comments now preserve that distinction. This is essential for numeric keys and any custom key relation.

### Structural products: choose by shape semantics

The structural drafts center on one rule: tuple/record/pack shape is part of the type. They then give a developer selection rule:

```text
Tuple   compact fixed product
Record  key-addressed structural fields
Pack    positional/labeled call or decomposition lanes
data    nominal declared-state value
```

This is more useful than documenting low-level raw accessors.

### Collections: choice before implementation

The collection comments now answer the representation choice directly:

```text
List        growable mutable sequence
Array       fixed-runtime-size mutable sequence
Vector      fixed-static-dimension immutable value
Buffer      bounded construction storage
Map/Set     persistent immutable keyed values
MutMap/Set  mutable identity-bearing keyed peers
```

Persistent tree layout, mutation counters, callback-free bridges, cache layout, and native traversal strategy stay out of public entry-point docs.

### Concurrency: separate consumer, producer, scheduler

The future/fiber drafts establish:

```text
Future<T>          consumer-visible settle-once outcome
CompletionSource   producer-side manual settlement
Fiber              low-level cooperative execution context
```

This prevents ordinary async documentation from becoming scheduler documentation.

### Type reflection closes the class/type distinction

The foundational docs already teach that `value.class` is not the complete semantic type. Adding `TypeDescriptor` and `TypeShape` makes that distinction actionable rather than merely cautionary.

The final four-way distinction is:

```text
Type / TypeForm  reified type-level value
TypeShape        one public structural layer of a type form
TypeDescriptor   runtime semantic-type reflection descriptor
value.class      exact runtime class object
```

## Readability optimization

The final draft set follows these density rules:

- first sentence identifies the category;
- the first paragraph is useful in hover UI;
- a `When to use` section appears only where there is a real competing abstraction;
- one contrastive example is preferred to several syntax demonstrations;
- laws appear on traits, not on every consumer;
- collection/type members are short once the parent establishes the model;
- implementation terminology appears only in editorial notes, never in planned public comment blocks.

## Accuracy safeguards added during review

The review explicitly corrected or guarded against:

- treating `AnyForm` as disjoint from `Any`;
- treating `Class` as the exact runtime class of class objects;
- conflating `Meta<C>` with `Metaclass`;
- claiming `Iterate` guarantees fresh/repeatable traversal;
- omitting `Ordering::Unordered` from `PartialOrd`;
- implying hash collisions define key equivalence;
- treating `TypeDescriptor` as the represented `Type` value;
- treating `value.class` as the complete semantic type;
- exposing mutable/persistent collection storage layout as semantics;
- presenting fibers as the default async abstraction.

## Scope decision

The first-wave plan is now closed. Additional areas belong to a second documentation wave unless implementation uncovers a foundational dependency that cannot be explained with the current vocabulary.

The next useful activity is production migration and tooling validation, not drafting more conceptual pages.