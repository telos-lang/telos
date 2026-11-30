# F03 — Proof-Preserving Conditional Dispatch Terminals

**Status:** READY_FOR_IMPLEMENTATION  
**Program:** Static callable execution completion  
**Baseline repository:** `telos-lang/telos`  
**Baseline revision:** `354308559e4d3d8172521390ffa5b782093fad18`  
**Primary subsystem:** `telos-semantic`  
**Depends on:** C00 contracts already accepted  
**Blocks:** S02 exact checked-call authority certification; all later static execution that consumes conditional call authority

---

## 1. Objective

Repair conditional inherent-implementation applicability and dispatch so that a proof-incomplete candidate is never converted into candidate absence.

The implementation must preserve the distinction among:

```text
Applicable
NotApplicable
proof-incomplete / terminal
```

all the way from generic obligation proof, through implementation-domain applicability, through candidate precedence, through selected-call capability publication.

The work is complete only when:

1. `NotApplicable` means a **proven negative applicability result**;
2. `Unknown`, `Blocked`, `Dynamic`, `Cancelled`, `BudgetExceeded`, `InternalFailure`, `Ambiguous`, `Incomplete`, and `CoherenceConflict` cannot become `None`, a missing member, or an ordinary fallback selection merely because they are not `Applicable`;
3. existing exact-case and declaration-target conditional precedence is preserved;
4. only a proven `Applicable` result can construct `ConditionalSelectedCallCapability`;
5. the semantic checker remains the only authority for conditional call selection;
6. cold, incremental, and imported evidence produce the same semantic outcome.

This is a semantic correctness repair, not a static-evaluator feature.

---

## 2. Why F03 is required

C00 freezes the following rule:

> Static lowering consumes the exact checked semantic target, specialization, and proof evidence produced by ordinary checking. Only proven `NotApplicable` removes a conditional candidate. Proof-incomplete states remain unresolved and never silently become absence or dynamic dispatch.

The current tree already contains most of the necessary vocabulary, but two lossy boundaries violate that rule.

### 2.1 Generic proof results are richer than implementation applicability

`telos-semantic/src/generic_evidence.rs` defines:

```rust
pub enum GenericConformanceProof {
    Proven(GenericConformanceEvidence),
    Missing,
    Ambiguous(Box<[GenericConformanceEvidence]>),
    Incomplete(ImplId),
    CoherenceConflict(Box<[ImplId]>),
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}
```

The implementation therefore already distinguishes ordinary negative absence from ambiguity, incompleteness, coherence failure, underconstrained state, blocked computation, dynamic boundaries, cancellation, budget exhaustion, and internal failure.

### 2.2 Current implementation applicability collapses distinct proof states

`telos-semantic/src/impls.rs` currently maps:

```rust
GenericConformanceProof::Missing
| GenericConformanceProof::Ambiguous(_)
| GenericConformanceProof::Incomplete(_)
| GenericConformanceProof::CoherenceConflict(_)
    => ImplApplicabilityResult::NotApplicable,
```

This is unsound for at least:

```text
Ambiguous
Incomplete
CoherenceConflict
```

because none proves that the candidate does not apply.

`Missing` requires a narrower audit: it may map to `NotApplicable` only if the generic evidence subsystem guarantees that the result represents a completed closed-world proof of absence in the active proof context. An open or underconstrained search must remain unresolved.

### 2.3 Current dispatch loses every non-Applicable result

Current paths in `telos-semantic/src/checker/context.rs` include shapes equivalent to:

```rust
let app = check_impl_domain_applicability_with_proofs(...);

let ImplApplicabilityResult::Applicable(spec) = app else {
    return None;
};
```

and:

```rust
if let ImplApplicabilityResult::Applicable(spec) = app {
    ...
}
```

The semantic meaning of these constructs is currently:

```text
Applicable      -> candidate exists
everything else -> candidate absent
```

That is invalid whenever the non-applicable branch is not a proven negative.

The same problem exists in lossy receiver-effective APIs that retain only `Applicable` conditional members.

---

## 3. Normative and architectural owners

F03 must implement existing decisions. It must not reopen them.

### 3.1 Normative specifications

Primary owners:

- `docs/spec/lang/typing/static-evaluation.md`
  - proof-incomplete candidate preservation;
  - exact checked-call authority;
  - static evaluation must not repeat applicability solving.
