# Verification skeleton

Every ticket carries four evidence classes.

## Semantic differential
Cover exact type/reflection, equality/hash/sameness where applicable, generic/conformance evidence, patterns, live/frozen callable behavior, represented Data, and LargeInt/overflow behavior.

## Structural
Prove intended work disappeared using counters, bytecode inspection, or disassembly: retired opcodes, scratch traffic, local load/store/pop, invoke/selection, Data construction/allocation/projection, reactor polling, and guard hit/miss.

## Artifact/source-free
For schema/executable changes, verify source-free round trip, stable identity, malformed artifact rejection, and absence of serialized VM-local IDs/pointers/caches.

## Controlled performance
Use focused microbenchmarks and matched Ecom pricing/fiscal release runs. Timing is secondary to structural proof for initial attribution.

## Mandatory checkpoints
- after ranks 1–3: new opcode/materialization baseline;
- after ranks 6–10: full re-profile and queue reorder;
- before rank 14: compact-representation coverage/parity review;
- before rank 15: residual exact non-inlined call attribution.
