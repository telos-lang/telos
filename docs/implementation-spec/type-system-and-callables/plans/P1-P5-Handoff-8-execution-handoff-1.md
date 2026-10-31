# Execution Handoff 1: P1–P5 Handoff 8 — Session Start Through Step 0

**Date:** 2026-10-31
**Plan:** `docs/implementation-spec/type-system-and-callables/plans/P1-P5-Handoff-8-reconciled-implementation-plan.md`
**Session scope executed:** §7 items 1–3 (baseline capture, Step 0, Step 1A audit start).
**Status:** Step 0 test added but its assertion not yet corrected; no other implementation edits.

---

## 1. Baseline (record per plan §1.2)

- `BASE_HEAD = e3bbd32943f1cc7854dfdd199f9f234ad051b76b` (matches the plan's audit SHA).
- Session start diff over `*.rs packages Cargo.lock`: **empty**, sha256 `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`.
- **This handoff has NOT yet been recorded in `implementation-state.md` §10 — do that first.**

## 2. Concurrent writers — critical tree-state warning

At session start the tree was clean except the untracked plan file. By session end,
**29 files under `docs/specs`, `docs/decisions`, plus `artifacts/universe.telosc` and new
untracked `docs/implementation-spec/object-declarations/` + `docs/implementation-spec/_todo/` were
modified by a concurrent agent/session (object-declarations spec work), NOT by this session.**

- This session's only edit: `telos-core/tests/core/modules/package_chain.rs` (+31 lines, the Step 0 test).
- Do **not** revert, stage, or "clean up" any of the concurrent doc/artifact changes.
- Re-run `git status --short` and `git diff -- telos-core/tests/core/modules/package_chain.rs`
  before further edits; other agents may also be editing high-conflict files listed in plan §1.4.

## 3. Step 0 status: test added, assertion wrong, fix is one line

### 3.1 What landed

`telos-core/tests/core/modules/package_chain.rs` — new test
`value_type_argument_survives_source_free_package_loading` (single package, no imports,
`const corner: Vector<Int, 3> = [3, 5, 7]; System.print(corner)`; build → delete source →
load artifact-only → run in source-free VM). Inserted after
`nested_static_data_survives_source_free_package_loading`; the two cross-package tests are untouched.

### 3.2 Empirical finding (verified, not assumed)

The plan's Step 0 expected output `[3, 5, 7]\n` is **wrong** — it was never exercised
(the cross-package test was blocked by Item B before printing). Ground truth:

- **Source-full** run (probe via `VM::new` + `BufferedOutput` + `ProgramCompiler::compile_entry_selection(EntrySelection::Inline(...))`):
  prints `Vector([3, 5, 7])\n`.
- **Source-free** run (the new test): prints `Vector([3, 5, 7])\n` — **identical**.

Root cause: `System.print` → `Value::to_display_string` (`telos-core/src/value/render.rs:161`)
→ dynamic `toString` send → `Vector#toString` in `packages/universe/src/collections/vector.telos:86`
returns `Vector([…])` by design. The value argument `3` survives the type-graph/paired-value
codec round trip — the invariant Step 0 exists to prove **holds**.

### 3.3 Exact pending edits (mechanical)

1. In `value_type_argument_survives_source_free_package_loading` change the assertion to
   `assert_eq!(String::from_utf8_lossy(&captured.bytes()), "Vector([3, 5, 7])\n");`
2. Also fix the same wrong expectation in the existing cross-package
   `value_type_argument_survives_source_free_package_chain` (line ~171) — it will hit the
   same wrong expectation once Item B is fixed; fixing now avoids a future mystery failure.
3. Update the doc comment if it mentions `[3, 5, 7]`.
4. Run (fast, ~5s with warm target):
   ```zsh
   TELOS_TEST_FULL_TELOSC_PATH=/tmp/telos-p1p5/universe.telosc \
   RUST_TEST_THREADS=2 RUSTFLAGS='' \
   cargo test -j 2 -p telos-core --test core -- \
     package_chain::value_type_argument_survives_source_free_package_loading
   ```
   Expected: PASS. Cross-package test still fails with the Item B error (expected until Step 4).
5. Record Step 0 completion in `implementation-state.md` §10 (revision, commands, counts,
   fresh-universe path, source-free exercised: yes).

A temporary probe test `core_vector::zz_probe_print_output` was added to
`telos-core/tests/core/collections/vector.rs` and **already removed** — verify the file is
byte-identical to `BASE_HEAD` (`git diff -- telos-core/tests/core/collections/vector.rs`
must be empty).

## 4. Universe artifacts

- **Committed `artifacts/universe.telosc` is stale**: `UnsupportedSectionSchema { section:
  SEMANTIC_WORLD, schema: 4 }` against current readers (expect V6). A concurrent agent has
  a modified copy in flight — do not rely on the committed artifact for tests.
- Fresh universe built by current code this session (takes ~1–2 min):
  `/tmp/telos-p1p5/universe.telosc` (sha-known-good for this session; /tmp may be wiped —
  rebuild with the plan §G.1 command if missing):
  ```zsh
  RUSTFLAGS='' cargo run -j 2 -q -p telos-cli --bin telos -- \
    universe ensure --state /tmp/telos-p1p5/universe-state --output /tmp/telos-p1p5/universe.telosc
  ```

## 5. Step 1A audit — grep evidence already collected

Plan §1.1 verification items were confirmed present by implementation-state evidence and grep
(`bind_value`, `value_bindings`, `value_fits`, `StaticArgumentRef::Value`, `TypeNode::Exact`,
paired value graph, `RuntimeStaticArgument::Value`). Residual-arm grep results (classify per
plan §0.2 before editing; do **not** mechanically rewrite):

**Category A — `Value(_) | DynamicType => KindId::TYPE` / `=> None` / `Ok(None)` leaves
(likely correct-leaf or classifier-eligible; check each):**
- `telos-semantic/src/metadata/export.rs:584` (`StaticArgument::DynamicType | Value(_) => KindId::TYPE`)
- `telos-semantic/src/types/artifact.rs:2947` (same pattern)
- `telos-semantic/src/types/annotation.rs:929` (same)
- `telos-semantic/src/types/store.rs:1747` (same), `:1951` (`ApplicationClassifier::Value(_) => KindId::TYPE`)
- `telos-semantic/src/artifact/type_import.rs:570` (same)
- Many `=> None / false / {}` leaves in `checker/inference.rs` (142, 446, 3113, 3118, 3442,
  3599, 3727, 3846, 4005, 4075, 5554, 5567), `impls.rs` (4825, 4878),
  `checker/call.rs:3624`, `checker/associated.rs` (722, 1032), `checker/row_inference.rs`
  (279, 629, 644), `static_value/membership.rs:138`, `types/store.rs:346`,
  `telos-core/src/typing/inspect.rs` (31, 63, 125, 140), `telos-core/src/typing/identity.rs:669`,
  `telos-core/src/modules/compile.rs` (122, 294), `telos-core/src/modules/semantic_lowering.rs:916`.

**Legacy static-domain/static-term presence counts (Step 3B targets; NOT Step 1A deletions):**
`types/store.rs` 30, `metadata/export.rs` 25, `types/artifact.rs` 24, `telos-type-meta/validate.rs` 18,
`api_surface.rs` 18, `types/annotation.rs` 12, plus the tail in plan §0.1 row 3.
`StaticArgument::Term` is still live (inference.rs:5554) — the `Term→Type` rename belongs to
Step 6 per plan §6.3, not now.

**NonExportableForm hits** are legitimate projection/ClassObject/Family/StaticDomainForm
export guards (`metadata/export.rs` 65, 700, 1802, 1902, 2029, 2045, 2136) — `StaticDomainForm`
arm disappears with Step 3B.

## 6. Next actions in order (plan §7)

1. Record baseline + Step 0 in `implementation-state.md` §10; finish §3.3 edits; rerun Step 0 test.
2. Step 1A §1.2/§1.3: classify the Category A arms above (use `value_classifier`/`argument_fits`
   only where a real classifier decision is being made; leaves that merely report "no type
   parameter here" are correct). `Tuple::At<i>` value-argument projection is in scope.
3. Step 1A §1.4: nested `data` → associated nominal data representation (owner decision already
   recorded in implementation-state.md; migrate tests asserting `KindData::StaticDomain` /
   `StaticDomainData::Associated`). Do NOT broaden `domain_facade`.
4. Step 2: `StaticPackView::{Values(StaticPackId), Types(TypeId)}` + cursor; current failing
   tests: `iterative_static_type_pack_*` with `StaticValueStoreError::PackRepresentationAsType`.
   Adapter-first per OD-2; no schema bump unless a durable `TypePack` node is proven necessary.
5. Step 3.1 (P1 T3 `UniverseKey` entries Type/Kind/Any/Never/Dynamic +
   `TypingBuiltins::from_catalog` consuming `declaration_for(UniverseKey)`), then Step 3.2 (T10).

## 7. Process constraints (plan §1.3–§1.5, still binding)

- One cargo process at a time; `-j 2`, `RUST_TEST_THREADS=2`, `RUSTFLAGS=''`;
  kill orphaned `target/debug/deps/` test binaries before runs; never repo-wide `cargo fmt`.
- Test filters use the real module path prefix `package_chain::` (harness name
  `modules_package_chain::…` also works); corpus/vector tests live under `core_vector::` /
  `modules_package_chain::` prefixed names in `--test core`.
- Preserve concurrent doc-agent edits; stage only your own work unit when asked to commit.
- Note: two pre-existing unused-import warnings in `telos-semantic`
  (`annotation_elaboration.rs:11`, `core_surface/conformance.rs:3`) are baseline, not yours.