- `docs/spec/lang/objects/impl.md`
  - conditional inherent implementation semantics;
  - effective inherent behavior;
  - implementation ownership and target rules.
- `docs/spec/lang/dispatch/README.md`
  - ordinary dispatch phase ordering and complete-miss semantics.

### 3.2 Predecessor implementation work

F03 inherits, rather than replaces:

- `LANG005.C2.P3` — constrained/specialized inherent implementation applicability;
- `LANG005.C2.P4` — exact-case conditional dispatch precedence;
- later conformance/evidence work under `LANG005.C4`/`C6`;
- C00 contract C-05 — proof-incomplete dispatch remains a semantic terminal;
- C00 contract C-06 — specialization/evidence are transported, not recomputed.

### 3.3 Authority invariant

The semantic checker remains the sole selection authority.

F03 must not create:

```text
a VM applicability solver
a static-evaluator applicability solver
an artifact-loader fallback matcher
a second conditional-member precedence implementation
```

---

## 4. Current repository facts to preserve

### 4.1 Implementation applicability already has typed non-binary outcomes

Current `ImplApplicabilityResult` includes:

```rust
pub enum ImplApplicabilityResult {
    Applicable(InherentImplSpecialization),
    NotApplicable,
    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}
```

This is already much better than a Boolean API. F03 should extend this model rather than replace applicability with `Option<...>`.

### 4.2 Selected conditional calls already carry proof-bearing authority

`telos-semantic/src/dispatch.rs` contains:

```rust
pub struct ConditionalSelectedCallCapability {
    pub selection: ConditionalDispatchSelection,
    pub applicability: InherentImplSpecialization,
}
```

This is the correct successful-result boundary.

The capability proves both:

```text
which conditional callable was selected
which exact implementation specialization made that selection executable
```

F03 must preserve it.

### 4.3 `ExpressionAnalysis` already has the exact call products later static work needs

The per-expression analysis can carry:

```rust
pub callable: Option<CallableId>,
pub call_specialization: Option<CallSpecialization>,
pub conditional_dispatch: Option<ConditionalDispatchSelection>,
pub conditional_capability: Option<ConditionalSelectedCallCapability>,
pub trait_dispatch: Option<TraitDispatchSite>,
pub trait_dispatch_candidates: Option<Box<[TraitEvidencedMemberCandidate]>>,
```

F03 must ensure these fields are populated only from proof-complete selection. It must not add another static-only result representation.

### 4.4 Artifact import already validates selected conditional capability coherence

The semantic artifact importer validates agreement between:

```text
conditional selection
selected implementation
applicability specialization
```

F03 should preserve successful capability transport. It does not need to serialize unresolved terminal candidate sets as executable authority.

---

# 5. Required result algebra

## 5.1 Extend `ImplApplicabilityResult` without losing proof provenance

The minimum required model is:

```rust
pub enum ImplApplicabilityResult {
    Applicable(InherentImplSpecialization),
    NotApplicable,

    Ambiguous(Box<[GenericConformanceEvidence]>),
    Incomplete(ImplId),
    CoherenceConflict(Box<[ImplId]>),

    Unknown(UnknownReason),
    Blocked(BlockReason),
    Dynamic(DynamicBoundaryObligation),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(Box<str>),
}
```

An equivalent nested terminal representation is acceptable only if it preserves the same distinctions and does not force callers to flatten them.

The important semantic split is:

```text
Applicable
NotApplicable
Terminal
```

where `Terminal` retains its concrete reason.

### 5.2 Do not overload `Unknown`

Do not map:

```text
Ambiguous
Incomplete
CoherenceConflict
```

into a generic `UnknownReason` solely to avoid changing `ImplApplicabilityResult`.

These states already have exact semantic identities and often carry exact `ImplId` or evidence provenance. Preserve them.

### 5.3 `Missing` mapping rule

`GenericConformanceProof::Missing` may map to `ImplApplicabilityResult::NotApplicable` only when the proof subsystem contract guarantees:

```text
the obligation is sufficiently closed
the search space has been completed
no unresolved generic/evidence state can still change the result
```

F03.T1 must prove this through targeted tests and code audit.

If that guarantee is not currently true, F03 must split the proof state or add an explicit definitive-negative predicate before converting `Missing` to `NotApplicable`.

A bare pattern match:

```rust
GenericConformanceProof::Missing => NotApplicable
```

is not acceptable without that invariant being demonstrated.

---

