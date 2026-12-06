# Inherited `weave` probe catalog

> This catalog is inherited from `packages/weave`. Its dated observations and
> outcomes describe the original package only; no probe has been run against
> the `weave-composable-api` namespace copy.

Small Telos programs inherited from the original `weave` package reproduce
historical issues in that package. They exist so the next person can re-test a
blocker in minutes after an upstream change, instead of re-deriving it. Every
probe records the question it asks and what a healthy result looks like.
**Historical results below are primarily from 2026-11-19.** They are forensic
evidence about the original package, not a status ledger for this copy. On
2026-11-22 `feat-attributes` gained portable
`PortableProxyCreationSiteV1` projection/materialization and source-free executable attribute
relocation as part of ATTR001.C1.P7, so the old "generated proxy cannot be written into an artifact"
Blocker 1 diagnosis is **SUPERSEDED**. Re-run `scripts/probe.sh` before acting on any remaining row.

## Quick start

Run from anywhere in the repository. Cargo is limited to `-j 2`; never run `cargo fmt`.

```sh
packages/weave-composable-api/scripts/probe.sh tools              # rebuild archon + telos, refresh the Universe artifact
packages/weave-composable-api/scripts/probe.sh check              # lib + inferred @test/@example/@bench targets, tallied by cause
packages/weave-composable-api/scripts/probe.sh attribute-negative # assert all declaration-attribute rejection diagnostics
packages/weave-composable-api/scripts/probe.sh list               # the probes
packages/weave-composable-api/scripts/probe.sh probe selector_literal
packages/weave-composable-api/scripts/probe.sh probe runtime_smoke --run
```

`probe.sh probe <name>` copies `weave-composable-api` to
`$WEAVE_COMPOSABLE_API_PROBE_DIR` (default `$TMPDIR/weave-composable-api-probe`),
installs `probes/<name>.telos` into a transient scratch-only `probe` example target, and checks (or with `--run`, runs) it. The canonical package manifest remains attribute-driven; the real package is never touched, and probes are not permanent package targets.

**Current mode (default).** Scratch probes preserve the real `Proxy(of: …, via: …)` construction
path. The legacy `Proxy.of(...)` shadow rewrite is retained only for historical reproduction via
`--legacy-proxy-shadow`; it must not be used for current health claims. `--keep-proxy` remains a
compatibility no-op for older invocations.

## Independent composition gate (2026-12-06)

Run `python3 packages/weave-composable-api/scripts/check/composition_core.py`
from the repository root. Both ordinary explicit-source composition and nested
mapped output composition passed after artifact publication. The full-package
`composition` probe still depends on the canonical publication repair documented
in [the implementation checkpoint](../docs/COMPOSABLE-API-IMPLEMENTATION.md).

## Results

| Probe | Observed | Verdict | Owner |
|---|---|---|---|
| `proxy_creation --run` | 2026-11-19 failure predates executable schema support for portable proxy-creation rows; current branch now projects and materializes `PortableProxyCreationSiteV1` | **SUPERSEDED — re-run** | `telos-core` / P7 |
| `selector_literal` | 2 errors: `#square(_)` has type `Symbol`, required `Selector` | Blocker 2 | compiler |
| `transform_send` | 2026-11-19, after the XFORM migration: `AsAlias`, `AsClass` and `Concrete` all pass (`no errors`). Before it, the Rekey-shaped heads `TransformSend<S, S::Surface::MapResults<F>>` were rejected; the uniform `TransformSend<S, Same, FR>` head has no projection of `S` | Blocker 3 resolved for transformers | `telos-semantic` |
| `reroute` | `Proxy(of:)` accepts `Plain`, `Generic<Svc::Surface>`, `Generic<Svc::Surface::Surface>`; `Weave.of(x).with(…)` accepts only `Plain` | Blocker 3, same family | `telos-semantic` |
| `dynamic_send` | 3 errors: a `Dynamic` binding is still checked statically | Blocker 4 | spec ruling |
| `rest_call` | `whole(*values: Pack<*: Int>)` rejected, `element(*values: Int)` and the proxied call accepted | Fixed in weave | weave |
| `runtime_smoke --run` | `typedescriptor`, `mutmap`, `mirror`, `zero-layer` pass; every `descriptor-eq*` line FAILS | Blocker 5 | `universe` / VM |

