# Type knowledge and semantic evidence

Status: **current implementation, source-verified and focused-test-qualified**. Baseline `50f88bba8`
(`feat/stable-tuples-closure`), including the local worktree, reviewed
2026-12-15. See section 13 for qualification.

This mechanism extends [semantic identity](semantic-identity.md),
[type-store interning](type-store-interning.md),
[dependency observation](../queries/dependency-observation.md) and
[query publication](../queries/query-publication.md). It describes the
representation and transport of formal type knowledge, not the full
language type system, inference algorithm or relation calculus.

## 1. Independent dimensions of semantic authority

A canonical type coordinate identifies a type in a compatible store.
It does not assert that a particular expression has that type, establish
the validity of the expression, or authorize an executable operation.

| Dimension | Representation | Question answered |
|---|---|---|
| Type identity | TypeId, ProperTypeId, TypeTerm | What type or type term is denoted? |
| Knowledge availability | TypeKnowledge | Is a concrete type available, absent, or deliberately dynamic? |
| Epistemic strength | EvidenceStatus | Is a known type established or assumed? |
| Derivation origin | EvidenceOrigin | Which semantic mechanism supplied the fact? |
| Provenance | EvidenceSet | Where was the fact synthesized or constrained? |
| Expression validity | AnalysisStatus, CausalInvalidity | Did checking succeed, fail, or depend on invalid premises? |
| Binding contract | BindingContract, BindingConsistency | What persistent constraint applies and how does the current value relate? |
| Lexical proposition | GenericEvidenceEnvironment | Which assumptions are available inside this scope? |
| Operational authority | Call resolution, dispatch plans, specialization, certificates | Which operation was actually checked? |
| Publication authority | QueryState, SemanticObservation | Is the containing product current? |

A formal fact may be known yet assumed, known yet invalid, or established
but retained in a noncurrent query product. Conversely, a current Ready
query can carry missing type knowledge or a structured error. These
dimensions must not be collapsed into a boolean validity flag.

## 2. Core representation

[types/evidence.rs](../../../../../telos-semantic/src/types/evidence.rs)
owns the principal representation:

```rust
pub enum TypeKnowledge {
    Known(TypeEvidence),
    Unknown(UnknownReason),
    Dynamic(DynamicReason),
}

pub struct TypeEvidence {
    ty: TypeId,
    status: EvidenceStatus,
    origin: EvidenceOrigin,
    provenance: EvidenceSet,
}

pub enum EvidenceStatus {
    Established,
    Assumed,
}
```

Known supplies a canonical coordinate and its epistemic metadata. It need
not denote a closed monomorphic type: parameter-dependent canonical types
also occur. Construction does not check store membership or proper kind.
proper_ty asks the supplied store to validate the type's kind. As with
other TypeId uses, the caller must establish compatible store ownership.

Unknown supplies a reason for unavailable knowledge, not an interned
unknown type, an arbitrary top type, a type variable or a proof of
nonexistence. Dynamic supplies an intentional dynamic boundary reason,
not a successful static proof and not a replacement for missing evidence.

ty(), status() and origin() return Some only for Known. is_known tests
the variant, not the evidence status; is_established and is_assumed
inspect the explicit status. Dynamic and Unknown both lack a TypeId in
this representation but remain distinct in equality, hashing and consumers.

Dynamic is also represented in particular static argument and declaration
contracts (for example StaticArgument::DynamicType). Those are different
representation positions. Do not turn a dynamic value knowledge fact into
a canonical type coordinate merely because a dynamic static argument is
permitted by a particular type formation rule.

## 3. Strength, origin and provenance

### 3.1 Evidence strength

Established describes knowledge supported by a semantic derivation.
Assumed describes a concrete type usable under an explicit static contract
or another permitted assumption. Both can be static relation premises;
neither is a blanket permission to erase validity or operational controls.

EvidenceStatus::meet implements weakest support:

| Left | Right | Meet |
|---|---|---|
| Established | Established | Established |
| Established | Assumed | Assumed |
| Assumed | Established | Assumed |
| Assumed | Assumed | Assumed |

The meet is commutative, associative and idempotent. Do not use derived
enum ordering to infer the meaning of the strength lattice. A successful
subtype relation between assumed operands does not independently prove
the runtime value conforms to its assumed type.

