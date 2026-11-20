# Weave runtime: open issues after consolidation, 2026-11-19

Branch `next`, worktree `/Users/altunhasanli/telos-lang/.worktrees/next`. Everything below is committed on local `next`. Nothing has been pushed.
The earlier handoff, [2026-11-19-weave-transforming-proxies-handoff.md](2026-11-19-weave-transforming-proxies-handoff.md), has the per-change detail for the semantic and lowering work. Two things in it are now out of date: its line "Nothing is committed", and its change 3 (the `reduce_mapped_rekey_result` Rekey law), which was deleted by the XFORM fusion.

Cargo rules: `-j 2`, `RUST_TEST_THREADS=2`, `RUSTFLAGS=''`, and no `cargo fmt`. The scripts are not executable, so run them as `bash scripts/test.sh …`.

## What landed on `next`

| Commit | Content |
|---|---|
| `39774045b` | `SelectorPattern.from(_)` coerces an exact selector (a `Selector` value or exact text) into the gapless single-selector pattern (`SelectorPattern::exact`). `SelectorPattern(_)` still rejects exact selectors. |
| `777c36ad2` | Runtime fixes for weave (catch semantics, checked-entry argument checks, nested-raise ownership, `argumentTypes` / `decode<B>()`, structural ADT-case `==` / `hash`, module identity equality), plus in-flight checker, metadata and compiler-artifact work from earlier sessions. Committed as found. |
| `45885794e` | Weave package fixes, Universe tweaks (`size` instead of `count`), `packages/proto` edits, and a refreshed `artifacts/universe.telosc`. |
| `2c05b8d77` | Merge of `fix/checked-dispatch-return-boundary` (`a29ca86ab`: weave probes, scripts, typed-interception plan, checked-dispatch handoff). The conflicts were all in weave and were resolved to `next`'s side. |
| `1bd6efbe8` | History-only merge (`-s ours`) of `worktree-agent-a9fe8925ca79a7e06`. Its content was ported afterwards by the next three commits. |
| `0d2efb6ef` | Port of `cd73abc06`: live per-send handler conformance (PROXY-HANDLER-LIVE), carried on `ExecutableProxyCreationHandler::Exact` and persisted in the schema-11 portable record. |
| `9548137d8` | Port of `0af9d355f`, fused with `next`: the ratified uniform transformer design (XFORM). See "Transformer design fusion". |
| `2c102b83a` | Weave transformers and `Weaver.transforming` moved to `TransformSend<S, Same, FR>`; the `transform_send` probe now passes. |
| merge of `origin/next` | Remote doc-only commits `2b8d20679` and `3944a14de` (typed attribute model specs). Local `next` now contains all of `origin/next`. |

## Gate status

| Gate | Result |
|---|---|
| `archon check` on weave | `no errors` at `2c102b83a` (after the XFORM migration) |
| `archon test` on weave | 44 passed, 43 failed, 0 crashes at `2c102b83a`, the same count and failure mix as before the ports |
| `cargo test -p telos-core --test core typed_interception` | 30 passed, 0 failed, 2 ignored at `9548137d8` |
| `telos-native-surface-gen --check` | current (497 primitive declarations) |
| `scripts/test.sh core --no-fail-fast` | **RED**: `--lib` has 433 passed / 13 failed; `--test core` has 719 / 434 (26 ignored); `--test language-corpus` has 16 / 59. The other targets pass. |
| Clean-HEAD control for the core gate | **Not run.** First the disk was full (1.9 GiB free). After space was freed, the run was stopped mid-build to wrap up. Until a control runs, no core failure is attributed to these commits. |
| `scripts/test.sh workspace`, benches, `archon run --example service_stack` | Not run |
| Rebuild and weave rerun after the two merges | Not run |

### Core-gate failure clusters

