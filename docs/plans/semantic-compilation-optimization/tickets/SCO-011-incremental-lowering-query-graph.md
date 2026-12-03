# SCO-011 — Make executable lowering dependency-local and incrementally reusable

Priority: **P1**  
State: **OPEN / source-confirmed**  
Parents: OPT-016, OPT-024; coordinated with OPT-005  
Primary sources: `telos-core/src/modules/compile.rs`, `telos-core/src/modules/semantic_lowering.rs`, package/Universe incremental build code  
Depends on: SCO-014 and preferably SCO-010.

## Problem

Semantic analysis can already reuse fine-grained products, but executable projection is substantially coarser. `ProgramCompiler::project_analyzed_with_projection` re-walks executable semantic analyses to construct runtime type roots, data/route roots, call environments, trait environments, conformance slots and forward recipes. It then invokes `project_module_lowering_with_source` for every runtime module.

As a result, a one-callable semantic delta can still trigger broad runtime reprojection.

The package build engine recognizes `Unchanged`, `Reassembled`, `Relowered`, `Incremental`, and cold modes, but changed-source semantic incrementality does not yet imply changed-module-only lowering.

## Goal

Make lowering products obey the same principle as semantic products:

> a product is recomputed only when one of the semantic/linking/runtime-authority fingerprints it actually observed changes.

## Proposed product decomposition

Start with module-level products, then split hot subproducts only if measurement justifies it.

### Required minimum

```text
ModuleRuntimeRoots(ModuleId)
ModuleCallEnvironments(ModuleId)
ModuleTraitEnvironments(ModuleId)
ModuleLowering(ModuleId)
ExecutableModule(ModuleId)
```

### Optional finer products

```text
CallableRuntimeRoots(CallableId)
CallEnvironment(CallSiteId, CallableId)
CallableLowering(CallableId)
AttributeForwardRecipes(Callable/Publication)
```

Do not explode the graph into millions of tiny products without measuring metadata overhead.

## Fingerprint design

A `ModuleLowering` fingerprint must include only semantically relevant inputs, which may include:

- linked module/interface fingerprint;
- compile mode;
- exact executable callable analyses owned by the module;
- runtime root products;
- call/conditional-call environment recipes;
- runtime trait environments;
- attribute/forward publication products;
- type-store stable/canonical identities referenced by those products;
- stable identity/publishing context needed for metadata/export;
- lowering producer fingerprint/schema.

It must **not** depend on the whole semantic snapshot generation number if all observed products are otherwise unchanged.

## Product location

Two implementation directions are acceptable:

1. add lowering products to a compiler-owned incremental database adjacent to semantic DB; or
2. extend semantic/compiler product infrastructure with lowering query kinds while keeping ownership clear.

Do not put VM/runtime mutable state into `SemanticDb`. Lowering belongs to compiler executable projection, but it should consume semantic product fingerprints.

## First implementation slice: module lowering cache

Before introducing fine-grained callable lowering:

1. compute a stable `ModuleLoweringInputFingerprint`;
2. retain/recover prior `Arc<ModuleLoweringSemantics>` for the module in a retained compilation session;
3. if fingerprint unchanged, reuse by pointer identity;
4. otherwise reproject that module only.

This alone should make a body edit in module A avoid lowering unrelated module B.

## Package cross-process slice

After retained-session module reuse works, persist sufficient executable module/lowering products in the package artifact or incremental sidecar:

- validate producer/schema/source/dependency authority;
- map stable module identities to prior executable products;
- reuse only modules whose complete lowering input fingerprint matches;
- rebuild changed modules;
- deterministically reassemble artifact.

Coordinate with OPT-024 package-owned semantic reconstruction.

## Runtime-root extraction

Current code repeatedly scans `snapshot.executable_analyses()` filtered by module in several loops. Consolidate runtime-root extraction so each module's analyses are traversed once per recomputation. If separate semantic concepts need different collectors, share one module-owned iteration rather than repeatedly filtering the whole executable-analysis map.

## Determinism

- product reuse must not alter stable root key ordering;
- reused/rebuilt module mix must serialize identically to a cold build for semantically identical final inputs;
- module build order must not affect stable identity or metadata pool assignment;
- if global metadata pool numbering currently depends on whole-program traversal, split stable logical identity from container-local numbering before reusing modules.

## Tests

Retained session:
- no change -> zero module lowering recomputation;
- body edit in A -> A relowered, unrelated B reused;
- edit changes call environment only -> owning module relowered;
- public signature affects importer B -> exact affected modules relowered;
- compile mode change -> all products whose semantics differ invalidated;
- attribute/trait evidence change -> exact lowering consumers invalidated.

Cross-process:
- cold build vs incremental changed-body artifact semantic/byte equivalence where deterministic;
- producer fingerprint change -> safe relower/cold path;
- dependency interface change -> exact module invalidation;
- corrupted/missing prior lowering product -> explicit fallback, no partial reuse.

## Counters

- module lowering requests/recomputed/reused;
- executable modules rebuilt/reused;
- runtime analyses visited per module;
- runtime root products recomputed/reused;
- call environment products recomputed/reused;
- lowering bytes allocated/serialized.

## Acceptance

- local body edit no longer relowers every runtime module;
- no-op retained compile reuses all module lowering products;
- affected-module count matches semantic dependency closure;
- cold and incremental executable behavior/artifact semantics agree;
- deterministic output preserved;
- package BuildStats reports meaningful rebuilt/reused executable counts rather than treating all modules as rebuilt after an incremental semantic update.

## Non-goals

- parallel module lowering (SCO-015);
- changing runtime semantics;
- bypassing semantic correctness checks;
- broad artifact-container redesign unless required for reusable module sections.
