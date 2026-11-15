"""Authored controls for exact interception handler witness source audit.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .interception_handler_witness_audit import audit_sources


BASE_CHUNK = r"""
pub struct ExecutableTraitInvocationSpec {
    pub selection: ExecutableTraitSelectionTarget,
    pub requirement_slots: Box<[(TraitRequirementId, u16)]>,
    pub antecedent_slots: Box<[(u16, ExecutableTraitSelectionTarget, Selector)]>,
    pub type_bindings: Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
}

pub struct ExecutableInterceptionHandlerSpec {
    pub handler_invocation: ExecutableTraitInvocationSpec,
    pub site_parameter: StableTypeParameterRef,
    pub arm_parameter: StableTypeParameterRef,
}

pub struct ExecutableSemanticPool {
    pub interception_handlers: Vec<ExecutableInterceptionHandlerSpec>,
}

fn add_interception_handler() {}
"""

BASE_DISPATCH = r"""
fn materialize_trait_environment_in_world(
    &mut self,
    receiver: Value,
    spec: &ExecutableTraitInvocationSpec,
    capture: &DispatchWorldCapture,
) {
    let mut bindings = spec.type_bindings.iter().cloned().collect();
    for (slot, target, selector) in spec.antecedent_slots.iter() {
        let _ = selector;
    }
    for (requirement, slot) in spec.requirement_slots.iter() {
        let _ = requirement;
    }
    let _ = self.runtime_conformance_environments;
    let binding = self.trait_binding_for_selection_in_world(
        receiver,
        &spec.selection,
        &spec.requirement.selector,
        capture,
    );
    let _ = capture.world();
}

pub(super) fn materialize_trait_environment_with_ground_bindings_in_world(
    spec: &ExecutableTraitInvocationSpec,
    ground_bindings: &[(StableTypeParameterRef, RuntimeTypeRef)],
) {
    let _environment = RuntimeTypeEnvironment::new(vec![]);
    for (parameter, value) in ground_bindings {
        if late_binding_conflicts(parameter, value) {
            panic!("late trait ground binding disagrees with compiler environment");
        }
    }
}

fn trait_binding_for_selection_in_world() {}
fn resolve_conformance_method_in_world() {}
fn invoke_trait_selected() {}
"""

BASE_INTERCEPTION = r"""
use crate::chunk::ExecutableInterceptionHandlerSpec;
const AROUND_SELECTOR: &str = "around(_)";

fn drive_exact_interception_handler(
    &mut self,
    spec: &ExecutableInterceptionHandlerSpec,
) {
    let handler_invocation = &spec.handler_invocation;
    self.materialize_trait_environment_with_ground_bindings(
        handler_invocation,
        &ground_bindings,
    );
}

fn deliver_interception(&mut self) {
    if let Some(spec) = exact_handler {
        self.drive_exact_interception_handler(spec);
    } else {
        let selector = self.interner.intern(AROUND_SELECTOR);
        let resolved = self.resolve_interception_target(
            interceptor,
            selector,
            &[invocation],
            GenericSupply::Handler {
                surface: call.surface,
                site: call.site_key,
                arm: call.arm_key,
            },
            None,
            Default::default(),
            "interception handler delivery",
        );
    }
}
"""

BASE_LOWERING = r"""
pub struct TraitInvocationSpec {
    pub type_bindings:
        Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
}

pub struct InterceptionHandlerGroundBindings {
    pub site_parameter: StableTypeParameterRef,
    pub arm_parameter: StableTypeParameterRef,
}

fn project_interception_handler_ground_bindings() {
    let _ = ids.is_interception_handler_trait(&selection.requirement.owner);
    let _site = selected_generics.parameters[0];
    let _arm = selected_generics.parameters[1];
    let _ = exporter.export_type_parameter(_site);
    let _ = exporter.export_type_parameter(_arm);
}

