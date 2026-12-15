# Semantic dependency observation and dependency indexing

Status: **current implementation, source-verified and focused-test-qualified**. Baseline `50f88bba8`
(`feat/stable-tuples-closure`), reviewed 2026-12-15, including the local
worktree. See qualification for executed witnesses and limits.

This document extends [semantic identity](../foundations/semantic-identity.md)
and [type-store interning](../foundations/type-store-interning.md).
It specifies the representation and lifecycle of dependency evidence in the
semantic database, not the complete query scheduling or red/green algorithm.

## 1. Architectural purpose

A semantic provider consumes other semantic products while computing its
own result. Reuse is correct only when the direct inputs and the authority
on which that result depended remain valid. Naming a dependency is
insufficient: the engine must also retain which product fingerprint was
observed, and establish that the observed evidence remains current.

This is particularly important for callable bodies. A callable can retain
its identity while its signature, a referenced declaration shell, a
superclass edge, or the set of admissible dispatch candidates changes.
The body source need not change for its previous analysis to lose authority.

A dependency graph is a graph of semantic query products, not a graph of
all syntactic references or of runtime calls. A failed lookup, rejected
candidate or absence of a public route can be just as important as a
successful reference.

## 2. Evidence vocabulary and ownership

The principal implementation is
[db/dependency.rs](../../../../../telos-semantic/src/db/dependency.rs).

```rust
pub struct SemanticObservation {
    pub dependency: QueryKey,
    pub observed_fingerprint: ProductFingerprint,
}

pub struct DependencyEdge {
    pub dependent: QueryKey,
    pub dependency: QueryKey,
    pub observed_fingerprint: ProductFingerprint,
}
```

| Representation | Meaning | Does not establish |
|---|---|---|
| QueryKey | Subject of a semantic computation | Existence, currentness or content |
| InputFingerprint | Relevant direct computation inputs | Identity of each consumed dependency product |
| ProductFingerprint | Relevant semantic product content | Current-revision validation by itself |
| SemanticDependency | Checker vocabulary naming a consumed semantic subject | Exact fingerprint of the read |
| SemanticObservation | Dependency key and captured fingerprint | Dependent owner or later currentness |
| DependencyEdge | Observation qualified by the dependent | Current authority until checked |
| DependencyRecorder | Owner-bound accumulation of edges | Existence or validity of its supplied observations |
| DependencyIndex | Forward evidence and reverse membership | Proof that every provider recorded all its reads |

Query keys and fingerprints are defined in
[db/key.rs](../../../../../telos-semantic/src/db/key.rs). Input and product
fingerprints have distinct types. Neither is an arena identity, and the
product fingerprint is not a revision counter. Fingerprint construction and
collision assumptions belong to the dedicated fingerprint architecture.

An observation is deliberately independent of the eventual dependent. A
provider or checker can transport it without changing the captured
fingerprint. Attaching a dependent constructs an edge; it does not perform
another semantic read.

## 3. Current evidence and typed-product acquisition

[SemanticDb](../../../../../telos-semantic/src/db/mod.rs) exposes several
different read boundaries.

| API | Contract |
|---|---|
| product | Typed product for a Ready local state, or immutable canonical entry; not itself a currentness check |
| ready_product_fingerprint | Recorded Ready fingerprint or canonical entry fingerprint; not a currentness check |
| last_known_good_product | Last successful typed product retained for explicit historical consumers |
| is_current | Local Ready, validated for current revision and not dirty; otherwise canonical query-root membership |
| dependency_fingerprint | Current local fingerprint or exact immutable dependency evidence |
| is_dependency_current | Whether dependency_fingerprint exists |
| observe_dependency | Capture a current dependency key/fingerprint pair |
| observe_product | Acquire typed product together with current dependency evidence |

Local query state takes precedence. If a local row exists but is not current,
dependency_fingerprint returns None; it does not fall back to an immutable
image for that key. If no local row exists, the immutable authority may
provide a reusable query entry or dependency-only evidence.

The distinction between a retained product and a current product is crucial.
An old Ready state may still contain a fingerprint and typed value, yet
cannot be observed as current until validated in the active revision. A
dirty_current entry revokes validation even when the underlying Ready state
has not been removed.

