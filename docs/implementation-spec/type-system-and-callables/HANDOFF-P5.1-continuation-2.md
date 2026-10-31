# Handoff 2: P5.1 `is` migration — Universe boots, regressions open

Date: 2026-10-31. Branch `main`, base `65ed85620`. **Nothing is committed.** The tree holds
~285 modified/untracked paths, most of them pre-existing P3–P5, Universe, parser, docs and
runtime work from other sessions (a peer "Phase 2b continuation" session exists). Preserve
it and read the relevant diff before editing. This file supersedes
`HANDOFF-P5.1-continuation.md` where they differ; that file's "Done" sections remain
accurate for AD-7, P2 and P3.2.

Read first: repo `CLAUDE.md`, `implementation-state.md` (this directory; see the
2026-10-31 update-log row), `evidence/p5-1-is-inventory.md`, `plans/P5-membership-kernel.md`,
`docs/decisions/accepted/0103-*.md`.

## Working rules

- No `cargo fmt` (rewrites ~200 unrelated files). Use `-j 2` (max 4), `RUST_TEST_THREADS=2`,
  `RUSTFLAGS=''`. Serialize cargo per target dir.
- `scripts/test.sh` in `CLAUDE.md` does **not exist**. Run cargo directly:
  - corpus: `cargo test -p telos-core --test language-corpus -- <label>`
  - core: `--test core -- <filter>`; semantic: `-p telos-semantic --test semantic -- <filter>`
- Run one fixture: `cargo run -q -p telos-core --bin telos -- <file>`. Use `cargo run`, not
  `target/debug/telos` (the binary needs `.cargo/config.toml` env for the Universe artifact).
- macOS: no `timeout` command. Redirect child stdin (`</dev/null`) in shell loops.
- The full `--test semantic` run takes ~35 min; the corpus ~4 min. Run them in the background
  and do not start other cargo work against the same target dir at the same time.
- Run `graphify update .` after code edits.

## State at handoff

The real tree's Universe **boots** (it did not at the previous handoff). Two fixes made it so:

1. `telos-semantic/src/types/specialization.rs::specialize_receiver_to_owner`: a class-object
   receiver whose owner has a `RECORD_ROW` parameter (`Record`) no longer calls
   `parameter_form` (asserts). It binds `StaticArgument::RecordRow` of an empty row with
   `RecordRowTail::Parameter(p)`.
2. `telos-core/src/compiler/lib/mod.rs` (`Statement::Data` arm): **stopgap**. A non-sum
   `intrinsic data` in a privileged Universe module whose path starts with `typing`, with no
   `data_decls` lowering spec, is skipped at compile time. Permanent fix is the P1 T10 design
   choice: give the typing facades (`Parameter`, `BoundType`, `Type`, `Any`, ...) bindings
   via `intrinsic_binding_for_source` (telos-semantic `declarations.rs:897`) or delete them.
   Guard test: `compiler_declaration_dispatch::intrinsic_structural_data_without_facade_semantics_fails_closed`
   (must keep passing; the first, wider version of the stopgap broke it).

Also: `Behavior.hasInstance` is now `hasInstance(_ value: Dynamic) -> Bool`
(`packages/universe/src/object/behavior.telos:41`). The previous handoff's other P5.1 edits
(≈250 `.is(` rewrites, catch ancestry check, `TypeTestAnyOf` opcode, bodyless-`intrinsic`
members in privileged Universe, no `is`/`is!` injection in `checker/context.rs`) are unchanged.

## Verification results

- `cargo check --workspace --all-targets`: clean (2 pre-existing unused-import warnings in
  telos-semantic: `resolve_static_generic_value`, `lower_kind_spec`).
- D2 (`X.hasInstance(v)` on value-position names): every prelude class name probed responds
  and returns Bool; Option/Some/Tuple/Record/Int/Float/String positives are correct.
  Names needing an import (`Date`, `Rational`, `ArgumentError`, `Instant`, ...) were not
  probed; `Bytes.hasInstance(Bytes.fromList(..))` was not confirmed (a diagnostic-rendering
  panic in `telos-diagnostics/src/snippet.rs:151` fires on the runtime error from
  `Bytes.fromList` in a bare script — separate bug).
- Fixtures: the 3 new (`classes/catch_override_immune`, `membership/is_in_override_immune`,
  `membership/is_in_short_circuit_non_class`) and 22 migrated fixtures match `.expected` via
  the CLI. The 3 `metaclass_*` fixtures differ only by trailing newline (treat as pass). Four
  more fail for non-`is` reasons: `Future`/`ArgumentError` undefined in the prelude
  (`concurrency_future_timeout`, `argument_error_inherited_ctor`), `Map.new()` generic
  underconstraint (`map_wren_type`, `eager_operations_d1`), and `[1,2,3].map` missing
  (`iterator_direct_map_still_eager`).
