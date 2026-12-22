---
ticket_code: T0156
legacy_id: ACQ-001
---

# opt.compile.archon.check-only-incremental-graph-elision — Specialize check-only capture products and eliminate discarded compiler-image work

State: **CLOSED** for the recorded scope. Broader performance qualification remains separate.

Status: **IMPLEMENTED — MEASURED_VERIFIED** (Stages A, B, and C; see [opt log](../../logs/opt/2026-12-07-archon-check-skip-discarded-compiler-image.md))

Priority: **P0**

Analysis: [../../plans/optimization/compiler/archon/analysis/semantic-critical-path-optimization-requirements.md](../../plans/optimization/compiler/archon/analysis/semantic-critical-path-optimization-requirements.md)

## Objective

Make `BuildAction::Check` / `OutputRequest::CheckOnly` request only the semantic products required to determine correctness and diagnostics.

The current path performs semantic capture through `PackageCompilerImage`, constructs artifact-oriented products, and then drops the image. The primary measured waste is portable incremental-graph capture/canonicalization, but source-semantic indexing, formal projection, package documentation, and canonical static-program publication are also compiler-image products rather than check results.

The optimization target is **work elimination through an explicit check-minimal product contract**, not faster construction of products that `CheckOnly` discards.

## Proven current path

The root check path is:

```text
Archon BuildAction::Check
  -> OutputRequest::CheckOnly
  -> check_package()
  -> check_package_from_resolved_graph()
  -> capture_resolved_graph()
  -> PackageCompilerImage::capture_from_resolved_root(...)
  -> SemanticProductRequest::canonical_compiler_image()
  -> semantic update
  -> source semantic index / formal projection
  -> canonical static-program projection
  -> package documentation
  -> capture_incremental_graph(...)
  -> return PackageCompilerImage
  -> map(|_| ())
  -> drop image and all retained artifact products
```

The relevant contracts establish:

1. `OutputRequest::CheckOnly` requests semantic completion and diagnostics, not an executable/compiler artifact.
2. `BuildAction::Check` is validated to pair with `CheckOnly`.
3. Archon's root check reports `artifact: None`.
4. `check_package()` returns `Result<(), ...>`.
5. `check_package_from_resolved_graph()` currently obtains a full captured image and maps it to `()`.
6. `PackageCompilerImage` unconditionally captures a portable incremental graph.
7. the semantic session is configured with `SemanticProductRequest::canonical_compiler_image()`, which requests compiler-required source semantics and canonical static programs;
8. source-index/formal-projection products are consumed after formal semantic checking by advisory/presentation/snapshot/product construction, not by later root correctness checking;
9. package documentation and incremental graph are produced after owned semantic errors have already been rejected;
10. graph/documentation/compiler-image consumers are artifact/incremental-build paths, not the root `CheckOnly` result.

Therefore `CheckOnly` currently constructs a broader compiler image than its public contract requires.

## Measured evidence

### Incremental graph — dominant proven dead product

Primary detailed evidence:

```text
../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-ecom-semantic-attribution-release/
../../logs/planning/optimization/compiler/archon/evidence/2026-12-07-ecom-module-body-attribution-release/
```

Warm `ecom` in the semantic-attribution generation:

| Measurement | Value |
|---|---:|
| command recorder wall | 14,656.586 ms |
| root package capture | 11,263.564 ms |
| semantic update | 5,351.404 ms |
| incremental graph | 5,773.824 ms |
| graph canonicalization | 5,773.823 ms |
| graph nodes | 3,259 |
| stable-query-key conversion | 3,688.454 ms nested attribution |
| dependency conversion | 2,072.392 ms nested attribution |

The graph consumes approximately **39.4% of command wall** and **51.3% of root capture** in that diagnostic sample.

In the later module-body release generation, warm `ecom` still spends approximately **5.36 s** in root incremental-graph capture.

The cold `ecom` closure captures four package graphs; warm dependency artifact reuse suppresses those dependency captures but the root graph remains.

### Other check-discarded semantic products

Warm `ecom` in the module-body release generation:

| Semantic product phase | Time |
|---|---:|
| `semantic.update.source_index` | 180.059 ms |
| `semantic.update.formal_projection` | 23.558 ms |

The semantic session used by package-image capture requests:

```text
SemanticProductRequest::canonical_compiler_image()

source_semantics          CompilerRequired
presentation              None
advisory                  None
canonical_static_programs true
```

Source inspection shows that after `build_source_semantic_index(...)`, the index feeds source/formal projection, advisory/presentation/documentation, and the returned snapshot. It is not a prerequisite for the later static semantic checking or diagnostic acceptance in the same update.

