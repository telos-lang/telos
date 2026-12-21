# WIP — callable values and exact method capabilities

**Targets:**

- `packages/universe/src/callable/function.telos`
- `packages/universe/src/callable/closure.telos`
- `packages/universe/src/callable/method.telos`

**Status:** first production-shaped draft

## `Function`

### Module comment

````telos
//! First-class callable values.
//!
//! [`Function`] is the common runtime base of callable objects such as
//! closures, bound methods, live callable families, and continuations.
````

### Declaration comment

````telos
/// The common runtime base class of first-class callable values.
///
/// `Function` values can be invoked independently of the source construct that
/// produced them. Closures, bound methods, live families, and continuations
/// are all callable objects.
///
/// A more specific callable value may retain a statically known parameter and
/// result contract. When that value is erased to `Function`, invoking it
/// crosses a checked boundary that validates the attempted call against the
/// concrete callable's retained runtime contract.
///
/// ## When to use
///
/// Use `Function` when an API intentionally erases the precise callable kind
/// or signature. Prefer a typed callable signature when parameter and result
/// types should remain statically visible.
export primitive abstract base class Function is Object {
  ...
}
````

### `arity` / `name`

````telos
/// Returns the callable's positional arity as exposed by this runtime value.
native arity -> Int

/// Returns the callable's declared or reflected name.
native name -> Symbol
````

### `call`

Keep the erased-call comments short because the type-level contract belongs on concrete callable representations:

````telos
/// Invokes this callable through the erased-function checked boundary.
///
/// The attempted arguments are validated against the concrete callable
/// contract retained by this value before invocation.
primitive call(***args: Dynamic) -> Dynamic
````

The single-argument convenience overload can remain one sentence.

### `attempt`

````telos
/// Executes this zero-argument callable and captures a raised `Error` as a
/// `Result`.
///
/// @returns `Ok(value)` on normal completion or `Error(error)` when execution
/// raises a catchable `Error`.
attempt() -> Result<Dynamic, Error>
````

## `Closure`

### Module comment

````telos
//! First-class lexical closures.
//!
//! A [`Closure`] captures values from its surrounding lexical environment and
//! remains callable after the creating scope has returned.
````

### Declaration comment

````telos
/// A first-class callable that captures its surrounding lexical environment.
///
/// A closure may reference values from the scope in which it was created, and
/// those captures remain available when the closure is invoked later.
///
/// Use closures for local callbacks, deferred computation, control helpers,
/// and behavior that naturally depends on lexical context.
///
/// Use [`Method`] or [`BoundMethod`] when the object of reflection is behavior
/// declared on a class rather than an anonymous lexical callable.
export primitive class Closure is Function {
  ...
}
````

### `on` / `ensure`

These are semantically important enough to deserve compact control-flow comments:

````telos
/// Executes this closure with a handler for raised values matching `error`.
///
/// When a matching error is raised, `handler` receives the caught error value.
native on(_ error: Dynamic, _ handler: Dynamic) -> Dynamic

/// Executes `cleanup` when this closure finishes, whether it returns normally
/// or unwinds through an error.
native ensure(_ cleanup: Dynamic) -> Dynamic
````

Do not over-document `whileTrue` until the exact truthiness/callback contract is cross-checked with `Bool` and control-flow semantics.

---

## `Method<H, Sel, F>`

### Module comment

````telos
//! Reflected exact method capabilities.
//!
//! [`Method`] represents one acquired implementation arm. It is distinct from
//! descriptive method metadata and from live virtual [`Family`] dispatch.
````

### Declaration comment

````telos
/// An acquired exact method implementation for holder `H` and selector `Sel`.
///
/// `Method` denotes one concrete implementation arm rather than a live
/// virtual lookup. Its holder, exact selector, and callable contract are part
/// of the capability's identity.
///
/// Binding a receiver produces a [`BoundMethod`] that invokes the same acquired
/// implementation.
///
/// ## Method versus method metadata
///
/// A reflected method descriptor describes an arm but is not executable
/// authority. `Method` is the executable capability obtained only after a
/// successful acquisition/narrowing step.
///
/// ## Method versus `Family`
///
/// A `Method` freezes one exact implementation arm. A [`Family`] retains a
/// live receiver-bound operation capability and performs normal dispatch each
/// time it is activated.
export primitive class Method<H, Sel: Selector, F> is Object
  where H |= Understands<Sel>
{
  ...
}
````

