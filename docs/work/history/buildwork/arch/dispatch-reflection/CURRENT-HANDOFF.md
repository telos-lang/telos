# Universe migration and typed dispatch — current handoff

**Date:** 2026-11-13
**Branch:** `next`
**Base migration commit:** `7763a9f84ad3a8deecb00ab8b47c69d3420041b6` (`feat(next): continue universe and typed dispatch migration`), pushed to `origin/next`. This handoff is delivered with the follow-up module import retarget described below.
**State:** implementation remains in progress; focused Rust compilation passes; Universe source bootstrap and runtime behavior are not verified.

Read this handoff before continuing. The packet’s [`CURRENT-SOURCE-MAP.md`](CURRENT-SOURCE-MAP.md) and [`IMPLEMENTATION-STATUS.md`](IMPLEMENTATION-STATUS.md) describe the audit at `1be852326`, before the migration snapshot above. They are historical for this boundary and must not be used as the current source inventory. The old `UNIV003` reflection migration plan is anchored to `main` at an October revision; treat its source paths and assumptions as historical unless they agree with the live `next` tree. The dispatch/reflection packet in this directory is **proposed**; use the accepted specification owners linked below for language semantics.

## Work included in the source boundary

### Universe source organization and declaration migration

- Reflection source moved under `packages/universe/src/reflect/`; the former `reflection/` and `reflection/typing/` trees were removed. The reflection declarations now include a source-owned `intrinsic data TypeDescriptor` in `reflect/type_descriptor.telos`, route descriptors/views, and `DynamicRoute` / `MethodTable` declarations.
- `Message<A, R>` is source-owned intrinsic data in `packages/universe/src/message.telos`. The `RuntimeMessage` class was removed from core bootstrap, invariants, primitive metadata, and native Universe metadata. `UniverseKey::Message` identifies the source-owned data and has no primordial class slot.
- `Ellipsis` is now data. `sealed` and `abstract` are handled as declaration keywords; the legacy attributes were retired. User-directed removals were preserved: `Object.class=(_)`, the `Class` `+` operator, and isolated export statements were not restored.
- Number/operator declarations were consolidated under `operators.telos`; `numbers/capabilities.telos` was deleted, and numeric modules now use the canonical operator exports. The old Float/Complex math kernel source modules were removed in favor of module-owned math sources. Old `toDegrees` / `toRadians` names are absent; the public functions are `degrees` / `radians`.
- The commit also carries native module-function registration changes and updates to parser/compiler/runtime paths for keyword modifiers, data declarations, inline exports, numeric operations, and the Message migration. Preserve all of this work while continuing.

### Caller-typed DNU path

- `telos-semantic/src/caller_contract.rs` and checker staging publish an optional `CallerSendContract` describing `Message<A, R>` for an unbound send. Lowering projects it into a data-construction spec; `Chunk.send_site_contracts` associates that spec with the `Invoke` bytecode position.
- `VM::reify_message` uses a site contract when available. If `Message` is not registered yet, kernel-only execution still reports the default `MessageNotUnderstood` with a nil reified-message field.
- `telos-core/src/primitive/message.rs` currently implements only `assigned` and `sendTo(_)`. `Self.of`, `argumentTypes`, `expects`, and `decode` are declared in the Universe but do not yet have their runtime implementations. `sendTo(_)` also lacks the required result check against reified `R` (DSP-RESULT-EXPECTS).
- Send-site contracts are not portable yet: `telos-core/src/artifact/project.rs` explicitly drops `send_site_contracts`. Do not assume artifact round-trips preserve caller contracts.
- DNU fixtures now use the new Message accessors; `dispatch_dnu_proxy_forwards.telos` forwards through `Message.sendTo(_)`. The `caller_contract` test-initializer changes were included in the source boundary. A subagent compile-checked the semantic test target, but no fixtures or tests were executed; recheck these after the source bootstrap becomes available.
- The temporary loaded-publication allocation-census module in `telos-core/src/modules/canonical_artifact.rs` was adapted to the current nested module-world DTO. Its core test target was compile-checked, not executed.

### Route dispatch state

