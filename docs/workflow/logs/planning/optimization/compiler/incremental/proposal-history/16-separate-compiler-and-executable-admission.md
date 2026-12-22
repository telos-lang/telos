> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 16 · Select the smallest fully validated Universe for the command

Scoped ticket [T0041](../../../../../../tasks/open/opt.artifact.installation-and-runtime-projection.md). The acceptance audit records the remaining proposal scope and qualification limits.


**P1 for fresh checks. Architectural decision required for an additional installed product.** Keep the full loader as the default. The immediate implementation exposes demand and parallelizes independent preparation where safe. A faster check-only product needs a distinct selection contract.

## What the current command actually needs

In [Toolchain::load_inner](../../../../../../../../archon/src/toolchain.rs) the selected path is loaded first, the digest comes from its authenticated header, then pinned frameworks and the trusted receipt directory are attached. In [canonical_artifact.rs](../../../../../../../../telos-core/src/modules/canonical_artifact.rs) the reader checks the container and native ABI, stages sections, imports modules, semantic authority, attributes, queries and metadata, checks availability, publishes a formal image locally, then decodes and validates any supplied executable before returning the handle. VM construction occurs later via `new_vm`.

[admit_package_set_with_target](../../../../../../../../telos-core/src/modules/package_executable.rs) unconditionally asks for `universe.executable()` before visiting the decoded packages, even for zero blobs. Full dependency imports use its image and wrapper authority. `freeze_full_package` needs a VM. The build-backed check probe can load a full root. [04](../../../../../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md) still projects metadata with certified wrappers. Changing a boolean on the loader would either fail these paths or skip observable validation.

