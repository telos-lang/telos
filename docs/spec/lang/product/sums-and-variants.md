# Sums and exact-variant products

Status: **authoritative for the data/product boundary**, consolidated 2026-11-29; amended 2026-11-30 and 2026-12-01.

This chapter owns the product/sum classification boundary, common structural
contracts of a closed sum, exact-variant payload structure, and the relationship
between inline sum behavior and exact-case behavior. Detailed matching,
exhaustiveness, GADT applicability, formal exact-case type rules (syntax,
well-formedness, subtyping, fresh-construction widening, and canonical display),
and closed-case dispatch remain owned by
[Runtime Closed Sums and Cases](../objects/enums.md).

## 1. Whole-body classification of braced `data`

A braced `data D { ... }` is parsed before it is semantically classified as an
unordered product or closed sum.

The parser records body declarations by syntactic category. In particular, a
declaration shaped like:

```telos
name: Type
```

is initially a **component-shaped declaration**. Parsing does not decide whether it
is concrete unordered-product state or a closed-sum root structural requirement.

Semantic classification considers the complete braced body.

### No variants: unordered product

If the body contains no variant declarations, every component-shaped declaration is
a concrete unordered-product component:

```telos
data User {
  id: UUID
  name: String
}
```

Here `id` and `name` are real structural state of `User`.

A braced declaration with neither variants nor components remains the nullary
unordered-product form. Behavior declarations do not by themselves make a sum.

### At least one variant: closed sum

If the body contains at least one variant declaration, the declaration is a closed
sum:

```telos
data Event {
  source: Source

  Created(
    _ entity: Entity,
    source: Source,
  )

  Deleted(
    _ source: Source,
    _ entityId: EntityId,
  )
}
```

In a sum, component-shaped declarations before the first variant are not storage.
They are **root structural requirements**. Every applicable exact variant must
provide a compatible structural component witness.

The same source form therefore has context-dependent semantic formation:

```text
braced data with no variants
  name: T
    -> concrete unordered-product component

braced data with variants
  name: T before first variant
    -> closed-sum root structural requirement
```

This is semantic classification, not mixed product/sum topology.

### Body phase ordering

A sum body has three ordered declaration regions:

```text
1. root structural-requirement region
2. variant region
3. root behavioral region
```

Once the first variant is encountered, another component-shaped root declaration is
invalid. Once root behavior begins after the variant region, another variant is
invalid.

For example:

```telos
data Event {
  source: Source

  Created(_ entity: Entity)

  timestamp: Instant  // invalid: structural requirement after variants began
}
```

and:

```telos
data Event {
  source: Source

  Created(_ entity: Entity)

  describe -> String

  Deleted(_ id: EntityId) // invalid: variant after root behavior began
}
```

The compiler diagnoses the invalid phase transition; it does not reinterpret the
later declaration to rescue the source.

### Parser and semantic-formation algorithm

The source parser uses declaration-head grammar to distinguish syntactic body-item
categories. It does not use capitalization, variant-name lookup, or speculative type
resolution to decide product versus sum.

Conceptually it preserves source order in an intermediate body such as:

```text
ComponentCandidate(name, type, modifiers, initializer, ...)
VariantDecl(...)
BehaviorDecl(...)
```

A later semantic formation pass performs whole-body classification:

```text
hasVariant = body contains VariantDecl

if not hasVariant:
    classify declaration as unordered Product
    form every ComponentCandidate as a concrete product component
    apply ordinary product-body behavior rules
else:
    classify declaration as Sum
    phase = RootStructure

    for item in source order:
        ComponentCandidate:
            require phase == RootStructure
            validate/form RootStructuralRequirement

        VariantDecl:
            require phase != RootBehavior
            phase = Variants
            form exact variant and payload product

        BehaviorDecl:
            require phase == Variants or phase == RootBehavior
            phase = RootBehavior
            form root behavior
```

Because `hasVariant` is known before semantic formation begins, an early
component-shaped entry never needs to be destructively committed as product state and
then rolled back. The parser produces a neutral candidate; semantic formation chooses
its meaning once for the declaration.

