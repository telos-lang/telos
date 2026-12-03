# C6 — process exit and status propagation

## Objective

Give Telos CLI applications conventional process behavior without allowing guest code to terminate an embedding Rust process unconditionally.

## Architectural requirement

Do **not** implement System.exit by calling std::process::exit inside telos-core.

A VM may run inside Archon, telos, the in-process test harness, documentation/tooling, or another embedder. Guest exit must terminate the current guest execution and return control to the host with a typed requested status.

## Recommended semantic model

At the executable drive boundary preserve three outcomes:

~~~text
Completed
RequestedExit(code)
RuntimeFailure(error)
~~~

The concrete Rust shape may be a ProgramTermination enum plus Result, or a dedicated variant inside an existing drive-control type. The key requirement is that RequestedExit is not flattened into a generic runtime error.

## Step 1 — ratify process semantics

Before code, settle:

- valid status range, proposed 0..255;
- whether out-of-range values raise a guest argument/type error;
- scheduler/reactor shutdown behavior;
- resource-table drain and leak reporting;
- behavior of pending futures/fibers;
- whether requested exit 0 is distinguishable internally from normal completion;
- stderr/stdout flush guarantees.

Record these in the owning process/runtime specification.

## Step 2 — add Universe surface

In packages/universe/src/system.telos add the accepted class-side selector, expected conceptually as:

~~~telos
native Self.exit(_ code: Int) -> Never
~~~

Use the actual accepted bottom/termination signature if different.

## Step 3 — implement a controlled primitive

In telos-core/src/primitive/system.rs:

1. validate the Int and range;
2. perform or initiate required VM shutdown bookkeeping;
3. return the internal requested-exit control signal;
4. do not format it as an Error value;
5. do not kill the process.

The primitive descriptor must follow the current native registry architecture.

## Step 4 — propagate the signal through the VM

Audit every layer between a native primitive return and executable completion.

The requested status must survive through:

~~~text
VM drive/control
LoadedPackageArtifact::install_into or its successor
telos-cli::run_package
archon::run_program_supervised
~~~

If install_into currently returns only a generic VmDriveError, introduce the smallest typed extension that preserves the distinction without turning every ordinary call site into process-aware code.

A clean direction is to make the top-level executable drive layer understand ProgramTermination while ordinary message sends remain unaware of process exit.

## Step 5 — map termination in telos-cli

Top-level behavior:

~~~text
Completed        -> ExitCode::SUCCESS
RequestedExit(n) -> ExitCode::from(n)
RuntimeFailure   -> existing runtime failure classification
~~~

Do not remap RequestedExit to CliError::runtime.

## Step 6 — map termination in Archon

archon run must preserve the guest-selected status.

The internal run API should return a typed result that distinguishes:

~~~text
load failure
runtime drive failure
requested guest exit
normal completion
~~~

Archon should not print a runtime-failure diagnostic for a deliberate nonzero guest exit unless product UX explicitly requires one.

## Step 7 — keep tests in-process safe

A unit test invoking System.exit must receive a returned termination outcome. It must never kill cargo test or Archon's test harness.

## Step 8 — optional packages/cli runner helper

Only after runtime exit works, consider an ordinary Telos helper that maps:

~~~text
CliOutcome::Help       -> stdout, success
CliOutcome::Version    -> stdout, success
CliError               -> stderr, System.exit(usage status)
CliOutcome::Value(T)   -> application callback
~~~

This helper is ergonomic policy, not a required part of Cli<T>.

## Required subprocess matrix

| Case | Expected status |
|---|---:|
| normal completion | 0 |
| System.exit(0) | 0 |
| System.exit(2) | 2 |
| CLI help | 0 |
| CLI version | 0 |
| CLI usage failure | agreed usage code, recommended 2 |
| runtime fault | runtime failure class, not usage code merely because CLI is present |

Also assert stdout/stderr placement and absence of duplicate diagnostics.

## Forbidden shortcuts

- std::process::exit inside the primitive;
- encoding status in host variables;
- throwing Error("exit N");
- collapsing all nonzero guest statuses into one ArchonError code;
- bypassing normal resource/shutdown obligations.

## Exit criteria

The VM remains embedding-safe, requested status survives every run layer, shutdown semantics are honored, and subprocess tests prove exact status propagation through both telos and Archon.


## C6 revision clarification — grounded in the current VM control model

This section supersedes any reading of the earlier conceptual `ProgramTermination` example as an existing type.

Current source has:

~~~rust
pub enum VmDriveError {
    Guest(PhError),
    Resource(VmResourceTermination),
    Fatal(FatalVmFault),
}

pub enum Transfer {
    Returned(Value),
    Raise(PhError),
    NonLocalReturn { /* ... */ },
    OperatorDecline { /* ... */ },
}
~~~

`VmDriveError` is documented as the host-facing **failure** plane. `Transfer::Raise` participates in guest catch/ensure behavior. A valid requested exit belongs to neither.

### Required design target

At the executable boundary the semantic shape must be equivalent to:

~~~rust
pub enum VmExecutionOutcome<T> {
    Completed(T),
    Exit(VmExitStatus),
}

pub type VmExecutionResult<T> =
    Result<VmExecutionOutcome<T>, VmDriveError>;
~~~

These names are recommendations, not current APIs. The internal unwinding carrier may differ, but by the public executable boundary requested exit must be non-error and non-catchable.

### Exact boundary that must change

`LoadedPackageArtifact::install_into(&mut VM)` currently returns `VmDriveResult<()>`. That API cannot represent a successful requested exit. C6 must either change it to the new execution-result shape or add a process-execution wrapper that preserves requested exit without flattening it into `VmDriveError`.

Archon's current `ProgramFailure::{Load, Drive}` should continue to classify failures; do not add `Exit` as a failure merely because the old function returns `Result<(), ProgramFailure>`.

### Existing shutdown owners

Reuse:

~~~text
telos-core/src/reactor/mod.rs        Reactor::shutdown
telos-core/src/resource.rs           ResourceTable::drain / leaks_detail
telos-core/src/primitive/resource.rs leak-report presentation precedent
~~~

The proposed process record already requires integral `0..255`, reactor shutdown, resource drain, and leak reporting. Amend it to clarify embedding: the VM returns requested status to its process-owning host; it does not call `std::process::exit` itself.

### Control-flow question that remains open

The proposal does not specify whether language-level `ensure` blocks run on `System.exit`. Resolve this before implementation. Whichever rule is chosen, `Block.on` must not catch a valid exit and the implementation must not inherit behavior accidentally from `Transfer::Raise`.

### Required focused tests

- invalid status raises before termination state is entered;
- valid status is not catchable by `on`;
- chosen `ensure` rule is pinned;
- reactor shutdown and resource drain occur exactly once;
- in-process test runner survives `System.exit(2)` and observes status 2;
- no later guest entry resumes an exited VM under the chosen lifecycle representation;
- telos and Archon map the same requested status identically.
