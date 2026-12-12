# Stable Tuples — implementation-grounded architecture verification

**Scope:** specs 00–25, current Rust/Universe worktree, source inspection and independent oracle.
**Branch:** feat/const-data
**HEAD:** c444b3e7670cf6b76e9f4fe9971f90b818411355
**Status:** architecture audit / implementation requirements, not production qualification.

The worktree is dirty (including AST, parser, checker and artifact files); findings refer
to the inspected working files, not necessarily the committed HEAD. Existing
changes are not overwritten. No Archon compiler build or Telos execution was
performed: the independent Python suite is not a production regression test.
Earlier reconciliation records are in scratch/ (renamed from raw/ before this pass).
Read this audit together with implementation/README.md. Historical source line
numbers are navigational anchors and will drift as implementation proceeds.

## Executive conclusion

The end-state is feasible without replacing the compiler's core type system,
dispatch framework, static-value store, or VM product subsystem. The existing
architecture provides most of the representation primitives and authority
mechanisms needed. It does **not** currently implement the reconciled semantic
contracts. The most dangerous boundary is inconsistent ordered-product evidence
between semantic checking and runtime membership. Do not ship direct open-lane
projection until that boundary, formation, artifact validation, and result typing
are all qualified.

Evidence classification:
- **Present:** inspected code implements relevant capability, not the entire target.
- **Partial:** existing abstraction can be reused, but contract is missing.
- **Defect:** source directly exposes a mismatch with the draft contract.
- **Open:** design/qualification still required; no source-executed repro claimed.

## A. Type formation, subtyping and algebra (00–05, 24–25)

### A1. One proper shape is architecturally viable — present/partial

Source: telos-semantic/src/types/store.rs:55–113, 2467–2550, 2957–3024.
TupleType and PackType contain the same required entries and independent
AnonymousTupleRemainder cases. TupleTypeElement is shared via alias.
open_tuple already normalizes a genuinely closed empty shape to Unit;
open_pack deliberately does not. tuple_from_packs normalizes two concrete
internal lane terms to Tuple, otherwise retains TupleFromPacks.

Requirements:
- Keep canonical proper Tuple identity plus efficient Unit node. Preserve
  internal TypePack/LabeledTypePack/CompleteTypePack and concatenation terms.
- Split proper-Tuple lane projections from internal kinded lane projection
  helpers. Changing project_positionals/project_labeled to return proper
  Tuple indiscriminately breaks type application and generic inference.
- Make checked shape construction fallible at untrusted source/artifact
  boundaries. open_tuple currently asserts proper kinds, unique labels and
  lane order. It is not safe to let malformed external evidence reach it.
- Route every construction, import and substitution through canonical
  normalization, including bottom tails. Do not just patch open_tuple:
  checker/context.rs:4187–4208 deep static type application normalization
  rewrites only fixed entries and directly calls intern_with_kind on Tuple;
  it bypasses canonicalization and omits remainder normalization.
  types/environment.rs:444 and types/projection.rs:441 already use open_tuple.
  Audit other interner/import paths rather than assume one constructor suffices.

### A2. Ordered semantic relation — present, with important defects

Source: telos-semantic/src/types/relation.rs:775–889, 1048–1058,
1352–1390, 1560–1598. check_ordered_product_subtype already compares each
required entry at the same lane coordinate, rejects a source prefix deficit,
checks surplus fixed entries against target remainder, and relates typed
tails. It uses RelationReducer, memoization, QueryBudget and cancellation.

Three delta cases:
1. Unit is canonical empty Tuple, but the relation only directly matches
   Unit/Unit, not Unit/open Tuple. The general unmatched branch refutes.
   Route Unit through an empty closed ordered-product view, including
   callable rest domains and runtime relation adapters. Qualify with
   Unit <: (*: Int), Unit <: (**: Int), Unit <: (***: Any).
2. ordered_lane_shape_compatible explicitly rejects (Unconstrained, Typed(_)),
   including Typed(Any). The draft preserves distinct reflected states but
   gives them equal membership bounds. Normalize their relation bounds to
   Any without merging reflection identity. Also close Typed(Never).
