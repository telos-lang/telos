# Continuation handoff: runtime conformance slots and static packages

This handoff supersedes the progress and next-step sections of
`HANDOFF-static-callable-execution-2026-11-01.md`. The earlier handoff remains
the detailed record for static callable execution, schema-8 callable bodies,
source-denied tests, and the prepared measure catalog patch.

## Current state

```text
branch: main
HEAD: 244977a51b95cba2e2a67d8a4d317ca6f6ab172c
completion: PARTIAL
verification: FOCUSED_TESTED
subagents: prohibited by the latest user request
```

No commit or push was made in this continuation. Preserve the dirty tree. The
worktree contains both this task and completed concurrent semver/String work:

```text
M Archon.lock
M artifacts/universe.telosc
M docs/completion-planning/static-evaluation/CHECKPOINT.md
M docs/spec/universe/text.md
M packages/universe/src/scalar/string.telos
M telos-core/src/modules/compile.rs
M telos-core/src/primitive/string.rs
M telos-core/tests/core/audit_probes/algebraic_literals.rs
M telos-native-surface/src/generated.rs
M telos-semantic/src/const_native.rs
?? docs/completion-planning/static-evaluation/HANDOFF-static-callable-execution-2026-11-01-2.md
?? packages/semver/
```

Run `git status --short` before editing because the user may continue the semver
work. Do not remove or reset any of these files.

## What now works

The package-facing static computation and execution path works with the current
schema-8 Universe artifact.

```sh
./target/debug/archon check --toolchain . \
  --manifest-path packages/measure/Archon.toml
```

Result:

```text
checked measure 0.1.0: no errors
```

```sh
./target/debug/archon run --toolchain . \
  --manifest-path packages/measure/Archon.toml
```

Result:

```text
180
10
1/2
15000
```

This is the first observed runtime `15000` for the acceptance program. It proves
the production package executable can materialize and observe the statically
computed weight. It does not close the exact recipe test or runtime package
suite.

The focused compiler regression added in this continuation also passes:

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 \
cargo test -j 2 -p telos-core --test core \
  audit_probes::algebraic_literals::covering_impl_keeps_method_local_conformance_slots_distinct_from_owner_slots \
  -- --exact
```

Result: one selected test passed in 125.49 seconds.

## Active runtime failure

The measure runtime target still crashes before the harness reports its cases:

```sh
./target/debug/archon test --toolchain . \
  --manifest-path packages/measure/Archon.toml \
  --test runtime
```

```text
Runtime(Type { expected: "data object", found: "object" })
```

The artifact was explicitly rebuilt before the final reproduction:

```sh
./target/debug/archon build --toolchain . \
  --manifest-path packages/measure/Archon.toml \
  --test runtime
```

Temporary VM tracing was added and removed. It established this exact call path:

```text
measure_tests.structural_test module initializer
  -> LinearUnit.*(_)
  -> UnitExpr.*(_)
  -> GetDataComponent(0) at rhs.dimension
```

The failing source site is `packages/measure/src/unit/expression.telos:51`:

```telos
self.dimension * rhs.dimension
```

At entry to `UnitExpr.*`, runtime slots were:

```text
self      = UnitExpr(Dimension, Rational, String)
other     = LinearUnit(Length, UnitExpr)
local rhs = String("Mass")
```

The body compiled `other.expression` in `LinearUnit.*` as a trait requirement
slot. That slot incorrectly selected the `QuantityKind.name` witness for
`K=Mass`; it returned `"Mass"` instead of the right operand's `UnitExpr`.
`UnitExpr.*` then treated that String as `rhs` and executed the data-component
projection for `rhs.dimension`.

This is not a bad data object, materialization recipe, or VM representation. It
is a runtime generic evidence layout mismatch.

## Provisional compiler correction

`telos-core/src/modules/compile.rs` now changes call-environment construction in
two ways:

1. It adds the source inherent-impl domain to every inherent callee's evidence
   layout, rather than only adding that domain for a conditional capability.
2. It mirrors declaration-owned and impl-owned covering parameters into the
   callee instantiation before conformance keys are materialized.

The new synthetic regression passes with this correction. The rebuilt measure
runtime target does not, so the correction is incomplete. Do not claim it fixed
the package failure.

The next comparison must cover all three products for `LinearUnit.*`:

1. The body layout compiled in
   `telos-core/src/modules/semantic_lowering.rs`, around the construction of
   `generic_evidence` at lines 1557–1639.
2. The caller layout returned by `caller_generic_evidence` in
   `telos-core/src/modules/compile.rs`, around lines 936–1018.
3. The call-site `RuntimeCallEnvironmentRecipe` built in
   `ProgramCompiler::project_analyzed_with_projection`, around lines
   2749–3418.

The suspected invariant is:

```text
slot_for(GenericEvidenceSlotKey(U |= UnitLike, UnitLike.expression))
```

must be the same index in the compiled `LinearUnit.*` body and in the runtime
environment installed by the `kg * m` call. The observed runtime environment
currently places `Mass |= QuantityKind` evidence at that body index.

Add assertions to the synthetic regression before another semantic correction.
It should inspect the projected call recipe and compare slot identities, not
only runtime output. A useful source shape is already in
`covering_impl_keeps_method_local_conformance_slots_distinct_from_owner_slots`:
an owner bound `K |= Kind`, a method-local bound `U |= Like`, and a forwarded
`other.expression` call.

Do not patch:

- `VM::get_data_component`;
- `Bytecode::GetDataComponent`;
- `UnitExpr.*`, `LinearUnit.*`, or `structural_test.telos`;
- runtime class/data representation;
- selector lookup as a workaround.

## Source-backed compiler probe remains blocked

The exact M6 recipe test was rerun once and failed exactly as recorded in the
previous handoff:

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 \
cargo test -j 2 -p telos-core --test core \
  modules_measure_probes::materialized_measure_weight_keeps_its_exact_runtime_type \
  -- --exact
```

