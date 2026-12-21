# C1 — VM launch context for exact program argv

## Objective

Give every VM execution immutable, per-run program argv without introducing CLI syntax policy into `telos-core`.

## Source facts

- `VM` already owns per-embedder state such as `host_variables` and `host_event_sink`.
- `VM::new_kernel_with_output` in `telos-core/src/vm/bootstrap.rs` is the common initialization point for VM-owned runtime state.
- `telos-cli::execute` already receives `OsString`; the exact host representation can therefore be preserved through the run tail.

## Architectural decision

Argv is a dedicated launch-context capability, not a host variable and not process-global state.

Recommended concrete representation:

~~~rust
use std::ffi::OsString;

#[derive(Clone, Debug, Default)]
pub struct ProgramLaunchContext {
    args: Box<[OsString]>,
}

impl ProgramLaunchContext {
    pub fn new(args: impl IntoIterator<Item = OsString>) -> Self {
        Self {
            args: args.into_iter().collect::<Vec<_>>().into_boxed_slice(),
        }
    }

    pub fn args(&self) -> &[OsString] {
        &self.args
    }
}
~~~

A private `Vec<OsString>` is acceptable if measurement or ergonomics favor it; the external contract remains whole-context replacement plus immutable borrowed reads.

## Exact files

~~~text
new telos-core/src/vm/launch_context.rs
telos-core/src/vm/mod.rs
telos-core/src/vm/bootstrap.rs
focused telos-core VM tests
~~~

## Implementation steps

### 1. Add and re-export the context type

In `vm/mod.rs`:

~~~rust
mod launch_context;
pub use launch_context::ProgramLaunchContext;
~~~

The type is public because `telos-cli`, Archon, tests, and future embedders construct it. Its fields remain private.

### 2. Add VM ownership

Add:

~~~rust
pub(crate) launch_context: ProgramLaunchContext,
~~~

Initialize exactly once in `VM::new_kernel_with_output`:

~~~rust
launch_context: ProgramLaunchContext::default(),
~~~

Do not duplicate initialization in higher-level VM constructors.

### 3. Add the canonical embedder API

Recommended:

~~~rust
pub fn set_launch_context(&mut self, context: ProgramLaunchContext) {
    self.launch_context = context;
}

pub(crate) fn program_args(&self) -> &[OsString] {
    self.launch_context.args()
}
~~~

If an external read accessor becomes necessary, expose `launch_context(&self)` rather than the field.

### 4. Keep existing host channels orthogonal

Do not change `set_host_variables`, `System.hostVariable`, or the event sink. Ordered argv cannot be represented faithfully as a string map.

## Representation rule

`OsString` is host-native storage. It is not the Telos language ABI for `System.argsBytes`. C2 owns platform projection. In particular, Windows exact bytes must not depend on undocumented Rust `OsString` internals.

## Required tests

- fresh VM has an empty launch context;
- ordering and duplicates are preserved;
- an empty argument remains one argument;
- replacing a context replaces the complete previous vector;
- two VMs in one process hold distinct argv without leakage;
- reads borrow backing storage rather than cloning it;
- Unix: invalid UTF-8 bytes constructed with `OsStringExt::from_vec` survive exactly.

## Performance requirements

One VM owns one argument vector. Native reads borrow the vector. C2 may copy individual arguments before guest-heap allocation to satisfy Rust borrowing rules, but C1 itself performs no per-read cloning.

## Forbidden shortcuts

- `Vec<String>` as launch backing;
- `std::env::args*()` inside guest getters;
- JSON/delimiter serialization through `host_variables`;
- global/static argv;
- guest `Value` handles in the launch context;
- public mutable access to backing storage.

## Exit criteria

C1 is complete when the type is public at the VM embedding boundary, every VM starts with an empty context, host-native data is preserved, isolation tests pass, and `telos-core` still has no dependency on `packages/cli`.
