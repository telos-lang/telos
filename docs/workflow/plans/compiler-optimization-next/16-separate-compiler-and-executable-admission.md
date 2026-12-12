# 16 · Select the smallest fully validated Universe for the command

**P1 for fresh checks. Architectural decision required for an additional installed product.** Keep the full loader as the default. The immediate implementation exposes demand and parallelizes independent preparation where safe. A faster check-only product needs a distinct selection contract.

## What the current command actually needs

In [Toolchain::load_inner](../../../../archon/src/toolchain.rs) the selected path is loaded first, the digest comes from its authenticated header, then pinned frameworks and the trusted receipt directory are attached. In [canonical_artifact.rs](../../../../telos-core/src/modules/canonical_artifact.rs) the reader checks the container and native ABI, stages sections, imports modules, semantic authority, attributes, queries and metadata, checks availability, publishes a formal image locally, then decodes and validates any supplied executable before returning the handle. VM construction occurs later via `new_vm`.

[admit_package_set_with_target](../../../../telos-core/src/modules/package_executable.rs) unconditionally asks for `universe.executable()` before visiting the decoded packages, even for zero blobs. Full dependency imports use its image and wrapper authority. `freeze_full_package` needs a VM. The build-backed check probe can load a full root. [04](04-check-dependencies-without-executable-freeze.md) still projects metadata with certified wrappers. Changing a boolean on the loader would either fail these paths or skip observable validation.

Warm executable decode and validation are 19.02 and 125.18 ms, nested in 943.61 ms. The 54.51 ms metadata materialization includes inputs to bootstrap availability. The [accepted artifact contract](../../../spec/compiler/telosc.md#integrity-and-compatibility) distinguishes integrity from producer authentication and requires complete validation before publication.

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

Run focused [loader](../../../../telos-core/tests/core/modules/canonical_artifact.rs), package chain, plan parity and Archon toolchain cases. Exercise empty and nonempty sets, full prior, wrapper-dependent lowering, attribute recipes, source-denied imports, mixed graph, stale companion, forged digest, ABI mismatch, wrong native catalog, malformed late executable, process restart and two simultaneous errors. Compare first failure and availability, diagnostics and product identities with the full oracle. Count executable reads and validation work per selected product. Measure leaf, Ecom and check → build with separate product labels. Keep T3 deferred if there is no eligible cohort or no trusted selection contract.
