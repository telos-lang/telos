# Callable Values and Function

> **Status:** Draft normative specification; callable-family and Function-forwarding amendments ratified 2026-11-29
> **Semantic ownership:** value application, the open `call` protocol, the abstract `Function` runtime hierarchy, the complete Function call gateway, concrete Function categories, `call(with:)`, and the distinction between complete callable values and reified behavior that still requires a receiver.
> **Related specifications:** [Arguments and Parameters](arguments.md), [Typed Dispatch](../dispatch/typed-dispatch.md), [Typed Callable Capabilities](../dispatch/typed-callables.md), [AssociatedFamily](../dispatch/associated-family.md), [Typed Interception](../dispatch/typed-interception.md), [References](references.md).

Telos distinguishes **callability** from the runtime class `Function`.

Telos has **no source-level free-function declaration form**. `Function` names a callable value/runtime category; it does not name a source declaration category.

Any value may participate in application syntax by responding to the appropriate `call` operation. This callable protocol is open.

`Function`, by contrast, is the abstract core class of first-class callable values whose execution context is already complete except for the arguments supplied by the caller. Its concrete runtime hierarchy is closed.

This distinction allows ordinary user objects to be callable without pretending that every object with a `call` Method is one of Telos's core Function representations.

## Value application

Once an expression has resolved to a value, applying that value:

```telos
f(argument, label: value)
```

performs the corresponding `call` operation:

```telos
f.call(argument, label: value)
```

with the same argument shape.

The exact Method selector in this example is:

```text
call(_,label)
```

as defined by [Selectors](../dispatch/selectors.md).

**Invariant — `FUN-APPLICATION-CALL`**

> Applying a resolved value with `(...)` performs the corresponding `call` operation with the same argument shape.

Application is therefore part of ordinary message semantics, not a second independent invocation language.

The compiler may optimize value application, but an optimization must remain observationally equivalent to the `call` operation with respect to:

- receiver evaluation;
- argument evaluation;
- selector shape;
- access;
- lookup;
- errors;
- result.

### Unqualified names are resolved before value application

The source form:

```telos
helper(value)
```

does not by spelling alone prove that `helper` is a value.

Name resolution may resolve `helper` to a lexical or module value, in which case value application applies.

Where no value binding resolves and the surrounding context provides an implicit receiver, the expression may instead denote an implicit receiver Method send.

The exact unqualified-resolution order is owned by [Module Functions](functions.md). [Typed Dispatch](../dispatch/typed-dispatch.md) begins once a receiver/operation has been selected.

`FUN-APPLICATION-CALL` applies after the callee expression has resolved as a value.

## The open `call` protocol

An object does not need to inherit `Function` in order to be callable through ordinary application syntax.

For example:

```telos
class Counter {
  call(_ amount) {
    _value = _value + amount
    _value
  }
}

const counter = Counter()
const result = counter(2)
```

is ordinary dispatch to:

```text
call(_)
```

on `counter`.

`Counter` remains an ordinary user-defined class.

Defining `call`:

- does not make `Counter` a subclass of `Function`;
- does not turn its instances into core Function representations;
- does not grant Function-specific routing semantics;
- does not prevent the class from defining whatever exact or rest-capable `call` Methods ordinary Method rules permit.

The callable protocol is therefore open even though the `Function` hierarchy is closed.

### Callability is shape-specific

A value is not simply “callable” in the sense of accepting every possible invocation.

An object may answer:

```text
call(_)
```

but not:

```text
call()
call(_,debug)
```

Whether an application succeeds depends on ordinary selector dispatch and, where applicable, rest-capable behavior.

Likewise, a core Function may transport a shape through its common gateway yet reject that shape according to its concrete callable semantics.

## Function as a complete callable

A `Function` is a first-class callable value that already contains the execution context required to run its callable behavior apart from the explicit arguments supplied by the caller.

The concrete Function kinds are:

```text
Closure
BoundMethod
Family
AssociatedFamily
DynamicFamily
FrozenFamily
Proceed
```

Each is complete for a different reason:

