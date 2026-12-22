# Corpus Modernization and Consolidation Plan

**Branch:** `candidate/foundational-consolidation-20261216`  
**Worktree:** `/Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate`  
**Phase Scope:** Dedicated **Modernization & Consolidation** phase for the Telos language acceptance corpus, audit fixtures, math/special-value references, and Rust-embedded language fixtures.  
**Dependency Assumption:** Phase 1 owning-layer runtime/compiler fixes (`PackBuilderKind`, Universe/Native route-arm metadata, `Resource` slot-0 reservation, `attempt_bridge`, `@invariant`/`@post`, `RangeMap` `super()`, and `functional/pending/`) are executing in parallel or prior to final qualification. This plan introduces **zero** relaxations to semantic proof checks, `TupleFlow` provenance checks, `validate_specialized_call` identity checks, structured error authorities, or zero-allocation bytecode assertions.

## 1. Strategic Goals & Architectural Principles

The current language corpus (`telos-core/tests/fixtures/language/`, 1,044 live drivers across 52 top-level directories and 81 registered groups) carries four categories of technical debt from incremental migrations:

1. **Fragmented single-assertion files:** Hundreds of small `.telos` files each pay full VM bootstrap + Universe materialization overhead for 1–5 assertions, slowing full corpus execution and scattering related behaviors across legacy directories (`string` vs. `strings`, `iteration` vs. `iterator`, `absence` vs. `option`, `list`/`indexed-dict`/`mutable-bag`/`ordered-set`/`sequence` vs. `collections`, `random` vs. `random-syntax`).
2. **Legacy stdout-oriented testing & syntax:** Many fixtures still rely on `System.print(...)` + monolithic `//! @expect.stdout """..."""` blocks and pre-canonical control-flow selectors (`.match(...)`, `ifTrue(_, ifFalse:)`, `ifSome(...)`, `whileTrue(...)`) instead of granular `/// @expect` / `/// @expect.type` expectations attached to value statements and canonical `match` / `if` / `if let` / `while` syntax.
3. **Leaked internal metadata in viewer-facing source:** Fixture headers mix `//! area:`, `//! spec:`, `//! status: PASS`, ADR/PDR/TDR numbers (`PDR-0033`), spec section citations (`values-and-absence.md §3.1`), and internal milestone/gate identifiers (`H1`, `CV38`, `COLL006`, `LANG005`) into language source files that should read as clean, self-contained, viewer-facing behavioral specifications.
4. **Language tests buried in Rust & sidecar harnesses:** Substantial language behavior coverage remains hardcoded as Rust `r#"..."#` strings across `telos-core/tests/core/**`, `telos-cli/tests/**`, `telos-core/tests/fixtures/audit/`, and `telos-core/tests/fixtures/math_special_reference.tsv` (220 `mpmath 1.4.1` rows) rather than living in the unified TelosDoc corpus.

### Non-Negotiable Contracts

- **Never weaken coverage:** No assertion may be dropped, loosened, or reversed during consolidation or migration.
- **3-step verification for every Rust extraction:** Every migrated Rust test requires (1) passing original Rust test, (2) passing standalone `.telos` replacement, and (3) a deliberately wrong expectation control failing at expectation matching before the Rust test is removed.
- **Single-source serial Cargo hygiene:** Wrap every Cargo command in the shared lock:
  ```bash
  lock="$(git rev-parse --absolute-git-dir)/finalization-cargo.lock"
  (mkdir "$lock" || exit 75; trap 'rmdir "$lock"' EXIT; RUSTFLAGS='' RUSTC_WRAPPER='' <cargo-cmd>)
  ```
- **Preserve shared Universe artifact:** Keep the repository's shared Universe `.telosc` untouched during modernization; use `TELOS_UNIVERSE_ARTIFACT=''` for live-source runs and `/tmp/runner-full-universe.telosc` for isolated validated-artifact runs.

## 2. Target TelosDoc Fixture Standard

The reference model is `telos-core/tests/fixtures/language/tuples/construction/construction.telos`, extended with `@!group("...")`:

### 2.1 Module Header Contract

```telos
@!test
@!phase.run
@!group("absence.option")
//! `Some(value)` constructs an occupied `Option` through the class-side
//! `Some.call(_)` protocol and participates in `Option` instance membership.
```

- **Required attributes:**
  - `@!test`
  - `@!phase.run`, `@!phase.check`, or `@!phase.parse`
  - `@!group("<namespace>")` where `<namespace>` matches `^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$` (e.g., `"absence.option"`, `"arithmetic.operators.special_values"`, `"math.special.gamma"`, `"concurrency.fibers.continuations"`).
- **Forbidden header fields & tokens:**
  - Remove `//! area: ...`, `//! spec: ...`, and manual `//! status: ...`.
  - Keep concise, clear `//!` / `///` prose explaining the language semantics being verified.
  - Remove all references to internal spec filenames (`*.md §...`), decision records (`ADR-*`, `PDR-*`, `TDR-*`), invariant tags (`BIL-*`, `SE-*`, `ORD-*`), and planning/gate IDs (`H1`, `CV38`, `COLL006`, `LANG005`, `ACQ-*`, `T0*`).