- `VM::select_route_arm` now exposes structured `RouteSelection` / `NoAdmittingArm` information, and ordinary route misses can pass contracts from their source bytecode sites.
- The canonical arm-selection core now lives in `telos-semantic/src/route_kernel.rs`; VM dispatch and route reflection both call `select_least_arm` for ordered arm choice and miss-frontier reporting. Static semantic `routes::apply_route` remains a separate implementation, so full semantic/runtime convergence is not complete. The larger `CallKey`, route-arm evidence, interception runtime, frozen route reflection, and portable route-artifact work remains open and is owned by the external advanced implementer where previously assigned.
- Contract forwarding has been wired at the visible `SuperSend` and pack-send miss branches in `telos-core/src/vm/dispatch.rs`. Audit every other miss path before claiming coverage. In particular, `dispatch_selector_window_as` delegates with `None`; its site-aware sibling accepts a contract. Preserve and pass a source-site contract wherever that call has one.

## Immediate source blocker

The missing `ExportTable` source surface is now present in `packages/universe/src/reflect/export_table.telos` and exposed from `reflect/.telos`; `packages/universe/src/module.telos` imports it from `.reflect.export_table`. This closes the absent-source blocker at the tree level only. Universe source compilation/bootstrap and runtime behavior remain unverified. `packages/universe/docs/module-map.md` still records pre-migration `.reflection.*` paths and the retained declaration totals (`512` type-like declarations, `111` values), so the inventory remains stale. The dependency graph and map are documentation inventories, not compiler evidence.

## Ownership and coordination

An external advanced implementer was assigned the complex work around typed `Message<A, R>` dispatch/interception, making reflected types operational, and remaining Rust fixes for primitives, objects/object model, and `telos-semantic`. Do not duplicate that implementation. Coordinate before editing overlapping Rust files, especially `telos-core/src/vm/dispatch.rs`, `telos-core/src/native/source.rs`, `telos-core/src/primitive/message.rs`, and `telos-core/src/primitive/typing.rs`.

The earlier in-chat ownership remains the mechanical Universe/source-organization closure: fix paths and exports using the current source and accepted specs, complete the remaining Universe migration, telosdoc coverage, and formatting, and keep documentation inventories aligned. The callable reflection and closed-by-default class-policy slices recorded below are additional scoped work. User direction is to proceed with static reasoning and focused compiler-driven checks while Universe bootstrap is unavailable. Do not claim the Universe compiles or bootstraps based on Rust crate checks.

### Callable reflection schema amendment

- TDR-0109 is accepted and amends `docs/spec/lang/reflection/runtime-typing.md`: the source-owned `CallableSignature` contains generic binders, ordered `ParameterDescriptor` values, a result descriptor, and declared constness. Exact selector identity remains on route or method-handle metadata; the retired selector-bearing `CallableDeclarationSignature`/`CallableParameter` products are not a parallel runtime signature authority.
- `packages/universe/src/reflect/signature.telos` now owns only `FieldSignature`, and the reflection module exports `CallableSignature` from `type_descriptor.telos`. The stale root `CallableParameter` re-export has been removed from `packages/universe/src/.telos` and the matching source inventory row in `packages/universe/docs/module-map.md`.
- Runtime reification remains unimplemented and is paused at an architecture gate. The live `CallableSemanticRecord` omits declared constness and rest contracts, while `RestModeRef` collapses labeled and complete rest; method runtime signatures also lack these canonical facts. The source `TypeDescriptor` is not yet operational, and legacy `TypingPayload::Descriptor` values cannot stand in for source data. An adviser is deciding whether an existing canonical product already supplies the missing facts or whether the metadata/artifact transport must be widened before reification resumes.
- Once that gate is resolved, one projection must serve both method and route reflection and preserve parameter order, labels, assigned values, rest modes/contracts, generic binder identity/kind/variance/bounds, result, and constness. Do not synthesize `Any`/`Dynamic` or reconstruct these facts from selector text.
- No Cargo compilation or runtime tests have been run after this schema amendment. Focused guest-language proof is still required, including method and route products, rest/assigned parameters, generic alpha-renaming and bounds, constness agreement, and rooting/collection behavior.

### Closed-by-default class policy