### 3.2 Derivation origins

| EvidenceOrigin | Principal interpretation |
|---|---|
| Syntax | Direct expression or literal formation |
| DeclarationSemantics | Canonical declaration-owned fact |
| ConstructorSemantics | Constructor result formation |
| CallableSignature | Callable contract or certified published return |
| NativeSignature | Native signature authority |
| DeveloperAnnotation | Source-authored static promise |
| GenericInference | Generic solution/result formation |
| Flow | Flow transfer, join or other flow-derived fact |
| FieldLifecycle | Field initialization/lifecycle knowledge |
| ContextualDerivation | Expected-type or contextual derivation |
| PatternDecomposition | Projection through a checked pattern |

Origin is not strength. Flow can carry either status, and an assumed
callable return remains assumed even when exact dispatch identifies its
owner. Constructor functions established/assumed accept an origin; they
do not prove a derivation themselves. Their caller must establish it.

### 3.3 Provenance and explanations

EvidenceSet contains vectors of SourceRange and String descriptions.
The formal representation derives equality and hashing including those
vectors. It is not a proof graph, a set with canonical ordering, or a
globally bounded four-element sample. Flow joins deduplicate entries to
avoid repeated fixed-point growth; required composition concatenates
premises, including repeated entries. There is no universal hard cap on
EvidenceSet in these constructors.

SourceRange is attachment information, not a complete owner-qualified
source reference. The enclosing product and source-index mechanism
supply ownership. Explanations have separate owner-local identity and
derivation records; a provenance description is not a proof certificate.

## 4. Unavailable and dynamic knowledge

UnknownReason explicitly preserves the distinction between absence of
value evidence and a failed semantic derivation.

| Reason | Meaning/category |
|---|---|
| NoTypeEvidence | Missing value evidence; special eligible contract fallback |
| MissingInitializer | Required initializer absent |
| UnannotatedDeclaration | No declaration annotation available |
| UnresolvedName(name) | Name lookup did not establish a target |
| DynamicMessageSend | No static result established for a dynamic send |
| OpaqueNative | Opaque native result evidence |
| RecursiveFixpoint | Unresolved recursive computation |
| UncheckedExpression | Analysis coverage gap |
| SyntaxError | Invalid syntax |
| UnderconstrainedTypeVariable | Type term not sufficiently determined |
| InferenceConflict | Inconsistent inference premises |
| InferenceAmbiguous | Multiple unresolved choices |
| InferenceBlocked | Required inference authority unavailable |
| InferenceCancelled | Inference cancelled |
| InferenceBudgetExceeded | Inference budget exhausted |
| SuppressedByInvalidCause | Result suppressed by causal invalidity |
| ExistentialEscape | Scoped existential would escape its authority |

Only NoTypeEvidence returns
ContractAssumptionEligibility::MaySupplyAssumption. All other reasons
return MustRemainUnknown. This is an eligibility predicate, not an
unconditional conversion: the reconciliation boundary also checks the
contract origin. An annotation must not repair a missing initializer,
coverage gap, conflicting inference, or suppressed invalid result.

DynamicReason distinguishes ExplicitEscape, DynamicRestPack and
RuntimeReflection. These reasons are not severity levels and do not
represent missing proofs as successful static knowledge.

Unknown and Dynamic interact differently according to the operation:
required composition and reachable flow joins prioritize Unknown over
Dynamic; bounded knowledge-to-knowledge relation checking checks
cancellation and then either dynamic operand before the expected/actual
unknown cases. There is no global Unknown/Dynamic precedence law covering
every semantic operation.

## 5. Knowledge transformations and composition

| Operation | Type | Status | Origin | Provenance |
|---|---|---|---|---|
| map_type | Transform Known coordinate | Preserve | Preserve | Clone |
| derive_known_type | Replace Known coordinate | Preserve | Replace | Clone |
| with_status_and_origin | Preserve | Caller supplies | Caller supplies | Retain + append range |
| with_range | Preserve | Preserve | Preserve | Append range to Known |
| try_map_source_ranges | Preserve | Preserve | Preserve | Mutate ranges using caller map |
| known_with_evidence | Supplied relocated type | Supplied | Supplied | Supplied |

