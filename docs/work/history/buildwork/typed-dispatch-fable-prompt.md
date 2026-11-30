# Fable prompt: finish typed dispatch and interception, real Proxy and Capability, typed universe

Paste everything below the line into a fresh Fable session opened on the `next` worktree.
Fill in the `Answer:` lines in section 1 first. Any left as `UNSET` block the phases they gate.

---

You are finishing the typed dispatch and interception system of Telos, a Smalltalk-style language implemented in Rust (compiler, bytecode VM, and a universe library written in Telos itself). Five earlier passes got message construction, result checking, and the `Invocation`/`Proceed` natives working. What is left is the part that makes interception real: today `Proxy` and `Capability` return their target unchanged, so nothing is ever intercepted or attenuated, and the universe source still declares about 300 members as `Dynamic` where a real type could be written.

Your job has four outcomes, in this order of importance:

1. A law-by-law account of what the dispatch and interception specs require versus what the tree does.
2. Real `Proxy` synthesis (stubs, interception delivery, transforming proxies) and real `Capability.attenuate` (closed-surface proxy).
3. The remaining `Message` gaps closed.
4. `Dynamic` replaced by a specific type everywhere one can be declared, with every remaining `Dynamic` justified in writing.

This is several days of work across the checker, lowering, VM, and universe source. Work phase by phase, keep the tree building after every phase, and report at each phase boundary. A phase that ends with an honest "blocked here, because X" is more useful than one that papers over a gap.

## 1. Decisions the user owns

These are not yours to make. Each has a `Gates:` line. If an answer is `UNSET`, do not start the gated work and do not pick an option yourself; do everything that is not gated, then stop and ask. The "planner's suggestion" lines are input for the user, not instructions for you.

**D1. Interception names.** Three vocabularies exist (table in section 5). Choose one for the interceptor trait and method, the transformer trait and method, and the proxy constructor.
- Options: (a) universe source as it stands: `Intercept<S>` / `intercept(around:)`, `TransformSend<S,T>` / `transformSend(around:)`, `Proxy(of:via:)`. (b) spec: `InterceptSend<S>` / `interceptSend(around:)`, `Proxy(for:via:)`. (c) old tests: `Interceptor<S>` / `around(_:)`, `Proxy.of(_, via:)`.
- Planner's suggestion: (a), since the source reflects the newest passes and the verb-plus-label style of the pass-5 renames. It leaves one asymmetry the user may want fixed: `Intercept` next to `TransformSend`.
- Gates: phases 1, 3, 4.
- Answer: UNSET

**D2. Typed reflective send.** The spec says the only reflective form is `perform<C>(_ selector: C::Sel, ***arguments: C::Arguments) -> C::Result where C |= Call<Self>`. The source has the erased `send(_ selector: Dynamic, ***args: Dynamic) -> Dynamic` plus `send(message:)`. Only one positional form can exist, because of selector shadowing.
- Options: (a) restore the typed form (state the name: `perform` or `send`) and remove the erased one. (b) keep the erased form as a documented `Dynamic` boundary and amend the spec.
- Planner's suggestion: decide after the phase 0 report, which will say whether `Call<Self>` evidence is actually derivable at reflective call sites. If it is not, (a) is not implementable yet.
- Gates: the `Any.send` sites in phase 5 and the matching spec edit. Nothing else.
- Answer: UNSET

**D3. Catchable `TypeError`.** User code cannot catch the structured `TypeError`: the module `universe.diagnostic.type_error` is private. Note that `docs/work/history/buildwork/ratified/errors.md` (around lines 136–162) already specifies `data TypeError(...)` with `impl Error for TypeError`. Check whether the tree matches that ratified text before treating this as open; if the ratified doc settles it, say so and follow it.
- Options: make it conform to `Error`, export it from `universe.diagnostic`, or both.
- Planner's suggestion: both, following the ratified doc.
- Gates: the catchability item in phase 2 and the `decode` acceptance test that catches a `TypeError`.
- Answer: UNSET

