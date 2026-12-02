# TASK-0458 event log

- 2026-12-01 — Created as needs-triage.

## 2026-12-01 — Implementation audit

Universe source declares the native carrier methods in
packages/universe/src/type/type.telos. The current executable type-test
path consumes an already formed static target (TypeTestExpr has a
TypeAnnotation; compiler/lib/expr.rs evaluates only the subject).
The existing reflection kernel in telos-core/src/typing/membership.rs
is the required authority; its Unavailable result must not be converted
to false. No complete native TestOf admission/operation bridge was
found in telos-core/src/primitive/typing.rs or the native surface registry.
The status assertion in docs/spec/lang/typing/migration-status.md is
not a substitute for a runtime receipt.

Semantic carrier subtyping and bounded static denotation membership have
been implemented; see
../../../../plans/matching-completion/journal/2026-12-01-type-value-carrier-prerequisites.md.
A proven bound alone is not testability. Keep §4.4 runtime-selected RHS
fail-closed until the witness and exactly-once operand execution lane
are available.

## 2026-12-01 — Initial runtime admission tranche

Internal RuntimeTestWitness and admit_runtime_test_value implemented in
telos-core/src/typing/membership.rs. Shared kernel execution, proper kind,
total atom/union testability, checked ground bound and canonical subtype proof;
context-local descriptor ownership and validation capability checked. Native
Option membership forwards viewer. Initial unit suite 8/8; final focused
admission/context suite 4/4. Internal transient proof only: no guest carrier
storage or native asTest/admits/narrow bridge yet. Keep ticket open.
See docs/plans/matching-completion/journal/2026-12-01-runtime-test-carrier-admission.md.

## 2026-12-01 — Persistent evidence and runtime operation bodies

Retain certified membership evidence on the original heap object generation,
trace nominal roots and sweep with owner. Internal asTest/admits/narrow now
construct/consume the capability and preserve Option specialization and original
value identity. Shared semantic classifier projection validates exact canonical
TestOf<B> result recipes; runtime SubtypeOf/TestOf/Meta membership distinguishes
bound, class representation and testability. Final focused core 7/7, canonical
relation 24/24, cross-crate check passed. No source callable registration or
portable evidence transport yet; retain open status. See
docs/plans/matching-completion/journal/2026-12-01-persistent-runtime-test-carriers.md.

## 2026-12-01 — Compiler-owned carrier lowering, runtime-selected `is`, structural admission, and V37/V22 transport

Implemented canonical `CallableId` recognition and compiler-owned bytecode
lowering for `SubtypeOf<B>.asTest`, `TestOf<B>.admits(_)`, and `TestOf<B>.narrow(_)`,
acyclic carrier dispatch promotion (`ClassObject(C) -> Meta<C> -> TestOf<C> ->
SubtypeOf<C>`, `Type -> SubtypeOf<Any>`), checked runtime-selected `value is
target` / `value is not target` with positive-only upper-bound flow refinement
and left-to-right exactly-once operand execution, expanded `certify_total_target`
(tuples, open tuples, packs, open packs, closed/anonymous/general records without
parameter tails, and scalar/pure-structural `Exact` values with nominal GC root
retention), V37 semantic world transport (`CallableTypeTestClassificationV1::RuntimeCarrier`),
and V22 / ABI-12 executable artifact transport (4 carrier opcodes with wire,
semantic, viewer, and `result_carrier` validation).

Verification: `telos-compiler-artifact --lib` 51/51, `executable_image_codec_test`
1/1, `telos-semantic --lib` 25/25, focused `telos-semantic --test semantic` 38/38,
`telos-core --lib` 14/14, and source-denied `telos-core --test core` 4/4 passed.
Remaining open boundaries: `const native` static evaluation + static-to-runtime
`TestOf<B>` materialization, runtime-selected type patterns in `match`/`if let`,
behavioral/surface/applied/generic carrier admission, and broader workspace/
package certification. Keep ticket open. See
docs/plans/matching-completion/journal/2026-12-01-runtime-test-carrier-lowering-and-runtime-is.md.


## 2026-12-01 — Static admission, terminal outcomes, and checked type values

