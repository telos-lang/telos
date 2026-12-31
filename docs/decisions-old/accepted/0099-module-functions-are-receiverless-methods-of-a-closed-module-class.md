# TDR-0099 — Module functions: top-level `fn` declares receiverless methods of a closed per-module class

- Proposed: 2026-10-30
- Ratified: 2026-10-30
- Status: Accepted
- Date: 2026-10-30
- Supersedes: none (reverses the specification non-feature "no source-level free functions" in [Generic Constraints §1, §18](../../spec/lang/typing/generic-constraints.md))
- Amends: [TDR-0038](./0038-module-import-relative-path-whole-module-binding.md) §4 (module functions are methods of the module's class; `Module#doesNotUnderstand` remains the fallback only for non-function members)
- Depends on: [TDR-0002](./0002-metaclass-tower-parallel-rule.md), [TDR-0005](./0005-function-as-abstract-callable-root.md), [TDR-0011](./0011-selector-signature-encoding-and-dispatch.md), [TDR-0023](./0023-external-internal-parameter-names.md), [TDR-0036](./0036-no-default-arguments-keep-selector-identity-pristine.md), [TDR-0053](./0053-classes-are-closed.md), [TDR-0054](./0054-class-declarations-join-the-binding-namespace.md), [TDR-0082](./0082-declaration-modifiers-and-identity-based-access-domains.md)
- Companion decisions: [TDR-0100](./0100-const-is-the-static-call-contract.md)
- Related specifications: [Module Functions](../../spec/lang/callables/functions.md), [Dispatch](../../spec/lang/dispatch/README.md), [Execution Contexts](../../spec/lang/callables/execution-contexts.md), [Methods](../../spec/lang/dispatch/typed-callables.md), [Generic Constraints](../../spec/lang/typing/generic-constraints.md)
- Implementation draft: [Module functions](../../implementation-spec/type-system-and-callables/module-functions.md)

## Context

Telos specified "no source-level free functions": generic executable behavior is
method-based. The demand exists anyway.
[`numerics.special`](../../spec/packages/numerics/special.md) lists "top-level functions" `erf(x)`,
`erfc(x)`, and others, and its source fakes them:

```telos
let erf = &SpecialKernel.erf(_)
data Gamma()
impl Gamma { Self.log(_ x: Float) -> Float { … } }
```

The workaround costs a global load, a `call(_)` send to a Family, and a routed send to the
metaclass. It needs a Family type annotation on the exported binding, cannot take part in
static evaluation, and reflects as a Family rather than a function.

Every callable needs a holder: an anchor for lexical access authority, reflection, and
selector identity ([Methods](../../spec/lang/dispatch/typed-callables.md)). A module is already a
first-class `Module` object. A qualified call `math.distance(1, 2)` is already an ordinary
send of `distance(_:_:)` to it ([TDR-0038 §4](./0038-module-import-relative-path-whole-module-binding.md)),
answered today by `Module#doesNotUnderstand` with a `Dynamic` result.

## Decision

### 1. Syntax

A top-level `fn` declares a **module function**. The keyword is required at top level,
because `name(x) { … }` already parses as a call with a trailing closure. Methods stay
keywordless; one spelling per declaration category.

```telos
fn clamp(_ value: Int, min: Int, max: Int) -> Int { … }
fn max<T>(_ a: T, _ b: T) -> T where T |= Comparable { if a < b { b } else { a } }
fn pi -> Float { 3.141592653589793 }       // getter-form selector `pi`
private fn normalize(_ s: String) -> String { … }
```

`fn` is legal only at module top level. There are no nested `fn` declarations; closures
cover local helpers.

### 2. Holder: a closed class per module

Each module value is the only instance of a compiler-made class `Module⟨m⟩ is Module`,
which has its own metaclass under the parallel rule. Module functions are instance methods
of `Module⟨m⟩`. Each module's class is closed, because a file is a module and classes are
closed, so every call can be bound statically. A REPL module's class is open: calls go
through a send guarded by the override epoch, so a cell can redefine a function.

`m is Module` still holds; `m.class === Module` no longer does.

### 3. Activation has no receiver

A module function body has no `self` and no `super`. A bare call that resolves neither
lexically nor to a module function is `call.no-implicit-receiver`. `return` is local.

### 4. Identity follows the method rules

Selector identity, labels and internal names, the absence of default arguments, generics,
`where` clauses, and visibility follow the method rules. Overloading is by selector only:
`clamp(_:min:max:)` and `clamp(_:)` coexist, but two functions with one exact selector are
`declaration.duplicate-selector`, whatever their parameter types. A function family and a
`let`/`const`/class binding with the same base name in one module is
`declaration.duplicate-name`.

### 5. Calls are bound statically

- A call inside the defining module is a direct call.
- An imported function (`from .math import clamp`) is bound statically through the linked
  entry.
- `math.clamp(…)` is an ordinary, inline-cached, typed send to the module value.
- `&clamp(_, min: _, max: _)` gives an exact Family and `&clamp(...)` a pattern Family.
  A bare `clamp` is a send of the getter selector `clamp`, as for methods; it never
  produces a reference implicitly.

### 6. Name resolution selects by exact selector

An unqualified `name(args)` resolves in this order:

1. a lexical local value binding, by name (value application);
2. a module function family of the lexically enclosing module that contains the call's
   exact selector;
3. a module `let`/`const` value binding, by name (value application);
4. an implicit-receiver send.

When step 2 matches and the enclosing class statically declares or inherits the same exact
selector, the call is `call.ambiguous-implicit-receiver`, with fix-its `self.name(…)` and
`module.name(…)`. In expression position the reserved word `module` denotes the current
module value. Resolution is lexical: a method body inside an `impl` block resolves against
the functions of the module where the block is written.

### 7. Modifiers

Module functions take visibility modifiers, `native` and `intrinsic` (Universe only), and
`const` ([TDR-0100](./0100-const-is-the-static-call-contract.md)), in canonical modifier
order.

### 8. Generic executable behavior remains method-based

Module functions are methods of the module's class, so the generic-constraints invariant is
restated, not reversed: "generic executable behavior is method-based; module functions are
methods held by the module."

## Consequences

- `numerics.special` and similar modules declare real functions, with static types,
  direct calls, method reflection, and `const` participation.
- Qualified module calls to functions lose the `doesNotUnderstand` hop and its `Dynamic`
  result.
- The dispatch specification gains the selector-aware resolution step and its ambiguity
  diagnostic.
- `fn` becomes a live keyword. Its existing reserved-word diagnostics inside `data` and
  enum bodies remain.

## Rejected alternatives

### `fn` as sugar for a closure binding

Rejected. Closures carry neither labels, nor selector overloading, nor type parameters.

### A holderless callable kind beside `Block` and `Method`

Rejected. Access authority still needs an anchor, which can only be the module, so the
design would reinvent the holder alongside a new opcode, reflection surface, and overload
machinery.

### Singleton namespace objects with static import of class-side methods

Not chosen as the function mechanism. It keeps namespace boilerplate and qualified calls
inside the defining module. Importing a class-side selector as a bare name remains a
possible separate, smaller feature.

### One `Module` class with a per-module function table behind `doesNotUnderstand`

Rejected. Dynamic calls would pay for `doesNotUnderstand`, return `Dynamic`, and need
special reflection.

### Name-based shadowing of the implicit receiver

Rejected. A module function `size(_)` would capture every implicit `size` getter call in
every class of the module.
