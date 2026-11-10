# Module functions and module behavior

Status: ratified within the future proposal on 2026-11-10. Consolidates the
LANG014 module-function decisions, including TDR-0107, and integrates them with
[selectors.md](selectors.md), [route-sets.md](route-sets.md),
[surfaces.md](surfaces.md), [typed-dispatch.md](typed-dispatch.md),
[families.md](families.md), [methods.md](methods.md),
[reflection.md](reflection.md), [reflection-authority.md](reflection-authority.md),
[reflection-metadata.md](reflection-metadata.md),
[reified-types.md](reified-types.md), [class-tower.md](class-tower.md),
[final-members.md](final-members.md), and
[bottom-intrinsics.md](bottom-intrinsics.md).

This document replaces the older model in which module functions were described
as runtime-receiverless free functions or as a separate function namespace.
A module function is ordinary authored behavior of one canonical module. It
uses the ordinary selector, route-set, Method, surface, authority, reflection,
dispatch-world and artifact models.

The implementation may optimize statically known module operations aggressively.
Those optimizations do not create a second semantic model.

---

# 1. Purpose

A Telos module is both:

1. a namespace whose declarations, bindings, constants and child modules may be
   imported or exported; and
2. an identity-bearing runtime object whose behavior can be sent to, reflected,
   cached, imported as capability, and reconstructed from an artifact.

Module functions connect those two roles.

For:

```telos
fn parse(_ source: String) -> Node {
  ...
}
```

the declaration is not a free-function value stored in an ordinary module
binding. It contributes authored behavior to the current module under the exact
selector:

```text
#parse(_)
```

If several legal function declarations contribute arms to the same selector,
they form the selector's ordinary route set:

```telos
fn parse(_ source: String) -> Node {
  ...
}

fn parse(_ source: Bytes) -> Node {
  ...
}
```

Conceptually:

```text
module M
  #parse(_)
    (String) -> Node
    (Bytes)  -> Node
```

Selection among those arms uses the same route-set kernel as any other
multi-arm behavior.

There is no separate module-function dispatcher, free-function ABI,
function-family object model, generic inference engine, or reflection hierarchy.

---

# 2. Terms

| Term | Meaning |
|---|---|
| canonical module | the unique semantic module identity denoted by one module definition |
| module object | the live identity-bearing `Module` or `Package` object for a canonical module |
| module behavior | the selector-keyed behavior contributed by that module |
| module behavior entry | one exact selector entry in a module's behavior surface |
| module function arm | one authored function declaration contributing a typed arm to an entry |
| module route set | all admitted arms for one module-function selector in one module |
| canonical provider | the module that owns the underlying behavior being invoked |
| public route | an exported exact or rest-capable route through which another module may acquire behavior |
| exposed selector | the selector under which a route is visible to the importing/calling module |
| canonical selector | the selector of the underlying provider behavior before alias/re-export rekeying |
| module projection | compiler/runtime-generated behavior that projects a binding, constant, declaration or child module |
| module behavior type | the source-unnameable exact runtime type associated one-to-one with a canonical module object |

A public alias or re-export may change the exposed selector. It does not change
the canonical provider or manufacture new authored arms.

---

# 3. One behavioral model

- **MODFN-ONE-BEHAVIOR.** A module has one canonical behavior authority.
  Internal module behavior and public exported behavior are different
  authority projections of that same semantic behavior, not independent
  namespaces.

- **MODFN-ORDINARY-BEHAVIOR.** Module functions participate in the ordinary
  behavioral model. Their selectors, route sets, arm selection, Methods,
  families, reflection and dispatch follow the same rules as other routed
  behavior except where this document states a module-specific rule.

- **MODFN-NO-FREE-FUNCTION-SYSTEM.** The language has no second semantic
  identity or runtime ABI for module functions. An implementation must not
  require a parallel `FunctionId`, free-function dispatch table or
  module-function-specific generic inference system.

- **MODFN-PUBLIC-PROJECTION.** Exported behavior is an authorized projection
  of canonical module behavior. Import, alias and re-export metadata may
  rekey or attenuate access, but do not become a second behavior owner.

Conceptually:

```text
source module
    │
    ├── declarations
    ├── bindings
    ├── static constants
    ├── child exposures
    └── function arms
             │
             ▼
      canonical module behavior
             │
        ┌────┴────┐
        │         │
     internal   exported
      viewer    projection
        │         │
        └────┬────┘
             ▼
      ordinary selector/route semantics
```

---

# 4. Module behavior contributions

A module may contribute behavior through source declarations and compiler-owned
projections.

The canonical contribution classes are:

```text
authored function arm
declaration Getter
runtime binding Getter
mutable runtime binding Setter
static constant Getter
child module Getter
```

Other specifications may add a contribution kind only by defining its exact
selector, authority, reflection and execution semantics.

- **MODFN-CONTRIBUTION-SELECTOR.** Every contribution that becomes behavior is
  keyed by an exact `Selector`, or by a symbolic rest-capable declaration route
  that resolves to exact selectors under `selectors.md`.

- **MODFN-CHILD-LINKED.** A child-module source exposure does not acquire its
  final Getter target identity until linking has supplied the canonical child
  module identity.

- **MODFN-CONTRIBUTION-ONE-CLASSIFIER.** Source classification of module
  contributions is semantic. Internal behavior construction and public
  interface extraction must consume equivalent classified contributions;
  they must not independently infer different selector meanings from the same
  source.

The concrete compiler data structure used to represent that classification is
not language semantics.

---

# 5. Module function declarations

A top-level `fn` declaration is a module function unless another declaration
context gives it a different owner.

Module functions use the ordinary function parameter, generic, return,
attribute, effect, `const`, `native` and `intrinsic` syntax. The differences
are ownership, receiver context and module-route integration.

Examples:

```telos
fn size(_ text: String) -> Int {
  text.count
}

fn version -> Int {
  7
}

fn identity<T: Type>(_ value: T) -> T {
  value
}

fn log(_ first: Any, *rest: Any) -> Unit {
  ...
}
```

- **MODFN-DECL-OWNER.** Every module function arm is owned by exactly one
  canonical module.

- **MODFN-DECL-SELECTOR.** Its public call shape is an ordinary exact
  `Selector`; rest-capable declarations use the ordinary `DispatchRoute`
  model.

- **MODFN-DECL-ARM.** A function declaration contributes one typed arm to the
  entry selected by its selector/declaration route.

- **MODFN-NO-SOURCE-RECEIVER-PARAM.** The hidden module receiver is not a
  declared parameter, selector slot, generic argument, pack element or
  reflective argument.

- **MODFN-GENERICS.** Generic module function arms use the same generic
  inference, bound evidence, reified type arguments and runtime call
  environment as generic behavior elsewhere.

- **MODFN-REST.** Rest-capable module functions remain symbolic declarations
  and follow `selectors.md` and `route-sets.md`; they are never expanded into
  an unbounded set of exact selectors.

---

# 6. Selector identity and route sets

Module functions adopt TELOS-NEXT route sets.

The operation identity is the selector entry. A concrete implementation is an
arm of that entry.

```text
module M
  selector #f(_)
    arm A
    arm B
```

- **MODFN-ENTRY-IDENTITY.** A module behavior entry is identified by
  `(canonical module, selector)` for an exact entry.

- **MODFN-ARM-IDENTITY.** An authored arm has canonical identity within its
  provider module and selector independent of import aliases, re-exports,
  source binder spelling and source declaration order. The implementation
  representation may use a declaration identity plus canonical arm
  signature; this document does not prescribe a Rust-level identity layout.

- **MODFN-ARM-NOT-SELECTOR.** An arm is not another selector. Parameter types
  distinguish legal route-set arms, not selector keys.

- **MODFN-MULTIARM.** Module Methods, explicit Setters and subscripts may be
  multi-arm exactly where `ROUTE-KINDS` permits. Getter-like projections remain
  one-arm entries.

- **MODFN-ROUTE-ADMISSION.** A multi-arm module entry must satisfy all ordinary
  route-set admission, coherence, monotonicity, ambiguity, relation-budget and
  link/load rules before it is published.

For example, this is one legal entry when the route set is admitted:

```telos
fn render(_ value: Html) -> String {
  ...
}

fn render(_ value: Markdown) -> String {
  ...
}
```

Both declarations contribute to `#render(_)`. They do not collide merely
because the selector is equal.

---

# 7. Collisions and duplicates

The old rule "every duplicate exact selector is a module collision" is replaced
by member-kind-aware route formation.

- **MODFN-COLLISION-KIND.** When a selector kind admits route sets, multiple
  declarations of that selector contribute arms and are checked under
  `route-sets.md`.

- **MODFN-COLLISION-DUP-ARM.** Two authored declarations of the same canonical
  arm pack in one module are a duplicate-arm error.

- **MODFN-COLLISION-SINGLE.** A second contribution to a selector kind that
  does not admit multiple arms is a selector collision.

- **MODFN-COLLISION-BASE-NOT-IDENTITY.** Sharing only a base name never causes
  a collision. Exact selector identity governs.

Legal:

```telos
fn version -> Int { 1 }
fn version() -> Int { 2 }
```

because `#version` and `#version()` are distinct.

Legal:

```telos
class Parser {}

fn Parser=(_ config: Config) -> Unit {
  ...
}
```

because the declaration Getter and Setter have different selectors.

Illegal:

```telos
class Parser {}

fn Parser -> Type {
  ...
}
```

because both attempt to supply the single-arm Getter `#Parser`.

- **MODFN-COLLISION-ROUTE-DIAGNOSTIC.** A multi-arm well-formedness failure is
  diagnosed as a route-set failure, not as a selector collision merely because
  the selector is shared.

