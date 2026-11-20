# Attribute syntax contract

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

This document distinguishes **syntax that already exists on `next`** from
**semantic machinery proposed by this attribute design**. Code examples in the
other files must obey the syntax column here.

## 1. Verified current syntax

The current parser accepts the following forms.

### Attribute attachment

The parser accepts `@name` and `@name(arguments...)`; the argument list is
the ordinary Telos call grammar:

```telos
@name
@name(arguments...)
```

The outer argument list uses the ordinary call-argument Pack grammar,
including labels and normal line breaking:

```telos
@retry(every: 13s, maximum: 5)

@cache(
  capacity: 128,
  expiresAfter: 5m,
)
```

Nullary `@signal` denotes `signal()`.

There is no attribute-specific argument mini-grammar: the parser reuses the
call-argument Pack parser (positional, labeled and expansion items; a
positional item cannot follow a labeled one; trailing comma allowed). The AST
retains the complete Pack (`Attribute::arguments`); `Attribute::args` is only
its positional projection. Compiler-builtin attributes (`@get`, `@set`,
`@data`, `@requires`, `@ensures`, `@invariant`, ...) have positional-only
contracts and reject any labeled or expanded item with
`attr.builtin.positional-only`. See
[construction-and-constants.md](construction-and-constants.md).

### Declaration identifiers

`class`, `data`, `trait` and `impl` declarations consume ordinary
identifiers. Capitalization is not a semantic discriminator. Lowercase
attribute nominal types are therefore syntactically valid:

```telos
data retry(every: Duration, maximum: Int)
data signal()

impl Attribute for retry {}
impl Attribute for signal {}
```

### Trait supertraits

Current syntax uses `|=` for an actual supertrait relation:

```telos
trait OrderedValue |= Eq {
  ...
}
```

This candidate deliberately does **not** make `LayoutDerive`,
`ImplementationDerive`, `DynamicBehavior`, or `RegistrationDerive`
supertraits of `Attribute`. Applying `@x` separately requires the exact
attribute type to conform to `Attribute`; privileged participation requires
additional conformance to the relevant compiler-owned protocol.

### Conformance implementations

Current source supports:

```telos
impl<T> SomeTrait<T> for SomeType<T>
  where T |= OtherTrait
{
  ...
}
```

### Method parameters and calls

A positional parameter is introduced with `_`; a labeled parameter uses the
external label before the local binding:

```telos
method(_ value: Int, using policy: Policy) -> Result
method(1, using: selectedPolicy)
```

This proposal follows that syntax in all protocol APIs.

### Unit

The current ordinary no-result value/type is `Unit`, written at the value
level as `()`. This proposal does not use a separate `Void` type.

### Binding-backed numeric suffix examples

The lexer/parser support binding-backed numeric suffix tokens for
non-`i/j/k` suffixes. The semantic rule is ordinary call sugar:

```text
13s   ≡ s(13)
5m    ≡ m(5)
250ms ≡ ms(250)
```

The suffix identifier uses ordinary lexical/module resolution. Aliases and
shadowing therefore have the same meaning as the equivalent ordinary call;
there is no global suffix registry. Whitespace breaks the suffix form.

The native `i`/`j`/`k` algebraic suffixes remain a distinct language
path and are not rewritten as ordinary binding-backed calls.

Attribute arguments may contain these expressions exactly as any other
ordinary expression:

```telos
@retry(every: 13s, maximum: 5)
@cache(expiresAfter: 5m)
```

When a privileged attribute requires static reduction, the desugared suffix
call must satisfy the ordinary static-call contract.

### Derivation clause position

**ATTR-DERIVING-TRAILING.** `deriving` is a trailing clause after the class/data body. It is the only
derivation position; a `deriving` clause anywhere in the declaration header is
not part of the grammar and is an ordinary parse error.

```telos
data point (
  x: Int,
  y: Int,
) deriving (Eq, Hash)

data direction {
  North
  South
} deriving Enum
```

A single derivation may be written `deriving Init` or `deriving Eq`; two or
more derivations use the parenthesized list form `deriving (Eq, Hash)`.
A generic data declaration keeps `where` before the body and puts `deriving`
after it: `data box<T> where T |= Eq ( ... ) deriving Eq`.

The clause begins on the line that closes the body (`) deriving ...` or
`} deriving ...`); a `deriving` token on a later line is not part of the
declaration. Inside the parentheses ordinary line breaking and a trailing
comma are allowed. Each entry is a static path (`Eq`, `traits.Eq`).

| Input | Diagnostic |
|---|---|
| `deriving Eq, Hash` | `attr.deriving.unparenthesized-list` |
| `deriving (Eq, Eq)` (same written path twice) | `attr.deriving.duplicate` (ATTR-DERIVATION-SET) |
| `deriving Eq deriving Hash` | `attr.deriving.repeated-clause` |

