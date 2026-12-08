# IASR-E009 — represented component effect preservation

## Question

Does current LANG005 product virtualization preserve observable StorageRepresentation.initialize/read execution for represented Data components?

## Source-derived prediction

No.

For a local binding initialized by Wrapped(41) and used only as wrapped.value:

1. ProductPlanner sees a resolved positive-arity Data construction.
2. No representation-aware gate exists in product_opt.
3. The single scalar projection makes the binding profitable and eligible for virtualization.
4. compile_virtual_constructor_into_slots evaluates 41 and writes the logical Value directly into a local leaf slot. It emits no ConstructData.
5. emit_virtual_projection returns GetLocal for the leaf. It emits no represented component read.

Canonical execution instead routes Wrapped construction through represented Data build, invoking StorageRepresentation.initialize, and canonical component projection invokes StorageRepresentation.read.

Expected canonical observable state after Probe.project():

    projected = 41
    Stats.initCalls = 1
    Stats.readCalls = 1

Source-predicted optimized state if LANG005 virtualizes the binding:

    projected = 41
    Stats.initCalls = 0
    Stats.readCalls = 0

The semantic result value agrees while observable effects differ.

## Second discriminator

Probe.sink combines an early projection with one later whole-value boundary. Current allocation sinking would keep logical leaves initially and invoke canonical ConstructData only at the later whole read. That delays initialize from source construction time to the later boundary and omits the earlier read adapter. Even if the whole boundary executes, effect timing/counts differ.

## Status

SOURCE-CONFIRMED lowering hazard; runtime differential NOT RUN.

Do not execute through a binary that can refresh shared Universe authority. A safe future run should unset TELOS_UNIVERSE_ARTIFACT (source-built in-process Universe) or use a provenance-compatible immutable artifact with strict mode.