**D4. Prelude policy for source-only types** (`ArgumentError`, `KeyError`, `TypeError`, `Some`/`None`, `Attribute`, …).
- Planner's suggestion: no prelude change in this run; tests and spec examples import explicitly.
- Gates: nothing. If `UNSET`, use explicit imports and do not touch `prelude.rs` policy.
- Answer: UNSET

**D5. Ratify `docs/decisions/proposed/typed-dispatch-native-binding-renames.md`?** The renames are already in the source (`send(to:)`, `Message(for:with:)`, `call(with:)`, `freeze`, …).
- Gates: switching spec text to the renamed forms in phase 1, and moving the TDR out of `proposed/`.
- Answer: UNSET

**D6. Carried over, out of scope:** sealing scope for `Function`, inherited-requirement witnesses end to end (`IndexMut`), a synthesized `Narrow` witness for `TestOf<B>`. Do not work on these. If one turns out to block a phase, stop and report which and why.

## 2. Ground rules

- **Worktree:** `/Users/altunhasanli/telos-lang/.worktrees/next`, branch `next`, HEAD `22562d09b`. Run everything from this directory.
- **The tree is dirty on purpose.** 66 paths are modified and uncommitted, `telos-core/src/universe/primitives.rs` is deleted, and the TDR above is untracked. That is the work of passes 4–5. Do not revert, reset, or clean any of it.
- **Do not commit, push, or stash.** The stash stack is shared with other worktrees and sessions. If you want a checkpoint, ask.
- **Cargo:** always `-j 2` and `RUST_TEST_THREADS=2` (never more than 4). **Never run `cargo fmt`**; it rewrites about 200 unrelated files.
- **Rustdoc is mandatory:** `//!` on every module, `///` on every public item including fields and variants. Errors use `thiserror`.
- **Design records:** a design you and the user agree on goes into a new, concise spec under `docs/work/history/buildwork/ratified/`, not into a proposal document. Do not create other planning or analysis files beyond the deliverables this prompt names.
- **Do not chase old failures.** The test suites have many failures that predate this work. Fix one only if it blocks a phase.
- **Keep working while long commands run.** Start builds and test runs in the background and continue reading or editing.
- **Do not use `pkill`.** Other sessions share this machine.
- **zsh:** unquoted globs such as `--include=*.rs` fail with "no matches found" (quote them), `$VAR` lists do not word-split (use arrays), and a bare `====` in a command aborts it.

### Commands

| Purpose | Command |
|---|---|
| Build | `cargo build -p telos-cli --bin telos -j 2` |
| Run a file | `perl -e 'alarm 280; exec @ARGV' ./target/debug/telos dev run <file>` (macOS has no `timeout`) |
| Refresh the universe artifact | `cargo run -q -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc` |
| Core tests | `scripts/test.sh core` (refreshes the artifact itself) |
| Language corpus | `cargo test -p telos-core --test language-corpus -j 2 -- corpus::<label>` |
| Chosen corpus fixtures | prefix with `TELOS_CORPUS_CASE=substr1,substr2` |
| Semantic tests | `cargo test -p telos-semantic --test semantic -j 2 -- <path>` |
| Regenerate native surface | `cargo run -p telos-native-surface-gen -- --root .` |

Things that will otherwise cost you time:

- `dev run` takes about **80 seconds** per run because it compiles the universe from source. A background run that looks hung usually is not. Edits to universe `.telos` files take effect without a Rust rebuild.
- A corpus label stops at its **first** failing fixture. Use `TELOS_CORPUS_CASE` to reach the ones behind it.
- After adding, renaming, or removing a `native` member in `.telos` or a `#[telos_native_macros::primitive(...)]` in Rust, regenerate the native surface (`telos-native-surface/src/generated.rs`, currently 490 entries). Source natives and Rust primitives must match one to one.
- In the semantic test harness, `single_module_input` does not check module-function bodies. Use class methods and `callable_analyses`, as `impls/bodies.rs` does.
- The control probe is `docs/tasks/evidence/imported/audit/type-system-2026-11-14/probes/ctl-run.telos`. It must print `3` and exit 0. This prompt calls that "the control run".

