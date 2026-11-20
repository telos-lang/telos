# Strategies and primitive choice domains

Status: **candidate library specification for `packages/hypothesis`**, revised 2026-11-20.

## 1. Existing abstraction retained

The active shape remains:

```telos
trait Strategy<T> {
  draw<P>(drawData: ChoiceData.DrawData<P>) -> T
      where P |= Providers.ChoiceProvider
}
```

The provider type stays concrete through generic execution.

## 2. Primitive choice vocabulary

Provider-level choices remain small:

```text
Integer
Boolean
Index
Bytes
```

Strings, lists, options, products, sums, and user domain objects are strategy
compositions.

A new primitive choice kind requires a concrete correctness/efficiency reason.

## 3. Primitive strategy families

The package should expose strategies for:

```text
integers/ranges
booleans
indices
bytes
text/strings
```

Request-domain metadata is recorded in the choice so replay can reject an
out-of-domain value.

## 4. Combinators

Representative typed combinators:

```text
map
flatMap
filter
oneOf
optional
tuple/product
list/collection
recursive
```

The exact method names may follow package conventions, but combinator semantics
must preserve deterministic replay.

## 5. Products

Product generation records component structure:

```text
User
├── id
├── name
└── enabled
```

Each component's nested choices remain separately shrinkable.

## 6. Sums

Sum generation records:

```text
variant selection
payload span
```

Variant weighting is strategy/derivation metadata, not a mutation of the
nominal sum definition.

## 7. Collections

A collection strategy records size/shape choices plus element spans.

Structural shrink can then delete elements/regions without giving the generated
collection a `shrink` method.

## 8. Recursive strategies

Recursive combinators consume the engine's finite size/depth budget and must
eventually select a base branch.

Strategy recursion that cannot make progress is a health/error condition.
