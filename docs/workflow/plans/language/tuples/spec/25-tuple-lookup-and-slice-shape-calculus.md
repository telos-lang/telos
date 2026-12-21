# Tuple lookup and slice shape calculus

**Status:** Draft normative proposal  
**Depends on:** `01-canonical-tuple-value-semantics.md`, `02-tuple-type-shape-and-open-lanes.md`, `03-variadic-binders-as-tuple-values.md`
**Owns:** Lookup payload/presence/slot calculus, mandatory checked callable refinement and slice typing.

## Purpose and authority

This specification is the shared semantic authority for cardinality, integer/Symbol lookup, presence, fixed-slot evidence, and slice typing. Type-member normalization, expression checking, static evaluation, artifact validation, and optimization must agree on it. Result typing is mandatory semantic behavior; physical optimization is not.

## Shape domain

For a normalized, inhabited, non-symbolic Tuple type, the total-order pattern is:

```text
P0 ... P(p-1) Ptail* L0 ... L(l-1) Ltail*
```

Spec 02 owns shape formation, canonicalization, prefix subtyping, and construction bounds. The calculus consumes that normalized shape: fixed entries are required lane-relative prefixes, nonempty-capable tails admit zero or more entries, and labeled tails exclude all fixed labels. Unconstrained uses Any; bottom tails normalize to Closed.

Use independent positional and labeled cardinality intervals. For this shape domain the minimum is the number of fixed entries and the maximum is that number if the lane is effectively closed, otherwise unbounded (in the abstract language domain; implementation capacity is separate). Total cardinality is their sum. Symbolic or richer shapes must use proven bounds, not assume these simple intervals are exact.

A fixed entry of bottom type makes the whole shape uninhabited; do not authorize executable projections by vacuous universal reasoning. Use existing bottom/unreachability semantics. Nontrivial inhabitance uncertainty must be handled conservatively. A bottom tail is effectively closed for lookup and cardinality and canonicalizes to Closed under spec 02 before proper-type interning/reflection.

## Integer lookup

For an inhabited receiver domain T and compile-time integer I, At(T,I) is the canonical join of all successful payload types at I over inhabitants of T. The join of an empty successful-result set is Never. A proven uninhabited receiver has payload Never and separate uninhabited evidence, not executable presence/slot authority. Negative indices are end-relative; -1 denotes the last entry. Integer lookup uses the same total-order and index-normalization contract at runtime. At is total on valid Tuple subjects and Int static arguments; an unresolved subject or key produces a symbolic projection, not an error or Any merely because it is unresolved.

Three independent facts are derived:

```rust
struct TupleLookupFacts {
    payload_type: TypeId,
    presence: LookupPresence,
    fixed_slot: Option<TupleSlotCoordinate>,
}

enum LookupPresence {
    Guaranteed,   // every inhabitant admits this key
    Conditional,  // success and failure are both possible
    Impossible,   // no inhabitant admits this key
}
```

The above states describe a resolved inhabited domain. Represent unresolved symbolic analysis separately; a conservative approximation, when required, must not falsely assert exact presence. An uninhabited subject is handled separately from the three states. A fixed-slot proof requires guaranteed presence and the same required lane-relative coordinate across all admitted alternatives; for named projection, the requested canonical label must also match at that coordinate; identical payload types alone are insufficient.

### Algorithm for normalized prefix/tail shapes

For nonnegative I, traverse the segment pattern forward with distance d = I. For negative I traverse it backward with distance d = -(I + 1), using checked or wider arithmetic. Track the minimum and maximum possible number of preceding entries (maximum may be unbounded). A fixed segment is a candidate if d belongs to that interval; then increment both bounds. A nonempty-capable repeat is a candidate if d >= minimum preceding count; then leave minimum unchanged and extend maximum to the admitted bound. For the ordinary unbounded-tail model the maximum becomes unbounded. Skip effectively closed repeats. The abstract repeat has unbounded extent; physical capacity is not an additional type constraint. A future normative finite-arity model would require a different proof including the joint total-arity bound, and is not part of this specification. An approximation must not publish exact Conditional/Impossible or fixed-slot facts without proof.