All ordinary type transformations preserve non-Known variants. map_type
and derive_known_type do not validate the transformed type. The explicit
status-and-origin replacement is not intrinsically a weakening operation;
the caller must establish authority. Its call-site use in
weaken_known_to_status computes a meet before replacement.

try_map_source_ranges is fallible and mutates each range in sequence.
On failure the caller discards the candidate; it is not internally
transactional and cannot be applied speculatively to a committed fact.

### 5.1 Reachable alternative paths

join_type_knowledge consumes the knowledge of reachable paths, not
arbitrary syntactic branches. Reachability filtering belongs to flow
analysis before this call.

1. If any input is Unknown, select a deterministic joined unknown reason.
2. Otherwise, if any input is Dynamic, select a joined dynamic reason.
3. No input yields Unknown(NoTypeEvidence).
4. A single Known input is returned unchanged.
5. Multiple Known inputs require proper types, then use TypeStore::union
   and the meet of all evidence statuses. Origin becomes Flow.
6. Provenance is accumulated with duplicate suppression, preserving first
   occurrence order.

The multi-input proper-kind check does not run on the singleton fast path.
The function assumes its caller supplies valid store coordinates. The
result's type normalization is owned by the canonical store. Its strength
is not upgraded merely because union normalization collapses equal types.

Unknown reason reduction is maximum by explicit rank, followed by the
lexicographic debug representation for ties. In descending order the
current ranks are:

```text
101 ExistentialEscape
100 InferenceCancelled
 99 InferenceBudgetExceeded
 98 InferenceConflict
 97 InferenceAmbiguous / InferenceBlocked
 96 UnderconstrainedTypeVariable
 95 RecursiveFixpoint
 94 SuppressedByInvalidCause
 90 SyntaxError
 80 UnresolvedName
 70 DynamicMessageSend
 60 OpaqueNative
 50 UncheckedExpression
 40 MissingInitializer
 30 UnannotatedDeclaration
 20 NoTypeEvidence
```

Dynamic reason reduction uses lexicographic debug spelling. These are
deterministic local selection policies, not a portable severity numbering
or an exhaustive record of all failed premises. Reason selection is order
independent; full Known fact equality is not generally order independent
because provenance order is retained. The repeated-join provenance witness
establishes duplicate suppression, not a universal bounded-memory theorem.

### 5.2 Required premises

compose_required_knowledge is used when every supplied component is
necessary for constructing a result, for example aggregate element
formation. It shares the Unknown-before-Dynamic checks above; neither
case executes the supplied builder. If all inputs are Known, it invokes
the builder with their canonical coordinates. The builder may reject
formation with UnknownReason. A successful result has the caller's origin
and the meet of all premise statuses.

An empty required composition invokes the builder with an empty slice
and an Established identity meet; the builder must establish whether an
empty construction has a valid type. This differs from an empty flow join.
Required composition does not universally impose proper-kind checks;
the builder's formation contract does that. It concatenates provenance
rather than deduplicating it.

The checker uses required composition in list, map, tuple, record and
comparison formation, with operation-specific preprocessing. In particular
not every dynamic element requires a fully Dynamic aggregate: the
sequence literal provider may form an admitted Any element representation.
Do not replace provider formation rules with a universal recursive
propagation rule.

## 6. Declaration facts and persistent contracts

[declaration_type.rs](../../../../../telos-semantic/src/declaration_type.rs)
provides a separate range-free model. DeclaredTypeFact holds
DeclaredTypeState (Known(TypeTerm), Unknown, Dynamic) and DeclaredTypeBasis.
It can represent a symbolic SelfType or Infer term, unlike Known(TypeId).

Its projection to TypeKnowledge is deliberately one-way:

| Basis of a canonical known term | Projected status | Origin |
|---|---|---|
| SourceAnnotation | Assumed | DeveloperAnnotation |
| NativeSignature | Established | NativeSignature |
| DeclarationSemantics | Established | DeclarationSemantics |
| ConstructorSemantics | Established | ConstructorSemantics |
| InitializerInference / BodyInference | Established | Flow |
| ContextualTyping | Assumed | ContextualDerivation |
| PatternDecomposition | Established | PatternDecomposition |
| Unspecified | Assumed | CallableSignature |