### Baseline: capture it yourself, first

No usable test baseline exists, because at the HEAD commit the universe build itself fails; only the dirty tree builds. So before editing anything:

1. Run the control run and confirm it prints `3`.
2. Run `scripts/test.sh core` in the background and save the list of failing test names to a file in your scratch directory.

The last recorded numbers (before the pass-4/5 fixes) were lib 416 pass / 20 fail and `tests/core` 645 pass / 470 fail, so expect a large failing set. Your acceptance criterion is "no test fails at the end that passed in your own baseline", checked by diffing name lists. If the control run does not print `3` at the start, stop and report; do not try to repair the baseline.

## 3. What works and what does not

Read `docs/work/history/buildwork/typed-dispatch-handoff.md`, sections "Pass 4" and "Pass 5", before anything else. Earlier sections are history.

**Working (passes 4–5):**
- `Message<TSel, A, R>(for:with:)` is a source member that checks shape through the internal native `Message.rawShapeAgrees(_,_)` and returns `Result<Message, ArgumentError>`. It is a source member because the data constructor fixes the exact specialization from the caller's generic environment, which a native class-side constructor cannot see.
- The result check (DSP-RESULT-EXPECTS) in `Message#send(to:)` and `Any#send(message:)`: a non-member raises `TypeError(site: Result(selector))`.
- `Message.expects`, and `Message.assigned` for `Setter` and `SubscriptSet`.
- The `Invocation` natives (`arguments`, `typeArguments`, `message`, `proceed`, `proceed(with:)`, `forward(to:)`) and `Proceed.call(with:)`.
- The binding renames listed in the proposed TDR.

**Not working:**
- `Proxy(of:via:)` and `Proxy.transforming` both return `target`. No proxy type is generated, no stubs exist, no cache exists.
- `MethodKind::ProxyStub` activation is a hard error at `telos-core/src/vm/send.rs:936`: "ProxyStub runtime metadata reached activation before proxy instance synthesis was linked".
- `Capability.attenuate` returns `value`. Nothing in `telos-semantic` knows `P::Surface::Closed`; only the row tails `SurfaceRowTail::Closed/Open` in `types/artifact.rs` exist.
- `Message.argumentTypes` and `Message.decode<B>()` return "not implemented". Both need exact complete-pack projection.
- `Message(for: s, with: p)` without explicit type arguments gives `type.generic.underconstrained`; the spec (MSG-OF-CHECKED) says `R` defaults to `Any`.
- Compiler-derived evidence is thin. A grep across `telos-semantic` and `telos-core` finds `Responds` and `Accepts` in one file each, `Understands` in 3, `Rekey` in 4, `Intercepted` in 7, `CallKey` in 12, `Applies` in 20. Treat every derivation as unverified until you have seen the code that produces it.
- `proxy.telos` cites `docs/work/history/buildwork/ratified/typed-interception.md`, which does not exist. The spec is `docs/spec/lang/dispatch/typed-interception.md`.

**Known nearby bugs, not yours unless they block you:**
- In a fiber, `try(with:)` reports a captured not-understood error as class `Error`, not `MessageNotUnderstood`.
- `Symbol("add(_,_)")` gives `ArgumentMismatch` in `telos-semantic/tests/semantic/capabilities/dynamic_boundaries.rs`.
- `let h: Int = <Dynamic>` does not narrow `h` for later arithmetic. This one matters in phase 5: tightening a type can surface it.
- `reflection_generic_method_table_resolve.telos` fails with "metadata export error: non-exportable internal form".

## 4. Code map

