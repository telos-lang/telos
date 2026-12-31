# Source Declarations, Access Domains, and Implementation Origin

> **Migration scope:** existing semantic contract retained; not a fresh implementation certification. Newer accepted product, callable, type-form, reflection and diagnostic owners take precedence where their contracts overlap.

This document is the authoritative source-language specification for declaration
modifiers, member visibility, implementation origin, and the migration boundary
for legacy implementation namespaces.

## 1. Declaration modifiers

The language reserves these declaration keywords:

```text
native foreign intrinsic private protected module package internal primitive const final abstract sealed export
```

There is no `public` keyword. A declaration without a visibility modifier is
`Public`.

At most one visibility modifier, one `final` modifier, one `const` evaluation
modifier, and one implementation modifier may precede a declaration. The
implementation modifiers are `native`, `foreign`, and `primitive`, and they are
mutually exclusive. `primitive` implies `native`, so `primitive class Number`
needs no `native`; it also marks the declaration as a Universe-only primitive.
`native primitive` is accepted as a redundant spelling, but `native` may only
precede `primitive`. `intrinsic` records compiler ownership independently and
may accompany `native` or `primitive` only where the owning member specification
permits both. The canonical order is visibility, `final`, `const`, `intrinsic`,
then the implementation modifier; for example,
`internal final const intrinsic primitive`. Other orders, including
`native internal`, `native const`, `primitive native`, and `primitive intrinsic`,
are rejected.

`abstract`, `base`, and `sealed` are class-only modifiers, each permitted at
most once. They follow visibility, `final`, `const`, `intrinsic`, and the
implementation modifier, and precede `class`; for example,
`export primitive abstract base class Function is Object {}`. Their order among
themselves does not change their meaning. `base` is contextual: it is a
modifier only in a class declaration prefix and remains available as a name
elsewhere. A class is non-inheritable unless it is declared `base`; both
`sealed` and `abstract` are valid only with `base`. `sealed` limits direct
subclasses to the declaring module; `abstract` prevents direct instances and
permits unresolved abstract member requirements. `protected` on a constructor
or member is valid only on a `base` (or `abstract base`) class. Their semantics
are specified in the [class model](class-model.md).

`final` is a member modifier. It is admitted on methods, getters, setters, and
index accessors in class, trait, and implementation member contexts. A trait
member may be final only when it provides behavior; a bodyless requirement
cannot be final unless it is an explicitly compiler-owned intrinsic. A final
member cannot be replaced by a subclass declaration, an inherent implementation,
or a conformance witness. Visibility does not weaken this restriction. Finality
does not make the containing class final.

`intrinsic` and `native` retain separate meanings. An intrinsic member's
compiler-owned operation may have a native runtime route when its owning
specification admits both. In that form, both compiler lowering and ordinary
runtime dispatch use the same declared member identity, while the runtime
implementation is native. Other implementation-origin rules remain specific
to the declaration category.

`const` on a callable declaration (a module function, a method of `data` or an
enum, or a class-side method) is the static-call contract of
[Static Evaluation §15](../typing/static-evaluation.md): the callable may run in static
evaluation, its body is checked against the static subset at the definition,
and the body is published to dependents. `const native` is legal only in the
canonical Universe project and only for an operation with a registered static
implementation. `const` on a class instance method is
`const.no-static-receiver`. A `const` binding (`const x = e`) is a binding form,
not this modifier ([Bindings and Fields](bindings-and-fields.md)). `primitive`
requires `native`. The normalized products remain orthogonal after parsing.

The modifier slots remain distinct: visibility states access authority, `const` states the
static-call contract, the implementation modifier states provenance, and the declaration
keyword selects the category. A declaration category admits only the implementation kinds
listed by its own grammar. In particular, module functions admit `native` and `intrinsic`
but not `foreign`; see [Module Functions](../callables/functions.md). Module functions do not
admit declaration visibility modifiers. Their external exposure is controlled by the module
export surface. Canonical `Visibility` remains authoritative for declaration categories
that admit visibility, including ordinary behavioral members; canonical module-function
representation as a Method does not make Method visibility syntax legal for source `fn`
declarations.

### Module export modifier

`export` may precede a named top-level function, class, data, trait, type declaration, or
`let`/`const` binding. Attributes, when present, precede `export`:

```telos
export fn parse(_ text: String) -> Result {}
export class Parser {}
export data Signal()
export trait Printable {}
export type UserId = Int
export let answer = 42
export const version = 1
```

Inline declaration exports expose the name declared by that declaration and have no alias
syntax. For a destructuring binding, every name introduced by the pattern is exported. Use
an explicit export declaration when an alias or re-export is needed. Existing `export Name`
and `export ... from path` declarations retain their meaning. Exporting an `impl`, an
expression, or a nested or member declaration is invalid. Inline and explicit exports share
the module's duplicate-name and export-name validation rules.

For `export fn`, the module interface records only the exact selector written by that
declaration. It does not expose overloads that share the function's base name. See
[Module Functions](../callables/functions.md).

`object` is a declaration category, not a modifier. Its accepted design is
recorded in [TDR-0104](../../../decisions/accepted/0104-object-declarations-singleton-cardinality-is-vm-invariant.md);
the detailed [Object Declarations](object-declarations.md) specification. An object
declaration may use the ordinary visibility/access modifiers. It does not
admit `native`, `foreign`, `intrinsic`, or `primitive`; none of these modifiers
grants authority to create its canonical instance. In
`object O for C`, the object and attached-class bindings are distinct
declaration identities that share the declaration's access domain. The hidden
class in `object O` has no separate lexical binding or modifier.

A named object declaration reserves both names atomically before publication:

```text
object O for C
  O -> canonical object binding
  C -> attached class-object binding
```

A collision on either name invalidates the whole declaration; `object Same for Same`
is invalid. Both bindings share the declaration access domain and become readable only
after successful one-shot object initialization. A hidden attached class still has stable
semantic declaration identity even though it introduces no lexical class binding.

### 1.1 Member placement and declaration heads

Behavioral member heads default to the instance side. The explicit `Self.`
receiver marks a class-side declaration:

```telos
foo(_ value: Int) -> Int
foo -> Int
foo=(_ value: Int)

Self.parse(_ text: String) -> Self
Self.cached -> Cache
Self.cached=(_ value: Cache)
```

The syntax is available in class-side-capable class, trait, and implementation
member contexts. It records placement directly and does not lower to an
attribute. Semantic formation maps that syntax side to canonical
`DispatchSide`; callable identity remains owner, side, and selector.

`self(...)` is shorthand for an instance-side `call(...)` declaration.
`Self(...)` is shorthand for a class-side `call(...)` declaration. They use the
ordinary `call` selector and participate in ordinary selector-conflict rules.
`Self` in type position denotes the current nominal self type. In expression
position it denotes the class object for the lexical declaration, including its
current generic specialization.

Raw fields and stored properties use distinct heads:

```telos
_cache: Cache
Self._sharedCache: Cache
count = 0
count: Int
count: Int = 0
Self.sharedCount = 0
Self.sharedCount: Int
Self.sharedCount: Int = 0
```

Field and property storage semantics are owned by
[Bindings and Fields](bindings-and-fields.md). The source declaration head,
not a name prefix or attribute scan in a consumer, determines member side.

Visibility and implementation/phase modifiers precede the member head. `mut`,
when the declaration category admits it, immediately precedes the field or
property it modifies. Noncanonical modifier permutations are rejected.

The parser establishes the declaration category from the member head and its
signature before consuming `=`. A bare `name = expression` or
`Self.name = expression` declares a stored property whose field type is
inferred from that initializer. An explicit property type uses `name: T` or
`Self.name: T`, with an optional initializer such as `name: T = expression`.
An implicitly backed property with no explicit type must have an initializer;
a bare `name` or `Self.name` with neither is invalid. A property that exposes
existing storage through `via` uses that backing field's canonical type. This
inference is limited to initializer evidence; assignments elsewhere do not
infer or revise the property's field type.
Initializer references between inferred properties are resolved through their
canonical field dependencies. A cyclic group of inferred properties remains
unknown until an explicit field type breaks the cycle; source order never
selects a type for the group.

A getter requires an explicit result type, as in `name -> T = expression`.
Methods require typed parameters and an explicit result type before an optional
expression body, as in `move(_ amount: Int) -> Int = amount`. A setter head is
recognized when `name=` is followed by a valid setter parameter form. After
`name -> T`, `=` begins the getter body. Method, getter, and setter bodies may
use `= expression` after their category and signature are established.
Index accessors require typed index parameters; an index getter also requires
an explicit result type.
Initializers remain block-bodied and reject authored result types.

