# Handoff: static callable execution driven by `packages/measure`

Branch `static-callable-execution`. HEAD `f20fcaca7` (M1: const-native registry). Everything below is uncommitted on top of it. Plan: `~/.claude/plans/replicated-sprouting-fern.md` (milestones M0 to M8). The handoff constraints still apply in full:

- no special cases for measure or SI types;
- the checker is authoritative, and the evaluator never re-resolves;
- one evaluator, using explicit frames with no host recursion;
- the registry is keyed by exact callable identity;
- verification is focused only;
- use `-j 2`, `RUST_TEST_THREADS=2` and `CARGO_INCREMENTAL=0` (the disk is nearly full);
- never run `cargo fmt`.

## Goal

`archon check` and `archon run` must succeed on `packages/measure`, with this initializer evaluated statically:

```telos
const gravity = mps2(10)
const mass = kg(1500)
const weight = mass * gravity   // Quantity<Force, Rational>, magnitude 15000
let observed = weight.in(N)
```

## Done (uncommitted, M2/M3/M5 work)

- `telos-semantic/src/static_callable.rs` (new). Lowers checked `CallableAnalysis` bodies into `OperationalNode` programs, with a call table that holds the checker's exact callable, specialization, dispatch and conditional capability. It also covers:
  - `StaticBlockReason`;
  - eligibility (`static_ineligibility`, a greatest fixpoint);
  - `reachable_static_constant_reads`.
- `static_definition.rs` gains new nodes: `ReadReceiver`, `Call`, `ComponentProjection`, `While`, `Break`, `Continue`, `Match` and `Raise`. `artifact/operational.rs` rejects them; the portable codec is M7.
- `static_eval/machine.rs` changes:
  - `EnterStaticCall` and `FinishStaticCall` with `CallableFrame`;
  - the `StaticCallKey` memo and cycle detection;
  - the while and match work items;
  - `bridge_checked_call` from const initializers;
  - registry ops through `const_native::apply`.
- **This session:** added `canonical_conformance_key`. The checker keys `GenericCallConformanceBinding.callee_conformance` by the callee constraint instantiated at the site. The evaluator now substitutes the caller environment into each key and normalizes it, both when inserting evidence and when doing Assumed or Forwarded lookups, the same way the runtime does at `telos-core/src/modules/compile.rs:2945-2990`. Type bindings are normalized too.
- `session.rs` changes:
  - builds the program table;
  - reports definition diagnostics (`const.body-not-static`, `static.callee-not-const`);
  - adds program-derived edges to the constant graph;
  - reports outcome diagnostics (`static.raise` and `const.body-not-static`).
- `checker/expression.rs`: the `IntegerDivide` selector is now `~/` and `Same` is now `===`. Both were wrong spellings before.
- **This session, `telos-ast/src/parser.rs` `parse_binary`:** an open relation chain closed by a looser operator (`a === b or c === d`) used to take the span of the whole `or`. Two checker analyses then shared one range, which caused `AmbiguousAuthority`. The chain now ends at `left_end`. Added test `parser::tests::a_relation_closed_by_a_looser_operator_keeps_its_own_span`, which passes.
- measure sources:
  - `kinds.telos`: the base dimensions are `const`;
  - `si/base.telos`: `m`, `kg` and `s` are `const`;
  - `si/mechanics.telos`: `mps2` and `N` are `const`;
  - `main.telos` has the acceptance consts and `System.print(observed)`.

## Tests

`cargo test -p telos-semantic --test semantic static_callable_execution` runs 12 tests: 11 pass and 1 fails.

- The failing test is `a_relation_operand_of_or_runs_its_own_checked_call`. The parser fix is confirmed: the failure has moved past ambiguity to the next blocker below.
- The passing tests cover:
  - data methods and constructions;
  - interpolation;
  - while loops;
  - user `+` overloads;
  - match recursion;
  - Int floor kernel ops;
  - `throw` producing `static.raise`;
  - a runtime-let read blocking the call;
  - the definition-site Dynamic block;
  - a generic impl running with the caller's evidence;
  - associated-output normalization (`Measure<Joined>`).

## Current blocker (next step)

`Bool.or(_)` and `and(_)` carry checked callable authority (`scalar.bool` Bool `or(_)`). They are Universe artifact callables with no lowered body and no registry row, so the evaluator reports `CallableBlocked(NoBody)`. measure's `Rational.<=` and `>=` hit this through `order === Ordering::Less or order === Ordering::Equal`.

Choose one fix, and make sure static and runtime short-circuit behaviour agree:

1. Add `Bool.or` and `Bool.and` as `const native` rows. This needs Universe marks, a regenerated artifact, and a registry entry. The arguments are already evaluated, which only matches the runtime if the runtime also evaluates them eagerly. Check how `telos-core` compiles `or`.
2. If the runtime compiles `or`/`and` as short-circuit jumps rather than sends, lower `and`/`or` to logical `Binary` even when they carry callable authority. This is the existing path when there is no authority. Justify it from the compiler's lowering, not from the spelling.

After the fix:

```sh
CARGO_INCREMENTAL=0 cargo build -j 2 -p telos-cli -p archon
./target/debug/archon check --toolchain . --manifest-path packages/measure/Archon.toml
./target/debug/archon run   --toolchain . --manifest-path packages/measure/Archon.toml
```

Before this session's fixes, `const m`, `kg` and `s` reported their `<=` blocker. Follow the next compiler-reported failure after that. Likely candidates are `UnitExpr.define`, interpolated symbols, and the `ProductKind` output in `Quantity.*`.

## Remaining milestones

- **M5 gate.** Add a compiler-assertion test that `weight` is Reduced, typed `Quantity<Force, Rational>`, with magnitude `Rational(15000, 1)`. A candidate harness is `ProgramAnalyzer::analyze_entry_selection(EntrySelection::Project(..))` (see `telos-core/tests/core/modules/package_acceptance.rs:42`); read `analyzed.semantic.static_constant(..)`. Then `archon run` should print 15000.
- **Commit.** Commit M2/M3 and M5 as separate commits on the branch. Do not push.
- **M6.** Runtime materialization of generic const data, plus `archon test --test runtime`. A conditional `toString` runtime defect is already known from M0.
- **M7.** Portable callable bodies (operational codec), the `const-weight` fixture, and a cross-package `static.callee-not-const` test.
- **M8.** Convert the rest of the catalog.
- **Final report.** Cover:
  - HEAD and tree state;
  - the exact commands and their output;
  - the statically proven computations;
  - the tests run;
  - the limitations listed below;
  - the deferred broad verification: workspace tests, clippy and docs.

## Known limitations to report

- Incremental caching of program-derived constant edges is not handled.
- The value store interns literals from every lowered body.
- Witness reachability is over-approximated.
- Derived and CompilerDerived evidence are unsupported.
- `InherentCallable{conditional_impl: Some}` blocks in evidenced selections.
- There is no portable callable-node codec yet.
- `WorkspaceFixture` panics on stable identity (pre-existing).
- Only `StaticRaise` and the four new block errors produce diagnostics. Other Invalid outcomes stay silent.
