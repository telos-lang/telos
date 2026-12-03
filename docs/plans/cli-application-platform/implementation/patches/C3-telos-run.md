# C3 — telos run program argv transport

## Objective

Complete the host-to-VM argv path already partially represented by telos-cli RunArgs.

## Current state

RunArgs has a last=true Vec<String> program_args. run_package rejects all non-empty program_args before VM creation.

## Files

~~~text
telos-cli/src/cli.rs
telos-cli/src/input.rs
telos-cli/src/lib.rs
telos-cli tests
~~~

## Step 1 — preserve native arguments in clap

Change the guest tail to:

~~~rust
#[arg(last = true)]
pub program_args: Vec<std::ffi::OsString>
~~~

or a clap-compatible information-equivalent wrapper.

Guest data after -- is opaque to the host; do not normalize it.

## Step 2 — parser tests before VM changes

Verify:

~~~text
telos run app --universe U
  -> []

telos run app --universe U --
  -> []

telos run app --universe U -- --port 8080
  -> ["--port", "8080"]
~~~

On Unix add a direct parser/invocation test with non-UTF-8 OsString when feasible.

## Step 3 — remove the explicit rejection

Delete the non-empty program_args usage error only after C1 exists.

## Step 4 — install context before initialization

Current order is load universe, load package, create VM, install package.

Required order:

~~~text
load universe
load package
verify executable
create VM
set launch context(program_args)
loaded.install_into(&mut vm)
~~~

Package initialization may read System.args, so context installation after install_into is too late.

## Step 5 — preserve failure classes

Host argument/artifact errors remain telos driver failures. Guest CliError is guest behavior. C6 requested exit must later map to process status rather than generic CliError::runtime.

## Forbidden shortcuts

No Vec<String> lossy transport, host-variable serialization, host validation of guest option syntax, or packages/cli special-casing.

## Exit criteria

The driver preserves native argv, accepts non-empty guest tails, sets launch context before guest code, and delimiter/runtime integration tests pass.
