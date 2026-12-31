//! Deterministic VM-local runtime attribution counters (`RTO-001`).
//!
//! Compiled out completely unless the `runtime-counters` feature is enabled.
//! Aggregates are VM-local. Diagnostic maps can allocate. Never publish timings from a build with
//! `runtime-counters` enabled.

use std::collections::BTreeMap;

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct SendCounters {
    pub invoke_total: u64,
    pub ic_hit: u64,
    pub ic_miss: u64,
    pub value_class_before_ic: u64,
    pub selector_decode: u64,
    pub layout_build: u64,
    pub send_site_lookup: u64,
    pub rest_lookup: u64,
    pub dnu: u64,
    pub dispatch_world_capture: u64,
    pub call_env_recipe_present: u64,
    pub type_env_materialize: u64,
    pub conformance_env_materialize: u64,
    pub method_activations: u64,
    pub environment_checks: u64,
    pub environment_required: u64,
    pub closed_binding_reuses: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct BilateralCounters {
    pub prefer_reflected: u64,
    pub arm_candidate: u64,
    pub try_invoke_exact: u64,
    pub disarm_candidate: u64,
    pub jump_if_unsupported: u64,
    pub raise_unsupported: u64,
    pub validate_ordering: u64,
    pub outcome_direct: u64,
    pub outcome_reflected: u64,
    pub outcome_fallback: u64,
    pub outcome_exhausted: u64,
    pub outcome_unclassified: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct CallableCounters {
    pub exact_live_family_activation: u64,
    pub pattern_family_activation: u64,
    pub associated_family_activation: u64,
    pub acquired_family_activation: u64,
    pub bound_method_activation: u64,
    pub method_family_activation: u64,
    pub unbound_family_bind: u64,
    pub exact_family_selector_decode: u64,
    pub exact_family_method_lookup: u64,
    pub symbolic_proxy_rest_specialize: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct ProductCounters {
    pub construct_data: u64,
    pub load_singleton: u64,
    pub get_data_component: u64,
    pub get_data_product_slot: u64,
    pub data_classify: u64,
    pub descriptor_lookup: u64,
    pub component_map: u64,
    pub represented_slot_path: u64,
    pub product_storage_load: u64,
    pub data_object_alloc: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct RouteCounters {
    pub route_selections: u64,
    pub route_slot_sorts: std::cell::Cell<u64>,
    pub route_predicate_linear_scans: std::cell::Cell<u64>,
    pub route_plan_fast_hits: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct StringPrimitiveCounters {
    pub borrowed_reads: u64,
    pub input_bytes_copied: u64,
    pub join_list_borrows: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct FrameCounters {
    pub dispatch_iterations: u64,
    pub transform_heads: u64,
    pub denied_observer: u64,
    pub denied_controller: u64,
    pub denied_gc: u64,
    pub denied_reactor: u64,
    pub transforms_applied: u64,
    pub producers_bypassed: u64,
    pub getter_shape_pushes: u64,
    pub getter_shape_checked: u64,
    pub getter_shape_returns: u64,
    pub generated_getter_pushes: u64,
    pub generated_getter_returns: u64,
    pub source_frame_pushes: u64,
    pub source_returns: u64,
    pub native_activations: u64,
    pub native_reentry: u64,
    pub exception_unwinds: u64,
    pub non_local_returns: u64,
    pub fiber_switches: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct SafepointCounters {
    pub check_execution_control_entries: u64,
    pub active_execution_control_entries: u64,
    pub deadline_checks: u64,
    pub refresh_live_estimated_bytes: u64,
    pub service_gc_safepoint: u64,
    pub gc_due_checks: u64,
    pub gc_due: u64,
    pub gc_taken: u64,
    pub reactor_signal_checks: u64,
    pub reactor_try_recv_probes: u64,
    pub reactor_os_polls: u64,
    pub reactor_countdown_polls: u64,
    pub reactor_completions_drained: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct HeapCounters {
    pub total_allocations: u64,
    pub total_estimated_bytes: u64,
    pub data_allocations: u64,
    pub string_allocations: u64,
    pub list_allocations: u64,
    pub closure_allocations: u64,
    pub other_allocations: u64,
    pub data_descriptor_counts: BTreeMap<u32, u64>,
    pub gc_collections: u64,
    pub gc_marked_objects: u64,
    pub gc_swept_objects: u64,
    pub gc_total_ns: u64,
}

impl HeapCounters {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[derive(serde::Serialize, Clone, Debug, Default, Eq, PartialEq)]
pub struct OperationIntrinsicCounters {
    pub attempts: u64,
    pub fast_hits: u64,
    pub slow_lane_hits: u64,
    pub representation_misses: u64,
    pub generic_fallbacks: u64,
    pub overflow_promotions: u64,
    pub allocations: u64,
    pub wrapper_elisions: u64,
    pub wrapper_policy_denials: u64,
    pub branch_fusions: u64,
    pub quickened_sites: u64,
    pub guaranteed_guard_elisions: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default, Eq, PartialEq)]
pub struct RuntimeIntrinsicCounters {
    pub attempts: u64,
    pub fast_hits: u64,
    pub slow_lane_hits: u64,
    pub representation_misses: u64,
    pub generic_fallbacks: u64,
    pub overflow_promotions: u64,
    pub allocations: u64,
    pub wrapper_elisions: u64,
    pub wrapper_policy_denials: u64,
    pub branch_fusions: u64,
    pub quickened_sites: u64,
    pub guaranteed_guard_elisions: u64,
    pub rif_entry_guard_checks: u64,
    pub rif_entry_guard_failures: u64,
    pub rif_entry_guard_authorized_sites: u64,
    pub scratch_reserve_ops: u64,
    pub scratch_release_ops: u64,
    pub by_operation: BTreeMap<&'static str, OperationIntrinsicCounters>,
}

impl RuntimeIntrinsicCounters {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn operation(&self, operation: &'static str) -> Option<&OperationIntrinsicCounters> {
        self.by_operation.get(operation)
    }

    pub fn record_attempt(&mut self, operation: &'static str) {
        self.attempts += 1;
        self.by_operation.entry(operation).or_default().attempts += 1;
    }

    pub fn record_fast_hit(&mut self, operation: &'static str) {
        self.fast_hits += 1;
        self.by_operation.entry(operation).or_default().fast_hits += 1;
    }

    pub fn record_slow_lane_hit(&mut self, operation: &'static str) {
        self.slow_lane_hits += 1;
        self.by_operation.entry(operation).or_default().slow_lane_hits += 1;
    }

    pub fn record_representation_miss(&mut self, operation: &'static str) {
        self.representation_misses += 1;
        self.by_operation.entry(operation).or_default().representation_misses += 1;
    }

    pub fn record_generic_fallback(&mut self, operation: &'static str) {
        self.generic_fallbacks += 1;
        self.by_operation.entry(operation).or_default().generic_fallbacks += 1;
    }

    pub fn record_overflow_promotion(&mut self, operation: &'static str) {
        self.overflow_promotions += 1;
        self.by_operation.entry(operation).or_default().overflow_promotions += 1;
    }

    pub fn record_allocation(&mut self, operation: &'static str) {
        self.allocations += 1;
        self.by_operation.entry(operation).or_default().allocations += 1;
    }

    pub fn record_wrapper_elision(&mut self, operation: &'static str) {
        self.wrapper_elisions += 1;
        self.by_operation.entry(operation).or_default().wrapper_elisions += 1;
    }

    pub fn record_wrapper_policy_denial(&mut self, operation: &'static str) {
        self.wrapper_policy_denials += 1;
        self.by_operation.entry(operation).or_default().wrapper_policy_denials += 1;
    }

    pub fn record_branch_fusion(&mut self, operation: &'static str) {
        self.branch_fusions += 1;
        self.by_operation.entry(operation).or_default().branch_fusions += 1;
    }

    pub fn record_quickened_site(&mut self, operation: &'static str) {
        self.quickened_sites += 1;
        self.by_operation.entry(operation).or_default().quickened_sites += 1;
    }

    pub fn record_guaranteed_guard_elision(&mut self, operation: &'static str) {
        self.guaranteed_guard_elisions += 1;
        self.by_operation.entry(operation).or_default().guaranteed_guard_elisions += 1;
    }

    pub fn record_rif_entry_guard_check(&mut self) {
        self.rif_entry_guard_checks += 1;
    }

    pub fn record_rif_entry_guard_failure(&mut self) {
        self.rif_entry_guard_failures += 1;
    }

    pub fn record_rif_entry_guard_authorized_sites(&mut self, count: u64) {
        self.rif_entry_guard_authorized_sites += count;
    }
}

#[derive(serde::Serialize, Clone, Debug, Default, Eq, PartialEq)]
pub struct TuplePhysicalCounters {
    pub metadata_element_reifications: u64,
    pub virtual_rest_elisions: u64,
    pub virtual_rest_activations: u64,
    pub virtual_rest_forwards: u64,
    pub virtual_rest_materializations: u64,
    pub reflect_tuple_counts: u64,
    pub reflect_tuple_lookups: u64,
    pub dynamic_selector_cache_hits: u64,
    pub dynamic_selector_cache_misses: u64,
    pub tuple_layout_cache_hits: u64,
    pub tuple_pattern_label_hits: u64,
    pub tuple_at_intrinsic_hits: u64,
}

#[derive(serde::Serialize, Clone, Debug, Default)]
pub struct RuntimeCounters {
    pub send: SendCounters,
    pub bilateral: BilateralCounters,
    pub callable: CallableCounters,
    pub product: ProductCounters,
    pub route: RouteCounters,
    pub string: StringPrimitiveCounters,
    pub frame: FrameCounters,
    pub safepoint: SafepointCounters,
    pub runtime_intrinsic: RuntimeIntrinsicCounters,
    pub tuple: TuplePhysicalCounters,
    #[serde(skip)]
    pub(crate) frame_sites: BTreeMap<(Option<crate::heap::ObjRef>, usize, crate::heap::ObjRef), FrameSite>,
}

#[derive(serde::Serialize, Clone, Debug)]
pub(crate) struct FrameSite {
    caller: Option<String>,
    ip: Option<usize>,
    callee: String,
    component: Option<u16>,
    generated: bool,
    pushes: u64,
    checked: u64,
}

pub(super) fn component_body(code: &[crate::bytecode::Bytecode]) -> Option<u16> {
    use crate::bytecode::Bytecode;
    match code {
        [Bytecode::GetLocal(0), Bytecode::GetDataComponent(index), Bytecode::Return] => Some(*index),
        _ => None,
    }
}

impl super::VM {
    // Generational IDs are diagnostic keys only. Never retain a closure or
    // consult these observations to choose an execution path.
    pub(super) fn count_frame_push(&mut self, frame: &crate::frame::CallFrame) {
        use crate::heap::Object;
        self.runtime_counters.frame.source_frame_pushes += 1;
        let Some(Object::Closure(target)) = self.heap.try_get(frame.closure) else {
            return;
        };
        let component = component_body(&target.callable.chunk.code);
        let generated = self.heap.generated_getters.contains_key(frame.closure);
        self.runtime_counters.frame.generated_getter_pushes += u64::from(generated);
        let checked = u64::from(frame.checked_return.is_some() || frame.callee_return_integrity.is_some());
        if component.is_some() {
            self.runtime_counters.frame.getter_shape_pushes += 1;
            self.runtime_counters.frame.getter_shape_checked += checked;
        }
        let parent = self.frames.last();
        let ip = parent.and_then(|f| f.ip.checked_sub(1));
        let key = (parent.map(|f| f.closure), ip.unwrap_or(usize::MAX), frame.closure);
        if !self.runtime_counters.frame_sites.contains_key(&key) {
            let describe = |id: crate::heap::ObjRef| match self.heap.try_get(id) {
                Some(Object::Closure(closure)) => format!("{:?}/{id:?}/{}", closure.module, self.resolve_symbol(closure.callable.name_sym)),
                _ => format!("{id:?}"),
            };
            let site = FrameSite {
                caller: key.0.map(describe),
                ip,
                callee: describe(frame.closure),
                component,
                generated,
                pushes: 0,
                checked: 0,
            };
            self.runtime_counters.frame_sites.insert(key, site);
        }
        let site = self.runtime_counters.frame_sites.get_mut(&key).expect("inserted frame site");
        site.pushes += 1;
        site.checked += checked;
    }
}

impl BilateralCounters {
    /// Count only the compiler's success jump to the common cleanup after
    /// RaiseUnsupported. Declines and thrown errors never reach this edge.
    pub(super) fn success_jump(&mut self, chunk: &crate::chunk::Chunk, ip: usize, offset: i32) {
        use crate::bytecode::Bytecode::*;
        let Some(end) = ip.checked_add_signed(offset as isize) else { return };
        let Some(RaiseUnsupported { direct, reflected, .. }) = chunk.code.get(end) else {
            return;
        };
        let prefix = &chunk.code[..ip];
        let prefix = if let [rest @ .., ValidateOrdering { .. }] = prefix { rest } else { prefix };
        let selector = match prefix {
            [.., TryInvokeExact { selector, .. }]
            | [
                ..,
                ArmBilateralCandidate { .. },
                Invoke(_, selector) | InvokeSpecialized(_, selector, _),
                DisarmBilateralCandidate,
            ] => Some(*selector),
            [.., ArmBilateralCandidate { .. }, InvokeConditional { invocation, .. }, DisarmBilateralCandidate] => {
                chunk.executable_semantics.conditional_invocation(*invocation).map(|site| site.selector)
            }
            [.., RuntimeTypeUnion | RuntimeTypeIntersection] => Some(*direct),
            _ => None,
        };
        match selector {
            Some(index) if index == *direct && direct != reflected => self.outcome_direct += 1,
            Some(index) if index == *reflected && direct != reflected => self.outcome_reflected += 1,
            _ => self.outcome_unclassified += 1,
        }
    }
}

impl RuntimeCounters {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn dump_summary(&self, heap: &HeapCounters, iterations: u64, label: &str) {
        let iters = iterations.max(1);
        // Keep the legacy line for existing scripts and expose every field
        // (including histogram buckets) without positional formatting.
        let report = serde_json::json!({
            "label": label,
            "iterations": iterations,
            "vm": self,
            "heap": heap,
            "sites": self.frame_sites.values().collect::<Vec<_>>(),
        });
        eprintln!("[runtime-counters-json] {report}");
        eprintln!(
            "[runtime-counters] label={label} iterations={iterations} \
             send(invoke={},ic_hit={},ic_miss={},decode={},layout={},send_site={},rest={},dnu={}) \
             bilateral(prefer={},arm={},try={},disarm={},j_unsup={},r_unsup={},ord={}) \
             callable(exact_fam={},pat_fam={},bound={},method_fam={},decode={},lookup={},proxy_rest={}) \
             product(ctor={},singleton={},get_comp={},get_slot={},classify={},desc={},map={},rep={},load={},alloc={}) \
             route(sel={},sorts={},scans={},fast_hits={}) \
             string(borrowed={},copied_bytes={},join_borrows={}) \
             frame(iters={},push={},ret={},native={},reentry={},unwind={},nlr={},fiber={}) \
             safepoint(exec_ctrl={},active_ctrl={},deadline={},refresh_bytes={},gc_safe={},gc_checks={},gc_taken={},signal={},try_recv={},os_poll={},cadence={}) \
             rif(attempts={},fast={},slow={},miss={},fallback={},overflow={},alloc={},wrap_elide={},wrap_deny={},branch_fuse={},quicken={},guard_elide={},scratch_res={},scratch_rel={}) \
             heap(allocs={},bytes={},data={},str={},list={},gc_runs={},gc_ns={}) \
             per_iter(invoke={:.2},decode={:.2},allocs={:.2})",
            self.send.invoke_total,
            self.send.ic_hit,
            self.send.ic_miss,
            self.send.selector_decode,
            self.send.layout_build,
            self.send.send_site_lookup,
            self.send.rest_lookup,
            self.send.dnu,
            self.bilateral.prefer_reflected,
            self.bilateral.arm_candidate,
            self.bilateral.try_invoke_exact,
            self.bilateral.disarm_candidate,
            self.bilateral.jump_if_unsupported,
            self.bilateral.raise_unsupported,
            self.bilateral.validate_ordering,
            self.callable.exact_live_family_activation,
            self.callable.pattern_family_activation,
            self.callable.bound_method_activation,
            self.callable.method_family_activation,
            self.callable.exact_family_selector_decode,
            self.callable.exact_family_method_lookup,
            self.callable.symbolic_proxy_rest_specialize,
            self.product.construct_data,
            self.product.load_singleton,
            self.product.get_data_component,
            self.product.get_data_product_slot,
            self.product.data_classify,
            self.product.descriptor_lookup,
            self.product.component_map,
            self.product.represented_slot_path,
            self.product.product_storage_load,
            self.product.data_object_alloc,
            self.route.route_selections,
            self.route.route_slot_sorts.get(),
            self.route.route_predicate_linear_scans.get(),
            self.route.route_plan_fast_hits,
            self.string.borrowed_reads,
            self.string.input_bytes_copied,
            self.string.join_list_borrows,
            self.frame.dispatch_iterations,
            self.frame.source_frame_pushes,
            self.frame.source_returns,
            self.frame.native_activations,
            self.frame.native_reentry,
            self.frame.exception_unwinds,
            self.frame.non_local_returns,
            self.frame.fiber_switches,
            self.safepoint.check_execution_control_entries,
            self.safepoint.active_execution_control_entries,
            self.safepoint.deadline_checks,
            self.safepoint.refresh_live_estimated_bytes,
            self.safepoint.service_gc_safepoint,
            self.safepoint.gc_due_checks,
            self.safepoint.gc_taken,
            self.safepoint.reactor_signal_checks,
            self.safepoint.reactor_try_recv_probes,
            self.safepoint.reactor_os_polls,
            self.safepoint.reactor_countdown_polls,
            self.runtime_intrinsic.attempts,
            self.runtime_intrinsic.fast_hits,
            self.runtime_intrinsic.slow_lane_hits,
            self.runtime_intrinsic.representation_misses,
            self.runtime_intrinsic.generic_fallbacks,
            self.runtime_intrinsic.overflow_promotions,
            self.runtime_intrinsic.allocations,
            self.runtime_intrinsic.wrapper_elisions,
            self.runtime_intrinsic.wrapper_policy_denials,
            self.runtime_intrinsic.branch_fusions,
            self.runtime_intrinsic.quickened_sites,
            self.runtime_intrinsic.guaranteed_guard_elisions,
            self.runtime_intrinsic.scratch_reserve_ops,
            self.runtime_intrinsic.scratch_release_ops,
            heap.total_allocations,
            heap.total_estimated_bytes,
            heap.data_allocations,
            heap.string_allocations,
            heap.list_allocations,
            heap.gc_collections,
            heap.gc_total_ns,
            self.send.invoke_total as f64 / iters as f64,
            self.send.selector_decode as f64 / iters as f64,
            heap.total_allocations as f64 / iters as f64,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bilateral_success_requires_a_matching_cleanup_and_selector() {
        use crate::bytecode::Bytecode::*;
        let mut counts = BilateralCounters::default();
        let mut chunk = crate::chunk::Chunk::new();
        chunk.code = vec![
            TryInvokeExact {
                arity: 1,
                selector: 3,
                missing_offset: 1,
            },
            Jump(2),
            GetLocal(0),
            RaiseUnsupported {
                operator: 0,
                direct: 3,
                reflected: 4,
            },
        ];
        counts.success_jump(&chunk, 1, 1);
        assert_eq!(counts.outcome_direct, 0);
        counts.success_jump(&chunk, 1, 2);
        chunk.code[0] = TryInvokeExact {
            arity: 1,
            selector: 4,
            missing_offset: 1,
        };
        counts.success_jump(&chunk, 1, 2);
        chunk.code[0] = Nil;
        counts.success_jump(&chunk, 1, 2);
        assert_eq!(counts.outcome_direct, 1);
        assert_eq!(counts.outcome_reflected, 1);
        assert_eq!(counts.outcome_unclassified, 1);
        assert_eq!(counts.outcome_fallback, 0);
    }

    #[test]
    fn component_shape_does_not_imply_generated_provenance() {
        use crate::bytecode::Bytecode::*;
        assert_eq!(component_body(&[GetLocal(0), GetDataComponent(7), Return]), Some(7));
        assert_eq!(component_body(&[GetLocal(1), GetDataComponent(7), Return]), None);
        assert_eq!(component_body(&[GetLocal(0), GetDataComponent(7), Nil, Return]), None);
    }

    #[test]
    fn rest_materialization_excludes_empty_unit_and_warmup() {
        let mut vm = crate::vm::VM::new_kernel();
        vm.runtime_counters.reset();
        vm.capture_positional_rest_pack(&[]).unwrap();
        assert_eq!(vm.runtime_counters.tuple.virtual_rest_materializations, 0);
        vm.capture_positional_rest_pack(&[crate::value::Value::int(5)]).unwrap();
        assert_eq!(vm.runtime_counters.tuple.virtual_rest_materializations, 1);
        vm.runtime_counters.reset();
        vm.capture_positional_rest_pack(&[crate::value::Value::int(6)]).unwrap();
        assert_eq!(vm.runtime_counters.tuple.virtual_rest_materializations, 1);
        assert_eq!(vm.runtime_counters.tuple.tuple_layout_cache_hits, 1);
    }

    #[test]
    fn runtime_intrinsic_counters_default_to_zero() {
        let counters = RuntimeCounters::default();
        assert_eq!(counters.runtime_intrinsic, RuntimeIntrinsicCounters::default());
        assert_eq!(counters.runtime_intrinsic.attempts, 0);
        assert_eq!(counters.runtime_intrinsic.fast_hits, 0);
        assert_eq!(counters.runtime_intrinsic.slow_lane_hits, 0);
        assert_eq!(counters.runtime_intrinsic.representation_misses, 0);
        assert_eq!(counters.runtime_intrinsic.generic_fallbacks, 0);
        assert_eq!(counters.runtime_intrinsic.overflow_promotions, 0);
        assert_eq!(counters.runtime_intrinsic.allocations, 0);
        assert_eq!(counters.runtime_intrinsic.wrapper_elisions, 0);
        assert_eq!(counters.runtime_intrinsic.wrapper_policy_denials, 0);
        assert_eq!(counters.runtime_intrinsic.branch_fusions, 0);
        assert_eq!(counters.runtime_intrinsic.quickened_sites, 0);
        assert_eq!(counters.runtime_intrinsic.guaranteed_guard_elisions, 0);
        assert_eq!(counters.runtime_intrinsic.rif_entry_guard_checks, 0);
        assert_eq!(counters.runtime_intrinsic.rif_entry_guard_failures, 0);
        assert_eq!(counters.runtime_intrinsic.rif_entry_guard_authorized_sites, 0);
        assert_eq!(counters.runtime_intrinsic.scratch_reserve_ops, 0);
        assert_eq!(counters.runtime_intrinsic.scratch_release_ops, 0);
        assert!(counters.runtime_intrinsic.by_operation.is_empty());
    }

    #[test]
    fn runtime_intrinsic_counters_track_aggregates_per_operation_and_reset() {
        let mut counters = RuntimeCounters::default();
        let rif = &mut counters.runtime_intrinsic;

        rif.record_attempt("NumberMul");
        rif.record_fast_hit("NumberMul");
        rif.record_attempt("NumberMul");
        rif.record_overflow_promotion("NumberMul");
        rif.record_allocation("NumberMul");
        rif.record_slow_lane_hit("NumberMul");

        rif.record_attempt("NumberAdd");
        rif.record_representation_miss("NumberAdd");
        rif.record_generic_fallback("NumberAdd");
        rif.record_wrapper_elision("NumberAdd");
        rif.record_wrapper_policy_denial("NumberAdd");
        rif.record_branch_fusion("NumberLess");
        rif.record_quickened_site("NumberMul");
        rif.record_guaranteed_guard_elision("NumberMul");
        rif.scratch_reserve_ops += 2;
        rif.scratch_release_ops += 2;

        assert_eq!(rif.attempts, 3);
        assert_eq!(rif.fast_hits, 1);
        assert_eq!(rif.slow_lane_hits, 1);
        assert_eq!(rif.representation_misses, 1);
        assert_eq!(rif.generic_fallbacks, 1);
        assert_eq!(rif.overflow_promotions, 1);
        assert_eq!(rif.allocations, 1);
        assert_eq!(rif.wrapper_elisions, 1);
        assert_eq!(rif.wrapper_policy_denials, 1);
        assert_eq!(rif.branch_fusions, 1);
        assert_eq!(rif.quickened_sites, 1);
        assert_eq!(rif.guaranteed_guard_elisions, 1);
        assert_eq!(rif.scratch_reserve_ops, 2);
        assert_eq!(rif.scratch_release_ops, 2);

        let mul = rif.operation("NumberMul").expect("NumberMul operation bucket");
        assert_eq!(mul.attempts, 2);
        assert_eq!(mul.fast_hits, 1);
        assert_eq!(mul.slow_lane_hits, 1);
        assert_eq!(mul.overflow_promotions, 1);
        assert_eq!(mul.allocations, 1);
        assert_eq!(mul.quickened_sites, 1);
        assert_eq!(mul.guaranteed_guard_elisions, 1);
        assert_eq!(mul.representation_misses, 0);

        let add = rif.operation("NumberAdd").expect("NumberAdd operation bucket");
        assert_eq!(add.attempts, 1);
        assert_eq!(add.representation_misses, 1);
        assert_eq!(add.generic_fallbacks, 1);
        assert_eq!(add.wrapper_elisions, 1);
        assert_eq!(add.wrapper_policy_denials, 1);

        let less = rif.operation("NumberLess").expect("NumberLess operation bucket");
        assert_eq!(less.branch_fusions, 1);
        assert!(rif.operation("UnknownOp").is_none());

        counters.reset();
        assert_eq!(counters.runtime_intrinsic, RuntimeIntrinsicCounters::default());
    }
}
