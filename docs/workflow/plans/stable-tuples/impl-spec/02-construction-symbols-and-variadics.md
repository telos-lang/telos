# Checked construction, canonical Symbols and variadic lane composition

**Implements:** specs 01–03, 17–18, 20, 25, 27, 31, 33, 35.
**Gate:** G2 / ST-02; rest semantic migration in G6.
**Anchors:** checker/expression.rs synthesize_tuple_literal, product_label_name,
expected_tuple_component; checker/composition.rs project_tuple_elements;
checker/iteration.rs; types/store.rs lane projection/concat; types/row.rs;
checker/{declaration,declaration_signature,call,inference}.rs;
core modules/semantic_lowering.rs static_product_label;
compiler/lib/expr.rs canonical_symbol; static_eval/machine.rs canonical_symbol_spelling.

## Canonical label authority

Use the canonical selector encoder for name, method-selector and subscript
Symbol shapes. Define one shared canonical structural-label formation
function, with adapters for AST symbols, computed static values, semantic
labels, runtime interner and portable metadata. A Symbol identity includes
selector kind and all slot labels; never reduce method(_) and method(_,to)
to method. A computed key is checked as Symbol before obtaining payload
expectation. Distinguish static-known label, dependent static generic label,
runtime-computed label and unavailable/invalid key; None is reserved for positional, not failure.
Malformed/dynamic/non-Symbol labels follow the language contract, not
unconditionally become positional. Maintain existing Record key rules.

## Checked construction evidence

Spec 27 owns contribution authority. G2a3 separates known scalar extent (prefix_count) from ready typed elements: pending payload must not erase a known coordinate or fabricate a successful type. Unknown label identity and unknown extent are separate facts. Share static demand/replay with impl-spec/04 under spec 20; consume the G2a4 dependency-only StaticConstant closure under 31/41; broader mixed-owner/cross-package execution remains unqualified. See dated G2a logs for implemented subsets and blockers.

Replace flattening in synthesize_tuple_literal, not every caller of
project_tuple_elements (pattern destructuring has separate arity semantics).
Publish a per-source-entry contribution plan with value/label expression
identity, expansion mode and authenticated source type/iteration evidence.
Proposed internal records:

    enum Contribution {
        FixedPos { value_site, payload },
        FixedLabel { symbol, value_site, payload },
        ComputedLabel { key_site, value_site, proof, payload },
        Expand { mode, source_site, shape_or_symbolic_lane, admission },
    }
    struct ConstructionPlan {
        contributions_in_evaluation_order,
        inferred_shape,
        canonical_dependencies,
    }

Keep expression sites and static key demand dependencies, not only the
inferred TypeId. This is an input for static evaluation, runtime builder
lowering and artifact validation. It must be derived by checker, not
reconstructed from syntactic resemblance after checking.

Process lanes independently, in contribution encounter order. A fixed
entry is retained until its lane has an unknown repeat/length segment.
Thereafter join subsequent possible payloads into that lane's remainder
for the conservative proper type. A symbolic exact concat can preserve
correlations separately and normalize upon substitution. A later fixed
label never moves before unknown earlier labels. A computed runtime
Symbol contributes exactly one entry at execution, but its conservative
proper bound is open labeled tail. Known static Symbol becomes fixed
where prefix rule allows. Unit contributes zero. An expansion mode
contributes only admitted lane(s); use checked iteration/structural
admission, preserve Record/Map constraints rather than guessing.
Unknown source shape is not one fixed Unknown component.

Contextual expected types:
- Determine same-lane required coordinate using accumulated prefix extent
  evidence, independently of earlier scalar payload readiness. For label also prove exact canonical identity.
- Use target tail bound only if contribution is known to land in it,
  or if a sound contextual constraint covers all candidates.
- Otherwise analyze with no inappropriate fixed expectation or defer
  generic inference constraint. Never use flat index fallback for missing
  label or unknown lane length.
- Validate final product relation with G1.

## Evaluation and builder boundary

Source evaluation order distinct from canonical lane storage order.
For a computed label, evaluate key and validate/reserve before payload
when specified. Duplicate fixed labels diagnose before executable
publication. Dynamic/expanded duplicates raise the existing canonical
construction failure; do not invent guest Error type for test harness.
Private builder retains rooted pending reservation until fill; expansion
failure does not publish partial result. Static evaluator uses same plan
and failure/effect ordering, runtime lowerer does not infer new shape.
Use checked append sizes and duplicate validation before immutable finish.

