# Dispatch

> **Status:** Draft normative specification  
> **Semantic ownership:** resolution and performance of selector-identified operations: name-resolution boundary, receiver and operand evaluation, exact and rest lookup, access, misses, `doesNotUnderstand`, `super`, and ordinary dispatch on class objects.  
> **Related specifications:** [Selectors](selectors.md), [Arguments and Parameters](arguments.md), [Callable Values and Function](callable-values.md), [Methods](methods.md), [References](references.md), [Families](families.md), [Execution Contexts](execution-contexts.md), [Bottom Intrinsics](../bottom-intrinsics.md).

Dispatch answers one question:

> Given a receiver, an exact selector, and the values required by that operation, which behavior handles the operation and how is that behavior entered?

Selector identity is defined by [Selectors](selectors.md). Argument shape and expansion are defined by [Arguments and Parameters](arguments.md). Dispatch begins after those structures are known.

## Source operation and target resolution

An explicit receiver operation:

```telos
receiver.move(value, to: destination)
```

always dispatches on the value produced by `receiver`.

An unqualified call-like form:

```telos
helper(value)
```

is resolved before dispatch decides whether value application or an implicit receiver send is intended.

Resolution proceeds in this order ([Module Functions](functions.md)):

1. a lexical local value binding, by name: value application through the `call` protocol specified by [Callable Values and Function](callable-values.md);
2. a module function of the lexically enclosing module with the call's exact selector: a statically bound function call;
3. a module value binding (`let`/`const`), by name: value application;
4. if the surrounding context admits an implicit receiver, an ordinary Method send to that receiver.

Step 2 selects by exact selector rather than by name. When it matches and the enclosing class statically declares or inherits the same exact selector, the call is `call.ambiguous-implicit-receiver`.

Thus:

```telos
class Example {
  helper() { 10 }

  useMethod() {
    helper()          // implicit self.helper()
  }

  useValue() {
    const helper = || { 20 }
    helper()          // value application
  }
}
```

A lexical value binding therefore shadows an implicit receiver Method of the same source name. A module function shadows nothing by name; it competes only for its exact selector.

**Invariant — `DSP-NAME-RESOLUTION-BEFORE-APPLICATION`**

> Whether `name(...)` is value application or an implicit receiver send is determined by name resolution before callable dispatch begins.

## Module-function dispatch and namespace fallback

