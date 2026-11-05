---
id: LANG010.C1.P1-P2-STATUS-CONSULTATION-2026-11-05
kind: consultation-packet
status: OPEN
branch: codex/proof-refinement-measure-integration
revision: a33690a1c797b959b430afb3e14ec77d752573db
---

# LANG010.C1 P1/P2 progress consultation

## Purpose

This packet gives the current implementation and verification state for P1 and
P2 so an adviser can assess the remaining path without repeating repository
discovery. It distinguishes completed implementation from acceptance gates
that remain blocked. It does not request a change to the settled scope rulings
below.

## 1. Identity and current state

- Program/checkpoint: `LANG010.C1`
- Plans: `LANG010.C1.P1` and `PROOF-REFINEMENT-MEASURE.P2`
- Worktree: `/Users/altunhasanli/.codex/worktrees/proof-refinement-measure/telos`
- Branch: `codex/proof-refinement-measure-integration`
- Revision assessed: `a33690a1c797b959b430afb3e14ec77d752573db`
- Upstream divergence at review: `0 0`
- P1: `BLOCKED / PARTIAL / BASELINE_BLOCKED`
- P2: `BLOCKED / PARTIAL / BASELINE_BLOCKED`
- `main` has not been merged or changed by this work. The committed Universe
  artifact has not been modified.

P1's constructor and tuple source work is implemented, but the required
zero-error Universe gate still reports four diagnostics whose compliant
repairs are outside the approved P1 scope. P2 has focused semantic, dependency,
and codec evidence, but its required source-denied provider test stops before
provider construction on a separate source-binding publication defect.

## 2. Work completed

### P1 — Universe source authority

- Added and retained the strict Universe source diagnostic gate. It analyzes the
  production source graph and reports module, range, diagnostic code, and
  message instead of relying on artifact loading.
- Completed the primary-construction migration across maintained source and
  native factory bindings. Primary construction uses `Type(...)` and canonical
  `call(...)`; ordinary methods named `new` remain ordinary methods, with no
  compatibility alias.
- Aligned parent construction with the specified `super(...)` form and the
  canonical parent primary initializer product. Focused regressions cover
  generated primary calls, resolved-module identity, parent initialization,
  and ordinary `new` methods.
- Corrected top-level advisory assembly to consume formal call-analysis
  products. Focused coverage checks formal target/result, advisory expression,
  and binding projection. Generic primary construction preserves
  `Box<Int>` when `Box(10)` infers `T = Int`.
- Reworked the private tuple iterator from
  `TupleIterator<***Es>` to `TupleIterator<Source, ItemType>`. Tuple
  construction supplies `Tuple<***Es>` as the source,
  `Tuple<***Es>::Element` as the item type, the tuple size, and a typed
  `rawAt` accessor. This removed both constructor-inference diagnostics
  without adding general `CompleteTypePack` primary-constructor inference.
- The recorded constructor probes pass for empty and resolved-module classes,
  parent primary initialization, and ordinary methods named `new`. The
  `applied_class_side` group passes 5/5, including `Box<Int>` inference; the
  trait-rule regression passes 1/1. The native-surface generator check passes
  with 493 declarations.

### P2 — open static applications and proof context

- Preserved open static applications as canonical `StaticApplication` values
  with stable definition identity, ordered arguments, and Type result kind.
- Added focused proof-context coverage for branch-local evidence, substitution,
  conflict handling, residual/application/memo identity, joins, and independent
  later results.
- Verified focused incremental dependency behavior, including nested static
  definition invalidation and agreement with cold diagnostics.
- Tightened canonical lowering to require ready checked expressions and exact
  checked operation authority. `NumberAdd` remains authorized; unsupported
  unary syntax and comparisons without a checked static-operation row are
  rejected.
- Added a type-graph round-trip regression for open static applications in a
  generic type-lambda signature. It passed 1/1 at the assessed revision.
- Recorded focused evidence also includes open-application substitution and
  canonical/scoped artifact import (2/2); proof-context memo identity,
  substitution/conflict handling, and residual identity (3/3); the
  `static_type_application` group (5/5); eight named proof-refinement and
  projection regressions; imported-constant invalidation; nested-definition
  invalidation matching cold diagnostics; checked/canonical parity for a
  proven projection and a closed missing-law raise; and canonical-program
  round-trip of a `Conforms` predicate. These tests do not exercise the full
  source-denied provider path.

