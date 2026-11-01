# Continuation handoff: static callable execution and measure

Implementation was stopped at the user's request on 2026-11-01. Resume only when
the user requests continuation. This document supersedes the progress and next-step
sections of [the previous handoff](HANDOFF-static-callable-execution.md).
The original specifications and implementation contract remain authoritative.

## 1. Start here

The static compiler proof now passes. Runtime materialization and source-free
execution are unfinished. The next blocker is a completed M6 test failure during
`ProgramCompiler::compile_analyzed`, which reports Universe name-resolution errors.
It does not reach materialization assertions or VM execution.

Read, in order:

1. This handoff and [CHECKPOINT.md](CHECKPOINT.md).
2. [The saved M6 failure](evidence/2026-11-01/measure-materialization-failure.log),
   especially its first error and final result.
3. `/Users/altunhasanli/telos-lang/telos/telos-core/tests/core/modules/measure_probes.rs`,
   `materialized_measure_weight_keeps_its_exact_runtime_type`.
4. The relevant owning compiler/semantic path after inspecting that failure.

Do not start by repeating the three-minute static weight proof, rebuilding an
index, running broad suites, or reopening the resolved generic receiver failure.

## 2. Repository and stop state

Repository: `/Users/altunhasanli/telos-lang/telos`.

```text
branch: main
HEAD: d70a6032d33eb18cb74f9fe63f9d8b0fb00958e6
implementation completion: PARTIAL
verification: FOCUSED_TESTED
execution: stopped at the user's explicit request
```

No commits, pushes, branch switches, worktrees, resets, or broad formatting were
performed. All continuation changes are uncommitted.
At the beginning of the continuation, only the supplied
`HANDOFF-static-callable-execution.md` was modified. Preserve that pre-existing
handoff content as well as the new source, tests, generated artifact, and records.
The source/test inventory is saved in
[worktree-status-at-stop.txt](evidence/2026-11-01/worktree-status-at-stop.txt);
run `git status --short` again before editing because later work may have arrived.

All three agents were stopped/interrupted. No matching task Cargo, core-test,
tool-build, or Universe-ensure process remained when the stop state was captured.
The final Universe-ensure process completed with exit 0. The M6 test also completed,
with a failure; it was not canceled.

The user authorized an architect to coordinate parallel GPT-6 Luna Extra High
workers. That supersedes the previous handoff's instruction not to delegate.
If continuing that workflow, retain explicit file ownership and coordinate shared
file sections. Cargo builds/tests were serialized. The parent performed integration
and review while workers implemented their assigned areas.

## 3. Mission and constraints to retain

Finish M5–M8 of `/Users/altunhasanli/.claude/plans/replicated-sprouting-fern.md`:

- `archon check` and `archon run` for `packages/measure` succeed.
- Runtime observation of the statically computed weight prints `15000`.
- Generic static data keeps its exact runtime type during materialization.
- A source-denied consumer executes declared-const dependency bodies from `.telosc`.
- Migrate the supported remainder of the catalog; document genuinely unsupported
  bindings left as `let`.

Authorities, read only as needed for the next concrete change:

- `/Users/altunhasanli/telos-lang/telos/AGENTS.md`.
- `/Users/altunhasanli/telos-lang/telos/docs/specs/static-evaluation.md`, §§15–19.
- `/Users/altunhasanli/telos-lang/telos/docs/implementation-spec/type-system-and-callables/plans/P2-static-data-and-const.md`, §§5.6–5.10.
- `/Users/altunhasanli/telos-lang/telos/docs/implementation-spec/type-system-and-callables/static-callable-architecture.md`.
- [C00 integration contract](C00-static-callable-execution-integration-contract.md).

Hard constraints:

- Stay on local `main`; do not rewrite existing commits or disturb the dirty tree.
- No measure-, SI-, Quantity-, LinearUnit-, or Rational-specific evaluator patches.
- Checking owns callable, dispatch, specialization, conditional applicability, and
  conformance authority. Evaluation transports and consumes those products.
- Preserve one evaluator with explicit callable frames; do not introduce host
  recursion for callable execution.
- Native static authorization remains keyed by exact `CallableId`.
- Preserve lazy infix `and`/`or`, derived conformance transport, and Reduced-only
  constant artifact validation.