---

# 8. Canonical module receiver

A module function is source-self-less, not runtime-receiverless.

Every executing module function arm has a hidden receiver:

```text
canonical provider Module object
```

- **MODFN-HIDDEN-RECEIVER.** The receiver of an authored module function is the
  canonical live module object of the arm's provider.

- **MODFN-MODULE-EXPR.** Inside module top-level executable code and inside
  module function bodies, the expression `module` denotes the canonical current
  module object.

- **MODFN-MODULE-EXACT.** The static denotation of `module` retains the exact
  canonical module identity until explicitly widened.

- **MODFN-NO-SELF.** `self`, `Self` and `super` are unavailable in module
  function source. The existence of a hidden runtime receiver does not give the
  source class-method receiver semantics.

- **MODFN-NESTED-NO-SELF.** A closure lexically nested inside a module function
  does not acquire class `self`, `Self` or `super` merely because its enclosing
  activation has a hidden module receiver.

- **MODFN-NESTED-MODULE.** Lexically nested executable scopes preserve the
  current module context unless another construct explicitly establishes a new
  module context. `module` therefore continues to denote the same canonical
  module in a nested closure.

Example:

```telos
fn ownerReader() -> () -> Module {
  {
    module
  }
}
```

The returned closure observes the declaring module. It does not acquire class
`self`.

Implementations may place the hidden receiver in an ordinary Method receiver
slot. Slot numbering is not language semantics.

---

# 9. Canonical provider under alias and re-export

Aliases and re-exports expose existing behavior. They do not re-author it.

Suppose:

```telos
// provider
export fn owner() -> Module {
  module
}
```

and another module re-exports it under another selector.

- **MODFN-ALIAS-NO-NEW-ARM.** Rekeying a module route does not manufacture a
  new authored arm, new body, new canonical provider or new source declaration
  origin.

- **MODFN-ALIAS-PROVIDER.** Invoking an alias or re-export executes the original
  arm with the original provider module as hidden receiver.

- **MODFN-ALIAS-ENTRY.** The exposed module has its own public selector entry
  whose routes reference the canonical provider entry/arms.

- **MODFN-ALIAS-SELECTOR.** Reflection distinguishes the exposed call selector
  from the canonical declaration route. A typed Method acquired through an
  alias may report the exposed exact selector while retaining the original
  declaration route and origin.

- **MODFN-ALIAS-FRAME-ORIGIN.** Source-declaration frame metadata used by
  declaration-origin diagnostics and intrinsics is derived from the canonical
  arm, not from a fictitious source declaration in the re-exporting module.

Consequently an implementation of `owner()` returns the provider module even
when reached through a facade module.

---

# 10. Module lexical authority

A module function body executes with the lexical authority of its declaring
module.

```telos
fn secret() -> Int {
  42
}

export fn publicValue() -> Int {
  secret()
}
```

The call to `secret()` is valid inside the module even though `secret()` is not
publicly exported.

- **MODFN-BODY-AUTHORITY.** Authored module-function bodies are checked and
  executed with their declaring module as lexical viewer/authority.

- **MODFN-PUBLIC-NOT-INTERNAL.** Public export authority is not required for
  calls originating inside the same declaring module.

- **MODFN-HOLDER-NOT-AUTHORITY.** The presence of an internal Method on a
  runtime module behavior holder is not permission for an external caller to
  acquire or invoke it.

- **MODFN-AUTH-CAPTURE.** First-class families/Methods legitimately acquired
  under stronger authority obey the general captured-authority rules in
  `families.md` and `reflection-authority.md`.

- **MODFN-NO-CACHE-ESCALATION.** A method or surface cache populated under
  owner authority cannot make private module behavior visible to a weaker
  viewer.

---

# 11. Module surfaces

The `surfaces.md` row:

```text
module | its export table | closed
```

is replaced by the following model.

An exact module value has a viewer-relative closed module behavior surface in
addition to the ordinary inherited `Module`/`Package` behavior that applies to
the object.

- **MODFN-SURFACE-EXACT.** The exact module behavior type has a finite closed
  module-specific extension surface. Rest-capable clauses remain symbolic as
  elsewhere.

- **MODFN-SURFACE-OWNER.** Viewed from the declaring module with its lexical
  authority, the module-specific surface contains its accessible internal and
  exported entries.

- **MODFN-SURFACE-PUBLIC.** Viewed from `Public` or from a module without
  additional authority, the module-specific surface contains only exported
  entries visible to that viewer.

- **MODFN-SURFACE-ONE-AUTHORITY.** Owner and public views project the same
  canonical behavior entries. Public behavior is not built from a second
  name-keyed table.

- **MODFN-SURFACE-BASE.** The module object also retains the ordinary base
  behavior supplied by `Any`, `Object`, `Module` and, where applicable,
  `Package`. Final/sacred member restrictions and ordinary holder precedence
  apply.

- **MODFN-SURFACE-AGREE.** For the same exact module, viewer and dispatch world,
  static module-surface reasoning and runtime surface reflection agree under
  `SURF-REIFIED-AGREES`.

Conceptually:

```text
Exact module M, viewed from M:
    inherited Module/Package behavior
    + M internal module behavior

Exact module M, viewed publicly:
    inherited public Module/Package behavior
    + M exported module behavior
```

A broad `Module` type does not promise arbitrary module-specific extension
entries.

---

# 12. Exact module denotation and broad `Module`

A statically known module import, current `module` expression or immutable alias
may retain exact module identity.

```telos
import .math as math

math.sqrt(x)

let m = math
m.sqrt(x)
```

The compiler may preserve the same exact module denotation for `m`.

By contrast:

```telos
let m: Module = chooseModule()
m.sqrt(x)
```

cannot statically assume a `#sqrt(_)` entry merely because some possible module
has it.

- **MODFN-EXACT-DENOTATION.** An exact module denotation carries canonical
  `ModuleIdentity` and its viewer-relative exact surface.

- **MODFN-WIDEN.** Widening an exact module denotation to broad `Module` or
  `Package` discards static proof of module-specific entries not guaranteed by
  that broad type.

- **MODFN-DYNAMIC-BROAD.** A broad or `Dynamic` module value may still answer a
  module-specific selector at runtime through ordinary dynamic dispatch.

- **MODFN-ALIAS-DENOTATION.** An immutable local alias of a statically exact
  module may preserve its exact denotation. Mutable storage or an explicit
  widening follows ordinary type-flow rules.

---

# 13. Reified exact module behavior type

Every canonical live module object has one exact runtime behavior type.

Conceptually:

```text
Module⟨m⟩ <: Module
Module⟨p⟩ <: Package <: Module
```

The generated behavior type is source-unnameable. It exists so ordinary
runtime class identity, Method lookup, reflection and inline caching can model
module behavior without a second dispatch path.

`reified-types.md` gains:

```telos
intrinsic data TypeDescriptor {
  // Existing cases stand.

  /// Exact, source-unnameable behavior type of one canonical live module.
  /// `identity` is the semantic module identity, not object allocation identity.
  ModuleInstance(_ identity: ModuleIdentity)
}
```

- **MODFN-REIFY-EXACT.** `TypeDescriptor.of(m)` for a live module object returns
  the exact `ModuleInstance(m.identity)` descriptor.

- **MODFN-REIFY-SUBTYPE.** `ModuleInstance(id) <: Module`. If `id` identifies a
  package module, it is also a subtype of `Package`.

- **MODFN-REIFY-IDENTITY.** Two module-instance descriptors are equal exactly
  when they denote the same canonical `ModuleIdentity`.

- **MODFN-REIFY-NO-SOURCE-SYNTAX.** There is no general source type spelling
  that manufactures an arbitrary `ModuleInstance` type.

- **MODFN-REIFY-SURFACE.** `surface(viewedFrom:)` for a module-instance
  descriptor evaluates the viewer-relative module surface described above in
  the relevant dispatch world.

- **MODFN-REIFY-PORTABLE.** A portable artifact may encode a module-instance
  identity only through the portable canonical module identity defined by the
  module/artifact system, never through a process-local object or class ID.

The runtime may represent this exact behavior type with a generated class
object. The class allocation scheme is not part of the type's semantic
identity.

---

# 14. Runtime behavior holder

The live module object has one runtime behavior holder corresponding to its
exact module-instance type.

- **MODFN-HOLDER-ONE.** Each canonical materialized module has one stable
  generated behavior-holder identity. Dispatch-world publication may replace
  effective behavior tables but does not change that semantic holder/type
  identity.

- **MODFN-HOLDER-MODULE.** An ordinary module holder is a behavioral subclass
  of `Module`.

- **MODFN-HOLDER-PACKAGE.** A package module holder is a behavioral subclass
  of `Package`.

- **MODFN-HOLDER-SOURCE-UNNAMEABLE.** The generated holder is not a source
  declaration and is not registered as a nominal user class.

- **MODFN-HOLDER-CLASS.** `module.class` returns the generated behavior class
  associated with that module object's exact behavior type.

- **MODFN-HOLDER-PARALLEL.** Its metaclass/class relations obey the ordinary
  runtime class model and the class-tower laws.

- **MODFN-HOLDER-NO-NEW-SEMANTICS.** The holder is the runtime carrier of
  canonical module behavior. It does not define a behavior namespace separate
  from semantic module routes.

An implementation may rebuild backing tables or runtime structures when
publishing a new compatible dispatch world, but the semantic generated holder
identity exposed by `module.class` remains the same canonical module behavior
type. Observable effective behavior follows dispatch-world rules, not pointer
stability of an internal table object.

---

# 15. Unqualified calls inside the current module

An unqualified call in module code first follows ordinary lexical resolution.

