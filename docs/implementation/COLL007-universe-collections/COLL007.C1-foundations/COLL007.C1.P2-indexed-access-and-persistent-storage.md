---
id: COLL007.C1.P2
kind: plan
status: IN_PROGRESS
completion: PARTIAL
verification: BASELINE_BLOCKED
---

# P2 — Indexed-access and persistent storage foundations

## Implemented

- D031: Array and Bytes strict direct reads/writes; optional get normalizes
  prior to raw reads; fallback only on miss and receives the original index.
  Array at now returns T and first/last Option<T>. Default-valued subscript,
  raw ABI, String byte views, Buffer, Slice and Vector are not redefined.
- C02: checked Buffer::try_from_slice and heap copy-freeze/thaw via independent
  frozen Array backing. Thaw rejects mutable Array and too-small capacity.
  Existing Array nominal class is preserved; this is NOT FrozenStorage<T>
  source semantics, static materialization or a final representation decision.
  The existing Vec-to-boxed-slice conversion remains a host allocator boundary.
- P17: allocation-free candidate slot scanning under existing structural
  mutation guards; HAMT collision lookup, insert and remove preflight copy
  one pair at a time. No callback order or evidence-selection changes intended.
- P18: persistent Map exact-bit mapped-value no-op (not general semantic Eq);
  frozen backing for private entry/order arrays; Map and Set cursors cache
  a 32-slot leaf with explicit GC tracing and clear it on exhaustion.
  Digest scans no longer allocate a live-entry snapshot; no digest caching
  or new prehash/devirtualization, and Map value hashing roots its source.
- Tests: Array/Bytes integration, scalar Map replacement integration and native
  test, sparse order index with GC, copy-freeze/thaw with GC and aliasing.

## Remaining

- C02 nominal storage integration and source builder visibility; prove exact
  Value identity, GC, native surface and static/artifact contracts.
- R001 and R006 remain open; no ordered topology or new Hash behavior.
- Complete explicit callback trace, collision/reentry and churn verification.
- P18 tombstone compaction and thresholds still measurement-gated.
- No new public collection types yet; R003 remains open.
- Full workspace, release, native surface, benchmarks and canonical artifact
  refresh are not certified.

See STATUS.md for actual command results and residual blockers.