```text
Closure
    executable code + lexical environment

BoundMethod
    exact Method + stored receiver

Family
    selector capability + bound receiver

AssociatedFamily
    associated owner + associated selector capability

FrozenFamily
    immutable UnboundFrozenFamily snapshot + stored receiver

Proceed
    opaque interception continuation + selected call-arm contract
```

`Function` itself is abstract and cannot be directly instantiated.

The concrete kinds are core runtime classes rather than an open user-extensible representation family.

## Function hierarchy

The language-level callable object hierarchy is:

```text
Object
├── Method
├── UnboundFrozenFamily
└── Function
    ├── Closure
    ├── BoundMethod
    ├── Family
    ├── AssociatedFamily
    ├── DynamicFamily
    ├── FrozenFamily
    └── Proceed
```

`Function` is abstract.

`Closure`, `BoundMethod`, `Family`, `AssociatedFamily`, `DynamicFamily`, `FrozenFamily`, and `Proceed` are concrete core Function categories.

`Method` and `UnboundFrozenFamily` deliberately remain outside `Function`.

The hierarchy expresses completeness, not merely “contains executable code.”

## Method is not a Function

A `Method` represents one concrete piece of behavior associated with a selector and lexical holder.

It is not a complete callable value because it does not by itself supply the receiver that will become `self`.

Conceptually:

```text
Method
    exact behavior
    + no bound receiver
```

A Method can become executable in a complete receiver context through APIs such as:

```telos
method.bind(receiver)
```

which produces a `BoundMethod`, or:

```telos
method.invokeOn(receiver, with: arguments)
```

which performs exact Method invocation with an explicitly supplied receiver.

The detailed types and exact-invocation semantics belong to [Typed Callable Capabilities](../dispatch/typed-callables.md).

Calling an unbound Method as though it were an ordinary complete Function is invalid.

## UnboundFrozenFamily is not a Function

A `UnboundFrozenFamily` is an immutable reflective snapshot of concrete Methods matching a reflective selector query.

It lacks a receiver and is therefore not a complete Function.

Binding it:

```telos
snapshot.bind(receiver)
```

produces a `FrozenFamily`.

This gives the conceptual symmetry:

```text
Method
    + receiver
    → BoundMethod

UnboundFrozenFamily
    + receiver
    → FrozenFamily
```

A `Family` is different. It is produced by callable-reference semantics and represents a live selector capability rather than an immutable reflected Method snapshot. See [Typed Callable Capabilities](../dispatch/typed-callables.md).

## Closure

A `Closure` is a complete Function because it contains executable code together with the lexical context captured when the Closure value was created.

Its explicit call arguments are the only invocation inputs not already retained by the Closure value.

Closure-specific semantics include:

- lexical capture;
- Closure parameter restrictions;
- positional rest;
- `self` capture;
- return behavior.

Those belong to the Closure specification.

At the Function level, the important fact is that a Closure is a complete callable representation and therefore participates in the common Function application protocol.

## BoundMethod

A `BoundMethod` combines:

```text
one exact Method
one receiver
```

The Method has already been selected.

Application of a BoundMethod validates and binds the incoming argument shape against that exact Method and executes it with the stored receiver.

It does not redispatch the Method selector merely because another implementation of that selector may now exist on the receiver.

Ordinary sends made *inside* the Method remain dynamically dispatched in the usual way.

This contrasts with `Family`, whose live selector capability performs lookup when activated.

## Family

A `Family` is a Function produced by receiver-bound callable-reference semantics.

It stores an exact selector or selector pattern together with its bound receiver and routes the requested operation when activated.

For bound Families, activation remains live under `FAM-VIRTUAL` and `FAM-LIVE-WORLD`.

Family can therefore be complete as a callable value without containing one frozen Method.

Getter, Setter, Method, and subscript Family activation are specified in [Typed Callable Capabilities](../dispatch/typed-callables.md).

## AssociatedFamily

An `AssociatedFamily<P>` is a complete Function because its associated owner
and callable fragment are already retained; no instance receiver remains to be
supplied.

Its normative type, acquisition, activation, Getter/constructor behavior and
module distinction are owned by
[AssociatedFamily](../dispatch/associated-family.md).

