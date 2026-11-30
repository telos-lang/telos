# Advanced-agent task: exact module-route incrementality

## Objective and boundary

Complete and verify `LANG014.C1.P2` P13: workspace-level incremental authority
for module functions, internal behavior routes, and exact public routes. This is
a semantic database and workspace scheduling task. It can proceed in parallel
with P11 package-artifact materialization and the separate architect-led design
of `unsupported()`, `unreachable()`, and `unimplemented()`.

Here, a module route may have a Method selector such as `parse(_)`. This task
does not implement the separate typed, multi-arm route-set proposal for ordinary
class or instance methods in `docs/work/history/buildwork/ratified/route-sets.md`.

Work in `/Users/altunhasanli/telos-lang/.worktrees/next`, branch `next`, at the
current handoff `HEAD` on top of
`59e9d73dd6631465531fa9ca4a634d60cf8ab345`, which follows baseline
`63b3bb82ffece361e876fd95e715e17118ad0653`. The snapshot is committed and
pushed; confirm `git status --short` is clean before editing. Do not reset,
clean, broadly format, or touch P11's artifact wire/projector/loader changes.
Coordinate before editing a shared file. The existing P13 edits are a partial
implementation to evaluate, not an established or certified architecture.

Start with the P13 amendment in `CHECKPOINT.md` and
`LANG014.C1.P2-luna-patch-grade-module-functions-completion-plan.md`, then
sections 11–24, 46, 48, and 50–53 of the user's supplied analysis:
`/Users/altunhasanli/.codex/attachments/0f71837d-9b00-48df-82c4-88ccd70778c1/Pasted text.txt`.
Do not preload unrelated skills or redo completed module-function work.

## Required behavior

- `ModuleBehaviorSurface` remains the authority for internal exact routes.
  Publish and replay exact `(ModuleId, Selector)` route facts, including a
  cacheable absent fact; catalog queries represent actual family/enumeration
  observations.
- `LinkedModuleInterface.routes` remains the authority for external
  authorization. Exact `PublicExport` products must react to addition,
  removal, alias retargeting, and access changes, without depending on every
  unrelated route in the aggregate interface.
- An export-only edit must not change the internal route identity. Body-only
  edits must use the ordinary `CallableBody` lane and leave unchanged public
  routes reusable. Signature edits, selector changes, collisions, removals,
  and previously absent lookups must invalidate the exact affected consumers.
- Module functions use the existing synthetic `<module-behavior>` owner and
  ordinary callable products. Deletion must retire the appropriate products
  without deleting unchanged synthetic-owner callables. Incremental results
  must agree with cold analysis, including source and diagnostic provenance.
- Do not solve precise invalidation by a broad `LinkedInterface` dependency,
  module-wide forcing, or a second independent route authority. Keep internal
  behavior, callable semantics, and public authorization distinct.

## Existing partial work

- `telos-semantic/src/db/key.rs`, `product.rs`, `fingerprint.rs`, and `query.rs`
  contain new exact route/catalog keys, typed products, fingerprints, and query
  functions. `ensure_formal_semantic_dependency_current` now replays these via
  `FormalQueryInputs.module_behaviors`; a source-derived fallback is present.
  Review its authority, cache-currentness, source-free behavior, allocation,
  and stale-provenance implications before relying on it.
- `PublicExportFact` now stores only the linked authorization target, and its
  input/product identity ignores source spans. A regression changes a route
  body span and asserts product reuse. Linked interfaces and V8 route rows keep
  their current source ranges.
- `telos-semantic/src/session.rs::contribution_delta` now includes separate
  module-function signature/body fingerprints in ordinary callable deltas;
  route-target and provenance deltas seed exact query roots. The synthetic
  owner is handled specially in `removed_callable_bodies`. Validate the full
  scheduling, retirement, rollback, and dependency-replay paths, rather than
  assuming this patch is correct. A preliminary review found that whole-module
  removal invalidates behavior query roots without retiring their last-known-good
  products; determine whether their retention is safe and bounded.
- Session delta comparison still uses full linked-route equality when seeding
  public-route provenance roots. A range-only change can therefore invalidate
  a public route whose `(public_selector, target)` did not change. Preserve fresh
  spans in linked interfaces and V8 projections while basing semantic
  invalidation on semantic route identity.
- `ModuleBehaviorRoute` input fingerprints still include route source ranges;
  a span-only source edit can recompute the query even if its product
  fingerprint is unchanged. Decide whether ranges belong in query identity.
  Safe route retention may need both published callable-analysis dependencies
  (including negative lookups and synthetic `<main>` analyses) and current
  direct query dependents such as attribute-argument queries.
