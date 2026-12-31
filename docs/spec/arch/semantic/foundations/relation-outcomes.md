# Relation outcomes and semantic relation authority

Status: **current implementation, source-verified and focused-test-qualified**. Baseline `50f88bba8`
(`feat/stable-tuples-closure`), including local changes, 2026-12-15.

This mechanism completes the initial semantic foundations tranche. It builds
on [semantic identity](semantic-identity.md), [type-store interning](type-store-interning.md),
[type knowledge and evidence](type-knowledge-and-evidence.md),
[dependency observation](../queries/dependency-observation.md) and
[query publication](../queries/query-publication.md). It owns relation
execution, outcomes and reuse authority, not the normative language rules
for individual type constructors.

## 1. Judgment and authority

A subtype judgment is directional: the ordered pair (sub, sup) asks whether
the first type satisfies the second. A canonical coordinate establishes
identity within its store, not an unconditional proof under arbitrary
hierarchy, variance or lexical environments.

| Layer | Representation | Responsibility |
|---|---|---|
| Canonical operands | TypeId, TypeStore | Type identity and formation |
| Environment | TypeHierarchy | Nominal, structural and available trait authority |
| Lexical extension | InferenceTypeHierarchy | Contextual upper bounds and equality edges |
| Kernel result | RelationOutcome<T> | Proof, refutation or distinct unresolved/operational outcome |
| Knowledge projection | Assignability | Value-to-contract judgment |
| Recursive memo | RelationMemo | One relation traversal |
| Scoped cache | ScopedRelationCache | Reuse of selected definitive judgments |
| Control | QueryBudget, CancellationToken | Bounded cooperative computation |
| Dependency authority | SemanticDependency, SemanticObservation | Consumed subjects and exact observed fingerprints |

A proven relation between assumed types does not establish the runtime
value's type. An observed dependency does not itself prove the relation.
A proven relation does not construct an executable dispatch certificate.
The enclosing checker and provider establish these separate contracts.

## 2. Structured outcomes

[types/outcome.rs](../../../../../telos-semantic/src/types/outcome.rs)
defines the common result:

```rust
pub enum RelationOutcome<T = ()> {
    Proven { value: T, evidence: RelationEvidence },
    Refuted(RelationFailure),
    DynamicBoundary(DynamicBoundaryObligation),
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}
```

RelationEvidence currently contains a vector of notes. The convenience
constructor proven supplies empty evidence. This is not a complete proof
term or independently checkable derivation graph. The subtype kernel
returns unit; other consumers can use the generic value parameter.

| Outcome | Interpretation |
|---|---|
| Proven | Judgment established under the supplied authority |
| Refuted | Failure payload; inspect its classification before treating it as definitive |
| DynamicBoundary | Explicit dynamic obligation, not a static proof |
| Blocked | Required information or convergence unavailable |
| Cancelled | Cooperative request cancellation |
| BudgetExceeded | Resource limit exceeded with structured report |
| InternalFailure | Computation/implementation failure |

is_proven and is_refuted inspect variants only. In particular is_refuted
is not a definitive-negative predicate. The compatibility is_subtype
wrapper allocates default control and returns is_proven; false therefore
does not by itself establish a sound negative judgment.

### 2.1 Refutation classification

[types/relation.rs](../../../../../telos-semantic/src/types/relation.rs)
is_definitive_mismatch accepts precisely TypeMismatch, IncompatibleNominal
and UnionMemberMismatch. CycleDetected, DepthExceeded and Custom are
excluded from definitive memo admission and decisive negative reduction.
The current recursive kernel emits Blocked(RecursiveFixpoint) for an
active pair and BudgetExceeded(TypeDepth) for depth exhaustion, rather
than those legacy failure variants.

REL-GAP-05 centralizes the classification on RelationFailure itself.
RelationOutcome::is_definitively_refuted tests a negative judgment;
is_refuted remains the raw variant predicate. normalize_refutation maps
legacy cycle/depth failures to Blocked(RecursiveFixpoint) and Custom to
Blocked(OpaqueNative(message)), preserving the explanation message.
It does not manufacture a budget report for a legacy DepthExceeded
without measured counters. Raw explanation payloads and portable
encodings are unchanged. The bounded, nested and cached subtype entry
points normalize before returning, and authoritative consumers also
normalize supplied raw outcomes. Only a classified mismatch is a
negative proof; an arbitrary custom failure is not a typed mismatch.

### 2.2 Blockage aggregation

BlockReason::join selects one reason deterministically. UnknownType pairs
delegate to the evidence reason join. Otherwise greater rank wins; ties
use debug spelling. Current ranks descending:

| Rank | Reason |
|---:|---|
| 100 | BudgetExceeded |
| 90 | UnavailableSemanticOwner |
| 85 | UnresolvedDependency |
| 80 | InferenceDidNotConverge |
| 70 | RecursiveFixpoint |
| 60 | UnknownType |
| 50 | InvalidAnnotation |
| 40 | OpaqueNative |
| 30 | ReflectionBoundary |
| 10 | SuppressedDependency |

A nested BlockReason::BudgetExceeded is still a blocked variant, distinct
from a top-level operational terminal. This ranking is a local selection
policy, not a complete causal trace or persisted severity protocol.

## 3. Control and resource accounting

QueryBudget is a value with mutable caps and counters. Its canonical default
caps (`QueryBudget::default()`, `compiler_default()`, `interactive_default()`,
and `artifact_validation_default()`) are 1,000,000 steps, 1,000 relation pairs,
1,000 SCC iterations, type depth 128, 32 diagnostic notes and 10,000 residual
nodes. BudgetKind also contains static guest fuel, semantic allocation bytes
and static call depth, whose dedicated accounting lives in StaticEvalBudget
rather than the subtype counter.

| Operation | Accounting |
|---|---|
| charge_step | Increment shared steps; error when used exceeds cap |
| charge_pair | Increment relation pairs; error above cap |
| begin_relation_query | Reset pairs, not shared steps |
| begin_scc_round | Reset SCC iterations, not shared steps |
| charge_scc_iteration | Increment one fixed-point round's usage |
| charge_residual_node | Increment residual node usage |
| grant_steps | Saturating increase of step cap |
| checked_grant_steps | Checked cap increase; no mutation on overflow |

The first over-limit charge is represented in BudgetReport(kind, limit, used).
Depth is checked for every entered recursive relation. On a cold miss,
step and pair charging still precede the depth check; on a memo hit,
the depth check does not charge a new pair.
The limit comparison is strictly greater than max_type_depth, with root
depth zero. The limits are operational controls, not logical statements.

activity_epoch is a saturating activity serial, not semantic authority
or a count of successful operations. Charge/reset/grant actions advance it.
activity_marker returns None at saturation; a consumer cannot prove an
unchanged pure scope using two saturated markers. A failed checked grant
leaves the budget unchanged. Public fields mean callers must not bypass
these accounting contracts.

CheckerControl shares budget and cancellation through Rc/RefCell and
cloned cancellation tokens. Finite static iteration grants are keyed
and checked by a separate ledger to avoid double granting on repeated
analysis. The pair and iteration resets do not reset the shared step
counter. Some compatibility wrappers construct independent default
control; do not assume all paths consume one caller budget.

### 3.1 Cancellation

CancellationToken clones share an atomic flag. for_epoch additionally
captures a shared editor epoch and expected value; cancellation becomes
true on mismatch or explicit cancellation. It is cooperative, not a
thread interrupt or rollback facility. The subtype entry checks
cancellation before memo lookup or budget charge. A hit in the scoped
cache also checks it before accessing the cache. Other pure projections
may return before entering the bounded kernel. The workspace transaction
owns restoration after a failed candidate (DOC-SEM-04).

## 4. Environment and formation boundaries

TypeHierarchy is a borrowed semantic interface, not just a parent map.
It exposes superclass, subclass relation, generic supertype templates,
inheritance policy, trait authority, generic upper bounds, behavioral
surfaces and member surfaces. Default optional methods provide no
additional authority. MapTypeHierarchy overlays parent/frozen/local
maps and detects cycles in subclass traversal.

TraitAuthority bundles exact conformance heads, witness plans, trait
surfaces, guarded derived rules and declaration types. This interface
does not carry lexical conformance assumptions. Absence of authority
can produce a mismatch in particular existential paths; a kernel
refutation under an incomplete environment must not be interpreted as
a universal negative independent of that environment.

The canonical kernel tests exact identity before proper-kind admission.
Nonproper forms may be identical to themselves, but distinct nonproper
operands do not enter ordinary value subtyping. After kind admission,
Never and tuples with a required Never component establish the bottom
relation; Any is top. These use canonical identities, not names.
Canonical identity/formation and language-specific relation rules are
owned by the preceding architecture and language specifications.