When no lexical value or declaration with higher precedence captures the form,
the checker may resolve the call to current-module behavior.

- **MODFN-LOCAL-LEXICAL-FIRST.** Existing lexical binding precedence remains in
  force. Module behavior does not silently replace a closer lexical value.

- **MODFN-LOCAL-EXACT.** A current-module call resolves by exact selector
  shape, then by the module's route-set rules.

- **MODFN-LOCAL-INTERNAL.** The declaring module may resolve its own
  non-exported behavior under owner authority.

- **MODFN-LOCAL-NO-VALUE.** Resolving a module function call does not imply
  reading a first-class function value from a global binding.

Example:

```telos
fn helper(_ x: Int) -> Int {
  x + 1
}

export fn compute(_ x: Int) -> Int {
  helper(x)
}
```

`helper(x)` is a current-module Method send in semantic terms, not a global
closure lookup.

---

# 16. Qualified module sends

For an exact module value:

```telos
math.sqrt(x)
```

the call selector is derived from the call syntax exactly as for any other
send.

- **MODFN-QUALIFIED-SELECTOR.** `m.f(args)` requests the Method selector
  determined by the argument shape. It does not first read Getter `#f`.

- **MODFN-QUALIFIED-GETTER.** `m.f` requests Getter `#f`.

- **MODFN-QUALIFIED-SETTER.** `m.f = value` requests Setter `#f=(_)`, subject to
  the selector model's assigned-value rules.

- **MODFN-QUALIFIED-SUBSCRIPT.** Module subscript operations, where declared,
  use the ordinary subscript selectors.

- **MODFN-QUALIFIED-OPERATOR.** Module operator functions, where syntax admits
  such declarations, use the ordinary operator selector spellings. They do not
  acquire a separate import/export identity.

A statically exact module value may be checked against its known surface.
A broad or `Dynamic` module value follows ordinary runtime dispatch.

---

# 17. Getter versus callable value

Getter access and Method activation never collapse merely because the Getter's
result is callable.

Suppose:

```telos
export let callback = makeCallback()
```

Then:

```telos
api.callback(x)
```

requests `#callback(_)`. It does not mean "read `#callback`, then call the
result."

To perform Getter-then-call explicitly:

```telos
(api.callback)(x)
```

- **MODFN-NO-IMPLICIT-GET-CALL.** Method syntax never inserts an implicit
  Getter read to obtain a callable.

- **MODFN-CALLABLE-GETTER-EXPLICIT.** Calling a callable value stored behind a
  Getter requires ordinary explicit value evaluation.

This rule applies equally to imported, aliased and reflected module behavior.

---

# 18. Imports as capabilities

Selector-aware module-function imports acquire behavior authority, not an
ordinary value binding containing a closure.

For example:

```telos
from math import sqrt(_)

sqrt(9)
```

denotes the provider's exported `#sqrt(_)` behavior entry.

- **MODFN-IMPORT-ENTRY.** Importing a function selector imports the provider's
  exported entry/set for that selector, not whichever arm happens to cover the
  current use.

- **MODFN-IMPORT-PROVIDER.** Imported behavior retains its canonical provider
  module.

- **MODFN-IMPORT-NO-MERGE.** Two imports from different provider modules never
  merge their route sets merely because their exposed selectors are equal.

Thus:

```telos
from a import parse(_)
from b import parse(_)
```

is a name/capability conflict unless the source explicitly disambiguates the
two imports. It does not construct one combined route set.

- **MODFN-IMPORT-EXACT-CAPABILITY.** A statically known imported route may be
  represented as exact provider + route authority. Invocation does not require
  materializing a `Family`, `BoundMethod`, closure or ordinary linked value.

- **MODFN-IMPORT-REST.** An import form that denotes a rest-capable route or
  selector pattern retains that symbolic route authority. An exact invocation
  still resolves to an exact call selector before arm selection.

- **MODFN-IMPORT-VALUE-DISTINCT.** Existing import forms that explicitly import
  a live value remain value imports. Importing a behavioral selector does not
  silently become a value import, and importing a value does not manufacture
  Method authority.

Import syntax remains governed by the module/import grammar; this document owns
the behavioral meaning after that syntax denotes a selector route.

---

# 19. Exports

Export publication authorizes other modules to observe/acquire selected module
behavior.

- **MODFN-EXPORT-ENTRY.** Export visibility applies to a selector entry, not to
  an arbitrary subset of its arms.

- **MODFN-EXPORT-ACCESS-UNIFORM.** All arms of one module route set have one
  export/access status, consistent with `ROUTE-ACCESS-UNIFORM`.

It is invalid to export only one arm of a `#parse(_)` set while keeping another
arm of that same selector non-exported. The semantic rule is uniformity of the
entry; source access-modifier spelling is owned by the declaration grammar.

- **MODFN-EXPORT-NO-MATERIALIZE.** Exporting behavior does not materialize a
  callable wrapper or eagerly evaluate a static constant.

- **MODFN-EXPORT-SIGNATURE.** Public route metadata carries enough semantic
  signature information to type-check consumers without reopening provider
  source.

- **MODFN-EXPORT-CANONICAL.** The public route identifies its canonical
  provider and underlying entry/arms even when the exposed selector is an
  alias.

- **MODFN-EXPORT-ADMITTED.** A public multi-arm entry is published only after
  the represented route set passes the ordinary route admission rules.

---

# 20. Aliases and re-exports

A public alias rekeys an existing route.

Conceptually:

```text
provider #parse(_)
        │
        └── exported as facade #decode(_)
```

The exposed entry has the same arm semantics, rekeyed to the exposed selector.

- **MODFN-REEXPORT-REKEY.** Alias/re-export changes the exposed selector while
  preserving the canonical provider and source declaration origins.

- **MODFN-REEXPORT-SET.** Rekeying a multi-arm entry rekeys the whole route set.
  It does not select or copy one arm.

- **MODFN-REEXPORT-NO-MERGE.** A facade does not merge route sets from distinct
  providers into one selector unless another future language feature
  explicitly defines such composition.

- **MODFN-REEXPORT-AUTHORITY.** The re-exporting module must possess authority
  to export the referenced provider route.

- **MODFN-REEXPORT-REFLECTION.** Reflection may expose both the public selector
  and canonical provider/origin. It must not misreport an alias as a source
  function declared by the facade.

---

# 21. Route-set invocation

Once selector resolution yields a module-function entry, arm selection is
ordinary route-set selection.

- **MODFN-ROUTE-RUNTIME.** Reified runtime argument types select the least
  admitting arm under `ROUTE-RUNTIME-SELECT`.

- **MODFN-ROUTE-STATIC-NO-CHANGE.** Static types, annotations, imports and
  aliases may prove or optimize a call but do not change which arm would run
  for the same runtime values and dispatch world.

- **MODFN-ROUTE-RESULT.** Static typing of a multi-arm module call uses
  `Applies`, `RouteFor`, `ResultFor` and the other ordinary route-set machinery.

- **MODFN-ROUTE-GENERIC.** Generic inference occurs in the same phase and by
  the same algorithm as an equivalent ordinary Method send.

- **MODFN-ROUTE-MISS.** A present module entry with candidate arms but no
  admitting arm produces the ordinary route-set `TypeError`; it does not fall
  through to a different module export or to `doesNotUnderstand`.

- **MODFN-ROUTE-DNU.** `doesNotUnderstand` is reached only on an actual
  selector miss after ordinary applicability rules remove every candidate
  contribution as specified by typed dispatch.

---

# 22. Static exact lowering

The semantic model does not require every statically known module operation to
perform runtime dictionary lookup.

- **MODFN-STATIC-EQUIVALENT.** A compiler may bind a statically known exact
  module operation directly when it proves the direct path is equivalent to
  ordinary dispatch in the captured world.

- **MODFN-STATIC-ONE-ARM.** A one-arm exact module function may lower directly
  to its Method implementation when ordinary generic/environment rules are
  preserved.

- **MODFN-STATIC-MULTIARM.** Knowing the module and selector does not by itself
  choose an arm of a multi-arm route set. Direct arm binding additionally
  requires proof that ordinary runtime route selection would choose that same
  arm for every admitted execution covered by the compiled call.

- **MODFN-STATIC-PROJECTION.** Exact known binding, declaration, child-module
  and static-constant Getters may lower to their corresponding direct
  projection operations.

- **MODFN-STATIC-NO-WRAPPER.** An exact direct module call need not allocate a
  `Family`, `BoundMethod`, closure or forwarding object merely to invoke known
  behavior.

Optimization does not change reflection identity, authority, dispatch-world
compatibility or error semantics.

---

# 23. Module projections

Not every module behavior entry is backed by source `fn` bytecode.

The runtime may represent simple namespace behavior as generated projection
Methods.

Conceptually:

```telos
intrinsic data ModuleProjectionKind {
  BindingGetter
  BindingSetter
  StaticConstantGetter
  DeclarationGetter
  ChildModuleGetter
  RouteAlias
}
```

The exact public spelling of this metadata may be implemented by extending
`ImplementationKind` as described below.

- **MODFN-PROJECTION-METHOD.** A module projection participates in ordinary
  Method lookup/invocation and reflection. It is not a Telos closure fabricated
  solely to adapt namespace state to behavior.

- **MODFN-PROJECTION-GET.** A binding Getter reads the current live binding.

- **MODFN-PROJECTION-SET.** A binding Setter exists only when the underlying
  binding is mutable and the caller has the required authority.

- **MODFN-PROJECTION-CONST.** A static-constant Getter resolves the canonical
  static value lazily under the static-constant rules.

- **MODFN-PROJECTION-DECL.** A declaration Getter returns the canonical value
  associated with that declaration while preserving declaration provenance for
  type-position semantics.

