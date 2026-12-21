# Checked Tuple callable contracts and native result ABI

**Implements:** specs 10–13, 20, 24–25, 27, 29, 32; consumes implementation docs 01–03.
**Gate:** G4 / ST-04.
**Anchors:** checker/call.rs CallableApplicationTarget, apply_non_generic_callable,
apply_generic_callable, apply_route_call, apply_resolved_callable,
finalize_owner_call_specialization; checker/context.rs dispatch specialization;
checker/static_body.rs static checking; static constant demands;
packages/universe/src/tuple.telos; telos-native-meta/src/{primitive,types}.rs;
telos-native-surface-gen; telos-core/src/modules/semantic_lowering.rs;
vm/adt.rs; typing/membership.rs test_option_result.

## Exact operation registration

Separate public operation, source callable/route arm, native ABI row, and
optional runtime intrinsic. Register canonical Tuple operation contracts
using declaration identity, dispatch side, selector shape, exact source arm
and validated signature revision. PrimitiveKey already has owner/side/
selector/arm; reuse it for binding, not a new overload engine. A user
method called at/get or an erased callable type is not sufficient authority.
No spelling checks in static evaluator/compiler/VM that grant semantic
specialization.

Required typed arms (source syntax per spec 10):
- size, positionalSize, labeledSize: Int.
- positionals/labeled: proper lane Tuple projections.
- labelAt(Int): Symbol; nonnegative labeled coordinate, raises canonical
  bounds error, unlike element negative indexing.
- at(Int): broad Option<Element>, known key Option<At<I>>.
- get(Symbol): broad Option<Labeled::Element>, known key Option<label bound>.
- raising subscript Int/Symbol: corresponding payload, static impossible
  diagnostic (ordinary source checking).
- subscript Range: canonical lane envelope, known valid key exact
  deterministic result shape from shared calculus.
- first/last: ordinary source returning Option<At<0/-1>> via at, no
  redundant raw wrappers. Legacy default/orElse conveniences are removed from the final surface per
  spec 10; transitional typed source adapters preserve evaluation/route contracts.

## Result formation seam

Current apply_non_generic_callable checks bound argument expressions then
derive_fixed_return; apply_route_call pre-analyzes arguments and selects
exact/residual route; generic application consumes expected result
constraints. Outer apply_resolved_callable normalizes after inner
publication. Do not patch result.knowledge at the outer end.

Preferred implementation:
1. Resolve receiver/dispatch/access with normal authority. Bind actual
   arguments to formals and analyze them using ordinary expectation rules.
2. Select exact canonical arm or retain certified residual route. Preserve
   already analyzed expression products (PreAnalyzed path).
3. Derive normative static key classification from checked evidence.
4. Compute result recipe/shape facts (03) and validate operation
   contract. If generic, participate in result-constraint solving; don't
   overwrite an inferred result after solver publication.
5. Complete expected-result checking and coherent local rigid evidence,
   publish call specialization and semantic product atomically with
   result evidence. Preserve selected arm result vs broad route entry
   contract for CheckSuperSite/ordinary invocation.
6. Lower using same published authority to baseline native call, adapted
   recipe-aware call, or optimization. Failure to optimize does not widen.

Some generic inference needs an expected result before key classification
is complete. Use a staged dependent result constraint/required demand,
not argument rechecking or recursive call analysis. For a receiver
Tuple<***Es>, at(0) yields symbolic At<0> on same owner; when open or
closed Es instantiates, normalize via G3. Retain owner bindings from
semantic receiver bound, not actual runtime shape of a widened value.

## Static key classification and demand graph

Consume the session-owned demand/replay protocol established for G2 construction (20 and impl-spec/02). No separate call-only evaluator or ready-cache classification. Imported reduced owner/value dependency closure follows 31/41. G2a4/G2a5 focused evidence establishes dependency-only leaf admission and ordinary callable replay; G2a6 local value-domain execution and V57 are adjacent foundations, not general external acquisition or kinded execution. Preserve the existing session driver and exact checked application/operational authority.

A checked key observation must be one of:
- exact canonical static Int/Symbol/Range;
- dependent static term (generic substitution pending);
- genuinely runtime expression;
- required static computation pending/unavailable;
- invalid, budget-exhausted, cancelled, or failed with source authority.

Reuse literal/const/static evaluator evidence and scheduler's existing
Ready/Awaiting/Invalid products. Unary signed Int and static Range
construction qualify when semantically established. Runtime immutable
binding alone does not qualify. A demand for a const uses its existing
owner product; avoid asking the current callable-body query to finish
in order to evaluate its own incomplete call. Specify staged demand edges
and cycle diagnostics, dependency on const values and canonical operation
revision, no duplicate side effects. Contextual static evaluation must
retain exact checked site and lexical substitutions.
A required evaluation budget failure is a diagnostic, never a reason
to use the broad result. Unknown runtime key uses broad contract;
invalid Range coordinate follows existing Range/static-evaluation failure
semantics, not an impossible Int/Symbol diagnostic.
Generic body already accepted with symbolic possibly raising key stays
accepted when later optimized to failure; preserve raise at execution.

