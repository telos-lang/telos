# Archon testing integration

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. Current baseline

Current `archon test` supports test-target selection, positional/`--filter`
case filtering (runtime cases are excluded before execution through the `ARCHON_TEST_FILTER` host variable; the source lane filters before compilation), `--no-run`, `--timeout <secs>` (per-case limit with restart after timeout or crash), `--seed <i64>` (`ARCHON_TEST_SEED`), `--list` (`ARCHON_TEST_LIST`; run identity travels as `ARCHON_TEST_RUN`), structured test events over the `System.hostEmit` channel (sentinel records remain a fallback), workspace/package
selection, and job control.

Current case filtering is applied when aggregating records after the cases have
already executed.

The target design moves case/property selection before runtime execution.

## 2. Target flow

```text
discover project test sources/targets
    |
build/load successful runtime artifacts
    |
read RuntimeTestCatalog values
    |
merge SourceTestDescriptor values
    |
form WorkspaceTestCatalog
    |
apply filters/profiles/history/shards
    |
construct TestPlan
    |
execute selected compile/runtime lanes
    |
consume TestEvent values
    |
render/persist/report
```

## 3. CLI evolution

Existing positional and `--filter` forms remain useful.

Additional target capabilities may include:

```sh
archon test --list
archon test --kind property
archon test --tag fast
archon test --exclude-tag network
archon test --seed 1234
archon test --cases 10000
archon test --profile ci
archon test --replay <token>
archon test --failed
archon test --changed
archon test --jobs 8
archon test --timeout 30s
archon test --isolate subprocess
archon test --format pretty
archon test --format json
archon test --format junit
archon test --watch
```

These are target semantics, not claims that the current CLI already supports
every flag.

## 4. Profile precedence

```text
test-kind defaults
    <
project/Archon profile
    <
declaration policy
    <
explicit CLI override
```

Archon freezes the resolved result into the plan.

## 5. Failure history

`--failed` selects prior failing `TestId` values.

This is distinct from a property counterexample database:

```text
test history
    which tests failed?

Hypothesis DB
    which generated decision trace falsified this property?
```

## 6. Changed-test selection

`--changed` may use semantic dependency/incremental evidence.

When dependency evidence is incomplete, the correct fallback is conservative:
run more tests rather than omit a potentially affected test.

## 7. Replay routing

`--replay` identifies the owning test engine and routes a versioned replay
payload to it.

Archon handles artifact/test lookup and storage policy; it does not implement
Hypothesis choice semantics.

## 8. Reporters

Terminal, JSON, JUnit, IDE, and CI reporting consume the structured result/event
model rather than scraping arbitrary program stdout.
