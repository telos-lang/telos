# Planned Telosdoc — callables and dispatch

These declarations form the developer-facing vocabulary for first-class calls, reflection, dynamic sends, selector families, and typed interception. Public comments must explain the semantic role first; compiler-derived evidence machinery belongs on advanced associated traits or implementation documentation.

## `Selector`

````telos
/// Identifies one exact message shape used for dispatch and reflection.
///
/// A selector records the member base, operation kind, and ordered argument
/// slots that distinguish one callable surface entry from another.
///
/// Examples of distinct selectors include a getter, setter, method, and
/// subscript operation even when they share related source names.
///
/// ## When to use
///
/// Most source code uses ordinary member syntax and does not construct
/// selectors directly. Use `Selector` when reflecting over methods, building
/// messages, performing dynamic dispatch, or selecting callable families.
///
/// Selector identity is structural: the base, kind, positional slots, and
/// labels together determine the exact selector.
export const intrinsic data Selector internal(...)
````

High-value members:

````telos
/// Parses canonical selector text.
///
/// @returns The exact selector, or `SelectorSyntaxError` when `text` is not
/// valid canonical selector syntax.
native Self.parse(_ text: String) -> Result<Selector, SelectorSyntaxError>

/// Returns canonical selector text.
///
/// Parsing this text reconstructs the same exact selector.
native toString -> String

/// Returns the number of argument slots represented by this selector.
arity -> Int
````

## `SelectorPattern`

````telos
/// Describes a set of selectors for reflective lookup and family acquisition.
///
/// Unlike [`Selector`], which names one exact message shape, a
/// `SelectorPattern` may match multiple related selectors by base, arity, or
/// slot structure.
///
/// Use a pattern when an operation intentionally targets a selector family
/// rather than one exact selector.
export native data SelectorPattern internal()
````

## `Message<TSel, A, R>`

````telos
/// A first-class invocation value carrying a selector, arguments, and expected result type.
///
/// `Message<TSel, A, R>` reifies what the caller knows about one send:
///
/// - `TSel` identifies the selector;
/// - `A` describes the complete argument pack;
/// - `R` describes the result expected by the caller.
///
/// Messages are useful when an invocation is captured, forwarded, inspected,
/// or handled dynamically without discarding its typed call shape.
///
/// ## Construction and sending
///
/// Constructing a message checks that its argument pack has the shape
/// required by the selector. Sending the message checks the produced result
/// against the expected result type carried by `R`.
///
/// Use [`AnyMessage`] when those precise type indices are intentionally
/// erased for storage or generic reflection.
///
/// @typeparam TSel — Exact selector type carried by the message.
/// @typeparam A — Complete argument-pack type.
/// @typeparam R — Result type expected by the caller.
intrinsic data Message<TSel <: Selector, A <: Pack<***: Any>, R> internal(...)
````

High-value members:

````telos
/// Creates a checked message for `selector` and `arguments`.
///
/// @returns A message when the argument-pack shape matches the selector;
/// otherwise `ArgumentError`.
Self(for selector: TSel, with arguments: A) -> Result<Message<TSel, A, R>, ArgumentError>

/// Decodes the arguments as the exact pack type `B`.
///
/// @returns The typed argument pack, or `TypeError` when an argument is
/// incompatible with the requested pack type.
native decode<B <: Pack<***: Any>>() -> Result<B, TypeError>

/// Sends this message to `receiver` and returns the caller-expected result.
native send(to receiver: Any) -> R
````

## `Function`

````telos
/// The common base class of first-class callable objects.
///
/// `Function` values can be invoked independently of the source construct
/// that produced them. Closures, bound methods, selector families, and
/// continuations are all callable values.
///
/// Use `Function` when an API needs a runtime callable without preserving a
/// more specific callable kind. Prefer a typed callable signature where the
/// parameter and result types should remain statically visible.
export primitive abstract base class Function is Object { ... }
````

## `Closure`

````telos
/// A first-class callable that captures its surrounding lexical environment.
///
/// A closure may reference values from the scope in which it was created, and
/// those captures remain available when the closure is invoked later.
///
/// Use closures for local callbacks and deferred behavior. Use [`Method`] or
/// [`BoundMethod`] when reflecting over behavior declared on a class.
export primitive class Closure is Function { ... }
````

## `Method<H, Sel, F>` and `BoundMethod`