- Use `CARGO_INCREMENTAL=0`, `-j 2`, and `RUST_TEST_THREADS=2` for Cargo tests.
- Never run `cargo fmt`. Do not run workspace tests, workspace clippy, docs builds,
  package sweeps, or release certification for this continuation.
- Verify test filters select actual tests. Do not rerun an unchanged failure
  without a discriminating correction or experiment.

## 4. Verified static result

The acceptance source remains:

```telos
const gravity = mps2(10)
const mass = kg(1500)
const weight = mass * gravity
let observed = weight.in(N)
```

The exact compiler probe passed, with one selected test:

```sh
cd /Users/altunhasanli/telos-lang/telos
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core \
  modules_measure_probes::measure_weight_reduces_with_its_checked_quantity_type -- --exact
```

```text
1 passed; 0 failed
finished in 163.38s
```

Evidence: [measure-weight-proof.log](evidence/2026-11-01/measure-weight-proof.log).

This test asserts:

- `StaticEvalOutcome::Reduced` for `weight`.
- Checked and stored static type `Quantity<Force, Rational>`.
- Nested magnitude fields `Rational(15000, 1)`.
- Exact Quantity-owned instance callable `*(_)` and membership in the canonical
  callable signature table.
- Specialization `K=Mass`, `N=Rational`, `R=Acceleration`.
- `Mass |= ProductKind<Acceleration>` evidence and associated `Output=Force`.
- No `DynamicBoundary` status or Dynamic type knowledge in the checked initializer.

This proves the source static computation. It does not prove runtime output,
materialization recipes, or dependency-artifact execution. The last wire-validator
hardening landed afterward; the completed M6 build subsequently compiled the merged
Rust tree, but failed before its materialization checks.

## 5. Implemented corrections and architectural decisions

### Direct callable-value syntax publishes its callee read

Owning source:
`/Users/altunhasanli/telos-lang/telos/telos-semantic/src/checker/expression.rs`,
`synthesize_unqualified_call`.

After lexical lookup succeeds, the checker now analyzes a temporary `Expr::Var`
at the parser's `name_range` through the ordinary variable-read producer and builds
the call premise with `CallPremise::from_typed`.
It preserves the existing lookup/dispatch path and adds the missing canonical read.

Previously `unit(10)` could lack its callee binding read and static dependency,
while `unit.call(10)` worked. The evaluator's bridge already expected that read.
The correction fixes dependency discovery and receiver transport at their producer;
the evaluator does not search for a selector or reconstruct binding authority.

The regression
`generic_receiver_values_execute_their_checked_call_target` compares direct and
explicit calls, exact target/specialization, Reduced results, and the exact `unit`
constant-read mapping.

### Static package boundaries use project identity and native registry authority

Owning source:

- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/session.rs`,
  `static_call_is_authorized`, constant evaluator construction, and outcome diagnostics.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_eval/machine.rs`,
  `with_static_call_authority`, `static_call_caller_module`, `enter_static_call`.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_callable.rs`,
  `CrossPackageNonConst` and `static_ineligibility`.

The canonical session authorizes a selected target when:

1. Caller and callee have the same `ModuleId.project`; or
2. The exact callee is in `ConstNativeRegistry`; or
3. The canonical callable signature declares `const`.

`enter_static_call` applies this before native execution, program lookup, or memo
use, after resolving any assumed target through the transported witness evidence.
The caller is the active callable program, the active definition, or an explicitly
supplied origin for a constant/standalone expression.
`CrossPackageNonConst` produces `static.callee-not-const` for a constant outcome.
Definition eligibility also checks cross-project edges.

Two guard mistakes were found and corrected; do not reintroduce them:

- `topology.owning_package` describes nested `.telos` visibility namespaces. It is
  not the cross-Archon-package boundary in P2 §5.6. Ordinary eligible helpers can
  be inferred across those nested modules within one project.
- Native catalog signatures intentionally publish `RuntimeOrdinary`.
  `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/types/native.rs`
  explicitly assigns native static authority to the exact S05 registry. Requiring
  a native catalog signature to say `DeclaredConst` falsely rejected Object equality
  and invalidated the standard dimension constants.

The namespace and foreign-native regressions passed. Temporary `TELOS_STATIC_*`
traces and `#[track_caller]` instrumentation were removed.