## Internal lane terms and public proper shapes

Keep TypePack, LabeledTypePack, CompleteTypePack and concat for kinded
inference. Add explicit bridge between internal lane terms and canonical
proper Tuple classifier. Current tuple_from_packs only concretizes two
closed lane terms; open actual Tuple arguments must not become fake
finite packs of fixed entries. The open generic call in
tuple-type-members-and-generics.telos (lastOf(widen(...))) is a critical
acceptance case.

Represent a captured open lane by a private shape-bearing term or an
equivalent symbolic receiver binding in the existing inference system.
Must preserve fixed prefix, tail state, label order and correlations
between complete binder lanes. Distinguish exact unresolved term vs
resolved open bound. Do not erase open bound to Any merely because old
TypePack IR only admits concrete arrays. Existing substitution,
fingerprinting, kind checks, artifact roots and inference occurs-check
must understand the new representation if a term is added.
Use one adapter for application of Tuple<***Es>, owner specialization,
type members and reified type-valued binder values. Public lane result is
proper Tuple, not a pack-kind value. Keep internal project_complete and
closed-lane functions for actual kinded consumers.

A homogeneous rest *tail: String binds (*: String); heterogeneous
*values: *Ts binds symbolic proper Tuple<*Ts>, not a homogeneous
payload envelope. Analogous labeled/complete binders preserve their
exact lane terms. Normalize empty resolved lanes to Unit, without
using runtime arity to retroactively refine the ordinary checked body.
Rest domain migration: change is_structural_rest_lane_operand,
callable_rest_capture_domain, row lane decomposition, generic
constraints, whole-lane forwarding and declaration signature adapters.
Retain RestValueKindRef (Element/Lane/Unconstrained) and selector
admission separately. Runtime captured suffix uses original admitted
lane order; dense Tuple/Unit first. Preserve fixed call argument layout,
no Tuple allocation for ordinary fixed calls.

## Acceptance

Source fixtures tuple-construction, tuple-evaluation-order,
tuple-type-members-and-generics, tuple-rest-capture; negative
duplicate-fixed-label, unknown-computed-label-prefix, unknown-expansion-prefix;
runtime-failures duplicate-computed-label and duplicate-expansion-label.
Independent construction JSON cases plus Rust check and runtime probes:
mode-specific expansion, static computed selector and subscript Symbols,
duplicate known and dynamic, contextual nested literals, unknown tails
before/after fixed entries, exact symbolic concat, Unit, open complete
owner generic binding, reordered label evidence. Add effects on failed
reservation/expansion, wrong key classifier, generic rest forward and
setter value lane. Exact checked type, not successful value alone,
must match oracle. No Rust panic from malformed source/artifact.

## Historical solver gap and remaining bridge

The original source inspection of checker/inference.rs found:
- InferenceTerm::Tuple(Box<[InferenceTupleElement]>) contains only fixed
  entries (near line 71).
- type_id_to_inference (1385) and type_id_to_inference_with_rows (1601)
  translate TypeData::Tuple into that variant by mapping elements only.
- occurs_in_type (4480) visits fixed entries only.
- Canonical/Tuple unify arm (5106) compares fixed counts/labels and
  payloads but ignores remainders.
- TupleFromPacks/Tuple unification (5354) and subtype paths (5873+)
  call inference_tuple_lanes on the flattened fixed vector.
- materialize (6068+) rebuilds from fixed elements; TupleFromPacks
  materialization delegates to tuple_from_packs, which only concretizes
  two closed internal lanes.

The proper open solver representation is now implemented and focused-tested per the V57/G2b log (65 inference integration tests). The live inference.rs uses Tuple(InferenceTupleShape), independent typed tails, canonical/scoped conversion and explicit traversal. The remaining blocker is open proper-to-kinded capture, concatenation/substitution, complete binder correlations and rest adapters. Do not reimplement the shape term or claim the open-binder fixture passes. The original anchors above are historical.

### Solver representation and traversal

The following historical design sketch is now represented by existing production code; extend that code and verify actual traversals rather than add a second type.

Prefer extending the existing Tuple term (or a shared shape-bearing term
for closed/open) rather than adding an unrelated inference engine.