| Area | Where |
|---|---|
| Normative specs | `docs/spec/lang/dispatch/`: `typed-dispatch.md`, `typed-interception.md`, `route-sets.md`, `surfaces.md`, `selectors.md`, `typed-dispatch-breadcrumbs.md` (alternate source sketches) |
| Related ratified docs | `docs/work/history/buildwork/ratified/`: `methods.md`, `reflection-authority.md`, `reified-types.md`, `families.md`, `errors.md`, `core-errors.md`, `final-members.md` |
| Capability background | `docs/work/history/buildwork/arch/dispatch-reflection/typed-interception-capability-amendment.md` (architecture note, not normative) |
| Dispatch traits, `Invocation` | `packages/universe/src/callable/dispatch.telos`: `Behavioral` (`Surface`, `Associated`), `Protocol`, `CallShape`, `Responds`, `Understands`, `Accepts`, `Applies`, `intrinsic type CallKey`, `Call<S>`, `Intercepted<S>`, `intrinsic type Rekey<C,T>`, `Intercept<S>`, `TransformSend<S,T>`, `primitive class Invocation<S, Site, Arm>` |
| `Proceed`, `Function` | `packages/universe/src/callable/function.telos` |
| `Message` | `packages/universe/src/message.telos`, `telos-core/src/primitive/message.rs`, `telos-core/src/vm/message.rs` |
| `Proxy`, `Capability` | `packages/universe/src/proxy.telos` (30 lines, identity stubs) |
| `Any` (send, doesNotUnderstand) | `packages/universe/src/any.telos`, `telos-core/src/primitive/object.rs` |
| Interception runtime | `telos-core/src/vm/interception.rs`: `capture_intercepted_call`, `deliver_interception`, `interception_call`, `capture_proceed`, `interception_message`, `check_interception_value`, `resume_interception`, `call_key_selector_binding`. Natives in `telos-core/src/primitive/interception.rs` |
| Proxy stub method kind | `MethodKind::ProxyStub` and `ProxyStubRuntimeSpec` in `telos-core/src/method/`; activation in `telos-core/src/vm/send.rs` |
| Runtime type tests | `telos-core/src/typing/membership.rs` (`reflected_value_membership`, `value_satisfies_reified`); structured errors in `telos-core/src/vm/adt.rs` (`route_type_error`, `result_type_error`) |
| Checker | `telos-semantic/src/checker/{expression,session,signature}.rs`, `types/annotation.rs`, `core_surface/identity.rs` (`CoreDeclarationIds`), `prelude.rs` |
| Lowering | `telos-core/src/modules/semantic_lowering.rs`: `forwarding_antecedent_recipe`, `require_concrete_antecedent_slots`, `project_send_site_contract`, `MESSAGE_COMPONENT_COUNT = 2` |
| Tests | `telos-core/tests/core/language/typed_interception.rs` (3 tests, stale API), corpus `telos-core/tests/fixtures/language/{dispatch,messages,reflection}` |

## 5. Naming drift to settle (D1, D2, D5)

| Concept | Spec | Universe source | Rust tests |
|---|---|---|---|
| Interceptor | `InterceptSend<S>` / `interceptSend(around:)` | `Intercept<S>` / `intercept(around:)` | `Interceptor<S>` / `around(_ inv:)` |
| Transformer | `TransformSend` in one place, `Transform` / `Transformer` in others | `TransformSend<S,T>` / `transformSend(around:)` | none |
| Proxy constructor | `native Self<T,I>(for target:, via:)`; prose says `Proxy.of` | `Self<T,I>(of target:, via:)` | `Proxy.of(Target(), via: gate)` |
| Module | none | `universe.callable.dispatch` | `universe.type.dispatch` (stale) |
| Typed reflective send | `perform<C>(…) -> C::Result where C |= Call<Self>` | erased `send(_ selector: Dynamic, ***args: Dynamic) -> Dynamic`, plus `send(message:)` | none |
| Erased message send | `Message#sendTo(_)` | `Message#send(to:)` | none |
| doesNotUnderstand | `doesNotUnderstand<A, R>(_ message: Message<A, R>)` | `doesNotUnderstand<TSel <: Selector, A <: Pack<***: Any>, R>(_ message: Message<TSel, A, R>) -> R` | none |
| `Invocation.selector` | `const selector -> Site::Sel` (breadcrumbs) | `selector -> Selector { self.message.selector }` | none |