- **MODFN-PROJECTION-CHILD.** A child-module Getter returns the canonical child
  module object established by linking.

- **MODFN-PROJECTION-ALIAS.** A dynamic alias/re-export projection reaches the
  canonical provider behavior without changing the provider receiver or
  authored arm origin.

- **MODFN-PROJECTION-REFLECT.** Reflection must distinguish generated
  projection behavior from authored source function arms.

---

# 24. Static constant laziness

Publication and reflection must not change static evaluation timing.

- **MODFN-CONST-LAZY-EXPORT.** Exporting a static constant does not materialize
  its runtime value.

- **MODFN-CONST-LAZY-IMPORT.** Importing or linking a static-constant route does
  not materialize its runtime value.

- **MODFN-CONST-LAZY-INSTALL.** Installing its Getter on a module behavior
  holder does not materialize the value.

- **MODFN-CONST-LAZY-REFLECT.** Reflecting the route, Method or export
  descriptor does not materialize the value.

- **MODFN-CONST-LAZY-READ.** Actual value access may materialize the canonical
  runtime value and cache it under the existing static-value semantics.

---

# 25. Dynamic module dispatch

A live module value participates in ordinary Method dispatch through its exact
module behavior type/holder.

- **MODFN-DYNAMIC-ORDINARY.** Dynamic module sends use the same Method lookup,
  route selection, entry checking, inline-cache and dispatch-world machinery
  as equivalent behavior on another object.

- **MODFN-DYNAMIC-NO-EXPORT-GATEWAY.** There is no semantic pre-dispatch
  "module export send" interceptor that decodes a name and forwards around the
  ordinary Method system.

- **MODFN-DYNAMIC-AUTHORITY.** Public dynamic callers observe only routes
  permitted by their authority/viewer. An internal installed Method is not
  dynamically public merely because it exists on the holder.

- **MODFN-DYNAMIC-BASE.** Ordinary inherited `Module`/`Package` behavior and
  module-specific behavior are resolved by the normal surface/holder rules.

- **MODFN-DYNAMIC-DNU.** Known module routes do not invoke
  `doesNotUnderstand`. Only a genuine terminal miss may do so.

---

# 26. First-class families and Methods

Module behavior uses the existing first-class family and Method model.

There is no public `ModuleFunction` or `ModuleFunctionFamily` hierarchy.

- **MODFN-FAMILY-ORDINARY.** A module surface fragment acquired through the
  ordinary family/reflection APIs produces the same family abstractions as any
  equivalent selector entry.

- **MODFN-FAMILY-MULTIARM.** A multi-arm module entry is represented as a
  `MethodFamily`/family fragment when first-class family acquisition is
  requested; activation selects among its captured arms under the ordinary
  family rules.

- **MODFN-METHOD-ARM.** A reflected `Method` denotes exactly one module arm,
  consistent with `ROUTE-METHOD-ARM`.

- **MODFN-METHOD-EXACT.** Invoking an exact reflected Method executes its
  captured arm directly and never reselects among the module route set.

- **MODFN-METHOD-AUTHORITY.** Acquisition and delegation obey the captured
  authority rules in `families.md`.

The generated module behavior class returned by `module.class` supplies the
ordinary reflection anchor for its installed Methods.

---

# 27. Method holder versus declaration origin

Module functions require `methods.md` and `reflection.md` to distinguish the
runtime holder from the semantic declaration origin.

For an authored module function:

```text
runtime holder:
    exact generated module behavior class

source origin:
    canonical ModuleIdentity
```

These are related but not identical facts.

`reflection.md` / `route-sets.md` replace:

```telos
origin: Option<TypeConstructor>
```

with a generalized origin:

```telos
intrinsic data BehaviorOrigin {
  Type(_ declaration: TypeConstructor)
  Module(_ module: ModuleIdentity)
}

intrinsic data RouteDescriptor(
  signature: CallableSignature,
  /// `None` only for structural protocol forms with no source declaration owner.
  origin: Option<BehaviorOrigin>,
)
```

- **MODFN-ORIGIN-MODULE.** An authored module function arm reports
  `BehaviorOrigin::Module(provider.identity)`.

- **MODFN-ORIGIN-PROJECTION.** A generated module projection reports the module
  whose namespace state it projects; its implementation kind identifies that
  it is generated rather than an authored `fn`.

- **MODFN-HOLDER-REFLECT.** `Method.holder` for module behavior is the exact
  module behavior holder/type on which the implementation is installed.

- **MODFN-ORIGIN-NOT-HOLDER.** Tooling, diagnostics and navigation must not
  infer source declaration ownership solely from the generated holder.

This distinction also applies to aliased/re-exported behavior: exposed selector,
runtime holder and source origin may differ.

---

# 28. Implementation kind for projections

`methods.md` amends `ImplementationKind` to admit generated namespace
projections without pretending they are source bodies.

```telos
intrinsic data ModuleProjectionKind {
  BindingGetter
  BindingSetter
  StaticConstantGetter
  DeclarationGetter
  ChildModuleGetter
  RouteAlias
}

intrinsic data ImplementationKind {
  Source
  Native
  Intrinsic
  Primitive
  ForwardStub(_ target: Selector)
  ProxyStub
  TraitProvided(_ trait: TypeConstructor)
  ModuleProjection(_ kind: ModuleProjectionKind)
}
```

- **MODFN-KIND-SOURCE.** An authored Telos module function arm is `Source`
  unless another explicit implementation modifier applies.

- **MODFN-KIND-PROJECTION.** Compiler-generated namespace behavior is
  `ModuleProjection`.

- **MODFN-KIND-NO-LIE.** A projection does not report `Source` merely because
  source syntax caused the underlying binding/declaration to exist.

A concrete implementation may lower an alias through another existing
forwarding primitive, but reflection must retain equivalent projection/origin
facts.

---

# 29. Selector-aware module export reflection

The name-only reflection shape:

```telos
Module.exports -> Map<Symbol, Export>
```

is insufficient as the behavioral export authority because different exact
selectors may share a base name and one selector may contain a route set.

`reflection-metadata.md` is amended as follows.

```telos
native data ModuleExportKind {
  Behavior
  Binding
  StaticConstant
  Declaration
  Module
}

native data ModuleExport(
  /// Selector exposed by this module.
  selector: Selector,
  /// Canonical provider of the underlying behavior/value.
  provider: ModuleIdentity,
  /// Canonical provider selector before rekeying; equal to `selector` when not aliased.
  targetSelector: Selector,
  kind: ModuleExportKind,
)

native primitive class Module {
  // Existing live-handle metadata members stand.

  /// Immutable selector-aware descriptors for public module behavior once linked.
  native exports -> Map<Selector, ModuleExport>

  /// Convenience live read of an exported Getter `#name`.
  /// This is value access, not the behavioral export authority.
  native export(_ name: Symbol) -> Option<Any>
}
```

- **MODFN-REFL-EXPORT-SELECTOR.** Behavioral export identity is exact-selector
  based.

- **MODFN-REFL-EXPORT-ROUTES.** The route signatures/arms of a behavior export
  are obtained from the module's public `SurfaceDescriptor`; `ModuleExport`
  supplies publication/provenance metadata and does not duplicate the full
  route descriptor graph.

- **MODFN-REFL-EXPORT-GETTER.** `Module#export(name)` is convenience live value
  access for the exported Getter `#name`. It is not used to resolve Method,
  Setter, operator or subscript behavior.

- **MODFN-REFL-EXPORT-ALIAS.** For an alias/re-export, `selector` is the exposed
  selector and `targetSelector` is the canonical provider selector.

- **MODFN-REFL-NO-NAME-COLLAPSE.** Reflection must never collapse `#f`,
  `#f()`, `#f(_)` and `#f=(_)` into one behavior record because they share
  base name `f`.

---

# 30. Module Method tables and reflection

The module object's generated behavior class participates in the ordinary
`MethodTable` model.

- **MODFN-REFL-DECLARED.** Its declared/effective method tables contain
  authored module arms and generated projections according to ordinary
  declared/effective Method rules.

- **MODFN-REFL-ARMS.** A multi-arm module selector appears as several
  `DynamicMethod` arms under one selector entry, not as one fake Method head.

- **MODFN-REFL-HEAD-HIDDEN.** Any synthesized runtime route-set head remains
  non-reflective exactly as `ROUTE-HEAD-HIDDEN` requires.

- **MODFN-REFL-REST.** Rest-capable module declarations appear once as rest
  declarations; exact reflection may specialize them to a requested selector
  under the existing Method rules.

- **MODFN-REFL-VIEWER.** Private/internal module Methods are observable only to
  viewers with sufficient authority. Public reflection sees only public module
  behavior plus ordinary public base behavior.

- **MODFN-REFL-SAME-KERNEL.** Reflective route resolution on module Methods
  reuses the same route-selection kernel as dynamic invocation.

---

# 31. Native and intrinsic module functions

Bodyless module function declarations are complete only when their declared
implementation kind has canonical executable authority.

- **MODFN-NATIVE.** A `native` module arm uses the ordinary native
  implementation metadata/registration model and remains an arm of the module
  route set.

- **MODFN-INTRINSIC.** An `intrinsic` module arm is valid only when an owning
  language/runtime specification defines its executable semantics and the
  implementation publishes the corresponding canonical executable authority.

- **MODFN-BODYLESS-NO-AUTO-COMPLETE.** The absence of a source body does not by
  itself make a module function complete.

- **MODFN-BODYLESS-NO-AUTO-INCOMPLETE.** A valid registered native/intrinsic
  implementation need not have a Telos source body.

