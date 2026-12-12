# 04 · Give check-only dependency graphs a compiler-only product

**Priority P0 for first checks with source dependencies.** Remove executable production from eligible dependency nodes. Preserve exact artifact-based isolation between packages. No worker prerequisite.

## Why this can remove seconds of work

In the [pinned cold Ecom trace](../archon-check-performance-qualification/evidence/2026-12-08-release-0808-followup/ecom-pinned/ecom/perf/state-cold-01.json) the standalone root action took 8,091 ms. Its root package check began about 6,367 ms after action entry. Three dependency captures occupied about 3,065 ms of that lead time. The remainder includes admission, projection, execution image construction, publication and other work. Only separate timers can establish the cost of freeze. Instrument those intervals before ranking individual substeps.

The root already uses CheckOnly. In `archon/src/build.rs::Builder::run`, `build_dependencies` precedes that choice. `build_libraries` always invokes `freeze(... BuildAction::Build ...)`. Workspace invocation in `archon/src/cli.rs` also precompiles required libraries through `scheduler.rs`. In core, `modules/package_executable.rs::freeze_full_package` obtains compiled products, creates a VM, installs the prefix, captures executable state and validates the image. `toolchain/execute.rs::build_package_artifact_incremental` admits the assembled bytes again. Standalone check consumes the semantic outcome. Run consumes the executable paths.

The [toolchain design](../../../spec/toolchain/builds-artifacts-and-caches.md#what-archon-check-means) distinguishes check from durable build. The [toolchain index](../../../spec/toolchain/README.md) is proposed. Treat exact output and failure compatibility as rollout gates. A dependency lowering error visible today must not silently vanish.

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