The last row is a bug, not only a naming question: the source getter materializes the `Message`, which violates INT-MESSAGE-LAZY. Fix it in phase 3 regardless of the naming answers.

## 6. Phases

### Phase 0: analysis, no code changes

Produce the gap table before touching source. This phase runs regardless of section 1.

- Capture the baseline (section 2).
- For every law ID in the dispatch specs, give a status: **done** (cite the code and a test), **partial** (say what is missing), **missing**, or **not checked** (for laws outside this work). The families are `INT-*` (22 laws), `DSP-*`, `MSG-*`, `PROXY-AUTHORITY`, `PROXY-EXACT-GENERATED`, `FIN-*`, `REFL-NO-UNWRAP`, `REFL-VIEWER`, `WORLD-PROXY-SHAPE`, `WORLD-PROCEED-LIVE`, and the `ROUTE-*` laws that interception touches (at least `ROUTE-STUB-ENTRY`, `ROUTE-FINAL-STUB`, `ROUTE-REKEY`, `ROUTE-TRANSFORM-KEYS`, `ROUTE-TARGET-RESELECTS`, `ROUTE-FORWARD`, `ROUTE-CALLER-KEY-PRESERVED`, `ROUTE-PERFORM`). `route-sets.md` has well over a hundred `ROUTE-*` laws; you do not need to audit the ones unrelated to stubs, rekeying, forwarding, and reflective send. Note that the capability section of the spec has no law-ID prefix of its own; list its requirements by quoting them.
- For each kind of compiler-derived evidence (`Responds`, `Understands`, `Accepts`, `Applies`, `Call`, `Intercepted`, `Rekey`, `T::Surface`, `P::Surface::Closed`), state whether the checker produces it, where, and whether lowering consumes it. Prove each claim with a small probe or an existing test, not by reading names.
- Check whether the tree matches `docs/work/history/buildwork/ratified/errors.md` on `TypeError` (D3).
- State what D2 option (a) would need that does not exist yet.

**Deliverable:** the gap table and evidence table, written to `docs/work/history/buildwork/typed-dispatch-gap-table.md` and summarized in your report. **Then stop and report** if any decision whose gate you would hit next is `UNSET`. With D1 `UNSET` that means stopping here.

### Phase 1: settle names (gated by D1; spec text also by D5)

- Apply the D1 names consistently to the spec, the universe source, `core_surface/identity.rs` and `telos-native-meta/src/universe.rs` identity paths, the tests, and the TDR.
- Rewrite `telos-core/tests/core/language/typed_interception.rs` and the corpus fixtures to the final API and the real module path `universe.callable.dispatch`.
- Fix the dangling citation in `proxy.telos`.
- If D5 is answered yes, switch spec text to `send(to:)` and `Message(for:with:)` and move the TDR out of `proposed/`.

**Done when:** a grep for every retired name finds nothing in specs, source, or tests; the control run prints `3`; the two non-proxy tests in `typed_interception.rs` are in the state they were in your baseline or better.

### Phase 2: finish `Message`

- `Message.argumentTypes` and `Message.decode<B>()` with exact complete-pack projection. A mismatched slot raises `TypeError(site: Argument(selector, slot))`.
- `R` defaults to `Any` when `Message(for:with:)` is called without explicit type arguments (MSG-OF-CHECKED).
- Catchable `TypeError`, per D3.

**Done when:** tests cover `argumentTypes`, a successful `decode`, a `decode` that raises the argument-slot `TypeError` and (if D3 allows) is caught by user code, and the `R` default.

### Phase 3: proxy synthesis (gated by D1)

This is the core of the job. Build it in this order, getting a test green at each step before moving on.