- Active parallel implementation adds a separate subclassability axis: classes are closed by default; `base class` allows subclassing; `sealed base class` restricts subclassing to the existing same-module scope; `abstract` controls instantiability independently.
- Semantic hierarchy facts remain canonical and must be carried into class metadata/executable recipes and checked before materialization. `TDR-0053` continues to mean no class reopening. The bootstrap `Any.class -> Class` edge means `Class` must be marked base unless the policy lane establishes accepted evidence for an exemption.
- The source lane has marked the nine runtime bootstrap roots `base`; a wider Universe census found existing subclasses of `Error`, `ArgumentError`, `Resource`, `Module`, `Clock`, and `WallClock`, so those parents also need explicit base declarations. Active package/example/fixture edges are being audited for source migration.
- `telos-core/src/compiler/lib/class_decl.rs` currently constructs a `ClassLayout` without projecting `class_def.is_base`; the source lane is correcting this mechanical gap. Cargo remains deferred until the policy paths integrate coherently.
- A read-only V5 transport audit found that primordial materialization skips recipe-policy comparison/application, and executable validation permits missing semantic policy rows. Abstractness is in `ClassLayout` but not in the hierarchy policy; canonical authority and validation behavior are under architecture consultation. Do not patch these boundaries until the consultation is recorded.

## Current verification evidence

- **PASS:** `RUSTFLAGS='' cargo check -j 2 -p telos-semantic -p telos-native-surface -p telos-modules -p telos-core` at `7763a9f84`. It completed with existing compiler warnings and no errors.
- **PASS:** `RUSTFLAGS='' cargo check -j 2 -p telos-core --test core` after the allocation-census DTO adjustment. It compiled the test target with warnings and did not run tests.
- **PASS (compile only):** a subagent reported `RUSTFLAGS='' cargo check -j 2 -p telos-semantic --test semantic`. This compiled the integration-test target; it did not run tests.
- **PASS:** `git diff --cached --check` was clean for the migration snapshot before it was committed. No tests were run for this snapshot, and no Universe bootstrap/source compilation was performed.
- **PASS (scoped diff checks):** whitespace checks were clean for the TDR-0109 source/spec edits and the nine Universe `base` declarations. These checks cover only those files.
- **NOT RUN:** no Cargo compilation, tests, or Universe bootstrap has been run after the callable-signature and class-policy changes now present in the worktree. The route-arm reflection test still has no passing result on this integrated state.

## Current specification owners

Use these accepted owners for semantics; the proposal packet here is sequencing/design support, not an adopted replacement:

- [`docs/work/history/buildwork/ratified/typed-dispatch.md`](../../ratified/typed-dispatch.md) — typed sends and caller contracts.
- [`docs/work/history/buildwork/ratified/route-sets.md`](../../ratified/route-sets.md) — route-set formation and selection.
- [`docs/spec/lang/reflection/runtime-typing.md`](../../../../../spec/lang/reflection/runtime-typing.md) and [`docs/spec/lang/reflection/runtime-typing.md`](../../../specs/typing/runtime-reflection.md) — type reification and runtime reflection.
- [`docs/spec/lang/reflection/runtime-typing.md`](../../../../../spec/lang/reflection/runtime-typing.md) and [`docs/specs/callables/reflection.md`](../../../specs/callables/reflection.md) — reflection ownership and callable reflection.
- [`docs/spec/lang/dispatch/bilateral-operators.md`](../../../../../spec/lang/dispatch/bilateral-operators.md), [`docs/spec/lang/traits/operators.md`](../../../../../spec/lang/traits/operators.md), and [`docs/spec/lang/objects/source-declarations.md`](../../../../../spec/lang/objects/source-declarations.md) — operators, traits, and declaration syntax/modifiers.
- [`docs/spec/universe/README.md`](../../../../../spec/universe/README.md) — canonical Universe ownership and source paths.

## Next boundary

1. Resolve the class metadata validation gate with the adviser, apply its decision, and finish the source/semantic/runtime policy slice, including all intended superclass declarations and the `ClassLayout` projection.
2. Resolve the TDR-0109 canonical transport gate with the adviser, record the decision, and amend the implementation boundary if transport/schema work must precede reification.
3. Verify the new `ExportTable` surface against accepted module/reflection semantics and refresh the stale source inventories and declaration totals.
4. Continue the remaining mechanical Universe migration without undoing the explicit user-preserved changes listed above. Use only focused checks that can run without Universe bootstrap.
5. Coordinate the Message/TypeDescriptor runtime and route-contract gaps with the external implementer; do not add a competing native-class representation for `TypeDescriptor` or `Message`.
6. At the next coherent boundary, update this handoff’s evidence and outstanding items, then commit/push the work unit. Keep `next` clean after delivery.
