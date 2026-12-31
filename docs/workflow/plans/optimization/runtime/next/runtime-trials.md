# Implementing Priorities 4–8

[Ranked work](layout-decision.md#ranked-work) · [Measurement runbook](runtime-runbook.md) · [Correctness matrix](runtime-correctness.md) · [Separate admission work](runtime-alternatives.md#separate-admission-work)

**Start with [Priority 4, T1](generic-call-entry.md#t1-attribute-host-bytes).** Locate the host bytes that survive closed binding reuse. Count actual unchanged projected merges before deciding whether to patch that path. No trial here has started. The commands below describe future work after authorization.

| Priority | `TRIAL` | First measurement | Condition for a production candidate |
|---|---|---|---|
| 4 | [`entry`](generic-call-entry.md) | State and Slotmap copies per owner and branch | A measured copy can disappear without extending a borrow or changing evidence. |
| 5 | [`receiver`](scanner-receivers.md) | Whole exact-case descriptor copies on short and long scans | A shorter borrow preserves the same owner, selector, enclosing type and overlay writes. |
| 6 | [`getter`](getter-projection.md) | Unrestricted getter pushes with verified provenance after pricing classification | One direct path proves eligibility before effects. All observed frames remain ordinary. |
| 7 | [`slots`](slotmap-dispatch.md) | Stable two-class alternation at one physical cache | Replaying the current cache is exact and one displaced entry pays for its lookup and retention. |
| 7 | [`family`](family-activation.md) | Repeated positional decoding versus cold preparation | A count alone can save work while every activation still looks up the live method. |
| 8 | [`plans`](interpreter-trials.md) | Plan loads before certain denial | The earlier check leaves permitted execution and exact service points unchanged. |
| 8 | [`pair`](interpreter-trials.md#independent-follow-up-one-store-and-pop-pair) | Eligible store and pop pairs in unrestricted execution | One dispatch per proven pair pays for preparation and storage. |
| 8 | [`products`](allocation-trials.md#product-materialization) | Product sites, whole-value uses and surviving objects | A compiler proof can eliminate one immutable alias materialization. |
| 8 | [`budget`](allocation-trials.md#allocation-limited-execution) | Full traversals on allocation-limit retries | The just-collected estimate is exact through the next check. |
| 8 | [`numeric`](numeric-trials.md) | Operand work inside successful arithmetic | The optimized executable still repeats a removable checked calculation. |

The rank sets the investigation order. Each row has an independent stop decision. Recount after an accepted predecessor changes the baseline. Keep the two Priority 7 experiments separate. Each Priority 8 experiment needs a fresh profile showing the cost still matters. The [original exclusions](planner-handoff.md#scope-and-stopping-point) continue to apply.

**Fixed constraints.** Keep the same semantic evidence, method selection, access checks, roots and execution policy. A declined optimization must reach the existing path before effects. Preserve the public artifacts and instruction identities except for the separately qualified compiler output in `products`.

**Verify first.** Check the named writers, imports, mutation points and test targets against the chosen source. Line links refer to the working tree at planning time. Private helper names and file splits may follow mechanical changes. If ownership, lifetime or observable behavior differs, stop the affected experiment and use the [consultation protocol](../../../../../agents/shared-consultation-escalation-protocol.md).

## Run one trial

Start a fresh shell in the requested checkout. Follow [Freeze Priority 1](runtime-runbook.md#freeze-priority-1) once. On drift use its new-series instructions. In `$W/decision.md`, record the Git branch and uncommitted changes. Name the selected mechanism, primary workload, policies, controls and cost target. For a historical replay inspect the same owners in `$W/source`. A previous experiment's binaries and modified source are unsuitable as a new baseline.

Load just the function definitions `prepare_layout_copy`, `build_layout_observer`, `observe_runtime_rows` from [Independent observers](runtime-runbook.md#independent-observers) and `build_runtime_observers` from [Other diagnostic builds](runtime-runbook.md#other-diagnostic-builds). Skip the example launches there. Use the same shell with `set -eu`. Keep driver changes in the scratch directory for this trial.

```sh
export TRIAL=entry
case "$TRIAL" in
    entry|receiver|getter|slots|family|plans|pair|products|budget|numeric) ;;
    *) exit 2 ;;
esac
printf '%s\n' "$TRIAL" > "$W/trial.txt"
```

**G1. Measure the opportunity.** Implement the selected observer as `$W/patches/probe.patch` against the frozen source. For `slots` include the offline replay in the G1 decision before building a second cache entry. For `pair` count candidate pairs before allocating any bitset. Keep all probes out of production. The patch will read `TELOS_TRIAL_NAME`, `TELOS_TRIAL_MODE` and `TELOS_TRIAL_OUTPUT`. Reject unknown combinations. Write detailed files beneath that output directory with row, policy, phase, iteration and event order. The driver provides a separate directory per row and policy. Keep three warmups distinct from the five measured entries.

Emit exactly one line on stderr starting with `[trial-probe] ` followed by JSON. Include `trial`, `mode`, `iterations`, `events`, `eligible`, `applied`, `divergences` and `overflow`. Count visits to the chosen site, then the subset meeting the proposed guards and the subset actually changed. For `products` count visits at the original binding, even when emission removes the constructor. Keep static decisions separate. Use one event per activation, receiver query, generated call, cache probe, Family call, dispatch head, candidate pair, product binding, budget check or numeric attempt, according to the trial. Mark unknown eligibility explicitly in the census file. No estimated opportunity can pass G1 with unclassified primary events. Save failed attempts, including incomplete files.

```sh
prepare_layout_copy probe
build_layout_observer probe > "$W/probe/build.txt" 2>&1
observe_runtime_rows probe census trial
observe_runtime_rows probe cost trial
build_runtime_observers before "$W/source" > "$W/observers-before.txt" 2>&1
```

For memory claims also run `observe_runtime_rows probe allocation trial` using the [allocation protocol](#host-and-guest-allocation). Use a separate allocation pass for `entry`, `receiver`, `products` and any proposed storage. For `budget` use the [separate limited run](#when-the-comparator-must-change) for exposure. The seven rows are controls there.

Use [the sampler and histogram procedure](runtime-runbook.md#other-diagnostic-builds) with regions for this mechanism. For `cost` collect calibrated exclusive intervals, an empty probe of the same shape and a count of nested calls. Cross-check against uninstrumented stacks. Report costs per measured entry. Project removable work minus guards on **all** visits, extra setup and retirement over the observed lifetime. If the estimated saving falls short of the [target](runtime-runbook.md#decision-rules), save the census and stop.

**G2. Compare without changing behavior.** If G1 qualifies, implement the proposed change and focused tests in `$W/patches/comparison.patch`, independently applicable to the same baseline. Include the observer. Load [the focused runner below](#focused-checks) before this block. For `products` compare proposed and actual compiler decisions without publishing the proposed change yet.

```sh
prepare_layout_copy comparison
check_trial_copy comparison > "$W/comparison/focused.txt" 2>&1
build_layout_observer comparison > "$W/comparison/build.txt" 2>&1
observe_runtime_rows comparison off trial
observe_runtime_rows comparison shadow trial
```

In `off` run the original operation. In `shadow` predict the decision from the same inputs, execute the original effect once and compare. Use paired fresh contexts for comparisons that would otherwise write, intern, call guest code, collect or change the selected world twice. Save the first discrepancy with source, IP, pre-state, prediction, result and policy. A mismatch, dropped event or missing positive or refusal witness blocks enabling. Confirm expected zero exposure on controls separately.

**G3. Enable one change.** Write the predicted differences by counter and policy before running this step. For a changed compiler output follow the [per-arm instructions](#when-the-comparator-must-change) first.

```sh
observe_runtime_rows comparison enabled trial
```

Reconcile all 14 rows with the original and shadow results. Use [the normalization rules](priority-1/observations.py) and the per-trial equations. Preserve the raw integers. Include errors, fallback, frame depth, control termination and recovery in focused comparisons. For trials with an allocation pass, compare the [two behaviors with allocation capture](#host-and-guest-allocation). Keep allocator tooling out of release binaries.

Once those checks agree, extract `$W/patches/candidate.patch` with just production changes and tests. It must apply directly to the baseline. Remove all experiment switches, counters added for the experiment and shadow machinery. Preserve normal instrumentation. Confirm that the selected production branch and fallback match the tested enabled branch.

```sh
prepare_layout_copy candidate
check_trial_copy candidate > "$W/candidate/focused.txt" 2>&1
build_runtime_observers after "$W/candidate/source" > "$W/observers-after.txt" 2>&1
```

**G4. Qualify or stop.** Repeat the separate profile and histogram checks. Follow [Release builds and admission](runtime-runbook.md#release-builds-and-admission), [Two quiet sessions](runtime-runbook.md#two-quiet-sessions) and [Resource accounting](runtime-runbook.md#resource-accounting). Apply the 3% local rule to `entry`, `receiver`, `plans`, `budget` and `numeric`. Use 10% plus an independent gain for `getter`, `slots`, `family`, `pair` and `products`. Retain every control, scale and stop condition in the selected plan. Report an unresolved gate when the required independent guest is missing.

Record the frozen digests, candidate diff, focused names and results, row and policy totals, predicted versus observed changes, setup and retirement costs, raw paths and decision in the trial record. On rejection keep the prior implementation. Before integration repeat the [destination comparison](runtime-correctness.md#destination-comparison). Unresolved failures and baseline differences stay in the record.

## Focused checks

These are future selectors. Add the named regressions from the chosen page before running them. Keep the tests useful in the standalone candidate without a diagnostic switch. Put private invariants in the library and language or portable behavior in [the core integration tests](../../../../../../telos-core/tests/README.md). For an alternate Priority 4 branch replace the projected-specific positive case with one demonstrating the chosen saving and retain the adverse cases.

Run the commands from the checkout root. The `plans` and `budget` test lists need `runtime-counters` for the wrapper, survivor and deadline checks. All other focused runs use default features so a diagnostic-only marker cannot satisfy a production regression. The runner stages [the existing includes](priority-1/test-inputs.py) in scratch only. Prefer inline fixtures for new cases. If an additional external file is necessary, include it explicitly in both scratch test copies, check its hash, then remove just that temporary copy before the release manifest comparison. A new series will use its own frozen include list.

```sh
check_trial_copy() (
    dest="$W/$1"
    test "$(cat "$W/trial.txt")" = "$TRIAL"
    export CARGO_TARGET_DIR="$dest/target"
    python3 -B "$dest/test-inputs.py" stage
    cmp "$N/priority-1/test-includes.txt" "$dest/test-includes.txt"
    (
        cd "$dest/source"
        export TELOS_UNIVERSE_ARTIFACT="$CARGO_TARGET_DIR/test-universe.telosc"
        export TELOS_UNIVERSE_STATE="$CARGO_TARGET_DIR/test-universe-state"
        export TELOS_UNIVERSE_ARTIFACT_STRICT=0 CARGO_INCREMENTAL=0
        trial_cargo() {
            case "$TRIAL" in
                plans|budget) set -- --features runtime-counters "$@" ;;
            esac
            cargo test --locked --offline -p telos-core "$@"
        }
        trial_tests() {
            suite=$1
            shift
            log="$dest/$TRIAL-$suite.txt"
            case "$suite" in
                lib) trial_cargo --lib -- \
                    --test-threads=1 "$@" > "$log" 2>&1 ;;
                core) trial_cargo --test core -- \
                    --test-threads=1 "$@" > "$log" 2>&1 ;;
                *) exit 2 ;;
            esac
            for selector in "$@"; do
                grep -E "^test (.*::)?${selector} \.\.\. ok$" "$log" || exit 1
            done
        }
        trial_lib() { trial_tests lib "$@"; }
        trial_core() { trial_tests core "$@"; }
        case "$TRIAL" in
            entry)
                trial_lib entry_reuse_coordinates entry_reuse_invalid_refs entry_reuse_projected \
                    call_entry_closed_recipes_reuse_environments_and_validate_parents \
                    runtime_environment_merge_preserves_and_checks_all_coordinates \
                    static_value_and_type_binding_lanes_reject_conflicts \
                    self_environment_merge_requires_exact_application_across_pools \
                    ground_recipe_rejects_erased_arguments_and_unbound_self
                trial_core entry_reuse_reentry \
                    projected_method_activation_completes_receiver_and_method_evidence \
                    value_classified_type_arguments_survive_source_denied_artifact
                ;;
            receiver)
                trial_lib receiver_borrow_owners receiver_borrow_transaction \
                    receiver_self_specialization_preserves_only_exact_receivers \
                    type_transaction_preserves_ids_and_commits_only_new_nodes
                trial_core receiver_borrow_specializations receiver_borrow_portable \
                    enum_variants_sharing_layout_retain_distinct_case_identity \
                    generic_sum_exactness_preserves_phantom_types_and_recursive_payloads \
                    exact_variant_descriptor_survives_source_denied_artifact
                ;;
            getter)
                trial_lib getter_projection_control \
                    armed_probe_attaches_to_the_next_frame_at_the_armed_depth_only \
                    intrinsic_batching_policy_denies_active_execution_control_and_reactor_sources
                trial_core getter_projection_positive getter_projection_denials getter_projection_portable \
                    data_instance_methods_read_components_implicitly \
                    data_and_const_data_getter_references_reify_and_execute_at_runtime \
                    rest_and_getter_surface_reflection_from_artifact pre_cancelled_token_aborts_at_safepoint
                ;;
            slots)
                trial_lib slot_cache_replay slot_cache_world ic_add_method_invalidates ic_override_after_caching \
                    dispatch_world_capture_retains_replaced_exact_binding \
                    inherited_route_alias_relocates_descendant_rank_without_rebinding_source_closure
                trial_core slot_cache_exclusions fused_invoke_shows_shadowed_slot \
                    checked_getlocal_is_not_fused_into_unchecked_invoke_local
                ;;
            family)
                trial_lib family_shape_lifetime \
                    trait_derived_exact_family_observes_live_detached_conformance_replacement \
                    acquired_exact_family_does_not_lend_viewer_authority_to_native_gateways
                trial_core family_shape_positional family_shape_authority \
                    exact_family_activation_observes_replacement_without_freezing_method \
                    family_labeled_subscript_setter_keeps_tuple_and_rhs_lanes_separate \
                    exact_family_retains_private_operation_authority_after_escape
                ;;
            plans)
                trial_lib plan_probe_policy plan_probe_switch \
                    intrinsic_batching_policy_denies_active_execution_control_and_reactor_sources \
                    input_quickening_quickened_error_publishes_intrinsic_logical_ip \
                    input_quickening_all_input_plan_shapes_execute_directly \
                    wrapper_elision_policy_denies_active_execution_control_without_representation_miss
                trial_core plan_probe_recovery infinite_loop_aborts_on_step_budget_and_vm_recovers \
                    expired_deadline_aborts_at_exact_safepoint_and_vm_recovers
                ;;
            pair)
                trial_lib store_pop_pair refuses_to_fuse_a_pair_whose_invoke_is_a_jump_target \
                    moves_checked_call_anchor_to_the_fused_instruction
                trial_core infinite_loop_aborts_on_step_budget_and_vm_recovers \
                    expired_deadline_aborts_at_exact_safepoint_and_vm_recovers
                ;;
            products)
                trial_core product_alias_projection test_data_scalar_replacement_in_function \
                    product_optimizer_rematerialization_preserves_exact_runtime_type \
                    escaped_block_preserves_runtime_type_environment_for_product_materialization
                ;;
            budget)
                trial_lib collection_counters_count_survivors_and_reclaimed_objects_after_reset \
                    ordinary_gc_pending_wins_before_stress_interval
                trial_core budget_retry_estimate allocation_loop_aborts_on_allocation_budget \
                    pre_cancelled_token_aborts_at_safepoint deadline_counter_tracks_actual_clock_reads
                ;;
            numeric)
                trial_lib numeric_window_operands \
                    int_mul_miss_preserves_stack_operands_unchanged_for_non_raw_int_values \
                    int_mul_overflow_promotes_directly_without_fallback_and_enforces_bit_limit \
                    complete_int_arithmetic_matches_canonical_kernel_and_normalizes_result \
                    runtime_intrinsic_rejects_malformed_site_operand_mismatch_and_guarded_unconditional
                trial_core numeric_window_errors numeric_window_portable \
                    add_sub_guarded_arithmetic_differential \
                    number_mul_bilateral_dispatch_world_lease_loop_mixed_hit_and_miss \
                    floor_div_and_mod_immediate_and_largeint_differential float_binary_ieee_differential
                ;;
            *) exit 2 ;;
        esac
    )
    python3 -B "$dest/test-inputs.py" remove
)
```

Check the full paths printed for each suffix. If a function has moved or gained parameters, inspect the intended target with `-- --list` and adjust the exact expected names. A name shared by several modules needs review of each match. Missing, ignored or zero-selected cases leave the gate open. Run the smallest failing selector while debugging. No workspace certification follows from this list.

## Host and guest allocation

1. In the diagnostic build, bracket the chosen Rust operation with a small thread-local tag containing the VM, phase, activation, site and branch. Restore the previous tag on every exit, including errors and unwind. Give nested calls their own event numbers. Never hold a registry borrow, VM value or guest handle in the observer. Cross-check a sample of tagged stacks with an independent allocation trace.
2. Use a host allocation trace with allocation, reallocation, free and lifetime events. If using an allocator adapter, preserve the existing allocator and use preallocated records and a recursion guard. No formatting, stack symbolization, allocation or VM calls in the hook. Record failed requests and dropped data separately. Include allocations outside tags. Attribute bytes once to the innermost owner. A successful reallocation retires the old size and acquires the new size, even if the address stays fixed. A failure retains the original allocation.
3. Reconstruct outstanding blocks by address and allocation sequence across phases and threads. Compare acquired minus retired bytes to live change. Track pre-window live blocks separately. Report requested bytes, successful requests, peak, first fill, warm churn, growth after replacement, and bytes remaining after VM drop. An unmatched free, unexplained owner or full buffer prevents a saving claim for that region.
4. Count guest allocations and estimated charges at the heap boundary independently. Record the initiating operation and collection epoch for each object. Separate roots, survivors, reclaimed objects, pauses and termination checks. Do not add guest charges to host totals. A Rust vector backing a guest object may already appear in the host trace.
5. In the comparison build keep the behavior switch and allocation capture independent. Implement `allocation-off` and `allocation-enabled` as additional diagnostic modes when required. Preserve the matching behavior and event schema. Run these after G2, in fresh processes. Compare per-entry counts to `off` and `enabled` before using bytes. Keep process-level peak memory and release timing separate.

```sh
observe_runtime_rows comparison allocation-off trial
observe_runtime_rows comparison allocation-enabled trial
```

## When the comparator must change

* **Different executable output.** The ordinary driver requires byte-for-byte matching units. Run `products` through G2 with original emission. Before G3, create a separate compiler series. Freeze identical sources, registrations, lockfiles, flags and Universe inputs. Produce two clean emissions per arm. Decode the changed units and providers. Review each changed prototype, instruction, slot, jump, source map, proof and dependent digest against the selected transformation. Require reproducibility within each arm and unchanged unrelated records. Validate both artifacts, including fresh source-denied loading and malformed controls. An unexpected difference stops the experiment.
* **Per-arm validation.** Before timing, freeze a reviewed artifact ledger for each compiler arm. In private copies of the observer, [launch driver](priority-1/run.py), [admission checks](priority-1/checks.sh) and analysis, bind each binary to its own ledger. Check every launch against that ledger. Verify that swapping the ledgers fails on the changed row. Hash and retain the adapted drivers. Keep the original equal-input validator intact for the other trials. Record compile and install cost separately from direct execution.
* **Allocation limits.** Use the [budget fixture](allocation-trials.md#allocation-limited-execution) to establish exact retry and recovery outcomes. For timing, build a private driver that admits the fixed program first and times only repeated bounded invocations on an equivalent starting heap. Record the limit, baseline live bytes, collection cadence, retry count and exit per attempt. Measure recoverable runs separately from deliberate termination. Do not compare these times with ordinary Archon rows.
* **Additional consumers and scales.** Freeze a separate manifest for each extra project or size. Require a checked result, registration, input digests, direct window and positive mechanism witness before timing. Keep the same per-policy pairing, order balance, A/A checks and rejection rules. A longer loop over the same program answers a scale question. A second consumer must independently use the mechanism.

Preserve the [existing Ecom subset and package limitations](runtime-alternatives.md#separate-admission-work). A new admission result starts a separate series. A zero-selection package run supplies no acceptance evidence.

## Three counters without positive witnesses

The [coverage ledger](packages/coverage.csv) records no positive example for three counters. Before using a zero from one of these counters to exclude work, add its focused diagnostic fixture. Reset `vm.runtime_counters` after setup and before each invocation, as in the [deadline check](../../../../../../telos-core/tests/core/vm_execution_control.rs#L98). Snapshot immediately after the action. Read both the event and the result.

| Proposed library test | One positive and one control |
|---|---|
| `trial_counter_bound` | Pass one real `Object::BoundMethod` through [callable activation](../../../../../../telos-core/src/vm/send.rs#L2560). Require `callable.bound_method_activation` to increase by one and the captured receiver and binding to supply the result. Invoke a plain closure under the same setup and require zero. An exact Family takes a different branch. |
| `trial_counter_proxy` | Adapt the [symbolic positional proxy](../../../../../../telos-core/tests/core/language/typed_interception.rs#L1181) to one generated intercepting layer with rest metadata and valid raw arguments. Expect one [specialization attempt](../../../../../../telos-core/src/vm/proxy.rs#L1498) and the correct proceed result. Use a fixed-arity non-rest stub for zero. The counter precedes exact selector validation, so also record actual success. |
| `trial_counter_return` | Return through a block to a live home and require one [nonlocal return](../../../../../../telos-core/src/vm/dispatch.rs#L1872), closed upvalues and the correct value. An ordinary return and a stale token must each count zero. The latter must retain `DeadFrameError`. |

Run only the needed filters in the diagnostic copy with its private test Universe. The full set will use the following command when all three exist. Inspect each selected test name. Keep these diagnostics separate from the seven timing inputs.

```sh
(
    cd "$W/probe/source"
    export CARGO_TARGET_DIR="$W/probe/target" CARGO_INCREMENTAL=0
    export TELOS_UNIVERSE_ARTIFACT="$CARGO_TARGET_DIR/test-universe.telosc"
    export TELOS_UNIVERSE_STATE="$CARGO_TARGET_DIR/test-universe-state"
    export TELOS_UNIVERSE_ARTIFACT_STRICT=0
    cargo test --locked --offline -p telos-core --features runtime-counters --lib -- \
        --test-threads=1 trial_counter_bound trial_counter_proxy trial_counter_return
)
```
