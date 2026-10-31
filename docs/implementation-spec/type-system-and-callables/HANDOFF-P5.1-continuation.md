# Handoff: AD-7, P2/P3 follow-ups, and P5.1 `is` migration

> **Partly superseded** by `HANDOFF-P5.1-continuation-2.md` (Universe now boots; P5.1 status and next steps updated there).

Date: 2026-10-31. Branch `main`, starting revision `65ed85620`. **Nothing is
committed or pushed.** The tree holds ~280 modified/untracked paths, much of it
unrelated pre-existing P3–P5, Universe, docs and runtime work from other sessions
(a peer session "Phase 2b continuation" also exists). Preserve it; inspect the
relevant diff before editing. `git diff --check` passes.

Read first: repo `CLAUDE.md`/`AGENTS.md`, `implementation-state.md` (this
directory), `plans/P2-static-data-and-const.md`, `plans/P3-module-functions.md`,
`plans/P5-membership-kernel.md`, `docs/decisions/accepted/0103-*.md`.
`plans/P2-HANDOFF.md` and the previous handoff are stale where this file differs.

## Working rules

- Do **not** run `cargo fmt` (rewrites ~200 unrelated files). Use `-j 2`
  (max 4), `RUST_TEST_THREADS=2`, `RUSTFLAGS=''`. Serialize cargo per target dir.
- Supervisor workflow used: Haiku 5.5 high-effort implementers given exact briefs,
  reused via SendMessage, run in parallel on disjoint file sets; the supervisor
  reviews and records. Isolated APFS clones (`cp -cR`) with their own `target/` are
  the safe way to run Universe-dependent tests without touching the real tree.
- Graphify: run `graphify update .` after code edits.

## The central blocker: the real tree's Universe does not boot

Every Universe-backed test (`VM::new()`) fails in the real tree. Two causes:

1. **Bodyless `intrinsic is<B>`** in `packages/universe/src/object/object.telos`
   (TDR-0103 facade). Was rejected as `class.declaration_requires_implementation`.
   Now addressed by the P5.1 work below (needs end-to-end confirmation).
2. **Bodyless `intrinsic data` typing facades** (`Dynamic`, `Kind`, `Type`, …)
   in `typing/*.telos` fail with `data declaration has no formal lowering
   semantics` (`telos-core/src/compiler/lib/data_decl.rs:75`, gate in
   `compiler/lib/mod.rs` ~969 changed from `phase == TypeOnly` to `domain_facade`;
   `AlgebraicDef.phase` was dropped by the parser work). Permanent fix is the P1 T10
   design choice: give the facades `intrinsic_binding_for_source` bindings
   (telos-semantic) or delete them. A **stopgap** (type-only for privileged
   Universe + user-module negative test) exists only in the clone; it was NOT
   ported. Decide, then implement in the real tree.

## Done this session (all unverified end-to-end in the real tree)

### AD-7 — `Bytecode` is 8 bytes (done, compile-verified)
`InvokeConditional { arity: u8, invocation: u32 }`; runtime-only
`ExecutableSemanticPool.conditional_invocations` side table; portable wire form
(`PortableInstructionV1::InvokeConditional`, 7 fields) unchanged, no extra ABI bump
(ABI 2 from `LoadStaticConstant` already uncommitted). Capture expands via
`artifact/project.rs::portable_from_chunk_instruction` (fallible); materialize via
`Bytecode::from_portable_instruction`. Invalid index is an error in VM/capture/
disassembler. `const _: () = assert!(size_of::<Bytecode>() == 8)` in `bytecode.rs`.
Clone evidence (Universe restored from HEAD + stopgap): `p4_conditional
conditional_operator` 5/5, `--lib static_constant` 6/6, `executable_serialization`
1/1, `invoke_conditional` 2/2, `canonical_artifact` 17/23 and `--lib artifact`
45/46 (remaining failures attributed to unrelated lanes, **not** baselined at HEAD).

### P2
- Union containing `Exact` alternative is proved by value identity without the
  ordinary classifier (`telos-semantic/src/static_value/membership.rs`, untracked
  file; 10/10 tests). Behaviour note: type value vs `exact(v)` identity-lookup error
  now gives `Unknown`.
- Static `Data` materialization hardening in `telos-core/src/modules/
  semantic_lowering.rs` / `compile.rs`: static-constant source path now fails closed
  on a missing runtime type root (`static_data_runtime_root`), census roots bound via
  `bind_data_construction_roots` with count check (`RuntimeDataTypeRootCountMismatch`);
  tautological owner check removed; 10 new pure tests (15 pass in `modules::
  semantic_lowering`).
- **Open P2**: real stable-identity check for census roots (needs identity on
  `RuntimeTypeFormRoot` in `telos-type-meta`); 4 non-constant callers still use the
  `MetadataPoolId(u32::MAX)` placeholder (`semantic_lowering.rs` ~1095, 3569, 3705,
  4188; each has a matching census arm today — make them errors); no e2e test for
  Data/nested-variant static constants (`fixtures/language/static-data/` has no
  `data`), lazy `resolve_static_constant` branch untested, symbolic/unrepresentable
  shape error tests need a `DataInfo` fixture; associated ordinary `data` still not
  published (T3), T4–T6, codecs/relocation (T5) open; P2 phase 7 blocked on P3/P5.

### P3.2 — canonical module-function signatures (done, focused tests pass)
`declaration_signature.rs::semantic_signature_for_module_function`; `session.rs`
rebuilds holder-owned rows each snapshot; module-holder rows are excluded from
package exports (`artifact/projection.rs::is_module_behavior_callable`, test
`module_function_signatures_stay_out_of_package_exports`). Products stay `Partial`;
interface/export/import still unsupported (silent omission — consider a hard
refusal). The 136 failing `--test semantic` tests are identical in a baseline clone
without this slice (list: `evidence/semantic-baseline-failures-2026-10-30.txt`).
**Open P3**: body checking, callable scheduling, interface/linking, portable
persistence; stale ledger text near `implementation-state.md` update-log entry about
"P3.2 must replace the syntax gate".

