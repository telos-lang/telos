# WIP — selectors and first-class messages

**Targets:**

- `packages/universe/src/selector.telos`
- `packages/universe/src/message.telos`

**Status:** first production-shaped draft

## `Selector`

### Module comment

````telos
//! First-class identities for dispatched operations.
//!
//! [`Selector`] names one exact operation shape. [`SelectorPattern`] matches
//! sets of exact selectors for reflection and callable-family acquisition.
````

### Supporting selector components

These declarations are small but form the public vocabulary of selector identity.

````telos
/// The base of a selector: either a named member or subscript syntax.
export const native data SelectorBase {
  /// A named member base.
  Named(_ name: Symbol)

  /// The subscript base.
  Subscript
}

/// The operation kind carried by an exact selector.
export const native data SelectorKind {
  Getter
  Setter
  Method
  SubscriptGet
  SubscriptSet
}

/// One argument slot in an exact selector.
///
/// Positional slots precede labeled slots. A setter's assigned value is not a
/// selector slot; it remains an argument of the call.
export const native data SelectorSlot {
  Positional
  Label(_ name: Symbol)
}
````

### Declaration comment

````telos
/// Identifies one exact operation shape used for dispatch and reflection.
///
/// A selector's identity is exactly its base, operation kind, and ordered
/// argument slots. Parameter types, generic arguments, route selection, and
/// implementation identity are not part of a selector.
///
/// For example, a getter, setter, method, subscript getter, and subscript
/// setter are distinct selector kinds even when related source spellings share
/// a base name.
///
/// Rest-capable declarations do not create wildcard selectors. Every actual
/// send still carries one exact selector.
///
/// ## When to use
///
/// Most source code uses ordinary member syntax and does not construct
/// selectors directly. Use `Selector` when reflecting over methods, building
/// messages, performing dynamic dispatch, or acquiring callable families.
export const intrinsic data Selector internal(
  base: SelectorBase,
  kind: SelectorKind,
  slots: PositionalPack<SelectorSlot>,
)
````

### `toString`

````telos
/// Returns the canonical text for this exact selector.
///
/// Passing this text to `Selector.parse` reconstructs the same selector.
native toString -> String
````

### `parse`

````telos
/// Parses canonical exact-selector text.
///
/// @returns The exact selector, or `SelectorSyntaxError` when `text` is not
/// valid selector syntax.
native Self.parse(_ text: String) -> Result<Selector, SelectorSyntaxError>
````

### `make`

````telos
/// Builds an exact selector from structural components.
///
/// The components are validated for legal slot order and compatibility
/// between the selector base and operation kind.
///
/// @returns The selector, or `SelectorFormationError` when the components do
/// not form a valid exact selector.
native Self.make(
  base: SelectorBase,
  kind: SelectorKind,
  slots: PositionalPack<SelectorSlot>,
) -> Result<Selector, SelectorFormationError>
````

### `symbol`, `baseName`, `arity`, `positionalCount`, `labels`

````telos
/// Returns the canonical interned symbol for this exact selector.
native symbol -> Symbol

/// Returns the named base, or `None` for a subscript selector.
baseName -> Option<Symbol>

/// Returns the number of structural argument slots in this selector.
///
/// A setter's assigned value is not included in this count.
arity -> Int

/// Returns the number of positional slots.
native positionalCount -> Int

/// Returns the selector's labeled slots in canonical order.
native labels -> PositionalPack<Symbol>
````

Do not expose the current `HASH-AGREE` invariant identifier in the public `hash` comment. A compact member comment is sufficient:

````telos
/// Returns a hash consistent with exact selector equality.
hash -> Int
````

## `SelectorPattern`

````telos
/// Describes a set of exact selectors for reflection and family acquisition.
///
/// Unlike [`Selector`], which identifies one exact operation, a
/// `SelectorPattern` may match multiple selectors by base, kind, arity, or
/// slot structure.
///
/// Patterns select or filter selector domains; they never change the identity
/// of an actual send.
export native data SelectorPattern internal()
````

### High-value pattern members

````telos
/// Coerces `value` to a selector pattern.
native Self.from(_ value: Dynamic) -> SelectorPattern

/// Tests whether `other` is an exact selector matched by this pattern.
native matches(_ other: Dynamic) -> Bool

/// Returns a canonical textual representation of this pattern.
native toString -> String
````

### Confirmed missing selector-pattern surface

The selector specification defines canonical pattern operations including:

```telos
SelectorPattern.parse(_)
SelectorPattern.exactly(_)
SelectorPattern.setters
SelectorPattern.subscriptSetters
SelectorPattern.everything
```

Current Universe source does not expose them. Worse, the runtime `Selector.parse` error for pattern syntax instructs callers to use `SelectorPattern.parse`, so the implementation currently points users at an unavailable API.

