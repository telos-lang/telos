---
id: LANG014.C1.P2
kind: handoff
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
---

# LANG014.C1.P2 Handoff

## State Anchor

- Worktree: `/Users/altunhasanli/telos-lang/.worktrees/next`
- Branch: `next`
- Completion anchor: `bfe7c2e3e1`
- P2 state: `IN_PROGRESS`, `PARTIAL`, `FOCUSED_TESTED`

The completion changes and records may still be uncommitted. Inspect
`git status --short` before continuing and preserve unrelated work.

## Inherited Architecture

- Exact `Selector` identity governs module behavior, public routes, imports,
  semantic dependencies, lowering, dispatch, reflection, and persistence.
- `ModuleBehaviorSurface` owns the internal selector catalog;
  `LinkedModuleInterface.routes` owns public capability authority.
- Module functions use synthetic `<module-behavior>` `CallableId` owners and a
  hidden canonical `ModuleObject` receiver. Do not expose source `self`.
- Static calls use `ResolvedInvocationSpec` and
  `InvokeResolvedAssociated`. Dynamic sends use the per-module behavior class.
- Projection methods are `MethodKind::ModuleProjection`; static constants stay
  lazy until read.
- Package artifacts use `ModuleWorldV7`; old schemas lift through the V7 reader.
  The canonical Universe artifact keeps its separate schema path.
- Module-behavior callable signatures and type roots are package semantic
  artifact products.
- Bodyless functions are complete only with exact executable authority.

## Takeover Map

- Route authority: `telos-modules/src/interface.rs`
- Package V7 projection/load: `telos-modules/src/compiler_artifact.rs`
- Semantic resolution and incrementality: `telos-semantic/src/checker/context.rs`,
  `telos-semantic/src/db/query.rs`
- Artifact roots/export: `telos-semantic/src/artifact/roots.rs`,
  `telos-semantic/src/artifact/export.rs`
- Lowering/compiler ABI: `telos-core/src/modules/semantic_lowering.rs`,
  `telos-core/src/compiler/lib/expr.rs`, `telos-core/src/compiler/lib/state.rs`
- Runtime holder/dispatch: `telos-core/src/heap/module.rs`,
  `telos-core/src/vm/api.rs`, `telos-core/src/vm/associated.rs`,
  `telos-core/src/vm/dispatch.rs`, `telos-core/src/vm/send.rs`
- Package writer/reader: `telos-core/src/modules/package_artifact.rs`,
  `telos-core/src/modules/telosc_compiler_wire.rs`,
  `telos-core/src/modules/package_documentation.rs`
- LSP completion: `telos-lsp/src/import_completion.rs`
- Durable state: `docs/implementation/LANG014/CHECKPOINT.md`

## Deferred Failures

- Active P11 blocker: `ModuleWorldV7::RouteTargetV1` stores unlinked
  imported-local/re-export/module recipes, while `load_module_world_v7` needs
  canonical `LinkedModuleRouteTarget` values. The loader currently skips these
  variants and fails its route-map parity check. Do not guess targets from names
  or rerun a source linker without an accepted authority model.
- Active P13 blocker: the direct query regression does not prove workspace
  invalidation. `contribution_delta` ignores the separate module-function
  signature/body fingerprint maps. Add no speculative invalidation widening
  until the owning semantic roots are agreed.

- Do not implement, fake, or mark complete
  `export intrinsic unsupported() -> Never` in
  `packages/universe/src/unsupported.telos`.
- `packages/universe/src/message.telos` declares both `native class Message` and
  `intrinsic data Message`; canonical source indexing rejects the latter as the
  runtime-data declaration.
- The semantic artifact export suite has nine existing fixture failures. Package
  identity tests, including the updated module-function export test, stop on a
  canonical Universe generic-kind failure before export assertions.
- The workspace rustfmt gate reports unrelated formatting drift, including
  `archon`. Do not broadly format it as part of LANG014.

## Implementation incident

### Identity

- Program: `LANG014`
- Checkpoint: `LANG014.C1`
- Plan: `LANG014.C1.P2`
- Gates: P11 package artifacts and P13 incrementality
- Branch: `next`
- Current revision anchor: `bfe7c2e3e1`

### Escalation triggers

- Trigger 1: a core plan premise is disproved. Schema 7 stores selector-aware
  unlinked routes but cannot represent every canonical linked route needed for
  source-free load.
- Trigger 2: representation semantics and a compiler/runtime artifact contract
  may need to change.
- Trigger 3: incremental invalidation correctness is nonlocal and uncertain.

### Required invariants

- Package artifacts preserve exact public selector, canonical target identity,
  alias/re-export provenance, and source-free executable authority.
- Artifact load must not reconstruct canonical targets from base names or create
  a second route authority.
- Body-only edits preserve public route products. Selector, export, alias, and
  previously-absent route changes invalidate only the affected consumers.

### Observed code paths

```text
project_package_module_world_v7
  -> project_module_routes
  -> RouteTargetV1::{ImportedLocal, ReExport, Module}
  -> load_module_world_v7
  -> load_module_world_impl
  -> skips those unlinked target variants
  -> linked route parity failure
```

```text
ModuleSemanticStructureShard::module_function_*_fingerprints
  -> contribution_delta
  -> maps are not consumed
  -> workspace reverse-closure roots have no exact module-function route change
```

### Decision requested

1. Should the next artifact schema persist canonical linked route targets beside
   the unlinked route recipes, or should source-free materialization receive a
   different canonical authority that can resolve them without source?
2. Which semantic product owns exact route-change invalidation roots: linked
   interface products, module-function signature products, or a dedicated public
   route catalog/product?

Do not resume either patch until these decisions are recorded in the checkpoint
and the plan is amended.

## First Commands

```sh
cd /Users/altunhasanli/telos-lang/.worktrees/next
git status --short
RUSTFLAGS='' cargo check -j 2 -p telos-ast -p telos-modules -p telos-semantic -p telos-core -p telos-lsp --lib --tests
RUSTFLAGS='' cargo test -j 2 -p telos-core --lib finalized_runtime_read_tests:: -- --nocapture
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib module_functions::tests -- --nocapture
```

Consult on the two active blockers above and amend P2 first. After those patches
and the independent Universe repairs, rerun the semantic artifact export suite
and source-denied package artifact gates. Do not re-audit P0-P10, restore the
export gateway, guess canonical route targets, or migrate the canonical Universe
wire.
