# Variadic and rest producer cutover

**Status:** Draft normative migration specification.
**Depends on:** 02-tuple-type-shape-and-open-lanes.md, 03-variadic-binders-as-tuple-values.md, 05-tuple-type-member-algebra.md, 17-invocation-windows-and-tuple-rest-capture.md, 18-private-argument-assembly-and-forwarding.md, 20-static-tuple-evaluation-and-slicing.md, 26-portable-tuple-semantic-type-graphs.md, 27-portable-checked-tuple-evidence.md, 29-portable-tuple-runtime-recipes-and-constants.md, 30-tuple-executable-instructions-and-validation.md, 31-artifact-versioning-compatibility-and-publication.md, 32-universe-tuple-surface-migration.md.
**Owns:** Coherent producer/consumer transition for variadic classification, call admission, rest binding, reification, capture, forwarding and replay. 03 and 17 own the underlying semantic and invocation rules.

## Purpose

There are three distinct abstractions: a proper Tuple classifier/value, a kinded variadic lane term, and private admitted invocation transport. Their migration must preserve their distinct authorities. A global constructor rename or replacing every Pack node in the solver would be unsound.

~~~text
Declared binder / parameter contract
    -> kinded lane evidence and proper classifier
    -> call admission and substitution
    -> checked residual binding type and argument mapping
    -> static value or runtime capture
    -> expansion / forwarding / reflection
~~~

A homogeneous open rest parameter and heterogeneous captured lane have different checked types even when executed through the same physical call layout.

## Current implementation anchors

| Source | Observed producer or consumer |
| --- | --- |
| telos-semantic/src/types/store.rs | Generic classifier open_pack, proper rest projection project_proper_rest_pack, PackFromPacks and lane decomposition |
| telos-semantic/src/types/annotation.rs | Scoped PackFromPacks, Pack/open_pack type annotation and rest admission checks, proper rest projection |
| telos-semantic/src/checker/call.rs | ground_pack_term, PackFromPacks inference, empty Pack binding, open_pack result construction |
| telos-semantic/src/checker/inference.rs | Proper Pack and symbolic PackFromPacks terms throughout conversions, unification, occurs checks and materialization |
| telos-semantic/src/types/relation.rs | callable_rest_capture_domain and coverage shape construction |
| telos-semantic/src/checker/context.rs | Proper Pack construction in call-related semantic contexts |
| telos-semantic/src/checker/associated.rs | Rest projection and associated authority |
| telos-semantic/src/types/projection.rs | normalize_pack_concat, lane normalization and proper/kinded projections |
| telos-semantic/src/static_eval/machine.rs | intern_pack_static_values and Pack residual/value consumers |
| telos-core/src/compiler/lib/class_decl.rs | rest_layout |
| telos-core/src/typing/environment.rs | runtime_rest_capture_shape |
| telos-core/src/typing/arm_contract.rs | Closed rest lane projection and finish_pack_value |
| telos-core/src/vm/dispatch.rs | capture_rest_pack / positional / labeled and owned variants, world rest binding activation |
| telos-core/src/compiler/lib/expr.rs | compile_dynamic_pack_items and private argument assembly |
| telos-core/src/vm/message.rs | Reified arguments and decoding |
| telos-core/src/vm/interception.rs | Fixed generic arguments, replacement argument validation |
| telos-core/src/typing/descriptor_plan.rs | Rest lane type-node planning |
| telos-core/src/typing/descriptor_materialize.rs | Rest parameter descriptor materialization |
| telos-core/src/artifact/validate.rs | Runtime rest selector/callable identity and native signature validation |

Names and exact implementation may evolve with G2. This census identifies migration boundaries rather than requiring literal function names to survive.

## Classification and binding contracts

| Source intent | Public classifier or binding | Internal authority |
| --- | --- | --- |
| Positional type-valued binder *Ts | (*: Type) classifier | Positional kinded lane |
| Labeled type-valued binder **Ls | (**: Type) classifier | Ordered labeled lane |
| Complete type-valued binder ***Es | (***: Type) classifier | Both lanes |
| Homogeneous rest *tail: String | (*: String) in checked body | Admitted residual positional values |
| Heterogeneous *values: *Ts | Tuple<*Ts> in checked body | Bound lane term and exact substitution |
| Empty resolved capture | Unit | Mode remains in binding/transport evidence |
| Runtime open bound | Proper open Tuple | No invented finite exact static lane |

