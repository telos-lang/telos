# Handoff: `packages/weave` closure (R1–R7 / P0–P12), 2026-11-20

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/next`, branch `next` (base commit `2dbffc0c2`, ahead of `b896c8efa` by one doc commit). The primary checkout `/Users/altunhasanli/telos-lang/telos` is `main` and must not be edited.

Cargo rules: run serially with `-j 2`, `RUST_TEST_THREADS=2`, and `RUSTFLAGS=''`. Do not run broad `cargo fmt`.

## 1. Plan and document references

### Closure plan (this work unit)

Root causes R1–R7 and execution phases P0–P12 from the 2026-11-20 `weave` closure analysis. Target state: `archon check weave` with 0 diagnostics; all 87/87 `weave` test cases green; 0 runtime internal errors, 0 unavailable-membership errors, and 0 missing-metadata errors; source/artifact parity; 64+ interception layers without native re-entry exhaustion.

### Predecessor records

- `docs/work/analyses/2026-11-19-weave-runtime-issues.md` (history through Round 2 `b896c8efa`, baseline core-gate control diff, 69/87 freeze).
- `docs/work/analyses/2026-11-19-weave-transforming-proxies-handoff.md` (earlier semantic and lowering context; superseded on commit status and `Rekey`).

### Ratified specification anchors

- `docs/spec/lang/dispatch/interception.md` (`PROXY-ONE-SURFACE`, `INT-PROVEN-SITE-RESULT`, `INT-TARGET-RESELECTS`, `INT-CHECKED-SITE-RESULT`, `ROUTE-MONOTONE`)
- `docs/spec/lang/dispatch/proxies.md` (`PROXY-SHAPE-FROM-S`, `PROXY-NOT-CONST`, `PROXY-STACK-MAPPED`, `PROXY-HANDLER-LIVE`, `PROXY-AUTHORITY`)
- `docs/spec/lang/dispatch/transformers.md` (`XFORM-ADMISSION-PREMISE`, `XFORM-SITE-EXPOSED`, `XFORM-CHECKED-RESULT`)
- Core interception oracle: `telos-core/tests/core/language/typed_interception.rs` (`proven_site_selects_the_source_arm_in_the_surface_route`)

### Non-negotiable constraints

- Keep `MAX_NATIVE_ACTIVATION_DEPTH` at 32 and preserve the genuine native re-entrancy guard.
- Never treat `ReflectedMembership::Unavailable` as `Member`, and never silently skip missing callable metadata on non-root classes.
- Generated proxies must never reflect hidden target members, and symbolic rest declarations must never be expanded into concrete arities.
- Runtime reflection and message paths must never infer `Message<R>` or generic arguments from runtime values.
- Keep `SurfaceCompat`, snapshot assertions, and `interception_test.telos` intact until reconciled against the ratified spec.
- `Any#perform` was renamed to `Any#send(_,***)`; the user confirmed updating `weave` to `.send(...)` rather than restoring `perform`.

## 2. Current state and gate matrix

Working tree has 25 modified tracked files (962 insertions, 95 deletions), all uncommitted.

| Plan item | Root cause | Status | Verification |
|---|---|---|---|
| **P0** Baseline freeze | — | Done | 69 passed / 18 failed on `test-runtime.telosc` under `--release` `telos run` |
| **P1** `Weaver.transforming` premise | R1 | Done | `archon check --toolchain . --manifest-path packages/weave/Archon.toml --plain` -> `no errors` |
| **P2** Artifact variant specialization + `TypeDescriptor::Variant` | R2 | Done | `telos-core --test core variant_construction_specializations_survive_artifact` -> PASS (Schema 13) |
| **G3 / P4** Rest metadata, multi-package pool lookup, rest dedup, abstract surface entries, fatal metadata errors | R5, R6 | Done | `telos-core --test core rest_and_getter_surface_reflection_from_artifact` -> PASS |
| **G6** `Any#send(_,***)` accepts `Selector`; weave `.perform` -> `.send` | — | Done | Included in compiled core/weave tree; full weave rerun pending |
| **P5 / P6 / P8** Proxy stub result overrides, symbolic rest patterns in proxy evidence, stacked transforming proxy synthesis | R3, R4 | **Edited, not compiled** | Not yet compiled or tested |
| **P10** Interception trampoline on VM-owned `ControlActivation` | R7 | **Not started** | Designed against live `control.rs` / `proxy.rs` / `interception.rs` / `dispatch.rs` |
| **P7** `Accounts` / `SavingsAccounts` Site/Arm oracle check | Spec / flow narrowing | **Not started** | Needs targeted probe before editing code or test |
| **P9 / P11 / P12** Residual triage, Universe refresh, full 87/87 `weave` + focused Rust gates | All | **Not started** | Blocked on P5/P6/P8 compile, P10, Universe rebuild, and P7 |

