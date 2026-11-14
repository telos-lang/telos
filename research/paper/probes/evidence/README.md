# Paper evidence records

**Status:** tooling authored; not executed in this continuation.

`run-record-template.json` is a non-result template. Copy it for one concrete
probe execution, set `template_only` to `false`, populate only observed
fields, and preserve stdout/stderr or other raw outputs under stable paths.

`validate_run_record.py` checks record integrity. It does not convert a command
that exited zero into a scientific PASS; the author/reviewer still assigns the
classification based on the probe's acceptance gate.

Future local commands from `research/paper/probes`:

```sh
python3 -m unittest evidence.test_validate_run_record
python3 evidence/validate_run_record.py /absolute/path/to/run-record.json
```

A valid executed PASS record requires revision and dirty-diff identity, tool
versions, exact command and working directory, start/end timestamps, zero exit
status, preserved raw artifacts, and a nonzero test count whenever the record
claims a test selection. `BLOCKED`, `UNAVAILABLE`, `FAIL`, and
`INCONCLUSIVE` require a concrete reason. `NOT_RUN` records must not contain
execution fields.

The validator is itself unverified until its authored controls are run locally.
