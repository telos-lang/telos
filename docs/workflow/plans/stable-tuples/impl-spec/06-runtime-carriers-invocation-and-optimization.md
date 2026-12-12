# Runtime carrier architecture, argument transport and realization

**Implements:** specs 12, 14–18, 24, 30, 33, 35–39, 42; consumes G1–G5 proofs.
**Gates:** G6 correctness baseline, G7 physical carrier qualification,
G8 optimization/performance (ST-06/07/09).
**Anchors:** heap/{tuple,pack}.rs, product/{mod,shape,view,layout}.rs,
primitive/tuple.rs and index.rs, method/mod.rs RestLayout, vm/dispatch.rs,
GC/exactness/hash/typing paths, compiler/lib/product_opt.rs,
telos-common/src/runtime_intrinsic.rs and vm/runtime_intrinsic.rs.

## Physical identities and observation interface

Keep Unit immediate; compact existing materialized Tuple root descriptor
and ProductStorage. Do not add slice offsets, per-value label map or
metadata context to every dense root. Distinct physical carrier payload
for immutable view and later metadata-backed source; language class
identity, equality, hash, exactness and runtime type semantics remain
Tuple. Do not treat frame-local virtual tuples as arbitrary heap object.

Observation boundary must provide visible counts, label at coordinate,
lane read, normalized total read, exact Symbol find, iteration and slice
construction. Conceptual split:
    BorrowedTupleView: Unit / dense / root view (pure borrow, no reentry)
    StableTupleSource: rooted durable handles; may reify with &mut VM
    VirtualTuplePlan: compiler/frame authority, not first-class carrier

Common operation contracts shared; don't force metadata allocation or
VM mutable context into dense hot path. For reentrant reads capture
authenticated source/coordinate, release immutable heap borrows, keep
GC roots, then reify; no pointer into transient plan or movable stack.
A missing internal physical child after validated bounds is an invariant
failure, not an ordinary user-visible lookup miss.

## Views and coordinate arithmetic

Adapt finish_pack_slice mechanics, not Pack public identity.
Immutable root view owns root reference and two lane ranges
(pos_start,pos_len,lab_start,lab_len), always relative to ultimate
root. Validate offset+len and total counts with checked arithmetic.
For normalized total j: j<P -> P(j), else L(j-P). Physical labeled
read uses root positional count + root label index. No copy/search
for fixed slot. For slice [a,b) validated on visible N, positional
intersection with [0,P), labeled intersection with [P,N) shifted
by -P, then compose into root ranges. Empty returns Unit; whole may
reuse source; nested slice no chain, O(1). Range normalization separate
from view creation. Lane projections O(1).
Dynamic Symbol lookup only visible labels; may share shape-level
index and verify hit inside visible interval; linear scan baseline
allowed where spec permits, no per-value index by default.
GC traces ultimate root; hidden entries not part of logical equality,
hash, reflection, runtime type or membership. Root detachment is
separate optional retention optimization, never ordinary slice work.
Exact runtime type recipe describes visible shape, not root; may
reconstruct lazily, avoid O(n) work on ordinary slice creation.

## Invocation baseline and virtual capture

Existing RestLayout::accepts requires fixed labels exact for
positional-only rest, ordered prefix for labeled/split/complete.
Preserve admission separately from value construction; capture residual
suffixes in canonical lane order. For G6 materialize Tuple/Unit
instead of Pack; fixed calls still pass InvocationLayout/ArgumentView,
no argument tuple solely for transport. Dynamic argument builder
private, rooted, mutable, reserve/fill/expand and duplicate semantics
from checked construction plan (02); no publication of partial builder.
Separate finalization to Tuple from forwarding argument transport.
Keep setter value lane and named receiver semantics.

Then optimize virtual rest: frame/stack identity + range metadata,
not raw borrowed Vec pointer. Guard lifetime, stack growth, reentry,
yield/fiber suspension, closure capture, unknown ABI and escape.
Materialize/promote before value can outlive owner; stable view possible
if backing already durable with contiguous lane ranges. Compiler
virtual values and invocation windows may forward without allocation
if callee admission and ownership proven. Memoize realization when
needed to preserve repeated use semantics, never leak virtual token
to public heap. Failure to prove escape/lifetime -> ordinary dense
correctness path, not new language restrictions.

## Executable fast paths

Reuse VirtualProductKind::Tuple and scalar replacement infrastructure. First discharge 36/38 baseline audit (child-local offsets, complete mixed paths, Disabled ephemeral gating, represented effects). Preserve contribution mapping and barriers (27/37); use validated consuming transfer (39).
Structural slot read can select stored component directly only when
active virtual product, shape, physical lane mapping and liveness
are authenticated. Exact static payload type does not prove storage
unboxing. Guaranteed presence may eliminate public lookup miss but
physical checks remain where necessary. Explicit safe result retains
Option recipe; generic/range/runtime cases share kernels.
Runtime intrinsic registry currently TupleSize/TupleValue; add only
exact canonical operation and typed arm authority, result recipe support,
representation guard and fallback. Implement the required immediate-Int fast shape and minimum catalog of 12; guarded BigInt/metadata fallback. Individual selection is conditional, but 42 P05/P07 require positive catalog witnesses. No raw operation replacement if reentrant effects or error timing unqualified. Public signatures and diagnostics independent of flags.