The attempted missing-dependency diagnosis was disproved: the constant graph
contained the dimension dependencies. Their producer values were Invalid because
of the native guard, then `kg` failed while reading those products. Do not patch
the graph or make missing constant reads succeed to address that resolved cascade.

### Source and loaded callable programs share immutable publication

Owning sources:

- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/static_callable.rs`:
  `StaticCallableProgramTable`, `with_parent`, `insert`, and
  `from_frozen_entries_with_allocation_budget`.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/snapshot.rs`:
  `static_callable_programs` and its builder.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/canonical_image.rs`:
  static program accessors on immutable publications.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/external_base.rs`:
  imported table composition with module ownership and duplicate checks.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/session.rs`:
  source lowering, immutable imported parent attachment, evaluator supply, and
  final snapshot publication.

The table uses `Arc<ParentMap<...>>`. Local bodies cannot overwrite canonical
parent entries. Artifact import uses budgeted frozen storage. Source and imported
programs enter the same existing evaluator.

### Portable body records and validation are implemented; integration is unverified

Wire and schema:

- `/Users/altunhasanli/telos-lang/telos/telos-compiler-artifact/src/semantic/world.rs`:
  schema 8, `StaticCallableBodyRecordV1`, PublicEntry/ReachableHelper lanes,
  call, pattern, and evidence tables, and validation.
- `/Users/altunhasanli/telos-lang/telos/telos-compiler-artifact/src/semantic/operational.rs`:
  callable operational nodes and indexed-call/pattern validation.
- Container/payload builders and
  `/Users/altunhasanli/telos-lang/telos/telos-core/src/modules/{canonical_artifact.rs,package_artifact.rs}`
  advertise schema 8. The old schema-7 constant remains only as historical metadata.

Semantic adapters:

- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/artifact/operational.rs`:
  operational adapters, body reachability, native leaves, public root selection.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/artifact/export.rs`:
  stable body records, call specialization, dispatch, conditional capabilities,
  evidence, pattern provenance, and sorted stable constant reads.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/artifact/roots.rs`:
  type/value/evidence roots for the transported closure.
- `/Users/altunhasanli/telos-lang/telos/telos-semantic/src/artifact/import.rs` and
  `artifact/import/proof.rs`: budgeted reconstruction into the same program table.

Decisions that must survive continuation:

- Public entries require explicit public visibility and declared `const`.
  Bounded inherent methods can be absent from the ordinary declaration surface;
  inspect their exact canonical conditional member, including its visibility.
  Missing visibility must not default to public.
- Registered native leaves do not require Telos body records.
- Reachability includes exact calls, assumed witness candidates, and derived
  conformance rule candidates. Helpers do not gain source visibility or direct
  foreign static-entry authority from table presence.
- Call rows carry the self-contained checked authority from lowering. No new
  expression-ordinal link was added merely to repeat checking during load.
- Match rows retain exact checked provenance: `match_expression` and
  `arm_index`. Import uses the referenced wire checked arm through the existing
  budgeted `ProofImport::pattern`, preserving its proof context without an
  unmetered recursive clone. Binding sets must equal the checked arm, and local
  slots must be unique and in range.
- Records are sorted after conversion to portable identities. Stable project
  order can differ from native resolved-project order.
- A local Exact call requires a canonical signature. A local Telos target also
  requires a body record. Native targets may be bodyless; assumed requirement
  rows use witnesses; foreign targets defer to dependency linking and execution
  boundary authority. No local helper is required to declare `const`.

## 6. Tests and package edits already present

### Compiler and materialization probes

`/Users/altunhasanli/telos-lang/telos/telos-core/tests/core/modules/measure_probes.rs`
contains:

- `measure_weight_reduces_with_its_checked_quantity_type`: passed source proof above.
- `materialized_measure_weight_keeps_its_exact_runtime_type`: compiled, then failed
  at `ProgramCompiler::compile_analyzed`. After that call succeeds, it will assert
  exact checked/static data types and Closed metadata recipes for `kg`, `mps2`,
  `N`, and `weight`, including their applied origins and concrete arguments in
  `compiled.semantic_metadata`, then execute main and require final `15000` output.

