# Architecture verification audit — 2026-12-03

Status: COMPLETE — architectural verification pass; implementation and release performance qualification remain open.

Audited checkout: `feat/const-data`, HEAD `b57dc17db6347a6f4e38e36ee6316f52ebc7a471`, dirty worktree.

This audit verifies the optimization tickets against the live implementation rather than treating the 2026-12-02 ticket set as an implementation specification. The first batch covers OPT-001 through OPT-004 because they share the runtime typing authority, call preparation, metadata ownership and relation-kernel boundary.

The checkout had 148 `git status --short` entries at the start of this batch. Existing optimization and stabilization work is concurrent work and is not attributed to this audit.

## Batch 1 verdicts

| Ticket | Verdict | Current conclusion |
|---|---|---|
| OPT-001 | PARTIALLY CONFIRMED | Concurrent work added `ArtifactReceiverAuthority`, which resolves owner-routed nominal hierarchy/callable authority for the installed artifact prefix; the fresh inherited-reflection regression passes. Direct recency-selected associated projection/conformance consumers and incomplete trait-proof composition remain. |
| OPT-002 | PARTIALLY CONFIRMED | Empty and closed call-entry recipes, monomorphic owner specialization, unconstrained conformance and immutable payload sharing are already optimized. Template recipes still reinstantiate per call, and constrained conformance still rebuilds proof/materialization products. Their runtime impact needs attribution. |
| OPT-003 | CONFIRMED | Core runtime type, conformance and existential registries and the runtime type overlay remain append-only without a complete byte/node policy. Several ID paths still panic or truncate at `u32` boundaries. Payload sharing reduced duplication but did not bound retained cardinality. |
| OPT-004 | CONFIRMED | General relation and behavioral-surface entry points still construct `RuntimeTypes` and call `build_hierarchy`, which scans every loaded pool and declaration. The persistent metadata hierarchy is not used by those entry points. |

No ticket is closed by this batch. The audit has established current source behavior; it has not yet produced release-mode cost rankings for these paths.

## Immediate architectural conclusion

Runtime authority is now partly consolidated. `ArtifactReceiverAuthority` provides an admitted-prefix, owner-routed nominal hierarchy and owner snapshot lookup, while semantic snapshots, the runtime type overlay and live heap still provide additional proof, type and execution facts. The remaining problem is that several consumers bypass or cannot yet use that admitted authority, especially associated projection, ground conformance checks and trait-owner proof paths.

The next design step should extend the existing admitted-prefix authority model rather than add another cache or parallel semantic universe. It needs enough canonical store, trait/conformance and publication identity to serve the remaining proof/query consumers while keeping query-local substitution, `Self`, proof scratch and viewer state local.

OPT-004 can then reuse shared immutable hierarchy/index data instead of rebuilding it, and OPT-002 can key reusable preparation against a precise admitted authority rather than incidental snapshot selection.

## Evidence

Checked-in historical optimization evidence records the source-denied inherited reflection failure, but concurrent source work superseded that reproducer. A fresh rerun selected one module-qualified test and passed 1/1. The 119.43-second debug test duration is qualification evidence only, not a performance benchmark.

Direct call paths establish unconditional hierarchy rebuilds, full parameter preinterning in general adapters, repeated template instantiation and constrained evidence materialization. These are source-confirmed operations, not release-mode rankings. No release wall-clock or retained-memory ranking was established in this batch; those measurements remain open under OPT-010.

## Batch 2 verdicts

A second focused VM pass verified three adjacent tickets:

| Ticket | Verdict | Current conclusion |
|---|---|---|
| OPT-011 | CONFIRMED | Typed route selection still performs immutable shape and diagnostic validation per invocation before required value admission. |
| OPT-012 | CONFIRMED | Allocation-limited execution still performs periodic full-heap byte refreshes, and the reactor ingress path is entered on each dispatch safepoint. |
| OPT-013 | CONFIRMED | Heap byte accounting is not mutation-complete, ordinary GC pressure is object-count based, and collection still recomputes live estimates after sweep. |

These findings remain source-level attribution. No release throughput ranking was added.

## Batch 3 verdicts

The build/artifact pass verified two independent work-amplification tickets:

| Ticket | Verdict | Current conclusion |
|---|---|---|
| OPT-016 | CONFIRMED | Both inspected library-build paths are serial; edited package-owned source still lacks mutable semantic query reconstruction and falls back to a full package build. |
| OPT-017 | CONFIRMED | Package admission deep-copies dependency and target bytes, then decodes/parses the target again after set admission. |

These findings establish implementation structure, not release latency magnitude.

## Batch 4 verdicts

Compiler internals were separated by evidence strength:

| Ticket | Verdict | Current conclusion |
|---|---|---|
| OPT-005 | NEEDS MEASUREMENT | Query/revalidation machinery is extensive, but no retained-session trace here proves identical-input redundant replay. |
| OPT-006 | PARTIALLY CONFIRMED | Broad proof/inference cost remains unranked; constructor-position enumeration has a proven combinatorial defect. |
| OPT-007 | NEEDS MEASUREMENT | Static application/call memoization is active; cross-root reuse benefit is unmeasured. |
| OPT-020 | CONFIRMED | Constructor-position selection materializes all `C(n,k)` monotone embeddings even though only uniqueness/ambiguity is needed. |

OPT-020 is the only new focused ticket created in this audit so far because it has an independent root cause, exact implementation boundary and semantics-preserving bounded replacement.

## Batch 5 verdicts

The remaining performance-oriented umbrella tickets now have live-tree verdicts:

| Ticket | Verdict | Current conclusion |
|---|---|---|
| OPT-008 | PARTIALLY CONFIRMED | Full snapshot retention needs byte/consumer measurement; full dispatch-world map cloning per recapture is confirmed. |
| OPT-010 | CONFIRMED measurement gap | Existing counters are substantial, but controlled release phase/resource baselines are still absent. |
| OPT-014 | CONFIRMED | String operands and rawJoin inputs incur specific avoidable copies. |
| OPT-015 | PARTIALLY CONFIRMED | Native token-consumption clones are confirmed; repeated parse and guest-lookahead scaling still need counters. |
| OPT-018 | CONFIRMED | Dense per-opcode cache side tables and linear lexical lookup remain. |
| OPT-019 | PARTIALLY CONFIRMED | Heap BigInt extraction clones operands; native stack copies are not yet proven redundant. |

OPT-009 is being reconciled separately because correctness work is landing concurrently and several historical first failures have already been superseded.

## Batch 6 — correctness reconciliation

OPT-009 is PARTIALLY CONFIRMED. Most historical first failures are superseded by focused corrections, including the inherited nominal receiver path and the specialized static getter. Fresh source-denied qualification still fails in two places: open proof specialization (`Product<Int, String>` becomes `StaticRaise`) and portable static definition descriptor shape (`Generic` lacks the expected Value node).

All original OPT-001 through OPT-019 tickets now have live-tree verdicts. OPT-020 is the only new focused ticket created by this verification pass.