## 3. Baseline failure map (18 failures from P0)

Captured via `target/release/telos run --universe artifacts/universe.telosc --with-artifact packages/weave/.telos/build/debug/weave-0.1.0.telosc --with-artifact packages/testkit/.telos/build/debug/testkit-0.1.0.telosc packages/weave/.telos/build/debug/dev/weave-0.1.0/test-runtime.telosc` (~15s). Debug `archon test` currently hits an 8 MB main-thread stack overflow (exit 134) in `weave-stress` due to R7.

| Suite / Case | Observed error | Root cause | Fix item |
|---|---|---|---|
| `weave-interception :: the selected arm may be narrower than the caller's contract` | `caller expects Number (MSG-CALLER-TYPED): expected Number, got Int` | Flow narrowing / Site vs Arm contract | **P7** (open) |
| `weave-transformers :: catching turns raised errors into results on a new surface` | `interception contract requires unavailable runtime membership evidence` | R2 (lost `Result<T,E>` specialization in artifact) | **P2** (done) |
| `weave-transformers :: the transformed surface keeps every selector of the source` | `interception contract requires unavailable runtime membership evidence` | R2 | **P2** (done) |
| `weave-transformers :: transformers compose with ordinary interceptors` | `generated proxy creation has no static surface: neither certified creation evidence nor a reified nominal surface` | R3/R4 (stacking over generated transforming proxy) | **P8** (edited) |
| `weave-capability :: an attenuated facet exposes only the entries it names` | `internal error: specialized call: selected method has no canonical runtime callable metadata for ... Send::erased(_,_)` | R6/G3 (rest callable metadata unbound) | **G3** (done) |
| `weave-capability :: proxy surfaces list stubs, and rest declarations stay symbolic` | `but a compatible rest stub resolves it` | R3/R5 (rest selector dropped from `only` + stub shape) | **G3 + P5/P6** (edited) |
| `weave-mirror :: type text renders the forms reachable from ordinary types` | `exact variant: expected "Some" to contain "Option<Int>"` | R2 (`Variant` descriptor + artifact specialization) | **P2** (done) |
| `weave-mirror :: surfaces separate exact entries from rest declarations` | `but it resolves a compatible selector` | R5 (rest metadata + surface reflection) | **G3/P4** (done) |
| `weave-mirror :: rest declarations appear once and are never expanded` | `sum(*values) is one rest entry: expected 1, got 0` | R5 (rest metadata unbound) | **G3/P4** (done) |
| `weave-mirror :: a method index answers by base name, kind, holder and shape` | `one rest declaration: expected 1, got 4` | R5 (rest methods duplicated across `methods` and `rest_methods`, plus `Any#send(_,***)`) | **P4** (done) |
| `weave-mirror :: reflective resolution agrees with dispatch for exact, generic and rest routes` | `internal error: captured route arm lost its predicate table` | R5 (duplicate `sum` entries triggered 2-method arm selection without `MethodRoute::Arm`) | **P4** (done) |
| `weave-compat :: an unrelated surface is reported with the missing selectors` | `Text cannot stand in for Shape` | R5 (abstract `Shape.area` had no `MethodObject` + multi-package pool miss) | **P4** (done) |
| `weave-compat :: conformance explains and agrees with the is operator` | `circle satisfies area` | R5 (multi-package `pending_metadata_pool` overwrite) | **P4** (done) |
| `weave-snapshot :: an inspector reads public getters through the value's own surface` | `radius is observable` | R5 (multi-package `pending_metadata_pool` overwrite) | **P4** (done) |
| `weave-snapshot :: snapshot diffs name exactly the paths that changed` | `radius changed` | R5 (multi-package `pending_metadata_pool` overwrite) | **P4** (done) |
| `weave-reflective :: typed perform, erased sends and direct sends agree` | `<Accounts instance> does not understand 'perform(_,_,amount)'` | Renamed to `Any#send(_,***)` | **G6** (done) |
| `weave-reflective :: exact resolution and Dynamic dispatch pick the same arm` | `internal error: specialized call: selected method has no canonical runtime callable metadata for ... Send::exact(_,_)` | R6/G3 (rest callable metadata unbound) | **G3** (done) |
| `weave-stress :: sixty-four stacked layers deliver exactly once` | `native re-entrancy depth limit exceeded (32)` (release) / stack overflow (debug) | R7 (synchronous Rust-stack recursion in proxy stubs and `resume_interception`) | **P10** (open) |

