# Handoff: finish static callable execution through `packages/measure`

> This is the predecessor handoff. The user stopped the subsequent implementation
> on 2026-11-01. Read [the current continuation handoff](HANDOFF-static-callable-execution-2026-11-01.md)
> and [CHECKPOINT.md](CHECKPOINT.md) before acting; the progress, tree state, and
> delegation instruction below have been superseded. The remaining original
> content is preserved for reference.

## Repository state

- Branch: `main`
- HEAD: `d70a6032d33eb18cb74f9fe63f9d8b0fb00958e6`
- Remote at handoff: `origin/main` points to the same revision.
- Worktree before this handoff edit: clean.
- Worktree after this handoff edit: only this handoff document should be modified.
- Do not switch branches or create a worktree. The user explicitly requested local `main`.
- Do not delegate. Continue inline in one session.
- Do not rewrite or amend the existing commits.

Recent commits, oldest first:

```text
f20fcaca7 feat(static): const-native registry with shared Int kernel
a11b14915 feat(static): execute const callable bodies
7075965f3 test(measure): add package verification harness
1e0f5b024 fix(static): propagate derived conformance evidence
d70a6032d fix(static): short-circuit logical operators
```

The active implementation plan remains:

```text
~/.claude/plans/replicated-sprouting-fern.md
```

Read these authorities before editing:

```text
AGENTS.md
docs/spec/lang/typing/static-evaluation.md sections 15-19
docs/implementation-spec/type-system-and-callables/plans/P2-static-data-and-const.md sections 5.6-5.10
docs/implementation-spec/type-system-and-callables/static-callable-architecture.md
docs/completion-planning/static-evaluation/C00-static-callable-execution-integration-contract.md
```

## Goal

`archon check` and `archon run` must succeed on `packages/measure`. These initializers must reduce through the static evaluator:

```telos
const gravity = mps2(10)
const mass = kg(1500)
const weight = mass * gravity
let observed = weight.in(N)
```

The compiler proof must establish all of the following for `weight`:

- outcome `StaticEvalOutcome::Reduced`;
- static type `Quantity<Force, Rational>`;
- magnitude `Rational(15000, 1)`;
- the checked `mass * gravity` callable, specialization, and conformance evidence;
- no `Dynamic` boundary.

The runtime should then materialize the value and print `15000` for `observed`.

## Hard constraints

- Do not add special cases for measure, SI units, `Quantity`, `LinearUnit`, or `Rational`.
- The checker remains authoritative. Static lowering transports checked callable, specialization, dispatch, conditional capability, and conformance products. The evaluator never resolves them again.
- Keep one evaluator with explicit frames and no host recursion.
- The const-native registry stays keyed by exact `CallableId`.
- Static and runtime behavior must agree.
- Run focused verification only.
- Use `CARGO_INCREMENTAL=0`, `-j 2`, and `RUST_TEST_THREADS=2`.
- Never run `cargo fmt` for this work.
- Do not run workspace tests, workspace clippy, docs, or package sweeps.
- Do not weaken artifact validation to admit non-Reduced constants.
- Do not patch `UnboundBinding` for `weight` directly. It is downstream of failed `mass` and `gravity` values.

## Implemented architecture

Commit `a11b14915` contains the main M2/M3 implementation:

- `telos-semantic/src/static_callable.rs` lowers checked `CallableAnalysis` bodies to `StaticCallableProgram`.
- Each call-table row retains the exact checked target, specialization, dispatch, conditional capability, result type, and source range.
- `OperationalNode` supports receiver reads, calls, component projections, loops, loop control, match, and static raise.
- The evaluator uses `EnterStaticCall` and `FinishStaticCall` with explicit `CallableFrame` state.
- `StaticCallKey` includes callable identity, receiver, arguments, type bindings, and evidence fingerprints.
- Recursive calls use explicit evaluator work and active-key cycle detection.
- The constant graph includes reads reached through callable programs.
- Definition and outcome diagnostics cover the new static-call failures.
- `canonical_conformance_key` substitutes and normalizes caller bindings before evidence insertion and lookup, matching runtime evidence-key construction.

The measure closure already uses `const` for:

```text
standard.kinds: base dimensions
standard.si.base: m, kg, s
standard.si.mechanics: mps2, N
main: gravity, mass, weight
```

## Work completed in the latest session

### Logical `and` and `or`

The old blocker was `Bool.or(_)` with `CallableBlocked(NoBody)`. The runtime compiler proves that infix `and` and `or` are lazy control forms:

```text
telos-core/src/compiler/lib/expr.rs:652-695
telos-core/src/compiler/inliner.rs:424-463
telos-core/src/primitive/boolean.rs:75-143
```

`compile_binary_expr` wraps the RHS in a zero-argument block. The sacred inliner emits guarded jumps and an ordinary-send fallback with the same lazy result. Adding eager const-native rows would have violated compile-time/runtime agreement.

Commit `d70a6032d` therefore changes callable lowering so every infix `BinaryOp::And` or `BinaryOp::Or` becomes the existing logical `OperationalNode::Binary`, even when the checker has callable authority for `Bool.and(_)` or `Bool.or(_)`. Calls inside each operand still use their own checked authority.

The regression at `telos-semantic/tests/semantic/integration/static_callable_execution.rs` proves both properties:

- a relation operand such as `order === Ordering::Less` executes its checked call;
- a short-circuited RHS that would `throw` is not evaluated.

### Derived conformance evidence

After the logical fix, `const N` reached this failure:

```text
static call `expression` has no conformance evidence for its assumed trait dispatch
```

The chain was `kg * m`, then `UnitExpr.*<U>` calling `other.expression` under `U |= UnitLike`. `LinearUnit<Length> |= UnitLike` is conditional conformance evidence, published as `GenericCallConformanceSource::Derived`.

The evaluator previously stored only `Arc<ConformanceEvidence>` in a callable frame and dropped `Derived` and `CompilerDerived` sources. Runtime already has the authoritative transport model in `telos-core/src/modules/compile.rs:3075-3335`.

Commit `1e0f5b024` makes the minimum static-side correction:

- `CallableFrame.evidence` stores `GenericConformanceEvidence`, not only exact evidence.
- assumed dispatch reads requirement selections from exact or derived evidence;
- a selected derived witness contributes its `impl_bindings` to the witness frame;
- callee conformance bindings preserve `Exact`, `Forwarded`, and `Derived` sources;
- the call memo fingerprints the complete generic conformance evidence.

`CompilerDerived` remains unsupported because it has no runtime witness table. Do not widen it without a reached requirement and an explicit semantic design.

This correction made `const N` reduce. `archon check` now passes.

### M5 compiler probe

Commit `1e0f5b024` also adds the currently failing M5 probe:

```text
telos-core/tests/core/modules/measure_probes.rs
modules_measure_probes::measure_weight_reduces_with_its_checked_quantity_type
```

The test uses `ProgramAnalyzer::analyze_entry_selection(EntrySelection::Project(..))` and reads the published static-constant product. It currently has verbose failure output to expose all constants, checked constant bindings, and initializer reads. Keep that output while diagnosing, then reduce it when the test is green.

The test is incomplete as an acceptance proof. It currently checks `Reduced`, `Quantity<Force, Rational>`, and a data-shaped value. It does not yet assert magnitude `Rational(15000, 1)` or the selected multiplication authority.

## Current gates

### Passing semantic gate

Command:

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-semantic --test semantic static_callable_execution
```

Result after the derived-evidence change:

```text
13 passed; 0 failed
```

The suite covers data calls, interpolation, loops, overloads, recursion, match, Int kernels, raise, runtime-binding blocks, declared-const blocks, generic evidence, associated-output normalization, relation calls, and logical short-circuiting.

Two pre-existing unused-import warnings are printed from:

```text
telos-semantic/src/checker/annotation_elaboration.rs
telos-semantic/src/core_surface/conformance.rs
```

They are unrelated to this work.

### Passing build gate

Command:

```sh
CARGO_INCREMENTAL=0 cargo build -j 2 -p telos-cli -p archon
```

Result:

```text
PASS
```

One earlier invocation timed out at 120 seconds while compiling. A retry with a 300-second tool timeout passed. The latest build passed in about 72 seconds.

### Passing measure check

Command:

```sh
./target/debug/archon check --toolchain . --manifest-path packages/measure/Archon.toml
```

Result:

```text
checked measure 0.1.0: no errors
```

### Failing measure run

Command:

```sh
./target/debug/archon run --toolchain . --manifest-path packages/measure/Archon.toml
```

Result:

```text
error[artifact.limit.exceeded]: canonical static constants require Reduced outcomes
  context: while building `measure`; phase: artifact validation
```

This validator failure is correct. Do not relax it. Source analysis still publishes non-Reduced main constants.

### Failing M5 probe

First list the exact test name if needed:

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core -- --list | rg 'measure_weight|measure_probes'
```