# 6. Required proof-aware conditional lookup result

Low-level applicability is not sufficient. Candidate lookup itself must preserve terminal states.

Introduce one canonical semantic result for conditional candidate resolution, conceptually:

```rust
pub enum ConditionalDispatchOutcome {
    Selected(ResolvedConditionalDispatch),
    Missing,
    Terminal(ConditionalDispatchTerminal),
}
```

with:

```rust
pub struct ResolvedConditionalDispatch {
    pub capability: ConditionalSelectedCallCapability,
    // existing projected signature/owner information as required by the caller
}

pub struct ConditionalDispatchTerminal {
    pub candidates: Box<[ConditionalCandidateTerminal]>,
}
```

and a terminal candidate that retains at least:

```rust
pub struct ConditionalCandidateTerminal {
    pub impl_id: ImplId,
    pub callable: CallableId,
    pub declaring_owner: DeclarationId,
    pub side: DispatchSide,
    pub precedence: ConditionalCandidatePrecedence,
    pub applicability: ImplApplicabilityTerminal,
}
```

The concrete Rust names may differ. The requirements do not.

## 6.1 `Missing` has a strong meaning

`ConditionalDispatchOutcome::Missing` means:

> No eligible declaration exists, or every candidate whose truth could affect this selection has been **proven** `NotApplicable`.

It must not mean:

> no candidate happened to return `Applicable`.

## 6.2 Terminal candidates are retained only as long as they can affect the answer

F03 must not conservatively block a proven winner because of an unresolved candidate that is strictly lower precedence and cannot alter selection.

The rule is:

> An unresolved candidate blocks final selection if making it applicable could outrank, tie, invalidate, or otherwise change the selected semantic result.

Therefore:

```text
higher-priority terminal + lower-priority applicable
    -> Terminal

same-tier terminal + applicable where tie/coherence matters
    -> Terminal

higher-priority applicable + strictly lower-priority terminal
    -> Selected, if existing precedence semantics guarantee the lower candidate cannot alter selection
```

This rule must be implemented using the **existing conditional precedence model**, not a new ranking scheme invented by F03.

---

# 7. Candidate precedence and selection algorithm

The implementation must preserve the canonical order established by C2.P3/P4.

A correct conceptual algorithm is:

```text
1. Enumerate candidates using the existing semantic candidate source.

2. Partition/order them using the existing precedence semantics.

3. Evaluate applicability for candidates in the semantic order required
   by that precedence relation.

4. For each candidate:
      Applicable
          retain exact specialization/capability candidate

      NotApplicable
          eliminate

      terminal
          retain exact terminal candidate and provenance

5. Determine whether a proven applicable winner is stable under every
   unresolved candidate that can still affect precedence/coherence.

6. Publish:
      Selected
      Missing
      Terminal

7. Construct ConditionalSelectedCallCapability only for Selected.
```

F03 must not shortcut step 5 with:

```text
first Applicable wins
```

unless the existing precedence rules prove that all candidate classes which could dominate it have already been conclusively resolved.

---

# 8. Exact-case conditional dispatch

`resolve_exact_case_conditional` is a primary patch site.

Current behavior effectively returns:

```text
Some(selection) only for Applicable
None for every other outcome
```

Required behavior:

```text
Applicable
    -> Selected(capability)

NotApplicable
    -> continue according to exact-case precedence

terminal
    -> propagate terminal if the exact-case candidate could affect the result
```

An exact-case conditional candidate that is `Blocked`, `Unknown`, `Ambiguous`, or otherwise terminal must not silently expose enum-root behavior that would lose if the exact-case candidate were proven applicable.

### Required regression

Given:

```text
exact-case conditional candidate: Unknown/Blocked/etc.
root member with same selector: available
```

the semantic result must not select the root member merely because the exact-case proof did not complete.

Given:

```text
exact-case conditional candidate: proven NotApplicable
root member: available
```

the root member must remain selectable.

---

# 9. Declaration-target and inherited conditional dispatch

`resolve_dispatch_target_with_specialization` contains the same lossy shape for inherited/declaration-target conditional lookup.

F03 must make the path consume the same proof-aware result used by exact-case lookup.

The implementation must not maintain two different policies:

```text
exact-case terminals block fallback
declaration-target terminals disappear
```

or vice versa.

The result algebra and terminal propagation rule must be common.

---

# 10. Receiver-effective conditional member APIs

