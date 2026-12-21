# Test architecture, TelosDoc expectations, migration and qualification

**Implements:** implementation gates G0–G8; all semantic specs. Specs 40–43 own the normative qualification and release contracts; this document owns Stable Tuples corpus integration; the general runner design belongs to ../../../tooling/expectations/spec/00–09.
**Authority:** ../fixtures/README.md and actual fixtures; independent
oracle ../scripts/verify_tuple_shape_calculus.py and scripts/cases.
**Current status:** target fixtures authored; expectation runner absent.
No production compiler execution or build in this planning task.

## Three independent test layers

A. Independent Python specification oracle (see current reconciliation evidence), not the
production relation or nominal type system. Current JSON locations
scripts/cases/{integer-lookup,symbol-lookup,subtyping,construction,
slicing,generic-substitution}. Add production Rust adapter consuming
same explicit expectations with lossless integers (BigInt, not f64);
generated differential matrix uses concrete witnesses. Keep expected
values independently declared, never regenerate from code under test.

B. Rust direct semantic/runtime/metadata tests. Start G1 now without
waiting for expectation runner. Exercise actual TypeStore and
RuntimeTypeRef, relation, normalization, native recipe, artifact
mutation and VM carriers. Source-free and optimization assertions must
inspect executable/semantic products and counters, not source values.

C. Telos source conformance. Each root fixture independent project/module
or isolated entry, ordinary compiler check and execution. Existing
fixtures at the earlier architecture snapshot had 471 directives across 39 files: 20 root positive programs,
14 negative and 2 uncaught runtime-failure programs, 2 cross-package modules,
and 1 optimization input. The fixture README independently reports 298
initializer sites and parser-only qualification of 32 files (7 need future
ordinal syntax); these are fixture-author results, not a compiler
conformance run by this specification-completion pass. Expected phase and
reason matter: parser failure is not passing semantic rejection.
Do not skip unsupported expected types; mark explicit blocked state.
Qualification requires every intended fixture execute/check as applicable.

## TelosDoc expectation contract

Spec 40 owns required Tuple observations; the TelosDoc Expectations plan owns general grammar, attachment, typed comparisons and execution. Spec 43 owns the Tuple qualification evidence envelope. Use the same independently resolved expectation authority and nonvacuous execution counts, not a separate runner-specific interpretation.

Existing telos-doc parser (parser.rs parse_directive) recognizes
param/typeparam/returns/raises/see and reports UnknownDirective
otherwise. telos-semantic/src/documentation.rs attaches docs to
documentable anchors and resolves those directives; ordinary local
initializer attachment is not established by this code. telos-test-support
expectations.rs currently defines workspace baseline expectations,
not this facility. Reuse comment trivia and source-range infrastructure,
do not assume general documentation attachment is sufficient.

Tuple corpus adapter requirements for the shared driver:
- canonical @expect or @expect.value, @expect.type, @expect.type.runtime,
  @expect.value.static, @expect.tuple.lookup.presence and
  @expect.tuple.lookup.slot. The historical parenthesized fixture dialect
  is a migration input; convert deterministically or use explicitly
  selected temporary compatibility. No silent fallback. Validate malformed
  payloads and conflicts under the general grammar.
- attach directive to following independently checked binding
  initializer AST/site, including local binding in generic body; no
  cross-declaration drift. Stable source identity rather than variable
  name alone; preserve lexical/generic scope. Missing/unreachable
  observation is not a pass.
- Expected type syntax parsed/resolved independently in the same
  lexical/generic context after ordinary checker result established;
  never contextualize the tested initializer using expectation. Compare
  canonical declaration type identity after normalization, not printed
  text, assignability, or mutual subtype equivalence. Preserve distinction between declared binding type
  and initializer checked type (fixtures state initializer authority).
  Generic body checks symbolic type; instantiated call site checks
  ground type separately.
- value: compare structured runtime observations (ordered lanes,
  Symbols, literal payloads, Some/None, nested Tuple) with expected
  pattern. Pattern is data/assertion, not executed user code with
  side effects. Do not compare display output or invoke overloaded
  equality merely to recognize structural expected value.