- **MODFN-NATIVE-SHARED.** Several native arms may share one native
  implementation where `ROUTE-NATIVE-SHARED` permits it; the declared arms
  remain distinct semantic arms.

- **MODFN-BOTTOM-NAMES.** The compiler/runtime forms `unimplemented()`,
  `unsupported()` and `unreachable()` are governed by
  `bottom-intrinsics.md`. They are not ordinary first-class module functions,
  may not be redefined/imported as such, and must not be modeled as module
  global callables merely because their conceptual signatures look like
  zero-argument functions.

A legacy bootstrap declaration using one of those reserved spellings is a
migration/implementation issue, not the future source model.

---

# 32. Frame-derived bottom-intrinsic metadata

When a bottom intrinsic executes inside an authored module function, its
declaring metadata comes from the canonical module arm.

For rekeyed aliases/re-exports:

- the public call site may use an exposed selector;
- the executing authored arm retains its canonical declaration route and
  provider origin.

Therefore:

- **MODFN-BOTTOM-ORIGIN.** `unimplemented()` derives its declaring holder/origin
  from the canonical provider arm, not from a fictitious declaration in a
  facade module.

- **MODFN-BOTTOM-DECL-SELECTOR.** Declaration-origin diagnostics use the
  canonical declaration selector/route. Tooling may additionally show the
  exposed alias selector that led to the invocation.

This preserves `UNIMPL-HOLDER` while keeping aliases transparent to authored
implementation identity.

---

# 33. Dispatch worlds and reload

Module behavior participates in `DispatchWorld`.

- **MODFN-WORLD.** One live module send uses one captured world for lookup,
  route applicability, arm selection, access, finality and target binding.

- **MODFN-WORLD-PUBLISH.** Reload/link publication builds and validates a
  candidate module behavior world before publishing it. An invalid route set
  or incompatible static contract prevents publication.

- **MODFN-WORLD-CACHE.** Module Method lookup, negative lookup, route selection,
  exact module surface reflection and generated projection caches are
  world-scoped/guarded exactly as required by `WORLD-CACHE`.

- **MODFN-WORLD-METHOD-FROZEN.** An already acquired exact Method for a module
  arm keeps that implementation across later world publication. Ordinary live
  sends made inside its body capture their own current world.

- **MODFN-WORLD-STATIC.** A direct statically bound module operation is valid
  across publication only when `WORLD-STATIC-COMPAT` proves the assumption
  preserved or the loaded code is recompiled/restarted as required.

---

# 34. Artifacts and source-denied execution

Portable artifacts must preserve enough canonical information to reconstruct
module behavior without reopening provider source.

- **MODFN-ARTIFACT-IDENTITY.** Artifacts encode canonical portable module,
  selector and arm/declaration identities; they do not persist process-local
  object, class, interner or heap IDs as semantic identity.

- **MODFN-ARTIFACT-PUBLIC.** Public interface artifacts preserve exposed
  selectors, canonical providers, alias/re-export targets and route-set
  signatures needed by consumers.

- **MODFN-ARTIFACT-EXECUTABLE.** Executable artifacts preserve or reference the
  authored/native/intrinsic implementation authority required to execute the
  provider arms.

- **MODFN-ARTIFACT-PROJECTION.** Generated binding/constant/declaration/child
  projection semantics are reconstructible without serializing runtime
  closures fabricated for those projections.

- **MODFN-ARTIFACT-HOLDER.** Loading reconstructs the exact module behavior
  type/holder and installs equivalent Methods/projections before execution
  requires them.

- **MODFN-ARTIFACT-LAZY-CONST.** Artifact loading does not eagerly materialize
  static constants merely because their Getter routes exist.

- **MODFN-ARTIFACT-LINK-CHECK.** Route sets reconstructed or merged at load
  are revalidated under `ROUTE-LINK-CHECK` and the deterministic admission
  budget before publication.

- **MODFN-ARTIFACT-SOURCE-DENIED.** A consumer compiled/run from a provider
  artifact alone must observe behavior equivalent to a consumer using the same
  published provider source and dispatch world.

Wire schema numbers, compiler container versions and concrete serialized Rust
types are buildwork concerns, not language semantics.

---

# 35. Incremental semantic dependencies

Module behavior is fine-grained semantic authority.

Implementations should preserve dependency distinctions required to avoid
incorrect stale results and unnecessary whole-module invalidation.

- **MODFN-INCR-ENTRY.** Semantic queries that depend on one module selector
  entry depend on that entry's canonical route facts.

- **MODFN-INCR-CATALOG.** Negative lookup depends on a catalog/set-level fact
  sufficient to invalidate the miss when a previously absent selector is
  introduced.

- **MODFN-INCR-BODY.** A body-only edit invalidates executable/body-dependent
  consumers without pretending the selector or public signature disappeared.

- **MODFN-INCR-SIGNATURE.** Signature/arm changes invalidate route typing,
  admission and dependent call sites as required.

- **MODFN-INCR-EXPORT.** Export/alias changes invalidate public interface
  consumers without unnecessarily changing unrelated internal selector
  identities.

- **MODFN-INCR-UNRELATED.** Changes to an unrelated selector need not
  invalidate consumers whose dependencies prove independence.

The exact query graph is an implementation choice.

---

# 36. Runtime ownership and memory safety

The language semantics require all live behavior referenced from a module to
remain valid for the relevant world/handle lifetime.

A conforming implementation must ensure:

```text
Module object
    -> exact behavior holder/world anchor
        -> Method implementations
            -> source closures / native metadata / projection references
```

remain correctly rooted/traced or otherwise lifetime-safe.

- **MODFN-LIFETIME-METHOD.** A reflected/bound exact Method remains executable
  for the lifetime promised by `WORLD-METHOD-FROZEN`.

- **MODFN-LIFETIME-PROJECTION.** Projection descriptors may retain live module,
  binding, constant or declaration references only through memory-safe runtime
  ownership.

- **MODFN-LIFETIME-CYCLES.** Cyclic module dependencies do not justify dangling
  holder, Method or projection references.

- **MODFN-NO-UNSAFE-SEMANTICS.** GC layout, tracing strategy and pointer
  representation are implementation choices; observable use-after-free or
  stale behavior is not.

---

# 37. Performance invariants

Performance is not generally observable language semantics, but this design
deliberately excludes adapter layers whose only purpose would be to mimic
module behavior.

For a statically known one-arm module call, an implementation should be able to
reach the authored Method without mandatory allocation of:

```text
Family
BoundMethod
closure wrapper
name-keyed export forwarding object
```

A dynamic module send should be eligible for the ordinary inline-cache and
Method-dispatch optimizations used by other objects.

- **MODFN-COST-NO-MANDATORY-WRAPPER.** The semantic model never requires
  allocation of a first-class callable wrapper for an ordinary direct module
  call.

- **MODFN-COST-SELECTION-NO-ALLOC.** Multi-arm module route selection inherits
  `ROUTE-OPT-NO-ALLOC`: selecting an arm on a hit need not allocate.

These are architectural constraints on the language model, not exact benchmark
thresholds.

---

# 38. Diagnostics

Diagnostics follow selector, route-set and authority semantics.

- **MODFN-DIAG-SELECTOR.** Distinguish exact selectors in diagnostics. A conflict
  on `#f` must not be reported as though `#f(_)` were the same operation.

- **MODFN-DIAG-DUP-ARM.** Duplicate arm packs name the selector and conflicting
  arm signatures.

- **MODFN-DIAG-ROUTE.** Multi-arm ambiguity/coverage/monotonicity failures use
  route-set diagnostics, including the ordinary first-failing-slot model.

- **MODFN-DIAG-IMPORT-CONFLICT.** Importing equal exposed selectors from
  distinct providers without disambiguation reports an import/capability
  conflict; it must not imply that their route sets were merged.

- **MODFN-DIAG-ACCESS.** An inaccessible module behavior entry is absent from
  the viewer's static surface. Diagnostics must not reveal private arm details
  unavailable to that viewer.

- **MODFN-DIAG-BROAD.** Calling a module-specific selector through broad
  `Module` without proof produces an ordinary static member/surface diagnostic,
  not an implicit dynamic lookup.

- **MODFN-DIAG-SELF.** `self`, `Self` and `super` in module-function source are
  rejected as unavailable receiver forms.

- **MODFN-DIAG-ALIAS-ORIGIN.** Diagnostics may present both exposed and
  canonical selectors when useful, but must preserve the canonical provider
  and declaration provenance.

---

# 39. Examples

## 39.1 Getter and zero-argument Method

```telos
fn version -> Int {
  1
}

fn version() -> Int {
  2
}

let a = version
let b = version()
```

The selectors are `#version` and `#version()` and do not collide.

## 39.2 Multi-arm function

```telos
fn parse(_ input: String) -> Node {
  parseText(input)
}

fn parse(_ input: Bytes) -> Node {
  parseBytes(input)
}
```

Both arms belong to one `#parse(_)` route set.

## 39.3 Same-base binding and Method

```telos
let parser = ParserConfig.default

fn parser(_ source: String) -> Node {
  ...
}
```

The binding contributes Getter `#parser`; the function contributes Method
`#parser(_)`.

## 39.4 Getter collision

```telos
class Parser {}

fn Parser -> Type {
  ...
}
```

Both try to provide Getter `#Parser`, which is single-arm and therefore a
collision.

## 39.5 Internal helper

```telos
fn normalize(_ source: String) -> String {
  ...
}

export fn parse(_ source: String) -> Node {
  parseNormalized(normalize(source))
}
```

`normalize` is available under declaring-module authority without becoming
public.

## 39.6 Imported route set

```telos
from parser import parse(_)

let node = parse(input)
```

