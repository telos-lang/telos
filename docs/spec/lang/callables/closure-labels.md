# Closure labeled parameters

Status: **authoritative for Telos NEXT**, ratified 2026-11-05; promoted and amended 2026-11-29.

This specification owns labeled parameter syntax and shape semantics for Closure literals.

General argument/parameter lanes, labels, complete shapes and rest semantics are defined by
[Arguments and Parameters](arguments.md). Closure construction, capture, activation and return
semantics are defined by [Closures](closures.md).

## 1. Closure parameter lanes

Closure parameter syntax preserves a deliberate distinction between positional and labeled
parameters.

A Closure supports:

```text
fixed positional parameters
optional positional *rest
fixed labeled parameters
```

It does not currently support:

```text
**rest
***rest
multiple *rest parameters
positional fixed parameters after *rest
generic Closure parameter binders
```

A Closure can therefore express fixed non-generic callable shapes across both positional and
labeled lanes, while retaining its existing optional positional-rest capability.

- **CLO-LABEL-POSITIONAL-DISTINCT.** Closure positional and labeled parameter syntax are
  intentionally distinct.
- **CLO-LABEL-FIXED.** Closure labels are fixed selector labels; labeled-rest and complete-rest
  capture are not part of this capability.

## 2. Positional parameters remain unchanged

The existing Closure forms remain positional:

```telos
|doc| { ... }
|doc: Document| { ... }
|_| { ... }
|_: Document| { ... }
|head, *tail| { ... }
```

In particular:

```telos
|doc: Document| { ... }
```

means:

```text
external lane: positional
local binding: doc
type: Document
```

This differs deliberately from ordinary named-Method shorthand, where a one-name typed parameter
may denote a labeled parameter.

- **CLO-POSITIONAL-UNCHANGED.** `name` and `name: T` remain positional in Closure
  literals.
- **CLO-POSITIONAL-DISCARD.** Positional `_` remains the discard marker and creates no local
  binding.

## 3. Labeled Closure parameters

A labeled Closure parameter uses a two-token form:

```text
external-label local-name
external-label local-name: Type
```

For example:

```telos
|doc: Document, debug flag: Bool| {
  render(doc, debug: flag)
}
```

has the callable shape:

```text
(Document, debug: Bool) -> R
```

and inside the Closure body the labeled value is bound as:

```text
flag
```

The external label participates in selector/callable identity. The local binding name does not.

- **CLO-LABEL-FORM.** A distinct labeled Closure binding is written `label local` or
  `label local: T`.
- **CLO-LABELS-IN-TYPE.** External labels are part of the Closure callable type and activation
  shape.
- **CLO-LABEL-LOCAL-NONSEMANTIC.** The local binding spelling is not part of callable identity.

## 4. Labeled `_` forms

A labeled Closure parameter has two conceptual name positions:

```text
external-label local-binding
```

The full form supplies both explicitly:

```telos
|debug flag: Bool| { ... }
```

which means:

```text
external label: debug
local binding: flag
```

The underscore has a directional meaning according to which name position it occupies.

### Infer the external label from the local binding

When `_` appears in external-label position:

```telos
|_ debug: Bool| {
  if debug { ... }
}
```

the external label is derived from the local binding identifier:

```text
external label: debug
local binding: debug
```

Thus:

```telos
_ debug: Bool
```

is semantically equivalent to the verbose form:

```telos
debug debug: Bool
```

The untyped form follows the same rule when type inference is available:

```telos
|_ debug| { ... }
```

### Discard the local binding

When `_` appears in local-binding position:

```telos
|debug _: Bool| { ... }
```

the external label remains `debug`, but no local binding is introduced:

```text
external label: debug
local binding: [discarded]
```

This matches the ordinary meaning of `_` as a discarded local binding.

### Both positions cannot be omitted

The form:

```telos
|_ _: Bool| { ... }
```

is invalid as a labeled Closure parameter. The external label asks to be inferred from the local
binding, while the local binding is simultaneously discarded, leaving no identifier from which the
external label can be derived.

The one-token form:

```telos
|_: Bool| { ... }
```

remains the established typed positional-discard parameter and is not parsed as a labeled pair.

- **CLO-LABEL-INFER-EXTERNAL.** In labeled Closure syntax, `_ local` derives the external label
  from the local binding identifier.
- **CLO-LABEL-DISCARD-LOCAL.** In labeled Closure syntax, `label _` preserves the external
  label and discards the local binding.
- **CLO-LABEL-SAME-NAME.** `_ name: T` is equivalent to verbose `name name: T`.
- **CLO-LABEL-DOUBLE-UNDERSCORE-INVALID.** `_ _: T` cannot denote a labeled parameter because
  no identifier exists from which to derive the external label.
