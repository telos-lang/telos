# Verification

Verification is layered so each owner proves its own contract and the final acceptance suite proves composition.

## 1. packages/cli package gates

### Build/check

~~~sh
target/release/archon check   --toolchain .   --manifest-path packages/cli/Archon.toml   --offline
~~~

### Runtime tests

~~~sh
target/release/archon test   --toolchain .   --manifest-path packages/cli/Archon.toml   --offline
~~~

Record exact pass/fail counts and first failure. Do not treat check-only success as runtime-test success.

### Required package behavior matrix

| Behavior | Positive | Negative |
|---|---|---|
| long option | --port 80 | unknown --wat |
| equals value | --port=80 | missing required value |
| short | -p 80 | unknown -x |
| attached short | -p80 / -p=80 | invalid typed value |
| cluster | -vvv | scalar duplicate |
| -- termination | -- -x becomes positional | too many positionals |
| required option | present | absent |
| positional ordering | required/optional/rest | invalid schema construction |
| constraints | satisfying set | each violation kind |
| help/version | special outcome | reserved-name schema misuse |
| subcommand | known child | missing/unknown child |
| snapshots | observation cannot mutate backing | mutation attempt remains isolated |

## 2. semantic-analysis budget gate

Capture semantic budget failures as first-class evidence.

If scanner or another package function exceeds the update budget:

1. capture callable identity and source range;
2. split by semantic responsibility;
3. rerun the exact package check;
4. rerun runtime tests;
5. verify no parser behavior changed.

Do not raise global budgets as the first fix for one oversized library function.

## 3. VM launch-context tests

Rust tests must cover:

- no args;
- one arg;
- stable order;
- duplicate equal args;
- empty-string argument;
- long vectors;
- exact platform bytes;
- lossy projection behavior;
- two VMs with different argv;
- repeated reads;
- guest result mutation does not mutate launch context.

## 4. telos-cli integration tests

Assert command parsing and guest behavior separately.

Cases:

~~~text
telos run ...                    -> guest []
telos run ... --                 -> guest []
telos run ... -- a b             -> guest ["a","b"]
telos run ... -- --port 80       -> guest ["--port","80"]
~~~

Tool options before -- must never appear in guest argv.

Malformed tool arguments remain Rust/telos usage errors and never launch the guest.

## 5. Archon integration tests

Cover:

- standalone package;
- workspace selected package;
- --bin target;
- --example if run semantics support it;
- guest args beginning with -;
- empty arg if shell/test harness can represent it;
- application nonzero exit after C6.

Archon must not reinterpret guest options after --.

## 6. end-to-end typed CLI fixture

The fixture output should be machine-stable. Prefer one structured line rather than human prose, for example:

~~~text
port=8080 verbose=2 input=app.telos rest=[a,b]
~~~

or a stable JSON-like representation if the package has an appropriate serializer dependency.

Prove both valid and invalid CLI behavior.

## 7. process exit tests

Use subprocess-level tests because in-process unit tests cannot prove process status.

Required classes:

| Case | stdout | stderr | status |
|---|---|---|---:|
| help | help text | empty | 0 |
| version | version text | empty | 0 |
| usage error | empty/minimal | diagnostic | agreed usage code |
| successful application | app-defined | app-defined | 0 |
| application-selected failure | app-defined | app-defined | selected code |
| runtime failure | as applicable | runtime diagnostic | runtime class, not usage |

## 8. derivation differential tests

For each supported field shape, construct:

- manual CliArguments implementation;
- derived CliArguments implementation.

Compare:

- schema description;
- help;
- completion metadata;
- parse success value;
- parse error category;
- defaults/repeatability;
- constraints/flattening.

Derived behavior must not be a near-equivalent second implementation.

## 9. artifact/static schema tests

After C8:

- artifact round trip;
- schema version rejection;
- deterministic bytes/digest contribution as specified;
- source-denied inspection;
- no application initialization;
- malformed schema bounds;
- compatibility-diff golden cases.

## 10. @command dispatch tests

Positive:

- one registration;
- multiple commands;
- exact command selection;
- typed argument parse;
- handler invoked once.

Negative:

- duplicate command names;
- invalid registration identity;
- argument type no longer satisfies required contract;
- descriptor/callable mismatch;
- wrong arity/return contract;
- unavailable target.

All negative cases fail closed before arbitrary invocation.

## 11. performance checks

Do not optimize by intuition alone. Once a large generated command fixture exists, measure:

- schema construction;
- parse time versus argv length;
- command lookup versus child count;
- help projection;
- completion projection;
- allocation/snapshot cost.

Expected baseline parser complexity should be near O(argv + lookup costs), with indexed option lookup. If child command lookup becomes material, introduce an index and pin behavior with the same acceptance suite.

## 12. final release gate

A core CLI platform readiness claim requires all of:

~~~text
packages/cli package check        PASS
packages/cli runtime suite        PASS
VM argv unit tests                PASS
System argv guest tests           PASS
telos run argv tests              PASS
archon run argv tests             PASS
typed CLI end-to-end fixture      PASS
exit-status subprocess tests      PASS
workspace relevant Rust tests     PASS
~~~

Derivation/registered-command/static-tooling gates are required only for the corresponding higher-level feature readiness claims.


## Expanded verification gates

### C0 package truth

Verify the manifest uses the specified default tests root or explicit `tests`, the root overloaded decoder export agrees with builder/tests/docs, and the runtime target truly executes.

### C1 native launch storage

On Unix, construct invalid-UTF-8 `OsString` values and prove C1 stores them losslessly before any guest projection. Verify two VMs remain isolated.

### C2 source/native agreement

In addition to guest behavior, run the repository's native-floor/source-descriptor census. Assert exact descriptor return types `List<String>` and `List<Bytes>`. If Windows exact encoding is unresolved, record C2 as platform-incomplete rather than assuming parity.

### C3/C4 delimiter ownership

Add parser-level `OsString` tests proving host `--` is consumed and guest `--help`/non-UTF8 data remain untouched. Then separately verify runtime observation through C2.

### C6 termination classification

Tests must prove requested exit is not reported as `VmDriveError::{Guest,Resource,Fatal}`, is not catchable by `on`, follows the chosen `ensure` rule, performs reactor/resource shutdown exactly once, and does not terminate the in-process Rust test runner.

### C8 artifact authority

Test tag 12 round-trip, schema-version rejection, capability-without-section, section-without-capability, allocation/depth limits, deterministic bytes, and source-free readback.

### Documentation consistency gate

Before each implementation handoff, compare README/STATUS/DECISIONS/QUESTIONS/checkpoints/implementation dependency statements. The canonical core DAG is always `C0 -> C1 -> {C2,C3,C4} -> C5 -> C6` unless an accepted architecture change explicitly revises it.