## 4. Key root-cause findings

1. **Variant specialization was discarded on artifact projection (`telos-core/src/artifact/project.rs`).**
   `Chunk::variant_constructions` was ignored during projection, so artifact-loaded `Option::Some(1)` and `Result::Ok(1)` fell back to unspecialized enum classes. When `Catching` returned `Result::Ok(v)` against `ExposedArm::Result = Result<Int, Error>`, runtime membership returned `ReflectedMembership::Unavailable`. Separately, `type_descriptor_of` returned the bare variant support class `"Some"` instead of `TypeDescriptor::Variant(sum, selector)`.

2. **Multi-package deferred-module classes lost metadata binding (`telos-core/src/modules/materialize.rs`).**
   `bind_metadata_for_class` looked only in `self.pending_metadata_pool`. When `weave_tests` loaded after `weave`, it overwrote `pending_metadata_pool`. Lazy initialization of deferred modules inside `weave` (such as `weave.testing.fixtures`, defining `Shape` and `Circle`) then failed to locate their metadata pool, leaving `Circle.radius` and `Shape` unbound.

3. **Rest methods had three coupled defects across materialization and reflection.**
   - `bind_declaration_method_semantics` matched callables only against `class.methods` by exact selector, never against `class.rest_methods` by base name. That broke `Send::erased(_,_)`, `Send::exact(_,_)`, and `Accounts.sum(*values)`.
   - `install_method_binding` (`telos-core/src/vm/dispatch.rs:870-873`) inserts rest methods into both `class.methods` and `class.rest_methods`. `visible_methods` iterated both maps without skipping rest methods in `local_methods`, producing 4 entries (`2 × Accounts.sum` + `2 × Any.send`). The duplicate `sum` entries then caused `choose_methods` to treat `sum` as a multi-arm route with no `MethodRoute::Arm`, raising `captured route arm lost its predicate table`.
   - `surface_descriptor_for_class` ignored abstract/bodyless semantic declarations (no `MethodObject`), dropping `Shape.area`, and silently skipped methods whose metadata was missing or failed to reify.

4. **Generated proxy stubs copied target metadata and dropped structural rest patterns (`telos-core/src/vm/proxy.rs`, `semantic_lowering.rs`).**
   - `project_proxy_creation_selectors` projected only exact entries, omitting required `row.rest_entries`.
   - `proxy_type` copied `source_callable` metadata directly onto generated stubs, leaving `is_const = true` (violating `PROXY-NOT-CONST`) and leaving the untransformed return type on `Transforming` stubs.
   - `synthesize_proxy` failed closed when stacking an ordinary proxy over an existing transforming proxy whose static type is a symbolic `TransformedSurface` (`only = None`, `nominal_surface = None`), instead of recognizing the target's generated proxy stub class (`PROXY-STACK-MAPPED`).

