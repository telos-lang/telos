# Priority 5. Borrow the exact-case receiver descriptor

[Ranked plan](layout-decision.md#ranked-work) · [Runtime typing owner](../../../../tasks/open/opt.runtime.type-relations-and-membership.md) · [Future commands](runtime-trials.md#run-one-trial)

**Decision.** The first trial will remove the whole `RuntimeVariantDescriptor` clone in `value_receiver_runtime_type`. The owner will continue to construct the exact stable variant and ask the existing overlay for its type. This trial needs no persistent cache, new root, descriptor field or artifact change. It can move ahead of other workload experiments if Priority 2 rules out storage on the scanner.

## T1. Establish the receiver mix

The [post-Priority 1 profiles](priority-1/work.md#scanner-profiles-after-the-change) show receiver construction outside the two typing paths on 148 of 802 supervised stacks and 144 of 805 unrestricted stacks. They do not isolate descriptor cloning. The [short guest](packages/parse-kernel.telos) checks 64 digits and a terminating byte 128 times. This gives 8,320 calls to [`ByteSet.contains`](../../../../../../packages/parse-kernel/src/core/byte_set.telos#L57) on a constant `Range`. Other call paths can also construct receivers.

In a private `receiver` build the observer will emit `receivers.csv` per row, policy, phase, caller and branch.

1. Distinguish [proxy source surfaces](../../../../../../telos-core/src/vm/send.rs#L1096) from actual value reification. Tag other direct callers separately. Record unwrapping, class-object detection, variant lookup, descriptor availability, enum lookup, stable owner source and final fallback. Count a clone when a descriptor is obtained, even if a later lookup fails.
2. Split [runtime variants](../../../../../../telos-core/src/vm/adt.rs#L1088) into immediate singleton, boxed case, native option and Bool paths. Count [specialization](../../../../../../telos-core/src/vm/adt.rs#L1069) as absent, unavailable, mismatched enum or matching enum. Record whether the enclosing type came from `exact_type` or the nominal overlay.
3. Label the [actual overlay interner](../../../../../../telos-core/src/typing/overlay.rs#L413) lookup and insertion. Count nominal and exact nodes separately. Attribute allocation and copy costs to descriptor clone, declaration lookup, owner cloning, selector encoding and new node separately. The interner itself clones a node on insertion. Keep that cost distinct.
4. In the diagnostic only, group repeats by VM, live overlay or transaction, complete semantic variant and enclosing type. Reset local observations when the relevant registry or transaction ends. Record alternating specializations of one variant and different variants sharing a layout. Never use a compact ID from a retired overlay to identify a later type.

**G1.** Reconcile visits with class-object, exact-case and general fallback outcomes. Descriptor clones must equal successful descriptor reads in the original branch. Report the host allocation and exclusive time attributable to that copy. For scale, 3% of the second supervised scan median is about 1.11 ms per entry. At 8,320 qualifying copies this would require about 133 ns net per copy. Use the observed copy count for the actual decision. A profile dominated by selector encoding or other reification work will rule out this explanation.

## T2. Shorten the borrow

Limit the production change to [`typing/runtime_conformance.rs`](../../../../../../telos-core/src/typing/runtime_conformance.rs#L126) and focused tests. Keep the [descriptor registry](../../../../../../telos-core/src/adt.rs#L136) and overlay unchanged.

1. Preserve existential unwrapping and the mapped class-object branch first. A class value must still describe its nominal class. Retain the fallback call to `reify::runtime_type_of_value(vm, unwrapped)` for the original cases.
2. Replace the whole-descriptor `.cloned()` with a scoped immutable read. Fetch the actual variant and its enum by the descriptor's `enum_id`. Copy only the small enum ID and root class handle. Do not use the case's behavior class as the enum root.
3. Resolve the stable owner from the semantic owner module and name through [`declaration_identity`](../../../../../../telos-core/src/typing/registry.rs#L518). If absent, try the existing nominal mapping for that root class. Take one owned stable declaration for the result. Missing variant, enum or owner will fall through without constructing an overlay node.
4. Read the value's current specialization and retain its exact type only when its enum ID matches. Obtain the encoded **case** selector from `case.semantic_id.selector`, including all labels and slot kinds. A local tuple containing the owned `StableVariantRef`, root class and optional exact type will let the descriptor borrow end here. Encoding is independent of the overlay. Preserve its execution only for a successful owner lookup.
5. After all registry borrows end, use the specialization or lazily call [`nominal_overlay`](../../../../../../telos-core/src/typing/inspect.rs#L1129) on the root. Intern the same `ExactCase { variant, enum_type }` through [`overlay.type_ref`](../../../../../../telos-core/src/typing/overlay.rs#L424). Never evaluate the nominal fallback eagerly. Preserve node creation order and typed return checks.

The [mutable descriptor accessor](../../../../../../telos-core/src/adt.rs#L319) and [overlay transactions](../../../../../../telos-core/src/typing/overlay.rs#L432) preclude retaining these borrows across calls. If the proposed split requires a longer-lived reference, stop. Reusing an encoded selector beyond this call would need a separate lifetime, invalidation and memory plan.

## T3. Prove identity and activation

Shadow the read-only portion before publication. Compare old and proposed branch, stable owner, encoded selector, root and optional exact enclosing type. Execute the old publication once. In focused fixtures build two identical initial contexts to compare the whole operation, including node order, misses and rollback. Never intern twice in one live stream. Compare normalized semantic identities across contexts and exact IDs only where the initial arenas are known equal.

| Proposed fixture | Discriminator |
|---|---|
| `receiver_borrow_owners` in [runtime conformance tests](../../../../../../telos-core/src/typing/runtime_conformance.rs#L2632) | Mapped class object, existential around a case, ordinary object, missing descriptor, missing enum, preferred semantic owner, nominal fallback and absent owner. Each branch must preserve the selected type and number of overlay writes. |
| `receiver_borrow_specializations` in [ADT tests](../../../../../../telos-core/tests/core/language/algebraic_data/execution.rs#L240) | Alternate two variants with equal payload layout, then one generic case under two phantom arguments. Include same-spelling cases in distinct modules, native Some, None and Bool. Assert typed dispatch, reflected owner and enclosing arguments. |
| `receiver_borrow_transaction` in [overlay tests](../../../../../../telos-core/src/typing/overlay.rs#L536) | Match, omit or mismatch a specialization. Interleave abandoned and committed type transactions and a collection between calls. No temporary ID can appear in a published type. |
| `receiver_borrow_portable` in [artifact tests](../../../../../../telos-core/tests/core/execution/artifact_side_tables.rs#L464) | Load separate provider and consumer without source, exercise an inherited case method and a proxy source surface, then replace a binding. Preserve the admitted descriptor, exact result and selected method. |

## G2 through G4

A first identity mismatch blocks enabling. For `D` successful descriptor reads, the enabled build should remove exactly `D` whole descriptor clones at this site. Keep owner source, selector encodes, overlay hits and insertions, exact case outcomes, guest allocations and conformance requests unchanged. Compare total host bytes to catch a replacement copy.

The short supervised guest must return sum 8,192. The [6,144-scan guest](packages/profiles/scan/probe.telos) must return 393,216 and will serve as a separate scale. Add the following checks in a separate scratch consumer so the seven timing inputs stay fixed.

| Input to [`Text.takeWhile`](../../../../../../packages/parse-kernel/src/text/scan.telos#L78) | Expected byte result |
|---|---|
| `"!"` from 0 with digits | Success with an empty span and end 0. The corresponding `takeWhile1` call must fail. |
| `"é12!"` from byte 2 with digits | Span 2 through 4, end exclusive. From byte 0 the digit scan ends at 0. |
| `"a9!"` from 0 alternating digit, alpha, alphanumeric union and empty set | Ends 0, 1, 2 and 0. Include a `Bytes` case and short-circuiting union. |
| All digits to the end, offset equal to byte length, offset outside bounds | End at byte length, empty successful span, then the original argument error. |

Apply the [3% local rule](runtime-runbook.md#decision-rules) and check Slotmap's Option-heavy path for exposure independently. Compare both policies. Incorrect identity, changed failure location or extra live bytes reject the patch. A reduction in clones without a repeatable gain earns only structural credit.
