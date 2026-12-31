# Priority 8. Guest allocation and allocation limits

[Heap owner](../../../../tasks/open/opt.heap.guest-allocation-and-collection.md) · [Ecom allocation owner](../../../../tasks/open/opt.heap.ecom-allocation-gc-pressure.md) · [Product investigation](products.md) · [Future commands](runtime-trials.md#run-one-trial)

Run two independent investigations. The first asks where the compiler and VM still materialize products. The second asks whether an allocation-limited run scans the same surviving heap twice. Neither investigation follows from the [host allocations at call entry](generic-call-entry.md). A lower Rust allocation count cannot establish a reduction in guest objects or changes to budget accounting.

## Product materialization

### T1. Trace each guest object to its constructor

In the [Priority 1 reuse windows](priority-1/differential.jsonl), stress allocated 300,003 Data objects per entry and collected 163 times in five entries. Enterprise allocated 30,003 and collected 16 times. Fiscal allocated one Data object per entry and collected zero times. The measured scopes differ. Never subtract one guest's elapsed time from another to estimate an allocation cost.

1. The compiler owner will tag diagnostic [product decisions](../../../../../../telos-core/src/compiler/lib/product_opt.rs#L1107) by function, binding, declaration, instantiated shape, source range and reason. Separate rejected candidates, successful virtual bindings later [materialized](../../../../../../telos-core/src/compiler/lib/product_opt.rs#L1526) and expression temporaries never considered as bindings. Retain already virtual projections as controls.
2. Export a private mapping from executable digest, prototype and logical IP to the compiler decision. Apply the mapping at [`ConstructData`](../../../../../../telos-core/src/vm/dispatch.rs#L6276), recording descriptor, exact owner, construction path and actual component layout. Keep the mapping outside portable artifacts. Record constructors with no mapping explicitly.
3. In [`construct_data_value_from_slice`](../../../../../../telos-core/src/vm/data.rs#L528), distinguish immediate nullary values, failed construction, storage allocation, outer box and successful heap insertion. This path calls `heap.alloc(Object::Data(...))` directly. Instrumenting only `Heap::alloc_data` would miss it. Reconcile all Data insertions, including other paths, with the heap counters.
4. Track generation-safe diagnostic allocation numbers without retaining objects. Observe first use requiring a whole value, including argument, return, mutable assignment, capture, storage, reflection or reentry. Record lifetime through [collection](../../../../../../telos-core/src/heap/mod.rs#L899), reclamation or end of observation. An object lost before the first collection is not automatically eligible for elimination. Only the compiler's use proof can authorize a change.
5. Produce `products.csv` by decision, site, construction path and first whole-value use. Include executions, guest objects, host requested bytes, estimator charge, peak live objects, observed survivors and unmapped events. In `gc.csv` separate root enumeration, marking, side-table retention, sweep, recomputation and cache pruning time. Keep collection intervals and raw pause observations.

### G1. Pick a removable producer

Follow [`priceBatch`](../../../../../../examples/ecom/src/stress.telos#L8), [`DiscountPolicy.apply`](../../../../../../examples/ecom/src/policies.telos) and [`Money.plus`](../../../../../../examples/ecom/src/foundation.telos#L58). Test whether each order accounts for an input sent through a live Family, a discounted result passed onward and a new accumulator used as the next receiver. Report early returns of an input separately. Check the residual batch setup against both scales. These are hypotheses until the constructor mapping closes.

| Dominant evidence | Next action |
|---|---|
| Immutable fixed-shape projection-only aliases still materialize | Identify the first specific lost planner decision and trial the local change below. |
| Whole arguments, returns, live Family or mutable loop state | Keep the boundary. Quantify which stream an independent [calling convention](../../../../tasks/planned/opt.data.inlined-call-scalarization.md) or [mutable-local proposal](../../../../tasks/planned/opt.data.mutable-local-scalarization.md) would have to address. Stop this local trial. |
| Materialized storage or boxing dominates after escape analysis | Attribute physical layout and separately owned bytes. Keep representation changes under the [compact-value owner](../../../../tasks/open/opt.data.compact-immutable-values.md). |
| Unattributed objects or no measurable remaining cost | Finish the [attribution work](../../../../tasks/planned/opt.data.materialization-attribution.md) only. |

### T2. Conditional local compiler change

A compiler patch will require its own authorized comparison. First reduce the reproducer to one immutable alias. If the current optimizer already eliminates the allocation, close this trial. Use the [existing shape builder](../../../../../../telos-core/src/compiler/lib/product_opt.rs#L364), binding IDs and use summary. Require a single dominating initialization, exact fixed owner, identical component map and representation, no capture, reassignment, handler crossing, loop join, witness-dependent access or whole-value consumer.

Carry the existing virtual value through the proven alias. Keep the defining slots live for the alias's full scope. If the alias outlives them, decline. Reuse [`emit_virtual_projection`](../../../../../../telos-core/src/compiler/lib/product_opt.rs#L1502), preserving argument evaluation order and every throw. No second evaluation, new slot convention, extra retained runtime metadata or speculative rematerialization. A later ambiguous use will disqualify the whole binding during planning. Preserve the planner's leaf and slot limits.

Use [`run_inline_with_mode`](../../../../../../telos-core/tests/core/compiler/product_optimization.rs#L15) with optimization disabled, baseline and candidate. Add `product_alias_projection` for nested fields, same spelling under a different owner, lexical shadowing, side-effecting initialization, throwing initializer, escaping capture, mutable alias, generic argument, dynamic read and represented component. Compare exact reflection, evaluation count, failure location, scope cleanup, bytecode size, maximum slots and source-denied execution. No extra roots or dangling slots across collection.

**G2 through G4.** Predict exactly how many executions of the targeted constructor disappear and which component operations replace them. Reconcile new constructor IPs, heap counts, scratch traffic, frame behavior and actual GC differences. Verify resource-limited execution separately. A changed observable budget or termination contract requires consultation. Use the [compiler comparison](runtime-trials.md#when-the-comparator-must-change), with stress primary only when it actually executes the selected optimization. Require the 10% structural-change gate, second scale, independent positive consumer and fiscal control. Any unexplained identity or lifetime difference rejects the patch.

## Allocation-limited execution

### T1. Establish a real budget witness

The [control check](../../../../../../telos-core/src/vm/api.rs#L610) charges the step before allocation accounting. It reads the stored live estimate except every 256th step, when it recomputes. If the delta exceeds the limit it forces GC and recomputes once more. The existing counter is incremented at the periodic refresh only. A zero in the seven guest rows cannot establish the cost of the retry.

Use [`run_source_bounded`](../../../../../../telos-core/tests/core/vm_execution_control.rs#L9) for a separate, explicitly allocation-limited series. Cover four heap shapes in the fixture. Use an idle retained heap, short-lived garbage, a growing then shrinking buffer and a reachable growing collection. Vary retained object count at fixed steps, then steps at fixed live set. Choose thresholds from a baseline trace that produce equality at the limit, a recoverable excess and a terminal excess. Keep those thresholds fixed across arms.

Record `budgets.csv` per actual check and refresh reason. Include step, cancellation or deadline result, limit, baseline, live estimate, saturating delta, retry, post-GC estimate, collection count and termination `used`. Record every full traversal by caller. Time scans independently from collection. Require real post-GC retries before proceeding.

### T2. Remove only an immediately redundant scan

1. Trace [`Heap::collect`](../../../../../../telos-core/src/heap/mod.rs#L959) through [`force_gc`](../../../../../../telos-core/src/vm/gc.rs#L266) to the [retry read](../../../../../../telos-core/src/vm/api.rs#L639). Inspect [weak descriptor pruning](../../../../../../telos-core/src/modules/reflection_cache.rs#L355) and metadata-element pruning. Require every intervening operation to leave the heap population and all [estimated sizes](../../../../../../telos-core/src/heap/mod.rs#L204) unchanged.
2. Shadow by reading `live_estimated_bytes()` immediately after collection and comparing with the existing recomputation on every retry. Let the existing recomputation decide. Test mutable lengths and buffer capacities, retained and dead references, weak caches, stress collection and recovery. A single mismatch blocks reuse.
3. Only after agreement replace that one post-GC refresh with the stored total. Retain the [initial baseline](../../../../../../telos-core/src/vm/api.rs#L588), all periodic refreshes, `saturating_sub`, strict greater-than comparison, forced collection and exact error fields. No new storage, dirty flag, estimator, budget or GC policy. No opportunity if another writer is present.
4. Add `budget_retry_estimate` fixtures for steps 255, 256 and 257, exact threshold, below-baseline shrink, GC recovery and persistent excess. Verify cancellation, exhausted step budget and deadline still win in their [current order](../../../../../../telos-core/src/vm/execution_control.rs#L73). Check the VM after termination.

**G3 and G4.** Expect exactly one fewer full post-GC traversal per over-limit retry. Live totals, collection sequence, periodic counts, first stop step, source and reported limit and usage must agree. Target the 3% local rule on a repeated recoverable-pressure workload with another heap size and a separate consumer. Keep ordinary guests as controls. Report this only as an allocation-limited result. A recurring scan unrelated to the immediate retry requires its own writer inventory and plan.
