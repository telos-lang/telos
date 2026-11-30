# CHECKPOINT: Typed dispatch slice 1

Date: 2026-11-11. Worktree `next`, uncommitted.
Spec: `docs/work/history/buildwork/arch/typed-dispatch/`. Audits: `docs/work/history/buildwork/reports/typed-dispatch-{1..4}.md`.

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

## Route-miss continuation (2026-11-12)

Status: IN_PROGRESS. Completion: PARTIAL. Verification: UNVERIFIED for the
full route-miss boundary.

The route selector now returns the first empty frontier and its previously
viable arm ranks. Bare `Never` is rejected for a discriminating slot; nominal
predicates carry at least one class in both semantic and runtime state.

The architectural decision for expected types is a canonical union operation
owned by the reified-type/typing layer. Route code passes slot-domain descriptor
references and the frontier's arm membership to that operation; it does not
carry subtype relations or canonicalize unions itself. Existing runtime
subtyping covers only equality and nominal ancestry, so union canonicalization
must fail closed where it cannot establish the result. A missing descriptor
must reject formation. No route-formation limit is added for this.

Superseded: an earlier design carried `RouteExpectedAtom.subtype_of` relations
and performed pairwise subsumption in the VM. That code and its certified-union
unit test are still in the tree and must be replaced, not extended.

`runtime_type_of_value` retains exact sum/data specializations but ordinary
instances retain only a class. Generic-instance reification remains required
later work; the current slice must not claim that this case is exact.

Focused tests passed for the bare-`Never` predicate, VM frontier and candidate
continuation, certified union composition, and rejection of both portable route
opcodes. Five focused semantic route tests pass, including source-level `Never`
and `Never | Foo` cases. The union fixture checks its own source module; the
shared Universe currently reports unrelated native-signature mismatches for
`Float` and `Number` operators.

Ordinary route misses now construct a `TypeError` data value using the projected
frontier product. Direct catching and payloads remain unverified until Universe
links. Shared non-discriminating slot enforcement is also unproved: source
activation currently enters the selected closure without a visible parameter
check. A source regression is present for the P13 boundary slice.

Portable validation rejects route opcodes until P18 provides the metadata schema
and round trip. Exact generic-instance actual descriptors and catching data
errors through the existing class-rooted `Error` remain separate prerequisites.
No broader verification has run.

## Native typed-arm dependency

Canonical native source and primitive indexes key members by owner, side and
selector, and reject duplicate source anchors. The source callable signatures
for typed arms have distinct local identities. Native installation currently
places one method at the selector and does not build a route head for the
source arms. The shared Universe therefore reports native-signature mismatch
for the new Number overloads and `Float.**(Int)`.

The adopted native binding product keys each arm by exact source-callable
identity and carries a trusted implementation binding plus its exact signature,
result and effect contract. Multiple arms may share a primitive function after
their contracts are certified. Installation associates each callable with its
certified rank in one route head. It must not copy broad native signatures or
receiver-flow facts onto narrower arms.

The first target is the Number Int/Float arithmetic arms and Float `**(Int)`;
the latter may use `number_pow` after its receiver and result contract are
checked. Native module-function ABI and duplicate numeric kernels remain out of
this slice. This decision is not yet implemented or verified.
