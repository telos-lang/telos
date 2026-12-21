# Shared shape calculus and intrinsic type member implementation

**Implements:** specs 05, 25 and proof consumers 06–13, 20, 24.
**Gate:** G3 / ST-03.
**Anchors:** types/type_member.rs IntrinsicTypeOperation and signatures;
types/projection.rs tuple_linear_index, normalize_intrinsic_projection,
map_structural_payload; TypeStore::union, types/environment.rs,
checker/iteration.rs, QueryBudget and cancellation.

## Interface and authority

Introduce a semantic utility/query in types/ (module name illustrative)
shared by type-member normalization and checker. Input is canonical
recognized Tuple receiver, exact key and proof context. Do not pass AST,
VM heap values or optimizer constants. Use existing projection/relationship
terminal outcomes rather than invent an independent query lattice.

    enum TupleSlot { Positional(u32), Labeled(u32) }
    enum Key { Int(StaticInt /* lossless */), Symbol(CanonicalSymbol) }
    struct LookupFacts {
        payload_type: TypeId,
        presence: Guaranteed | Conditional | Impossible,
        fixed_slot: Option<TupleSlot>,
    }

Resolved inhabited domain -> LookupFacts.
Proven uninhabited -> payload Never and separate outcome.
Symbolic -> dependent term preserving subject/key/operation.
Blocked, cancelled, exhausted, invalid -> existing terminal outcome.
An approximate bound is not exact presence; retain a distinguished
incomplete proof if needed. Unresolved and runtime are not interchangeable.
Query may return a semantic payload type without executable authority.

## Lookup algorithms

Closed shape: direct normalized ordinal using BigInt comparison with
length before checked coordinate conversion. Negative d = -(I+1).
Unit -> Never/Impossible for all static Int or Symbol. For open shapes
scan P-prefix, P-repeat, L-prefix, L-repeat in selected direction.
Track preceding cardinality min/max. Fixed segment contributes iff d
in preceding interval; repeat contributes iff d >= min and admitted
maximum extent permits. Record unique origin identity independently
of deduped payload types. Presence from total bounds; only Guaranteed
and one required coordinate enables slot. Under D1 and specs 02/25, abstract unbounded semantics mean large open keys
remain conditional abstractly and runtime normalization checks physical bounds.
Never allocate or iterate by numeric key magnitude. A finite-cap extension is
outside the initial normative scope. Use store.union for canonical join; Any absorbs,
Never absent. Avoid arbitrary nominal relation absorption.

Symbol: look up exact canonical fixed label in labeled lane, or use
remainder admission. Unknown Symbol key bound = labeled Element; not
complete Element. Can use a shape-level index for repeated queries if
profiling merits, not required per-value allocation.

Unions: apply per inhabited recognized alternative; join successful
payloads, combine presence, require identical fixed coordinates across
alternatives (for named proof label also identical). Uninhabited branch
cannot create vacuous proof. If an alternative is not recognized Tuple,
normal language route/type-member rules decide; no narrowing by dropping
it. Symbolic alternative remains dependent/blocked unless a sound bound
can be proved. For union Option result contract see 04.

## Intrinsic members

Retarget Positionals/Labeled signature kind to proper Type and project
the relevant lane preserving openness. Intern normalized shape; empty
lane -> Unit. Maintain separate internal lane-extraction functions for
variadic expansion. Entries compatibility identity then remove. At<I>
calls shared lookup, returns Never for proven absent/uninhabited, not
InternalFailure; concrete open shape is not stuck merely because multiple
candidates exist. Element canonical joins all possible payloads,
Unconstrained -> Any; proven uninhabited -> Never. Map uses existing
map_structural_payload on fixed entries and typed remainder bounds;
unconstrained input uses Any, normalize before and after. Closed tail
is not mapped into open. Map transforms required Never entries as
declared entries, and can produce an inhabited result; never apply
At/Element bottom shortcuts to Map. Symbolic transform/subject retains dependency;
invalid transform yields normal diagnostic. No covariance promise for
arbitrary type-to-type transform.

Generic symbolic projections must normalize when subject/key substituted,
including open owner substitutions from 02. Preserve projection operation
identity and canonical exact integer key, not a widened runtime key
classifier. Carry environment through runtime type recipe if demanded.
Do not equate unknown inhabitance with Never. For source first/last
body checking, result of at(0/-1) must be the same symbolic At term as
declared return (after normalizing canonical owner/projection aliases).

## Static range result shape