5. **Interception runs synchronously on the Rust host stack (`telos-core/src/vm/proxy.rs`, `vm/interception.rs`, `primitive/interception.rs`).**
   Each proxy layer enters `activate_proxy_stub` -> `deliver_interception` -> `drive_generated_interception_handler` -> `enter_native_reentry` + `run_until`, and each `Invocation.proceed()` / `forward()` / `Proceed.call()` enters `resume_interception` -> `drive_interception_arm` -> `enter_native_reentry` + `run_until`. Stacking `N` layers consumes `2N` native re-entry slots and `O(N)` Rust stack frames, hitting `MAX_NATIVE_ACTIVATION_DEPTH = 32` under `--release` and overflowing the 8 MB macOS stack in debug builds.
   The VM already has VM-owned `ControlActivation` continuations in `telos-core/src/vm/control.rs` with GC tracing, `checked_return`, `step_control_transfer_above`, and nested-drive raise scoping (`dispatch.rs:2873-2908`).

6. **`weave-interception` (`Accounts` / `SavingsAccounts`) Site vs Arm mismatch requires an explicit probe before editing.**
   `surface_origin_class` already returns `Some(Accounts)` for `Accounts::Surface`. Yet in `packages/weave/tests/src/interception_test.telos:122-131`:
   ```telos
   let target: Accounts = SavingsAccounts(rate: 10)
   let svc = Weave.of(target).with(Tracing(tracer)).build
   ```
   `record.expected` (`Site::Result`) came out as `Int`, not `Number`. The working hypothesis is flow-sensitive narrowing of `target` from `Accounts` to `SavingsAccounts` at `Weave.of(target)`, inferring `T = SavingsAccounts`. Even after `S = Accounts::Surface` is confirmed, note the spec oracle conflict: `typed_interception.rs::proven_site_selects_the_source_arm_in_the_surface_route` specifies that for a proven site on `S = Accounts::Surface`, both `Site::Result` and `Arm::Result` come from `S` (`Number`) while `proceed` reselects `SavingsAccounts.interest` (`Int`), whereas `interception_test.telos:130` asserts `record.actual == "Int"`.

## 5. Isolated exact fixes — already in the working tree

### A. Verified

1. **R1 / P1 — `Weaver.transforming` admission premise**
   - File: `packages/weave/src/intercept/weaver.telos` (lines 7, 47–49)
   - Fix: imported `Protocol` from `universe.callable.dispatch` and added `TransformedSurface<P::Surface, Same, F> |= Protocol` to `Weaver.transforming`'s `where` clause.
   - Verified: `archon check --toolchain . --manifest-path packages/weave/Archon.toml --plain` passes (`no errors`).

2. **R2 / P2 — Portable variant-construction specialization (Schema 13) and `TypeDescriptor::Variant`**
   - Files:
     - `telos-compiler-artifact/src/container.rs`
     - `telos-compiler-artifact/src/executable/{mod,compatibility,image,prototype,semantic}.rs`
     - `telos-compiler-artifact/tests/executable_image_codec_test.rs`
     - `telos-core/src/modules/semantic_lowering.rs`
     - `telos-core/src/modules/materialize.rs`
     - `telos-core/src/artifact/{capture,materialize,project,semantic,semantic_materialize,validate}.rs`
     - `telos-core/src/primitive/route_reflection.rs`
     - `telos-core/tests/core/execution/artifact_side_tables.rs`
   - Fix:
     - Introduced `EXECUTABLE_SCHEMA_V13`, `ExecutableCompatibilityV1::current_v13`, `PortableVariantConstructionV1`, `PortableVariantConstructionSiteV1`, and `PortableSemanticPoolPreVariantConstructionsV1` (preserving Schema 12 read compatibility).
     - Collected exportable variant construction result types in `collect_associated_data_construction_roots` (`push_variant_construction_root`) and passed them to all 5 `build_variant_construction_spec` call sites; added `remap_variant_construction` in `modules/materialize.rs` for `Singleton`, `VariantConstructor`, `SingletonLoad`, `ConstructVariant`, and `MakeVariantConstructorThunk`.
     - Projected, validated, and materialized `Chunk::variant_constructions` through Schema 13.
     - Updated `type_descriptor_of` in `route_reflection.rs` to reify non-`Bool` variants as `TypeDescriptor::Variant(sum, selector)` using the exact sum specialization (falling back to enum `root_class`, never the VM variant support class), and added `("Variant", "Variant")` / `("Variant", _)` handling to `is_descriptor_subtype`.
   - Verified: `variant_construction_specializations_survive_artifact` in `artifact_side_tables.rs` passes.