- Semantic suite: 137 failures vs 136 in
  `evidence/semantic-baseline-failures-2026-10-30.txt`. One baseline failure now passes
  (`golden::type_diagnostics::rich_diagnostic_d_refined_branch_return_mismatch_keeps_refinement_and_return_check`).
  `explicit_impl_of_canonical_{product,sum}_is_rejected` pass again.
- Language corpus: 23 pass / 49 fail. **No baseline exists** (HEAD does not boot).
  First-failure messages are dominated by: `missing required canonical for-iteration lowering
  spec`; `[..] does not understand 'map(_)'/'each(_)'/'fold'/'contains(_)'` (Iterable trait
  defaults not installed on List/Pack/Bytes/Range); `constructor.super_required` /
  `constructor.semantic_product_missing` (also fails `catch_override_immune`,
  `inheritance/ctor_super_named`, 4+ `--test core` tests); `type.generic.underconstrained`;
  `@data` derive `String.new` resolving as a self-send. None mention `hasInstance` or type
  tests. Full per-test list: re-run the corpus; an earlier output was in the session
  scratchpad only.
- `--test core -- declaration_dispatch invariants catch is_in type_test`: 16 failures seen,
  of those the ones inspected are `constructor.semantic_product_missing`, the
  `@primitive` attribute parse error, and a census drift in
  `floor_census_matches_installed_bindings`. Not all were traced; re-check that none involve
  `is`.

## Open items, in order

1. **Two new semantic regressions** (caused by the `.is(` removal), both in
   `telos-semantic/tests/semantic/integration/phase_evidence.rs`:
   `contract_attribute_analysis_retains_receiver_and_owner_callable_generics` (coverage
   `Incomplete`) and `invariant_runtime_requirements_follow_the_selected_execution_mode`
   (Release retains `Ensured`/`InvariantValue` reads). Cause found: in
   `telos-semantic/src/phase_evidence.rs`, `attribute_argument_has_closed_runtime_dependencies`
   (~line 1449) requires every attribute expression to be ready and not unknown/dynamic. With
   the legacy `self.is(X)` the injected builtin made it closed. Infix `value is X` records two
   expressions with `(ready=false, unknown=true)` and `(true, true)`; `X.hasInstance(v)` gives
   `(false, dynamic)`. Tests currently use the infix form (`value is Required` with an
   `Object` parameter, `_payload is InvariantValue` with an `Object` field, `self is T and
   self is U` for the generics test) and **fail**. Decide: make attribute analysis treat a
   type-test operand as a closed type-form dependency (preferred; checker work), or rewrite
   the tests to a form that is closed. Do not weaken the assertions without a decision.
2. **Triage the 49 corpus failures** into (a) caused by this tree's peer work, (b) mine.
   Suggest: `git stash`-free approach — clone with `cp -cR`, and in the clone reset only
   non-`is` areas is impractical; instead bisect by message family above and confirm each is
   unrelated to `is`. A clean HEAD clone cannot boot (artifact build fails with
   "type application argument kind mismatch at node 729"), so there is no baseline.
3. **P1 T10 decision** (permanent replacement for the `typing.*` stopgap), then remove the
   stopgap and its census interaction (`native/source.rs` indexes non-facade intrinsic data;
   sums go through `compile_enum` and must not be skipped — `UnorderedTail` etc. have no
   `data_decls` entry).
4. Remaining P5.1: what `x.is(Y)` as a method call should diagnose (TDR-0103 is silent);
   infix `is` for typed subjects in Universe; P5.8 runtime `Testable<B>` RHS for the 2
   variable-RHS sites (`behavior.telos`, `method.telos`); P5.14 legacy retirement
   (`TypeTestClasses`). Behavior changes to confirm with the owner: pack `is in` requires a
   tuple of classes (iterables no longer accepted); user-defined `is` overrides no longer
   affect catch or pack matching.
5. Then P2 open items (stable-identity check for census roots; four `MetadataPoolId(u32::MAX)`
   placeholder callers in `semantic_lowering.rs`; no e2e Data static-constant test), P3 body
   checking/linking/persistence, and P1 T9/T10 (value-pack lambda classifier must be
   capture-safe). Details in the previous handoff.
6. Update `implementation-state.md` with real gate results as items close; create completion
   records only when a plan is actually complete.

## Status classification

AD-7: implemented, compile- and clone-verified. P2 phase 2b: IN_PROGRESS/PARTIAL. P3:
IN_PROGRESS/PARTIAL (P3.2 signatures landed). P5.1: IN_PROGRESS — Universe boots,
fixtures and focused checks pass, two semantic regressions open, corpus untriaged. No
release-certification claim is made.
