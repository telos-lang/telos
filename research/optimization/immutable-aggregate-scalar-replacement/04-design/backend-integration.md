# Backend integration — provisional

Status: SOURCE-GROUNDED DESIGN. First implementation remains bytecode/local-slot based.

## Current seams to retain

FunctionState already owns:
- locals / num_locals / max_slots;
- ActiveVirtualProduct map;
- ProductFunctionPlan;
- upvalue descriptors;
- chunk/executable semantic pools.

Keep IASR integrated with these owners rather than adding a parallel backend.

## Private virtual storage

Add a helper analogous to pattern staging:

    reserve_private_virtual_storage(shape) -> VirtualStorage

All slots use fresh compiler-only symbols.

After initializer/join success:

    publish_virtual_binding(storage, source_symbol, BindingId, shape)

renames/promotes the head compiler local and installs the active binding. No runtime move is required.

## Active lookup

Longer term, stop making head_slot the semantic primary key.

Use:
- BindingId -> VirtualProductValueId;
- VirtualProductValueId -> shape/version/storage/cache;
- storage -> physical ValueLocal range.

Keep a head-slot lookup cache if convenient for the current expression emitter.

## Bytecode emission

Current Value-local leaf operations can remain:
- ReserveScratchLocal;
- SetLocal;
- GetLocal;
- ReleaseScratchLocal.

Materialization retains canonical opcodes:
- ConstructData / LoadDataSingleton;
- BuildStaticTuple;
- BuildStaticRecord.

Never hand-build heap objects in codegen.

## Joins

Generalize the existing scalar match-result pattern to an L-slot destination.

Predecessor transfer recipes emit direct leaf stores after fallible producer work completes.

## Mutable commit

Reserve staging slots above the persistent destination. Evaluate RHS into staging. Commit with direct GetLocal/SetLocal/Pop sequences. Then release staging top-down.

Version/cache bookkeeping is compile-time only unless a runtime materialization cache is explicitly introduced.

## Synthetic deopt capture

Nested fallback FunctionState can carry:

    CapturedVirtualProduct { shape, leaf_upvalues, mutable }

Each leaf uses an ordinary UpvalueDescriptor.

Projection emits GetUpvalue. Mutable commit emits staged SetUpvalue. Whole use loads all required upvalues then invokes canonical materialization.

## Represented Data gate

ProductPlanner/codegen must receive a cross-module-safe represented-component constraint derived from SemanticSnapshot authority.

Do not use caller-local attribute plans as the only gate.

## Anonymous products

BuildStaticTuple/Record remain canonical rematerialization operations.

Current static anonymous construction baseline has avoidable overhead (temporary vectors and repeated registry lookup). Keep that separate from IASR so performance attribution can compare alternatives.

## Frame accounting

Every persistent/staging leaf must update max_slots through ordinary local reservation.

Do not reserve hidden physical storage without max_slots/artifact-validator visibility.

## Scratch ordering invariant

ReleaseScratchLocal shifts higher numeric slots. Persistent virtual regions must remain below temporary regions that are released while the product is live.

Use reverse-order release.

## Bytecode/artifact compatibility

The first Value-leaf implementation needs no new opcode or artifact ABI solely for scalar replacement.

Compiler-only plans do not need serialization unless source-free executable construction later requires recompiling them.

An unboxed call ABI or native typed leaf lane may require ABI/opcode/artifact changes and remains separately gated.

## Anonymous structural access extension

If future Tuple/Record direct projection is added, prefer semantic lowering that identifies the exact structural operation and logical index/key.

Do not pattern-match ordinary Invoke selector spelling in the backend.