A behavior declaration before the first variant followed later by a variant is
therefore invalid sum-body ordering. The compiler does not classify the prefix as a
product and the suffix as a sum.

This classification is deterministic and whole-declaration scoped. It requires no
syntactic marker distinguishing a product component from a root structural
requirement.

## 2. Root structural requirements

A root structural requirement states that every applicable exact variant must
structurally provide a projected component compatible with the requirement.

```telos
data Event {
  source: Source
  timestamp: Instant

  Created(
    _ entity: Entity,
    source: Source,
    timestamp: Instant = now(),
  )

  Deleted(
    _ source: Source,
    _ entityId: EntityId,
    timestamp: Instant,
  )
}
```

The root declarations `source: Source` and `timestamp: Instant`:

- introduce no logical slot;
- introduce no `DataComponentId` belonging to the sum root;
- introduce no constructor input or default;
- contribute no state directly to exactness or equality;
- establish common structural projection contracts on the root type.

Each exact variant owns its complete concrete structural state and its own
constructor shape.

### Requirement grammar

A root structural requirement has the narrow form:

```text
[projection-visibility] name : Type
```

It may not use storage or construction policy:

- no positional marker;
- no slot-shaped binding;
- no `via`;
- no initializer/default;
- no `mut`.

For example, these are invalid as root structural requirements:

```telos
data Bad {
  _ source: Source              // invalid
  _source: Source               // invalid
  source via _origin: Source    // invalid
  source: Source = default()    // invalid

  Case(source: Source)
}
```

Those forms belong to actual structural components, and actual state is owned by the
variants.

### Structural witness

A variant satisfies a root structural requirement only with a real projected
structural component. An arbitrary user-authored getter or method is not a
structural witness.

```telos
data Event {
  source: Source

  Stored(source: Source)

  Generated(_ metadata: Metadata) {
    source -> Source = metadata.source // does not satisfy the structural requirement
  }
}
```

Likewise a slot-only component does not satisfy a projected root requirement because
it synthesizes no getter.

The witness component may independently choose:

- positional or labeled constructor addressing;
- required or defaulted construction;
- logical slot spelling through `via`;
- any other concrete component policy that does not alter the promised root
  projection.

Constructor policy is not part of the root structural requirement.

### Requirement and witness identity

A root structural requirement and its per-variant witnesses are distinct semantic
entities:

```text
Event.source
    root structural-requirement identity

Event::Created.source
    Created-local DataComponentId

Event::Deleted.source
    Deleted-local DataComponentId
```

The exact-variant components witness the root requirement; they do not become one
shared component identity and are not physically or semantically hoisted into the
sum root.

### Type and visibility compatibility

Structural witness compatibility is checked after exact-case generic/GADT
specialization.

The synthesized projection of the witness must satisfy the root requirement's
getter contract under the ordinary member compatibility rules, and the witness must
be accessible to every viewer promised by the root requirement:

```text
viewers(root requirement) subset-of viewers(case witness projection)
```

A case may expose its own structural projection more broadly than the root contract.
That broader access becomes usable only after exact-case refinement; it does not
widen the root surface.

## 3. Root structural projection

A satisfied root structural requirement is available on a root-typed receiver:

```telos
let event: Event = ...
let origin = event.source
```

Semantically, root projection is closed-case routing to the exact variant's
structural witness. The implementation may lower this to a case switch, dispatch
entry, direct offset plan, or another equivalent strategy.

The root requirement remains structural metadata even though the concrete projected
component belongs to the exact variant.

A sum root does not thereby become a `Product`. Root structural requirements
describe properties common to all exact cases; they are not root storage
coordinates and do not create a root-level decomposition product.

## 4. Variant-owned state and construction

Every exact variant owns all concrete state used to construct that case.

A root structural requirement does not add synthetic arguments to variant
constructors. Each variant declares the shared property in whatever constructor form
fits that case:

```telos
data Event {
  source: Source

  Created(
    _ entity: Entity,
    source: Source,
  )

  Deleted(
    _ source: Source,
    _ entityId: EntityId,
  )

  Imported(
    source: Source = inferSource(),
    document: Document,
  )
}
```

Construction therefore remains variant-local:

```telos
Created(entity, source: source)
Deleted(source, entityId)
Imported(document: document)
```

There is no synthesized root constructor shape and no hidden argument merge.

The root contract constrains the completed exact-case structure, not how callers
provide that structure.

## 5. Exact variant payloads

An exact variant's payload uses the ordinary product-component model:

- payload state is structural;
- logical backing slots are immutable;
- projected payload components use final synthesized getters;
- slot-only payload components have no getter/decomposition projection;
- complete-state equality/hash includes the complete payload.

The exact variant's complete structural product includes the components that witness
root structural requirements. Those components are ordinary case-owned state.

Root structural requirements themselves add no separately stored state and are not
compared a second time.

Variant construction and pattern syntax continue to operate on the variant's own
payload shape. Construction uses complete constructor addressing; decomposition
uses only the viewer's observable payload coordinates.

A constructor-shaped variant pattern selects every reachable, viewer-admitted
exact variant of the resolved family whose projected shape satisfies the pattern.
An exact-call pattern is rest-free relative to the projected surface, not the
complete constructor selector. Positional and labeled lanes remain distinct;
hidden selector slots cannot be used to disambiguate decomposition.

```telos
data Event {
  Created(_ id: Int, _secret: String)
  Created(_ id: Int, _timestamp: Int)
}
```

`Event::Created(id)` matches both reachable cases. Their canonical VariantIds
remain distinct for dispatch, coverage, identity and construction. Each candidate
resolves its own visible child coordinates to canonical VariantFieldIds and
specialized types. All reachable candidates must supply compatible common
bindings and proof facts under the ordinary candidate-joining rules; an
incompatible join is diagnosed without revealing hidden selector details.
A missing required field proof blocks resolution rather than relaxing a pattern.

Whole-family and selector-gap patterns retain their existing semantics, matching
observable selectors for decomposition; singleton patterns remain distinct
from explicit empty-call patterns. Projection does not merge exact variant
identities or permit hidden state extraction. See
[product decomposition](decomposition-and-reflection.md) for the shared rules
and [behavior](behavior.md) for case-owned slot authority.

## 6. Sum-root and exact-case behavior

A sum body may declare root behavior after its variant region.

```telos
data Expression {
  Literal(_ value: Int) {
    evaluate -> Int = value
  }

  Add(_ left: Expression, _ right: Expression) {
    evaluate -> Int = left.evaluate + right.evaluate
  }

  evaluate -> Int
  precedence -> Int = 100
}
```

A bodyless root member is a closed-case behavioral requirement. A root member with
behavior is a root default, under the existing closed-case contract semantics.

The same behavior may be organized through inherent `impl` declarations. Inline
root behavior and `impl Root` contribute to one root behavioral owner and one
selector-coherence domain.

### Attached exact-case bodies

A variant may attach a behavior-only body:

```telos
data Option<T> {
  Some(_ value: T) {
    isSome -> Bool = true
  }

  None {
    isSome -> Bool = false
  }

  isSome -> Bool
}
```

The attached body is equivalent in ownership to an inherent implementation of that
exact case. It may declare exact-case behavior, satisfy root behavioral
requirements, and override root defaults.

It may not add structural components. All exact-case state must appear in the
variant payload declaration itself.

Inline exact-case behavior and an external exact-case `impl` share one behavioral
owner and one selector-coherence domain. Moving behavior between the two forms does
not change semantic member identity.

## 7. Contextual bare variant expressions

A variant may be written by its declared bare name when the expected type determines
the owning sum:

```telos
data SessionState {
  New
  Active
  Closed
}

let state: SessionState = New

class Session(
  private mut state: SessionState = New,
)
```

Payload variants use the same rule:

