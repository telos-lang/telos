# P22 — Publication cost, incremental locality, and adversarial complexity

**Status:** NOT RUN. A deterministic Python structural scaling/work-count driver is authored in `model/scaling.py`; native-system timings still require the implemented validator.

## Hypothesis

Semantic admission is useful only if it can complete within practical resources. The finite decision procedure terminates, but its exhaustive domain can grow exponentially with arity. Reverse indexes may help sparse changes while adding maintenance cost and risks of unsound omission.

## Current model artifact

`model/scaling.py` generates nested finite worlds across receiver depth,
argument-domain depth, arity, and arm count. For each valid baseline it compares
zero-change, sparse unrelated-change, and dense route-order-change candidates
under full and incremental validation. It records exact call-domain cells,
changed route keys, affected dependency indexes, active projection-domain size,
and explicit checker `WorkBudget` units. A configured refusal budget produces a
structured non-accepting outcome rather than publication.

The driver deliberately does not report elapsed time. Its work-budget counter
covers explicit dependency-check units only; world-formation and projection
cost are not hidden but represented separately by structural dimensions and
`projection_exact_calls`. This makes it suitable for algorithm-shape evidence,
not for claims about production publication latency.

`model/test_scaling_model.py` authors controls for the expected
receiver-by-argument-domain cardinality, sparse reverse-index behavior, dense
full/incremental agreement, zero-budget refusal, and a small generated matrix.
None was executed in this continuation.

## Experimental design

Vary one dimension at a time before interactions: exact types, receiver domains, arity, arms per family, overlap density, conditional partitions, generic ground instances, retained certificates, changed keys, historical roots, and dependency fan-out. Use geometric scales within an explicit resource cap. Include a worst-case dense-overlap family, a deep specificity chain, disjoint domains, and many unaffected certificates. Include zero-change and unrelated-change controls.

Measure candidate construction, body/artifact validation, route validity, certificate checking, dependency-index maintenance, registry snapshotting, compare-and-commit pause, retries, and reclamation separately. End-to-end latency includes retries and allocation; do not advertise only the fastest inner predicate. Keep correctness checks enabled in all compared modes.

Compare full validation with incremental validation on identical inputs and require identical verdicts first (P04). Measure rechecking work in addition to elapsed time: obligations visited, semantic relation calls, cells enumerated, cache hits, peak candidate bytes. An incremental method that is faster because it missed obligations is a correctness failure, not a result.

## Adversarial inputs and refusal

Exercise valid but costly candidates, malformed artifacts with extreme counts, unknown predicates, and configured resource exhaustion. Resource bounds must produce a structured refusal without publication. Record the exact bound and work performed. Do not change the bound per failed input to hide difficult cases, and do not deliberately exhaust the workstation; use controlled harness limits.

## Controls, analysis, and outputs

Use matched process runs, randomized variant order, a warmed relation-cache arm and a cold arm, and a baseline that builds the same candidate without compatibility checks. Report costs both with and without amortization, never subtract noisy overhead to manufacture a negative cost. Save workload generator parameters and seeds, phase traces, raw per-process samples, and refusal counts.

P24's analyzer supports paired process-level throughput ratios only. Publication-tail percentiles require raw per-publication latencies and enough independent process blocks; the current analyzer cannot estimate them. Bootstrap at process/block level or use a justified hierarchical model. Report p95/p99 only with sample size and uncertainty appropriate to those quantiles.

PASS for correctness is full/incremental verdict agreement and safe refusal. Performance has no automatic green gate: compare a preregistered latency budget and report uncertainty and workload limits. The paper must not infer unrestricted generic-subtyping decidability from bounded successful runs.