```text
                 dependency query key
                           |
                    local state exists?
                    /                 \\
                  yes                  no
                   |                    |
      Ready + validated revision    immutable image
        + not dirty_current         dependency evidence
              |                           |
      Some(fingerprint) or None     Some(fp) or None
```

observe_dependency returns ObservationError::Unavailable when there is no
current fingerprint. observe_product first acquires that evidence, then
requires a typed product, returning ProductUnavailable otherwise.

The second failure is intentional: fingerprint-only evidence is sufficient
for certain aggregate facts, but cannot be turned into a reusable typed
query product merely by being observable. This also applies to a Ready
state published without a typed product. Code requiring current typed
authority should use the combined acquisition API or establish equivalent
checks at the provider boundary.

## 4. Immutable leaves and dependency-only authority

Canonical images can carry dependency evidence that is not itself an
admitted reusable query root. For example a structural hierarchy edge may
be available as immutable evidence without a typed product entry.

The database distinguishes canonical_entry from
ImmutableSemanticQueryAuthority::dependency_fingerprint. This distinction
prevents a dependency-only leaf from gaining reusable query ownership.

When installing dependencies, the database classifies an edge as immutable
when there is no local state for its key and the immutable image supplies
its dependency fingerprint. The forward edge is retained, including the
observed fingerprint. No live reverse membership is installed for that
leaf. It can still be checked during reuse and persistence validation.

An immutable leaf is not an unrecorded read. Nor is a local Ready row
automatically immutable merely because the same key has image evidence.
The decision is tied to the current semantic authority. World binding and
arena compatibility are prerequisites established by the canonical image
mechanisms, not by DependencyIndex itself.

## 5. Observation recording and normalization

DependencyRecorder owns one dependent and accumulates edges in a Vec.
record and record_observation append the supplied fingerprint without
looking up current authority. SemanticDb::record_dependency is the checked
read helper: it first calls observe_dependency, then appends the observation.

finish_ordered returns the dependent and normalized edges; finish returns
the normalized edges alone. Normalization sorts the full derived ordering
(dependent, dependency, observed fingerprint) and removes exact duplicates.

| Captured reads for the same dependent | Normalized result |
|---|---|
| A@f1, A@f1 | A@f1 |
| B@f2, A@f1 | A@f1, B@f2 (schematic key order) |
| A@f1, A@f2 where f1 differs from f2 | Both retained |
| Dependent observing itself | Retained until validator rejects |

A conflict is not a deduplication opportunity. Last-write-wins would hide
the fact that a provider supplied incompatible observations of the same
authority. Sorting and deduplication preserve the evidence required by
the live validator.

The recorder and index accept supplied coordinates: neither independently
proves that a provider actually consumed all the values represented by its
edges. Provider instrumentation and read coverage are separate obligations.

## 6. Checker-local dependency tracking

The principal implementation owners are
[checker/context.rs](../../../../../telos-semantic/src/checker/context.rs),
[checker/analysis.rs](../../../../../telos-semantic/src/checker/analysis.rs)
and [db/query.rs](../../../../../telos-semantic/src/db/query.rs).

The checking context shares three distinct collections:

```rust
type SharedSemanticDependencies = Rc<RefCell<BTreeSet<SemanticDependency>>>;
type SharedSemanticObservations = Rc<RefCell<BTreeMap<QueryKey, ProductFingerprint>>>;
type SharedSemanticQueryDemands = Rc<RefCell<BTreeSet<QueryKey>>>;
```

The first is the semantic dependency vocabulary, the second a captured
fingerprint map, and the third a demand set for selected but unavailable
owner queries. They are not interchangeable.

semantic_dependency_query_key translates the checker vocabulary into exact
database query coordinates. record_observed_query_dependency attempts
fingerprint capture and also records the dependency subject.

The resolver and hierarchy wrappers share the collections with the owning
context. attach_observation_db attaches read authority to them. Tracking
without an observation database can still collect dependency subjects,
but cannot by itself supply database observations.

### 6.1 First-capture semantics

observe_semantic_dependency returns early when the observation map already
contains the key. Otherwise it obtains a fingerprint from the current
database, or the conformance view for ConformanceDispatch and
TraitDispatchBucket, with a database fallback for those two families.
If no fingerprint is available, the dependency subject can still be
recorded without an observation.