The test's bounded failure summary preserves Invalid error text and only related
non-Reduced constants. Do not replace it with a variant-only `Invalid` label; that
previously hid the first real failure and caused an unnecessary expensive rerun.

An additional synthetic runtime-consumer test was removed because the existing
package quantity suite already executes `kg(1500) * mps2(2)` and observes through N.
Keep the recipe proof and the package runtime gate as distinct evidence.

### Source-denied tests: compiled, never executed

New file:
`/Users/altunhasanli/telos-lang/telos/telos-core/tests/core/modules/static_callable_artifact.rs`.
Registered as `modules_static_callable_artifact` in `telos-core/tests/core/mod.rs`.

1. `const_entry_executes_reachable_private_helper_from_source_denied_provider`:
   builds a provider, deletes its source before consumer compilation, executes
   `const entry` through private and public inferred helpers, and requires `43`.
   It also checks private helper inaccessibility and exact
   `static.callee-not-const` rejection of the public ordinary helper. That ordinary
   helper is reachable from the const entry, so its body is transported; transport
   must not authorize a direct foreign static call.
2. `measure_const_weight_reduces_from_source_denied_provider_artifact`:
   copies measure into scratch, builds its artifact, removes the copied provider
   sources, then builds the real const-weight consumer. It asserts artifact
   Quantity/Force/Rational type arguments, nested Rational(15000,1), and runtime
   `15000\n` after both source trees are removed.

These tests do not delete the real package source.

### Package changes

- `packages/measure/src/unit/linear.telos`: `LinearUnit.call(_)` declares `const`.
- `packages/measure/src/quantity/quantity.telos`: `Quantity.*(_)` declares `const`.
- `packages/measure/tests/projects/const-weight/src/main.telos`: obsolete suffix
  expressions were replaced with `mps2(10)` and `kg(1500)`.
- Existing main still contains the acceptance constants and runtime observation.

## 7. Latest blocker and validation ledger

### Passing

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-semantic \
  --test semantic static_callable_execution::
```

16 selected, 16 passed, 5.04 seconds. Includes generic direct invocation,
same-project nested namespaces, and foreign exact native equality.
[Saved suite log](evidence/2026-11-01/semantic-callable-suite.log).

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-compiler-artifact \
  --test semantic_world_callable_analysis_test \
  static_callable_body_codec_requires_exact_owner_lane_and_checked_references
```

One selected, one passed after the final local-target closure hardening.
Covers valid round trip and malformed owner, lane, index, match provenance,
binding, slot, signature, and body references, plus Native/foreign/Assumed controls.
[Saved codec log](evidence/2026-11-01/artifact-callable-codec.log).

The exact M5 command in §4 passed one test.

```sh
CARGO_INCREMENTAL=0 cargo build -j 2 -p telos-cli -p archon
```

Latest build passed in 1m39s after the final artifact validator change.
[Saved build log](evidence/2026-11-01/tools-build.log).

```sh
./target/debug/telos universe ensure --state .telos --output artifacts/universe.telosc
```

Final invocation completed with exit 0 and no output. `artifacts/universe.telosc`
is modified. The command/result and artifact hash are recorded in
[universe-ensure.txt](evidence/2026-11-01/universe-ensure.txt).
An earlier invocation was terminated before that final tool rebuild; it is
incomplete evidence and is superseded by the completed invocation.
No post-refresh Archon load/check/run was performed.

`git diff --check` passed at the stop boundary. No formatting command was run.

### Completed M6 failure — the immediate resume target

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core \
  modules_measure_probes::materialized_measure_weight_keeps_its_exact_runtime_type -- --exact
