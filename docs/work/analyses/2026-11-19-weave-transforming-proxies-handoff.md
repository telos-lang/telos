# Handoff: `packages/weave` transforming proxies (Option A), 2026-11-19

Worktree: `/Users/altunhasanli/telos-lang/.worktrees/next`, branch `next`. Nothing is committed.
Cargo rules: run serially with `-j 2`, `RUST_TEST_THREADS=2` and `RUSTFLAGS=''`. Do not run `cargo fmt`.
Option A still applies: fix the compiler and VM so weave's idioms stay intact, and never weaken test assertions.

## Status

| Gate | State |
|---|---|
| `cargo build -j 2 -p archon -p telos-cli` | PASS |
| `archon check --manifest-path packages/weave/Archon.toml --plain` | PASS (`no errors`) |
| `archon test` semantic analysis (all 12 suites, including `transformers_test`) | PASS. The `TransformSend` constraint error and the match-coverage errors are gone. |
| `archon test` evidence layout (`canonical_image`) | PASS (fixed this session) |
| `archon test` lowering, staging, materialization | PASS (session 2: fixes 6–8) |
| `archon test` execution | **FAIL**: 0/87 runtime cases pass. See "Runtime triage". |
| core `chunk::` unit, `typed_interception`, `collections::pack`, `canonical_artifact` | See "Session 2 gate results". |
| benches, `scripts/test.sh core`, `workspace` | NOT RUN |

All temporary debug instrumentation has been removed. A grep for `TELOS_DBG` or `DBG[A-Z]` in `telos-semantic/src` and `telos-core/src` comes back empty.

## Changes made this session (all uncommitted)

1. **`telos-semantic/src/checker/call.rs`: where-clause discharge** (`discharge_generic_obligations_with_instantiation`, around L4378).
   - The trait arguments are now split in two.
   - `instantiated_args` holds the raw `materialize_type` result. It is used for `GenericConformanceKey`, which must equal the key that evidence-layout lowering in `compile.rs` forms.
   - `proof_args` is used for the proof. It applies `normalize_static_type_applications_deep`, then `collapse_idempotent_behavioral_surface`, then `normalize_projection` (only when `mentions_associated_projection`).
   - Do not expand `S::Surface::MapResults<F>` before head matching: impl heads are written over that symbolic projection.
2. **`call.rs`: `seed_conformance_inferred_generics`.**
   - A seeded binding (such as `F` in `transforming<F, X>`) now carries support and proof state equal to the conformance subject's proof state, via `add_constraint_with_support` and the new `InferenceSession::record_derived_selection` (`checker/inference.rs`).
   - Before this change the call was `Solved`, but its result was published as `Unknown(UnderconstrainedTypeVariable)`. The failure was silent, because unknown results accept any annotation.
3. **`telos-semantic/src/impls.rs`: new `reduce_mapped_rekey_result`**, applied to both returns in `check_witness_compatibility_with_visibility`.
   - Law: `<Rekey<Arm, X::MapResults<F>> as CallSite<_>>::Result` reduces to `F<<Arm as CallSite<S>>::Result>`.
   - `S` comes from Arm's own declared `CallSite`, `ArmOf` or `Intercepted` bound, and `X` must be `S` or `S::Surface`.
   - Without it, the witness plans for `Catching`, `Timed`, `Postponing` and `Quieting` were `Blocked(RecursiveFixpoint)`, because the subtype check against the opaque Rekey projection could not be decided.
   - **Spec tension:** `docs/spec/lang/dispatch/transformers.md` (XFORM-NO-REKEY) and `docs/implementation-spec/typed-dispatch/03-semantic-checker.md` plan to delete `Rekey`. This law is a documented bridge for the current Universe `TransformSend` declaration.
4. **`telos-semantic/src/checker/context.rs`: new `ground_surface_operator_receiver`**, used in `resolve_dispatch_target_with_specialization`.
   - A send on a receiver such as `C::Surface::Surface::MapResults<F>` (the result of `Weaver.transforming(...).build`) used to be `DispatchMissing`, which became `DynamicMessageSend`.
   - It now does the following:
     - collapses idempotent `::Surface`;
     - grounds `C::Surface` through `TypeHierarchy::behavioral_surface` on the **tracking wrapper** `self.hierarchy` (`self.hierarchy.inner()` has no `member_surfaces` and returns `None`);
     - re-evaluates each operator layer with `normalize_projection`;
     - dispatches through `resolve_surface_row_target`.
   - Stacked `Timed` then `Catching` grounds correctly to `Result<(value: Int, elapsed: Duration), Error>`.
