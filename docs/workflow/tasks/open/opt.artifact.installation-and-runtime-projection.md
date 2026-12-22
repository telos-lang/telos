---
ticket_code: T0041
---

# opt.artifact.installation-and-runtime-projection — Project executable metadata and avoid repeated installation work

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** typing/registry.rs::ArtifactReceiverAuthority routes nominal owners; vm/dispatch_world.rs::with_recaptured_class still clones the class map.

**Remaining** Inventory snapshot_for_pool and semantic_snapshots consumers by table and owner; compare retained backing after source-denied installation. Count recaptures and copied rows separately from decode, validation and initialization.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P1 | Classification: source-confirmed broad retention and class-map cloning; magnitude unmeasured | Workstreams: T10, T50.4–T50.5 | Depends on: opt.runtime.typing-authority authority contract, opt.runtime.metadata-memory-and-resource-lifetime ownership; coordinate opt.semantic.package-correctness-blockers publication correctness.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

- `typing/loader.rs::LoadedSemanticMetadata` contains Arc<SemanticMetadataBundle> and optional Arc<SemanticSnapshot>. `telos-semantic/src/snapshot.rs::SemanticSnapshot` (~336) includes source/presentation/documents, graphs, diagnostics, body analysis, conformance admission, stores and hierarchy. Runtime needs only some of these; shared backing means retained-byte impact must be measured rather than multiplying snapshot sizes.
- `vm/dispatch_world.rs::with_recaptured_class` (~97) clones the entire class mapping on each recapture, then inserts one Arc row. Repeated publication over many classes can scale poorly; verify install call frequency and retained generations before changing map structure.
- Portable stable identity translation and semantic import remain in runtime paths (opt.runtime.typing-authority/004). Installation should resolve reusable executable products once. Existing registry indexes, metadata profiles and producer fingerprint/validation infrastructure already exist; preserve them.
- Package measurements combine compilation/install/guest phases, so cold load cost and decoded-buffer retention are not established independently.

## Implementation scope

- Inventory actual consumers of snapshot_for_pool/semantic_snapshots; separate executable classifier/hierarchy, callable contracts, generic recipes, proof/witness authority, reflection visibility from debug/editor/source data. Project only where a coherent source-denied authority exists. Do not strip required static programs or reflection metadata.
- Measure decode/validate/import/relocate/install/Universe/module init phases, per-pool retained bytes and duplicate backing allocation. Reuse immutable shared data; release temporary decoded buffers after validated publication where possible.
- Evaluate batched class publication during installation and persistent/shared mapping for subsequent changes. Preserve capture generations, visibility and live method mutation semantics; no publication of partially initialized worlds.
- Move stable reference lookup to installation when sound and retain portable identities for diagnostics/re-export. Validate exact class/variant/callable IDs, deterministic artifacts, compatibility schema and hostile-input resource limits. Correctness of artifact targets belongs to opt.semantic.package-correctness-blockers, not bypassed here.
- Coordinate existing PERF003/ARTF implementation programs and avoid replacing their established canonical-image/profile boundaries.

## Acceptance

- Measure cold install with increasing declaration/class counts; report class map copies/rows recaptured and per-pool retained runtime bytes. Show no repeated unrelated graph construction and no regressions from retained captured worlds.
- Source-denied provider/consumer execution, static and reflection profiles, hostile artifact rejection, canonical serialization and exact relocation all pass.
- Ordinary runtime no longer needs editor-only information where demonstrated unnecessary. Quantify actual retained allocations rather than count Arc references.
- Compare cold/warm build and install separately using opt.runtime.observability-and-performance-qualification; document any remaining snapshot consumers and why their retention is justified.

## Recommended design — executable projection over admitted composition

### Separate four representations

1. Portable artifact: exact stable owner identities, versioned semantic/executable sections, validated by canonical wire and admitted prefix.
2. Compiler authority: original immutable artifact generations, source/query provenance and aggregate seed for analysis.
3. Runtime query authority (opt.runtime.typing-authority): minimal compatible type/value prefix plus exact contracts, hierarchy, dispatch and conformance evidence required for dynamic execution.
4. Executable VM state: relocated nominal/class/method/type/recipe handles, guest objects and captured dispatch worlds.

