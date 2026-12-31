# Priority 7. Prepare positional shape for an exact Family

[Dispatch and Family owner](../../../../tasks/open/opt.runtime.dispatch-route-and-family-execution.md) · [Earlier proposal](calls.md#if-live-family-activation-dominates) · [Future commands](runtime-trials.md#run-one-trial)

**First candidate.** Prepare the positional count once for a plain, acquired, exact method Family with no labels. Leave the receiver, callable lookup, authority and world entirely live. This is independent of [Slotmap cache width](slotmap-dispatch.md). No common patch or combined timing result.

## T1. Measure acquisition separately

[`priceBatch`](../../../../../../examples/ecom/src/stress.telos#L8) acquires `&policy.apply(_)` before the loop. Both [Priority 1 policies](priority-1/differential.jsonl) record 100,000 exact live activations, selector decodes and acquired activations per stress entry. Exact method lookup ran 100,001 times. Enterprise gives 10,000 and 10,001 respectively. The extra lookup is consistent with acquisition. Verify its caller before attributing it.

In the disposable `family` observer, assign an allocation serial per live Family. Track creation path, selector, successful acquisitions, activation count, shape category, restriction, acquisition origin and actual dispatch path. Release diagnostic associations with the family. Never keep an object alive to count reuse.

| Region | Measure independently |
|---|---|
| [`MakeFamily`](../../../../../../telos-core/src/vm/dispatch.rs#L5052) and [acquisition](../../../../../../telos-core/src/vm/send.rs#L3155) | Selector source, capture, access check, authority grant, construction cost and zero-use objects. Include conditional, bound, static, trait and pattern constructors as separate populations. |
| [Entry and shape](../../../../../../telos-core/src/vm/send.rs#L3482) | Argument-window checks, object clone, [selector decoding](../../../../../../telos-core/src/method/mod.rs#L237), counting positionals, ordered label interning, setter lane and kind validation. Record actual allocations per region. An empty label vector may allocate nothing. |
| [Acquired dispatch](../../../../../../telos-core/src/vm/send.rs#L3777) | Temporary roots, access checks, captured-world lookup, conditional override, witness refresh, recipe handling, chosen implementation and outcome. Label acquisition lookups separately from activation lookups. |

Emit `families.csv` by guest, policy, phase, constructor, shape, first decline and calls per allocation. Reconcile `exact_live_family_activation`, `exact_family_selector_decode`, `acquired_family_activation` and `exact_family_method_lookup`. Keep pattern, associated, unbound and frozen activations separate. Verify which constructor the pricing executable actually uses.

**G1.** Forecast saved decode and shape time minus preparation for every acquisition, including unused objects, plus the guard and object-copy cost on every invocation. At the repeat supervised stress scale, reaching 10% from 100,000 eligible calls would require about 1.49 µs net per call. If lookup or witness work accounts for most of the cost and shape alone cannot qualify, stop at attribution. Do not turn that outcome into a method cache.

## T2. Prepare only the demonstrated form

1. The VM owner will add one optional inline positional count to the immutable [`FamilyObject`](../../../../../../telos-core/src/heap/object.rs#L271). The proposed bound is one `Option<u16>`, with no label vector, extra Arc, heap edge, method, binding or captured world. Measure object padding, allocation size and the additional copy in the activation clone. Do not change `Value` or the [acquisition grant](../../../../../../telos-core/src/heap/object.rs#L357).
2. Initialize the field as absent on every path first. Inventory [ordinary, conditional, acquired and unbound constructors](../../../../../../telos-core/src/vm/dispatch.rs#L5052), binding in [`send.rs`](../../../../../../telos-core/src/vm/send.rs#L2425), [static materialization](../../../../../../telos-core/src/modules/static_constant.rs#L181), trait-derived values, restriction and copies. A transformed value whose selector or authority differs must lose eligibility. Keep the original spec for reflection.
3. For the verified plain ordinary constructor only, prepare after successful acquisition and before allocation. Require exact matching authority, no conditional entries, no restrictions or trait or pattern evidence. Decode through the current owner. Accept only `SignatureKind::Method` with all slots positional and a representable exact count. Use the full slot length. The [decoder](../../../../../../telos-core/src/method/mod.rs#L252) can saturate a kind's arity. Decline any truncation, malformed input or missing proof. Do not intern new names or introduce a new acquisition error.
4. Keep the existing entry-window validation, setter presence, accessor checks, type errors, family clone and empty-scope rejection in order. At the exact selector arm, require the unchanged spec and matching grant, the plain form, method invocation, same positional count and no supplied labels. A match may reuse the existing selector symbol. All other cases will run the old decoder and checks, including error formatting with the original base name.
5. Rejoin before domain restrictions, exact-authority equality and [temporary rooting](../../../../../../telos-core/src/vm/send.rs#L3723). Always use the invocation's current capture, acquire the live implementation, honor the original viewer and real native caller, refresh evidence and truncate roots on success or error. A missing acquired target must still fail without DNU. Leave setter and subscript value lanes, patterns, aliases, conditional and trait grants on the original path.

If preparation requires new interned symbols, changes the first observable error or depends on a live method, abandon this slice. A labelled shape would need its own evidence and memory limit. The exact price input needs no such extension.

## T3. Prove the boundary

In shadow, compute the proposed decision without changing the stack. Let the original shape checks run once. Compare admitted selector, rejection kind and message, caller range and argument layout. Observe the actual subsequent target, authority, witness and return. Never invoke a Family twice. In enabled mode keep separate counters for preparation decodes and activation decodes.

| Proposed regression | Required evidence |
|---|---|
| `family_shape_positional` in [Family runtime tests](../../../../../../telos-core/tests/core/execution/family_runtime.rs#L278) | Zero, one and multiple positionals, wrong kind, extra label, swapped labels, missing argument, setter RHS and labelled subscript. Only qualified methods hit. Failures retain order, window, message and source. |
| `family_shape_lifetime` in [VM tests](../../../../../../telos-core/src/vm/send.rs#L5296) | Acquire once, collect between calls, replace a public method and change an unrelated binding. Compare an old captured operation, a live Family and a frozen method. Check temporary roots on a throw. |
| `family_shape_authority` in [execution tests](../../../../../../telos-core/tests/core/execution/family_runtime.rs#L130) | Private grant after escape, unauthorized acquisition, narrowed scope, conditional subclass, stale assumed evidence, detached replacement, native gateway and source-denied provider. No authority may be borrowed from a different caller. |

**G2 through G4.** For `H` successful uses expect `H` fewer activation decodes and one preparation decode per attempted eligible acquisition. Charge cold attempts even on zero-use objects. All live lookup, activation, control, frame and guest-object counts must match. Require real fallback and real hit witnesses. Check the separate assertion windows for enterprise and stress totals of 9,405,000 and 94,050,000 minor units. The timed functions themselves discard the totals.

Apply the [10% gate](runtime-runbook.md#decision-rules) on supervised stress. Check enterprise and an independent exact positional method consumer, with one-use, many-use, wrong-shape and replacement cases. The seven-row suite alone has no independent high-volume Family guest. Keep that part of qualification open until the separate consumer is measured. Reject retained growth, a changed implementation after replacement, missing viewer checks or payback beyond observed reuse.