Consume only known valid normalized integral-coordinate semantics
from canonical Range authority (04). Type-level bounds are functions of
total cardinality N. Use finite breakpoints at endpoint magnitudes,
clamping/inclusive transitions; on each interval test extrema and
unbounded slope. Preserve descending->empty. For a closed shape return
selected exact entries and labels. For open shapes ordered policy:
whole/empty, exact fixed prefix or suffix, open-ended fixed-prefix
removal, otherwise independent lane envelope. Apply per inhabited
recognized union alternative. A proven uninhabited receiver contributes
Never/no successful slice, not Unit; establish this before applying the
inhabited reference policy. Unknown inhabitance does not prove bottom.
Use BigInt/wider arithmetic; no enumeration by endpoint magnitude or
possible lengths. Dynamic Range envelope closes empty lanes. No optional
precision knobs. Physical view creation O(1) separate from interning an
exact result shape, which may need selected fixed entries.

Example (Int,*:String,ready:Bool): [0..1] -> (Int,), [-1..] ->
(ready:Bool), [1..] -> (*:String,ready:Bool), [0..2] -> lane envelope.
Do not synthesize optional finite union merely when budget permits.

## Cost, caching and incremental evidence

Closed ordinal/cardinality O(1) on indexed fixed shape. Open integer
analysis O(number of relevant fixed segments + join/intern cost), no
size proportional to key value. Account actual key byte length, union
branch and normalization cost in existing budgets. Cache only complete
results under canonical receiver/key/operation revision and dependencies;
store-local TypeId not stable external identity. Use existing query
memo/normalization infrastructure first; add global cache only measured
benefit. Preserve blocked/budget/cancel state and do not silently widen
because optimizer budget runs out. No behavioral miss dependency inside
pure shape cache; that belongs to checked site.

## Acceptance

Use Rust adapter against scripts/cases integer-lookup, symbol-lookup,
slicing, generic-substitution; see the current reconciliation evidence for abstract oracle counts.
Add production tests for proper lane kinds, Map (Never/Any/open/invalid),
Unit, uninhabited, union and abstract versus physical key limits,
canonical Symbol identity, nested generic open bindings, exhausted
queries. Fixtures tuple-lookup, tuple-slicing, tuple-type-members-and-generics,
tuple-union-receivers, tuple-unit-and-bottom. Exact types independent of
optimization settings. Cross-check all consumers against shared facts.

## Algorithmic implementation and executable reference

See code/shape_kernels.rs and code/bigint_range.rs for compiled standalone kernels and tests.
Port the coordinate algorithm into the existing semantic projection
subsystem; never import the reference model into production.

### Lossless classification of arbitrary Int distances

A fixed encoded shape has at most u32::MAX fixed entries. The abstract
open-tail algorithm only compares distance against fixed counts or
unbounded. It need not retain a cloned BigInt in every segment visit.
Compute sign and d = -(I+1) once. Convert to u64 only after exact
classification; failed nonnegative conversion is a proof distance
exceeds u64::MAX, not a failure or truncation.

~~~rust
fn classify_distance(idx: &num_bigint::BigInt) -> (bool, Distance) {
    use num_bigint::Sign;
    let reverse = idx.sign() == Sign::Minus;
    let distance = if reverse { -idx - 1u8 } else { idx.clone() };
    // The expression is always nonnegative.
    let d = match u64::try_from(&distance) {
        Ok(n) => Distance::Encoded(n),
        Err(_) => Distance::BeyondU64,
    };
    (reverse, d)
}
~~~

Retain exact original static key in canonical checked facts/cache key.
This compression is valid solely for current abstract shape comparisons;
a finite-cap extension must prove its own bound. Closed lookup can
normalize total ordinal first and direct index without cloning fixed
payloads. For open lookup track min_preceding and whether max is
unbounded. Traverse forward or reverse; fixed origin candidate if
d >= min and (unbounded || d == min); repeat if d >= min, then
max becomes unbounded. Advance minimum only for fixed segment.
Visit all relevant segments even when payload join has become Any:
slot authority depends on origin and presence, not joined type.
Production can record candidate payloads and small origin summary
(None / OneFixed / Variable) instead of allocating Origin per segment.
The reference returns candidates for differential tests.

### Integration with actual projection normalization

ProjectionNormalizationContext (projection.rs:56) owns &mut QueryBudget,
&CancellationToken, active projection set, proof-goal dependencies and
normalization depth. ProjectionNormalizationResult already contains
Normalized, Symbolic, Incomplete, Unknown, Blocked, Dynamic, Ambiguous,
Recursive, Cancelled, BudgetExceeded and InternalFailure. Do not add a
second global query budget. Use existing normalize_type and cycle
discipline. Shape traversal charges relevant visits with budget.charge_step
and polls cancellation using the existing convention; account key bit
length, output canonical join and selected shape interning. Preserve
terminal outcomes exactly, not convert them to Never or Any.

~~~rust
// Proposed seam inside IntrinsicTypeOperation::TupleAt.
// Resolve existing canonical owner/selector authority before calling.
let Some(idx) = exact_static_integer_argument(store, arguments) else {
    return Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback));
};
match tuple_integer_facts(store, subject_ty, &idx, context) {
    Ok(TupleFactsOutcome::Resolved(facts)) =>
        Some(normalize_type(store, facts.payload_type, context)),
    Ok(TupleFactsOutcome::Uninhabited) =>
        Some(ProjectionNormalizationResult::Normalized(store.never())),
    Ok(TupleFactsOutcome::Symbolic) =>
        Some(ProjectionNormalizationResult::Symbolic(symbolic_fallback)),
    Err(terminal) => Some(terminal),
}
~~~