A qualified call such as `math.clamp(value)` is an ordinary send to the module value.
Lookup begins at that value's compiler-generated behavior class `Module⟨math⟩` and follows
the normal superclass chain. The source kind determines whether that holder directly
inherits from `Module` or `Package` ([Module Functions](functions.md#the-module-class)).
For a module-function selector, external invocation additionally requires authorization by
the linked module export surface for that exact selector. A same-module caller with lexical
authority may call an unexported module function.

An exact module-function Method found on the module behavior hierarchy is invocable only
when the caller has lexical authority or the exact selector is exported. Failure of module
export authorization is an access failure, not a lookup miss. It MUST NOT fall through to
`doesNotUnderstand`, probe a same-named export binding, search a sibling selector, or widen
to a selector pattern. Ordinary Method visibility remains governed by `DSP-ACCESS-NOT-MISS`.

Module export fallback remains available for exposed values and child modules after
behavior lookup has a genuine miss. It does not replace or intercept an actual module
function Method. A statically resolved local or imported function call may use a direct
executable edge; local calls may target internal functions, while imported calls must target
an exact exported route. The optimization preserves the same selected callable and access
result.

## Evaluation order

For an explicit receiver operation, the receiver expression is evaluated first. Operand expressions are then evaluated exactly once in source order.

For:

```telos
receiver().send(first(), second(), debug: flag())
```

the observable order is:

```text
receiver()
first()
second()
flag()
dispatch and activation
```

Labeled-lane organization does not reorder expression evaluation.

For named assignment:

```telos
receiver().name = rhs()
```

the order is:

```text
receiver()
rhs()
Setter activation
```

For subscript assignment:

```telos
receiver()[row(), column(), debug: mode()] = rhs()
```

the order is:

```text
receiver()
row()
column()
mode()
rhs()
SubscriptSet activation
```

If evaluation of the receiver or an earlier operand does not complete normally, later operand expressions are not evaluated and target behavior is not activated.

**Invariant — `DSP-EVALUATION-ORDER`**

> An explicit receiver operation evaluates the receiver first and then each operand expression exactly once in source order before behavioral activation.

## Exact selector lookup

Ordinary dispatch starts with one exact selector.

Lookup begins at the runtime class of the receiver and proceeds through its superclass chain.

At each behavior, dispatch asks for the exact selector identity requested by the operation.

For example:

```telos
class Parent {
  render(_ value) { ... }
}

class Child is Parent {
  render(_ value, debug enabled) { ... }
}
```

a `Child` receiver still inherits:

```text
render(_)
```

because defining:

```text
render(_,debug)
```

does not replace another selector merely sharing the base name `render`.

Overriding is therefore per exact selector identity.

Likewise, these remain independent:

```text
value
value()
value=(_)
value(_)
```

Getter, nullary Method, Setter, and unary Method are not substitutes for one another.

## Exact lookup precedes rest lookup

Rest-capable Methods participate only after exact selector lookup has failed across the entire eligible hierarchy.

The lookup phases are:

```text
exact selector through receiver hierarchy
    ↓ complete miss
compatible rest-capable Method through the same hierarchy
    ↓ complete miss
terminal message miss
```

A compatible inherited exact Method therefore takes precedence over a rest-capable Method declared on a more-derived class.

**Invariant — `DSP-EXACT-BEFORE-REST`**

> Rest-capable lookup begins only after exact-selector lookup has failed across the complete eligible inheritance chain.

Once rest lookup begins, the nearest compatible rest-capable Method is selected according to the structural acceptance rules in [Arguments and Parameters](arguments.md).

Rest selection does not inspect runtime argument value types.

## Access is distinct from lookup failure

A Method may exist and be selected yet be inaccessible to the initiating caller.

That situation is an access violation, not a lookup miss.

Dispatch must not continue searching merely to evade the selected Method's visibility, and it must not invoke `doesNotUnderstand` as if the Method were absent.

**Invariant — `DSP-ACCESS-NOT-MISS`**

> Selecting inaccessible behavior produces an access violation; it must not be treated as an absent selector or forwarded to `doesNotUnderstand`.

Caller authority governs whether the selected Method may be entered. Once entered, the Method executes with its own lexical authority as described in [Execution Contexts](execution-contexts.md).

Forwarding gateways must preserve the original caller authority for the target access check.

## Named accessors and Methods remain distinct

A named read:

```telos
object.value
```

requests Getter selector:

```text
value
```

It does not fall back to:

```text
value()
```

A named assignment:

```telos
object.value = next
```

requests Setter selector:

```text
value=(_)
```

It does not fall back to unary Method:

```text
value(_)
```

The same distinction is preserved by callable references and Family activation.

The assigned value of Setter and SubscriptSet operations remains outside structural selector slots under `SEL-SETTER-VALUE-EXTERNAL`.

## Subscript dispatch

Subscript syntax is ordinary selector-based behavior, not a separate built-in collection lookup system.

```telos
object[key, default: fallback]
```

requests SubscriptGet:

```text
[_,default]
```

and:

```telos
object[key, default: fallback] = replacement
```

requests SubscriptSet:

```text
[_,default]=(_)
```

The receiver's hierarchy is resolved using the same exact-before-rest and access rules applicable to other selector kinds, subject to the declaration forms valid for subscript behavior.

Collection types and user-defined indexable objects participate by defining the corresponding selectors.

## Assignment result

The underlying Setter Method may have its own callable return contract.

Assignment syntax does not expose that Method return as the assignment expression's result.

After successful named or subscript Setter activation:

```telos
object.name = value
object[index] = value
```

the assignment expression evaluates to `Unit`.

If Setter execution does not complete normally, no `Unit` value is produced; the abnormal transfer propagates.

**Invariant — `DSP-ASSIGNMENT-UNIT`**

> After successful Setter or SubscriptSet activation, assignment syntax evaluates to `Unit` independently of the selected Setter Method's own return value.

## Lexical `super`

A `super` send keeps the current dynamic receiver but changes where lookup begins.

Inside a Method defined by `Child`:

```telos
super.render(value)
```

lookup begins above the Method's lexically defining holder rather than at the runtime class of `self`.

The selected ancestor Method still receives the original runtime receiver as `self`.

**Invariant — `DSP-SUPER-RECEIVER`**

> A lexical `super` send changes the lookup origin without replacing the runtime receiver.

The ordinary phase ordering still applies from the `super` origin:

```text
exact lookup
then rest lookup
then terminal miss
```

The lexical anchor belongs to the Method definition. Binding or exact-invoking that Method on another receiver does not move the anchor.

Inside a class initializer, `super(...)` is initializer selection rather than
an ordinary message send. It selects the matching primary construction product
of the direct parent and invokes its paired initializer on the current
receiver. `super.name(...)` selects the matching named parent initializer.
These forms are valid only in an initializer context, must satisfy the
parent-initialization ordering rules, and do not allocate a second object.
Outside that context, ordinary named `super.foo(...)` remains the lexical
super send defined above.

## Class objects use ordinary dispatch

A class is itself a runtime object and may receive ordinary messages.

```telos
class Factory {
  Self.new -> Int = 42
}

Factory.new()
```

is ordinary class-side dispatch; the selector name `new` carries no
construction privilege. Primary construction uses the class object's ordinary
`call(...)` selector (`Type(...)`); the selected callable's canonical
construction product determines whether invocation performs allocation and
initialization.

It is not Java-like static dispatch.

Associated/type-member lookup:

```telos
Option::Some(42)
```

is a different operation. `::` identifies an associated or type-level member
associated with a namespace-bearing owner and is not ordinary receiver-dot
dispatch. Type-level projections are resolved by the semantic type-member
model; they do not enter runtime message dispatch.

## Message misses

A terminal message miss occurs only after all applicable ordinary resolution phases have failed.

For ordinary Method dispatch:

```text
exact lookup misses
and
compatible rest lookup misses
```

An access violation is not a miss.

A Method that executes and raises is not a miss.

A Method that returns an ordinary sentinel value is not a miss unless another protocol explicitly defines that value as cooperative decline.
The reserved unsupported() call does not return a sentinel value; its
candidate-decline behavior is the private control protocol owned by
[Bottom Intrinsics](../bottom-intrinsics.md).

## `doesNotUnderstand`

A terminal ordinary message miss is forwarded to the receiver's `doesNotUnderstand(_)` behavior.

The forwarded message preserves the attempted operation:

- the exact selector;
- positional values;
- ordered labels and their values;
- for Setter/SubscriptSet, the assigned value as the assigned value of that operation.

The miss must not rewrite selector identity or invent a synthetic label for the Setter RHS.

`doesNotUnderstand` is a miss hook. It is not the implementation mechanism for:

```text
Family construction
Method reflection
MethodFamily capture
respondsTo / understands queries
exact Method invocation
```

**Invariant — `DSP-DNU-ONLY-ON-MISS`**

> `doesNotUnderstand` may be entered only for a genuine terminal message miss, never as an intentional reflection or callable-routing mechanism.

## Static and dynamically assembled sends

A call whose final argument shape is known statically and a call whose shape is assembled through `*`, `**`, or `***` enter the same dispatch model after shape construction succeeds.

If two operations have the same:

```text
receiver
exact selector
argument values
assigned value, where applicable
```

they follow the same lookup, access, rest, activation, and miss semantics regardless of how the call shape was constructed.

The implementation may use different internal machinery without changing dispatch behavior.

## Behavioral mutation

Ordinary dispatch observes the receiver's current behavior at the time the operation is performed.

Replacing, adding, or removing Methods may therefore affect later ordinary sends and live Family activation.

An implementation cache must be invalidated or versioned so that caching cannot make a previous Method or previous miss permanently observable after behavior changes.

How caches are represented belongs to runtime architecture.

## Invariants defined by this specification

**`DSP-NAME-RESOLUTION-BEFORE-APPLICATION`**

> Whether `name(...)` is value application or an implicit receiver send is determined by name resolution before callable dispatch begins.

**`DSP-EVALUATION-ORDER`**

> An explicit receiver operation evaluates the receiver first and then each operand expression exactly once in source order before behavioral activation.

**`DSP-EXACT-BEFORE-REST`**

> Rest-capable lookup begins only after exact-selector lookup has failed across the complete eligible inheritance chain.

**`DSP-ACCESS-NOT-MISS`**

> Selecting inaccessible behavior produces an access violation; it must not be treated as an absent selector or forwarded to `doesNotUnderstand`.

**`DSP-ASSIGNMENT-UNIT`**

> After successful Setter or SubscriptSet activation, assignment syntax evaluates to `Unit` independently of the selected Setter Method's own return value.

**`DSP-SUPER-RECEIVER`**

> A lexical `super` send changes the lookup origin without replacing the runtime receiver.

**`DSP-DNU-ONLY-ON-MISS`**

> `doesNotUnderstand` may be entered only for a genuine terminal message miss, never as an intentional reflection or callable-routing mechanism.
