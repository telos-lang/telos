# C06 — Ecosystem integration and polish

## Acceptance objective

Make the family feel native to Universe and leave maintainable performance/evidence infrastructure.

## Tasks

- final API docs and examples;
- module exports;
- `Collect` integration;
- Hypothesis strategies;
- testkit assertions/helpers only if generally useful;
- complexity documentation;
- choose-Map-vs-BTreeMap guidance;
- benchmark suite integration under central `docs/perf` conventions;
- artifact/bootstrap validation;
- docs generation;
- reflection/type metadata checks;
- package compatibility samples;
- remove research-only debug hooks from production builds;
- retain reproducible probes/evidence in this planning workspace or migrate accepted runs with links.

## Follow-on admission

After BTree family closure, select the next collection based on capability value:

1. BinaryHeap if comparison/indexing overhead needs further work;
2. Deque if storage movement/growth needs validation;
3. BitSet if packed primitive representation is mature;
4. PersistentVector only after immutable storage/path-copy costs are understood.

## Exit criteria

No hidden dependency on the planning workspace remains for ordinary build/test. The workspace becomes the historical architecture/evidence record.
