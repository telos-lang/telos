---
id: LANG014.C1.P2
kind: handoff
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
---

# LANG014.C1.P2 Handoff

## Current continuation: 2026-11-11

Implementation was halted at the user's request. This section supersedes
older status and stop instructions below where they conflict. The active
worktree is `/Users/altunhasanli/telos-lang/.worktrees/next`, branch `next`,
at the handoff commit on top of
`59e9d73dd6631465531fa9ca4a634d60cf8ab345`, which follows baseline
`63b3bb82ffece361e876fd95e715e17118ad0653`. The partial P11/P13 work, P3 design
records, and related source/spec changes have been committed and pushed. Use
`git rev-parse HEAD` as the exact continuation revision and confirm the tree is
clean before editing.

- P11 now has V8 linked-route and selector-syntax persistence. The focused V8
  codec/validation filter passes 9 tests; the source-denied projection filter
  passes 7 tests, including exact/pattern re-exports, aliases, external stable
  targets, and lazy constants. Production package-chain materialization is not
  yet verified. The CLI authority-status test passes (1). Core package-documentation
  and lazy-constant runtime tests stop during canonical Universe construction
  at the known duplicate `Message` declaration before their assertions. These
  results supersede the earlier two projection failures.
- P13 has partial exact route products, dependency mapping, callable deltas,
  and source fingerprint changes. Direct focused tests pass, but actual
  workspace invalidation and semantic artifact closure are unverified. A real
  multi-module revision matrix with f1-f6 scenarios is present in
  `telos-semantic/tests/semantic/incremental/module_functions.rs` but has not
  been compiled or run. Range-only invalidation, route retirement, and
  artifact-query closure remain open.
  See the [P13 handoff](exact-route-incrementality-advanced-agent-handoff.md)
  for the full acceptance matrix.
- The architect prepared [Bottom Intrinsics](../../spec/lang/intrinsics/README.md)
  and the [P3 implementation plan](LANG014.C1.P3-bottom-intrinsics-implementation-plan.md)
  for all three requested forms. Partial semantic/compiler/VM-control
  scaffolding exists in the baseline commit but is unverified; source/native
  producers, complete runtime behavior, and artifact compatibility remain open.
  The contract now fixes terminal `unreachable()` propagation, public
  `VmDriveError::{Guest, Fatal}` results, and ABI V4 with V2/V3 execution rejected.
  The parallel implementation has stopped. No P3 runtime implementation is
  being carried out in this handoff; the next agent should start from the P3
  plan and use an isolated worktree because its completeness and artifact work
  may touch P13-owned semantic files.
  A TDR is not required. P3 must complete before final P2 or P14 certification.
- The P13 query worker also changed `telos-semantic/src/db/{product,fingerprint,query}.rs`:
  `PublicExportFact` now stores the route target without its source range, and a
  regression checks reuse after a range-only change. This does not yet prevent
  `session.rs` from seeding a semantic root on a range-only delta, and internal
  route query inputs still include ranges.
- The P13 workspace review found that safe route retention must account for
  published callable-analysis dependencies (including negative lookups and
  synthetic `<main>` analyses) and current direct query dependents. Its review
  suggests adding a consumer-removal/churn case to prove bounded pruning; this
  is a finding to validate, not an adopted design ruling.
- The committed work also changes `packages/universe/src/operators.telos` to
  define generic direct and reflected operator traits. This surface has not
  been verified in the current checkpoint and must not be treated as proof of
  bilateral runtime behavior.
- Typed multi-arm route sets are not implemented for module functions or
  ordinary methods. Existing module Method-selector routes are different from
  that future proposed feature.
- Verification evidence and inherited Universe failures are in
  [CHECKPOINT.md](CHECKPOINT.md). The current state is `IN_PROGRESS / PARTIAL /
  UNVERIFIED`; do not infer completion from the earlier focused passes.

## State Anchor

- Worktree: `/Users/altunhasanli/telos-lang/.worktrees/next`
- Branch: `next`
- Handoff commit: current `HEAD`, on top of
  `59e9d73dd6631465531fa9ca4a634d60cf8ab345`
- P2 state: `IN_PROGRESS`, `PARTIAL`, `UNVERIFIED`

The current snapshot is committed and pushed. Inspect `git status --short` and
confirm a clean tree before continuing; do not reset or clean if new work has
appeared.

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
- Package artifacts use V8 for final linked-route authority and selector-aware
  import syntax; V2-V7 remain readable under their historical capabilities.
  The canonical Universe artifact keeps its separate schema path.
- Module-behavior callable signatures and type roots are package semantic
  artifact products.
- Bodyless functions are complete only with exact executable authority.

## Takeover Map

- Route authority: `telos-modules/src/interface.rs`
- Package V8 projection/load: `telos-modules/src/compiler_artifact.rs`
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

- The original P11 V7 authority blocker is superseded by V8 linked-target and
  selector-syntax persistence. Codec and module-layer source-denied tests pass;
  production package-chain execution remains unverified because canonical
  Universe construction stops at the known duplicate `Message` declaration.
- P13 workspace invalidation remains open. The direct product test is not
  workspace evidence; see the active query/session ownership and exact required
  revision matrix in the
  [P13 handoff](exact-route-incrementality-advanced-agent-handoff.md).
- The parallel P3 implementation has stopped. No agent is currently editing
  the shared `next` worktree. P3 can proceed in parallel in a separate
  worktree, but coordinate changes to semantic completeness, session scheduling,
  and artifact query policy before integration.
- P3 has partial semantic/compiler/VM-control scaffolding, but the control
  contract and runtime/native/artifact behavior are not yet fully reviewed or
  verified. Do not claim P3 or Universe certification.
- `packages/universe/src/message.telos` declares both `native class Message` and
  `intrinsic data Message`; canonical source indexing rejects the latter as the
  runtime-data declaration.
- The semantic artifact export suite has nine existing fixture failures. Package
  identity tests, including the updated module-function export test, stop on a
  canonical Universe generic-kind failure before export assertions.
- The workspace rustfmt gate reports unrelated formatting drift, including
  `archon`. Do not broadly format it as part of LANG014.

## Historical implementation incident at the 2026-11-10 halt

The following incident records the evidence before the accepted V8 and P13
amendments. The current decisions and progress are in `CHECKPOINT.md` above.

### Identity

- Program: `LANG014`
- Checkpoint: `LANG014.C1`
- Plan: `LANG014.C1.P2`
- Gates: P11 package artifacts and P13 incrementality
- Branch: `next`
- Revision anchor at that halt: `6b178fb59ac0cca983bbc07f44c76ac8ab94ef3d`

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