3. **R5 & R6 / G3 & P4 — Multi-package metadata binding, rest callable metadata, rest deduplication, abstract surface entries**
   - Files:
     - `telos-core/src/modules/materialize.rs`
     - `telos-core/src/primitive/route_reflection.rs`
     - `telos-core/tests/core/execution/artifact_side_tables.rs`
   - Fix:
     - `bind_declaration_method_semantics` matches rest callables (`param.rest != RestModeRef::None`) against `class.rest_methods` by base name.
     - `bind_metadata_for_class` searches all pools in `self.typing_registry.pools()` using `declaration_for_nominal` / `declaration_identity` instead of only `self.pending_metadata_pool`.
     - `visible_methods` and `surface_descriptor_for_class` skip initializer body selectors, skip rest methods in `local_methods` (preventing double-counting with `local_rest_methods`), and exclude `Any#send(_,***)` in `local_rest_methods`.
     - `surface_descriptor_for_class` adds abstract/bodyless semantic declarations from `declaration_record_for_class(&vm.typing_registry, owner)`, and treats missing callable metadata or reification errors on non-root classes as fatal errors instead of silently omitting entries.
   - Verified: `rest_and_getter_surface_reflection_from_artifact` in `artifact_side_tables.rs` passes (`Shape.name`, abstract `Shape.area`, `Circle.radius`, `Circle.area`, `Accounts.sum(_, _)`).

4. **G6 — `Any#send(_,***)` selector coercion and weave call-site migration**
   - Files:
     - `telos-core/src/primitive/object.rs` (`object_perform_shape` accepts both `Symbol` and `Selector` via `vm.selector_value_symbol`)
     - `packages/weave/tests/src/reflective_test.telos` (line 23: `.perform(...)` -> `.send(...)`)
     - `packages/weave/benchmarks/dispatch_paths.telos` (line 33: `.perform(...)` -> `.send(...)`)

### B. Implemented in working tree, NOT yet compiled or tested

5. **R3 & R4 / P5, P6, P8 — Generated proxy stub contracts, symbolic rest topology, stacked transforming proxies**
   - Files:
     - `telos-core/src/typing/side_table.rs`: added `result_overrides: HashMap<ObjRef, RuntimeTypeRef>` (`insert_result_override`, `result_override`) to `MethodSemanticIndex`.
     - `telos-core/src/typing/descriptor_materialize.rs`: added `reify_callable_signature_with_result_override` (forces `is_const = false` per `PROXY-NOT-CONST`).
     - `telos-core/src/primitive/route_reflection.rs`: wired `result_override` into `arm_result_template` and `reify_method_signature`.
     - `telos-core/src/typing/relation.rs`: wired `result_override` into `lower_callable_record_arm` and `behavioral_surface_for_class`.
     - `telos-core/src/modules/semantic_lowering.rs`: `project_proxy_creation_selectors` now includes required routable `row.rest_entries` via `entry.pattern.encode()`.
     - `telos-core/src/vm/proxy.rs`:
       - `proxy_stub_shape` matches rest methods against `only` patterns containing `*`.
       - `proxy_type` (lines 492–537) calls `ensure_method_semantics(target_method)`, computes beta-reduced `FR<source_result>` result overrides for `Transforming` stubs via `instantiate_type_recipe`, and propagates existing `result_override` across stacked proxies.
       - `synthesize_proxy` (lines 638–669) handles stacking over an existing generated proxy (`generated_target_class = self.generated_proxy_source_surface(target).map(|_| target.class(self))`) when `only` and `nominal_surface` are `None`.
   - Watchpoint on first compile/test: when reflecting a transforming proxy over a class with a generic method (such as `Accounts.echo<T>(_ x: T) -> T`), verify that `reify_callable_signature_with_result_override` reifies `Result<T, Error>` cleanly when the result override contains a `TypeNode::Parameter` bound by that callable's binder (pass or preserve `binder_owner` in `reify_runtime_type` if it rejects unbound parameters). Also check `reify_method_signature` for ordinary non-transforming proxy stubs so `is_const` is `false` even when `result_override` is `None`.

