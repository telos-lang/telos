# References

> **Status:** Draft normative specification  
> **Semantic ownership:** callable-reference expressions introduced by `&`: target selection, bound versus associated references, receiver evaluation, exact and pattern reference forms, and the relationship between selector specifications and the resulting callable capability.  
> **Related specifications:** [Selectors](../dispatch/selectors.md), [Typed Dispatch](../dispatch/typed-dispatch.md), [Typed Callable Capabilities](../dispatch/typed-callables.md).

A **callable reference** names behavior without performing that behavior.

Telos writes a callable reference by prefixing a selector-bearing member form with `&`:

```telos
&object.render(_)
&object.render(...)
&object.render...

&object.name
&object.name=(_)
&object.name=

&object[_, debug]
&object[...]=(_)

&Option::Some(_)
&Option::Some...
&Option::None
```

The selector form written after the final member operator determines the exact selector or selector pattern being referenced according to [Selectors](../dispatch/selectors.md). The `&` changes the operation from *perform this selector now* to *produce a first-class capability representing this selector specification*.

The resulting capability type is determined by [Typed Callable Capabilities](../dispatch/typed-callables.md): a statically typed bound reference produces `Family<P>`, an unbound instance reference produces `UnboundFamily<S,P>`, and a Dynamic bound reference produces `DynamicFamily`. Associated references produce `AssociatedFamily<P>` as specified by [AssociatedFamily](../dispatch/associated-family.md).

This specification owns reference syntax and acquisition evaluation only. It does not redefine Family/Method typing, route selection, snapshots, or Dynamic boundary semantics.

## Referencing rather than performing

The ordinary expression:

```telos
object.render(value)
```

performs the Method selector:

```text
render(_)
```

on `object`.

The reference expression:

```telos
&object.render(_)
```

does not perform `render(_)`. It produces a capability that retains the receiver and exact selector so that the operation can be performed later.

Likewise:

```telos
object.name
```

performs the Getter:

```text
name
```

whereas:

```telos
&object.name
```

references that Getter.

Similarly:

```telos
object.name = value
```

performs:

```text
name=(_)
```

while:

```telos
&object.name=(_)
```

references the exact Setter.

The same relationship applies to subscript selectors:

```telos
object[key, debug: true]
&object[_, debug]

object[key, debug: true] = value
&object[_, debug]=(_)
```

The selector specification in a reference contains shape, not operand expressions. `_`, labels, `...`, and accessor-pattern punctuation describe the selector capability being referenced; they are not evaluated as ordinary arguments.

## Selector shape is preserved

A callable reference does not erase the selector distinctions established by [Selectors](../dispatch/selectors.md).

These references are therefore distinct:

```telos
&object.value
&object.value()
&object.value=(_)
&object.value(_)
```

They refer respectively to:

```text
value       Getter
value()     Method
value=(_)   Setter
value(_)    Method
```

The `&` operator does not infer a callable kind from arity and does not collapse Getter/Method or Setter/Method identities.

Likewise:

```telos
&object.value(...)
```

is Method-pattern-shaped, while:

```telos
&object.value...
```

references the complete named selector family for base `value`.

The difference originates in selector semantics and is preserved by reference construction.

## Bound references

A **bound reference** uses ordinary dot or subscript member syntax on a receiver expression:

```telos
&object.render(_)
&object.render...
&object.name
&object.name=
&object[...]
&object[...]=(_)
```

The receiver expression is evaluated when the reference is constructed and the resulting receiver is retained by the Family.

For example:

```telos
const renderer = &makeRenderer().render(_)
```

evaluates:

```telos
makeRenderer()
```

at reference construction time, exactly once.

It does not defer `makeRenderer()` until the Family is later called.

**Invariant — `REF-RECEIVER-ONCE`**

> A bound callable reference evaluates its receiver expression exactly once when the reference is constructed and retains that resulting receiver for later Family activation.

This applies equally when the receiver expression itself contains calls or other ordinary evaluation:

```telos
&Router().route(_)
```

means conceptually:

```telos
const receiver = Router()
const reference = &receiver.route(_)
```

It does not mean:

```text
take a reference to Router()
then send route(_) to that reference
```

## Unbound instance references

An unbound instance reference names behavior on a receiver type/surface without
capturing a receiver:

```telos
&Shape#area
&Renderer#render(_)
&Router#route(...)
```

For static receiver type/surface `S` and selector specification `p`, this
forms the `UnboundFamily<S, Pick<S,p>>` capability defined by
[Typed Callable Capabilities](../dispatch/typed-callables.md).

