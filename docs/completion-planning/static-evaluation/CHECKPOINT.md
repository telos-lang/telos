# Static callable execution through measure

status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED

Execution is stopped at the user's request on 2026-11-01. No implementation,
verification command, or worker remains active. Resume only on request.

The active implementation contract is [C00](C00-static-callable-execution-integration-contract.md),
the [current continuation handoff](HANDOFF-static-callable-execution-2026-11-01.md), and
`~/.claude/plans/replicated-sprouting-fern.md` (M0–M8).
The continuation started on local `main` at
`d70a6032d33eb18cb74f9fe63f9d8b0fb00958e6`; only the supplied handoff was modified.
The current user request authorizes parallel GPT-6 Luna Extra High implementation,
superseding the older handoff's instruction to continue without delegation.

## Established contracts

- Ordinary checking owns callable identity, specialization, dispatch, and conformance.
- Source and artifact execution use the same callable programs and explicit evaluator frames.
- Infix logical operations remain lazy. Derived conditional evidence is transported.
- Provider constants `kg`, `mps2`, and `N` reduce at the starting revision.
- Artifact validation requires Reduced constants and must remain fail-closed.
- Imported programs share immutable parent authority; workspace bodies cannot replace it.

## Active work

| Milestone | State | Acceptance |
| --- | --- | --- |
| M5 | Compiler proof passed; package execution pending | Generic receiver calls reduce; exact weight type, magnitude, callable, specialization, and evidence are asserted |
| M6 | Failed before materialization assertions | Compiler rejects Universe name-resolution diagnostics; runtime and recipe assertions not reached |
| M7 | Implemented and codec-tested; integration pending | Portable checked callable graph, helper isolation, negative boundary test, source-denied const-weight output |
| M8 | Patch prepared, unapplied | 88 bindings across 11 modules prepared; seven unsupported bindings excluded |

Implementation ownership: evaluator and its semantic regressions; artifact codec/adapters;
compiler and materialization proofs; architect-owned snapshot integration, package migration,
review, and final integration. Cargo validation runs serially with
`CARGO_INCREMENTAL=0`, `-j 2`, and `RUST_TEST_THREADS=2`.

## Verification boundary

The inherited semantic callable suite passed 13 tests. The inherited tool build and
`archon check` passed; `archon run` and the exact weight compiler probe failed because
`mass` and `gravity` were not Reduced. These are predecessor results, not verification
of the continuation edits.

The continuation's small generic receiver discriminator establishes that
`unit.call(10)` reduces while `unit(10)` fails before a callable frame is entered.
The initial constant graph derives edges from canonical binding-read products;
direct invocation's lexical lookup omitted the callee-name read. The checker now
uses its ordinary variable-read producer for that callee. The exact generic
receiver regression passed (one selected test), proving equal checked target and
specialization, Reduced results, and the exact constant-read edge for direct and
explicit invocation. The later exact source weight proof passed as recorded below.

The focused static-body codec test passed (one selected test). It verifies a valid
public entry round trip and rejects malformed owners, entry contracts, call and
pattern indices, match provenance, binding sets, and duplicate local slots.

The merged source callable suite passed 16 tests, including namespace-package and
foreign native-authorization regressions. The full weight probe exposed
a guard regression: the dimension constants failed on registered native equality,
then `kg` read their invalid products. The graph contained the required edges.
Native catalog signatures deliberately publish `RuntimeOrdinary`; exact static
native authority comes from `ConstNativeRegistry` (`types/native.rs`). The guard
now honors that exact registry in addition to source-declared contracts.

The exact compiler proof then passed (one selected test, 163.38 seconds):

```sh
CARGO_INCREMENTAL=0 RUST_TEST_THREADS=2 cargo test -j 2 -p telos-core --test core \
  modules_measure_probes::measure_weight_reduces_with_its_checked_quantity_type -- --exact
```

It establishes Reduced `Quantity<Force, Rational>`, nested `Rational(15000, 1)`,
the exact `Quantity.*(_)` target, `K=Mass`, `N=Rational`, `R=Acceleration`, and
`Mass |= ProductKind<Acceleration>` evidence with associated `Output=Force`.
The checked initializer contains no Dynamic boundary.
No materialization or source-denied gate has passed yet; the catalog patch remains
unapplied.

The final tools build passed in 1m39s, and the schema-8 Universe ensure completed
with exit 0 and no output. The tracked `artifacts/universe.telosc` is modified.
The earlier Archon check rejected the old schema-7 artifact; it was not repeated
after the successful refresh.

The exact M6 recipe/runtime probe completed with one selected test and failed
after 159.84 seconds at `ProgramCompiler::compile_analyzed`. Its diagnostics are
Universe `NameUnresolved` errors (including Array `IndexError`, `None`, `Some`,
and Substring `first`/`byteCount`). This is unclassified as introduced versus
baseline; no predecessor comparison was done. It failed before metadata recipe
assertions and VM execution. See the saved log and narrow restart instructions in
the current handoff.

Verification logs are preserved under `evidence/2026-11-01/`. The unapplied catalog
patch is preserved as `M8-measure-catalog-prepared.patch`. No commits or pushes were
made. `git diff --check` passed at the stop boundary.

## Architectural clarifications

- Static match rows retain their checked match-expression identity and arm index.
  Artifact import recovers the frozen pattern from that exact checked analysis,
  preserving its proof context without a second pattern-proof representation.
- Portable public entries require a declared static contract. Reachable helper
  bodies remain implementation dependencies; their presence cannot authorize a
  direct consumer call. Project identity and ordinary callable signatures supply
  entry and edge authorization (P2 §5.6). Nested `.telos` namespace packages affect
  visibility, not this static-call boundary. The first guard incorrectly reused
  visibility topology; it was corrected before the next full measure probe.
- Public declared-const entries in bounded inherent implementations obtain their
  visibility from canonical conditional member sets. A missing surface entry
  cannot imply public visibility.
- Registered native leaves have no transported Telos body. Publication validates
  and retains their checked call identities rather than requiring body records.
  The entry guard consumes the exact native registry; it cannot infer native
  eligibility from the catalog's default static-contract field.

Workspace tests, clippy, documentation builds, formatting, package sweeps, and release
certification remain deferred. No `cargo fmt` is permitted for this work.

## Next action

When resumed, run the first post-refresh Archon check, then classify the owning
cause of the completed M6 Universe diagnostics with a bounded probe. Preserve the
passing static weight proof. Source-denied gates and catalog migration follow the
runtime/materialization closure; do not apply the prepared patch prematurely.