### 2.2 Expectation Granularity & Structure

- **Granular value & type assertions:** Attach `/// @expect <value>`, `/// @expect(tolerance = <tol>) <value>` (already supported by `telos_semantic::expectations::parse_expect_tolerance` at `telos-semantic/src/expectations.rs:1743`), and `/// @expect.type <Type>` directly to bindings or value statements.
- **`@expect.stdout` restriction:** Allowed **only** in fixtures explicitly testing stdout/display/formatting/sink contracts (`telos-core/tests/language_corpus/output.rs`, CLI output tests).
- **Subtopic grouping & scope isolation:**
  - Group related positive behaviors into **one `.telos` file per cohesive subtopic** (e.g., `absence/option_construction.telos`, `arithmetic/float_special_values.telos`, `control_flow/loops_and_exits.telos`).
  - Use scoped blocks or named helper functions (`fn testOverflow() { ... }`) to prevent local variable collisions while keeping each file scannable and rich.
  - Keep **every compile-time or uncaught-runtime `negative/` test as an individual `.telos` file** under `<subject>/negative/`, because parse, semantic, and uncaught-throw failures abort the compilation unit.
- **Canonical syntax:**
  - Replace `.match(...)` -> `match ... { ... }`, `ifTrue(_, ifFalse:)` -> `if ... { ... } else { ... }`, `ifSome(...)` -> `if let ...`, `whileTrue(...)` -> `while ... { ... }`.
  - Retain at most one explicit compatibility fixture (`dispatch/legacy_selector_control_flow.telos`, `@!group("dispatch.legacy_selectors")`) *only* if those selector methods remain part of the shipping Universe API; otherwise retire them completely.

### 2.3 Canonical Before / After Example

**Before:**
```telos
@!test
@!phase.run
//! area: absence
//! spec: values-and-absence.md §3.1; object-model.md; PDR-0033
//! status: PASS
//! `Some(value)` is canonical source syntax and lowers through the ordinary
//! class-side `Some.call(_)` method. `Some.new(_)` remains compatibility-only.
//!
//! @expect.stdout """
//! Some(42)
//! Some(42)
//! true
//! true
//! true
//! """

System.print(Some(42))
System.print(Some.call(42))
System.print(Some(42) == Some.call(42))
System.print(Some(42).class == Some)
System.print(Option.hasInstance(Some(42)))
```

**After:**
```telos
@!test
@!phase.run
@!group("absence.option")
//! `Some(value)` constructs an occupied `Option` through the class-side
//! `Some.call(_)` protocol and participates in `Option` instance membership.

let wrapped = Some(42)
let viaCall = Some.call(42)

/// @expect Some(42)
/// @expect.type Option<Int>
wrapped

/// @expect Some(42)
viaCall

/// @expect true
wrapped == viaCall

/// @expect true
wrapped.class == Some

/// @expect true
Option.hasInstance(wrapped)
```

## 3. Workstream M1 — `@!group("...")` Attribute & Runner Infrastructure

### M1.1 Lexical Header Decoding & Policy Authentication
1. **`telos-modules/src/testing_header.rs` (`RecoveredModuleTestPolicyRequest`, `ModuleTestPolicyRequest`):**
   - Add `pub group: Option<Box<str>>` to the decoded module-test policy request.
   - Decode `@!group("...")` in the module testing header scanner; require a single string literal argument matching `^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$`. Reject empty strings, uppercase segments, trailing dots, duplicate `@!group` declarations, or non-string arguments fail-closed with a structured header error.
2. **`telos-core/src/modules/testing_policy_authority.rs` (`AuthenticatedModuleTestPolicy`, `authenticate_module_test_policy`):**
   - Propagate `pub group: Option<Box<str>>` onto `AuthenticatedModuleTestPolicy` (covered by the existing `header_digest` over `text[..header.body_start]`, so group metadata cannot drift from authenticated source bytes).
   - Add unit tests in `testing_policy_authority.rs` covering valid nested namespaces (`@!group("arithmetic.operators.special_values")`), malformed namespaces, duplicate `@!group`, and unadmitted framework rejection.
3. **Universe / Attribute Surface:**
   - Ensure `@!group(_ namespace: String)` is recognized as a valid module-level test attribute alongside `@!test` and `@!phase.*` without requiring parser workarounds or suppressing attribute diagnostics.