3. The blanket bottom rule only checks sub == store.never(); it is not a
   proof that a Tuple containing a required Never is globally treated as
   uninhabited. Decide and implement scoped inhabitance reasoning without
   silently deleting fixed entries or conflating type identity with value
   domain. The current proposal requires bottom-like relation semantics for
   proven uninhabited source; decide how far the generic relation should
   recognize such products. Unknown inhabitance is not bottom.

Existing store.union (store.rs:3431) flattens, deduplicates, absorbs Any and
drops Never, but does not perform arbitrary subtype absorption. "Least upper
bound" in the spec must mean canonical union/join in the implemented algebra,
not a globally minimal nominal supertype synthesized by unbounded relation
queries. The projection query should use canonical union and preserve blocked
outcomes; do not introduce a second join system.

### A3. At, Element, Map and lane projections — partial

Source: types/type_member.rs:302–310, 1051–1057;
types/projection.rs:1353–1410, 1463–1626.
- Intrinsic owner/selector/result-kind authority already exists; TupleAt
  takes a static exact integer through exact_int_value and BigInt.
- TuplePositionals/Labeled currently return pack kinds and leave open
  projections symbolic. Entries returns CompleteTypePack.
- TupleElement joins fixed/typed remainder payloads, but an Unconstrained
  tail returns Symbolic; no explicit inhabitedness check.
- TupleAt uses TupleIndex::{Entry,Undetermined,OutOfBounds}. It only
  addresses proven fixed entries; it returns Symbolic on concrete
  open-shape variation and InternalFailure on a closed absent key.
- TupleMap uses map_structural_payload and normalizes application;
  it maps typed tails but leaves Unconstrained symbolic. Input bottom
  tails are not canonically closed today.
- Intrinsic subject handling recognizes Unit, Tuple and resolved
  TupleFromPacks, not arbitrary union subjects in that branch. Verify
  ordinary type-member authority on union/generic receivers, then
  distribute the operation where legal.

Requirement: one budgeted, reusable semantic lookup/shape operation that
returns canonical payload, explicit proof status and optional fixed lane
slot; use it from the intrinsic normalizer and checker. Distinguish known
conditional from unresolved, exhausted, cancelled and uninhabited. Use
normalization and query-control infrastructure, not an AST-only type trick.
Cache on canonical receiver/key and contract revision; do not cache incomplete
facts as exact. Keep type member selector Subscript alias if legacy callers
need it during migration; final public policy requires explicit qualification.

### A4. Arbitrary precision Int and finite representation — critical qualification

Source: telos-core/src/value/mod.rs:29, 455–497;
telos-core/src/primitive/index.rs:19–73;
telos-core/src/product/shape.rs:27–44;
telos-core/src/product/mod.rs:210–250;
types/projection.rs:1365–1392.
Int includes heap-backed BigInt, not just immediate i64. The shared runtime
normalizer treats LargeInt as OutOfRange and casts length to i64; the current
At normalizer converts absolute distance to usize and, on conversion failure,
returns Undetermined for open shapes. Tuple shape counts and layout coordinates
are u32. finish_tuple casts lengths and logical indexes to u32; total_len
adds positional count and label length; layout word offsets check overflow.
Some construction limits are therefore implicit and unchecked.

The abstract unbounded-tail oracle and the runtime finite capacity are not
the same model. Specify a portable semantic total-arity limit, or explicitly
keep abstract typing conservative where machine capacity refutes possible
inhabitants. Do not call abstract Conditional exact under a finite bound.
If a limit M is part of the language contract, an index distance >= M is
Impossible even on open shapes, and candidate reachability must account for
the shared total budget and fixed counts. If the limit is only an
implementation resource constraint, retain the abstract bound but preserve
runtime OutOfRange and do not claim physical possibility or remove checks
without proof. Avoid narrowing BigInt before classification; handle sign,
distance and arity comparisons directly; no work proportional to key magnitude.
Choose and ratify this policy before declaring the open-index presence
contract completely qualified. Separate invocation selector limits, static
resource limits, bytecode operand width and value arity limits.

