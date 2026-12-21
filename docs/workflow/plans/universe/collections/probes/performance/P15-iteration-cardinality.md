# P15 — compiler-private iteration cardinality and builder reservation

- Status: PROPOSED
- Subsystem: Iterate/Collect compiler lowering.
- Hypothesis: propagating exact/upper-bound cardinality through standard iterator adaptors materially reduces List/result-builder reallocations without requiring a public ExactSizeIterate protocol.

## Sources

- Vector/Array/Slice/List;
- immutable Map/Set/BTreeMap;
- fail-fast MutMap/MutSet/MutableBag after versioning;
- Range;
- arbitrary user Iterate negative control.

## Pipelines

- direct toList;
- map -> toList;
- filter -> toList;
- take -> toList;
- skip -> toList;
- map+filter+take;
- strict zip equal length;
- strict zip unequal length;
- callback throws halfway;
- mutable source mutates halfway.

## Candidate stages

1. cardinality analysis only (diagnostic counters);
2. List.withCapacity for Exact;
3. List.withCapacity for bounded upper limits;
4. combined with cursor devirtualization/fusion.

## Metrics

- result List reallocations;
- requested/reserved/unused slots;
- allocations;
- ns/element;
- code size;
- callback/send counts.

## Correctness

Optimization must not:

- eagerly exhaust/inspect an iterator;
- eagerly raise strict-zip mismatch;
- remove mutable iterator version checks;
- change callback count/order;
- introduce a new resource error solely from metadata arithmetic;
- introduce a public `List.withCapacity` reservation failure that the original incremental builder did not encounter at that point.

Capacity hints are advisory: failed/policy-rejected reserve falls back to the unreserved builder.

## Acceptance

Prefer compiler-private facts unless a separate semantic API use case justifies exposing cardinality publicly.