Bounded static testability now shares the enclosing budget and cancellation
token and resolves exact targets from their owning paired value store.
Closed unsupported targets return canonical Option.None; non-Boolean membership
outcomes are preserved. Checked type-form values and unbound type names can
be evaluated in ordinary value contexts. New focused admission regression
passed twice. Source-denied regression harness repaired; provider artifact
admission still fails on unsupported value-level type union in MIXED_SUB.
Full-Universe semantic fixture remains blocked at workspace publication with
SuppressedDependency. Static artifact carrier certification still requires
semantic import validation. Keep open; see
docs/plans/matching-completion/journal/2026-12-01-static-test-carrier-admission-and-type-values.md.

Final focused verification: static membership 17/17; terminal outcomes 3/3.

## 2026-12-01 — Checked const-native type union and provider publication

Implemented declaration-owned const-native type union, precise SubtypeOf
upper-bound propagation, proper-kind dispatch projection and native
conditional impl authority lookup. Semantic check and static membership
17/17 pass. Provider artifact now builds and publishes both Some(TestCarrier)
values and V37 runtime-selected pattern evidence. Consumer remains blocked
on imported DYNAMIC_BOX_OPT pattern owner/type evidence. Imported carrier
semantic certification is still outstanding. Keep ticket open.
See docs/plans/matching-completion/journal/2026-12-01-const-native-type-union.md.

Existing source-denied runtime carrier/is regression: 1/1 passed.

## 2026-12-01 — Source-denied carrier execution

Fixed applied generic type-value binding evidence and explicit Dynamic
argument reification. Combined source-denied integration now passes
all exact output assertions, existing runtime regression 1/1, strict/
reified recipe unit tests 3/3, membership 17/17. Semantic import carrier
certification and broader runtime bounds remain open.
See docs/plans/matching-completion/journal/2026-12-01-imported-carrier-materialization.md.

## 2026-12-01 — Independent semantic import certification

Extracted shared static testability, validated both semantic value graphs
against admitted structural contracts and authenticated dependency-prefix
authority, and guarded graph-only public APIs. Negative production import
regression passes for valid/forged rows, nested unsupported targets,
shared-store rollback and graph-only refusal. Combined source-denied
integration passed with certification enabled; shared budget and 17/17
static membership tests pass. Prior applied-origin root regression also
passed. Full-Universe overlay publication and wider runtime bounds remain
open. See docs/plans/matching-completion/journal/2026-12-01-semantic-test-carrier-certification.md.

## 2026-12-01 — Direct applied bounds and executable reification

Direct const/live wildcard applied carrier bounds pass source-denied
execution with admits/is/narrow output assertions. ReifyTypeForm, schema
23 / ABI 13, and package metadata-pool relocation implemented; old carrier
integration and new codec/operand regressions pass. General applied
reification and wider membership remain open.
See docs/plans/matching-completion/journal/2026-12-01-direct-applied-carrier-bounds.md.

## 2026-12-01 — General applied-type reification

Generalized nominal type-term reification (concrete, mixed, frame-grounded
templates), binding classifier evidence, checked class-side receiver
selection, and missing-recipe failure. Fresh canonical Universe build and
both source-denied carrier regressions pass; descriptor inspection verifies
actual arguments, and negative compilation rejects wrong bounds/implicit
TestOf conversion. Kernel missing-recipe unit passes. Broader total
membership remains outstanding. See
docs/plans/matching-completion/journal/2026-12-01-general-applied-type-reification.md.

## 2026-12-01 — Applied membership evidence boundary

Preserved unavailable outcomes for bare and erased generic specialization
evidence, and incomplete runtime subtype refutations. Kernel regression
and source-free integrations pass, including precise native/class
specializations. Concrete/mixed total admission remains deliberately refused
without all-subject representation evidence. Semantic session overlay
still fails with SuppressedDependency.
See docs/plans/matching-completion/journal/2026-12-01-applied-membership-evidence.md.

## 2026-12-01 — Semantic publication and early static formation

Original carrier-overlay SuppressedDependency resolved: a bare trait value
was recording a nonexistent nominal declaration shell. Track TraitHeader
and emit causal rejection instead; use valid uncertified Box<Int> in the
carrier refusal fixture. Full-Universe carrier and incremental trait
rejection/recovery integrations pass. Early constant demand and session
computed-key projection now supply hierarchy, declarations and mutable
canonical type-store authority; expanded carrier fixture and five existing
computed-key regressions pass. No extension of total generic admission.
See docs/plans/matching-completion/journal/2026-12-01-early-static-carrier-formation.md.