The existing fixture JSON generated through JS rounded signed i64 extrema.
Corrected the keys/endpoints using Python integer serialization and added
three arbitrary-precision cases (two closed, one explicitly abstract open).
The independent suite now passes 4,187 cases; this is not a finite-cap proof.

## B. Construction and contextual inference (01–03, 18, 20)

### B1. Open Tuple expansion silently loses shape — critical defect

Source: telos-semantic/src/checker/composition.rs:92–110;
checker/expression.rs:4266–4357.
project_tuple_elements returns only tuple.elements (fixed entries) for any
Tuple, including open shapes. synthesize_tuple_literal appends those entries
and ends by calling store.tuple (closed). It does not apply expansion mode
when extracting those components. Unit is not an accepted branch in
project_tuple_elements. Error path appends one unlabeled blocker.
This is not merely lack of precision; it can create a closed inferred shape
that does not bound the runtime construction. For xs: (*: String),
(*xs,42) cannot infer (Int,) or (Int,*: String).

Replace the flat helper in this use with an authenticated lane contribution
product preserving fixed entries, both remainder states, expansion mode,
symbolic terms, and causal evidence. Preserve exact symbolic concatenation
when representable; otherwise use prefix-safe widening independently by lane.
Do not globally change pattern-destructuring callers of the flat helper
without reviewing their distinct arity contracts.

### B2. Computed/static Symbol and contextual expected typing — critical defect

Source: checker/expression.rs:4282–4292, 4359–4394;
telos-core/src/modules/semantic_lowering.rs:7772, 7892, 8322;
telos-core/src/compiler/lib/expr.rs:4270;
telos-semantic/src/static_eval/machine.rs:9670.
product_label_name strips selector shape, returns None for subscript and
computed labels. Labeled branch checks value but does not evaluate/analyze
the computed key there. The expected-component helper searches a label by
name then falls back to an unrelated flat index; for open positional lanes,
labeled prefix offsets are not total-order fixed. A wrong expected type
can mis-infer nested literals or accept invalid key evidence.

Introduce shared exact Symbol encoder (canonical selector grammar in
telos-common), checked computed-key classification and per-entry
construction evidence. Dynamic key contributes exactly one runtime label
but an open bound. Preserve label-before-value validation and effects;
known duplicate is a diagnostic, runtime duplicate is a construction
failure; never assert/panic. Contextual expectation only from proven
same-lane coordinate or sound remainder bound; do not use missing label
as a positional fallback. Verify Unit expansion, each mode, mixed shapes,
Record/Map admissibility and symbolic expansion separately.

## C. Dot resolution and callable checking (06–13, 25)

### C1. Parser/structural property evidence — partial

Source: telos-ast/src/ast.rs:3713 (String property), parser.rs:11536
(parse_property_name), structural_hash.rs:1901;
telos-semantic/src/checker/expression.rs:8890–9045;
checker/associated.rs:33–65.
Current closed Record/Pack paths publish DataExpansionField with logical_index
before ordinary getter resolution. No equivalent Tuple path. AST named-only
property consumers must be audited (setter rewrite, call parsing, path
extraction, source index, interpolation, both Rust and self-hosted parser).
Implement ordinal as a separate key/node and lexical context distinction;
do not stringify numeric ordinals. Source ordinal width must be checked
against the admitted language coordinate domain, not unchecked u32 cast.

For named access, keep Record's existing policy; Tuple fallback after
definitive missing resolution only. Current ResolvedDispatchResult
(dispatch.rs:337) has Found, Ambiguous, Missing{visited_owners},
TraitTerminal and Dynamic. Found can be inaccessible; apply_resolved_callable
reports that. context.rs:7032–7140 records consumed signatures and
declaration-surface dependencies for Found/Ambiguous/Missing and handles
conditional lookup. This is an existing path for negative behavioral
dependencies. But Missing with empty visited owners can also arise when no
dispatch owner is available (context.rs:7013). A raw Missing is not enough:
prove recognized Tuple, complete/available surface resolution and absence,
especially for union/generic evidence. Preserve terminal states.

