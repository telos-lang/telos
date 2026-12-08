# Memory-management invariants — provisional

Status: SOURCE-GROUNDED for current Value leaves; requirements only for future native lanes.

## Current Value-leaf root model

ReserveScratchLocal inserts an ordinary Value into the VM stack. SetLocal replaces that Value.

VM root collection traces the active stack, so reference-bearing virtual leaves are ordinary roots without a special IASR GC map.

## Scratch release

ReleaseScratchLocal:
- closes an open upvalue for the departing slot using the current Value;
- removes the stack element;
- decrements higher open-upvalue slot indices.

This is compatible with compiler-private virtual leaves when release order respects slot stability.

## Function return

Return closes open upvalues before truncating the frame window. Escaping synthetic leaf captures therefore preserve final leaf Values.

## Suspended fibers

Fiber objects trace their parked stack and relevant control/upvalue state. A virtual product represented by Values in that stack remains rooted while suspended.

## Represented construction control state

Represented Data initialization stores pending logical/physical values in traced control records. IASR must not replace this path with untraced raw state.

## Materialization temporaries

Recursive materialization can create child objects before the outer product exists.

Every child Value must remain on a traced stack/temp-root path across later allocations or guest calls. Reuse canonical build opcodes/VM helpers where possible because they already establish the required lifetime.

## Join/mutable staging

Staging leaves are ordinary Value scratch locals and therefore roots.

If an exception exits before commit, ordinary frame unwinding reclaims them. Persistent destination leaves retain the prior value.

## Synthetic leaf upvalues

One ordinary Upvalue cell per captured leaf inherits existing open/closed tracing.

Sibling closures that capture the same absolute leaf slot share the same cell.

When ReleaseScratchLocal or frame return closes a cell, the Value copied into the Upvalue object becomes the heap root.

## Materialization cache

A future cached canonical object must itself live in a traced Value location or heap object.

Compiler metadata may refer to a cache slot index but must never retain an untraced ObjRef.

## Native/typed leaf lanes

T0148 cannot simply replace ValueLocal with raw u64 storage in the existing stack.

A native-lane design must define:
- where raw lanes live;
- which lanes may contain GC references;
- safepoint root maps or equivalent typed frame descriptors;
- open/closed capture representation;
- fiber suspension/serialization behavior;
- exception/unwind cleanup;
- artifact validation for lane bounds/types.

Primitive Float/Bool/Symbol lanes are non-roots, but a generic/product lane can only be considered non-root after exact physical proof.

## Moving-GC future

Current ObjRef handling is already centralized through Value/root tracing. Any future moving collector increases the importance of precise root maps for raw/native lanes.

Do not store raw ObjRef payloads in untracked compiler-native storage.

## Allocation accounting

Guest heap object counts do not equal host allocations.

Record/Data object boxes, ProductWords::Heap, anonymous-build temporary vectors, environment clones and registry growth are outside current guest-allocation attribution. Performance work must keep these categories explicit.