## 6. Isolated exact fixes — remaining work

Execute in this order.

### Step 1: Compile and verify P5 / P6 / P8

1. Run:
   ```sh
   cd /Users/altunhasanli/telos-lang/.worktrees/next
   RUSTFLAGS='' cargo check -j 2 -p telos-core -p archon -p telos-cli
   RUSTFLAGS='' RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core language::typed_interception
   ```
2. Verify the generic-binder watchpoint (`Mirror.of(transformingProxy)` on a class declaring a generic method like `echo<T> -> T`) and `is_const == false` on ordinary proxy stubs (`MethodKind::ProxyStub`). Add a unit/core regression if needed.

### Step 2: P10 / R7 — Interception trampoline on VM-owned `ControlActivation`

Goal: eliminate `run_until` / `enter_native_reentry` recursion from proxy stubs and interception resumption while leaving `MAX_NATIVE_ACTIVATION_DEPTH = 32` unchanged for genuine synchronous host callbacks.

Exact files and edits:

1. `telos-core/src/vm/control.rs`
   - Add two variants to `ControlPhase` (around line 105):
     - `InterceptionHandler { call: Arc<InterceptionCall>, expected: RuntimeTypeRef }`: owns post-handler return checking (`trace_value_event("handler_return")`, `check_interception_value(val, expected)`, `check_checked_site_boundary(&call, val)`), then completes to `destination` with `checked_return`.
     - `InterceptionProceed { call: Arc<InterceptionCall>, token: ContinuationToken, proceed_id: Option<String> }`: pops `token` from `self.interception_state.active_continuations` on every exit (`Returned`, `Raise`, `NonLocalReturn`, `OperatorDecline`, or fatal unwind), and on `Returned(val)` runs `trace_target_return`, `check_interception_value(val, call.result_type)`, and completes to `destination`.
   - Extend `ControlPhase::trace_roots` (line 109) to trace `call.target` and all `call.arguments` for both phases so GC never collects live interception objects across yields or deep stacks.
   - Same-floor chaining in `step_control_transfer_above` (lines 491–828): when a nested `ProxyStub` runs inside `InterceptionProceed` (or `InterceptionHandler`), the inner control shares the same `callback_floor` as the outer control. Set the inner control's `destination = ControlDestination::ControlActivation { id: outer_id }` when pushing on top of a same-floor control, and have `complete_control_activation` re-enter the loop with `transfer = Transfer::Returned(value)` when `destination` is `ControlDestination::ControlActivation` (currently `deliver_control_value` forwards directly to `outer.destination`, which would bypass the outer phase's post-checks). That keeps `InterceptionProceed` pop + check and `InterceptionHandler` checks in LIFO order across stacked layers.
   - Exception unwinding invariant: `try/catch` (`Block.on`) and `ensure` are themselves `ControlActivation`s in `self.control_stack`. Because `InterceptionProceed` and `InterceptionHandler` live in the same LIFO `control_stack`, a `try { inv.proceed() } catch e { ... }` inside an interceptor pushes `OnBody` below `InterceptionProceed` and above the outer `InterceptionHandler`. On `Transfer::Raise(e)`:
     - `InterceptionProceed` pops its `token` from `active_continuations` and executes `continue` (propagating `Raise`).
     - `OnBody` catches `e` at the handler's frame, leaving outer `InterceptionHandler` and `InterceptionProceed` records untouched.
     - Check `fatal_fault()` (`control.rs:484-490`) so `self.interception_state.active_continuations` is also cleared if `control_stack.clear()` runs on a fatal fault.

