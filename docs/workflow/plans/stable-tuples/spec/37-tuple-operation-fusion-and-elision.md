# Tuple operation fusion and elision

**Status:** Draft normative optimization architecture.
**Depends on:** 09-structural-accessor-lowering.md, 12-runtime-intrinsic-tuple-members.md, 13-dynamic-tuple-access.md, 15-o1-tuple-views-and-slicing.md, 16-tuple-realization-materialization-and-escape.md, 17-invocation-windows-and-tuple-rest-capture.md, 18-private-argument-assembly-and-forwarding.md, 22-lazy-metadata-backed-reflection-tuples.md, 23-reflection-tuple-projection-fusion.md, 25-tuple-lookup-and-slice-shape-calculus.md, 27-portable-checked-tuple-evidence.md, 29-portable-tuple-runtime-recipes-and-constants.md, 30-tuple-executable-instructions-and-validation.md, 36-virtual-product-provenance-and-scalar-replacement.md.
**Owns:** Shared product operation planning, composition rules, carrier elision and authorized fallbacks. 23 remains the owner of reflection-specific semantics and fusion requirements; 25 owns type calculus.

## Purpose

The useful abstraction is a producer of a complete logical Tuple followed by a consumer that needs only some of its observations. Remove the intermediate carrier when the consumer can answer from the same authenticated constituents. Fusion applies to scalar literals, stable root/views, frame-local captures and metadata producers, not merely a special syntactic chain.

Do not implement an optimizer-side Tuple type calculus. Consume the checked result and admission facts already established by the checker. A runtime-known count may authorize a physical operation, but never changes the mandatory static type or creates a semantic static key.

## Existing authority seams

telos-core/src/modules/semantic_lowering.rs publishes ResolvedInvocationSpec (target, arity, call_environment_recipe), runtime_intrinsics and associated products. telos-core/src/vm/runtime_intrinsic.rs maps TupleSize to the TupleValue fast shape and delegates to the tuple_raw_size_kernel. telos-core/src/primitive/tuple.rs currently annotates internal rawSize as pure and TupleSize; this is not blanket authorization to bypass arbitrary public methods named size, at or get. The public Tuple wrapper surface is being migrated by 10/11. telos-core/src/compiler/lib/product_opt.rs currently recognizes GetDataComponent projection paths; generalized Tuple fusion is not implemented by that fact.

Use the same checked callable/route or structural evidence from 27, and the existing runtime intrinsic proof infrastructure where applicable. A declared pure operation may still have receiver/argument evaluation and failure obligations. Native implementation contents alone are not a portable optimization proof.

## Operation model

Illustrative plan vocabulary (not a new guest API or required bytecode set):

~~~rust
enum ProductObservation {
    Count(LaneSelection),
    StructuralSlot(CheckedTupleSlot),
    Lookup(CheckedLookupRef),
    LaneProjection(LaneSelection),
    Slice(CheckedSliceRef),
    Iterate(CheckedIterationRef),
    Expand(CheckedExpansionRef),
    Forward(CheckedRestMappingRef),
    ExactType(CheckedTypeObservationRef),
    Equality(CheckedOperationRef),
    Hash(CheckedOperationRef),
}
struct ProductOperationPlan {
    origin: VirtualProductRef,
    operation: ProductObservation,
    result: CheckedResultRef,
    evaluation: EvaluationSchedule,
    required_capabilities: ProductCapabilities,
}
~~~

The provider advertises only actually supported operations: count by lane, read visible lane coordinate, normalize/translate total index, ordered label observation, safe label lookup, cursor, exact runtime type recipe, or stable backing realization. Use existing runtime view helpers and extend them as needed, rather than duplicate per-origin semantics. A capability is a verified implementation/authority relationship, not a user trait witness or a blanket guarantee that every carrier operation is O(1).

A derived view carries a compact visible coordinate transform, not new proof of a static slot. Track evaluation events separately from shape transformations. Do not change receiver/key/argument evaluation order or replay a producer when a consumer observes it repeatedly.

### Ordered evaluation barriers

The schedule is a partial order of source-mandated events with the ordinary path's observable ordering, not just a list of operands. Record receiver/argument evaluation, required route/guard selection, key/label reservation and validation, producer acquisition and snapshot establishment, range normalization, selected constituent observation and typed result obligations. The operation's original failure boundary and conditional control flow are part of the schedule. Do not invent extra guest-visible operations.