~~~rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum InferenceTupleRemainder {
    Closed,
    Unconstrained,
    Typed(Box<InferenceTerm>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InferenceTupleShape {
    pub elements: Box<[InferenceTupleElement]>,
    pub positional_remainder: InferenceTupleRemainder,
    pub labeled_remainder: InferenceTupleRemainder,
}
// Replace InferenceTerm::Tuple(Box<[InferenceTupleElement]>)
// with Tuple(InferenceTupleShape); avoid an incompatible wildcard arm.
~~~

For every InferenceTerm::Tuple match, explicitly visit both typed tails
where appropriate. rg currently finds conversion, substitution,
projection detection, unresolved-variable detection, multiple
materialization/traversal paths, occurs checks, unification and subtype
solving. Create one child traversal utility (fixed terms plus typed
tail terms) for observation paths; transformations need explicit lane
and declaration-state preservation. Include ScopedTypeData::OpenTuple
adapter instead of reusing ScopedTypeData::Tuple branch and losing tails.

Solver equality must not identify an open shape with its fixed prefix;
even equal admission bounds can have distinct declared tail states.
Unification constrains exact same shape and typed-tail terms; if actual
constraint is subtype, use ordered prefix/tail relation and generate
the corresponding payload subtype constraints (not equality).
Separate constraint solving from final canonical reification. Unit
converts to empty closed solver Tuple for structural matching, then
materializes to canonical Unit. Canonical unresolved term remains
symbolic rather than fabricated finite sequence.

### Internal lane representation decision (D3)

Candidate minimal addition: private OpenTypePack / OpenLabeledTypePack
with fixed prefix and typed or unconstrained tail, respective existing
TYPE_PACK / LABELED_TYPE_PACK kinds. Keep closed pack arrays and existing
concat nodes. Add equivalent inference variants carrying solver terms;
do not introduce proper Pack family. An exact symbolic concatenation
with a repeated segment before later fixed elements may stay a concat
term; its proper public bound is prefix-safe. Do not collapse a
concat with unresolved correlations into an exact homogeneous shape.
If existing kinded lane IR can already express the needed shape without
new variants, choose that equivalent representation after qualification.

~~~rust
// Illustrative new TypeData alternatives; names not binding.
OpenTypePack {
    fixed: Box<[TypeId]>,
    remainder: AnonymousTupleRemainder, // nonclosed after normalize
},
OpenLabeledTypePack {
    fixed: Box<[LabeledTypePackElement]>,
    remainder: AnonymousTupleRemainder,
},
~~~

tuple_from_packs must decode closed or concrete-open internal lanes,
combine fixed entries in lane order and call try_open_tuple with the
two tails. If a lane is symbolic preserve TupleFromPacks; if a concat
has known open segments and later fixed terms, produce sound proper
prefix bound only at the explicit proper normalization boundary.
The symbolic lane identity remains in inference bindings and
dependency evidence where needed. For complete binder split keep
the same originating binding and correlated lane terms; do not choose
lanes from unrelated alternative shapes. Type-valued reification yields
ordinary Tuple and must handle exact vs abstract static value evidence
separately. Public projections never return these kinded variants.

Audit surfaces for any new TypeData/InferenceTerm/ScopedTypeData:
kind_of, generic parameter containment, substitution, deep
normalization, occurs, child traversal, fingerprint, type formatting,
static term encoding, metadata export/import and relocation, runtime
recipe substitution and reflection. No wildcard branch that drops tails.
A compiler exhaustiveness error is useful but not sufficient where
existing wildcard silently ignores children. Add roundtrip tests for
both conversion functions, scoped conversion, generic owner substitution
and tuple_from_packs with a typed remainder containing a parameter.

### Canonical label adapter

Existing static_eval/machine.rs:9670 already constructs exact Selector
using Selector::method/subscript_get/subscript_set then encode().
compiler/lib/expr.rs:4270 uses checked_send_arity + encode_selector.
Move shared AST-to-exact-encoding logic into telos-ast (depends on
telos-common, not reverse), using current SelectorSlot semantics.
Map errors to caller's source range. A product label pattern is not an
exact Symbol. Plain Name is not necessarily a method selector; preserve
its canonical spelling. Computed runtime Symbol already carries exact
interned identity; do not force every plain Symbol name to decode as a
method selector.

~~~rust
// Proposed telos_ast helper; existing Selector constructors reused.
pub fn exact_symbol_spelling(kind: &SymbolLiteralKind)
    -> Result<String, SymbolEncodingError>
{
    use telos_common::selector::{Selector, SelectorSlot};
    let slots = |labels: &[Option<String>]| labels.iter()
        .map(|label| label.clone().map_or(
            SelectorSlot::Positional, SelectorSlot::Label))
        .collect::<Vec<_>>().into_boxed_slice();
    let selector = match kind {
        SymbolLiteralKind::Name(name) => return Ok(name.clone()),
        SymbolLiteralKind::Selector { name, labels } =>
            Selector::method(name.clone(), slots(labels)),
        SymbolLiteralKind::Subscript { labels, setter } => {
            if *setter { Selector::subscript_set(slots(labels)) }
            else { Selector::subscript_get(slots(labels)) }
        }
        SymbolLiteralKind::Pattern(_) =>
            return Err(SymbolEncodingError::NotExact),
    };
    selector.map(|s| s.encode()).map_err(SymbolEncodingError::Selector)
}
~~~

Qualify selector arity rules shared by the two current paths; retain
checked_send_arity where actual invocation encoding has a narrower
domain. Computed static Symbol can be selector or subscript-shaped.
Semantic, compiler and static evaluator share adapter; portable
external references validate exact representation and uniqueness before
formation. Record FieldKey remains distinct.

### Prefix accumulator and contextual expectation

Do not join the growing union at every append (quadratic cloning/sorting
with many contributions). Accumulate tail payload IDs in a vector;
canonical union once at finish or at a genuine contextual query
boundary. Track separate state of unknown/open contribution; a typed
Never contribution is effectively empty, not a barrier. A computed
unknown label with payload Never yields no successful construction;
do not erase its required runtime evaluation or convert it into a
successful Unit. Use existing bottom/causal invalidity semantics.

~~~rust
struct LaneAccumulator {
    fixed: Vec<TupleTypeElement>,
    tail_members: Vec<TypeId>,
    open: bool,
    declared_unconstrained: bool,
}
impl LaneAccumulator {
    fn push_fixed(&mut self, entry: TupleTypeElement) {
        if self.open { self.tail_members.push(entry.ty); }
        else { self.fixed.push(entry); }
    }
    fn push_open(&mut self, bound: TypeId, never: TypeId) {
        if bound != never {
            self.open = true;
            self.tail_members.push(bound);
        }
    }
}
~~~

This is a bound accumulator only. Preserve contribution-specific
key/expansion evidence, static-known label duplicates even when a
previous unknown segment caused widening, and declaration-state policy
at finalization. Do not confuse a dynamic computed label with an
arbitrary number of actual entries. If an unconstrained declared input
is propagated, retain distinction where the canonical inference rule
requires it; when inference constructs a new payload join, typed Any
is a bound, not an invented explicit unconstrained spelling.

Contextual inference for a next fixed entry queries the target lane
under current possible coordinate interval. If target fixed position
and label agree for all possibilities use that expectation. If
only target remainder is possible, use remainder bound. Otherwise
no fixed expectation or a solver constraint sound across alternatives.
For InferenceTerm::Tuple use the same lane-aware rule; do not merely
fix ExpectedType::Proper while leaving Inference fallback flattened.
After checking, compose_required_knowledge, propagate_required_dependencies
and localize_composite_result must include key expressions, expansion
evidence and symbolic tail terms. Key invalid/blocked is not positional.

### New fixture requirements

tuple-variadic-lanes.telos exercises heterogeneous positional/labeled/
complete rest and empty captures plus exact forwarding. This is a
G2b/G6 gate, not a homogeneous-rest test. negative/float-index and
positional-projection-of-open-tail are G4/G5; missing-required-label,
closed-target-extra-label and incompatible-tail-payload are G1.
The code reference append_lane covers only conservative lane bounds,
not full solver or checked construction publication.

### Reconciled construction and expansion boundary

Use a checked proper-type-to-lane extraction and separately checked static Tuple-of-Type-values conversion, not a reinterpretation of the proper TypeId kind (spec 03). Preserve open and symbolic segments. Uniform scalar label reservation applies to literal and computed labels: validate and reserve before payload evaluation wherever a collision may remain possible (spec 18). Regression must observe the effect boundary, not only the terminal duplicate diagnostic.