The import denotes the provider's `#parse(_)` entry. Runtime argument types
select the arm if it is multi-arm.

## 39.7 Qualified send

```telos
import .parser as parser

let node = parser.parse(input)
```

This is a Method send for `#parse(_)`, not Getter-then-call.

## 39.8 Callable Getter

```telos
let callback = callbackFactory()

(callback)(value)       // ordinary callable value
module.callback(value)  // requires #callback(_), not #callback
```

When the callable is behind a qualified Getter:

```telos
(module.callback)(value)
```

performs the Getter first.

## 39.9 Canonical provider through facade

```telos
// provider
export fn owner() -> Module {
  module
}
```

If a facade re-exports `owner()` under another name, calling the alias still
returns the provider module.

## 39.10 Exact versus broad module

```telos
import .math as math

math.sqrt(9)          // exact module surface

let exact = math
exact.sqrt(9)         // exact denotation may be preserved

let broad: Module = math
broad.sqrt(9)         // static error unless Module itself promises #sqrt(_)
```

A `Dynamic` send to `broad` may succeed at runtime if the exact object answers
that selector.

## 39.11 Nested current module

```telos
fn ownerReader() -> () -> Module {
  {
    module
  }
}

let read = ownerReader()
read() === module
```

The closure retains module context but does not gain `self`.

---

# 40. Amendments to `route-sets.md`

Retain:

```text
ROUTE-KINDS
ROUTE-ACCESS-UNIFORM
ROUTE-MODULE-OWNED
ROUTE-RUNTIME-SELECT
ROUTE-LINK-CHECK
ROUTE-WORLD
```

Amend the module-function interpretation as follows:

1. A module function selector may contain several arms within one canonical
   module.
2. Imports and re-exports reference a module-owned route set; they never merge
   route sets from independent provider modules.
3. An alias/re-export may rekey an entry while preserving its canonical arm
   origins/provider.
4. Module access/export status is uniform across the entry.
5. The exact module behavior type/dispatch world fixes the effective set before
   runtime argument types choose the arm.
6. A one-arm exact module call may direct-bind as an optimization; a multi-arm
   call still requires equivalent route selection unless a stronger proof
   permits direct arm binding.

Withdraw any transitional module-function rule that treats every duplicate
exact selector as an unconditional collision regardless of arm pack.

---

# 41. Amendments to `surfaces.md`

Replace:

```text
module | its export table | closed
```

with the exact-module rule:

| Subject | `T::Surface` | Tail |
|---|---|---|
| exact module instance | ordinary inherited Module/Package behavior plus module-specific behavior visible to the viewing module | closed for the exact generated module type |
| broad `Module` / `Package` | ordinary class behavior guaranteed by that broad type | according to the ordinary class rule |

Add:

- `MODFN-SURFACE-OWNER`;
- `MODFN-SURFACE-PUBLIC`;
- `MODFN-SURFACE-ONE-AUTHORITY`;
- exact module descriptors use viewer-relative surface projection;
- module-private entries are absent from weaker viewers;
- static and runtime surface views agree for the same exact module, viewer and
  world.

---

# 42. Amendments to `methods.md`

Add module behavior to the typed Method model.

1. `Method` continues to denote one arm.
2. A module Method's runtime holder is the exact generated module behavior
   class/type.
3. Its semantic declaration origin may be a module rather than a
   `TypeConstructor`.
4. `ImplementationKind` gains `ModuleProjection`.
5. Aliased acquisition may have an exposed exact `Method.selector` different
   from the canonical declaration route/origin.
6. Exact Method invocation on a module arm never reselects the route set.
7. Module Methods obey `WORLD-METHOD-FROZEN`.

The generalization of `RouteDescriptor.origin` is owned jointly with
`reflection.md`.

---

# 43. Amendments to `families.md`

- Module route fragments use ordinary family values.
- No `ModuleFunctionFamily` type is introduced.
- A multi-arm module entry acquired as a family snapshots/activates according
  to the existing family/world rules.
- Family acquisition captures module authority exactly like any other
  authority-bearing family.
- Importing a selector route does not itself require allocating a family; a
  family is materialized only when first-class family semantics are requested.

---

# 44. Amendments to `reflection.md`

Add `BehaviorOrigin`:

```telos
intrinsic data BehaviorOrigin {
  Type(_ declaration: TypeConstructor)
  Module(_ module: ModuleIdentity)
}
```

Change `RouteDescriptor.origin` to:

```telos
Option<BehaviorOrigin>
```

Protocol forms without declaration origin retain `None`.

Add exact module-instance reflection through the new
`TypeDescriptor::ModuleInstance` case defined in `reified-types.md`.

Reflection on module behavior is viewer- and world-sensitive in exactly the
same way as other behavioral surfaces. It never treats a privileged cached
surface as authority.

---

# 45. Amendments to `reflection-authority.md`

Add:

- **AUTH-MODULE-INTERNAL.** Module-private behavior is semantically stable
  behavior whose observation/acquisition is restricted by viewer authority.
- **AUTH-MODULE-HOLDER-NOT-CAPABILITY.** Possessing the module object or its raw
  runtime holder representation does not by itself grant private behavior
  authority.
- **AUTH-MODULE-EXPORT.** Public export grants acquisition authority for the
  published selector entry, subject to ordinary public reflection rules.
- **AUTH-MODULE-ALIAS.** Re-export/alias authority never replaces canonical
  provider provenance.
- **AUTH-MODULE-CACHE.** Module behavior caches store answers, not permission.

---

# 46. Amendments to `reflection-metadata.md`

Replace the name-only export descriptor as behavioral authority with the
selector-aware `ModuleExport` model in §29.

`Module#export(name)` may remain as a convenience live Getter read, explicitly
defined as value access for exported Getter `#name`.

`Module`, `Package` and `Project` remain live classes under `REFL-CLASS-TEST`.

`Module#class` follows the universal object model and returns the generated
per-module behavior class.

---

# 47. Amendments to `reified-types.md`

Add:

```telos
TypeDescriptor::ModuleInstance(ModuleIdentity)
```

with the rules in §13.

Add to `REIFY-EXACT`:

> A live module value reifies to its exact module-instance descriptor, not
> merely to broad `Module`/`Package`.

Add to portable descriptor rules:

> `ModuleInstance` is portable only when its canonical `ModuleIdentity` has the
> portable identity required by the artifact context. Process-local holder or
> heap IDs never participate.

Surface queries on a module-instance descriptor are viewer/world-sensitive
under the ordinary reflection and surface rules.

---

# 48. Amendments to `class-tower.md`

`Module` and `Package` remain identity-bearing `Object` classes.

Add:

- **TOWER-MODULE-GENERATED.** Each canonical materialized module may have a
  source-unnameable generated runtime behavior subclass `Module⟨m⟩`; package
  modules analogously have a generated subclass of `Package`.
- **TOWER-MODULE-NON-NOMINAL.** These generated holders are not user-declared
  nominal classes and do not create new source subclassing syntax.
- **TOWER-MODULE-IDENTITY.** Their semantic exact-type identity is derived from
  canonical `ModuleIdentity`, not allocation identity.
- **TOWER-MODULE-OBJECT.** The module object remains in the `Object` stratum;
  generated behavior does not change its identity law.

---

# 49. Amendments to `bottom-intrinsics.md`

Add:

- bottom-intrinsic names are reserved compiler/runtime forms and never ordinary
  module-function declarations or imports;
- when executed inside an authored module function, frame-derived declaration
  metadata comes from the canonical provider arm;
- a module alias/re-export does not invent a new declaring holder for
  `unimplemented()`;
- tooling may report the exposed alias route in addition to the canonical
  source origin.

This document does not change `unsupported()`'s bilateral-probe semantics.

---

# 50. Implementation consequences

The following are non-normative consequences of the rules above and document
the intended convergence target for the current implementation.

A conforming implementation can naturally use:

```text
semantic internal authority:
    selector-keyed module behavior surface

public authority:
    linked selector routes

authored implementation:
    ordinary detached/installed Method

runtime receiver:
    canonical Module object

runtime dynamic behavior:
    per-module generated holder

simple namespace behavior:
    generated Method projection

static exact call:
    resolved provider + selector/route evidence

dynamic send:
    ordinary holder lookup + route selection

portable artifact:
    module identity + routes + arm/signature/executable projection
```

If the transitional implementation retains an internal/bootstrap `__module__`
binding, evaluating source `module` in the same module must denote that same
canonical module object. This compatibility fact does not introduce
`__module__` as new TELOS-NEXT source API.

The following legacy architectures should not be required by completed normal
execution:

```text
name-keyed module export send interceptor
module-function global closure lookup
parallel FunctionId/free-function ABI
mandatory Family/BoundMethod allocation for direct calls
module-specific generic inference engine
Telos closure wrappers for simple binding/constant/declaration projections
eager static constant materialization during export/import/holder installation
```

A versioned artifact reader may retain explicit compatibility structures for
old artifacts without making them current behavior authority.

---

# 51. Future implementation tests

The completed implementation should cover at least:

1. same-module one-arm function call;
2. same-module multi-arm route-set call;
3. imported one-arm function call;
4. imported multi-arm route-set call;
5. qualified exact module call;
6. qualified broad/Dynamic module call;
7. Getter versus zero-argument Method;
8. binding Getter plus same-base Method;
9. binding Setter mutability/authority;
10. declaration Getter provenance in type and value position;
11. child module Getter;
12. lazy static constant Getter;
13. generic module function inference and runtime evidence;
14. rest-capable module function and exact specialization;
15. duplicate same-arm rejection;
16. single-arm Getter collision rejection;
17. route-set ambiguity diagnostics;
18. import conflict from two providers without accidental route-set merge;
19. re-export/alias preserving canonical provider receiver;
20. owner-authority access to non-exported helpers;
21. external denial of internal module behavior;
22. nested closure retaining `module` without `self`;
23. `self`, `Self` and `super` rejection;
24. `TypeDescriptor.of(module)` exact module identity;
25. `module.class` generated holder behavior;
26. public versus owner surface reflection;
27. selector-aware export reflection;
28. reflected `Method` origin/holder distinction;
29. projection `ImplementationKind`;
30. dynamic Method lookup through the ordinary holder path;
31. dNU only on genuine module selector miss;
32. exact Method invocation without route reselection;
33. world-safe reload/publication;
34. GC/lifetime safety for module→holder→Method/projection edges;
35. source-denied consumer execution from provider artifact;
36. incremental invalidation for body/signature/export/alias/add/remove cases;
37. no eager static constant materialization from reflection/publication;
38. no mandatory first-class callable allocation for a direct known call;
39. route selection allocation-free on the ordinary hit path;
40. bottom intrinsic frame metadata through a re-exported module function.

---

# 52. Normative invariants

| ID | Statement |
|---|---|
| MODFN-ONE-BEHAVIOR | internal and public module behavior are authority projections of one canonical behavior |
| MODFN-ORDINARY-BEHAVIOR | module functions use the ordinary selector/route/Method universe |
| MODFN-NO-FREE-FUNCTION-SYSTEM | no parallel free-function semantic/runtime system is implied |
| MODFN-PUBLIC-PROJECTION | exports are projections of canonical behavior |
| MODFN-CONTRIBUTION-SELECTOR | behavior contributions are exact-selector or symbolic-rest routed |
| MODFN-CHILD-LINKED | child Getter target identity is finalized by linking |
| MODFN-CONTRIBUTION-ONE-CLASSIFIER | internal and public extraction agree on source contribution classification |
| MODFN-DECL-OWNER | every module function arm has one canonical provider |
| MODFN-DECL-SELECTOR | module functions use ordinary selector identity |
| MODFN-DECL-ARM | one declaration contributes one route-set arm |
| MODFN-NO-SOURCE-RECEIVER-PARAM | the hidden receiver is not a callable argument |
| MODFN-GENERICS | generic module arms use ordinary generic inference/evidence |
| MODFN-REST | rest-capable module declarations stay symbolic |
| MODFN-ENTRY-IDENTITY | exact module behavior entry identity is module + selector |
| MODFN-ARM-IDENTITY | arm identity is provider/declaration semantic identity, not alias/source-order identity |
| MODFN-ARM-NOT-SELECTOR | parameter types form arms, not selector keys |
| MODFN-MULTIARM | module functions are multi-arm where ROUTE-KINDS permits |
| MODFN-ROUTE-ADMISSION | module route sets use ordinary admission/coherence rules |
| MODFN-COLLISION-KIND | duplicate selectors form arms only for multi-arm member kinds |
| MODFN-COLLISION-DUP-ARM | duplicate arm packs are errors |
| MODFN-COLLISION-SINGLE | duplicate single-arm selector contributions are collisions |
| MODFN-COLLISION-BASE-NOT-IDENTITY | same base name alone does not collide |
| MODFN-COLLISION-ROUTE-DIAGNOSTIC | multi-arm failures use route-set diagnostics |
| MODFN-HIDDEN-RECEIVER | authored module arms execute on the canonical provider module object |
| MODFN-MODULE-EXPR | `module` denotes the current canonical module object |
| MODFN-MODULE-EXACT | `module` retains exact module denotation until widened |
| MODFN-NO-SELF | `self`, `Self`, `super` are unavailable in module functions |
| MODFN-NESTED-NO-SELF | hidden module receiver does not create nested class-self capture |
| MODFN-NESTED-MODULE | nested lexical executable scopes preserve current module context |
| MODFN-ALIAS-NO-NEW-ARM | aliases/re-exports do not create authored arms |
| MODFN-ALIAS-PROVIDER | alias invocation keeps the canonical provider receiver |
| MODFN-ALIAS-ENTRY | an alias is a rekeyed public entry |
| MODFN-ALIAS-SELECTOR | exposed selector and canonical declaration route remain distinguishable |
| MODFN-ALIAS-FRAME-ORIGIN | declaration-origin frame metadata comes from the canonical arm |
| MODFN-BODY-AUTHORITY | module function bodies execute with declaring-module authority |
| MODFN-PUBLIC-NOT-INTERNAL | internal calls do not require export authority |
| MODFN-HOLDER-NOT-AUTHORITY | installed holder membership is not public permission |
| MODFN-AUTH-CAPTURE | first-class acquired behavior preserves captured authority |
| MODFN-NO-CACHE-ESCALATION | caches never increase module authority |
| MODFN-SURFACE-EXACT | exact module behavior has a closed module-specific surface |
| MODFN-SURFACE-OWNER | owner view includes accessible internal behavior |
| MODFN-SURFACE-PUBLIC | public view includes exported behavior only |
| MODFN-SURFACE-ONE-AUTHORITY | surfaces project one canonical behavior authority |
| MODFN-SURFACE-BASE | module-specific behavior composes with ordinary base behavior |
| MODFN-SURFACE-AGREE | static/runtime module surface views agree for same viewer/world |
| MODFN-EXACT-DENOTATION | exact module values retain ModuleIdentity and exact surface |
| MODFN-WIDEN | widening to broad Module/Package loses module-specific static guarantees |
| MODFN-DYNAMIC-BROAD | broad/Dynamic modules may still dispatch module-specific routes dynamically |
| MODFN-ALIAS-DENOTATION | immutable exact module aliases may preserve exact denotation |
| MODFN-REIFY-EXACT | runtime modules reify to exact ModuleInstance descriptors |
| MODFN-REIFY-SUBTYPE | ModuleInstance is a Module/Package subtype as applicable |
| MODFN-REIFY-IDENTITY | ModuleInstance equality follows canonical ModuleIdentity |
| MODFN-REIFY-NO-SOURCE-SYNTAX | exact module-instance types are not arbitrarily source-constructible |
| MODFN-REIFY-SURFACE | exact module descriptor surface is viewer/world relative |
| MODFN-REIFY-PORTABLE | portable module type identity uses portable ModuleIdentity |
| MODFN-HOLDER-ONE | every canonical materialized module has one stable generated behavior-holder identity across dispatch worlds |
| MODFN-HOLDER-MODULE | ordinary module holder is behaviorally under Module |
| MODFN-HOLDER-PACKAGE | package holder is behaviorally under Package |
| MODFN-HOLDER-SOURCE-UNNAMEABLE | generated holders are not source declarations |
| MODFN-HOLDER-CLASS | module.class exposes its generated behavior class |
| MODFN-HOLDER-PARALLEL | generated holders obey ordinary class/metaclass laws |
| MODFN-HOLDER-NO-NEW-SEMANTICS | holders carry canonical behavior; they do not own a second namespace |
| MODFN-LOCAL-LEXICAL-FIRST | lexical bindings keep precedence over module behavior |
| MODFN-LOCAL-EXACT | current-module calls resolve exact selector then route set |
| MODFN-LOCAL-INTERNAL | declaring module may resolve its internal behavior |
| MODFN-LOCAL-NO-VALUE | module-function call does not imply global callable-value lookup |
| MODFN-QUALIFIED-SELECTOR | qualified call syntax requests a Method selector directly |
| MODFN-QUALIFIED-GETTER | qualified property read requests Getter |
| MODFN-QUALIFIED-SETTER | qualified assignment requests Setter |
| MODFN-QUALIFIED-SUBSCRIPT | module subscripts use ordinary subscript selectors |
| MODFN-QUALIFIED-OPERATOR | module operators use ordinary operator selectors |
| MODFN-NO-IMPLICIT-GET-CALL | Method activation never inserts Getter-then-call |
| MODFN-CALLABLE-GETTER-EXPLICIT | callable Getter results are called only after explicit value evaluation |
| MODFN-IMPORT-ENTRY | function import acquires provider entry/set, not a selected arm |
| MODFN-IMPORT-PROVIDER | imported behavior retains canonical provider |
| MODFN-IMPORT-NO-MERGE | imports from independent modules never merge route sets |
| MODFN-IMPORT-EXACT-CAPABILITY | exact route imports need not materialize callable values |
| MODFN-IMPORT-REST | rest/pattern imports retain symbolic route authority |
| MODFN-IMPORT-VALUE-DISTINCT | value imports and behavioral imports remain distinct |
| MODFN-EXPORT-ENTRY | export visibility applies to the whole selector entry |
| MODFN-EXPORT-ACCESS-UNIFORM | all arms of a module set have uniform export/access |
| MODFN-EXPORT-NO-MATERIALIZE | export publication does not materialize callable/constant values |
| MODFN-EXPORT-SIGNATURE | public metadata carries consumer typing information |
| MODFN-EXPORT-CANONICAL | public routes retain canonical provider targets |
| MODFN-EXPORT-ADMITTED | only admitted public route sets are published |
| MODFN-REEXPORT-REKEY | alias/re-export rekeys while preserving canonical provider |
| MODFN-REEXPORT-SET | rekeying applies to the whole set |
| MODFN-REEXPORT-NO-MERGE | re-export does not merge independent providers' sets |
| MODFN-REEXPORT-AUTHORITY | re-export requires authority over the target route |
| MODFN-REEXPORT-REFLECTION | reflection preserves exposed selector and canonical origin |
| MODFN-ROUTE-RUNTIME | runtime argument types choose the arm |
| MODFN-ROUTE-STATIC-NO-CHANGE | static proof/annotation/import cannot change runtime arm choice |
| MODFN-ROUTE-RESULT | multi-arm module calls use ordinary route-set typing |
| MODFN-ROUTE-GENERIC | generic module selection shares ordinary generic phases |
| MODFN-ROUTE-MISS | present-entry arm miss is ordinary TypeError, not alternate export fallback |
| MODFN-ROUTE-DNU | dNU is only for terminal selector miss |
| MODFN-STATIC-EQUIVALENT | static direct lowering must preserve ordinary semantics |
| MODFN-STATIC-ONE-ARM | one-arm exact calls may direct-bind |
| MODFN-STATIC-MULTIARM | selector knowledge alone does not choose a multi-arm target |
| MODFN-STATIC-PROJECTION | exact projections may lower directly |
| MODFN-STATIC-NO-WRAPPER | direct known calls need no mandatory first-class wrapper |
| MODFN-PROJECTION-METHOD | generated projections are ordinary Method implementations |
| MODFN-PROJECTION-GET | binding Getter is a live binding read |
| MODFN-PROJECTION-SET | binding Setter exists only for authorized mutable bindings |
| MODFN-PROJECTION-CONST | static constant Getter is lazy |
| MODFN-PROJECTION-DECL | declaration Getter preserves canonical declaration provenance |
| MODFN-PROJECTION-CHILD | child Getter returns canonical child module |
| MODFN-PROJECTION-ALIAS | alias projection preserves provider receiver/origin |
| MODFN-PROJECTION-REFLECT | reflection distinguishes generated projections |
| MODFN-CONST-LAZY-EXPORT | export does not evaluate a static constant |
| MODFN-CONST-LAZY-IMPORT | import/link does not evaluate a static constant |
| MODFN-CONST-LAZY-INSTALL | holder installation does not evaluate a static constant |
| MODFN-CONST-LAZY-REFLECT | reflection does not evaluate a static constant |
| MODFN-CONST-LAZY-READ | actual read may materialize/cache under static-value rules |
| MODFN-DYNAMIC-ORDINARY | dynamic module sends use ordinary dispatch |
| MODFN-DYNAMIC-NO-EXPORT-GATEWAY | no semantic name-keyed export-send interceptor |
| MODFN-DYNAMIC-AUTHORITY | dynamic access obeys viewer/authority |
| MODFN-DYNAMIC-BASE | inherited base and module-specific behavior share ordinary resolution |
| MODFN-DYNAMIC-DNU | known routes do not go through dNU |
| MODFN-FAMILY-ORDINARY | module first-class behavior uses ordinary families |
| MODFN-FAMILY-MULTIARM | multi-arm module families select among captured arms normally |
| MODFN-METHOD-ARM | reflected Method is one module arm |
| MODFN-METHOD-EXACT | exact Method invocation does not route-select |
| MODFN-METHOD-AUTHORITY | module families/Methods preserve captured authority |
| MODFN-ORIGIN-MODULE | authored module route origin is ModuleIdentity |
| MODFN-ORIGIN-PROJECTION | generated projections report module origin and generated kind |
| MODFN-HOLDER-REFLECT | Method holder is exact module behavior holder |
| MODFN-ORIGIN-NOT-HOLDER | source origin is not inferred from generated holder identity |
| MODFN-KIND-SOURCE | authored module arm reports its actual implementation kind |
| MODFN-KIND-PROJECTION | generated namespace behavior reports ModuleProjection |
| MODFN-KIND-NO-LIE | generated projection never pretends to be a source body |
| MODFN-REFL-EXPORT-SELECTOR | behavioral export reflection is selector-keyed |
| MODFN-REFL-EXPORT-ROUTES | public surface carries route signatures/arms |
| MODFN-REFL-EXPORT-GETTER | Module.export(name) is Getter-value convenience only |
| MODFN-REFL-EXPORT-ALIAS | export metadata preserves exposed and target selector |
| MODFN-REFL-NO-NAME-COLLAPSE | reflection never collapses exact selectors by base name |
| MODFN-REFL-DECLARED | module holder participates in ordinary MethodTable reflection |
| MODFN-REFL-ARMS | route-set arms remain individual DynamicMethods |
| MODFN-REFL-HEAD-HIDDEN | route-set heads have no Method identity |
| MODFN-REFL-REST | rest module declarations reflect once, not infinitely expanded |
| MODFN-REFL-VIEWER | module Method reflection obeys viewer authority |
| MODFN-REFL-SAME-KERNEL | reflective module selection reuses dispatch kernel |
| MODFN-NATIVE | native module arms use canonical native metadata |
| MODFN-INTRINSIC | intrinsic module arms require owning executable semantics |
| MODFN-BODYLESS-NO-AUTO-COMPLETE | bodyless does not imply complete |
| MODFN-BODYLESS-NO-AUTO-INCOMPLETE | registered native/intrinsic may be complete without source body |
| MODFN-NATIVE-SHARED | shared native implementation does not erase arm identity |
| MODFN-BOTTOM-NAMES | bottom intrinsic spellings are not ordinary module functions |
| MODFN-BOTTOM-ORIGIN | bottom intrinsic declaration metadata follows canonical provider arm |
| MODFN-BOTTOM-DECL-SELECTOR | declaration-origin diagnostics use canonical declaration route |
| MODFN-WORLD | live module send uses one captured world |
| MODFN-WORLD-PUBLISH | candidate module behavior is validated before publication |
| MODFN-WORLD-CACHE | module behavior caches are world-safe |
| MODFN-WORLD-METHOD-FROZEN | exact acquired module Method remains frozen |
| MODFN-WORLD-STATIC | direct bindings obey static compatibility rules |
| MODFN-ARTIFACT-IDENTITY | portable artifacts use canonical portable identities |
| MODFN-ARTIFACT-PUBLIC | public artifact preserves routes/providers/aliases |
| MODFN-ARTIFACT-EXECUTABLE | executable artifact preserves arm implementation authority |
| MODFN-ARTIFACT-PROJECTION | projections are reconstructible without fake closures |
| MODFN-ARTIFACT-HOLDER | loader reconstructs module behavior holder before needed |
| MODFN-ARTIFACT-LAZY-CONST | artifact loading preserves constant laziness |
| MODFN-ARTIFACT-LINK-CHECK | loaded route sets are revalidated before publication |
| MODFN-ARTIFACT-SOURCE-DENIED | artifact-only use is behaviorally equivalent |
| MODFN-INCR-ENTRY | selector-dependent queries track exact entry facts |
| MODFN-INCR-CATALOG | negative lookups track catalog/set facts |
| MODFN-INCR-BODY | body edits invalidate body-dependent consumers |
| MODFN-INCR-SIGNATURE | signature/arm edits invalidate route-dependent consumers |
| MODFN-INCR-EXPORT | export/alias edits invalidate public consumers |
| MODFN-INCR-UNRELATED | unrelated routes need not invalidate independent consumers |
| MODFN-LIFETIME-METHOD | acquired module Methods remain memory-safe for promised lifetime |
| MODFN-LIFETIME-PROJECTION | projection references remain safely owned |
| MODFN-LIFETIME-CYCLES | module cycles cannot create dangling behavior references |
| MODFN-NO-UNSAFE-SEMANTICS | runtime representation cannot expose stale/freed behavior |
| MODFN-COST-NO-MANDATORY-WRAPPER | direct calls require no semantic callable-wrapper allocation |
| MODFN-COST-SELECTION-NO-ALLOC | route selection inherits allocation-free hit semantics |
| MODFN-DIAG-SELECTOR | diagnostics distinguish exact selectors |
| MODFN-DIAG-DUP-ARM | duplicate-arm diagnostics name selector and arm |
| MODFN-DIAG-ROUTE | route failures use route-set diagnostics |
| MODFN-DIAG-IMPORT-CONFLICT | provider import conflict does not imply set merge |
| MODFN-DIAG-ACCESS | diagnostics respect module authority |
| MODFN-DIAG-BROAD | broad Module lacks unproven module-specific static routes |
| MODFN-DIAG-SELF | class-self forms are invalid in module functions |
| MODFN-DIAG-ALIAS-ORIGIN | diagnostics preserve exposed and canonical provenance |