```

The merged target compiled in 1m17s. One test ran and failed after 159.84 seconds:

```text
measure compiles with its reduced constants: Semantic(ProgramSemanticDiagnostics(
universe:collections.array: Error NameUnresolved: unresolved name `IndexError` ...
universe:collections.array: Error NameUnresolved: unresolved name `None` ...
universe:collections.array: Error NameUnresolved: unresolved name `Some` ...
...
universe:text.substring: Error NameUnresolved: unresolved name `first` ...
universe:text.substring: Error NameUnresolved: unresolved name `byteCount` ...
```

The full log has 339 `Error NameUnresolved` lines; this is a line count, not a
deduplicated diagnostic count. Failure is at
`ProgramCompiler::compile_analyzed(&analyzed).expect(...)`, before recipe assertions
and before VM execution. No runtime `15000` has been observed in this continuation.
[Full saved failure](evidence/2026-11-01/measure-materialization-failure.log).

Classification: C / unresolved as introduced versus baseline. No clean
predecessor comparison was performed. The missing names are in Universe modules;
this does not establish that measure's types, static value, materialization, or
library source is defective. Do one bounded owning-path investigation. Do not
repair hundreds of library references, weaken the compiler's semantic gate, or
declare these errors baseline without evidence.

### Earlier Archon check: expected stale-format failure

The only check with the newly built schema-8 tools ran before the Universe refresh:

```sh
./target/debug/archon check --toolchain . --manifest-path packages/measure/Archon.toml
```

```text
error[toolchain.selection.failed]: universe artifact ./artifacts/universe.telosc:
container error: unsupported section schema for SEMANTIC_WORLD: 7
```

[Saved output](evidence/2026-11-01/archon-check-before-universe-refresh.log).
This led to the successful final ensure command. The check has not been retried;
do not treat that stale-format result as the current artifact's failure.

### Not run

- Post-refresh `archon check`, `archon run`, or `archon test --test runtime`.
- Either new source-denied core test.
- `archon run` for the const-weight dependency fixture.
- Any M8 catalog verification; its source patch has not been applied.
- Workspace tests, clippy, docs, formatting, package sweeps, release gates.

The two existing unused-import warnings remain in
`checker/annotation_elaboration.rs` and `core_surface/conformance.rs`; they were
not repaired as unrelated work.

## 8. Concrete M7 risk already found, not patched

Inspect
`/Users/altunhasanli/telos-lang/telos/telos-semantic/src/session.rs`,
`static_constant_binding_states`.
It obtains the constant's result type only from
`product.checked.as_ref().and_then(|checked| checked.result_type)`.

Artifact import in `artifact/import.rs` reconstructs constants with
`checked: None` and `authority: Some(StaticConstantAuthority { result_type, ... })`.
Thus source-free `kg`/`mps2` can lose their published type during consumer constant
rechecking despite the relocated canonical authority being present.

This is verified source evidence, not yet a reproduced source-denied failure.
When the first consumer failure points there, the owning correction should consume
the existing canonical `authority.result_type` with the appropriate source fallback.
Do not infer a type from a spelling, invent a second cache, or keep provider source
available to make the consumer work.

A lower-level API observation remains: callers can supply `with_callable_programs`
without the optional authority callback. The normal repository constant-session
path supplies both; no normal language-path bypass was found. Do not expand this
continuation into an unrelated API redesign without a reached requirement.

## 9. Prepared M8 migration — durable, unapplied

The worker prepared `/tmp/telos-measure-catalog.patch`. A durable identical copy is
[M8-measure-catalog-prepared.patch](M8-measure-catalog-prepared.patch).
It changes 88 bindings across 11 modules to `const`.
`git apply --check` passed while preparing it; recheck against the live tree before
application. No files under `packages/measure/src/standard/**` were changed by this
continuation, and `packages/measure/SKELETON-STATUS.md` was not updated.

The patch covers the remaining supported base/prefixed/time units, geometry,
mechanics, temperature, chemistry, electromagnetism, nuclear, photometry, accepted
units, information units, and exact angle units. Decimal Prefix values and base
dimension constants were already const.

Seven bindings are deliberately excluded from the prepared patch:

| Binding | Module | Verified unsupported operation |
| --- | --- | --- |
| `mebi`, `gibi`, `tebi` | `standard/information.telos` | `1024 ** 2/3/4` selects ordinary native `Number.**(_)`, absent from the const registry |
| `MiB`, `GiB`, `TiB` | `standard/information.telos` | Depend on the three runtime IEC prefixes above |
| `deg` | `standard/si/angle.telos` | `math.pi / 180.0` selects ordinary native `Number./(_)`, absent from the const registry |

Evidence: `packages/universe/src/scalar/number.telos` declares `/` at line 26 and
`**` at line 41 without `const`; `telos-semantic/src/const_native.rs` has no rows
for them. Float representation itself exists, and math.pi is already const.
Additional Float operations may also need support before degree construction can
be fully static; do not claim division is its only eventual requirement.

`kibi` uses `Rational.whole(1024)` with no builtin power, so `kibi` and `KiB`
are included. Geometry's `m ** 2` and similar expressions call the same-package
unit/Dimension/Rational implementations, not builtin `Number.**`.

Apply this patch only after the source/runtime and source-denied closure gates.
Then follow the first concrete catalog blocker and update SKELETON-STATUS with
the verified result and any bindings remaining `let`. Do not add package-specific
evaluator exceptions or substitute numeric literals to conceal missing operations.

## 10. Narrow resume sequence

1. Confirm branch, HEAD, dirty state, and that no previous task processes remain.
   Read the M6 failure and test boundary above; do not rerun it unchanged yet.
2. Run the first post-refresh package check with the already built tools. This
   discriminates the current artifact-backed Archon path from the failed default
   ProgramAnalyzer/compiler path:

   ```sh
   ./target/debug/archon check --toolchain . --manifest-path packages/measure/Archon.toml
   ```

3. Trace the owning cause of the M6 Universe diagnostics. Inspect
   `ProgramCompiler::compile_analyzed`, the analyzer/canonical image authority used
   by the test, and one representative unresolved name such as Array's `IndexError`.
   Classify source versus artifact handling with a small probe. Preserve complete
   name authority and avoid a broad Universe repair without architectural evidence.
4. After a concrete correction, rerun the exact M6 recipe test, then:

   ```sh
   ./target/debug/archon run --toolchain . --manifest-path packages/measure/Archon.toml
   ./target/debug/archon test --toolchain . --manifest-path packages/measure/Archon.toml --test runtime
   ```

   Require executed `15000`, exact recipe arguments, and ordinary runtime calls on
   materialized units. Follow the previously known conditional `toString` issue
   only if these gates actually reach it.
5. Run the two source-denied tests together using their module filter; shared
   full-Universe fixture setup can then be reused within that test process:

   ```sh
   CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core \
     modules_static_callable_artifact
   ```

   They are two authored tests, not a previously completed two-test gate.
   Fix the first actual artifact export/import/authority blocker. Keep source
   denied before consumer compilation, not merely before execution.
6. Run the real fixture:

   ```sh
   ./target/debug/archon run --toolchain . \
     --manifest-path packages/measure/tests/projects/const-weight/Archon.toml
   ```

7. Recheck and apply the prepared catalog patch, then run the focused package
   check/run/runtime gates on that coherent migration. Document the unsupported
   bindings and leave genuine unsupported paths as runtime `let`.
8. Review the scoped diff, update CHECKPOINT, write the completion walkthrough and
   next handoff, and report exact completion versus verification. Commit/push only
   within the user's delivery authorization; none has been done in this session.

If Rust source changes, rebuild only `telos-cli` and `archon`. Compiler source is
part of the producer fingerprint; refresh the Universe artifact with those current
tools when required. Do not generate it with a stale binary and then weaken loader
checks when a newer test binary rejects its provenance.

## 11. Limitations and areas not to reopen

Carry forward the previous handoff's limits unless a named gate reaches one:

- Incremental caching of program-derived constant edges is not implemented (A02).
- Literal interning covers every lowered callable body; witness reachability is
  conservative.
- `CompilerDerived` evidence remains unsupported by static callable execution.
- `InherentCallable { conditional_impl: Some }` remains blocked in evidenced
  selections.
- The WorkspaceFixture stable-identity panic remains a known unrelated fixture
  limitation; use a fixture with the required identity context rather than
  weakening persistent identity rules.
- Some Invalid outcomes remain diagnostically silent. The Reduced-only artifact
  validator remains the required last line of defense.
- Portable callable records/codecs are implemented and codec-tested, but their
  source-denied integration is still unverified.
- Broad verification and release certification remain deferred.

Do not re-explore the closed Bool lazy-operator issue, derived conformance frame
transport, the fixed direct-callee read producer, or the native registry guard
mistakes. Do not patch `weight`'s old UnboundBinding symptom: source weight now
passes its exact proof. The immediate unfinished gate is compilation/runtime
materialization with the Universe diagnostics described above.