No receiver expression is evaluated at acquisition. Later `bind(receiver)`
supplies a receiver of the required `S` while preserving live virtual
dispatch.

`#` in this form separates the receiver type/surface from the instance
selector specification. It is distinct from associated/type-member `::`
references.

- **REF-UNBOUND-NO-RECEIVER.** An unbound reference captures selector fragment
  and acquisition authority but no receiver value.
- **REF-UNBOUND-TYPED.** A static unbound exact selector must be understood by
  `S`; a broad pattern may select an empty fragment as allowed by the family
  specification.

## Lexical module-function references

When an unqualified callable reference resolves to a module function, it uses the
lexically enclosing module value as its bound receiver:

```telos
const exactClamp = &clamp(_, min: _, max: _)
const clampMethods = &clamp(...)
const clampFamily = &clamp...
```

The reference preserves the ordinary exact-selector, selector-pattern, or whole-family
specification written after `&`. It produces an ordinary bound `Family` as specified in
[Typed Callable Capabilities](../dispatch/typed-callables.md); it does not introduce a module-function-specific callable value.
The module value is captured when the reference is constructed, as for any explicitly
bound reference.

An unqualified reference inside the defining module may target its internal functions.
When a reference crosses a module boundary through an imported or qualified module, its
candidate exact selectors are filtered by that module's exported callable routes. Pattern
and whole-family references retain their ordinary selector semantics over the filtered
set; they cannot expose an unexported sibling selector.

Constructing the reference does not invoke `clamp`, perform a send to probe its current
Method, or freeze a concrete Method. Family activation later uses the ordinary live
bound-receiver rules. An ordinary unqualified call such as `clamp(value)` remains a
function call and does not create a `Family`; the `&` is required to construct that
capability.

## The final member is the reference target

A reference expression may contain an arbitrarily rich receiver expression before its final member selector.

In:

```telos
&service.registry.current().route(_, debug)
```

the receiver expression is:

```telos
service.registry.current()
```

and the reference target is the final selector:

```text
route(_,debug)
```

Everything before that final selector component is evaluated according to ordinary Telos expression semantics.

This rule allows references to compose naturally with ordinary member access without requiring parentheses around every receiver expression.

## Construction does not perform receiver behavior

Constructing a callable reference never performs the referenced operation and
never invokes `doesNotUnderstand` merely to discover whether the reference is
valid.

For a **statically typed** receiver, validity is decided from the static
viewer-relative surface:

- an exact reference requires the surface to satisfy
  `Understands<Sel>`; a compatible symbolic rest declaration counts;
- a broad pattern reference forms its `Pick` fragment and may legally be
  empty;
- acquisition obeys ordinary access/viewer rules.

Thus, if statically typed `object` does not understand
`#notDefined(_)`, this is a compile error:

```telos
&object.notDefined(_)
```

The compiler does not send `notDefined(_)` to test this fact.

For a **Dynamic** receiver, a bound reference produces `DynamicFamily`.
Construction still does not probe by sending the referenced operation; later
activation is the explicit checked Dynamic boundary.

Constructing a static exact reference also does not freeze a concrete
implementation. It proves/acquires the selector fragment; live Family
activation remains live.

**Invariant — `REF-CONSTRUCTION-NONPERFORMING`**

> Constructing a callable reference must not perform the referenced operation.

- **REF-EXACT-PRESENT.** Static exact reference acquisition requires
  `Understands<Sel>` under the acquisition viewer.
- **REF-PATTERN-EMPTY-OK.** Static broad pattern acquisition may form an empty
  extension fragment.
- **REF-DYNAMIC-NO-PROBE.** DynamicFamily construction does not send the
  referenced selector as a capability-existence probe.

## Exact references

An **exact reference** names one exact selector.

Examples:

```telos
&object.name
&object.name=(_)

&object.refresh()
&object.render(_)
&object.render(_, debug)

&object[_]
&object[_, debug]
&object[_, debug]=(_)

&object.+(_)
&object.==(_)
```

Each selector is interpreted according to canonical selector identity.

For example:

```telos
&object.render(_, debug)
```

references:

```text
render(_,debug)
```

It does not match every Method named `render`.

Likewise:

```telos
&object[_, debug]=(_)
```

references exactly:

```text
[_,debug]=(_)
```

and not another SubscriptSet shape such as:

```text
[_]=(_)
[_,mode]=(_)
```

Exact reference construction preserves the exact selector. The resulting Family's later activation behavior is defined in [Typed Callable Capabilities](../dispatch/typed-callables.md).

## Pattern references

A reference may name a selector pattern rather than one exact selector.

Method-pattern examples:

```telos
&object.render(...)
&object.render(_, ...)
&object.render(..., debug)
&object.render(_, ..., debug)
```

Whole named-family references:

```telos
&object.render...
&object.value...
&object.+...
```

Named accessor references:

```telos
&object.value=
```

Subscript-pattern references:

```telos
&object[...]
&object[_, ...]
&object[..., debug]

&object[...]=(_)
&object[_, ..., debug]=(_)

&object[...]=
&object[_, ..., debug]=
```

The structural meaning of each pattern is defined in [Selectors](../dispatch/selectors.md). Reference construction retains that selector predicate as the capability specification.

A pattern reference does not enumerate the receiver's current Methods at construction time.

For example:

```telos
const routes = &router.route(...)
```

means:

```text
retain router
retain selector pattern route(...)
```

rather than:

```text
snapshot every currently installed route Method
```

How that predicate is applied later belongs to [Typed Callable Capabilities](../dispatch/typed-callables.md).

## Whole-family references

A trailing `...` after a named base references the complete named selector family for that base:

```telos
&object.value...
```

The referenced selector predicate includes the named kinds defined by the selector specification:

```text
Getter
Setter
Method
```

It does not include subscript selectors merely because the same receiver also defines subscript behavior.

Whole-family syntax is different from a Method wildcard:

```telos
&object.value...       // complete named base family
&object.value(...)     // Method selectors only
```

That distinction remains visible in the resulting Family.

## Accessor references

Accessor-pattern syntax references accessor kinds without including Methods.

For a named base:

```telos
&object.value=
```

references the Getter and Setter selectors of base `value`.

It can therefore cover:

```text
value
value=(_)
```

but not:

```text
value()
value(_)
```

For the subscript base:

```telos
&object[...]=
```

references both:

```text
SubscriptGet
SubscriptSet
```

subject to the written structural pattern.

The Family specification defines how getter-like and setter-like activation is requested from such a capability.

## Operator references

Operator Methods use the same `&` mechanism as other named Method selectors.

Examples:

```telos
&object.+(_)
&object.+(from)
&object.+(...)
&object.+...
```

An exact operator reference preserves Method identity.

A binary operator expression such as:

```telos
a + b
```

may participate in bilateral operator semantics defined by [Typed Dispatch](../dispatch/typed-dispatch.md), but:

```telos
&a.+(_)
```

is simply an exact reference to Method selector `+(_)`.

## Associated references

A callable reference may use `::` to reference behavior associated with an owner:

```telos
&Option::Some(_)
&Option::Some(...)
&Option::Some...

&Parser::parse(_)
&Parser::parse(...)

&Option::None
```

The portion before `::` identifies the associated lookup owner. The selector specification after the associated name determines the callable capability being requested.

Associated reference syntax does not turn `::` into class-side message dispatch.

For example:

```telos
&Fiber()
```

is a bound reference to ordinary Method `new()` on the class object `Fiber`.

By contrast:

```telos
&Owner::member(_)
```

requests an associated callable reference from `Owner`.

### Associated lookup surfaces

An associated name may expose different semantic surfaces, such as a type, a
type-level member, a value, and callable behavior. Type-level projection is
not a callable reference and is governed by [Type Members](../../../specs/type-members.md).

These forms are therefore not interchangeable:

```telos
Owner::member
&Owner::member
Owner::member(...)
&Owner::member...
```

Bare:

```telos
Owner::member
```

requests the associated value or type-member surface according to the resolved
declaration. It does not request runtime callable behavior.

A callable reference requests the callable capability selected by the written selector shape.

A direct invocation:

```telos
Owner::member(...)
```

requests associated callable selection and invocation.

A whole-family reference:

```telos
&Owner::member...
```

requests the complete associated callable family for that base.

Failure to resolve one surface must not be silently repaired by substituting another surface.

In particular, the existence of a payload constructor:

```telos
Option::Some(value)
```

does not imply that bare:

```telos
Option::Some
```

is a value.

Likewise, bare associated value lookup does not implicitly produce:

```telos
&Option::Some...
```

## Associated exact callable references

Where an associated declaration exposes a callable matching an exact selector, `&` may reference that exact member:

```telos
&Option::Some(_)
&Parser::parse(_, mode)
```

The capability retains the associated callable identity under the owner rather than creating a bound receiver send.

For a variant payload constructor:

```telos
data Option<T> {
  Some(_ value: T)
}
```

the expression:

```telos
&Option::Some(_)
```

references the exact constructor callable shape.

It does not construct a `Some` value until the resulting capability is activated.

A whole-family constructor reference remains available:

```telos
&Option::Some...
```

when the complete constructor family is desired.