The existing [P2 condition-evidence escape consultation](P2-condition-evidence-escape-consultation.md)
contains the detailed result-publication analysis, test evidence, and the
unresolved question about whether `CONDITION_EVIDENCE_ESCAPE_CHECKED` may remain
enabled while P2.T9 is blocked before provider build.

## 3. Current gate results

### P1 G1 — strict Universe source diagnostics

Command:

```sh
RUSTFLAGS='' RUST_TEST_THREADS=2 TELOS_UNIVERSE_ARTIFACT_STRICT=1 \
cargo test -p telos-core --test core \
universe_source_analyzes_without_error_diagnostics \
-j 2 -- --test-threads=1 --nocapture
```

The latest recorded run selected one test and failed with four
`impl.conformance.incomplete` diagnostics:

| Module | Range | Conformance |
|---|---:|---|
| `universe:collections.indexed_dict` | `6524..6896` | `Iterable` |
| `universe:collections.map` | `5214..5721` | `Iterable` |
| `universe:scalar.string` | `28432..28784` | `Iterable` |
| `universe:typing.types` | `801..839` | `TypeTest` |

The two tuple `CompleteTypePack` inference diagnostics present in the earlier
six-error census are gone. The three `Iterable` conflicts involve incompatible
inherent selectors under the current trait rule. The `TypeTest` conformance
requires runtime `Testable<B>` target checking, which is not yet migrated in
the checker.

### P2.T9 — source-denied provider acceptance

Command:

```sh
RUSTFLAGS='' cargo test -p telos-core --test core \
open_proof_resolver_specializes_from_source_denied_provider_artifact \
-j 2 -- --test-threads=1 --nocapture
```

The recorded run fails during canonical Universe publication, before provider
build. `universe:text.line_map::LineMap.init` has a body-local `sub`
(`BindingId(1)`, range `1405..1408`) without its canonical formal attachment.
Provider export, provider source removal, consumer specialization, source-free
loading, and execution have not been reached. Per the user's scope decision,
that attachment repair is a separate prerequisite and must not be folded into
P2.

The 27-row static-loop comparison fixture also remains outside P2. Its
`i < j` expression has no checked callable or static-operation row; canonical
lowering rejects it and source-backed evaluation reports
`UnsupportedOperation`. Relational execution and source/canonical parity are
separate P0 work.

## 4. Decisions that constrain remaining work

- Preserve the accepted trait specification: an incompatible inherent
  same-selector member invalidates a conformance even when an explicit witness
  exists. Any witness-precedence change requires a specification amendment.
- Keep P1 bounded. Collection selector/API redesign, runtime `Testable<B>`
  checker migration, and general `CompleteTypePack` constructor inference are
  excluded.
- Track the `LineMap.init` source-binding publication repair as a separate
  prerequisite to P2.
- Keep relational comparison execution and checked source/canonical parity in
  separate P0 work. Comparison lowering requires checked operation authority.
- Leave `artifacts/universe.telosc` untouched. Artifact currentness waits until
  G1 is clean; this branch remains unmerged from `main`.

## 5. Remaining work and order

1. Resolve or explicitly schedule the separate prerequisites for the three
   `Iterable` conflicts and the `Testable<B>` target contract. Any change to
   their behavior requires the relevant specification and scope decisions.
2. Keep P1 G1 strict. After approved prerequisite work changes the source,
   rerun the exact G1 command and require zero Universe error diagnostics.
3. Only after G1 is clean, run the committed artifact currentness gate once.
   Do not regenerate or replace the committed artifact as part of P1.
4. Resolve the separate canonical source-binding attachment defect. Then rerun
   P2.T9 once and require it to reach provider export, provider-source removal,
   consumer specialization, consumer-source removal, source-free loading, and
   execution.
5. Obtain the pending decision in the linked condition-evidence escape packet.
   Record that decision in `CHECKPOINT.md` before changing the flag or result
   publication behavior.
6. Keep P0 relational work separate. P3–P5 are not represented by plan files in
   this checkpoint directory, so this packet makes no claim about their
   implementation or acceptance.

## 6. Consultation requested

Given the settled scope decisions and current evidence, please advise whether
P1 and P2 should remain `BLOCKED / PARTIAL / BASELINE_BLOCKED` until their
separate prerequisites are completed, or whether the checkpoint should create
explicit follow-up plans for those prerequisites while preserving the current
plan boundaries. Please also review the linked P2 packet for the outstanding
condition-evidence escape decision. No implementation change is proposed by
this status packet.