## 2026-12-01 — Portable checked callable descriptors

Added TypeValue operation (semantic schema V38 tag 30), distinct from
kinded-result TypeForm, through static lowering, evaluation, specialization,
root export and relocation. Codec and source-denied package chain pass.
Runtime conditional native type union in a callable still fails executable
compilation with ImplCallableMismatch; isolate direct descriptors in the
passing fixture. Static-definition value positions and generic frame
verification remain open.
See docs/plans/matching-completion/journal/2026-12-01-portable-static-type-values.md.

## 2026-12-01 — Executable proper-type union

Resolved conditional native union ImplCallableMismatch through exact checked
direct bilateral lowering to RuntimeTypeUnion (executable V24, ABI14).
Canonical normalization, VM descriptor reification without overlay cloning,
schema/stack validation and source-denied static/runtime union tests pass.
Three focused unit tests plus both portable static integration tests pass.
No new TestOf admission, dynamic operator or first-class operator support.
See docs/plans/matching-completion/journal/2026-12-01-executable-type-union.md.

## 2026-12-01 — Portable static-definition descriptor values

Value-result definition denotations use TypeValue; lexical value reads and
kinded TypeForm results are preserved. Checked descriptor arguments in
value-domain static applications supported in source and canonical
execution, with shared specialization and closedness validation.
Source-denied conditional/local/generic/forwarding descriptor integration
passes alongside the other portable static integrations (3/3). Existing
static-definition suite passes 15/15 after correcting stale const-data,
guest-fuel and closed-equivalence fixture contracts. Mixed kinded-body
value lanes, general computed arguments and definition Match remain open.
See docs/plans/matching-completion/journal/2026-12-01-static-definition-descriptor-values.md.

## 2026-12-01 — Position-sensitive operational lowering

Implemented explicit Value/Kinded consumer lanes in canonical definition
lowering. Verified source-denied mutable descriptor local, direct
membership subject and kinded results with multiple specializations;
15 existing semantic definition-body regressions pass. Opt-in canonical
program publication tracing exposes unresolved implicit kinded joins,
unreachable tail lowering and combined proof/membership conditions.
No schema change. See docs/plans/matching-completion/journal/2026-12-01-position-sensitive-static-lowering.md.

## 2026-12-01 — Static reachability and short-circuit authorization

Published checker-certified unreachable statement ranges in CheckedStaticBody
and semantic fingerprints; portable lowering skips unreachable tails
without treating missing analysis as evidence. Exact canonical Bool and/or
dispatch admitted. Source-denied combined proof/membership and
guaranteed-return fixtures pass; 3 fingerprint and 15 static body tests pass.
Implicit kinded joins, scoped iteration reachability and portable definition
matching remain open.
See docs/plans/matching-completion/journal/2026-12-01-static-reachability-short-circuit.md.

## 2026-12-02 — Kind-aware static conditional results

Added checker-local joined result-kind fact and shared static result
validation for implicit/explicit returns. Source-denied distinct conditional
results and nested returns pass. Existing 15 static-body tests, new
mixed-category negative regression and proof-escape regression pass.
General computed kinded arguments and definition matching remain open.
See docs/plans/matching-completion/journal/2026-12-02-static-kinded-conditional-joins.md.

## 2026-12-02 — Checkpoint C membership verification

Core membership 18/18, runtime_type_ 4/4 and relation 6/6 pass after
repairing synthetic fixture metadata authority. Confirmed carrier import
admission gate before publication. The full representation coverage
matrix, static/runtime admission alignment, source-denied structural
reification and exact-case metadata contract remain outstanding.
TASK-0458 remains open.
See docs/plans/matching-completion/journal/2026-12-02-checkpoint-c-runtime-reification-verification.md.

## 2026-12-02 — Representation and certification probes

R08 3/3 and R12 1/1 pass: native List specialization, existential wrapping,
exact native Option membership, keyed typed record remainder, and traversal
budget boundaries. Concrete applied and exact-case total admission remain
restricted. Static per-root ceiling must be aligned with runtime hard limit;
source-denied structural coverage and exact-case metadata schema remain open.
See matching-completion journal 2026-12-02-checkpoint-c-generated-variant-getter-authority.md.
