# C2 — System.args and System.argsBytes

## Objective

Expose C1 program argv to Telos under the accepted process/runtime semantics.

## Hard prerequisite

The process-and-environment decision that owns args/argsBytes must be accepted or explicitly amended. The current proposal defines lossy String and exact Bytes projections, but Windows exact representation must be settled rather than guessed.

## Current owners

~~~text
packages/universe/src/system.telos
telos-core/src/primitive/system.rs
telos-core/src/native/registry.rs
telos-core/src/native/install.rs
telos-core/src/native/source.rs
native/source agreement and census tests
~~~

## Step 1 — add Universe declarations

Add class-side declarations in packages/universe/src/system.telos, conceptually:

~~~telos
native Self.args -> List<String>
native Self.argsBytes -> List<Bytes>
~~~

Document that these are program arguments supplied by the embedder, excluding host tool arguments.

## Step 2 — implement lossy text projection

Add a descriptor-backed System primitive in primitive/system.rs. Borrow program args from the launch context, convert each with the ratified lossy policy, then construct a guest List<String> using canonical runtime collection helpers.

If Rust borrowing prevents heap allocation while borrowing context, first clone only the host strings needed into an ordinary Rust vector, then allocate guest values. Do not retain guest Values in launch context.

## Step 3 — implement exact projection

Unix: use std::os::unix::ffi::OsStrExt::as_bytes and construct guest Bytes without UTF-8 conversion.

Windows: implement only the representation accepted by the process specification. Do not label to_string_lossy().as_bytes() as exact.

## Step 4 — return guest snapshots

Every getter call may return a fresh guest List. Mutating the returned list must never mutate launch-context backing.

## Step 5 — follow descriptor installation

The primitive macro must publish the correct canonical System/selector descriptor. Verify native source indexing and descriptor installation. Do not add a hand-maintained primitive row unless current generic infrastructure actually requires one.

## Step 6 — test source-backed and artifact-backed Universe

Runtime tests must prove both native/source agreement and artifact bootstrap expose the same selectors.

Cases:

- empty argv;
- ASCII;
- duplicate args;
- empty argument;
- leading dash;
- literal -- as guest data;
- Unicode;
- Unix invalid UTF-8 exact bytes and documented lossy text result.

## Forbidden shortcuts

No std::env::args in the primitive, no host-variable serialization, no premature String conversion for argsBytes, no mutable guest view into host data.

## Exit criteria

System source and native descriptors agree, both bootstrap paths work, text/exact projections pass platform tests, and runtime remains independent of packages/cli.
