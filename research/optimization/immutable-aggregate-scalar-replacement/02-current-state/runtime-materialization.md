# Runtime materialization and represented storage — M2 checkpoint

## Canonical Data construction

LoadDataSingleton resolves the exact descriptor and returns an immediate data singleton. ConstructData resolves the same descriptor, then branches on descriptor.represented_slots.

Without represented slots, argument mapping is validated and ProductStorage::from_values creates backing storage; a positive-arity DataObject is then heap-allocated.

With represented slots, start_represented_data_build creates a ControlPhase::RepresentedDataBuild record. Each represented logical component is passed through StorageRepresentation.initialize using ordinary method activation. Returned values are checked against the exact physical type. After the queue completes, construct_data_value_from_physical_slots builds ProductStorage and allocates the Data object.

Raise, non-local return and operator-decline transfers propagate through the control machine rather than fabricating a partial Data value.

## Projection

GetDataComponent delegates to read_data_component_or_represented. Ordinary slots yield a logical Value immediately. Represented slots start a represented read using a load-only StorageCell and RepresentationWitnessKind::Read. The cell is revoked after control returns or unwinds.

A representation-aware optimizer must therefore distinguish:
- a virtual logical component value;
- a physical represented slot;
- a canonical projection that may require Rep.read;
- a rematerialization boundary that may require Rep.initialize.

## Virtual rematerialization

emit_virtual_materialization loads logical leaves in canonical argument order and emits ConstructData. Nested virtual subproducts are recursively materialized first. It does not write ProductStorage directly. This is the correct architectural bridge for runtime descriptor, exact-type and represented-component authority.

There is no demonstrated persistent materialized-value cache in the current implementation.

## GC work still to audit

heap/trace.rs scans materialized Data/AdtCase ProductStorage according to layout.value_slot_offsets(). This proves object scanning, not full root safety for virtual leaves or represented build continuations.

Still trace:
- VM frame local/operand windows;
- ReserveScratchLocal and release behavior;
- suspended fibers and control-stack records;
- represented-build slot_values/pending values;
- open upvalues;
- native call temporary roots;
- exceptional cleanup and forced collection points.

No GC/root correctness claim beyond inspected object tracing and control-state ownership is made here.

## GC/root qualification

Current virtual leaves are not compiler-only side data. ReserveScratchLocal inserts a Value into the active VM stack at frame stack_offset + local slot; SetLocal writes the logical leaf into that stack location. VM::collect_roots iterates every Value in the active VM stack and roots any ObjRef it contains. Persistent and ephemeral virtual leaves are therefore traced while their slots remain live.

ReleaseScratchLocal closes an open upvalue at the released slot with the current Value, removes the stack slot and shifts all higher open-upvalue indices down. Compiler scope cleanup emits ReleaseScratchLocal for nested-scope scratch locals and removes ActiveVirtualProduct entries whose leaf ranges are no longer within num_locals. This establishes a concrete root/lifetime mechanism for the current Value-leaf representation.

Suspended fibers retain the same guarantees. Object::Fiber tracing scans every Value in fiber.stack, traces frames and open upvalues, and calls fiber.control_stack.trace_roots. RepresentedDataBuild control records explicitly trace behavior_class, all slot_values and all pending logical values; RepresentationRead/Write/Initialize similarly trace their live cell/receiver/value state. The active VM also roots its control_stack directly.

These source facts substantially close the initial question of whether current virtual Value leaves and represented-build continuations are visible to tracing GC. They do not prove a future typed/native leaf representation safe: any lane that no longer lives as a traceable Value must supply an equivalent precise GC map/root contract.
