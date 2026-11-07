# Core errors

Status: ratified within the future proposal on 2026-11-04. Closes G5 within the
proposal. Proposes converting every remaining universe error class to `data`,
and classifying each VM `RuntimeError` variant (`telos-core/src/error.rs`).

Amended within the proposal on 2026-11-05 (BW-076 to BW-078): `Unsupported`
becomes a two-case sum,
`Unimplemented.holder` is pinned to the declaring type, and the bilateral
operator decline marker becomes VM-internal (OP-DECLINE-NEVER).

## Conversion rules

- **ERR-SUBCLASS-TO-TRAIT.** An old error subclass hierarchy that callers
  catch hierarchically becomes a grouping supertrait. Each former class
  becomes a `data` type implementing it. `on(ArgumentFailure)` keeps catching
  what `on(ArgumentError)` used to catch.
- **ERR-FAMILY-TO-SUM.** Sibling classes that together form a closed family
  become one `data` sum, as `IndexError`, `KeyError` and `SliceError` become
  `IndexingError`.
- **ERR-SHARED-PAYLOAD.** When many cases share the same payload, use a
  product with a kind sum, as `IoError` does. Otherwise use a sum with
  per-case payloads.
- **ERR-NO-SINGLETONS.** Sentinel singletons (`Unimplemented.instance`, the
  `unsupported` constant) are removed. Each raise builds a value carrying its
  context. `data` equality makes identity sentinels unnecessary. The bilateral
  operator decline marker is not a surface value either (OP-DECLINE-NEVER).
- **ERR-FATAL-NOT-ERROR.** A VM internal-invariant failure is not an `Error`.
  It is not catchable, and it aborts the fiber with a diagnostic. Only
  `Error` values unwind through `on(_)`.
- **ERR-TYPED-AWAY.** A runtime failure that the proposal's ratified type rules make
  impossible in typed code survives only on Dynamic paths. There it raises
  `TypeError`, `ArgumentError` or `MessageNotUnderstood`, never a bespoke
  error.

Every type below derives `message` from its components (ERR-DERIVED-MESSAGE)
and has no stored `message` component. `impl` blocks are omitted unless they
add something beyond `message`.

## Grouping traits

```telos
trait ArgumentFailure |= Error {}
trait NumericFailure |= Error {}
// Already ratified within the proposal: NetworkError, ParseFailure (errors.md)
```

## Arguments

```telos
/// A callable rejected an argument value that its type admits.
data ArgumentError(
  selector: Option<Selector>,       // None when raised outside a known callable
  slot: Option<Int>,                // slot order: positional, then labeled
  reason: String,
)
impl Error + ArgumentFailure for ArgumentError { message -> String { … } }

impl ArgumentError {
  /// Fills `selector` from the raising frame (REIFY-FRAME) and leaves `slot` empty.
  native Self.because(_ reason: String) -> ArgumentError
}

/// An interval argument was rejected.
data IntervalError(lower: Any, upper: Any, problem: IntervalProblem)
data IntervalProblem { Unordered, EmptyWhereNonEmptyRequired }
impl Error + ArgumentFailure for IntervalError { message -> String { … } }
```

## Collections

```telos
/// Strict access failed.
data IndexingError {
  Index(index: Int, count: Int)
  Key(key: Any)
  Slice(lower: Int, upper: Int, count: Int)
}

/// Building or updating a collection hit a conflict.
data CollectionConflict {
  DuplicateKey(key: Any)                       // map literal construction
  BijectionConflict(key: Any, value: Any)
  RangeOverlap(lower: Any, upper: Any)         // strict RangeMap insertion
}

/// A strict zip found operands of unequal length.
data ZipLengthMismatch(
  position: Int,          // index at which the first operand ran out
  exhausted: Int,         // 0-based index of that operand
)
```

Keys and bounds are `Any`. Catch sites rarely know the collection's type
arguments, and derived equality over `Any` dispatches `==`.

## Arithmetic and numerics

