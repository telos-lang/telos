# Runtime dispatch — prevalidate immutable route plans

Date: 2026-12-06  
Subplan/task: [opt.runtime.route-plan-publication-prevalidation](../../tasks/closed/opt.runtime.route-plan-publication-prevalidation.md)  
Status: MEASURED_VERIFIED  
Source: `feat/const-data` at `7c441349ce9c4c81d30d71b4e1709cce09626744` plus uncommitted worktree changes; detailed evidence is [rank 11](../evidence/post-weave/rank-11-opt.runtime.route-plan-publication-prevalidation.md).

## Problem and baseline

Typed route selection sorted and validated immutable route structure on each invocation, even though slot membership and ordering were fixed by the published route generation.

## Implemented change

Added an immutable `ValidatedRoutePlan` compiled when route-arm population completes. Runtime selection consumes the captured plan and retains argument-dependent predicate admission and arm choice. Publication and captured-world behavior remain explicit.

## Verification

Recorded checks: `RUSTFLAGS='' cargo test -p telos-core --lib vm::dispatch::tests`, the captured-world route-arm unit test, and `RUSTFLAGS='' cargo test -p telos-core --test core typed_dispatch` (13 passed). Instrumented Ecom route counters report zero sorts/scans and 100% prevalidated-plan hits. Matched Phase 0 to Phase 2 Ecom gains include ranks 9–11 together, so they are not attributed to opt.runtime.route-plan-publication-prevalidation alone.

| Metric (unit) | Before | After | Delta | Evidence |
|---|---:|---:|---:|---|
| Route sorts/scans per selected arm | repeated on call path | 0 | removed | rank 11 counters |
| Fast-plan hits (`pricingEnterpriseBatch`) | N/A | 400,000 / 400,000 | 100% | rank 11 counters |
| Integrated `pricingEnterpriseBatch` | 262.10 ms/iter | 214.37 ms/iter | -18.21% | Phase 0 to Phase 2, ranks 9–11 |

## Remaining risks and follow-up

Value-dependent predicates remain runtime work by design. Broader dispatch and Family execution remain open under opt.runtime.dispatch-route-and-family-execution. The integrated Ecom timing is a campaign result, not an isolated opt.runtime.route-plan-publication-prevalidation estimate.