1. **The Universe compiled from source fails semantic compile.** `[associated.generic.underconstrained] associated generic value ExactCase<Option::None, Option<T>> is underconstrained` appears 213 times. Every `eval_source`-style test world and `telos dev run` hit it.
2. **Class-side natives are missing in source-compiled worlds.** 79 × `does not understand 'call()'` (for example `<class Number>`), 12 × `call(_)`, plus `Selector.call(_)` and `SelectorPattern.from(_)`. These fail the `symbol_selector` tests, including the new `selector_pattern_from_coerces_exact_selector`. The weave suite reaches the same methods through archon without trouble.
3. **Metadata schema mismatch.** 4 × `compiler::lib::expr::finalized_runtime_read_tests` fail with `schema 18 callable records require parameter roles, declared returns, static-call contracts and callable modifiers`. The test metadata bundle predates the schema change.
4. **Other `--lib` failures:**
   - `heap::persistent_hash::object_slot_size_is_unaltered`: INV-12, the object slot is no longer 48 bytes.
   - `typing::descriptor_project::every_reifiable_metadata_type_round_trips`: `TypeConstructor CallKey has no stable declaration`.
   - `vm::bootstrap::repeated_full_vms_reuse_global_compiler_work`: `checked return boundary requires unavailable runtime membership evidence`.
   - `primitive::route_reflection::dynamic_method_reflects_its_captured_route_and_kind`: assertion mismatch.
   - `modules::semantic_lowering::contextual_realization_prerequisite_projection_fails_closed_outside_assumed_forwarding`.
   - `modules::materialize::typed_route_arm_reflection_resolves_its_exact_callable_metadata`.
   - `modules::compile_session::retained_random_fixture_replacement_publishes_current_source`.
   - `primitive::random::secure_random_injected_failure_is_lifted_to_source_entropy_error`.
   - The allocation census test.
5. **Largest `--test core` groups:** `typing_integration::monads` 35, `audit_probes::math` 22, `language::iteration` 16, `audit_probes::algebraic_literals` 14, `typing_integration::expression` 13, `language::data_e2e` 13.

To run the control, check out the parent of `39774045b` (`318447105`) in a temporary worktree with its own `CARGO_TARGET_DIR` and `CARGO_PROFILE_DEV_DEBUG=0`. Run the same gate, then diff the failing test names per target.

## Weave runtime failures (43)