## FrozenFamily

A `FrozenFamily` combines:

```text
an immutable UnboundFrozenFamily snapshot
a receiver
```

and is therefore a complete Function.

Unlike a live `Family`, it routes only among the concrete Methods represented by its captured UnboundFrozenFamily snapshot. Later receiver method-table changes do not turn the snapshot into a different reflected family.

The UnboundFrozenFamily/FrozenFamily typing and reflection surface belong to [Typed Callable Capabilities](../dispatch/typed-callables.md); this document establishes only why the bound form belongs to `Function`.

## Proceed

`Proceed` is a VM-created `Function` for one selected interception arm. It carries an opaque target continuation and its call contract; source code cannot create it or choose its type indices.

Its complete-product forwarding operation `call(with:)` accepts the selected arm's complete `Arguments` pack and returns its `Result`. Each activation starts a fresh target send.

## Typed capability activation versus erased Function activation

The concrete typed contracts of `BoundMethod`, `Family`, `AssociatedFamily`, `DynamicFamily`,
`FrozenFamily`, and `Proceed` are owned by
[Typed Callable Capabilities](../dispatch/typed-callables.md) and
[Typed Interception](../dispatch/typed-interception.md).

A statically typed activation uses that concrete contract directly. It does
**not** erase arguments/results through the abstract Function gateway first.

The common Function gateway below is the operational boundary for a value whose
concrete callable contract has been erased to `Function`, or for VM transport
that intentionally operates on a complete argument shape. Such erased
activation performs the checked entry/result behavior required by
[Typed Dispatch](../dispatch/typed-dispatch.md).

- **FUN-TYPED-DIRECT.** Typed concrete Function subclasses activate through
  their concrete callable contracts.
- **FUN-ERASED-CHECKED.** Activation through erased `Function` is an explicit
  checked boundary.
- **FUN-NO-DOUBLE-DISPATCH.** Typed activation does not first enter an erased
  Function gateway and then redispatch to the typed capability.

## The common Function call gateway

All concrete Function kinds share one complete-shape call gateway:

```telos
call(***arguments)
```

This is a rest-capable Method on the abstract `Function` root.

Ordinary value application still produces its natural exact `call` selector.

For example:

```telos
f()
f(value)
f(to: destination)
f(value, to: destination)
```

request respectively:

```text
call()
call(_)
call(to)
call(_,to)
```

Ordinary dispatch first performs exact lookup across the eligible hierarchy.

When no exact `call` implementation handles that shape, the Function root's complete-rest:

```text
call(***)
```

accepts the complete shape under `SEL-EXACT-FIRST` and enters the common Function gateway.

The gateway then delegates to the concrete Function semantics.

This design means Function descendants do not require a synthesized finite set of:

```text
call()
call(_)
call(_,_)
call(_,label)
...
```

Methods merely to receive arbitrary call shapes.

### The Function call family is final

The common `call` routing family is part of the sealed Function abstraction.

Concrete Function descendants do not replace it with their own competing `call` overload family.

Their callable differences are expressed by the semantics of their concrete Function representation after the common gateway has transported the call shape.

This finality applies to the core Function hierarchy.

It does not restrict an ordinary user class outside `Function` from defining its own `call` Methods as part of the open call protocol.

## Transport is not acceptance

The Function gateway can receive a complete argument shape without promising that the concrete Function accepts that shape.

**Invariant — `FUN-TRANSPORT-NOT-ACCEPTANCE`**

> Reaching the common `Function#call(***arguments)` gateway transports the complete argument shape; it does not imply that the concrete Function accepts that shape.

For example, a Closure with one positional parameter:

```telos
const f = |value| { value }
```

may receive a labeled call shape through the common Function gateway, but the Closure parameter model rejects a non-empty labeled lane.

Similarly:

- a BoundMethod accepts only shapes permitted by its exact Method;
- an exact Family accepts only the exact selector capability it retains;
- a pattern Family accepts only candidate selectors matching its pattern;
- a FrozenFamily routes only through its captured snapshot.

Transport and acceptance are therefore separate semantic stages.

