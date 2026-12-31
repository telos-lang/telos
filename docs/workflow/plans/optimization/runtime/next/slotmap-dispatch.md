# Priority 7. Diagnose Slotmap inline-cache misses

[Dispatch owner](../../../../tasks/open/opt.runtime.dispatch-route-and-family-execution.md) · [Dispatch worlds](../../../../../spec/lang/dispatch/worlds.md) · [Independent Family trial](family-activation.md) · [Future commands](runtime-trials.md#run-one-trial)

**Decision to make.** Does one physical invoke site alternate between two cacheable direct bindings within the same live world? Only that result can justify a second slot. Leave routes, checked Tuple operations, rest resolution and authority checks on their current paths.

## T1. Identify the actual site

Per [Priority 1 probe](priority-1/differential.jsonl) invocation, supervised Slotmap has 26,417 invokes, 21,801 hits and 4,616 misses. Unrestricted has 26,415 invokes, 21,799 hits and the same 4,616 misses. Both have 257 closure allocations. The 1,335 and 1,334 frame-site rows describe whole five-entry windows. The [frame counter](../../../../../../telos-core/src/vm/runtime_counters.rs#L324) cannot determine whether two closures share one invoke cache.

1. In the temporary `slots` build, give each instantiated [`ExecutableInvokeSite`](../../../../../../telos-core/src/chunk.rs#L984) a process-local serial. Record VM, originating prototype, physical cache IP, span IP, selector and creation or clone lineage. A cloned chunk will get a fresh site identity and record any inherited cache contents. Closures sharing a callable will use the same site serial. Drop associations with the chunk. Never retain an Rc or use a recycled address.
2. Verify [site creation](../../../../../../telos-core/src/chunk.rs#L1350), [preparation](../../../../../../telos-core/src/chunk.rs#L1404) and [artifact materialization](../../../../../../telos-core/src/artifact/materialize.rs#L1074). An `InvokeLocal` or `InvokeConst` and its dead following invoke will contribute one physical cache. Record logical span IP separately for diagnostics. Include warmup state.
3. At [`invoke_at`](../../../../../../telos-core/src/vm/dispatch.rs#L3109), number each visit before any bypass. Record the receiver class after unwrapping, captured generation, whether the capture is current, cache contents and entry path. Trace the [probe](../../../../../../telos-core/src/vm/dispatch.rs#L3238), the [ordinary fill](../../../../../../telos-core/src/vm/dispatch.rs#L3378) and [rest fill](../../../../../../telos-core/src/vm/dispatch.rs#L3436) at their actual locations.
4. Label the result of the live lookup, including no binding, direct, route head, selected arm, consumed dispatch, rest and DNU. Keep method head separate from selected method. Log whether a write occurred and why it could not. A cache stores `binding.head()`. A matching route head still needs the world's frozen arm table.

Emit `misses.csv` grouped by physical site, phase, generation and reason. Preserve chronological events for replay. Keep the two axes below separate.

| Axis | Mutually exclusive decisions in order |
|---|---|
| Fate of each invoke | Exit before ordinary probe, special path after probe, ordinary direct hit, counted miss. Retain errors under the branch reached. |
| First cause of a counted miss | Empty on first touch, empty after prior bypass or non-fill, wrong generation, wrong class within matching generation, matching route head, unexplained. Add secondary flags for simultaneous class and generation mismatch. |

**G1.** Reconcile invokes, hits, misses, bypasses, fill attempts and actual writes with the original branch sequence. Do not require `invokes = hits + misses` for guests that bypass the ordinary counters. For the two Slotmap rows this equality must hold on the historical inputs. Attach closure counts and distinct classes per site and generation. Every unexplained miss requires classification before changing storage.

## T2. Replay one additional slot

First reproduce every existing hit and write with the [current one-entry model](../../../../../../telos-core/src/chunk.rs#L928). Then model exactly one extra slot without changing the first probe. Fix the admission rule before looking at the timing result.

* On an ordinary current-world direct fill replacing a different class in the same generation, retain the displaced record only if both bindings qualify. Require prepared, explicitly proven, plain non-rest methods with no route, alias, proxy, specialized recipe, checked Tuple, conditional dispatch, interception, access restriction or Family gateway. Record the previous binding's eligibility when it was filled. Never dereference a stale handle to discover it.
* On a current-world primary miss, admit a secondary answer only under the same class and generation guards, a live method of the admitted kind and the same eligible site. Require a proven live binding in the captured world in shadow. Promote by swapping the two entries on a secondary hit. An ordinary fill displaces the old secondary. No search beyond two slots.
* On a generation change or unsupported fill, clear the secondary at the next permitted write. A held older world must bypass the extra slot without disturbing either current slot. Keep all original primary behavior. Do not add a negative entry or populate on an error, consumed selection or non-current capture.
* Report secondary hits, displaced hits, extra checks, retirements, eligible warm sites, distinct chunks and bytes. Track third-class and higher traffic separately. A saving concentrated in cold sites or unsupported calls means stop.

For one stable ordinary site and input `A B A B A B`, an initially empty primary misses six times. Two slots should miss twice and hit four times. Six distinct physical sites with those same receiver labels still miss six times. A world change before the second `A` forces two new cold fills, giving four misses and two hits. Repeating a matching route head must perform current selection every time. Use these as proposed replay fixtures.

The [second supervised median](priority-1/times.csv) implies a 10% target near 6.08 ms per Slotmap entry. Even if all 4,616 misses disappeared, this would require about 1.32 µs net per miss. Use only predicted recovered misses, then subtract probe and refill costs on all visits. Stop if a bounded trial cannot plausibly pay for itself.

## T3. Conditional implementation and retirement

If the model qualifies, the VM and chunk owners will trial one optional secondary record inside the existing site owner. A second [`InlineCache`](../../../../../../telos-core/src/chunk.rs#L928) and a fixed eligibility tag are the limit. Count padded bytes for **every** allocated site, even when empty. Include copies, cold preparation and unused capacity. No global table, new strong edge, new serialized field or dynamic growth per receiver. Recheck the lifetime of cached class and method handles through replacement, chunk copy, collection and VM teardown. A new root or a need to keep a world alive ends the trial.

In shadow, run the normal miss lookup once. Compare the proposed hit with the captured direct binding, selected target, selector, access origin and actual call shape. Include what the [miss path passes through `SelectedSend`](../../../../../../telos-core/src/vm/dispatch.rs#L3397). If that context can affect the result, decline. In the enabled build route a qualified answer through the same direct activation checks. Preserve the existing hit and miss counters and break out secondary hits in an independent diagnostic field.

| Proposed test | Required evidence |
|---|---|
| `slot_cache_replay` beside [chunk tests](../../../../../../telos-core/src/chunk.rs#L2124) | The sequences above, single-class stability, three-class eviction, fresh versus shared callable, fused and unfused sites, independent jumps and source ranges. |
| `slot_cache_world` beside [world tests](../../../../../../telos-core/src/vm/send.rs#L4859) | Warm both slots, capture, replace one binding, collect, invoke through the old world, then through the new one. Verify current selection, unchanged access denials, no stale dereference and no retained old world. |
| `slot_cache_exclusions` in [core tests](../../../../../../telos-core/tests/README.md) | Mutable route arms, rest, checked Tuple, alias, acquired Family, attribute, proxy, missing selector, DNU and source-denied load. Each exclusion must take its original path. |

**G2 through G4.** Require at least one real secondary hit and zero disagreements with full lookup. Enabled hits must increase by the replayed net count and misses fall by the same amount on matched paths. Preserve invokes, recipes, effective methods, heap, sites and control outcomes. Verify the [stale-key guest](packages/slotmap.telos), including sum 32,640 and zero final length. Require the [storage threshold](runtime-runbook.md#decision-rules) on supervised Slotmap, another scale and a separate alternating consumer. Scanner and pricing have warm monomorphic traffic and must not regress. Do not combine this patch with Family changes.