Run:

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core modules_measure_probes::measure_weight_reduces_with_its_checked_quantity_type -- --exact
```

Result:

```text
FAILED
gravity = Invalid(UnsupportedExpression)
mass = Invalid(UnsupportedExpression)
weight = Invalid(UnboundBinding(BindingId(10)))
```

The test takes roughly three minutes because it analyzes the full package.

The failure dump establishes these important facts:

- `standard.si.base::{m, kg, s}` are `Reduced`.
- `standard.si.mechanics::{mps2, N}` are `Reduced`.
- all base dimensions used by the closure are `Reduced`.
- the rational constants used by the closure are `Reduced`.
- `weight` binding `BindingId(10)` maps exactly to `measure.main::mass`.
- the checked `weight` initializer reads `mass` and `gravity` through the correct stable symbols.
- the constant table contains `mass` and `gravity`, but neither has a value because each ended in `Invalid(UnsupportedExpression)`.

Therefore `weight`'s `UnboundBinding` is a downstream symptom. The constant graph and stable binding map are not the first defect.

## First unresolved defect

The next task is to locate why these two calls end in `UnsupportedExpression`:

```telos
const gravity = mps2(10)
const mass = kg(1500)
```

Both receivers are already reduced generic constants:

```text
mps2: LinearUnit<Acceleration>
kg: LinearUnit<Mass>
```

Both calls should follow the same source path:

```text
LinearUnit<K>.call(Int)
  -> LinearUnit<K>.exact(Rational.whole(Int))
  -> Quantity<K, Rational>.reference(kind, magnitude * scale)
```

Relevant source:

```text
packages/measure/src/unit/linear.telos:43-55
packages/measure/src/quantity/quantity.telos
telos-semantic/src/static_eval/machine.rs:4920-5225
telos-semantic/src/static_callable.rs
```

`UnsupportedExpression` is too broad to identify the failing work item from the test alone. Do not guess. Instrument one bounded run, identify the exact failing site, remove the instrumentation, then write a focused regression.

Recommended diagnostic procedure:

1. Temporarily print only non-Reduced constant outcomes and `evaluator.trace()` immediately after `let outcome = evaluator.evaluate()` in `telos-semantic/src/session.rs`.
2. If the trace does not isolate the step, temporarily log the callable selector, site specialization, receiver presence, and frame type bindings at entry to `enter_static_call`.
3. Run only `modules_measure_probes::measure_weight_reduces_with_its_checked_quantity_type` with a private environment flag.
4. Map every printed source range back to `main.telos`, `linear.telos`, and `quantity.telos`.
5. Remove all temporary logging before committing.

Likely areas to discriminate, not assumptions to patch:

- owner-generic binding transport from an applied receiver into a non-method-generic callable;
- a `CallSpecialization` binding category rejected by the evaluator's Term-only branch at `machine.rs:5151-5158`;
- specialization of `Quantity<K, Rational>` at construction or result validation;
- receiver-driven `K` not entering the frame used by `LinearUnit.call` or `LinearUnit.exact`;
- a call or construction product whose checked authority is complete but whose evaluator adapter still returns generic `UnsupportedExpression`.

The failure is not currently evidence for changing ownership, identity, conformance semantics, or result types. If investigation proves one of those contracts wrong, stop and use the repository escalation protocol instead of adapting silently.

## Next implementation steps

### Step 1: finish M5 evaluation

1. Reproduce the exact M5 probe failure.
2. Trace `gravity` to its first `UnsupportedExpression`.
3. Add the smallest semantic regression that reproduces a reduced generic `LinearUnit<K>`-like value being called through a checked generic receiver path. Avoid package-specific names.
4. Fix the owning evaluator or checker transport layer.
5. Confirm `gravity` and `mass` become `Reduced`.
6. Confirm `weight` no longer reports `UnboundBinding`.
7. Inspect the reduced `weight` data recursively and assert `Rational(15000, 1)`.
8. Inspect the checked `mass * gravity` expression and assert its exact callable, specialization, trait evidence, associated output `Force`, and absence of `Dynamic`.
9. Reduce the M5 test's verbose all-constants failure dump once the focused assertions report enough context.
10. Run the semantic callable suite, the exact M5 probe, `archon check`, and `archon run`.

Do not claim M5 complete until `archon run` reaches execution and the compiler-product assertions pass.

### Step 2: finish M6 runtime materialization

Once `weight` is statically Reduced:

1. Verify materialization preserves exact generic result types for `kg`, `mps2`, `N`, and `weight`.
2. Inspect `telos-core/src/modules/semantic_lowering.rs` and `telos-core/src/modules/static_constant.rs` if generic owner materialization loses `LinearUnit<Mass>` or `Quantity<Force, Rational>`.
3. Verify a runtime call on a materialized generic constant dispatches normally. `kg(1500)` is the required probe.
4. Run:

```sh
./target/debug/archon run --toolchain . --manifest-path packages/measure/Archon.toml
./target/debug/archon test --toolchain . --manifest-path packages/measure/Archon.toml --test runtime
```

5. Follow the known conditional `toString` runtime defect only if it is reached by these gates.

Do not broaden to unrelated runtime failures.

### Step 3: finish M7 portable callable bodies

Archon dependencies are consumed from `.telosc`, so source-only callable programs do not satisfy cross-package static execution.

Required work:

1. Publish portable static callable body records keyed by `StableCallableRef`.
2. Keep public declared-const entries separate from reachable implementation helpers.
3. Extend the operational codec for the new callable nodes and call table.
4. Encode stable callable references, portable specialization types, dispatch, conditional capability, and evidence needed by execution.
5. Import into the same `StaticCallableProgram` representation used by source analysis.
6. Fail closed on dangling or incomplete authority.
7. Declare `const` on cross-package entry points reached by the `const-weight` fixture, beginning with `LinearUnit.call(_)` and `Quantity.*(_)`, then follow the checked graph.
8. Add the cross-package `static.callee-not-const` regression required by the plan.
9. Run the source-denied `packages/measure/tests/projects/const-weight` fixture and require output `15000`.

Do not make transported helpers source-visible or directly callable.

### Step 4: finish M8 catalog migration

After the closure and cross-package fixture are green, migrate the remaining catalog module by module:

```text
geometry
prefix usages
remaining SI modules
temperature
information
accepted units
angle and Float-pi paths
```

For each coherent module, run only the package check, run, and runtime test gates named in the plan. If a module reaches a genuinely unsupported feature, leave that binding as `let` and record the reason in `packages/measure/SKELETON-STATUS.md`.

## Focused command set

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-semantic --test semantic static_callable_execution

CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core \
  modules_measure_probes::measure_weight_reduces_with_its_checked_quantity_type -- --exact

CARGO_INCREMENTAL=0 cargo build -j 2 -p telos-cli -p archon

./target/debug/archon check --toolchain . --manifest-path packages/measure/Archon.toml
./target/debug/archon run --toolchain . --manifest-path packages/measure/Archon.toml
./target/debug/archon test --toolchain . --manifest-path packages/measure/Archon.toml --test runtime

./target/debug/archon run --toolchain . \
  --manifest-path packages/measure/tests/projects/const-weight/Archon.toml
```