This is **first captured fingerprint per key**, not a multiset of all reads.
It deliberately does not overwrite an earlier observation. Unlike the
generic DependencyRecorder, this map cannot represent two conflicting
fingerprints for the same key. The distinction must remain explicit:
the shared read context and immutable conformance views supply the
intended stable read boundary; the checker map is not a general detector
of conflicting repeated reads. The live database validator checks the
observations actually supplied to it.

Trait-surface reads also have a dedicated collector. The context merges
their dependency names into the dependency snapshot and acquires their
fingerprints through observe_surface_reads when forming the observation
snapshot. Thus not every capture occurs through the same wrapper at the
same instant. No blanket guarantee of identical capture timing is made.

### 6.2 TrackingTypeResolver

The resolver records semantic dependencies as part of lookup, including
the owning facts consulted when lookup fails.

| Operation | Observed subject examples |
|---|---|
| Unqualified type name | LinkedName(current module, root) |
| Qualified name through a module alias | LinkedName and PublicExport of exact target member |
| Resolved nominal declaration | DeclarationShell |
| Trait use | TraitHeader, even when its use is rejected |
| Non-alias static definition | StaticDefinition |
| Imported capability | LinkedName and exact provider PublicExport |
| Public module route | Exact PublicExport, including missing route |
| Internal module route | ModuleBehaviorRoute unless authority is Unavailable |
| Static case lookup | StaticDomainCaseCatalog and selected StaticCaseSignature |
| Associated member lookup | AssociatedSurface and TypeMemberDeclaration |

These are selected examples, not an exhaustive inventory of every resolver
method. The helper named is_query_owned_module currently returns true for
every ModuleId; no module-path sentinel suppresses tracking. Particular
declaration/hierarchy helpers exclude aggregate Universe-root bootstrap
declarations, compiler proof predicates and synthetic module behavior/main
owners. An unavailable internal behavior surface suppresses that exact
route observation, independently of module identity. The Dynamic static
constant has no nominal declaration shell; tracking must not invent that
owner. These specific conditions should not be generalized into a claim
that all imported modules are dependency-free.

The underlying resolver still decides the semantic result. The wrapper
records the authority consulted; it does not turn an unresolved lookup
into a declaration or a proof.

### 6.3 TrackingTypeHierarchy

A hierarchy read depends on the actual edges traversed, rather than only
the endpoints of a subclass question.

superclass, inheritance_policy and supertype_template record the relevant
HierarchyEdge for query-owned declarations. is_subclass checks equality
first; otherwise it traverses direct superclass links, recording each
consulted edge and stopping when the requested ancestor is found, a parent
is absent, or a repeated node is encountered.

For example, testing whether C derives from A by traversing C -> B -> A
records the direct edges of C and B. A negative lookup that terminates at
a class with no superclass records that terminal read too. The same-type
shortcut requires no hierarchy traversal.

Structural behavioral surface projection also reads declaration surfaces
and relevant callable signatures. It is not enough to depend only on the
nominal superclass chain.

### 6.4 Local proof evidence versus global query subjects

An exact canonical conformance proposition may have a query identity.
A lexical assumption or contextual derived proof does not automatically
own that global key. record_exact_conformance_query_dependency excludes
assumed and derived results from bare global conformance observation,
while recording proof-condition evidence in its owning context as needed.

The checker also captures supplemental graph observations that do not
belong to the portable SemanticDependency vocabulary, notably
DerivedDispatchCandidates, ConformanceDiscovery and
ConformanceCandidateCatalog. This allows attempted contextual dispatch
to depend on discovery/selection inputs without falsely publishing a
contextual proof as a reusable global fact.

capture_semantic_dependencies isolates a scoped set of names and merges
it back into the enclosing dependency set. It does not establish a
separate revision or reset the shared observation map. Speculation,
relation-cache replay and proof-context lifetime are separate mechanisms.

