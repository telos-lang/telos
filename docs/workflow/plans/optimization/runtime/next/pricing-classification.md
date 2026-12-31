# Pricing method classification

[Rank 3](layout-decision.md#ranked-work) · [Historical cost targets](layout-decision.md#cost-targets-from-the-two-sessions) · [Existing investigation](calls.md#experiment-a-separate-fixed-metadata-from-receiver-evidence)

**First candidate.** The runtime typing owner will remove one redundant method, pool and record lookup within `method_requires_runtime_environment`. Subsequent activation inquiries will stay intact. This change will retain zero bytes between calls. It can proceed independently of the layout decision. Persistent classification facts will require a separate measurement and patch.

## T1. Count the three callers

Start a fresh comparison from [the frozen baseline](runtime-runbook.md#freeze-priority-1). Use the same seven guests and both policies. Supervised stress will be primary. Enterprise will check the second scale, fiscal a different consumer and State the expected lower-volume case. Report generic dispatch separately. Its 38,235 counted checks per invocation all returned false in the archived probes.

| Actual call site | When the predicate runs | What must remain live |
|---|---|---|
| [Checked proxy route](../../../../../../telos-core/src/vm/send.rs#L1157) | After arm selection, if the incoming type environment is empty. Uses the selected arm and stack receiver. | Surface receiver construction, new signature inquiry, arm generics, access and checked result. This site does not write the two ordinary send counters. |
| [Both environments empty](../../../../../../telos-core/src/vm/send.rs#L1468) | After alias resolution on a checked site, source closure or required Tuple native. | `receiver_type_for_method_activation`, standalone signature inquiry, inference or lazy installation and specialization, caller and constructor evidence, then conditional resolution. |
| [Projected activation](../../../../../../telos-core/src/vm/send.rs#L1536) | The same site conditions apply when at least one environment is nonempty. | Receiver specialization, projected lookup, Tuple covariance and checked merge. No second standalone signature inquiry here. |

The [checked safe Tuple and selected-default branches](../../../../../../telos-core/src/vm/send.rs#L1443) can bypass these ordinary sites. Count each bypass separately before interpreting zeros. Leave the existing [counter writers](../../../../../../telos-core/src/vm/send.rs#L1462) unchanged.

In the disposable copy, tag each call with the caller and record the first deciding reason from [the predicate](../../../../../../telos-core/src/typing/runtime_conformance.rs#L2360). Count actual method lookups, originating pool reads, callable-record reads, signature tests, kind and parameter probes, declaration metadata searches, retained-type and constructor reads, identity projections, snapshot probes, inherent contexts and trait checks. Separate nested signature calls from standalone inquiries after receiver construction. Never run an extra search just to obtain a label.

Produce `classification.csv` grouped by row, policy, phase, caller, installed pool, record, owner kind and reason. Keep unresolved lookups in their own rows. Preserve the writer history for [late binding and replacement](layout-authority.md#writer-and-lifetime-ledger). Record positive and negative answers separately from the number of subsequent conformance resolver entries.

**G1.** Require `empty calls + projected calls = send.environment_checks` and the corresponding true answers to equal `send.environment_required`. Total predicate calls will also include the proxy site. Require `calls = missing method + missing pool + missing record + valid records`. Count the valid subset on each guest. Compare measured cost of the repeated reads with the [3% reference scale](layout-decision.md#cost-targets-from-the-two-sessions). If the compiler already removes the extra work or the cost cannot justify a trial, keep that finding and evaluate the [definition search](#t4-conditional-definition-facts) separately.

## T2. Share one immutable read

The production diff for the local change will stay in [`typing/runtime_conformance.rs`](../../../../../../telos-core/src/typing/runtime_conformance.rs#L2322) and its focused tests.

1. Extract the part beginning at `record.generic_signature` into a private pure helper accepting `&SemanticMetadataBundle` and `&CallableSemanticRecord` from [the same pool](../../../../../../telos-type-meta/src/bundle.rs#L73). Borrow the [record](../../../../../../telos-type-meta/src/declaration.rs#L225) in place. Do not clone, allocate an index or scan anything earlier.
2. Keep `callable_signature_requires_runtime_environment(vm, leaf_method)` as the crate-visible entry for independent queries. Keep its three lookups and early false results. Delegate only after it has both borrows.
3. In `method_requires_runtime_environment` perform the existing first three lookups once. Pass `&loaded.bundle` and `record` to the helper. Leave the original owner match and receiver short circuits in order.
4. Leave [the second proxy inquiry](../../../../../../telos-core/src/vm/send.rs#L1160) and [the dynamic inquiry](../../../../../../telos-core/src/vm/send.rs#L1472) in place. Both follow mutable receiver work. Never carry these borrows, a Boolean result or a resolved leaf through that boundary. Keep [monomorphic specialization](../../../../../../telos-core/src/typing/runtime_conformance.rs#L2281) independent.

| First decisive input | Required behavior |
|---|---|
| Missing method, pool or record | Both existing entry points will return false without looking deeper. |
| No signature | The signature answer will be false. The outer predicate will still examine the owner. |
| Invalid signature index or nonempty constraints | Return true, even with no parameters or executable slots. |
| Parameter not found, invalid kind index or any non-row kind | Return true. Keep the first matching parameter and short-circuit order. |
| No parameters or exclusively unconstrained `Row` and `RecordRow` | Signature answer false. Continue the outer owner decision. |
| Ordinary declaration with generic signature in its metadata | Return true before unwrapping the receiver. Missing metadata falls through. |
| Retained runtime type or nonempty constructor evidence after existential unwrapping | Return true in that order. Keep the short circuit on a retained type. |
| Remaining ordinary declaration | Project its ID and run the [definition-first search](../../../../../../telos-core/src/typing/runtime_conformance.rs#L100). An inherent body context or instance trait surface requires an environment. Preserve false on the other paths. |
| Variant, conformance or synthetic module after a negative signature test | Variant and conformance return true. Synthetic module returns false. |

**Predicted change.** Let `V` be valid outer records. The enabled diagnostic should remove exactly `V` nested method reads, `V` originating pool reads and `V` record reads. A missing row saves nothing. The number of signature evaluations will remain identical. Searches for owner metadata, receiver evidence, identity, snapshots and witnesses will also remain identical. Count reads by source operation. An inlined machine-code load need not match a source-level count.

## T3. Check equivalence and timing

Use an isolated shadow copy. Retain the original predicate and signature function as diagnostic oracles. Compare both decisions, branch reasons and actual short-circuit order on the same immutable inputs. Record the two executions separately and let the original decide. No diagnostic will execute activation or guest effects twice.

| Future regression | Fixture and observation |
|---|---|
| `classification_signature_rows` | Adapt the [existing fixture](../../../../../../telos-core/src/typing/runtime_conformance.rs#L2508) in a library test. Use one pool per metadata mutation. Cover every signature row above, a mixed parameter list and a constrained row. Test malformed indices only in isolated metadata. Portable loading must still reject invalid artifacts. |
| `classification_owner_and_receiver` | Alternate unwrapped, existential, retained, empty and nonempty constructor evidence for one leaf. Include generic owners, variants, conformance methods, synthetic owners and both dispatch sides. Assert the first reason and which reads were skipped. |
| `classification_rebind` | Begin with no association. [Bind on demand](../../../../../../telos-core/src/vm/dispatch.rs#L3497), repeat the consistent insert, reject a conflict, then remove and replace through the [method index](../../../../../../telos-core/src/typing/side_table.rs#L20). Check the new reference and proxy return override independently. |
| `classification_selection` | Extend the [competing pools fixture](../../../../../../telos-core/src/typing/runtime_conformance.rs#L2599). Supply a preferred signature, newer defining pool, a still newer signature and an aggregate. Change only the ambient projection when no stable mapping exists. The predicate must choose its original pool, even if completion selects the aggregate. |
| `classification_callers` | In core tests exercise a selected proxy arm, bare dynamic send, projected call, selected trait default and checked Tuple operation. Assert result and failure location, effective environment, captured implementation and checked return. Use observer evidence to prove each intended branch ran. |

**G2 and G3.** Any discrepancy will stop use and preserve the [first failure](runtime-correctness.md#shadow-contract). A clean shadow must exercise each caller through a guest or focused fixture. Enabled runs must meet the exact read deltas and preserve VM, site, heap, activation and control observations. **G4** will apply the [two-session local rule](runtime-runbook.md#decision-rules). If the signal is too small, report the read reduction separately and leave the baseline unchanged.

## T4. Conditional definition facts

A separate trial will be justified only if the definition search still dominates and enough queries will hit after invalidation. Replay this policy on the diagnostic records **before** adding storage. Use an accepted local patch as the baseline if it passed independently. Otherwise compare with Priority 1. The [earlier objective](calls.md#distinguish-classification-from-evidence-completion) of eliminating all projection work remains open. This narrower trial will reproject the full ID.

1. Model preparation only at the [successful end of package installation](../../../../../../telos-core/src/modules/package_executable.rs#L1709) after executable and module routes are installed. Use [installed pools](../../../../../../telos-core/src/typing/registry.rs#L312) in reverse order and callable record order within a pool. Stop at 64 accepted records or 64 KiB charged per registry. Count every inspected and unused row. Later packages may discard the whole preparation. Include all such work in first-result cost.
2. Admit ordinary declaration records only. Require a registered [stable-to-runtime module](../../../../../../telos-core/src/typing/registry.rs#L528) and matching reverse mapping, a complete projected ID, a matching actual definition found by the original predicate's preferred-then-newest search, and valid referenced signature and owner metadata. An unresolved, malformed, signature-only or scope-dependent row will stay live. Do not force a lazy method association.
3. Use one fixed table keyed by `(pool, record, full CallableId)` under this registry's uninterrupted lifetime. Reuse the [budget and retirement discipline](layout-retention.md#t21-set-the-lifetime) in a separate comparison, including a cold clone. Include facts, buckets and owned keys in the smaller allowance. Collisions and unpriced payloads will decline. Keep the defining view ordinal, inherent-context presence and instance trait flag. A present definition with both flags false may qualify. Missing authority will never supply a negative fact.
4. Keep signature, owner and receiver tests live through the original short circuits. Only at the existing [projection point](../../../../../../telos-core/src/typing/runtime_conformance.rs#L2389) will the owner check the current mapping and probe by the freshly projected ID and actual reference. A miss will run the existing definition-first search with that same ID. A hit will replace only the search and final flag reads. No `&VM` path will install, mutate or refresh facts. This ordering avoids introducing a new identity conversion on an early return.
5. Compare against the original on every hit in shadow, including a later stronger definition, dropped association, alias change, scope change, proxy override and old captured world. Measure removed searches only on hits that would actually have searched. Charge the extra mapping check, full-key comparison and cold preparation. A zero-hit table, retained receiver, stale negative answer, extra common-path search, excessive setup or failure of the independent [10% rule](runtime-runbook.md#decision-rules) will end the storage trial.

## Future command sequence

These commands will use a fresh root for this experiment. First run [Freeze Priority 1](runtime-runbook.md#freeze-priority-1). Load just the function definitions under [Independent observers](runtime-runbook.md#independent-observers), including `build_runtime_observers`. Skip the layout launches. The future `classification.patch` will contain only instrumentation, `comparison.patch` the diagnostic comparison plus tests, and `candidate.patch` the isolated production change plus tests. Save all three in `$W/patches` as they become ready. No experiment will apply one on top of another.

```sh
prepare_layout_copy classification
build_layout_observer classification > "$W/classification/build.txt" 2>&1
observe_runtime_rows classification census classifier
build_runtime_observers before "$W/source" > "$W/observers-before.txt" 2>&1
```

After G1, run the following focused checks from the worktree root. The [original library runner](priority-1/focused.sh) will select the new `runtime_conformance::tests::classification_*` fixtures along with existing tests. Check the names of all five new cases in the logs. If a filter returns zero or fixtures are missing, stop and correct the selection.

```sh
check_classification_copy() (
    dest="$W/$1"
    export CARGO_TARGET_DIR="$dest/target"
    python3 -B "$dest/test-inputs.py" stage
    cmp "$N/priority-1/test-includes.txt" "$dest/test-includes.txt"
    sh "$dest/focused.sh" lib > "$dest/lib.txt" 2>&1
    sh "$dest/focused.sh" core > "$dest/core.txt" 2>&1
    (
        cd "$dest/source"
        export TELOS_UNIVERSE_ARTIFACT="$CARGO_TARGET_DIR/test-universe.telosc"
        export TELOS_UNIVERSE_STATE="$CARGO_TARGET_DIR/test-universe-state"
        export TELOS_UNIVERSE_ARTIFACT_STRICT=0 CARGO_INCREMENTAL=0
        cargo test --offline --locked -p telos-core --lib -- --test-threads=1 \
            exact_method_metadata_registration_is_idempotent_and_conflict_safe \
            bilateral_dispatch_world_lease_pins_one_world_until_the_operation_ends \
            universe_callable_metadata_can_be_rebound_on_demand_before_bulk_sweep \
            > "$dest/binding.txt" 2>&1
        cargo test --offline --locked -p telos-core --test core -- --test-threads=1 \
            classification_callers generic_trait_default_dispatches_nested_abstract_method_calls \
            conditional_operator_decline_preserves_reflected_fallback \
            symbolic_multi_arm_transforming_proxy_preserves_arm_contracts_layouts_and_stacks \
            symbolic_and_generic_proxy_survives_multi_package_source_free_loading \
            tuple_v47_checked_pack_forwarding_survives_source_free_package \
            > "$dest/activation.txt" 2>&1
    )
    python3 -B "$dest/test-inputs.py" remove
    grep -hE '^test .* \.\.\. ok$|^test result:' "$dest/"*.txt
)
prepare_layout_copy comparison
check_classification_copy comparison
build_layout_observer comparison > "$W/comparison/build.txt" 2>&1
observe_runtime_rows comparison off classifier
observe_runtime_rows comparison shadow classifier
```

Review G2 before enabling. The observer will report original and candidate read counts separately in shadow. Always compare guest behavior across the same policy. After enabling, compare the extracted code with the diagnostic candidate and check that the release patch contains no observer.

```sh
observe_runtime_rows comparison enabled classifier
prepare_layout_copy candidate
check_classification_copy candidate
build_runtime_observers after "$W/candidate/source" > "$W/observers-after.txt" 2>&1
```

Only a G3 pass will lead to [release admission](runtime-runbook.md#release-builds-and-admission), two quiet sessions and resource accounting. A storage trial, if selected, will start again with a separate root, a new comparator manifest, fresh profiles and its own tests for preparation, caps, invalidation and teardown.