## Reified Option result authority

Telos supports specialized immediate None and Some, and boxed nested Some.
test_option_result builds Option from explicit RuntimeTypeRef; reuse
its construction kernel and get_or_bind_sum_specialization pattern.
Do not rely on covariance or re-tag an arbitrary Option value.

Recommended checked result descriptor:
    NativeResultContract {
        canonical_operation,
        source_signature_revision,
        checked_receiver,
        payload_recipe,      // proper canonical type, closed or template
        result_recipe,       // canonical Option/payload/slice, as appropriate
        key_and_lookup_evidence,
    }

Exact field schema must integrate existing CallSpecialization,
RuntimeTypeRecipe and portable type roots. Avoid serializing TypeIds.
Recipe constructed from checker result, validated against canonical
operation and environment; instantiate using active owner/function
generic bindings. A static site may choose to encode a closed recipe or
a symbolic dependent projection recipe if runtime instantiation supports
it. If runtime projection instantiation is missing, extend that existing
mechanism before exposing the dependent call path.

Both baseline and optimized safe lookup construct Some/None with
compatible specialized Option result. An invariant Option<Union> must
be built as such, not accept Option<A> because A is a union member.
For a proved common canonical union safe-lookup route, construct a compatible
Option of the joined payload; a direct aggregate recipe is the preferred
mechanism, not an optional result-typing policy (spec 25). Do not normalize
a general union of unrelated call results. For erased calls
honor broad erased signature. Validate payload conformance by proof at
construction, defensive checks at untrusted boundaries. Never infer
None specialization from missing payload. Preserve nested Option exactness,
class identity and type-test behavior. Broad result carrier vs narrower
checked result must be an explicit certified construction/adaptation.

## Native declaration binding

TypeExprSpec lacks general dependent type projection and independent
open-lane expression support. First attempt source-owned exact signatures
with certified erased native ABI and result recipe. Demonstrate binding
can distinguish exact typed arms with dependent returns (including
source/artifact identity and effect contracts). If insufficient extend
native metadata representation with proper associated projections and
lane bounds. No arbitrary wildcard signature bypass. Regenerate
native surface, validate all generated rows, update direct native
dispatch and compatibility with bootstrap Universe.

Prefer direct native primitives where semantic operation is primitive.
Do not add new public raw wrapper pairs. Existing rawFromList users
(TupleZipIter/Bytes) migrate first. Range must share canonical
rawSliceBounds semantics and descending-empty rule. Retain certified
source composition until a shared native normalization kernel is
available; final public native path must preserve Range errors, including
invalid/fractional bounds and far-negative inclusive endpoint. Runtime
labelAt checks nonnegative domain. All published representations supported.

## Acceptance

tuple-lookup, tuple-type-members-and-generics, tuple-union-receivers,
tuple-slicing, tuple-static-evaluation, tuple-unit-and-bottom,
tuple-evaluation-order, tuple-runtime-errors and impossible lookup
negative fixtures. Supplement tests:
- exact arm vs same selector unrelated type; erased callable and residual
  routes; contextual inference, imported generic owner, static const
  dependency edit, cancellation/exhaustion, cycles, static invalid Range;
- Option runtimeType and exactness for Some/None/Option<Never>,
  nested Option and union payload; widened semantic receiver must not
  derive recipe from narrower concrete shape; generic body recipe
  survives artifact relocation;
- evaluate receiver and key once, preserve effects/error timing on
  safe impossible and guaranteed variable-coordinate reads;
- optimization on/off checked product equivalence; baseline native
  result compatible even without specialized intrinsic.

## Source-level refinement and result ABI integration

### Actual application seam and evidence publication

apply_non_generic_callable currently returns TypeKnowledge, not a checked
call product. At call.rs:1805–1938 it binds arguments, constructs
analyzed_arguments as (argument_index, ApplicationArgument, TypedExpression),
checks assignability and rest-lane contracts, then returns
derive_fixed_return(target, premise, call_range). That helper (1191)
meets target, premise and declared return evidence status. Any new
refinement must preserve this status discipline. A TypeId in a proof
cannot turn assumed/unknown evidence into established knowledge.

Use a private structured application result for both generic and
nongeneric paths, or equivalent staged publication on the existing
context. The smallest safe change may be a narrow result-finalization
helper at the inner seam, with explicit sparse evidence staging. Do not
retrofit the outer result after explanation/local rigid/site records
have been published.