Unmaterialized SelfType/Infer projects to Unknown(UnderconstrainedTypeVariable).
Unknown and Dynamic retain their reasons. The budgeted projection implements
the same mapping and accounts for owned reason data.

from_knowledge_with_basis drops evidence status, origin and provenance in
favor of the explicitly supplied declaration basis; from_knowledge maps
only selected origins and defaults to Unspecified otherwise. Consequently
a round trip through this representation is not an evidence-preserving
identity transformation. Inferred declaration bases must be established by
their formation providers, not assigned to arbitrary assumed value facts.

### 6.1 Binding reconciliation

[checker/binding.rs](../../../../../telos-semantic/src/checker/binding.rs)
separates persistent BindingContract (type, origin, optional source) from
current value knowledge, consistency, initialization and mutability.
BindingContractOrigin distinguishes SourceAnnotation, InferredInitializer,
CallableParameter, ContextualBlockParameter, PatternBinding and
StaticParameter.

The pure reconciliation boundary returns current knowledge plus
BindingConsistency; it does not emit diagnostics or mutate a lexical scope.

| Actual / contract relation | Result |
|---|---|
| No contract | Retain actual, Unconstrained |
| Unknown(NoTypeEvidence) with source annotation | Assumed annotation type, MissingValueEvidence basis |
| Other Unknown against a contract | Retain unknown; Blocked(UnknownType) in bounded direct reconciliation |
| Dynamic against a contract | Retain Dynamic; DynamicBoundary obligation |
| Established Known, proven assignable | Retain actual; Validated |
| Assumed Known, proven assignable | Retain actual; Assumed with basis |
| Refuted Known | Retain actual; Refuted with operands and reason |
| Operational failure | Retain actual; explicit blocked/cancelled/budget/internal outcome |

The relation-projection variant reconcile_binding_relation trusts the
supplied relation outcome; it is not a second solver. A contract does not
overwrite a narrower or refuted actual type. A known recovery fact can
remain useful for downstream diagnostics but its causal/consistency
status must remain available.

The bounded direct function uses caller budget and cancellation for the
relation call; early no-contract and Unknown/Dynamic cases return without
that call. Do not infer a universal cancellation polling guarantee for
all pure projections.

### 6.2 Opaque effects and current knowledge

invalidate_binding_current_for_opaque_call discards transient current
value evidence and reconstructs only permitted assumptions:

- SourceAnnotation supplies Assumed with DeveloperAnnotation origin.
- InferredInitializer supplies Assumed with Flow origin because the
  persistent contract is enforced on writes.
- Other contracts leave Unknown(NoTypeEvidence) with Blocked consistency.
- No contract leaves Unknown with Unconstrained consistency.

This is a replacement of transient knowledge under an existing contract,
not a fresh proof. Selection of bindings affected by an opaque call
belongs to flow/effect analysis. Immutable locals and unaffected facts
must not be discarded indiscriminately.

## 7. Validity, causal dependence and normal exits

[checker/analysis.rs](../../../../../telos-semantic/src/checker/analysis.rs)
stores knowledge alongside status, causal invalidity, denotation,
explanation, and checked operation products. AnalysisStatus distinguishes
Ready, Invalid, Suppressed, Blocked, DynamicBoundary, Cancelled,
BudgetExceeded and InternalFailure. Its precedence when accumulating
status is separate from UnknownReason ranking.

[checker/causal.rs](../../../../../telos-semantic/src/checker/causal.rs)
models causal invalidity as Clean, One(DiagnosticCauseId), or Multiple.
Joining distinct causes yields Multiple; the exact root list is not
retained. SuppressionCause has no Clean variant. This prevents a suppressed
status with a clean cause from being represented through that payload type.

The checker may keep a known recovery type after a failed argument check,
binding mismatch or other invalid result. It must not certify a public
return solely on that type.

NormalReturnFact::publication_knowledge applies the following boundary:

| Exit condition | Knowledge eligible for summary |
|---|---|
| Nonclean causal invalidity | Unknown(SuppressedByInvalidCause), regardless of status |
| Clean Ready | Retain knowledge |
| Invalid / Suppressed | Unknown(SuppressedByInvalidCause) |
| Blocked / InternalFailure | Unknown(InferenceBlocked) |
| DynamicBoundary | Retain Dynamic or construct corresponding Dynamic |
| Cancelled | Unknown(InferenceCancelled) |
| BudgetExceeded | Unknown(InferenceBudgetExceeded) |