### M1.2 Corpus Runner Discovery, Prefix Selection & Hygiene Gates
- **Owning files:** `telos-core/tests/language_corpus/mod.rs`, `telos-core/tests/core/language/corpus.rs`, `telos-core/tests/support/mod.rs`.
- **Changes:**
  1. **Namespace indexing & filtering:** Extract authenticated `policy.group` during corpus discovery. Add `TELOS_CORPUS_GROUP` prefix filtering (matches exact namespace or `<prefix>.*`), preserving `TELOS_CORPUS_CASE` and Cargo `#[test]` label selectors during migration.
  2. **Expression-statement expectation check:** Verify `telos-core/src/vm/expectation_observer.rs` (`ExpectationObserver`, `RegisteredObservationSite`) and `telos-semantic/src/expectations.rs` (`attach_module_expectations`, `parse_expect_tolerance`) cleanly attach `/// @expect` and `/// @expect(tolerance = ...)` to standalone expression statements as well as `let` bindings. Add a focused test in `telos-core/tests/language_corpus/` if any gap exists.
  3. **Automated hygiene assertions in `corpus::corpus_inventory`:**
     - Every driver under `telos-core/tests/fixtures/language/` declares `@!test`, `@!phase.*`, and `@!group("...")`.
     - Zero `//! area:`, `//! spec:`, or `//! status:` header lines remain in migrated directories.
     - Zero leaked internal doc/gate markers (`\.md\s*§`, `\b(ADR|PDR|TDR)-\d+\b`, `\bCV\d+\b`, `\bH\d+\b` in `//!` headers).
     - Zero orphaned drivers, duplicate registrations, or silent zero-selections.

## 4. Workstream M2 — Existing Corpus Modernization & Subtopic Consolidation

### M2.1 Directory & Group Consolidation Map

The current 52 top-level directories under `telos-core/tests/fixtures/language/` contain legacy duplicates and fragmented single-type roots. Consolidate atomically (one family per commit/batch, updating imports, `corpus.rs`, `MANIFEST.md`, CLI/perf/CI/release selectors together):

| Current Legacy Directories | Consolidated Subject Directory | `@!group` Namespace Prefix |
|---|---|---|
| `absence/`, `option/` | `absence/` (or `option/` — pick one canonical root; recommended: `option/` for `Option`/`Some`/`None` with `option.construction`, `option.combinators`, `option.matching`) | `"option.*"` |
| `string/`, `strings/` | `strings/` | `"strings.*"` |
| `iteration/`, `iterator/` | `iteration/` | `"iteration.*"` |
| `collections/`, `list/`, `indexed-dict/`, `mutable-bag/`, `ordered-set/`, `sequence/` | `collections/` (`list`, `map`, `indexed_dict`, `mutable_bag`, `ordered_set`, `sequence`, `buffer_vector`, `range_map`, `string_builder`) | `"collections.*"` |
| `random/`, `random-syntax/` | `random/` | `"random.*"` |
| `compile-errors/`, `runtime-errors/`, `syntax-errors/` | Distribute phase-pure negative cases into their owning feature's `negative/` directory; retain only genuinely cross-cutting syntax/runtime error files under `lexical/negative/` or `errors/negative/` | `"<subject>.negative"` |
| `arithmetic/`, `math/` | `arithmetic/` (core `Int`/`Float`/operators/special values) and `math/` (transcendental, special functions, complex) | `"arithmetic.*"`, `"math.*"` |
| `dispatch/`, `typed-dispatch/`, `messages/`, `family/`, `rest/`, `ic/` | `dispatch/` (`messages`, `typed_routes`, `family`, `rest`, `inline_cache`, `legacy_selectors`) | `"dispatch.*"` |
| `classes/`, `fields/`, `inheritance/`, `metaclass/` | `classes/` (`declarations`, `fields`, `inheritance`, `metaclass`) | `"classes.*"` |
| `data/`, `static-data/`, `patterns/` | `data/` (`adts`, `static_data`) and `patterns/` | `"data.*"`, `"patterns.*"` |
| `blocks/`, `functions/` | `functions/` (`closures`, `module_functions`, `higher_order`) | `"functions.*"` |
| `control-flow/` | `control_flow/` (snake_case directory normalization) | `"control_flow.*"` |
| `bindings/`, `booleans/`, `bytes/`, `concurrency/`, `decorators/`, `errors/`, `functional/`, `indexing/`, `lexical/`, `membership/`, `path/`, `reflection/`, `streams/`, `system/`, `time/`, `tuples/`, `values/` | Retain canonical subject directories; merge shallow positive files into rich subtopic drivers inside each | `"<subject>.*"` |

### M2.2 Per-Family Transformation Checklist
For each family in the table above:
1. Replace `System.print(...)` + `@expect.stdout` with granular `/// @expect` and `/// @expect.type` on value statements/bindings (retaining `@expect.stdout` only for I/O/display tests).
2. Replace `.match(...)`, `ifTrue(_, ifFalse:)`, `ifSome(...)`, `whileTrue(...)` with canonical `match`, `if`/`else`, `if let`/`while let`, `while`.
3. Merge shallow positive files into cohesive subtopic files using scoped blocks or named helper functions; keep `negative/` files one-per-case.
4. Add `@!group("<namespace>")`, remove `//! area:`, `//! spec:`, `//! status:`, and scrub spec/gate/ADR references from `//!` / `///` comments.
5. Run the family under both live Universe (`TELOS_UNIVERSE_ARTIFACT=''`) and isolated validated artifact (`/tmp/runner-full-universe.telosc`) to verify 100% pass and parity.