`formal_projection` is built/replaced/retired and then attached to the snapshot.

`canonical_static_programs` controls source-independent compiler-image operational programs. Static semantic validation itself remains required for `check`; only the compiler-image program projection is a candidate for elision.

These are diagnostic ownership measurements, not a direct additive speedup promise.

## Architectural requirement

Introduce an explicit product-selection boundary between:

```text
semantic validation required to answer "is this package valid?"
```

and:

```text
compiler/artifact products required to retain, lower, serialize,
or incrementally resume the package later
```

Preferred conceptual contract:

```text
CheckOnly:
  discover/link
  authenticate dependencies
  semantic completion
  static semantic validation
  required query validation
  diagnostic acceptance
  return success

Artifact-producing capture:
  discover/link
  authenticate dependencies
  semantic completion
  compiler-required semantic projections
  source/formal projections
  canonical static programs where requested
  package documentation where requested
  portable incremental graph
  artifact publication
```

The check path must not manufacture a placeholder compiler image solely to satisfy the current return type.

## Required product model

Prefer a typed request/result rather than scattered booleans.

Conceptually:

```rust
enum PackageCaptureMode {
    CheckOnly,
    CompilerImage,
}
```

or:

```rust
struct PackageCaptureRequest {
    semantic_products: SemanticProductRequest,
    package_documentation: bool,
    incremental_graph: bool,
    retained_compiler_image: bool,
}
```

A dedicated check result is acceptable and may be cleaner:

```rust
struct PackageCheckResult {
    // only data needed to report/propagate success, if any
}
```

The exact API is implementation-owned; the invariant is that product demand must be explicit and statically reviewable.

### Semantic request

Add or equivalent to:

```rust
SemanticProductRequest::check_minimal()
```

with a target shape approximately:

```text
source_semantics          None
presentation              None
advisory                  None
canonical_static_programs false
```

The implementation must verify that `SourceSemanticLevel::None` does not remove any product that diagnostics or semantic correctness actually consume. If a narrow source attachment is required for a diagnostic contract, request that exact minimal product instead of restoring the complete compiler source index.

## Products that CheckOnly should omit

Subject to correctness verification, `CheckOnly` should not construct:

- package portable incremental graph;
- incremental-graph stable-key/dependency canonicalization;
- package documentation index;
- presentation source products;
- source semantic/navigation index not required for diagnostics;
- formal semantic projection not required for correctness;
- canonical static operational programs;
- any retained package compiler-image field whose only consumers are lowering, serialization, artifact publication, or future incremental resume.

## Products that CheckOnly must retain

This ticket must **not** skip semantic work merely because its final value is not serialized.

Check-only semantic validation still requires, as applicable:

- source discovery and parsing;
- linking/import resolution;
- dependency artifact authentication/admission;
- declaration shells and surfaces;
- type aliases and hierarchy;
- callable declaration contracts and signatures;
- field/constructor semantics;
- trait/conformance/witness semantics;
- callable body checking and convergence;
- module-value semantics;
- static definition/constant semantic checking;
- effects/contracts/diagnostics required for correctness;
- cancellation/budget/failure semantics;
- exact owned-query terminal/error rejection.

The distinction is semantic necessity versus retained artifact projection.

## Implementation constraints

- Preserve exact diagnostics, spans/source ranges required by the CLI, and error ordering where contractually stable.
- Preserve dependency artifact authentication and current validation limits.
- Do not weaken `reject_owned_query_terminals` or `reject_owned_errors`.
- Do not change artifact-producing build behavior.
- Do not remove incremental graph production from build/freeze paths that persist it for cross-process reuse.
- Do not construct an empty/placeholder graph merely to satisfy `PackageCompilerImage`.
- Do not construct a full `SemanticSnapshot` only to drop it if a smaller validated result can be returned safely.
- Keep `analyze_package()` and other callers requesting a retained `PackageCompilerImage` explicit; they retain complete-image semantics unless independently proven otherwise.
- Preserve all source/provenance products required to render diagnostics. If diagnostic presentation consumes source-index material, isolate the minimal requirement rather than assuming all source indexing is dead.
- Do not conflate this ticket with ACQ-002 exact freshness. ACQ-001 applies when a real check executes.

## Candidate implementation sequence

### Stage A — request/result factoring

1. Introduce a typed package capture/check request.
2. Route `OutputRequest::CheckOnly` through the check-minimal request.
3. Keep artifact-producing callers on the complete compiler-image request.
4. Avoid creating `PackageCompilerImage` on the check-only path if the type forces dead products.

### Stage B — graph/documentation elimination

1. Make incremental graph conditional on capture request.
2. Make package documentation conditional.
3. Assert no graph/documentation spans on root `CheckOnly`.
4. Preserve artifact writer behavior unchanged.

