# Query authority and semantic product publication

Status: **current implementation, source-verified and focused-test-qualified**. Baseline `50f88bba8`
(`feat/stable-tuples-closure`), including the local worktree, reviewed
2026-12-15. See section 14 for qualification.

This mechanism extends [semantic identity](../foundations/semantic-identity.md),
[type-store interning](../foundations/type-store-interning.md) and
[dependency observation](dependency-observation.md). It describes when a
semantic query result becomes available to consumers, how that authority
changes, and what survives a failed or superseded attempt. Language semantics
and individual provider formation rules remain independently owned.

## 1. The publication boundary

A query result is not authoritative merely because a provider has computed
a value. The provider must establish its subject, input fingerprint, product
fingerprint, and dependency evidence under the receiving semantic authority.
Publication installs a database row and, where applicable, its typed product.
Reuse can subsequently advance validation without executing the provider again.

| Concern | Owning mechanism |
|---|---|
| Query coordinate | QueryKey and native/portable owner identity |
| Direct computation inputs | InputFingerprint |
| Dependency-visible result content | ProductFingerprint |
| Consumed product authority | SemanticObservation / DependencyEdge |
| Local lifecycle | QueryState |
| Provider return/control flow | QueryOutcome<T> |
| Typed payload | SemanticProduct |
| Current workspace read authority | SemanticDb::is_current / observe_product |
| Immutable product ownership | CanonicalSemanticQueryImage / external catalogue |
| Commit or rollback | Workspace candidate update and database journal |

These concerns overlap but are not interchangeable. The existence of a row,
the presence of a typed product, currentness, semantic completeness,
persistence eligibility and executable admission are different predicates.

## 2. Local database representation

[db/mod.rs](../../../../../telos-semantic/src/db/mod.rs) owns the mutable
database. The query state and typed payload are separately indexed by QueryKey.

| Region | Role |
|---|---|
| query_states | Local state, including fingerprints and revisions |
| products | Arc<SemanticProduct> for a materialized local typed result |
| last_known_good | Most recently installed successful typed publication retained for fallback |
| callable_body_sources | Exact source slice authenticated by the ordinary source-backed body provider |
| query_keys_by_module | Module-owned local key membership |
| index | Forward observations and live reverse memberships |
| dirty_current | Current-revision validation revocations, not a computation queue |
| pending_replacements | Prior fingerprint held across temporary removal/recomputation |
| product_changes | Actual optional-fingerprint transitions |
| revision_recomputed / revision_revalidated | Publication and validation event sets |
| scheduler | Explicit work queue |
| canonical | Optional immutable Universe or external catalogue authority |
| incremental | Optional persisted evidence-graph evaluation state |

These maps are not all independent public authorities. The state gates
ordinary typed reads; the typed product map is not exposed as a second
unconditional result store. The owner index is maintained as local keys are
created or retired. Canonical entries are not materialized as local state
or scheduler work merely because a consumer queries them.

### 2.1 State value versus typed payload

[db/state.rs](../../../../../telos-semantic/src/db/state.rs) defines QueryValue
as Arc<[u8]>. The current SemanticProduct::to_query_value implementation
returns a short byte tag identifying the product family, for example
`b"callable-body"`. It does not serialize the typed value or its semantic
content fingerprint. Raw publication and some aggregate roots can supply
other byte values without a typed payload.

[db/product.rs](../../../../../telos-semantic/src/db/product.rs) defines the
typed sum and its as_* projections. Each variant wraps an Arc to an
appropriate semantic representation. The outer Arc<SemanticProduct> also
permits sharing the same published payload with retained consumers and
last_known_good.

The key and variant are distinct Rust values. Generic live publication does
not perform exhaustive key/variant/owner validation or recompute the supplied
input and product fingerprints. Typed providers establish these contracts;
canonical freeze and artifact reconstruction perform additional checks.
A failed as_* projection is not permission to reinterpret another family
as the requested product. Raw publication is useful for evidence-only
roots but does not establish typed-product authority.

## 3. State machine

The stored state is:

```rust
pub enum QueryState {
    Vacant,
    Computing { revision: SemanticRevision, stack_index: u32 },
    Ready {
        revision: SemanticRevision,
        validated_revision: SemanticRevision,
        input_fingerprint: InputFingerprint,
        product_fingerprint: ProductFingerprint,
        value: QueryValue,
    },
    BudgetExceeded { revision: SemanticRevision, report: BudgetReport },
    Blocked { revision: SemanticRevision, reason: BlockReason },
    Cancelled { revision: SemanticRevision },
    Failed { revision: SemanticRevision, failure: String },
}
```

