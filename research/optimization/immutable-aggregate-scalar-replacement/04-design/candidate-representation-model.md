# Candidate representation model — provisional, pre-M3 qualification

Status: HYPOTHESIS / DERIVED. This is not a ratified implementation contract. It reconciles live LANG005 with planned T0024/T0025/T0145/T0147 and the external synthesis. M3 attribution must determine how much of it is worth implementing.

## Problem in the current model

ActiveVirtualProduct currently combines:
- optional source BindingId;
- physical head_slot;
- leaf_count;
- VirtualShapePlan;
- materialization_spec.

FunctionState indexes active products by head slot. This is sufficient for one immutable construction owned by one local binding, but it conflates three distinct things:

1. semantic product value;
2. source binding that names the value;
3. physical slots currently carrying its leaves.

Aliases, rebinding, joins and cached materialization require those to diverge.

## Proposed conceptual separation

Names below are illustrative.

### Shape

VirtualShapePlan or its corrected successor remains the canonical logical decomposition recipe. It must use one consistent subshape-relative coordinate convention and refer to semantic constructor/product identity, not infer it from physical layout.

### Physical leaf storage

    VirtualProductStorageId -> VirtualProductStorage

A storage object owns or references leaf destinations. First implementation may keep the current contiguous Value-local range:

    head_slot
    leaf_count

Later storage may use independent existing locals/operands or typed lanes. Semantic value identity must not depend on contiguity.

### Semantic virtual value

    VirtualProductValueId -> VirtualProductValue {
        shape
        version
        storage
        materialization_state
    }

A value denotes one immutable semantic product. Immutable aliases point to the same value ID. A mutable lexical binding does not mutate this object; reassignment changes which value ID the binding denotes.

### Binding view

    BindingId -> VirtualProductValueId

This is the canonical compiler lookup for source bindings. Physical local slots remain lowering details. A nested immutable alias may additionally carry a subshape path/offset into the same value/storage.

### Value version

A version distinguishes two semantic values that happen to reuse the same physical destination storage over time. Cached materialization is valid only for the version that created it.

For:

    let mut x = Money(1)
    let old = x
    x = Money(2)

old and x must not become two aliases of one mutable storage state. Either old retains independent virtual leaves, receives canonical materialization, or otherwise receives a snapshot-safe representation before x's storage is overwritten.

## Materialization state

Keep leaf availability independent of physical cache existence.

Conceptual state:

    None
    Available(cache_slot)
    PathLocal
    InvalidForCurrentVersion

Do not model materialization as a one-way transition that destroys leaves. Data/Tuple/Record immutability allows leaves to remain authoritative after a canonical object is built.

Cache validity is keyed by VirtualProductValueId/version. Reusing the same storage for a later assigned value invalidates the earlier cache relationship; it does not mutate any old materialized object.

## Leaf locations

Near term:

    ValueLocal(slot)

Potential later locations, only when existing lowering can name them safely:

    ExistingOperand
    ExistingLocal
    Constant
    JoinDestination
    InlinedResult
    TypedScalarLocal

Do not allocate one new scratch slot merely because a logical leaf exists. The first production slice can retain contiguous Value locals while the model stops treating that layout as semantic identity.

## Semantic and physical keys

Never unify values because their leaf shapes or ProductLayout are equal.

Semantic key must retain/ref:
- exact nominal/recognized-product owner;
- exact applied type/reification authority;
- ordered/keyed topology;
- exact variant identity where relevant;
- canonical component identities.

Physical compatibility can be separately computed for slot/lane reuse.

## Complexity target

For function-local alias/value normalization, use compact IDs plus sparse maps keyed by canonical BindingId. Avoid cloning VirtualShapePlan per alias where shape interning or shared references are practical. Alias normalization should be near-linear in alias edges with path compression or one root-resolution pass.

No global points-to graph is justified by current evidence.
