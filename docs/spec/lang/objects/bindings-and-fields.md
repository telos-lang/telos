# Bindings and Fields

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

**Status:** Normative  
**Semantic ownership:** runtime binding phase and mutability, initialization state,
field declaration and mutability, immutable-field construction lifecycle.

## 1. Binding forms

Telos has three binding forms:

```telos
let x = expression
let mut y = expression
let mut pending: T
const z = staticExpression
```

| Form | Phase | Mutable | Initializer |
| --- | --- | ---: | --- |
| `let` | runtime | no | required |
| `let mut` | runtime | yes | optional |
| `const` | compile time | no | required |

Staticness is declared by `const`; it is never inferred from optimizer knowledge.

## 2. Immutable runtime bindings

A plain `let` binds one runtime value and cannot be reassigned.

```telos
let name = computeName()
name = otherName       // error
```

An immutable `let` without an initializer is invalid.

## 3. Mutable runtime bindings and initialization

`let mut` creates mutable runtime storage.

```telos
let mut count = 0
count += 1
```

The initializer may be omitted:

```telos
let mut result: Result
```

Such a binding begins in the **uninitialized storage state**.

Uninitialized is not a Telos value. In particular:

```telos
let mut result: Result
```

does not mean:

```telos
let mut result: Result | None = None
```

Reading an uninitialized binding traps at runtime.

### 3.1 Local definite-initialization analysis

Local flow state tracks:

```text
Uninitialized
MaybeInitialized
DefinitelyInitialized
```

Assignments transition the binding to `DefinitelyInitialized`. Branch and loop joins
merge initialization state using ordinary control-flow reachability.

At a read:

- `DefinitelyInitialized` — the read is proven safe and requires no runtime
  initialization check;
- `Uninitialized` — the compiler diagnoses a guaranteed invalid read;
- `MaybeInitialized` — the read remains valid to compile but carries a runtime
  initialization check.

When initialization cannot be proven through a closure, module, or other effect
boundary, runtime checking remains the semantic backstop.

The language therefore does not require whole-program definite assignment.

## 4. Compile-time constants

`const` is specified by [Static Evaluation](../typing/static-evaluation.md). A `const` initializer may call static-eligible callables under the `const` contract of Static Evaluation §15; the `const` declaration modifier on callables is specified there and in [Source Declarations §1](source-declarations.md).

A `const` initializer must be statically evaluable, and a closed constant must fully
reduce before runtime lowering. Runtime code consumes/materializes the frozen result;
it does not execute the initializer.

## 5. Fields

Fields must be declared explicitly. Assignment never introduces a field.

Fields are immutable by default:

```telos
class User {
    _name: String
    mut _visits: Int
}
```

`mut` is the only ordinary mutable-field marker.

Raw fields use the `_name` namespace. Stored properties use a separate name
and may expose that storage through generated getter/setter products:

```telos
class Counter {
    mut count = 0
}
```

This declares one mutable backing field conventionally named `_count`, a
getter `count`, and a setter `count=(_)`. The property is one source
declaration; the parser does not synthesize three source members. An
unannotated stored property such as `count = 0` takes its field type from
the initializer expression. An explicit type may stand alone or precede an
initializer, as in `count: Int` or `count: Int = 0`. An implicitly backed
property without an explicit type must have an initializer; a bare `count` with
neither is ill-formed. A property exposing an existing field through `via`
uses that field's canonical type. The initializer is the inference evidence
for an implicit property; later assignments do not infer or revise that type.
This same rule applies to class-side properties such as
`Self.requests = 0` and `Self.requests: Int = 0`.
Inferred properties that reference one another are typed from canonical field
dependencies, independent of declaration order. A cyclic dependency group
remains unknown until an explicit field type breaks the cycle.

An existing raw field may be exposed with `via`:

```telos
mut _count: Int = 0
mut count via _count
```

The property is read/write only when its backing field is mutable. `via` over
existing storage creates no field and cannot change that field's mutability.
Fused `via` declares storage and property exposure together:

```telos
count via _count: Int = 0
mut count via _count: Int = 0
count via mut _count: Int = 0
```

These forms create exactly one backing field. A `mut` before the property
declaration requests writable exposure and requires mutable backing; `mut`
inside fused backing syntax makes the storage mutable without requiring a
setter. An inherent `impl` may refer to existing authorized storage but cannot
introduce implicit or fused storage. Conformance implementations cannot use
`via` to acquire the target's private-field authority.

`mut` applies only to the declaration immediately following it. It never
mutates an already-declared field through a later property declaration.

Class-side stored properties use the same forms with a `Self.` head:

```telos
Self.version: String = "1.0"
mut Self.requests: Int = 0
mut Self.requests via _requests
```

Their backing field remains on the class side (`Self._version` or
`Self._requests`) and is resolved to a class-side `FieldId`; an instance-side
field with the same spelling is a different storage location. An existing
target `via` must resolve on the property's own side. New implicit or fused
backing fields enter that side's layout at the property's declaration position.
An existing-target `via` adds no field and does not change layout order.

For `deriving Init`, a stored property's generated argument label is its
logical property name, independent of the backing field name. For example,
`mut count via _count` contributes the label `count` and maps that argument to
the backing property's canonical `FieldId`.

An omitted setter parameter name binds the assigned value as `value`:

```telos
count=(_) = value
```

The generated binding has no authored source range.

### 5.1 Immutable-field initialization

An immutable field may receive its value during the object's initializer lifecycle.
This is initialization, not mutation.

Semantic analysis must enforce:

- every required immutable field is definitely initialized before the object becomes
  fully usable;
- an initialization write is valid only in the defined initializer lifecycle;
- a field initialized by a declaration default is already initialized;
- an immutable field cannot be reassigned after initialization;
- branch-sensitive initializer paths must establish definite initialization.

No first-write-anywhere or runtime write-once rule is defined.

### 5.2 Mutable fields

A `mut` field may be assigned after construction subject to its declared type and
ordinary access rules.

## 6. Captures and globals

The runtime uninitialized state is preserved when mutable storage is captured or stored
at module scope. Reads that semantic analysis cannot prove initialized remain checked.

Local proof does not imply a requirement for interprocedural or whole-module definite
initialization.

### 6.1 Object declaration bindings

An `object` declaration introduces an immutable module binding for its canonical
instance. The `for C` form also introduces an immutable binding for the attached
class object. Both names are reserved atomically before declaration
materialization, and neither source binding exposes the instance/class pair
until one-shot initialization succeeds. Reads through either binding before
publication remain uninitialized declaration reads. The detailed declaration
and runtime contracts are collected in the proposed [Object Declarations](object-declarations.md)
and [VM Singleton Objects](../../../work/history/legacy-specs/vm/singleton-objects.md)
specifications.

## 7. Invariants

- **BIND-PHASE-SEPARATION** — runtime immutability and compile-time staticness are
  distinct properties.
- **BIND-UNINITIALIZED-NOT-NONE** — uninitialized storage is not `None` or any other
  Telos value.
- **BIND-RUNTIME-BACKSTOP** — every unproven read of possibly uninitialized mutable
  storage remains runtime-safe by trapping rather than surfacing an invented value.
- **FIELD-EXPLICIT** — assignment cannot create object layout.
- **FIELD-CONSTRUCTION-ONLY** — immutable field writes are construction-lifecycle
  initialization only.