| State | Meaning | Current dependency fingerprint |
|---|---|---|
| No local row | Not materialized, removed, or owned by an immutable image | Only from immutable authority, if present |
| Vacant | Explicit empty state | None |
| Computing | In-progress marker with stack coordinate | None |
| Ready | Stored successful publication | Only when validated for the current revision and not dirty |
| Blocked | Missing authority or other unresolved operation | None |
| BudgetExceeded | Operational budget exhausted | None |
| Cancelled | Operation cancelled | None |
| Failed | Operation failed with detail | None |

Vacant is not identical to the absence of a local row: a present local row
shadows immutable dependency evidence. The enum defines possible recorded
states, not a universal enforced transition graph. The ordinary provider
paths inspected in db/query.rs often discard a prior row and execute
directly, rather than publish a Computing marker. Timing start records are
separate from Computing. No global stack-based cycle detection guarantee
follows from that variant.

```text
           request / input formation
                       |
            validate existing Ready
              /                   \\
           reuse                 miss
             |                    |
     advance validation    discard for recompute
             |                    |
        Ready retained     provider computes / reads
                                  |
                   +--------------+--------------+
                   |                             |
             publish Ready                terminal outcome
           with checked evidence        Blocked / Failed /
                                        Cancelled / Budget
```

The diagram describes the provider protocol, not every call to set_state.
set_state is a low-level state mutation boundary: it asserts that the key
is not an immutable canonical root, journals local state, maintains key
membership, updates product-transition accounting (or remembers a pending
replacement for Computing), removes typed payloads for non-Ready states,
clears dirty membership and installs the requested state. It does not
validate the state's revision, check dependency observations, install a
typed payload for Ready, or reconstruct an outgoing dependency frontier.
It is not the live Ready publication API.

## 4. Revisions and currentness

The two revision fields of a Ready row express different events:

- revision records when the value was computed and published.
- validated_revision records the latest semantic revision for which its
  reuse has been accepted.

begin_revision advances the database revision and resets per-revision
event accounting, pending replacements and dirty membership. It does not
delete every cached state. A retained row from an older revision remains
a Ready representation but is not current solely for that reason.

For local states, is_current requires Ready, validated_revision equal to
the database revision, and absence from dirty_current. It is an inexpensive
authority predicate over maintained state, not a recursive dependency
graph traversal and not proof that a typed payload exists.

```text
revision 7:     compute P, publish Ready(computed=7, validated=7)
revision 8:     begin_revision; P retained but noncurrent
revision 8:     verify inputs and dependency evidence
                Ready(computed=7, validated=8), same fingerprint
revision 8:     dependency changes; mark P dirty
                Ready(computed=7, validated=8), noncurrent
revision 8:     successful revalidation clears dirty membership
```

A fresh publication sets both revisions to the publication revision.
Revalidation updates only validated_revision and dirty state, not the
computed revision, payload, or product fingerprint. If provenance must be
refreshed, dedicated checked refresh paths can also replace attachments
without declaring a new semantic computation (section 9).

### 4.1 Read APIs and origin

| API | Result/authority |
|---|---|
| query_state / local_query_state | Local state only; no synthetic Ready state for immutable roots |
| query_keys | Local state keys, not all immutable entries |
| product | Local Ready payload, otherwise canonical entry if no local state exists |
| product_origin | Workspace or canonical world origin, not proof of currentness |
| ready_product_fingerprint | Recorded Ready or canonical root fingerprint |
| is_current | Current local state or immutable query root |
| dependency_fingerprint | Current exact dependency evidence, including immutable leaves |
| observe_product | Current fingerprint and typed payload, or explicit error |
| last_known_good_product | Historical retained local typed payload only |

The same Arc can be both current product and last-known-good immediately
after publication. After invalidation or failure, only the latter may
remain. Neither pointer equality nor product_origin establishes validity
against the active input. The read semantics and observation error
distinctions are specified in [dependency observation](dependency-observation.md).

## 5. Reuse and recomputation