- type.runtime: query actual observed value using canonical runtime
  type/descriptor authority. Not its static annotation, not formatted
  string. Compare exact visible runtime type with separately resolved
  expected type; runtime type observation may require realization.
- value.static: observe static evaluator's checked static product
  and compare structured value; runtime constant folding is not a
  substitute.
- presence/slot: observe shared checked lookup site facts; None slot
  is absence of fixed coordinate, not missing product. Distinguish
  symbolic/unavailable and impossible from Conditional.
- Runtime observations attach to executed site (frame/instantiation
  identity as needed). All executed observations required to satisfy
  their expectation; at least one required execution for value/
  type.runtime directives, not vacuous success. Generic type directive
  checks body under declared context, not accidentally specialized
  runtime value. If instrumentation changes escape/materialization,
  do not use that run as performance evidence.
- Unknown namespaces unsupported explicitly. Tuple corpus requires these six domains; the general plan additionally owns binding/class, output and diagnostic/error observations. Preserve existing negative-header authority until migration can express it exactly. No production code rewrite to
  wrap initializer in assertion that changes contextual inference,
  static execution, evaluation count, effects or optimization.
- Integrate through the shared TelosDoc grammar, attachment and Archon execution plan; do not create a separate permanent Tuple runner or dialect. Ensure existing docs, unknown directive policy,
  local comments and ordinary diagnostics don't silently conflict.
  Do not suppress unrelated diagnostics to make fixture pass.

Result record per fixture: path/source digest, expected phase/reason,
actual phase/diagnostic or error authority, each directive site,
expected and actual canonical observation, status pass/fail/blocked/
not-run, compiler/Universe/binary provenance, optimization mode.
Report counts by namespace and program; no skipped=passed.

## Fixture-to-gate ledger

| Source fixture (root names omit .telos) | Primary gate | Required observation |
| --- | --- | --- |
| tuple-subtyping | G1 | ordered runtime membership, checked/runtime distinction |
| tuple-unit-and-bottom | G1/G3/G4 | Unit, bottom-tail closure, Option<Never> |
| tuple-construction | G2 | independent prefix and tail inference |
| tuple-static-construction-keys | G2a | const/alias/shadowing; static demand independent of cache readiness |
| tuple-evaluation-order | G2/G4/G5 | effects and computed label order |
| tuple-type-members-and-generics | G3/G4 | proper lanes, Map, symbolic At, open binder |
| tuple-lookup | G3/G4 | integer/Symbol result, presence, slot |
| tuple-union-receivers | G3/G4/G5 | common and varying coordinates |
| tuple-slicing | G3/G4/G7 | exact/envelope result, visible runtime type |
| tuple-structural-projection | G5 | named collisions, fixed ordinal |
| tuple-runtime-errors | G4 | catchable runtime error authority |
| tuple-rest-capture | G6 | residual tuple/Unit and order |
| tuple-static-evaluation | G6 | actual static product and typed lookup |
| tuple-type-reflection | G6 | full canonical descriptor topology |
| tuple-reflection-sequences | G6/G7 | open sequences, values, view parity |
| tuple-value-identity | G6/G7 | equality/hash/visible shape |
| tuple-escape-and-forwarding | G6/G7 | escaped view and residual capture |
| tuple-key-authority | G3/G4 | normative static keys, generic static Int and erased callable contract |
| tuple-option-results | G4 | actual safe-result payload and runtime membership through Any |
| tuple-extreme-coordinates | G3/G4/G7 | lossless BigInt lookup and visible range normalization |
| tuple-variadic-lanes | G2/G6 | exact heterogeneous positional/labeled/complete captures and replay |
| artifact-roundtrip/{provider,consumer} | G6/G8 | exported shapes/consts, generic At, named projection and slice recipes |
| optimization/tuple-fusion | G7/G8 | semantic parity and independent checked/lowered/counter protocol |

Negative fixtures:
duplicate-fixed-label -> G2; immutable-ordinal -> G5;
impossible-integer/symbol-lookup -> G4; reordered-label-subtyping -> G1;
reordered-union-projection, unstable-ordinal -> G5;
unknown-computed-label-prefix, unknown-expansion-prefix -> G2;
float-index -> G4; positional-projection-of-open-tail -> G5;
missing-required-label, incompatible-tail-payload and closed-target-extra-label -> G1.
Runtime failures: duplicate-computed-label and duplicate-expansion-label
must compile then fail at execution with canonical duplicate failure
(not an invented guest Error subclass). Stable error authority and
phase required.