Extend AssociatedResolutionKind with owner-qualified lane coordinate and
value type or a dedicated checked product. Keep named-site miss evidence
and dependencies outside canonical slot fingerprint. No synthetic CallableId.

### C2. Mandatory static refinement — partial, central integration task

Source: checker/call.rs:69–86, 770–815, 1805–1935, 6105–6152,
6232–6420, 6577–6795. CallableApplicationTarget already carries exact
callable/InvocationTargetId, authority, receiver specialization and
access-denied state. apply_non_generic_callable binds arguments, checks
them, stores analyzed arguments, then derive_fixed_return. apply_route_call
analyzes once, selects exact typed arm or residual route, passes
PreAnalyzed arguments to the selected call. It deliberately separates the
selected expression result from the broad site contract used by CheckSuperSite.
Generic application consumes expected result during inference.
apply_resolved_callable normalizes result after inner application/publication.

Therefore do not add a late result.knowledge map in the outer wrapper:
that can leave route-site contracts, inference, publication, local rigid
evidence and native ABI out of sync. Introduce checked canonical result
refinement at the inner bound-argument/result formation boundary; for
generic calls seed dependent result constraints after relevant key proof,
and preserve selected arm versus residual dispatch obligations. If a
contextual expected result is used before static key proof, schedule the
proof as a constraint instead of changing overload rules.
Use a small exact-operation registry keyed by canonical declaration,
dispatch side, selector/typed arm and authenticated signature revision.
Do not specialize user-defined at/get or erased callable values just by name.

The checker already has static expression demand machinery
(checker/static_body.rs:179–254) with Ready/Awaiting/Invalid. Existing
exact_int_value handles type-level static arguments; computed Record key
facts (checker/context.rs:843,1100) provide precedent for static demand.
These are building blocks, not proof of a ready general static-expression
lookup-key API. Reuse checked-expression/static evaluator products and
dependencies; avoid recursive checker/evaluator cycles. Define required
static-key classification (literal, unary, const, runtime, blocked,
invalid, exhausted), and propagate terminal states distinctly. Evaluate
operands once in source order in generated code. No optimization-only
constant changes inferred type or adds a compile error after generic
checking. Explicit safe absence is valid; raising static absence is a
checking diagnostic under spec 25.

### C3. Typed native arms and Option — feasible, missing contract plumbing

Source: packages/universe/src/tuple.telos:35–130,204–245;
telos-core/src/primitive/tuple.rs;
telos-native-meta/src/types.rs:30–56;
telos-native-meta/src/primitive.rs:122–145;
telos-native-surface-gen/src/main.rs:78–104.
Universe currently exposes pack-kind projections, raw native wrappers,
Dynamic get/subscript multiplexer, broad first/last.
PrimitiveKey already has an exact typed-arm label with binding by exact
signature, and the generator keys owner/side/selector/arm. No new
overload-dispatch model is needed. TypeExprSpec has no general associated
projection and only limited Tuple rest metadata (plus OpenCompletePack).
Independent open lane result and dependent Option projections cannot be
fully described in existing native metadata as written.

Choose source-owned exact contract plus authenticated erased native ABI
(preferred first implementation, provided existing binder proves it),
or extend metadata with dependent terms and lane remainders. If exact arm
matching cannot discriminate erased dependent rows, extend binding proof;
do not use wildcard result metadata to silently match arbitrary signatures.
Regenerate native surface, remove raw wrappers only after consumers migrate
(e.g. rawFromList bridge, TupleZipIter, Bytes).

Option is **actually reified**, not a hypothetical concern:
telos-core/src/vm/adt.rs:801–855, 925–942, 1037–1074 supports
RuntimeSumSpecializationId, specialized None and nested Some carriers.
vm/exactness.rs:369 distinguishes None specializations.
typing/membership.rs:2465–2480 test_option_result constructs exact
Option<payload_type> from a supplied RuntimeTypeRef, not payload inference.
modules/semantic_lowering.rs:4403–4421 already projects checked result
carrier recipes for RuntimeTestAsTest; 5000–5024 projects proven call
site result recipes. Reuse the authenticated recipe pattern, extract a
shared Option construction kernel, and carry exact result authority into
the native and optimized execution paths (without treating ordinary
boundary-contract broadening as result narrowing). Prove that Some
payload conforms; instantiate a symbolic At recipe in the correct generic
environment; preserve nested Some and None exactness. Do not assign a
different runtime TypeId to a broadly constructed Option. Qualify union
Option normalization/variance independently.

