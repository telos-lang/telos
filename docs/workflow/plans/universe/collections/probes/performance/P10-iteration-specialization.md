# P10 — concrete Iterate specialization and fusion

- Status: PROPOSED
- Subsystem: compiler/general collection protocol.
- Hypothesis: devirtualizing known concrete `iter`/`next` and virtualizing nonescaping cursors recovers much of the gap between source iteration and native loops.

## Sources

- List;
- Array;
- Vector;
- Range;
- BTreeMap;
- RopeChunkIter;
- PersistentVector.

## Cases

1. plain for/full scan;
2. map-to-List;
3. filter-to-List;
4. map+filter+collect;
5. early break;
6. callback that throws;
7. mutable fail-fast iterator.

## Candidate stages

- cursor method devirtualization only;
- cursor object scalarization;
- exact-size builder reservation;
- fusion where callback proof permits.

## Metrics

- sends/element;
- allocations/iteration;
- bytecodes/element;
- ns/element;
- result-builder reallocations;
- code size.

## Correctness

Record callback sequence and errors. Fusion is rejected for a case if it changes callback count/order, mutation checking, early termination, or non-local exit behavior.