## Associated singleton values and Getter references

A declaration may expose a canonical associated singleton value.

For example, a singleton variant may support:

```telos
Option::None
```

as the canonical singleton value.

The callable reference:

```telos
&Option::None
```

does not evaluate to that value directly.

It references the exact Getter-shaped associated capability whose activation yields the canonical value.

Thus:

```telos
const noneValue = Option::None
const noneCapability = &Option::None
```

produce semantically different values.

The first is the singleton.

The second is an AssociatedFamily capability.

The corresponding AssociatedFamily may later be activated through its Getter API:

```telos
noneCapability.get()
noneCapability.value
```

as specified in [AssociatedFamily](../dispatch/associated-family.md).

The capability is not silently converted into a nullary Method call:

```telos
noneCapability()
```

remains Method-kind activation and must not fall back to the Getter merely because both require no structural selector slots.

## Nullary constructors are not singleton Getter references

A nullary constructor and a singleton associated Getter remain different semantics.

If a declaration exposes a nullary constructor:

```telos
Variants::Nullary()
```

the exact constructor reference is Method-shaped:

```telos
&Variants::Nullary()
```

or the whole constructor family may be referenced:

```telos
&Variants::Nullary...
```

This does not by itself imply that:

```telos
Variants::Nullary
```

is an associated singleton value, nor that:

```telos
&Variants::Nullary
```

is a valid Getter reference.

Conversely, an associated singleton Getter such as:

```telos
&Option::None
```

does not automatically become an explicit nullary constructor.

The associated declaration determines which surfaces exist.

## Applied and generic owners

An associated reference may begin from a generic declaration or an applied owner where the type system permits associated lookup:

```telos
&Option::Some...
&Option<Int>::Some(_)
```

Specializing the owner constrains the environment in which the associated callable is interpreted. It does not create a new selector identity.

The selector:

```text
Some(_)
```

remains structurally the same selector under `SEL-STRUCTURAL-IDENTITY`; the associated owner contributes type and declaration context outside the selector itself.

Generic inference, constructor-local generics, GADT result refinement, and callable typing belong to the type-system specifications. This document requires that reference construction preserve the associated owner context rather than erasing it into the selector.

## Reference construction and access

A bound reference does not authorize or select a concrete target Method at construction time merely because the referenced selector exists.

Access control is enforced when behavior is selected or activated according to [Typed Dispatch](../dispatch/typed-dispatch.md) and the specific Family route.

Associated references may be subject to declaration-level visibility or semantic accessibility during associated resolution. Such static resolution does not violate `REF-CONSTRUCTION-NONPERFORMING`: checking whether an associated declaration is available is not the same as invoking the referenced callable.

The important separation is:

```text
reference construction
    establish receiver/owner + selector specification

Family activation
    route the capability and perform behavior
```

## References are not reflected Methods

A callable reference does not mean:

```text
look up a Method object now
```

For a bound exact reference:

```telos
const render = &object.render(_)
```

the resulting value is a Family capability, not a `Method` reflection object and not a `BoundMethod`.

This distinction matters under behavior replacement:

```telos
const render = &object.render(_)

// render(_) implementation changes

render(value)
```

The Family rules determine which implementation is selected on activation. Reference construction itself did not freeze a Method.

Likewise, a pattern reference:

```telos
&object.render(...)
```

is not an immutable `UnboundFrozenFamily` snapshot.

## Invalid references

A callable reference is invalid when its target does not form a valid reference expression or its selector specification is invalid.

Examples include invalid selector shape:

```telos
&object.route(debug, _)
```

or invalid setter form:

```telos
&object.value=(_, _)
```

An associated reference may also be invalid because the requested associated callable surface does not exist or is not accessible.

Reference syntax must not recover from such failures by changing selector kind.

For example:

```telos
&object.value
```

must not be reinterpreted as:

```telos
&object.value()
```

when no Getter exists.

Likewise:

```telos
&Owner::member
```

must not silently become:

```telos
&Owner::member...
```

when only a constructor or Method family exists.

## Invariants defined by this specification

The following coded invariants are defined here because they constrain reference construction across independent selector shapes and are directly observable.

**`REF-RECEIVER-ONCE`**

> A bound callable reference evaluates its receiver expression exactly once when the reference is constructed and retains that resulting receiver for later Family activation.

**`REF-CONSTRUCTION-NONPERFORMING`**

> Constructing a callable reference must not perform the referenced operation.

Rules concerning exact selectors, selector patterns, setter shape, and kind distinctions remain owned by [Selectors](../dispatch/selectors.md) and are not duplicated under new reference-specific invariant names.