- **CLO-LABEL-UNDERSCORE-DIRECTIONAL.** The semantic role of `_` follows the name position it
  occupies: infer externally, discard locally.

## 5. Ordering

Closure parameter lanes follow the ordinary complete-shape ordering:

```text
fixed positionals
optional positional *rest
fixed labels
```

Examples:

```telos
|doc: Document, _ debug: Bool| { ... }

|head, *tail, _ debug: Bool, mode parseMode: Mode| {
  ...
}
```

Invalid examples include:

```telos
|_ debug: Bool, doc: Document| { ... }   // positional after labeled
|*left, *right| { ... }                  // multiple positional rest captures
|head, **labels| { ... }                 // labeled rest unsupported
|head, ***args| { ... }                  // complete rest unsupported
```

The positional `*rest` is terminal with respect to the positional lane; fixed labeled parameters
may follow it because they belong to a distinct lane.

- **CLO-LABEL-SLOT-ORDER.** Fixed labels follow the complete positional lane.
- **CLO-LABEL-REST-ORDER.** Positional `*rest` may precede fixed labels but no further fixed
  positional parameter may follow it.

## 6. Acceptance

Let a Closure parameter shape contain:

```text
F = fixed positional count
K = ordered fixed-label sequence
R = whether positional *rest exists
```

and an argument shape contain:

```text
P = positional count
L = ordered label sequence
```

A Closure without positional rest accepts exactly when:

```text
P == F
L == K
```

A Closure with positional rest accepts exactly when:

```text
P >= F
L == K
```

The labeled lane remains exact because Closures do not currently support `**rest` or
`***rest`.

For example:

```telos
const render = |doc: Document, _ debug: Bool| { ... }

render(document, debug: true)   // valid
render(document, true)          // invalid shape
render(debug: true, document)   // invalid lane/order
render(document, trace: true)   // invalid label
```

- **CLO-LABEL-ACCEPTANCE.** Closure labels participate in exact ordered labeled-lane
  acceptance.
- **CLO-LABEL-NO-RUNTIME-TYPE-ROUTING.** Closure shape acceptance remains structural; runtime
  argument values do not select a Closure parameter shape.

## 7. Callable types and activation

Labels are retained in the Closure's static callable type.

Conceptually:

```telos
const render = |doc: Document, _ debug: Bool| { ... }
```

has a callable contract equivalent to:

```text
(Document, debug: Bool) -> R
```

Application must preserve the label:

```telos
render(doc, debug: true)
```

A Closure does not become a selector-family or multimethod merely because its callable shape
contains labels. It remains one Closure value with one parameter contract.

- **CLO-LABEL-CALLABLE-TYPE.** Labels participate in the Closure callable type.
- **CLO-LABEL-ACTIVATION.** Closure activation requires the same complete argument shape promised
  by its callable contract.
- **CLO-LABEL-NOT-FAMILY.** Labeled Closure parameters do not introduce route-family dispatch.

## 8. Relationship to named Methods

Closure syntax intentionally differs from named Method parameter syntax.

```telos
// Closure: positional
|doc: Document| { ... }

// Closure: labeled, external debug, local flag
|debug flag: Bool| { ... }

// Closure: labeled, external debug, local debug
|_ debug: Bool| { ... }

// Closure: labeled, external debug, local binding discarded
|debug _: Bool| { ... }
```

Named Methods continue to use the ordinary parameter forms defined by
[Arguments and Parameters](arguments.md). In particular, `_ debug: Bool` is an explicitly positional named-Method parameter whose local binding is `debug`; inside a Closure, the two-token form `_ debug: Bool` is instead the labeled same-name shorthand. Conversely, `debug _: Bool` means labeled-local discard in both grammars.

This contextual asymmetry is deliberate: `|name: T|` is established Closure positional syntax and remains source-compatible, so Closure parameter grammar is already declaration-kind-specific.

## Invariants

| ID | Statement |
|---|---|
| CLO-POSITIONAL-UNCHANGED | `name` and `name: T` remain positional in Closure literals |
| CLO-LABEL-FORM | distinct labeled Closure bindings use `label local` |
| CLO-LABEL-INFER-EXTERNAL | `_ name` derives the external label from the local binding |
| CLO-LABEL-DISCARD-LOCAL | `label _` preserves the external label and discards locally |
| CLO-LABEL-SAME-NAME | `_ name` is equivalent to verbose `name name` |
| CLO-LABEL-DOUBLE-UNDERSCORE-INVALID | `_ _` cannot denote a labeled parameter |
| CLO-LABEL-SLOT-ORDER | labeled Closure parameters follow the positional lane |
| CLO-LABELS-IN-TYPE | labels are part of the Closure callable contract |
| CLO-LABEL-ACCEPTANCE | the ordered labeled lane participates in structural acceptance |