Range source currently invokes Range.rawSliceBounds and raises its errors;
a direct native Range arm must reuse the same semantic normalization
authority, not implement a divergent clone or silently coerce invalid
bounds. Either share a canonical native normalization kernel with Range
or retain certified source composition until that authority exists.
labelAt deliberately changes the existing negative-index behavior;
qualify diagnostics and compatibility.

## D. Runtime membership, slots and artifacts (08–09, 14–16, 24)

### D1. Ordered runtime membership is incompatible — release blocker

Source: telos-core/src/typing/membership.rs:542–625
(check_structural_product), 1135–1165 (overlay Tuple/OpenTuple).
Current code verifies fixed labeled names anywhere using any/find and
checks tail by filtering out fixed names. It treats labeled membership
like an unordered Record. It also copies actual positionals and labeled
entries into Vecs. Semantic relation compares the ordered prefix.

Counterexample (types chosen different so slot corruption is observable):
  actual = (ready: Bool, name: String)
  target = (name: String, **: Bool)
Current labeled membership finds name anywhere and verifies ready against
tail Bool; the draft semantic subtype relation rejects the actual shape.
A successful runtime narrowing to target followed by Labeled(0) would
read Bool while promising String. Closed reordered shapes are also
incorrectly accepted. This is a source-derived counterexample; no VM
probe was executed.

Fix common Tuple product membership to compare counts, prefix labels and
payloads at their actual lane indices, then check contiguous surplus
suffix. Preserve tri-state Member/NotMember/Unavailable and reentrant
reification/rooting. Keep Record separate. Apply to both base and overlay
type paths, and compatibility Pack semantics only at migration boundary.
Runtime relation adapter reuses semantic TypeStore; open Tuple conversion
back to runtime currently returns None (typing/relation.rs:2918–2932).
Audit runtime generic inference and all type-recipe conversions so open
Tuple result templates can actually be reified. Validate Unit membership
and type relation parity before unchecked projection.

### D2. Physical representations — strong reuse, not drop-in alias

Source: telos-core/src/product/view.rs:1–75,168–188,220+;
product/mod.rs:210–252,348–382; primitive/tuple.rs;
heap/tuple.rs, heap/pack.rs.
TupleView handles Unit/root, owns no view range state. values/positionals/
labeled_entries allocate Vec; get_label scans shared shape. Pack slice
finalizer composes lane ranges directly against root and returns EmptyPack.
Reuse range model with Unit and checked offsets; do not transplant per-view
fields onto every root. Ordinary borrowed TupleView cannot reify metadata
with &mut VM while retaining heap borrows; introduce a non-borrowing,
authenticated source handle or staged read/reification protocol for that
carrier. Keep root/view pure non-reentrant path fast. ProductShape new
checks uniqueness by scanning all earlier labels (quadratic); finalization
also checks unique. Audit duplicate validation once at trustworthy boundary
and measure large labeled shape cost; no per-value hash index by default.

### D3. Executable proof schema — missing

Source: telos-core/src/modules/semantic_lowering.rs:347,9859;
compiler/lib/associated.rs:466–468; compiler/lib/expr.rs:1968–1976;
bytecode.rs:976; vm/dispatch.rs:5476; artifact/validate.rs:4507.
Existing DataExpansionField lowers u32 logical index via unchecked as u16
to GetDataProductSlot. The stack-effect verifier groups it with other
one-in/one-out reads; this alone is not authenticated Tuple proof.
Add lane-relative op/operand schema with checked width and explicit
owner/result authority; validator must validate imported semantic site
and executable correspondence (or guard checked read if proof unavailable).
Do not infer executable type trust from bytecode spelling. Update all
opcode tables, encoding, decode/materialization, stack effects, disassembler,
optimizer and source-free artifact tests.