normal_return_summary joins the eligible normal exit facts. No normal
exits yields Established Never, representing abrupt-only control flow
under the caller's analyzed-exit contract. This is not the empty
join_type_knowledge result. An incomplete body must not be treated as a
proved abrupt-only body merely because its exit list is empty.

CallableAnalysisStatus and QueryState remain independent (see
[query publication](../queries/query-publication.md)).

## 8. Callable result authority

[signature.rs](../../../../../telos-semantic/src/signature.rs) separates
declared return, inferred implementation evidence and
ReturnContractValidation. The validation variants distinguish
NotApplicable, Unchecked, Satisfied(EvidenceStatus), Refuted, Blocked
and DynamicBoundary.

CallableSemanticSignature::published_return_knowledge projects its
declared return. A source annotation becomes Established with
CallableSignature origin only when validation is
Satisfied(Established); otherwise the annotation projects as Assumed.
The established case retains the declared API type rather than replacing
it with a narrower body type. Other bases follow the declaration
projection rules. The method does not simply return inferred_return.

[checker/call.rs](../../../../../telos-semantic/src/checker/call.rs)
uses CallPremise (knowledge, status, causal invalidity, expression and
explanation) and CallableApplicationTarget (selected signature, target,
authority and specialization). ExactDispatch, AbstractContract and
StructuralBuiltin have Established base authority; CallableValue carries
its own EvidenceStatus.

For a fixed Known return, exact/abstract call authority meets the base,
receiver premise strength and published signature return strength.
Callable-value authority meets its carried strength with the premise.
Structural builtins meet base and premise. Fixed result origins
distinguish ordinary, native and constructor signatures, structural
builtins and callable value flow. The implementation reconstructs a
Known fact at the chosen origin and attaches the call-site range; it
does not copy all signature provenance into every call.

Generic result authority depends on the premises that actually support
the solution. Required unresolved/dynamic generic inputs prevent
manufacturing a Known dependent result; independent fixed results can
remain known while the call itself is blocked or dynamic. Expected
context can select an assumed result but cannot repair failed required
inference evidence. The cap_result_to_premise_authority helper weakens
Known results using the target/premise meet. The detailed constraint
solver, specialization and dispatch capability formation are separate
mechanisms.

## 9. Flow evidence and genuine refinement

[checker/flow/transfer.rs](../../../../../telos-semantic/src/checker/flow/transfer.rs)
distinguishes authoritative observations from weaker predicate refinement.
A trusted runtime type test can establish the tested type on its positive
path, including for prior Unknown or Dynamic knowledge. That is new
evidence, not a status upgrade derived from an unrelated assumption.

An assumed narrower type retained solely through the prior assumption
remains assumed. Narrowing a union to a subset may preserve prior
strength through derive_known_type. Contradiction requires the relevant
proof; failure to prove a subtype alone does not establish disjointness.
An authoritative negative test contradicting an assumed type may instead
produce Unknown(InferenceConflict) while keeping the path reachable.
Established contradiction can justify unreachable flow where the
transfer proves it. Operational failure in bounded transfer is carried
separately.

Pattern and component projection can derive a coordinate with a new origin
while preserving the parent's strength and provenance. Missing source
knowledge and causal invalidity must survive these projections. A
successful predicate fact is branch-local and does not rewrite the
persistent declaration contract or globally prove a generic proposition.

## 10. Lexical generic evidence and scoped propositions

[generic_evidence.rs](../../../../../telos-semantic/src/generic_evidence.rs)
owns a separate proposition-level proof model. GenericConformanceKey is
the subject TypeTerm plus exact TraitRef. GenericConformanceEvidence
distinguishes Exact source evidence, Assumed lexical evidence, Derived
conditional/guarded evidence and CompilerDerived structural evidence.
These variants are not aliases for the two EvidenceStatus cases.

GenericEvidenceEnvironment holds the transported constraint sequence, its
cached local hash, conformance assumptions, equality components,
refinements and an executable evidence layout. The hash covers the
constraint sequence, not every field/origin; it is not a portable proof
identity or a complete statement of all authority.