## Missing qualification cases (add, don't assume covered)

- artifact-roundtrip/ now contains provider/consumer Archon packages and
  a protocol. Implement the actual artifact-only installation/validation
  harness and Rust portable semantic/executable mutation/relocation tests.
  Compare cold source with authenticated provider artifact and no provider
  source; repeat unchanged interface/changed body and changed shape
  interface. Exact canonical evidence, not process-local TypeId equality.
- tuple-option-results and tuple-key-authority now cover payload/runtime
  membership, erased callable and same-name user operation, and symbolic Int
  substitution. Still required: native recipe/variant exactness for Some/None/
  nested Option, generic later impossible raise, static budget exhaustion,
  const dependency edit and getter negative dependency invalidation.
- Unit/open direct relation and host proof parity; source fixtures now cover
  required bottom inhabitance, Map unconstrained and BigInt coordinates. Still
  required: Typed(Any) vs Unconstrained relation symmetry, runtime topology
  parity, malformed metadata base/scoped duplicate/order/kind, large ordinal
  encoding boundaries and checked physical capacity (specs 02/24/25).
- Parser ordinal float/chained syntax, key type mismatch, static selector
  computed label, duplicate key failure before payload effects, expansion
  mode and generic contextual expectation.
- labelAt negative/out-of-range and dynamic Unit errors now have source
  inputs. Still required: transitional default/orElse migration effects (10),
  reflection malformed acquisition/error timing, dynamic snapshot/viewer,
  GC and escape, hidden view labels, fixed invocation no-allocation.
- optimization/tuple-fusion.telos now supplies scalar, guaranteed variable
  coordinate, nested size, rest count, descriptorCount and descriptorLast
  inputs. Implement the separate counter/checked/lowered qualification
  protocol in its README. No performance claim from source fixture alone;
  use ordinary uninstrumented runs.

## Migration and release qualification

Inventory proper Pack source imports, Universe signatures, class/native
identity, type-member results, rest bindings, static values/recipes,
descriptor variants, metadata base/scoped/overlay types, VM object
construction and opcode schemas, semantic fingerprints and docs.
Classify private lane IR/argument builder vs public proper identity.
Migrate producer+consumer in coherent vertical slices. Compatibility
syntax/aliases only elaborate to canonical Tuple, no new Pack identity.
Existing old artifacts whose ordered topology or authority cannot be
recovered reject/rebuild. Bump format/contract revision where changed;
test cold rebuild, source-free imports, mixed version rejection, cache
invalidation and package compatibility. Do not retain both public type
owners and hope subtyping equates them. Do not blindly rename all Pack
strings (private IR remains legitimate).

G6 includes full dense reflection shape and static value conversion
before proper Pack deletion; G7 introduces optimized views/virtual/
metadata carriers after semantic baseline. Universe/native registry,
semantic and VM artifact authority must move together for each
published contract. Existing dirty source changes must not be reverted.
No code changes in this planning pass.

Final gate: all expected fixtures qualified, direct Rust matrix and
malformed metadata/artifact checks, same checked types/diagnostics
optimizer off/on, runtime/static semantic parity, source-free artifact
roundtrip, no public proper Pack emit, fixed call no argument allocation,
O(1) qualified views and no unnecessary reflection reification,
provenance-controlled release benchmarks and counters. Update/supersede
language-wide accepted Pack documents only after implementation and
qualification. Record blockers and decisions in roadmap, not hidden
fallback.

## Concrete expectation runner and qualification architecture

### Source observations

Existing telos-doc syntax/parser recognizes a fixed directive enum
and UnknownDirective otherwise; build_module_documentation attaches
to documentable declaration anchors. Local binding initializers
(including inside generic bodies) need a separate attachment
contract; do not assume doc declaration anchor covers them.
Current telos-test-support/expectations.rs handles baseline workspace
diagnostic/compiler expectations, not these namespaces.

