# Telos NEXT — Product `data` Declaration Bodies

**Status:** Proposed specification section  
**Scope:** Inherent behavior declared directly on ordered and unordered product `data`.  
**Out of scope:** Sum-root inline behavior, variant-local bodies, independent body-declared instance storage.

## 1. Ordered product bodies

An ordered product may contain an inherent-behavior body after its component list:

```telos
data Counter(_ head: Int) {
  tail -> Stream<Int>
    = Counter(head + 1)
}
```

The parenthesized component list defines structural state.

The braces define inherent behavior.

A nullary ordered product with behavior remains explicit:

```telos
data Marker() {
  description -> String = "marker"
}
```

## 2. Unordered product bodies

An unordered product declares structural components and inherent behavior in the same braces:

```telos
data Point {
  x: Float
  y: Float

  magnitudeSquared -> Float
    = x * x + y * y

  Self.origin -> Point
    = Point(x: 0, y: 0)
}
```

Component declarations define the unordered structural row.

Getter, method, subscript, class-side, and other ordinary member declarations define behavior.

The parser and elaborator distinguish component declarations from behavioral member declarations by their existing declaration forms.

## 3. Sum bodies remain restricted

A braced body containing variant declarations defines a sum:

```telos
data Option<T> {
  Some(_ value: T)
  None
}
```

This specification does not permit ordinary inherent behavioral members in a sum body.

Shared sum behavior continues to be written in an `impl`.

A body MUST NOT mix:

- variant declarations and unordered product components;
- variant declarations and the new inline product behavior.

## 4. Body members are ordinary inherent members

Members declared directly in either product form use ordinary member grammar and ordinary member semantics.

Ordered example:

```telos
data Point(_ x: Float, _ y: Float) {
  translated(_ dx: Float, _ dy: Float) -> Point
    = Point(x + dx, y + dy)
}
```

Unordered example:

```telos
data Point {
  x: Float
  y: Float

  translated(_ dx: Float, _ dy: Float) -> Point
    = Point(x: x + dx, y: y + dy)
}
```

Ordinary modifiers such as access, `const`, `final`, and `overload` retain their ordinary meanings.

## 5. Equivalence with inherent `impl`

Moving an inherent behavioral member between a product declaration and an inherent `impl` MUST NOT change its member semantics.

For example:

```telos
data Counter(_ head: Int) {
  tail -> Counter = Counter(head + 1)
}
```

and:

```telos
data Counter(_ head: Int)

impl Counter {
  tail -> Counter = Counter(head + 1)
}
```

install the same inherent member.

The same rule applies to unordered products.

`impl` remains appropriate when implementation size, organization, generated code, or separation of concerns makes the declaration body crowded.

Trait conformance remains explicit:

```telos
impl SomeTrait for Counter {
  ...
}
```

Inline product behavior does not implicitly create trait conformance.

## 6. Shared coherence

Declaration-body members and inherent-`impl` members contribute to the same behavioral surface.

Two explicit declarations of the same member arm are subject to ordinary coherence regardless of source placement.

The declaration body has no precedence over `impl`.

Absent another explicit override rule, this is a duplicate:

```telos
data Counter(_ head: Int) {
  tail -> Counter = Counter(head + 1)
}

impl Counter {
  tail -> Counter = Counter(head + 2)
}
```

## 7. Direct component bindings

Inside an instance member owned by a product declaration, each named structural component is available as an implicit receiver-state binding.

Ordered:

```telos
data Point(_ x: Float, _ y: Float) {
  magnitudeSquared -> Float = x * x + y * y
}
```

Unordered:

```telos
data Point {
  x: Float
  y: Float

  magnitudeSquared -> Float = x * x + y * y
}
```

Bare component binding:

- directly reads the semantic component;
- does not require a synthesized getter;
- does not perform overridable dispatch;
- is available for private components to owner-authorized implementation code.

Ordinary local lexical bindings may shadow component bindings according to normal lexical name-resolution rules.

## 8. Qualified member access remains behavioral

Direct component binding and ordinary member dispatch are distinct.

Bare:

```telos
x
```

inside the owning implementation denotes direct structural component access.

Qualified:

```telos
self.x
```

uses ordinary member-access rules when a member `x` exists.

The compiler MUST NOT define bare component access merely as an overridable getter send.

## 9. Owner authority

Members written directly in a product declaration execute with declaration-owner authority.

An inherent `impl` legally authorized to implement the locally owned type has equivalent access to that type's non-public structural components.

Refactoring an inherent member from the declaration body into an authorized `impl` MUST NOT remove its access to private components.

## 10. Body declarations cannot add independent instance state

Every product component must be declared in the product's structural form:

- in the parenthesized component list for ordered products;
- as an unordered component declaration in the braced row for unordered products.

Behavioral declarations MUST NOT synthesize independent instance backing storage outside that structural state.

Any general property syntax that would synthesize class-style backing storage MUST either:

1. be rejected in product `data`; or
2. be defined elsewhere to denote an existing structural component.

Computed behavior is permitted.

## 11. Synthesized component getters

When a named component receives a synthesized getter, the getter is a faithful projection of that component.

It MUST return the corresponding structural component value.

An explicit behavioral member MUST NOT redefine the same getter selector to return unrelated behavior.

A conflicting declaration is a compile-time error unless another specification introduces a coherent customization mechanism.

Structural component identity does not depend on getter synthesis.

## 12. Initialization boundary

Inline product behavior does not make a complete receiver available during component initialization.

A component initializer MUST NOT call an ordinary instance member on a partially initialized `self`.

Class-side or module-level helpers remain available when ordinary typing and authority permit them.

## 13. Normative invariants

| ID | Requirement |
|---|---|
| `DATA-BODY-ORDERED` | `data D(...) { ... }` places behavior after ordered state. |
| `DATA-BODY-ROW` | Unordered `data D { ... }` may contain row components and inherent behavior. |
| `DATA-BODY-SUM-RESTRICTED` | Sum bodies do not gain ordinary inherent behavior in this specification. |
| `DATA-BODY-INHERENT` | Product declaration-body behavior is ordinary inherent behavior. |
| `DATA-BODY-NOT-STATE` | Behavioral declarations do not add structural state. |
| `DATA-BODY-IMPL-EQUIV` | Equivalent inherent body/`impl` placement does not change member semantics. |
| `DATA-BODY-COHERENCE` | Body and `impl` declarations share ordinary member coherence. |
| `DATA-COMPONENT-BINDING` | Owner instance members may directly bind named structural components. |
| `DATA-COMPONENT-NO-DISPATCH` | Bare component binding is not an overridable getter send. |
| `DATA-BODY-OWNER-AUTH` | Inline product behavior has declaration-owner authority. |
| `DATA-BODY-NO-BACKING` | Behavioral declarations cannot add independent instance backing storage. |
| `DATA-GETTER-FAITHFUL` | A synthesized component getter returns exactly its component. |