Analogous labeled and complete forms follow 03. These examples are contract notation; the existing admitted grammar and dependent checking rules determine actual source spelling. Do not equate a proper Tuple TypeId with a lane-kind term, or represent a typed tail as a single invented fixed entry.

The classifier of a generic parameter is not the same as its inferred static argument. A type-valued lane can be reified as a Tuple of Type values; type expansion still requires an authenticated kinded extraction. Preserve lexical owner, mode, element classifier, exact label identity, remainder state and independent lane composition.

## Step V1 — proper formation and checked lane bridge

Prerequisites: G1 canonical constructors/relations and G2b solver support for open/symbolic lane shapes. Extend the existing solver and canonical type formation paths; no parallel rest solver. Replace proper Pack classifier formation only when all consumers of that classifier recognize the canonical Tuple and Unit forms.

For resolved lanes, use checked canonical Tuple construction. For dependent lanes retain exact symbolic composition when supported; otherwise use the sound proper admission envelope where authorized by 02/03, never as replacement exact evidence. A lane that becomes empty after substitution yields Unit. Typed Any and Unconstrained retain canonical distinction. Validate both tails and generic binder application kinds before publication (26).

Audit explicit and inferred generic arguments, scoped conversion, beta/substitution, kind checking, unification versus subtype, occurs checks, row/associated projection and deep normalization. All traversals include both tails. A conversion that drops the open remainder cannot be used for cutover. Blocked/exhausted/cancelled demand stays non-success.

## Step V2 — call admission and residual mapping

Keep existing selector resolution, overload applicability and private argument layout. Compute residual lanes after admitting and assigning fixed parameters according to the callable contract. A complete rest captures both admitted residual lanes, not all original arguments before fixed consumption. A labeled rest retains exact remaining labels and encounter order; no label sorting or base-name collapse.

~~~rust
struct CheckedRestBinding {
    owner: StableCallableRef,
    parameter: StableParameterRef,
    mode: RestMode,
    admitted_call: CheckedCallRef,
    residual_mapping: ResidualArgumentMapping,
    classifier: ProperTypeRef,
    lane_evidence: Option<KindedLaneRef>,
}
~~~

Illustrative logical fields; use existing checked callable products and expression/local ownership. Mapping and type evidence are distinct. A mapping may be symbolic until admission; no unresolved coordinate becomes a concrete runtime index. Check coverage of split rest parameters, fixed/variadic combinations, named arguments, empty capture, super sends and setter separation. Preserve the distinction between homogeneous element constraints and exact lane contracts in callable coverage, trait applicability, associated type derivation and CallKey.

A checked body with an ordinary homogeneous rest parameter stays open even when a particular runtime call has one argument. Runtime exact value type may be more precise; do not specialize the ordinary body by incidental runtime count. A generic dependent body retains its symbolic type and normalizes on authenticated substitution.

## Step V3 — static reification and expansion

Migrate the static type-valued capture and proper static value producer together. StaticValueData::Pack and Pack residuals must not be the only way to replay a heterogeneous capture. Reify a finite captured lane as canonical static Tuple/Unit, retaining typed identity, exact Symbol order and child dependencies. Preserve source-ordered checked contributions for unresolved static construction (20/28).

Expansion from a proper Tuple requires the checked bridge or value expansion mode as applicable; it is not a cast of a proper classifier into internal TypePack. Validate requested lane and source domain; preserve dependent substitution and effect order. A source producing both lanes must not lose labels when a complete expansion is requested. A legal positional projection of a mixed source is distinct from falsely admitting the entire mixed source as a positional-only classifier. Existing Record/Map expansions follow their own admitted source contracts; migration does not broaden them.

## Step V4 — dense runtime capture baseline