The argument-shape model and callable-specific parameter acceptance are defined in [Arguments and Parameters](arguments.md).

## Complete forwarding with `call(with:)`

`Function` provides complete-product forwarding through the exact selector:

```telos
function.call(with: arguments)
```

with the semantic equivalence:

```telos
function.call(with: arguments)
```

≡

```telos
function(***arguments)
```

`arguments` must be a complete argument product as defined by [Arguments and Parameters](arguments.md):

```text
Unit
    empty complete shape

Tuple
    complete positional + labeled shape
```

`call(with:)` is not a List-based positional calling convention.

It does not:

- flatten labels;
- reorder labels;
- invent a second parameter binder;
- bypass concrete Function acceptance;
- bypass ordinary Function result/error semantics.

It is a convenience surface for feeding an already-materialized complete product through the same Function application machinery.

### `call(with:)` belongs to Function

The canonical `call(with:)` operation is a final exact member of the sealed Function abstraction.

Because value application is itself `call`, the exact selector `call(with)` is reserved on core `Function` values for complete-product forwarding. Thus `function(with: arguments)` and `function.call(with: arguments)` select this forwarding operation rather than treating `with` as an underlying callable label.

An ordinary user object outside the core `Function` hierarchy may still define its own `call(with:)`; that is ordinary open call-protocol behavior rather than inheritance of the Function forwarding gateway.

- **FUN-CALL-WITH-FINAL.** The canonical Function `call(with:)` forwarding operation is final and cannot be replaced by concrete Function representations.
- **FUN-CALL-WITH-RESERVED.** On core Function values, exact selector `call(with)` denotes complete-product forwarding.

## Argument shape through Function application

Function application preserves the complete argument shape defined in `arguments.md`.

For:

```telos
f(1, to: point, debug: true)
```

the Function receives structurally:

```text
positionals:
    1

labeled:
    to: point
    debug: true
```

A Function gateway must not flatten that into:

```text
[1, point, true]
```

or erase:

```text
to
debug
```

because concrete Function acceptance may depend on those labels.

`ARG-COMPLETE-SHAPE-PRESERVED` therefore applies to Function transport.

## Concrete acceptance

After common Function transport, each concrete Function kind applies the acceptance rules appropriate to what it represents.

### Closure

Closure acceptance is defined by its Closure parameter shape.

Current Closure parameters are positional-only, with optional terminal positional rest.

A non-empty labeled lane is rejected.

### BoundMethod

BoundMethod acceptance is the underlying exact Method's parameter acceptance.

The Method identity is already selected, so acceptance does not choose another Method by runtime value type.

### Family

Family first applies the exact selector or selector-pattern capability retained by the Family.

If admitted, it routes the resulting operation according to [Typed Callable Capabilities](../dispatch/typed-callables.md).

### AssociatedFamily

AssociatedFamily validates the requested call shape against its retained
associated `FamilySpec` and typed associated fragment, then performs the
ordinary associated route/generic selection owned by
[AssociatedFamily](../dispatch/associated-family.md).

No instance receiver is synthesized, and Function transport does not reinterpret
associated activation as class-object or module dispatch.

### DynamicFamily

DynamicFamily activation is the explicit checked live-family boundary defined
by [Typed Callable Capabilities](../dispatch/typed-callables.md). Erased
Function transport does not weaken or duplicate those entry/result checks.

### FrozenFamily

FrozenFamily selects only among the concrete reflected Methods in its snapshot according to the snapshot's routing semantics.

It does not replace that snapshot with a live capture of the receiver's current family.

## Function results

A successful ordinary Function application evaluates to the result produced by the concrete callable activation.

For:

```telos
const result = f(arguments)
```

`result` is the value returned by `f`'s activation if execution completes normally.

If the callable raises or otherwise transfers control abnormally, that transfer propagates instead of producing a normal result.

Source constructs with explicitly different result semantics remain governed by their own specifications. In particular, assignment syntax produces `Unit` under `ARG-ASSIGNMENT-UNIT` even when its underlying Setter Method has another callable return contract.

## Function is abstract and its representation hierarchy is closed

`Function` cannot be directly instantiated.