This is the lowest-risk and largest measured slice.

### Stage C — semantic projection minimization

1. Add/check a `SemanticProductRequest::check_minimal()` equivalent.
2. Disable advisory/presentation products (already disabled by canonical compiler image).
3. Disable canonical static programs.
4. Disable workspace source semantic index/formal projection when proven unnecessary for diagnostics.
5. If a diagnostic path requires source attachments, define the minimal required request rather than restoring `CompilerRequired` wholesale.

Stage C may be split from Stage B if source-index diagnostic contracts enlarge implementation risk. The ticket remains one architectural target, but evidence must identify which substage produced each gain.

## Correctness verification

Use the reusable debug target first.

Required cases:

- clean root check succeeds;
- root semantic error still fails with equivalent diagnostic code/message/source range;
- parse/link/import errors remain identical;
- private body edit is checked;
- public signature edit is checked;
- import addition/removal/rebinding is checked;
- conformance addition/removal/ambiguity is checked;
- static definition/constant errors remain checked;
- dependency implementation/interface changes remain correctly authenticated/admitted;
- source/module set change is checked;
- edit -> revert remains correct;
- cancellation and budget terminal states remain exact;
- artifact-producing build still emits all required compiler-image products;
- compiler-only/full artifacts remain byte/schema-valid under their existing contracts.

## Structural performance assertions

For a real root `archon check --perf-level detailed` miss path:

```text
package.incremental_graph count = 0
incremental_graph.canonicalization count = 0
package.documentation count = 0
```

After Stage C:

```text
semantic.update.source_index = 0
semantic.update.formal_projection = 0
canonical static-program projection = 0
```

unless a specific correctness requirement is documented and measured.

No replacement check-only projection of comparable cost is acceptable without explicit justification.

## Performance qualification

After debug correctness gates:

1. rebuild the preserved release target once;
2. preserve and hash the new binary;
3. run a detailed `ecom` attribution sample;
4. confirm structural zero-count assertions;
5. run observer-off matched repetitions under the qualification protocol;
6. report phase disappearance separately from wall-time gain.

Expected direct ownership effect:

- prior ~5.4–5.8 s warm root incremental-graph bucket disappears;
- prior ~0.18 s `ecom` source-index and ~0.024 s formal-projection buckets disappear if Stage C is accepted;
- no replacement artifact-only phase appears.

Do not subtract these buckets mechanically and claim that number as the final speedup.

## Interaction with ACQ-002

ACQ-002 is the higher-level fast path:

```text
CheckOnly
  -> validated exact semantic freshness?
       -> yes: ACQ-002 returns without root capture
       -> no: execute real check under ACQ-001 check-minimal products
```

ACQ-001 therefore improves all unavoidable checks. ACQ-002 eliminates the unavoidable-check path on an exact validated hit.

## Interaction with ACQ-003

ACQ-001 eliminates products that should never be built for `CheckOnly`.

ACQ-003 eliminates semantic body execution that should not occur even when semantic validation is necessary.

The layers are independent:

```text
ACQ-001 = "do not produce discarded check outputs"
ACQ-003 = "do not redundantly analyze unaffected bodies"
```

Both should remain enabled.

## Non-goals

- optimizing stable-query-key canonicalization itself;
- redesigning persisted incremental graph format;
- changing cross-process artifact semantics;
- implementing exact no-op freshness reuse;
- weakening static semantic validation;
- weakening source/provenance requirements for diagnostics;
- optimizing body checker algorithms;
- implementing ACQ-003 module-value staging;
- activating unrelated lifecycle tasks.

## Exit criteria

ACQ-001 is complete when:

1. `CheckOnly` has an explicit minimal product request/result contract;
2. root checks no longer construct a portable incremental graph or package documentation;
3. source index/formal projection/canonical static program publication are omitted when proven unnecessary to check correctness;
4. semantic/diagnostic correctness passes the required edit/error matrix;
5. artifact-producing paths continue to construct and persist every required compiler-image product;
6. detailed perf reports show zero eliminated-product spans on the root check path;
7. matched observer-off release qualification records the actual wall-time effect.

## Related planning proposal

[04-check-dependencies-without-executable-freeze.md](../../plans/optimization/compiler/incremental/04-check-dependencies-without-executable-freeze.md) is the supporting planning record. [Current scope and acceptance](../open/opt.compile.package-build-scheduling-and-incrementality.md) belong to T0049.


## Residual scope

- Proposal 04 follow-up and qualification are owned by [T0049](../open/opt.compile.package-build-scheduling-and-incrementality.md). The closed scope above remains unchanged.