Duplicates that only coincide after name resolution (an alias and its target)
elaborate to the same conformance twice and are rejected by coherence as a
duplicate conformance. Only `Init`, `Enum`, `Eq` and `Hash` are derivable;
another name is `attr.deriving.unknown`, and a known derivation on a
declaration it cannot apply to is `attr.deriving.inapplicable`.

### Sum declarations

Closed runtime sums use `data`, with one variant per declaration entry:

```telos
data httpVerb {
  Get
  Post
  Put
  Delete
}
```

The examples do not use comma-separated enum syntax.

## 2. Data-component attribute placement is a deliberate small extension

Current attribute retention is asymmetric:

- class members/fields/properties retain their attached attributes;
- data declaration headers retain attributes;
- sum cases retain their attributes;
- braced product parsing consumes attributes before a record component but the
  current `parse_record_field` path discards that pending list;
- tuple-shaped data components do not currently parse an attribute prefix.

Rich representation metadata such as `@bits(3)`, `@column("id")`, and
`@jsonName("user_id")` needs a real component attachment point. This proposal
therefore requires one small grammar/AST completion: both tuple-shaped and
record-shaped data components accept the same `attribute*` prefix, and
`DataComponentSyntax` retains those values.

Canonical proposed examples are:

```telos
data packet(
  @bits(3)
  flags: Int,

  @bits(5)
  mode: Int,
)

data user {
  @jsonName("user_id")
  id: UserId

  name: String
}
```

This adds no token or attribute-definition syntax. It makes an already-existing
attribute attachment convention symmetric across data product forms.

The parser retains the prefix in `DataComponentSyntax::attributes`, in source
order, for both product forms. An attribute prefix before a `*`/`**`/`***`
expansion is rejected with `attr.component.expansion-target`: expansions are
not declared components. Record case payload components have no attribute
prefix grammar.

**ATTR-COMPONENT-SYMMETRY.** Tuple and record data products have the same
component-attribute attachment semantics and retain the same typed attribute
values in canonical component metadata.

## 3. Declaration shape and Pack discipline

Accepted dispatch exposes `C::Arguments` as a complete argument-shape
projection, but attribute installation happens on a **source declaration**,
not on one runtime/caller-surface `ArmOf<S>`.

The revised API therefore records a general method declaration as:

```telos
CallableTarget<R, A: CompletePack<Type>, Out>
```

where:

- `R` is the nominal declaration/representation host;
- `A` is the declaration's complete parameter Pack in its own generic
  context;
- `Out` is the declared result;
- the target carries opaque canonical declaration/route identity.

Property/common-arity APIs use compiler-created specialized target types such
as:

```telos
GetterTarget<R, T>
SetterTarget<R, T>
NullaryMethodTarget<R, Out>
UnaryMethodTarget<R, A, Out>
```

This avoids two mistakes at once:

1. comparing an associated `C::Arguments` projection directly with an
   invented/incorrect Pack-level expression merely to recognize a getter or
   setter;
2. treating `ArmOf<S>`, which is evidence relative to a dispatch surface S,
   as the owner of nominal physical layout.

The proposal therefore does **not** use constraints such as:

```telos
// Deliberately not part of this API.
where C::Arguments == Pack<>
```

and it does not invent `GetterArm<S,T>` / `SetterArm<S,T>` marker traits.

Runtime mediation receives the real `S, Site, Arm` only when an actual call is
intercepted.

### Target-view refinement and applicability

One callable declaration may have a general target view and one or more
compiler-derived specialized views:

```text
CallableTarget<R,A,Out>
  ↑
  ├─ GetterTarget<R,T>
  ├─ NullaryMethodTarget<R,Out>
  ├─ UnaryMethodTarget<R,T,Out>
  └─ SetterTarget<R,T>

MutablePropertyTarget<R,T>
  coordinates GetterTarget + SetterTarget + optional StorageTarget
```

The arrows above describe compiler target-view refinement only; they are not
source-level inheritance and do not introduce additional methods.

For each attribute application and privileged protocol phase, the compiler
considers all legal target views and chooses the unique **most-specific**
applicable view. If two applicable views are incomparable, the application is
rejected with `attribute.target-ambiguous`; declaration order is never a
tie-breaker.

This allows a general cross-cutting `@timed` implementation over
`CallableTarget<R,A,Out>` to apply to a getter while a getter-specific
`@computed` implementation receives `GetterTarget<R,T>`.

## 4. Declaration-only members: syntax exists, provider semantics are new

The parser already represents a signature with no executable body as a
declaration-only member:

```telos
databaseUrl -> String
```