The common provider pattern in [db/query.rs](../../../../../telos-semantic/src/db/query.rs)
forms the current input fingerprint, calls validate_reuse_timed, checks the
expected typed projection, and either returns the cached product or prepares
a new computation. The timing wrapper records time before reuse; it does
not relax the validation contract.

### 5.1 Reuse predicates

reuse_failure_reason returns:
- NoPrior when no local or canonical entry exists.
- Incompatible when the local state is not Ready.
- InputChanged when the supplied direct input differs.
- DependencyChanged when any stored observation is not current and equal.

For an immutable root the requested input must equal the stored input;
the closed image already establishes its dependency authority. For a
local Ready row the stored forward observations must match
dependency_fingerprint for every edge. A missing dependency fingerprint
is a mismatch, even if ready_product_fingerprint still returns its old value.

A missing forward row is treated by the optional lookup as no reuse failure;
this is not a completeness check for arbitrary externally assembled states.
Normal publication owns the forward row contract.

is_reusable is a non-mutating predicate. validate_reuse records a request,
records failure reason and recompute start on failure, or validates the local
row on success. Successful local validation updates validated_revision,
clears dirty_current, and records the key in revision_revalidated. The
validation-transition count increments only on noncurrent-to-current
success. Immutable reuse returns success without a local state mutation.

validate_ready verifies recorded edges and Ready state but receives no new
input fingerprint. It is for a caller that has already established direct
input authority; it must not replace validate_reuse where that prerequisite
is unknown. This API also permits an immutable root without local mutation.
A caller requiring a typed value separately checks the expected projection.

### 5.2 Stable results and early cutoff

Suppose B consumed A@f1 and C consumed B@g1. A is recomputed under changed
direct inputs. If A republishes f1, B's dependency observation can remain
valid; if B republishes g1 after A changes, C need not execute solely
because B executed.

The relevant comparison is product fingerprint, not computation revision.
The provider still needs the correct current input and current exact
observations before a cached dependent can be used.

discard_for_recompute removes the target state, typed product, authenticated
body source and outgoing observations. It retains last_known_good, incoming
reverse memberships and the previous product fingerprint as a pending
replacement. A new publication compares against that pending fingerprint
rather than counting the temporary absence as a semantic transition.

The removal window is not itself a replacement transition. A direct
dependency read of the removed root fails, but retained dependents may
still carry current-validation markers until a real product transition
or explicit validation occurs. is_current is not a recursive proof in
that window. Ordinary provider/session sequencing and edge validation
are required; this document does not certify arbitrary interleaving of
public low-level mutation and observation calls.

record_product_transition compares old and new optional fingerprints.
On a difference it appends ProductChange and revokes current dependent
validation through the live reverse graph. Dirty rows remain cached.
The precise propagation and wake-up rules are in
[dependency observation](dependency-observation.md).

This is the local reuse protocol. The separate persisted red/green path
(begin_incremental_revision, try_mark_green and IncrementalRevision) operates
on stable portable evidence and an oracle. A GreenResult is not itself a
typed publication. The portable replay algorithm is outside this mechanism.

## 6. Publication APIs and authority

| Entry point | Input authority | Installed state |
|---|---|---|
| publish_observed_ready | Current exact observations, raw value | Ready, no typed product |
| publish_observed_product_ready | Current exact observations, typed payload | Ready + typed payload + last-known-good |
| publish_recorded_product_ready | Normalized owner-bound recorder with live validation | Same typed result |
| publish_observed_blocked | Current exact observations for a blocked frontier | Blocked + outgoing edges |
| publish_ready | Caller-supplied raw value and edges | Ready; no live observation validation |
| publish_trusted_product_ready | Already authenticated dependency closure | Ready + typed payload + last-known-good |
| set_state | Caller-owned low-level state transition | Supplied local state, not typed publication |

Live publication first checks the target: immutable canonical roots cannot
be replaced, and the attempted revision must equal the current database
revision. It then rejects self-dependency, conflicting observations and
any observed fingerprint that no longer matches current authority.
Validation does not mutate state or edges. Exact duplicate observations
are normalized.

LivePublicationError preserves the distinct StaleRevision, StaleObservation,
InvalidObservation and ImmutableCanonical cases. A StaleObservation carries
the actual dependency, observed fingerprint and optional current fingerprint.
The lower-level PublishError only represents stale revision or immutable
target rejection; it cannot attest to dependency closure correctness.

