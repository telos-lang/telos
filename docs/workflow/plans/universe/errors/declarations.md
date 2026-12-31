# Declaring an error

## A small public contract

[D1](decisions.md#ratification-register) adopts this contract for `universe.diagnostic.error` using the supertrait spelling in [Universe traits](../../../../../packages/universe/src/traits.telos). The accepted [final-member rules](../../../../spec/lang/objects/final-members.md) already permit a provided native implementation on a trait and illustrate it with `Error.raise()`. The live root is still a class. Moving the declaration, supplying its VM route and checking its use remain implementation work.

```telos
export trait Error where Self |= Display {
  message -> String {
    let builder = StringBuilder()
    self.format(builder)
    builder.toString
  }
  cause -> Option<AnyError> = Option::None
  diagnosticCode -> Option<String> = Option::None
  help -> Option<String> = Option::None
  final native raise() -> Never
}

export type AnyError = any Error

export trait RetryableError where Self |= Error {
  isRetryable -> Bool
  retryAfter -> Option<Duration> = Option::None
}
```

`raise()` is a provided native member. The compiler owns `throw` syntax. Both use the [same checked operation](handling.md#one-operation-behind-throw-and-raise). Finality prevents replacement by a subclass or conformance. The [proxy rules](../../../../spec/lang/dispatch/proxies.md) still apply to the exposed selector. D1 adds no bodyless `intrinsic` member or interception exemption.

The provided `message` uses the same builder path as [Display](../../../../../packages/universe/src/text/format.telos). The selected `format(_ writer: any TextWriter)` writes the local summary. A generated template streams to that writer. Asking for `message` materializes the same uncolored text. Do not call the default `message` from `format` or dispatch through an arbitrary `toString` override. A handwritten implementation with an exact `message: String` component may stream that component instead.

A conformer supplies real Display and Error evidence. An exact getter can fulfill a requirement, including `cause: Option<AnyError>`. Any other component with a colliding selector is an error even when its result is convertible. Rename a narrower `cause: IoError` to `io` and select it with `cause: #io`. A generated message and a stored `message` would have two owners. Reject that pairing and offer the handwritten path. The same rule covers `help` and `diagnosticCode`. `kind` stays available for domain classifications such as `IoErrorKind`.

`AnyError` retains concrete type arguments, exact case, value and dispatch evidence. Upcast a grouping existential through its verified supertrait projection. Never infer a group from the presence of similar getters. The group may require additional behavior. A successful `Error` witness alone cannot answer `isRetryable`.

Debug is independent. An error may hold a handle or another existential without universal Debug, Eq or Hash evidence. Product equality follows the normal logical components and explicit law requests. Trace, diagnostic code literals, help recipes, source location and displacement add no components. An explicit cause component is real data and participates in that product's ordinary rules. Avoid promising deep immutability of referenced objects. Capture stable identifiers, values or snapshots when the producer needs stable content.

## One annotation family

Import `error` from `universe.diagnostic.attributes`. Resolve it by canonical declaration identity even through renaming and re-export. A local annotation named `error` remains ordinary. The style guide recommends the following forms.

```telos
@error("port \(port) is outside 1..65535")
export data InvalidPort(port: Int)

@error("could not write order \(orderId)", code: "E_CHK_RECEIPT",
       help: "free space and retry", cause: #io)
export data ReceiptWriteFailed(orderId: String, io: IoError)

export data CheckoutError {
  @error.forward(convert: true)
  Payment(_ failure: PaymentError)

  @error("inventory service unavailable", convert: true)
  Inventory(_ failure: InventoryError)

  @error("writing receipt for order \(id)", cause: #io)
  Receipt(id: String, io: IoError)

  @error("writing audit log for order \(id)", cause: #io)
  Audit(id: String, io: IoError)
}
```

| Form | Admitted host | Generated behavior |
|---|---|---|
| `@error("…")` with optional labels | Data product or exact sum case | Local Display, Error getters and witness on the owning type |
| `@error.forward` | Product or case with exactly one required non-optional error payload | Delegate local Display, code and help, keep the inner value as immediate cause. A report folds the forwarding line |
| `@error` or `@error(code: …, cause: …, help: …)` with no message | Whole data product with an explicit Display implementation | Keep user Display, synthesize the remaining Error surface. Missing Display gets a fix at the declaration |
| No annotation | Ordinary data or class | Write explicit Display and Error conformances. For an all-custom sum, implement both using `match`. There is no implicit conformance |

A sum opts in on the first resolved case recipe. Every reachable declaration case needs one recipe, including zero-field cases, hidden cases and same-base overloads. Check completeness over declared exact `VariantId`s, independent of source order and downstream visibility. Publish one root conformance, with exact-case projections. Do not publish a subset while typing a file. Root recipes on sums, combinations of root and case recipes, and manual Display mixed with templated cases are rejected in this version. No root marker is needed to detect an entirely forgotten design. When the last recipe disappears, the next use requiring Error reports the absent witness.

### Labels and validation

| Input | Rule |
|---|---|
| First positional argument | One nonempty literal or interpolated string template. No positional flags. Omission selects custom Display only on a whole product |
| `code:` | One stable uppercase ASCII identifier such as `"E_WIRE_002"`, beginning with a letter, then letters, digits or underscores. A static string constant is allowed. No field interpolation. Enforce uniqueness among distinct authored error sites within the defining package. Forwarding reuses the original owner |
| `help:` | Optional, nonempty template for one actionable next step. No ANSI escapes, newlines or Debug holes. A manual implementation can return `None` conditionally |
| `cause:` | A single literal field reference `#localName`. Resolve against this product or this case's logical components. Accept a proven error, `AnyError`, a conforming group existential, or exactly one `Option` around one of those. Lift a present value once, preserve `None`. Never infer from spelling alone |
| `convert: true` | Request one statically selected conversion. Require exactly one non-optional, concrete or suitably constrained source component and no other payload, even defaulted. It also supplies the cause. Reject a second `cause:`, identity/recursive conversion, existential catch-all and overlapping rules |
| `@error.forward` | No message, code, help or cause override. Optional `convert: true`. If the wrapper needs context, use a local message instead |

Reject duplicate labels, repeated applications, unknown labels, spreads, arbitrary runtime calls and incompatible host kinds. `@error()` gets a suggestion to supply a message or use bare `@error`. A recipe is ordinary user-attribute *syntax* with a specific, approved semantic elaboration. Do not put it in the parser's positional-only builtin attribute table.

### Templates are checked code with a narrow scope

```telos
@error("expected \(expected:#010x), got \(actual:#010x)",
       help: "read at byte \(offset:#08x)")
export data BadHeader(expected: Int, actual: Int, offset: Int)
```

1. Keep the original [interpolation](../../../../spec/lang/printing/interpolation-formatting.md) syntax, escaping, format grammar, hole ranges and field references. Let the declaration resolver identify the privileged recipe before the ordinary static attribute evaluator attempts to evaluate a string containing instance fields.
2. Bind a hole to a named logical component of exactly this product or case, including the local name of a positional payload. Permit only a direct name in the first version. No implicit receiver, free variables, paths, method calls, arithmetic or side effects in the hole. Put computed prose in Display. Do not reinterpret string contents with a second parser.
3. Use the same formatter obligations as console interpolation, e.g. Display by default and LowerHex for `:#010x`. Require declared bounds in generic source. Invalid width, unsupported precision, wrong trait and missing field point at the offending fragment. Reject `:?` and `:#?` in public diagnostic templates even though ordinary interpolation supports both. Explicit Debug remains a separate choice.
4. A selected cause cannot also be interpolated in the local message or help. This prevents the duplicated `"\(span): \(inner)"` chain from the draft. A custom Display that prints its cause must be corrected by the author. Never deduplicate nodes by string comparison.
5. Publish the resolved segment sequence, logical component coordinates, variant identities, format obligations and source ranges. Formatting reads the payload at use. No eager template evaluation, hidden mutable fields, reflection over names, or live closure captured at construction. Do not execute the user's formatter for completion, static analysis or a preview in the editor.

The compiler must distinguish const **configuration** from a checked deferred **template**. Extend the approved attribute contract for these two argument positions. Represent `error` as a Universe-declared attribute with a canonical constructor family and a declared `forward` member. Type-check the authorized argument positions against a compiler-issued template descriptor. Only the compiler can bind its coordinates to the owner's logical product. Store immutable segment data for staging and retain the original source ranges for tools. Do not introduce a public runtime type that can evaluate arbitrary source. Other attributes retain their normal static construction rules. For reflection, expose the stable code and public template description only to authorized viewers. Private field names, values and source text do not become public reflection data.

### Conversions are a separate promise

D8 defines `FromError<S>` in `universe.diagnostic.error`. Each implementation names one source type.

```telos
export trait FromError<S> where Self |= Error, S |= Error {
  Self.fromError(_ source: S) -> Self
}
```

The target type owns the conformance. Normalize aliases and apply generic substitutions before testing uniqueness. Each opted-in case publishes the same evidence as a handwritten `impl FromError<PaymentError> for CheckoutError` with a body constructing `CheckoutError::Payment(source)`. The call must carry the checked conformance and selected callable identity. A matching selector alone cannot establish conversion. Check multiple sources on one destination under existing route/coherence rules before stabilizing this API.

| Source → destination | Outcome |
|---|---|
| `PaymentError → CheckoutError` | Unique forwarding constructor, enabled |
| `InventoryError → CheckoutError` | Unique contextual constructor, enabled |
| `IoError → CheckoutError` | No automatic route. Write `mapErr(\|io\| { CheckoutError::Receipt(id: id, io: io) })` or select Audit |
| Two conversions for aliases of the same source | Reject at both declarations with a related location. Removing `convert: true` retains explicit wrapping |
| `Wrapped<E>` and a specialized rule that can overlap it | Diagnose the overlap before publication. Unsolved generic obligations cannot become priority ordering |

There is no general coercion of function arguments, no implicit conversion in `throw`, and no global search through arbitrary intermediate types. If the language cannot represent disjoint applied conformances with the same class-side selector, keep `mapErr` available and escalate the representation conflict before enabling conversion. Do not implement an independent error-conversion registry.

## Classes at an integration boundary

Use immutable `data` for Universe conditions, public domain errors and application context. Keep `BaseError` for an identity-bearing external object, a plugin callback hierarchy or foreign handle lifetime. A shared component works for both styles.

```telos
export data ErrorDetails(
  summary: String,
  code: Option<String>,
  hint: Option<String>,
  underlying: Option<AnyError>,
)

export base class BaseError {
  _details: ErrorDetails
  init Self(_ details: ErrorDetails) { _details = details }
  details -> ErrorDetails = _details
  cause -> Option<AnyError> = self.details.underlying
  diagnosticCode -> Option<String> = self.details.code
  help -> Option<String> = self.details.hint
  format(_ writer: any TextWriter) -> Unit { writer.write(self.details.summary) }
}

impl Display for BaseError {}
impl Error for BaseError {}
```

Offer `ErrorDetails("message")` and labeled convenience construction through real constructor routes. Keep the full product initializer available. User classes can also store a details value directly. Subclasses delegate via inherited public getters and explicitly declare their own Display and Error evidence. Check each selector against its exact result, including inherited methods and any overrides. If existing conformance rules require a forwarding body, generate the ordinary forwarding edit in the editor. The base stores one immutable value and exposes no setters for origin, kind, trace, displacement or selection of `raise`. Class-specific state can still be mutable. Custom Debug must handle sensitive fields.

`BaseError` has no VM key and no special catch behavior. Catching `BaseError` selects that ancestry only. Catching `Error` selects all witnessed guest failures. A temporary `ErrorObject` with the former native layout has a different purpose and an explicit [retirement gate](migration.md#retiring-the-class-root).
