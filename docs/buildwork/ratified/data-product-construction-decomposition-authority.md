# Telos NEXT — `data` Construction, Decomposition, and Authority

**Status:** Proposed specification section  
**Scope:** Construction, defaults, visibility, initialization, decomposition, reflection, equality, and rendering for ordered and unordered product `data`.

## 1. Shared construction model

Every product `data` has one compiler-owned primary structural constructor.

The primary constructor is not an ordinary open user-extensible method family.

Its accepted explicit inputs are derived from:

- the complete structural component set;
- component defaults;
- component access;
- constructor access;
- product kind.

Authority changes which components a caller may explicitly provide. It does not change the semantic product shape.

## 2. Ordered component visibility

For an ordered product with components:

```text
c0, c1, ..., cn-1
```

component access MUST become no more permissive from left to right.

Every viewer therefore observes a prefix.

If a declaration would create a visible component after an inaccessible component, it is ill-formed.

## 3. Ordered defaults

For an ordered product, defaulted components MUST form a suffix:

```text
required*
defaulted*
```

If `ci` has an initializer, every later `cj` MUST also have an initializer.

`Option<T>` or another optional type does not imply omission. Omission requires a declared initializer.

Define `requiredEnd` as the number of leading non-defaulted components.

## 4. Ordered constructor admission

For caller authority `A`, let `visibleEnd(A)` be the length of the caller-visible component prefix.

Let `M` be the number of explicitly supplied positional components.

Construction is valid only if:

```text
requiredEnd <= M <= visibleEnd(A)
```

Every omitted suffix component is initialized by its declared initializer.

The constructor must not be declared more permissively than the least-visible required component permits.

## 5. Unordered component visibility

An unordered product is keyed by `FieldKey`.

Component access is independent per key; no left-to-right monotonicity rule applies.

For authority `A`, let:

```text
Visible(A)
```

be the set of component keys the caller may explicitly observe/initialize.

Source order and canonical key order do not constrain this visibility set.

## 6. Unordered defaults

Defaults on unordered components are independent.

A defaulted field does not force later source fields to be defaulted.

Let:

```text
Fields
Required = { k in Fields | component k has no initializer }
Defaulted = Fields - Required
```

A component's optionality for construction comes only from its initializer, not from its value type.

## 7. Unordered constructor admission

Let:

```text
S
```

be the set of keys explicitly supplied by the caller.

Construction is valid only if:

```text
Required ⊆ S
S ⊆ Visible(A)
```

and every omitted key has a declared initializer.

The primary constructor's access MUST be at least as restrictive as every required component. Equivalently, every caller admitted to the constructor must be authorized to explicitly initialize every required key.

The constructor is represented as one structural construction schema. The implementation MUST NOT eagerly synthesize one ordinary overload for every accepted subset of defaulted keys.

## 8. Explicit argument evaluation

Explicit argument expressions are evaluated once according to ordinary Telos call-evaluation order.

After successful evaluation, their values are assigned to the corresponding semantic component slots/keys.

For unordered construction, source spelling order of labeled arguments controls expression evaluation; canonical `FieldKey` order does not.

## 9. Default initializer evaluation

After explicit inputs have been assigned, omitted component initializers execute in declaration source order.

This rule applies to both product kinds.

For ordered products, source order is also component order.

For unordered products, declaration source order is initialization order only; it is not structural coordinate identity.

A default initializer executes with declaration-owner authority.

## 10. Definite initialization

Every semantic component MUST be initialized exactly once before publication.

A default initializer may read only component bindings definitely initialized before it executes.

An initializer MUST NOT rely on a complete first-class `self`.

Ordinary instance-member dispatch on a partially initialized receiver is forbidden.

Class-side or module-level helpers may be used when ordinary typing and authority permit them.

The compiler MUST reject a dependency that is not definitely initialized for every construction form in which the initializer may execute.

## 11. Publication

A product value becomes observable as a completed instance only after all semantic components are initialized and any applicable construction validation has completed.

No partially initialized `data` value may escape as a completed value.

## 12. Ordered decomposition

A caller may explicitly bind only components in its visible ordered prefix.

A rest-free ordered product pattern is exact: it claims complete semantic coverage.

For:

```telos
data Counter(
  _ head: Int,
  private _ step: Int = 1,
)
```

outside the owner:

```telos
Counter(head, ...)
```

may be valid, while:

```telos
Counter(head)
```

is invalid because it falsely claims complete coverage.

## 13. Unordered decomposition

An unordered pattern selects components by key, not by source or canonical position.

A caller may bind only keys in `Visible(A)`.

Conceptually:

```telos
User {
  name,
  active,
  ...
}
```

binds exactly those visible keys and discards the unmatched remainder.

A rest-free unordered product pattern is exact and must account for the complete semantic key set.

Reordering keys in an unordered pattern does not change which components it denotes.

## 14. Product rest

In a product pattern, `...` means:

> accept and discard all unmatched structural components.

For an ordered product, the remainder is the unbound suffix.

For an unordered product, the remainder is the unselected key set.

The rest marker:

- does not bind the remainder;
- does not materialize a remainder value;
- does not delegate structural authority;
- does not imply an open runtime product type.

## 15. Reflection authority

`Product` conformance and product kind are global facts.

Full structural shape may be authority-sensitive.

Construction, decomposition, and structural reflection MUST derive access decisions from the same component-access metadata.

A viewer projection is topology-specific:

```text
ordered: visible prefix
unordered: visible key subset
```

A weaker caller MUST NOT recover inaccessible component names, types, positions, keys, or values through privileged cached metadata.

## 16. Diagnostics

Diagnostics MUST NOT reveal structural metadata unavailable to the caller.

For an unprivileged caller they MUST NOT disclose:

- hidden component count;
- hidden component names or keys;
- hidden component types;
- exact hidden positions.

A diagnostic may state that exact structural coverage is unavailable and suggest a rest pattern.

## 17. Equality and hashing

Visibility does not affect complete-state operations.

For product `data`:

- `===` uses exact type and complete corresponding component state;
- structural `==` uses complete state unless explicitly overridden;
- derived `Eq` and `Hash` obligations include every component, including private components.

Ordered components correspond by ordinal coordinate.

Unordered components correspond by `FieldKey`.

Unordered equality and hashing MUST NOT depend on source declaration order.

## 18. Generated rendering

Compiler-provided structural rendering MUST NOT reveal inaccessible structural metadata.

For unordered products, any deterministic field traversal uses canonical `FieldKey` order, not source order.

Generated rendering may expose only globally exportable structure and may use an opaque remainder marker.

An explicitly author-written public `toString` is ordinary behavior and may intentionally expose information chosen by the author.

## 19. Interaction with product declaration bodies

Behavior declared directly in either product form does not affect construction or decomposition shape.

Direct component bindings in owner-authorized behavior refer to the complete semantic state, including private components.

Moving inherent behavior to an authorized `impl` does not alter these structural rules.

## 20. Normative invariants

| ID | Requirement |
|---|---|
| `DATA-ORDERED-ACCESS` | Ordered component visibility narrows monotonically left-to-right. |
| `DATA-ORDERED-DEFAULT-SUFFIX` | Ordered defaulted components form a suffix. |
| `DATA-ROW-ACCESS` | Unordered component visibility is an authority-filtered key set. |
| `DATA-ROW-DEFAULT-INDEPENDENT` | Unordered defaults are independent per key. |
| `DATA-CTOR-EXPLICIT` | Compiler never silently changes declared constructor access. |
| `DATA-CTOR-REQUIRED` | Every admitted caller can explicitly initialize every required component. |
| `DATA-CTOR-ORDERED-VIEW` | Ordered construction accepts only the caller-visible prefix. |
| `DATA-CTOR-ROW-VIEW` | Unordered construction accepts only caller-visible keys. |
| `DATA-CTOR-ROW-SCHEMA` | Unordered construction uses one schema, not an exponential set of generated overloads. |
| `DATA-INIT-EXACTLY-ONCE` | Every component is initialized exactly once. |
| `DATA-INIT-SOURCE-ORDER` | Omitted defaults execute in declaration source order. |
| `DATA-INIT-OWNER` | Omitted defaults execute with declaration-owner authority. |
| `DATA-INIT-NO-PARTIAL-SELF` | Initialization cannot expose a completed `self` before publication. |
| `DATA-DECOMP-AUTH` | Patterns may bind only structurally observable components. |
| `DATA-DECOMP-EXACT` | Rest-free product patterns claim complete semantic coverage. |
| `DATA-DECOMP-REST` | `...` discards unmatched components without observing or capturing them. |
| `DATA-DECOMP-ROW-KEYED` | Unordered decomposition selects by `FieldKey`. |
| `DATA-REFLECTION-AUTH` | Reflection uses the same authority metadata as construction and decomposition. |
| `DATA-DIAG-NO-LEAK` | Diagnostics do not expose inaccessible shape details. |
| `DATA-EQUALITY-COMPLETE` | Equality and derived hashing use complete state regardless of visibility. |
| `DATA-RENDER-SAFE` | Compiler-generated rendering does not expose inaccessible structure. |
