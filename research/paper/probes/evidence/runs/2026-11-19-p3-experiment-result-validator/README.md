# 2026-11-19 P3 evidence run: multi-phase experiment-result validator

| Key | Value |
|---|---|
| paper | `typed-interception` |
| evidence_kind | evidence-integrity validator |
| source revision | `7eb95dbe5db8fabaa2a8e3ec74c6c19a2b390f46` on branch `next` |
| execution environment | Python 3.13.5, stdlib `unittest`, sequential |
| status | **PASS** |
| tests | 11 |
| failures | 0 |
| errors | 0 |
| skipped | 0 |

## Contract checked

`validate_typed_interception_experiment_result.py` binds an acquired multi-phase result to the exact preregistered plan bytes and exact generic run-record bytes using SHA-256. It also requires exact scenario/claim identity, one adjudication for every planned step/required observation/forbidden observation, and per-entry evidence for a `PASS`.

A `PASS` is rejected if:

- any planned step is not `PASS`;
- any required observation is missing or false;
- any forbidden observation is observed;
- any step/observation lacks evidence;
- the plan digest changes;
- the run-record digest changes;
- the result revision differs from the run-record revision;
- the bound run record is invalid, including a zero-test `PASS`.

`FAIL`, `BLOCKED`, and `INCONCLUSIVE` also carry structural conditions so they cannot be used as arbitrary labels.

## Execution

All five files used by the test were reconstructed from exact GitHub connector contents and independently verified against their Git blob SHA-1 before execution:

- `validate_run_record.py`;
- `validate_typed_interception_experiment_plan.py`;
- `validate_typed_interception_experiment_result.py`;
- `test_validate_typed_interception_experiment_result.py`;
- `future-experiments/live-handler-override.json`.

Observed result:

```text
Ran 11 tests in 0.011s

OK

tests=11 failures=0 errors=0 skipped=0
```

An earlier reconstruction attempt stopped on a blob-SHA mismatch before tests ran and is not evidence. This record refers only to the exact-blob rerun above.

## Scope

This validates evidence bookkeeping. It does not acquire any production live-handler, structural-surface, live-Proceed, explicit-forward, or artifact-roundtrip result. Those experiments remain future production work.
