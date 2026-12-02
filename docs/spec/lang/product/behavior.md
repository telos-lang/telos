# Product declaration bodies and behavior

Status: **authoritative for Telos NEXT**, ratified 2026-11-29; amended 2026-12-01.

## 1. Structure and behavior remain distinct

Behavior declared for a product does not become structural state and does not change
product topology, coordinates, construction schema, exactness, equality inputs, or
reflection identity.

An inherent `impl` may add behavior but cannot add structural components or any
other instance state.

## 2. Ordered product bodies

An ordered product body may contain:

- intrinsic body structural components, which must have initializers and follow the
  constructor-header coordinates; and
- ordinary inherent behavior.

```telos
data SearchToken(_ text: String) {
  _normalized: String = normalize(_text)

  length -> Int = _normalized.length
}
```

Only structural declarations participate in body initialization order.

## 3. Unordered product bodies

In a braced record product, component declarations define the keyed constructor
schema and structural state; ordinary member declarations define behavior.

```telos
data Point {
  x: Float
  y: Float

  magnitudeSquared -> Float = _x * _x + _y * _y
}
```

The parser/elaborator distinguishes component declarations from behavioral
declarations by their declaration forms.

## 4. Direct logical-slot access

Within owner-authorized implementation code, `_name` directly denotes the logical
backing slot for that structural component.

This direct slot access:

- is not getter dispatch;
- cannot be overridden;
- works for slot-only state;
- obeys normal lexical shadowing/name-resolution rules where applicable.

Ordinary member syntax such as `self.name` uses the synthesized final getter when
one exists. Exact and bound method references to that getter use the ordinary
callable-reference model.

### Exact-case logical slots

The same rule applies to each exact variant's own payload. For example:

```telos
data Expression {
  Literal(_ value: Int, _ _metadata: Int) {
    evaluate -> Int = value
    metadata -> Int = _metadata
    internalValue -> Int = _value
  }
  Add(_ left: Expression, _ right: Expression) {
    evaluate -> Int = left.evaluate + right.evaluate
  }
  evaluate -> Int
}
```

Instance-side attached case behavior and authorized inherent implementations
of that same exact case may directly read its immutable logical slots, including
slot-only payload. Sum-root behavior, sibling variants, unrelated same-module
code and external code refined to the exact case do not acquire this authority.
Type refinement is not authority elevation. Class-side behavior has no
implicit instance slot receiver. An explicit authored getter may intentionally
expose state; no synthetic callable is introduced for a slot-only read.

The checker establishes exact behavioral ownership and specialized component
type evidence and retains the canonical VariantFieldId (DataComponentId for
ordinary products). Lowering consumes that checked identity and selects a
representation-aware logical read. Neither runtime name lookup nor getter
synthesis may establish storage authority. Static values, heap-backed values
and immediate/optimized representations obey the same observation semantics.

## 5. Getter coherence

A synthesized component getter is final and faithfully returns its component.

An explicit member may not redefine, shadow, or replace that getter selector.

A slot-only component reserves no getter selector merely by having a slot-shaped
binding; behavior using the corresponding non-slot name is governed by ordinary
member coherence unless another rule reserves it.

## 6. Inline behavior and inherent impl

Moving an ordinary inherent behavioral member between the product body and an
authorized inherent `impl` does not change its member semantics or owner authority.

Body declarations and inherent-`impl` declarations contribute to the same
coherence domain. Source placement gives neither precedence.

Trait conformance remains explicit through ordinary conformance `impl`.

## 7. Initialization boundary

Behavior does not make a completed receiver available during structural
initialization.

Initializers use the restricted partial-self rules in
[initialization.md](initialization.md). Ordinary instance methods cannot be invoked
on partial self.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-BEHAVIOR-NOT-STATE` | Behavior never adds or changes structural state. |
| `DATA-BODY-ORDERED-STRUCTURE` | Ordered body structural components follow header coordinates and are intrinsic-initialized. |
| `DATA-BODY-ROW-SCHEMA` | Record component declarations form the keyed structural constructor schema. |
| `DATA-SLOT-DIRECT` | Owner-authorized `_name` is direct logical-slot access, not dispatch. |
| `DATA-CASE-SLOT-AUTH` | Exact-case instance behavior alone has its case's direct payload-slot authority; refinement does not grant it. |
| `DATA-SLOT-CANONICAL` | Checked logical reads retain canonical component identity and specialized type, independent of representation. |
| `DATA-GETTER-COHERENCE` | Synthesized final getters cannot be redefined. |
| `DATA-IMPL-NO-STATE` | Inherent impl cannot add structural or nonstructural instance state. |
| `DATA-BODY-IMPL-EQUIV` | Equivalent inherent behavior has the same semantics in body or impl. |