```telos
/// A primitive arithmetic operation failed.
data ArithmeticError {
  DivisionByZero(operation: Selector)
  Overflow(operation: Selector, target: TypeDescriptor)
  Conversion(operation: Selector, from: TypeDescriptor, to: TypeDescriptor)
  NonFinite(operation: Selector)
  InvalidShift(count: Int)
  InvalidBitIndex(index: Int)
  Undefined(operation: Selector)               // for example, an operation with no defined value at its arguments
}
impl Error + NumericFailure for ArithmeticError { message -> String { … } }

/// A numerical algorithm failed.
data NumericalError {
  OutOfRange(operation: Selector)              // a valid argument or result outside the supported range
  DidNotConverge(operation: Selector, iterations: Int)
}
impl Error + NumericFailure for NumericalError { message -> String { … } }
```

`Rational.failDivisionByZero`, which forces a division by zero to raise, is
replaced by raising `ArithmeticError::DivisionByZero(#/(_))` directly.

## Text

```telos
/// Bytes are not valid UTF-8.
data Utf8Error(validUpTo: Int, errorLength: Option<Int>)

/// Text did not parse as a value of `target` (Int, Float, Bool, …).
data ValueParseError(
  target: TypeDescriptor,
  position: TextPosition,
  reason: ValueParseReason,
)
data ValueParseReason { Empty, InvalidCharacter, Overflow, Underflow, InvalidLiteral }
impl Error + ParseFailure for ValueParseError { message -> String { … } }

/// Selector text did not parse (selectors.md).
data SelectorSyntaxError(position: TextPosition, reason: String)
impl Error + ParseFailure for SelectorSyntaxError { message -> String { … } }

/// `Selector.make` received components that violate selector formation.
data SelectorFormationError {
  SlotOrder                                    // a labeled slot precedes a positional one
  KindBaseMismatch(kind: SelectorKind, base: SelectorBase)
  DuplicateLabel(label: Symbol)
}
```

```telos
/// URI text did not parse (reflection-metadata.md).
data UriSyntaxError(position: TextPosition, reason: String)
impl Error + ParseFailure for UriSyntaxError { message -> String { … } }
```

`IntParseError`, `FloatParseError` and `BoolParseError` become
`ValueParseError`. Catch with `on(ValueParseError)` and match on `target`, or
with `on(ParseFailure)`.

## Unwrapping, matching and contracts

```telos
/// `Option` or `Result` unwrapping failed.
data UnwrapError {
  EmptyOption(note: Option<String>)            // `note` holds an `expect(_)` message
  ErrResult(error: Any, note: Option<String>)
}
impl Error for UnwrapError {
  message -> String { … }
  /// An `ErrResult` whose payload is an error chains it.
  cause -> Option<AnyError> {
    match self {
      UnwrapError::ErrResult(e, _) => if e is AnyError { Some(e) } else { None }   // REIFY-TYPETEST narrows
      UnwrapError::EmptyOption(_) => None
    }
  }
}

/// A refutable destructuring or a non-exhaustive Dynamic match found no arm.
data MatchError(value: Any)

/// A design-by-contract check failed.
data ContractViolation(
  kind: ContractKind,
  holder: TypeDescriptor,
  selector: Option<Selector>,      // None for class invariants checked outside a member
  condition: String,               // the contract's source text
)
data ContractKind { Precondition, Postcondition, Invariant }
```

`Result<T, E>.get()` where `E |= Error` raises `e` itself (errors.md).
General `unwrap()`/`expect(_)` instead raise `UnwrapError::ErrResult`; if the
payload itself conforms to `Error`, `cause` chains it. Thus `ErrResult` is the
typed wrapper for general extraction failure rather than an unreachable
non-Error-only branch.

## Operations, time, concurrency, resources