One test ran and failed after 166.38 seconds at
`ProgramCompiler::compile_analyzed`. The snapshot still carries hundreds of
Universe `NameUnresolved` diagnostics. Representative failures are `IndexError`,
`Some`, `None`, and bare receiver members in collections, scalar String, and
Substring.

`ProgramAnalyzer::analyze_entry_selection` seeds source-backed Universe support
modules and uses `SemanticWorkspaceSession::new`; the package-facing Archon path
uses the loaded canonical image and does not have these errors. Do not weaken
`ProgramCompiler::compile_analyzed` or suppress Universe diagnostics globally.
After the runtime slot issue is fixed, either make this probe use the canonical
image authority it is intended to test or correct the source-backed support
closure at its owner.

## Concurrent semver and String work

The user completed concurrent semver work while this continuation was running.
It added `packages/semver/`, updated `Archon.lock`, and introduced static String
byte operations. The initial String source declared source-bodied class instance
methods as `const`, which violates the accepted rule
`const.no-static-receiver`.

The current tree corrects that work as follows:

- `String.byteCount`, `String.byte(at:)`, and `String.byteSlice(_,_)` are
  `const native` declarations.
- `telos-core/src/primitive/string.rs` registers public runtime aliases backed
  by the existing raw byte operations.
- `telos-semantic/src/const_native.rs` authorizes the exact public selectors and
  implements static byte lookup/slicing.
- `telos-native-surface/src/generated.rs` was regenerated with
  `telos-native-surface-gen`.
- `docs/spec/universe/text.md` calls these operations `const native`.

The following commands passed after that correction:

```sh
CARGO_INCREMENTAL=0 cargo build -j 2 -p telos-cli -p archon
./target/debug/telos universe ensure --state .telos \
  --output artifacts/universe.telosc
./target/debug/archon check --toolchain . \
  --manifest-path packages/measure/Archon.toml
```

The build retained the two known unrelated `telos-semantic` unused-import
warnings. The Universe ensure exited zero without output.

## Work still pending

After the runtime conformance layout is corrected:

1. Rerun the focused synthetic regression.
2. Rebuild `telos-cli` and `archon`.
3. Explicitly rebuild and run the measure runtime target.
4. Rerun `archon run` and require the final `15000`.
5. Close or adapt the exact M6 recipe probe against canonical image authority.
6. Run `modules_static_callable_artifact` and fix its first source-denied
   blocker. The previous handoff's `authority.result_type` risk remains
   unpatched.
7. Run the source-denied const-weight fixture.
8. Recheck and apply `M8-measure-catalog-prepared.patch` only after those gates.
9. Update `SKELETON-STATUS.md`, the checkpoint, walkthrough, and final handoff.

Do not run workspace tests, clippy, docs, or formatting. Keep Cargo tests at
`CARGO_INCREMENTAL=0`, `-j 2`, and `RUST_TEST_THREADS=2`. Do not apply the M8
catalog patch while the runtime and source-denied gates remain open.