Audit every caller of:

```rust
receiver_effective_conditional_members(...)
```

and any API that uses:

```rust
filter_map(... Applicable(...).then_some(...))
```

for semantic decisions.

The current convenience projection may remain only if its contract is explicitly non-authoritative, for example:

```text
presentation of members already proven applicable
```

It must not be usable by:

```text
checker dispatch
trait witness selection
callable authority publication
static call projection
artifact executable authority
```

Preferred options, in order:

1. replace authoritative callers with a proof-aware result API;
2. make the lossy API private/presentation-only;
3. rename/document it so its non-authoritative nature is mechanically obvious.

Do not delete useful editor/presentation helpers merely to force semantic callers through them.

---

# 11. Trait/conformance interaction

F03 is not a trait system redesign, but conditional inherent applicability can be used while satisfying trait requirements.

Audit paths in:

```text
telos-semantic/src/trait_dispatch.rs
telos-semantic/src/generic_evidence.rs
telos-semantic/src/impls.rs
```

for any transformation equivalent to:

```text
not proven => absent
```

when consuming conditional inherent members.

Requirements:

1. an unresolved conditional inherent witness cannot become a missing witness;
2. a coherence conflict cannot become a proof of non-applicability;
3. only complete `ConditionalSelectedCallCapability` may flow into selected trait dispatch;
4. F03 must not re-solve trait evidence in the checker after a proof result is already available.

---

# 12. Artifact boundary

F03 does **not** require serializing unresolved conditional candidate sets as executable artifact authority.

The artifact rule is:

```text
selected and proof-complete capability
    -> may be serialized using existing selected-call/evidence products

terminal or incomplete candidate set
    -> cannot be published as complete executable selection
```

If source-free semantic snapshots retain partial analysis products for tooling, they must retain the appropriate partial/blocked status rather than fabricate a selected call.

No executable schema change is expected solely for F03.

If implementation discovers that current artifact records cannot distinguish a partial analysis from a complete selected call, stop and route that defect to the semantic-world publication owner rather than encoding a new ad hoc terminal wire format in F03.

---

# 13. Implementation tasks

## F03.T0 — Baseline and failure-lock tests

Before changing result types:

1. record the exact baseline revision;
2. add focused tests demonstrating the current unsound fallthrough;
3. include at least one exact-case and one declaration-target/inherited case;
4. prove that a terminal candidate currently becomes fallback/absence;
5. preserve those tests as the core red/green gate.

Do not begin by changing production code without locking the defect.

## F03.T1 — Audit `GenericConformanceProof::Missing`

Trace every constructor of `GenericConformanceProof::Missing`.

Prove whether:

```text
Missing == definitive negative proof
```

under the contexts used by inherent impl applicability.

Required outputs:

- code comment or invariant near the mapping boundary;
- targeted test with a concrete closed missing conformance;
- targeted test with an open/underconstrained obligation proving that it does **not** become `Missing` if that is the intended generic-evidence invariant.

If the proof subsystem cannot establish this invariant, strengthen it before mapping `Missing` to `NotApplicable`.

## F03.T2 — Extend implementation applicability result

Update `ImplApplicabilityResult` so it can preserve:

```text
Ambiguous
Incomplete
CoherenceConflict
```

without using `NotApplicable`.

Update all exhaustive matches.

Add helper predicates only if they encode strong semantics, for example:

```rust
is_proven_not_applicable()
is_terminal()
```

Do not add:

```rust
is_applicable_or_false()
```

or other Boolean flattening helpers.

## F03.T3 — Add canonical proof-aware conditional lookup result

Introduce the `Selected / Missing / Terminal` result boundary.

It must retain enough provenance for diagnostics and precedence analysis.

The result should be produced before caller-specific signature projection so that exact-case and declaration-target paths can share it.

## F03.T4 — Repair exact-case dispatch

Replace `Applicable-or-None` logic in `resolve_exact_case_conditional`.

Preserve C2.P4 precedence.

Add the terminal-vs-root regression matrix.

## F03.T5 — Repair declaration-target/inherited conditional dispatch

Replace lossy `if let Applicable(...)` fallthrough in `resolve_dispatch_target_with_specialization` and related helpers.

Ensure inherited ordinary members are selected only after higher/equal-precedence conditional candidates are either:

```text
proven NotApplicable
or semantically irrelevant under the existing precedence relation
```

