# TDR-0098 — Static `data` is decided per value; `type data` is retired

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Supersedes: none
- Amends: [TDR-0080](./0080-data-is-a-nominal-transparent-immutable-value-product.md) (data values may be static values); [TDR-0085](./0085-parameterized-type-members-and-symbolic-projections.md) (associated static domains are associated `data` declarations); [TDR-0090](./0090-structural-static-evaluation-packs-products-sums-and-binding-semantics.md) (static value list)
- Depends on: [TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md)
- Companion decisions: [TDR-0100](./0100-const-is-the-static-call-contract.md)
- Related specifications: [`type.data`](../../spec/lang/typing/type/type.data.md), [`type.static-value`](../../spec/lang/typing/type/type.static-value.md), [Static Evaluation](../../spec/lang/typing/static-evaluation.md), [Type Members](../../spec/lang/typing/type-members.md), [Data Objects](../../spec/lang/product/README.md)
- Implementation draft: [Static data and the `const` contract](../../implementation-spec/type-system-and-callables/static-data-and-const-contract.md)

## Context

Telos has two declaration categories for one concept. `data` declares runtime value
domains. `type data` declares domains whose inhabitants exist only in the static-value
universe ([`type.data` T0864–T0875](../../spec/lang/typing/type/type.data.md)). The split forces
a choice at declaration time. A runtime `Direction` and a static `Direction` cannot be one
declaration, and static code cannot use ordinary `data` such as Universe `Option`-shaped
sums or user enumerations.

Internally, static data terms are stored in the type store as fake types
(`TypeData::StaticData`, `TypeData::ConstInt`) with `StaticDomain` kinds.
[TDR-0095](./0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md)
removes those kinds, and with them the reason for the split.

## Decision

### 1. Static evaluability is a property of a construction

A construction `D::C(a₁, …, aₙ)` is a static value exactly when:

1. `C` is the canonical compiler-derived constructor of `D`, or a user constructor whose
   body is static-eligible under [TDR-0100](./0100-const-is-the-static-call-contract.md);
   and
2. every argument `aᵢ` is a static value.

No declaration modifier states this. A data declaration does not become "static" or
"runtime"; its values are static when built statically.

### 2. `type data` is retired

`type data D { … }` becomes `data D { … }` (`data.retired-type-data`, with a fix-it).
Former static-only domains gain a runtime representation: every static data value
materializes as an ordinary immutable data instance, lazily, through the existing
materialization path. An associated `type data` declaration on a class or data owner
becomes an associated `data` declaration with the same ownership and placement rules.

### 3. `Values(T)` is the static-representable subset of `T`

`Domain::Values(T)` contains exactly the static values that inhabit `T`. Class instances
have identity, which static values never have, so a class type has no static inhabitants.
Mutable collections likewise have none. The checker diagnoses
`domain.no-static-inhabitants` when it can prove a classifier empty.

### 4. Universe classifiers are ordinary data

`Kind`, `Domain`, `Parameter`, `BinderMode`, `Boundary`, `TypeShape`, `Argument`,
`ProductShape`, `OrderedShape`, `UnorderedShape`, and `Variant` are ordinary intrinsic data.
Static code matches them exhaustively, and runtime code receives the same values from
`T.kind`, `T.domain`, and `T.shape`.

### 5. Static values leave the type store

Static data values live only in the static-value store. The type store stops holding
static terms. `exact(v)` remains the singleton type of a static value where a type is
needed.

## Consequences

- One declaration category serves runtime and static code. `Matrix<Layout::RowMajor>`
  uses an ordinary data value as a generic argument.
- Former `type data` registry laws are restated as static-data laws over ordinary `data`.
- Associated static domains become associated `data`; their cases are static values that
  also exist at runtime.
- Diagnostics move from "this is a runtime type" to "this construction has a non-static
  argument or an ineligible constructor".

## Rejected alternatives

### Inferred declaration capability (static iff every field type is static-eligible)

Rejected. Adding a field silently breaks downstream static use, a versioning hazard like
Rust auto traits. It also rejects `Argument::Static(_ value: Any)` holding `3`.

### An explicit modifier (`type data` or `static data`)

Rejected. It keeps two declaration categories for one concept.
