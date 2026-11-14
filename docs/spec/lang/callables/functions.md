# Module Functions

> **Status:** Normative specification  
>
> **Semantic ownership:** top-level `fn` declarations, the per-module class that holds them, function activation, function selector identity, statically bound function calls, selector-aware resolution of unqualified calls to module functions, and the `module` expression.  
>
> **Decisions:** [TDR-0099](../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md), [TDR-0100](../../decisions/accepted/0100-const-is-the-static-call-contract.md), [TDR-0102](../../decisions/accepted/0102-module-function-exports-are-selector-aware-routes.md), [TDR-0107](../../decisions/accepted/0107-module-functions-use-a-hidden-module-receiver-and-exact-selector-contributions.md).
>
> **Related specifications:** [Selectors](selectors.md), [Dispatch](specs/callables/dispatch.md), [Methods](methods.md), [Execution Contexts](execution-contexts.md), [References](references.md), [Static Evaluation](../static-evaluation.md), [Bottom Intrinsics](../bottom-intrinsics.md).

The exact reserved bottom-intrinsic names cannot be declared as module
functions. They are not module callables, exports, or bodyless intrinsic
implementations; [Bottom Intrinsics](../bottom-intrinsics.md) owns their source
and runtime semantics. Other bodyless intrinsic declarations remain subject
to the exact implementation-authority rule below.

A **module function** is an instance Method held by its module's synthetic behavior class.
Its activation uses the canonical module object as a hidden receiver. The source language
does not expose that receiver as `self`; the reserved expression `module` denotes it.

## Declaration

```text
function_decl := { attribute } [ "export" ] [ "const" ] [ implementation ] "fn"
                 selector_signature [ generic_parameters ] "->" type [ where_clause ]
                 ( block_body | "=" expression | <none, for native/intrinsic> )

implementation := "native" | "intrinsic"
```

```telos
fn clamp(_ value: Int, min: Int, max: Int) -> Int {
    if value < min { return min }
    if value > max { return max }
    value
}

fn max<T>(_ a: T, _ b: T) -> T where T |= Comparable {
    if a < b { b } else { a }
}

fn pi -> Float { 3.141592653589793 }      // getter-form selector `pi`

const fn cells(rows: Int, columns: Int) -> Int { rows * columns }

fn add(_ a: Int, _ b: Int) -> Int = a + b
```

- `fn` is legal only at module top level. It is required there because `name(x) { … }`
  already parses as a call with a trailing closure. Method declarations remain
  keywordless; `fn` inside a class, `impl`, `data`, or enum body is a syntax error.
- `export fn` publishes only that declaration's exact getter or method selector. It does not
  widen to sibling overloads with the same base name and does not change the function's
  callable identity. Inline function exports have no alias syntax; explicit export
  declarations remain available for selector patterns and re-exports.
- There are no nested `fn` declarations; local helpers are closures.
- Every parameter has an explicit type annotation, and every function, including a
  getter-form function, declares an explicit `->` result type. This applies to
  Telos, native, and intrinsic implementations; bodyless implementations still
  publish the same authored callable contract.
- Parameter labels, internal names, rest parameters, and the absence of default
  arguments follow [Arguments and Parameters](arguments.md) and [Selectors](selectors.md).
- Generic parameters and `where` clauses follow [Generic Constraints](../generic-constraints.md).
- `native` and `intrinsic` functions are legal only in the canonical Universe project.
- Module functions do not admit declaration visibility modifiers. A function is available
  lexically inside its defining module; external availability is controlled by the module's
  export surface.
- `const` is the static-call contract of [Static Evaluation §15](../static-evaluation.md).
- `foreign fn` is not admitted by this declaration grammar. The existence of a global
  `Foreign` implementation kind does not make it valid for every declaration category.

## Function implementation kinds

A module function has exactly one implementation kind. Implementation kind records
declaration provenance; it does not change selector identity, holder, generic signature,
or module-function status.