Join candidate payload types using the canonical type join. Classify presence using total cardinality: Guaranteed if d < minimum size; Impossible if a finite maximum size <= d; otherwise Conditional. A unique fixed candidate with Guaranteed presence supplies its original lane-relative coordinate. Repeat candidates never authorize fixed-component dot projection in this algebra.

The algorithm needs no enumeration of hypothetical lengths and must not allocate proportional to the numeric index. Closed-shape indexing should directly select its fixed entry. Use checked index/arity conversions and preserve the language Int domain, including its most negative representable value.

### Examples

| Subject | Key | Payload | Presence | Fixed slot |
| --- | --- | --- | --- | --- |
| () | 0 | Never | Impossible | none |
| (Int, String) | -1 | String | Guaranteed | P(1) |
| (*: String) | 0 | String | Conditional | none |
| (Int, *: String, ready: Bool) | 1 | String \| Bool | Guaranteed | none |
| (Int, *: String, ready: Bool) | 2 | String \| Bool | Conditional | none |
| (Int, *: String, ready: Bool) | -1 | Bool | Guaranteed | L(0) |
| (Int, *: String, ready: Bool) | -2 | Int \| String | Guaranteed | none |
| (Int, *: String, name: String) | 1 | String | Guaranteed | none |
| (name: String, **: Bool) | -1 | String \| Bool | Guaranteed | none |
| (*: Never) | 0 | Never | Impossible | none |

## Symbol lookup

Use canonical exact Symbol identity, including selector/subscript shape. For a fixed label, return its declared payload, Guaranteed, and Labeled(i). For a non-fixed label, a closed/effectively closed labeled lane yields Never/Impossible; a typed-open lane yields its payload/Conditional; an unconstrained lane yields Any/Conditional. No positional entry participates. Unknown runtime Symbol keys use the declared broad bound Labeled::Element, not Element. For an empty labeled lane, even a dynamic Symbol has no successful result. If another lane makes the whole receiver uninhabited, this broad signature may still describe its structural labeled lane; a resolved observation on the proven uninhabited whole receiver supplies no successful payload or executable authority.

Public Symbol-valued type members are deferred until the static argument domain is qualified. The internal lookup relation is mandatory now; unresolved generic Symbol lookups must retain a dependent internal result or a documented sound bound until a precise public projection is supported.

## Unions and generic subjects

For a union of recognized Tuple alternatives, first establish the inhabited alternatives. A union with no inhabited alternative and a complete proof of emptiness has the separate uninhabited outcome, never vacuous Guaranteed or fixed-slot authority; unresolved inhabitance remains incomplete. For the inhabited alternatives, join successful payloads; Guaranteed requires all inhabited alternatives to guarantee presence, Impossible requires all to exclude it, otherwise combine as Conditional (or unresolved if proof is incomplete). A common fixed slot is valid only if each inhabited alternative authorizes the same lane-relative coordinate. For named structural access each alternative must also prove the same canonical label there and definitive behavioral miss. For ordinal access each must prove the same fixed coordinate. Do not treat a non-Tuple or Dynamic alternative as a Tuple. General union route resolution remains governed by ordinary language rules; only specialize routes whose canonical contract is proved on every applicable alternative.

At and observation-derived Element are monotone under sound receiver value-domain inclusion, when their authoritative results are resolved; At(T,I) <: Element(T). This does not imply monotonicity of topology-preserving type transformations or arbitrary type-member applications (05). Lane projections and their element bounds distribute over Tuple alternatives where the type system permits those projections. Unresolved variadic lane substitution preserves the symbolic dependency, including At<0> in first and At<-1> in last. Generic specialization may refine checked facts, but must not silently change structural/callable identity or introduce an optimizer-dependent source diagnostic.

## Canonical callable refinement

