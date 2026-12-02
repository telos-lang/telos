# Principles

## 1. Telosdoc is API design

Documentation comments are part of the public interface of a declaration. Names and signatures show what can be written; Telosdoc explains what that code means.

Documentation MUST describe stable, programmer-observable behavior. It SHOULD teach the minimum conceptual model needed to use the declaration correctly. It MUST NOT make users reconstruct that model from compiler terminology or specification prose.

## 2. Optimize for the use site

A developer commonly sees documentation in an editor hover, completion panel, generated API page, or while reading source. The comment therefore begins with useful information immediately.

The first paragraph MUST stand on its own as a summary. It should identify the declaration's role rather than restate its spelling.

Bad:

```telos
/// Represents an iterator.
class Iter<T> { ... }
```

Better:

```telos
/// A stateful, single-pass traversal that produces values of type `T`.
class Iter<T> { ... }
```

## 3. Document semantic density, not source size

A one-line intrinsic declaration may need several paragraphs because it represents a major language concept. A large concrete implementation may need only a short contract.

Rich documentation is required when a competent developer could plausibly misuse the declaration without understanding a wider language or library concept. Common examples include:

- foundational type-system abstractions;
- ownership, mutability, freezing, or lifetime boundaries;
- iterators and lazy evaluation;
- equality, hashing, ordering, or other law-bearing traits;
- reflection and dynamic dispatch;
- error/control-flow abstractions;
- concurrency and cancellation;
- declarations with subtle exact-vs-subtype or static-vs-runtime distinctions.

## 4. Be self-contained

Public documentation MUST NOT require a reader to consult `docs/spec`, implementation plans, compiler crates, or architecture notes to understand normal usage.

It is valid to state language semantics directly in developer-friendly terms. For example, if generic code may rely on equality being transitive, that law belongs in the trait's public documentation even if the same rule also appears in a specification.

External guide links are supplemental. They must deepen understanding, not provide missing prerequisites.

## 5. Separate public semantics from implementation detail

Include a fact when changing it would observably change correct user code or invalidate a documented expectation. Exclude a fact when the implementation may freely change it while preserving the API contract.

Generally document:

- meaning and purpose;
- accepted inputs and produced outputs;
- ordering, identity, equality, mutability, consumption, laziness, and inheritance semantics;
- guarantees generic code may rely on;
- failure behavior;
- asymptotic cost or allocation behavior when relevant to API choice;
- relationships among adjacent abstractions;
- restrictions that affect correct use.

Generally do not document:

- compiler pass names;
- AST or IR representation;
- semantic registry layout;
- internal witness synthesis;
- canonical IDs, caches, handles, slots, or storage headers unless publicly observable;
- VM layout or lowering strategy;
- temporary implementation limitations as if they were language semantics;
- specification invariant identifiers or section references.

## 6. Teach choices, not only mechanics

Descriptions SHOULD answer 'when do I choose this?' when multiple nearby abstractions exist.

For example, `Iter<T>` documentation should explain why it is different from an iterable or collection. `Class` should explain when to use `Class` rather than `Meta<C>`. `AnyForm` should distinguish itself from both `Any` and `Type`.

This comparison is often more valuable than another paragraph restating methods.

## 7. Examples demonstrate semantics

Examples SHOULD show idiomatic usage or clarify an important distinction. They should not merely transliterate the signature.

Prefer:

```telos
let firstTen = numbers.iter().map { transform(_) }.take(10)
```

when the point is laziness, rather than:

```telos
let iterator = values.iter()
```

Examples should be minimal enough to scan and complete enough to establish the intended behavior.

## 8. Repeat critical contrasts deliberately

Documentation normally avoids repetition, but controlled repetition is desirable when two adjacent core concepts are easy to confuse.

For example, each of `Meta<C>` and `Metaclass` should independently explain that:

- `Meta<C>` classifies class objects according to their instance type;
- `Metaclass` is the runtime class of a class object.

A developer arriving from editor hover should not need to discover another page before avoiding a fundamental category error.

## 9. State guarantees at the right strength

Use definitive language for guaranteed semantics: 'returns', 'preserves', 'remains', 'is', 'does not'. Avoid vague words such as 'typically', 'usually', or 'generally' unless variability is itself part of the contract.

Do not accidentally promise implementation properties. If constant-time indexing is a public performance guarantee, say so. If it is merely true of today's implementation, omit it.

## 10. Documentation is not a changelog

Do not explain historical migrations, former spellings, temporary compiler gaps, or why the implementation currently looks unusual unless compatibility behavior is itself part of the API contract.

Documentation describes the current developer model.