## Declaration-attribute negative regression gate

`scripts/probe.sh attribute-negative` runs the declaration-attribute configuration probes in
scratch-package mode with real proxy syntax and **asserts the attribute-owned diagnostic substring** rather than only
checking that compilation fails. It covers positive-domain rejection for `@lru`, `@retry`,
`@metered`/`@quota`, `@circuitBreaker`, and `@rateLimit`, the explicit `@lru` setter rejection, plus
the illegal-target diagnostic for `@cached`. This is an intended package-copy
regression command; it has not yet been run against `weave-composable-api`. The
individual probe files remain useful for reproducing one diagnostic in isolation.

## Benchmark run note — 2026-11-20

This section records the **historical manifest-benchmark topology** that W30 has now removed. Current package benchmarks are static testkit `@bench` registrations selected through `archon bench --tests`.

- Running `archon bench --bench intercept_overhead` in the package world emitted
  `dispatch_paths` rows first. The compiled artifact contained all four benchmark modules, and
  their module initializers ran in dependency order. This mixes benchmark workloads and invalidates
  timings attributed to the selected target. The measurements in `../BENCH-RESULTS.md` use a
  temporary package copy exposing one benchmark module at a time.
- `reflection_cost` reached `TypeDescriptor.reflect<Map<String, List<Int>>>` and failed at runtime:
  `generic type T cannot be reified exactly: Blocked(UndeclaredHead(... universe::traits::Hash ...))`.
  The row has no timing result; later rows were measured in an isolated reduced run that omitted only
  this failing case. The full timings and sample sizes are in `../BENCH-RESULTS.md`.

The old expectation that every original-package target fails behind proxy lowering is historical.
`probe.sh check` operates on `weave-composable-api`; until it is run, no current
package-copy status is established.

## Historical Blocker 1: generated proxy artifact portability — SUPERSEDED

The following investigation records the 2026-11-19 failure. It is retained for historical context,
but its central diagnosis is no longer current: executable prototype schema support now carries
proxy-creation rows through projection and materialization. Re-run the probe before assigning any
remaining failure to this cause.

At the time of the original investigation, `archon build`, and every Archon target that depended
on the weave library, failed with `ExecutableProjectionError::UnportableProxyCreation`. `Weaver.with` and `Gate` create proxies, so the
library cannot lower; the weave tests, example and benches therefore never reach semantic analysis,
which is why `check --test` reports a single error.