| Source form | Implementation provenance | Body |
|---|---|---|
| `fn f(...) { ... }` | Telos | required |
| `const fn f(...) { ... }` | Telos plus the public static-call contract | required |
| `native fn f(...) -> T` | Native | absent |
| `const native fn f(...) -> T` | Native plus a registered static implementation | absent |
| `intrinsic fn f(...) -> T` | Intrinsic | absent |

A Telos function executes its checked Telos body. A `native fn` is implemented by a
canonical host/runtime native binding associated with the function's exact declaration
identity. An `intrinsic fn` is implemented directly by compiler or semantic intrinsic
behavior; it is not a host-native runtime binding and is admitted only where an owning
specification defines executable intrinsic function semantics.

`native` and `intrinsic` are distinct implementation kinds, not optimization annotations.
`native` denotes implementation provenance. It does not mean forwarding, aliasing,
devirtualization, direct binding, inlining, or “implemented elsewhere in Telos.” A
function whose behavior calls another Telos callable remains a Telos-bodied `fn`, even if
the compiler can lower the call without dynamic dispatch or inline it away.

Implementation kind determines body legality:

- Telos functions require a body;
- `native` and `intrinsic` functions have no Telos body;
- a declaration with both a Telos body and `native` / `intrinsic` is invalid;
- an ordinary `fn` without a body is invalid.

For a Telos function, `= expression` is an expression body equivalent to a
body whose final expression is that expression. It does not change selector,
parameter binding, evaluation order, or the static-call contract. Native and
intrinsic functions remain bodyless.

The compiler diagnoses an invalid implementation/body combination at the declaration,
before lowering. The diagnostic table below lists the canonical conditions.

```telos
fn erf(_ x: Float) -> Float {
    SpecialKernel.erf(x)
}
```

This is a Telos function. By contrast, `native fn erf(_ x: Float) -> Float` means that
the canonical native registry supplies the implementation of `erf` itself. The
declarations are not interchangeable merely because optimization can make the first as
cheap as the second.

This placement restriction is a placement and authority rule, not a claim that module
functions cannot be native in principle. Third-party native extensions require a separate
ABI, linking, trust, and package-distribution specification.

## The module class

Every compiled module value is the sole instance of a compiler-generated behavior class
`Module⟨m⟩`, where `m` is the canonical module identity. The class has its own metaclass
under the parallel metaclass rule.

The direct superclass of `Module⟨m⟩` is determined by the module's source kind:

| Module kind | Direct superclass |
|---|---|
| Ordinary module (`ModuleKind::Module`) | `Module` |
| Package module (`ModuleKind::Package`) | `Package` |

`Package` is a subclass of `Module`. Consequently, every generated `Module⟨m⟩` is a
subclass of `Module`. A generated holder for a package module is also a subclass of
`Package`, preserving package membership and inherited package behavior.

This rule applies to every package-kind module, including nested package roots. It is not
restricted to the root package of a project. The source kind determines the holder's
direct superclass, not its callable identity. The holder's canonical identity is derived
from the canonical module identity and compiler-generated holder role.

Module functions are instance Methods declared directly on `Module⟨m⟩`, regardless of
module kind. Their hidden receiver is the canonical `ModuleObject` for that module. In a
module function, `module` denotes this receiver and `module === __module__`. The names
`self`, `Self`, and `super` remain unavailable.

Ordinary compiled module behavior classes are closed. The REPL's module behavior class is
open under the REPL redefinition rules; openness is independent of whether the module is
a package.

## Export surface

A module function is lexically owned by its defining module. External exposure is controlled
by the module's ordinary `export` declarations or an inline `export fn` modifier. Function
exports reuse the selector specification and selector-pattern grammar defined by
[Selectors](selectors.md), and expose exactly the selector or selector set denoted by the
authored specification.

```telos
export parse       // exact Getter selector `parse`
export parse(_)    // exact Method selector `parse(_)`
export parse(...)  // Method-only selector pattern for base `parse`
export parse...    // complete named-base selector pattern for `parse`

export fn parse(_ text: String) -> Result { ... } // exact Method selector `parse(_)`
export fn pi -> Float { ... }                     // exact Getter selector `pi`
```