This separation must preserve stable identities at artifact boundaries and not require full compiler source state at execution. The current ComposedArtifactSemanticBase already owns validated generations and common stores; prefer reuse of their owner-scoped projected products. Do not reconstruct a synthetic source snapshot to fit a runtime API.

### Consumer-driven projection

Build a dependency matrix of all semantic_snapshots/snapshot_for_pool consumers, their exact table reads and required store lineage. For instance callable specialization requires generic owner parameters, hierarchy, exact callable definition/inherent context and signature; conformance requires heads, trait contract, witness plans and derived rules; associated projection requires its reduction authority; behavioral reflection needs viewer visibility and exact signatures. Static initializer/route lowering currently uses generation.snapshot during install_package; preserve this producer-side use while moving runtime query consumers to the new projection. Data/enum structural contracts, static values and reflection products must remain where observable. Only source/docs/presentation/diagnostics/callable-body analysis can be considered for exclusion after proving no consumer needs them.

Prefer a small immutable runtime projection API in telos-semantic, derived from validated ExternalSemanticSessionSeed or source snapshot, owning shared Arc tables rather than copies. Track how much backing is actually retained: dropping one snapshot Arc is not a saving if another Arc holds all same data. Use projection-specific profiles only after existing metadata capability/profile constraints are understood; do not invent a new incompatible artifact format as first step.

### Installation pipeline and lifetime

```text
decode within limits → validate local and authenticated prefix
 → relocate stable IDs / canonical nodes into exact admitted lineage
 → prepare executable indexes, recipe and witness authority
 → stage classes/methods/module roots
 → publish coherent installed prefix and capture world
 → initialize in existing dependency order
```

Ordering is conceptual: actual initializer behavior may require a staged installed prefix earlier than final publication. Audit VM::materialize_program and install_package_executable; preserve all currently observable module init and failure behavior. Do not grant execution access to an admitted but uninstalled package or publish partially linked method rows. Reuse existing owner receipts, project/module identity scope and artifact validation budgets.

Registry register_pool currently builds parameter, declaration, callable, field, canonical digest and stable class indexes, so remove redundant downstream translation only after measuring it. Stable fingerprint equality does not replace owner/structural validation. Avoid whole-world rebuild for one new owner; use incremental indexed publication or persistent aggregate. Validate duplicate-authority rejection before replacing first-wins/last-wins index policies.

### Dispatch-world publication

with_recaptured_class clones the complete class HashMap while rows are Arc-shared. Count calls, rows copied, total map capacity and live generations in Universe and package install. If install performs N recaptures with growing N class map, aggregate copied entries may grow quadratically; this is conditional cost analysis, not measured current complexity. Prefer building a batch of updated rows and publishing one immutable map per coherent boundary where no intermediate capture is observable. If live mutation requires individual publications, evaluate a persistent map or structurally shared index; retain immutable captured rows. Do not mutate shared old world in place or collapse generations across observable captures. Test lookup, class-side/inherited alias/conditional routes, mutation between captures, and captured-old-world execution.

### Acceptance and migration

- Instrument decode/validation/relocation, static/route lowering, registry indexing, world recapture, module initialization, temporary buffers and retained Arc backing independently. Build synthetic package sets with increasing modules/classes, and a fixed workload with unrelated admitted packages.
- Land projection with opt.runtime.typing-authority; migrate consumer-by-consumer, source and portable parity, then release unnecessary snapshot retention after audit. Keep compiler query provenance unchanged.
- Land batch/persistent dispatch publication only after capture semantics test. Demonstrate fewer copied entries and comparable wall time; no false speedup from changing initialization behavior.
- Run hostile artifact, external owner collision, malformed type/recipe and dependency order failure cases. Preserve source-denied inherited generic/reflective and static value execution. Verify source denied after provider compile before consumer compile, then remove consumer source before execution. Compare peak and retained memory after initialization and after guest GC.
- A complete runtime metadata projection is not required if a sound transitional shared view meets initial gates; record residual retention and precise consumers. Future executable slot relocation can be a later stage, not a reason to delay correcting existing authority.


