# Diagnostic migration status

Status: **non-normative implementation/design residue**, migrated 2026-11-16
from the former `docs/work/history/buildwork/ratified/core-errors.md`.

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

The full future `trait Error`, `AnyError`, `Raised` envelope, exact
component-witness rules, typed `throw` and trait-based catch semantics
are preserved in [Planned raisable values](planned-raising-and-result.md).
The full proposal is not current language behavior.

The [concurrency library](../../universe/concurrency.md#4-failure-occurrences)
already uses `universe.diagnostic.error::Raised` for captured occurrences.
A task or future can preserve the occurrence of a thrown failure while its
public failure payload remains `Error`. This narrower use does not establish
the proposed trait-based catch or typed-throw rules.

The current Universe root is `native base class Error is Object` with
`raise() -> Dynamic`, and the class still carries legacy message/kind/cause/
displacement fields. This is a migration precondition, not a reason to
weaken the accepted future contract.

### Required migration sequence

1. Introduce the target `trait Error`, `final` and `Result::Err`
   coherently with checker, compiler, and source migration.
2. Rename the old root class to `ErrorObject`; add explicit `impl Error`
   to it and to each still-raisable legacy subclass. Trait conformance is
   not inherited through the old class tree.
3. Convert the individual Universe error families to structured `data`,
   following [planned taxonomy](planned-taxonomy.md), without losing catches.
4. Change `raise`, `throw`, `on` and typed `Result` propagation to
   accept the verified `AnyError`/trait witnesses and preserve VM envelope
   and fatal-boundary distinctions.
5. Deprecate subclassing `ErrorObject` and retire it only after all
   source, artifact and compatibility consumers have migrated.

Local example declarations that shadow the Universe `TypeError` must also
be renamed during adoption. None of these steps is certified here.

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
