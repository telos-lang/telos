# P02 — node capacity and search policy

- Status: PROPOSED
- Subsystem: C05 BTreeMap representation/search.
- Mechanism: vary MAX_KEYS and node search policy without changing map semantics.
- Hypothesis: optimal node width/search strategy depends strongly on comparison cost; 31-key + binary search is only the starting configuration.
- Falsifying outcome: another capacity/policy consistently dominates across representative workloads.

## Matrix

Capacities:

```text
7, 15, 31, 63
```

Search policies:

```text
linear
binary
hybrid: linear <= threshold, binary otherwise
```

Key classes:

- Int;
- String;
- user-defined Ord with deliberately nontrivial comparison body.

Sizes:

```text
16, 64, 1k, 10k, 100k where practical
```

## Workloads

- lookup hit uniformly across ranks;
- lookup miss below/above/interior;
- insertion into shuffled tree;
- deletion shuffled;
- lowerBound;
- 1% and 10% range scans.

## Metrics

- wall time;
- comparisons/op;
- node visits/op;
- key-slot reads/op;
- tree height;
- node occupancy;
- entries copied/update;
- allocation bytes/op.

## Controls

Tree contents/order must be identical for search-policy comparisons at one capacity.

Fanout comparisons may have different shapes; record shape counters so wall-time changes are attributable.

## Acceptance

Choose a default only after weighted representative workloads are declared. Do not select solely from point lookup.
