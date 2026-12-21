# Debug/performance counter specification

Wall time alone will not explain where a source-level B-tree loses performance. Add optional research counters before C05.

## Per-map-operation counters

Debug/instrumented builds should be able to capture:

```text
comparisons
node_visits
key_slot_reads
value_slot_reads
child_slot_reads
builder_allocations
frozen_storage_allocations
entries_copied
children_copied
splits
borrows_left
borrows_right
merges
root_splits
root_collapses
```

## Iterator counters

```text
frames_pushed
frames_popped
entries_yielded
upper_bound_comparisons
```

## Runtime counters

Where existing instrumentation supports it, correlate with:

- VM opcodes;
- sends/invocations;
- inline-cache hits/misses;
- object allocations;
- GC collections/time;
- peak/retained memory.

## Implementation

Do not put counters into public collection state.

Preferred options:

1. compile-time/debug feature hooks;
2. VM instrumentation keyed by primitive/callable;
3. benchmark-only wrapper functions.

Counter instrumentation must be disabled for timing measurements unless the experiment explicitly measures the instrumented build.

## Expected diagnostic value

Examples:

- high comparisons, low node visits -> node search policy problem;
- low comparisons, high sends -> comparison capability activation overhead;
- high entries copied -> storage/path-copy representation problem;
- high allocations with helper products -> scalar replacement gap;
- good operation counts but poor wall time -> dispatch/cache/GC locality issue.