## 5. Workstream M3 — Audit Fixtures Migration (`telos-core/tests/fixtures/audit/`)

Verified inventory: **15 entries** (12 under `audit/concurrency/`, 3 under `audit/type_system/`).

| Audit Source | Target Corpus Location & `@!group` | Migration Rule |
|---|---|---|
| `type_system/applied-constructor.telos` (`Box<Int>().class`)<br>`type_system/captured-write.telos`<br>`type_system/override-return.telos` | `typing/type_system_soundness.telos` (`@!group("typing.soundness")`) or `typing/negative/*.telos` for compile-time rejections | Verify phase (`@!phase.run` vs. `@!phase.check`); replace `System.print` with `/// @expect` / `/// @expect.type` / `/// @expect.diagnostic`. |
| `concurrency/01-coroutine.telos`<br>`02-failure.telos`<br>`05-wrong-authority.telos`<br>`07-native.telos`<br>`08-continuations.telos`<br>`12-resume-validation.telos` | `concurrency/fibers_coroutines.telos` (`@!group("concurrency.fibers")`) + `concurrency/negative/*.telos` | Port all assertions from `.stdout`/`.exit` sidecars into granular `/// @expect` and structured error assertions; remove `System.print` and sidecars. |
| `concurrency/03-async.telos`<br>`04-waiter-generator.telos`<br>`09-guard-only.telos` | `concurrency/async_waiters_and_guards.telos` (`@!group("concurrency.async")`) | Drop non-deterministic timestamped `.stderr` sidecar matching; express behavioral guarantees with deterministic `/// @expect` assertions. |
| `concurrency/06-duplicate-queue.telos`<br>`11-root-drive-stale.telos` | `concurrency/pending/duplicate_queue.telos`, `concurrency/pending/root_drive_stale.telos` (or graduate directly to `concurrency/` if Phase 1 resolved the underlying bug) | Never encode historical `exit 70` defects as expected passing behavior. Quarantine explicitly if still failing at runtime. |
| `concurrency/10-state-inspection.{exit,stderr,stdout}` | Verify whether source already exists under `language/concurrency/`; if missing, reconstruct or retire orphan sidecars | Zero orphaned sidecars left in `audit/`. |

**Retirement criterion:** Once every audit entry is migrated and verified (with wrong-expectation controls), remove `telos-core/tests/fixtures/audit/` and any stale audit replay script callers.

## 6. Workstream M4 — Special Values & Math Reference Migration

**Deferred by user decision.** The special-function reference matrix imports
`numerics.special`, which requires package context. The standalone corpus
compiler currently admits only `universe` imports. Retain the TSV, generator,
and package-backed Rust reference test until package-backed corpus execution
can preserve authenticated expectations. The remaining M4 work is in scope.

Verified sources:
- `telos-core/tests/fixtures/math_special_reference.tsv` (220 `mpmath 1.4.1` binary64 reference rows: `special.Gamma.{log,p,q,logP,logQ,inverseP}`, `special.Beta.{log,inverse}`, etc., with `3e-12` tolerance)
- `telos-core/tests/reference/generate_math_special.py`
- `telos-core/tests/reference/math_complex_reference.rs`
- Scattered arithmetic/numeric special-value tests in `telos-core/tests/core/language/numeric_values.rs` and `telos-core/tests/core/native/`

### Execution Steps
1. **IEEE-754 & Arithmetic Special Values -> `arithmetic/special_values.telos` (`@!group("arithmetic.special_values")`):**
   - Consolidate `NaN`, `+Infinity`, `-Infinity`, `-0.0` vs. `+0.0`, division by zero, subnormals, `Int` arbitrary-precision overflow/boundary laws, `isNaN`, `isFinite`, `isInfinite`, and sign-bit behavior using granular `/// @expect` assertions.
2. **Special Math Reference (220 rows) -> `math/special_gamma.telos` & `math/special_beta.telos` (`@!group("math.special.gamma")`, `@!group("math.special.beta")`):**
   - Use TelosDoc's native `/// @expect(tolerance = 3e-12) <expected>` directive (backed by `telos_semantic::expectations::parse_expect_tolerance` at `telos-semantic/src/expectations.rs:1743`) directly on each call expression, and exact `/// @expect 0.0` / `/// @expect true` on exact endpoints (`Gamma.log(1.0)`, `Gamma.inverseP(2.0, 1.0).isInfinite`, `Beta.inverse(0.0, 2.0, 3.0)`).
   - If `parse_expect_tolerance` uses absolute tolerance whereas the TSV harness uses relative-or-absolute tolerance for extreme magnitudes (`1e-300`, `1e6`), add a thin shared helper in `telos-core/tests/fixtures/language/lib/math_approx.telos` or extend `@expect(tolerance = ...)` consistently—documenting the exact tolerance formula.
   - Update `telos-core/tests/reference/generate_math_special.py` to emit the `.telos` fixture files directly instead of `.tsv`, run wrong-expectation controls, and retire `telos-core/tests/fixtures/math_special_reference.tsv`.