Before frame-local virtualization, change the rest capture producer and all consumers to durable canonical Tuple/Unit. Replace capture_rest_pack* return contracts only as a coherent slice with heap construction, runtime membership, exact type recipes, parameter/world binding activation, and native/guest consumers. Reuse the established finish_tuple path or equivalent checked product constructor, retaining lane order and exact visible type.

Both borrowed and owned capture paths must be migrated. Verify that zero positional, labeled and complete captures are Unit and no Pack allocation or EmptyPack marker escapes. A mode-specific empty classifier is not a distinct value tag; mode lives in rest metadata.

Private call transport remains an invocation layout and argument window; do not force first-class Tuple materialization for fixed calls. The dense baseline may allocate for a rest binding until 17's physical optimization is implemented; this is a correctness stage, not final allocation qualification.

## Step V5 — reified invocation and descriptor consumers

Coordinate Message, Selector, Invocation, Transformation, CallKey/associated members and attribute paths under 32. Host paths that build public generic/argument sequences use canonical Tuple. A private lane term or selector slot layout must not be exposed as a proper value without validated reification. Runtime type instantiation and descriptor projection must consume the same residual contract as semantic call admission.

Rest descriptors preserve positional/labeled/complete mode and declared element versus lane constraints. Do not replace a declared rest contract with observed finite invocation shape, or convert the private argument shape into a new public Pack descriptor. Update runtime surface tests, recipe pools, callable signatures, exact route identities and native validation as one versioned product boundary (29/31). Source-free import requires the full checked residual and callable authority.

## Step V6 — forwarding and replay

Only after the semantic capture baseline is valid, qualify direct forwarding and view/window elimination. The following are different cases:

| Case | Required behavior |
| --- | --- |
| Immediate complete forwarding | Preserve both lanes and selected order; may reuse admitted layout when valid |
| Positional/labeled partial forwarding | Forward only selected lane; preserve other contributions and evaluation order |
| Fixed prefix plus rest | Compose admitted mapping; do not shift fixed coordinates after unknown segments |
| Repeated forwarding | Each send observes original immutable captured contents |
| Replacement arguments | Revalidate target call/arm, not merely same length |
| Return/store/closure capture | Establish durable backing before source window expires |
| Reentry or overlapping stack moves | Preserve backing contents, not just frame identity |
| Exception/nonlocal exit | Discard private unfinished assembly, retain valid escaped captures |

A frame-local virtual rest value is not an executable proof of stable backing. Validate lifetimes and rooting through 17/30. A zero-copy optimization cannot alter static type, exact value, selector identity, order, exceptions or result recipe. No mandatory Pack object is needed for any of these operations.

## Publication order and compatibility

V1–V3 can be implemented behind internal interfaces while G2b/G3 mature. Publish a new proper classifier only when its checker, static evaluation and dependent call products are coherent. V4–V5 require matching Universe/native authority and runtime recipes; no old proper Pack may cross a new Tuple return boundary. V6 may follow G6 correctness cutover. Independently versioned artifacts follow 31; old checked products missing residual authority do not certify new execution.

Transitional internal adapters may consume legacy carriers while migrating producers under the old contract. They must not establish a permanent mixed public identity or silently reinterpret historical executable semantics. Remove adapters when all producer/consumer paths are qualified (34).

## Qualification obligations

Test all modes with zero/one/many, mixed fixed/rest, typed element vs exact heterogeneous lane, nested generic owners, open tails, static expansion/replay, labeled order, duplicate/invalid expansion failure, union and dependent substitutions, explicit and inferred generics, partial/complete forwarding, dynamic and typed interception, selector/setter contracts, replacement argument errors and escaped/repeated capture.

Compare ordinary checked binding type, canonical runtimeType, actual value, checked admission mapping and source-free import. Use mutation tests for wrong mode, owner, mapping, lane order, scope, payload and native result. Exercise both borrowed and owned capture, fixed calls without carrier allocation, GC/reentry/overlap when virtualization is introduced. The G1 oracle does not qualify G2b or rest producer cutover. Any unresolved static demand or kinded-lane obligation must not be hidden by widening required static terms. The local demand/replay and proper open solver focused results do not qualify complete binder capture or rest producer cutover.
