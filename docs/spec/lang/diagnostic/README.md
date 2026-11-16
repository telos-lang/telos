# Diagnostics, errors, and runtime failure

Status: **authoritative index for Telos NEXT**, accepted 2026-11-16.

Semantic ownership: the current guest error/raise model, structured runtime type
failures, bottom-intrinsic failure values, Result failure values, and the
boundary between recoverable guest failure and fatal VM faults.

## Canonical specifications

| Domain | Owner |
|---|---|
| Guest raise plane and Error root | [Error model](error-model.md) |
| Result success/failure values | [Result](result.md) |
| Runtime type-check failures | [Type errors](type-errors.md) |
| Exact Method acquisition failures | [Method acquisition errors](method-acquisition-errors.md) |
| Argument, indexing and contract exceptions | [Argument and contract errors](argument-and-contract-errors.md) |
| Bottom-intrinsic structured failures | [Bottom-intrinsic errors](bottom-errors.md) |
| Other current runtime exception identities | [Runtime exception families](runtime-exceptions.md) |
| Future raisable trait, catch semantics, and Result extraction | [Planned raisable protocol](planned-raising-and-result.md) |
| Future data-error taxonomy retained from buildwork | [Planned diagnostic taxonomy](planned-taxonomy.md) |
| Future VM-to-language mapping | [VM mapping plan](vm-mapping.md) |
| Implementation migration state | [Migration status](migration-status.md) |

The sibling planned/migration pages are intentionally non-normative. They
preserve accepted design work that has not yet met the repository's promotion
standard.

Compiler-owned source forms such as `unimplemented()`, `unsupported()`, and
`unreachable()` are specified under
[bottom intrinsics](../intrinsics/).