For t[makeRange1()][makeRange2()], finish the first operation's required validation/failure and establish the first visible result/snapshot before evaluating makeRange2(). Eliminating the intermediate carrier does not authorize moving the first range's failure after the second operand. Similarly a guarded fast path must preserve ordinary dispatch/interception on guard failure and must not execute receiver/key effects twice. Required reification/initialization errors cannot move across a later observable operation; only permitted lazy work (22/24) can be deferred. If a schedule cannot be maintained, retain the ordinary operation at the necessary boundary.

## Shared composition rules

| Composition | Possible fused physical plan | Mandatory retained obligations |
| --- | --- | --- |
| Construct -> fixed projection | Evaluate construction operands, read selected leaf | Exact checked slot; all required effects, label validation |
| Construct -> size | Evaluate operands, return known count | No omission of effectful children |
| Lane -> size | Provider lane count | Lane/receiver authority and evaluation |
| Slice -> size | Normalize range, compute visible length | Valid range and failure semantics |
| Slice -> slot/index | Normalize outer range, normalize index in result, translate | Both coordinate contracts; correct safe/raising result |
| Slice -> slice | Compose normalized visible transforms | Each range checked against its own input length |
| Lane -> slice | Restrict visible lane then normalize range | No hidden opposite-lane data |
| Rest -> count/project | Use admitted residual mapping | Stable frame contents and live owner |
| Rest -> forward | Compose outgoing admitted argument mapping | Call selection, order, rooting and overlap |
| Metadata -> count | Read committed sequence count | Authenticate producer/snapshot; no descriptor reification |
| Metadata -> lookup | Normalize and read/reify selected entry | Actual bounds and typed Option/raising result |
| Metadata -> expansion | Stream selected entries | Required reification, duplicates, rooting and failure order |

Apply only when the consumer is authenticated and intermediate observation/escape is absent or explicitly supported. A whole product observation may use a stable view or direct streaming kernel without dense realization if that is semantically equivalent. Opaque consumers require realization (38).

## Visible-coordinate calculus

For a finite root or metadata sequence with visible lane lengths p,l, a slice uses total order p followed by l. Normalize using the exact Range and descending-empty rules of 13/15, with arbitrary precision endpoint handling before narrowing. Consume only valid normalized bounds 0 <= a <= b <= p+l. Use spec 15's canonical coordinate algorithm: positional endpoints min(a,p), min(b,p); labeled endpoints max(a,p)-p, max(b,p)-p. This fixes the zero-length lane coordinates as well as positive intervals. Compose with ultimate-root offsets using checked arithmetic; if both lanes are empty the result is Unit. The finite independent audit enumerated 4,185 intervals and 71,181 nested compositions, not runtime normalization or VM execution.

For a nested slice, normalize its endpoints against the first slice's length, not the original root. If a second index is negative, normalize it against the visible length before translating into the provider. Do not normalize using the hidden root length. When crossing the lane boundary, use the first slice's actual visible p/l. View-of-view composition is constant in chain depth after each transform is normalized; it does not imply that materializing a new exact type or label index is constant time.

Example: root positional [A,B,C], labeled [x:D,y:E]. Slice [2,5) has [C,x:D,y:E]. A subsequent [-1] selects y:E. A positional projection followed by [-1] selects C. A labeled-only view uses labeled coordinate 0 for x; it never reads original total coordinate 0. Preserve labels in result views.

Use spec 25 for static slice result policy. A known shape envelope does not certify a physical offset. Conversely an optimizer constant count cannot narrow the checked slice type. Extreme Int/Range inputs must not create magnitude-proportional work or unchecked casts.

## Lookup and result specialization

A structural dot uses an admitted fixed lane coordinate, no synthesized send. Explicit at/get/subscript remains a callable semantic operation even when optimized to the same physical read. For resolved static lookup:

| Fact | Allowed physical action |
| --- | --- |
| Guaranteed with fixed slot | Read verified provider slot |
| Guaranteed without fixed slot | Compute actual visible coordinate; omit only user-visible failure path justified by proof |
| Conditional | Preserve absence/failure branch |
| Impossible safe | Evaluate required inputs, construct correctly typed None |
| Impossible raising | Preserve admitted diagnostic/runtime failure contract (25) |
| Dependent or genuinely runtime | Retain checked dependent/broad result; perform actual lookup |
| Uninhabited receiver | No reachable successful read |