The new helper is invoked only after static argument classifier/owner
validation; if argument is invalid the existing type-member diagnostics
still apply. Symbolic vs blocked is selected by actual evidence, not
by failed conversion. Avoid borrow conflict by collecting payload IDs
while borrowing normalized shape, release borrow, then call store.union.
Do not call store.union repeatedly per candidate or per nested union
branch. Use one canonical join for all resolved alternatives.
If a caller needs local rigid evidence, derive it from the same
candidate/source component set using existing rigid adapters; TypeId
alone cannot transport a local rigid witness.

### Union folding

For inhabited alternatives maintain can_succeed and can_fail, plus
slot state and joined payload candidates. Guaranteed contributes
(success=true, fail=false), Impossible (false,true), Conditional
(true,true). Ignore uninhabited alternatives only with positive
proof; an all-uninhabited union has separate outcome. Common fixed
slot requires every inhabited alternative Guaranteed and identical
coordinate. For named access prove same exact label separately.
If unresolved alternative remains, no exact presence/fixed slot;
preserve symbolic projection or ratified conservative bound. Do not
silently drop non-Tuple alternative. Generic type-member authority
on a union is a separate ordinary lookup requirement.

### Range proof: finite breakpoints, not length enumeration

For a valid integral Range, each raw bound is a function of total
cardinality N. For k>=0 the exclusive bound is min(k,N), inclusive
upper is min(k+1,N). For k<0 the exclusive is max(0,N+k), inclusive
upper is 0 when N < -k, otherwise N+k+1. The inclusive negative case
has a discontinuity at N=-k; it is not max(0,N+k+1).
An omitted lower is 0 and omitted upper N. Apply descending-empty
after raw bounds; never use invalid coordinate as empty.

For open normalized shapes N ranges over integers >= fixed_count.
Each relevant affine margin (a-b, a-c, N-b, etc.) has at most the
two endpoint breakpoints. For each breakpoint B > minimum, evaluate
B-1 and B, plus minimum. On the unbounded final interval evaluate
margin at last and last+1 to obtain slope. A nonnegative predicate
requires all finite samples >=0 and final slope >=0; equality requires
all samples zero and final slope zero. This proves the predicate for
all cardinalities in the abstract domain, including very large keys.
Use BigInt production arithmetic. The std-only reference uses i128 over the i64 endpoint domain; the
BigInt extension implements exact arbitrary-precision integral endpoints.
Both expose the same proof-domain algorithm and are cross-checked.

Apply ordered policy:
1. closed -> normalize on exact count and select fixed entries.
2. all N satisfy a=0,b=N -> receiver; all N satisfy a>=b -> Unit.
3. raw a,b constant, a<b, within fixed total prefix -> exact subshape.
4. N-a,N-b constant, N-a>N-b, within fixed total suffix -> exact subshape.
5. proven b=N universally (including omitted upper or inclusive -1) and a constant at fixed-prefix boundary -> remove
   that prefix, preserve remaining fixed entries and original tails.
6. otherwise lane envelope, canonicalizing empty lanes.
This policy must not become optional when proof is computationally
easy. If a new policy strengthens beyond current normative tests,
amend spec 25 separately. Construction of result type from selected
entries preserves lane and order. Fixed suffix includes positional
entries only if no intervening open segment when traversing backward.
Runtime slice coordinates and checked result type remain separate.

### Additional qualification

tuple-extreme-coordinates.telos includes +/- 2^64, minimum i64 and
clamped BigInt range endpoints. The std-only Range test domain is narrower; the BigInt extension
checks exact integral endpoints. Production must still test the actual
StaticInt/BigInt adapters and canonical Number/Float conversion. tuple-key-authority.telos contains
static generic I: Int and erased callable tests; do not mistake
symbolic static argument for runtime parameter. Existing source
fixtures for Map and reflection require bottom-tail closure and
declared tail distinction. Add independent tests of all terminal
projection outcomes and canonical union payload equality, not just
reference kernel candidate origins.

### Evidence and raw-affine proof reconciliation

Use the explicit raw-bound proof in spec 25, never the descending-normalized end for affine slope reasoning. Both Rust reference kernels use raw margins; the Python oracle now independently tests boundary crossings and the final slope. At/Element observation inclusion does not imply covariance of Positionals/Labeled/Map. Use existing relation proof outcomes for required/tail inhabitance: proven empty, proven inhabited, unresolved; only authoritative positive proofs permit exact presence, and symbolic or incomplete outcomes retain their own status. A conservative unbounded maximum for an unresolved tail is not exact cardinality. See 02/05/25.
