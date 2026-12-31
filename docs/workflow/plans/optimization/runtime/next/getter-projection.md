# Priority 6. Project one proven generated getter

[Component access owner](../../../../tasks/open/opt.data.component-field-access-specialization.md) · [Language contract](../../../../../spec/lang/product/components.md#L39) · [Earlier investigation](getters.md) · [Future commands](runtime-trials.md#run-one-trial)

**Start with eligibility.** The first patch will count selected methods that have both a trustworthy component binding and an unobservable frame. If either proof is unavailable, keep ordinary execution. The proposed trial covers only an unrestricted ordinary cached direct send. Supervised execution, checked callers and method references will continue through their existing paths.

## G1. Reconcile actual getter frames

The [Priority 1 counter records](priority-1/differential.jsonl) give the following per-invocation upper bounds for the unrestricted reuse arm. These are observed frame sites grouped by diagnostic caller, IP and callee. The same selector can appear at different sites.

| Guest | Site rows | Generated pushes per invocation | Breakdown by selector |
|---|---:|---:|---|
| Stress | 10 | 1,000,000 | `minorUnits` 600,000, `basisPoints` 300,000, `minimum` 100,000 |
| Enterprise | 10 | 100,000 | 60,000, 30,000 and 10,000 respectively |
| Fiscal | 5 | 45,250 | `denominator` 35,250 and `numerator` 10,000 |
| Slotmap | 17 | 4,359 | `generation` 2,307, `index` 1,283 and `state` 769 |

The [counter](../../../../../../telos-core/src/vm/runtime_counters.rs#L324) recognizes generated closures through a [feature-gated heap map](../../../../../../telos-core/src/heap/mod.rs#L201). Its checked field tests two frame flags. A zero in that field proves neither a `Proven` caller nor absence of all return work. The production path cannot consult that map. Repeat the census on the chosen baseline, especially after a classification change.

### T1. Establish provenance at installation

The semantic projection and runtime Data owners will trace the following join in a private `getter` build. Keep the executable bytecode unchanged.

1. Read the exact [effective definition](../../../../../../telos-semantic/src/impls.rs#L6372) and signature. Require an instance, public, final, zero-argument declaration with `GeneratedDataComponentProjection { component }`. Keep the full callable ID and the separate [component owner and index](../../../../../../telos-semantic/src/identity.rs#L298). Exclude user bodies, static-only behavior, fields whose names start with `_` and a same-spelled member on another owner.
2. Match the [lowering spec](../../../../../../telos-core/src/modules/semantic_lowering.rs#L417) to that component, exact logical index, selector and result contract. The lowering record contains a name, ID and index. By itself it cannot prove finality. Verify the [imported definition](../../../../../../telos-semantic/src/artifact/callable_import.rs#L163) and [upstream authority](../../../../../../telos-compiler-artifact/src/semantic/world.rs#L4527) for a source-denied load.
3. At [`register_data_from_spec`](../../../../../../telos-core/src/vm/data.rs#L114) correlate the fixed descriptor and behavior class with the exact generated closure and method allocated in this loop. Check the component ordinal fits the emitted operand without truncation. Exclude shape-generic, absent or mutable layout authority. If metadata becomes available later, require an existing trusted binding point that can still prove this same installation. No runtime lookup by spelling or reconstruction from a three-instruction body.
4. Trace [the direct cache arm](../../../../../../telos-core/src/vm/dispatch.rs#L3312) to [ordinary activation](../../../../../../telos-core/src/vm/send.rs#L973). Carry a private, call-local origin from this arm only. Include physical cache IP, span IP, captured world, exact selector, receiver class and selected method. Resolve fused sites through the existing invoke-site metadata. A route, super send, Family, reflective invocation or generic caller of the shared helper receives no such origin.
5. Distinguish existing direct structural reads, virtual projections and getter calls. Emit `getters.csv` by row, policy, phase, admitted callable, receiver descriptor, physical site and first denial. Include every failed join, admitted calls, actual frame pushes, returns and body dispatches. Reconcile `generated pushes = eligible pushes + first denials` on the original path, including calls outside the direct arm. Record pre-frame errors separately.

Stop if no authoritative association survives admission or if legal unrestricted exposure cannot repay all guards. At the historical repeat stress scale, 10% would require about 149 ns saved per getter if all one million qualified. Recalculate using observed eligible calls. Keep source and source-denied coverage separate.

## T2. Prepare a bounded projection

After G1, the VM owner will trial one optional fixed-size record on [`MethodObject`](../../../../../../telos-core/src/method/object.rs#L1032). Store only the verified descriptor ID and logical component index. The method's existing holder, signature and closure retain their current roles. Default new methods to ineligible. Set the record only at the certified installation. Exclude copied methods, untrusted reconstruction, replacements and changed closure kinds. Inventory every constructor and writer of kind, holder, signature and attributes before enabling. If mutation can leave a stale positive record, stop.

Budget one inline optional record per method, no auxiliary heap map or new traced edge. Report the actual padded `size_of` delta times peak live method count, allocation class effects and unused records. No address, snapshot, receiver or world will be retained. Reuse will end at method destruction. Compare class publication, replacement and source-denied installation to the same baseline. An unbounded association or changed artifact format will require a new plan.

## T3. Guard and commit at closure entry

Preserve argument and receiver validation. Run the original access, authority, selection, typing and interception checks. Only the [closure arm following the attribute path](../../../../../../telos-core/src/vm/send.rs#L1840) can consume the origin. Use this first-denial order for the experiment.

| Guard | Decline conditions |
|---|---|
| Origin and binding | No direct origin, wrong world or target, inherited alias, stale method, non-getter, arity other than zero, missing record, nonpublic, conditional or changed signature, proxy or intercepted send. |
| Site and activation | Anything except an explicit [`Proven` site](../../../../../../telos-core/src/chunk.rs#L259), any active caller contract requiring work, recipe, evidence, erasure, entry guard, generic return integrity, checked return, selected trait, restricted viewer or continuation. |
| Receiver | Wrapped or transformed receiver, wrong exact class, singleton, missing or mismatched descriptor, unsupported slot mapping or any represented slot for the requested read. Require the original stack window with exactly one receiver. |
| Frame and service | Failed [batching policy](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L990), current depth at limit, candidate or operator lease, callback floor, active transfer, open capture of this window, rest cleanup, stack observer, suspension, foreign receiver guard or any uncertain frame dependency. |

The [frame push](../../../../../../telos-core/src/vm/api.rs#L458) enforces depth, intrinsic entry guards and pending bilateral probes. A denied case will take that path, including its errors. Verify the effect of [frame generation](../../../../../../telos-core/src/vm/dispatch.rs#L1728) on continuation and token owners. For the first trial, after a plain successful read, use the existing frame constructor with the ordinary context once to preserve generation advancement without pushing the frame. Charge that work. Require empty entry guards and no frame-observing state. If a token must actually go live, decline. Never advance the generation on a failed probe.

For eligible calls, use [`read_data_component_or_represented`](../../../../../../telos-core/src/vm/data.rs#L571) with the logical index. It resolves the physical map. Only `DataSlotAccess::Value` can commit. A represented read or error will return to the original closure before any guest effect, with receiver, IP, source, world and stack unchanged. The original opcode will own any diagnostic or representation protocol. On success apply the [ordinary absence conversion](../../../../../../telos-core/src/vm/dispatch.rs#L7073) and replace exactly the receiver window with one result. Preserve caller continuation and lease state. No retry after commit.

## G2 through G4

Shadow will retain the proposal as a diagnostic value only where it can be compared without adding a GC root. Prefer observing the actual [component opcode](../../../../../../telos-core/src/vm/dispatch.rs#L6315) and comparing the candidate's descriptor, logical and physical coordinates there. At return compare the observed plain value after absence conversion, frame flags and [return checks](../../../../../../telos-core/src/vm/send.rs#L1290). No represented read, callback or activation will run twice.

| Proposed fixture | Required result |
|---|---|
| `getter_projection_positive` | A public fixed getter, implicit and explicit source reads, chain, fused invoke, nonidentity map and absence. Confirm a real unrestricted hit. Existing structural projection and reflective references retain their behavior. |
| `getter_projection_denials` | User body with a counter or throw, slot-only storage, copied method, stale replacement, hidden owner, same selector on another class, proxy, attribute, checked or missing boundary, generic owner and represented read. Each observable effect occurs once. |
| `getter_projection_control` | Depth immediately below and at limit, armed candidate, captured upvalue, trace, histogram, step and allocation budgets, GC pressure, pending reactor work and callback transfer. Observe zero elisions on denied paths, identical stop sites and recovery. |
| `getter_projection_portable` | Separate provider and consumer in a fresh source-denied process. Corrupt required owner, component, provenance, selector and boundary independently. Preserve mandatory rejection and ordinary execution when optional evidence is absent. |

For `H` enabled hits expect `H` fewer generated pushes, returns and getter-body component opcodes. Count successful direct projections separately so total logical reads and storage loads match. Reconcile physical dispatch savings against the observed body trace, including fusions. Receiver evaluation, selection, access, results, guest allocation, errors and source locations must match. Supervised and observer-forbidden runs require zero elisions.

Require the [10% rule](runtime-runbook.md#decision-rules) on unrestricted stress with enterprise at another scale and fiscal or Slotmap as a different exposed client. Report the cost on non-getters and every supervised row. Any unexplained change to control, frame identity, roots, artifact admission or source behavior will reject the candidate regardless of timing.
