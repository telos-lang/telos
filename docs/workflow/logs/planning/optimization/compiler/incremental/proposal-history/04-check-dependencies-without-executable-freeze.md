> Historical proposal retained from the 2026-12-12 planning snapshot. The [current disposition](../../../../../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md) governs remaining work. Relative Markdown links have been adjusted for this location.

# 04 · Give check-only dependency graphs a compiler-only product

**Priority P0 for first checks with source dependencies.** Remove executable production from eligible dependency nodes. Preserve exact artifact-based isolation between packages. No worker prerequisite.

## Why this can remove seconds of work

In the [pinned cold Ecom trace](../../archon/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) the standalone root action took 8,091 ms. Its root package check began about 6,367 ms after action entry. Three dependency captures occupied about 3,065 ms of that lead time. The remainder includes admission, projection, execution image construction, publication and other work. Only separate timers can establish the cost of freeze. Instrument those intervals before ranking individual substeps.

The root already uses CheckOnly. In `archon/src/build.rs::Builder::run`, `build_dependencies` precedes that choice. `build_libraries` always invokes `freeze(... BuildAction::Build ...)`. Workspace invocation in `archon/src/cli.rs` also precompiles required libraries through `scheduler.rs`. In core, `modules/package_executable.rs::freeze_full_package` obtains compiled products, creates a VM, installs the prefix, captures executable state and validates the image. `toolchain/execute.rs::build_package_artifact_incremental` admits the assembled bytes again. Standalone check consumes the semantic outcome. Run consumes the executable paths.

