# P09 — PersistentVector storage and traversal

- Status: PROPOSED
- Subsystem: C02 consumer / persistent sequence.
- Hypothesis: a 32-way source persistent vector over FrozenStorage provides practical persistent indexed sequence performance without native collection policy.

## Boundary sizes

0,1,31,32,33,1023,1024,1025,32767,32768,32769.

## Workloads

- repeated append;
- random get;
- random persistent setting;
- full iteration reference (indexed) vs chunk cursor;
- retained version chain;
- mutable-build+freeze after peer exists.

## Metrics

- ns/op;
- trie height;
- storage allocations/update;
- copied slots/update;
- full scan ns/element;
- retained memory.

## Baselines

- List for mutable build/read only;
- source indexed iterator as correctness baseline;
- host persistent vector only as labeled reference.

## Compiler experiments

- ordinary division/modulo path digit;
- strength-reduced fixed-32 path arithmetic;
- final getter projection;
- push-result scalar replacement.
