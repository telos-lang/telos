# Errors

Status: ratified within the future proposal, revised 2026-11-06. Proposes replacing
the class-rooted model in `packages/universe/src/errors/error.telos` and
amending ADR-0031 (the raisable root) if adopted.

Errors are `data` values that conform to the nominal trait `Error`. Error
hierarchies are expressed with supertraits (`|=`). Closed families of errors
are `data` sums.

## The trait

```telos
/// Behavioral contract of every raisable value.
/// Dispatchable: no `Self` in argument position, no associated types, no
/// class-side requirements, so `any Error` is well-formed.
trait Error {
  /// One-line human-readable description. The raise envelope renders it.
  message -> String

  /// The error that led to this one. Leaf errors keep the default.
  cause -> Option<AnyError> = None

  /// Raise this error. `throw e` lowers to `e.raise()`.
  final native raise() -> Never
}

/// Existential: a value together with its reified type, where that type |= Error.
type AnyError = any Error

/// Grouping traits are supertraits of `Error`.
trait NetworkError |= Error {}
```

`cause`'s `= None` is an expression-bodied provided member, not a default
argument, so ADR-0036 is unaffected. For `final`, see
[final-members.md](../../spec/lang/objects/final-members.md).

## Rules for error types

- **ERR-COMPONENT-SATISFIES.** A `data` component getter satisfies a
  requirement when it has the same selector and *exactly* the required type.
  The impl block may then be empty:

  ```telos
  data ConfigError(message: String)
  impl Error for ConfigError {}
  ```

- **ERR-COMPONENT-CLASH.** A component with a required selector but a
  different type is a compile error. So write `cause: Option<AnyError>`, or
  name the component `underlying: AnyError` and provide
  `cause -> Option<AnyError> = Some(underlying)`.
- **ERR-DERIVED-MESSAGE.** Built-in errors compute `message` from their
  structured components and never store it. User errors may store it, relying
  on ERR-COMPONENT-SATISFIES.
- **ERR-LEAF-NO-CAUSE.** Leaf errors declare no `cause` component.
- **ERR-ENVELOPE.** Origin, traceback and help text live in the raise
  envelope, never in the value, because `data` equality must not see them
  (ADR-0062). The old `_kind` and `_displaced` slots are removed:
  - kind is the error's type or case;
  - displacement is envelope metadata.
- **ERR-EXISTENTIAL-EQ.** Derived equality on an `AnyError` component compares the
  reified types first, then dispatches `==`. `Error` has no `Eq` or `Hash` supertrait,
  so a `data` with such a component derives neither `Eq` nor `Hash`
  ([derived conformance](../../spec/lang/traits/derivation.md)).

## Raising and catching

```telos
/// Runtime envelope of a raise. VM-owned; not structural.
native class Raised {
  native error -> AnyError
  native origin -> SourceLocation
  native traceback -> Traceback
  native help -> Option<String>
}
```

- `throw e` requires `e: E` where `E |= Error`. It lowers to `e.raise()`.
- `Block#on(_)(_)` matches through the membership kernel (NARROW-NOT-AUTHORITY,
  [type-forms.md](type-forms.md)):
  - a concrete type: `on(ParseError)`;
  - an exact variant: `on(IndexingError::Key(_))`;
  - a trait: `on(NetworkError)`, decided by the runtime conformance
    environment and covering every implementor through supertrait elaboration.
- The handler binds `e` at the matched type, or at `any Tr` for a trait. It can
  optionally bind the envelope too: `on(E) { e, raised -> … }`.
- `any NetworkError <: any Error` follows from the supertrait rule.
- Fatal VM failures are not `Error` values and do not construct `Raised`.
  In particular MEMORY-HOST-OOM-FATAL terminates through the runtime fatal
  path rather than attempting an ordinary catchable raise.

## `Result`

```telos
data Result<T, E> {
  Ok(_ value: T)
  Err(_ error: E)          // `Err`, not `Error`, so it can't collide with the trait
}

impl<T, E> Result<T, E> {
  /// General extraction: any Err is represented as structured UnwrapError.
  unwrap() -> T {
    match self {
      Result::Ok(v) => v
      Result::Err(e) => UnwrapError::ErrResult(e, None).raise()
    }
  }

  expect(_ note: String) -> T {
    match self {
      Result::Ok(v) => v
      Result::Err(e) => UnwrapError::ErrResult(e, Some(note)).raise()
    }
  }
}

impl<T, E> Result<T, E> where E |= Error {
  /// Direct error propagation for error-typed Results.
  get() -> T { match self { Result::Ok(v) => v; Result::Err(e) => e.raise() } }
}

impl<T> Block<T> {
  attempt() -> Result<T, AnyError> { … }
}
```

`E` is unconstrained on the type itself. `unwrap` and `expect` therefore work
for every error payload by raising `UnwrapError::ErrResult`; its `cause` chains
payloads that themselves conform to `Error`. Operations that specifically use
the payload's error meaning, such as `get`, carry `where E |= Error`.

## Core error types

### `TypeError`

