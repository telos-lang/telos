---
id: TEST004.C2.P1
program: TEST004
checkpoint: TEST004.C2
kind: walkthrough
status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
---

# TEST004.C2.P1 — Walkthrough

Fresh generation derives its xoshiro256++ stream from the run seed, test
identity, phase, example ordinal, and lane ordinal. Replay remains independent
of the random generator and consumes recorded decisions.

Nested conditional strategy materialization is active in the Hypothesis
runtime fixtures. The evaluator now treats a caught `Assume.that(false)` as a
discard during either strategy generation or predicate execution. It saves,
clears, and restores the enclosing latch with `ensure`, so a nested property
search cannot erase an outer rejection or contaminate the outer result. The
typed `Strategy<T>.draw<P>` contract is unchanged, and provider faults retain
precedence over the discard latch.

The first evaluator change reassigned `DrawOutcome<T>::Discarded` at a new
generic join point and failed canonical artifact publication. Returning
`ExampleStatus<T>::Discarded` directly avoids that duplicate variant path. The
artifact validator issue remains unmodified.

The focused assumption target passed 9 cases, then the Hypothesis runtime target
passed 87 cases in the live `next` workspace with a fresh target directory:

```sh
./target/debug/archon test --toolchain . --manifest-path packages/hypothesis/Archon.toml --test runtime --target-dir /tmp/telos-test-target-fresh
```

The run required removing the invalid package-local `packages/weave/Archon.lock`.
The prior package cache also had a stale testkit digest; the fresh target
directory rebuilt the dependency. No workspace-wide test was run.