Confirm that every Cargo filter selects at least one test. One early attempt used an incomplete test name and selected zero tests; it is not evidence.

## Known limitations still in force

- Incremental caching of program-derived constant edges is not implemented.
- The value store interns literals from every lowered callable body.
- Witness reachability is over-approximated.
- `CompilerDerived` evidence remains unsupported by static callable execution.
- `InherentCallable { conditional_impl: Some }` still blocks in evidenced selections.
- Portable callable-node and call-table encoding is not complete.
- `WorkspaceFixture` still has a pre-existing stable-identity panic.
- Only `StaticRaise` and the four new block errors produce outcome diagnostics; other `Invalid` outcomes can remain silent. The current `gravity` and `mass` failures demonstrate this gap.
- Broad workspace tests, clippy, docs, and release certification are deferred.

## Do not rediscover

- The Bool blocker is closed. Infix `and` and `or` must stay lazy.
- `N` now reduces. Do not reopen its `UnitLike.expression` failure.
- Derived conditional conformance evidence is now transported into static frames.
- `weight`'s unbound `mass` is downstream of `mass` and `gravity` failing to reduce.
- The artifact validator is correctly rejecting non-Reduced constants.
- The checker already records stable `mass` and `gravity` reads in `weight`.
- Provider constants `kg`, `mps2`, and `N` already reduce.
- Do not replace checker authority with selector spelling or evaluator-side search.

## Completion report requirements

The final report must include:

- final HEAD and tree state;
- exact commands and outputs;
- the compiler-proven `weight` type, magnitude, callable, specialization, and conformance;
- runtime output, including the observed `15000`;
- focused tests run;
- M6 materialization evidence;
- M7 source-denied artifact evidence;
- M8 catalog status and any bindings left as `let`;
- the remaining limitations above;
- explicit deferral of workspace tests, clippy, docs, and release certification.