5. **`telos-core/src/modules/compile.rs`: new `bind_receiver_owner_parameters_from_bindings`**, called before the slot loop in conditional-application evidence layout.
   - Receiver specialization substitutes class parameters (for example `P` of `Weaver<P>`) into the checked signature, but `CallSpecialization.bindings` holds only the callable's own generics. So the slot key `I |= Intercept<P::Surface>` never matched the binding `Tracing |= Intercept<Teller::Surface::Surface>`.
   - The helper structurally matches each slot pattern against the published binding keys. Only unbound parameters owned by the callee's declaring owner act as variables. Conflicting matches raise an error.
   - Deliberately not done: publishing `P` into `CallSpecialization`. That would also create runtime call-environment roots that could shadow the receiver instance's own `P`.

Edits from earlier sessions (V11 proxy-creation schema, metadata `Surface` nodes, VM overlay/proxy/interception, reflection natives) are unchanged. See the original handoff.

## Session 2 (2026-11-19, later): weave now builds and runs

`archon test` gets through semantic analysis, lowering, artifact staging and materialization for the first time. **All 87 runtime cases fail** (triage below). Nothing committed. Temporary debug code removed (`grep -rn DBGX telos-core/src telos-semantic/src` is empty).

Fixes this session:

6. **`telos-core/src/chunk.rs` `CheckedCallSiteSpec::from_relocated_message`** now takes the runtime typing overlay and accepts an overlay `Applied` root (new `split_overlay`). Cause of the old blocker: a checked send inside generic code has a `Template` Message recipe; artifact projection (`artifact/semantic.rs` `type_recipe`, `preserve_parameter_identity`) writes it as `AppliedStatic`, which relocation turns into an overlay node, not a pool `Base` node. `A`/`R` stay exact. Caller updated in `artifact/materialize.rs`. New unit test `checked_call_site_spec_splits_structurally_relocated_template_message`.
7. **`telos-semantic/src/checker/expression.rs` unqualified `Pack(...)` against a closed expected Pack** (`-> Pack<Int> { Pack(value) }`) reported `generic constraints conflict` (Int vs Int). **Pre-existing on clean HEAD.** Cause: the expected-result seed relates `Applied{Pack,[Es]}` to canonical `Pack{[Int]}`; after `Es := CompleteTypePack(...)` the solver-local `is_subtype` cannot equate the two forms. Fix: the existing open-remainder rule (solve from arguments first, then check against the expected type with the ordinary relation) now covers every expected `TypeData::Pack`, except when an argument is a contextual block. `call::arguments_contain_contextual_block` is now `pub(crate)`. A wrong element type is still rejected (`Pack("no")` against `Pack<Int>`).
   - `packages/weave/tests/src/support/args.telos` is back to HEAD's `Pack(value)` form (an earlier session had changed it to `Pack<Int>(value)` as a workaround). The earlier `PositionalPackView<Dynamic>` edit in `Args.first` is still in place. The previous version is saved at `/private/tmp/claude-501/-Users-altunhasanli--claude-spares-spare-UZdB3D/b5479c32-29d2-4ff9-9b4e-1a3e361a008b/scratchpad/args.telos.bak`.
   - Pure refactor: pack lowering moved into `Compiler::compile_pack_construction` (`compiler/lib/expr.rs`).
8. **`telos-semantic/src/artifact/import.rs` trait-dispatch surface check** rejected `evidenced trait dispatch unknown trait surface` for Universe `Iterate`. An artifact exports trait surfaces only for traits it owns (`export.rs` filters `owns_declaration`), so a dependency trait never has a local row. New `trait_surface_is_foreign`: the Assumed, Existential and Evidenced checks still fail closed for owned traits, and skip foreign ones. `import_callable_expression_dispatch_authority` takes a new `owned_modules` argument, built once from `module_world` rows. With no module world, the check stays strict. The evidenced error now names the trait.