### 6.1 Installation sequence

Once target and evidence checks have passed, publish_ordered_ready:

1. Journals prior state and product, clearing the stale body-source attachment.
2. Indexes the owning module/key.
3. Installs normalized outgoing observations with immutable-leaf classification.
4. Records the fingerprint transition and revokes affected dependents.
5. Removes dirty membership for the newly published key.
6. Installs Ready with both revisions set to the accepted revision.
7. Removes any previous typed product and records publication accounting.

publish_ordered_product_ready prepares the type-tag value and outer Arc,
runs that sequence, then journals and installs the typed product and its
last-known-good entry. The exclusive mutable database borrow prevents
ordinary callers observing the intermediate raw state during that call.
The provider may subsequently attach authenticated source bytes.

This sequence is an in-memory API boundary, not a durable transaction
commit or an assertion that no panic/allocation failure can occur. The
surrounding workspace journal handles ordinary returned update failures.

The generic adapter publish_current_product in db/query.rs transforms
edges into observations and calls observed typed publication with the
database revision. It preserves the captured fingerprints but does not
establish their acquisition history anew. Provider responsibilities are
described in DOC-SEM-03.

### 6.2 Trusted publication and artifact import

Trusted publication does not run checked_observation_edges. Its contract
requires an already authenticated closure; target/revision checks and edge
normalization still apply.

The production artifact consumer is
[artifact/query_product_import.rs](../../../../../telos-semantic/src/artifact/query_product_import.rs).
ImportedQueryProducts::publish_into_empty_db restricts installation to a
database with no local query keys. Immutable evidence can already be present.
It verifies unique ready keys, aggregate-only StaticConstant authority and
fingerprints, self/duplicate dependencies, closed imported dependencies and
matching fingerprints. It topologically sorts ready rows with a deterministic
BTreeSet work queue, rejects cycles, then installs the rows using trusted
publication inside a database transaction. Failure rolls the attempt back.
Earlier reconstruction is responsible for typed payload and canonical
fingerprint validation.

The evidence vector contains validated dependency-only products; validation
alone does not promote each to a reusable root. The aggregate evidence
vector represents separately supplied immutable authority, not extra local
Ready products.

seed_prior_queries is another special entry boundary. It seeds validated
persisted rows as local Ready states at revision zero, including their
products, last-known-good and edges. Beginning the next revision still
requires normal validation. Seeding is neither provider execution nor
next-revision reuse and is not an arbitrary merge API for live databases.

## 7. Operational outcomes and semantic completeness

QueryOutcome<T> is the return/control-flow representation:

```rust
pub enum QueryOutcome<T> {
    Ready(T),
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    Failed(String),
}
```

