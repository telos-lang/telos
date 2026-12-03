# Implementation plan

The implementation is intentionally staged so every cross-layer patch has a narrow proof obligation.

## Patch C0 — package coherence and executable tests

### Goal

Establish packages/cli as a truthful, buildable, testable baseline before runtime integration.

### Required changes

1. Reconcile packages/cli/Archon.toml test path with the physical tests tree.
2. Resolve the decode versus decode2…decode8 API mismatch using compile evidence.
3. Ensure packages/cli/src/.telos exports exactly the chosen API.
4. Compile the package.
5. Execute the runtime suite, not merely source-check it.
6. If semantic update budget is exceeded in scanner.scan or another large callable, split by semantic responsibility without changing parser behavior.
7. Update packages/cli/docs/status.md with executed evidence rather than static-audit claims.

### Gate

~~~sh
target/release/archon check --toolchain . --manifest-path packages/cli/Archon.toml --offline
target/release/archon test  --toolchain . --manifest-path packages/cli/Archon.toml --offline
~~~

Use the repository's actual built Archon path if different.

No later patch may silently carry an unverified package baseline.

---

## Patch C1 — runtime launch-context model

### Goal

Give VM executions an immutable program argument vector without exposing CLI semantics to the VM.

### Required work

1. Define the launch-context data structure at the narrowest stable VM/embedder boundary.
2. Preserve exact platform argument representation.
3. Add VM construction/configuration API for program args.
4. Prove separate VMs can receive distinct argv.
5. Prove guest reads cannot mutate VM backing state.
6. Keep host_variables independent.

### Non-goals

- no System.args yet if the process decision is not accepted;
- no packages/cli edits;
- no Archon parsing changes;
- no environment/process spawning work unless required by the accepted owning implementation unit.

### Gate

Rust unit tests for empty args, ordering, duplicates, empty-string args, exact bytes/platform cases, and VM isolation.

---

## Patch C2 — System.args / System.argsBytes

### Prerequisite

The owning process/environment semantic decision is accepted or explicitly amended.

### Goal

Expose launch-context argv to Telos with lossy/exact projections.

### Required work

1. Add native primitive implementations.
2. Add Universe declarations/wrappers following native-surface conventions.
3. Register primitives through the canonical primitive installation path.
4. Update primitive floor/census evidence where required by repository policy.
5. Ensure returned guest collections cannot mutate launch backing.
6. Test empty, normal, empty-element and non-UTF-8/platform cases.

### Gate

A minimal Telos fixture prints or validates System.args and System.argsBytes from an explicitly configured VM.

---

## Patch C3 — telos run argument transport

### Goal

Complete the bridge already represented by telos-cli RunArgs.program_args.

### Required work

1. Remove the explicit non-empty program_args rejection in run_package only after C1/C2 exist.
2. Convert/capture program args into the canonical ProgramLaunchContext representation.
3. Install launch context before loaded executable initialization.
4. Preserve toolchain/artifact failure classes separately from guest behavior.
5. Add telos-cli driver tests for the -- delimiter and guest observation.

### Acceptance example

~~~sh
telos run app.telosc --universe universe.telosc -- --port 8080 -v
~~~

Guest-visible args:

~~~text
["--port", "8080", "-v"]
~~~

---

## Patch C4 — Archon run argument transport

### Goal

Make the package-facing command support the same guest argv contract.

### Required work

1. Replace or wrap Command::Run(Common) with a run-specific Args type that flattens common project/target options and adds trailing program args.
2. Thread program args through standalone and workspace execution paths.
3. Extend run_program/run_program_with_events/run_program_supervised or their refactored successor to accept launch context.
4. Use the same runtime representation as telos-cli; do not duplicate encoding logic.
5. Ensure test/bench harness host variables remain independent of program argv.
6. Add Archon CLI tests for -- placement and option ambiguity.

### Gate

~~~sh
archon run --bin fixture -- --port 8080 -vv
~~~

must reach the guest exactly as:

~~~text
["--port", "8080", "-vv"]
~~~

---

## Patch C5 — real typed CLI application acceptance

### Goal

Prove the complete path with packages/cli rather than only System.args.

### Fixture

Create a small executable/package test fixture that defines a typed options value with:

- Bool flag;
- count flag;
- default Int option;
- required string/path-like option;
- optional positional;
- rest positional;
- one constraint;
- help/version behavior.

The executable parses System.args through Cli<T> and emits deterministic structured output.

### Required test matrix

- long option;
- long equals value;
- short option;
- short attached value;
- clustered flags;
- repeated/count flag;
- -- termination;
- required/missing input;
- invalid typed value;
- constraint failure;
- help;
- version;
- subcommand selection.

Run through both telos run and archon run where practical.

---

## Patch C6 — process exit contract

### Prerequisite

Accepted System.exit/runtime process semantics.

### Goal

Make CLI executables behave like real command-line programs.

### Required work

1. Implement/finish System.exit according to the process/runtime shutdown contract.
2. Establish default CLI application policy:
   - help/version success;
   - parse/usage failure uses agreed usage status;
   - application value path controls its own result.
3. Provide an ordinary Telos helper only if it materially reduces boilerplate.
4. Prove Archon/telos preserve guest-selected exit status rather than remapping it to generic runtime failure.

### Gate

Subprocess integration tests assert stdout, stderr and exact exit status.

---

## Patch C7 — deriving CliArguments

### Goal

Generate manual-equivalent Cli<T> definitions from typed declaration metadata.

### First slice

Data types only.

### Compiler responsibilities

1. validate supported field shapes and CLI attributes;
2. infer parser/value names where deterministic;
3. generate a CliArguments conformance or equivalent compiler-owned implementation;
4. construct the same cli library bindings/builders used manually;
5. emit precise compile-time diagnostics for contradictory metadata;
6. optionally publish a static descriptive schema product.

### Negative cases

- flag on non-Bool;
- countFlag on incompatible type;
- rest on non-list;
- multiple rest fields;
- required positional after optional/rest;
- duplicate long/short spellings;
- conflicting flatten members;
- non-static/unsupported default values.

### Gate

Differential tests compare manual and derived schema/help/parse behavior for the same logical command.

---

## Patch C8 — derived subcommands and static schema artifact

### Goal

Add sum-type command derivation and persist descriptive CLI metadata for static tools.

### Required work

1. derive command groups from supported sum/variant shapes;
2. define artifact schema/version;
3. preserve source/semantic identities;
4. ensure schema extraction requires no application initialization;
5. implement artifact reader/validator;
6. add inspect output.

### Gate

Source-denied artifact inspection can render the command tree and completion metadata.

---

## Patch C9 — checked @command execution

### Prerequisite

General ATTR001 registration identity -> callable authority bridge.

### Goal

Turn descriptive registered commands into executable dispatch without compromising registration capability boundaries.

### Required work

1. resolve a CommandDescriptor target through the general checked bridge;
2. recover/verify handler argument type authority;
3. require CliArguments for the argument type;
4. parse selected argv with that exact type's Cli<T>;
5. invoke only the exact registered handler;
6. reject duplicate/ambiguous registrations before dispatch.

### Gate

A registered multi-command fixture dispatches correct typed handlers and fails closed on invalid registration identity.

---

## Patch C10 — advanced CLI library ergonomics

Implement only after C5 is stable.

Candidate sequence:

1. indexed child lookup for large command trees;
2. global/inherited group options;
3. aliases and deprecations;
4. environment fallback;
5. richer help metadata;
6. richer completion metadata;
7. structured suggestion rendering.

Each feature needs schema, parsing, help, completion and compatibility semantics in the same patch. Do not add parser-only state that presentation products cannot observe.

---

## Patch C11 — tooling generators

Build on persisted descriptive schema:

- shell completion generation;
- command-reference documentation;
- LSP CLI metadata;
- CLI compatibility diffing.

Tooling must operate source-free when given a valid artifact schema and must not initialize application code.

## Sequencing summary

~~~text
C0 package truth
 |
 v
C1 launch context
 |
 v
C2 System argv
 |
 +--> C3 telos run
 |       |
 |       v
 +--> C4 archon run
         |
         v
       C5 typed E2E
         |
         v
       C6 exit
         |
         +--> C7 derivation --> C8 static schema
         |
         +--> C9 command execution
         |
         +--> C10 library features --> C11 tooling
~~~