The cached subtype entry points now use a separate exact relation scope
(REL-GAP-03): check_tracked_subtype moves out both enclosing collections
and captures the invocation's own subjects and observed fingerprints.
RelationDependencyEvidence retains both. A hit merges the exact cached
observations without acquiring new fingerprints; uncaptured subjects
stay uncaptured. Conflicting fingerprints reject the whole incoming
observation batch, retire the rejected cache entry and block the owning
candidate at finalization. Existing first-capture evidence is not
overwritten by the newer relation read. A change to the attached read
authority renews the cache generation, not the prior observations.
See [relation outcomes](../foundations/relation-outcomes.md#10-exact-dependency-observation-capture-and-replay-rel-gap-03).
This is not exhaustive coverage of non-relation read sites or nested proof
tables.

## 7. Negative evidence and absence products

A negative semantic fact is not the absence of current database authority.

| Situation | Evidence |
|---|---|
| Current LinkedNameFact::Absent | Authoritative absent-name fact |
| Current PublicExportFact::Absent | Authoritative absent public route |
| Current ModuleBehaviorRouteFact::Absent | No unambiguous route for that selector |
| EffectiveWitnessRouteFact absence | Exact witness-route result under its owner |
| Empty current candidate bucket | Evidence of the observed empty candidate set |
| No current fingerprint | Unavailable authority; not an absence fact |
| Blocked or stale producer | Not current evidence |

The relevant exact products are defined in
[db/product.rs](../../../../../telos-semantic/src/db/product.rs).
A route that is unavailable because no source behavior authority exists
must not be confused with a current absence product.

A provider looking for name N can depend on LinkedName(module, N) even
when no declaration was found. If a later edit introduces N, the exact
fact can transition from Absent to a present binding and its fingerprint
can change. An unrelated name edit need not invalidate the dependent
through that exact edge.

Similarly, a missing public selector is represented by an exact
PublicExport key. Invalidation need not depend on every route in the
module's interface. The provider's other dependencies can still require
recomputation; selector precision alone is not a global reuse guarantee.

### 7.1 Dispatch candidate absence and competition

A selected witness is insufficient evidence for dispatch. The selection
also depends on which competing candidates were available. A newly
introduced candidate can change an initially failed, unique or ambiguous
selection without modifying the old selected witness itself.

observe_trait_dispatch_candidates records the exact explicit candidate
bucket when the receiver has a target family, even if the bucket is
empty or the selection is ambiguous. The derived-candidate observation
covers the corresponding selector and side where the live conformance view
is attached. Contextual discovery and source candidate catalogs add
their respective dependency authority. Full dispatch and conformance
selection rules are outside this document.

## 8. From checker capture to query publication

The callable-body provider in db/query.rs transports the dependency names
and fingerprint snapshot collected by checker/body.rs.

The live body provider passes Some(&*db) in BodyAnalysisContext.
checker/body.rs attaches that immutable database borrow to the checking
context; ObservedCallableAnalysis returns the analysis, observation map,
pending owner demands, operational control and remaining budget.
finalize_with_observations completes callable finalization before sampling
the observation, owner-demand and resource-budget handles, and transports
the terminal sidecar returned by finalization. This includes return-contract
relation reads and the final deferred trait-surface acquisition. See
[relation outcomes](../foundations/relation-outcomes.md#112-finalization-control-boundary). A conflict detected during scoped
relation capture/replay forces nonpublishable Blocked analysis status
unless cancellation or budget exhaustion already applies. Normal
provider execution cannot mutably republish the borrowed database during
the checker call. ConformanceSemanticView supplies read authority for
dispatch/discovery from its separate view. This explains why the
first-capture map can be useful within that bounded attempt, rather than
establishing that any arbitrary sequence of reads can be collapsed.

The complete publication path also adds the callable definition and
declared-contract observations where present. Some owner trait-surface
prerequisites are added immediately after analysis, before lazy
materialization. Pending StaticConstant demands are not evidence:
for an otherwise publishable analysis status, the provider returns
UnavailableSemanticOwner so the driver can service the selected owner
and retry, instead of publishing that attempt's analysis. For a named dependency
with a captured fingerprint, the recorder retains that fingerprint.
Specific lazy dispatch and bucket refresh paths can materialize or
refresh the query root; they do not replace an already captured
fingerprint with the newly current one.

The observed body path distinguishes:
- A captured observation: record the exact fingerprint and let the
  validator compare it to current evidence.
- An uncaptured conformance dispatch, trait bucket or generic proof key
  with existing local state: block rather than silently substitute current
  evidence.
- Other uncaptured dependencies: ensure the semantic dependency is current
  through the relevant provider path, then use record_dependency.
- Supplemental discovery/derived candidates: refresh the root from the
  conformance view but retain the captured fingerprint; candidate catalog
  observations are copied directly.

This fallback is important to describe accurately. The source comment at
the publication loop emphasizes lazy unmaterialized roots; the explicit
existing-local-state block applies to the three conformance-related
families above. Other dependencies enter the ensure-current path.
Accordingly the provider contract is narrower than a universal
read-time-fingerprint guarantee:

| Read provenance | Publication treatment | Required authority |
|---|---|---|
| DB observation | Preserve recorded fingerprint | Current immutable borrow during read |
| Conformance-view observation | Materialize/refresh selected roots as needed, retain recorded fingerprint | View corresponds to consumed facts |
| Deferred surface collector | Capture on snapshot formation or owner prerequisite acquisition | Same attempt's surface authority |
| Uncaptured subject | Provider ensure-current, then observe | Provider-specific equivalence of consumed and materialized fact |
| Pending owner demand | Block and retry, not an observation | Selected owner must be current before successful attempt |
| Detached/replayed observation | Preserve captured fingerprint and validate candidate | Exact input/owner/representation and current frontier |

The new rejection witness establishes that conflicting or stale supplied
observations cannot replace an already published typed product or its
edges. It does not prove that all uncaptured subjects came from a
genuinely deferred read. That stronger end-to-end obligation is left
explicitly scoped to provider-specific review; no generalized eager
materialization or checker observation policy change is introduced here.

The attribute-argument provider has its own ensure-current and recording
path, including conformance-view fingerprints. Attribute publication can
represent some consumed inputs through its product input fingerprint rather
than retain all corresponding export-ineligible graph edges. These are
provider-specific policies, not exemptions that a new provider may assume
without establishing its own authority.

## 9. Live observation validation

The database has two equivalent-intent validator paths:

| Path | Representation |
|---|---|
| checked_observation_edges | General observations, deduplicated by QueryKey |
| checked_recorded_edges | Owner-bound normalized recorder edges |

Both first validate the publication target (not an immutable canonical
query root, and revision equals current database revision).

They then check the observation shape:
1. Reject a self-observation.
2. Reject conflicting fingerprints for one dependency.
3. Accept exact duplicates (normalization removes them).
4. Compare each remaining captured fingerprint against
   dependency_fingerprint in current authority.

A missing current fingerprint is a stale observation with current: None.
A different fingerprint is a stale observation with current: Some(actual).
Conflicts and self-reads are InvalidObservation, not merely stale evidence.

Both validators perform shape validation before currentness comparison.
The recorder fast path scans the sorted edges for adjacent repeated
dependency keys after exact duplicates have been removed; it then scans
the edges for stale evidence. The general path uses a BTreeMap.
The regression witness compares results for representative input shapes.
This is not a proof that arbitrary differently ordered invalid input
lists choose identical diagnostic text when multiple independent shape
errors exist.

```text
captured observations
          |
validate target and revision
          |
validate shape (self/conflict)
          |
compare all observed fingerprints
          |
     valid edges
          |
install product/state + index
```

Validation is mutation-free. Rejecting the candidate does not install its
new product or outgoing edges. This statement is about the validator and
observed publication API; the surrounding provider or scheduler may have
already performed work or subsequently record a blocked/failed outcome.

### 9.1 A stale-read example

Suppose B computes with A@f1. Later A publishes f2 in the same semantic
revision. B's candidate must not publish merely because A is currently
Ready. The observation remains A@f1; the database rejects the mismatch.
Re-running the read under f2 may produce a different B.

Manufacturing A@f2 at publication time would falsely authenticate a result
computed from f1. A currentness check and the observed fingerprint are
both required.

### 9.2 Publication authority boundaries

publish_observed_ready and publish_observed_product_ready validate
observations before installing state or a typed product.
publish_recorded_product_ready uses the owner-bound validator path.

publish_trusted_product_ready is for dependency closures already
authenticated by artifact/bootstrap authority. It normalizes supplied
edges, but does not run the live observation validator. The lower-level
publish_ready also accepts supplied edges without that check. Neither
should be treated as an interchangeable live-provider API.

The [query-publication mechanism](query-publication.md) owns the full state
lifecycle, typed-product invariants and operational outcome handling.

### 9.3 Blocked frontiers and detached acquisition

publish_observed_blocked validates the supplied observations, installs
their outgoing edges, removes the current typed product and publishes
Blocked. It preserves a wake-up frontier despite the absence of a
publishable result. It is distinct from simply discarding a computation.

The acquisition validator shares the general live observation check.
The inspected detached-body candidate path is test/performance-feature
gated and additionally checks input, source, owner, range, completion
and reconstructed product fingerprint before observed publication. It
is not a general guarantee of production checked-body persistence.

## 10. Forward and reverse indices

DependencyIndex owns:

```rust
forward: BTreeMap<QueryKey, Vec<DependencyEdge>>,
reverse: BTreeMap<QueryKey, BTreeSet<QueryKey>>,
```

The forward row is keyed by dependent and retains exact observed
fingerprints. The reverse row is keyed by dependency and retains the
set of live consumers, not fingerprints.

For edges B -> A@f1 and C -> B@f2:

```text
forward[B] = [B -> A@f1]
forward[C] = [C -> B@f2]
reverse[A] = {B}
reverse[B] = {C}
```

Immutable leaves remain in forward rows but are excluded from reverse
membership as described above. Reverse membership can be used to find
candidate consumers; deciding whether their evidence is stale requires
the forward observations and current authority.

### 10.1 Replacement and removal

replace_dependencies normalizes the supplied edges, then install_ordered
removes the old forward row, adjusts reverse memberships and installs
the new row. For rows ordered by dependency, old membership removal
uses binary search of the new dependency keys; otherwise it falls back
to removing old memberships and installing the new ones.

Retaining the same dependency with a different fingerprint replaces
forward evidence without necessarily changing reverse membership. The
immutable-leaf predicate can change reverse membership even if the
dependency remains in the forward row.

remove_dependencies detaches the dependent's outgoing memberships.
Empty reverse sets can remain allocated. purge_keys additionally drops
reverse rows for retired producers and empty rows. It does not rewrite
every surviving forward row that names a retired producer; database
retirement/invalidation owns the consumer lifecycle. A standalone
DependencyIndex is not the semantic invalidation scheduler.

### 10.2 Reverse closure

reverse_closure starts from the supplied seeds, visits reachable live
reverse edges through a worklist and deduplicates visited nodes in a
BTreeSet. The result includes the seeds themselves and has deterministic
set ordering. Cycles terminate through visited membership.

This is structural reachability, not a semantic assertion that every
reachable product changed. The database can use a narrower invalidation
policy when recomputing a root and comparing the resulting fingerprint.

## 11. Transactional index maintenance

The dependency index participates in the enclosing database transaction.
It has a non-nesting undo journal.

| Journal entry | Saved state |
|---|---|
| Forward row | Original optional edge vector, once per modified dependent |
| Reverse row | Whether the row originally existed |
| Reverse membership | Original membership of each modified dependent, once per pair |

set_membership is a no-op when the requested membership is already
present/absent. A change records the previous membership before applying
it. A high-fan-in producer need not have its entire reverse set cloned
when only one consumer changes.

rollback restores forward rows and reverse memberships, removing reverse
rows that did not originally exist. commit discards the journal.
purge_keys records removed row memberships so they too can be restored.
The distinction between an absent row and a present empty row is preserved
by rollback.

The reverse_journal_fan_in witness exercises fan-in up to 16384 and checks
one saved membership for a one-consumer edit. This demonstrates journal
scope, not a universal latency or memory bound for every graph operation.
Full workspace/database transaction semantics are outside this document.

## 12. Invalidation and same-revision currentness

Ordinary invalidate obtains a reverse closure and removes cached state,
products and outgoing dependencies for the affected mutable keys.
invalidate_roots removes only supplied mutable roots so dependent caches
can survive until the refreshed root's fingerprint is known. Retirement
also removes obsolete identity state, including the retired root's
last-known-good product, and purges index rows.

record_product_transition compares the previous fingerprint (including
a pending replacement where available) with the new optional fingerprint.
A difference records a product change and invokes
revoke_dependent_validation.

The revocation starts with direct consumers whose recorded edge no longer
matches the root's new fingerprint. It traverses live reverse descendants,
marking current ones dirty, stopping at the root, old-revision rows and
already-dirty rows. It does not evict all retained products. Currentness
is revoked before dependent recomputation, so downstream providers cannot
observe stale transitive evidence as current.

A later wake-up collector uses product-change roots and compares direct
forward observations against ready fingerprints to find consumers needing
work. This is scheduling evidence; ready_product_fingerprint alone is not
a substitute for the dependency_fingerprint currentness check.

An unchanged recomputed product fingerprint can avoid this product-change
revocation, but still needs the normal direct-input and current-revision
validation for reuse. Full red/green revalidation and early cutoff belong
to the incremental-query architecture.

## 13. Invariants and implementation map

These labels are documentation anchors, not new runtime assertions.

| Invariant | Contract |
|---|---|
| SEM-OBS-EXACT-READ | Retain captured fingerprint when transporting a read. |
| SEM-OBS-CURRENT | Local evidence requires current validation and absence of dirty revocation. |
| SEM-OBS-TYPED | Fingerprint-only evidence does not authorize typed-product consumption. |
| SEM-OBS-NEGATIVE | Explicit current absence is evidence; unavailable authority is not. |
| SEM-OBS-CONFLICT | Generic normalization preserves incompatible reads for rejection. |
| SEM-OBS-TRACKING | Checker names, captured fingerprints and demands have separate roles. |
| SEM-OBS-FRONTIER | Candidate absence and competition require appropriate consulted roots. |
| SEM-OBS-VALIDATE | Validate target, shape and exact current fingerprints before live installation. |
| SEM-OBS-IMMUTABLE | Immutable leaves retain forward observations without live reverse edges. |
| SEM-OBS-INDEX | Forward evidence and reverse membership serve distinct purposes. |
| SEM-OBS-UNDO | Restore original rows and memberships on rollback. |
| SEM-OBS-REVOKE | Changed evidence revokes transitive currentness before reuse. |

| Source | Principal symbols |
|---|---|
| [dependency.rs](../../../../../telos-semantic/src/db/dependency.rs) | SemanticObservation, DependencyRecorder, normalize, DependencyIndex |
| [db/mod.rs](../../../../../telos-semantic/src/db/mod.rs) | dependency_fingerprint, observe_product, checked_observation_edges, checked_recorded_edges, revoke_dependent_validation |
| [db/key.rs](../../../../../telos-semantic/src/db/key.rs) | QueryKey, InputFingerprint, ProductFingerprint |
| [db/product.rs](../../../../../telos-semantic/src/db/product.rs) | exact presence/absence facts |
| [checker/analysis.rs](../../../../../telos-semantic/src/checker/analysis.rs) | SemanticDependency |
| [checker/context.rs](../../../../../telos-semantic/src/checker/context.rs) | tracking wrappers, observation capture, candidate discovery |
| [checker/body.rs](../../../../../telos-semantic/src/checker/body.rs) | dependency and observation snapshot transport |
| [db/query.rs](../../../../../telos-semantic/src/db/query.rs) | key translation, provider recording and observed publication |
| [canonical_image.rs](../../../../../telos-semantic/src/canonical_image.rs) | immutable dependency authority |
| [session.rs](../../../../../telos-semantic/src/session.rs) | scheduling and workspace orchestration |

## 14. Verification witnesses and qualification

| Source | Existing test |
|---|---|
| db/dependency.rs | reverse_journal_fan_in |
| db/dependency.rs | journal_restores_empty_absent_and_republished_rows |
| db/dependency.rs | immutable_leaf_evidence_survives_without_reverse_membership (new) |
| db/mod.rs | recorded_publication_preserves_validation_and_error_precedence |
| db/mod.rs | observed_publication_rejection_preserves_retained_state_and_edges (new) |
| db/mod.rs | typed_absence_is_not_missing_or_fingerprint_only_authority (new) |
| db/mod.rs | observed_blocked_state_retains_wakeup_dependencies |
| db/mod.rs | rollback_restores_query_products_dependencies_indexes_revision_and_scheduler |
| db/mod.rs | same_revision_changes_revoke_transitive_validation_without_eviction |
| db/mod.rs | detached_observation_validation_distinguishes_current_stale_and_unavailable_authority |
| [db_base](../../../../../telos-semantic/tests/semantic/incremental/db_base.rs) | reverse_invalidation_reaches_full_dependency_closure_deterministically |
| [db_incremental](../../../../../telos-semantic/tests/semantic/incremental/db_incremental.rs) | record_dependency_rejects_ready_but_unvalidated_dependency |
| [checker_dependencies](../../../../../telos-semantic/tests/semantic/incremental/checker_dependencies.rs) | unresolved_type_lookup_records_negative_linked_interface_dependency |
| Same | canonical_universe_reads_track_canonical_query_dependencies |
| Same | declaration_metadata_read_records_declaration_shell_dependency |
| [module_functions](../../../../../telos-semantic/tests/semantic/incremental/module_functions.rs) | f1_external_missing_route_records_exact_public_export_and_transition_missing_to_present |
| [combined_conformance](../../../../../telos-semantic/tests/semantic/incremental/combined_conformance.rs) | negative_witness_route_becoming_present_replans_exact_conformance_head |
| Same | ordinary_trait_dispatch_observes_negative_and_competing_candidate_buckets |

### Initial qualification receipt — 2026-12-15

All fifteen listed witnesses passed using existing debug executables:
seven library tests from `telos_semantic-e71e97d55eec2a77` and eight
integration tests from `semantic-4d370bac0a56ce40`, both invoked with
`RUST_MIN_STACK=33554432` and one test thread. The focused execution
completed in 30.93 seconds according to the remote process receipt.
No failed or missing selected tests were reported.

The database source changes are documentation-only relative to HEAD.
The two checker files were already modified by other work; comparison
against their immediate pre-edit text, excluding comments, confirmed
that this tranche preserves that implementation. All Markdown links,
whitespace checks and the targeted `git diff --check` passed.

These existing executables predate the documentation changes and may
predate other worktree changes. They are not a fresh-build receipt.
Available disk space fell to approximately 828 MiB during qualification.
No fresh Cargo build, release build or Rustdoc generation was attempted.

These are targeted witnesses, not exhaustive validation of every provider
or dependency family. The following commands were proposed at that initial checkpoint; the
subsequent fresh-build qualification passed (see ledger):

```sh
cargo test -p telos-semantic --lib db::dependency::tests
cargo test -p telos-semantic --lib db::transaction_tests
cargo test -p telos-semantic --test semantic checker_dependencies
RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links" cargo doc -p telos-semantic --no-deps --document-private-items
```

### Final focused qualification — 2026-12-15

The combined reconciliation of DOC-SEM-01 through DOC-SEM-03 passed all
54 freshly compiled debug witnesses (31 library, 23 integration), and
private-item Rustdoc generation with broken intra-doc links denied. See the
[qualification ledger](../qualification.md) for exact witness names, build
receipts and remaining scope limitations. The initial receipts above are
historical, not the current qualification status.

## 15. Limits and follow-up

This document does not certify complete dependency coverage of all providers.
In particular, the first-capture checker map, deferred surface capture,
uncaptured-dependency fallback and provider-specific fingerprint policies
need to be considered in any stronger end-to-end exact-read proof.
The index does not independently establish currentness or the validity of
arbitrary supplied edge rows.

The reconciliation adds direct witnesses for immutable forward-only leaf
evidence and rollback, typed absence versus fingerprint-only or missing
authority, and rejected publication preserving retained state and edges.
See the [tranche qualification ledger](../qualification.md) for current
execution status. The initial fifteen-test receipt predates these additions.

Next mechanisms: query authority and publication, fingerprint formation,
negative dependency materialization, red/green reuse, blocked-frontier
scheduling, transaction boundaries and portable dependency evidence.
Those mechanisms should build on these contracts rather than treat
dependency names, fingerprints and validated products as synonyms.