~~~rust
// Design sketch: not an existing API.
struct AppliedResult {
    knowledge: TypeKnowledge,
    tuple_contract: Option<Box<CheckedTupleCall>>,
    // preserve existing local rigid result and status products
}
struct CheckedTupleCall {
    operation: CanonicalTupleOperation,
    receiver_expression: ExpressionId,
    receiver_form: TypeId,
    key: CheckedTupleKey,
    checked_result: TypeId,
    facts: Option<TupleLookupFacts>,
}
enum CheckedTupleKey {
    StaticInt(TypeId),      // canonical exact static term
    StaticSymbol(TypeId),
    StaticRange(CheckedRangeTerm),
    Dependent(TypeId),
    Runtime,
}
~~~

The real ExpressionAnalysis (analysis.rs:93) already has sparse
call_specialization, checked_case_call_transfer, conditional_dispatch
and capability fields. Extend this style: one optional boxed checked
Tuple contract or a source-indexed sparse analysis map, not a large
inline struct on every expression. CallSpecialization (350) contains
canonical callable, static bindings and conformance bindings; it is
not by itself a result-proof carrier. Keep result authority attached
to the actual call ExpressionId and corroborate it with these bindings.

Nongeneric flow: if plan is valid, all required argument/receiver facts
ready and operation registry proves exact canonical arm, derive the
key from analyzed_arguments using the bound formal index, not source
argument order. Compute result TypeId, apply the ordinary
derive_fixed_return evidence meet to that result, and stage contract.
If checking failed, retain ordinary diagnostic/causal outcome and
publish no valid lookup proof. Generic flow: derive key once arguments
have sufficient evidence; represent At<I> as a dependent result term
in inference. Projection equality is not an invertible constraint on
its subject/key. Resolve result expected constraint through existing
solver; if stuck retain symbolic/deferred demand, not fabricated type
bindings. Once solved, normalize the same term, stage proof with
canonical bindings, finalize result status and explanation. For
PreAnalyzed route arms reuse the already-checked argument site. For
residual union dispatch only aggregate result recipe if every selected
alternative is covered by one validated canonical operation contract;
otherwise ordinary route result semantics.

### Static demand lifecycle

Suggested staged lookup:
1. Obtain checked key expression and knowledge, exact literal/parameter
   or existing static value product where available.
2. For const references consume the constant owner product; register
   dependency on exact value, not only declared classifier.
3. For normative static computations request the existing evaluator's
   result with lexical bindings and semantic authority. If static
   evaluation is waiting on an incomplete callable check, propagate
   pending/cycle through existing static demand protocol instead of
   recursively invoking the same owner query.
4. A static generic parameter I:Int yields dependent term with
   stable parameter owner; not runtime classification.
5. A checked runtime parameter/local retains runtime classification
   even when caller passes literal or optimizer folds it.
6. Exhausted, invalid and cancelled are terminal distinct states.
   Do not cache them as broad type results.

Static demand is not permission to skip evaluating the receiver or
key at runtime when source semantics require evaluation. Literal
source key and reified static argument may be loaded as existing
constants; any side effects are still governed by ordinary language
execution, not by this classifier.

### Runtime recipe mechanics

Actual RuntimeTypeRecipe in core/src/typing/environment.rs:12 has
Closed(RuntimeTypeRef) and Template(RuntimeTypeRef). It already supports
instantiate_type_recipe (334, erased), instantiate_ground_type_recipe
(376, ground) and instantiate_reified_type_recipe (390, ground with
explicit Dynamic slots). Ordinary erased instantiation can erase
missing type evidence; do not use it for exact specialized Option.
Select ground/reified mode with the correct existing contract and
explicit Dynamic treatment. Missing bindings are failure, not
permission to choose broad result or actual payload type.

A template referring to a dependent At/label result needs real
runtime projection instantiation support. Test existing template
handling for TypeMemberProjection and open owner substitution. If
unsupported, extend existing type-recipe materialization and metadata
encoding with canonical dependent operation (subject recipe, exact
static term, contract revision) and shared shape calculus, rather than
call checker at runtime. Ground closed call sites precompute recipe.
Memoize immutable instantiated result using existing environment and
overlay caches if profiling justifies. A receiver's runtime exact
shape may be narrower than its semantic owner binding; instantiate
from checked owner environment, not VM receiver introspection.

### Extract exact Option construction

Current test_option_result (membership.rs:2458) already registers
canonical Option, obtains exact applied runtime type and specialization.
Move/generalize that code into a crate-private VM/typing helper,
keeping existing runtime-test callers. Core sequence:

