# Design decisions and precedents

**RATIFIED · D1–D11 · 2026-12-30 (UTC+04)**

The project owner ratified all eleven recommendations together, including the D1 clarification on native dispatch and proxy mediation. This [register](#ratification-register) records the target design. [Current specifications and implementation](current-state.md) retain their existing status. The [implementation gates](verification.md) track behavioral evidence separately.

Use the register for future work. Record any later change against its decision ID with the reason, affected examples and gates. Keep the original decision history visible.

## What to borrow

| Precedent | Consequence for Telos |
|---|---|
| Rust's error interface requires Display and Debug, exposes a source, and warns about printing the same cause twice. [Rust Error](https://doc.rust-lang.org/std/error/trait.Error.html) | Require a public Display. Keep Debug independent so a generic grouping trait does not force raw-payload inspection. Keep one `cause` link and have the reporter own chain layout |
| Rust's Result API makes unused outcomes visible. The propagation operator extracts a success or returns a converted failure. [Result](https://doc.rust-lang.org/std/result/index.html) and [try propagation](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-try-propagation-expression) | Warn when a failure is silently discarded, especially in cleanup. Use a local return with one checked conversion. Do not route `?` through exceptions |
| `thiserror` generates ordinary trait implementations. A conversion also identifies a source, and transparent variants forward presentation. [thiserror](https://docs.rs/thiserror/latest/thiserror/) | Make handwritten and generated witnesses interchangeable. Keep one application at the message site. Require explicit conversion consent. Forwarded values stay discoverable by type even when the renderer collapses their line |
| `anyhow` attaches eager or lazy context to results and options while preserving downcasts. It offers different views of a chain. [Context](https://docs.rs/anyhow/latest/anyhow/trait.Context.html) and [Error](https://docs.rs/anyhow/latest/anyhow/struct.Error.html) | Give app code `Fallible<T>` and immutable report frames. Store the original value and reified witness. Capture a trace only for an actual raise. Keep library signatures concrete |
| Rust macro calls can return from their enclosing callable. [ensure!](https://docs.rs/anyhow/latest/anyhow/macro.ensure.html) and [bail!](https://docs.rs/anyhow/latest/anyhow/macro.bail.html) | Ordinary Telos functions return values. Prefer `return bail(e)` and `check(condition, …)?`. Reserve `ensure` for the existing cleanup protocol and validation method |
| Telos already chose terminating handlers and explicit cleanup. The decision compares Java-style unwinding with Smalltalk resumption. The origin decision also compares Python chaining and Java suppression. [TDR-0007](../../../../decisions/accepted/0007-layered-exceptions-and-result.md) and [TDR-0062](../../../../decisions/accepted/0062-errors-carry-structure-and-cheap-origin.md) | Preserve the destroyed-frame boundary. Retain a displaced body raise on the winning occurrence. Never guess that a second failure caused the first |

The library/application boundary is a recommendation about who needs to recover. A reusable parser exposing `Report` makes callers search a chain for a type they should be able to match directly. An application with one dispatcher for dozens of unrelated failure types benefits from erasure at that boundary. Both use the same underlying values.

## Ratification register

All eleven decisions are settled for this plan. The proof column identifies what implementation must demonstrate. D8 can ship independently. D11 keeps the current catch sets as a migration constraint. The [Telos examples](#alternatives-in-telos) explain each choice and the alternatives it rules out.

| ID | Status | Ruling | Compatibility and tradeoffs | Owner and proof required |
|---|---|---|---|---|
| D1 | RATIFIED | `Error` becomes a dispatchable trait requiring `Display`. `AnyError = any Error`. Provide `final native raise() -> Never`. `throw` uses the same checked route. Preserve proxy mediation. Require explicit or generated conformance for each type | Handwritten errors need a Display. Class identity and spelling alone cannot authorize a throw | Diagnostic model, traits, native floor, type forms. G2. Prove exact, generic, erased, mediated and Dynamic entry, plus same-name impostors |
| D2 | RATIFIED | Keep `Result::Error`, `Ok` and unconstrained `E`. Keep the existing unqualified `Err` compatibility binding where present | Reject the retained `Result::Err` rename for this initiative. One future spelling change would still need independent selector, source, reflection, artifact and printing migration | [Result owner](../../../../spec/lang/diagnostic/result.md), [retained target](../../../../spec/lang/diagnostic/planned-raising-and-result.md). G1 and G4. Freeze both variant IDs in source and artifact probes |
| D3 | RATIFIED | Keep getters `unwrap` and `unwrapErr`. Wrong-case extraction raises typed `UnwrapError` for all payloads. `get()` raises the original witnessed error. `attempt()` captures its value and `attemptRaised()` retains the occurrence | Existing `unwrap` callers catching the payload need `get()`. Migrate these calls before changing extraction | Result, Option, Universe and assisted rewrite. G4. Cover arbitrary payloads, both wrong cases and both capture paths |
| D4 | RATIFIED | One imported `@error` family. Product declaration or every exact sum case supplies one recipe. `@error.forward` delegates display. `convert: true` is optional and explicit | No six-marker stack, implicit conversion by type resemblance or hidden dependence on field names. Incomplete sums are rejected | Attribute analysis, product/variant identity, printing, conformance publication. G5 and G8. Check handwritten equivalence, incomplete edits and conversion overlap |
| D5 | RATIFIED | `cause` is the sole navigable link. `cause: #inner` selects a component. Transparent wrappers retain the immediate inner value as cause and hide only the duplicate presentation line | Deliberate difference from forwarding the inner source directly. No second `source` getter or duplicate wrapper text | Error API and report formatter. G5 and G6. Check type search, cycle handling and single output |
| D6 | RATIFIED | Keep `try` statement sugar, left-to-right nested handlers and final `ensure`. Allow typed targets and an optional second `Raised` binding. Treat `catch` as canonical catch-all. Require it to be unique and last among handlers | Existing repeated or interleaved catch-all syntax needs migration to explicit nesting. A failure raised in one handler can reach the next outer handler | Parser, callable typing, type tests, control reducer. G3. Cover rethrow followed by failed cleanup |
| D7 | RATIFIED | Move execution facts, including displacement, to `Raised`. Use cheap origin plus bounded trace capture before the first destructive unwind. Preserve symbolic kind only as a compatibility view | The target moves displacement off the error and retires mutable kind slots. No trace promise for ordinary results. No host stack walk on construction | TDR-0062 successor, diagnostics, VM, GC and host entry. G3 and G4. Require suspended and cross-fiber evidence |
| D8 | RATIFIED | Adopt postfix `?` for Result-to-Result propagation within the current callable. Deliver separately after the explicit APIs. Allow identity, checked injection to `AnyError`, packing into `Report` and one selected `FromError` witness | No blanket effect polymorphism, implicit Option-to-Result conversion, multi-hop search or escape from an enclosing closure. `?.` and `??` retain their meanings | G8. Verify syntax, flow, coherence and artifacts separately. Keep `match` and `mapErr` usable throughout |
| D9 | RATIFIED | `BaseError` is a small, source-defined, read-only base for user classes. Keep `ErrorObject` only as a temporary compatibility class if old layouts need it | No permanent second root, subclass opt-in by name, or wholesale rewrite of existing objects into this class. Every standard failure ends as data | Object, native metadata, Universe, bootstrap. G2 and G9. Prove explicit subclass witnesses, then retire the adapter |
| D10 | RATIFIED | Give `Report` its own Error witness. `Raised` remains a VM occurrence. Use `Fallible<T>`, context and explicit report functions over existing console sinks | `throw report` catches as `Report`. An inner condition requires explicit chain search or rethrow of the saved occurrence. No implicit printing at each layer | Universe, CLI, VM, diagnostic sinks. G6. Prove channel, formatting, redaction, exit ownership and report identity |
| D11 | RATIFIED | Migrate every standard guest error to immutable data with Error conformance in stages. Preserve public names where possible. Adopt consolidated sums only with exact-case catch and source migration ready | A colliding group of broad cases cannot silently approximate an old narrow catch. Some families will keep distinct products longer | [Migration map](migration.md), product, I/O, collection and package owners. G7 and G9. Account for every old selector and catch |

## Alternatives in Telos

These examples isolate the effect of each decision. They omit unrelated imports and application helpers. The [five larger examples](examples.md) show how the decisions compose.

### D1. What qualifies as an error

```telos
data InvalidPort(port: Int)

impl Display for InvalidPort {
  format(_ writer: any TextWriter) -> Unit {
    writer.write("invalid port \(self.port)")
  }
}

impl Error for InvalidPort {}

fn fail(_ error: AnyError) -> Never {
  throw error
}
```

The [trait contract](declarations.md#a-small-public-contract) lets generic callers print any error. A message-only trait would leave `print(error)` without Display evidence. Requiring Debug as well would force an inspection policy on every opaque payload. A class root excludes ordinary data, while a separate Raisable trait makes every bridge ask for another capability. D2 already gives authors a way to return a domain value without making it throwable.

Error requires neither Eq nor Hash nor deep immutability. The provided native `raise()` cannot be overridden. An unrelated `Counter.raise() -> Int` remains callable and supplies no Error conformance. [Finality](../../../../spec/lang/objects/final-members.md) permits ordinary mediation. Both `throw error` and `error.raise()` must respect the same exposed route. Bypassing a proxy would require a separate dispatch decision.

### D2. What a Result may carry

```telos
data MissingField(name: String)

fn required(_ field: Option<String>) -> Result<String, MissingField> {
  field.okOrElse(|| { MissingField(name: "host") })
}
```

A bound on `E` would make this simple validation record implement Error. Keeping `E` open lets callers match `Result::Error(issue)` and inspect `issue.name` directly. Renaming that case to `Result::Err` would shorten it by two letters but require a migration of qualified patterns, selectors, reflection and serialized case identities. The unqualified compatibility binding does not add a case.

### D3. What extraction promises

```telos
let decoded = String.fromUtf8(bytes)
let propagate = || { decoded.get() }
let requireValid = || { decoded.expect("the encoder produced these bytes") }
```

For invalid input, `propagate` raises `Utf8Error`. The assertion raises `UnwrapError::ErrResult` and retains the payload. One polymorphic `unwrap` that sometimes rethrows and sometimes wraps would make a generic caller's catch depend on the payload. A universally raising `get()` would be unsound for `MissingField` in D2. Keep the getters for assertions and constrain `get()`. Choose `propagate.attempt()` for the value or `propagate.attemptRaised()` for its origin too.

### D4. How an author declares the presentation

```telos
@error("invalid port \(port)", code: "E_PORT",
       help: "choose a port between 1 and 65535")
data InvalidPort(port: Int)
```

This generates the two conformances shown in D1 plus the code and hint. A product with conditional formatting can use `@error(code: "E_PORT")` and supply Display itself. Separate attributes multiply edit sites. A second root marker on a sum adds a consistency check but carries no additional behavior. Require every case once a sum opts in. The [declaration alternatives](#alternatives-considered-for-declarations) compare the other spellings.

### D5. Which values remain discoverable

```telos
data CheckoutError {
  @error.forward
  Payment(_ inner: PaymentError)

  @error("writing receipt for \(orderId)", cause: #io)
  Receipt(orderId: String, io: IoError)
}
```

`Payment` presents the inner message once. Returning `inner.cause` directly would skip `PaymentError` in a search starting from the checkout value. Keep `inner` as the immediate cause and fold the duplicate line during rendering. `Receipt` adds useful context, so the report shows both messages. Interpolating `io` as well would repeat it. Typed handlers still match only the raised value.

### D6. Which handler runs next

```telos
try {
  refresh()
} on Timeout error, raised {
  remember(raised.origin)
  raised.rethrow()
} catch error {
  offline()
} ensure {
  releaseLease()
}
```

A timeout reaches the typed handler, then the outer catch, then cleanup. With sibling catches, the rethrow would escape the entire statement. Nested handlers preserve existing Telos callback semantics. The cost is that the last catch can also see errors from earlier handlers. To let a rethrow escape, omit the catch or rethrow there as well. A cleanup failure escapes these handlers because cleanup surrounds them.

### D7. Where execution history belongs

```telos
let failure = InvalidPort(port: 70000)
let first = || { throw failure }
let second = || { failure.raise() }
```

Calling `first.attemptRaised()` and `second.attemptRaised()` preserves two sites for one value. A mutable trace on `failure` could overwrite the first observation. Capturing at construction would charge a returned value for stack work even if nobody raises it. Keep a bounded occurrence for each raise. A failed cleanup retains the displaced occurrence separately so that a search for causes cannot misclassify the cleanup failure.

### D8. How a returned failure travels

```telos
fn checkout(_ id: String) -> Result<Unit, CheckoutError> {
  charge(id)?
  writeReceipt(id).mapErr(|io| {
    CheckoutError::ReceiptWriteFailed(orderId: id, io: io)
  })
}
```

Use the [checkout declarations](examples.md#3-convert-when-unambiguous-wrap-explicitly-otherwise) here. `PaymentError` has one opted-in conversion. Two cases can wrap `IoError`, so the caller supplies the order ID and selects the case. Automatic multi-step search would let unrelated new conversions change which operation runs. A match is always available. `?` removes that repetition while preserving a local Result return. Using `get()` here would move the failure into a handler instead.

### D9. When a class earns its identity

```telos
class PluginFault is BaseError {
  _handle: NativeHandle
  init Self(_ details: ErrorDetails, handle: NativeHandle) {
    super(details)
    _handle = handle
  }
}

impl Display for PluginFault {}
impl Error for PluginFault {}
```

An adapter with a live handle can reuse the read-only details and explicitly establish both conformances. A data-only rule would leave this integration without a class base. A mandatory base would burden every plain error with object identity. A class already committed to another parent can store `ErrorDetails` and delegate the getters and formatter. The [class example](examples.md#5-redacted-debug-a-plugin-class-and-two-ways-to-handle-a-raise) shows a complete initializer.

### D10. Who explains a failure to the user

```telos
fn readManifest(_ bytes: Bytes) -> Fallible<String> {
  String.fromUtf8(bytes)
    .withContext(|| { "reading deploy.toml" })
    .withHelp("save deploy.toml as UTF-8 and retry")
}
```

A String-only wrapper would discard the offset. A mandatory application-wide sum would force a new case for each provider. A report lets the caller recover `report.find<Utf8Error>()` and choose `eprintError(report)` once. Ordinary `eprint(report)` shows the local summary. Throwing the report makes Report the handler target. Rethrowing a saved occurrence preserves its own target. Keep application guards explicit with `check(condition, make)?` or `return bail(error)` so `ensure` keeps its cleanup meaning.

### D11. Which old catches must survive

```telos
try {
  addInterval()
} on ArgumentFailure problem {
  rejectInput(problem.message)
}
```

This replaces the broad `on ArgumentError` catch. It must include plain argument failures, invalid intervals and range overlap. It must miss duplicate keys. Adding ArgumentFailure to a single conflict sum containing both overlap and duplicate keys would admit both. Keep overlap as its own immutable product with the relevant group conformances. A one-step switch would also strand old constructors and images. The [migration ledger](migration.md#class-ledger) ties each family to a distinguishing check before removing its adapter.

## Alternatives considered for declarations

| Form | Reading and editing cost | Verdict |
|---|---|---|
| `@errortype` plus `@error`, `@code`, `@help`, `@source` and `@from` | Each role is visible, but moving a case scatters policy across several attachment sites. A source plus conversion can disagree | Replace with one recipe |
| `data … deriving (Error)` plus templates on cases | The root announces the family. A single product still needs two separate instructions. The current derivation rules govern other traits | Keep `deriving` for independent law requests. Show synthesized conformances in hover and the outline |
| Infer conformance from an `Error` suffix or a `message` component | No boilerplate. Renames or an unrelated component change runtime capabilities | Reject. Require the imported attribute or an explicit implementation |
| Inline case grammar with a message after `=>` | Visually compact. Requires another declaration grammar and special handling of labels, tools and metadata | Reuse labeled attribute arguments and interpolation |
| One recipe plus optional user-written Display | Most errors need only one line of policy. Conditional or localized text can use normal code. The compiler must preserve template-hole identities | Adopted in D4 |

## Boundaries to keep

Formal type evidence belongs to the semantic layer. The VM owns guest transfer, live roots and trace capture. Universe owns the public protocol, conversion helpers and reporting policy. The host owns its output stream and exit status. Diagnostic suggestions can propose edits but cannot prove conformance, invent a conversion or select a handler.

The plan excludes resumable exceptions, automatic retries, catchable fatal faults, checked throws clauses, backtraces on every Result, a general macro facility and a replacement for the console system. Retry policy can use a grouping trait. Localization can use custom Display and stable codes without a second error identity.