```telos
/// A runtime type check failed.
data TypeError(
  expected: TypeDescriptor,
  /// What the VM tested: the value's most specific reified type.
  actual: TypeDescriptor,
  site: TypeCheckSite,
)

/// Where the failed check sits.
data TypeCheckSite {
  Argument(_ selector: Selector, _ slot: Int)   // slot order: positional, then labeled
  Assigned(_ selector: Selector)                // setter or subscript-set value
  Result(_ selector: Selector)                  // see DSP-RESULT-EXPECTS
  Field(_ owner: TypeDescriptor, _ name: Symbol)
  Cast
  Boundary                                      // a Dynamic → typed crossing
}

impl Error for TypeError {
  message -> String { "expected \(expected), got \(actual) at \(site)" }
}
```

`TypeError` doesn't carry the offending value. Add a `value: Any` component
only if handlers turn out to need it.

- **ERR-ROUTE-ARM-MISS.** When a selector entry exists but no route-set arm
  admits the call, the runtime error remains `TypeError`: `expected` is the
  normalized union from ROUTE-DIAG-EXPECTED-UNION, `actual` is the actual
  reified argument type, and `site` is the failing `Argument` or `Assigned`
  position. If the selector is absent entirely, dispatch follows the terminal
  miss and dNU rules instead. Static diagnostics may show route candidates,
  uncovered atoms, and meet-arm explanations without changing the runtime
  error representation.

### `MessageNotUnderstood` and `AccessError`

```telos
/// A terminal dispatch miss (DSP-DNU-ONLY-ON-MISS).
data MessageNotUnderstood(
  receiver: Any,
  sent: AnyMessage,            // `sent`, not `message`: ERR-COMPONENT-CLASH
)

impl Error for MessageNotUnderstood {
  message -> String {
    "\(receiver.class.name) does not understand '\(sent.selector)' with \(sent.argumentTypes) -> \(sent.expects)"
  }
}

impl MessageNotUnderstood {
  selector -> Selector { sent.selector }
  /// Near-miss selectors on the receiver's class, computed when asked for.
  suggestions -> List<Selector> { … }
}

/// An inaccessible method was selected. This is not a miss (DSP-ACCESS-NOT-MISS).
data AccessError(receiver: Any, selector: Selector)
impl Error for AccessError { message -> String { … } }
```

- `receiver` is `Any`, not a descriptor. Handlers and proxies need the
  object, and its class can be derived from it.
- `Message` carries the sender's types. See
  [typed-dispatch.md](typed-dispatch.md).
- The access-level component of `AccessError` waits on the access
  specification.

### Parse failures

```telos
/// Position in source text. `offset` (UTF-8 bytes, 0-based) is the authority.
/// `line` and `column` are 1-based; `column` counts code points.
data TextPosition(offset: Int, line: Int, column: Int)

/// Grouping trait for every parser's errors: `on(ParseFailure)` catches them all.
trait ParseFailure |= Error {
  position -> TextPosition
}

/// Universe fallback for parsers without their own error sum.
data ParseError(position: TextPosition, reason: String)
impl Error + ParseFailure for ParseError {
  message -> String { "\(position.line):\(position.column): \(reason)" }
}
```

Parsers with real structure, such as `semver`'s `VersionParseError` and the
text `IntParseError`, keep their own `data` sums and implement
`Error + ParseFailure`.

### I/O

```telos
/// A host I/O failure.
data IoError(
  kind: IoErrorKind,
  operation: IoOperation,
  path: Option<Path>,
  osCode: Option<Int>,
)

data IoErrorKind {
  NotFound, PermissionDenied, AlreadyExists, NotADirectory, IsADirectory,
  DirectoryNotEmpty, ReadOnlyFilesystem, StorageFull, UnexpectedEnd, TimedOut,
  ConnectionRefused, ConnectionReset, BrokenPipe, Unsupported, Other
}

data IoOperation {
  Open, Read, Write, Seek, Flush, Close, Remove, Rename,
  CreateDirectory, ReadDirectory, Metadata, Connect, Accept
}

impl Error for IoError { message -> String { … } }

/// Stream and resource protocol failures (`io.md` §Error identity).
data StreamError {
  Unflushed
  ConcurrentOperation
  InvalidByteCount(_ count: Int)
  WriteZero
  UseAfterClose
}
impl Error for StreamError { message -> String { … } }
```

- The runtime retries EINTR, so interruption is never surfaced as an error.
  Cancellation is a separate mechanism.
- Catch with `on(IoError)`, then match on `e.kind`.
- `NetworkError` is for protocol-level `data` errors (DNS, TLS). A conformance
  can't depend on `IoError`'s `kind`.

## Migration

1. Add `trait Error`, `final`, and `Result::Err`.
2. Rename the native root class to `ErrorObject`, with
   `impl Error for ErrorObject`. Trait conformance is not inherited:
   every legacy subclass that remains raisable during migration receives its
   own explicit `impl Error` (or is converted to its final `data` form)
   before `raise`/`throw` adopt the trait bound.
3. Move universe errors to `data` one module at a time, following the
   catalog and migration map in [planned diagnostic taxonomy](../../spec/lang/diagnostic/planned-taxonomy.md).
4. Make `raise` and `throw` accept `AnyError`.
5. Deprecate subclassing `ErrorObject`, then remove it.

Local `class TypeError is Error` declarations in `examples/telos-typing` and
`examples/symbolic` would shadow the core `TypeError`. Rename them during
migration.
