# Static Tuple values, runtime descriptors and metadata fusion

**Implements:** specs 19–24, 28–29, 32, 36–38, 42, with operation contracts 13/25. Preserve validated deferred type authority and acquisition barriers; P10–P12 own physical witnesses.
**Gates:** G6 static/descriptor correctness, G7 metadata carriers/fusion.
**Anchors:** static_value/store.rs, static_eval/{machine,residual,value_cost}.rs,
semantic artifact static_import/export; telos-core/src/typing/
{descriptor_plan,descriptor_materialize,descriptor_project,environment,
identity,overlay,relation,membership}.rs; Universe reflect/type_descriptor.telos;
compiler/lib/product_opt.rs; reflection route/member snapshot paths.

## Static backing

Current static Tuple flat storage and richer StaticPack backing/view
duplicated. Migrate the richer immutable backing model under Tuple
semantic identity. Static handles may represent ultimate backing plus
visible independent lane ranges; Unit canonical empty. Shape/topology
contains exact canonical labels. Maintain semantic equality/content hash
of visible sequence independent of backing/view ID; physical interning
keys are not semantic equality unless canonical semantic uniqueness
proved. Use checked range composition and preserve actual static value
type distinct from checked initializer expression type. Type recipe
normalization/descriptor projection may cost more than O(1) view creation.

Static import/export:
- canonical type/value nodes and reference traversal for fixed values,
  backing and labels, exact static type references;
- keep entire reachable backing dependency closure, including hidden
  backing references, or compact into equivalent visible backing at
  export. No dangling reference after source removal.
- validate shape/order/duplicates and view ranges before publication;
  distinguish representation hash from canonical semantic fingerprint.
- migrate residual instructions/recipes, value cost accounting and
  iteration cursors. Reject unsupported compatibility with lost order.

Static evaluator consumes checked contribution and lookup plans, not
AST-specific guessing. Implement labeled/expanded literals, static
safe/raising Int/Symbol access, static Range slice and lane views;
canonical Option specialization from checker/recipe, including None.
Evaluate operands and computed label reservations in specified order;
propagate invalid, blocked, fuel/exhaustion, cancellation, actual
runtime error through appropriate static evaluation semantics.
No optimizer-folded runtime value masquerades as static evidence.
Charge actual traversal, copies, allocations and type operations;
O(1) static view should not charge logical slice length merely for
retaining backing. Preserve hidden backing storage accounting.

## Complete descriptor topology (correctness before lazy carriers)

Current descriptor planner rejects labeled/open Tuple; Pack carries
richer shape. Move that topology into canonical Tuple descriptor:
    TupleShapeDescriptor {
        elements: positional/labeled required fixed descriptors,
        positionalTail: Closed | Unconstrained | Typed(TypeDescriptor),
        labeledTail: Closed | Unconstrained | Typed(TypeDescriptor),
    }

Use exact names from spec 21 Universe API. Base, scoped and overlay
metadata round trip labels, order, required bottom entries and two
tail states; bottom tail canonical Closed; Typed(Any) distinct from
Unconstrained declaration state. Unit reflects as empty closed shape.
Unresolved symbolic TupleFromPacks cannot be misreported as homogeneous
open shape; explicit unsupported/qualified exact descriptor path
according to spec 21. Value reflection describes exact visible runtime
shape and not merely broader checked expression annotation. Reflected
sequence value type is Tuple of descriptor values, not the type the
descriptors describe. Complete this before removing old Pack descriptor
and migrating all reflection producer/consumer signatures.

## Lazy metadata carrier

Introduce only after dense descriptor/sequence semantics validated.
Representation authority needs:
    MetadataTupleSource { stable_pool_or_owned_snapshot, source_kind,
                          immutable_sequence_coordinate, element_kind,
                          reification_context, viewer_authority }
    MetadataTupleView { source, visible_start, visible_len }

Initial qualified domain positional descriptor sequences with committed
immutable source. Mixed lane support only where validated metadata
topology supplies it. Empty -> Unit. Retain pool/overlay ownership
and source version; transient DescriptorPlan or borrowed metadata
bundle cannot escape unless promoted to owned immutable snapshot.
Dynamic route reflection captures frozen acquisition world_version
and payload, not live requery. Validate source, topology and required
integrity at acquisition; if lazy change alters observable failure
timing, prevalidate equivalent obligations or retain dense fallback.
Do not promise zero acquisition work for sources needing validation.
Use stable handles across reentrant reification; root source and
memoized Values. Optional memoization (none/default, small or shared
only measured). Repeated reification semantically exact. Range/lanes
create O(1) view when qualified; equality/hash may visit all visible
entries; no hidden metadata observation. Ordinary Tuple operations
use same safe/raise/Option result contracts; metadata payload type
does not imply index exists on open sequence.

