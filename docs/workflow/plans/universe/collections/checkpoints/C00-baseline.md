# C00 — Baseline and evidence closure

## Acceptance objective

Establish a reproducible, current picture of collection behavior, source/runtime capabilities, executable test state, and baseline workloads without changing collection semantics.

## Tasks

### C00.T1 — refresh repository reality

Record:

- branch and exact HEAD;
- dirty status summary;
- relevant recent collection/runtime commits;
- current Universe artifact status;
- available test/perf binaries.

Use `../scripts/capture-current-state.sh`.

### C00.T2 — restore executable probe availability externally to this program

Re-run `../scripts/run-source-probes.sh`.

If it still fails because of unrelated active branch work, record the blocker and stop executable probing. Do not fix Family/callable work here.

### C00.T3 — capture current collection surface

Run `../scripts/inventory-collections.sh` and preserve output.

Manually confirm signatures of:

- Map/MutMap;
- RangeMap;
- Buffer;
- Vector;
- Array/List;
- OrderedSet;
- Iterate/Collect.

### C00.T4 — establish benchmark workload specification

Define deterministic cases for:

- empty/small maps: 0, 1, 4, 8, 16;
- medium: 1k;
- large: 10k/100k where practical;
- insertion order: ascending, descending, random fixed seed;
- successful lookup;
- unsuccessful lookup;
- replacement;
- deletion;
- full iteration;
- lower-bound/range scan;
- persistent chain of updates;
- mutable build then freeze.

Do not report performance numbers until comparable implementations exist.

### C00.T5 — structural fanout model

Run `../scripts/model_btree.py` and store the result. Treat it only as algorithmic evidence (height/split/comparison pressure), not VM performance.

## Exit criteria

- current-state evidence captured;
- executable probe state known;
- benchmark matrix written;
- structural model output retained;
- no unrelated source modifications introduced.

## Forbidden scope

- implementing BTreeMap;
- modifying Ord semantics;
- changing Buffer/Vector;
- fixing unrelated branch failures.
