> Historical proposal. Current scope and acceptance are recorded in the linked canonical ticket. Instructions below describe the original planning baseline.

# 13 · Project package sections once and assemble the requested container

Scoped ticket [T0049](../../../../../../tasks/open/opt.compile.package-build-scheduling-and-incrementality.md). The acceptance audit records the remaining proposal scope and qualification limits.


**P0 for cold attribution and full builds.** Start with the timers and a byte comparator. Ship each reduction only if it moves the measured branch. [Evidence and gates](../../../../../../plans/optimization/compiler/incremental/evidence-and-latency-budgets.md) apply throughout.

## Why start at the writer

Three gaps after dependency capture total **2,400.80 ms** in the pinned cold check, including **1,051.81 ms** on hypothesis. None of those values is a VM timer. [04](../../../../../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md) may bypass the VM on some nodes. Projection, hashing and assembly still apply to those nodes. Full builds and framework producers have additional obligations.

The [package writer](../../../../../../../../telos-core/src/modules/package_artifact.rs) derives a publishing identity, projects every section including lowering, collects actual external projects, then permits one further complete pass. On convergence it clones the compiled result. `project_package_sections` computes four domain digests for compiler identity. `build_container` computes them again and parses the resulting bytes. [freeze_full_package](../../../../../../../../telos-core/src/modules/package_executable.rs) parses this compiler container again, copies its sections, rebinds attributes and tests, builds and parses a second container. [The incremental executor](../../../../../../../../telos-core/src/toolchain/execute.rs) loads those final bytes through the complete reader and separately parses the header for source provenance.

## T1 — Attribute one node from request to visible result

In `archon/src/build.rs::freeze`, core's `build_package_artifact_incremental` and `incremental/engine.rs::build_inner`, propagate a node ordinal, requested product, framework decision, disposition, dependency count and pass number. Bound tags. Trace lock wait, scan, candidate validation, capture, writer, final admission, graph encode, object, manifest, pointer, projection and Archon's readback. Keep elapsed time outside the compiler in the report.

Inside the writer split module export, semantic root closure, semantic encode, query export, metadata lowering and encode, documentation/test projection, owner inventory, container build and parse. Split `new_vm`, prefix install, executable capture, generated-image decode/validation, merge/rebind and final assembly. Record bytes copied, hashed by domain and decoded per pass. Count retries and newly discovered owners by originating family. Reconcile nested spans to each node using interval union. Stop assigning cost to a region if more than 5% of the node is still unexplained. Measure with one job before applying [12](../../../../../../plans/optimization/compiler/incremental/12-parallelize-standalone-check-dependencies.md).

## T2 — Hand off an owned projection

1. Factor the bounded loop into a private function returning final identity and owned projection. Compute the four domain digests once over sealed section bytes. Carry those typed values into both `ArtifactIdentity::derive_compiler` and the header. Retain distinct section, artifact, executable and package domains. Move the compiled program out by destructuring the projection. Keep the existing compiler-only public API.
2. Factor out an owned section set with header inputs, flags, schemas, summary lengths and original encoded payloads. Preserve the canonical [builder](../../../../../../../../telos-compiler-artifact/src/container.rs) order, counts and digest algorithm. The compiler-only branch consumes it immediately. The full branch needs the final publishing identity and compiled program before VM capture, but can keep section buffers until executable attachment. Move unchanged buffers into the final builder. Continue to validate the generated executable against its source snapshot, admitted owners and wrapper authority. Rebind the attributes, catalog and private test entries against the final executable as today.
3. First retain the intermediate build/parse as a test oracle. Factor all fallible pre-VM compiler-container checks into a common validated section/layout operation, including lengths, limits, flags, schemas, section combinations, provenance, digest consistency and allocation failures. Prove identical first failure before removing the intermediate container. Where the reader must inspect serialized bytes to establish a check, retain the intermediate path until that equivalence is proven. Do not change directory labels to match newer payload names during this optimization.
4. Keep the final serialized container parse and independent complete admission. Return the source digest from that same validated header to the incremental builder, with the existing source/manifest comparison. No new path may mint a framework receipt from cached metadata. Preserve receipt timing, producer validation, object publication and output repair. Distinguish generated-image validation from validation of the relocated, reloaded object.

## T3 — Remove only demonstrated repeated projection

If repeated passes dominate, obtain missing project references from the existing scoped walkers **before** expensive lowering. Record only owners that the final projection necessarily emits. Prove each added owner is in the old converged inventory, excluding self and preserving aliases. An overestimate changes the package fingerprint. Never seed it from the entire dependency closure. Keep the final `collect_external_projects` comparison, bounded retry and second-growth error. Replay the original order on any uncertain preflight or error. Do not carry bytes or code containing the first publishing identity into the next pass.

If inventory conversion dominates, replace `serde_json::to_value` plus recursive `collect_metadata_projects` with collection in the existing metadata encoder. Compare exact owner sets on every metadata variant, including nested projects, absent values and rejected session identities. Skip this change if the measured share is small. If VM creation dominates instead, first report eligibility under 04. Reusing a mutated VM across packages would require a separate ownership decision.

## G1 — Correctness and throughput

Extend package writer tests, `telos-core/tests/core/modules/package_chain.rs` and `plan_parity.rs`. Cover no dependencies, transitive hidden owner causing retry, second growth, compiler-only, full, docs, attribute merge, tests with and without private entries, certified wrappers and canonical framework receipts. Compare complete bytes, identities, summary, graph, diagnostics and exact first rejection. Inject a late failure and reopen the previous generation. Reload with sources denied and execute the existing callable fixture.

