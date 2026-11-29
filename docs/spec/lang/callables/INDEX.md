# Callables

Status: **authoritative index for Telos NEXT**, revised 2026-11-29.

This directory owns source-level callable construction and execution-context
semantics that are not themselves dispatch/type-system authorities.

The dispatch/type layer lives in
[`../dispatch/`](../dispatch/README.md). In particular, selector identity,
route sets, structural surfaces, Method/Family types, reflective callable
capabilities, Messages and interception are no longer duplicated here.

## Reading map

| Question | Canonical document |
|---|---|
| What is a selector? | [Dispatch / Selectors](../dispatch/selectors.md) |
| What argument shape does a call supply? What do `*`, `**`, and `***` mean? | [Arguments and Parameters](arguments.md) |
| How are route sets formed and selected? | [Dispatch / Route Sets](../dispatch/route-sets.md) |
| How are typed and Dynamic sends checked? | [Dispatch / Typed Dispatch](../dispatch/typed-dispatch.md) |
| What are Method, BoundMethod, Family, DynamicFamily, UnboundFrozenFamily, FrozenFamily and Behavior? | [Dispatch / Typed Callable Capabilities](../dispatch/typed-callables.md) |
| What is AssociatedFamily and how does `::` callable capture work? | [Dispatch / AssociatedFamily](../dispatch/associated-family.md) |
| How do proxies, interception, proceed, transformation and attenuation work? | [Dispatch / Typed Interception](../dispatch/typed-interception.md) |
| What does applying a resolved value mean? What is `Function`? | [Callable Values and Function](callable-values.md) |
| What is a top-level `fn`, and how does module behavior work? | [Module Functions and Module Behavior](functions.md) |
| What does a Closure capture and how does it return? | [Closures](closures.md) |
| How do positional and labeled Closure parameters work? | [Closure Labeled Parameters](closure-labels.md) |
| What does `&` mean and what capability does a callable reference acquire? | [References](references.md) |
| What are `self`, lexical `super`, callable authority and local `return`? | [Execution Contexts](execution-contexts.md) |
| What do the reserved bottom-producing forms mean? | [`unimplemented()`](../intrinsics/unimplemented.md), [`unsupported()`](../intrinsics/unsupported.md), [`unreachable()`](../intrinsics/unreachable.md) |

## Ownership split

The canonical model is:

```text
source call/reference syntax
    arguments.md
    references.md
    callable-values.md
    functions.md
    closures.md
    execution-contexts.md
              │
              ▼
semantic dispatch/type layer
    ../dispatch/selectors.md
    ../dispatch/surfaces.md
    ../dispatch/route-sets.md
    ../dispatch/typed-dispatch.md
    ../dispatch/typed-callables.md
    ../dispatch/associated-family.md
    ../dispatch/typed-interception.md
```

The source-level documents may describe how syntax produces one of those
semantic objects, but they do not define a second selector, route, Method,
Family, reflection or Dynamic-send model.

## Callable protocol and Function

Application syntax is an open protocol:

```telos
value(arguments)
```

After the callee expression resolves as a value, application performs the
corresponding `call` operation with the same argument shape.

An ordinary user class may define `call` without inheriting `Function`.

`Function` is the abstract core runtime category for complete first-class
callable values. The typed contracts of core callable capability subclasses,
including `BoundMethod`, `Family`, `AssociatedFamily`, `DynamicFamily`, `FrozenFamily` and `Proceed`,
are specified by the dispatch callable/interception documents. AssociatedFamily's dedicated semantics are owned by [Dispatch / AssociatedFamily](../dispatch/associated-family.md).

`Method` and `UnboundFrozenFamily` are not complete bound callable values because
they still require a receiver.

## Selector, rest and reference punctuation

The source systems remain distinct:

```text
...    selector-pattern / family-reference syntax
*      positional rest/spread
**     labeled rest/spread
***    complete rest/spread

.      runtime member/send syntax
::     associated/type-member syntax
&      callable reference/capability acquisition
```

`args...` is not argument-spread syntax.

Exact selector formation and rest declaration routes are owned by
[dispatch/selectors.md](../dispatch/selectors.md).

## Normative ownership rule

Each semantic fact has one primary owner.

- source syntax/construction belongs in this directory;
- dispatch and callable typing belongs in `../dispatch/`;
- class/value/finality semantics belongs in `../objects/`;
- VM stack layout, bytecodes, cache representation and migration plans are not
  language specification material.

Historical callable documents for selectors, Methods, BoundMethods, Families,
callable reflection and the former monolithic dispatch chapter have been
removed. Their surviving semantics are incorporated into the authorities
linked above.