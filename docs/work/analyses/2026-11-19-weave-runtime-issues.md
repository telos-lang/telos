# Weave runtime: open issues after consolidation, 2026-11-19

Branch `next`, worktree `/Users/altunhasanli/telos-lang/.worktrees/next`. Everything below is committed on local `next`. Nothing has been pushed.
The earlier handoff, [2026-11-19-weave-transforming-proxies-handoff.md](2026-11-19-weave-transforming-proxies-handoff.md), has the per-change detail for the semantic and lowering work. Its line "Nothing is committed" is now out of date.

Cargo rules: `-j 2`, `RUST_TEST_THREADS=2`, `RUSTFLAGS=''`, and no `cargo fmt`. The scripts are not executable, so run them as `bash scripts/test.sh …`.

## What landed on `next`

| Commit | Content |
|---|---|
| `39774045b` | `SelectorPattern.from(_)` coerces an exact selector (a `Selector` value or exact text) into the gapless single-selector pattern (`SelectorPattern::exact`). `SelectorPattern(_)` still rejects exact selectors. |
| `777c36ad2` | Runtime fixes for weave (catch semantics, checked-entry argument checks, nested-raise ownership, `argumentTypes` / `decode<B>()`, structural ADT-case `==` / `hash`, module identity equality), plus in-flight checker, metadata and compiler-artifact work from earlier sessions. Committed as found. |
| `45885794e` | Weave package fixes, Universe tweaks (`size` instead of `count`), `packages/proto` edits, and a refreshed `artifacts/universe.telosc`. |
| `2c05b8d77` | Merge of `fix/checked-dispatch-return-boundary` (`a29ca86ab`: weave probes, scripts, typed-interception plan, checked-dispatch handoff). The conflicts were all in weave and were resolved to `next`'s side. |
| `1bd6efbe8` | **History-only** merge (`-s ours`) of `worktree-agent-a9fe8925ca79a7e06` (`cd73abc06`, `0af9d355f`). None of its content is applied. See "Unported agent work". |

## Gate status

| Gate | Result |
|---|---|
| `archon check` on weave | `no errors` (also rechecked after the merges, at `1bd6efbe8`) |
| `archon test` on weave | 44 passed, 43 failed, 0 crashes (before the merges) |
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
- 6 × `Proxy.transforming could not ground its result transform at this call site` (`vm/proxy.rs`).
- 6 × `<class SurfaceCompat> does not understand 'admits(_,_,_)'`. The call is `admits(arm, required, viewer: viewer)`, so the selector should be `admits(_,_,viewer)`. Check how that call site's selector is lowered.
- 2 × `generated proxy creation has no conformance witness for intercept(around)`. The unported agent work below targets this.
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

## Open compiler and checker bugs (not fixed)

- **Checker soundness hole:** sends to members that don't exist type-check clean (`Map.insert`, `keys.at`, `Pack.count`).
- `for` over `MutMap<K,V>` inside a generic class fails publication: `contextual realization cannot lower this generic evidence shape`.
- In `Lru`, a `match` with `Option::None => return ()` gives `callable pattern variant candidate is duplicated` at publication.
- An exact `SelectorPattern` encodes as exact-selector text, so `SelectorPattern::try_decode_pattern` can't decode it back. That's fine while these patterns stay runtime-only, but it must be handled before one is written into an artifact.

## Unported agent work

`worktree-agent-a9fe8925ca79a7e06` came from the same base, `318447105`. It holds:

- `cd73abc06` `fix(core): resolve the proxy handler conformance live per send`
- `0af9d355f`: uncommitted work from that worktree, saved as found and not built.

It reworks the API to `Proxy.transforming<S, T, FA: Type -> Type, FR: Type -> Type, X>(of:via:) -> TransformedSurface<S, FA, FR>`, with an argument map, TMAP-IDENTITY, and live per-send handler conformance. `next` and weave keep `transforming<T, F, X>(target:via:)` with `RuntimeTypeRecipe` templates.

The two designs conflict in these files:

- `modules/semantic_lowering.rs`
- `vm/proxy.rs`
- `vm/interception.rs`
- `primitive/proxy.rs`
- `checker/context.rs` (two different surface-grounding helpers)

Porting it means choosing one design. Its live-conformance part likely addresses the `intercept(around)` witness failures. The commits stay reachable from `next` through `1bd6efbe8^2`.

## Cleanup done

- Removed every other worktree:
  - the agent worktree
  - two detached scratch worktrees, whose only uncommitted changes were temporary `PROBE-B3` debug prints, a refreshed artifact, and edits already present on `next`
  - one detached kilo pool worktree at `main`
  - this session's control checkout
- Deleted the local branches `fix/checked-dispatch-return-boundary` and `worktree-agent-a9fe8925ca79a7e06`. Both are fully contained in `next`.
- Kept: the primary checkout `/Users/altunhasanli/telos-lang/telos` on `main`, and all remote branches. `origin/next` is behind local `next`. `origin/tmp/full-validation-20261119` exists only on the remote.
