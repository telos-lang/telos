---
ticket_code: T0052
---

# opt.runtime.numeric-native-boundaries-and-value-operations — Reduce native numeric and value-operation boxing and copy costs

Priority: P1–P2, promote only if profiles show cost | State: OPEN | Evidence: source-confirmed BigInt operand cloning, potential redundant representation work; existing immediate fast paths present | Dependencies: opt.heap.guest-allocation-and-collection accounting, opt.runtime.interpreter-safepoints-and-execution-control hot loop, opt.runtime.observability-and-performance-qualification measurements. Ownership: PERF004 and numeric kernel.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings and limits

- primitive/int.rs::expect_int_big (~9) clones heap BigInt; try_int_big (~35) materializes immediate as BigInt when used. primitive/number.rs::extract_int (~25) likewise returns owned BigInt and Numeric operand representation includes owned Int. Arithmetic add/sub/mul already has immediate lanes and fallback shared int_kernel; do not claim all small arithmetic boxes or reimplement them. Exact division, float comparison/conversion and policy checks use BigInt for correctness. Determine which operations still allocate for read-only inputs and how often parser/ecom reaches them.
- primitive/number.rs::number_hash (~301) and numeric key equality in ordered_hash.rs must preserve cross-representation numeric equivalence. Avoid changing equality/hash for speed. BigInt and float edge cases (NaN, signed zero, huge integers, exact dyadic comparison) are semantic requirements.
- vm/send.rs::call/native argument paths contain to_vec copies (e.g. ~507, 1088). Some are required because native callback can reenter VM and mutate stack; cannot borrow stack slice across &mut VM. Closure opcode clones upvalue descriptors (~3500) then Rc callable; descriptors immutable within callable, can borrow via Rc if verified. This ticket owns residual native/value operand preparation, opt.runtime.dispatch-route-and-family-execution owns route and Family selection.

## Solution

Profile native primitive entry counts and allocation by operand representation, immediate hit/miss, BigInt limb clone bytes, conversion and checked-policy cost. Introduce borrowed numeric operand view (immediate i64, borrowed BigInt, f64) or Cow where pure computation does not reenter. Compute result in lexical borrow scope, then allocate guest result after borrows end. Shared telos_type_meta::int_kernel remains canonical; use checked machine arithmetic fast lane only when equivalent to exact kernel including integer bit limits and overflow promotion. For read-only sign/bit length/comparison/hash avoid owned BigInt where borrowed APIs suffice. For actual arithmetic use borrowed operators when result needs new storage; avoid copying operands before result. Do not use lossy integer-to-float compare or change division/rounding/error policy. Reuse common numeric law tests for static/runtime parity.

At native call boundary, measure actual arities and copies. Use small inline owned Value buffer for common arity with fallible/heap fallback (no unsafe pointer into reallocatable stack), preserve temp roots across reentry, errors and callbacks. Consider direct ABI for audited fixed-arity non-reentrant pure native primitives only if exact method identity/override, argument/return checks, resource and GC policy preserved. Do not bypass arbitrary user methods, interception, checked boundaries or static evidence. Borrow immutable closure descriptors through cloned callable Rc instead of copying arrays, but ensure local reference lifetime and capture order; measure actual closure churn.

## Acceptance

- Native microbench immediate arithmetic, big integer read-only and operations at 64/256/4096+ bits, exact rational/ecom, parser indexing; count allocations and bytes per op, not merely time. Preserve i64 overflow, bit policy, integer/float equality/hash, signed zero/NaN, floor division, shifts and exact static/runtime arithmetic.
- Native argument buffer/reentry tests: 0/1/2/large/rest arity, forced GC inside callback, exception/decline, fiber switching, access authority and stack restoration. Closure captured mutable and nonlocal return semantics unchanged.
- No unsafe value representation rewrite, pointer tagging or broad unboxing without separate design and measured evidence. If immediate lanes already dominate with low allocation, defer this ticket's optional changes. Log each verified local optimization separately.


## 2026-12-03 architecture verification

**Historical verdict: PARTIALLY CONFIRMED.**

The remaining owned extraction helpers clone `BigInt`: `expect_int_big`, `try_int_big` and `number::extract_int` return owned values and call `.clone()` on large integers. Read-only comparisons, hashes, sign/bit queries and arithmetic operators that can accept borrowed operands therefore have a concrete copy-elimination opportunity. Immediate integer lanes and exact shared integer kernels already exist and must remain credited.

The `vm/send.rs` native/call paths still contain stack-slice `to_vec()` copies, but this audit does not classify those as redundant: native callbacks can reenter and mutate the VM stack, so an owned rooted argument buffer may be required. Optimize that boundary only with an explicit reentry/rooting-safe representation.

Profile BigInt limb-copy bytes and native operand shapes before promoting this ticket. Preserve exact integer/float comparison, hashing, bit limits and overflow/division policies.

See `../audits/2026-12-03-architecture-verification/performance-attribution.md`.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/primitive/number.rs::BorrowedInt and borrowed_int_arithmetic cover exact integer comparison and arithmetic; primitive/int.rs retains owned conversion helpers. vm/send.rs may require owned arguments across reentry.

Credit the landed borrowed kernel. Measure remaining native/value paths before changing them; preserve numeric hash/equality and root safety. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)
