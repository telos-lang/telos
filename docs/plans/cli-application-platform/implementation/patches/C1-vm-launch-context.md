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


## C1 revision clarification — concrete API

Recommended concrete first representation:

~~~rust
use std::ffi::OsString;

#[derive(Clone, Debug, Default)]
pub struct ProgramLaunchContext {
    args: Box<[OsString]>,
}

impl ProgramLaunchContext {
    pub fn new(args: impl IntoIterator<Item = OsString>) -> Self {
        Self { args: args.into_iter().collect::<Vec<_>>().into_boxed_slice() }
    }

    pub fn args(&self) -> &[OsString] {
        &self.args
    }
}
~~~

A private `Vec<OsString>` is acceptable if it reduces churn; the contract is immutable replacement plus borrowed reads.

Add `telos-core/src/vm/launch_context.rs`, then re-export the public construction type from `vm/mod.rs`:

~~~rust
mod launch_context;
pub use launch_context::ProgramLaunchContext;
~~~

Add `pub(crate) launch_context: ProgramLaunchContext` to `VM` and initialize it exactly once in `VM::new_kernel_with_output` in `vm/bootstrap.rs` with `ProgramLaunchContext::default()`.

Recommended VM API:

~~~rust
pub fn set_launch_context(&mut self, context: ProgramLaunchContext) {
    self.launch_context = context;
}

pub(crate) fn program_args(&self) -> &[OsString] {
    self.launch_context.args()
}
~~~

Do not clone the backing vector for native reads. C2 may copy individual host values only to release the immutable borrow before mutating the guest heap.
