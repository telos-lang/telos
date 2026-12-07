# Build and artifact pipeline verification

## Package scheduling

Two inspected Archon library-build paths remain serial.

`WorkspaceBuildExecutor::compile_libraries` documents sequential or bounded-parallel execution and stores a configured `jobs` count, but the implementation is one ordinary `for` loop over required `NodeId` values. Each iteration creates a `Builder`, injects every previously built package and waits for `build_single_library` to finish before inserting the result. The `Arc<Mutex<BTreeMap<...>>>` protects state but does not create concurrency.

`Builder::build_libraries` likewise iterates the resolved normal topological order and calls `freeze` synchronously for each required package.

This establishes lack of package-level overlap for independent DAG siblings in these paths. It does not establish that every CLI command reaches `WorkspaceBuildExecutor`; command routing and memory-safe worker policy remain part of opt.compile.package-build-scheduling-and-incrementality acceptance.

## Changed-source incrementality

`build_package_artifact_incremental` currently has three relevant prior-artifact outcomes:

| Prior state | Current action |
|---|---|
| Reassembled, executable, no canonical framework override | Rebuild container sections from prior bytes, validate the rebuilt artifact, report executable modules reused. |
| Valid prior but missing executable products | Reject prior reuse and cold compile. |
| Other valid executable prior after source change | Reject with `package-owned mutable query reconstruction is not yet available`, then full compile. |

The third path is the critical distinction: current persistence can reuse unchanged/reassembled products, but edited package-owned source does not yet retain and mutate the package semantic query state. opt.compile.package-build-scheduling-and-incrementality should not report reassembly as source-level incremental compilation.

## Artifact admission and byte movement

The package loader currently has this shape:

```text
dependencies: &[Vec<u8>], target: &[u8]
    -> dependencies.to_vec()     # deep copy each dependency blob
    -> target.to_vec()           # deep copy target
    -> admit_package_set(blobs)
        -> decode staged wires for all blobs
        -> validate/compose/admit
    -> decode target again
    -> parse target container again
    -> recover target identity + capabilities
    -> locate admitted project
```

The duplicate ownership and target decode are independent of whether the later semantic products are retained by runtime installation. opt.artifact.io-and-validation-reuse owns this raw-byte/admission boundary; opt.artifact.installation-and-runtime-projection owns the runtime projection retained after admission.

The narrow first correction is structural: accept borrowed slices or shared immutable buffers at `admit_package_set`, and return an authenticated target receipt containing the root project/owner and capabilities already established during admission. This removes copies and the second target decode without weakening producer, dependency-prefix, schema or validation-limit checks.

## Incremental build amplification

The incremental toolchain path compounds the loader cost:

```text
prior candidate
    -> load/admit prior
    -> parse prior container
    -> optional reassembly
        -> copy each section into builder
        -> build bytes
        -> load/admit rebuilt bytes

cold/changed source
    -> full package compile
    -> load/admit fresh bytes
    -> parse fresh bytes for source digest
```

Some repeated validation can be a legitimate trust boundary. The optimization criterion is not "validate once globally"; it is "carry a scoped immutable receipt when the exact same bytes, dependency prefix, producer/schema policy and limits are still authoritative."

## Required measurements

Before implementation claims a build improvement, instrument:

- package graph realizations;
- ready/active/completed package jobs and critical-path duration;
- dependency artifacts injected per node;
- raw artifact bytes read and deep-copied;
- wire/container decode counts per digest;
- semantic admission counts per digest and exact dependency prefix;
- prior-artifact dispositions and cold-fallback reasons;
- peak simultaneous raw/decoded bytes and process RSS.

Use a synthetic diamond graph to establish scheduler overlap, then parser/HTTP/Ecom for representative cold, unchanged and private-body-edit paths. A single dependency chain is a negative control: additional workers should not improve it.
