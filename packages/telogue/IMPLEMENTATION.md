# Telogue implementation status — 2026-10-22

Work continues on local `main`, starting at `d7ef5bb7d`, on top of existing
uncommitted Telogue implementation. Other working-tree changes were preserved.
No commit or push was requested.

Completion: **IMPLEMENTED** for persistent storage, the interface, and module organization.
Verification: **BASELINE_BLOCKED** for package compilation and execution.
Source parsing passed; behavioral acceptance remains unverified.

## Established source structure

- `LogicSequence<T>` owns an immutable node spine with a cached count.
  Prepend and tail share nodes; concatenation copies the prefix and shares
  the suffix. List conversion copies the container, preserving element identity.
- Queries, compound arguments, control branches, and pending goals use this
  sequence. Rule bodies remain typed Tuples; predicate arguments remain Packs.
  No Pack-to-Tuple inference rule or compiler contract changed.
- Knowledge bases retain persistent clause sequences. `withClause`,
  `withFirstClause`, and `snapshot` return independent handles. Existing explicit
  assertion/retraction operations replace only the receiving handle's sequence.
- Substitution cursors share immutable binding chains. Forking does not clone
  a Map. A failed compound unification restores the cursor from before the
  entire attempt. Solutions capture independent cursors.
- Streams capture the database at creation. Enumeration still replays bounded
  prefixes; implementing a retained continuation is separate future work.
- Relationships support `head.when((goal, ...))`; bare relationships are facts.
  Disjunction accepts Query values, and proper lists support `LogicList.of`.

Container immutability does not freeze arbitrary mutable objects stored as
logical atoms. Predicate identity, scoped variable identity, occurs checks,
clause order, and invocation-specific cut barriers are retained.

## Control correction

Observed in source: the cut handler evaluated a search signal without returning
it. The clause-outcome helper also turned an owning invocation's cut into an
ordinary continuation, allowing its later clauses to run. Negation and `once`
could likewise discard a nested error result.

Causal hypothesis: discarded signals lose commitment and resource failures.
The correction returns the cut signal explicitly, consumes it only while
returning from its owning predicate invocation, and forwards nested errors.
The integer-coded clause-outcome wrapper was removed.

Discriminators: the existing caller-cut isolation fixture; the new cut whose
suffix fails and must still suppress a later clause; and a nested recursive
query that must report resource exhaustion. These regressions parse but have
not executed.

Two mechanical defects in the inherited engine were also corrected:
`runGoals(..., limits: config)` now passes its local `config` value, and the
stream constructor initializes the `position` field by its actual name.

## Module organization

The former 2,377-line engine is now a public query facade. Its exports remain
available through `prolog.engine`; the moved types each have one declaration
and one owning module.

- `scope`, `substitution`, and `solution` own identities, unification, and answers.
- `evaluation/` separates numeric operators, numeric functions, expression
  evaluation, term identity, inspection, construction, and copying.
- `goals/` groups built-in execution by responsibility. A handler returns
  `GoalOutcome`: unsupported, failed, proved with bindings, or error.
- `search` alone owns the database handle, recursive scheduling, step counter,
  and cut barriers. `scheduling` builds immutable pending-goal sequences.
- `search_limits` validates a scheduler-owned count without changing it.
- `solution_stream` holds an isolated search session over the database snapshot.

There are no cross-module inherent implementations and no imports from helpers
back into the scheduler. The source dependency graph is acyclic. The largest
source module is 392 lines; `engine.ph` is 119 lines.

The extracted evaluator methods and built-in cases were compared with their
pre-split token sequences after accounting for helper qualification and replacing
recursive continuation calls with proved outcomes. All 23 comparison groups
matched. Module resolution and the original engine export set were also checked.
These are source-structure checks, not execution evidence. The compiler build
was retried and remains blocked by the same six `phalcom-modules` errors.

## Verification evidence

- The repository's `phalcom_ast::parse_source` parsed all 51 Telogue source and
  runtime fixture files with zero failures after the changes. A temporary
  external harness called the parser directly because the CLI could not build.
  This proves syntax only, including the new `.when` examples.
- `git diff --check -- packages/telogue` passed for tracked changes. A separate
  file scan covers trailing whitespace and conflict markers in new files.
- `RUSTFLAGS='' RUSTC_WRAPPER='' cargo build -p phalcom-core --bin phalcom`
  failed in existing modified `phalcom-modules` files before reaching Telogue:
  `RuntimeAvailabilityWitness` is missing, `AvailabilityContract.witness_for`
  is missing, and `ExecutableLinkedProgram.runtime_availability_witnesses`
  is missing. These files were already modified at session start and were
  not changed for this slice. This is an out-of-scope build blocker; no clean
  predecessor comparison was run to determine its committed-baseline status.
- Runtime fixtures, package lowering, broad workspace tests, and release/lint
  gates were not run. No behavioral or release certification is claimed.

## Continuation

After the compiler build blocker is resolved by its owner, run the two commands
in the README. Resolve the first package diagnostic before expanding features;
the earlier handoff reported a `TermPredicateGoal` lowering problem, which
could not be checked again in this session. Keep compiler ownership and generic
Pack inference boundaries intact. Run the runtime fixture, including
`ergonomics_test`, before promoting verification to `FOCUSED_TESTED`.

## Source readability follow-up

Every source and runtime fixture module now starts with `//!` documentation.
Declarations and methods use `///` contracts; inline comments explain persistent
updates, scoped identities, arithmetic distinctions, and control-signal flow.
Compressed guards and long resolver calls were expanded with consistent spacing.

A comparison against the pre-formatting snapshot found no changes to the
non-comment token sequence across all 29 Telogue source files. Whitespace and
conflict-marker checks passed. This pass changed documentation and formatting
only, so compilation and runtime tests were not repeated.
