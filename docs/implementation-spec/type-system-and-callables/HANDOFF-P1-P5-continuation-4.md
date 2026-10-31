# Handoff 4: full implementation of P1–P5

Date: 2026-10-31. Supersedes `HANDOFF-P5.1-continuation-3.md` for scope. Earlier handoffs stay
valid for their historical detail; where they disagree with this file, this file wins.

Goal: take P1 through P5 (all phases in `implementation-state.md` §3, phases 1, 2a, 2b, 2c,
3, 4, 5, 6, 7) from PARTIAL/NOT_STARTED to IMPLEMENTED, with verification that is
recorded, not claimed. Nothing in the spec changes without an owner decision (§6).

Status at handoff: P1 IN_PROGRESS/PARTIAL, P2 IN_PROGRESS/PARTIAL, P3 IN_PROGRESS/PARTIAL,
P4 PROPOSED/NOT_STARTED, P5 PROPOSED/NOT_STARTED. All verification UNVERIFIED beyond the
targeted runs listed in §4. No release-certification claim is made.

## 1. Start here, in this order

1. `CLAUDE.md` (repo root) and `docs/workspace-layout.md`.
2. `implementation-state.md`: §3 phase ledger, §4 invariants, §9 consultations, §10 update log
   (read the last 15 rows).
3. [`evidence/semantic-targeted-failures-2026-10-31.md`](evidence/semantic-targeted-failures-2026-10-31.md):
   every current semantic failure, grouped into clusters with code pointers. This is the
   entry point for WP-1 below. Raw logs are in `evidence/targeted-2026-10-31/`.
4. `plans/P1-classifiers-kinds-and-packs.md`, then P2, P3, P4, P5 in that order.
5. The three incident files: `evidence/p2-imported-constant-publication-incident.md`,
   `evidence/p5-1-string-type-test-linking-incident.md`, `evidence/p5-1-corpus-triage-2026-10-31.md`.
6. Shared decisions: `README.md` AD-1 … AD-10. AD-3 (builtin identity) and AD-8 (schema
   bumps) constrain most of P1.
7. Owner-facing docs: `docs/specs/` for normative rules, `docs/decisions/` for ADRs/TDRs.

Use `graphify query "<question>"` for "where is X defined" or "what calls Y" before a
broad grep (repo `CLAUDE.md`).

## 2. Working tree you inherit

- Base `main` at `65ed85620`. **Nothing from this pass is committed.**
- ~290 modified or untracked paths belong to other sessions (P2–P5 work, Universe source,
  parser, docs, runtime). Preserve them. Read the diff before editing a file (`git diff -- <path>`).
- Known other-session WIP that affects test results:
  - `telos-modules/src/interface.rs`: uncommitted `Statement::Function` →
    `InterfaceError::ModuleFunctionUnsupported` branch (P3 WIP). Check it first when a Universe
    interface error appears.
  - `artifacts/universe.telosc` is modified (regenerated after the producer-fingerprint change).
- Edits made in the 2026-10-31 targeted pass (uncommitted, small, verified):
  - `telos-semantic/tests/semantic/capabilities/traits.rs`: test-only `universe.random` override
    gained `class SecureRandom {}`, `class EntropyError {}` and their exports (needed because
    `universe.crypto` imports both). Test passes.
  - `telos-core/tests/core/object_model/invariants.rs`: floor census. Removed stale
    `System class#monotonicNanoseconds` (native is on source-owned `SystemClock`, audited in
    `native/contracts.rs`). Added 15 installed natives as **unratified** (no ADR record); counts 282.
    Test passes. Owner must ratify or remove those 15 rows (§6).
  - `implementation-state.md`: update rows dated 2026-10-31.

## 3. Working rules (from the handoff chain and repo memory)

- **No `cargo fmt`.** It rewrites ~200 unrelated files.
- Cargo: `-j 2`, `RUST_TEST_THREADS=2`, `RUSTFLAGS=''`. One cargo process per target dir at a
  time. Check for a running runner before starting another: `ps -axo pid,etime,command | grep -E "cargo|target/debug/deps"`.
- Killing `cargo test` does not kill its test binary. Find orphans: `ps -axo pid,etime,command | grep target/debug/deps/`.
- `scripts/test.sh` does **not** exist. Use cargo directly:
  - semantic, full (~35 min): `cargo test -p telos-semantic --test semantic`
  - semantic, one group: `cargo test -p telos-semantic --test semantic -- semantic::incremental::type_members`
  - core: `cargo test -p telos-core --test core -- <filter>`
  - corpus (~4 min): `cargo test -p telos-core --test language-corpus -- <label>`
  - one fixture: `cargo run -q -p telos-core --bin telos -- <file>`