3. **Complex Math (`telos-core/tests/reference/math_complex_reference.rs`) -> `math/complex.telos` (`@!group("math.complex")`):**
   - Migrate pure behavioral complex-arithmetic and branch-cut special values to `math/complex.telos`; retain in Rust only any host-libm ULP cross-oracle checks that cannot be expressed in guest Telos.

## 7. Workstream M5 — Workspace-Wide Rust-to-Telos Fixture Migration

### M5.1 Strict Migration vs. Host-Retention Criteria

| Migrate to Standalone `.telos` Corpus | Retain in Rust Host Tests |
|---|---|
| Pure source-level language behavior currently embedded as `r#"..."#` strings (control flow, ADTs, traits, inherent `impl`, maps, strings/chars, option/result, numeric values, generics, field lifecycle, abstract classes, protocols, conditional/derived/specialization conformance, typed interception, collections, object model, reflection API) | Bytecode / disassembly / zero-allocation assertions (`corpus::iteration_disasm`, wildcard no-extract, collection product-search disassembly probe) |
| Semantic/runtime rejections expressible via `@!phase.check` / `@!phase.parse` + `/// @expect.diagnostic` or structured runtime error expectations | GC / heap layout / slot-offset / `TupleFlow` / runtime conformance-evidence descriptors |
| Standalone language-behavior golden tests in `telos-cli/tests/` (retaining thin CLI flag/exit-code/formatting/project-loading tests in `telos-cli`) | Incremental compilation cache, invalidation graphs, and internal `AnalysisSnapshot` / `TypeStore` assertions in `telos-semantic/tests/` |
| Shallow Rust fixtures that can be enriched into comprehensive subtopic `.telos` drivers covering boundary interactions | Hostile `.telosc` artifact matrix (`tuple_hostile_matrix`), wire/transport framing, REPL/LSP/server protocol tests (`telos-core/tests/integration/server`, `core/repl`) |

### M5.2 Workspace Audit Scope & Tracking Ledger
Create and maintain `docs/workflow/logs/finalization/rust-migration.tsv` recording `(rust_file, test_fn, disposition, target_telos_path, group, control_verified)` across:
1. **`telos-core/tests/core/language/`** (22 modules):
   - Primary migration candidates: `abstract_classes.rs`, `algebraic_data/`, `associated_traits.rs`, `chars.rs`, `conditional_conformance.rs`, `data_e2e.rs`, `derived_conformance.rs`, `field_lifecycle.rs`, `generic_conformance.rs`, `inherent_impl.rs`, `iteration.rs`, `maps.rs`, `native_decline.rs`, `numeric_values.rs`, `option.rs`, `protocol_types.rs`, `range_last_option.rs`, `specialization_conformance.rs`, `strings_text_model.rs`, `traits.rs`, `typed_interception.rs`.
   - Inspect-and-split (expect mixed host + source tests): `data_runtime.rs`, `type_form_runtime.rs`, `compiler/`.
2. **`telos-core/tests/core/{collections,execution,object_model,reflection,typed_dispatch,typing_integration,audit_probes}/`**:
   - Extract all pure behavioral string fixtures into corresponding subject directories (`collections/`, `dispatch/`, `object_model/`, `reflection/`, `typed_dispatch/`, `typing/`).
   - Keep `core/memory/`, `core/observability/`, `core/repl/`, `core/modules/`, and runtime-descriptor/GC checks in Rust.
3. **`telos-cli/tests/`:**
   - Extract pure language-execution goldens to `language-corpus`; retain CLI invocation, exit-status, project-resolution, and stdout/stderr wiring tests.

### M5.3 Mandatory 3-Step Extraction Verification Protocol
For every migrated Rust test function (matching the 21 extractions already completed in `cases.md`):
1. Run original Rust test -> confirm **PASS**.
2. Run new consolidated `.telos` corpus driver -> confirm **PASS**.
3. Mutate one expectation in a disposable copy (deliberately wrong control) -> confirm **FAIL** at expectation matching.
4. Remove the redundant Rust test function only after steps 1–3 succeed, and record the row in `rust-migration.tsv`.

## 8. Workstream M6 — Pointer Reconciliation, Manifest Sync & Verification Gates

### M6.1 Documentation & Selector Hygiene
1. Update the 4 active planning navigation pointers:
   - `docs/implementation/COLL006/COLL006.C1/P4/COLL006.C1.P4-bracket-migration-census.md` (lines 294, 336)
   - `docs/implementation/LANG005/LANG005.C6/LANG005.C6.P5-P6-stateful-iteration-remediation-plan.md` (lines 236, 2445)
2. Reclassify the 10 unshipped-API probes (`SequentialSource`, `StatefulCursor`, `btree_map`, `BinaryHeap`, `Deque`, `BitSet`, `PersistentVector`, `Rope`, `RingBuffer`, `DisjointSet`, `VersionedIter`) in `docs/workflow/logs/finalization/cases.tsv` as `deferred-unshipped-api` (preserving `mutable_bag_version_test` as an open contract proposal).
3. Regenerate `telos-core/tests/fixtures/language/MANIFEST.md` from the final consolidated tree (syncing the 1,040 -> 1,044+ drift and recording all consolidated `@!group` namespaces, driver counts, and `lib/` helpers).
4. Audit CLI, perf benchmarks, examples, CI workflow filters, and release scripts for any stale fixture paths or retired label names.

