---
id: COLL007.C1.P4
status: IMPLEMENTED
completion: PARTIAL
verification: FOCUSED_PASS
---

# P4 — Sparse persistent order and bulk construction

Worktree: const-data; branch feat/const-data; baseline HEAD d7cde8d1c.
Existing concurrent callable, schema, and collection edits preserved.

## Production changes

- Path-copy removal prunes an empty leaf and any newly empty ancestors.
  Encounter ordinals and root depth are not renumbered; historical roots remain
  immutable. The existing final-entry canonicalization remains unchanged.
- Cached traversal skips the complete missing subtree span, not merely a leaf.
- Callback-free cached-hash rebuild constructs the order trie bottom-up in
  radix-sized chunks. Each order node is allocated once, with nil padding.
  This benefits mutable Map/Set freeze as well as explicit rebuilds.
- Initial push no longer allocates an unused empty root.

## Verification

Native order-cursor suite: 6 passed, including two new regressions covering
radix boundaries 0/1/31/32/33/1023/1024/1025 and pruned 1024-slot subtree,
subsequent insertion, historical roots, and forced GC.

Explicit churn probe passed. Sparse scan ns per live entry at ratios
1/2/4/8/32: 63/63/65/71/82 (P3: 60/93/130/218/782).
Rebuild cost: 186/155/151/150/169 microseconds; estimated heap allocation
84,320 bytes for each case. Single exploratory debug-profile runs, not
controlled release-profile benchmarks.

Explicit retained-memory probe passed (10 scenarios). Uses VM GC and identical
historical roots in each comparison, subtracting the initial VM baseline.
Latest-only post-GC sparse vs rebuilt bytes:

| Ratio | Sparse | Rebuilt |
| --- | ---: | ---: |
| 1/2/4/8 | 55,592 | 55,592 |
| 32 | 56,256 | 55,592 |

With 40 historical versions at 32x: sparse 1,899,824 bytes, rebuilt 1,911,600,
history only 1,856,008. Rebuild can increase retained memory by forfeiting
sharing with historical roots. No automatic compaction threshold selected.
See p4-retained.log for all measurements.

## Remaining gate

C02 artifact portability is not complete. The active executable schema v21
changes belong to the concurrent family-restriction implementation. Do not
assign the next constant tag or compatibility version independently. The
runtime-storage implementation spec permits artifact recipes only when frozen
storage is static/materializable; mutable BoundedStorage is not a constant.
When needed, encode FrozenStorage as immutable logical contents plus an exact
closed applied-type recipe, validate nominal origin/arity, dependencies,
resource bounds and cycle rejection, and retain the relocated type on the
materialized heap object. Do not infer element type from contents (especially
empty and widened storage), or serialize VM handles. Coordinate constant
capture, canonicalization, validation, codec and materialization together.
Source-level exact generic retention remains unverified.

PersistentVector/RingBuffer promotion and R001/R003/R006 remain open.
No release-profile performance conclusion or full workspace certification.

## Source integration follow-up

New regression `persistent_bulk_freeze_preserves_order_and_snapshots`
passed (33 entries in both MutMap and MutSet, boundary crossing, encounter
order, snapshot independence after mutation). See p4-bulk-source.log.

The broader existing P6 mutable hash fixture failed before execution during
semantic compilation: three incompatible Any equality overrides, unresolved
IndexError, and a Hash constraint diagnostic. See p4-broad-integration.log.
No semantic checker change or fixture weakening was made. The failure is not
attributed to P4 without an isolated baseline comparison.

Focused total: nine passing test invocations (six native regressions,
two explicit probes, one new source integration), one broad source
fixture blocked by semantic diagnostics. Scoped git diff --check passed.