## Fusion

Use exact producer identity + checked consumer authority, no selector
spelling. Candidate producer must preserve snapshot, viewer,
acquisition validation and required effects; intermediate Tuple not
observably captured. Size -> count; lane size -> lane count;
index/at -> normalize/check (unless presence proved) then reify selected
entry; at constructs compatible specialized Option; slice-index
composes visible range and lookup only after canonical range validation.
Unused result may eliminate carrier/element work only if mandatory
producer effects/validation preserved. Iteration/expansion can stream
selected values with builder effects and duplicate checking. Equality/
hash preserve semantic comparison order where observable. Unsupported
source/reentry/escape -> dense or stable carrier fallback.
Do not make fusion mandatory to establish static result typing.

## Acceptance

tuple-static-evaluation, tuple-type-reflection, tuple-reflection-sequences,
tuple-unit-and-bottom, tuple-value-identity, tuple-slicing. Source
fixtures establish semantic results, not carrier representation or
optimization. Add direct tests: static backing import/relocation and
hidden-child dependency closure, exact type and semantic hash parity,
labeled/static expansion, static error/effect/budget, descriptor
base/scoped/overlay round trip, malformed metadata at acquisition,
source-free artifacts, frozen dynamic reflection snapshot, GC lifetime.
Counters: qualified metadata size zero element reifications; one
selected read reifies one element; slice/view zero selected payload
copies; eligible fusion avoids carrier allocation; no hidden data read
or failure timing change. Validate fallback and optimization toggles.

## Implementation-level static and reflection contracts

### Static backing reuse

Current static_value/store.rs:170:
StaticPackBacking { positionals: Box<[StaticValueRef]>,
labels: Box<[StaticSymbolId]>, labeled_values: Box<[StaticValueRef]> };
StaticPackData (177) has backing and four u32 visible ranges. Existing
intern_tuple is flat, intern_pack_slice provides backing reuse.
Use this exact pattern for canonical Tuple static values, with
Unit canonicalization and checked ranges. No public Pack tag.

~~~rust
// Proposed static storage adaptation.
struct StaticTupleBacking {
    positionals: Box<[StaticValueRef]>,
    labels: Box<[StaticSymbolId]>,
    labeled_values: Box<[StaticValueRef]>,
}
struct StaticTupleData {
    backing: StaticTupleBackingId,
    positional_start: u32, positional_len: u32,
    labeled_start: u32, labeled_len: u32,
}
~~~

Validate labels.len == labeled_values.len, canonical uniqueness,
checked total count and ranges at backing publication. Backing
interning may use physical structure; semantic exactness/hash
walk visible children and canonical labels. Two different backing
IDs exposing equal visible values cannot be treated as semantically
unequal. If static-value canonical identity uses interned handles,
either canonicalize by visible content or ensure semantic equality/
hash consumers use the proper content authority. Preserve root/view
dependency closure for artifact export; if compacting export,
recompute canonical visible references without losing semantics.
Do not use hidden children for value equality, but they remain
ownership/relocation dependencies when backing retained.
Charge actual retained storage and semantic work (static evaluator
budget has charge_fuel/charge_semantic_bytes/residual nodes), not
just visible count or zero because operation is a view.

### Static execution consumes checked operations

Static evaluator machine.rs currently rejects labeled and expanded
Tuple literal entries. Introduce execution of checked ConstructionPlan
(02) and operation site products (04/05). Pseudocode:

~~~rust
for contribution in checked_plan.contributions_in_evaluation_order() {
    match contribution {
        FixedPos { value_site, .. } => {
            builder.push_pos(eval(value_site)?)?;
        }
        FixedLabel { symbol, value_site, .. } => {
            let pending = builder.reserve_label(symbol)?;
            let value = eval(value_site)?;
            builder.fill(pending, value)?;
        }
        ComputedLabel { key_site, value_site, .. } => {
            let label = require_symbol(eval(key_site)?)?;
            let pending = builder.reserve_label(label)?;
            builder.fill(pending, eval(value_site)?)?;
        }
        Expand { source_site, mode, admission, .. } => {
            let source = eval(source_site)?;
            builder.append_checked(source, mode, admission)?;
        }
    }
}
finish_canonical_tuple(builder)
~~~

This is evaluation order sketch, not runnable code against current
StaticValueStore. Runtime builder and static builder must agree on
duplicate reservation/failure timing; no value eval after a failed
reservation if runtime wouldn't. A checked static lookup consumes
receiver and key in source order, uses concrete visible bounds,
then returns payload, typed Option, or canonical raise. Safe
absence constructs specialized None based on checked recipe, never
generic missing value. Static Range uses same canonical coordinate
normalization as source/runtime (04/06), then constant-time backing
view. Do not infer checked expression result from actual static
value's narrower type. Residualization retains operation identity,
checked result authority and dependencies; a runtime residual
must not become normative static result just because optimized.