```telos
/// A declared member has no implementation yet.
/// `holder` is the type that *declares* the member, not the receiver's type
/// (UNIMPL-HOLDER), matching the holder of `Method<H, Sel>` (methods.md).
data Unimplemented(holder: TypeDescriptor, selector: Selector)
impl Error for Unimplemented {
  message -> String { "\(holder).\(selector) is not implemented" }
}

/// The receiver intentionally does not support the operation.
data Unsupported {
  /// A member the receiver's type deliberately lacks. `receiver` is the
  /// receiver's runtime type.
  Member(receiver: TypeDescriptor, selector: Selector)
  /// A bilateral operator whose direct and reflected candidates both declined.
  /// The reflected selector is derivable from `operator`.
  Operands(operator: Selector, left: TypeDescriptor, right: TypeDescriptor)
}
impl Error for Unsupported {
  message -> String {
    match self {
      Unsupported::Member(r, s)      => "\(r) does not support \(s)"
      Unsupported::Operands(o, l, r) => "unsupported operands for \(o): \(l) and \(r)"
    }
  }
}

/// An operation exceeded its time budget.
data Timeout(after: Duration, operation: Option<Selector>)

/// A fiber operation is not possible in the current execution context.
data FiberError {
  YieldAcrossNativeFrame(native: Option<Selector>)
  DeadFrame
}

/// A user-visible mutation was rejected.
data MutationError {
  ConcurrentCollection(collection: String)
  FrozenCollection(collection: String)
  ImmutableVariantPayload
}

/// A runtime resource limit was reached.
data ResourceExhausted {
  Memory(requested: Int)
  Capacity(requested: Int, limit: Int)         // list, byte buffer, interner and option-nesting limits
  Depth(limit: Int)                            // call or recursion depth, including `==` descent (EQ-CYCLE-DEPTH)
  TypeDepth(limit: Int)                        // reified type nesting (REIFY-LIMIT)
  SendArity(found: Int, limit: Int)
}

/// The platform entropy source failed.
data EntropyError(osCode: Option<Int>)
```

- **RESOURCE-MEMORY-BUDGET.** `ResourceExhausted::Memory` means a
  Telos/runtime-managed allocation budget rejected a request while reserved
  capacity still exists to construct the structured error. It does not promise
  recovery from arbitrary host/global allocator exhaustion. `requested` is
  recorded in a bounded domain representable as `Int`.
- **MEMORY-HOST-OOM-FATAL.** Host/global allocator failure outside that managed
  policy is fatal under ERR-FATAL-NOT-ERROR. The runtime does not recursively
  attempt to allocate a ResourceExhausted value, traceback, rendered string or
  ordinary raise envelope after such failure.
- **RAISE-MEMORY-DEGRADED.** Managed memory exhaustion may use a bounded
  degraded envelope: structured error identity and minimal origin are
  authoritative; full traceback/rendering may be deferred or omitted.

- `unimplemented()` and `unsupported()` become intrinsic helpers of type
  `Never`. They fill `holder`, `receiver` and `selector` from the raising
  frame (REIFY-FRAME). Neither type has an instance, `call` or global.
- `Unimplemented` and `Unsupported` stay separate types (UNIMPL-SEPARATE):
  tests and tooling catch the first to skip stubs, while the second is a
  legitimate runtime answer. Neither joins a grouping trait, since nothing
  catches them hierarchically.
- `IoErrorKind::Unsupported` (errors.md) is a platform kind of `IoError`. It
  is not caught by `on(Unsupported)`.

### Operator decline

Bilateral operators (`+`, `<=>` and the like) let a candidate decline an
operand pair so the VM tries the reflected candidate. The decline signal is
not a surface value.

- **OP-DECLINE-NEVER.** `unsupported()` behaves like a `return` from the
  enclosing method and has type `Never`. Its effect depends on how the frame
  was entered:

  | Entry | Effect of `unsupported()` |
  |---|---|
  | Bilateral probe (`TryInvokeExact`) | The frame returns the VM-internal decline marker. `JumpIfUnsupported` branches on it. |
  | Any other send, e.g. `a.+(b)` | Raises `Unsupported::Member(receiver, selector)`, filled from the frame. |