The kernel handles nominal inheritance, applied generic variance,
structural products, callable types, rows, surfaces, classifiers,
unions/intersections and selected existential relations. It can
materialize specialized forms in the mutable store. Ordinary arena
extension does not itself change the meaning of previously interned
coordinates. Variance changes are distinct (DOC-SEM-02).

## 5. Recursive traversal and memo

check_subtype_bounded creates a fresh RelationMemo, resets relation pairs
and calls check_subtype_impl at depth zero. The memo is an ordered-pair
HashMap with InProgress, Proven and Refuted(failure) states.

```text
entry(sub, sup, depth)
  check cancellation
  record peak entered depth
  inspect memo
    existing entry -> check depth without charging a pair
      InProgress -> Blocked(RecursiveFixpoint)
      Proven -> proven(())
      Refuted -> retained failure
  charge step and pair; check depth on miss
  identity / kind / bottom / top fast paths
  install InProgress
  evaluate recursive rules
  Proven or definitive mismatch -> retain completed entry
  all other outcomes -> remove active entry
```

Fast-path results before insertion are not retained in this memo.
Memo hits do not charge a step or pair but now respect the depth cap.
Proven memo hits return empty evidence via proven(()); this
memo does not retain proof notes. A completed negative stores its
failure. Active pair detection is not coinductive success; it blocks
rather than assuming a recursive theorem.

A bounded diamond DAG can revisit the same ordered pair at many
positions. The memo allows a completed judgment to avoid reexpansion.
The existing 12-level diamond witness checks fewer than 100 charged
pairs, rather than requiring expansion of all 4,096 leaf positions.
This is an algorithmic regression bound, not a benchmark of elapsed time.

The traversal memo is valid under its one borrowed environment and
store scope. The public type has no embedded store or hierarchy token.
Passing it to a lower-level public helper across unrelated environments
does not authenticate those environments.

## 6. Quantified relations

RelationReducer implements All (conjunction) and Any (disjunction)
for the compound judgments that use it.

| Branch outcome | All | Any |
|---|---|---|
| Proven | Continue | Return proof |
| Definitive mismatch | Return aggregate mismatch | Continue |
| Nondefinitive Refuted | Retain first, continue | Retain first, continue |
| Blocked | Join reason, continue | Join reason, continue |
| DynamicBoundary | Retain first, continue | Retain first, continue |
| Cancelled / BudgetExceeded / InternalFailure | Return terminal | Return terminal |

If no early decision occurs, finish selects Blocked first, then
nondefinitive Refuted, then DynamicBoundary; otherwise All proves and
Any refutes. Empty All proves and empty Any refutes under their caller
formation contracts. A decisive branch can discharge an earlier
unresolved branch; an operational terminal stops evaluation when
encountered. There is no guarantee of identical operational outcome
under every permutation, because earlier decisions short-circuit.
Only blockage reason selection is explicitly commutative.

A successful Any can return a proof after encountering a recursive
blocked branch. The returned definitive result need not imply the
entire explored traversal was cycle-free. Cache admission checks the
final outcome, not an independent cycle-taint flag.

REL-GAP-05 extends the common conjunction reducer to record-row merge
paths and anonymous-tail key/value comparisons. Conditional obligations
within a rule still require their own admission logic (for example a
key-domain proof before a fixed-field payload comparison). Do not
generalize unresolved-branch continuation to every structural rule
without inspecting the specific rule.

### 6.1 Ordered products and callable domains

OrderedProduct splits positional and labeled lanes. Both fixed prefixes
are ordered. A source remainder may be empty, so cannot establish a
missing required target coordinate. Surplus fixed source entries must
be admitted by the target remainder. The shape checks run before
element subtyping; element comparisons use All. Explicit Any tuple
tails are admitted like unconstrained tails without changing identity.

Callable rest capture normalizes the exact value role to an admitted
pack domain for same-mode relations. Cross-layout selector coverage
and explicit family attenuation have their own rules. A successful
attenuation relation requires the consumer to enforce the restriction;
it is not equivalent to unconstrained ordinary surface subtyping.

## 7. Knowledge-to-contract projection

The bounded knowledge relation checks cancellation, then dynamic
boundary, then availability. Known actual/expected operands can be
Established or Assumed; relation checking does not upgrade evidence.
Unknown produces Blocked(UnknownType), and Dynamic produces an
obligation. The direct known-to-type path returns identity success
before running the recursive kernel. Consequently identity checks at
this wrapper do not have identical pair/step accounting to kernel
identity.

For parameter-sensitive knowledge checks, canonical proof runs first,
so universally entailed laws remain available. A canonical refutation
for an operand whose TypeData is Parameter is softened to
Blocked(RecursiveFixpoint) because contextual information may be
missing. This is a narrow check, not recursive detection of every
parameter nested inside an arbitrary type.

relation_to_assignability projects Proven to Assignable, carries
dynamic and operational outcomes, maps legacy cycle/depth failures to
Blocked, and preserves actual/expected coordinates where possible.
A mismatch lacking operands becomes blocked rather than inventing
coordinates. Legacy Custom failures now project to blockage rather than
mismatch (section 2.1).
Assignability::is_uncertain includes Uncertain, Blocked, Cancelled and
BudgetExceeded, not every nonassignable result. Do not reduce this
model to a boolean test for semantic contradiction.

The binding and call authorities consuming this judgment preserve
actual knowledge, consistency and causal validity separately
(DOC-SEM-05).

## 8. Scoped definitive cache

The cross-invocation cache within checker control is distinct from
the recursive memo.

```rust
pub struct RelationAuthorityKey {
    pub store_id: TypeStoreId,
    pub variance_epoch: u64,
    pub hierarchy_token: u64,
    pub assumptions_token: u64,
}
pub struct DefinitiveRelationKey {
    pub authority: RelationAuthorityKey,
    pub sub: TypeId,
    pub sup: TypeId,
}
```

Each entry stores Proven evidence or a definitive Refuted failure,
a max_depth_used field, and generic extra data D. Default capacity is
4096 entries, clamped to at least one. HashMap lookup uses the full
key. VecDeque records insertion order; capacity eviction is FIFO,
not LRU. Replacing an existing key does not move its position.
Lookup counters count matching entries even if the subsequent depth
guard prevents semantic reuse.

check_subtype_bounded_with_cache:

1. Poll cancellation.
2. Form key from the caller-supplied authority and operands.
3. Look up entry; if its depth field fits the current depth cap,
   charge one shared step, replay extra by reference, and return the
   retained outcome. Failed charge returns BudgetExceeded without replay.
4. Otherwise reset relation pairs and run the recursive kernel.
5. Admit the final Proven or definitive mismatch, capture extra once,
   and insert the entry. All other final outcomes are not inserted.

Cache hits do not reset or charge relation pairs. The pair cap is an
expansion limit, not a minimum cost to accept a reused judgment.
The returned proof notes or failure are cloned; the cache entry
and generic extra need not implement Clone for the kernel to replay it.

### 8.1 Depth-accounting correction (REL-GAP-01)

Previously max_depth_used was populated from retained memo-entry count.
A depth-one comparison of sixteen distinct element pairs was measured
as depth 17. A decisive compound judgment could also discard blocked
branch entries, underestimating the depth reached. The initial
regression reproduces the width discrepancy.

The traversal now maintains its greatest entered depth independently
of the memo map. Every recursive entry after the cancellation poll
updates this field, including fast paths, memo hits and subsequently
discarded branches. A hit in the traversal memo checks its entry
depth without expanding a pair. A cold miss preserves existing
step/pair charging precedence before the depth check.