Proposed test-side structured product (initially feature/test gated):
~~~rust
enum ExpectationNamespace {
    Value, Type, RuntimeType, StaticValue, LookupPresence, LookupSlot,
}
struct ExpectationSyntax {
    namespace: ExpectationNamespace,
    payload_source: Box<str>,
    range: SourceRange,
}
struct BoundExpectation {
    source: StableSourceUnit,
    initializer: StableExpressionSite,
    lexical_owner: StableLexicalOwner,
    syntax: ExpectationSyntax,
}
enum Observation {
    CheckedType(TypeId),
    StaticValue(StaticValueRef),
    RuntimeValue(ObservedValue),
    RuntimeType(ObservedRuntimeType),
    LookupFacts(ObservedLookupFacts),
}
~~~

Names illustrative; use actual owner-qualified ExpressionId and
portable identities where applicable. Scan original comment trivia
and AST spans, bind contiguous outer doc expectation block to
next supported initializer (let/const, local or module), check no
intervening syntax or unrelated declaration. Reject malformed
namespace/payload or ambiguous/missing attachment explicitly.
Unqualified means Value. Do not alter source bytes or ordinary
semantic context to insert assertions; a test-mode documentation
consumer may recognize/remove expectation directives from doc
diagnostic stream only after validating them, not suppress unrelated
warnings/errors. In integrated TelosDoc design introduce directive
syntax and appropriate attachment policy without changing existing
ordinary docs. Decide test-mode activation and unknown directive
behavior explicitly.

Expected type syntax parsed independently and resolved in same
lexical/generic environment after initializer's ordinary checked
product ready. Resolve aliases/projections using same canonical
normalization and budgets; compare canonical declaration identity,
not admission equivalence or assignability. Typed(Any) and Unconstrained
must remain distinguishable even when both subtype directions hold. Query-local rigid and symbolic
types retain owner scope; no comparison via formatting or
process-local TypeId across artifacts. A declared type annotation
on binding is not necessarily initializer's checked result. Do
not re-run initializer with expectation as contextual type.

Expected value pattern restricted to structural observations in
fixtures (literals, symbols, tuple lanes/order, Some/None and
nested variants). Parse without arbitrary user execution; compare
actual structure and canonical value semantics, not stdout,
not overloaded ==. Runtime observer uses actual site execution,
including instantiation/frame identity where needed. A generic
body type expectation compares declared-context body product,
not an observed specialized runtime value. At least one execution
required for runtime value/type directive; all observed executions
must pass; sampling cannot replace required observations. Unreachable/
unavailable is not success. StaticValue uses actual static
evaluator result; optimization-folded value not equivalent.
Lookup presence and slot observe same checked proof; None slot
means proven absence of fixed coordinate, not absent analysis.
A missing product fails/blocks depending on prerequisite status.

### Runner phases and record

~~~rust
enum QualificationStatus { Pass, Fail, Blocked, NotRun }
struct SiteResult {
    namespace: ExpectationNamespace,
    expected: CanonicalObservation,
    actual: Option<CanonicalObservation>,
    status: QualificationStatus,
    reason: Option<Box<str>>,
}
~~~
Per fixture record source digest, compiler/Universe/binary hashes,
phase, expected diagnostic/error authority, actual stable authority,
directive site results and optimization mode. Positive: parse,
ordinary check, static observations, compile/run only where needed,
runtime observations. Negative: parse if semantic rejection expected,
check must fail for intended reason and source site, not any error.
Runtime-failure: check+compile succeed then intended canonical
runtime error (DuplicateProductLabel currently host error).
Do not add error directive namespace without separate decision.
Report all statuses explicitly; skipped/blocked never count as pass.

Direct Rust adapter: use exact JSON integer parsing (serde_json
arbitrary_precision feature or decimal string parser preserving
lexeme); construct actual TypeStore proper shapes and TypeIds,
invoke production query/relations under normal hierarchy and
budget, compare expected payload, presence and coordinate. Map
fixture atomic labels to real canonical builtins via normal
test helpers; independent reference Any/Never atom model is not
a replacement for nominal relation testing. Do not derive expected
value by invoking production function under test. Generated cases
may reuse independent enumeration witness strategy, compare
candidate origin where exposed or exact public facts. Add explicit
blocked/cancelled/budget and source/metadata malformed cases outside
the finite atom algebra. Reference code in code/shape_kernels.rs and code/bigint_range.rs
compiles independently and tests geometry; production Rust adapter
is still outstanding.