~~~rust
// Existing helper body, adapted to a shared name. Source-validated
// payload authority is a prerequisite; this is not a public arbitrary cast.
fn build_exact_option(
    vm: &mut VM, payload_type: RuntimeTypeRef, payload: Option<Value>
) -> Result<Value, RuntimeError> {
    use crate::typing::overlay::RuntimeStaticArgument;
    let owner = telos_semantic::core_surface::CoreDeclarationIds::default().option;
    vm.ensure_canonical_universe_enum_registered(&owner)?;
    let enum_id = vm.adt_registry.enum_by_declaration(&owner)
        .ok_or_else(|| RuntimeError::Internal("canonical Option enum unavailable".into()))?;
    let class = vm.adt_registry.enum_descriptor(enum_id)
        .ok_or_else(|| RuntimeError::Internal("canonical Option descriptor unavailable".into()))?
        .root_class;
    let origin = inspect::nominal_overlay(&mut vm.runtime_typing_context, class);
    let exact = vm.runtime_typing_context.overlay.type_ref(
        RuntimeOverlayTypeNode::Applied {
            origin,
            arguments: Box::new([RuntimeStaticArgument::Term(payload_type)]),
        });
    let specialization = vm.adt_registry.get_or_register_specialization(enum_id, exact);
    match payload {
        Some(value) => vm.wrap_some_value(value, Some(specialization)),
        None => Ok(Value::none_with_specialization(specialization)),
    }
}
~~~

Ensure payload remains rooted across enum registration, recipe
instantiation and wrapping; actual VM helper rooting convention must
be verified before moving code. Existing helper is a precedent, not
a proof of safe arbitrary result construction. Before call, validate
the canonical Option owner and recipe's payload, and trust checked
payload proof only at qualified authority boundary. Untrusted result
recipe or incompatible value is an internal failure, not None.

For union receivers like () | (Int,), one aggregate native contract
can construct Option<Int> directly, including specialized None on
the Unit branch. Do not first construct invariant Option<Never> and
then relabel. For erased reference &row.at(_) broad callable contract
must construct compatible broad Option and not inherit direct call's
constant-key refinement. If an invocation adapter erases a dependent
contract, its result boundary is explicit and validated.

### Native surface and execution choice

TypeExprSpec (native-meta/types.rs:30) has Unknown, Never, SelfType,
Universe, Parameter, Applied, Union, Tuple and OpenCompletePack;
no arbitrary associated result term. Preferred implementation adds
only the minimum source-authenticated erased signature proof plus
result descriptor if binder supports it. If binder exact signature
matching requires richer metadata, proposed variants:

~~~rust
// Illustrative static metadata extension (not yet chosen ABI).
TypeExprSpec::Projection {
    subject: &'static TypeExprSpec,
    operation: CanonicalStructuralTypeMember,
    arguments: &'static [StaticArgumentSpec],
}
TypeExprSpec::OpenTuple(&'static StructuralTupleSpec)
~~~

StructuralTupleSpec contains ordered fixed shape and independent
tail states; it is not ParameterTupleSpec (call formals and rest
selector admission differ). Native binding must compare exact
source contract and owner/side/arm before allowing erasure. Reuse
existing PrimitiveKey; no magic string fallback. Define result
carrier metadata once in executable call-site descriptor and ensure
direct invocation, route call, native method reference, and optional
runtime intrinsic consume or adapt it consistently. Retain broad
ordinary native path until all required recipes are supported.
No public direct typed signature should be exposed with a runtime
that can only return incompatible broad ADT specialization.

Final API migration (spec 10): remove get(Int) and both legacy Dynamic
default/orElse multiplexors. A transitional typed source adapter is an
ordinary callable, not a canonical lookup arm. Preserve eager default
argument evaluation even on success; invoke a lazy orElse callback only
on absence with its original key. Migrate callers to at(Int), get(Symbol),
Option composition or explicit branching; reject/deprecate any legacy
contract that cannot be honestly expressed. No new final convenience
selector is required.

### Current fixture expansion

tuple-key-authority.telos now tests runtime-local vs static const
keys, erased callable references, unrelated same-name methods and
static generic index. tuple-option-results.telos explicitly uses
Any then runtime membership against Option<Int>, Option<Bool>,
Option<String|Bool>, Option<Never> for Some and None. These are
mandatory G4b production tests. tuple-extreme-coordinates tests
typed Int and Range clamping. negative/float-index rejects Float
even though the old shared sequence normalizer accepts integral
Float; the new public typed Int arm must not silently inherit
that broader key contract. Extend tests with nested Some exactness,
effectful invalid generic raising case, query exhaustion and
const/body edit invalidation.

### Safe result qualification additions

Qualify canonical safe lookup on both nonempty alternatives of (Int,) | (String,), constructing Option<Int | String> through erasure to Any; also test Some(None) distinct from None using Option<Option<Int>>. labelAt follows spec 10's ordinary raising Int contract, without a mandatory source impossible-key diagnostic.