pub struct InterceptionHandlerInvocationSpec {
    pub handler_invocation: TraitInvocationSpec,
    pub ground_bindings: InterceptionHandlerGroundBindings,
}

fn project_interception_handler_invocation_spec() {
    let _ = project_trait_invocation_spec(selection, snapshot);
}
"""


class HandlerWitnessAuditTests(unittest.TestCase):
    def audit(
        self,
        *,
        chunk=BASE_CHUNK,
        dispatch=BASE_DISPATCH,
        interception=BASE_INTERCEPTION,
        lowering=BASE_LOWERING,
        proxy_sources=(),
    ):
        return audit_sources(
            chunk_source=chunk,
            dispatch_source=dispatch,
            interception_source=interception,
            semantic_lowering_source=lowering,
            proxy_semantic_sources=proxy_sources,
        )

    def test_current_shape_has_exact_trait_pipeline_but_not_handler_delivery(self):
        result = self.audit()
        self.assertTrue(result.exact_trait_pipeline)
        self.assertTrue(result.evidence_environment_preserved)
        self.assertTrue(result.current_world_selected_identity)
        self.assertTrue(result.role_projection_available)
        self.assertTrue(result.exact_handler_projection_available)
        self.assertTrue(result.executable_handler_transport_available)
        self.assertTrue(result.stable_late_binding_roles)
        self.assertTrue(result.ground_binding_merge)
        self.assertTrue(result.binding_conflict_rejected)
        self.assertFalse(result.proxy_carries_exact_witness)
        self.assertTrue(result.interception_consumes_exact_witness)
        self.assertTrue(result.ordinary_around_lookup_present)
        self.assertFalse(result.exact_handler_delivery_ready)

    def test_ready_shape_requires_stable_roles_ground_merge_and_exact_consumption(self):
        chunk = BASE_CHUNK
        dispatch = BASE_DISPATCH + r"""
fn materialize_trait_environment_with_ground_bindings(
    spec: &ExecutableTraitInvocationSpec,
    ground_bindings: &[(StableTypeParameterRef, RuntimeTypeRef)],
) {
    let mut merged = std::collections::BTreeMap::new();
    for (parameter, ty) in ground_bindings {
        if merged.insert(parameter, ty).is_some_and(|previous| previous != ty) {
            panic!("ground binding conflict");
        }
    }
    let _environment = RuntimeTypeEnvironment::new(vec![]);
}
"""
        lowering = BASE_LOWERING + r"""
pub struct ProxyConstructionLoweringSpec {
    pub handler_invocation: TraitInvocationSpec,
}
"""
        interception = r"""
