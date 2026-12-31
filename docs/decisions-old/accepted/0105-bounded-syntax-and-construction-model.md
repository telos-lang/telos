# TDR-0105 — Declaration syntax records member placement and construction intent

- Ratified: 2026-11-02
- Status: Accepted
- Supersedes: [TDR-0051](../retired/0051-constructors-are-ordinary-class-side-methods.md) and [TDR-0072](../retired/0072-class-and-constructor-decorator-canon.md)
- Amends:
  - [TDR-0015](./0015-class-side-stored-static-fields.md) for class-side source syntax; its storage model remains in force.
  - [TDR-0076](./0076-transition-1-language-surface-convergence.md) for class-side member placement syntax.
  - [TDR-0104](./0104-object-declarations-singleton-cardinality-is-vm-invariant.md) for member placement and initializer declaration syntax in attached-class bodies; singleton materialization remains unchanged.
- Program: [LANG009](../../implementation/LANG009-bounded-syntax-construction-migration/PROGRAM.md)

## Context

The accepted surface used `@class`, `@constructor`, and `@construct` to encode
member placement, explicit construction, and field-derived construction. That
surface made the parser and downstream consumers reconstruct source intent from
attributes and method names. The source AST also lacked first-class stored
properties, expression-bodied members, and class-side `Self` expressions.

The migration needs one source representation for each semantic fact, while
preserving callable identity, field identity, class-object dispatch, and the
existing allocate-once initialization lifecycle. The user-ratified migration
brief provides the concrete syntax and migration scope.

## Decision

### Member placement

Member heads encode placement directly:

| Declaration | Placement and selector |
| --- | --- |
| `foo(...)`, `foo -> T`, `foo=(_ value)` | instance side |
| `self(...)` | instance-side `call(...)` |
| `Self.foo(...)`, `Self.foo -> T`, `Self.foo=(_ value)` | class side |
| `Self(...)` | class-side `call(...)` |
| `[i]`, `Self[i]` | instance or class-side subscript |
| `_field`, `Self._field` | instance or class-side raw storage |

The AST owns a syntax-side enum and semantic formation maps it to canonical
`DispatchSide`. No consumer scans attributes to determine side. Expression
`Self` denotes the current lexical class object, including its generic
specialization; it is not an ordinary variable named `Self`.

### Initializers

`init Self(...)` declares a primary initializer. `init Self.name(...)` declares
a named initializer. Initializers are class-only declarations with block bodies,
no authored return type, and no expression body. Primary initialization
publishes class-side `call(...)`; named initialization publishes the named
class-side selector. Construction metadata is attached to the same canonical
callable identity used for duplicate detection. An ordinary class-side `call`
with the same selector conflicts with an initializer.

Initializers may declare callable-local generic binders after the primary or
named factory head, with `where` constraints after the parameter list. These
binders belong to the canonical factory callable and follow ordinary generic
callable inference and constraint rules. The paired instance initializer body
uses the factory call's selected substitutions and evidence; it does not create
a second generic owner or selector identity.

The canonical primary factory identity is class-side `call(...)` from the
source-initializer gate onward. This does not migrate existing `Type.new(...)`
or `super.new(...)` source call sites in that gate. During the transition,
bootstrap and generated products may still expose legacy `new(...)` paths; the
construction-selector checkpoint owns normalizing those products, migrating
construction call sites, and removing the `Class.new` compatibility path. Such
temporary paths must resolve through constructor products and must not become a
second source of constructor identity.

The existing constructor initialization product remains the authority for the
factory, paired instance initializer, defaults, and parameter-to-field mapping.
Construction still allocates once and initializes that same object. Parent
initialization remains direct-parent, once-only, and before child initialization.

### Stored properties and mutability

Stored properties are first-class declarations. They may use implicit backing,
an existing raw field, or fused backing storage. A semantic property product
connects the property to one canonical backing `FieldId`, getter `CallableId`,
and optional setter `CallableId`.

`mut` applies only to the declaration it precedes. A mutable property requires
mutable backing. A `via` declaration over existing storage cannot change that
storage's mutability. Fused backing declares storage once. Bare unannotated
stored properties are legal when they have an initializer and take their field
type from that expression: `count = 0` and `Self.count = 0` infer the field
type from `0`. An explicit property type may stand alone or have an initializer,
as in `count: Int` or `count: Int = 0`. An implicitly backed property without
an explicit type must have an initializer, so a bare `count` with neither is
ill-formed. A property that exposes existing storage through `via` uses the
backing field's canonical type. The inference boundary is the initializer
expression; later assignments do not infer or revise a property field type.
Initializer references between inferred properties are resolved through
canonical field dependencies, independent of source order. A cyclic group
remains unknown until an explicit field type breaks the cycle.