2. `telos-core/src/vm/proxy.rs` (`activate_proxy_stub`, lines 718–819)
   - Replace synchronous `deliver_interception` and `forward_proxy_send` calls with non-re-entrant activation:
     - For `ProxyStubDelivery::Intercept`: capture `invocation`, `call`, and `capability`, compute `expected = call.exposed_result.unwrap_or(call.result_type)`, resolve live/proven handler binding, and build handler `type_environment` and `conformance_environment`. Push `ControlActivation` with `ControlPhase::InterceptionHandler { call, expected }`, `callback_floor = self.frames.len()`, `stack_base = receiver_idx`, `destination = ControlDestination::StackOperand { target_index: receiver_idx }` (or enclosing same-floor control when chaining), and `checked_return`. Replace the operand window at `receiver_idx` with `[interceptor, capability]` and call `activate_captured_binding_as_with_environment`.
     - If the handler completed synchronously without pushing a frame (`self.frames.len() == callback_floor`, such as a native handler), pop the returned value from `self.stack` and drive `step_control_transfer_above(Transfer::Returned(val), Some(callback_floor.saturating_sub(1)))` (or run the post-check immediately and pop the control) so the result lands at `receiver_idx`.
     - For `ProxyStubDelivery::Forward`: resolve target via `resolve_interception_target`, replace window at `receiver_idx` with `[target, arguments...]`, and activate the target method directly with `checked_return` attached to the pushed frame (or checked immediately if native/synchronous), with zero `run_until` or `enter_native_reentry`.

3. `telos-core/src/vm/interception.rs` and `telos-core/src/primitive/interception.rs`
   - Convert the 5 resumption primitives (`Invocation.proceed()`, `proceed(with:)`, `forward(to:)`, `forward(to:with:)`, `Proceed.call(with:)`) from legacy returning primitives to `abi = shape` (`CallOutcome::PushedFrame` / `CallOutcome::Returned`), or dispatch them directly from `activate_method` in `vm/send.rs` if avoiding a native-surface ABI change is preferred. Since `artifacts/universe.telosc` is refreshed in Step 3 anyway, `abi = shape` with `telos-native-surface-gen` is clean; verify with `telos-native-surface-gen --check`.
   - In `resume_interception_trampoline`: validate target/arguments, resolve target arm, allocate `token`, push `token` onto `active_continuations`, push `ControlActivation` with `ControlPhase::InterceptionProceed { call, token, proceed_id }`, `callback_floor = self.frames.len()`, `stack_base = receiver_idx`, `destination` = caller's operand slot (at `receiver_idx`), replace `[receiver_idx..]` with `[target, arguments...]`, and activate the target arm (`activate_method` or `ProxyStub`).
   - Handle immediate native/value return (`self.frames.len() == callback_floor`) cleanly by popping the value and completing the `InterceptionProceed` control inline, returning `CallOutcome::Returned(value)`. When a bytecode frame or inner proxy control was pushed, return `CallOutcome::PushedFrame`.
   - Keep `deliver_interception` / `resume_interception` (or thin wrappers) only if Rust unit tests call them directly, or update them to drive `run_until` only at the top-level Rust test entry point.

4. Regression tests (`telos-core/tests/core/language/typed_interception.rs`)
   - Add a 64-layer and 128-layer stacked interception test verifying target runs once, entry/exit order is exact (`2 * N` events), and execution succeeds in debug mode without host-stack exhaustion.
   - Verify an exception raised by the target and caught inside layer `k` unwinds `active_continuations` cleanly and lets outer layers complete normally.
   - Confirm the existing recursive-hash native re-entrancy limit test still triggers at depth 32.

### Step 3: Rebuild binaries, refresh Universe artifact, run full `weave` suite

