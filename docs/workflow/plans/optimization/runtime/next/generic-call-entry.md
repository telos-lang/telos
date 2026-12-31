# Priority 4. Reduce host allocation at generic call entry

[Ranked plan](layout-decision.md#ranked-work) · [Call preparation owner](../../../../tasks/open/opt.call.preparation-and-conformance-reuse.md) · [Future commands](runtime-trials.md#run-one-trial)

**First decision.** Measure which copy survives a warm call. The first candidate will keep the compiler-projected environment ID when ordinary receiver completion would intern exactly that payload. If another copy accounts for the cost, select one of the [other branches](#if-another-copy-dominates) instead. Each trial will have its own comparator. All four options will retain zero additional bytes between calls.

## Evidence and scope

The [Priority 1 probe](priority-1/differential.jsonl) yields these per-entry counts after division by five measured iterations. Compare the two policies separately. The [State consumer](packages/state.telos) performs 4,096 replacements. The [Slotmap consumer](packages/slotmap.telos) performs 256 reuse cycles.

| Guest and policy | Invokes with a recipe | Nonempty binding requests | Closed reuses | Requests outside closed hits | Environment required |
|---|---:|---:|---:|---:|---:|
| State, either | 4,099 | 4,103 | 4,100 | 3 | 4,103 |
| Slotmap, supervised | 12,058 | 12,064 | 1,543 | 10,521 | 9,754 |
| Slotmap, unrestricted | 12,056 | 12,062 | 1,543 | 10,519 | 9,753 |

Subtract closed reuses from nonempty requests to count templates and closed misses together. The recipe column counts only [ordinary invokes](../../../../../../telos-core/src/vm/dispatch.rs#L3130). Neither count identifies a merge. State allocated only three guest objects per entry. Rust copies of bindings, selectors and boxed slices do not appear in that count. Further work on the existing closed cache alone could address at most three non-hit requests on this State input.

## T1. Attribute host bytes

The VM measurement owner will instrument the following sites in the disposable `entry` build. Use the [shared allocation protocol](runtime-trials.md#host-and-guest-allocation). Assign one activation number at entry and a separate sequence for nested work. Preserve the original request order.

| Site | Distinctions the observer will record |
|---|---|
| [Binding materialization](../../../../../../telos-core/src/vm/dispatch.rs#L4101) | Invalid parent, empty recipe, closed hit, closed miss, template, type and value binding counts, parameter clones and owner of the recipe. Count cache key copies separately. |
| [Specialization](../../../../../../telos-core/src/typing/runtime_conformance.rs#L330) | Key creation, heap-validated hit and payload clone, missing cached ID, record and signature copies, monomorphic shortcut, full owner construction, intern and result clone. |
| [Projected activation](../../../../../../telos-core/src/vm/send.rs#L1539) | Split ordinary from Tuple before attribution. Record the projected clone, retained clone, mutable binding vector, first edit index, ground completion, variance path and failure reason. |
| [Checked merge](../../../../../../telos-core/src/typing/environment.rs#L138) | Capture first type insertion, first value insertion, equivalent overlap, lane conflict, `Self` conflict and any edit. Count copied entries and conversions between vectors and boxed slices per lane. |
| [Interner](../../../../../../telos-core/src/typing/environment.rs#L312) | Record ID returned, identical projected payload, different existing ID, new ID and arena growth. Distinguish intern requests from creations. |

For each row, policy, phase, site and branch, emit `entry.csv` with calls, requested bytes, allocation count, copied entries, failures, first edit and resulting ID relation. Count the work inside equality separately. A comparison of static values can allocate even on a hit. Join activation and allocator records before ranking them. Report unknown bytes separately.

**G1.** Reconcile the existing send counters with the table above or the new accepted baseline. Partition projected activations into Tuple, ordinary unchanged, ordinary changed and errors. An unchanged result still needs the eligibility check below. Select the source of the largest removable volume with plausible net savings after guards. For scale, 3% of the [repeat State median](priority-1/times.csv) is about 545,500 ns per invocation. Divide by eligible activations, never by closed hits. Stop if the owner is unknown or no measured slice can justify its cost.

## T2. Prove a no-op without copying

The activation owner will put a small private read-only predicate at the [projected lookup](../../../../../../telos-core/src/vm/send.rs#L1543). The original code beginning with the owned projected copy will remain the fallback. Keep the existing order of method classification, receiver reification, specialization and projected-ID validation.

1. Borrow the existing projected payload using `RuntimeTypeEnvironmentRegistry::get`. Missing ID must still raise `method activation: projected type environment is unavailable`. Keep checked safe Tuple, selected defaults and the [Tuple covariance branch](../../../../../../telos-core/src/vm/send.rs#L1548) outside the candidate. A failed guard must enter the existing fallback before any write.
2. Compare `Self` first. An absent supplemental binding leaves the projection intact. A supplied one must have the same reference and pass [type identity validation](../../../../../../telos-core/src/typing/identity.rs#L116). Equal invalid base nodes and rolled-back overlay IDs can fail this test.
3. For every supplemental type binding, use the same ordered lookup on the complete stable parameter. Require absence from the value lane, an existing equal reference and a successful type identity check. Then apply the symmetric rule to value bindings with [`equivalent_values`](../../../../../../telos-core/src/typing/identity.rs#L31). Preserve projected-only bindings. Do not infer equality from an index, digest or display text.
4. On any discrepancy return a decline, without formatting an error, trying a subtype query, grounding a projection or editing a lane. Cross-pool equivalence, receiver-completed projections and variance adjustments will remain the responsibility of the [original loop](../../../../../../telos-core/src/vm/send.rs#L1647). That loop chooses the first actual conflict and its diagnostic.
5. On success keep the original `type_environment` and skip only the owned projection, merge temporaries and [final intern](../../../../../../telos-core/src/vm/send.rs#L1802). End the borrow and **join at caller conformance lookup**. Every call must still execute `complete_runtime_conformance_environment` with the same leaf, receiver and caller. Never return early from method activation.

The proof is local. Each supplied coordinate already has its validated value, no insert or replacement can occur, no variance branch is needed and the projected payload is already interned in this registry. The [arena and lookup key](../../../../../../telos-core/src/typing/environment.rs#L251) share that payload. The predicate will not retain an Arc, ID or borrow across interning, registry mutation, collection or reentry.

## T3. Compare outcomes before enabling

Shadow will record the predicate result, end the borrow and execute the old merge once. For every predicted hit require success, exact input ID, equal type and value bindings, equal `Self` and no overlay change from the skipped region. Keep a separate counter for equivalent results conservatively declined. A conflict classified as a hit ends the trial.

| Proposed fixture | Cases and required observations |
|---|---|
| `entry_reuse_coordinates` in [environment tests](../../../../../../telos-core/src/typing/environment.rs#L4036) | Empty or subset supplement, missing parameter, equal and conflicting `Self`, value-only payload, both lane collisions, duplicates and same local number under different owners. A later case opening must still replace its constructor-local coordinates. |
| `entry_reuse_invalid_refs` in [identity tests](../../../../../../telos-core/src/typing/identity.rs#L1236) | Equal missing pool, out-of-range type and value nodes, abandoned overlay and cross-pool equivalents. Preserve the baseline outcome and error precedence when more than one coordinate conflicts. |
| `entry_reuse_projected` in [activation tests](../../../../../../telos-core/src/vm/send.rs#L4725) | Ground and unresolved projections, explicit `Dynamic` versus erased evidence, covariance, contravariance, invariant conflict, lazy Tuple packs, inherited alias, invalid parent on closed and empty recipes, checked return failure. |
| `entry_reuse_reentry` in [core tests](../../../../../../telos-core/tests/README.md) | Source-denied provider and consumer, reentrant replacement, constructor evidence, collection between calls, old Slotmap key and same-named static parameters. Verify reflected identities and witnesses as well as values. |

**G2 and G3.** Require positive eligible and declined witnesses. For `H` hits expect exactly `H` fewer ordinary final intern requests, unchanged entry creations and conformance completions, and the measured number of clone and vector operations removed on those hits. Subtract extra comparison allocations, including failed probes. VM work, guest allocations and per-policy wrapper counts must match. Preserve the [ListLength difference](packages/reconciliation.csv). Reject any unexplained allocation shift or failure.

**G4.** Supervised State will need the [3% local target](runtime-runbook.md#decision-rules) and a repeatable decrease in host bytes. Check Slotmap independently, with scanner and pricing controls. Verify State sum 8,386,560 and final alias value 4,096. Slotmap must sum to 32,640, reject the first stale key on every cycle, return each removed value and finish empty.

## If another copy dominates

* **Actual edits.** In `merge_checked_with_values`, start each lane borrowed. Allocate one mutable vector on that lane's first insertion and reuse it for later edits. Look up the opposite lane in the current merged state. Preserve type-before-value order, duplicate handling, `Self` last and first conflict. Freeze the result once. An untouched lane may still need one copy for the owned return. Measure those separately. Leave `merge_case_bindings` unchanged.
* **Specialization hits.** For the projected caller only, split the existing [heap-validated lookup](../../../../../../telos-core/src/typing/runtime_conformance.rs#L348) from owned result materialization. Carry the returned ID to a short read of both arena entries. A miss will run the existing producer once. If the borrow would cross mutable typing work, acquire the owned payload at that point. Preserve specialization edge checks, missing-ID diagnostics and other callers' contracts. One qualifying hit should lose one owned environment clone.
* **Recipes.** Trace the actual recipe to its owner first. `invoke_at` already accepts a borrow. Remove only a demonstrated earlier copy whose immutable callable outlives the use. Keep [parent validation](../../../../../../telos-core/src/vm/dispatch.rs#L4107) before empty and closed shortcuts, the binding epoch, template instantiation and value classification. If the copy protects against a movable heap edge or reentry, leave it in place.

Each branch will restart at G1 with a separate diff, a count prediction and the same adverse cases. A new binding authority or a lifetime extension will require [consultation](../../../../../agents/shared-consultation-escalation-protocol.md).
