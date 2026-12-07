# Runtime calls — sparse prepared invoke sites

Date: 2026-12-06  
Subplan/task: [opt.call.predecoded-call-sites](../../tasks/closed/opt.call.predecoded-call-sites.md), [opt.bytecode.compact-bytecode-cache-site-storage](../../tasks/closed/opt.bytecode.compact-bytecode-cache-site-storage.md)  
Status: MEASURED_VERIFIED  
Source: `feat/const-data` at `7c441349ce9c4c81d30d71b4e1709cce09626744` plus uncommitted worktree changes; detailed evidence: [rank 9](../evidence/post-weave/rank-09-opt.call.predecoded-call-sites-slice-a.md) and [rank 10](../evidence/post-weave/rank-10-opt.call.predecoded-call-sites-slices-bcd.md).

## Problem and baseline

The chunk stored ordinary and global inline-cache cells for every bytecode instruction. Warm calls also decoded selectors, reconstructed `InvocationLayout`, and looked up send-site metadata before probing the inline cache.

## Implemented change

Moved invocation caches to sparse executable invoke sites, added a four-byte per-instruction site index, and prepared selector/layout, send-site, boundary, and call-environment metadata at chunk finalization. VM invocation and fused-call paths consume the prepared site. The generic miss path remains responsible for full dispatch semantics.

## Verification

Recorded focused checks: `RUSTFLAGS='' cargo test -p telos-core --lib chunk::tests` passed; `RUSTFLAGS='' cargo test -p telos-core --test core language::typed_interception` recorded 60 passed, 0 failed, 1 ignored. Rank 10 reports five measured release iterations for each Ecom benchmark and instrumented warm-call counters. Those timings combine ranks 9–11, so they are not an isolated causal estimate for opt.call.predecoded-call-sites.

| Metric (unit) | Before | After | Delta | Evidence |
|---|---:|---:|---:|---|
| Dense cache storage (bytes per instruction) | 48 | 4-byte index plus sparse site metadata | reduced for non-invoke instructions | rank 9 source summary |
| Selector decode / warm call | 1,650,010 per pricing benchmark | 0 | -100% | rank 10 counters |
| Invocation layout build / warm call | 800,005 per pricing benchmark | 0 | -100% | rank 10 counters |
| Integrated `pricingEnterpriseBatch` | 262.10 ms/iter | 214.37 ms/iter | -18.21% | Phase 0 to Phase 2, ranks 9–11 |

## Remaining risks and follow-up

opt.call.predecoded-call-sites is closed for the implemented A–D slices and their recorded parity checks. Broader artifact/malformed-site coverage should be preserved when executable metadata changes again. The integrated timing includes opt.runtime.route-plan-publication-prevalidation and does not isolate each ticket's contribution. Ecom callable attribution remains open under opt.runtime.ecom-attribution.