## Acceptance and performance evidence

tuple-value-identity, tuple-slicing, tuple-rest-capture, tuple-runtime-errors,
tuple-evaluation-order, tuple-subtyping, tuple-unit-and-bottom,
tuple-escape-and-forwarding. Use optimization/tuple-fusion.telos and its
README as the physical input protocol; scalar, guaranteed, nestedSize,
RestConsumer.count, descriptorCount and descriptorLast have separate
counter/checked-product requirements. Add VM tests for root/view/Unit, nested cross-lane slices, hidden labels,
GC stress, shape/recipe identity, malformed offsets, reentrant operations,
virtual escape/return/capture, stack movement and fiber transitions,
forwarding/assignment lane. Equality/hash/exactness and visible runtime
type agree across carriers. Reused roots/views and metadata carriers
must not be observable as new classes or types.

Spec 42 owns mandatory P01–P13; the following event attribution guidance is not a substitute acceptance checklist.

Performance counters and structural inspection:
- ordinary fixed calls allocate zero argument products;
- compact dense root footprint/regression measured separately;
- view and lane projection O(1) in selected length, nested slice O(1)
  in nesting depth, no payload copying;
- fixed slot no selector/label search, scalar path no root allocation
  where proof allows, explicit lookup no avoidable wrapper dispatch;
- eligible virtual rest no materialization until escape; count reasons;
- recipe/type interning cost accounted separately from view allocation;
- compare baseline and optimized release binaries with exact provenance,
  repeated samples, allocation and operation counts, not only timing.

## Concrete runtime layout and observation contracts

### Physical carrier representation

Current TupleView in product/view.rs holds object, shared shape and
layout references; load(index) calls ProductStorage::load_component
with index as u32 and .ok(), while values/positionals/labeled_values
filter_map failed loads. This may silently shorten a malformed
product. Such an interface is insufficient for checked projection,
membership or exact shape reflection. Introduce a checked primitive
that separates user absence from internal storage failure.

~~~rust
// Proposed core product interfaces. Existing Value/ObjRef and
// storage/layout errors are reused by actual implementation.
#[derive(Clone, Copy)]
struct TupleRanges {
    pos_start: u32, pos_len: u32,
    lab_start: u32, lab_len: u32,
}
struct TupleSliceObject {
    root: ObjRef,
    ranges: TupleRanges,
}
// Keep dense TupleObject unchanged where possible.
// Slice object shares language Tuple class, not a second proper type.

enum TupleReadError {
    NotTuple,
    CoordinateOutsideVisibleRange,
    InvalidBacking,
    StorageFailure,
}
fn read_visible_slot(
    view: &BorrowedTupleView<'_>, slot: TupleSlotCoordinate
) -> Result<Value, TupleReadError> {
    // 1. validate lane coordinate against visible length
    // 2. map to checked ultimate-root dense coordinate
    // 3. load storage using registered layout
    // Do not .ok() or filter_map failed physical loads.
    view.load_slot_checked(slot)
}
~~~

Names are proposed; BorrowedTupleView is not yet in source. The
reference code implements checked coordinate geometry, not VM
borrowing or storage. Distinguish an ordinary lookup miss (key
outside visible length or Symbol absent) from storage/authority
failure after normalized key success. Safe at/get returns None only
for ordinary absence. Membership snapshot must have exactly visible
counts; if invalid physical storage, propagate unavailable/internal
error under membership contract, never silently accept shortened
shape. Checked native key APIs require Int even though current
normalize_element_index accepts integral Float.

### Range normalization and root composition

Current finish_pack_slice validates relative intervals, then adds
base_start + offset unchecked and returns EmptyPack for empty
before validating source. Implement canonical Tuple path using
checked source and bounds before publication, normalize root
reference (no view chains), empty Unit after validation.

~~~rust
// Reference geometry, adapted to VM checked shape counts.
let p = visible_pos_len;
let n = p.checked_add(visible_lab_len).ok_or(CapacityError)?;
if a > b || b > n { return Err(InvalidRange); }
let pa = a.min(p);
let pb = b.min(p);
let la = a.saturating_sub(p);
let lb = b.saturating_sub(p);
let new = TupleRanges {
    pos_start: old.pos_start.checked_add(pa).ok_or(CapacityError)?,
    pos_len: pb - pa,
    lab_start: old.lab_start.checked_add(la).ok_or(CapacityError)?,
    lab_len: lb - la,
};
// Validate end <= ultimate root lane length (checked addition).
// Empty -> Unit; whole -> reuse original; otherwise allocate
// compact view object tracing root.
~~~

