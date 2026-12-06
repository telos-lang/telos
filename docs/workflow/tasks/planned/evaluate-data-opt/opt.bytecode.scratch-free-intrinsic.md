# opt.bytecode.scratch-free-intrinsic — Make successful runtime-intrinsic execution scratch-free

State: **PLANNED / NOT AUTHORIZED**  
Rank: **1 of 17**  
Priority: **P0**  
Estimated effort: **M**  
Expected benefit: **Very high**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Keep operands on the fast execution path through `TryRuntimeIntrinsic`; spill/reconstruct scratch state only after a miss transfers to the canonical bilateral implementation.

## Problem

Successful bilateral runtime intrinsics still inherit scratch reservation, local stores/loads, and cleanup that exist primarily for the canonical miss path.

## Dependencies

None; composes with the existing RIF substrate.

## Planned implementation slices

1. Record the current emitted hit/miss sequence and structural counters.
2. Introduce hit-path lowering with no eager scratch reservation.
3. Move spill/reconstruction to the miss continuation without changing bilateral/reflected semantics.
4. Add structural tests proving zero scratch reserve/release and scratch-local traffic on hits.
5. Re-run focused intrinsic and Ecom evidence.

## Acceptance evidence

- 100% hit workloads execute zero intrinsic-site scratch reserve/release.
- Misses preserve canonical bilateral fallback.
- Artifact/source-free behavior is unchanged.
- Retired-opcode counters prove the intended traffic disappeared.

## Start gate

May start immediately; independent of Data representation.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