The [toolchain design](../../../../../../../spec/toolchain/builds-artifacts-and-caches.md#what-archon-check-means) distinguishes check from durable build. The [toolchain index](../../../../../../../spec/toolchain/README.md) is proposed. Treat exact output and failure compatibility as rollout gates. A dependency lowering error visible today must not silently vanish.

## Product boundary

1. Compute demand over the selected graph before scheduling. Begin with ordinary standalone library dependencies. Model full executable demand as stronger than compiler-only demand. Propagate stronger demand through any ancestor that needs to install its prefix. Keep canonical testing frameworks, executable attribute requirements, private test entries, special targets and unknown consumers on the full path. A valid existing full artifact satisfies weaker demand after ordinary admission.
2. For a check-only miss, produce a separately keyed compiler artifact through the existing resolved graph, semantic capture and package projection. Keep the root source and each imported dependency an artifact as required by `realize_graph`. Preserve aliases, availability, external-owner closure retry, portable identity, semantic proofs, query evidence and metadata. Reuse the same wrapper and intrinsic authorities as full freeze. Do not repurpose the root check's discarded image.
3. First bypass only VM installation, capture, attachment and executable-only validation for a product that never carries an executable. `package_artifact.rs::build_package_telosc_with_options` still calls the compiled variant and `project_package_sections` calls `ProgramCompiler::project_analyzed_for_package_image`. Retain this lowering and its errors initially. Separate metadata demand later only if all compiler-facing facts and error checks can be obtained independently. Never claim that selecting the compiler-only writer alone eliminates lowering.
4. Admit the result through the existing compiler-only branch in `admit_package_set_with_target`. Respect its rejection of executable attributes without an executable. Validate required capabilities before publishing. Use a distinct cache namespace and generation pointer, with normal locks, durability, producer and dependency checks. Never replace a runnable projection or let a compiler-only generation satisfy a full build. Preserve exact dependency digests when choosing between products.
5. Roll out to workspace scheduling only after shared-node demand, deterministic output reporting and multiple consumers agree. If a visible error or output obligation cannot be preserved, retain full freeze for that class. Keep a separate policy decision for any proposed change to CLI semantics.

## Discriminators

Extend `archon/tests/vertical.rs` from its path dependency case to check-first → check → run, run → check → run and a diamond with mixed demand. Compare diagnostics and identity-resolved compiler products with forced full dependencies. Exercise invalid lowering, transitive generic witnesses, static evaluation, stale prior full builds, source-denied imports, hostile sections, framework packages, attributes and a check racing a build. Require unchanged runnable object and pointer after check. Require full revalidation of supplied full artifacts.

Count dependency VM creations, installs, executable captures and attachments by node. Eligible cold dependencies must reach zero for all four. Record product bytes, projection passes, validation, I/O and the subsequent build cost. Alternate clean isolated observer-off release arms for Ecom, a long chain, a wide diamond and a leaf control. Measure both check latency and check-then-build totals. Keep the change gated if eligible coverage, parity or wall gain is insufficient.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.


## Current-tree implementation blueprint (2026-12-12)

Pin the first implementation to the current standalone `CheckOnly` path. The initial product split must preserve lowering and all compiler-facing validation; the first optimization removes executable freeze work only.

### Files and symbols

- `archon/src/build.rs`
  - `Builder::freeze`
  - `Builder::build_libraries`
  - `Builder::run`
- `telos-core/src/toolchain/execute.rs`
  - `build_package_artifact_incremental`
  - plan/product dispatch
- `telos-core/src/modules/package_artifact.rs`
  - `build_package_telosc_with_options_target_and_compiled`
  - `project_package_sections`
- `telos-core/src/modules/package_executable.rs`
  - `freeze_full_package`
  - `admit_package_set_with_target`
- incremental state/manifest code that keys generation pointers
- tests:
  - `archon/tests/vertical.rs`
  - `telos-core/tests/core/modules/plan_parity.rs`
  - package-chain and artifact-admission tests

### 1. Make dependency product demand explicit

Introduce a compiler-internal demand enum:

```rust
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum PackageProductDemand {
    CompilerArtifact,
    FullExecutableArtifact,
}
```

`FullExecutableArtifact` dominates `CompilerArtifact`. Compute demand before scheduling dependency nodes.

For the first delivery, `CompilerArtifact` is eligible only when all of the following hold:

- root operation is ordinary production `Check`;
- the dependency is an ordinary production library;
- no consumer requests run/test/executable output;
- the dependency is not being frozen as a canonical testing framework;
- executable attribute recipes/private executable entries are not required;
- no unknown consumer forces escalation.

All uncertain cases remain full demand.

### 2. Give the compiler-only product its own state identity

Do not publish compiler-only bytes under the same generation/current pointer as a full runnable artifact.

The package-state key must include the product role:

```rust
enum PackageArtifactRole {
    CompilerOnly,
    FullExecutable,
}
```

A valid full artifact may satisfy compiler-only demand after normal complete admission. A compiler-only generation must never satisfy a full build/run.

The source digest, interface digest, semantic/query identities, producer identity and dependency digests remain exact inputs to both products.

### 3. Split compiler projection from executable attachment

Factor the existing writer/freeze flow around a typed intermediate:

```rust
struct BuiltCompilerPackage {
    compiler: BuiltPackageTelosc,
    compiled: CompiledProgram,
}

fn build_compiler_package(
    image: &PackageCompilerImage,
    limits: &ValidationLimits,
    options: &PackageBuildOptions,
) -> Result<BuiltCompilerPackage, TeloscArtifactError>;

fn attach_executable_package(
    compiler: BuiltCompilerPackage,
    image: &PackageCompilerImage,
    universe: &LoadedUniverseArtifact,
    dependencies: &AdmittedPackageSet,
    limits: &ValidationLimits,
) -> Result<BuiltPackageTelosc, TeloscArtifactError>;
```

Use the exact live types where ownership differs; the contract is that the first function owns all compiler-facing projection and lowering, while the second owns:

- VM creation;
- prefix installation;
- package executable capture;
- executable-image validation;
- attribute/test rebind;
- final full-container assembly.

Do not move metadata lowering out of the compiler stage in the first patch.

### 4. Produce compiler-only dependencies through the ordinary resolved graph

For a compiler-only dependency miss, still perform:

- source discovery;
- semantic capture;
- package projection;
- compiler-container construction;
- complete compiler-container validation;
- publication under the compiler-only state key.

Then admit the artifact through the existing compiler-only capability of `admit_package_set_with_target`.

The current admission path already accepts `executable: None` when no executable attribute recipes are present. Keep that validator authoritative; do not invent a separate weaker loader.

### 5. Preserve demand escalation

If a later command requests a full artifact and only a compiler-only generation exists:

1. validate/reuse the compiler-side generation where current incremental policy permits;
2. perform executable attachment and all full-product checks;
3. publish a distinct full generation;
4. leave the compiler-only object valid as the weaker product.

Do not silently rewrite the compiler-only current pointer into a full pointer or vice versa.

### 6. Preserve failure and diagnostic compatibility

The first compiler-only slice still performs lowering because lowering failures are currently observable during dependency build. If a check currently rejects invalid lowering, the compiler-only path must reject it at the same logical point.

Keep framework packages, wrapper-dependent classes and unknown executable-attribute cases on the full path until parity fixtures prove eligibility.

### 7. Tests

Add matrices for:

- check-first → check → run;
- run → check → run;
- compiler-only dependency becoming full-demand later;
- stale full object with fresh compiler-only object;
- stale compiler-only object with valid full object;
- diamond with one full-demand and one compiler-only consumer;
- invalid lowering;
- executable attributes;
- canonical testing framework package;
- check racing a full build;
- source-denied artifact import.

Compare diagnostics, artifact identities, dependency digests and final runnable bytes against the forced-full reference path.

### Completion discriminator

For every eligible dependency node on a cold `CheckOnly` command require:

```text
VM creations                  = 0
prefix installations          = 0
executable captures           = 0
executable attachment passes  = 0
compiler projection/lowering  = 1 normal authoritative pass
```

The first delivery is complete without inventing a metadata-only product. Separate lowering only if measurement proves it is still material and diagnostic parity can be retained.
