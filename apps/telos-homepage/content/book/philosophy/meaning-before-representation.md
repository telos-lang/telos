# Meaning before representation

**PHI-01 · Foundational philosophy · Draft, source-backed; examples unverified**

The first question in designing a Telos program is not how the data will be stored, but what distinctions the program must preserve. Storage is a representation decision; the meaning of an identifier, a monetary amount, a transition, or a permission is a domain decision. Conflating those decisions makes an implementation superficially simple while forcing every subsequent consumer to recover information the original model discarded.

## Names are not enough

An integer can represent an order, a warehouse, a price, or the number of pieces in stock. Naming a variable productId helps the reader, but does not change the set of values admitted by its type. A separate nominal data declaration makes the distinction part of the program's semantic vocabulary.

The commerce example begins with this exact declaration:

```telos
export data OrderId(_ value: Int)
```

It also declares CustomerId separately and uses EntityId<E> for domains that share an identifier representation. See [foundation.telos](../../../../../examples/ecom/src/foundation.telos).

The representation can still be an integer. The difference is that the consumer no longer has to infer which integer domain it is dealing with. An identifier is not an arithmetic quantity merely because its component is numeric.

![Nominal identity, shared representation](../patterns/domain/semantic-scalars/diagrams/domain-semantic-scalars-overview.diagram.svg)

## Preserve the dimensions that matter

| Distinction | Useful representation | Avoid |
|---|---|---|
| Entity category | Nominal data or a type-indexed value | Untyped integer identifiers |
| Expected alternatives | Closed sum with case-specific payloads | Status strings plus nullable unrelated fields |
| Validated fact | Restricted construction | Boolean flag beside unchecked data |
| Operation availability | Trait or protocol | Unrelated nominal ancestry |
| Resource authority | Restricted executable capability | Narrow static view treated as confinement |
| Currency or unit | Indexed amount or dimension-aware quantity | Raw number with a comment |

The right model does not necessarily encode every fact. Dynamic resource identities, time, inventory availability, or policy may change after construction. Static distinctions should eliminate structural mistakes while runtime checks establish the facts that genuinely depend on the current world.

## A useful abstraction ladder

Start with ordinary values and straightforward operations. Introduce a nominal data type when a difference matters to the domain. Introduce a sum when the domain has alternatives. Introduce a trait when unrelated implementations share a meaningful contract. Introduce a protocol when the consumer only requires a compatible behavioral surface. Introduce type-level computation or reflective mediation only when a relationship or transformation actually needs that machinery.

This is not a mandatory sequence; it is a method for avoiding incidental complexity. A one-off arithmetic calculation should not become a hierarchy of traits. A financial boundary that mixes currencies should not accept arbitrary integers simply to avoid writing two nominal types.

## Review questions

- Which mistakes are currently representable that have no domain meaning?
- Which distinctions survive composition, serialization and dispatch?
- Which facts are static and which must be checked at execution?
- Is the abstraction exposing representation details the caller does not need?
- Is the extra abstraction buying correctness, interoperability or real reuse?

See [semantic scalar pattern](../patterns/domain/semantic-scalars.md), [validated construction](../patterns/domain/validated-construction.md), and [product model](../../../../../docs/spec/lang/product/model.md).