**Where.** `telos-core/src/artifact/project.rs:105-111`. Projection of a chunk to its portable row
fails closed when `chunk.proxy_creation_sites` is non-empty (comment: "Dropping it would turn every
creation into a runtime failure").

**What a creation site holds.** `ProxyCreationSpec` (`telos-core/src/modules/semantic_lowering.rs`,
`pub struct ProxyCreationSpec`) has three parts, and each already has a portable counterpart:

| Part | Type today | Portable form that already exists |
|---|---|---|
| `selectors: Option<Box<[Box<str>]>>` | strings | plain data |
| `handler: Option<InterceptionHandlerInvocationSpec>` (`kind`, `handler_invocation: TraitInvocationSpec`, `ground_bindings`: two `StableTypeParameterRef`) | compiler form | `PortableTraitInvocationV1` (`artifact/semantic.rs:1042`, `trait_invocation`) and its materializer (`semantic_materialize.rs:526`); `ExecutableTraitInvocationSpec` / `ExecutableInterceptionHandlerSpec` in `chunk.rs:121-202` |
| `transform: Option<RuntimeTypeRef>` | compiler form | `PortableRuntimeTypeRecipeV1` (`artifact/semantic.rs`) |

`send_site_contracts` already follow the needed pattern end to end (`PortableSendSiteContractV1`,
projected in `semantic.rs`, rebuilt in `artifact/materialize.rs:571`).

**Why it is not just a codec row.** The VM reads the *compiler* form: `chunk.proxy_creation_sites` is
`HashMap<usize, Arc<semantic_lowering::ProxyCreationSpec>>` (`chunk.rs:596`) and
`vm/proxy.rs:152,197,210,421` consume it, converting with `ExecutableInterceptionHandlerSpec::from_semantic`
at use. A materialized artifact has no compiler form to hand back.

**Fix sketch (outside weave).** (1) Add `ExecutableProxyCreationSpec { selectors, handler:
Option<ExecutableInterceptionHandlerSpec>, transform: Option<RuntimeTypeRecipe> }` with a
`from_semantic`, and switch `Chunk.proxy_creation_sites` and the four `vm/proxy.rs` sites to it.
(2) Add `PortableProxyCreationSiteV1` keyed by instruction index, reusing the trait-invocation and
type-recipe rows; bump the executable schema as `capture.rs:1326` does for send-site contracts.
(3) Project it in `project.rs` instead of failing, and rebuild it in `materialize.rs`. (4) Keep a
test that a creation site still fails closed when its evidence is missing
(`transforming_proxy_requires_creation_evidence`). This is an upstream change; the handoff rules
forbid editing `telos-core` from the weave task.

**Why the library built before.** It only did because `Proxy.of(...)` (a static that Universe does not
declare) compiled to a dynamic send and never became a creation site, so the first successful build
hid a call that would have failed at run time.

**Workaround today.** Shadow mode for type-checking. Nothing for running proxies; `telos dev run`
interprets from source and avoids the artifact, but compiles the Universe from source (about 100 s)
and the Universe currently reports errors of its own on that path.

## Blocker 2: selector literals are `Symbol`

`#name(_)` should adopt `Selector` at a `Selector` site (`docs/work/history/buildwork/ratified/conversions.md:10`,
rule SYM-LITERAL-INFER, `docs/spec/lang/dispatch/selectors.md`). The checker gives it type `Symbol`
(`let s: Selector = #square(_)` → proven `Symbol`). The library has no selector literals, so it is
unaffected; the 48 test errors and 11 bench errors are all this. Nothing to fix in weave short of
rewriting every literal; build selectors another way only if the compiler work is not coming.

## Blocker 3: generic impls whose head mentions `S::Surface`

Observed through `transform_send` and `reroute`:

- A `TransformSend` impl generic in `S` (`impl<S> TransformSend<S, S::Surface::MapResults<F>> for X`)
  is rejected at `Proxy.transforming<T, F, X>` whatever `F` is (alias or class) and with or without
  `S |= Protocol`. The identical handler written for one concrete surface
  (`impl TransformSend<Svc::Surface, Svc::Surface::MapResults<Boxed>> for Concrete`) is accepted.
- `Intercept` impls are fine when `S` appears only bare (`impl<S> Intercept<S> for Plain`), and for
  `Generic<S>` when the checker compares `Generic<Svc::Surface>` with `Intercept<T::Surface>` at
  `Proxy(of:)`. Through `Weaver.with` (bound `I |= Interceptor<P::Surface>` with `P` already a
  surface) `Generic<…>` is rejected for every type argument, `Svc::Surface::Surface` included.
- telos-core's own reference fixture for transformers, `transforming_proxy_rekeys_selected_arm_result`
  (`telos-core/tests/core/language/typed_interception.rs`, shape `impl<S> TransformSend<S,
  S::Surface::MapResults<Dual>> for Doubler`), failed with the same
  `generic constraint unsatisfied: … does not conform to trait TransformSend` in one isolated run on
  2026-11-19. It is the same shape as `AsClass`, so this is not weave-specific.

**Confirmed on 2026-11-19 (HEAD `92cff550a`, instrumented build).** The cause is in impl
candidate selection, not in the call checker. The proof that reaches the fallthrough arm in
`discharge_generic_obligations_with_instantiation` (`telos-semantic/src/checker/call.rs`, the `_ =>`
arm that emits `generic constraint unsatisfied`) is `GenericConformanceProof::Missing` for `AsAlias`,
`AsClass` and `Bounded`. `Missing` means no impl head matched at all.

`ConformanceIndex::query_exact` (`telos-semantic/src/impls.rs`) matches each impl head argument
against the requested argument with `match_impl_domain_head` (directional mode of
`match_conformance_head_with_mode`). The first argument `S` binds `S := Svc::Surface`. The second
argument then fails. Instrumented output for `AsClass`:

```
head_arg=S::Surface::MapResults<Boxed>  [TypeMemberProjection { subject: S::Surface, selector: MapResults, arguments: [Boxed] }]
actual  =Svc::Surface::MapResults<Boxed> [TypeMemberProjection { subject: Svc::Surface, selector: MapResults, arguments: [Boxed] }]
bindings=[S := Svc::Surface]
```

This corrects the earlier hypothesis. Neither side is a normalized mapped row: both are unreduced
`TypeMemberProjection`s. The matcher's projection arm is
`(TypeMemberProjection(l), TypeMemberProjection(r)) => l == r`. It compares the whole projection by
identity, never descends into the subject or arguments under the current bindings, and never
normalizes. So any head argument that mentions an impl parameter inside a projection can never match.
`Concrete` passes only because its head argument is the same interned type as the requested one.

The two shapes need different fixes:

1. `Bounded` (`S::MapResults<Boxed>` against `Svc::Surface::MapResults<Boxed>`). This one needs
   only structural descent. Make the projection arm compare the selectors, then match the subject and
   the arguments recursively under `mode` and `bindings`. Then `S` matches `Svc::Surface` against the
   existing binding.
2. `AsAlias`, `AsClass`, telos-core's `Doubler`, and `Reroute` through `Weaver.with`
   (`S::Surface::…`). Descent alone leaves `S::Surface` (with `S := Svc::Surface`) against
   `Svc::Surface`, which is `DESIGN.md` risk 5 (`P::Surface::Surface == P::Surface`). Either
   `query_exact` substitutes the bindings into the arguments that are still unmatched, normalizes both
   sides and compares them, or the store canonicalizes `X::Surface` to `X` when `X` is already a
   surface. Today `query_exact` has only the store and no projection-normalization context, so the
   second option is the smaller change, but it needs a spec ruling that `Surface` is idempotent.

Instrumentation lived only in an isolated scratch worktree and has been removed from this tree.
Reproduce: add an `eprintln!` of `store.format_type(head)`, `store.get(head)` and the same for
`actual` in the failing branch of the argument loop in `query_exact`, then run the probe as a
standalone package (see the note on the weave library below).

Note: at `92cff550a` the weave library itself fails artifact validation
(`error[artifact.limit.exceeded]: prototype row 35 send-site Message construction must preserve the
canonical three-component mapping`). This is a regression from the `ExecutableSendSite` commits, and
`probe.sh probe` reports it as one diagnostic before any probe is checked. Probes that import only
`universe` still run as a standalone package with an empty `src/.telos` and the probe as an example.

**Weave consequence.** `Weaver.transforming`, the transformers suite, the example, and
`Reroute` (the only interceptor generic in `S`) stay blocked. No weave-side spelling worked.

## Blocker 4: `Dynamic` bindings are checked statically

`let target: Dynamic = svc` followed by `target.deposit(1, amount: "x")` is a check-time argument
mismatch, and `let wrong: String = target.deposit("a", amount: 1)` a check-time initializer
mismatch. weave's `reflective_test` (lines 73-90) expects both to be run-time `TypeError`s. Either
`Dynamic` should erase the static type of the binding (checker bug) or the test is wrong; the spec
owners should decide. Do not change the test's expectation to make it compile.

## Blocker 5: `TypeDescriptor` `==` is false for identical descriptors

`runtime_smoke` shows `TypeDescriptor(of: 1) == TypeDescriptor(of: 2)` and even `first == first`-style
comparisons (`descriptor-eq-instance`) are false, although `structuralHash` is documented as
"agreeing with structural descriptor equality" (`universe/reflect/type_descriptor.telos:157`) and the
type only declares `impl Hash`. weave's `capability_test`, `stress_test` and `mirror_test` compare
descriptors with `==`/`expectEqual`; `Map<TypeDescriptor, _>` keys also depend on it. `reflect-user-class`
prints the comparison result for `TypeDescriptor.reflect<Accounts>()`; it also prints `false`.

## Fixed in weave on 2026-11-19 (probes kept as regression guards)

| Drift | Fix |
|---|---|
| `Map` is persistent; weave mutated it | `MutMap` (`from universe.collection import MutMap`) in 13 files |
| `TypeDescriptor.of(x)`, `Proxy.of(...)` are not declared statics | constructor forms `TypeDescriptor(of: x)`, `Proxy(of: x, via: y)` |
| `Test.expectRaises` closure type `() -> Unit` | `() -> Any`; new `Test.expectFails(...) -> Unit` for case endings |
| `Pack(value)` could not infer; `positionalView` yields `Dynamic` | `Pack<Int>(value)`; narrow with `is Int` in `tests/support/args.telos` |
| `Accounts.sum(*values: Pack<*: Int>)` rejects `sum(1, 2, 3)` | per-element form `sum(*values: Int)` (`rest_call` probe) |
| `MutMap.insert` returns `Option<V>` | bind with `let _ = …` where a `Unit` result is required |

## Before you trust a result

- **Stale binaries.** `toolchain.selection.failed … native catalog fingerprint mismatch` means
  `target/debug/archon` predates the Universe artifact. Run `probe.sh tools`.
- **The tree moves.** While this kit was written, another session committed to `telos-semantic` and
  `telos-core` (`623e8546c`, `496eb3983`) and had uncommitted edits in `telos-semantic/src/checker/context.rs`.
  `cargo test -p telos-core` refreshes the Universe artifact from source with its own producer
  fingerprint; while sources are mid-edit that refresh fails
  (`canonical publication is incomplete: unblocked final snapshot`) and every test fails with it, so a
  full `language::typed_interception` run (20 failures) says nothing about interception. Only trust a
  core test that gets past `project compiles`. The probes above use the prebuilt `archon`, which is
  not affected, but they describe the binary you built, not the current source.
- **zsh.** `grep --include=*.telos` aborts a chained command under zsh; quote the glob.
- **Checker blind spot.** `archon check` of the library passed while two runtime failures
  (`TypeDescriptor.of`, `Map.insert`) were present. A clean check is not a working library; keep
  `runtime_smoke --run` in the loop.


## Third-tranche independent gates

Run `scripts/check/public_instruments.py` via Python with domain `contracts`, `inspector` or `multimethod`. The gates publish actual package sources in a minimal artifact world and verify output markers. The negative `checked_contract_composition_blocked.telos` and `variadic_callable/` fixtures record separate compiler capability blockers; they are not positive runtime targets. See [implementation checkpoint](../docs/CONTRACTS-INSPECTION-DISPATCH-IMPLEMENTATION.md).

## Fourth-tranche gates

The `buses` gate now verifies the actual registry, method-index and LRU dependencies, including typed command/event delivery, lifecycle, legacy cache selection, LRU eviction/removal and detached method-index queries. The `instruments` gate verifies actual memoization, spy and recorder sources (invalidation, failures, replay). Both gates are included in `scripts/verify.sh`.
