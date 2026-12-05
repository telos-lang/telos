# RIF-004 — Immediate-value fast paths

Priority: **P1**  
State: **OPEN**

## Goal

Exploit operations whose receiver is already represented directly in `Value` and whose canonical kernel is a tag/payload operation.

## First candidates

### Option

- `isSome`;
- `isNone`;
- `unwrapOr` where eager fallback semantics permit a simple select;
- `flatten` if representation semantics remain exact.

### Char

- `codePoint`;
- `utf8Length`;
- ASCII classification;
- simple case conversion;
- hash.

### Bool

- `not`.

Lazy `and`/`or` remain compiler-owned control-flow lowering; do not convert them to eager scalar intrinsic calls.

## Implementation rule

Reuse existing Value/primitive representation helpers. Runtime intrinsic metadata must not expose raw tag layout as language semantics.

## Acceptance

Each operation eliminates callable dispatch/activation and has representation-boundary tests, including nested Option wrappers and exact `===` behavior where relevant.