### Open bugs found, not fixed (both also on clean HEAD)

- **Explicit `Pack<T>(...)` cannot lower**: `finalized executable link has no runtime read for 'Pack'`. The semantic side records no `pack_constructions` or associated row for a TypeForm-callee `MethodCall`, so the compiler falls back to a global read of `Pack`. Repro: `Self.of(_ v: Int) -> Pack<Int> { Pack<Int>(v) }`.
- **Checker accepts nonexistent methods on `Map`**: `_m.insert(1, for: 2)` on a `Map<Int, Int>` field checks clean, then fails at runtime with DNU. This is a soundness hole. Universe `Map` is an immutable `Value`; mutation lives on `MutMap`.

### Runtime triage (`archon test`, 0 passed / 87 failed)

| Count | Failure | Note |
|---|---|---|
| 31 | `generated proxy creation has no static surface: neither certified creation evidence nor a reified nominal surface` | Proxy-creation sites without certified evidence. Check `proxy_creation_sites` lowering for sites inside generic code (same Template-vs-Base relocation family as fix 6?). |
| 19 | `Map does not understand 'insert(_,for)'` / `clear` / `hasKey(_)` | **Weave source bug, needs a decision:** 17 `Map<...>()` sites mutate an immutable `Map`. Options: move weave to `MutMap`, or change Universe. |
| 12 | `checked return boundary requires unavailable runtime membership evidence` | Checked-site return boundary; compare with `typing/membership.rs` (watchlist below). |
| 6 | `Proxy.transforming could not ground its result transform at this call site` | Transforming-proxy runtime grounding. |
| 6 | `<class TypeDescriptor> does not understand 'of(_)'` | Weave uses a reflection API that Universe lacks, or it is missing. |
| 2 | `<class Pack> does not understand 'call(_)'` | `Message(for:with:)` path builds a Pack through a class-side `call`. |
| 2 | `Message.argumentTypes is not implemented yet` | VM native stub. |
| 2 | `SelectorPattern requires a selector pattern. Received exact selector.` | |
| 4 | internal errors: `specialized call selected exact(_,_,***) for exact(_,_)`, `statically exhaustive match reached runtime fallthrough`, `generated proxy handler witness does not bind the compiler-projected Site/Arm roles`, `generated proxy creation has no conformance witness for intercept(around)` | Each is a compiler/VM bug. |

### Session 2 gate results

| Gate | Result |
|---|---|
| `cargo test -p telos-core --lib chunk::` | PASS, 14/14 (includes the new overlay split test) |
| `--test core language::typed_interception` | PASS, 27 passed, 3 ignored |
| `--test core core_pack` | PASS, 5/5 |
| `--test core core_outgoing_packs` (includes `_completion`) | **FAIL**, 14 passed / 26 failed. Causes: `<class Receiver> does not understand 'call()'`, `constructor.semantic_product_missing: no canonical construction path`, `missing sequence literal lowering specification`, `Map does not understand '[_]=(_)'`, and `match.arm_redundant` on a trailing `_` after exhaustive `PositionalPackView`/`LabeledPackView` arms. None is a Pack expected-type diagnostic, so fix 7 is unlikely to be the cause. Not checked against clean HEAD. |
| `--test core modules_canonical_artifact` | **FAIL**, 24/25. `source_backed_and_artifact_backed_compiler_program_parity`: compiling Universe from source reports `associated.generic.underconstrained` for `ExactCase<Option::None, Option<T>>` (`behavior`, `concurrency.future`). Not attributed. It could come from session 1's change 2 (published inferred results). Check it against clean HEAD first. |

Disk was full during this session (about 6 GiB free after removing the scratch HEAD worktree). A clean-HEAD comparison build needs room for a second `target/`.

The full run log is in `/private/tmp/claude-501/-Users-altunhasanli--claude-spares-spare-UZdB3D/b5479c32-29d2-4ff9-9b4e-1a3e361a008b/scratchpad/weave-run.txt`.

Scratch artifact: probe project `.../scratchpad/pprobe`. The clean-HEAD worktree has been removed.

## (Resolved) send-site contract, Message root not a metadata node

