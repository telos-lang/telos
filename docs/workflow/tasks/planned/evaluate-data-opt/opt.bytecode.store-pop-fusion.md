# opt.bytecode.store-pop-fusion — Fuse mechanically paired SetLocal and Pop bytecodes

State: **PLANNED / NOT AUTHORIZED**  
Rank: **2 of 17**  
Priority: **P0**  
Estimated effort: **S**  
Expected benefit: **High**  
Plan: [evaluate-data-opt](../../../../plans/evaluate-data-opt/README.md)  
Register: [ticket register](../../../../plans/evaluate-data-opt/tickets/README.md)

## Objective

Add an explicit fused bytecode such as `SetLocalPop`, selected only for exact adjacent store/discard patterns.

## Problem

Compiler-generated `SetLocal` followed immediately by `Pop` is common in product virtualization and temporary lowering, retiring two interpreter operations for one mechanical store/discard.

## Dependencies

None; coordinate with scratch-free intrinsic lowering because both alter hot bytecode shape.

## Planned implementation slices

1. Inventory generated `SetLocal -> Pop` sites.
2. Introduce the fused opcode with required artifact/version handling.
3. Teach lowering to select it only for exact mechanical pairs.
4. Add stack-height/local-lifetime/source-range/artifact equivalence tests.
5. Measure residual reserve/release traffic before considering range opcodes.

## Acceptance evidence

- Eligible pairs retire as one opcode.
- Product virtualization remains stack-balanced and behaviorally identical.
- General `SetLocal` semantics are not weakened for optimization convenience.
- Any scratch-range opcode remains separately evidence-gated.

## Start gate

May start immediately and land independently.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.