- **OP-DECLINE-INTERNAL.** The decline marker has no class and cannot be
  named, stored, returned, or compared by user code. The VM root
  `SemanticRoots.unsupported` is removed. Native primitives decline through
  the same internal channel. A decline that reaches a non-probe return
  boundary is converted to `Unsupported::Member`.
- **OP-DECLINE-EXHAUSTED.** When both candidates decline or are absent,
  `RaiseUnsupported` raises `Unsupported::Operands(operator, left, right)`.
- A closure inside an operator body that calls `unsupported()` uses the
  existing non-local `return` path to the enclosing method.
- An entry-check failure in a probe frame also declines (OP-PROBE-ENTRY). The typing
  of reflected candidates is in [core-traits.md](core-traits.md#reflected-operators).

Gate: `scripts/bench.sh vm` and the Wren comparisons, because native return
paths and operator dispatch change.
- `UseAfterCloseError` and the stream errors already live in `StreamError`
  (errors.md).


## VM `RuntimeError` mapping

The table is exhaustive for the current Rust `RuntimeError` enum. Variants
that typed semantics make impossible are either rejected before execution or
classified as an implementation invariant if they nevertheless reach the VM.

| VM variants | Becomes |
|---|---|
| `Raise` | the raise envelope `Raised` (errors.md) |
| `DivideByZero`, `NumericOverflow`, `NumericConversion`, `NonFiniteNumber`, `InvalidShift`, `InvalidBitIndex`, `UndefinedNumericOperation`, `NumericLimit` | `ArithmeticError` cases |
| `NumericText` | `ValueParseError` |
| `Type`, `TypeConversion`, `InvalidCompareReturn` | `TypeError` with the matching site |
| `InvalidHash` | `TypeError(site: Result(#hash))` |
| `Arity`, `ArgumentError`, `DuplicateArgumentLabel`, `ComputedLabelNotSymbol`, `NonIterableStarOperand`, `InvalidStarStarOperand`, `InvalidStarStarStarOperand`, `NonSymbolMapKeyInExpansion`, `NonSymbolRecordKeyInExpansion`, `RecordFieldKeyType`, `RecordLabelNotSymbol`, `DuplicateProductLabel` | Dynamic paths only (ERR-TYPED-AWAY): `TypeError(site: Argument(…))` or `ArgumentError` |
| `SelectorPatternMismatch` | `DynamicFamily` only: `TypeError(site: Argument(…))` |
| `AssociatedFamilyNoMatchingCandidate` | Dynamic/reflective associated-family call only: `TypeError(site: Argument(…))` |
| `NotAnAssociatedFamily`, `InstantiateNonClass`, `AccessFieldsNonInstance`, `AbstractClass`, `DirectEnumRootInstantiation` | typed code rejects the operation; a Dynamic/reflective boundary raises `TypeError(site: Boundary)` |
| `StrictZipLengthMismatch` | `ZipLengthMismatch` |
| `PatternMismatch` | `MatchError` |
| `UnsupportedOperation` | `Unsupported::Operands` |
| `ResourceLimit`, `ListCapacityLimit`, `ByteBufferLimit`, `DepthExceeded`, `OptionNestingLimit`, `SendArityExceedsLimit` | `ResourceExhausted` cases |
| `ListAllocationFailure`, `ByteBufferAllocation` | `ResourceExhausted::Memory` only after the allocation attempt is routed through RESOURCE-MEMORY-BUDGET; unrecoverable host OOM is MEMORY-HOST-OOM-FATAL instead |
| `DeadFrameError` | `FiberError::DeadFrame` |
| `ConcurrentMutation` | `MutationError::ConcurrentCollection` |
| `FrozenMutation` | `MutationError::FrozenCollection` |
| `ImmutableCasePayload` | `MutationError::ImmutableVariantPayload` |
| `UndefinedVariable`, `UninitializedBinding`, `UninitializedField` | source/definite-initialization diagnostics. If malformed or stale executable state lets one reach ordinary VM execution, it is fatal; `Dynamic` does not make lexical names dynamically valid. |
| `InvalidSetSuper`, `InvalidSetClass`, `FrozenNamespace`, `NotAllowed`, `InvalidSuperClass`, `IncompatibleMethodLayout`, `DuplicateRestMethodFamily` | tooling/declaration time: `AccessError` under tooling authority, otherwise compile/link rejection |
| `InvalidVariantPayloadSlot`, `UnknownVariantId` | fatal internal invariant: source cannot manufacture an invalid registered-variant slot/id |
| `Message` | legacy catch-all has no stable surface mapping and must have zero construction sites before this proposal is adopted; any residual execution is fatal |
| `Internal` | fatal (ERR-FATAL-NOT-ERROR) |

## Migration map

| Old class | New |
|---|---|
| `ArgumentError` | `ArgumentError` (`data`) + `ArgumentFailure` |
| `InvalidIntervalError` | `IntervalError` |
| `IndexError`, `KeyError`, `SliceError` | `IndexingError` |
| `DuplicateKeyError`, `BijectionConflictError`, `RangeOverlapError` | `CollectionConflict` |
| `ZipLengthMismatchError` | `ZipLengthMismatch` |
| `NumericalRangeError`, `NumericalEvaluationError` | `NumericalError` |
| `Utf8Error` | `Utf8Error` (`data`) |
| `IntParseError`, `FloatParseError`, `BoolParseError` | `ValueParseError` |
| `UnwrapError` | `UnwrapError` (`data`) |
| `PreconditionError`, `PostconditionError`, `InvariantError` | `ContractViolation` |
| `Unimplemented`, `Unsupported` | `Unimplemented`, `Unsupported` (`data`, no singletons) |
| `TimeoutError` | `Timeout` |
| `CannotYieldAcrossNativeFrame` | `FiberError::YieldAcrossNativeFrame` |
| `UseAfterCloseError`, `UnflushedError`, `ConcurrentOperationError`, `StreamProtocolError`, `WriteZeroError` | `StreamError` (errors.md) |
| `EntropyError` | `EntropyError` (`data`) |
| `MessageNotUnderstood` | `MessageNotUnderstood` (`data`, errors.md) |

Package-level errors (`telogue`, `measure`, `nanoid` and others) follow the
same rules in their own packages. They are not part of the universe
migration.

## Invariants

| ID | Statement |
|---|---|
| RESOURCE-MEMORY-BUDGET | catchable memory exhaustion is a managed-budget rejection with reserve available |
| MEMORY-HOST-OOM-FATAL | unrecoverable host allocator exhaustion is fatal and does not allocate an Error |
| RAISE-MEMORY-DEGRADED | managed memory exhaustion may omit/defer nonessential envelope materialization |
| ERR-SUBCLASS-TO-TRAIT | hierarchically caught subclass trees become grouping supertraits |
| ERR-FAMILY-TO-SUM | closed sibling families become one `data` sum |
| ERR-SHARED-PAYLOAD | many cases sharing a payload become a product plus a kind |
| ERR-NO-SINGLETONS | no sentinel error singletons; every raise carries context |
| ERR-FATAL-NOT-ERROR | internal VM faults are fatal, never `Error` values |
| ERR-TYPED-AWAY | failures impossible in typed code surface only on Dynamic paths, as `TypeError`, `ArgumentError` or `MessageNotUnderstood` |
| OP-DECLINE-NEVER | `unsupported()` is `Never`: it declines in a bilateral probe frame and raises `Unsupported::Member` elsewhere |
| OP-DECLINE-INTERNAL | the decline marker is VM-internal and never a surface value |
| OP-DECLINE-EXHAUSTED | both candidates declining raises `Unsupported::Operands` |
| UNIMPL-HOLDER | `Unimplemented.holder` is the declaring type |
| UNIMPL-SEPARATE | `Unimplemented` and `Unsupported` stay separate types |
