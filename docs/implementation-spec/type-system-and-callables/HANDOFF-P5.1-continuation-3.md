# Handoff 3: P1–P5 continuation after phase-evidence and T10-stopgap work

Date: 2026-10-31. Branch `main`, base `65ed85620`. **Nothing is committed.** The tree holds
~290 modified/untracked paths, mostly other sessions' P2–P5, Universe, parser, docs and
runtime work. Preserve it; read the relevant diff before editing a file. This file
supersedes `HANDOFF-P5.1-continuation-2.md` where they differ (its open item 1 and the T10
stopgap are now addressed; the rest still holds).

Read first: repo `CLAUDE.md`, `implementation-state.md` (latest update-log rows),
`HANDOFF-P5.1-continuation-2.md`, `evidence/*`, `plans/P1-…md` §T10, `plans/P5-…md`.

## Working rules

- No `cargo fmt` (rewrites ~200 unrelated files). Use `-j 2` (max 4), `RUST_TEST_THREADS=2`,
  `RUSTFLAGS=''`. Serialize cargo per target dir.
- `scripts/test.sh` does not exist; run cargo directly (AD-9 in `README.md`):
  - semantic: `cargo test -p telos-semantic --test semantic -- <filter>` (full run ~35 min)
  - core: `cargo test -p telos-core --test core -- <filter>`
  - corpus: `cargo test -p telos-core --test language-corpus -- <label>` (~4 min)
  - one fixture: `cargo run -q -p telos-core --bin telos -- <file>`
  - rebuild the Universe artifact after compiler or Universe-source changes:
    `cargo run -q -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc`
    (tests load the committed artifact and do **not** recompile; a stale artifact hides or
    fakes compiler changes).
- macOS: no `timeout`; redirect child stdin (`</dev/null`) in shell loops. Run long cargo jobs
  in the background; do not poll.
- Run `graphify update .` after code edits. Log real gate results in `implementation-state.md`.
- Never weaken a test assertion or the conservative phase-evidence fallback without an
  owner decision.

## Done this session

1. **Phase-evidence regressions closed** (both `phase_evidence` tests pass):
   - `telos-semantic/src/checker/body.rs`: `@requires`/`@ensures` analysis binds the callable's
     own parameters (`contract_attribute` block); `ClassInvariant` attribute analysis seeds
     fields via new `FieldLifecycleTable::seed_flow_for_constructed_owner`
     (`checker/field_lifecycle.rs`).
   - `telos-semantic/src/attribute_analysis.rs`: member-level `@invariant` now maps to
     `AttributeAnalysisContext::ClassInvariant`.
   - `telos-semantic/src/checker/type_test.rs`: a runtime-classified test records a `Runtime`
     import phase for its target roots.
   - `telos-semantic/src/phase_evidence.rs`: emits a `DeclarationRead` requirement for each
     `NominalAncestry` class of each runtime type test.
   - Fixture change: the generics test uses `@requires(self.check(self) and self.check(input))`
     with helper `check<V>(_ value: V) -> Bool`, since bare binders in `is` correctly yield
     `type-test.missing-type-witness`. Assertions unchanged.
   - Filtered semantic run (phase_evidence, type_test, attribute, contract, invariant,
     field_lifecycle): 127 pass, 8 fail, all 8 in `evidence/semantic-baseline-failures-2026-10-30.txt`.
     The full semantic suite was **not** rerun after these changes.
2. **P1 T10 stopgap replaced** in `telos-core/src/compiler/lib/mod.rs` (`Statement::Data` arm):
   a non-sum `intrinsic data` in privileged Universe is skipped only if
   `TypingBuiltins::shared()` classifies its `DeclarationId` (new `is_typing_builtin_facade`)
   **and** no `data_decls` lowering spec exists. Dropping the second clause breaks bootstrap
   (`artifact eager module universe:typing.domain left preallocated class Parameter
   unconsumed`) because `Parameter` has a spec and must compile. Verified: Universe boots,
   `compiler_declaration_dispatch::intrinsic_structural_data_without_facade_semantics_fails_closed`
   passes, fixture `membership/is_in_override_immune` matches `.expected`. Artifact regenerated.