Warm executable decode and validation are 19.02 and 125.18 ms, nested in 943.61 ms. The 54.51 ms metadata materialization includes inputs to bootstrap availability. The [accepted artifact contract](../../../../../../../spec/compiler/telosc.md#integrity-and-compatibility) distinguishes integrity from producer authentication and requires complete validation before publication.

## T1 — Compute demand before changing behavior

Have Archon pass operation, target, graph shape and intended products to core. Start with a shadow classification while running the existing loader. Record the first actual use of executable data with a reason. Include cache probe, restoration, full dependency, canonical framework, private entries, wrapper certification, attribute recipes, VM and output requests. Classify uncertainty as full demand. Preserve command error ordering when gathering demand. Failure to validate the explicitly selected image remains final.

| Request | Earliest permitted consumer |
|---|---|
| Source-only check, no dependencies, no full prior to probe | Valid compiler world plus bootstrap metadata and availability, once a compiler-only selection is authorized |
| Compiler-only dependencies | Same only after independent proof of lowering, wrapper and attribute needs |
| Prior or supplied package with executable, framework freeze, build, run or test | Full validated executable with current prefix and metadata |
| Unknown, mixed or stronger late demand | Full path from the pinned inputs before any public result |

Use private capabilities such as `CompilerUniverse` and `ExecutableUniverse`. The second contains the first and the validated executable. A compiler-only consumer cannot call `new_vm` or construct a wrapper certificate. Expose the existing loaded artifact through these borrows first. Split the empty-set compiler path from the unconditional executable requirement only under an explicit compiler-only request. Keep the legacy API and diagnostics unchanged.

## T2 — Optimize full validation without new trust

Overlap only verified independent operations. After header, catalog and section integrity checks, prototype parallel decoding of pure section DTOs and metadata preflight. Module materialization, execution-authority cross-checks, semantic import, product checks, query reconstruction, availability, formal completion and executable proofs keep their original dependencies. Audit thread-local identity and intrinsic scopes before moving any stage. Start with the metadata bundle and query reconstruction after both inputs are available. Do not move a fallible publication into a worker.

Give each worker a bounded private child and measured memory permit. Join and debit in original order. If allowance, diagnostics or side effects cannot be reproduced, execute serially from the preceding private checkpoint. Cap total speculative allocations independently of logical replay. Report longest dependency chain, overlap, CPU and peak RSS. Drop the parallel path if overhead consumes the limited independent work. No result escapes before all checks required by the selected artifact succeed.

## T3 — Optional installed compiler product

Only after an explicit toolchain decision, let a trusted installation distribute **two complete products** from the same build. Reuse the existing compiler-only Universe writer and full writer. The installation inventory must bind both complete byte digests, their roles, producer/reader build identities and policy, shared semantic and query provenance, catalog, compatibility and bootstrap metadata. Verify equivalent compiler authority at production and selection. Account for any section differences such as executable attributes. Reject a pair that cannot prove equivalence. Do not treat a workspace manifest, path, timestamp, checksum inside the object or writable package cache as an authenticated installation.

Start with an explicitly selected compiler-only leaf check. Include the actual selected product and policy in profile and worker keys. Do not substitute a different digest in an existing validated plan. When a full prior exists, select full up front until escalation can preserve exact prior validation and errors. An omitted optional accelerator can select the normal full path. A selected malformed artifact must fail. A request that explicitly supplies a full image must still validate it completely. No new trust mechanism or silent change to default `archon check` belongs in T1–T2.

## G1 — Conformance

Run focused [loader](../../../../../../../../telos-core/tests/core/modules/canonical_artifact.rs), package chain, plan parity and Archon toolchain cases. Exercise empty and nonempty sets, full prior, wrapper-dependent lowering, attribute recipes, source-denied imports, mixed graph, stale companion, forged digest, ABI mismatch, wrong native catalog, malformed late executable, process restart and two simultaneous errors. Compare first failure and availability, diagnostics and product identities with the full oracle. Count executable reads and validation work per selected product. Measure leaf, Ecom and check → build with separate product labels. Keep T3 deferred if there is no eligible cohort or no trusted selection contract.


## Current-tree implementation blueprint (2026-12-12)

Do not begin by adding a second installed Universe artifact. First make Universe capability demand explicit while the existing full loader remains authoritative, then use measured first-consumer data to decide whether a second product is justified.

### Files and symbols

- `archon/src/toolchain.rs`
  - selected toolchain artifact loading
- `telos-core/src/modules/canonical_artifact.rs`
  - Universe loader and `LoadedUniverseArtifact`
- `telos-core/src/modules/package_executable.rs`
  - unconditional executable consumers in admission/freeze
- toolchain/package plan-parity tests

### T1. Add conservative operation demand

Define:

```rust
enum UniverseDemand {
    Compiler,
    Executable,
}

struct ToolchainOperationDemand {
    operation: ToolchainOperation,
    target: RequestedTarget,
    package_product: PackageProductDemand,
    graph_requires_full_dependencies: bool,
}
```

`Executable` dominates `Compiler`. Unknown/mixed requests classify as executable.

Initially run this as shadow classification while loading the same full artifact.

### T1. Record the first executable-authority consumer

Instrument the full path so every request records the first actual use of executable authority with a bounded reason enum:

```rust
enum ExecutableDemandReason {
    PriorExecutableProbe,
    FullDependencyAdmission,
    FrameworkFreeze,
    WrapperCertification,
    ExecutableAttributes,
    PrivateEntries,
    VmCreation,
    RunOrTest,
}
```

If a supposedly compiler-only cohort consistently reaches one of these reasons, it is not eligible for a lighter product without further architectural work.

### T1. Introduce capability views without changing loading

Add narrow borrows:

```rust
struct CompilerUniverse<'a> {
    artifact: &'a LoadedUniverseArtifact,
}

struct ExecutableUniverse<'a> {
    compiler: CompilerUniverse<'a>,
    executable: &'a ValidatedExecutableImage,
}
```

Compiler-only APIs receive `CompilerUniverse`; methods that can call `new_vm`, mint wrapper certificates or consume portable executable authority require `ExecutableUniverse`.

For T1 both views come from the same fully validated artifact. This is a type-level demand audit, not yet a performance optimization.

### T1. Split the empty package-set compiler path

Where `admit_package_set_with_target` currently requires `universe.executable()` even with no executable package input, allow an explicitly compiler-only internal operation to use only compiler authority if no downstream operation requires executable prefixes.

Keep legacy/full entry points unchanged and preserve exact errors for callers that supplied or selected a full executable image.

### T2. Parallelize only proven independent full-loader preparation

If profiling justifies it, overlap pure DTO decode/preflight stages after container integrity is established. Candidate stages include metadata preflight and query reconstruction once their prerequisites are available.

All publication, semantic import, native relocation, executable proof and first-error selection stay coordinated in canonical order.

Use private child budgets and debit/join in original order. Drop this path if memory/CPU overhead consumes the overlap.

### T3. Add an optional installed compiler product only after evidence

If a material cohort is proven compiler-only, define two authenticated installation roles:

```text
UniverseCompiler.telosc
UniverseFull.telosc
```

The installation inventory must bind both entire byte digests, product roles, producer/reader build identity, native policy/catalog and equivalent compiler semantic/query provenance.

Selection occurs before loading and becomes part of the request/worker key. A selected malformed compiler product fails; do not silently retry the full product as though the requested artifact had validated.

The full product remains the default until the toolchain selection contract explicitly adopts the companion.

### Tests and decision gate

Exercise leaf source check, compiler-only dependency check, full prior, framework/wrapper-dependent lowering, run/test, malformed companion, stale companion and simultaneous errors.

Compare first failure, compiler products and availability against the current full oracle.

If the measured compiler-only cohort is small or executable validation ceases to be material after tickets 09/14/15, keep T1's capability types and defer T3 entirely.
