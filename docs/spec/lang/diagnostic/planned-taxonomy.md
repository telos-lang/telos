# Planned data-error taxonomy

Status: **non-normative accepted migration design**, migrated 2026-11-16 from
the former `docs/work/history/buildwork/ratified/core-errors.md`.

This page preserves the ratified target error taxonomy without claiming that it
is the current runtime surface. Current behavior is owned by the other
diagnostic specifications.

The target model assumes the separately proposed migration from class
`Error` to a law-bearing `trait Error`.

## Conversion rules

- subclass trees used for hierarchical catching become grouping supertraits;
- closed sibling error families become one `data` sum;
- families with a shared payload may become a product plus a kind enum;
- sentinel singleton errors are replaced by structured values carrying context;
- internal VM invariant failures remain fatal rather than becoming catchable
  Error values;
- failures made impossible by static typing survive only at explicit
  Dynamic/reflective boundaries.

## Grouping traits

Target grouping capabilities include:

```telos
trait ArgumentFailure |= Error {}
trait NumericFailure |= Error {}
trait NetworkError |= Error {}
trait ParseFailure |= Error {
  position -> TextPosition
}
```

## Arguments

```telos
data ArgumentError(
  selector: Option<Selector>,
  slot: Option<Int>,
  reason: String,
)

data IntervalError(
  lower: Any,
  upper: Any,
  problem: IntervalProblem,
)

data IntervalProblem {
  Unordered
  EmptyWhereNonEmptyRequired
}
```

## Collections

```telos
data IndexingError {
  Index(index: Int, count: Int)
  Key(key: Any)
  Slice(lower: Int, upper: Int, count: Int)
}

data CollectionConflict {
  DuplicateKey(key: Any)
  BijectionConflict(key: Any, value: Any)
  RangeOverlap(lower: Any, upper: Any)
}

data ZipLengthMismatch(
  position: Int,
  exhausted: Int,
)
```

## Arithmetic and numerics

```telos
data ArithmeticError {
  DivisionByZero(operation: Selector)
  Overflow(operation: Selector, target: TypeDescriptor)
  Conversion(operation: Selector, from: TypeDescriptor, to: TypeDescriptor)
  NonFinite(operation: Selector)
  InvalidShift(count: Int)
  InvalidBitIndex(index: Int)
  Undefined(operation: Selector)
}

data NumericalError {
  OutOfRange(operation: Selector)
  DidNotConverge(operation: Selector, iterations: Int)
}
```

## Text and parsing

```telos
data Utf8Error(validUpTo: Int, errorLength: Option<Int>)

data ValueParseError(
  target: TypeDescriptor,
  position: TextPosition,
  reason: ValueParseReason,
)

data ValueParseReason {
  Empty
  InvalidCharacter
  Overflow
  Underflow
  InvalidLiteral
}

data SelectorSyntaxError(position: TextPosition, reason: String)

data SelectorFormationError {
  SlotOrder
  KindBaseMismatch(kind: SelectorKind, base: SelectorBase)
  DuplicateLabel(label: Symbol)
}

data UriSyntaxError(position: TextPosition, reason: String)
```

### Source text positions and generic parse failure

The future parser-error contract uses a shared value-position model. Byte offset
is authoritative; line and code-point column are derived/validated views.

```telos
data TextPosition(
  offset: Int,   // UTF-8 bytes, zero-based
  line: Int,     // one-based
  column: Int,   // Unicode code points, one-based
)

data ParseError(position: TextPosition, reason: String)
impl Error + ParseFailure for ParseError {
  message -> String = "\\(position.line):\\(position.column): \\(reason)"
}
```

Every conformer to `ParseFailure` supplies a `position` of this exact
type, so `on(ParseFailure)` can handle package-specific parser errors.
Specialized parsers, such as version and numeric parsers, retain their own
structured error types and conform explicitly.

## Unwrapping, matching, and contracts

```telos
data UnwrapError {
  EmptyOption(note: Option<String>)
  ErrResult(error: Any, note: Option<String>)
}

data MatchError(value: Any)

data ContractViolation(
  kind: ContractKind,
  holder: TypeDescriptor,
  selector: Option<Selector>,
  condition: String,
)

data ContractKind {
  Precondition
  Postcondition
  Invariant
}
```

## Operations, time, concurrency, and resources

```telos
data Timeout(after: Duration, operation: Option<Selector>)

data FiberError {
  YieldAcrossNativeFrame(native: Option<Selector>)
  DeadFrame
}

data MutationError {
  ConcurrentCollection(collection: String)
  FrozenCollection(collection: String)
  ImmutableVariantPayload
}

data ResourceExhausted {
  Memory(requested: Int)
  Capacity(requested: Int, limit: Int)
  Depth(limit: Int)
  TypeDepth(limit: Int)
  SendArity(found: Int, limit: Int)
}

data EntropyError(osCode: Option<Int>)
```

`Unimplemented` and `Unsupported` already exist as structured data in the
current implementation; only their future `Error`-trait conformance remains
part of this migration.

## Dispatch miss and access failures (future data forms)

```telos
data MessageNotUnderstood(
  receiver: Any,
  sent: AnyMessage,
)

impl Error for MessageNotUnderstood {
  message -> String { ... }
}

impl MessageNotUnderstood {
  selector -> Selector = sent.selector
  suggestions -> List<Selector> { ... } // computed on demand
}

data AccessError(
  receiver: Any,
  selector: Selector,
)
impl Error for AccessError { message -> String { ... } }
```

`sent` is named to avoid colliding with the required `Error.message`
getter. `receiver` is the actual value (`Any`), not only its descriptor.
Near-miss suggestions are computed, not part of structural error identity.
A selected but inaccessible member is **not** an ordinary dispatch miss.
A future access-level payload is deferred until the access contract is stable.
The current class-based `MessageNotUnderstood` remains authoritative until
migration; see [runtime exceptions](runtime-exceptions.md).

## I/O and stream failures (future data forms)

```telos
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

data StreamError {
  Unflushed
  ConcurrentOperation
  InvalidByteCount(_ count: Int)
  WriteZero
  UseAfterClose
}
```

`IoError` is a product with a kind enumeration rather than a sum of
individually duplicative payloads. The platform retries EINTR internally;
interruption is not a surfaced `IoErrorKind`. Cancellation has a distinct
control mechanism. `NetworkError` groups protocol errors (for example
DNS/TLS) and cannot be conditionally derived from `IoError.kind`.
The target replaces current class-based stream errors only when the source
and VM migration is implemented. It introduces no current API removal.

## Resource policy retained from the proposal

A future catchable `ResourceExhausted::Memory` means a runtime-managed budget
rejected a request while sufficient reserve remains to construct the structured
error. Arbitrary host/global allocator exhaustion is fatal and must not recurse
into ordinary error allocation.

A managed memory-exhaustion envelope may degrade nonessential rendering or
traceback detail while preserving structured error identity and minimal origin.