Class-side storage remains on the class object's metaclass-instance storage as
specified by TDR-0015. This decision changes its source placement syntax, not
its storage identity or lifetime.

### Derivation and member bodies

`deriving` appears in the class or data declaration header after inheritance
and before constraints/body. It is contextual syntax represented as a
derivation request, not a source attribute. This program implements only the
bounded class `Init` derivation; it does not add general `Eq`, `Hash`, or user
derivation hooks. Data declarations share the header grammar without gaining
explicit class initializers.

`=` is consumed only after the parser establishes declaration category from the
member head and signature. In that context, bare `name = expression` and
`Self.name = expression` are stored properties, while typed properties use
`name: T = expression` or `Self.name: T = expression`. Getters require `-> T`;
methods require typed parameters and `-> T`. Their expression bodies use the
same `= expression` delimiter after the signature. Initializers remain
block-bodied. Setter declarations without an explicit local parameter name bind
the assigned value as `value`.
Index accessors require typed index parameters, and index getters require an
explicit `-> T` result type.

Top-level module functions use `fn` as their category marker but follow the
same explicit public-signature rule: every parameter has a type and every
function or getter-form function declares `-> T`. This also applies to native
and intrinsic declarations, whose bodies are absent. Local closure inference
and the initializer's class-result contract remain separate rules.

### Product punning

`_: name` is restricted to a single identifier and uses the same canonical
label/selector shape as `name: name`. It is supported in call arguments, tuple
values, and structural tuple patterns. Record puns use `{ name, age }` for
values and patterns, and nominal construction uses `Type { name, age }`.
Labels and value references remain distinct semantic roles even when they share
one token.

### Construction selector cutover

After the declaration gate, primary class construction uses ordinary
class-object `call(...)`: `Type(...)`. `Type.new(...)` is migrated when it
denotes construction. An explicit user-defined `new` remains an ordinary
selector with no construction privilege. Primary factory identity uses
class-side `call(...)`; no universal source-visible `Class.new` constructor is
retained. Until the construction-selector checkpoint completes, remaining
legacy-generated primary products and the core `Class.new` path are transitional
compatibility surfaces; they do not change the canonical identity of source
`init Self(...)` declarations. Legacy `.new` call sites are not evidence that
the declaration gate has completed construction-call migration.

Inside an initializer, `super(...)` selects the direct parent's primary
construction product and runs its paired initializer on the current receiver.
`super.name(...)` selects a named parent initializer when that product exists.
These forms do not allocate another object. Ordinary `super.foo(...)` remains
ordinary super dispatch outside the initializer-selection rule.

### Semantic authority

The authority chain is:

```text
source declaration head → AST syntax category → canonical semantic product → lowering
```

Member side comes from syntax, construction comes from initializer/derivation
products, and property storage comes from the property product. Attribute scans,
name-based `new` tests, generated fake source declarations, and consumer-local
`_name` inference are not semantic authorities.

## Alternatives considered

- **Rewrite new syntax into retired attributes.** Rejected because it preserves
  a second semantic source of truth and hides syntax intent from downstream
  consumers.
- **Keep constructors in a separate factory selector namespace.** Rejected
  because an initializer and ordinary class-side call with the same selector
  must collide under canonical callable identity.
- **Keep `new` privileged.** Rejected because constructor classification should
  follow the explicit initializer product, while `new` remains available as an
  ordinary method name.
- **Infer property types from arbitrary constructor writes.** Rejected because
  it would add an open-ended inference system that is not needed for runtime
  storage or this migration.

## Consequences

- TDR-0051 and TDR-0072 are historical and their central surface rulings are
  superseded by this record.
- Parser, semantic analysis, compiler/runtime, formatter, LSP, API presentation,
  specs, and maintained source must migrate together through LANG009's two
  gates.
- Gate A establishes declaration syntax and removes attribute authority while
  any temporary bootstrap selector projection remains isolated.
- Gate B migrates construction selectors and removes every constructor-specific
  check for the spelling `new`.
- Existing identity, visibility, field lifecycle, and class-side storage rules
  remain unless this record explicitly changes their source mapping.
