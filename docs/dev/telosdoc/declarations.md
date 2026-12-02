# Declaration-specific guidance

Different declarations carry different kinds of developer obligations. Do not force every API into one template.

## Modules

Module documentation (`//!`) provides orientation, not a symbol inventory.

A public or conceptually important module SHOULD explain:

- the problem or concept the module owns;
- its primary abstractions;
- the important relationship among those abstractions;
- the normal entry points;
- any module-wide semantic rule a user needs before reading individual declarations.

Bad:

```telos
//! Iterator module.
```

Better:

```telos
//! Lazy traversal abstractions.
//!
//! [`Iterable`] represents a source capable of creating independent traversals,
//! while [`Iter`] represents one stateful traversal in progress.
```

Do not repeat every exported declaration in module prose.

## Classes and data types

A public type SHOULD document:

1. what values of the type represent;
2. when the type is the appropriate choice;
3. the semantic properties that shape use: mutability, identity, ordering, ownership, inheritance, value semantics, etc.;
4. the nearest alternatives when choosing incorrectly is plausible;
5. important complexity or lifetime behavior;
6. one representative example when the type is non-trivial.

Collection types should usually state ordering, mutation, indexing, iteration, and cost characteristics that affect selection.

Reflection types should state which semantic identity they expose and what they deliberately do not represent.

## Traits

Trait documentation defines a contract for both callers and implementers.

A significant public trait SHOULD describe:

- the capability or relationship it represents;
- when a type should conform;
- semantic laws generic code may rely on;
- coherence between related operations;
- behavior that implementations must preserve.

For example, an equality trait should document equivalence laws; a hashing trait should document its relationship to equality; an iterator-like trait should document exhaustion semantics.

Do not frame public laws as compiler invariants. They are developer obligations.

## Functions and methods

Function and method documentation SHOULD focus on behavior not visible from the signature:

- effect on receiver or arguments;
- ordering or evaluation behavior;
- whether work is eager or lazy;
- ownership or consumption;
- return semantics;
- failure conditions;
- non-obvious complexity.

Do not write a sentence that simply expands the method name.

Bad:

```telos
/// Gets the size.
size() -> Int
```

Useful:

```telos
/// Returns the number of remaining elements without consuming the iterator.
size() -> Int
```

if non-consumption is a meaningful guarantee.

## Properties

Properties often look cheap and side-effect free. Document violations of that expectation.

State when a property:

- performs linear or otherwise surprising work;
- computes lazily;
- may raise;
- returns a snapshot rather than a live view;
- exposes identity rather than semantic equality;
- mutates hidden state in an observable way.

Do not document trivial stored accessors unless the meaning of the property needs clarification.

## Constructors and factories

Constructor documentation SHOULD explain the semantic state established by construction, required preconditions, normalization, ownership transfer, and failure behavior.

For multiple construction APIs, explain the selection rule:

```telos
/// Creates a sequence by taking ownership of `storage`.
```

versus:

```telos
/// Creates an independent sequence by copying `values`.
```

That distinction is more useful than repeating parameter types.

## Data cases and enum-like variants

Document a case when its name and fields do not fully convey its semantic meaning.

For public discriminated data, document:

- what condition the case represents;
- the meaning and units/domain of payloads;
- whether multiple cases overlap semantically;
- any invariants relating payload fields.

Cases such as `Some(_ value: T)` may need little or no prose when the enclosing type establishes the full model. Type-system cases such as `Kind::Arrow` usually need more.

## Fields

Document public fields when they have units, ranges, normalization, ownership, ordering, or identity semantics not obvious from the type.

Do not write:

```telos
/// The name.
name: String
```

unless 'name' has a specific semantic meaning that the comment then explains.

## Type aliases

A type alias needs documentation when it establishes vocabulary or intentionally presents a constrained view.

For example, `Type = TypeForm<Kind::Type>` should explain that `Type` is the developer-facing classifier for proper type values, not merely repeat the expansion.

## Intrinsic and type-level declarations

Intrinsic declarations are often syntactically tiny and semantically dense. They require documentation based on the concept they expose, not the absence of a body.

A foundational intrinsic SHOULD answer:

- what it classifies or represents;
- whether it describes runtime values, type-level forms, kinds, class objects, or another domain;
- how developers obtain or use its values;
- which nearby concepts it must not be confused with;
- when application code versus generic/reflection code is expected to mention it.

`AnyForm`, `Kind`, and `Meta<C>` are canonical examples.

Never expose bootstrap mechanics, compiler ownership, witness synthesis, or internal representation merely because the declaration is intrinsic.

## Generic parameters and constraints

Explain generic parameters in prose or `@typeparam` when their semantic role is not obvious.

Good reasons include:

- a parameter is an upper/lower bound rather than the exact represented type;
- several parameters participate in a law;
- a parameter controls ownership, effect, dimensionality, or representation;
- a kind-polymorphic parameter has a role developers must understand.

Do not document `T` as 'the element type' on every ordinary generic collection.

## `impl` blocks

An `impl` block itself normally does not need documentation when member documentation and the implemented trait already establish the contract.

Document an `impl` only when the relationship is itself surprising or introduces a meaningful semantic specialization. Do not use `impl` docs to explain internal dispatch or coherence machinery.

## Internal declarations

`internal` does not mean 'documentation is unnecessary'. Internal APIs used broadly across Universe may still need strong documentation for maintainers.

However, internal documentation may discuss implementation contracts when those details are genuinely the consumer contract for other repository code. Keep those comments clearly separate from public developer-facing semantics.

## Attributes

Language attributes and documentation serve different purposes.

Use declaration attributes for machine-enforced or tool-visible semantics when Telos defines them. Use Telosdoc to explain the developer consequence.

Do not encode semantic metadata in ad-hoc prose tags that Telosdoc does not support. Conversely, do not assume an attribute makes explanatory documentation unnecessary when developers need to understand when or why it matters.

## Required richness by declaration

| Declaration | Typical documentation level |
| --- | --- |
| Obvious private helper | none or concise |
| Straightforward public accessor | concise contract |
| Public collection/utility type | summary + choice/semantics + selective examples |
| Law-bearing trait | rich contract + laws |
| Reflection/runtime-model type | rich conceptual model + distinctions |
| Foundational type-system intrinsic | rich, self-contained developer specification |
| `AnyForm`, `Kind`, `Meta<C>`, `Class`, `Metaclass` | canonical rich documentation |

The table is a floor, not a quota. Semantic complexity decides the final depth.