use crate::chunk::ExecutableTraitInvocationSpec;
fn deliver_interception(&mut self, spec: &ExecutableTraitInvocationSpec) {
    let handler_invocation = spec;
    self.materialize_trait_environment_with_ground_bindings(
        handler,
        handler_invocation,
        capture,
        &ground_bindings,
    );
}
"""
        result = self.audit(
            chunk=chunk,
            dispatch=dispatch,
            interception=interception,
            lowering=lowering,
            proxy_sources=(
                "struct ProxyConstructionLoweringSpec { "
                "interception_handler_index: u16 }",
            ),
        )
        self.assertTrue(result.exact_handler_delivery_ready, result.reasons)
        self.assertFalse(result.ordinary_around_lookup_present)

    def test_missing_executable_handler_transport_is_not_ready(self):
        chunk = BASE_CHUNK.replace(
            "ExecutableInterceptionHandlerSpec",
            "UnrelatedHandlerSpec",
        )
        result = self.audit(chunk=chunk)
        self.assertFalse(result.executable_handler_transport_available)
        self.assertIn(
            "HANDLER_EXECUTABLE_TRANSPORT_MISSING",
            result.reasons,
        )

    def test_missing_exact_handler_projection_is_not_ready(self):
        lowering = BASE_LOWERING.replace(
            "project_interception_handler_invocation_spec",
            "unrelated_handler_projection",
        )
        result = self.audit(lowering=lowering)
        self.assertFalse(result.exact_handler_projection_available)
        self.assertIn(
            "HANDLER_EXACT_INVOCATION_PROJECTION_MISSING",
            result.reasons,
        )

    def test_missing_compiler_role_projection_is_not_ready(self):
        lowering = BASE_LOWERING.replace(
            "project_interception_handler_ground_bindings",
            "unrelated_projection",
        )
        result = self.audit(lowering=lowering)
        self.assertFalse(result.role_projection_available)
        self.assertIn(
            "HANDLER_STABLE_ROLE_PROJECTION_MISSING",
            result.reasons,
        )

    def test_missing_site_role_is_not_ready(self):
        chunk = BASE_CHUNK.replace(
            "    pub site_parameter: StableTypeParameterRef,\n",
            "",
        )
        result = self.audit(chunk=chunk)
        self.assertFalse(result.stable_late_binding_roles)
        self.assertIn(
            "HANDLER_STABLE_LATE_BINDING_ROLE_TRANSPORT_MISSING",
            result.reasons,
        )

    def test_missing_arm_role_is_not_ready(self):
        chunk = BASE_CHUNK.replace(
            "    pub arm_parameter: StableTypeParameterRef,\n",
            "",
        )
        result = self.audit(chunk=chunk)
        self.assertFalse(result.stable_late_binding_roles)
        self.assertIn(
            "HANDLER_STABLE_LATE_BINDING_ROLE_TRANSPORT_MISSING",
            result.reasons,
        )

    def test_ground_merge_without_conflict_rejection_is_not_ready(self):
        dispatch = BASE_DISPATCH.replace(
            "late trait ground binding disagrees with compiler environment",
            "late trait ground binding accepted",
        )
        result = self.audit(dispatch=dispatch)
        self.assertTrue(result.ground_binding_merge)
        self.assertFalse(result.binding_conflict_rejected)
        self.assertIn(
            "HANDLER_GROUND_BINDING_CONFLICT_REJECTION_MISSING",
            result.reasons,
        )

    def test_exact_callable_without_conformance_environment_is_insufficient(self):
        dispatch = BASE_DISPATCH.replace(
            "let _ = self.runtime_conformance_environments;",
            "",
        ).replace(
            "for (slot, target, selector) in spec.antecedent_slots.iter() {",
            "for _unused in [] {",
        ).replace(
            "for (requirement, slot) in spec.requirement_slots.iter() {",
            "for _unused2 in [] {",
        )
        result = self.audit(dispatch=dispatch)
        self.assertFalse(result.evidence_environment_preserved)
        self.assertIn(
            "HANDLER_CONFORMANCE_ENVIRONMENT_PIPELINE_MISSING",
            result.reasons,
        )

    def test_ordinary_around_lookup_blocks_exact_delivery(self):
        result = self.audit(
            proxy_sources=(
                "struct ProxyConstructionLoweringSpec { "
                "handler_invocation: ExecutableTraitInvocationSpec, "
                "site_parameter: StableTypeParameterRef, "
                "arm_parameter: StableTypeParameterRef }",
            )
        )
        self.assertTrue(result.ordinary_around_lookup_present)
        self.assertFalse(result.exact_handler_delivery_ready)
        self.assertIn(
            "HANDLER_ORDINARY_AROUND_LOOKUP_STILL_PRESENT",
            result.reasons,
        )

    def test_selected_callable_current_world_resolution_is_required(self):
        dispatch = BASE_DISPATCH.replace(
            "resolve_conformance_method_in_world",
            "freeze_method_object",
        ).replace(
            "capture.world()",
            "frozen_world",
        )
        result = self.audit(dispatch=dispatch)
        self.assertFalse(result.current_world_selected_identity)
        self.assertIn(
            "HANDLER_SELECTED_IDENTITY_CURRENT_WORLD_PATH_MISSING",
            result.reasons,
        )


if __name__ == "__main__":
    unittest.main()
