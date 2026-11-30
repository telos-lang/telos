# Core-trait migration status

Status: **non-normative implementation/design residue**, migrated 2026-11-16
from the former `docs/work/history/buildwork/ratified/core-traits.md`.

The authoritative trait contracts are the sibling files in this directory.
This page preserves ratified-but-not-yet-promotable decisions and known
implementation discrepancies so deleting the buildwork monolith loses no
active design information.

## Not yet promoted

The following former core-trait decisions remain contingent on implementation
closure or a dedicated accepted specification:

- coinductive `Eq`/`Hash` proof through recursive `data`, including
  SCC-atomic publication and rejection of type-argument-growing cycles;
- compiler-generated trailing `deriving Enum` for nullary sums, including
  exact-application filtering and reflection-authority rules;
- `any Hash` as the explicit heterogeneous-key existential and
  `any Hash |= Hash`;
- Dynamic generic inference choosing `any Tr` for an otherwise unmatched
  dispatchable trait bound;
- the final ordering bound of `RangeMap`;
- removing all remaining runtime key-admission checks once reflective
  construction enforces the same `Hash` bound;
- a streaming `Hasher` API and any HashDoS policy;
- an identity/`===`-keyed collection;
- a future formatting capability such as `Show`;
- any narrowing of `Ord#<=>` through richer route-dependent type functions;
- a possible future generalization of unary operator traits such as `Neg`
  and `BitNot` to associated result types; this is not part of the accepted
  bilateral operator contract and is not inferred from reflected operators;
- reserving/introducing a `Seq` capability for ordered positional access.

## Current naming discrepancies

The accepted iteration API uses `Iter`/`Iterate`, but the current exported
strict zip adapter is `StrictZipIter`; the old buildwork proposal's `ZipIter`
rename has not been adopted.

The current type-test vocabulary is already `TestOf<B>`/`Narrow<B>`; its
semantic owner is [Type values](../typing/type-values.md).

## Object/hash source lag

The authoritative class-tower and hashing specifications make `hash`
capability-gated and distinguish identity hashing from ordinary Hash
conformance. Some Universe source still exposes legacy `Object#hash`
placement. That source surface is implementation debt; it does not reopen the
accepted class-tower split.

## Recursive equality depth

The old proposal paired cyclic mutable structural equality with a
`ResourceExhausted::Depth` error. The current diagnostic surface has not
completed that error-family migration, so this exact failure identity remains
part of the diagnostic migration plan rather than the current trait contract.

## Historical implementation notes

The deleted buildwork page also contained stale source-line inventories and
benchmark staging for the original migration. Git history retains those
records; they are not semantic specification and are intentionally not copied
into the normative trait corpus.