- **Rebuild the Universe artifact** after any compiler change or Universe source change:
  `cargo run -q -p telos-cli --bin telos -- universe ensure --state packages/universe/.telos --output artifacts/universe.telosc`
  (verify the `telos-cli` crate and binary exist before relying on this; the tests load the
  committed artifact and do not recompile Universe, so a stale artifact hides or fakes compiler changes).
- macOS shell is fish. Use `bash -c '...'` for multi-line shell. `sed -i` needs an empty suffix
  (`sed -i ""`). No `timeout` command; use background jobs.
- Long runs: start in background, do not poll in a loop. Read the log when done.
- After code edits: `graphify update .` (AST only; takes >2 min on this tree, so background it).
- Log every real gate result in `implementation-state.md` §10 with the exact command and counts.
  Log negative results too.
- **Never weaken a test assertion or the conservative phase-evidence fallback without an owner
  decision.** Fix the producer or the expectation, and say which.
- Probes: when you add `eprintln!` probes, record the file and restore it from `git show HEAD:<path>`
  or a saved copy, then confirm `git diff --stat -- <path>` is what you expect.

## 4. Verification state

### 4.1 Semantic (targeted, 2026-10-31)

Full baseline list: `evidence/semantic-baseline-failures-2026-10-30.txt` (136 names).
Targeted run over the 47 baseline groups: 652 passed, 135 failed, 0 new failures, 1 baseline
test now passes (`golden::type_diagnostics::rich_diagnostic_d_refined_branch_return_mismatch_keeps_refinement_and_return_check`).
After the traits fix in §2, 134 failing. Full suite has **not** been run in this pass; tests
outside the 47 groups are unverified.

### 4.2 Core

- `floor_census_matches_installed_bindings`: passes after the §2 amendment.
- Other core tests: not measured in this pass. Run the whole `--test core` once and log the counts
  before changing core code, so the next gate has a baseline.

### 4.3 Corpus

- Last measured: 23 passed / 49 failed of 72 groups (2026-10-31, `evidence/p5-1-corpus-triage-2026-10-31.md`).
- Dominant causes there are not `is`-related: `constructor.semantic_product_missing`,
  Iterable default methods not installed on List/Pack/Bytes/Range, missing canonical
  for-iteration lowering spec, `constructor.super_required`, `type.generic.underconstrained`,
  `Future`/`ArgumentError` missing from the prelude. Record new failures against this list.

### 4.4 Gate definitions

Gates are named in each plan (P1 §7 G3–G5 etc.). Use the plan's own `rg` checks. A gate is
not passed until its command output is in the log.

## 5. Work packages

Do them roughly in this order. Each WP names its plan section, the first file to read, and
what done looks like. Finish or explicitly park a WP before starting a dependent one.

### WP-1 Clear the cheap semantic clusters (1–2 days)

From `evidence/semantic-targeted-failures-2026-10-31.md` §4 and §6.

1. §4.3 `static_recursive_evaluation` fixture parse error (21 tests). First confirm the rejected
   construct (bisect the `main` literal in `static_recursive_evaluation.rs:15`). Decide: migrate
   the fixture (retired syntax) or fix the parser. Do not touch the parse assertion.
2. §4.2 alias with `TypePack` binder not published (`static_definition.rs`, `annotation.rs`
   `TypeArgumentKindMismatch` sites). Probe the lowered argument's kind and the expected kind,
   then fix the lowering. Remove the probe.
3. §4.5 associated static-domain catalog (`annotation.rs:2667/2670`, "unknown type member `State`").
4. §4.7 tuple subscript reduction (`Tuple::At`), 6 tests.
5. §4.11 `EmptyRecord` duplicate export in `packages/universe/src/collections/record.telos:13` vs `:23`.
   Real Universe bug. Check the two `exports.insert` sites in `telos-modules/src/interface.rs`.

Done when: each named test passes in its group, the group run shows no new failure
outside the baseline, and the result is logged.

### WP-2 P1: canonical builtins and pack/row facade retirement (plan T3, T10)

Plan: `plans/P1-classifiers-kinds-and-packs.md` §T3 and §T10; gates G3, G4, G5 in §7.

- **T3 (C in the pasted handoff)**: `telos-semantic/src/typing_builtins.rs` still rebuilds module
  paths with `typing_module(leaf)` and `find(leaf, name)`. AD-3 requires resolving through the
  catalog's canonical key→declaration association. The catalog already has
  `UniverseSourceDeclarationCatalog::declaration_for(UniverseKey)`
  (`telos-modules/src/builtin_interface.rs`). The missing piece is `UniverseKey` variants for the
  builtins (T3 design: `UniverseKey` variants and prelude-flagged `UNIVERSE_BINDINGS` rows for
  `Type`, `Kind`, `Any`, `Never`, `Dynamic`). Adding variants touches exhaustive matches in
  `telos-native-meta`, `telos-native-surface` (generated), and `telos-core`. Check with
  `rg "UniverseKey::" -l` before adding.