## F03.T6 — Audit receiver-effective APIs

Find every caller of receiver-effective conditional member projections.

Classify each as:

```text
authoritative semantic decision
presentation/editor
test helper
```

Move authoritative callers to the proof-aware API.

Retain presentation-only projections if useful.

## F03.T7 — Trait/evidence integration audit

Verify conditional inherent witnesses used by trait dispatch preserve terminal states.

Add at least one test where an unresolved conditional witness must not become an ordinary missing-witness fallback.

## F03.T8 — Incremental and artifact parity

Add:

```text
cold semantic query
warm/incremental semantic query
source-free imported evidence query, where applicable
```

and assert the same terminal/selection class.

Do not compare only diagnostics; compare semantic result category and exact selected `CallableId`/`ImplId` when selection succeeds.

## F03.T9 — Downstream compatibility audit

Compile every caller that pattern-matches `ImplApplicabilityResult`.

For each match, classify whether a terminal is:

```text
propagated
converted to a diagnostic
retained in a partial semantic product
intentionally ignored because the caller is presentation-only
```

No authoritative caller may have a wildcard branch equivalent to candidate absence.

---

# 14. Required test matrix

At minimum:

| Case | Expected semantic result |
|---|---|
| conditional constraint proven | `Selected` |
| concrete domain mismatch | `Missing` / fallback allowed |
| closed concrete missing conformance | `NotApplicable` only if T1 proves closed absence |
| underconstrained generic | terminal, not absence |
| ambiguous conformance | terminal |
| incomplete conformance | terminal |
| coherence conflict | terminal |
| blocked proof | terminal |
| dynamic boundary | terminal/dynamic, not absence |
| cancelled proof | cancelled terminal |
| budget exhaustion | budget terminal |
| internal failure | internal terminal |
| exact-case terminal + root member | no root fallback if exact case could win |
| exact-case proven negative + root member | root fallback allowed |
| inherited terminal + ancestor ordinary member | no ancestor fallback if terminal candidate can win |
| higher proven winner + strictly lower terminal | winner remains selectable when precedence proves stability |
| trait requirement satisfied by conditional inherent candidate with terminal proof | no fabricated missing witness |
| cold vs incremental | identical result class |
| source-full vs imported selected capability | identical exact selected authority |

---

# 15. Diagnostics

F03 should preserve existing diagnostics where they already correspond to a specific terminal state.

Do not replace semantic terminals with generic "member not found" diagnostics.

Suggested diagnostic policy:

```text
Ambiguous
    -> existing ambiguity diagnostic with candidate provenance

CoherenceConflict
    -> existing coherence diagnostic with ImplId provenance

Incomplete
    -> retain partial/incomplete semantic state until final boundary;
       diagnose at the existing owner if a complete result is required

Unknown / Blocked / Dynamic
    -> preserve typed terminal; caller decides whether its context permits
       symbolic/partial semantics or requires a concrete result

Cancelled / BudgetExceeded / InternalFailure
    -> preserve infrastructure terminal
```

F03 does not create static-evaluation-specific diagnostics.

---

# 16. Incremental requirements

Conditional dispatch fingerprints must continue to change when the facts that can change selection change.

F03 must not fingerprint source ranges or incidental diagnostic text.

Where terminal candidate provenance enters a cached semantic query, the key/fingerprint must be based on semantic identity:

```text
ImplId
CallableId
owner identity
dispatch side
specialization/evidence dependencies
precedence-relevant facts
```

Cold and incremental executions must converge on:

```text
same selected callable
same selected ImplId
same specialization/evidence
or same terminal category/provenance
```

---

# 17. Prohibited fixes

The following are explicitly invalid:

1. **Treat every non-Applicable result as `NotApplicable`.**
2. **Map ambiguity/coherence conflict to `Unknown` solely to avoid API changes.**
3. **Let runtime or static evaluation retry applicability.**
4. **Make the lower-precedence ordinary member win on proof timeout.**
5. **Suppress a coherence conflict as a missing candidate.**
6. **Delete exact-case precedence to simplify terminal handling.**
7. **Change `ConditionalSelectedCallCapability` into a maybe-proof object.**
8. **Serialize unresolved candidate sets as if they were executable selected authority.**
9. **Use source order as a replacement for the existing semantic precedence model.**
10. **Introduce a second generic evidence representation for static evaluation.**

---

# 18. File-level implementation map

## Primary