1. **Generated proxy type.** One stub per routable exact entry and one per rest clause (INT-STUB-PER-ROUTE, PROXY-EXACT-GENERATED).
2. **Type cache** keyed on the requested surface, viewing authority, stub shape, synthesis mode, and world inputs (WORLD-PROXY-SHAPE).
3. **Activation.** Replace the hard error in `send.rs` by linking `ProxyStub` activation to `capture_intercepted_call` and `deliver_interception`. At this point the end-to-end test should pass.
4. **The rules a proxy must honor.** Each needs its own test:
   - final members bypass interception (FIN-NOT-INTERCEPTED);
   - sacred selectors are never stubbed, and `is` and `===` act on the proxy itself;
   - a miss raises `MessageNotUnderstood` with the proxy as receiver;
   - stacked proxies run in the specified order;
   - the call site's module is passed as viewer (PROXY-AUTHORITY);
   - reflection does not unwrap (REFL-NO-UNWRAP, INT-INVOCATION-NO-UNWRAP);
   - the result is typed as the surface (INT-RESULT-IS-SURFACE);
   - the `Message` is materialized only on demand (INT-MESSAGE-LAZY), including the `Invocation.selector` fix from section 5;
   - a non-escaping no-op interceptor allocates nothing (INT-NONESCAPE-VIRTUAL, INT-ESCAPE-PROMOTE).
5. **`Proxy.transforming`** with `Rekey` and FIN-TRANSFORM-PRESERVES.

If the zero-allocation path cannot be reached without a larger VM change, implement the semantics correctly first, measure, and report the gap instead of faking the law.

**Done when:** `proxy_of_delivers_calls_to_the_interceptor`, in the final API, passes with result `8` and call count `1`; each rule above has a passing test or is reported as not met with the reason.

### Phase 4: `Capability.attenuate` (gated by D1)

- The checker learns `P::Surface::Closed`.
- `attenuate` builds a closed-surface proxy that stubs only `P`'s non-universal entries. An omitted selector reaches the terminal miss. Universal `Any` operations act on the proxy.

**Done when:** a test shows a selector outside `P` raising `MessageNotUnderstood` with the proxy as receiver, a selector inside `P` reaching the target, and a universal operation acting on the proxy. Also a checker test showing that a call to an omitted selector on the attenuated type is rejected statically.

### Phase 5: replace `Dynamic` with real types

About 300 lines in `packages/universe/src` mention `Dynamic`. The heaviest files are `collection/bytes.telos`, `string.telos`, `text/substring.telos`, `tuple.telos`, `pack.telos`, then `concurrency/{subscription,fiber,future}.telos`, `collection/list.telos`, `callable/family.telos`, `any.telos`. Recount at the start and record the number.

Work in batches by pattern, in this order (cheapest and safest first). The "direction" is a starting hypothesis; confirm each against the spec before applying it.

| # | Pattern | Direction |
|---|---|---|
| 1 | Equality: `==(_ other: Dynamic)` and `!=`, about 48 sites | `Any`. The `Eq` trait already says `==(_ other: Any) -> Bool`, so the implementations disagree with the trait. `any.telos` lines 19 and 25 are `const native`; their Rust `types =` contracts change too. |
| 2 | Reflection and object model | `Any.understands` / `respondsTo` / `methodFor` take `Selector`; `methodFor` returns an `Option`; `Behavior.superclass` returns `Option<Behavior>`; type `Behavior.>>`, `attributes`, `attributesOfType`, and `Object.name`, `rawAttributes`, `attachAttribute`, `freezeAttributes`, `invariantEnter/Exit`. |
| 3 | Subscripts `[_ index: Dynamic] -> Dynamic` in string, list, tuple | Typed route arms (`Int` to element, `Range` to slice), which `route-sets.md` supports. |
| 4 | Text pattern parameters in `string.telos` and `substring.telos` (`find`, `contains`, `split`, `replaceAll`, `startsWith`, `stripPrefix`, …, and the `_pattern` field) | A pattern protocol or union, or typed overload arms. Pick one design for all of them and record it. |
| 5 | Concurrency state: `Option<Dynamic>` fields in `subscription`, `fiber`, `future`; `flush -> Future<Dynamic>` | Generic parameters or concrete subscription types. |
| 6 | Internal raw natives (`rawAt`, `rawSet`, `rawCount`, `rawPositionalAt`, `rawLabeledValueAt`, …) | `T` where the owner is generic. Pack accessors may stay `Dynamic`: a heterogeneous pack has no single element type. |
| 7 | Callable surfaces in `function.telos`, `closure.telos`, `family.telos` | Type through `CallShape` (`Arguments` / `Result`) or `Closure<Args, R>`. This is the largest batch and depends on phases 3–4 being sound. |
| 8 | True boundaries | Keep: `type/boundary.telos` `Boundary { Dynamic }`, doesNotUnderstand and `Message` internals, and the erased `Any.send` unless D2 says otherwise. |