- **T10**: pack/row facade retirement. Canonical `PositionalPack<T>::View`, `LabeledPack<T>::View`,
  `CompletePack<T>::PositionalEntries/LabeledEntries`; remove `RecordFields`, `Record::Fields`,
  `TypePack`/`LabeledTypePack`/`CompleteTypePack` declarations; delete `intrinsic_static_facade_kind`
  (`telos-semantic/src/declarations.rs` ~918) and the `domain_facade` flag path.
- **Before T10**: capture pre-migration outputs of `lang collections`, `lang rest`,
  `lang values`, `typing_integration` (gate G4 requires byte-identical output except new negative
  cases). Without this capture, G4 cannot be checked.
- **Blockers already known**: a stopgap in `telos-core/src/compiler/lib/mod.rs` (`Statement::Data`
  arm) skips non-sum `intrinsic data` only when `TypingBuiltins::shared()` classifies it **and**
  no `data_decls` lowering spec exists. Removing the second clause breaks bootstrap
  (`Parameter`). Keep both clauses until T10 removes the spec-less `Parameter` case.
- The `floor_census` assertion and `universe.typing` source layout interact here; coordinate
  with §2 census ratification.

Done when: G3, G4, G5 commands are logged with output; `artifacts/universe.telosc` regenerated;
negative fixtures under `telos-core/tests/fixtures/language/kinds/negative/` exist and pass.

### WP-3 P1: value-pack classifiers in type lambdas (T9) — blocked by WP-2

Plan §T9. Type-lambda records keep only binder kinds/modes, so a value-pack classifier that
depends on an earlier binder cannot be represented. Design the capture-safe representation
against the telescope rules (T12) before touching the codec (`telos-type-meta`,
`telos-compiler-artifact/src/semantic/type_store.rs`). Schema bump per AD-8: inspect the live
constants first; do not guess the version.

### WP-4 P1: classifier syntax, elaboration, kind checking (T4, T5, T6, then T12 telescopes)

- T4 `telos-ast`: `ClassifierSyntax`, classifier-mode parsing; retire `KindSyntax`, `StaticDomainSyntax`
  (136 `KindSyntax` uses in 11 files).
- T5 `telos-semantic/src/types/classifier.rs` (new): `elaborate_classifier`, `split_classifier`,
  replace `resolve_static_domain` (31 uses in 8 files) and delete `resolve_form_as_kind`.
- T6 `telos-semantic/src/types/fits.rs` (new): `argument_fits`, `Fit`, `FitFailure`; `KindApplicationError`
  variants (23 uses in 4 files).
- T12 telescopes and bound references: NOT_STARTED. Needed by WP-3.
- Note: WP-1 §4.3 may be a T4 symptom (classifier-mode parse). Check that first.

### WP-5 P2: static data and `const` (phases 2b, 7)

Plan: `plans/P2-static-data-and-const.md`, `static-data-and-const-contract.md`.

- Value graph export: `telos-semantic/src/metadata/export.rs:710` refuses `StaticArgument::Value`
  with a `TypeId::DUMMY` placeholder ("lands with the paired value graph in P2 T5"). This is the
  root of 10 failing tests (see the failure doc §4.1). Implement the value graph and report the
  real node, not `DUMMY`.
