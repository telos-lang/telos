# Compiler cost model — provisional

Status: SOURCE-GROUNDED / PRE-M3. This document bounds compile-time and frame costs; it does not claim a measured optimal threshold.

## Current physical facts

- VM Value is exactly 16 bytes.
- Current virtual product leaves are ordinary Value frame locals.
- MAX_VIRTUAL_PRODUCT_LEAVES is 8, so one fully flattened live product can occupy up to 128 bytes of Value stack storage before staging, aliases, joins, or captures.
- FunctionState.max_slots records peak local-slot demand. Persistent virtual leaves increase that peak even when a canonical materialized aggregate would occupy one Value slot.
- ProductStorage uses at most two 64-bit words inline; more than two words allocate ProductWords::Heap(Box<[u64]>).
- Static Tuple/Record lowering can use Float64, Bool, and Symbol as one-word physical slots. Int remains Value because arbitrary-precision Int cannot be proven Int64 from type alone.
- TupleObject is stored directly in Object::Tuple. RecordObject and DataObject are boxed to keep arena Object size stable.

These facts make leaf count only a rough proxy for cost.

## Frame-resident cost

For a virtual product with L Value leaves:

    virtual_frame_bytes = 16 * L

Relative to one canonical Value local:

    incremental_live_frame_bytes = 16 * (L - 1)

This is a peak/live-frame cost, not a per-iteration allocation cost.

For mutable rebinding with full staging:

    peak_leaf_slots ~= persistent L + staging L

before unrelated expression temporaries. At the current leaf budget, one mutable 8-leaf product can therefore need 16 Value slots = 256 bytes of product-specific stack window during commit preparation.

Joins may similarly require a persistent destination plus predecessor-local staging.

## Canonical materialization cost classes

### Tuple

Positive-arity Tuple:
- one guest heap-arena Object insertion;
- TupleObject lives directly in the Object enum;
- ProductStorage is inline when physical word_len <= 2;
- ProductWords heap allocation when word_len > 2.

Thus a compact one/two-word Tuple can have no secondary host box beyond the arena's own storage.

### Record

Positive-arity Record:
- one guest heap-arena Object insertion;
- one Box<RecordObject>;
- ProductWords heap allocation when word_len > 2.

### Data

Positive-arity ordinary Data:
- one guest heap-arena Object insertion;
- one Box<DataObject>;
- ProductWords heap allocation when word_len > 2.

Represented Data additionally executes representation adapters and is excluded from ordinary IASR until effect preservation is established.

## Physical words versus virtual leaves

A virtual leaf always costs one 16-byte Value slot today.

A canonical static product component can cost:
- Float64: 8 bytes;
- Bool: 8 bytes;
- Symbol: 8 bytes;
- Value/Int/other: 16 bytes.

Therefore a product consisting entirely of native one-word components can occupy half as many payload bytes in ProductStorage as its fully virtual Value-leaf representation.

This does not make scalar replacement unprofitable by itself: allocation, object traversal, descriptor operations and repeated construction may dominate. It means a leaf-count-only rule cannot be the final cost model.

## Compile-time model

Let:
- V = candidate product sites;
- E = alias/assignment/join edges;
- L = admitted leaf count;
- P = predecessor count at joins.

A bounded local analysis should target approximately:

    O(V*L + E*L + sum(P*L))

with no whole-function dense lattice.

VirtualShapePlan should be interned/shared where practical instead of cloned per alias or predecessor.

## Code-size model

Potential emitted work:
- direct virtual constructor: roughly one SetLocal/Pop pair per leaf plus leaf expression code;
- mutable full staging: one staging reservation plus one commit GetLocal/SetLocal/Pop sequence per leaf;
- materialization: one GetLocal or recursive child materialization per component plus one canonical build opcode;
- join: predecessor transfer code proportional to demanded leaves.

The planner should record emitted leaf-move count and estimated peak temporary leaves so M3 can correlate code growth/frame pressure with allocation reduction.

## Threshold policy

Keep 8 as a compatibility/safety ceiling until measurement, but stop treating it as the profitability decision itself.

A future decision should use at least:
- dynamic construction frequency;
- physical canonical word_len;
- secondary host allocation count;
- guest arena allocation count;
- virtual leaf live range;
- peak extra Value slots;
- staging/copy count;
- expected materialization count;
- loop multiplier.

The threshold may remain 8, become kind/layout-specific, or disappear behind a score. M3 decides.

## Depth policy

The current depth > 4 cutoff is not a root rejection. build_virtual_shape returning None for a deep child causes the parent to retain that child as one scalar Value leaf.

That is useful partial flattening and should be made explicit as a typed outcome:

    Flattened(shape)
    OpaqueScalar(reason = DepthBudget)

Do not report it as an unsupported whole candidate.

## Required telemetry

Compiler:
- candidate leaf_count;
- flattened depth;
- opaque nested product count/reason;
- canonical physical word_len where known;
- estimated peak added slots;
- staging slots;
- emitted leaf moves;
- join predecessor count.

Runtime:
- product construction executions by kind/site;
- guest allocation by Tuple/Record/Data;
- secondary object/storage boxes and requested storage words/bytes;
- rematerialization executions.

Only after these exist should MAX_VIRTUAL_PRODUCT_LEAVES be tuned.