### `telos-semantic/src/generic_evidence.rs`

- audit `Missing`;
- preserve exact proof states;
- add invariant tests where appropriate.

### `telos-semantic/src/impls.rs`

- extend `ImplApplicabilityResult`;
- repair generic-proof-to-applicability mapping;
- remove lossy authoritative conditional member projections.

### `telos-semantic/src/checker/context.rs`

- introduce/use proof-aware conditional lookup;
- repair exact-case and inherited/declaration-target fallback;
- preserve existing call-resolution precedence.

### `telos-semantic/src/dispatch.rs`

- host shared selected/terminal dispatch products if this is the canonical layering location;
- preserve `ConditionalSelectedCallCapability` as proof-complete execution authority.

## Secondary audit

### `telos-semantic/src/trait_dispatch.rs`

- ensure conditional witnesses consume proof-complete capability.

### `telos-semantic/src/editor.rs`

- ensure presentation projection does not become semantic authority.

### `telos-semantic/src/checker/analysis.rs`

- verify only proof-complete conditional capability is published to expression analysis.

### `telos-semantic/src/artifact/callable_dispatch_import.rs`
### `telos-semantic/src/artifact/witness_import.rs`

- no new terminal wire format expected;
- verify selected capability integrity remains strict.

## Tests

- `telos-semantic/tests/semantic/impls/targets.rs`;
- existing semantic inherent-impl / conformance test modules;
- existing core language conditional-dispatch regressions;
- focused source-free imported-evidence tests where a selected capability crosses an artifact boundary.

---

# 19. Verification commands

Use the repository's pinned nightly toolchain.

Focused development gates should include the exact relevant test names added by F03. Final closure must include:

```bash
cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-semantic --test semantic

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test -p telos-core --test core

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  build --workspace --all-targets

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  test --workspace --all-targets

cargo +nightly-2026-07-10 fmt --all -- --check

cargo +nightly-2026-07-10 \
  --config 'build.rustc-wrapper=""' \
  clippy --workspace --all-targets --all-features -- -D warnings
```

If unrelated baseline failures prevent a full green run, record exact names and compare against the captured baseline. Do not classify a failure as pre-existing without a baseline run.

---

# 20. Exit criteria

F03 is complete only when all of the following are true:

- [ ] `Ambiguous`, `Incomplete`, and `CoherenceConflict` are no longer mapped to `NotApplicable`.
- [ ] `Missing -> NotApplicable` is proven sound for the contexts where it occurs, or the proof model has been strengthened.
- [ ] exact-case conditional lookup returns `Selected / Missing / Terminal`, not `Some / None`.
- [ ] declaration-target/inherited conditional lookup preserves the same terminal model.
- [ ] a proof-incomplete higher/equal-precedence candidate cannot expose a lower-precedence fallback.
- [ ] a proven negative candidate still permits fallback.
- [ ] strictly lower irrelevant terminals do not unnecessarily block a stable proven winner.
- [ ] `ConditionalSelectedCallCapability` is constructed only from `Applicable`.
- [ ] authoritative receiver-effective callers no longer consume a lossy applicable-only projection.
- [ ] trait/evidence integration preserves terminal states.
- [ ] cold and incremental queries agree.
- [ ] selected capabilities round-trip through existing artifact authority without re-solving applicability.
- [ ] focused tests and required workspace gates are recorded.

---

# 21. Downstream handoff contract

After F03, S02 may assume:

```text
if ExpressionAnalysis contains conditional_capability:
    applicability was proved
    exact ImplId and specialization are authoritative
    no higher/equal-precedence unresolved conditional candidate was discarded
```

S02 must not inspect or solve implementation domains.

S03/S06/static evaluation may execute only the checked authority projected by S02.

If static lowering encounters an expression whose ordinary semantic analysis is terminal rather than selected, it must consume that terminal/incomplete state according to the static context; it must not call F03 machinery again.

---

# 22. Completion statement

F03 closes a semantic soundness hole in ordinary call resolution.

The final architecture is:

```text
generic/evidence proof
        │
        ▼
proof-preserving impl applicability
        │
        ▼
precedence-aware conditional candidate resolution
        │
        ├── Selected ──> ConditionalSelectedCallCapability
        │
        ├── Missing  ──> ordinary fallback may continue
        │
        └── Terminal ──> preserve / diagnose / remain partial
```

No proof-incomplete state is allowed to masquerade as absence.