## 2026-12-03 architecture verification

**Verdict: PARTIALLY CONFIRMED.**

Two claims require different evidence levels. Runtime pools still retain `Arc<SemanticSnapshot>`, but an Arc to a broad snapshot is not by itself evidence of proportional duplicate retained bytes or of editor-only data that can safely be dropped. That projection/retention claim still needs consumer and backing-allocation measurement, especially now that `ArtifactReceiverAuthority` deliberately routes owner snapshots across an installed prefix.

The dispatch-world cost is directly source-confirmed. `DispatchWorld::with_recaptured_class` clones the complete `HashMap<ClassId, Arc<ClassDispatchRow>>` on every class recapture and then replaces one row. Row payloads are Arc-shared, but map entries/buckets are copied. Repeated coherent installation recaptures can therefore perform work proportional to the current world size on each publication.

Measure recapture count and copied entries before changing capture semantics. Prefer batched publication during coherent installation if intermediate worlds are unobservable; use persistent mapping only if live per-class publication requires it. Runtime semantic projection should build on the admitted owner-routed authority rather than prematurely dropping snapshots now used for correctness.

See `../audits/2026-12-03-architecture-verification/runtime-architecture.md`.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)

## Related planning proposal

[16-separate-compiler-and-executable-admission.md](../../plans/optimization/compiler/incremental/16-separate-compiler-and-executable-admission.md) is the supporting planning record. Current scope and acceptance are recorded below.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 16 · Compiler versus executable admission

Compute conservative operation demand and identify the first executable-authority consumer. Introduce capability views without changing full loading; split the empty-package compiler-only path only when demand is proven. Keep full validation for run/test and framework/wrapper consumers. An installed compiler companion requires a separate measured selection decision.

**Acceptance**

Compare leaf checks, compiler-only dependencies, full priors, malformed/stale companions and simultaneous errors against the full oracle. Preserve first failure and compiler products. Defer the companion if the cohort is small or other validation work removes the cost.

[Planning record](../../plans/optimization/compiler/incremental/16-separate-compiler-and-executable-admission.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/16-separate-compiler-and-executable-admission.md)

Source entry points to recheck

- [archon/src/toolchain.rs](../../../../archon/src/toolchain.rs)
- [telos-core/src/modules/canonical_artifact.rs](../../../../telos-core/src/modules/canonical_artifact.rs)
- [telos-core/src/modules/package_executable.rs](../../../../telos-core/src/modules/package_executable.rs)

### 17 · Validated Universe table access

Measure demand before changing representation. Prove one immutable derived row family with a validated byte directory, eager complete validation and borrowed lookup. Share decode/validation traversal only where identity allocation remains unchanged. Any new installed format requires a separate measured decision.

**Acceptance**

Compare eager and borrowed paths under reverse enumeration, random lookup, concurrent readers, cancellation, generation replacement, tight budgets and corruption in unused rows. Require identical rejection and identity allocation; measure full command time, first use, RSS and faults. Reject shifted cost without net benefit.

[Planning record](../../plans/optimization/compiler/incremental/17-read-validated-universe-tables-in-place.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/17-read-validated-universe-tables-in-place.md)

Source entry points to recheck

- [telos-core/src/modules/canonical_artifact.rs](../../../../telos-core/src/modules/canonical_artifact.rs)
- [telos-compiler-artifact/src/semantic/world.rs](../../../../telos-compiler-artifact/src/semantic/world.rs)
- [telos-semantic/src/artifact/import.rs](../../../../telos-semantic/src/artifact/import.rs)
- [telos-semantic/src/canonical_image.rs](../../../../telos-semantic/src/canonical_image.rs)