Only the selected canonical Tuple route (or a separately certified equivalent contract) authorizes refinement. Method spelling, a receiver name, optimizer devirtualization alone, or an arbitrary native signature is insufficient. Check route selection and arguments first. Then establish the static key using the normative static-expression domain, and refine the checked result before contextual result checking. If overload inference depends on contextual results, integrate this step into candidate checking without inventing a separate selector-resolution algorithm.

| Operation | Unknown key result | Known key result |
| --- | --- | --- |
| at(Int) | Option<Element> | Option<At<I>> |
| integer subscript | Element | At<I> |
| get(Symbol) | Option<Labeled::Element> | Option<label payload> |
| Symbol subscript | Labeled::Element | label payload |
| range subscript | lane-preserving envelope | Slice type (below) |

The declared broad signature remains the erased callable-value contract. Indirect calls only retain refinement if the language carries the exact dependent contract through that boundary. The canonical native implementation must satisfy the refined contract for all legal receiver representations. Do not rely on ordinary generic variance to justify narrowing an arbitrary callable result. In particular, an Option-returning native must construct or expose an Option compatible with the specialized payload type, not merely return a broadly instantiated Option and relabel its TypeId. If Option is reified or invariant at the relevant boundary, the native ABI, runtime recipe, or certified adaptation must explicitly establish the specialized result. For a proven common canonical union safe-lookup route the checked result is Option of the joined payload; construct or certifiably adapt to that result as required below. Do not globally normalize a union of unrelated Option-producing results. Validate this independently of optimization, including None, Some, and imported/reified generic calls.

Literal Int/Symbol keys, unary negative Int expressions, and values determined by the normative static evaluator qualify. Range keys qualify when all relevant bound/endpoint semantics are known. A runtime immutable binding or optimizer constant is not automatically a semantic static value. Required static evaluation exhausting a budget is a diagnostic, not a reason to silently widen. A genuinely runtime key classified as such by the normative static-expression rules is not a failed required evaluation; it uses the broad signature. Invalid static Range coordinates follow the existing Range/static-evaluation error contract, rather than being classified as an impossible integer/Symbol lookup. Evaluate receiver and key according to source evaluation semantics even when the result can be folded.

For ordinary source checking, a proven impossible raising constant lookup is a static diagnostic. A safe lookup remains valid and returns Option<Never> (None). Unknown runtime keys retain runtime error semantics, including on Unit. A generic body accepted with an unresolved potentially failing lookup does not become ill-formed merely because later optimizer specialization proves failure; it preserves the raising behavior. A language-level generic obligation may independently require presence. Option wrapping and error semantics must not be erased when lowering.

## Slice typing

The semantic image of a valid slice is the set of visible Tuple shapes obtained by the canonical Range.rawSliceBounds(size) and descending-empty semantics owned by spec 13. Invalid coordinates preserve the Range failure contract and do not produce a successful slice. For the initial precision policy, apply static range typing only to valid normalized integral coordinates under that contract; do not assume arbitrary Range values are valid or use an invalid coordinate as evidence for Unit. The image preserves each selected entry's lane, order, label and payload. A singleton slice is still Tuple, and an empty slice is Unit.

### Initial mandatory precision policy

1. A known range on a closed shape produces its exact closed subshape, including labels.
2. A provably whole-shape range returns the receiver type; a provably empty range returns Unit.
3. A finite nonnegative interval whose normalized bounds are proven constant and wholly inside a fixed total-order prefix produces the exact fixed subshape. An end-relative interval whose normalized distances are proven constant and wholly inside a fixed total-order suffix likewise produces the exact fixed subshape. The fixed suffix is found by traversing segments backward until the first nonempty-capable repeat; it is not restricted to labeled entries. A suffix whose normalized upper bound is universally the total cardinality and whose lower bound is a constant fixed-prefix boundary before any unresolved segment preserves the remaining fixed entries and remainders. This includes an omitted upper bound and an inclusive upper bound of -1. The initial policy selects the entire resulting shape by these ordered tests; a stronger per-lane partial-shape refinement is a future normative extension, not an implementation-dependent alternative.
4. For other open shapes, the initial mandatory result is the canonical lane-preserving envelope defined below. A future normative revision may strengthen this rule. Do not make union expansion or type precision dependent on optimizer settings or incidental resource budgets.
5. Unknown runtime range uses the lane-preserving envelope. Symbolic receiver projections remain symbolic until substitution.