Class declarations follow the order: class modifiers, `class`, name and
generics, optional primary constructor visibility and `(...)` header, optional
`is` superclass (with explicit parent call arguments when the class has a
primary header and the parent has an initialization lifecycle), optional
`where` clause, body `{ ... }` (optional when a primary header is present), and
trailing `deriving` clause (only when no primary header is present). For `data`,
`deriving` precedes the data shape. The only class derivation implemented is
`Init`; it is invalid on `data` and on classes with a primary header.

```telos
native class Buffer {
  mut _storage: Bytes
  module mut cursor: Int
  package mut scratch: ScratchState

  internal native rawCapacity -> Int
  package normalizeIndex(_ index: Int) -> Int { ... }
  at(_ index: Int) -> Byte { ... }
}

primitive abstract base class Number is Value {}

primitive class Int is Number {
  internal primitive rawBits -> Int
}

impl<T: Type> PositionalPack<T> {
  intrinsic type View: PositionalPackView<T>
}
```

`Tuple` (`intrinsic data Tuple<***Es>(***Es)`) is the single public ordered product (proper `Pack` retired per TDR-0111).

`primitive` classifies an irreducible runtime foundation declaration. It is
independent of implementation origin: `native` states where implementation
comes from, while `primitive` classifies the declaration. It is legal only on
native class declarations and native method, getter, setter, or index
declarations in the canonical Universe project. It is not inherited and does
not mark a class's methods automatically. `@primitive` is retired; use the
declaration modifier. The source attribute `@intrinsic` is also retired;
`intrinsic` is the canonical implementation keyword.

The class attributes `@abstract` and `@sealed` are retired. Use the
corresponding `abstract base class` and `sealed base class` declaration
modifiers; both legacy attributes receive migration diagnostics and have no
class semantics.

## 2. Canonical semantic products

Parsing normalizes source into the shared `Visibility` and `ImplementationKind`
categories:

| Source fact | Normalized value |
| --- | --- |
| no visibility modifier, for categories that admit visibility | `Public` |
| `private`, `protected`, `module`, `package`, `internal` | corresponding visibility (`protected` requires `base` on class declarations) |
| no implementation modifier | `Telos` |
| `native`, `foreign`, `intrinsic` | corresponding implementation kind |
| `primitive` | independent primitive classification flag |
| `abstract` | explicit class non-instantiability and abstract-requirement eligibility; requires `base` |
| `base` | permits the class to be used as a superclass |
| `sealed` | same-module restriction for direct subclass declarations; requires `base` |

Names identify declarations. No selector, type name, or field spelling implies
visibility, implementation origin, or runtime privilege.

This normalization is category-sensitive. Module functions do not admit the visibility
slot and do not receive a synthesized `Public` `Visibility` product; their external
availability is determined by module exports.

## 3. Access relation

Accessibility is evaluated from the declaration's owner/provenance and the
actual caller context:

| Visibility | Access rule |
| --- | --- |
| `Public` | any caller |
| `Private` | the declaring owner identity |
| `Protected` | the declaring owner and eligible subclasses |
| `Module` | the exact declaring module |
| `Package` | the exact declaring package |
| `Internal` | the exact declaring project identity |

`internal` is not synonymous with Universe and does not use `is_universe` as
ordinary authorization. Universe provenance remains an independent fact for
bootstrap, primordial identities, and Universe-only metadata legality.

The same relation governs direct, cached, dynamic, reflective, and native
invocation. Native execution inherits the authority of the Telos declaration
it implements; a native implementation does not receive blanket internal
privilege.

## 4. Fields and selectors

Raw fields (`_name`) are private backing storage owned by their declaring class
and synthesize no accessors. Stored properties (`name: T`, `mut name: T = e`,
`private mut name: T = e`) default to `Public` accessor visibility unless an
explicit visibility modifier is written (`private`, `protected` on `base`
classes, `module`, `package`, or `internal`).

Field mutability and initialization are owned by
[Bindings and Fields](bindings-and-fields.md): fields are immutable by default,
`mut` marks mutable storage, and assignment never implicitly declares a field.

Selector identity is the ordinary selector identity produced by the signature,
independent of visibility and implementation origin.