Semantic publication touches checker/analysis.rs:1001; artifact/export.rs:
3405–3459, artifact/import.rs:6182, artifact/roots.rs:1140,
db/fingerprint.rs:3408 and phase_evidence.rs:513. New checked lookup
products need roots, relocation, equality, fingerprinting, owner validity,
source-site identity, incremental negative dependencies and export/import.
Do not serialize local TypeIds as stable identities.

### D4. Metadata validation — critical prepublication gap

Source: telos-type-meta/src/validate.rs:1552,1841,2055,2500.
Closed Tuple and scoped Tuple branches check topological references and
nonoptional entries, not all proper-kind/label uniqueness/lane-order
invariants. Open branches check proper node/element/tail kinds but omit
order/duplicate validation. Apply a common shape validator to all four,
and legacy Pack decode, before semantic assertions. Distinguish malformed
metadata from valid uninhabited type. Validate typed tail canonicalization
and Unit identity. overlay.rs:258 sorts Pack/OpenPack labels; bypass that
sort and reject compatibility data with lost original order if no
authenticated recovery exists. Version affected semantic and executable
schemas; do not reinterpret old opcodes silently.

## E. Variadics, invocation, private assembly (03, 17–18)

Source: types/store.rs:2826 is_structural_rest_lane_operand recognizes
proper Pack/PackFromPacks plus abstract pack bound. types/relation.rs:891+
callable_rest_capture_domain builds open_pack; declared_argument_pack
decomposes Pack; types/row.rs:253,395,534 matches Pack. checker/call.rs:
1485,1499,1591 uses whole-pack forwarding; declaration_signature.rs:1080
screens pack-top bounds; declaration.rs:394 handles rest lanes.
These are semantic uses, not cosmetic names. Migrate rest value domains
to proper Tuple/Unit while preserving private call-domain terms, selector
constraints, RestValueKindRef::{Element,Lane,Unconstrained}, exact
symbolic correlations and setter lane. Separate public projection kinds
from private type-lane IR.

Current telos-core/src/method/mod.rs:74 RestLayout::accepts checks exact
labels for positional rest and starts_with for labeled/split/complete.
vm/dispatch.rs:515–580 captures residual suffix and currently materializes
Pack. Correctness baseline replace with Tuple/Unit; fixed calls still use
InvocationLayout and ArgumentView. Virtual capture later requires stable
frame identity, GC roots, no raw Vec borrow across stack growth, lifetime
promotion before escape, and exact checked residual slot mapping.
Private ArgumentPackBuilder stays private, mutable and rooted. Audit
FinishPack/FinishTuplePack/InvokePack compatibility separately; do not
replace fixed invocation transport with a Tuple allocation.

## F. Static store and evaluation (19–20)

Source: telos-semantic/src/static_value/store.rs:170,177,381,1096,
1336,1431,1671,2174; static_eval/machine.rs:3763,4417,9611,9670;
static_eval/residual.rs:465,484; static_eval/value_cost.rs:164,217,227.
Static Tuple currently flat; Pack has immutable backing and ranges.
Static evaluator rejects labeled and expanded Tuple literal entries.
Reuse richer Pack backing under Tuple identity, preserve Unit, visible
semantic child/content hash and whole backing relocation dependencies
(or compact at export). Migrate residual construction plans, exact
Symbol normalization, checked operation authority and static iteration.
Static at/get must produce correctly typed Option; runtime error/None
parity, budget/cancellation and effect timing required. Add checked
construction plan first; do not let static evaluator invent expansion
admission. Separate backing O(1) view operation from actual semantic
type normalization costs. Static call support and static intrinsic
registration for the new native arms require implementation probes.

## G. Reflection and optimization (21–23)