3. `floor_census_matches_installed_bindings` still fails on native-binding drift (census lists
   `System class#monotonicNanoseconds`; ~15 `raw*`/`String#*` bindings installed but not in the
   census). Fails identically without the T10 change; untriaged.

## Remaining work, in suggested order

### A. Verify what is already changed (do first, ~1 h)
- Run full `cargo test -p telos-semantic --test semantic` in the background; compare failures
  to the baseline file (expect ≤136; the previous count was 137 with the two phase-evidence
  failures, so expect 135–136). Any new name outside the baseline is mine to fix.
- Run `cargo test -p telos-core --test core` and the corpus; record counts. Corpus baseline
  from before: 23 pass / 49 fail, dominated by non-`is` causes (below). Confirm no new
  failures mention `hasInstance`, type tests, `Parameter`, or bootstrap.
- Triage the census drift: decide whether the census list or the installed native bindings
  is stale (look at `telos-core/tests/core/object_model/invariants.rs:1186` and
  `native/source.rs`); fix the owner of the drift, not the test.

### B. P1 T10 remainder — pack/row facade retirement and spelling migration (phase 2a)
Plan: `plans/P1-classifiers-kinds-and-packs.md` §T10; gates G3, G4, G5 in §7.
- Universe: `collections/pack.telos` gains the generic canonical declarations
  `PositionalPack<T>::View`, `LabeledPack<T>::View`, `CompletePack<T>::PositionalEntries`,
  `CompletePack<T>::LabeledEntries` (normative shapes in the spec; no `CompletePack::Positionals`
  / `Labeled`, no TypePack view aliases). `collections/record.telos`: remove `RecordFields` and
  `Record::Fields`. Remove the historical `TypePack`/`LabeledTypePack`/`CompleteTypePack`
  declarations (in `collections/tuple.telos`) and their bounds.
- Compiler: delete `intrinsic_static_facade_kind` in `telos-semantic/src/declarations.rs`
  (~918) and the `domain_facade` flag path (`telos-ast` parser `parse_retired_type_data`,
  `AlgebraicDef::domain_facade`, ~20 uses in `telos-semantic/src/session.rs`,
  `algebraic_semantics.rs`, `declarations.rs`) once nothing declares them. Add the
  `domain.retired-pack-kind` / `domain.retired-row-kind` hints on failed lookup (plan §3 item 3).
- Migrate every retired spelling: the list in plan §4 ("Retired spellings elsewhere", e.g.
  `examples/telos-typing/**`, `benchmarks/perf003/.../shapes.telos`,
  `telos-core/tests/core/typing_integration/sources/rows/*.telos`, LSP fixtures) and the ~99
  Rust files with embedded Telos source strings. Find them with the G5 `rg` command in the plan.
- Add negative fixtures under `telos-core/tests/fixtures/language/kinds/negative/`.
- Gate: G4 (`lang collections`, `lang rest`, `lang values`, `typing_integration`) byte-identical
  to a pre-migration run except new negative cases. **Capture the pre-migration outputs first.**
  Regenerate `artifacts/universe.telosc`.
- T10 must land with P1 T9 (pack binders as values) as one series; T9 is blocked on T10.

### C. P1 T3 — canonical `TypingBuiltins` without path reconstruction
`TypingBuiltins::from_catalog` (`telos-semantic/src/typing_builtins.rs`) still rebuilds module
paths and names (`typing_module(leaf)` + `find(leaf, name)`). AD-3 requires consuming the
catalog's canonical key→declaration association. Replace, keep `classify`, and update the
three G3 `rg` checks to print nothing outside catalog definitions. The new T10 helper depends
on this table, so keep its behavior stable.

### D. P1 T9 — value-pack classifiers in type lambdas
Type-lambda records retain only binder kinds/modes; a value-pack classifier may depend on
earlier binders. Design the capture-safe representation against the telescope rules (T12)
before touching the codec (`telos-type-meta`, `telos-compiler-artifact/src/semantic/type_store.rs`).
Tests listed in plan §T9. Schema bumps per AD-8 (inspect live constants first).

