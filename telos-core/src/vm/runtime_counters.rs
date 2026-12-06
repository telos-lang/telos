//! Deterministic VM-local runtime attribution counters (`RTO-001`).
//!
//! Compiled out completely unless the `runtime-counters` feature is enabled.
//! All counters are plain VM-local `u64` fields (no atomics, no dynamic dispatch,
//! no hot-path allocation). Never publish wall-clock timings from a build with
//! `runtime-counters` enabled.

use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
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
}

#[derive(Clone, Debug, Default)]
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
}

#[derive(Clone, Debug, Default)]
pub struct CallableCounters {
    pub exact_live_family_activation: u64,
    pub pattern_family_activation: u64,
    pub bound_method_activation: u64,
    pub method_family_activation: u64,
    pub unbound_family_bind: u64,
    pub exact_family_selector_decode: u64,
    pub exact_family_method_lookup: u64,
    pub symbolic_proxy_rest_specialize: u64,
}

#[derive(Clone, Debug, Default)]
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

#[derive(Clone, Debug, Default)]
pub struct RouteCounters {
    pub route_selections: u64,
    pub route_slot_sorts: u64,
    pub route_predicate_linear_scans: u64,
    pub route_plan_fast_hits: u64,
}

#[derive(Clone, Debug, Default)]
pub struct StringPrimitiveCounters {
    pub borrowed_reads: u64,
    pub input_bytes_copied: u64,
    pub join_list_clones: u64,
}

#[derive(Clone, Debug, Default)]
pub struct FrameCounters {
    pub dispatch_iterations: u64,
    pub source_frame_pushes: u64,
    pub source_returns: u64,
    pub native_activations: u64,
    pub native_reentry: u64,
    pub exception_unwinds: u64,
    pub non_local_returns: u64,
    pub fiber_switches: u64,
}

#[derive(Clone, Debug, Default)]
pub struct SafepointCounters {
    pub check_execution_control_entries: u64,
    pub active_execution_control_entries: u64,
    pub deadline_checks: u64,
    pub refresh_live_estimated_bytes: u64,
    pub service_gc_safepoint: u64,
    pub gc_due: u64,
    pub gc_taken: u64,
    pub reactor_try_recv_probes: u64,
    pub reactor_os_polls: u64,
    pub reactor_completions_drained: u64,
}

#[derive(Clone, Debug, Default)]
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

#[derive(Clone, Debug, Default)]
pub struct RuntimeCounters {
    pub send: SendCounters,
    pub bilateral: BilateralCounters,
    pub callable: CallableCounters,
    pub product: ProductCounters,
    pub route: RouteCounters,
    pub string: StringPrimitiveCounters,
    pub frame: FrameCounters,
    pub safepoint: SafepointCounters,
}

impl RuntimeCounters {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn dump_summary(&self, heap: &HeapCounters, iterations: u64, label: &str) {
        let iters = iterations.max(1);
        eprintln!(
            "[runtime-counters] label={label} iterations={iterations} \
             send(invoke={},ic_hit={},ic_miss={},decode={},layout={},send_site={},rest={},dnu={}) \
             bilateral(prefer={},arm={},try={},disarm={},j_unsup={},r_unsup={},ord={}) \
             callable(exact_fam={},pat_fam={},bound={},method_fam={},decode={},lookup={},proxy_rest={}) \
             product(ctor={},singleton={},get_comp={},get_slot={},classify={},desc={},map={},rep={},load={},alloc={}) \
             route(sel={},sorts={},scans={},fast_hits={}) \
             string(borrowed={},copied_bytes={},join_clones={}) \
             frame(iters={},push={},ret={},native={},reentry={},unwind={},nlr={},fiber={}) \
             safepoint(exec_ctrl={},refresh_bytes={},gc_safe={},gc_taken={},try_recv={},os_poll={}) \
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
            self.route.route_slot_sorts,
            self.route.route_predicate_linear_scans,
            self.route.route_plan_fast_hits,
            self.string.borrowed_reads,
            self.string.input_bytes_copied,
            self.string.join_list_clones,
            self.frame.dispatch_iterations,
            self.frame.source_frame_pushes,
            self.frame.source_returns,
            self.frame.native_activations,
            self.frame.native_reentry,
            self.frame.exception_unwinds,
            self.frame.non_local_returns,
            self.frame.fiber_switches,
            self.safepoint.check_execution_control_entries,
            self.safepoint.refresh_live_estimated_bytes,
            self.safepoint.service_gc_safepoint,
            self.safepoint.gc_taken,
            self.safepoint.reactor_try_recv_probes,
            self.safepoint.reactor_os_polls,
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