A conflicting exact relation-observation batch also forces a Blocked
callable candidate at finalization. The checker preserves its first
captured evidence rather than publishing a mixed-authority product
(see [relation outcomes](../foundations/relation-outcomes.md#10-exact-dependency-observation-capture-and-replay-rel-gap-03)).

A provider can return an upstream non-ready outcome without necessarily
installing a matching local state. The helpers query_blocked,
query_cancelled, query_budget_exceeded and query_failure do install local
terminal states when used on mutable keys. They cannot replace immutable
canonical roots; in that case they return Failed with canonical
fingerprint/detail information and leave the immutable root intact.

query_failure maps structured stale-revision and stale-observation errors
to Blocked(SuppressedDependency). InvalidObservation and other failures
become failure detail. Some body publication paths specifically map an
unavailable formal conformance root to UnavailableSemanticOwner instead.
Passing a string instead of the structured publication error loses that
automatic distinction; callers must preserve the intended disposition.

| Outcome | Meaning |
|---|---|
| Ready | Provider supplies a value under its result contract |
| Blocked | Required fact/control condition unavailable; not disproven |
| Cancelled | Cancellation observed; not a semantic negative |
| BudgetExceeded | Bound exceeded with dimension/limit/usage report |
| Failed | Provider or authority contract failure |

BlockReason can carry unknown type, unresolved dependency, invalid annotation,
recursive fixpoint, inference nonconvergence, opaque native, reflection
boundary, exact unavailable semantic owner, budget or suppressed dependency.
It is shared with relation outcomes; not all reasons mean retry will succeed.
Query-level BudgetExceeded is distinct from a nested BlockReason carrying a
budget report. Cancellation/budget controls belong to
[types/outcome.rs](../../../../../telos-semantic/src/types/outcome.rs).

### 7.1 Ready body does not imply complete analysis

CallableAnalysisStatus is a separate semantic product status. The live
body provider handles Complete, Partial and InternalFailure by attempting
observed typed publication; the latter can carry structured incident
evidence so release/LSP consumers remain operational. Blocked, Cancelled
and BudgetExceeded take their corresponding non-ready paths. Pending
StaticConstant owner demands can preempt publication and request a retry.

The CallableAnalysisStatus::is_complete predicate accepts only Complete.
Artifact/body export and executable consumers require additional evidence
and representation checks; a current Ready body is not in itself an
executable or persistable body certificate. The existing unit test named
only_complete_callable_analysis_is_publishable tests is_complete, not a
prohibition on Partial or InternalFailure live database publication.

### 7.2 Blocked frontiers versus unmaterialized owner demands

publish_observed_blocked validates the observations, installs the exact
frontier, records the disappearance of the current product, clears dirty
membership, removes the typed product and records Blocked. It preserves
last-known-good. A dependency transition can wake that provider through
reverse membership. The generic query_blocked/set_state path does not
construct a new frontier; it leaves whatever outgoing evidence the caller
has retained. Propagating a Blocked outcome alone does not publish one.

The generic conformance provider uses observed blocked publication through
publish_generic_conformance_suspension for suspension with known dependencies. The session separately owns deferred
owner demands, tentative body reads and parked work. These are scheduling
structures, not alternative current typed query products. Their convergence,
cycle handling and retry policy require a dedicated scheduler mechanism.

## 8. Retained products, diagnostics and retirement

last_known_good is a deliberately historical read. It survives ordinary
discard, invalidation, cancellation and failed recomputation; it is updated
on successful typed publication and checked provenance refresh. The name
means last successfully installed typed payload, not necessarily a
diagnostic-free, complete or executable analysis.

The session uses such retained payloads in selected repair/recovery paths.
Consumers must not feed them into normal dependency observation as though
they are current. Non-ready local rows suppress ordinary product reads.

current_query_diagnostics projects owned diagnostics from current local
products, preserving the QueryKey that owns the diagnostics. It excludes
immutable canonical entries and aggregate ModuleDiagnostics rows so those
aggregates are not duplicated as independent diagnostics. Retirement and
replacement therefore also retire the old owner-local diagnostic projection.

| Operation | State/current product | Last-known-good | Incoming consumers |
|---|---|---|---|
| discard_for_recompute | Remove target | Retain | Retain for comparison |
| invalidate_roots | Remove supplied mutable roots | Retain | Retain |
| invalidate | Remove live reverse closure | Retain | Remove affected outgoing memberships |
| retire_query | Remove target and cached dependent closure | Drop retired target; keep dependent fallback | Purge target index row |
| retire_aggregate_root | Remove target, record absent transition | Drop target | Retain incoming observations |
| purge_module | Remove all owned rows/products/fallbacks | Drop owned keys | Purge owned index rows |

Canonical roots reject local retirement/invalidation at the ordinary target
boundaries. Module purge is a local owner cleanup; it collects keys from
local maps, not the immutable image. The aggregate retirement variant is
particularly useful for a temporarily disappearing candidate root whose
consumers need to detect its absence or reappearance.

## 9. Provenance refresh without semantic recomputation

Source attachment is not always dependency-visible semantic content.
Reusing a callable after movement or token-preserving edits can require
updated source ranges without executing its semantic provider anew.

refresh_callable_signature_provenance checks the exact callable key, a
single current declaration-contract edge, the stored product fingerprint,
reusability, matching effective declaration contract, parameter count
and semantic equality after projecting the new source attachments onto
the retained signature. An unchanged signature and diagnostics can take
the validation-only path. Otherwise the function replaces input fingerprint,
value tag, typed product and last-known-good while retaining computation
revision and dependency-visible product fingerprint.

refresh_callable_body_provenance_from_source is a corresponding narrow
boundary for a source-backed body. It requires a matching callable,
authenticated previous bytes, matching stored input and analysis
dependency fingerprint, a typed prior body and reusable dependencies.
The provider has already established structural/token correspondence.
The refresh authenticates the retained bytes again, validates the row,
journals and replaces the payload and input fingerprint, and remembers
the new source slice. It does not prove arbitrary bodies equal by digest
alone. Imported bodies without source attachment do not qualify by default.

The ordinary product replacement/retirement paths clear callable_body_sources
so old bytes cannot authenticate a new analysis. Rollback restores that
attachment together with the product. The details of token mapping and
source-site relocation belong to their own mechanism.

update_callable_body_product is a public specialized replacement method
with a weaker boundary: it replaces supplied edges and body payload, updates
a Ready state's fingerprint/value when present, and sets input ZERO on a
changed fingerprint to force subsequent normal query recomputation. It
does not check live observations, create a Ready state if absent, or
authenticate the callable owner. No in-tree call site beyond its declaration
was found in this review. It must not be treated as a general live provider
publication API. Its future disposition is an API-ownership question.

## 10. Immutable ownership and freeze admission

CanonicalSemanticQueryImage retains closed typed entries, forward observations
and compatible type/static-value arenas. ImmutableSemanticQueryAuthority
can attach the Universe image or an external multi-artifact catalogue to a
local database. A canonical root is defined by admitted entry membership,
not every dependency-only fingerprint in the image.

The separate CanonicalQueryReader binds semantic world identity and compatible
arenas (see [type-store interning](../foundations/type-store-interning.md)).
Its product lookup never fabricates a local Ready row. SemanticProductOrigin
distinguishes a canonical world from local workspace ownership. A provider
request that cannot reuse a canonical root must fail rather than recompute
and shadow it locally.

### 10.1 Freeze gates

[canonical_image.rs](../../../../../telos-semantic/src/canonical_image.rs)
freeze_with_scope rejects open transactions and checks final declaration
shell authority before collecting eligible local rows.

For each in-scope row it classifies non-ready states and stale validation,
checks module ownership and family persistence policy
(EligibleStructural / OpenWorld / Unsupported), requires a typed payload
of the matching supported family, and checks selected structural
fingerprints against the finalized snapshot aggregate.

It then authenticates external observations, rejects transitively incomplete
or fingerprint-mismatched local dependencies, and eliminates acyclic leaves
to reject the remaining cyclic region (including its dependent rows).
The result contains retained entries and a census of rejected keys/reasons
and selected terminal diagnostic details, not the entire mutable scheduler
or reverse index.

The row-level stale-validation check compares validated_revision to the
database revision; it does not explicitly consult dirty_current. The
subsequent dependency closure and final aggregate checks supply additional
admission gates. Do not describe the first filter as is_current or claim
that arbitrary malformed low-level state/edge combinations have been
certified by this source inspection. Freeze is called on settled,
committed authority.

Live Ready is necessary but not sufficient for this structural freeze.
Open-world proof/search and body products can depend on extensible candidate
sets and cannot automatically become immutable canonical roots. Portable
artifact profiles have their own per-family admission and relocation
contracts. Do not equate persistence of dependency evidence with typed
query-root ownership.

## 11. Transactions and workspace commit

SemanticDb has a non-nesting undo journal plus the dependency-index
journal described in DOC-SEM-03. begin_transaction saves the old revision
and takes the per-revision accounting collections, then opens first-write
journaling for changed local keys. A scheduler clone is captured on first
mutable scheduler access.

| Restored on rollback | Method |
|---|---|
| Query states, typed products, last-known-good | Original optional rows per touched key |
| Callable source attachments | Original optional Arc<str> |
| Module key memberships | Original optional set per touched module |
| Forward/reverse dependency rows | DependencyIndex journal |
| Dirty validation membership | Original bool per touched key |
| Revision and accounting collections | Saved prior generation values |
| Scheduler | Original on first mutation |

commit_transaction keeps candidate roots and discards the journal.
rollback_transaction restores the saved regions. Metrics, timing starts
and the optional persisted incremental state are not fields of this undo
journal; it is not a rollback of all process activity. The transaction
does not imply disk durability or support nesting.

[session.rs](../../../../../telos-semantic/src/session.rs)
update_with_budget_and_cancel_and_delta checks initial cancellation,
retains the old type store, static-value store and semantic structure
shards, opens the database transaction and executes a candidate update.
On Ok it commits; on Err it rolls the database back and restores those
retained arena/shard states. This provides the ordinary workspace
publication boundary. Individual Ready calls during the candidate are
not individually committed snapshots.

The module-workspace boundary can commit source mutations before semantic
publication. A failed semantic update preserves the prior authoritative
snapshot and retains the pending semantic delta for retry; it does not
necessarily roll back the source workspace itself. Public
SemanticUpdateFailure preserves Cancelled, BudgetExceeded, Blocked and
Failed as distinct categories. The session publication failpoint witnesses
exercise failure after revision start, structural shard construction,
query retirement, source fingerprint update, static value mutation and
Ready query publication, as well as failure/cancellation before commit.
They check restoration of authoritative roots and snapshot identity rather
than merely checking an error return.

The explicit returned-error path is the demonstrated rollback contract.
This wrapper does not establish general panic-safe rollback. The
canonical freeze boundary rejects an open transaction, so an
uncommitted candidate cannot be admitted by that path.

## 12. Invariants and limitations of enforcement

These labels identify documentation contracts, not new diagnostic codes.

| Invariant | Contract |
|---|---|
| SEM-PUB-STATE | Ready state, current authority and typed value availability are distinct. |
| SEM-PUB-REVISION | Revalidation retains computation revision and advances validation only. |
| SEM-PUB-INPUT | validate_ready assumes the caller has established direct inputs. |
| SEM-PUB-OBSERVED | Live provider publication validates the exact supplied observations before installing. |
| SEM-PUB-TYPED | Providers establish key/payload ownership and correct fingerprints. |
| SEM-PUB-TRUSTED | Trusted installation requires a previously authenticated closure. |
| SEM-PUB-IMMUTABLE | Canonical query roots cannot be replaced by local computation. |
| SEM-PUB-OUTCOME | Operational failure is not negative semantic evidence. |
| SEM-PUB-FRONTIER | Observed blocked state retains wake-up evidence without a current product. |
| SEM-PUB-RETAINED | Last-known-good is historical, not current authority. |
| SEM-PUB-PROVENANCE | Refresh source attachments only under established semantic correspondence. |
| SEM-PUB-TRANSITION | Compare actual optional product fingerprints, not mere execution events. |
| SEM-PUB-ROLLBACK | Restore journaled candidate state on returned update failure. |
| SEM-PUB-FREEZE | Admit only committed, eligible, typed and closed structural authority. |

The important enforcement boundary is that public low-level methods remain
available. set_state, raw publish_ready, trusted publication and specialized
body replacement do not collectively implement an unbypassable typestate
machine. In particular arbitrary callers could supply a mismatched product
kind or fingerprint; generic reuse predicates do not validate all contents.
These are caller obligations and future API-hardening questions, not claims
that all such misuse occurs in actual providers.

## 13. Implementation ownership map

| Source | Principal symbols |
|---|---|
| [db/state.rs](../../../../../telos-semantic/src/db/state.rs) | QueryState, QueryOutcome, QueryValue, publication errors |
| [db/mod.rs](../../../../../telos-semantic/src/db/mod.rs) | SemanticDb, reuse predicates, observed/trusted publication, retained products, journal |
| [db/product.rs](../../../../../telos-semantic/src/db/product.rs) | SemanticProduct, to_query_value, owned_diagnostics |
| [db/query.rs](../../../../../telos-semantic/src/db/query.rs) | Provider adapters, operational outcomes, callable publication |
| [db/dependency.rs](../../../../../telos-semantic/src/db/dependency.rs) | Forward evidence, live reverse membership and rollback |
| [checker/analysis.rs](../../../../../telos-semantic/src/checker/analysis.rs) | CallableAnalysisStatus and body product |
| [canonical_image.rs](../../../../../telos-semantic/src/canonical_image.rs) | Immutable entry/reader, persistence profile and freeze census |
| [artifact/query_product_import.rs](../../../../../telos-semantic/src/artifact/query_product_import.rs) | Authenticated staged publication |
| [session.rs](../../../../../telos-semantic/src/session.rs) | Candidate update, commit/rollback and convergence |
| [incremental/format.rs](../../../../../telos-semantic/src/incremental/format.rs) | Persisted evidence graph projection |
| [types/outcome.rs](../../../../../telos-semantic/src/types/outcome.rs) | BlockReason, budget and cancellation |

## 14. Qualification

Existing witnesses selected for this mechanism include:

| Source | Witness |
|---|---|
| db/mod.rs | recorded_publication_preserves_validation_and_error_precedence |
| Same | observed_publication_rejection_preserves_retained_state_and_edges |
| Same | typed_absence_is_not_missing_or_fingerprint_only_authority |
| Same | product_owned_diagnostics_retire_with_their_query |
| Same | observed_blocked_state_retains_wakeup_dependencies |
| Same | rollback_restores_query_products_dependencies_indexes_revision_and_scheduler |
| Same | publication_changes_distinguish_equal_replacements_and_same_revision_transitions |
| Same | same_revision_changes_revoke_transitive_validation_without_eviction |
| Same | commit_keeps_candidate_database_roots |
| checker/analysis.rs | callable_provenance_refresh_preserves_revision_and_rolls_back_attachment |
| Same | only_complete_callable_analysis_is_publishable |
| artifact/query_product_import.rs | publish_into_empty_db_topologically_orders_attribute_dependencies_and_rejects_anomalies |
| Same | static_constant_dependency_uses_immutable_fingerprint_without_local_product |
| canonical_image.rs | canonical_image_database_reads_are_immutable_leaves_across_local_rollback |
| Same | canonical_image_freeze_requires_commit_and_classifies_every_nonready_state |
| Same | canonical_image_freeze_closes_dependencies_and_local_discards_do_not_mutate_roots |
| Same | external_query_catalogue_preserves_immutable_database_semantics_without_universe_identity |
| [session/publication_tests.rs](../../../../../telos-semantic/src/session/publication_tests.rs) | failed_fresh_publication_is_not_returned_as_authoritative_success |
| Same | image_backed_canonical_query_mismatch_fails_without_local_shadow |
| Same | operational_query_failures_keep_distinct_public_error_categories |
| Same | cancellation_at_the_commit_boundary_keeps_the_previous_publication |
| Same | publication_phase_failures_restore_all_authoritative_session_roots |
| Same | failed_static_value_candidate_restores_the_committed_store_root |
| [db_base](../../../../../telos-semantic/tests/semantic/incremental/db_base.rs) | cancellation_and_budget_are_distinct_terminal_outcomes |
| Same | declaration_shell_query_publishes_typed_product_and_reuses_it |
| Same | stale_revision_cannot_publish_a_ready_product |
| Same | purge_module_removes_last_known_good_products_and_edges |
| Same | callable_body_query_fails_closed_when_consumed_declaration_contract_is_missing |
| [db_incremental](../../../../../telos-semantic/tests/semantic/incremental/db_incremental.rs) | test_generic_reuse_validation_matrix |
| Same | dependency_product_mismatch_is_never_ignored_for_specific_query_kinds |
| Same | local_recompute_preserves_dependents_and_stable_products_stop_propagation |
| Same | local_recompute_with_changed_product_keeps_dependent_cached_but_not_reusable |
| [type store revisions](../../../../../telos-semantic/tests/semantic/incremental/type_store_revisions.rs) | cancelled_update_preserves_last_known_good |
| Same | publication_effects_distinguish_initial_graph_build_from_body_edit |
| [module functions](../../../../../telos-semantic/tests/semantic/incremental/module_functions.rs) | f7_range_only_route_changes_refresh_provenance_without_recomputing_consumers |

The shared [qualification ledger](../qualification.md) preserves the
DOC-SEM-01–03 receipts. These overlap with some publication witnesses,
but cannot substitute for fresh qualification of this new mechanism.

### Qualification receipt — 2026-12-15

Fresh debug compilation and all 35 selected regression witnesses passed
(23 library, 12 integration). The combined test execution time was
52.35 seconds. Strict Rustdoc: Pass; generated private-item Rustdoc, broken links denied; 2m 05s including shared Cargo lock wait.
All architecture Markdown links, whitespace and targeted diff checks passed.
See the [qualification ledger](../qualification.md#doc-sem-04--query-publication-qualification)
for exact names and reproduction details.

## 15. Follow-up boundaries

This document does not certify universal provider read coverage,
low-level publication API misuse resistance, crash-atomic durability,
arbitrary same-revision interleaving, or the complete immutable import
authorization policy. Those boundaries are explicitly identified rather
than silently strengthened.

Related mechanisms include [type knowledge and evidence](../foundations/type-knowledge-and-evidence.md),
bounded relation outcomes, query convergence and red/green scheduling,
portable fingerprint formation, artifact publication and source relocation.