Source: telos-core/src/typing/descriptor_materialize.rs:605–712,
1254–1259,1601; descriptor_project.rs:187; typing/environment.rs:1071+
and :1580+; packages/universe/src/reflect/type_descriptor.telos
(verify exact source names in implementation phase).
Current runtime descriptor planner explicitly rejects labeled Tuple and
OpenTuple; Pack is shape capable. Migrate shape/label/tail descriptor
algebra before removing Pack. Ensure base/scoped/overlay/reflection
round trips preserve canonical Unit, required bottom entries, closed
bottom tails, distinct Typed(Any)/Unconstrained descriptor state and
exact Symbol order. An unresolved TupleFromPacks remains unsupported
or represented exactly, never disguised as an open homogeneous tail.
Reflection sequence value type is ordinary Tuple, not the descriptor
type it describes. Lazy views only after committed immutable metadata
ownership, snapshot validation and error timing qualification.

Runtime reflection materializer currently builds descriptor vectors eagerly.
Stage lazy metadata carriers and fusion after correctness, not as
prerequisite for all Tuple semantics. Existing virtual optimizer:
telos-core/src/compiler/lib/product_opt.rs:29,213,487,1039,1473,
VirtualProductKind::Tuple already supports eligible virtual root products.
Extend slot paths, view/metadata/rest provenance and materialization
recipes; never use semantic type precision alone as unboxed storage proof.
Runtime intrinsic vocabulary telos-common/src/runtime_intrinsic.rs:
75–103,486,669 currently has unary TupleValue and TupleSize; direct
native rawSize currently annotated TupleSize. Add exact typed-arm
authority and binary immediate Int carrier if measured; guarded fallback
for BigInt, unsupported representations, Option result recipe and
reification. Avoid unconditional emission before all published carriers
are supported. Separate type result specialization from optional
runtime intrinsic optimization.

## H. Coverage matrix

| Specs | Source-grounded finding | Implementation gate |
| --- | --- | --- |
| 00–01 | duplicated proper identity; root Unit already exists | canonical semantic/value cutover |
| 02–03 | shape/relation kernel reused, expansion/label inference wrong | formation and relation parity |
| 04–05 | Unit constructor exists, subtype and projection deltas | bottom/Unit/type-member qualification |
| 06–08 | named AST, closed Pack evidence, dispatch trace | parser + authenticated site evidence |
| 09 | generic slot op with narrowing cast | dedicated validated lane read |
| 10–13 | typed arm machinery exists, raw Dynamic surface | mandatory checked result + native ABI |
| 14–16 | compact root, Pack views, virtual Tuple optimizer | carrier-neutral visible reads and escapes |
| 17–18 | current residual prefix, private builder | correct Tuple captures, no call regression |
| 19–20 | richer static Pack backing, Tuple evaluator gap | static shape and authority parity |
| 21–23 | eager reflection, Pack shape descriptor precedent | descriptor cutover then lazy/fused lanes |
| 24 | overlay/base types, membership order mismatch, validation gaps | runtime recipe and artifact parity |
| 25 | BigInt At support, existing budgeted normalizer; current result rules differ | shared exact/symbolic shape query |

## Remaining decisions before implementation ratification

1. Finite value arity versus abstract unbounded typing; BigInt key behavior
   and checked coordinate limits. Do not assume an i64 Int domain.
2. Global/scoped proven uninhabited Tuple relation and Element behavior;
   Map rule, Typed(Any)/Unconstrained equivalence versus reflection identity.
3. Exact classification of static key expressions, evaluation demand
   ownership and invalid Range static diagnostics.
4. Proper Tuple projection public kind migration versus private TypePack
   lane projections (no hidden new public family).
5. Native metadata dependent terms versus certified source-owned erased ABI;
   exact typed-arm binding and specialized runtime Option carrier.
6. Portable checked lookup evidence, generic substitution validation,
   artifact version/legacy compatibility policy, and source-free verifier.
7. Reflection acquisition failure timing and any exact descriptor API
   for unresolved symbolic lanes. Preserve fail-closed behavior until designed.

No production source, compiler tests or implementation tickets were modified
by this audit. See implementation/README.md for staged implementation
requirements and acceptance criteria. The only existing files changed in
this task are two verification fixture JSONs to correct integer precision and
add BigInt cases; no specification rule was silently changed.