A runtime-only constant may simplify the emitted branch if ordinary optimizer proof suffices; do not promote it into a normative static result. Safe results must realize the actual checked Option payload contract, including None/Option<Never> and recognized common union routes (29). A direct Value leaf is not an Option result. Preserve receiver/key evaluation, generic substitution and callable identity. Do not fold static failure of a valid generic body's specialization into a new source rejection.

## Reflection producer fusion

Consume exact source authority from 22/23: committed immutable metadata or authenticated overlay, valid environment and stable sequence range. Counts read metadata directly; a selected element is reified once per required observation under existing memoization policy. A lazy stable carrier may be the correct escaping result even when no intermediate carrier is needed on the fused path.

Do not skip producer-level errors, source acquisition/validation, metadata pool lifetime or required type instantiation. The absence of reification for unobserved entries is valid only after the sequence's metadata authority has been established. Budget exhaustion during a required semantic or metadata acquisition operation is not permission to silently return zero, None or broad type. Distinguish acquisition from element observation counters. No arbitrary user method called arguments or parameters is a certified producer.

## Expansion, iteration and forwarding

A cursor yields visible entries in the required lane order. It may stream from a scalar provider, stable backing or metadata without allocating an intermediate Tuple or full temporary vector. For an expansion, evaluate the source once and retain it rooted while appending entries. Validate duplicate labels at the specified boundary; do not evaluate later source contributions after failure. Do not assume an expansion is pure because its result is immutable.

Forwarding composes admitted argument mappings, not selector spelling. Preserve mode, fixed parameter consumption, setter operand, exact labels and outgoing call admission. Overlapping/reentrant windows require staging or promotion if backing contents are not stable. Repeated forwarding cannot consume the source. A builder drain may consume private assembly, never the immutable rest value.

Iteration may use an existing canonical cursor protocol only with exact operation/effect authority. User callbacks, overridden methods, iterator state, iteration errors and nonlocal control flow are not eliminated by fusion. A streamed equality/hash can avoid a Tuple carrier only if it invokes required component semantics in the same order. Structural exactness is not ordinary ==; identical backing does not establish reflexivity for every arbitrary component equality contract. No short circuit based solely on physical identity. Preserve topology/ordered labels, component comparison order, short-circuit behavior and effects under 01/15/16. A cached ordinary hash requires stable child hash observations (19), not mere Tuple immutability: children may contain mutable or identity-bearing objects. Structural exactness, ordinary equality/hash and semantic typed fingerprints are distinct operations.

## Planning algorithm and fallback

1. Resolve producer and consumer from existing checked lowering products, preserving all site dependencies.
2. Build compact provenance (36) and required evaluation schedule; verify capability, visible transform, lifetime and checked result contract.
3. Select a direct operation, composed view/window, or realization frontier (38). Do not enumerate large open tails or eagerly reify metadata to prove counts.
4. Validate the proposed emission and operand capacity before committing lowering; retain the ordinary checked operation if optional proof is unavailable.
5. Preserve source mapping, generic/native recipes and executable validation linkage (30). New portable operation forms follow 31.

Prefer simple finite rewrite rules over a global algebraic optimizer in the initial stage. Bound composition length, planning work and code growth; fall back safely without changing inference. A fused operation that cannot be safely exported is lowered to compatible checked bytecode, not serialized as an unverified compiler pointer. Reflection, lookup and carrier proofs remain separately diagnosable.

## Qualification

Test barrier order with an invalid first range and an effectful second range, throwing key/receiver, duplicate reservations, guarded/intercepted calls and lazy acquisition failures; verify no duplicate evaluation on fallback. Test producer-by-consumer parity for fixed scalar, root/view, rest window and metadata. Include mixed lane boundaries, negative and huge indices, nested slices, descending/invalid ranges, exact and conditional lookups, typed Option, named getter collisions, side-effectful construction, duplicate expansion, repeated forward, reentry, ordinary equality/hash and source-denied operation authority.

Observe no Tuple carrier for qualified nonescaping count/projection, no hidden root reads, no metadata element reification for count, one selected reification for a fresh lookup, and no intermediate carrier/vector for qualified streaming. Attribute actual work separately from compilation plan selection; verify Disabled mode and independent native/ordinary fallback. Existing fixture protocols are semantic inputs, not proof of allocation elimination.