User code does not extend the set of core Function representation classes by subclassing `Function`.

The concrete core categories:

```text
Closure
BoundMethod
Family
AssociatedFamily
DynamicFamily
FrozenFamily
Proceed
```

are the language-defined complete Function representations.

All seven are VM-owned classes within the sealed Function hierarchy. Typed interception creates `Proceed`; user code cannot add another representation by subclassing `Function`.

`AnyFamily` and `AnyFrozenFamily` are deliberate standard-library erasure wrappers, not additional core Function representations. `AnyFamily` may expose its retained bound Family through the existing erased `Function` boundary; `AnyFrozenFamily` erases an unbound frozen inventory and therefore is not itself a complete Function. No `AnyMethod` representation exists: executable erased exact Methods are `DynamicMethod`, while `MethodDescriptor` is observation-only.

This closure of the representation hierarchy does not make callability closed.

User code remains free to implement the open `call` protocol on ordinary classes.

The distinction is:

```text
Function representation hierarchy
    closed

call message protocol
    open
```

This allows the language to give the core Function categories precise semantics without reserving application syntax exclusively for them.

## Function and static callable types are different concepts

The runtime class `Function` does not imply one universal static callable signature.

Different Function values may accept different:

```text
positional counts
label sequences
rest shapes
selector capabilities
return types
generic environments
```

Likewise, an ordinary object may be statically known to answer a particular `call` selector without being an instance of runtime class `Function`.

Callable type formation, variance, generic inference, higher-rank behavior, and Family callable typing belong to the type-system specification.

This document defines runtime/value application semantics, not a universal function type.

## Reflection boundary

The fundamental Function contract specified here is:

```text
value application through call
complete-shape Function gateway
complete forwarding through `call(with:)`
concrete Function acceptance
```

A single scalar `arity` is not sufficient to describe every Function capability:

- labeled shapes make total argument count insufficient;
- rest-capable callables accept multiple shapes;
- pattern Families can route multiple selectors;
- FrozenFamily can represent multiple captured Methods.

Likewise, a generic scalar `name` does not define callable identity for every Function category.

Any legacy or convenience reflective accessors named `arity` or `name` must therefore not be used as the semantic definition of Function callability or shape acceptance.

Structured callable reflection belongs to [Typed Callable Capabilities](../dispatch/typed-callables.md).

## Function access and authority

The common Function gateway is routing machinery, not an authority boundary that grants new privileges.

Where a concrete Function ultimately enters a Method or target send, the access rules of [Typed Dispatch](../dispatch/typed-dispatch.md) apply.

In particular:

- BoundMethod activation must respect the access semantics of its exact Method;
- Family activation preserves caller authority as specified by [Typed Callable Capabilities](../dispatch/typed-callables.md);
- FrozenFamily activation must not gain authority merely because the snapshot was captured elsewhere.

The gateway itself must not convert an access violation into a message miss.

## Calling non-Function values

Because application uses the open `call` protocol, a non-Function value can still be successfully applied when ordinary dispatch resolves the requested `call` operation.

Conversely, a value that is neither a Function nor an object whose behavior accepts the requested `call` selector cannot be applied successfully.

Application failure follows ordinary dispatch semantics, including exact/rest lookup and terminal message-miss behavior where applicable.

The error is not “not a Function” merely because the receiver's runtime class is outside the Function hierarchy; what matters for open protocol application is whether the requested `call` operation can be performed.

## Invariants defined by this specification

The following coded invariants are defined here because they establish the two central laws that other callable specifications rely upon.

**`FUN-APPLICATION-CALL`**

> Applying a resolved value with `(...)` performs the corresponding `call` operation with the same argument shape.

**`FUN-TRANSPORT-NOT-ACCEPTANCE`**

> Reaching the common `Function#call(***arguments)` gateway transports the complete argument shape; it does not imply that the concrete Function accepts that shape.

Argument transport remains governed by `ARG-COMPLETE-SHAPE-PRESERVED`; exact/rest resolution is governed by [Selectors](../dispatch/selectors.md); concrete Family/Method activation is governed by [Typed Callable Capabilities](../dispatch/typed-callables.md).
