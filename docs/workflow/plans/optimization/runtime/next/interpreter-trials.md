# Priority 8. Interpreter work after call-entry changes

[Execution-control owner](../../../../tasks/open/opt.runtime.interpreter-safepoints-and-execution-control.md) · [Input quickening](../../../../tasks/open/opt.bytecode.runtime-input-quickening.md) · [Branch fusion](../../../../tasks/open/opt.bytecode.predicate-branch-fusion.md) · [Future commands](runtime-trials.md#run-one-trial)

**First experiment.** A supervised run will never execute a batched intrinsic while execution control is active. Measure how much the VM spends finding and copying plans it must decline. Only a material residual cost will justify moving the cheap denial check earlier. Leave the control checks and service cadence intact. Run the [allocation](allocation-trials.md) and [numeric](numeric-trials.md) investigations independently.

## G1. Verify the denominator

The [Priority 1 counter windows](priority-1/differential.jsonl) give these counts per measured entry. Every supervised head in these windows was denied by the controller. The matching unrestricted windows applied all reported heads. Recheck after any accepted earlier changes.

| Workload | Supervised iterations | Heads | Unrestricted producers bypassed | Branch fusions | Unrestricted iterations |
|---|---:|---:|---:|---:|---:|
| Scan | 949,434 | 67,074 | 117,380 | 16,769 | 815,285 |
| Generic | 229,417 | 1 | 0 | 1 | 229,416 |
| State | 131,171 | 12,290 | 24,580 | 4,097 | 102,494 |
| Fiscal | 1,168,484 | 60,384 | 120,768 | 30,002 | 1,017,714 |
| Slots | 300,605 | 514 | 1,028 | 257 | 299,315 |
| Enterprise | 950,041 | 40,001 | 60,002 | 20,001 | 870,038 |
| Stress | 9,500,041 | 400,001 | 600,002 | 200,001 | 8,700,038 |

For Slotmap, subtracting 1,028 and 257 from 300,605 leaves 299,320. The remaining five dispatches belong to the [ListLength wrapper](packages/reconciliation.csv). The proposed change should remove **zero guest dispatches**. It should remove denied plan work only.

### T1. Separate lookup from execution

1. In a temporary `plans` build, count admitted chunk length, number of [candidate heads](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L312), actual [index and plan capacity](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L397), preparation ns and unused heads. An empty index carries no per-IP lookup. Separate compiled and loaded chunks.
2. Just after [live frame and callable selection](../../../../../../telos-core/src/vm/dispatch.rs#L4572), count empty index, indexed non-head, copied head and out-of-line attempts. Partition denial into observer, controller, GC, reactor and other. Keep shape miss, executed hit, error and reconstructed miss separate. Use the actual IP and stack offset after every service point.
3. Emit `plans.csv` by guest, policy, phase and chunk. Record index probes, candidate copies, calls, denials, producer instructions skipped, fused branches and physical iterations. Require an explanation for every attempted head. Profile a dense loop, long sparse chunk and no-plan chunk separately. Evaluate the extra branch on non-head visits as well as head savings.
4. Compare supervised scanner first, then State and stress. Generic dispatch is a low-exposure control. At the historical repeat scan scale, a 3% improvement would need about 16.5 ns saved per denied head if head handling alone paid for it. Use paired release timings for acceptance. A fast unrestricted profile cannot establish a supervised lookup saving.

## T2. Move the necessary denial only

Keep policy in [`runtime_intrinsic.rs`](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L990). Separate a cheap necessary permission check for compile-time observer modes and the current controller. The full `intrinsic_batching_allowed` will still include that check, pending or stress GC and reactor progress. Preserve the live check in [`execute_intrinsic_transform`](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1004) for every entry, including direct callers.

At [the dispatch-loop probe](../../../../../../telos-core/src/vm/dispatch.rs#L4609), keep the empty-index test first. For a nonempty index apply the necessary check before `intrinsic_transform_plan_at(ip)`. On denial continue to the ordinary opcode at this IP. On admission keep the old lookup and executor. No new state, flag on the frame, cached permission, copied IP or alternative service loop. Never move the check before step charging, ingress, collection or reacquisition of the live frame. Keep [wrapper legality](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1242) separate.

The existing `frame.transform_heads` and `denied_controller` writers run inside the executor. Preserve their observation contract in the counter build. On early denial an observation-only index read can classify a logical head without copying or executing a plan. Share the original denial ordering. Track diagnostic reads separately. Verify the extracted release path has no diagnostic read. Never claim fewer logical heads because the observer stopped seeing them.

## T3. Compare the denied and permitted paths

Shadow will compute the proposed permission alongside the current lookup and let the original executor decide. A proposed early rejection followed by an original attempt past the policy guard is a divergence. Compare at the same instruction. Never replay an instruction to sample a second policy state.

| Proposed fixture | Discriminator |
|---|---|
| `plan_probe_policy` in [intrinsic tests](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L2042) | Empty index, cold and dense heads, active cancellation, step budget, deadline, allocation budget, GC pending or stress, reactor work, trace and histogram. Preserve denial reason and recovery. |
| `plan_probe_switch` in [dispatch tests](../../../../../../telos-core/src/vm/dispatch.rs#L4558) | Two fibers in the same closure at different IPs, native reentry and budget transition. Assert live stack offsets, next IP, first stop and scheduler progress. |
| `plan_probe_recovery` in [core tests](../../../../../../telos-core/tests/README.md) | Fresh source-denied executable, true and false branches, miss reconstruction, wrong carrier, overflow and a throwing intrinsic. Verify original operands, diagnostic IP and source range. |

**G2 through G4.** Require no false rejection, zero production plan loads and executor calls on early-denied visits, and identical permitted attempts and effects. Keep ordinary dispatch counts, step counts, wrapper decisions and every guest result unchanged. Apply the [3% local rule](runtime-runbook.md#decision-rules). Inspect optimized code for work added to the empty-index path. Drop the patch on a persistent control loss or service discrepancy.

## Independent follow-up. One store and pop pair

This remains conditional under the [planned fusion ticket](../../../../tasks/planned/opt.bytecode.store-pop-fusion.md). It will need its own approval and baseline. Do not combine it with the policy patch.

1. Recount physical occurrences of [`SetLocal`](../../../../../../telos-core/src/vm/dispatch.rs#L4934) immediately followed by [`Pop`](../../../../../../telos-core/src/vm/dispatch.rs#L4762) after existing transforms on unrestricted fiscal and stress. Use the histogram only to locate candidates. Count each denial and actual top-of-stack shape.
2. At chunk preparation, use the existing [control-flow index](../../../../../../telos-core/src/chunk.rs#L996). Require a verified operand above a live destination local, no independent entry into the second opcode, no side metadata, handler or control barrier and no overlap with another transform. Unknown proof leaves the pair untouched. Apply the same rules after artifact loading.
3. Model a runtime-only admission bit for each qualifying head. If trialed, cap storage at one bit per instruction rounded to whole words plus the chunk field. Allocate no bitset for chunks without candidates. Include padded capacity and preparation time. Do not add a portable opcode, mutate the logical instruction stream or introduce an independent CFG walker.
4. At the head, require full batching legality, current frame offset and a valid distinct destination below the top. Any failure declines before the store. On success write the old top into the destination, consume one value and advance over exactly two instructions. Preserve actual upvalue aliasing. Leave ordinary `SetLocal` nonconsuming. An invalid slot must still fail at the original instruction with the old stack.
5. Add `store_pop_pair` fixtures covering a captured local, second-op jump target, loop join, handler boundary, malformed slot, underflow, debug stepping and denied service. Compare stack, locals, roots, PC and span to the two original steps. Each hit should remove precisely one physical iteration. Require zero supervised hits and the [10% storage gate](runtime-runbook.md#decision-rules) on unrestricted fiscal plus a repeatable stress gain.

Index compression and [longer runs](../../../../tasks/planned/opt.runtime.intrinsic-micro-runs.md) will stay deferred. Revisit only if measured memory or residual dispatch cost justifies a new comparison.
