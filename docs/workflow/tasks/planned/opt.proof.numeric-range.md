---
ticket_code: T0032
---

# opt.proof.numeric-range — Carry physical integer/range proofs across optimization consumers

State: **PLANNED / NOT AUTHORIZED**  
Rank: **14 of 26**  
Priority: **P1–P2**
Estimated effort: **L**  
Expected benefit: **High cross-layer enabler for numeric kernels and product layout**
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Objective

Add a conservative numeric fact lattice that can prove immediate compatibility or bounded ranges without narrowing Telos integer semantics, and expose those facts to runtime-intrinsic guard elimination, `opt.data.proven-native-slot-layout`, residual compact-Data decisions, and later typed scalar local lanes.

## Problem

Semantic `Int` does not imply immediate machine representation or bounded range. Current product lowering therefore correctly keeps ordinary `Int` components in `ProductSlotRepr::Value`: `Money(Int)` commonly occupies two physical words and `Rate(Int, Int)` four. The same missing proof that keeps intrinsic guards also prevents safe native product-slot selection.

## Dependencies

`opt.proof.optimization-facts`; existing immediate-Int RIF lanes. `opt.data.proven-native-slot-layout` is a primary proof consumer and must not duplicate range analysis.

## Planned implementation slices

1. Define unknown/immediate-compatible/FitsI64/exact/range facts with conservative join and loop widening.
2. Propagate through the hot arithmetic subset and exact-inline argument/result flow first.
3. Remove only guards whose full physical invariant is proven.
4. Expose physical-compatibility queries to `opt.data.proven-native-slot-layout`; semantic `Int` alone must never authorize `Int64` storage.
5. Expose `fits_i32`/equivalent to compact-Data profitability without making CompactDataI32 compile-time-only.
6. Add LargeInt, overflow, branch-join, and loop-widening adversarial fixtures.

## Acceptance evidence

- `Int` annotation alone never removes an immediate guard or selects an `Int64` product slot.
- Only proven physical/range facts eliminate checks or authorize native storage.
- Overflow/BigInt promotion remains exact.
- Branch/loop joins widen conservatively.
- Product-layout consumers reuse this proof rather than rebuilding interval analysis.
- No host-width integer semantics leak into Telos `Int`.

## Start gate

Promote after the rank-13 re-profile if either arithmetic guard cost **or residual multiword Int-product storage** is material. Do not defer solely because arithmetic guard cost is low; product-layout width is now a verified consumer.

## Planning discipline

Before implementation, record current HEAD and re-read the relevant canonical source/semantic owners. If repository state has implemented, invalidated, or materially changed an assumption, amend the ticket before writing code. Retain an optimization only with correctness evidence plus measured or independently justified value.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/primitive/number.rs::BorrowedInt distinguishes immediate and heap-backed exact integers. product_opt.rs plans virtual shapes, but an Int semantic type alone supplies no bounded physical proof.

A shared conservative range/representation lattice remains planned. Gate storage narrowing and guard removal on physical proof, including overflow and joins. No tests or builds were run for this review.