Do not document these operations as present until the source/runtime surface is completed. Production reconciliation should add the canonical pattern API or remove/replace the misleading runtime guidance.

---

## `Message<TSel, A, R>`

### Module comment

````telos
//! First-class typed message invocations.
//!
//! [`Message`] captures an exact selector, a complete argument pack, retained
//! route-generic arguments, and the result type expected by the caller.
````

### Declaration comment

````telos
/// A first-class invocation value carrying what the caller knows about a send.
///
/// `Message<TSel, A, R>` preserves three parts of the caller contract:
///
/// - `TSel` identifies the exact selector;
/// - `A` describes the complete positional and labeled argument pack;
/// - `R` is the result type expected by the caller.
///
/// A message may also retain already-fixed route-generic arguments. Once
/// fixed, those arguments remain part of the represented operation rather
/// than being silently inferred again.
///
/// Messages are useful when an invocation must be captured, forwarded,
/// inspected, or sent dynamically without discarding its typed call shape.
///
/// Use [`AnyMessage`] when the precise selector, argument, and result indices
/// are intentionally erased.
///
/// @typeparam TSel — Exact selector type carried by the message.
/// @typeparam A — Complete argument-pack type.
/// @typeparam R — Result type expected by the caller.
intrinsic data Message<
  +TSel <: Selector,
  +A <: Pack<***: Any>,
  +R
> internal(...)
````

### `AnyMessage`

````telos
/// Type-erased view of an arbitrary message.
///
/// The underlying runtime message may retain a more precise selector, argument
/// pack, and result contract even when observed through this alias.
export type AnyMessage = Message<Selector, Pack<***: Any>, Any>
````

### Checked constructor

````telos
/// Builds a message after checking that `arguments` match the selector shape.
///
/// This validates structural call shape: positional slots, labels, and the
/// assigned value of a setter when applicable.
///
/// @returns A checked message, or `ArgumentError` when the argument pack does
/// not agree with the selector.
Self(for selector: TSel, with arguments: A)
  -> Result<Message<TSel, A, R>, ArgumentError>
````

### `argumentTypes`

````telos
/// Returns the caller-static argument types in argument-value order.
///
/// Selector labels remain part of the selector rather than being duplicated
/// in this positional descriptor list.
native argumentTypes -> PositionalPack<TypeDescriptor>
````

### `expects`

````telos
/// Returns the result type expected by the caller.
///
/// This contract survives type erasure/upcasting of the surrounding message
/// value and is checked when a message crosses a checked dynamic boundary.
native expects -> TypeDescriptor
````

### `assigned`

````telos
/// Returns the assigned value of a setter or subscript-set message.
///
/// @returns The assigned value, or `None` for non-setter selectors.
native assigned -> Option<Any>
````

### `decode`

````telos
/// Decodes the arguments as the exact complete pack type `B`.
///
/// @returns The typed argument pack, or `TypeError` when an argument is
/// incompatible with the requested pack type.
native decode<B <: Pack<***: Any>>() -> Result<B, TypeError>
````

### `send(to:)`

````telos
/// Sends this message to `receiver` through the checked dynamic boundary.
///
/// Already-fixed route-generic arguments are preserved. If no generic
/// arguments have yet been fixed, the boundary may infer them once according
/// to dynamic dispatch rules.
///
/// The produced value is checked against the caller-expected result type `R`
/// before it is returned.
native send(to receiver: Any) -> R
````

## Deliberate omissions

The public comments should not expose:

- `MSG-OF-CHECKED`, `DSP-DYNAMIC-GENERIC-INFER`, or `DSP-RESULT-EXPECTS` invariant IDs;
- VM construction details of `typeArguments`;
- internal checked-site key representations;
- route-kernel implementation details.

Those facts are valuable in specifications and implementation notes, not in ordinary API documentation.

## Review flags

- `BLOCK-C6`: canonical SelectorPattern parsing/helpers are missing from current source, and `Selector.parse` currently directs pattern input to the unavailable `SelectorPattern.parse` API.
- `CHECK-MESSAGE-VARIANCE`: source marks `TSel`, `A`, and `R` covariant; verify whether developer-facing variance guidance is worth documenting or should remain implicit in the type signature.
- `CHECK-R-INFERENCE`: the public constructor does not mention how `R` is chosen/inferred. Do not add a construction example until that surface is mechanically validated.
- `CHECK-TYPEARGS`: retain generic-fixing language only if the carried `typeArguments` behavior is visible/important enough for public users of Message.
- `CHECK-LINK`: validate `AnyMessage`, `Selector`, `SelectorPattern`, `TypeDescriptor`, and error-type links.
- `NO-ROUTE-TYPES-IN-SELECTOR`: selector docs must never imply parameter/result types participate in selector identity.