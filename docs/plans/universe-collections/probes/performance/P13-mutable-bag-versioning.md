# P13 — MutableBag fail-fast iteration alignment

- Status: PROPOSED
- Subsystem: MutableBag heap/source iterator contract.
- Primary objective: evaluate the R005 fail-fast semantic alternative and its cost; current authoritative behavior remains live until ratified.
- Hypothesis: mutation-version guards eliminate silent slot/count drift and add negligible cost after ordinary inlining/devirtualization.

## Semantic traces

Start iterator, consume zero/one/several results, then:

- add new distinct member;
- increase current member count;
- decrease current member count;
- remove current member;
- remove earlier/later member;
- clear;
- zero-count add/remove;
- absent remove.

Expected:

- every successful logical change before exhaustion -> ConcurrentMutation on next;
- no-op -> iteration continues;
- once exhausted, later mutation -> still None.

Repeat for `MutableBagEntriesIter`.

## Metrics

- ns/yield before/after version guard;
- primitive/send count/yield;
- version reads/asserts;
- code size after iterator specialization.

## Negative control

MutMap/MutSet fail-fast iterator cost under equivalent traversal.

## Acceptance

Semantic alignment is required even if there is a small performance cost. General iterator specialization should recover most guard overhead.
