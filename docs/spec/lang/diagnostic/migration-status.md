# Diagnostic migration status

Status: **non-normative implementation/design residue**, migrated 2026-11-16
from the former `docs/buildwork/ratified/core-errors.md`.

## Current versus target model

Current Telos:

```text
class Error
Result::Error
class-based argument/index/contract/runtime exceptions
data TypeError
data Unimplemented
data Unsupported
```

Retained future design:

```text
trait Error
type AnyError = any Error
Result::Err
data-based error families and grouping traits
```

The future model is not promoted because Universe source and VM handling still
use the current class-rooted/error-case surface in material places.

## Planned class-to-data migration

| Current identity/family | Planned identity |
|---|---|
| `ArgumentError` | data `ArgumentError` + `ArgumentFailure` |
| `InvalidIntervalError` | `IntervalError` |
| `IndexError`, `KeyError`, `SliceError` | `IndexingError` |
| `DuplicateKeyError`, `BijectionConflictError`, `RangeOverlapError` | `CollectionConflict` |
| `ZipLengthMismatchError` | `ZipLengthMismatch` |
| `NumericalRangeError`, `NumericalEvaluationError` | `NumericalError` |
| integer/float/bool parse errors | `ValueParseError` |
| current class `UnwrapError` | data-sum `UnwrapError` |
| pre/post/invariant classes | `ContractViolation` |
| `TimeoutError` | `Timeout` |
| `CannotYieldAcrossNativeFrame` | `FiberError::YieldAcrossNativeFrame` |
| stream/resource protocol classes | `StreamError` family |
| `MessageNotUnderstood` class | planned data `MessageNotUnderstood` |
| `Unimplemented`, `Unsupported` | already data; future Error-trait conformance only |

## Planned raisable contract

The retained proposal defines:

```telos
trait Error {
  message -> String
  cause -> Option<AnyError> = None
  final native raise() -> Never
}

type AnyError = any Error
```

During migration, a compatibility class root would be renamed
`ErrorObject` and explicitly conform to `Error`; trait conformance is not
inherited automatically.

This remains design history until the actual trait/raise/catch surface is
implemented.

## Result rename

The former proposal chose `Result::Err`. Current source and authoritative
[Result](result.md) still use `Result::Error`. No normative rename occurs
until the source/API migration lands.

## Superseded portions

The former core-errors document's operator-decline and bottom-intrinsic
control-flow rules are superseded by the authoritative intrinsic specs:

- [`unimplemented()`](../intrinsics/unimplemented.md)
- [`unsupported()`](../intrinsics/unsupported.md)
- [`unreachable()`](../intrinsics/unreachable.md)

Only diagnostic identity/migration information is retained here.

## Historical implementation tables

The deleted buildwork page contained a point-in-time exhaustive Rust
`RuntimeError` inventory and source-line migration notes. The stable semantic
mapping has been retained in [VM mapping plan](vm-mapping.md); stale source-line
coordinates remain available through Git history rather than being promoted.
