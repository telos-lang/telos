# Stable Tuples — implementation program

> [T0233 — Complete stable Tuple and Range qualification](../../../../tasks/open/lang.stable-tuples-qualification.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


**2026-12-19 candidate review.** The [entry report](../qualification/2026-12-19-b-entry/incident.md)
records ten passing source-denied Tuple and Range witnesses. The user approved
the candidate Tuple cutover. Classifier and membership tests now exercise
Tuple identity. See the [A2-08 decision request](../qualification/2026-12-19-b-entry/recursive-witness.md).

**2026-12-20 Workstream B (B6–B10), A2-08, and Workstream C closure.** B6 source-denied receipt
([2026-12-19-b6](../qualification/2026-12-19-b6/README.md)) passed 10/10
Tuple/Range witnesses. B8 landed the lazy `MetadataTuple`
non-materializing subtype check in `cea11f6a1` (P10/P11 counter test 1/1 and
5/5 covariant regressions). B9 release timing (`n = 20,000`) and matched
`runtime-counters` (`n = 1,000`) benchmarks are recorded under
[2026-12-19-b9](../qualification/2026-12-19-b9/README.md). Subsequently,
A2-08 recursive antecedent projection (`e03e117c5`) and Workstream C typed
interception fixes (`179025a0c`/`6b2b02c16`) closed the 11th strict witness
(`invocation_membership_survives_source_free_package_loading`), bringing the
strict V76 source-denied matrix to **11/11 PASS** at `23c48eff8`. **2026-12-20 G8 closure.** TDR-0111 link repair, `docs/spec/lang/**` Pack reconciliation (`573df4a86`, `validate_registry.py` 23 specs / 408 laws PASS), Spec 42 P01–P13 physical ledger (`1fa80a7b1`, `stable_tuple_g7` 2/2 PASS), V76 dual-mode `stable_tuples` corpus (4/4 PASS), Spec 43 G8 evidence manifest (`docs/workflow/plans/language/tuples/qualification/2026-12-20-g8/manifest.json`), and `qualify-source-denied.sh` (11/11 PASS) are complete.

**Status:** G1a–G1f focused-tested; full G1 release qualification open. G2a–G2a3 construction and Universe bootstrap focused-tested. G2a4 portable StaticConstant dependency evidence passed wire-profile and source-denied gates. G2a5 ordinary callable static-key demand and selective replay passed focused tests. G2a6 exact source-callable key acquisition, mixed-owner cycle rejection, nested source static-definition acquisition and bidirectional local value-domain execution frontier focused-tested (120/120 combined integration tests passed; semantic/core test targets type-check); V57 portable checked/executable callable application tables pass a nonempty round trip, five malformed-row rejection cases and local imported operational execution. Early immutable imported definition acquisition implemented and owner guard focused-tested (5 distinct semantic unit passes including adjacent regressions); core compilation restored for V59 open kinded lanes; late-invalid construction publication repaired and focused-tested (5 distinct semantic unit passes including adjacent lane/owner tests). G2a7 (V60 portable Tuple construction authority, Dynamic payload retention, rejected-inference fallback, computed-key downgrade, and V58/V59 full world decode/import) is focused-tested: Universe capture succeeds across `mutable_bag` and `range_map`, all 9 `stable_tuple_` core tests (including 3 source-denied package cases, rejected-inference compiled regression, and computed-key downgrade validation/reservation) pass, and V60/V58/V59 semantic/artifact tests pass. External callable execution and full cross-package/source-denied acquisition remain unqualified. General static-owner scheduling, kinded/assumed/family execution, diagnostic parity, dedicated executable fingerprint authority and source-denied execution remain open. Static Tuple construction evidence, value and residual portability and full G1 qualification remain open. G2b proper open Tuple solver shape and independent typed-tail inference pass all 65 inference integration tests; V59 open kinded lane capture/reassembly exists and passes focused normalization/solver checks; core lane traversal and relation reconstruction compile. Full kinded-lane runtime specialization, complete binder/rest adapters and full G2 acceptance remain open. Semantic lib-unit compilation repaired; 20 focused unit tests passed (including the previously blocked G2a4/G2a5 regressions). Full unit-suite qualification remains open.
**G3 status:** Concrete shared lookup/range calculus, proper lane members, total At, Element and Map implemented; strict nominal inhabitance, 13,464 production cases and scoped union artifact graph round trip focused-tested. Tranche A (R1–R5) complete: general dependency-ordered algebraic (`data` + `enum`) owner acquisition integrated into `TypeSignatureDependencyNode::Algebraic` in `session.rs`, retiring the restricted early data frontier; aliases, chained cross-module data declarations, generic headers, and trait headers now acquire current-revision inhabitance products with exact `DataDeclaration`/`EnumDeclaration` dependency edges, cycle classification, and pending-owner guard. Gate A passed (`algebraic_owner_scheduling` 6/6, `stable_tuple_g3` 8/8, `type_member` 86/86, `semantic::incremental::adts` 16/16 + 2 existing ignores, `generated_` 9/9, `coverage` 14/14, `stable_tuple_calculus` 5/5). Full G3 remains open: G2b open kinded binder/rest specialization (R6), remaining strict proof consumers/domains (R7), source-denied package qualification (R8), source fixtures (R9), performance/budget qualification (R10), and final certification (R11). See [initial G3](../../../../logs/planning/language/tuples/logs/2026-12-11-g3-shape-calculus.md), [strict authority](../../../../logs/planning/language/tuples/logs/2026-12-11-g3-authoritative-inhabitance.md), [source owner frontier](../../../../logs/planning/language/tuples/logs/2026-12-11-g3-source-owner-frontier.md), [owner scheduler baseline](../../../../logs/planning/language/tuples/logs/2026-12-11-g3-owner-scheduler-baseline.md), [owner scheduler](../../../../logs/planning/language/tuples/logs/2026-12-11-g3-owner-scheduler.md).

**Authority:** spec/00–43; implementation audit in ../scratch/implementation-architecture-verification.md.
**Scope:** compiler, Universe, VM, reflection, portable artifacts, migration, performance.
**Implementation records:** [logs](../../../../logs/planning/language/tuples/logs/README.md).

This is the high-level ST workstream roadmap and live disposition. Spec 00 owns normative direction, impl-spec/00 owns the delivery graph, and 40–43 own acceptance. The checklists below summarize those owners.

This plan is dependency-ordered. Correctness-first slices may land without
all performance work, but a mixed public authority (old Pack identity with
new unchecked Tuple evidence) must never be published. Each slice has a
semantic gate, executable tests and a rollback boundary. Only individually verified slices are reported as implemented; the full feature
is not asserted complete.

## 0. Baseline and decisions (blocking)

- Freeze exact branch/worktree and build provenance; inventory existing dirty
  changes, do not revert them. Capture source/Universe hash, artifact version
  and compiler binary identity when running production probes.
- Implement the settled abstract unbounded finite-shape policy (specs 02/25).
  Int is arbitrary precision; use BigInt comparisons, checked physical indexes
  and total-size arithmetic. Capacity is a resource boundary.
- Implement bottom-inhabitance, canonical Map and the distinction between
  Typed(Any)/Unconstrained declaration identity and equal admission bounds.
- Implement checked static-key demand and the source-owned exact signature /
  authenticated native result recipe baseline (specs 11/20/25). Extend native
  metadata if necessary; no incompatible public ABI may be published.
- Version compatibility windows explicitly; reject/rebuild incompatible historical proper Pack artifacts by default unless complete authorized migration is established under 31. No implicit
  Pack-vs-Tuple dual relation. Remove legacy Dynamic convenience multiplexors
  and integer get from the final API (spec 10).
- Create a Rust fixture adapter for existing language-neutral JSON (exact
  integer parse via decimal string/BigInt if JSON reader cannot retain it).
  Keep Python oracle separate; its finite atom model is not production
  subtype evidence. Additional production-only fixtures cover semantic
  diagnostics, effects, metadata corruption, representation and recipes.

Acceptance: verify the recorded target decisions against production architecture,
reproducible baseline tests, no scope ambiguity. Source audit does not satisfy
this gate.

## 1. Canonical shape and relation foundation (P0, ST-01)

Files:
- telos-semantic/src/types/{store,relation,environment,projection}.rs
- checker/context.rs deep type normalization
- telos-core/src/typing/{membership,relation,overlay,environment}.rs
- telos-type-meta/src/validate.rs, semantic artifact type import/export

Implement fallible canonical shape formation for untrusted inputs; label
uniqueness/order, proper type kind, independent remainder states, normalize
bottom tails and closed empty. Keep required bottom entries and separate
inhabitance evidence. Refactor ordered lane view to include Unit and borrow
contiguous prefixes rather than allocate two Vecs if proven worthwhile.
Use the existing relation reducer/cancellation/budget and canonical union
rather than a second relation engine. Fix Unconstrained/Typed(Any) bounds.

Align runtime ordered prefix membership with semantic relation **before**
introducing executable open-labeled fixed-slot access. Preserve membership
tri-state, runtime type environment, visible values and safe rooting. Fix
runtime reverse conversion of open Tuple to runtime refs, overlay ordering,
metadata base/scoped shape checks. Audit all direct interning bypasses.
Check actual integer/arity conversions and malformed shape error paths.

Acceptance:
- Unit subtype of all compatible empty-prefix open shapes, not a required
  fixed shape; Unit canonicalization on substitution/import.
- Both ordered labeled mismatch and closed reorder rejected by semantic and
  runtime relation/membership. Runtime test with Bool/String swapped prefix
  must not authorize String read.
- Typed(Any)/Unconstrained admission equivalence; bottom tail closure;
  fixed bottom remains uninhabited.
- All closed/open/scoped/legacy invalid metadata rejects before assertion;
  duplicate labels, ordering, improper kinds and checked size conversions.
- Existing Record relation and runtime membership behavior unchanged.
- Rust fixture adapter compares membership/subtype outcomes, including
  generated cases. No unchecked projection ships if parity fails.

## 2. Checked construction, canonical Symbol and static lane composition (P0, ST-02)

Files: checker/{expression,composition,iteration,declaration_signature}.rs;
telos-core/src/modules/semantic_lowering.rs; compiler/lib/expr.rs;
static_eval/machine.rs; shared canonical selector/Symbol encoder.

Replace flat Tuple expansion inference with checked per-entry contribution
plan. Conceptual product (names not normative):

    enum Contribution {
        Positional { value, ty },
        FixedLabel { canonical_symbol, value, ty },
        ComputedLabel { key, value, key_authority, ty },
        Expansion { mode, source, lane_shape, proof },
    }

Each lane independently accumulates required prefix then typed/symbolic
remainder. Preserve exact symbolic concatenations while possible; do not
collapse unknown lane length into one ordinary entry or append later fixed
entries before it. Validate computed key before value when required.
Fix expected component selection: use lane coordinate and canonical label
only where proved; tail expectations only when sound. Shared Symbol
encoding used by checker, static evaluator, compiler, runtime and artifacts.
No ad-hoc "name or None" encoding of unknown labels.

Acceptance: all construction fixtures, known and computed selector-shaped
Symbols, mode-specific expansion, Unit, open/mixed expansion, duplicate
runtime failure vs static diagnostic, contextual nested types, preserved
effects and source order. Failing input produces diagnostics not Rust panic.
Include source-level typed bound checks demonstrating that (*xs,42) cannot
be used as a guaranteed Int prefix.

## 3. Shared shape calculus and intrinsic type members (P0, ST-03)

Files: types/{projection,type_member,store,environment}.rs, checker/iteration.rs,
query control and semantic fingerprint/interning infrastructure.

Introduce reusable normalized Tuple shape access and lookup facts query.
Conceptual result:

    struct LookupFacts {
        payload: TypeId,
        presence: PresenceProof,
        slot: Option<TupleSlotCoordinate>,
    }
    enum LookupOutcome {
        Resolved(LookupFacts),
        Symbolic(DependentLookup),
        Uninhabited,
        Blocked(/* existing reason */),
        BudgetExceeded(/* existing report */),
        Cancelled,
        Invalid(/* diagnostic authority */),
    }

Use canonical TypeId plus exact static key and contract revision. For known
normalized shape, scan fixed/repeat segments forward or backward with
cardinality bounds; BigInt distance compared without lossy conversion.
Join candidates by store.union. Fixed slot only when unique required
component and guaranteed. For union recognized alternatives join payload,
combine presence and common coordinate under ordinary route authority;
do not conflate a union of payloads with a union of product shapes.

Update intrinsic public Positionals/Labeled kind to proper Type and migrate
Entries identity/retirement; keep try_project_closed_positionals/labeled
and symbolic lane helpers for kinded consumers. Normalize At to Never for
impossible, preserve symbolic dependencies for unresolved inputs; update
Element and Map, including bottom canonicalization. Use budget-aware
projection normalization, relation and cancellation; no second semantic
type lattice. The result type is invariant under optimizer flags.

Implement deterministic static Slice shape algorithm with valid integral
bounds: closed exact, whole/empty, fixed prefix/suffix, prefix removal,
otherwise canonical lane envelope. Use piecewise-affine bounds, not
enumeration proportional to endpoint; defer more expressive union synthesis.

Acceptance: oracle all domains plus actual TypeStore tests for At,
Positionals, Labeled, Element, Map; generic and union substitution;
large signed/BigInt keys; closed absent; unknown versus blocked/exhausted
outcomes; query-budget invariance and no numeric-magnitude allocation.
New Map/identity cases must be added (not covered by current oracle).
Test canonical substitution/import and all proper kind checks.

## 4. Typed callable and native result authority (P0, ST-04)

Files: checker/call.rs, dispatch.rs, checker/context.rs, static_body.rs,
static constant-demand machinery, core_surface identity/native registry,
packages/universe/src/tuple.telos, telos-native-meta/types and native
surface generation, telos-core native binding/semantic lowering.

Register exact canonical typed Tuple arm result-refinement contracts.
Resolve actual route and access first, check bound arguments, obtain
static key from normative checked evidence, refine before contextual
result check/publication. PreAnalyzed route arguments prevent duplicate
checking; keep residual route broad-site contract distinct from selected
expression type and runtime result recipe. Generic expected-result
constraints must consume symbolic projection or staged key demand.
No name-only special cases, no implicit refinement on erased callable
value, no late result mutation disconnected from publication.

Public source signatures as spec 10; ordinary source first/last return
Option<At<0/-1>> via self.at. Direct native rows keyed by PrimitiveKey
(owner, side, selector, arm), exact source contract or authenticated
dependent ABI erasure. Native metadata projection support may be expanded
if necessary; verify generated registry matches intended typed arms.
Do not invent a new overload system.

Native at/get consume checked specialized result recipe and construct
proper Option specialization using existing ADT mechanisms (including
None), not broad wrap_some and relabel. Reuse RuntimeTestAsTest
result-carrier recipe pattern where practical; actual source/native
binding and runtime context availability must be proven. For erased
calls use broad declared result contract. Use canonical Range normalization
and failure semantics. Preserve typed default/fallback policy explicitly.
Qualify labelAt nonnegative behavior. Migrate rawFromList consumers before
removal; update Universe authority, native surface, package compatibility.

Acceptance:
- Known and unknown Int/Symbol/Range keys infer expected result under
  optimization off/on, first/last generic body checks, Option<Never> None.
- Source known impossible raising key diagnostic; generic later impossible
  preserves runtime raise, dynamic key preserves IndexError/KeyError.
- Side-effecting receiver/key evaluated once and in order even folded.
- Exact callable selection, user-defined same selector not specialized,
  erased callable returns broad contract, union/route coverage preserved.
- Reified Option exactness on Some/None/nested Option and type reflection;
  imported generic recipes, source-free artifact, no forged result metadata.
- Static key required demand exhausted -> diagnostic, not widening;
  runtime immutable or optimizer-only constant not semantic static key.

## 5. Structural dot resolution and executable lowering (P0, ST-05)

Files: telos-ast lexer/parser/AST/structural_hash, self-hosted parser,
checker/expression.rs and associated.rs, semantic analysis/artifact/fingerprint
side tables, telos-core modules/semantic_lowering.rs, compiler/lib/{expr,
associated,product_opt}.rs, bytecode, VM, artifact instruction/validate.

Implement distinct ordinal key and lexical context; all named-only
AST consumers audited. Use checked source coordinate limits. Named Tuple
fallback only after definitive behavioral miss; record declaration/conditional
negative dependency. Ambiguous/inaccessible/unknown/dynamic terminal
cannot become structural fallback. Dot legality consumes ST-03 guaranteed
fixed slot, not merely At payload. Record behavior unchanged.

Publish owner form, lane-relative slot, payload and authenticated resolution.
Canonical projection fingerprint omits spelling; site proof retains named
behavioral miss. Explicit specialized at/get/subscript retains callable
identity, key, result, presence and optional slot proof; never replace
semantic product with dot. Extend portable products, roots, import/export,
relocation, verifier and dependency schema. Lower to virtual scalar read,
fixed Tuple slot or checked/guaranteed variable lookup as appropriate.
Use checked operand width, validated executable authority and defensive
VM checks. No unsafe u32-to-u16 cast.

Acceptance: lexical .5 versus t.0 including newline and parser consumers,
invalid/indeterminate dot diagnostics, same payload/different slot rejection,
union common-coordinate proof, getter collision and inaccessible/ambiguous
behavior, incremental addition of getter invalidates named site,
source-free imported proof and forged slot rejection, no ordinary Invoke
for valid dot, no runtime label search for fixed coordinate. Tests on
boundary operands above 65535, checked conversion failure. Root/view
relative access parity once ST-07 view available.

## 6. Proper Pack retirement and argument/static migration (P0, ST-06)

Files: semantic store/type formation/row/rest/call/associated/inference,
Universe pack aliases and callers, VM dispatch/builder, static value and
residual store, metadata/reflection/artifact adapters.
Separate private symbolic lane representation from public value domain.
Migrate rest-value contracts and admission relation to Tuple/Unit (do not
delete TypePack inference machinery). First correctness baseline materialize
Tuple for rest; fixed calls retain stack window and InvocationLayout.
Builder still private, with checked reservation/fill and visible expansion.
Move static backing/view model from Pack to Tuple, including typed
construction/evaluation and budgets. Preserve source evaluation order
and static backing dependency closure. Migrate APIs, reflection shape and
all recipe consumers; old compatibility forms canonicalize before
semantic hashing and dispatch. Artifact versioning and source-free tests
are mandatory before deleting proper Pack nodes.

Acceptance: no new public Pack identity in canonical producer paths,
all empty values Unit, positional/labeled/complete/split rest, forwarding
and generic type lanes, labeled static construction/expansion and static
view parity, imported compatibility artifacts correctly canonicalized
or rejected, fixed call allocation unchanged. Do not claim complete
removal from absence of the string "Pack": private type-lane IR allowed.

## 7. Runtime root/view and allocation improvements (P1, ST-07)

Files: heap/{tuple,pack}, product/{mod,shape,view,layout}, primitives,
GC/exactness/hash/iteration/typing. Introduce compact distinct view
payload over ultimate root, checked lane range composition, Unit empty.
Carrier-neutral read API; pure borrow fast path for root/view and
non-borrowing metadata-compatible API for reentrant reification.
Convert lane projection and range operations from copy/rebuild to O(1)
view. Reuse shape label index across views; validate visible interval.
GC traces backing; hidden values excluded from shape/equality/hash.
Virtual products retain semantic shape, materialize only at necessary
lifetime/ABI boundary. Scope dense storage layout proof separately.
Keep runtime type recipes visible-shape correct.

Acceptance: no per-view tax in root, zero-copy lane/range view, direct
ultimate-root normalization, visible coordinate/hidden label rejection,
GC stress, equality/hash/exactness/runtime type parity. Use allocation
and operation counters; benchmark fixed root cost and large labeled shapes.

## 8. Reflection shape and lazy/fused representations (P1, ST-08)

Files: Universe reflection type descriptors, descriptor_plan/materialize/
project, metadata type nodes, overlay/environment, optimizer and VM kernels.
Complete Tuple descriptor shape before removing Pack descriptor; base,
scoped and overlay round trips including labels/tails/Unit. Reflect
normalized proper shape; unresolved symbolic lane fails explicitly.
Reflection sequences become ordinary Tuple types. Then lazy metadata
carrier using committed pool/overlay/owned snapshot authority, correct
acquisition validation and failure timing; fallback dense when unable to
prove. Do not retain borrowed transient plan or uncommitted transaction ID.
Fuse canonical consumer with producer only under checked authority and
effect/escape proof. A typed reflection sequence may be open; constant
index does not guarantee presence. Reify only selected elements, Option
contract preserved, visible view bounds and snapshot identity.

Acceptance: labeled/open Tuple descriptor round trips, exact reflected
arguments including source-free artifacts, no eager nested reification
for qualified size/slice, one element for index, snapshot world changes
do not alter acquired values, malformed metadata error timing parity,
GC ownership and no hidden Pack identity.

## 9. Qualified physical specialization and final qualification (P1/P2, ST-09)

Spec 12 owns the minimum catalog; 42 P01–P13 own mandatory positive physical witnesses. Additional specialization remains optional. Extend intrinsic catalog with distinct safe/raising operation identities,
binary fast shape, checked representation coverage, recipe-aware result
wrapping, guarded fallback for BigInt/metadata. Add scalar replacement,
virtual rest windows/forwarding and metadata fusion incrementally.
Escape promotion, reentry/fibers/GC and nested virtual materialization
are qualification gates, not assumptions. Measure with perf-observability
counters (avoided invocation, root/view allocation, reifications, materialization
reason), compare baseline and optimized release binaries with exact provenance.
No mandatory type precision or diagnostic changes under optimizer toggles.

Final acceptance across all slices:
- independent Python oracle + Rust direct semantic differential tests;
- source-level Telos positive/negative compile fixtures with inferred type
  assertions and diagnostics; runtime execution for all carrier forms;
- static/runtime parity and source-free metadata/executable artifact
  round trips, malformed/forged proofs fail closed;
- clean canonical authority graph (one public Tuple/Unit identity, no
  Pack proper type/value emission); compatibility version gate;
- allocation/counter-qualified performance, no fixed-call regression,
  O(1) root/view access and slice creation, no needless reflection reification;
- all language-wide docs updated/superseded, acceptance results recorded.

## Ordering and gates

ST-01 and ST-02 are immediate blockers. ST-03 may be developed in parallel
on a normalized shape interface, but cannot publish authoritative results
until formation/relation qualification. ST-04 and ST-05 share ST-03;
typed result and structural paths are separate semantic identities.
ST-06 migrates consumers in vertical slices and removes public Pack
identity only after static/runtime/reflection compatibility is proven.
ST-07/08 representation work may start behind internal gates, not require
premature public carrier publication. ST-09 is optimization after correctness.
Complete reflection descriptor migration is a prerequisite for the relevant
Pack deletion gate in ST-06; lazy/fused representation is not.

The source audit recommends beginning with ordered runtime membership,
Unit/open relation and canonical shape formation (ST-01), then construction
inference (ST-02), rather than immediately renaming Pack or changing
Universe signatures. This ordering prevents a precise-looking type from
becoming authority for an unsound read.
