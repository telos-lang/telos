# W6. Evaluation

**Goal:** answer four questions with recorded data.
**Due:** protocol by M3, results by M4. **Depends on:** W1.1, W3.3; W2 for the static-rejection rows.

| Question | Gate | Tasks |
|---|---|---|
| RQ1. Does interception select the same arms as a direct call? | G5 | W3.6 |
| RQ2. Can useful interceptors be written without casts or listing arms? | C6 | W6.1–W6.3 |
| RQ3. Can the handler be bypassed or fed a wrong value? | G6 | W3.7, W2.4 |
| RQ4. What does mediation cost, and why? | G7 | W6.4–W6.6 |

## Expressiveness

### W6.1 Assemble the corpus
Start from interceptors written for real use, in [packages/weave](../../../../../packages/weave/src/intercept): tracing, timing, retry, memoize, breaker, limiter, gate, histogram, record and transform. Add one capability-attenuation case. Leave out async unless the language supports it soundly.

For each, record lines, casts, `Dynamic` uses, reflection, and whether the author lists overload arms. State the counting rules before counting.

### W6.2 Find a realistic failing transform
The mixed pair is minimal. Add one transform a reader would write: replicate a call to two services and return both answers, for a caller that depends on the two answers having the same type. [Aegis](../../resources/telos/aegis/README.md) already models this. Show the site-typed version going wrong and the arm-typed version working.

### W6.3 Restore Aegis and its comparisons
Fix the three checker errors in [F4](../baseline.md#f4-the-aegis-application-no-longer-checks). First decide whether `scheduling.telos` is stale or the checker regressed. Remove the argument-map module under [D3](../decisions.md#d3-non-identity-argument-maps). Re-run the Java and Python versions and compare guarantees and code changes, not speed.

## Cost

### W6.4 Pilot in a release build
Compare a direct send, a no-op proxy and a result-transforming proxy. Use the pilot only to size the runs and to find harness bugs. If capture still dominates, decide whether to optimize before the protocol is frozen, not after.

### W6.5 Freeze the protocol
Extend [methodology.md](../../resources/evaluation/methodology.md) with workloads, sample counts, warm-up, order randomization, the statistic with its uncertainty, exclusion rules, and the [D6](../decisions.md#d6-performance-thresholds) thresholds. Commit it before measuring.

| Workload | Isolates |
|---|---|
| Direct send | Baseline |
| No-op proxy | Mediation alone |
| Result transform | Mapping and exposed-arm work |
| Stacks of depth 1, 2, 4 and 8 | Composition |
| Overload families of 1, 4, 16 and 64 arms | Selection |
| Checked site | Boundary test |
| Final target route | No special case |
| Escaped `proceed` | Lease and re-selection |
| Handler result check on and off | The check that the theory makes redundant |

Record allocations and bytes as well as latency.

### W6.6 Measure and report
Run on an idle machine in a release build, in independent processes. Keep every raw sample. Report medians with intervals, show the ratio to a direct send, and explain the largest cost with a profile.

*Done when:* one script regenerates every table and figure from the raw data.