For a one-pass eligible full build require one final container assembly, no parse of an intermediate byte vector, no full unchanged-section copy for attachment, one calculation of each compiler-domain digest and one independent final admission. Count generated executable validation separately. Compare full Ecom build, hypothesis build, cold check, check then build and a tiny leaf at fixed jobs. Promote writer, retry and metadata changes separately. Preserve the reference path for unsupported classes. No schema, package identity or visible output change is within this plan.


## Current-tree implementation blueprint (2026-12-12)

Treat attribution as the first implementation slice. Do not refactor the writer until one node's end-to-end timeline reconciles tightly enough to identify the repeated work being removed.

### Files and symbols

- `archon/src/build.rs`
  - `Builder::freeze`
- `telos-core/src/toolchain/execute.rs`
  - `build_package_artifact_incremental`
- `telos-core/src/incremental/engine.rs`
  - build/publish path
- `telos-core/src/modules/package_artifact.rs`
  - `build_package_telosc_with_options_target_and_compiled`
  - `project_package_sections`
  - `build_container`
- `telos-core/src/modules/package_executable.rs`
  - `freeze_full_package`
- `telos-compiler-artifact/src/container.rs`

### T1. Thread one bounded node trace context

Add a request-local context:

```rust
#[derive(Clone, Copy)]
struct BuildTraceContext {
    node_ordinal: u32,
    requested_product: PackageProductKind,
    pass: u8,
    dependency_count: u32,
}
```

Thread it from Archon through incremental build and writer/freeze stages under `perf-observability`. Do not use package names or paths as unbounded tags.

Record lock wait, source scan, prior validation, semantic capture, writer projection, VM creation, prefix install, executable capture, final admission, graph/object/manifest/current-pointer publication and Archon's artifact readback.

### T1. Split writer timings by actual operation

Within `project_package_sections`, time and count:

- module-world projection/encode;
- semantic root closure;
- semantic encode;
- query export/encode;
- metadata lowering/encode;
- presentation/test/attribute projection;
- external owner inventory;
- program lowering;
- section bytes copied/hashed.

Within full freeze, separately time:

- compiler-container parse;
- `new_vm`;
- dependency installation;
- executable capture;
- executable decode/validation;
- attribute/test rebind;
- final container assembly and parse.

Do not assign the historical 2.4 s gap to any one stage until these counters reconcile it.

### T2. Return one sealed compiler projection

Factor the converged writer result into:

```rust
struct SealedCompilerProjection {
    identity: StableProjectRef,
    module_world: Vec<u8>,
    semantic_world: Vec<u8>,
    query_image: Vec<u8>,
    metadata: Vec<u8>,
    attributes: Option<Vec<u8>>,
    presentation: Option<Vec<u8>>,
    test_catalog: Option<Vec<u8>>,
    test_catalog_v2: Option<Vec<u8>>,
    test_entries: Option<Vec<u8>>,
    compiled: CompiledProgram,
    interface_digest: ArtifactDigest,
    semantic_digest: ArtifactDigest,
    query_digest: ArtifactDigest,
    metadata_digest: ArtifactDigest,
}
```

Use the exact existing optional section set. The key contract is ownership of final encoded section bytes plus the compiled program and already-computed compiler-domain digests.

Move `CompiledProgram` out of the projection rather than cloning it on the converged path.

### T2. Compute compiler-domain digests exactly once

Compute each compiler-domain digest after the corresponding final section bytes are sealed and carry it into:

- compiler identity/header formation;
- final container header;
- any later executable-attachment path.

Do not rescan unchanged section bytes merely to reproduce a digest already proven over those exact bytes.

Artifact/container digests remain distinct and are still computed by the canonical container builder.

### T2. Replace the intermediate container parse only after parity

Introduce a private validated layout result:

```rust
struct ValidatedCompilerLayout {
    header: TeloscHeaderV2,
    sections: SealedCompilerProjection,
}

fn validate_compiler_layout(
    projection: SealedCompilerProjection,
    limits: &ValidationLimits,
) -> Result<ValidatedCompilerLayout, TeloscArtifactError>;
```

Move only checks that are provably equivalent to the intermediate build/parse into this operation: counts, sizes, flags, schemas, required combinations and digest/header consistency.

Keep the old intermediate serialization+parse under a test/feature oracle until exact first-error and budget behavior match.

The final emitted container still receives independent complete parse/admission.

### T2. Move sealed section buffers into full assembly

For a full product, executable attachment should move the already-sealed compiler section buffers into the final builder. Do not copy unchanged module/semantic/query/metadata bytes merely to attach executable/attribute/test sections.

Generated executable validation remains separate and authoritative.

### T3. Preflight external owners only if repeated projection dominates

If T1 shows the second projection pass is material, add scoped owner collection before expensive lowering. It may collect only owners the final projection necessarily emits.

Keep the final `collect_external_projects` comparison and bounded retry. An overestimate changes package identity and is not an acceptable shortcut.

Do not seed identity inputs from the whole dependency closure.

### Tests

For compiler-only and full packages compare:

- complete final bytes;
- all section/domain digests;
- package identity;
- summary/capabilities;
- exact first rejection;
- source-denied reload and executable behavior.

Exercise a hidden external owner that forces one retry and a second-growth rejection.

### Completion discriminator

For a one-pass full build after T2 require:

```text
package projection passes               = 1
compiler-domain digest calculations     = 1 per domain
intermediate serialized compiler parses = 0
unchanged compiler-section full copies  = 0 during attachment
final emitted-container parse/admission = 1 authoritative pass
```

Promote T2 and T3 independently based on measured node and command wall time.
