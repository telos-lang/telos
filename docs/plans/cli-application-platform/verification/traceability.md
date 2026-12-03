# Verification traceability matrix

This matrix ties architecture requirements to executable evidence.

| Requirement | Patch | Required evidence |
|---|---|---|
| CLI manifest names real tests | C0 | tree/manifest inspection + archon test |
| decoder public API is coherent | C0 | package check + arity tests |
| scanner stays within semantic budget | C0 | package check under normal budget |
| argv is per-VM | C1 | two-VM isolation unit test |
| native argv backing is preserved | C1/C3/C4 | OsString / Unix invalid-UTF8 tests plus platform tests |
| guest text argv works | C2 | System.args runtime fixture |
| guest exact argv works | C2 | System.argsBytes exact projection fixture |
| telos run strips host args/delimiter | C3 | driver + runtime integration |
| Archon run strips host args/delimiter | C4 | standalone/workspace integration |
| host and guest usage errors stay distinct | C5 | driver/subprocess assertions |
| real Cli<T> yields typed value | C5 | end-to-end fixture |
| help/version succeed | C5/C6 | stdout + status assertions |
| guest usage failure gets agreed status | C6 | subprocess status |
| System.exit does not kill embedder | C6 | in-process VM test |
| derived behavior equals manual | C7 | differential corpus |
| passive attribute cannot synthesize evidence | C7 | spec/semantic negative tests |
| static schema is source-free | C8 | artifact-only inspect |
| CLI schema codec is bounded | C8 | count/depth/allocation rejection tests |
| registration identity remains non-capability | C9 | invalid identity fails before invocation |
| exact registered arm is invoked | C9 | overload/arm tests |
| aliases/globals/env project consistently | C10 | schema+parse+help+completion+artifact tests |
| tooling does not initialize guest | C11 | source-denied/no-execution tests |

## Core runtime-readiness gate

C0-C6 must all pass:

~~~text
packages/cli check                 PASS
packages/cli runtime test          PASS
VM launch-context tests            PASS
System argv tests                  PASS
telos run argv tests               PASS
archon run argv tests              PASS
typed CLI executable fixture       PASS
exit-status subprocess tests       PASS
~~~

## Evidence recording rule

For each completed checkpoint update STATUS.md with:

~~~text
date
branch HEAD
commands
pass/fail counts
first failure when blocked
files changed
known unrun suites
~~~

Never turn "not run" into "assumed pass".

## Planning-work verification

A planning-only revision is verified structurally by:

- reading the live branch before writing;
- checking named source paths/symbols against that branch;
- ensuring every linked patch document exists;
- creating one tree from the exact live parent;
- updating the branch non-force with expected parent;
- reading the resulting branch/files back.

This structural verification does not substitute for compiler/runtime tests, which require implementation changes and an execution environment.