The authored `_$name` implementation-selector namespace is retired. The general
`__name` implementation-field namespace is also retired. Such spellings must
not be normalized into `Internal` or another privileged category. Standardized
protocol identifiers such as `__name__` remain unchanged and retain their
existing protocol semantics.

## 5. Native, foreign, and intrinsic declarations

`native` identifies a declaration whose live implementation is supplied by the
host Telos runtime/VM or native primitive subsystem rather than by a Telos
source body. The host subsystem depends on the declaration category, and the
source/native descriptor must agree on the declaration's identity,
signature/domain, visibility, and owner provenance. It does not itself grant
access, install a primitive, or change a selector.

This provenance is independent of lowering and optimization. A Telos body that forwards
to a native-backed callable remains Telos implementation kind after direct binding,
devirtualization, inlining, or tail-call elimination. Conversely, a bodyless `native`
declaration remains native because the canonical native substrate supplies that callable's
implementation.

`foreign` is a distinct implementation category reserved for the bounded
foreign-declaration scaffold. It is not routed through the native descriptor
surface and does not imply a third-party loader or ABI. Until such a backend is
specified, a foreign declaration is metadata and a declaration boundary, not an
implicit execution mechanism.

`intrinsic` identifies a declaration whose implementation is supplied directly
by canonical compiler or semantic intrinsic semantics for a declaration
category that admits intrinsic implementation.

For intrinsic type members:

```telos
intrinsic type Map<F: Type -> Type>: Type
```

the declaration is bodyless because its semantic evaluator is supplied by the
compiler/semantic type normalizer; it does not execute VM dispatch, create a
runtime method, or enter native-call dispatch. A bodyless trait type requirement
is bodyless because it is a requirement, not because it is intrinsic.

At module scope, a bodyless `intrinsic type Name<...>` declares a
compiler-owned nominal type form without an executable static body. The declaration retains its
identity, generic parameters, result classifier, `where` clause, and source
location. It has no runtime class, instance constructor, or executable body. If
the result classifier is omitted, it defaults to `Type`. An ordinary `type`
declaration still requires an expression or block body; `native type` and
`foreign type` do not acquire this bodyless form.

Expression- or block-bodied `intrinsic type` definitions remain static
definitions and keep their existing body semantics; this rule does not convert
them into nominal type forms.

The top-level `intrinsic type` form is not an alias for `intrinsic data`.
`intrinsic data` remains for declarations with real cases or components.

The existence of `intrinsic` as a lexical modifier does not mean every
declaration category admits intrinsic implementation; target legality is
defined by each owning declaration grammar and compiler rule.

An owning language specification may designate a bodyless intrinsic declaration as a
compiler-owned semantic facade with declaration identity but no executable selector or
runtime callable. The `Object.is` facade is the narrow type-test example. This exception
must be explicit for each such declaration; it does not make arbitrary intrinsic methods
non-dispatching.

`primitive` is declaration classification metadata, independent from the
implementation category and the runtime's native-primitive registration
tables. It is legal only on native class declarations and native method,
getter, setter, or index declarations in the canonical Universe project. It
does not install or link a native implementation and does not change access,
selector identity, lowering, bytecode, representation, or dispatch. It is not
inherited from a class to its members or from a member to an override. The
compiler retains the flag in source declaration and core-surface presentation
records where those products are available; this does not add runtime
reflection for source declarations.

## 6. Built-in metadata attributes

`@primitive` is retired and receives a migration diagnostic directing users to
the `primitive` declaration modifier. It is not an alias and is not expanded as
metadata.

The source attribute `@intrinsic` is retired. It is no longer a builtin
attribute, receives no compiler attribute expansion, and must not be used to
declare implementation kind.

The retired `@native`, `@private`, `@protected`, `@internal`, and `@intrinsic`
forms are not declaration semantics. They must not populate `Visibility` or
`ImplementationKind`, alter lowering, or authorize access. A parser/compiler may
report them as migration diagnostics, but they are otherwise ordinary unknown
attributes or retired syntax.

## 7. Reflection and tooling

Reflection and editor products that expose declaration metadata must consume the
structured products above. They may present:

```text
visibility: public | private | protected | module | package | internal
implementation: telos | native | foreign | intrinsic
primitive: true | false
```

The `public` word is presentation text for the implicit semantic state, not a
source keyword. Syntax tooling highlights the nine declaration keywords,
including `primitive`; it does not highlight `_$` or general
`__field` spellings as active implementation namespaces.