An exact export never widens to sibling selectors that share its base. Selector kind,
structural slots, and pattern constraints retain their ordinary selector meanings. Export
status is module-interface metadata: it does not change the function's holder or exact
`CallableId`, and installing its Method on `Module⟨m⟩` does not itself publish it. Same-module
lexical calls and references may target unexported functions. Imports, external qualified
sends, and external callable references may target only exported exact callable routes.

### Runtime classification

For a module value `m`:

- `m.class` is the compiler-generated `Module⟨m⟩`;
- `m is Module` is always true;
- `m is Package` is true exactly when the module has package kind;
- `m.class === Module` and `m.class === Package` are false;
- ordinary Method lookup follows the synthetic holder's superclass chain.

The metaclass follows the parallel superclass rule: an ordinary module holder's
metaclass inherits from `Module.class`, and a package holder's metaclass inherits from
`Package.class`. Since `Package` is a subclass of `Module`, `Package.class` inherits from
`Module.class`.

## Identity

A module function's holder is `Module⟨m⟩`, and its selector is computed exactly as for a
method. Its canonical callable identity is the holder, exact selector, and dispatch side.
Implementation provenance, `const`, generic signature, parameter types, and return type
are metadata or contract; none is an overload dimension. Overloading is by selector only:

```telos
fn clamp(_ value: Int, min: Int, max: Int) -> Int { … }   // clamp(_:min:max:)
fn clamp(_ value: Int) -> Int { … }                       // clamp(_) — coexists
fn clamp(_ value: Float, min: Float, max: Float) -> Float { … }
// error: declaration.duplicate-selector (same exact selector as the first declaration)
```

Module behavior contributions conflict on exact selector identity. Different selectors may
share a base name; for example, a binding Getter `Parser` may coexist with a module
function Setter `Parser=(_)`. Parameter types and implementation kind do not distinguish
two contributions with the same selector.

Two declarations in one module with the same exact selector conflict even if one is
`native` and the other is Telos-bodied. Native implementation lookup is keyed by the
canonical callable identity, never only by source spelling or base name.

## Activation

A module function activation has:

```text
current callable          the module function
hidden runtime receiver   canonical ModuleObject for the defining module
source `module`           the hidden runtime receiver
source `self` / `Self`    unavailable
source `super`            unavailable
lexical environment       the module's top-level scope
lexical super anchor      none
callee access authority   the module (holder Module⟨m⟩)
local return destination  the activation
```

`self` and `super` are invalid in a function body. A bare call in a function body that
resolves neither lexically nor to a module function is `call.no-implicit-receiver`.
Closures created inside a function capture its lexical environment and never capture a
receiver.

## Calls

| Form | Meaning |
|---|---|
| `clamp(x, min: 0, max: 9)` inside the defining module | statically bound direct call |
| `clamp(…)` after `from .math import clamp` | statically bound call through the linked entry |
| `math.clamp(…)` | ordinary, inline-cached, typed send to the module value, authorized by the exact exported route |
| `module.clamp(…)` | ordinary send to the current module value |
| `&clamp(_, min: _, max: _)` | exact Family bound to the module value |
| `&clamp(...)` | pattern Family over the function family |
| bare `pi` | send of the getter selector `pi`; never an implicit reference |

In expression position the reserved word `module` denotes the current module value. The
module-function grammar has no visibility modifier slot.

An imported function family is filtered to the exact selectors exposed by the provider's
module export surface. A base-name import does not gain unexported sibling selectors.

Static calls to module functions follow the `const` contract of
[Static Evaluation §15](../static-evaluation.md).

## Resolution of unqualified calls

An unqualified `name(args)` with exact selector `σ` resolves in this order:

1. a lexical local value binding named `name`, by name: value application;
2. a function of the lexically enclosing module whose exact selector is `σ`: a function call;
3. a module `let` or `const` value binding named `name`, by name: value application;
4. an implicit-receiver send of `σ`.