Run actual range semantic normalization first; descending a>b
becomes empty according to spec 13, not error from geometry.
Geometry only consumes valid half-open intervals. Runtime
normalize_int_key: losslessly classify Int immediate or heap BigInt,
compare sign/distance to visible length, convert only after bounds
proof. Current normalize_element_index treats every LargeInt
as OutOfRange; qualify whether large representation can hold a
small normalized integer. Do not assume representation tag equals
mathematical range without invariant. Typed public Int key rejects
Float, regardless of older generic Number sequence helper.
labelAt uses nonnegative labeled coordinate and no end-relative
rule. Range Number conversion follows rawSliceBounds exactly;
share canonical conversion path with static evaluator and native
slice, including far-negative inclusive upper and invalid Float.

### Allocation and shape registration

finish_tuple in product/mod.rs casts positionals.len() and labels.len()
to u32; TupleProductShape::total_len adds unchecked, new uses quadratic
label uniqueness assertion. Replace unsafe narrowing before allocation:
~~~rust
let pos_count = u32::try_from(positionals.len()).map_err(capacity_error)?;
let lab_count = u32::try_from(labeled.len()).map_err(capacity_error)?;
let total = pos_count.checked_add(lab_count).ok_or(capacity_error())?;
~~~
Adapt actual ProductBuildError/PhResult conventions (capacity_error
illustrative); check storage word/byte layout and allocation failure
also. Validate duplicates once at untrusted builder/finalizer boundary.
If a private validated shape token skips redundant shape assertions,
prove all other registry entry points validate too. Use shape-level
hash/index only when measured; avoid per-value hash maps and root
range fields. Runtime view descriptor must preserve exact visible
type identity without eager O(selected length) type reconstruction.
If exact runtime type requested, compute or cache canonical visible
recipe then; no hidden backing type reported.

### GC, reentry and escape protocol

Durable root/view: GC traces ultimate root; read through shared
layout while immutable heap borrow live. Reentrant metadata or type
membership path captures owned/rooted handle and coordinate, releases
borrow, then calls VM. Root receiver and selected Value across any
allocation/reification. Do not store borrowed slice or raw pointer to
heap storage in a long-lived plan. For private builder preserve pending
key reservation as rooted state; on failure abandon safely.
Static shape/reference handles not GC pointers unless explicitly
registered; runtime metadata source pins pool/snapshot.

Virtual rest capture candidate:
~~~rust
struct VirtualRestWindow {
    frame: FrameIdentity,       // stable invocation activation identity
    epoch: StackLayoutEpoch,   // if stack relocation invalidates indexes
    positional: ArgumentWindowRange,
    labeled: ArgumentWindowRange,
    layout: InvocationLayoutId,
    checked_form: TypeId,
}
~~~
Use actual frame/index/GC model, not necessarily new structs.
Current RestLayout::accepts proves ordered admitted prefix; capture
residual suffix after reshape_rest_method_arguments (515), using
relative rest coordinates. If argument storage has stable owned
backing use actual stable view; otherwise frame token remains
compiler/VM-private and cannot outlive frame. Yield/reentry/stack
growth need relocation-safe handles or promote. Unknown native ABI,
heap storage, capture, return, suspension, escaping closure or
reflection may require realization; direct consumption/forwarding
may avoid it only with verified lifetime, argument admission and
effect order. Ensure materialization memo does not retain stale
frame or accidentally expose private identity. Dense baseline
capture_rest_pack_owned et al. migrate to finish_tuple/Unit first;
ordinary fixed call path unchanged.

### Fast path counters and benchmark protocol

Before optimizing, capture baseline on same feature-off/optimization
settings and same Universe authority. Propose counters for dense root
allocations, view allocations, copied selected values, avoided
structural dispatch, shape label comparisons, rest materializations
by reason, metadata carrier allocations, element reifications,
fused consumers, recipe instantiations and cache hits. Counters
increment at actual event boundaries, not inferred from source shape.
No default always-on counters in hot paths if observability feature
already supplies conditional recording. Verify counters zero in
negative paths and compare normal execution with/without observation.

Source optimization/tuple-fusion.telos:
scalar no carrier allocation, guaranteed variable index no public
bounds-failure path (not a fixed slot), nestedSize no unnecessary
materialization, RestConsumer.count no residual carrier when proven,
descriptorCount zero element reifications, descriptorLast one
selected element. Separate semantic suite from uninstrumented
physical inspection; observation driver may force materialization.
Use exact compiler/Universe/binary provenance, repeat representative
small and large shape cases, allocation and throughput gates; don't
claim wall-clock speedup from reference tests.

### Virtual backing stability gate

Frame identity/generation and rooting do not establish immutable contents. Protect captured backing slots from overwrite/reuse/rebinding, or preserve/promote affected values before destructive operations. Test overlapping forwarding while the original rest capture has a subsequent use; also verify nested calls, unwind and suspension where applicable. Use shallow value-slot stability, not deep immutability. Record actual heap enum/arena slot size and alignment, not only carrier struct size.