- **Regression from the ADT-case hash (fix first):** 7 × `<data TypeConstructor> does not understand 'hash'` (dispatch, multimethod, memo). The structural AdtCase hash sends `hash` to every component. Either fall back to identity for components that don't understand `hash`, or find out why `TypeDescriptor.hash = structuralHash` isn't the method selected.
- 6 × `Proxy.transforming could not ground its result transform at this call site` (`vm/proxy.rs`, `synthesize_proxy`). All six transformer cases fail here. They go through the generic `Weaver.transforming<F, X>`, so `FR` reaches creation as a `RuntimeTypeRecipe::Template`, and grounding it in the creator frame's type environment fails. That environment apparently doesn't bind `F`. Direct, non-generic creation works (the `typed_interception` transforming tests).
- 6 × `<class SurfaceCompat> does not understand 'admits(_,_,_)'`. The call is `admits(arm, required, viewer: viewer)`, so the selector should be `admits(_,_,viewer)`. Check how that call site's selector is lowered.
- 2 × `generated proxy creation has no conformance witness for intercept(around)` (laws and stress: stacked `Weaver.with` layers). This is the `Forwarded` handler path (`proxy_creator_handler_witness` finds no witness in the creator's conformance environment). The live-conformance port does not change it: `Forwarded` handlers carry an empty live spec.
- Rewrite case: `type-test target has no ground runtime witness in this frame`. It gets past `SelectorPattern.from(_)` now.
- Implicit-self `iter` inside a native-class body misses: `MutMap.entries/keys/values`, and `LatencyStats … does not understand 'iter'`.
- `0 does not understand 'compare(_)'` (memo ttl).
- `expected Number, got Int` (MSG-CALLER-TYPED). The new checked-entry or `decode` check may be too strict for a narrower arm.
- `expected String, got <TypeDescriptor::Applied>`: either the test should use `TypeText.render`, or Universe should give `TypeDescriptor` a `toString`.
- Carried over:
  - `specialized call selected erased(_,_,***)` / `exact(_,_,***)`
  - `statically exhaustive match reached runtime fallthrough`
  - `missing TypeTestSurface spec in chunk`
  - `neither certified creation evidence nor a reified nominal surface`
  - `perform(_,_,amount)` DNU
  - `checked return boundary requires unavailable runtime membership evidence`
  - rest-declaration counts in the mirror tests

## Weave pass, 2026-11-19: result

- `archon check`: no errors. `archon test`: 44 passed / 43 failed before, **60 passed / 27 failed** now (87 cases, 0 crashes).
- `typed_interception`: 30 passed, 0 failed, 2 ignored (unchanged).
- Core gate not run in this pass. No clean-HEAD control. The Universe changes below touch core-visible behaviour, so treat the core gate as unverified.

Fixed, all in Telos source:

- **P1 TypeConstructor hash.** `impl TypeConstructor { hash -> Int = self.name.hash }` plus `impl Hash for TypeConstructor {}` (`packages/universe/src/reflect/type_descriptor.telos`). Hashing the name only is enough for HASH-AGREE, because equal constructors share a name.
- **P2 unlabeled viewer.** `SurfaceCompat.admits`, `admitsByParts` and `parameterAdmits` call sites now pass `viewer: viewer` (`packages/weave/src/mirror/surface_compat.telos`). The checker soundness hole that accepted these is still open (see below).
- **P5 implicit-self iter.** `entries`, `keys` and `values` in `Map` and `MutMap` now call `self.iter` (`packages/universe/src/collection/{map,mutable_map}.telos`). This is a workaround: bare `iter` inside a native class body misses trait-impl methods. The lookup bug itself is not fixed.
- **P6 Int compare.** `Int.compare` added (`packages/universe/src/int.telos`). `Instant.compare` called `_ticks.compare` on an `Int`, which had none, so `memo` TTL raised.
- **P14b TypeDescriptor interpolation.** `reflective_test.telos` renders `message.expects` via `TypeText.render`. The assertion is unchanged.
- **P15 Divergence text.** `impl Divergence { toString }` in `packages/weave/src/testing/tape.telos` includes the selector.

Deferred, with leads:

- **P3, 6 cases: `Proxy.transforming could not ground its result transform`.** Check which frame `proxy_creation_site()` reads (`vm/proxy.rs`). Write a typed_interception repro with a generic `FR` forwarded through `Wrap.over<FR, X>`.
- **P4, 2 cases: `no conformance witness for intercept(around)`.** Same frame family as P3. Repro with two nested generic wrappers.
- **P8: type-test target has no ground runtime witness.** Generic unreified target in `weave/src/intercept/rewrite.telos`.
- **P9: neither certified creation evidence nor reified nominal surface.** Same family as P3/P4.
- **P10, 2 cases: `specialized call selected erased(_,_,***) for erased(_,_)`.** `vm/dispatch.rs` (`validate_specialized_call`, about line 2440) compares selectors with strict equality. Rest-arm admission for fixed-arity sites needs a spec decision (route-sets.md), so this is scoped work, not a one-line fix.
- **P11, 4 cases: rest-declaration counts.** `expected 1, got 0` / `got 4`, plus two `resolves a compatible selector` / `compatible rest stub` messages. Check REFL-REST-DECLARATION against `primitive/route_reflection.rs`.
- **P12a, 1 case: `expected "Some" to contain "Option<Int>"`.** `TypeDescriptor(of: Option::Some(1))` yields `Applied` with the case name as head, not `Variant(Option<Int>, Some)`. Suspect `typing/descriptor_plan.rs` / `descriptor_materialize.rs` case-value planning. Not verified.
- **P12b, 1 case: `expected Some(describe(_)), got Some(describe(_))`.** Equality of reflected arm values that render the same. Likely `Selector`/callable structural `==`.
- **P12c: statically exhaustive match reached runtime fallthrough.** A runtime value outside the match cases in `weave/src/mirror/*`.
- **P7, 1 case: `expected Number, got Int`.** Check whether the checked-entry or `argumentTypes` lanes report arm lanes where the test expects Site lanes.
- **P13 + compat, 3 cases: `radius is observable`, `radius changed`, `circle satisfies area`, plus `Text cannot stand in for Shape`.** Likely one family: base-class surface entries (`Shape.area` abstract, `Circle.radius`) through `TypeDescriptor(of:)` and `Mirror.getters`. `SurfaceCompat.compare` only reports `Missing` when `entry.presence == Presence::Required`, and presence comes from `entry.optional` in `primitive/route_reflection.rs`. Probe: `Mirror(TypeDescriptor(of: Circle(radius: 2)), viewer: Viewer.library).getters`. Check whether `area` is marked optional.
- **P14a, 1 case: `perform(_,_,amount)` DNU.** Typed `perform` with labeled arguments is not routed. Check selector construction in `primitive/message.rs`.
- **P16, 1 case: `missing TypeTestSurface spec in chunk`.** `vm/dispatch.rs` reads `callable.chunk.type_test_surfaces` for the executing callable, but the compiler emits the index into the enclosing function's chunk (`compiler/lib/expr.rs`). Suspect a forwarded or proxy body, so the executing callable differs from the emitting one.
- **Checked return boundary, 1 case: `requires unavailable runtime membership evidence`.** Probably the same family as P4.

## Open compiler and checker bugs (not fixed)

- **Checker soundness hole:** sends to members that don't exist type-check clean (`Map.insert`, `keys.at`, `Pack.count`).
- `for` over `MutMap<K,V>` inside a generic class fails publication: `contextual realization cannot lower this generic evidence shape`.
- In `Lru`, a `match` with `Option::None => return ()` gives `callable pattern variant candidate is duplicated` at publication.
- An exact `SelectorPattern` encodes as exact-selector text, so `SelectorPattern::try_decode_pattern` can't decode it back. That's fine while these patterns stay runtime-only, but it must be handled before one is written into an artifact.

## Transformer design fusion

The agent branch implemented the ratified `transformers.md`. `next` had a `Rekey` bridge that the spec forbids (XFORM-NO-REKEY), so the agent's design wins on the API. `next`'s proxy-creation machinery wins on runtime plumbing. What each side contributed:

| Area | Taken from | Notes |
|---|---|---|
| Universe API: `Proxy.transforming<S, T, FA, FR, X>(of:via:)`, `TransformSend<S, FA, FR>`, `Transformation`, `MappedArmOf`, `TransformedSurface`, `Invocation.forward(to:with:)`, `Proxy.mappedResult` | agent | `Rekey` and `rekeyedResult` removed |
| Exposed-arm call keys, handler result checked against `FR<ExposedArm::Source::Result>`, `Transformation` capability, non-identity `FA` fails closed | agent | debug `eprintln!` removed |
| Executable creation handlers (`Exact` invocation slots, `Forwarded` evidence from generic wrappers), `FR` as `Closed`/`Template` recipe grounded in the creator environment, stacked-proxy arm selection, `truncate_native_roots` | `next` | `argument_map_identity` added to the executable and the portable spec |
| Exposed-arm monotonicity check | fused | `relation::subtype` with the `inspect` fallback. The agent's `inspect`-only version failed both of its transforming tests. |
| Checker grounding of `C::Surface::MapResults<F>` receivers | both | `next`'s `ground_surface_operator_receiver` first, then the agent's `ground_mapped_surface_receiver` |
| TMAP-IDENTITY and behavioral-surface grounding inside surface-operator normalization | agent | `telos-semantic/src/types/projection.rs` |
| Checker `Rekey` witness law (`reduce_mapped_rekey_result`) | deleted | Required and candidate returns are both `ExposedArm::Result` |
| Creation-evidence test | fused | Base fail-closed form (raw synthesis, no creating send), plus a new positive test for forwarded evidence through a generic wrapper. The agent's version had asserted that this forwarding fails. |

Open follow-ups from the fusion:

- `Forwarded` handlers carry no live spec. Live per-send conformance applies only to exact creation sites.
- `ExecutableInterceptionHandlerSpec` (`chunk.rs`) still carries `live` from the cherry-pick. Check whether anything still reads that transport type.
- Spec gap: ratified `transformers.md` says creation "proves the exact TransformSend application" but doesn't say whether a `where`-clause witness forwarded from an exact outer site counts. This fusion treats it as proof. Ratify or reject that explicitly.

## Cleanup done

- Removed every other worktree:
  - the agent worktree
  - two detached scratch worktrees, whose only uncommitted changes were temporary `PROBE-B3` debug prints, a refreshed artifact, and edits already present on `next`
  - one detached kilo pool worktree at `main`
  - this session's control checkout
- Deleted the local branches `fix/checked-dispatch-return-boundary` and `worktree-agent-a9fe8925ca79a7e06`. Both are fully contained in `next`.
- Kept: the primary checkout `/Users/altunhasanli/telos-lang/telos` on `main`, and all remote branches. Local `next` contains all of `origin/next` and is ahead of it (nothing pushed). `origin/tmp/full-validation-20261119` exists only on the remote.
- The core-gate figures above predate the XFORM fusion. Re-run `scripts/test.sh core` together with the clean-HEAD control.

## Follow-up pass, 2026-11-20

Weave `archon test` stays at 60 passed / 27 failed. Two core edits, neither core-gate verified:

- **P12b Option equality (fixed).** `data_eq` in `telos-core/src/primitive/object.rs` now compares `Some` payloads through a semantic `==` send instead of low-level `value_eq`. The `Some(describe(_)) != Some(describe(_))` failure is gone. A different case (`captured route arm lost its predicate table`, `route_reflection.rs` `choose_methods`) now fails in its place; it is likely the rest-reflection family (P11).
- **P10 rest validator (partial).** `validate_specialized_call` (`vm/dispatch.rs`) no longer requires selector equality for rest declarations. The two cases still fail one step later: `specialized call: selected method has no canonical runtime callable metadata` for `erased(_,_)` / `exact(_,_)`. Rest declaration metadata is bound by exact selector (`modules/materialize.rs` `bind_declaration_method_semantics`) so a rest method has none under the caller's selector. Fix: bind via rest/declaration identity. This is the same root as P11 and the `Circle.radius` reflection loss.

Deferred without change:

- `Behavior.superclass` returns a raw class on `Some` while declared `Option<Class>`. Core fixtures (`class_supertype`, `reflection_superclass_walk_to_root`) and `Behavior.hasInstance` depend on the raw return, so fixing it needs a corpus decision.
- P16 `TypeTestSurface`: `Chunk::type_test_surfaces` is not part of the artifact schema; needs a portable `SurfaceTestSpec` record.
- P3/P4/P8/P9/checked-return: higher-kinded `FR` cannot be in a runtime type environment, and generic impl witnesses are built with an empty type environment. Need typed_interception repros first.

## Follow-up 2: superclass ABI, `base` migration

- **`Behavior.superclass` now returns `Option<Class>`** (`primitive/class.rs` wraps `Some`). `Behavior.hasInstance` (`universe/src/behavior.telos`) matches on it; corpus fixtures that compared the raw class now use `.unwrap`. `Mirror.lineage` in weave needs no change.
- **`class.not_base` migration.** Classes are closed by default, so every inheritable class needs `base`. Added it to 59 fixture and inline-test files (`telos-core/tests`, `telos-repl/tests`, `packages/{telogue,measure}/src/errors.telos`). Not touched: `typed_interception.rs` (passing), `telos-semantic/tests/golden` (snapshots), `packages/hypothesis/archive`, and the two negative fixtures.
- Open corpus failures after the migration (first failure per label; the harness stops at the first): `catch_override_immune` (`final.overridden` on `Any.is`), `ctor_super_constructor_and_method` (`type.return.mismatch`), `bool_and_or_return_operand`, `membership/eval_order` (`type.generic.underconstrained`), `reflection_generic_method_table_resolve` (`non-exportable internal form`).
- P16 `TypeTestSurface` needs executable schema 12: a new pool struct plus portable records for `SurfaceTestSpec`/`SurfaceTypeTerm`, validation and materialization. Not started.

## Round 2 resolutions and verification (2026-11-20)

Committed on `next` (`b896c8efa`), with `artifacts/universe.telosc` refreshed and all `DBGX` debug prints removed:

- **P16 fixed:** executable schema 12 persists `TypeTestSurface` (`SurfaceTestSpec`) and `resolved_call_environments` in portable artifacts (`telos-compiler-artifact/src/executable/*`, `telos-core/src/artifact/*`), and `is_initializer_body_selector` filters initializer bodies (`init ...`) out of `proxy_stub_shape` and `behavioral_surface_for_class` (`telos-core/src/modules/semantic_lowering.rs`, `telos-core/src/typing/relation.rs`).
- **B1 fixed:** closed `TypeNode::TypeLambda` is accepted as ground, and portable type-lambda applications beta-reduce in `telos-core/src/typing/environment.rs` for both base and overlay `Applied` nodes.
- **B2 fixed:** generic impl binder environments (`impl<B> Trait for Holder<B>`) are populated for direct evidenced trait dispatch and exact conformance witnesses in `telos-core/src/modules/compile.rs`.
- **B4 fixed:** `TypeData::TypeMemberProjection` is handled in `contains_type_parameter_through_projections` (`telos-semantic/src/checker/associated.rs`).
- **B3 & B5 fixed:** `CheckingContext::run_flow_probe` (`telos-semantic/src/checker/context.rs`) clones `generic_evidence`, and `TypeStore::type_member_projection` (`telos-semantic/src/types/store.rs`), `is_protocol_form_selector` (`telos-semantic/src/types/projection.rs`), and `InferenceCoordinator::type_member_projection_to_inference` (`telos-semantic/src/checker/inference.rs`) collapse idempotent `S::Surface` projections over protocol forms (`S::Surface == S`). Without this collapse, `Weaver<T::Surface>` diverged across `for`-loop fixed-point iterations to `Unknown(RecursiveFixpoint)`. Added `...` to `protocol Ledger` in `packages/weave/src/testing/fixtures.telos` so `Accounts::Surface` (`base class Accounts`) satisfies `Ledger` under SURF-CLOSED-SUB.
- **Regression coverage:** `generic_weaver_stack_forwards_and_nests_idempotent_protocol_surfaces` and `generic_weaver_for_loop_preserves_surface_across_zero_and_multiple_layers` in `telos-core/tests/core/language/typed_interception.rs`.

### Verification summary

| Gate | Result | Notes |
|---|---|---|
| `telos-core --test core language::typed_interception` | 35 passed, 0 failed, 1 ignored | Includes the two new B3/B4/B5 regression tests |
| `telos-core --test core execution_artifact_side_tables` | 5 passed, 0 failed | Schema 12 side tables and initializer filtering |
| `telos-core --test core execution_impl_witness_environment` | 2 passed, 0 failed | Generic impl binder environments |
| `telos-compiler-artifact` (`--no-fail-fast`) | `executable_image_codec_test`: 32 passed, 0 failed | 3 baseline failures: `metadata_test`, `semantic_world_callable_analysis_test`, `semantic_world_enum_requirements_test` |
| `telos-semantic` (`--no-fail-fast`) | `--lib` 599/1, `--test semantic` 2463/150 (23 ignored), `--test semantic-product-request` 6/1, `session_indexer_match` 1/0 | Baseline `ClassNotBase` and Universe linking failures |
| `archon check` on `weave` | no errors | — |
| `weave` runtime (`test-runtime.telosc`) | **69 passed, 18 failed** under `--release` `telos run` | `nested intercepted calls form one call tree`, `a woven value satisfies a protocol its target class does not name`, both `weave-laws` cases, and 6/7 `weave-stress` cases pass. In debug `archon test`, `sixty-four stacked layers deliver exactly once` overflows the 8 MB macOS main-thread stack; under `--release`, it hits `native re-entrancy depth limit exceeded (32)`. |
| `scripts/test.sh core --no-fail-fast` | `--lib` 432/12, `--test core` 744/424 (24 ignored), `language-corpus` 17/58, other targets 1/1/13 | Diff against `control-failing.txt` (493 failures): 493 match; 1 newly failing test: `modules_package_acceptance::slotmap_full_package_bytes_are_stable_across_processes_and_checkout_paths` (`data-construction-{0,1,2}` root order differs in `metadata_digest`, from the same pre-existing `data_construction_type_roots` ordering nondeterminism already failing `slotmap_full_package_executes_after_source_removal_and_rejects_hostile_dependencies` at line 211 in the control run). |

### Remaining open items

- **`XFORM-ADMISSION-PREMISE`:** `is_protocol_form` satisfies `CompilerDerived(Protocol)` for symbolic `TransformedSurface<S, FA, FR>` without an in-scope `where` premise (3 `weave-transformers` failures).
- **`Chunk::variant_constructions`:** unpersisted in artifacts, so `TypeDescriptor(of: Option::Some(1))` renders `"Some"` instead of `"Option<Int>"`.
- **Native re-entrancy depth (32):** `weave-stress::sixty-four stacked layers deliver exactly once` recurses 64 times through `Invocation.proceed()` and exceeds the 32-frame native re-entrancy limit (and overflows the 8 MB main-thread stack in unoptimized debug builds).
- **Out-of-scope runtime/reflection items:** `expected Number, got Int` (`MSG-CALLER-TYPED`), `perform(_,_,amount)` DNU, `Circle.radius` / `Shape.area` surface reflection, and rest-declaration reflection/metadata items.