---

# 53. Migration from LANG014 transitional implementation

LANG014's current implementation work may temporarily enforce one callable per
exact selector while it converges on the TELOS-NEXT route-set model.

That transitional restriction is not the final language rule.

Migration is complete when:

1. module selector entries can carry admitted multi-arm function route sets;
2. arm identity is not forced to equal `(module, selector)` alone;
3. imports/re-exports preserve sets rather than selecting one arm;
4. semantic exact module denotation is integrated with reified module-instance
   types;
5. dynamic sends use generated module holders and ordinary dispatch;
6. reflection reports module origins and selector-aware exports;
7. artifacts reconstruct the same behavior source-free;
8. old name-keyed export forwarding is no longer a normal-path behavioral
   authority.

Until then, implementation checkpoints must distinguish the transitional
restriction from this final TELOS-NEXT specification.

---

# 54. Summary

The canonical model is:

```text
canonical ModuleIdentity
        │
        ├── exact live Module object
        │       │
        │       └── source-unnameable ModuleInstance behavior type/holder
        │
        └── selector-keyed module behavior
                │
                ├── Getter/projection entries
                ├── Setter/projection entries
                └── Method entries
                       │
                       └── admitted route sets
                              ├── authored arm
                              ├── authored arm
                              └── ...
```

Public interfaces are viewer-authorized projections/rekeys of those entries.

Static exact use may bind directly when equivalent.

Dynamic use dispatches through the ordinary behavior system.

The executing authored arm always retains its canonical provider module,
declaration origin and hidden module receiver.

No module-function rule creates a second callable universe.