- `telos-semantic/src/checker/expression.rs` records exact negative lookups at
  several module call/access sites; `checker/context.rs` contains a focused
  missing Method/Getter dependency regression. Check family lookups, imports,
  shadowing, and all remaining consumers for missing or overly broad edges.
- P11 now stores selector syntax in the V8 sidecar and hashes it in the
  schema-specific `interface_fingerprint_v8` domain; source-input fingerprints
  include selector syntax under their versioned source-input domain. This
  addresses the earlier selector-only fingerprint concern. Preserve V2-V7
  fingerprint meanings and avoid duplicating selector authority.
- `telos-semantic/src/semantic_shard.rs` now strips expression bodies from
  module-function signature and structural fingerprints; focused source and
  delta tests were added. The physical module-function fingerprint maps are
  still separate and normalized at the session boundary.
- Query-kind inventory and artifact policy changes span
  `telos-semantic/src/artifact/{manifest,projection,query,query_import,query_policy}.rs`,
  `canonical_image.rs`, and `telos-compiler-artifact/src/{query,error}.rs`.
  Two portable kind numbers were appended but marked unsupported/session-only.
  **Open concern:** `artifact/export.rs::query_root_dependency_closure_failure`
  rejects dependencies without a portable owner or reusable persistence
  policy; required roots include callable signatures. Determine whether the new
  dependencies can block required canonical/package semantic exports, and
  design a sound persisted dependency-evidence path if needed. Do not assume
  the current unsupported classification satisfies source-free requirements.
- The query review found no expected behavior-route dependency from the required
  `DeclarationShell`, `CallableSignature`, or `DeclarationSurface` roots; those
  products derive from declaration and signature inputs, while route
  dependencies arise from expression analysis. A body-route regression confirms
  that its edge does not enter a required signature root. Treat this as a focused
  finding, not proof of complete artifact closure; verify against the current
  export policy.
- `telos-semantic/tests/semantic/incremental/module_functions.rs` now exists
  with f1-f6 multi-module revision scenarios for missing-to-present routes,
  body/signature changes, export-only deltas, selector rename/removal/collision/
  re-addition, alias retargeting, and whole-module removal/re-addition. It has
  not been compiled or run. Review whether f4 actually proves retirement after
  consumers stop observing a selector; current review says it re-queries the
  removed selector and therefore does not prove pruning. Add a churn case that
  keeps an unrelated absent lookup active while checking bounded retirement.

## Verification already observed

- `RUSTFLAGS='' cargo check -j 2 -p telos-core -p telos-cli --lib --tests`:
  PASS on the then-current worktree, with warnings. It compiled dependencies
  including the semantic library; it did not exercise P13 behavior.
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib module_behavior_route_products_track_present_and_absent_selectors -- --nocapture`:
  PASS, one direct-product test. This is not workspace invalidation evidence.
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib module_function -- --nocapture`:
  15 passed, one failed before its assertion because canonical Universe generic
  parameter `A` had `InvalidKindSyntax` during bootstrap. The same failure was
  recorded in the incoming LANG014 checkpoint; do not classify this result as
  a P13 pass.
- `RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib exact_module_fact_tests -- --nocapture`:
  eight passed, one failed while initializing canonical Universe because of the
  previously recorded duplicate `Message` selector. The failing test did not
  reach its route assertions.
- No workspace P13 acceptance test, semantic artifact closure test, or
  checkpoint certification has passed. Rerun focused checks after subsequent
  changes; a pass on this intermediate tree does not certify later edits.

## Deliverables and acceptance

1. Trace exact dependencies from checker lookup through query replay, session
   delta roots, reverse closure, and snapshot publication. Resolve any stale or
   missing source-free authority at its owning layer.
2. Add real workspace revision tests with a provider and distinct consumers.
   Assert exact query keys and consumer recomputation/reuse for body-only,
   signature, selector rename/remove, export-only, alias-retarget, missing to
   present, and unrelated-selector edits. Cover negative lookups, function
   removal/re-addition, collisions, and cold/incremental equivalence.
3. Prove that required semantic query exports and artifact-backed consumers
   remain valid when they depend on the new route facts. Coordinate any shared
   artifact interfaces with P11 ownership; do not alter the V8 route wire as a
   workaround for semantic query persistence.
4. Run the smallest discriminating checks first, then the specifically required
   P13 workspace and artifact gates. Record actual results, failures and
   classification in `CHECKPOINT.md`; update the existing plan handoff and
   walkthrough when appropriate. Do not mark P13 or LANG014 complete from
   direct product tests alone.

The architect handoff for the three bottom intrinsics is
`docs/implementation/LANG014/bottom-intrinsics-architect-handoff.md`. Its
design is outside this task and no TDR is required for that handoff.