### E. P5.1 `is` migration leftovers
- Behavior to confirm with the owner and record: pack `is in` requires a tuple of classes
  (iterables no longer accepted); user-defined `is` overrides no longer affect catch/pack
  matching (regressions `on_matching_ignores_user_is_override`, fixtures `catch_override_immune`
  and `is_in_override_immune`; the source-level catch fixture still fails for an unrelated
  constructor reason).
- Decide what `x.is(Y)` as an explicit method call should diagnose (TDR-0103 silent).
- Infix `is` for typed subjects in Universe sources; P5.8 runtime `Testable<B>` right sides
  (two variable-RHS sites in `behavior.telos`, `method.telos`); P5.14 legacy retirement
  (`TypeTestClasses`, remaining `IsMembership` lowering in `compiler/lib/expr.rs:~2390`).
- Unresolved incidents (read before touching): `evidence/p5-1-string-type-test-linking-incident.md`
  (duplicate `scalar.string`→`text.substring` runtime dependency obligation; owner chose to join
  identical `CompilerGeneratedRead` records while keeping provenance and the linker check; a first
  attempt in the metadata projection did not fix it and was reverted — needs adviser guidance
  before another try) and a trial binding `[Number, String]` failing with
  `metadata export error: non-exportable internal form`.

### F. P2 open items
- `imported_static_data_survives_source_free_package_chain` fails building the consumer:
  `module static binding references an absent callable analysis`. See
  `evidence/p2-imported-constant-publication-incident.md`; hypothesis (unconfirmed): imported
  facts inserted into the consumer's binding index lose callable authority. Fix without
  loosening either the exporter or wire-validator invariant.
- Stable-identity check for census roots; four `MetadataPoolId(u32::MAX)` placeholder callers in
  `semantic_lowering.rs`; legacy static domains and associated-data publication; T4 variant
  materialization (partial) and T5. Phase 7 (`const`) stays blocked on P3 and P5.

### G. P3 module functions
P3.1 (AST/parser) and P3.2 (canonical signatures for unique functions) landed. Open: body
checking and scheduling, linking, `CallFunction` opcode (AD-7 bytecode budget + disassembler,
artifact codec, validator, spec row), per-module holder class with kind-aware ancestry
(`Module` vs `Package`, plan T5), artifact export/import of module functions (export currently
filters holder rows, import leaves the table empty), selector-aware exports (TDR-0102).

### H. P4 and P5 proper (both NOT_STARTED)
P4: `universe.typing` facades, shared algebra trait (`telos-type-meta::algebra`), runtime type
values (`ValueTag::TypeForm`, `TypeInternTable`, `LoadTypeConst`). P5: `TypeTestPlan` pool,
`value_in_plan`, `TypeTestValue` opcode, catch migration. The four residual-closure questions
in `implementation-state.md` §9 await architectural classification; do not start these plans
until P1 T10 and the P5.1 leftovers are closed.

### I. Unrelated bugs observed (file separately, do not fix inline)
- Diagnostic-rendering panic at `telos-diagnostics/src/snippet.rs:151` on the runtime error from
  `Bytes.fromList` in a bare script.
- Corpus failure families, untriaged against a baseline (HEAD cannot boot): missing canonical
  for-iteration lowering spec; Iterable defaults (`map`, `each`, `fold`, `contains`) not
  installed on List/Pack/Bytes/Range; `constructor.super_required` /
  `constructor.semantic_product_missing`; `type.generic.underconstrained`; `Future`/`ArgumentError`
  missing from the prelude.
- Pre-existing `unused import` warnings in `telos-semantic` (`resolve_static_generic_value`,
  `lower_kind_spec`).

## Status classification

P1 IN_PROGRESS/PARTIAL (T10 stopgap replaced; T3, T9, rest of T10 open). P2 phase 2b
IN_PROGRESS/PARTIAL. P3 IN_PROGRESS/PARTIAL. P4, P5 PROPOSED/NOT_STARTED, except P5.1 which is
IN_PROGRESS (Universe boots; leftovers in §E). All verification UNVERIFIED beyond the focused
runs listed above. No release-certification claim is made.