Rules for every batch:

- Changing the types of a `native` or `primitive` member means changing the Rust `#[primitive(..., types = "...")]` contract and regenerating the native surface. A source `native` member may add its own `where` only when the native row has none (`signature.rs`, `source_only_narrows_unconstrained_native`).
- After each batch: control run, then the affected corpus labels. If a batch breaks universe checking and you cannot fix it within the batch, back that batch out and record why; do not leave the universe failing to build.
- Write the rule for when `Dynamic` is legitimate, plus a table of every kept site with a one-line reason, to `docs/work/history/buildwork/ratified/dynamic-boundaries.md`.

**Done when:** every remaining `Dynamic` in `packages/universe/src` appears in that table, and the control run prints `3`.

### Phase 6: clean up and verify

- Remove the debug hooks: `TELOS_DEBUG_MATCH` and `TELOS_DEBUG_SKIP_MATCH` in `telos-core/src/modules/canonical_universe.rs` (around lines 331, 349, 570), and the `#[track_caller]` plus `DEBUGLOWER` print in `semantic_lowering.rs` `require_concrete_antecedent_slots` (around line 6236). **Keep** `TELOS_CORPUS_CASE` in `telos-core/tests/support/mod.rs`; it is a wanted test filter, not a debug hook.
- Update the specs and the TDR to match what was built. Update the gap table to its final state.
- Run `scripts/test.sh core`, `scripts/test.sh workspace`, and the native-surface generator in check mode. Diff the failing-test list against your baseline.

## 7. Acceptance for the whole job

- `proxy_of_delivers_calls_to_the_interceptor` passes in the final API: result `8`, calls `1`.
- A capability test shows an omitted selector raising `MessageNotUnderstood` with the proxy as receiver.
- A `decode` test shows the argument-slot `TypeError`.
- The control run prints `3`.
- No test fails that passed in your phase 0 baseline.
- Every `Dynamic` left in the universe source is listed with its reason.
- The debug hooks are gone, rustdoc is complete on everything you added, and `cargo fmt` was never run.

## 8. Pitfalls already hit

- **Stale identity paths fail silently.** When a universe module moves or a declaration is renamed, `CoreDeclarationIds` (`telos-semantic/src/core_surface/identity.rs`) and `UniverseKey` (`telos-native-meta/src/universe.rs`) paths that no longer match the source give "X is not registered" at runtime, not at build. Check both after every rename in phase 1. `PackageOrigin` currently points at a file that does not exist.
- **Variant lookup depends on selector form.** Payload variants are keyed by method selector, nullary ones by getter, labeled-payload ones by label slots. Use `universe_variant_id_with_arity` or the `variant_id` fallback in `route_reflection.rs`.
- **Native class-side calls do not receive explicit type arguments.** Anything that needs the caller's generic specialization must be a source member, or lowering must pass the environment. This is why `Message(for:with:)` is a source member, and it will apply to `Proxy(of:via:)` too.
- **Tightening a type can expose the `let h: Int = <Dynamic>` narrowing bug** listed in section 3.

## 9. Reporting

At each phase boundary, report in this shape, briefly:

- what now works, with the test names that prove it;
- what you tried that did not work, and why;
- what is not done or not verified, stated plainly;
- any decision you need from the user, phrased so it can be answered in one line.

Report test results as they are. If something fails, say so and quote the decisive line. If you skipped a step, say that. Do not describe a law as satisfied without a test that exercises it.
