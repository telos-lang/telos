---
ticket_code: T0126
---

# opt.semantic.incremental-lowering-query-graph — Make runtime projection and module lowering incrementally reusable

Priority: **P1**  
State: **CLOSED / STRUCTURAL_VERIFIED (feat/const-data; release qualification pending opt.runtime.observability-and-performance-qualification)**  
Parents: [opt.compile.package-build-scheduling-and-incrementality](../open/opt.compile.package-build-scheduling-and-incrementality.md), [opt.semantic.package-owned-incremental-reconstruction](opt.semantic.package-owned-incremental-reconstruction.md)  
Primary sources: `telos-core/src/modules/compile.rs`, `semantic_lowering.rs`, incremental build paths  
Prerequisites: opt.runtime.allocation-and-memory-observability; preferably opt.semantic.persistent-snapshot-roots.

## Verified source behavior

### Runtime-root collection
`ProgramCompiler::project_analyzed_with_projection` contains multiple loops of the form:

```rust
analyzed.semantic
    .executable_analyses()
    .filter(|(callable, _)| callable.owner.module() == id)
```

for runtime-root/route/type-test/environment extraction.

### Module lowering
Later every runtime module reaches:

```rust
project_module_lowering_with_source(...)
```

### Lowering implementation
`project_module_lowering_with_source` itself scans `snapshot.executable_analyses()` and filters by module while constructing a large `ModuleLoweringSemantics`.

### Build accounting
`BuildStats` already has rebuilt/reused executable-module counts. Universe re-lowering currently records rebuilt count as all linked modules.

Semantic query reuse therefore does not yet imply lowering reuse.

## First target: module-level reuse

Do **not** begin with callable-level lowering fragmentation.

Define:

```text
ModuleLoweringInputFingerprint(ModuleId)
    -> Arc<ModuleLoweringSemantics>
```

A retained compilation session keeps prior module lowering products.

If the exact input fingerprint matches, reuse by Arc identity.

## Fingerprint derivation

Audit every input to `project_module_lowering_with_source`:

- module identity;
- semantic snapshot products actually read;
- project universe/link facts;
- runtime type roots;
- runtime data roots;
- runtime call environment recipes;
- conditional call environment recipes;
- source program where lowering depends on syntax/ranges;
- compile/lowering mode;
- producer/schema/stable-identity context.

Do not hash the whole `SemanticSnapshot` or generation number.

If a snapshot table is accessed globally but only a module slice matters, derive a module-scoped dependency fingerprint.

## Runtime-root product split

Recommended first decomposition:

```text
ModuleRuntimeTypeRoots
ModuleRuntimeDataRoots
ModuleRouteRoots
ModuleEnvironmentRecipes
ModuleLoweringSemantics
ExecutableModule
```

These can initially be fields of one retained `ModuleProjectionProduct` if separate query infrastructure would be overkill.

## Avoid repeated executable-analysis scans

Build/retain a module -> executable analyses index or iterate module analyses once and feed all collectors.

Do not optimize by copying all analyses into another full map each compile. Reuse existing module ownership/shards where possible.

## Reassembly and global metadata

Before cross-module executable reuse, audit whether global metadata pool numbering/indices depend on whole-program traversal order.

If they do, split:

- stable semantic/logical IDs;
- container-local numbering assigned deterministically during final assembly.

A reused module must not embed stale global ordinal assumptions.

## Incremental package path

After retained-session reuse is correct:

1. persist module lowering input fingerprints;
2. validate prior artifact/producer/dependency authority;
3. recover reusable module lowering/executable sections;
4. rebuild changed modules;
5. deterministically reassemble.

This integrates with opt.semantic.package-owned-incremental-reconstruction package-owned semantic reconstruction.

## Tests

- no-op retained compile -> all module lowering reused;
- body edit A -> A only, unrelated B/C reused;
- public signature A -> affected importer modules relower;
- call environment/trait evidence change -> exact owning/consumer module;
- source-only change whose lowering uses ranges -> correct module invalidation;
- producer/lowering mode -> required invalidation;
- global metadata stable under reused/rebuilt mixture;
- cold vs retained executable behavior;
- cross-process prior missing/corrupt -> safe fallback.

## Metrics

- executable analyses visited by module;
- module projection fingerprint requests;
- module lowering recomputed/reused;
- runtime-root/environment products recomputed/reused;
- executable modules rebuilt/reused;
- lowering allocated bytes.

## Closure

A body-local change must not invoke module lowering for unrelated runtime modules, and BuildStats must reflect actual reused executable modules rather than counting the entire program rebuilt.

## Follow-up implementation detail (2026-12-05)

Preserve existing ModuleLoweringCache; S13 decision requires actual lowering counters and parity, not a second cache. See [opt.artifact.executable-cache-decision](../open/opt.artifact.executable-cache-decision.md). Revalidated at `2c6cce5e0994daae51f56980eff5a280ebaa32bf`; this is source/planning reconciliation, not new measured evidence.

## Plan ownership

[Plan](../../plans/optimization/compiler/semantic-compilation/README.md) · [Ticket register](../../plans/optimization/compiler/semantic-compilation/tickets/README.md)
