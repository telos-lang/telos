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

A class may declare its canonical stored state and primary construction shape in a
parenthesized class header:

```telos
class User(
  _ id: UUID,
  mut name: String,
  private mut state: SessionState = New,
)
```

A class header is shorthand over the ordinary class field/property model plus one
canonical `init Self(...)`. It does not give the class structural-value semantics:
instances remain identity-bearing `Object` values, `===` remains allocation
identity, and ordinary class inheritance rules still apply.

Each ordinary header component declares local instance storage and a corresponding
primary-initializer parameter:

- `_ id: UUID` is positional, declares immutable backing field `_id`, and
  synthesizes final getter `id`;
- `name: String` is labeled, declares immutable backing field `_name`, and
  synthesizes final getter `name`;
- `mut name: String` makes the backing field mutable and additionally synthesizes
  final setter `name=(_)`;
- access such as `private`, `module`, `package`, or `internal` applies to
  the synthesized accessor methods, not to whether the primary initializer stores
  the field.

Header property accessors are final faithful storage projections. A class author who
needs overridable behavior declares an explicit behavioral member instead of using a
header storage shorthand.

The same backing-selection shorthand as ordinary stored properties is available:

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

`_secret` remains a labeled primary-initializer input named `secret:` but has no
`secret` getter. `_ _secret: Secret` makes that raw-field input positional.

### Header defaults

A header initializer is an overridable primary-constructor default:

```telos
class Request(
  _ id: UUID = uuid(),
  mut attempts: Int = 0,
)
```

An explicit argument suppresses the corresponding default. A call-site `_` may
explicitly select the declared default; in this primary-constructor context it has
the same omission semantics specified for data construction.

Header defaults initialize their backing fields exactly once through the generated
primary initializer; they are not additional field-default executions.

### Bodyless classes

A class whose complete declaration is represented by its header needs no body:

```telos
class Counter(mut value: Int = 0)
```

A body may still follow when the class declares additional behavior, named
initializers, class-side members, or other legal declarations.

### Header coherence

The class header owns the canonical primary initializer. Therefore an explicit
`init Self(...)` conflicts with a class header. Named initializers such as
`init Self.guest()` remain legal.

A class with a header does not also write `deriving Init`; the header itself is the
canonical derived initialization contract.

Product-shape expansion in a class header is specified by
[Product shape composition](../product/composition.md). Expanded properties are
immutable by default; `mut` remains explicit class-local storage policy.

### Superclass shape forwarding

A subclass header may import and forward the direct superclass primary-initializer
shape using the existing lane expansion operators:

```telos
base class Entity(
  _ id: UUID,
  createdAt: Instant = now(),
)

class User(
  ***super,
  mut name: String,
  private mut state: SessionState = New,
) is Entity
```

`***super` contributes the parent's complete primary-initializer shape to the
child's generated primary initializer but declares no child fields for those
parameters. Explicit forwarded argument expressions are evaluated once by the child
call in ordinary call-site order. Omitted or explicitly default-selected parent
parameters remain omitted when the parent initializer is selected, so the parent
itself evaluates its defaults exactly once under parent authority. The parent
initializer completes before the child's local header defaults and field
initialization.

`*super` and `**super` are the positional-only and labeled-only forms. Any
non-forwarded required parent input must still be satisfied; otherwise the
declaration is invalid.

This forwarding is compile-time constructor-shape composition. It does not bind or
materialize a runtime `Tuple`. A subclass that needs argument transformation, renaming,
or arbitrary parent-initialization computation uses an explicit initializer and
ordinary `super(...)` instead of a class header.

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

`init Self(...)` declares the primary construction path. Its public factory
selector is class-side `call(...)`, so invocation uses ordinary class-object
application:

```telos
Point(10, 20)
```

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

The parent initializer completes before the subclass's own defaults and
remaining body statements. This orders initialization from base to derived,
with each field default run only by its declaring class's initializer.

A class with defaults and no user-authored or derived initializer has a
zero-argument normal construction path when that path does not omit a required
parent initializer or leave a required immutable field uninitialized.

Raw allocation is distinct from normal construction. It allocates storage but
does not evaluate defaults or establish immutable fields. Such an instance is
incomplete; reads of its uninitialized immutable fields fail as described
above.

## Object-owned initialization

An object declaration allocates its canonical instance through a privileged
declaration path and then runs its one-shot `init` block. That initializer uses
the same superclass initialization, field defaults, and definite-initialization
rules as an ordinary class initializer. Parent initialization runs on the
already allocated object and does not allocate a separate parent instance.

The object becomes source-visible only after initialization completes. VM
cardinality and allocation enforcement are detailed in the proposed
[Singleton Objects](../../../work/history/legacy-specs/vm/singleton-objects.md).
