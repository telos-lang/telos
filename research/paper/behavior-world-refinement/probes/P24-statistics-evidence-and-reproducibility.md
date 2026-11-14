# P24 — Statistical analysis and evidence integrity

**Status:** NOT RUN. Statistical analysis, run-record validation, and controls are authored but unrun. Templates contain no measurements.

## Reasoning

Thousands of iterations within one process are not thousands of independent experiments. A fast median does not establish a tail-latency bound. A script exiting successfully does not establish that any named test ran. Evidence discipline is part of the research claim.

## Timing protocol

Use pilot runs only to choose warmup, batch size, and repetition count, then freeze the confirmatory design. A reasonable starting design is 30 matched independent process pairs per scenario, but choose the final count from the desired uncertainty and workload variability, not from a significance target. Do not peek and stop once a favorable interval appears. Randomize/interleave baseline and candidate order; record hardware, OS, compiler, flags, load, affinity/power settings, and process identities.

The supplied [analysis/summarize_samples.py](../../probes/analysis/summarize_samples.py) reads one aggregate observation per independent process, matches variants by `pair_id`, computes the geometric mean of candidate/baseline ratios, and bootstraps matched pairs. It rejects incomplete pairs, duplicate process IDs, zero work, and nonfinite times. It does not prove independence, adjust for all multiple comparisons, or estimate per-operation tail latency.

Future commands from `probes/analysis/`:

```sh
python3 -m unittest -v test_summarize_samples
python3 -m unittest -v test_summarize_corpus
python3 -m unittest -v test_summarize_tail_latency
python3 -m unittest -v test_summarize_publication_recovery
python3 -m unittest -v test_summarize_memory

python3 summarize_samples.py /absolute/path/to/process-samples.csv --resamples 10000 --seed 20261113
python3 summarize_corpus.py /absolute/path/to/corpus-records.csv --policy semantic-certificate
python3 summarize_tail_latency.py /absolute/path/to/dispatch-latency-samples.csv --resamples 10000 --seed 20261114
python3 summarize_publication_recovery.py /absolute/path/to/publication-recovery-samples.csv
python3 summarize_memory.py /absolute/path/to/memory-samples.csv
```

Use [evidence/process-samples.csv](../../probes/evidence/process-samples.csv) as the
header-only process-level throughput schema. P23 additionally defines
`dispatch-latency-samples.csv`, `publication-recovery-samples.csv`, and
`memory-samples.csv`. Tail-latency intervals use a hierarchical
process/block bootstrap; individual sends are not independent bootstrap units.
Publication recovery and memory remain descriptive by semantic category unless
a separate preregistered inferential comparison is supplied. `summarize_corpus.py` separately validates P21 corpus classifications/verdicts, preserves unavailable records, reports reason counts, and supplies a Wilson 95% interval for its explicit replayable-behavior-only denominator. It does not use the gate's verdict as an independent compatibility oracle. Keep raw inner-loop measurements separately. Exclude a run only under predeclared rules, retaining its data and reason. Analyze failures, timeouts, and refused candidates as outcomes, not missing fast samples.

## Run-record validator

`evidence/validate_run_record.py` now checks evidence-record integrity before a
record can support a claim classification. It distinguishes template
`NOT_RUN` records from executed records and requires an executed `PASS` to
carry source revision, dirty-diff identity, nonempty tool versions, exact
command/working directory, ordered ISO timestamps, integer zero exit status,
and at least one preserved raw artifact. If a test count is supplied, zero
tests cannot be PASS and the count must match the listed selected tests.

The validator does not decide whether the experiment is scientifically
sufficient or whether the semantic conclusion is correct. It only prevents
malformed bookkeeping from being promoted as evidence. Authored controls cover
a complete PASS, zero-test PASS, missing raw evidence, nonzero exit, NOT_RUN
template, missing BLOCKED reason, and reversed timestamps. None was executed in
this continuation.

## Evidence manifest

For each executed probe, record probe ID, source revision and dirty-diff identity, dependency/tool versions, exact command and working directory, start/end times, exit status, selected test names/counts, seed/bounds, stdout/stderr, raw artifact paths, and result classification. Record execution of negative controls as well as positive cases. Never populate observed fields from expected fixtures.

Classifications: PASS within stated scope; FAIL with counterexample; UNAVAILABLE prerequisite absent; BLOCKED specific external requirement; INCONCLUSIVE incomplete/budget-exhausted evidence; NOT RUN. A zero-test filter is INCONCLUSIVE, not PASS. Canceled or timed-out execution is incomplete. A model PASS and a runtime PASS remain distinct rows.

## Reproduction and acceptance

Run a future independent reproduction from a clean isolated checkout with pinned dependencies and source-free artifacts where claimed. Compare raw-derived tables, not screenshots. Review arithmetic, units, rates/denominators, confidence intervals, and claim-to-evidence links. P25 checks novelty and prose separately.

Accept a results table only if every number is reproducible from preserved raw records and every status has its corresponding evidence. The supplied analyzer is itself unverified until its controls and manual statistical review are completed. No command in this packet was run during authoring.