- Open items (pasted handoff §F): imported static data loses callable authority
  (`imported_static_data_survives_source_free_package_chain`, "module static binding references an
  absent callable analysis"; see `evidence/p2-imported-constant-publication-incident.md`).
  Fix without loosening the exporter or wire-validator invariant.
- Stable-identity check for census roots; four `MetadataPoolId(u32::MAX)` placeholder callers in
  `semantic_lowering.rs`; legacy static domains and associated-data publication; T4 variant
  materialization (partial) and T5.
- Phase 7 (`const`) stays blocked on P3 and P5.

### WP-6 P3: module functions (phase 2c)

Plan: `plans/P3-module-functions.md`, `module-functions.md`. P3.1 (AST/parser) and P3.2 (canonical
signatures for unique functions) are done. Open:

- Body checking and scheduling for module functions.
- Linking; `CallFunction` opcode (AD-7 bytecode budget, disassembler, artifact codec, validator,
  spec row). Note: `InvokeConditional` compaction (AD-7) landed 2026-10-30 with a u32 side table.
- Per-module holder class with kind-aware ancestry (`Module` vs `Package`, plan T5). The package
  behavior-class ancestry decision is already resolved (`implementation-state.md` §9, P3).
- Artifact export/import of module functions: export currently filters holder rows, import
  leaves the table empty.
- Selector-aware exports (TDR-0102, already ratified).
- Interface builder currently rejects `Statement::Function` (the uncommitted WIP in §2). Keep that
  rejection until body checking exists, then remove it with the feature.

### WP-7 P5.1 leftovers and P5 (membership kernel, phase 6) — after WP-2 and WP-4

Plan: `plans/P5-membership-kernel.md`, `membership-kernel.md`. P5.1 is IN_PROGRESS.

- Owner decisions still open (§6): pack `is in` requires a tuple (iterables rejected);
  user `is` overrides no longer affect catch/pack matching; what `x.is(Y)` as an explicit method
  call should diagnose (TDR-0103 is silent).
- Infix `is` for typed subjects in Universe sources; P5.8 runtime `Testable<B>` right sides
  (two variable-RHS sites in `behavior.telos`, `method.telos`); P5.14 legacy retirement
  (`TypeTestClasses`, remaining `IsMembership` lowering in `compiler/lib/expr.rs` ~2390).
- **Read before touching**: `evidence/p5-1-string-type-test-linking-incident.md`. A duplicate
  runtime dependency obligation (`scalar.string` → `text.substring`) appears when
  `Substring.hasInstance` is replaced by `other is Substring` in `String.==`. The owner chose to
  join identical `CompilerGeneratedRead` records while keeping provenance and the linker check; the
  first try (metadata projection) was reverted. Get adviser guidance before another try.
- Trial binding `[Number, String]` fails with `metadata export error: non-exportable internal form`.
  Same family as WP-5.
- Corpus: the catch-override fixture catches an error constructing `Oops` rather than the intended
  one, so `on_matching_ignores_user_is_override` is the only current proof of handler override
  immunity. Keep it.

### WP-8 P4: `universe.typing` facades and runtime type values (phases 4, 5) — after WP-2, WP-7 start

Plan: `plans/P4-type-values.md`, `type-values-runtime.md`. NOT_STARTED. Pieces:
`ValueTag::TypeForm`, `TypeInternTable`, `LoadTypeConst`, shared algebra trait
(`telos-type-meta::algebra`, AD-4), `universe.typing` facades. The four residual-closure questions
in `implementation-state.md` §9 await architectural classification; the consultation request
there is DRAFTED, not sent. Do not start P4 until P1 T10 and P5.1 leftovers are closed (pasted
handoff, §H).

## 6. Decisions the owner must make (do not decide these in code)

1. The 15 unratified floor-census natives (§2): ratify with ADR amendments or remove.
2. Pack `is in` tuple-only and override immunity for candidate membership (P5 plan records the
   owner's choice; the normative specification owner is still to be located).
3. `x.is(Y)` explicit-call diagnostic (TDR-0103).
4. Imported binding target identity: `imported_resolution` tests disagree between test name and
   assertion (failure doc §4.8). Check `docs/specs/` modules/imports, then decide.
5. Evidence status for empty and unknown aggregates (failure doc §4.4): the spec decides whether
   these are `Assumed` or `Established`.
6. Residual-closure questions for P4/P5 (`implementation-state.md` §9): classify each as normative
   conflict, VM gap, plan obligation, or catalog work.

If the owner has not decided, do not change the spec or the tests to match the code. Log the
question and move to the next WP that does not depend on it.

## 7. Evidence and logging

- Update `implementation-state.md` §10 for each gate run, with command, counts and date.
  The 2026-10-31 rows are the pattern to follow.
- New incident or triage files go in `evidence/`. Do not put scratch outputs in the repo; copy
  the ones you need into `evidence/targeted-<date>/` like the 2026-10-31 run did.
- The claude-mem observer was refused credentials on 2026-10-23 (`Claude Code reported the
  observer as signed out`). Session notes from this pass are not in memory. Fix with `/login`
  before relying on memory search.

## 8. Git

- Do not commit or push unless the owner asks. The tree has ~290 other paths; a commit must
  include only the paths you own.
- Commit message trailer required by this environment:
  `Co-Authored-By: Claude Haiku 5.5 <noreply@anthropic.com>`
- Use `git add <path>` for the files you changed, never `git add -A`.

## 9. Definition of done for this handoff

- Every WP in §5 is either IMPLEMENTED with logged gates, or PARKED with the blocking decision
  named in §6 or the failing test cluster named in the failure doc.
- P1–P5 status rows in `implementation-state.md` §2 reflect the real state.
- No assertion weakened, no fallback bypassed, no Universe artifact left stale.