### `bind`

````telos
/// Binds this exact method implementation to `receiver`.
///
/// Binding fixes the receiver without changing which implementation arm this
/// method capability denotes.
native bind(_ receiver: H) -> BoundMethod<H, Sel, F>
````

### `selector` / `holder` / `signature`

````telos
/// Returns the exact selector authorized by this method capability.
selector -> Selector = Sel

/// Returns the canonical descriptor of the implementation's holder domain.
native holder -> TypeDescriptor

/// Returns the declared callable signature of this implementation arm.
native signature -> CallableSignature
````

### `declarationRoute`

````telos
/// Returns the source declaration route that produced this implementation.
///
/// A rest-capable declaration may therefore have a symbolic declaration route
/// even though this acquired capability authorizes one exact selector.
native declarationRoute -> DispatchRoute
````

### `descriptor`

````telos
/// Returns descriptive metadata for this method declaration.
///
/// The returned descriptor does not itself duplicate or widen the executable
/// authority already carried by this `Method`.
native descriptor -> MethodDescriptor
````

### `kind`, `isFinal`, `isConst`, `attributes`

These are straightforward reflective metadata and should remain concise:

````telos
/// Returns the implementation classification of this method.
native kind -> ImplementationKind

/// Returns whether this method declaration is final.
native isFinal -> Bool

/// Returns whether this method is declared `const`.
native isConst -> Bool

/// Returns attributes of type `T` attached to this method declaration.
native attributes<T>() -> PositionalPack<T>
````

## `BoundMethod`

````telos
/// An exact method implementation bound to one receiver.
///
/// A `BoundMethod` is a first-class [`Function`] that preserves the frozen
/// implementation identity of its originating [`Method`]. It does not perform
/// a fresh virtual method lookup merely because it is invoked later.
export primitive class BoundMethod<H, Sel: Selector, F> is Function {}
````

## `Proceed<S, Arm>`

`Proceed` lives in `function.telos` but conceptually belongs to interception. Keep only a compact root comment here; the richer continuation semantics are staged with `Invocation`.

````telos
/// A repeatable first-class continuation for one declared call arm.
///
/// Each call starts a fresh live target send under the retained selector,
/// generic arguments, and arm contract.
export primitive class Proceed<S, Arm |= ArmOf<S>> is Function {
  /// Starts a new target send with `arguments`.
  native call(with arguments: Arm::Arguments) -> Arm::Result
}
````

## Important terminology split

```text
MethodDescriptor
  descriptive observation of one logical method arm

DynamicMethod
  acquired exact implementation capability with erased static indices

Method<H,Sel,F>
  statically typed view of one acquired exact implementation

BoundMethod
  same exact implementation + one bound receiver

Family<P>
  live virtual operation capability; dispatch occurs on activation
```

Public documentation should preserve this split. Collapsing them into “reflected method objects” would erase the most important semantic distinction in the callable model.

## Review flags

- `CHECK-ARITY`: clarify whether `Function.arity` is meaningful for callable families spanning multiple exact shapes; avoid stronger wording until verified.
- `CHECK-CLOSURE-HANDLER`: verify the exact matching semantics accepted by `Closure.on(error, handler)` before adding a type/class/pattern explanation.
- `CHECK-METHOD-ACQUISITION`: validate the public path from `DynamicMethod` to typed `Method`; current `method.telos` alone does not explain acquisition.
- `CHECK-BOUND-METHOD-CALL`: ensure bound method invocation truly stays on the acquired exact implementation and does not redispatch.
- `CHECK-METHOD-LINK`: `MethodDescriptor` and `DynamicMethod` live in reflection modules; validate links before production migration.
- `NO-METHOD-TABLE-REPRESENTATION`: remove “stored in a behavior's method table” from the top-level Method description; storage location is not its public semantic identity.