### P5.1 — retiring runtime `Object.is`/`is!` (IN PROGRESS)
Inventory with per-site classification: `evidence/p5-1-is-inventory.md`.
Findings that changed the plan: infix `x is N` **cannot** replace the legacy sends
in Universe (untyped subjects record no type-test lowering; bare generics are a kind
error; `Number` target hits a link-time `duplicate runtime dependency obligation`).
Decision taken (D1): interim migration to explicit class-ancestry reflection.

Edits made in the real tree:
- `packages/universe/src/object/behavior.telos`: new `Behavior.hasInstance(_ value)`
  (old `is` chain-walk body).
- ~250 sends rewritten `R.is(N)` → `N.hasInstance(R)`: 26 Universe files
  (collections, functional, concurrency, numbers, option, callable), 34 files in
  Universe scalar/text/time and telogue/snowflake/uuid/nanoid/measure. Skipped:
  telogue `Goals.is` (own method, `control.telos:149`) and hypothesis-archive
  `Event.is`. `grep -rnE '\.is!?\(' packages --include='*.telos'` shows only those.
- Fixtures/tests migrated (41 tracked files: 28 `.telos` fixtures, 3 classes
  fixtures, 7 Rust test files); `is_override_single_method` rewritten to the new
  contract; `phase_evidence.rs` uses a `probe` substitute.
- Rust: catch matching (`vm/control.rs` `OnMatch`) is now a direct
  `value_in_class_ancestry` check (override-immune); pack `is in`/`is! in` lower to
  new `Bytecode::TypeTestAnyOf { strict, negated }` (index 130, portable opcode 131;
  non-tuple candidates → `RuntimeError::Type`; **iterables no longer accepted**,
  tuples only — confirm with the owner); `class_decl.rs::skips_bodyless_member`
  lets privileged-Universe bodyless `intrinsic` members through (user modules still
  error; 3 unit tests pass); `checker/context.rs` no longer injects `is`/`is!`
  (`is_builtin_type_test_callable` matches `is` only); `checker_dependencies` test
  rewritten.
- New unrun fixtures: `classes/catch_override_immune`, `membership/
  is_in_override_immune`, `membership/is_in_short_circuit_non_class` (expected
  outputs hand-derived).

Verification so far: `cargo check --workspace --all-targets` clean (before the last
import cleanup in `context.rs` — rerun), `telos parse` OK on 26 edited Universe
files, targeted semantic filters pass, artifact/validate/instruction filters pass.

Known new failures to investigate (from a partial `--test semantic` run, killed at
~1940/2366 tests; no full baseline comparison exists): `explicit_impl_of_canonical_
product_is_rejected` and `..._sum_is_rejected`
(`telos-semantic/tests/semantic/capabilities/structural.rs:~338`) — they expect
exactly one `ConformanceCompilerDerivedTrait` diagnostic with the full Universe.
Possibly caused by removing the `Object` `is`/`is!` injection in
`checker/context.rs`; unconfirmed. Rerun targeted, then the full `--test semantic`
and compare to `evidence/semantic-baseline-failures-2026-10-30.txt`.

## Next steps (in order)

1. `cargo check -j 2 --workspace --all-targets`; fix anything.
2. Replay real-tree changes into a fresh clone (or the existing ones at
   `…/scratchpad/telos-exp`, `telos-base` if still present) and run the fixtures and
   Universe-backed tests: `scripts/test.sh lang membership`, `lang classes`,
   `core`, plus `p4_conditional conditional_operator`, `static_constant`,
   `executable_serialization`, `canonical_artifact`, `--lib artifact`. In the clone
   the typing facades need the stopgap or the real P1 T10 fix.
3. **D2 check (highest risk)**: `X.hasInstance(v)` assumes `X` in value position is a
   class object `Behavior`. Generic names (`Option`, `List`, `Map`, `Vector`, `Pack`…),
   `data` names (`Date`, `Rational`, `Relationship`, `Variable`, `TaggedUUID`…),
   `Some`, `Bytes` must be confirmed to denote class objects with `Behavior` in their
   metaclass chain, and data values' `class` identity must match. If not, add a
   reflective helper or per-name fix.
4. Resolve the P1 T10 facade design (blocker 2) and port into the real tree.
5. Confirm the new fixtures' expected output; fix `is_in_override_immune` and the
   `is_override_single_method` user-`is` declaration against the `intrinsic is<B>`
   facade.
6. Remaining P5.1 items: decide what `x.is(Y)` as a method call should diagnose
   (TDR is silent); infix `is` for typed subjects later; P5.8 runtime `Testable<B>`
   RHS for the 2 variable-RHS sites (`behavior.telos`, `method.telos` now use
   `hasInstance`); P5.14 legacy retirement (`TypeTestClasses`).
7. Then P2 open items above, P3 body checking/linking, P1 T9/T10 (value-pack lambda
   classifier representation must be capture-safe — raw `TypeId` in `TypeLambdaData`
   is not sufficient).
8. Update `implementation-state.md` ledger with real gate results; create
   completion records only when a plan is actually complete.

## Status classification

AD-7: implemented, compile- and clone-verified. P2 phase 2b: IN_PROGRESS/PARTIAL.
P3: IN_PROGRESS/PARTIAL (P3.2 signatures landed). P5.1: IN_PROGRESS/UNVERIFIED in the
real tree. No release-certification claim is made.