### M6.2 Qualification & Parity Gates
Run serially under `finalization-cargo.lock` with `RUSTFLAGS='' RUSTC_WRAPPER=''`:

1. **Inventory & hygiene gate:**
   ```bash
   cargo test -p telos-core --test language-corpus corpus::corpus_inventory -- --exact
   cargo test -p telos-core --test language-corpus corpus::corpus_selection_rules -- --exact
   ```
   Confirm: 0 orphaned drivers, 0 duplicate registrations, 0 silent zero-selections, 100% `@!group("...")` compliance, 0 leaked `spec:`/`status:`/gate headers.
2. **Full unfiltered corpus gate (live Universe + isolated validated artifact):**
   ```bash
   TELOS_UNIVERSE_ARTIFACT='' cargo test -p telos-core --test language-corpus -- --test-threads=1
   TELOS_UNIVERSE_ARTIFACT=/tmp/runner-full-universe.telosc cargo test -p telos-core --test language-corpus -- --test-threads=1
   ```
   Confirm: 100% pass, full live vs. artifact parity, and record wall-clock speedup from file consolidation.
3. **Retained host suite gate:**
   ```bash
   cargo test -p telos-core --test core -- --test-threads=1
   cargo test -p telos-cli -- --test-threads=1
   ```
   Confirm: all retained host tests pass after redundant behavioral Rust tests are removed.
4. **Update finalization ledger:** Record before/after driver counts, consolidated `@!group` inventory, retired audit/TSV paths, `rust-migration.tsv` totals, and measured execution time delta in `docs/workflow/logs/finalization/`.

## 9. Patch-Grade Implementation Context & Exact Code References

This section provides the exact source locations, data structures, and edge cases verified in the worktree so implementation can proceed without exploratory churn.

### 9.1 Exact Plumbing for `@!group("...")`

1. **`telos-modules/src/testing_header.rs`** (590 lines):
   - **`ModuleTestPolicyRequest`** (`lines 190–202`): Already defines `registration`, `mode`, `phase`, `retain_contract_metadata`, `forbid_warnings`, `allow_errors`, `tags: BTreeSet<String>`, `timeout_nanoseconds`, `isolation`, `skip_reason`. Add:
     ```rust
     pub group: Option<String>,
     ```
   - **`is_recognized_testing_attribute`** (`lines 289–294`): Add `"group"` to the `matches!` arm alongside `"test" | "suite" | "mode" | "phase" | "contractMetadata" | "diagnostics" | "tag" | "timeout" | "isolate" | "skip"`.
   - **`decode_module_test_policy_request`** (`lines 301+`): Add a `"group"` match arm:
     - Call `plain_arguments(attr)?` (`line 218`) to reject qualified paths (`@!group.foo`).
     - Require exactly one `MetadataLiteral::String(value)` argument.
     - Validate `value` against `is_valid_group_namespace(s: &str) -> bool`: non-empty, split on `'.'`, every segment non-empty, starts with ASCII lowercase `a..=z`, remaining bytes in `a..=z | 0..=9 | '_'`. Reject invalid spellings with `TestHeaderRequestError`.
     - Store via `set_once(&mut request.group, value.to_owned(), attr)?` (`line 210`) so duplicate `@!group` declarations fail closed.
   - **Digest binding:** Because `RecoveredModuleTestPolicyRequest::recover` (`lines 75–114`) hashes the entire lexical prefix `text[..header.body_start]` under `HEADER_DOMAIN` (`"telos.testing.header-prefix.v1"`) and each individual attribute span under `APPLICATION_DOMAIN`, `@!group("...")` is automatically tamper-evident without changing the digest algorithm.

2. **`telos-core/src/modules/testing_policy_authority.rs`** (147 lines):
   - **`AuthenticatedModuleTestPolicy`** (`lines 16–28`): Add `pub group: Option<String>`.
   - **`authenticate_module_test_policy`** (`lines 45–102`): Copy `group: req.group.clone()` into the returned `AuthenticatedModuleTestPolicy`.
   - **Unit tests** (`lines 105–147`): Extend `authenticates_module_test_and_phase_check_and_rejects_stale_or_unadmitted` (or add sibling tests) to verify:
     - `@!test\n@!phase.run\n@!group("arithmetic.operators.special_values")\n` authenticates with `auth.group.as_deref() == Some("arithmetic.operators.special_values")`.
     - Duplicate `@!group`, empty `@!group("")`, uppercase `@!group("Arithmetic")`, trailing dot `@!group("math.")`, and non-string `@!group(42)` are rejected at `RecoveredModuleTestPolicyRequest::recover`.

