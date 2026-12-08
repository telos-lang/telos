# E004 analysis

## Why structured lowering may be sufficient

Current compiler lowering already emits explicit predecessor branches to one continuation label and maintains frame-height/scope cleanup invariants. A product join can reserve stable destination leaves before the branch, then require every reaching predecessor to publish all demanded leaves before jumping to the continuation.

This is equivalent to an explicit edge-copy phi lowering for the supported structured cases. It does not require retaining SSA phi nodes after planning.

## Key legality rule

Exact semantic product identity must match, not merely flattened leaf shape. `Left(Int,Int)` and `Right(Int,Int)` cannot join into one virtual product fact merely because both occupy two logical leaves.

## Mixed incoming bridge

If one edge produces a canonical materialized exact value, the bridge must use canonical logical projections. Raw ProductStorage extraction is invalid for represented components.

For represented Data under the current live effect contract, the conservative first policy is to reject product-join virtualization entirely rather than execute a different read/initialize schedule.

## Profitability

The join should be demand-aware. If only one leaf is projected after the join and predecessor computations can provide it directly, reserving/copying all leaves may be wasteful. First correctness slice can transfer the complete small shape; later demand pruning is measurement-driven.
