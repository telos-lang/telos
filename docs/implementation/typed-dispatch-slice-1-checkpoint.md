# CHECKPOINT: Typed dispatch slice 1

Date: 2026-11-11. Worktree `next`, uncommitted.
Spec: `docs/buildwork/arch/typed-dispatch/`. Audits: `docs/buildwork/reports/typed-dispatch-{1..4}.md`.

## What exists

- **Identity.** `CallableId` is the source-callable identity (`local: CallableLocalId`, `PRIMARY = 0`). `DispatchEntryId { owner, selector, side }` names the entry. Local ordinal is source order among same-entry members. Non-primary locals are wire-encoded as a `\u{1f}<n>` selector suffix; the primary form is unchanged.
- **Formation.** `telos-semantic/src/routes.rs::form_declared_route_set` certifies a multi-arm entry (eligibility, uniform finality, declared results, rest/label layout, duplicates, meet-arm coherence, result monotonicity, testable discriminating slots) and orders arms canonically. Diagnostics: `route.*` codes.
- **Surface.** A multi-arm entry publishes one row whose parameters and result are the per-slot union projection, with `CallableSignature.route` set. Module-function routes live in `SemanticSnapshot.module_routes`.
- **Application.** `checker/call.rs::apply_route_call` selects a static arm or builds a residual union signature.
- **Runtime.** Opcodes `RouteArm` and `RouteArmSlot`. One dictionary row per selector holds a `RouteHead`; the send funnel selects the first admitting arm in canonical order, which equals the least admitting arm under coherence.
- **Module functions.** Arms compile from their own bodies (matched by source-ordinal callable id), get arm state at compile time, install through `install_route_arm`, and receive predicates through deferred `RouteArmSlot` emission. Resolved module-function invocations enter through the entry head.
- **Incrementality.** A caller of a module-function route depends on the absent next arm (`CallableSignature(local = n)`), so adding an arm invalidates it (TD-QUERY-NEGATIVE).

## Verification state

- `cargo check --workspace --tests -j 2`: no typed-dispatch errors.
- Remaining check errors belong to other in-flight work: `telos-core` tests `package_info.rs:138`, `parity.rs:356`, `invariants.rs:153`; `telos-semantic` lib tests (`ModuleRouteResolution` import in `checker/context.rs`, `LinkedProgram: TypeResolver` in `db/query.rs`).
- **Not run:** any test, any end-to-end program. Universe source bootstrap currently fails in semantic checking (`TestOf` unresolved in `universe/any`, bodyless enum-root natives in `universe/bool`), so no Telos program runs in this worktree.
- **No tests written** for formation, application or runtime selection.

## Open deviations

- Generic multi-arm routes are rejected (TD-BINDER, TD-G-INFER).
- A subclass entry fully overrides an inherited entry (TD-INHERIT-SHADOW/COEXIST).
- No trait/protocol requirement routes, conformance arms or impl-member arms.
- Runtime selection is a linear scan: no `DispatchWorld`, caches, planner DAG or exact-arm direct invoke.
- Class-route callers have no negative arm-set dependency beyond the entry's surface row.
- Artifacts: no `StableSourceCallableRef`, no V16 route records. Source-free import leaves `module_routes` empty, and module-function arm state is set at compile time, so it is not replayed from an executable.
- Reflection per arm (`Method`, `MethodFamily`) is not done.
- Rest-family validation is skipped for arms.
- Core member ordinals are computed after attribute expansion; semantic ordinals come from source members.
- The telos-core compiler has no verified duplicate-selector bypass for module-function arms.