```sh
cd /Users/altunhasanli/telos-lang/.worktrees/next
RUSTFLAGS='' cargo build -j 2 -p archon -p telos-cli
RUSTFLAGS='' cargo build --release -j 2 -p telos-cli
./target/debug/telos universe ensure --state packages/universe/.telos --output artifacts/universe.telosc
./target/debug/archon check --toolchain . --manifest-path packages/weave/Archon.toml --plain
./target/debug/archon test --toolchain . --manifest-path packages/weave/Archon.toml --no-run
./target/release/telos run \
  --universe artifacts/universe.telosc \
  --with-artifact packages/weave/.telos/build/debug/weave-0.1.0.telosc \
  --with-artifact packages/testkit/.telos/build/debug/testkit-0.1.0.telosc \
  packages/weave/.telos/build/debug/dev/weave-0.1.0/test-runtime.telosc
```

Then also run debug `./target/debug/archon test --toolchain . --manifest-path packages/weave/Archon.toml` to prove P10 eliminates the debug stack overflow.

### Step 4: P7 — Isolate and reconcile `weave-interception` (`Accounts` / `SavingsAccounts`)

1. Probe what type `Weave.of(target)` infers for `T` at `packages/weave/tests/src/interception_test.telos:124-125`:
   ```telos
   let target: Accounts = SavingsAccounts(rate: 10)
   let svc = Weave.of(target).with(Tracing(tracer)).build
   ```
   Check whether flow-sensitive refinement in `telos-semantic` narrowed `target` from its explicit annotation `Accounts` to `SavingsAccounts`, making `svc: SavingsAccounts::Surface` (`Site::Result = Int`) instead of `Accounts::Surface` (`Site::Result = Number`).
2. Reconcile explicitly against ratified `docs/spec/lang/dispatch/interception.md` and `telos-core/tests/core/language/typed_interception.rs::proven_site_selects_the_source_arm_in_the_surface_route`:
   - Under the ratified rule, when `S = Accounts::Surface` and the site is proven, `Site::Result = Number` and `Arm::Result = Number` (selected in `S`), while `proceed` reselects `SavingsAccounts.interest` returning an `Int` value (which refines `Number`).
   - Do not weaken `MSG-CALLER-TYPED` or silently narrow `Site::Result`. If the issue is flow narrowing overriding the binding's declared type for generic inference at `Weave.of(target)` vs `Weave.of<Accounts>(target)`, decide at the semantic layer and reconcile line 130 (`record.actual`) with the ratified spec rule explicitly (escalating if spec vs `weave` fixture intent conflicts).

### Step 5: P9 / P11 — Residual triage and focused Rust regressions

Inspect any failures remaining after Step 3 + Step 4 (check especially: attenuated proxy `Mirror.of(readonly)`, transforming proxy reflection with generic methods, `Message<TSel, A, R>` artifact parity if any `Send.erased`/`Send.exact` failure remains after G3). Add focused Rust regressions covering every repaired subsystem:
- exact variant source + artifact (`variant_construction_specializations_survive_artifact`, already added)
- rest/getter/abstract surface reflection from artifact (`rest_and_getter_surface_reflection_from_artifact`, already added)
- generic `Message<Selector, A, R>` source + artifact parity
- structural attenuation proxy surface + symbolic rest stubs
- transforming proxy stub reflection (`is_const = false`, mapped result, generic binder) + proxy stacking
- 64/128-layer interception trampoline + nested `try/catch` unwind

### Step 6: P12 — Final certification

```sh
cd /Users/altunhasanli/telos-lang/.worktrees/next
./target/debug/archon check --toolchain . --manifest-path packages/weave/Archon.toml --plain
./target/debug/archon test --toolchain . --manifest-path packages/weave/Archon.toml
RUSTFLAGS='' RUST_TEST_THREADS=2 cargo test -j 2 -p telos-compiler-artifact --test executable_image_codec_test
RUSTFLAGS='' RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core language::typed_interception
RUSTFLAGS='' RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core execution_artifact_side_tables
RUSTFLAGS='' RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core execution_impl_witness_environment
```

Confirm `telos-native-surface-gen --check` if primitive ABIs changed, verify `git status --short` and `git diff --stat` contain no debug prints or unrelated changes, and run `graphify update .` after code edits settle.
