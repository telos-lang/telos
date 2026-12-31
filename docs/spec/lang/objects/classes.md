# Telos Language Specification — Class Instance Fields and Construction

## Scope

This specification defines declared instance fields, class construction, and
the initialization lifecycle. It does not define the class/metaclass tower,
hierarchy identity, method lookup, class-side storage, or physical object
layout. The general hierarchy model is owned by [Class Model](class-model.md).
Object declarations reuse the field and parent-initialization rules here. Their
accepted design is recorded in
[TDR-0104](../../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md),
with detailed semantics in the proposed [Object Declarations](object-declarations.md).

## Declared instance fields

A class's declared instance fields define its instance-field names. Assigning
to an undeclared name does not add a field.

A bare raw-field declaration is immutable. A field prefixed by contextual `mut`
is mutable:

```telos
class Point {
  _x: Int
  mut _label: String
}
```

Either form may have a default expression. A default expression is evaluated
once for each normally constructed object, in declaration order, by the
initializer of the class that declares the field. A mutable field remains
assignable after its default is established.

A mutable field without a default may remain unset until a later write. An
ordinary read of that field surfaces `None`; this field rule does not make an
uninitialized local or global binding read as `None`.

Public stored-property syntax and its backing-storage rules are owned by
[Bindings and Fields §5](bindings-and-fields.md#5-fields).

## Primary class headers

A class may declare its unique **Primary Constructor** and canonical stored
state in a parenthesized class header, with optional constructor visibility
preceding `(` (matching [Product construction §2](../product/construction.md#2-constructor-visibility)):

```telos
class User(
  _ id: UUID,
  mut name: String,
  private mut state: SessionState = New,
)

base class Connection protected(_ socket: Socket)

abstract base class Cursor<T> protected() {
  mut _done: Bool = false
  protected pull() -> Option<T>
}
```

The canonical declaration order is:

```text
[modifiers] class Name[<Generics>] [ctor_vis](<header>) [is Super[(args)] | is Super.name(args)] [where ...] [{ body }]
```

A class header is shorthand over the ordinary class field/property model plus
one canonical primary-constructor schema. It does not give the class
structural-value semantics: instances remain identity-bearing `Object` values,
`===` remains allocation identity, and ordinary class inheritance rules still
apply.

### Constructor visibility on primary headers and initializers

- On a concrete non-`base` class: omitting `ctor_vis` gives `Public`
  visibility; `internal`, `package`, `module`, and `private` are permitted;
  `protected` is rejected because the class has no subclasses.
- On a concrete `base` or `sealed base` class: `Public` (omitted), `internal`,
  `package`, `module`, `protected`, and `private` are permitted. A `protected`
  constructor allows direct instantiation by the declaring class's own methods
  and subclasses as well as `super(...)` chaining, while rejecting external
  instantiation.
- On an `Object`-stratum `abstract base` (or `sealed abstract base`) class:
  constructor visibility MUST be written explicitly and MUST be one of
  `protected`, `module`, `package`, or `internal`. Unannotated (`Public`) and
  `private` constructors are rejected (`private` is declaring-owner-only, so no
  subclass could chain via `super(...)`). Regardless of visibility, an
  `abstract base` constructor is `super(...)`-only: direct construction is
  always rejected statically and at runtime.
- On a `Value`/`Data`-stratum `abstract base` class: primary headers and
  constructors are forbidden ([Class Model §27](class-model.md#27-data-values-and-data-stratum-abstract-bases)).

### Header components and non-stored `let` parameters

Each ordinary header component declares local instance storage and a
corresponding primary-constructor parameter:

- `_ id: UUID` is positional, declares immutable backing field `_id`, and
  synthesizes final getter `id`;
- `name: String` is labeled, declares immutable backing field `_name`, and
  synthesizes final getter `name`;
- `mut name: String` makes the backing field mutable and additionally
  synthesizes final setter `name=(_)`;
- access such as `private`, `module`, `package`, or `internal` applies to the
  synthesized accessor methods, not to whether the primary constructor stores
  the field.

Header property accessors are final faithful storage projections. A class
author who needs overridable behavior declares an explicit behavioral member
instead of using a header storage shorthand.

The same backing-selection shorthand as ordinary stored properties is
available:

```telos
class Connection(
  private mut state via _connectionState: ConnectionState,
  internal endpoint via _: Endpoint,
)
```

`via _` selects the conventional backing name and `via _field` selects an
explicit backing field. Exactly one field is declared.

A raw field spelling requests no synthesized property method:

```telos
class Credential(
  _ user: User,
  _secret: Secret,
)
```

`_secret` remains a labeled primary-constructor input named `secret:` with no
`secret` getter. `_ _secret: Secret` makes that raw-field input positional.

A header parameter prefixed with `let` is a **non-stored constructor-only
parameter**:

```telos
class Child(let _ name: String) is Parent(name)

class Clamped(let _ raw: Int) {
  value: Int = clamp(raw, 0, 100)
}
```

A `let` parameter (`let _ name: T` or `let name: T`, with optional `= default`)
allocates no child field, synthesizes no getter or setter, and MUST NOT carry
`mut`, `via`, or property visibility modifiers. It is in scope during later
header defaults, `is Parent(...)` delegation expressions, and child body field
defaults, and is NOT in scope inside ordinary class methods. If a body field's
default expression references a primary-header `let` parameter, that default
runs only on the primary-constructor path; any independent named
`init Self.name(...)` must initialize that field explicitly.

### Header defaults and primary schema

A header initializer is an overridable primary-constructor default:

```telos
class Request(
  _ id: UUID = uuid(),
  mut attempts: Int = 0,
)
```

Primary-header defaults follow the single canonical schema rules of
[Product construction §3 & §8](../product/construction.md#3-ordered-constructor-schema):
positional parameters precede labeled parameters, required positionals precede
defaulted positionals, labeled parameters are independently required or
defaulted, and call-site `_` explicitly selects the declared default (counting
as omission). An explicit argument suppresses the corresponding default.

Header defaults initialize their parameters exactly once through the primary
constructor schema; they do not generate exponential `call(...)` overloads and
are not re-executed as separate body field defaults.

### Bodyless classes

A class with a primary header whose complete declaration is represented by its
header needs no body:

```telos
class Marker()
class Counter(mut value: Int = 0)
class KeyError(***super) is Error(***super)
```

A body may follow when the class declares additional fields, behavior, named
initializers, or class-side members. A class without a primary header requires
a `{ ... }` body.

### Header coherence and primary constructor uniqueness

Only a primary class header (or `deriving Init`) defines a class's unique
**Primary Constructor**. Explicit `init Self(...)` declarations in a class body
are selector-overloaded call initializers, not a primary constructor schema;
Telos never implicitly selects one `init Self(...)` overload as primary.

Because a class header owns the unique primary constructor, an explicit
`init Self(...)` or `deriving Init` conflicts with a class header. Named
initializers such as `init Self.guest(...)` remain legal and stay independent
(invoking `super(...)` and initializing fields directly; no `self(...)`
constructor-to-constructor delegation or parameterless body `init { ... }`
block is defined).

Product-shape expansion in a class header is specified by
[Product shape composition](../product/composition.md). Expanded properties are
immutable by default; `mut` remains explicit class-local storage policy.

### Superclass header delegation and symmetric forwarding

On a primary-header subclass `class Child(...) is Parent...`, parent
initialization is always explicit:

- **Constructorless parent (bare `is Parent`):** Omitting `(...)` after
  `Parent` is valid **if and only if** `Parent` has no initialization lifecycle
  (`Object`, `Value`/`Data` roots, or a stateless constructorless
  `abstract base` class).
- **Explicit parent delegation (`is Parent(args...)` / `is Parent.named(args...)`):**
  Targets any accessible constructor on `Parent` (primary header, overloaded
  `init Self(...)`, or named `init Self.named(...)`), including `is Parent()`
  for zero-argument initialized parents such as `Cursor<T> protected()`:

```telos
abstract base class IndexedCursor<S, T> protected(_source: S) is Cursor<T>() {
  mut _index: Int = 0
  ...
}

class CountingStateCursor(let _ start: Int = 0) is StatefulCursor<Int, Int>(state: start) { ... }
class PageBuffer(let _ pages: Int) is Buffer.kilobytes(pages * 4)
```

- **Symmetric lane forwarding (`*super`, `**super`, `***super`):** A subclass
  header may import and forward whole lanes of the direct superclass's **unique
  Primary Constructor** using the same expansion token in both the child header
  and the `is Parent(...)` argument list:

```telos
base class Entity(
  _ id: UUID,
  createdAt: Instant = now(),
)

class User(
  ***super,
  mut name: String,
  private mut state: SessionState = New,
) is Entity(***super)

class TenantRequest(_ tenant: String, *super)
  is HttpRequest(*super, host: "\(tenant).internal", retries: 1)

class GetRequest(let _ path: String, **super)
  is HttpRequest("GET", path, **super)
```

Forwarding obeys exact lane atomicity and header/parent parity:

1. `***super` in the child header requires `is Parent(***super)` with no other
   arguments.
2. `*super` in the child header requires `*super` as the sole positional entry
   of `is Parent(*super, ...)` with no explicit positional arguments; omitted
   parent labeled parameters must have defaults.
3. `**super` in the child header requires `**super` as the sole labeled entry
   of `is Parent(..., **super)` with no explicit labeled arguments; omitted
   parent positional parameters must have defaults.
4. Writing both `*super` and `**super` in one header is rejected in favor of
   `***super`.
5. `*super`/`**super`/`***super` target **only** the direct parent's unique
   Primary Constructor (rejected if the parent is constructorless, defines only
   explicit `init Self(...)`, or when `is Parent.named(...)` is used).
6. Forwarding imports parameter shape, labels, types (substituted through the
   exact applied superclass type `Parent<TypeArgs>`), and defaultability, but
   **not** the parent's constructor visibility; the child requires `super`
   access authority to the parent and sets its own constructor visibility
   independently.
7. Omitted or `_`-selected forwarded parent parameters remain omitted when the
   parent initializer runs, so the parent evaluates its own defaults once under
   parent authority. No runtime `Tuple` or `Pack` is materialized.
8. Within-lane subtraction or arbitrary splicing is forbidden.

### Primary-constructor evaluation order (Rule B)

A primary constructor executes in four deterministic phases, preserving
default-argument substitutability (omitting a defaulted child parameter behaves
identically to passing its default expression at the call site relative to
`super`):

1. **Call arguments & child header defaults:** Explicit call-site arguments
   evaluate left-to-right, then omitted child header defaults evaluate in
   declaration order. Child header defaults may reference outer scope and
   earlier child header parameters (stored or `let`), and MUST NOT reference
   `self`, parent members, body fields, or later header parameters.
2. **Parent initialization:** `is Parent(...)` / `is Parent.named(...)` runs to
   completion under parent authority. Its argument expressions may reference
   outer scope and all child header parameters (required or defaulted, stored
   or `let`), and MUST NOT reference `self` or child body fields.
3. **Child header field stores:** Bound stored header parameters are written to
   their child backing fields (`let` parameters allocate no storage).
4. **Child body field defaults & invariants:** Body field/property defaults
   evaluate in declaration order (with `self`, initialized parent state, child
   header fields/parameters including `let`, and earlier body fields in scope),
   followed by `@invariant` checks.

## Immutable-field initialization

An immutable field without a default must be assigned exactly once during its
declaring class's canonical instance initializer. A default establishes that
field before the user-authored initializer body and counts as its
initialization; the body cannot assign it again. Writes to immutable fields
outside their canonical initializer are invalid.

Every normally completed initializer path must initialize every required
immutable field. Throwing or non-returning paths do not produce a successfully
constructed object. Inherited fields are initialized by their declaring
classes, not replayed by a subclass.

Reading an immutable field before its initialization is invalid. A definite
read may be diagnosed statically; a read that reaches execution while the
field is still uninitialized must fail with an initialization error. It must
not produce `None` or expose an internal sentinel.

## Initializer declarations

An initializer is written with `init` and a class-side factory head:

```telos
class Point {
  init Self(_ x: Int, _ y: Int) {
    _x = x
    _y = y
  }

  private init Self.origin() {
    _x = 0
    _y = 0
  }
}
```

`init Self(...)` declares an unnamed call-selector construction path. Its
factory selector is class-side `call(...)`, so invocation uses ordinary
class-object application:

```telos
Point(10, 20)
```

Multiple `init Self(...)` declarations with distinct selectors may coexist on a
class without a primary header. Explicit `init Self(...)` declarations do not
establish a primary-constructor schema and are not valid targets for `*super`,
`**super`, or `***super` forwarding.

`init Self.name(...)` declares a named construction path, invoked by its name:

```telos
Point.origin()
```

An initializer is a distinct declaration category. It requires a block body,
does not accept an authored return type, and does not accept an expression body.
Its result is the initialized instance. An ordinary class-side `call(...)` or
named method with the same owner, side, and selector conflicts with the
initializer.

An initializer may declare callable-local generic parameters after its factory
head, with a `where` clause after its parameter list:

```telos
class Box<T> {
  _value: T
  init Self<U>(_ value: T, _ metadata: U) where U |= Printable {
    _value = value
  }
}
```

The initializer's binders and constraints follow the ordinary generic
callable rules. They are distinct from the class's generic parameters,
participate in inference and constraint checking for the factory call, and do
not change selector identity. The paired instance initializer body uses the
factory call's selected type substitution and evidence; it does not declare a
second generic contract.

An initializer declaration is legal only in a class body. It is not legal in a
trait, `impl`, `data`, or module scope.

## Deriving `Init`

A class may request compiler-derived field initialization with a trailing
`deriving` clause:

```telos
class Point {
  x: Int = 0
  y: Int = 0
} deriving Init
```

`deriving` is declaration metadata. It follows the class body's closing brace,
after any superclass and `where` clauses. In this migration, class `Init` is the only
implemented class derivation. It creates the same canonical construction
products as an explicit initializer, preserving field declaration order,
defaults, generated parameter labels, and field mappings. A stored property's
logical name supplies its parameter label while its product maps to the
backing `FieldId`. A derived path that would collide with an explicit callable
selector is invalid.

The shared trailing `deriving` grammar also applies to `data`; the semantics of
data construction remain owned by [Product construction](../product/construction.md). This rule
does not define general `Eq`, `Hash`, or user-defined derivation hooks.

## Inheritance and initializer order

When a parent class has a canonical initialization lifecycle, a subclass
initializer must begin with exactly one explicit `super(...)` or named
`super.name(...)` selection matching a construction product of its direct
parent. The selection runs that parent's paired initializer on the current
receiver; it does not allocate a parent object. Omitting the call is invalid
when parent initialization is required. Duplicate or late parent selection is
invalid.

The parent initializer completes before the subclass's own body defaults and
remaining initializer statements. This orders initialization from base to
derived, with each body field default run only by its declaring class's
initializer.

### No implicit default constructor

Telos does **not** synthesize an implicit zero-argument constructor when a
class declares no primary header `(...)`, no `init Self(...)` or
`init Self.name(...)`, and no `deriving Init`:

- A constructorless non-`base` class with no instance fields (e.g.,
  `class Math { Self.sin(...) }` or `class Phantom {}`) is non-instantiable.
- A class declaring only named initializers (`init Self.rgb(...)`) is
  constructible exclusively through those named initializers.
- A concrete `Telos` class that declares instance fields (even if all carry
  body defaults) without any constructor is invalid.
- A stateless `base` or `abstract base` class (such as `Object`, `Value`/`Data`
  roots, or a stateless `abstract base class Shape`) may omit constructors; its
  subclasses require no `super(...)`.
- A stateful `base` or `abstract base` class (or one whose direct parent has an
  initialization lifecycle) MUST declare at least one constructor accessible to
  valid subclasses; otherwise it is rejected as un-subclassable.
- Empty concrete subclasses do not implicitly inherit constructibility from a
  parent; they declare a header or forward the parent's primary constructor
  (e.g., `class KeyError(***super) is Error(***super)`).

Raw allocation is distinct from normal construction and is not an ambient
public loophole around absent constructors or `abstract`. It allocates storage
without evaluating defaults or establishing immutable fields; reads of
uninitialized immutable fields fail with an initialization error.

## Object-owned initialization

An object declaration allocates its canonical instance through a privileged
declaration path and then runs its one-shot `init` block. That initializer uses
the same superclass initialization, field defaults, and definite-initialization
rules as an ordinary class initializer. Parent initialization runs on the
already allocated object and does not allocate a separate parent instance.

The object becomes source-visible only after initialization completes. VM
cardinality and allocation enforcement are detailed in the proposed
[Singleton Objects](../../../work/history/legacy-specs/vm/singleton-objects.md).

## Template Method and `protected` override dispatch

A `base` or `abstract base` class may implement a `final` template method that
calls a `protected` hook on `self` (for example, `Cursor<T>::next` calling
`self.pull()`, `IndexedCursor<S, T>::pull` calling `self.readAt(_source, _index)`,
or `StatefulCursor<S, T>::pull` calling `self.step(_state)`).

When dynamic dispatch selects a concrete subclass override of that hook:

- the override must preserve `protected` visibility and an exact applied
  signature compatible with the superclass declaration;
- the VM drops the declaring superclass's owner generic bindings and resolves
  the subclass's own owner type and conformance environments from the runtime
  receiver (including subclass-local bounds such as `SequentialIter<S>`'s
  `S |= SequentialSource`);
- any method-local generic bindings on a generic override are re-keyed onto
  the override's own generic parameter identities;
- unrelated, sibling, or inverted class pairs fail closed instead of reusing
  superclass call environments.

Internal invariant state belongs in the class body rather than the primary
header so subclasses cannot bypass invariants via `super(...)` and `***super`
does not expose it. Raw fields (`_done`, `_state`) are already private backing
storage with no accessors; private stored properties (`private mut done: Bool = false`)
synthesize private accessors.

## Diagnostic inventory

| Diagnostic | Layer | Trigger |
|---|---|---|
| `modifier.abstract_requires_base` | `telos-ast` | `abstract` on a class declaration without `base` |
| `class.abstract_members_unresolved` | `telos-semantic` | Non-`abstract` class or `object` has unresolved own or inherited bodyless requirements (post-provider staging) |
| `class.cannot_reabstract_concrete_member` | `telos-semantic` | `abstract base` subclass declares a bodyless member matching a concrete inherited member |
| `class.abstract_instantiation` | `telos-semantic` | Direct construction of an `abstract base` class |
| `class.abstract_constructor_visibility` | `telos-ast` / `telos-semantic` | Unannotated (`Public`) or `private` constructor on an `abstract base` class |
| `class.stateful_without_constructor` | `telos-semantic` | Concrete `Telos` class with instance fields (even if all defaulted) and zero constructors |
| `class.base_unsubclassable_constructors` | `telos-semantic` | Stateful `base` / `abstract base` class (or one whose parent requires init) with no subclass-accessible constructor |
| `visibility.protected_requires_base` | `telos-ast` / `telos-semantic` | `protected` constructor or member on a non-`base` class |
| `class.header_conflicts_with_init` | `telos-ast` / `telos-semantic` | Explicit `init Self(...)` or `deriving Init` on a class with a primary header |
| `class.header_let_modifier_invalid` | `telos-ast` | `mut`, `via`, or visibility modifier on a `let` non-stored header parameter |
| `class.super_forward_mismatch` | `telos-semantic` | Parity violation between child `*super`/`**super`/`***super` and parent `is Super(...)`, lane collision, or both `*super` and `**super` in one header |
| `class.super_forward_requires_primary` | `telos-semantic` | `*super`/`**super`/`***super` used when direct parent has no unique primary constructor or with `is Parent.named(...)` |
| `class.header_super_required` | `telos-semantic` | Primary-header subclass omits `(...)` on `is Parent` when `Parent` has an init lifecycle, or writes `(...)` when `Parent` is constructorless |
| `class.header_self_before_super` | `telos-semantic` | Reference to `self` or body field in header defaults or `is Parent(...)` arguments |

## Explicit preclusions

1. No implicit zero-argument constructors on body-only classes
   (`ConstructorOrigin::DefaultOnly` is retired for ordinary `Telos` classes).
2. No `abstract` without `base`, no member-level `abstract`, no implicitly
   abstract concrete classes, and no re-abstracting inherited concrete methods.
3. No equating `abstract` with zero-storage layout in the `Object` stratum;
   zero-storage guarantees remain scoped to the `Value`/`Data` stratum and
   traits.
4. No `*super`/`**super`/`***super` targeting `init Self(...)`-only or
   named-only parents, no mixing a primary header with body `init Self(...)`
   overloads, and no within-lane splicing or subtraction.
5. No `*_`/`**_`/`***_` forwarding and no bare `...` parent-side forwarding
   (preserving discarded-rest, `_` default selection, and `Expr::Ellipsis`).
6. No reading `self` in header defaults or `is Parent(...)` (Rule B), no body
   `init { ... }` blocks, and no `self(...)` constructor-to-constructor
   delegation in this revision.

## Implementation status

- Primary class headers (`ConstructorOrigin::PrimaryHeader`), `let` header
  parameters, symmetric `*super`/`**super`/`***super` forwarding, Rule B
  evaluation, static abstract-instantiation checks, and VM subclass override
  dispatch for `protected` hooks are implemented in the live workspace.
- `telos-semantic/src/session.rs` no longer synthesizes
  `ConstructorOrigin::DefaultOnly`, but the `DefaultOnly` enum variant and
  codec/lowering arms remain in `signature.rs`, `attributes.rs`, and
  `artifact/` pending final cleanup and full Universe/test-corpus migration.
- `class.stateful_without_constructor` and
  `class.base_unsubclassable_constructors` are currently skipped for canonical
  Universe sources (`!canonical_universe_source`) in `session.rs` during that
  migration.
- Runtime `Class::allocate()` (`telos-core/src/primitive/class.rs`) currently
  raises `Error` with kind `abstractClass` (`"cannot instantiate abstract class <name>"`)
  rather than `TypeError`.