````telos
/// A reflected method implementation declared by a behavior.
///
/// `Method` describes a callable implementation before a receiver is bound.
/// It exposes the declaring holder, exact selector, source signature,
/// implementation kind, finality, constness, attributes, and other reflective
/// metadata.
///
/// Call `bind(receiver)` to obtain a [`BoundMethod`] that behaves as a normal
/// first-class [`Function`].
///
/// A reflected method is not the same as a selector family: a method denotes
/// one concrete implementation, while a family represents live dispatch over
/// a selector domain.
export primitive class Method<H, Sel: Selector, F> is Object { ... }

/// A method bound to one receiver and usable as a first-class callable.
///
/// Binding fixes the receiver while preserving normal invocation behavior for
/// the reflected method.
export primitive class BoundMethod<H, Sel: Selector, F> is Function {}
````

## `Protocol`

````telos
/// Describes a callable surface that can be used as a typed dispatch contract.
///
/// A protocol identifies a set of selectors and call shapes rather than an
/// object representation. It is used to constrain selector-family
/// capabilities, interception, proxies, and other APIs that operate over
/// callable surfaces.
///
/// Protocol surfaces may be transformed or restricted while preserving the
/// call contracts visible to generic code.
export trait Protocol {}
````

Production note: the current source comments expose compiler ownership and projection mechanics immediately. Those details belong on the specific advanced projections, not in the top-level public explanation of what a protocol means.

## `Family<P>`

````telos
/// A live callable capability over a selector family bound to one receiver.
///
/// A `Family<P>` represents a set of messages that may be sent through the
/// captured receiver under protocol `P`. Invocation uses normal live dispatch,
/// so later behavior changes that are visible to the receiver remain visible
/// through the family.
///
/// The family captures **capability and receiver**, not one frozen method
/// implementation.
///
/// ## When to use
///
/// Use a family when code needs a first-class reference to a related set of
/// members rather than one exact bound method. Use [`Method`] or
/// [`BoundMethod`] when a specific implementation is the object of reflection.
///
/// Restriction may narrow the callable surface but cannot grant selectors
/// that were not part of the acquired capability.
export primitive class Family<+P> is Function where P |= Protocol { ... }
````

## `UnboundFamily<S, P>`

````telos
/// A selector-family capability that has not yet been bound to a receiver.
///
/// `UnboundFamily<S, P>` retains the acquired callable surface but no receiver.
/// Bind it to a value of type `S` to obtain a live [`Family<P>`].
///
/// Use this form when the callable capability should be selected before the
/// target object is known.
export primitive class UnboundFamily<-S, +P> is Object { ... }
````

## `AssociatedFamily<P>`

````telos
/// A callable capability over an associated (`::`) selector family.
///
/// Unlike an instance [`Family`], an `AssociatedFamily` targets behavior
/// associated with a type or class-side surface and therefore does not retain
/// an instance receiver.
///
/// Use it when associated constructors, cases, singleton getters, or other
/// associated callable members must be passed or reflected as one capability.
export primitive class AssociatedFamily<+P> is Function where P |= Protocol { ... }
````

## `Invocation<S, Site, Arm>`

````telos
/// The typed context for one intercepted call.
///
/// An `Invocation` exposes the initiating selector, checked arguments, fixed
/// type arguments, and the selected call contract. It also provides controlled
/// ways to continue the send or forward it to another target.
///
/// `proceed` starts a fresh live send under the selected arm's contract; it
/// does not simply call a captured implementation object.
///
/// Invocation values are supplied to interception handlers. Application code
/// normally receives them from the interception mechanism rather than
/// constructing them directly.
export primitive class Invocation<S, Site, Arm> is Object { ... }
````

## `Proceed<S, Arm>`

````telos
/// A repeatable first-class continuation for one selected call arm.
///
/// Each invocation starts a fresh live target send using the selected arm's
/// contract. The continuation may be stored or passed beyond the interception
/// handler that produced it.
export primitive class Proceed<S, Arm> is Function { ... }
````

## Editorial rules for dispatch documentation

- Explain `Selector` before `Message`, and `Method` before `Family`; that ordering matches the conceptual dependency.
- Do not expose semantic-layer evidence production, hidden receiver storage, world publication internals, VM authentication, or call-key proof machinery in entry-point comments.
- Do expose the distinction between **one exact implementation** (`Method`) and **live capability over a selector domain** (`Family`).
- Do expose the distinction between **exact selector** and **selector pattern**.
- For advanced traits such as `CallSite`, `Responds`, `Understands`, `Accepts`, and `Applies`, keep comments precise and formal because their primary audience is advanced generic/dispatch code.
- `Invocation.proceed` and `Proceed` must state that continuation is a fresh live send; that is user-observable interception semantics.