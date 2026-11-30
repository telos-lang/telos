# Performance gains and negative results

Only accepted, scoped measurements belong here. These are imported historical
results, not fresh confirmations that the gains remain present. Relative changes
are copied from the original reports, not combined across unrelated revisions.
A negative percentage denotes less time or memory, not a speedup multiplier.

| Change / experiment | Historical measured outcome | Disposition / evidence |
|---|---|---|
| Primitive stack argument buffer (37f31c9) | arith_send −41.5%, bare_send −33.8% | Landed historically; [001](history/vm-optimization/001-prim-abi-inline-args.md) |
| Box fat heap variants (7480d75) | Object 280 B → 40 B, for −43% wall, Skynet −34% wall; bare_send +5% | Landed historically, mixed workload tradeoff; [002](history/vm-optimization/002-gc-win-a-box-fat-variants.md) |
| VM trace gate (1ef999b) | arith_send −16.7% whole-process, Skynet wall inconclusive | [003](history/vm-optimization/003-vm-trace-feature-gate.md) |
| Share Callable (1531070) | Skynet −30% user, −63% RSS; send-heavy +5–7% | [004](history/vm-optimization/004-hotpath-rc-callable.md) |
| Cache variadic probe (debadfa) | variadic_send −28% | [004](history/vm-optimization/004-hotpath-rc-callable.md) |
| Global slot cache (39d9042) | bare_send −17.9%, fiber_spawn −20.1% | [July scoreboard](history/vm-optimization/SCOREBOARD.md) |
| Drop hot-path span read (916be0a) | for −6.8%, method_call −5.6% | [006](history/vm-optimization/006-dispatch-drop-spans.md) |
| Hoist Callable (5254586) | arith_send −22.3%, for −12.9% | [007](history/vm-optimization/007-hoist-rc-callable.md) |
| Fuse invoke pairs (1d2baea) | string_equals −8.1%, for −5.1%; map_numeric −0.2% | [008](history/vm-optimization/008-fuse-invoke-pairs.md) |
| Fuse GetSelf/GetField | method_call −2.2%, unrelated rows +4.4–5.9% | Reverted; [009](history/vm-optimization/009-fuse-getself-getfield.md) |
| Fiber buffer pooling | +72–86% peak RSS, +37% user at 1M fibers | Negative; [findings](history/vm-optimization/findings.md) |
| Presize fiber vectors | fiber_churn +20% user / +121% RSS | Reverted; [negative result](history/vm-optimization/negative-presize-fiber-vecs.md) |
| P7 artifact cold compile | 15.13–30.28× faster, four workloads, 10 fresh processes per mode/workload | Certified historical measurement; [P7 report](runs/2026-10-19-perf003-p7/REPORT.md) |
| Fresh artifact for focused full-VM test | 52.5× lower median test time vs one source sample | Local observation, not suite certification; [rapid feedback](runs/2026-10-27-rapid-feedback/rapid-test-feedback-performance-2026-10-27.md) |

## Unmeasured or rejected hypotheses

- July [010](history/vm-optimization/010-prereg-h16-h17-h13.md) has no timing result.
  [011](history/vm-optimization/011-attack-on-010.md) challenges its design; do
  not execute the original plan unchanged or claim its predicted gains.
- [Concurrency candidates](history/vm-optimization/2026-07-20-concurrency-optimization-candidates.md)
  are historical proposals, not landed gains.
- P7 runtime attempts failed; no runtime speedup is claimed.

## New entries

Record run ID, before/after revision and artifact identities, exact metric,
baseline and candidate statistics, sample count, correctness result, other
workload regressions, decision and links to raw evidence. Distinguish accepted
optimization from promising, negative, invalid or inconclusive observation.
