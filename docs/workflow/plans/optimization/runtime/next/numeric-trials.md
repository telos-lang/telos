# Priority 8. Isolate remaining numeric execution cost

[Numeric owner](../../../../tasks/open/opt.runtime.numeric-int-float-fast-paths.md) · [Operator selection](../../../../tasks/open/opt.runtime.numeric-operator-specialization.md) · [Previous investigation](interpreter.md#numeric-work-worth-retaining) · [Future commands](runtime-trials.md#run-one-trial)

**Decision.** Measure execution inside already admitted operations. Preserve the selected implementation, carriers, coverage, proof, numeric kernel and ordinary fallback. No evidence here supports enabling unchecked entry, widening arithmetic coverage, changing the integer or Float representation or replacing the generic bilateral operator protocol.

## T1. Find the operation and the path

The [archived Priority 1 probes](priority-1/differential.jsonl) show these supervised attempts per entry. The counters include all intrinsic paths. An operation name alone does not identify its executor, input plan or operand representation.

| Guest | Total attempts | Selected operations | Recorded outcome |
|---|---:|---|---|
| Fiscal | 110,384 | 24,875 adds, 25,250 multiplies, 10,002 floor divisions and 10,255 remainders | All fast hits |
| Stress | 1,200,001 | 300,000 adds, 200,000 multiplies, 100,000 floor divisions and 100,000 remainders | All fast hits |
| State | 16,388 | 12,288 adds | All fast hits |
| Slotmap | 1,544 | 1,026 adds and one `ListLength` | One supervised wrapper denial. The unrestricted wrapper executes directly. |
| Generic dispatch | 16,386 | `BoolNot` only | No numeric exposure in these attempts |

The VM owner will build `numeric.csv` per executable, prototype/IP, policy, phase, operation, shape, executor, coverage and path. Preserve the original site and logical trap IP even on a fused path. Track raw immediate, heap integer, raw Float, wrapped, existential and other operands separately, without converting a value to classify it.

1. Count original [guarded attempts](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1250), [unconditional attempts](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1332), [transformed inputs](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1004) and fused predicates. Count a logical operation once. Reconcile with per-operation totals, including wrapper policy denial, representation miss, successful slow hit, fast hit and thrown error. Count promotion and allocation as attributes of an outcome.
2. Attribute time to site resolution, operand admission, [stack acquisition](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1539), raw-carrier tests, kernel, promotion, publication and cold reconstruction. Separate [complete-domain integer work](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1803) from a miss. Use sampled release stacks and inspect the optimized handler before proposing a source-level reduction.
3. On a genuinely generic hot expression, trace the selected callable, proof, lowering, import and flags to the first unavailable fact. Missing canonical proof will remain a decline. A projection defect will belong to the compiler owner and a new comparison. Do not make a property of one guest authorize an operation.
4. If direct input or fused branches explain the savings, return that evidence to the [interpreter investigation](interpreter-trials.md). An optimization to a stack-only entry cannot claim those calls.

**G1.** Select the largest measured removable cost on a declared workload. For scale, a local patch covering all 24,875 fiscal additions would need about 89 ns per add for 3% of the repeat supervised median. Divide by actual qualifying calls. If the optimized binary already shares the operand calculation or the surviving stack calls are too few, stop.

## T2. Conditional local patch for a guarded binary hit

The proposed first experiment will cover one measured, non-reentrant guarded binary executor, initially `IntAddI64` if the census supports it. Leave the rest of the executor table alone. Before changing code, establish whether the same stack window is recomputed both on entry and on success in the release handler. Reject this slice if the target actually executes only unconditionally or through direct inputs.

1. At [`execute_try_runtime_intrinsic`](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1250) retain the resolved-site lookup, allowed flags, operand count and certified-wrapper policy before touching the stack. Preserve diagnostics and profiling counters. Require the current stack input plan and the selected executor's exact arity.
2. Factor the existing checked operand acquisition into one private helper shared with the ordinary stack path. Compute the operand base and original length once. Copy the two `Value` operands into locals. End all stack borrows before calling the existing [value executor](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L1557). Do not pop either operand or hold a raw pointer.
3. Prove the selected handler cannot reenter, switch frames or change the stack window. Keep the [addition kernel](../../../../../../telos-core/src/primitive/number.rs#L474), bit limit checks and overflow promotion. Confirm allocations preserve the rooted operands until publication. A changed stack length or active frame in shadow is a failure, never grounds to rerun a kernel.
4. On a successful outcome publish once at the validated base and truncate exactly one operand. Preserve hit classification, promotion and allocation counts. On `Miss` leave both original operands in order and take the original jump offset. On an error propagate the original diagnostic once at the logical IP. Never convert a kernel error into a miss. No extra bytes may survive the operation.

Limit the experiment to this operation. Reject a costly new branch, a weaker guard or a version that leaves all loads and checks intact.

## T3. Validate arithmetic and recovery

Compare the proposed operand coordinates and copied values with the originals in shadow. Let the current executor run once. Compare results against the existing generic differential fixtures in separate processes. Preserve exact integer results, normalized carriers and Float bit behavior where observable. Fused and unfused failures must report the same logical instruction.

| Proposed regression | Required cases |
|---|---|
| `numeric_window_operands` in [intrinsic tests](../../../../../../telos-core/src/vm/runtime_intrinsic.rs#L3350) | Underflow, malformed arity, wrong flags, wrong shape, true hit, promotion, heap integer, wrapped and existential miss, invalid direct plan. Preserve the prefix and both operands on a decline. |
| `numeric_window_errors` in [compiler execution tests](../../../../../../telos-core/tests/core/language/compiler/runtime_intrinsics.rs#L319) | Positive and negative boundary arithmetic, cancellation, bit-limit failure, custom and reflected operators, interceptors and side effects on each operand. Check single evaluation and error source. |
| `numeric_window_portable` in [artifact tests](../../../../../../telos-core/tests/core/execution/artifact_side_tables.rs) | Reload an admitted package without source. Compare selected executor and behavior, then independently corrupt required identity, operand count and coverage. Rejection must precede execution. |

Keep floor division and modulo on the [shared signed kernel](../../../../../../telos-type-meta/src/int_kernel.rs#L76). Test both sign combinations, zero, minimum integer divided by minus one and both result limits. Do not share results across expressions without proof about operands, intervening effects and error order. Preserve NaN, signed zero, infinity and unordered comparisons on the Float controls. The [borrowed integer implementation](../../../../../../telos-core/src/primitive/number.rs#L90) already exists. Additional LargeInt work requires a workload with demonstrated slow-lane cost.

**G2 through G4.** Require real hit, miss and error witnesses, unchanged operation, promotion, allocation and fallback counts and zero mismatches. Use supervised fiscal as primary only with measured exposure. Check State and stress, plus generic dispatch and both Slotmap wrapper policies. Apply the [3% local gate](runtime-runbook.md#decision-rules). A uniform fast-hit rate is not a speedup. If no patch qualifies, retain the operation-level evidence and stop.
