# Planned data-error taxonomy

Status: **non-normative accepted migration design**, migrated 2026-11-16 from
the former `docs/buildwork/ratified/core-errors.md`.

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
trait ParseFailure |= Error {}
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

## Resource policy retained from the proposal

A future catchable `ResourceExhausted::Memory` means a runtime-managed budget
rejected a request while sufficient reserve remains to construct the structured
error. Arbitrary host/global allocator exhaustion is fatal and must not recurse
into ordinary error allocation.

A managed memory-exhaustion envelope may degrade nonessential rendering or
traceback detail while preserving structured error identity and minimal origin.
