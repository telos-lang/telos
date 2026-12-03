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


## C2 revision clarification — exact current implementation mechanisms

This section supersedes generic helper names used earlier in this document.

### Universe declaration

The current `System` owner is `packages/universe/src/system.telos`. Import Bytes explicitly:

~~~telos
from universe.collections.bytes import Bytes
~~~

Add class-side source declarations:

~~~telos
native Self.args -> List<String>
native Self.argsBytes -> List<Bytes>
~~~

### Native descriptors

The current native macro accepts generic return strings, so use exact descriptors:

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

and:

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

### Existing allocation owners

No new collection bridge is needed. Current primitives already use:

~~~text
String -> VM::alloc_string_value / Heap::alloc_string
List   -> Heap::alloc_list(Vec<Value>)
Bytes  -> Heap::alloc_bytes(BytesObject::from_vec(Vec<u8>))
~~~

`System.leakReport` is the direct `List<String>` precedent. `primitive/bytes.rs` is the direct `BytesObject::from_vec` precedent.

For `args`, first collect lossy Rust Strings from `vm.program_args()` so the immutable VM borrow ends, then allocate guest Strings and the List. For Unix `argsBytes`, first copy each `OsStrExt::as_bytes()` slice to owned `Vec<u8>`, then allocate Bytes and the List. Never hold a launch-context borrow while mutating the heap.

### Windows gate

`OsString` is host-preserving storage, not a Telos byte ABI. Do not implement Windows exactness with `to_string_lossy().into_bytes()` or by relying on undocumented Rust internal encoding. C2 is cross-platform complete only after the process contract specifies the wide-argv-to-Bytes representation.

### Descriptor verification

The primitive macro should publish through the distributed registry automatically. Verify source/native selector agreement and native-floor census; do not add a legacy manual install row.