For an ordinary concrete class, current compilation normally rejects such a
member with `class.declaration_requires_implementation` unless another
existing implementation kind makes the declaration executable.

Implementation-providing attributes intentionally extend this semantic point.

When a declaration-only member carries an attribute with one applicable
`ImplementationDerive` provider:

1. signature formation creates the canonical callable/arm exactly as it does
   for the declaration;
2. ordinary missing-body rejection is deferred for that callable;
3. the compiler creates a `PendingCallableTarget` or specialized pending
   target;
4. exactly one applicable provider must supply the body in the same declaration
   transaction;
5. the supplied body is checked against the declared argument/result contract, access rules, and ordinary runtime-error semantics;
6. if no provider succeeds, the ordinary missing-implementation diagnostic is
   emitted.

This is a **semantic extension**. It requires no new parser syntax.

Trait/protocol requirements are not pending implementation targets under this
rule; they keep their existing abstract-requirement semantics.

## 5. Existing `Attribute` marker versus new attribute resolution

The `next` Universe already contains:

```telos
export trait Attribute {}
```

The parser stores an attribute application as a name plus its complete
call-argument Pack, and the implementation still has compiler-known
attribute expansion paths.

Current compilation already has user-attribute retention/attachment paths. The
candidate adds a typed privileged elaboration step rather than replacing that
runtime metadata mechanism:

```text
@foo(args...)
  ↓
resolve + type-check the attribute construction
  ↓
prove result type |= Attribute
  ↓
discover applicable privileged attribute protocol conformances
  ↓
if a privileged/static consumer exists:
    statically materialize the required configuration
    execute that exact compiler-owned protocol
  else:
    retain ordinary passive/runtime attribute behavior
```

Language-reserved/compiler attributes may continue to have dedicated lowering
where their owning specification requires it. User-defined attribute lookup
must not impersonate a reserved compiler attribute.

## 6. New compiler APIs, current declaration syntax

Types such as `LayoutContext`, `CallableTarget`,
`ImplementationInvocation`, and `DynamicContext` do not exist as current
Universe APIs. They are **new intrinsic capabilities proposed here**.

Their declarations intentionally use existing Telos declaration syntax:

- `intrinsic trait`
- `intrinsic data ... internal(...)`
- `native primitive class`
- ordinary generics/where clauses
- ordinary trait `impl`

Thus the proposal adds semantics and Universe/compiler roots, not a separate
metaprogramming grammar.

## 7. No source-level `const derive`

`LayoutDerive.deriveLayout`, `ImplementationDerive.deriveImplementation`,
`DynamicBehavior.bind`, and `RegistrationDerive.register` use ordinary
method syntax.

They are not declared `const`. The compiler invokes those exact protocol
requirements in a restricted declaration-elaboration evaluator. This avoids
inventing general const-trait requirements and keeps the special staging tied
to exact compiler-owned protocol identity.

## 8. Implementation requirements

Adoption requires at least these compiler changes:

| Area | Required change |
|---|---|
| parser/AST | **landed:** ordinary call-argument Pack parsing for outer attribute applications, including labels/line breaking; component attributes retained symmetrically on tuple/record data components; trailing-only `deriving` |
| semantic attribute resolution | resolve/type-check ordinary `Attribute` constructions; require closed static values only for privileged/static consumers |
| static evaluator | execute privileged protocol requirements deterministically with scoped context capabilities |
| declaration signatures | expose canonical typed target handles after structural formation |
| layout | support hidden class slots and storage-representation requests |
| callable compilation | defer missing-body rejection for a proven pending provider and install validated provided/transformed bodies |
| dispatch | bind frozen declaration-owned mediation into accepted typed interception without an untyped path |
| reflection | expose frozen attribute/provenance metadata, never mutable builders |
| artifacts/incrementality | fingerprint static attribute values, selected evidence and normalized plans |
| tooling | completion/hover/documentation should display the source declaration, provider/transform provenance and applied attribute values |

## 9. Verification rules for this subtree

A source code block presented as user-facing Telos must satisfy these rules:

1. outer attribute arguments use the ordinary Telos call-argument Pack grammar, including labels and normal line breaking;
2. no `Void` spelling;
3. no invented enum keyword;
4. no direct associated-Pack equality used merely to characterize getter/setter/nullary callable shape;
5. no arbitrary bodyless concrete member unless the surrounding text explicitly invokes the new pending-provider rule;
6. no post-publication attribute mutation API;
7. no arbitrary method/conformance creation API;
8. component-level attributes use the symmetric tuple/record data-component placement of §2;
9. `deriving` appears only as the trailing clause.

Compiler-API declarations may be unimplemented, but their source spelling must
use current Telos declaration grammar.