Step 2 selects by exact selector, not by name, so a module function `size(_)` does not
capture an implicit `size` getter call.

When step 2 matches and the lexically enclosing class statically declares or inherits a
method with selector `σ`, the call is `call.ambiguous-implicit-receiver`. The fix-its are
`self.name(…)` and `module.name(…)`. A method added later by a subclass does not change
resolution, which is lexical and deterministic.

A method body written inside an `impl` block resolves step 2 against the functions of the
module in which the block is written, not the module that declares the target type.

## Reflection

The trusted/internal behavior view `m.class.methods` may list all Methods on the module's
holder. External reflection must respect the module export boundary and must not expose an
unexported function as an invocable capability. `Method.bind(m)` follows the ordinary
reflection authority rules and cannot grant export authority. Reflection of an exported
function exposes its holder, selector, parameter shape, generic signature, implementation
provenance, and `const` status. Module functions have no independent declaration visibility
field. Provenance comes from declaration metadata, not the final bytecode shape.

## Diagnostics

| Code | Condition |
|---|---|
| `declaration.fn-not-top-level` | `fn` outside module top level |
| `declaration.function-body-required` | Telos `fn` has no body |
| `declaration.implementation-body-forbidden` | `native` or `intrinsic fn` has a Telos body |
| `declaration.function-implementation-not-supported` | module-level intrinsic implementation has no owning executable semantics |
| `declaration.duplicate-selector` | two functions with one exact selector in a module |
| `declaration.duplicate-selector` | two module behavior contributions have the same exact selector |
| `call.no-implicit-receiver` | an unresolved bare call or `self`/`super` in a function body |
| `call.ambiguous-implicit-receiver` | a module function and an enclosing class method share the exact selector |

## Invariants

**`FN-HOLDER`**

> A module function's holder is the closed class of its module; its selector identity and generic contract follow the method rules.

**`FN-MODULE-KIND-ANCESTRY`**

> The canonical behavior holder of a module has direct superclass `Module` for an ordinary module and `Package` for a package module. All module behavior holders remain subclasses of `Module`; package behavior holders remain subclasses of `Package`. Source kind affects superclass selection, not canonical callable identity or module-function activation semantics.

**`FN-IMPLEMENTATION-KIND`**

> A module function has exactly one implementation kind. Telos, native, and intrinsic provenance does not alter holder or selector identity.

**`FN-NATIVE-IDENTITY`**

> Native implementation lookup uses the canonical callable identity of the module function, never only source spelling or base name.

**`FN-CONST-ORTHOGONAL`**

> `const` is the static-call contract and is orthogonal to implementation provenance. A native function is not statically callable unless it also satisfies the `const native` contract.

**`FN-NATIVE-PROVENANCE`**

> `native` means the callable's implementation is provided by the canonical native substrate. A Telos callable that forwards to another callable remains Telos implementation kind regardless of optimization.

**`FN-HIDDEN-MODULE-RECEIVER`**

> A module function activation uses its canonical ModuleObject as a hidden runtime
> receiver. Source `module` denotes that receiver; `self`, `Self`, and `super` are
> unavailable.

**`FN-STATIC-BINDING`**

> An unqualified or imported call to a module function of a closed module class is bound statically; qualified sends dispatch ordinarily and reach the same method.

**`FN-SELECTOR-RESOLUTION`**

> Unqualified resolution consults module functions by exact selector, after lexical locals and before module value bindings and implicit-receiver sends.

**`FN-EXPORT-SELECTOR`**

> A module-function export reuses the ordinary selector specification and exposes exactly its resolved selector set; an exact selector never widens to its base family.

**`FN-EXPORT-IDENTITY-INDEPENDENT`**

> Export reachability is module-interface metadata and is not part of module-function callable identity.

**`FN-EXPORT-NOT-INSTALLATION`**

> Installing a module-function Method on `Module⟨m⟩` does not itself expose it through the external module interface.