### Historical fixture delta (second pass)

The second-pass fixture README snapshot reported 39 Telos files, 20 root positives,
14 negative, 2 uncaught failures, 2 artifact modules and 1 optimization
input; 471 expectation directives attached to 298 initializers.
This superseded the earlier inventory at that time. See detailed-source-manifest.json for its historical fingerprints. At the 40–43 authoring baseline the live inventory contains 40 files and 505 lexical directives (spec 40); no new attachment or execution qualification is implied.
New primary mappings:
- tuple-key-authority -> G3/G4: static const vs runtime local,
  erased reference, same selector unrelated type, static generic I.
- tuple-option-results -> G4: actual runtime membership of
  specialized Some/None/union payload and bottom Option.
- tuple-extreme-coordinates -> G3/G4/G7: BigInt key and Range
  clamping, i64 min, runtime raises.
- tuple-variadic-lanes -> G2b/G6: heterogeneous variadic inference
  and exact forwarding.
- negative closed-target-extra-label, incompatible-tail-payload,
  missing-required-label -> G1; float-index -> G4;
  positional-projection-of-open-tail -> G5.
- extended tuple-runtime-errors -> G4 labelAt and Unit contracts;
  extended tuple-type-reflection -> G6 required Never and Map.

The old missing-case list is a qualification backlog, not a claim
that no source input exists; these additions cover several of its
semantic examples. Remaining production requirements: precise
runtimeType/Option nested representation authority; source-free
artifact/forged evidence, actual budget/cancellation, incremental
edits, full parser and contextual solver checks, physical carrier
GC/escape and performance. Current README parser/model results are
historical author verification, not a new compiler run.

### Rollout and explicit acceptance records

Use ../qualification/evidence-manifest-v1.schema.json and spec 43 for structural and acceptance checks. Spec 41 requires separate actual reuse/avoidance and cold-control correctness witnesses; spec 42 P01–P13 require positive path selection and contrasting controls. An ignored case or correct fallback is not a positive qualification pass.

Use one gate record per G1a...G8 slice containing source/test
revision, compiler artifact version, test commands and exit
status, intended invariants, measured counters (if physical gate),
remaining blockers and rollback boundary. Existing source dirty
changes are separate; no global cleanup/reversion. Do not
blindly grep Pack and delete internal lane or transport terms.
Audit producers and consumers by semantic identity and version
boundary. Keep old artifacts out of canonical new namespace
unless authenticated conversion preserves order and references.

Artifact harness follows fixture protocol: cold provider+consumer
source path, install independently validated provider artifact
and remove provider source from consumer's available authority,
compare checked evidence/value observations; change body with
same interface then change shape interface; inspect appropriate
reuse and invalidation, not merely successful run. Mutation
harness changes receiver, operation, key, result, presence, slot,
label, recipe and executable operand/dataflow, verifies reject
or safe validated fallback before use. Version format and cache
authority. Capture exact source and artifact fingerprints.

Optimization qualification run separate from expectation instrumentation:
compile ordinary fixtures with same checked source authority,
inspect actual lowering, counters for allocation/reification/
materialization/effects, run representative workloads with opt off/on.
Use existing perf-observability infrastructure, no assumption of
counter names already available. Reference kernel test runtime
does not measure Telos throughput. No production build performed
in this specification pass.

### Audit-directed regressions

Add late mixed-sign affine crossings, exact inclusive-last upper-bound equivalence, generic unknown inhabitance vs bottom, nonmonotone topology projections, canonical identity vs mutual admission, two inhabited union Option payloads and nested Option absence, uniform duplicate-label failure timing (host trace/effect witness), chained ordinal/Float AST distinction, overlapping forwarding capture stability, typed static fingerprint distinction, and reflection acquisition/planning versus element reification. The Python and Rust references do not replace the production checker/VM or source-free artifact qualification. For unimplemented target fixture syntax retain explicit target-only status until checker and execution evidence exists.
