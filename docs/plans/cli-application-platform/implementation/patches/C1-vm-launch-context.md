# C1 — VM launch context for exact program argv

## Objective

Give each VM execution immutable program argv without introducing CLI syntax knowledge into the runtime.

## Recommended representation

Add a small launch-context module, for example:

~~~text
telos-core/src/vm/launch_context.rs
~~~

Suggested initial shape:

~~~rust
#[derive(Clone, Debug, Default)]
pub struct ProgramLaunchContext {
    args: Vec<std::ffi::OsString>,
}

impl ProgramLaunchContext {
    pub fn new(args: Vec<std::ffi::OsString>) -> Self { ... }
    pub fn args(&self) -> &[std::ffi::OsString] { ... }
}
~~~

If an accepted process design immediately needs cwd/env alongside argv, rename to ProcessLaunchContext. Do not add speculative fields.

## Files

~~~text
telos-core/src/vm/mod.rs
telos-core/src/vm/bootstrap.rs
telos-core/src/vm/launch_context.rs   recommended new file
focused telos-core tests
~~~

## Step 1 — store native host representation

Use OsString, not String. C2 needs both lossy text and exact projection; exact Unix argv cannot be recovered after UTF-8 conversion.

## Step 2 — add VM ownership

Add one private field, conceptually:

~~~rust
pub(crate) launch_context: ProgramLaunchContext
~~~

Initialize it to Default::default() in VM::new_kernel_with_output in vm/bootstrap.rs. Higher-level constructors already flow through that kernel path.

## Step 3 — expose one embedder API

Preferred:

~~~rust
pub fn set_launch_context(&mut self, context: ProgramLaunchContext)
pub fn launch_context(&self) -> &ProgramLaunchContext
~~~

A narrower set_program_args/program_args API is acceptable if process context will not grow immediately.

Host tools use this API; they do not mutate the field directly.

## Step 4 — keep host variables separate

Do not change set_host_variables or System.hostVariable. Harness variables and program argv are independent domains.

## Required unit tests

- fresh/default VM has zero args;
- order and duplicates preserved;
- empty OsString remains one argument;
- replacing context fully replaces previous argv;
- two VMs carry different vectors without leakage;
- repeated borrowing does not clone/mutate backing data;
- Unix: invalid UTF-8 OsString constructed with OsStringExt::from_vec retains exact bytes.

Guest projections belong to C2.

## Performance requirement

The VM holds one owned vector. Reading the context should borrow it; do not clone the entire vector on every native access. Guest snapshot allocation happens only when constructing System.args/argsBytes.

## Forbidden shortcuts

Vec<String>, std::env::args inside VM, JSON in host_variables, global static argv, or public mutable vector access.

## Exit criteria

One reusable per-VM launch-context API exists, all VM constructors initialize it, exact Unix backing tests pass, and telos-core has no dependency on packages/cli.