3. **`telos-core/tests/support/mod.rs` & `telos-core/tests/core/language/corpus.rs`**:
   - Current runner flow (`telos-core/tests/support/mod.rs:520–635`):
     - Compiles via `ProgramCompilationSession` / `ProgramCompiler`, recovers + authenticates `AuthenticatedModuleTestPolicy`, attaches expectations via `attach_module_expectations(snapshot, &program.entry)`, evaluates semantic expectations via `evaluate_semantic_expectations`, builds `ExpectationObserver` via `build_observation_sites`, and runs `vm.run_compiled(&program)` with `BufferedOutput`.
     - Existing filtering uses `TELOS_CORPUS_CASE` (`telos-core/tests/README.md:16–18`).
   - Add `TELOS_CORPUS_GROUP` environment filter: comma-separated namespace prefixes where prefix `P` matches `group == P || group.starts_with(&format!("{P}."))`.
   - Extend `support::check_inventory()` (invoked by `corpus::corpus_inventory` at `telos-core/tests/core/language/corpus.rs:510`) to enforce:
     - Every non-helper `.telos` file under `telos-core/tests/fixtures/language/` has `policy.group.is_some()`.
     - Zero `//! area:`, `//! spec:`, or `//! status:` lines in migrated files.
     - Zero leaked spec/gate markers (`\.md\s*§`, `\b(ADR|PDR|TDR)-\d+\b`, `\bCV\d+\b`, `\bH\d+\b`) in `//!` / `///` doc comments.
     - Optional consistency check: the first segment of `@!group` matches the top-level subject directory (e.g., `collections/...` -> `"collections.*"`).

### 9.2 Exact Float & Tolerance Semantics in `expectation_observer.rs`

Verified in `telos-core/src/vm/expectation_observer.rs:253–295` (`match_value_in_place`) and `telos-semantic/src/expectations.rs:1743–1761` (`parse_expect_tolerance`):

- **Already built-in and zero-allocation (never allocates on VM heap or calls guest methods):**
  - `/// @expect NaN` -> `FloatPattern::NaN` (`actual.is_nan()`)
  - `/// @expect +inf` -> `FloatPattern::PosInf` (`actual == f64::INFINITY`)
  - `/// @expect -inf` -> `FloatPattern::NegInf` (`actual == f64::NEG_INFINITY`)
  - `/// @expect -0.0` vs. `/// @expect 0.0` -> `FloatPattern::Exact` checks **`actual.to_bits() == expected.to_bits()`** when `tolerance` is `None` (exact IEEE-754 signed-zero preservation!).
  - `/// @expect(tolerance = <tol>) <value>` -> currently checks **absolute** tolerance only (`expectation_observer.rs:284`):
    ```rust
    actual.is_finite() && expected.is_finite() && (actual - expected).abs() <= tol
    ```
- **Critical implication for `math_special_reference.tsv` (220 rows):**
  - `math_special_reference.tsv` contains values spanning **308 orders of magnitude**—from `special.Gamma.q(1e-300, 0.5) = 5.5977359477616083e-301` to `special.Gamma.log(1000000.0) = 12815504.569147611`—all with tolerance column `3e-12`.
  - Under absolute tolerance `3e-12`:
    - `12815504.569147611` has binary64 ULP `~1.86e-9 > 3e-12` (would falsely reject valid 1-ULP results!).
    - `5.5977359477616083e-301` would falsely accept `0.0` (`|0.0 - 5.6e-301| <= 3e-12`!).
  - **Recommended solution:** Extend `parse_expect_tolerance` (`telos-semantic/src/expectations.rs:1743`) and `RuntimeExpectationOracle::Value` (`telos-core/src/vm/expectation_observer.rs:31–34, 284`) with an explicit `relTolerance` option (or `ToleranceMode::{Absolute(f64), Relative(f64)}`):
    - `/// @expect(relTolerance = 3e-12) 5.5977359477616083e-301` checks `(actual - expected).abs() <= rel_tol * expected.abs()` (for non-zero finite `expected`, and exact `0.0` or explicit `tolerance` for zero).
    - This keeps all 220 math reference checks zero-allocation, host-verified, and self-documenting without guest helper boilerplate.

### 9.3 Exact Audit Fixture Dispositions (`telos-core/tests/fixtures/audit/`)

Verified directly from the files in `audit/`:

1. **`audit/type_system/` (3 files, no sidecars):**
   - `applied-constructor.telos`: `class Box<T> { init Self() {} }; Box<Int>().class` -> **positive `@!phase.run`** (`@!group("typing.generics.applied_constructor")`), asserting `/// @expect true` on `Box<Int>().class == Box` (or exact class identity).
   - `captured-write.telos`: `let mut x: Int | String = 1; let mut action = || { x = "changed" }; action(); return x` inside `Self.run() -> Int` -> **negative `@!phase.check`** (`@!group("typing.narrowing.negative")`) under `typing/negative/captured_write_invalidates_narrowing.telos` with `/// @expect.diagnostic` on `return x`.
   - `override-return.telos`: `base class Base { value() -> Int }` overridden by `class Child is Base { value() -> String }` -> **negative `@!phase.check`** (`@!group("typing.overrides.negative")`) under `typing/negative/override_return_covariance.telos` with `/// @expect.diagnostic` on `Child.value`.