try_from_constraints records declaration-owned assumptions with
GenericParameter origin and builds the layout from trait requirement
orders. Environment combination deduplicates constraints and prefers a
declaration-owned conformance assumption over an equivalent branch
assumption. Equality edges are undirected components; conservative
structural congruence lifts established equality through supported type
constructors without selecting arbitrary representatives.

with_branch_assumptions adds only positive facts with source expression
provenance; it ignores negative and source-less facts, retains existing
declaration assumption precedence and clones the original runtime layout.
Branch assumptions do not allocate additional generic evidence slots.
The scope boundary, rather than the fact's presence in a map, governs
where it is valid. branch_equivalence_dependencies can select supporting
positive branch facts when lexical equality alone is insufficient.

GenericEvidenceLayout keys slots by exact conformance subject/trait and
TraitRequirementId, deduplicates in transported constraint/requirement
order and rejects an index exceeding u16::MAX. Its builder skips absent
trait surfaces; it does not certify that all required surfaces were supplied.
Environment len/is_empty describe layout size, not the presence of
lexical assumptions. A branch-only environment can have facts and no
runtime slots. Public new constructors rely on caller formation contracts.

GenericConformanceProof and GenericObligationProof preserve distinct
proven, missing, ambiguous, blocked, dynamic and operational outcomes.
A proof under lexical assumptions is not an unconditional global theorem.
Proof memoization and relation-cache authority are the subject of the
next relation-outcomes mechanism.

## 11. Fingerprints, persistence and consumers

### 11.1 Semantic versus presentation identity

[db/fingerprint.rs](../../../../../telos-semantic/src/db/fingerprint.rs)
hash_type_knowledge hashes the variant tag, the identity-digested Known
type, strength and origin, or the Unknown/Dynamic reason. The
include_provenance parameter additionally hashes Known ranges and
descriptions, including order. Provider-specific input/product hashers
choose the policy. A source range move can preserve a semantic product
fingerprint while refreshing attachments; strength/origin changes can
be dependency-visible even for an unchanged TypeId.

Ordinary derived Eq/Hash on TypeKnowledge is not the same as a portable
product digest. Store relocation and identity digest context matter.
Semantic product currentness still requires exact dependency observations.

### 11.2 Portable evidence

[artifact/export.rs](../../../../../telos-semantic/src/artifact/export.rs)
export_type_knowledge maps all three variants to TypeKnowledgeV1, relocates
the Known type through TypeExportContext, and transports status, origin
and provenance. Range coordinates convert to u64; descriptions are
copied as owned portable strings. Unknown/Dynamic reasons have explicit
wire counterparts.

[artifact/import.rs](../../../../../telos-semantic/src/artifact/import.rs)
import_type_knowledge_with_allocation_budget relocates the type, restores
status/origin, validates noninverted spans and address-space conversion,
and reconstructs provenance under a child allocation budget.
UnresolvedName owns budgeted string data. Successful nested reconstruction
commits the child; failure leaves the caller ledger unchanged. The
ordinary clone_with_allocation_budget helper charges the data it copies
but does not itself open a child budget. Those APIs have different
transaction boundaries.

This codec preserves evidence; it does not independently re-prove every
claim in a deserialized fact. Artifact admission must establish owner,
type relocation, required product completeness, closure and applicable
validation policy. Checked operation certificates and inference results
cannot be fabricated from Known(Established) alone.

### 11.3 Formal, advisory and executable consumers

[advisory/fact.rs](../../../../../telos-semantic/src/advisory/fact.rs)
models runtime shape prediction using AdvisoryConfidence (Exact, Flow,
Interprocedural, Heuristic), optional literal, and provenance. Its join
keeps weakest confidence, deterministic deduplicated provenance truncated
to four origins, and a literal only when both agree. This is a separate
domain, not a weaker formal EvidenceStatus. An Exact advisory fact
does not repair Unknown formal knowledge.

[presentation.rs](../../../../../telos-semantic/src/presentation.rs)
FormalFactSite attaches owner-qualified FormalFactRef, range, projected
status, causal state and optional binding-contract relation. Consumers
retrieve the canonical checker product rather than parsing display text.
Explanation and diagnostics can present recovery facts without promoting
them into executable truth.