For resolved integral bounds the proof procedure must be independent of numeric endpoint magnitude. Let a(N), b(N) be the RAW clamped lower and upper coordinates from spec 13, before descending-empty normalization. Never test an affine predicate on max(a(N), b(N)): that function introduces an extra crossing that need not occur near either endpoint magnitude.

For each endpoint k, with inclusive flag c (0 for lower), the raw-bound breakpoint is -k when k < 0, otherwise k+c. The negative inclusive upper jumps at N=-k; test both B-1 and B for every breakpoint B greater than minimum cardinality m. Also test m. Let H be the largest sample. Every affine margin f of raw a, raw b and N is affine on each partition of the feasible integer cardinality domain. Prove f >= 0 by checking all samples and f(H+1)-f(H) >= 0; prove f == 0 by checking all samples and f(H+1) == 0. These are proofs on the unbounded final interval, not merely two successful concrete tests.

Apply the ordered policy: (1) exact closed selection; (2) Whole if a=0 and b=N universally, then Empty if a-b>=0 universally; (3) nonempty constant raw bounds inside the fixed prefix, then nonempty constant end-relative distances inside the fixed suffix; (4) constant a within the fixed prefix and b=N universally, preserving the remaining fixed entries and tails; (5) envelope otherwise. A syntactically present upper bound may satisfy b=N (for example ..=-1), and has identical precision to an omitted upper bound if the same proof holds. Runtime descending normalization remains max(a,b) only AFTER raw-bound evaluation. For example 10..-10 on (*: Int) has empty results through N=20 but positive lengths thereafter: the final raw margin a-b has negative slope, so the Empty proof fails. Whole and empty tests precede fixed-prefix, fixed-suffix and open-ended prefix removal. A fixed prefix/suffix consists of consecutive required segments before the first nonempty-capable repeat in the corresponding traversal direction. If the ordered tests do not prove an exact transformation, return the envelope. A budget limit is not an additional test or fallback rule.

The general envelope is conceptually (*: T::Positionals::Element, **: T::Labeled::Element), with absent/effectively empty lanes closed. Implement the envelope as a canonical internal type operation if nested projection or remainder syntax cannot express it directly. Do not collapse both payloads into one complete-lane union.

Examples: for (Int, *: String, ready: Bool), [0..] retains the receiver type, [1..] gives (*: String, ready: Bool), [0..1] gives (Int,), and [-1..] gives (ready: Bool). The exact image of [0..2] is (Int, String) | (Int, ready: Bool); the initial general open-slice fallback need not synthesize this union. A future precision milestone may specify bounded union enumeration or richer compact cardinality/segment types. For (*: Int), [0..3] has an exact finite image of lengths 0 through 3; do not enumerate millions of arities for a large range. A sound representable type is required, not unrestricted globally minimal type synthesis.

For union receivers apply the policy per inhabited recognized alternative and join the resulting shapes, subject to normal canonical union normalization. A provably uninhabited receiver contributes no successful slice result (bottom/unreachability under the ordinary checker); it cannot authorize a physical read. Do not infer Unit merely because there is no receiver inhabitant. Preserve correlations where the result algebra represents them; never use At<I> payload unions alone to reconstruct labeled topology.

## Checked products and lowering

Store or reconstruct authenticated receiver authority, canonical operation identity, static key, payload/result type, presence and optional fixed slot. A structural dot operation is not a callable; an explicit lookup remains a callable semantic operation even if lowered to the same physical slot read. For static ranges carry the checked range and specialized result shape, plus any proven coordinate transformation needed by lowering. Static evaluator and imported artifacts consume checked authority rather than re-deriving legality from syntax.

