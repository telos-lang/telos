# Module Functions

> **Status:** Normative specification  
> **Semantic ownership:** top-level `fn` declarations, the per-module class that holds them, function activation, function selector identity, statically bound function calls, selector-aware resolution of unqualified calls to module functions, and the `module` expression.  
> **Decisions:** [TDR-0099](../../decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md), [TDR-0100](../../decisions/accepted/0100-const-is-the-static-call-contract.md).  
> **Related specifications:** [Selectors](selectors.md), [Dispatch](dispatch.md), [Methods](methods.md), [Execution Contexts](execution-contexts.md), [References](references.md), [Static Evaluation](../static-evaluation.md).

A **module function** is a method held by a module's class and activated without a
receiver. It is the language's free-function form: callable by bare name, with method
identity, method generics, and method reflection.

## Declaration

```text
function_decl := { attribute } [ visibility ] [ "const" ] [ implementation ] "fn"
                 selector_signature [ generic_parameters ] [ "->" type ] [ where_clause ]
                 ( body | <none, for native/intrinsic> )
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

private const fn cells(rows: Int, columns: Int) -> Int { rows * columns }
```

- `fn` is legal only at module top level. It is required there because `name(x) { … }`
  already parses as a call with a trailing closure. Method declarations remain
  keywordless; `fn` inside a class, `impl`, `data`, or enum body is a syntax error.
- There are no nested `fn` declarations; local helpers are closures.
- Parameters, labels, internal names, rest parameters, and the absence of default
  arguments follow [Arguments and Parameters](arguments.md) and [Selectors](selectors.md).
- Generic parameters and `where` clauses follow [Generic Constraints](../generic-constraints.md).
- `native` and `intrinsic` functions are legal only in the canonical Universe project.
- `const` is the static-call contract of [Static Evaluation §15](../static-evaluation.md).

## The module class

Each module value is the only instance of a compiler-made class `Module⟨m⟩`, a direct
subclass of `Module`, with its own metaclass under the parallel metaclass rule. The module's
functions are the instance methods of `Module⟨m⟩`.

```text
math.telos   module value  m : Module⟨math⟩
             Module⟨math⟩ is Module                  (compiler-made, closed)
             Module⟨math⟩ class is Module class      (parallel metaclass rule)
             methods: clamp(_:min:max:), max(_:_:), pi
```

- `Module⟨m⟩` is closed: a file is a module and classes are closed. Its method set is fixed
  when the module is compiled.
- `m is Module` holds; `m.class` is `Module⟨m⟩`.
- `Module#doesNotUnderstand` remains the fallback for members that are not functions
  (module `let`/`const` values and classes).
- A REPL module's class is open: redefining a function in a later cell replaces the method,
  and calls are guarded by the override epoch so earlier cells observe the new definition.

## Identity

A module function's holder is `Module⟨m⟩`, and its selector is computed exactly as for a
method. Overloading is by selector only:

```telos
fn clamp(_ value: Int, min: Int, max: Int) -> Int { … }   // clamp(_:min:max:)
fn clamp(_ value: Int) -> Int { … }                       // clamp(_) — coexists
fn clamp(_ value: Float, min: Float, max: Float) -> Float { … }
// error: declaration.duplicate-selector (same exact selector as the first declaration)
```

A function family and a `let`, `const`, or class binding with the same base name in one
module is `declaration.duplicate-name`.

## Activation

A module function activation has:

```text
current callable          the module function
dynamic self              none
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
| `math.clamp(…)` | ordinary, inline-cached, typed send to the module value |
| `module.clamp(…)` | ordinary send to the current module value |
| `&clamp(_, min: _, max: _)` | exact Family bound to the module value |
| `&clamp(...)` | pattern Family over the function family |
| bare `pi` | send of the getter selector `pi`; never an implicit reference |

In expression position the reserved word `module` denotes the current module value. The
visibility modifier `module` is unaffected, because visibility appears only in front of
declarations.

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

`m.class.methods` lists the module's functions as `Method` values whose holder is
`Module⟨m⟩`. `Method.bind(m)` yields a callable `Function`. Reflection of a function exposes
the same selector, parameter shape, generic signature, visibility, and `const` status as
the declaration.

## Diagnostics

| Code | Condition |
|---|---|
| `declaration.fn-not-top-level` | `fn` outside module top level |
| `declaration.duplicate-selector` | two functions with one exact selector in a module |
| `declaration.duplicate-name` | a function family and another binding share a base name |
| `call.no-implicit-receiver` | an unresolved bare call or `self`/`super` in a function body |
| `call.ambiguous-implicit-receiver` | a module function and an enclosing class method share the exact selector |

## Invariants

**`FN-HOLDER`**

> A module function's holder is the closed class of its module; its selector identity and generic contract follow the method rules.

**`FN-NO-RECEIVER`**

> A module function activation has no `self` and no `super`.

**`FN-STATIC-BINDING`**

> An unqualified or imported call to a module function of a closed module class is bound statically; qualified sends dispatch ordinarily and reach the same method.

**`FN-SELECTOR-RESOLUTION`**

> Unqualified resolution consults module functions by exact selector, after lexical locals and before module value bindings and implicit-receiver sends.
