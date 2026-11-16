# Argument, indexing, and contract errors

Status: **authoritative for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the current class-based argument/indexing/contract
exception identities exposed by `universe.diagnostic`.

## Argument and collection exceptions

The current hierarchy includes:

```telos
base class ArgumentError is Error {}
class KeyError is Error {}
class IndexError is Error {}
class SliceError is Error {}
class DuplicateKeyError is Error { ... }
class BijectionConflictError is Error {}
class InvalidIntervalError is ArgumentError {}
class RangeOverlapError is ArgumentError {}
```

These are distinct current identities. The proposed consolidation into
`IndexingError`, `CollectionConflict`, and `IntervalError` is not current
surface semantics.

`DuplicateKeyError` retains the duplicated key as observable payload.

## Design-by-contract exceptions

The current contract failures are separate classes:

```telos
class PreconditionError is Error {}
class PostconditionError is Error {}
class InvariantError is Error {}
```

The future `ContractViolation(kind, holder, selector, condition)` product is
preserved in [Planned diagnostic taxonomy](planned-taxonomy.md), not asserted
as current behavior.

## Publication

Collection/argument operations that fail validation do not gain permission to
publish a partial mutation merely because the error is catchable. The
collection's own specification determines its atomicity/publication contract.