Possible lowering: fixed scalar or lane-relative slot, guaranteed total-index read without a user-visible bounds failure path, checked lookup, shape-level label lookup, virtual slice, shared view, or ordinary canonical native invocation. Safe impossible operations yield None only after required receiver/key evaluations. Preserve effects, exceptions, Option construction, evaluation order, and view-relative coordinates. Semantic type precision does not prove an unboxed physical storage representation. Artifact validation must reject forged payload/slot/presence, incompatible receiver or operation authority, and unchecked coordinate truncation.

## Query cost and conformance

Cache reusable shape facts by canonical receiver and canonical static key plus semantic contract revision. Preserve behavioral-resolution dependencies at expression sites. Closed integer lookup and cardinality should be O(1) with appropriate shape access; open lookup is bounded by relevant fixed entries and join cost, not key magnitude. Runtime O(1) view construction does not imply O(1) exact semantic slice-type interning.

Required tests include the examples above, both open lanes, bottom tails, uninhabited fixed entries, extreme signed indices, canonical selector-shaped Symbols, duplicate labels, computed-label and expansion prefix counterexamples, common and differing union coordinates, generic first/last substitution, static vs optimizer-only keys, resource exhaustion, impossible safe/raising accesses, range normalization parity, canonical route identity, ordinary callable erasure, evaluation effects, root/view/metadata/virtual parity, and forged artifact rejection.

The permanent independent oracle is `../scripts/verify_tuple_shape_calculus.py`, with language-neutral expectations under `../scripts/cases/` and scope documented in `../scripts/README.md`. Use finite exhaustive differential fixtures for small shapes: enumerate representative tail lengths and compare concrete lookup/slice outcomes against static payload bounds, presence and fixed-slot claims. For integer lookup choose lengths sufficient to witness all candidates for the tested distance. Tests are evidence, not a substitute for the unbounded shape argument.

## Initial semantic precision boundary

For this feature's initial scope the abstract arity domain is the unbounded finite-shape domain from 02. Thus a sufficiently large Int on a closed receiver is Impossible, while the same Int on an open receiver may be Conditional in the abstract model even when the current machine could not materialize such a large value. This is an abstract typing fact, not a promise of physical success. Runtime bounds remain checked for Conditional accesses; a finite implementation capacity may reject construction but never narrows abstract types or changes presence classifications. There is no maximum-index-proportional iteration/allocation in lookup or slice inference.

Use the canonical join defined in 05, not a solver-dependent alternate normalization. A resolved lookup fact, symbolic dependent term, proven uninhabited subject, genuinely runtime key, and incomplete/error outcome are different states. Only resolved authoritative evidence may justify a fixed slot or an unchecked semantic success path. For a proven uninhabited subject the public At result is Never but presence is not a vacuous Guaranteed or Impossible claim about an executable receiver.

For a recognized canonical union safe lookup whose route and key contract are proved on every inhabited applicable alternative, the required result is Option<J>, where J is the canonical join of successful payload bounds. The selected operation constructs or certifiably adapts its actual result to that contract (11, 24), including None and invariant/reified Option. Do not achieve this by relabeling an incompatible existing Option. If ordinary route resolution cannot establish this common canonical authority, ordinary language resolution applies; no Tuple-specific narrowing may drop an alternative. This is not a general rule equating Union<Option<A>, Option<B>> with Option<A | B>.

For unresolved generic Int keys preserve the dependent At<I> term (including when the receiver itself is concrete); known static substitutions normalize it through the same query. Generic Symbol terms retain their internal dependent authority or the specified sound labeled-lane bound; no public Symbol-valued associated projection is required in this initial scope. A genuinely runtime key, or a callable whose type has erased the dependent relation, uses the broad declared result. Required static demand errors retain their ordinary diagnostic authority (20).

Range normalization consumes only valid coordinates per 13. For known valid integral bounds use the ordered slice policy above, including the whole/empty and fixed-segment tests; dynamic Range uses the canonical lane envelope even if the runtime value happens to equal a statically known literal. More precise finite-union synthesis and partial per-lane shape analysis are deliberately excluded from initial mandatory inference. No optional optimization or query budget may silently choose between these type results.