### Descriptor conversion and reflection sequence identity

Current descriptor materializer rejects labeled/open Tuple; migrate
the existing richer Pack descriptor plan. Implement canonical
TupleShapeDescriptor from base/scoped/overlay forms with one
ordered fixed-element sequence and independent tails. Unit must
reflect as empty closed Tuple shape per spec 21. Required Never
entry remains reflected with Never payload, no false empty shape.
Typed Never tail closes; declared Typed(Any)/Unconstrained differ.
Map on unconstrained is typed transform of Any, not absent tail.
Do not erase unknown symbolic TupleFromPacks into an invented
finite descriptor; exact unresolved support or explicit unsupported
result per spec. Descriptor to runtime type conversion validates
proper child kind, canonical label identity and order, canonical
empty identity and tail normalization; round trip through overlay
and source-free artifact.

Reflection sequence (e.g. applied arguments) has an ordinary
Tuple type whose payloads are TypeDescriptor values. This is
not the descriptor of the reflected type itself. A homogeneous
open checked reflection sequence may have closed actual runtime
shape; preserve checked bound, runtime exact value type and
metadata snapshot separately. Existing fixture now includes
required Never and Map/unconstrained descriptor checks.

### Metadata source schema and reifier interface

Proposed source handle, not raw borrowed DescriptorPlan:
~~~rust
enum MetadataSequenceSource {
    CommittedPool {
        pool: MetadataPoolId,
        sequence: StableMetadataSequenceId,
    },
    CommittedOverlay {
        snapshot: OwnedOverlaySnapshotId,
        sequence: StableMetadataSequenceId,
    },
    OwnedPlan {
        plan: ImmutableOwnedPlanId,
    },
    FrozenRoute {
        snapshot: RouteSnapshotId,
        world_version: u64,
    },
}
struct MetadataTupleView {
    source: MetadataSequenceSource,
    start: u32,
    len: u32,
    kind: MetadataElementKind,
    context: ReificationContextId,
}
~~~
Names illustrative; use existing stable pool/overlay and route
reflection ownership where valid. Do not introduce an ID merely
because it can point at transient storage. Source handle must pin
backing and viewer/reification context for whole carrier lifetime.
Validate acquisition authority and sequence bounds with checked
arithmetic; if eager acquisition can observably fail from nested
metadata, either establish equivalent validation eagerly or dense
fallback. Do not promise O(1) acquisition for every source; count
acquisition validation separately from deferred element reification.
Only validated source may advertise stable carrier. Element read
copies stable coordinate/source handle, releases borrows, keeps
GC roots, reifies via existing descriptor constructor. Reification
memo is optional; semantic repeated reads equivalent. Hidden
metadata not observed by slicing, equality or runtime type.

### Fusion legality and execution plan

Compiler fusion uses producer identity and checked consumer product.
Keep an effect/ownership certificate for acquisition, not a pattern
matching only argument getter spelling. Suggested IR:
~~~rust
enum ReflectedTupleConsumer {
    Count,
    LaneCount(TupleLane),
    Index { key: CheckedKeyOperand, result: CheckedLookupResult },
    SliceIndex {
        range: CheckedRangeOperand,
        index: CheckedKeyOperand,
        result: CheckedLookupResult,
    },
}
~~~
Lower to metadata operation only when producer snapshot is stable,
consumer authority and result recipe validated, intermediate doesn't
escape, original required effects/errors preserved. Count reifies
zero elements; selected read checks visible bounds unless proven,
reifies one, constructs Option via shared helper. SliceIndex
normalizes range using actual visible length before index, never
index ultimate root directly; nested ranges compose checked.
A discarded producer may still need acquisition validation or
side effects. Unsupported path uses stable carrier or dense
fallback and identical semantic result. No raw metadata pointer
on operand stack across reentrant operation.

Test source-free descriptor round trip, frozen route world edit,
viewer visibility, invalid pool/sequence or stale overlay, malformed
nested metadata timing, GC with rooted metadata view, reified Some
and None from open reflection sequence, optimized vs baseline
effects. Add exact runtime descriptor tests for TypeId identity
and hash not string formatting. Optimization fixture verifies
count/last counters under qualified immutable backing, not all
reflection sources unconditionally.

### Typed static identity and residual sequencing

Separate ordinary equality/hash, exact typed identity, interning keys and query reuse fingerprints (19). Preserve visible typed child identity and never infer deep immutability from a Tuple carrier. A lane-separated residual is only valid after unresolved ordering-sensitive work is discharged; otherwise retain source-ordered checked plan and completed-prefix/dependency authority (20). Reflection qualification must report acquisition validation, planning, allocation and reification separately (22).