2. **`audit/concurrency/` (12 entries with `.stdout`/`.stderr`/`.exit` sidecars):**
   - `01-coroutine.telos` (26 lines): Exercises `Fiber.isRoot`, `Fiber.yield(None)`, `Fiber.yield(err)`, `f.call("first")`, `f.try(with: "second")`, `f.isDone`, `f.error.isNone`, nested caller error propagation (`firstCaller` vs. `lastCaller`). Clean candidate for granular `/// @expect` in `concurrency/fibers_coroutines.telos` (`@!group("concurrency.fibers")`).
   - `02-failure`, `05-wrong-authority`, `07-native`, `08-continuations`, `12-resume-validation`: Migrate accepted value/error assertions into `concurrency/` positive and `concurrency/negative/` drivers; delete `.stdout`/`.stderr`/`.exit` sidecars.
   - `03-async`, `04-waiter-generator`, `09-guard-only`: Strip timestamped `.stderr` assertions; replace with deterministic state/value `/// @expect` assertions in `concurrency/async_and_guards.telos`.
   - `06-duplicate-queue` (`.exit` = `70`) and `11-root-drive-stale` (`.exit` = `70`): Verify live behavior after Phase 1; if still failing due to an unfixed concurrency defect, quarantine in `concurrency/pending/` with an explicit defect note rather than encoding exit 70 as expected behavior.
   - `10-state-inspection.{exit,stderr,stdout}`: No `.telos` file present in `audit/concurrency/`; verify whether the driver already moved to `language/concurrency/` and remove the orphaned sidecars once confirmed covered.

### 9.4 Recommended Execution Order & Rollout Batches

To keep diffs reviewable, bisect-friendly, and free of cross-layer confusion, execute M1–M6 in 6 sequential batches:

1. **Batch 1 — Infrastructure (`M1`):** Implement `@!group("...")` in `testing_header.rs` + `testing_policy_authority.rs`, add `relTolerance` to `expectations.rs` + `expectation_observer.rs`, add `TELOS_CORPUS_GROUP` + hygiene checks to `support/mod.rs` (initially scoped to migrated groups or behind a clean allowlist that shrinks to empty by Batch 6). Gate: `testing_policy_authority` unit tests + `corpus::corpus_selection_rules` pass.
2. **Batch 2 — Audit & Math/Special Values (`M3` + `M4`):** Migrate all 15 `audit/` entries, `math_special_reference.tsv` (220 rows), `math_complex_reference.rs`, and IEEE-754 special values into `typing/`, `concurrency/`, `arithmetic/`, and `math/`. Retire `tests/fixtures/audit/` and `tests/fixtures/math_special_reference.tsv`. Gate: focused live + artifact corpus runs pass with wrong-expectation controls verified.
3. **Batch 3 — High-Priority Legacy Corpus Consolidation (`M2`, Part 1):** Consolidate duplicate roots first (`string`+`strings`, `iteration`+`iterator`, `absence`+`option`, `collections`+5 legacy collection roots, `random`+`random-syntax`, `control-flow` -> `control_flow`), modernizing `System.print` -> `/// @expect`, `.match`/`ifTrue`/`ifSome`/`whileTrue` -> canonical syntax, and headers -> `@!group("...")`. Gate: each moved family passes live + artifact + `corpus_inventory`.
4. **Batch 4 — Remaining Corpus Families (`M2`, Part 2):** Consolidate remaining positive families (`dispatch`, `classes`, `data`, `patterns`, `functions`, `errors`, `functional`, `tuples`, `reflection`, `streams`, `bindings`, `booleans`, `bytes`, `lexical`, `membership`, `indexing`, `decorators`, `path`, `system`, `time`, `values`) and split `compile-errors`/`runtime-errors`/`syntax-errors` into phase-pure subject `negative/` directories.
5. **Batch 5 — Workspace-Wide Rust-to-Telos Extractions (`M5`):** Process `telos-core/tests/core/language/` (22 files), `telos-core/tests/core/{collections,execution,object_model,reflection,typed_dispatch,typing_integration,audit_probes}/`, and `telos-cli/tests/` using the mandatory 3-step verification protocol and logging every test in `docs/workflow/logs/finalization/rust-migration.tsv`.
6. **Batch 6 — Final Hygiene, Manifest & Full Parity Gates (`M6`):** Remove any temporary hygiene allowlist so `corpus::corpus_inventory` enforces 100% `@!group` and zero leaked metadata across the entire corpus; update the 4 `COLL006`/`LANG005` pointers; update `cases.tsv` (`deferred-unshipped-api`); regenerate `MANIFEST.md`; run full unfiltered `language-corpus` (live + `/tmp/runner-full-universe.telosc`), `telos-core --test core`, and `telos-cli` gates under `finalization-cargo.lock`.
