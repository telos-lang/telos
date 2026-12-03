# C2 — `System.args` and `System.argsBytes`

## Objective

Project C1 program argv into ordinary Telos values through the general `System` process surface.

## Hard prerequisite

The owning process/environment decision must be accepted or amended enough to define:

- `System.args -> List<String>` as the lossy human-facing projection;
- `System.argsBytes -> List<Bytes>` as the exact pipeline projection;
- the exact Windows representation if Windows is in the supported completion target.

`OsString` storage alone does not settle the language-level byte ABI.

## Current source owners

~~~text
packages/universe/src/system.telos
packages/universe/src/collections/bytes.telos
telos-core/src/primitive/system.rs
telos-core/src/primitive/bytes.rs
telos-core/src/native/registry.rs
telos-core/src/native/install.rs
telos-core/src/native/source.rs
native/source-floor verification tests
~~~

Native installation is descriptor-driven. Do not add a legacy manual primitive table row.

## 1. Universe declarations

Import Bytes using the current canonical path:

~~~telos
from universe.collections.bytes import Bytes
~~~

Add class-side methods to `System`:

~~~telos
/// Program arguments supplied by the embedding host, excluding host-tool arguments.
native Self.args -> List<String>

/// Exact program arguments according to the accepted platform byte ABI.
native Self.argsBytes -> List<Bytes>
~~~

The host delimiter and host executable/tool arguments are not included.

## 2. Native descriptor for text argv

Use an exact generic return descriptor:

~~~rust
#[telos_native_macros::primitive(
    System,
    "args",
    params = [],
    returns = "List<String>",
    types = "() -> List<String>",
    side = class
)]
~~~

Implementation pattern:

1. borrow `vm.program_args()`;
2. convert each host argument using the ratified lossy rule (`to_string_lossy` under the current proposal);
3. collect owned Rust Strings so the immutable VM borrow ends;
4. allocate guest Strings with `vm.alloc_string_value`;
5. allocate the fresh guest list with `vm.heap.alloc_list`.

`System.leakReport` is an existing direct `List<String>` allocation precedent.

## 3. Native descriptor for exact argv

~~~rust
#[telos_native_macros::primitive(
    System,
    "argsBytes",
    params = [],
    returns = "List<Bytes>",
    types = "() -> List<Bytes>",
    side = class
)]
~~~

### Unix

Use `std::os::unix::ffi::OsStrExt::as_bytes`. Copy each borrowed slice into an owned `Vec<u8>` before mutating the VM heap. Allocate each guest value with:

~~~rust
Value::obj(vm.heap.alloc_bytes(BytesObject::from_vec(octets)))
~~~

then allocate the containing list with `vm.heap.alloc_list`.

### Windows

Do not use `to_string_lossy().into_bytes()` and do not expose Rust's undocumented internal `OsString` representation. Implement only the representation accepted by the process specification (for example an explicitly ratified wide-code-unit or lossless encoded form).

If that decision remains unresolved, record C2 as platform-incomplete rather than claiming exact cross-platform behavior.

## 4. Snapshot semantics

Every call returns guest-owned values. Mutating the returned List or Bytes must never mutate `ProgramLaunchContext`.

## 5. Descriptor/source verification

Verify:

- source selectors exactly match native descriptor selectors;
- descriptor return types are exactly `List<String>` and `List<Bytes>`;
- distributed native registry discovers both methods;
- floor/census verification reflects the new surface;
- source-backed and artifact-backed Universe bootstraps expose identical methods.

## 6. Runtime test matrix

- empty argv;
- one ASCII argument;
- duplicate arguments;
- empty-string argument;
- leading-dash argument;
- literal guest `--` argument;
- Unicode text;
- Unix invalid UTF-8: exact bytes preserved and text projection follows the documented replacement rule;
- returned-list mutation cannot affect a subsequent getter call.

## Forbidden shortcuts

- reading process-global `std::env::args*` from the primitive;
- encoding argv into host variables;
- converting exact data through String;
- storing guest handles in launch context;
- hand-maintained primitive installation outside the descriptor system.

## Exit criteria

C2 is complete when source/native descriptors agree, both bootstrap paths expose the methods, lossy/exact projections satisfy the accepted platform contract, and guest mutation cannot affect backing launch data.
