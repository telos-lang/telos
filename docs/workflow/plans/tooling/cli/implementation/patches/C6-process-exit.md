# C6 — process exit and status propagation

## Objective

Give Telos programs conventional process termination while keeping embedded VMs safe and preserving the runtime's existing error classifications.

## Hard prerequisite: amend/ratify the process contract

The proposed process record already specifies:

- integral exit status `0..255`;
- invalid values raise;
- reactor shutdown;
- resource-table drain;
- leak reporting.

Before implementation it must additionally specify:

- embedded VMs return requested exit to the process-owning host rather than calling OS exit themselves;
- whether language-level `ensure` blocks execute;
- valid exit is non-catchable by `Block.on`;
- output flush/report ordering;
- behavior of pending fibers/futures during shutdown.

## Current runtime control architecture

The existing host-facing failure plane is:

~~~rust
pub enum VmDriveError {
    Guest(PhError),
    Resource(VmResourceTermination),
    Fatal(FatalVmFault),
}
~~~

The guest control plane separately contains:

~~~rust
pub enum Transfer {
    Returned(Value),
    Raise(PhError),
    NonLocalReturn { /* ... */ },
    OperatorDecline { /* ... */ },
}
~~~

A valid `System.exit(2)` is not a catchable `Raise`, not resource exhaustion/cancellation, and not a fatal VM fault.

## Architectural target

At the executable boundary, preserve a non-error requested-exit outcome conceptually equivalent to:

~~~rust
pub struct VmExitStatus(u8);

pub enum VmExecutionOutcome<T> {
    Completed(T),
    Exit(VmExitStatus),
}

pub type VmExecutionResult<T> =
    Result<VmExecutionOutcome<T>, VmDriveError>;
~~~

These are recommended names, not existing APIs. The private internal carrier used to unwind Rust frames may differ. What is mandatory is the semantic distinction at the executable/host boundary.

## Exact source owners

~~~text
packages/universe/src/system.telos
telos-core/src/primitive/system.rs
telos-core/src/error.rs
telos-core/src/vm/control.rs
telos-core/src/vm/fatal.rs
telos-core/src/modules/package_executable.rs
telos-core/src/reactor/mod.rs
telos-core/src/resource.rs
telos-core/src/primitive/resource.rs
telos-cli/src/input.rs / lib.rs
archon/src/cli.rs
~~~

## 1. Add the Telos source surface

Expected shape:

~~~telos
native Self.exit(_ code: Int) -> Never
~~~

The native descriptor should likewise advertise `Never`/`flow = never`, following existing Never-returning primitives. The process decision remains the authority for selector spelling and validation behavior.

## 2. Validate before entering termination

The primitive first validates that the argument is an integral Int in `0..=255`. Invalid input remains an ordinary guest argument/type error and must not mark the VM exited.

After validation succeeds, the path becomes non-catchable process termination.

## 3. Introduce the execution-stop carrier deliberately

Current primitive/drive APIs return `PhResult`/`VmDriveResult`, which encode errors. Do not hide valid exit in `RuntimeError::Raise`, `FatalVmFault`, a string sentinel, or a fake resource failure.

Design the smallest internal stop carrier necessary to propagate requested exit through native invocation and VM drive. If that requires generalizing a shared result type, let the Rust compiler enumerate and update every affected call site.

## 4. Evolve the executable boundary

`LoadedPackageArtifact::install_into(&mut VM)` currently returns `VmDriveResult<()>`. That cannot represent successful requested exit.

Preferred semantic result:

~~~text
Ok(Completed(()))
Ok(Exit(status))
Err(VmDriveError)
~~~

Either change `install_into` to the execution-result shape or introduce a process-execution wrapper that owns this distinction. Do not make every low-level send process-aware unless propagation actually requires it.

Archon's current `ProgramFailure::{Load, Drive}` remains a failure classifier; requested exit should be returned separately, not added as a failure variant.

## 5. Reuse existing shutdown owners

Use:

~~~text
Reactor::shutdown
ResourceTable::drain
ResourceTable::leaks_detail / existing leak-report rendering
~~~

Specify exact ordering in the accepted process contract and guarantee exactly-once execution. Do not create a CLI-specific shutdown subsystem.

## 6. Decide `ensure` semantics explicitly

Two coherent choices exist:

1. immediate process-style termination: no language `ensure` unwind, then runtime shutdown;
2. structured non-catchable unwind that runs `ensure` while bypassing `on` handlers.

Choose one normatively. Do not accidentally inherit `Transfer::Raise` behavior.

## 7. Host mappings

### telos

~~~text
Completed        -> ExitCode::SUCCESS
Exit(n)          -> ExitCode::from(n)
VmDriveError     -> existing runtime failure classification
~~~

### Archon

`archon run` preserves the guest-selected status. A deliberate nonzero exit must not be rendered as `ArchonError::Run` unless the product deliberately chooses an informational diagnostic separate from failure classification.

### In-process embedders/tests

They receive the typed exit outcome and continue running. No runtime primitive calls `std::process::exit`.

## 8. CLI policy after runtime support

An ordinary `packages/cli` helper may later map:

~~~text
Help / Version -> stdout + success
CliError       -> stderr + System.exit(2)   (if status 2 is accepted)
Value(T)       -> application callback
~~~

This helper is policy, not VM functionality.

## Required tests

- invalid negative and >255 statuses raise without entering exit state;
- `exit(0)` and normal completion remain distinguishable internally if the chosen API exposes that distinction;
- valid exit is not catchable by `Block.on`;
- chosen `ensure` semantics are pinned;
- reactor shutdown occurs exactly once;
- resource drain/leak reporting occurs exactly once and in the specified order;
- an exited VM cannot resume guest entry under the chosen lifecycle model;
- in-process Rust tests survive `System.exit(2)` and observe status 2;
- `telos` and Archon map identical guest statuses identically;
- help/version remain 0; usage failures use the accepted usage status; runtime faults remain runtime failures.

## Forbidden shortcuts

- `std::process::exit` inside `telos-core`;
- `RuntimeError::Raise` for valid exit;
- `FatalVmFault` for valid exit;
- status encoded in host variables;
- generic `Error("exit N")`;
- remapping every nonzero guest exit to one host error code;
- skipping required runtime shutdown owners.

## Exit criteria

C6 is complete when requested exit is a non-error, non-catchable execution outcome; the accepted shutdown/ensure contract is implemented exactly once; embedded VMs survive it; and both process-owning drivers preserve exact status.