A scoped cache hit is allowed only when the recorded greatest entered
depth fits the active depth cap. Otherwise the wrapper recomputes under
the supplied control. This bounds actual traversal entries; it is not
the depth of a hypothetical fully expanded proof tree, nor a promise
that warm and cold executions charge the same steps or pairs.
All 35 relation-module unit tests, including three new depth witnesses,
and all 18 selected integration witnesses passed after the correction.
Strict private-item Rustdoc also passed. See the [hardening receipt](../qualification.md#rel-gap-01--measured-recursive-relation-depth)
for the pre-fix failure and subsequent integration qualification.

Likewise the final-outcome admission rule is not a guarantee that
no recursive blocked branch occurred. The earlier source comment
describing cycle-free results overstates the enforced condition.

## 9. Authority key construction and lifetime

[checker/context.rs](../../../../../telos-semantic/src/checker/context.rs)
constructs the key at its two cached subtype entry points.

| Field | Source | Qualification |
|---|---|---|
| store_id | TypeStore::id | Namespace, not complete snapshot identity |
| variance_epoch | TypeStore::variance_epoch | Changes in effective variance, not arbitrary mutation |
| hierarchy_token | Explicit TrackingTypeHierarchy generation | Non-reused process-local identity, not semantic digest |
| assumptions_token | Token of exactly matched effective constraint sequence; zero for bare path | Local contextual identity, not portable proof certificate |

The previous variance correction ensures declaration-binder interning
advances the epoch when effective variance changes. Historical reselection
can therefore invalidate cache reuse. Independent baseline forks have
different store identities. Clones can share a store identity; cache
lifetime must also respect the actual compatible arena and hierarchy.

The generic-aware path wraps TrackingTypeHierarchy in
InferenceTypeHierarchy. Its generic_upper_bounds reads exact canonical
Subtype lower-to-upper constraints and Equivalent constraints in both
directions, deduplicating candidates. The effective sequence includes
enabled positive branch assumptions.

### 9.1 Generation and exact assumption identity (REL-GAP-02)

The earlier key used the wrapper address and a constraint hash. The
hardening replaces address identity with a checked, monotonically issued
process-local generation. Each TrackingTypeHierarchy construction and
explicit clone receives a fresh generation. Its authority-changing
builders and the three live attachment methods renew the generation:

- with_observations / attach_observation_db: dependency read authority;
- with_authority / attach_conformance_semantics: trait proof authority;
- with_member_surfaces: behavioral surface authority;
- with_callable_signatures / attach_callable_signatures: signature authority.

Generation exhaustion fails rather than wrapping to a previously issued
coordinate. No global cache is created. CheckerControl still owns the
bounded cache, and its clones still share it. Child contexts from
with_resolver (including candidate probes) and run_flow_probe construct
fresh wrappers, so they cannot accidentally reuse a parent's or earlier
child's cache entries even if object addresses repeat. Old generations
remain subject to the ordinary bounded FIFO eviction policy.

The wrapper remembers at most one exact contextual constraint sequence.
The stored hash is a prefilter; a matching hash must also pass structural
slice equality before its token is reused. A changed sequence receives
a new nonzero token; returning to an older sequence after a switch also
receives a new token. Repeated equal sequences require no new retained
constraint allocation. The bare path reserves zero, distinct even from
the contextual empty sequence. Generation renewal clears the retained
sequence. This is deliberately conservative across context moves,
attachments and environment switches; no benchmark claim of unchanged
hit rate is made.

This identity covers the exact sequence consumed by generic_upper_bounds,
not every metadata field of the proof environment. The borrowed
hierarchy, declarations, surfaces and signature inputs must remain
immutable under their attachment contract; arbitrary interior-mutating
TypeHierarchy implementations are not authenticated by a generation.
Store identity and variance epoch remain separate key components.
No process-global or portable cache reuse is established.

Both new authority witnesses, all 57 selected context/relation unit tests
(one existing ignored benchmark), and 30 integration witnesses passed.
Strict private-item Rustdoc passed. See the [hardening receipt](../qualification.md#rel-gap-02--explicit-relation-cache-authority-generations).

The cache API accepts its authority from the caller. It does not verify
that the key's store/variance fields agree with the actual arguments,
or authenticate the hierarchy token. Direct insert accepts an already
classified value; the final-outcome admission policy is in the bounded
wrapper, not independently enforced by the map.

## 10. Exact dependency observation capture and replay (REL-GAP-03)

The earlier checker cache retained only dependency subjects, relying on the
enclosing first-capture map to supply fingerprints. This did not establish
that a cache entry owned the exact evidence of its relation invocation.
The revised checker cache payload is:

```rust
struct RelationDependencyEvidence {
    subjects: Box<[SemanticDependency]>,
    observations: Box<[SemanticObservation]>,
}
```

Both cached checker entry points use check_tracked_subtype. The enclosing
dependency set and observation map are moved out together; the tracking
hierarchy reads into empty invocation-local collections. On a definitive
miss the cache captures both collections, independent of previously
captured enclosing evidence. On any cold result the newly observed facts
are merged back. On an accepted hit the replay closure merges the entry's
subjects and exact observations by reference into the enclosing maps; it
does not run a new semantic lookup or acquire a new fingerprint.
The ordinary kernel still owns cancellation, step charging, depth admission
and definitive classification.

| Evidence state | Merge/replay action |
|---|---|
| New subject with captured fingerprint | Preserve both |
| Repeated key with identical fingerprint | Retain one exact observation |
| Subject without captured fingerprint | Preserve the subject, do not manufacture evidence |
| Prior key with a different fingerprint | Reject the entire incoming observation batch; retain enclosing first capture |

The merge checks the whole incoming normalized batch before insertion.
A mismatch records the first conflict (query key, first fingerprint,
conflicting fingerprint), removes the rejected relation cache entry from
both its index and FIFO order, and returns Blocked(SuppressedDependency)
unless the relation already returned an operational terminal. The shared
conflict sidecar blocks further cached relations in that attempt, except
that cancellation remains a distinct terminal. No fresh observation is
substituted for a stale one.

with_resolver shares the dependency/observation maps and the conflict
sidecar. run_flow_probe constructs an isolated collector and fresh
generation, so its ordinary dependencies are still discarded; a
detected conflict propagates to the parent, whose flow may consume the
probe result. Generation renewal on observation attachment changes does
not erase historical observations. If a later scoped relation reads
a different exact fingerprint for the same key, merge fails closed
rather than allowing the earlier map to suppress that read.

### 10.1 Candidate finalization and provider authority

The first-capture map cannot encode conflicting repeated reads. Finalization
therefore converts a conflict-bearing candidate to Blocked (retaining
Cancelled/BudgetExceeded when applicable) and prevents established return
contract validation. Partial or internal-failure recovery is not an
escape hatch for that authority failure. Both ordinary and attribute
argument query providers already reject Blocked body analyses.

The body observation snapshot now follows finalization. Final return-contract
validation can consume hierarchy products and other semantic facts; these
reads must be captured, not left to an ensure-current lookup after checking.
finalize_with_observations retains the shared observation handle, finalizes,
and returns its snapshot. Finalization also observes the deferred
trait-surface collector after its checking reads.

The normal live provider borrows its observation database immutably for the
checking attempt. This, the explicit generation identity, exact scoped
capture and conflict checks establish the selected cache replay contract.
The final publication recorder still validates captured fingerprints against
current database authority. Replaying exact observations is not independent
proof that they remain current after the checker returns.

### 10.2 Scope of the correction

This change authenticates the evidence actually recorded by the two cached
subtype entry points. Missing fingerprints remain distinct from negative
facts, and the existing provider-specific lazy-root disposition remains
in force. This does not make every TypeHierarchy or nested proof-engine
read observable. In particular trait_authority exposes borrowed proof tables
and nested existential proof search still needs explicit control/read
coverage investigation. Non-relation first-capture helpers continue their
existing policy; a complete provider read-site and attachment audit is
separate. The generic cache API continues to rely on its caller's authority.
No performance claim is made for the revised capture/merge policy.

The four added witnesses and the main 109-test unit/integration selection
passed. Strict Rustdoc passed. An additional attribute-phase selection
passed two witnesses and failed one import-coverage witness; its relation
to this tranche is unresolved. See the [hardening receipt](../qualification.md#rel-gap-03--exact-scoped-relation-dependency-evidence)
for the exact inventory and open failure. At that checkpoint the
budget/control sidecars were still sampled before finalization. The
subsequent REL-GAP-04 slice below corrects that separate boundary.

## 11. Generic conformance proofs and nested resource control

[generic_evidence.rs](../../../../../telos-semantic/src/generic_evidence.rs)
prove_conformance_with_context normalizes a canonical SelfType into
the corresponding owner-relative key before lookup. It records
contextual goal reads and, only in context-independent proof sessions,
nested proposition edges before memo lookup. Lexical assumptions do
not enter the global proof graph through that path.

It checks cancellation, inspects Visiting/Completed, charges a step
on a miss, pushes the key, evaluates and removes the active stack entry.
Completed retains nonoperational outcomes in that proof context. A
Visiting hit blocks. Cancelled, BudgetExceeded and InternalFailure
are execution failures, not reusable proposition results; those entries
are removed. Candidate classification prioritizes encountered operational
failures over candidate success/coherence classification, since an
incomplete search cannot certify uniqueness. Cancellation is also
polled after evaluation. The context owns its own stack and memo,
distinct from the subtype memo.

### 11.1 Direct relation-to-proof bridge (REL-GAP-04)

Previously existential packing invoked the default-control generic
proof convenience wrapper. It now creates an explicit proof context
with no lexical evidence, the same borrowed semantic authority, the
caller's full current QueryBudget and a clone of its CancellationToken.
After proof evaluation, all counters and caps are copied back, including
on a nonproven or operational outcome. No allowance is granted at the
boundary. The proof root is entered one level deeper than the invoking
subtype coordinate. Further proof goals account for their active stack
depth; memo hits must respect that entry limit too.

A canonical subtype obligation reached from that context enters the
relation kernel through check_subtype_nested, which uses a fresh traversal
memo but does not reset the enclosing pair counter. The inherited
absolute depth is the proof root depth plus active proof stack length.
The proof context retains peak entered relation/proof depth and returns
it to the outer relation memo, so its definitive cache depth guard
includes these nested entries. This measures entered depth, not a
hypothetically expanded proof graph. Standalone proof sessions still reset the pair counter for each independent
subtype judgment. The projection continuation below separates this pair
ownership policy from absolute entered depth. Step accounting remains
cumulative within each supplied proof session.

The initial direct bridge mapped missing, ambiguous, incomplete and
coherence-conflicting proof results to a mismatch. REL-GAP-05 now keeps
ambiguous and conflicting proof search blocked with InferenceAmbiguous,
and incomplete evidence blocked with InferenceBlocked. An unavailable
trait authority or target surface also blocks. Missing still refutes the
packing judgment, and a known nondispatchable surface is rejected. In an
upcast a completed supertrait closure can establish absence, but a failed
closure traversal cannot. Unknown/blocked/dynamic and operational
terminals retain their distinctions.

The checker lexical-pack fallback and coercion evidence reproof also
carry the shared checker budget and cancellation into their explicit
proof contexts and return the updated budget. A fallback cannot turn
an existing cancellation, exhaustion or internal failure into success.
Operational proof failures in reproof do not produce a coercion record.
This is not a redesign of existential evidence admission for all other
nonproven results.

### 11.2 Finalization control boundary

finalize_with_observations now produces ObservedCallableAnalysis directly.
It retains the observation, owner-demand and budget handles, completes
callable finalization, and only then samples their state. The internal
finalization path returns the operational terminal sidecar together with
the analysis, including terminal outcomes from return-contract relation
checks. Final status promotion occurs again after return validation and
proof freezing. An operational terminal blocks established return
contract validation; cancellation is polled before final publication.
Existing conflict-bearing attempts remain nonpublishable.

The normal body and attribute argument providers use this single
completion boundary rather than separately sampling a pre-finalization
budget and terminal. The first retained BudgetReport survives in the
sidecar under the existing precedence policy.

### 11.3 Projection-to-proof control (REL-GAP-04 continuation)

[types/projection.rs](../../../../../telos-semantic/src/types/projection.rs)
contains three derived-rule guard paths: exact normalization, lexical
normalization and the exact fallback in generic mode. Previously each
constructed a default proof context and treated all unsuccessful obligations
as a failed guard. They now use prove_projection_constraints. The helper
inherits the active normalization budget and cancellation token, evaluates
the guard sequence and copies back the full resource state before returning.
All three typed obligation forms (conformance, equivalence and subtype)
transport Cancelled, BudgetExceeded and InternalFailure directly. Other
nonproven guard results retain the existing candidate policy. No broader
negative-proof classification change is claimed.

The depth coordinates and pair ownership are independent. A root
normalization or proof session starts at zero. Each recursive normalization
entry uses the inherited base plus its current normalization depth; entering
a projection guard inherits the next coordinate. A proof goal or obligation
uses its base plus active proof stack length. The two explicit proof-to-
normalization sites in generic_evidence.rs carry that coordinate back into
normalization and return the measured peak to the proof context. The outer
relation receives that peak when its direct proof bridge returns. Depth
checks occur before work admission, including lexical/identity shortcuts
and proof memo hits. Cancellation is checked at the normalization and
obligation entry. An inherited relation-pair allowance is preserved through
these bridges; a standalone proof's independent subtype judgments reset
their per-relation pair count as before. This is entered-depth accounting,
not the height of an expanded proof tree or a global call-stack bound.

Both new witnesses and all 204 selected unit/integration executions passed;
strict private-item Rustdoc passed. A separate recheck of the previously
failing attribute-phase witness again returned Incomplete coverage.
See the [projection guard receipt](../qualification.md#rel-gap-04--projection-guard-resource-control).

### 11.4 Exact witness resolution control (REL-GAP-04 continuation)

[impls.rs](../../../../../telos-semantic/src/impls.rs) now separates
resolve_conformance_evidence_with_surfaces (independent root convenience)
from resolve_conformance_evidence_with_control (nested resolution).
The controlled entry polls cancellation, checks absolute depth, records
peak depth, charges one step and returns the underlying resolution. Its
recursive supertrait witness lookup uses the same budget and the next
absolute depth. An operational failure in an examined supertrait candidate
is returned immediately, rather than being hidden by a successful sibling.
All three proof-engine callers and all three projection-engine callers
use the controlled entry. The lexical projection fallback also preserves
Cancelled, BudgetExceeded and InternalFailure instead of treating them
as symbolic absence of evidence.

Associated bindings, trait-header constraints and instantiated requirement
signatures normalize using the caller budget at the next depth coordinate.
Each normalization returns its measured peak. Deferred inherent witness
owner specialization receives the caller budget and cancellation, copying
back the updated budget; deferred applicability checks preserve inherited
relation-pair ownership and absolute subtype entry depth. Independent
applicability and inferred-default signature wrappers keep their root
control contracts. The returned exact evidence and witness selection
semantics are otherwise unchanged.

### 11.5 Controlled classifier evaluation (REL-GAP-04 continuation)

[types/fits.rs](../../../../../telos-semantic/src/types/fits.rs) keeps the
three-way membership result Fit (Yes, No, Unknown) distinct from execution
failure. Its controlled evaluator returns Result<Fit, FitStop>, where
FitStop preserves cancellation, the exact budget report or internal failure.
The exact trait-header and impl-binder fit checks and the inherent domain
constraint evaluator now consume this result. They cannot publish an
Unknown or NotDeclared resolution for an interrupted fit.

Each classified argument consumes one step at its inherited entry depth.
Union/intersection value classifier traversal admits each visited member
at the next depth; nested value-domain relations use check_subtype_nested
and share the active budget. An independent fit may reset the pair count
for an independent subtype judgment, but an inherited relation traversal
retains pair ownership. Dependent telescope bindings use the preceding
substitution and one cumulative budget. Encountered operational stops
terminate a compound fit immediately; otherwise union is existential,
intersection is conjunctive and Unknown remains residual. The pre-existing
relation mismatch classifier is reused so nondefinitive refutations do not
become a definitive classifier mismatch. Section 11.7 records the
subsequent negative-authority correction.

The legacy argument_fits and value_bindings_fit convenience APIs still
return Fit for formation consumers. They create an independent bounded
scope and conservatively project operational failure to Unknown. This
maintains their residual obligation interface, but does not give those
callers typed operational reporting. The revised independent fit scope
charges classifier traversal and uses one budget across the telescope.

The controlled classifier tranche compiled in debug mode; 88 selected unit
executions and 133 integration executions passed; strict private-item
Rustdoc passed. Two added const-data
integration witnesses failed at a stable-project-identity guard before their
witness assertions. See the [qualification receipt](../qualification.md#rel-gap-04--controlled-classifier-evaluation)
for the exact scope and outstanding failures.

### 11.6 Remaining control and observation boundaries

The direct bridge, projection guard, exact witness, controlled classifier
and finalization corrections are not a universal semantic-engine resource
bound. Static value classifier synthesis in TypeStore, dependent substitution,
structural reflection, supertrait closure enumeration, other proof convenience
callers and independent signature consumers still require audit. In
particular ordinary trait reference formation, checker call fitting and
annotation formation still use the compatibility fit API. The checker
relation observation contract does not authenticate every read of borrowed
proof tables. No performance qualification is claimed.

The preceding direct-bridge tranche passed 147 selected executions and
strict private-item Rustdoc. Its receipt is preserved in the
[qualification ledger](../qualification.md#rel-gap-04--direct-relationproof-resource-control-and-finalization).
The exact-witness continuation passed all 206 selected executions and
strict Rustdoc; see its [receipt](../qualification.md#rel-gap-04--exact-witness-resource-control).

### 11.7 Definitive-negative authority (REL-GAP-05)

The negative authority contract is applied at the ordinary subtype root,
nested and cached return boundaries, and in the raw assignability,
generic conformance, witness compatibility, implementation applicability,
binding and field consistency, and checker diagnostic/result projections.
A generic subtype obligation whose operands cannot be normalized or
made canonical now returns a blocked judgment instead of a Custom
refutation. A diagnostic-bearing relation application may emit a mismatch
only for a definitive refutation. Return-contract validation cannot
certify refutation from a legacy unresolved failure.

Record key-domain membership normalizes before returning; only negative
membership can authorize optional-field absence or an Absent lookup.
The fixed-field merge and anonymous-tail key/value conjunctions now
use RelationReducer::All. A blocked earlier field no longer hides a
later definitive mismatch. Encountered operational stops still terminate
immediately, and closed-row/presence shape mismatches remain decisive.
The reducer retains raw legacy failures internally for explanation;
the outer subtype boundary normalizes them before publication.

The existential pack/upcast correction distinguishes unavailable or
incomplete authority from a completed negative lookup (section 11.1).
This is not an audit of all evidence sources used by every hierarchy or
proof provider. Boolean compatibility APIs still lose the distinction
between false and unresolved. Family restriction formation retains its
operation-specific Custom errors, which are not subtype proof authority.
The wider dispatch, static evaluation, inference, and rule-specific
reduction audit remains open; no full semantic-engine negative-proof
certification is claimed.

All five new witnesses and the 259 selected unit/integration executions
passed; strict private-item Rustdoc passed. The three previously open
integration witnesses were not rerun. See the [qualification receipt](../qualification.md#rel-gap-05--definitive-negative-authority).

### 11.8 Candidate uniqueness and route-order authority (REL-GAP-05)

[generic_evidence.rs](../../../../../telos-semantic/src/generic_evidence.rs)
now separates candidate collection from classify_conformance_candidates.
The final classifier is a selection judgment, not an existential Any:
one admitted candidate does not authorize unique evidence while an
examined competitor remains unresolved. Operational failures retain their
precedence (internal failure, cancellation, exhaustion). Two admitted
witnesses establish a coherence conflict; existing conflict/ambiguity
results are retained rather than discarded. Otherwise joined blockage,
dynamic obligation, incomplete evidence and unknown evidence precede
unique success. Only the existing Missing result excludes a candidate.
An inherited exact success also contributes its source impl identity to
conflict reporting. The equivalence proof engine's NotProven and Ambiguous
results map to blocked obligations, not Missing: its positive equality
search is not an inequality decision procedure.

This policy applies to collected exact/conditional and guarded candidates.
It does not replace declaration-time overlap checks, lexical assumption
priority, immediate multiple-head conflict handling, or candidate-index
matching. A conflict payload from a prerequisite retains its existing
identity and is not a newly authenticated list of outer competing heads.
The original selection tranche stopped guard sequences at their first
unproved obligation. Section 11.9 records the later proof conjunction
correction; complete candidate discovery remains a separate audit. The change does not certify every existing Missing
producer as a closed-world absence proof.

[routes.rs](../../../../../telos-semantic/src/routes.rs) now projects only
classified definitive mismatch to SubOutcome::Refuted. Dynamic and
unresolved evidence project to Undecided. The public compatibility
subtype query also projects operational failure to Undecided, while the
internal order query retains a terminal error distinct from epistemic
uncertainty. The two directional slot-order conjunctions are reduced
independently: a later definitive mismatch can disprove a direction
that has an earlier unresolved slot. A separately proven disjoint slot
settles the product as disjoint. An encountered operational failure
(including blocked budget exhaustion) stops order construction, rather
than being discharged by later comparisons. If either direction is
still undecided, the domain-order query returns an error instead of
inventing strict specificity. Rest slots retain their existing policy.
This is not a redesign of route application coverage or per-query budget
ownership.

All four new witnesses and 277 selected unit/integration executions
passed, together with strict private-item Rustdoc. The three previously
open integration failures were separately reproduced. See the
[qualification receipt](../qualification.md#rel-gap-05--candidate-uniqueness-and-route-order-authority).

### 11.9 Inference projection and guard conjunctions (REL-GAP-05)

[checker/inference.rs](../../../../../telos-semantic/src/checker/inference.rs)
now normalizes subtype results before projecting to the solver's Boolean
relation interface. Only a definitive mismatch returns false. A dynamic
obligation maps to InferenceOutcome::Blocked(UnknownType(InferenceBlocked));
this solver requires static evidence and its existing result enum has no
dedicated dynamic outcome. The dynamic message is not retained in that
projection. Legacy blocked exhaustion maps to the typed budget outcome.
Other blockage and operational terminals retain their existing categories.
This is not a new residual-obligation scheduler: callers still terminate
the current solve on a blocked result rather than eliminate the candidate
as a definitive mismatch.

[generic_evidence.rs](../../../../../telos-semantic/src/generic_evidence.rs)
uses prove_constraint_conjunction for conditional-source constraints,
guarded-rule constraints, exact trait-header obligations, and the already
normalized derived trait-header obligations. Each evaluated conjunct uses
the existing proof context. Missing is decisive exclusion; operational
interruption stops immediately, including a legacy blocked budget report.
Other unresolved outcomes remain provisional until a later definitive
failure or the end of the conjunction. Complete success returns ordered
nested evidence; partial evidence is never published. The exact header
map is constructed only from the fully successful ordered sequence.
Header normalization ambiguity now blocks instead of manufacturing Missing.
The candidate classifier also preserves blocked exhaustion as a terminal.

The guard evaluator still relies on the existing Missing producers and
proof-index completeness assumptions. Separate impl guards and header
formation are staged: a failed impl guard does not force header formation,
and a header normalization failure still stops that stage. Section 11.10
records the subsequent derived projection candidate-selection correction.
Symbolic solver-local constraint reduction, static predicates and
complete negative-discovery authority remain separate investigations.

All three new witnesses passed. The expanded selection passed 136 unit
and 135 integration executions, with 40 integration failures sharing
a Universe native signature diagnostic. Strict private-item Rustdoc
passed. See the [qualification receipt](../qualification.md#rel-gap-05--inference-projection-and-guard-conjunctions).
Broader integration qualification remains blocked.

### 11.10 Derived associated-projection selection (REL-GAP-05)

[types/projection.rs](../../../../../telos-semantic/src/types/projection.rs)
no longer uses three independent first-success derived-rule loops. A goal
whose trait has a nonempty derived-rule bucket now enters the existing
conformance proof query. The same candidate collector, guard conjunction
and final uniqueness classifier select exact, conditional-source and
combined derived evidence. The projection consumes only the selected
binding, checks the witness against the subject and exact trait reference,
and normalizes that binding under the caller's original context. Two
admitted rule identities remain ambiguous even when their associated
values coincide. Missing preserves the mode's prior symbolic or unknown
result; blocked, incomplete, dynamic and operational results retain their
categories. Explicit conflict IDs are preserved; ambiguity without an
explicit conflict list is projected to InferenceAmbiguous blockage.

The proof query inherits budget, cancellation, absolute depth and pair
ownership; counters and peak depth return before binding normalization.
Retained proof witnesses reuse the same binding extraction, with existing
proof-use recording. Source-plan, staged-binding and lexical equality
refinement paths retain precedence. A lexical conformance assumption is
not a concrete associated binding: with nominal tables available, its
canonical fallback uses the context-independent proof query when guarded
candidates exist, avoiding the assumption-only shortcut. Otherwise the
existing symbolic fallback remains. The exact-only lookup path (empty or
unavailable derived-rule bucket) is not changed in this tranche. Candidate
index completeness, authority for absent tables, recursive proof-context
reuse and cross-engine dependency observation remain separate audits.

The fresh debug selection passed 137 unit and 176 integration tests,
including all 40 cases previously blocked by the native signature
diagnostic. Strict private-item Rustdoc passed. Three older failures
reproduced separately. See the [qualification receipt](../qualification.md#rel-gap-05--associated-projection-candidate-authority).

### 11.11 Static proof predicate authority (REL-GAP-05 continuation)

The checked static proof predicate and const-native proper-type comparison
in [static_eval/machine.rs](../../../../../telos-semantic/src/static_eval/machine.rs)
share decide_static_subtype_outcome. This projection normalizes legacy
refutations before permitting a Boolean negative. Recursive and opaque
failures block; dynamic obligations, cancellation and measured exhaustion
retain their categories. Internal proof failure is preserved in the
existing Invalid outcome as a distinct ProofInternalFailure diagnostic
with its message and a separate fingerprint tag; this is not a new
static outcome variant.

A user-defined static conformance predicate may not interpret Missing
as false when its nominal discovery providers, hierarchy or target
trait surface are unavailable. Such a predicate blocks with
SuppressedDependency before either branch can execute. Compiler-derived
Product, OrderedProduct, UnorderedProduct and Sum predicates instead
require their structural provider tables for negative classification;
Behavioral and Protocol classify the canonical type directly. This
preserves the existing structural negative path without asserting
nominal index completeness. It is a conservative local admission gate,
not authentication of all Missing producers. With supplied nominal
providers, the prior negative path is retained; the optional derived-rule
source and all structural-discovery assumptions require further audit. Ambiguous and conflicting conformance evidence blocks
with InferenceAmbiguous; incomplete evidence blocks with
SuppressedDependency. The detailed candidate identifiers are not
retained at this static projection boundary.

Open goals already produce typed Proof residuals. The existing rigid
closed-type identity rule may still decide a negative equivalence
predicate; a nonrigid NotProven remains residual rather than false.
Ambiguous equivalence now blocks. The separate trusted-branch context
admission filter is not a Boolean source predicate: it retains only
admitted facts and does not select a source false branch.
The static-value membership classifier already rejects unresolved
refutations as negative membership; it is unchanged in this slice.

This implementation is scoped to the checked predicate and native
type-comparison consumers. Candidate discovery completeness, complete
derived-rule provider propagation and the exact-only projection
boundary remain separate enforcement work. The next discovery audit
must distinguish explicit exact-only scope from unavailable authority:
StaticEvaluator::with_conformance supplies the exact index, plans,
surfaces and declarations but not the derived-rule index. Workspace
session callers and ConformanceSemanticView already have the latter
available. Do not infer its emptiness from a missing evaluator input.
Likewise query_exact_observed and query_target_observed currently
return match vectors, silently skipping failed trait argument
substitutions. The inherited-conformance search also skips unavailable
supertrait closures. These are concrete discovery frontiers to examine
before certifying absence; source inspection alone does not establish
that every skipped case is a reachable defect. See the
[qualification receipt](../qualification.md#rel-gap-05--static-proof-predicate-authority)
for the current executable status.

### 11.12 Candidate discovery provider and instantiation authority (NEG-DISCOVERY)

The generic proof evaluator now distinguishes a present, empty
conformance or derived-rule index from an unavailable index. A nominal
query without all of its nominal and guarded-rule providers contributes
SuppressedDependency to candidate classification; neither zero matches
nor one apparent success can discharge that blockage. Direct lexical
assumptions and compiler-owned structural classification retain their
separate authority. A noncanonical subject with no admitted lexical
assumption remains underconstrained, not definitively absent.

The observed exact and target queries in
[impls.rs](../../../../../telos-semantic/src/impls.rs) return
ConformanceDiscovery (admitted head matches plus unresolved trait
applications). A failed fallible substitution or an unbound impl
parameter is no longer silently lost on the proof path. The inherited
search examines the relevance of unresolved subtrait applications using
the instantiated supertrait closure: an unavailable closure blocks,
and a reachable parent declaration may require further instantiation.
A successfully examined, unrelated subtrait remains excluded. Supertrait
edge instantiation and derived-rule head instantiation now use fallible
substitution rather than recovery substitution.

StaticEvaluator accepts an explicit derived-rule index and forwards it
to nested evaluators, checked proof contexts and projection modes.
Workspace session and checker callers provide the live index; an empty
index is not synthesized from omission. Direct compiler structural
classification still recognizes canonical tuple/pack/record forms
without nominal tables, but an unsupported nominal classification with
no structural provider cannot establish absence.

This is a scoped discovery correction. The directional head matcher
still exposes a Boolean mismatch result, and the compatibility
candidate-vector APIs used by raw exact resolution still project away
the unresolved inventory. Lexical implication/trait-header instantiation,
cancellation and metering inside discovery traversal, recursive
normalization of open request terms, and the completeness of indexed
provider construction require further investigation. Exact-only
projection selection must consume complete proof authority rather than
treating the legacy vector as certified absence. No full NEG-DISCOVERY
closure is claimed solely from this source change. See the
[qualification receipt](../qualification.md#rel-gap-05--candidate-discovery-authority)
for executable evidence.

### 11.13 Directional discovery exclusion certificates (NEG-DISCOVERY continuation)

The indexed exact and target discovery paths distinguish an admitted
structural match, a certified exclusion, and an unresolved candidate.
Successful matching remains with the existing structural matcher; the
discovery mode treats already captured request terms as rigid even
when their parameter owners coincide with the source impl. Failed
matches do not publish bindings. The overlap and ordinary inherent
domain compatibility modes retain their existing behavior.

A failed structural match is not sufficient evidence for exclusion.
The independent contradiction worklist examines the required target
and trait argument equations jointly, preserving repeated binder
identity. A contradiction in a later equation can exclude a candidate
even when an earlier equation remains undecided. The supported
certificates include distinct nominal identities, fixed nominal
constructor applications, exact variant identities, supported scalar
value disagreement, and fixed tuple/pack/record shapes. Other
comparisons, including unnormalized projections, unsupported
constructors and open request-side parameters, do not establish
disagreement merely because their canonical IDs differ.

The worklist is not a general normalization or equality solver.
It does not grant positive matching authority, and it neither
evaluates a generic classifier using an incomplete hierarchy nor
certifies arbitrary nonmatching representations. Inherited and
guarded-rule trait application comparison uses the same rigid
disagreement criterion before excluding unequal instantiated
applications. These paths preserve unresolved arguments instead of
assuming canonical inequality is definitive.

The current implementation still uses a compatibility matcher for
positive matching, and its classifier shortcut can fail before the
controlled fit query has access to the full hierarchy. In that case
discovery must remain unresolved unless another rigid contradiction
exists. Full positive normalization, exhaustive negative certificates,
controlled discovery traversal, raw resolver and DB discovery-frontier
integration remain separate enforcement work. See the
[qualification receipt](../qualification.md#rel-gap-05--directional-discovery-authority).

### 11.14 Raw exact witness candidate authority (NEG-DISCOVERY continuation)

Raw exact resolution now consumes the observed exact and target
discovery results rather than compatibility vectors. The existing
direct-head precedence remains: inherited resolution is a fallback
only when the direct bucket contains neither an admitted match nor
an unresolved candidate. A single admitted direct head is instantiated
without redoing selection; unresolved direct competitors participate
in final candidate classification.

Inherited discovery retains incomplete instantiation, unavailable
supertrait closure, and undecided parent argument comparison.
A rigidly unrelated candidate does not contaminate the result.
A unique inherited witness is admitted only after every competitor
is excluded. The raw reducer retains operational failures, conflict,
joined blockage, dynamic boundaries, incomplete/invalid sources,
and unknown results before permitting unique success or absence.
A definitive conflict among admitted source heads remains distinct
from an unresolved competitor.

The raw trait-header prerequisite presence check now distinguishes
an empty exact match set with unresolved discovery from a completed
empty search. It still checks source presence, not completed generic
proof authority. Raw evidence formation does not discharge all
conditional guards or certify all trait-header contracts. It has
no guarded-rule provider and must not be confused with the completed
generic proof result. PROJ-EXACT and PROOF-SESSION remain necessary
to reconcile this distinction across normalization and proof contexts.

See the [qualification receipt](../qualification.md#rel-gap-05--raw-exact-witness-discovery-authority).

### 11.15 Global database discovery-frontier authority (NEG-DISCOVERY continuation)

Context-independent generic conformance queries prepare a typed discovery
inventory before computing input identity or recording dependencies. The
inventory includes admitted exact candidates, unresolved exact applications,
and, when no exact candidate is admitted, the target-wide inherited
inventory. The fallback records inspected supertrait surfaces, including
surfaces inspected for candidates whose parent arguments are undecided.
Missing surfaces are represented as unavailable input, not fabricated
negative products.

Input identity includes the exact substitutions, unresolved applications,
partition membership fingerprints, inspected surface fingerprints, and
relevant witness-plan fingerprints. The partition fingerprint includes the
source impl parameter inventory, so a change in binding completeness is
observable even when the head identity is unchanged. Dependency capture
consumes that same prepared inventory and checks observed fingerprints.
The global root and nested proof publication paths observe the existing
ConformanceDiscovery roots for both populated and empty partitions. The
session refreshes these roots before settling generic conformance, enabling
third-module membership changes to invalidate negative results without
relying on a changed trait-owner or target-owner catalog. Inspected child
trait-surface changes can independently invalidate inherited results.

This is a conservative preflight frontier reconstructed from the current
semantic view, not a unified proof-session trace. Discovery and proof
execution still perform separate traversals; the preflight does not yet
charge the proof's resource allowance. Unavailable surfaces have no
synthetic dependency product. Full observation of nested normalization,
lexical implication and classifier reads remains separate work. The
existing artifact policy still excludes these session-local discovery
roots and open-world global proof products from portable publication.

See the [qualification receipt](../qualification.md#rel-gap-05--global-database-discovery-frontier).

### 11.16 Lexical implication authority (NEG-DISCOVERY continuation)

The contextual implication search distinguishes a proven match, a
rigidly distinct implication and an unresolved comparison. A direct
assumption or a materialized inherited/header implication that
establishes the requested proposition retains its original assumed
evidence identity. An open subject or trait argument disagreement is
not a proof of exclusion. An independent rigid disagreement can
exclude an implication even when another operand remains open. A
bare assumed parameter is not a fresh matching binder: without a proven
equality it does not supply evidence to a distinct closed nominal subject.
That excludes a directional implication, not future specialization.

An unavailable trait surface, failed supertrait closure, or mismatched
header arity is retained as blockage rather than an empty implication
set. The root assumed trait surface is recorded before lookup, and
the existing observed supertrait traversal records inspected surfaces.
Header constraints may concern subjects other than the assumed subject;
a direct subject disagreement alone is not a reason to skip the header.
Header equivalence considers both orientations and retains undecided
comparisons rather than interpreting them as absence.

Lexical implication is an existential search over established
assumptions, not nominal witness selection. A separate positive
implication can discharge the query; unresolved lexical possibilities
do not introduce synthetic concrete witness competitors. If the
independent structural or nominal proof search would otherwise return
Missing, an unresolved lexical path prevents that negative judgment.
Operational failures of the independent proof search retain their
existing outcome precedence.

The correction does not introduce evidence transport across rewritten
trait arguments. Trait-header materialization still uses the existing
Self/parameter substitution helper after arity checks; its recovery
paths and complete fallible formation remain to be reconciled.
The optional contextual read collector observes attempted surfaces
when enabled, but not every proof consumer yet transports that collector
through normalization or database publication. Lexical scans and
supertrait expansion still need bounded resource accounting.

See the [qualification receipt](../qualification.md#rel-gap-05--lexical-implication-authority).

### 11.17 Controlled candidate and implication traversal (NEG-DISCOVERY continuation)

Discovery callers can borrow the active query budget and cancellation
token through DiscoveryControl. The controlled exact and target-wide
searches return a completed inventory or an explicit operational stop,
never a truncated inventory. Every visited contribution, attempted
top-level directional equation and popped rigid-contradiction worklist
entry consumes one step. Ineligible contributions are not free to scan.
The compatibility APIs retain their unbounded behavior for existing
non-proof consumers.

The raw resolver, raw prerequisite presence check and generic proof
evaluator now use controlled candidate discovery. Instantiated
supertrait traversal distinguishes an unavailable implication graph
from operational interruption. It charges entered surfaces, edges,
and argument instantiations and observes the inherited absolute depth
limit. Lexical conformance and equality scans charge inspected
assumptions; header obligation inventories are charged before
materialization. Cancellation or budget exhaustion cannot be turned
into Missing, unresolved candidate exclusion, or an admitted partial
proof. The proof session discards operationally interrupted memo rows.

The accounting boundary is deliberately narrower than full recursive
formation. Candidate-vector collection, recursive positive head
matching, parameter collection and substitution internals remain
unmetered within each charged operation. Standalone rigid comparisons
outside the controlled directional candidate matcher and the global
database discovery preflight still use the compatibility control.
The latter must be reconciled with root and nested publication budgets
before the entire discovery pipeline can be called controlled.

See the [qualification receipt](../qualification.md#rel-gap-05--controlled-candidate-and-implication-traversal).

### 11.18 Controlled database discovery and publication (NEG-DISCOVERY continuation)

Global generic conformance refresh borrows the caller budget and
cancellation token before preparing its direct discovery frontier,
including before cache reuse. The controlled frontier scans exact and
inherited candidates, traverses instantiated supertraits, and charges
partition and inspected-surface fingerprint production. Partition
fingerprinting also charges each visited contribution; its identity
algorithm is unchanged. Input fingerprinting charges candidate
and guarded-rule entries. Dependency capture charges the partition,
surface, catalog, witness and guarded-rule observations it visits.

The same consumed budget is handed into proof execution, recovered
from the proof session, and borrowed again for suspension frontier
capture and nested memo publication. Nested publication checks its
graph traversal depth and charges its own discovery and observations
before admitting each completed proof product. An operational stop
prevents publication of the interrupted parent. Independently
completed child products are not rolled back merely because a later
parent publication stops. Stopped root refresh records Cancelled or
BudgetExceeded, retaining its prior dependency edges but not a
current Ready proof product.

This is bounded at the database traversal boundaries, not a fully
metered structural hashing or matching engine. Recursive type
fingerprints, vector collection, parameter and substitution internals,
and other standalone comparisons remain outstanding. Preflight and
proof execution still traverse separately and charge both executions;
unifying their observations and computation belongs to PROOF-SESSION.
The session-level discovery-root refresh outside this query remains a
separate accounting boundary.

See the [qualification receipt](../qualification.md#rel-gap-05--controlled-database-discovery-and-publication).

### 11.19 Controlled recursive positive matching (NEG-DISCOVERY continuation)

The internal positive head matcher, heterogeneous argument bridge,
binding occurs check, and impl-parameter collector now return
Result with DiscoveryStop as the operational error. Structural
conjunction and disjunction preserve short-circuit order while
propagating stopped children. Speculative projection matching may
fall back after a completed mismatch, but not after cancellation
or budget exhaustion. A stopped positive match cannot invoke the
negative-certificate worklist.

Exact and target-wide candidate queries borrow the enclosing
absolute type depth and peak-depth observation. Entering a matched
type coordinate, heterogeneous argument, occurs-check term or
parameter-collection coordinate charges the caller. Identical
composite matches still collect their impl-owned parameters, but
that traversal is no longer free. Overlap binding chains charge
each followed link when control is enabled. Compatibility wrappers
for existing coherence, inherent-domain and parameter-collection
clients retain their explicitly unbounded traversal policy.

This preserves the existing matching and parameter traversal
semantics; it does not introduce new type constructor support or
new classifier authority. The classifier compatibility shortcut
inside directional value binding still uses its own existing
allowance. Internal pack projection, behavioral surface collapse,
substitution, candidate-vector collection and standalone rigid
comparisons remain separate accounting boundaries.

See the [qualification receipt](../qualification.md#rel-gap-05--controlled-recursive-positive-matching).

### 11.20 Controlled directional classifier and candidate formation boundaries

Directional value capture borrows the existing discovery budget and
cancellation token for classifier evaluation, including nested relation
pair accounting and the absolute depth and peak-depth observation.
A classifier's operational stop propagates through DiscoveryStop
rather than becoming residual membership or a Boolean mismatch.
DiscoveryStop includes internal failure so nested relation failure
cannot authorize an ordinary match or negative certificate. The
existing hierarchy-free compatibility policy and residual-fit admission
are unchanged for completed classifier comparisons. Uncontrolled
formation clients retain the compatibility classifier entry point.

Candidate formation charges each captured binding, each argument
instantiation and each declared parameter inspected for binding
completeness. Exact discovery uses controlled recursive behavioral
surface collapse; target-wide discovery retains its existing
instantiation semantics. Formation errors remain unresolved candidates,
whereas operational stops propagate out of the entire inventory.
The instantiation boundary checks cancellation before and after the
existing substitution call; it does not yet meter recursive substitution
internals. The fallible substitution implementation delegates several
constructors and record rows to legacy infallible reconstruction,
so full control requires reconciling those traversals rather than
adding a second preflight walk.

Remaining control boundaries include recursive substitution, internal
pack projection and type application, standalone rigid comparisons,
candidate-vector collection, structural fingerprints and the
session-level discovery-root refresh.

See the [qualification receipt](../qualification.md#rel-gap-05--controlled-directional-classifier-and-candidate-formation).

### 11.21 Controlled canonical substitution traversal

Checked substitution and the compatibility reconstruction to which it
delegates now share the caller's discovery control across their actual
recursive type and record-row operations. The controlled entry exposes
formation errors separately from operational stops. A stopped child
cannot be recovered to the original type by an infallible compatibility
fallback. The existing semantic formation recovery policy of legacy
constructor paths is otherwise unchanged.

Controlled memo entries are scoped by absolute traversal depth and
checked/compatibility reconstruction policy. A same-depth hit charges
its entry and uses a completed local result; a deeper occurrence must
perform its own traversal. A stopped operation never publishes its
incomplete memo row. Compatibility callers retain depth-independent,
shared-policy memo lookup. Controlled traversal bypasses the cold
free-parameter summary shortcut, whose recursive computation does not
yet have explicit resource authority.

Candidate argument instantiation, instantiated supertrait arguments,
generic obligation and guarded-rule specialization, and classified
value telescope substitution use the controlled entry. Sequential
substitution composition has a controlled counterpart and preserves
simultaneous binding semantics. Record-row fields and remainders
and surface signature callbacks propagate operational stops.

This slice controls the existing canonical type/row traversal; it does
not establish complete checked formation semantics for legacy recovery
paths. Scoped lambda substitution still delegates to its compatibility
arena traversal. Internal pack projection, type application, row
splicing, canonical formation, free-dependency summary computation,
standalone rigid comparisons and structural fingerprinting remain
separate control boundaries. The cache key representation has changed;
performance qualification is outstanding.

See the [qualification receipt](../qualification.md#rel-gap-05--controlled-canonical-substitution-traversal).

### 11.22 Controlled scoped lambda substitution

The existing arena-level free-type specialization now propagates the
canonical substitution caller's DiscoveryControl through lambda bodies,
nested binders, scoped applications and projections, pack lanes and
remainders, record fields and surface signatures. Lambda metadata,
scoped nodes, static and projection argument lanes, surface entries
and the surface tail charge the caller. Each captured canonical type
and canonical record-row projection re-enters the controlled legacy
reconstruction path at the enclosing absolute depth, not a new query
allowance. The peak depth is shared across both representations.

Free-type replacement remains simultaneous. Bound de Bruijn coordinates,
binder modes, kinds and existing non-term argument treatment are
preserved. Completed scoped nodes may be interned while constructing a
lambda; operational interruption returns no completed enclosing
specialization. Independently interned children are not rolled back.
The public compatibility specialization API retains its unbounded
policy through the same traversal. Captured canonical substitution
retains its existing per-capture memo scope.

This does not control scoped beta reduction, partial application,
lambda interning's internal hashing, or the internal canonical
formation called by reconstruction. In particular non-term scoped
static arguments retain their existing representation and substitution
policy; the new scan does not introduce record-row specialization
where none was previously supported. Internal pack projection and
application, standalone comparisons and session-level discovery-root
refresh remain separate enforcement boundaries.

See the [qualification receipt](../qualification.md#rel-gap-05--controlled-scoped-lambda-substitution).

### 11.23 Controlled lane projection and pack composition

Checked positional, labeled and complete pack projection now share the
discovery control. Concrete Tuple/Pack lane filtering charges all
examined elements, including elements in the other lane. Retained
elements are charged again during kind and duplicate-label validation.
Symbolic complete-pack lane projection preserves the existing intrinsic
projection identity and does not confuse an operational interruption
with an unsupported concrete projection.

Pack concatenation charges recursive segment flattening at the
enclosing absolute depth, normalized segment visits, concrete element
collection and labeled duplicate checks. Rebuilding the resulting
closed lanes uses the same controlled constructors. Formation failures
and operational stops are represented separately by ControlledPackError;
only formation failures participate in speculative matching fallback
or legacy reconstruction recovery. Checked substitution and directional
head matching call the controlled kernels. Public compatibility APIs
retain their existing formation-error return type and unbounded policy.

This slice controls closed lane projection, closed lane validation and
pack concatenation, not every pack constructor or formation path.
Open-lane formation, proper rest-pack projection, Tuple/Pack/callable
assembly, application validation, scoped beta reduction, projection
normalization outside these consumers, and interning/hash operations
remain separate boundaries. Independently completed interned values
are not rolled back when a later lane or segment stops.

See the [qualification receipt](../qualification.md#rel-gap-05--controlled-lane-projection-and-pack-composition).

## 12. Invariants and outstanding enforcement gaps

| Contract | Current enforcement |
|---|---|
| REL-OUTCOME | Structured unresolved and operational results; inspect legacy failures |
| REL-DIRECTION | Ordered operands, not symmetric pair normalization |
| REL-CONTROL | New recursive work charged and cancellation polled |
| REL-MEMO | Active pairs block; only definitive completed traversal rows retained |
| REL-REDUCE | Quantified reducer preserves unresolved branches until decision |
| REL-KNOWLEDGE | Relation proof does not upgrade assumed value strength |
| REL-SCOPE | Scoped cache key includes store, variance, hierarchy, assumptions |
| REL-REPLAY | Exact captured observations and subjects replay; conflicting evidence blocks the attempt |
| REL-ADMISSION | Final definitive outcomes only in bounded cache wrapper |

The following limitations are deliberately not promoted to guarantees:

- REL-GAP-01: implementation corrected; peak entered depth replaces memo
  width, and traversal memo hits now respect the depth cap. See section
  8.1 and the authority-hardening receipt for qualification.
- REL-GAP-02: implementation corrected; explicit hierarchy generations
  and exact constraint-sequence tokens replace address and hash-only
  identity. See section 9.1 and the ledger for focused qualification.
  The generic cache API still relies on caller-supplied authority.
- REL-GAP-03: exact scoped relation capture, replay and conflict rejection
  implemented; finalization captures return-contract reads. See section 10
  and the qualification ledger. Complete provider read-site coverage,
  deferred evidence acquisition and nested proof-table observation remain
  separate investigations.
- REL-GAP-04: direct relation/proof, projection derived-guard, exact
  witness normalization, exact proof classifier fits and finalization
  control implemented. Independent formation callers and broader provider
  boundaries remain open (sections 11.3–11.6). Qualification is recorded
  in the ledger.
- REL-GAP-05: central definitive-negative classification, selected
  publication/record/existential corrections, collected-candidate uniqueness,
  route-order and inference projection, proof guard conjunctions, and
  derived associated-projection candidate selection and a scoped static
  predicate and scoped discovery corrections implemented (sections 11.7–11.23). Broader
  discovery, exact-only projection authority and independent consumer
  audit remain open; executable qualification is recorded in the ledger.

These are source-inspected qualifications, not a claim that all are
demonstrated language-level regressions. Changing these mechanisms
requires separate focused behavioral witnesses and coordination with
concurrent compiler optimization work.

## 13. Source ownership and qualification

| Implementation | Owner |
|---|---|
| [types/outcome.rs](../../../../../telos-semantic/src/types/outcome.rs) | Outcomes, budgets, cancellation |
| [types/relation.rs](../../../../../telos-semantic/src/types/relation.rs) | Hierarchy, kernel, reducer, memo, cache, projections |
| [checker/context.rs](../../../../../telos-semantic/src/checker/context.rs) | Control, contextual authority, tracked replay |
| [generic_evidence.rs](../../../../../telos-semantic/src/generic_evidence.rs) | Proposition-level proofs and memo |
| [types/store.rs](../../../../../telos-semantic/src/types/store.rs) | Store and variance authority |
| [checker/binding.rs](../../../../../telos-semantic/src/checker/binding.rs) | Contract consumption |
| [checker/flow/transfer.rs](../../../../../telos-semantic/src/checker/flow/transfer.rs) | Flow relation consumption |

Focused witnesses and exact execution receipts are recorded in the
[qualification ledger](../qualification.md). They qualify the exercised
contracts, not the outstanding enforcement gaps or every relation rule.

### Qualification receipt — 2026-12-15

The debug build succeeded, and the final selected regression result is
53/53 (35 library, 18 integration). The initial integration run failed
one generic-supertype fixture because its isolated nominal hierarchy
omitted Int-to-Object inheritance. The fixture was corrected, not the
relation kernel; the full integration selection was rerun successfully.
Strict private-item Rustdoc generation passed with broken intra-doc links
denied and no reported warnings. Exact names, executable receipts and
the initial failure are preserved in the
[qualification ledger](../qualification.md#doc-sem-06--relation-outcomes-and-authority-qualification).
The five enforcement gaps were explicitly unqualified at that checkpoint.
The subsequent REL-GAP-01 correction is recorded separately in the ledger.

## 14. Next mechanisms

The six initial mechanisms establish vocabulary and authority boundaries.
Follow-up work should separate structural relation rules, inference,
flow convergence, generic proof search, projection normalization,
portable fingerprints and executable proof/capability admission.
Before strengthening the cache guarantee, close the explicit REL-GAP
investigations with executable evidence rather than expanding a
documentation claim.