```telos
data LoadState<T> {
  Idle
  Loaded(_ value: T)
}

let state: LoadState<Document> = Loaded(document)
```

Bare resolution is contextual. If there is no sufficient expected sum type, or more
than one variant declaration remains viable, the expression must use explicit owner
qualification such as `SessionState::New`.

Member-style pseudo-variant spelling such as `.new` is not variant construction.

## 8. Product and Sum classification

`Product` and `Sum` remain disjoint structural classifications.

- a product declaration conforms to `Product`;
- a sum root conforms to `Sum`;
- an exact variant payload is a product and conforms to `Product`;
- root structural requirements do not make the sum root a product;
- a sum root does not become a product merely because every case contains a common
  structural projection;
- an exact variant does not become a sum merely because it belongs to one.

Classification is global. Authority affects structural observation, not whether the
classification holds.

A sum root remains directly under `SumData` and cannot select a user abstract Data
base as its superclass.

## 9. Reflection and authority

Viewer-scoped structural reflection describes root structural requirements
separately from exact-case payload components through the
[structural reflection model](../reflection/structural.md).

A visible root structural requirement exposes its common projection contract, such
as name and promised type. Declaration visibility remains ordinary metadata governed
by reflection authority; it is not duplicated into structural shape merely to
enforce access. A root requirement does not imply a root slot, storage offset,
constructor argument, or shared `DataComponentId`.

Exact-case reflection exposes witness components according to the ordinary product
authority rules.

Knowing that a sum has a common structural requirement does not authorize otherwise
hidden exact-case structure or variant identities. Absence from a viewer-scoped
structural observation is not proof that inaccessible structure does not exist.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-BRACED-WHOLE-BODY-CLASSIFY` | Braced product/sum classification is determined from the complete body, not from the first component-shaped declaration. |
| `DATA-BRACED-NO-VARIANT-PRODUCT` | A braced data body with no variants is an unordered product; component-shaped declarations are concrete product state. |
| `DATA-BRACED-VARIANT-SUM` | Presence of a variant classifies the braced data declaration as a closed sum. |
| `SUM-ROOT-COMPONENT-CONTRACT` | In a sum, pre-variant component-shaped declarations are root structural requirements, not state. |
| `SUM-BODY-PHASES` | Sum bodies order root structural requirements, variants, then root behavior, without returning to an earlier phase. |
| `SUM-ROOT-NO-STORAGE` | Root structural requirements create no slot, constructor input, or root component state. |
| `SUM-STRUCTURAL-WITNESS` | Every applicable exact case must satisfy each root structural requirement with a compatible projected structural component. |
| `SUM-STRUCTURAL-WITNESS-IDENTITY` | Root structural requirement identity is distinct from every case-local DataComponentId that witnesses it. |
| `SUM-STRUCTURAL-VISIBILITY` | A witness projection is at least as accessible as the root structural requirement it satisfies. |
| `SUM-VARIANT-OWNS-STATE` | Exact variants own all concrete structural state and constructor policy. |
| `SUM-PATTERN-PROJECTED-CANDIDATES` | Variant patterns select all reachable admitted cases satisfying observable coordinates, retaining distinct canonical case identities. |
| `SUM-NO-SYNTHETIC-ROOT-ARGS` | Root structural requirements do not synthesize or merge constructor arguments into variants. |
| `SUM-ROOT-BEHAVIOR-INLINE` | Root behavior may be declared after variants and shares ownership/coherence with root inherent impl behavior. |
| `SUM-CASE-BODY-BEHAVIOR-ONLY` | Attached variant bodies may declare behavior but cannot add state. |
| `VARIANT-BARE-CONTEXT` | Bare variant construction resolves from the expected sum type; qualification is required when context is insufficient or ambiguous. |
| `SUM-PRODUCT-DISJOINT` | Root structural requirements do not make a sum root a Product. |
| `SUM-NO-DATA-BASE` | Sum roots remain directly under SumData and cannot select user abstract Data bases. |