ExpressionAnalysis carries checked specialization, invocation/dispatch
selection, case/conditional certificates and caller-boundary analysis
as distinct products. Lowering projects these checked authorities rather
than reconstructing them from type text or repeating inference. Not all
live fields are persisted; the artifact contract explicitly admits the
transported subset. This section establishes the distinction, not a
complete audit of executable admission.

## 12. Invariants and implementation ownership

These labels are documentation anchors rather than new runtime assertions.

| Invariant | Contract |
|---|---|
| SEM-EVID-IDENTITY | Type coordinates identify types, not proof of a value's type. |
| SEM-EVID-AVAILABILITY | Unknown and Dynamic are distinct from Known and each other. |
| SEM-EVID-STRENGTH | Ordinary composition meets premise strength. |
| SEM-EVID-TRANSFORM | Canonical transformation preserves strength unless independently justified. |
| SEM-EVID-REQUIRED | Required missing premises cannot disappear into Known results. |
| SEM-EVID-JOIN | Join only reachable paths; distinguish empty flow and required formation. |
| SEM-EVID-CONTRACT | Persistent contract does not replace actual Known evidence. |
| SEM-EVID-FALLBACK | Only eligible missing-value evidence may receive annotation assumptions. |
| SEM-EVID-CAUSE | Invalid recovery knowledge cannot certify a normal return. |
| SEM-EVID-CALL | Target selection and result proof strength are separate. |
| SEM-EVID-REFINE | Stronger flow fact requires actual authoritative observation. |
| SEM-EVID-SCOPE | Lexical propositions do not escape their owning scope or create arbitrary runtime slots. |
| SEM-EVID-PORTABLE | Preserve relocated type, reason, strength, origin and provenance. |
| SEM-EVID-ADVISORY | Advisory prediction does not establish formal proof. |

| Implementation | Ownership |
|---|---|
| types/evidence.rs | Formal representation, transformations, composition and reason selection |
| declaration_type.rs | Range-free declaration state and projection |
| checker/binding.rs | Persistent contract reconciliation and opaque-current recovery |
| checker/analysis.rs, checker/causal.rs | Validity, causes and return summary |
| checker/call.rs, signature.rs | Callable result authority and public contract |
| checker/flow/transfer.rs, checker/composition.rs | Flow and component derivations |
| generic_evidence.rs, proof_fact.rs | Lexical propositions, evidence layout and refinement |
| types/relation.rs | Bounded knowledge relation inputs and outcomes |
| db/fingerprint.rs | Dependency-visible and provenance-sensitive hashing |
| artifact/export.rs, artifact/import.rs | Portable knowledge projection and relocation |
| advisory/fact.rs, presentation.rs | Separate advisory and presentation projections |

## 13. Qualification

The selected existing witnesses exercise the local evidence algebra,
declaration/contract projection, call authority, invalidity,
flow refinement, lexical proof scope, portability and fingerprinting.
Exact test inventory and terminal receipts are recorded in the
[qualification ledger](../qualification.md).

This documentation does not change the knowledge or proof semantics.
Open boundaries include exhaustive provider-specific evidence formation,
all inference/dispatch proof paths, artifact admission, lexical cache
authority and the complete lowering consumer audit.

### Qualification receipt — 2026-12-15

All 62 selected debug regression witnesses passed (25 library, 37
integration), with 9.44 seconds combined test execution time.
Cargo completed the debug build successfully; the library executable
was up-to-date and the integration executable was rebuilt. Strict
private-item Rustdoc generation passed with broken intra-doc links
denied and no reported warnings. All architecture links, whitespace
and targeted diff checks passed. See the
[qualification ledger](../qualification.md#doc-sem-05--type-knowledge-and-evidence-qualification)
for the exact witness inventory and executable receipts.

## 14. Related mechanisms

[Relation outcomes and authority](relation-outcomes.md) establishes
bounded proof execution, contextual assumptions, cache identity,
dependency replay and nondefinitive terminal outcomes. Subsequent
mechanisms can document inference, flow convergence, generic proof
formation, source-site/explanation projection and executable certificates
at their own granularity.
