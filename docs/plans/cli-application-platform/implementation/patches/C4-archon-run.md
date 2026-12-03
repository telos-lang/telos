# C4 — archon run program argv transport

## Objective

Give Archon's package-facing run command the same guest argv contract as telos run.

## Current state

Command has Check(Common), Build(Common), and Run(Common). Common is shared project/build configuration and has no program argv.

Both standalone and workspace Run paths converge on run_program -> run_program_with_events -> run_program_supervised, where the VM is created and host variables/events/control are installed before loaded.install_into.

## Architectural rule

Do not add program_args to Common. Check/build do not have a guest argv namespace.

## Step 1 — introduce run-specific arguments

~~~rust
#[derive(Debug, Args)]
pub struct RunArgs {
    #[command(flatten)]
    pub common: Common,

    #[arg(last = true)]
    pub program_args: Vec<std::ffi::OsString>,
}
~~~

Change Command::Run(Common) to Command::Run(RunArgs).

## Step 2 — split dispatch

Replace Command::Run(common) => act(...) with a run-specific path.

A minimal safe form can pass an optional launch context into act. A cleaner form uses an explicit execution intent:

~~~text
Check
Build
Run { program_args }
~~~

Choose the smaller change that does not make check/build carry meaningless run data.

## Step 3 — thread args through both ordinary run branches

Update both standalone and selected-workspace-member BuildAction::Run call sites. Neither branch may normalize or reinterpret the vector.

## Step 4 — extend the canonical run seam once

Add ProgramLaunchContext to run_program, run_program_with_events, and run_program_supervised.

Inside run_program_supervised:

~~~text
new VM
set launch context
set output
set host variables
set event sink
set execution control
install package
~~~

The exact order among independent host setters can differ, but launch context must exist before guest installation.

## Step 5 — protect test and benchmark callers

run_program is also used by test/bench paths. Those callers pass ProgramLaunchContext::default() unless they explicitly model guest argv.

Do not reinterpret ARCHON_TEST_* host variables as program arguments.

If the argument list becomes unwieldy, a RunEnvironment struct can group output, host_variables, launch_context, events, and cancellation, but do not broaden C4 into an unrelated refactor without need.

## Step 6 — parser tests

Cover:

~~~text
archon run
archon run --bin server
archon run --bin server --
archon run --bin server -- --port 8080
archon run -- --help
~~~

The last line means guest --help, not Archon help.

## Step 7 — runtime integration

Run the same argv-observer fixture through standalone and workspace -p paths. Assert identical guest vectors.

## Forbidden shortcuts

No argv on Common, no Vec<String>, no post-delimiter clap interpretation, no CLI schema knowledge in Archon, no host-variable encoding.

## Exit criteria

Run has a dedicated argument type, both run branches transport exact argv, test/bench behavior remains unchanged, and --help after the delimiter reaches the guest.