- **Error:** `artifact prototype 87 send-site contract: checked caller contract Message root is not a metadata node`.
- **Source:** `telos-core/src/chunk.rs:89`, `CheckedCallSiteSpec::from_relocated_message`. The relocated `Message` construction's `type_recipe` root is not a `RuntimeTypeRef::Base { pool, node }`. It is probably an overlay or a generated ref.
- **Likely cause:** a checked caller contract `Message<Sel, A, R>` at a send on a transformed-surface receiver now has a result type `R = F<Arm::Result>` or a `Surface` row. That type either cannot be exported as an exact metadata root, or is relocated into an overlay node.
- **Steps:**
  1. Find prototype 87. Dump its owner, or print `message_construction.type_recipe` at `chunk.rs:89`. Confirm which send produces it; likely `svc.deposit(...)` in `transformers_test.telos` or a `with` site.
  2. Trace where the exact `Message` bundle is captured and relocated: `from_exact_message`, then relocation in `telos-core/src/artifact/{capture,materialize,semantic_materialize}.rs`. Check whether the `Surface`/`MapResults` result node goes into an overlay instead of a pool.
  3. Fix so the relocated root stays a `Base` metadata node, or extend `from_relocated_message` to accept the overlay form, which `split` would then need to read. Keep `A`/`R` exact; do not erase them to `Dynamic`.
- **Then rerun** `archon test` and triage runtime failures. Watchlist from the original handoff:
  - stacked transforming proxies (`transformers_test.telos:62-66`): runtime `MapResults` instantiation in `typing/environment.rs` and `inspect::surface_origin_class`, and the stub shape for proxy-of-transforming-proxy in `vm/proxy.rs`;
  - the `Postponing` closure `() -> Arm::Result` runtime membership (`typing/membership.rs` around L811);
  - `snapshot_test` `RingNode` self-reference.

## Remaining gates after weave runs

```sh
cd /Users/altunhasanli/telos-lang/.worktrees/next
RUSTFLAGS='' cargo build -j 2 -p archon -p telos-cli
./target/debug/archon test --toolchain . --manifest-path packages/weave/Archon.toml
./target/debug/archon run --toolchain . --manifest-path packages/weave/Archon.toml --example service_stack
for b in intercept_overhead dispatch_paths reflection_cost memory_churn; do ./target/debug/archon bench --toolchain . --manifest-path packages/weave/Archon.toml --bench $b; done
RUST_TEST_THREADS=2 RUSTFLAGS='' cargo test -j 2 -p telos-core --test core language::typed_interception -- --test-threads=2
RUST_TEST_THREADS=2 RUSTFLAGS='' cargo test -j 2 -p telos-core --test core modules::canonical_artifact -- --test-threads=2
scripts/test.sh core
scripts/test.sh workspace
```

Regression risk to check first in the core suites:
- Change 1 altered the conformance binding key from normalized to raw arguments. Run `typed_interception` plus any test that uses associated-projection trait arguments (`ProductKind<...>::Output`) before running the full gates.
- Change 2 publishes previously unknown results, so new type errors may appear in existing corpora.

## Regression tests to add (`telos-core/tests/core/`)

- A `TransformSend` impl whose return is written `F<Arm::Result>` (not `Rekey<Arm, T>::Result`) conforms. Pair it with a negative test: the wrong mapped result is rejected.
- `Weaver`-style `transforming<F, X>` infers `F` from the unique impl, and its result is Known. A mismatched annotation must be reported.
- A send on `C::Surface::MapResults<F>` types against the mapped row, including two stacked maps.
- A class-parameter where clause (`with<I>() where I |= Intercept<P::Surface>`) on a generic receiver lays out evidence. This covers the compile.rs matcher.
- V11 portable proxy-creation `.telosc` round-trip, `SurfaceOf`, and `TypeDescriptor#surface` / `isSubtype` / `Generated`, carried over from the original handoff.

## Probe harness (scratch)

`/private/tmp/claude-501/-Users-altunhasanli--claude-spares-spare-b8UzfX/f8649c56-5ec7-4275-9eb1-b4e9573ccc4c/scratchpad/wprobe` is a copy of `weave/src` with an `examples/probe.telos` entry. Run it with:

`./target/debug/archon run --toolchain . --manifest-path <that>/Archon.toml --example probe`

Its `src` is a copy, so re-copy `packages/weave/src` after any weave edits.
