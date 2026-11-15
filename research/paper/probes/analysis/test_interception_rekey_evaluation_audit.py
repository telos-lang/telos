"""Authored controls for the result-only Rekey evaluation-seam audit.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .interception_rekey_evaluation_audit import audit_sources


GOOD_PROJECTION = r"""
fn map_structural_payload(
    store: &mut TypeStore,
    transform_fn: TypeId,
    payload: TypeId,
    context: &mut ProjectionNormalizationContext<'_>,
) -> Option<TypeId> {
    let applied = store.apply_type_form(transform_fn, &[payload]).ok()?;
    normalize_type(store, applied, context).type_id()
}
"""

GOOD_STORE = r"""
pub fn apply_static_form_with_arena(
    &mut self,
    arena: &mut TypeLambdaArena,
    origin: TypeId,
    arguments: &[StaticArgument],
) -> Result<TypeId, TypeApplicationError> {
    if let TypeData::Lambda(lambda_id) = self.get(origin).clone() {
        let res = arena.beta_reduce(lambda_id, &type_arguments, self);
        return beta_result(res);
    }
    ordinary_application()
}
"""

GOOD_RUNTIME_ENV = r"""
fn instantiate_type_ref(
    ty: RuntimeTypeRef,
    mode: RecipeInstantiationMode,
) -> Option<RuntimeTypeRef> {
    match ty {
        RuntimeTypeRef::Base { pool, node } => {
            match form {
                TypeNode::AssociatedProjection {
                    subject,
                    requirement,
                    ..
                } => {
                    let subject = instantiate_type_ref(subject, mode)?;
                    match call_key_projection(
                        context,
                        subject,
                        &requirement,
                    ) {
                        CallKeyProjection::Reduced(reduced) => Some(reduced),
                        _ => None,
                    }
                }
                _ if mode == RecipeInstantiationMode::Ground => None,
                _ => Some(ty),
            }
        }
        RuntimeTypeRef::Overlay(id) => match node {
            RuntimeOverlayTypeNode::TypeLambda { .. }
            | RuntimeOverlayTypeNode::SelfType(_) =>
                (mode != RecipeInstantiationMode::Ground).then_some(ty),
            _ => Some(ty),
        },
    }
}

impl RuntimeTypeEnvironment {
    pub(crate) fn with_binding_checked(
        &self,
        parameter: StableTypeParameterRef,
        value: RuntimeTypeRef,
    ) -> Option<Self> {
        match bindings.binary_search_by(|(existing, _)| existing.cmp(&parameter)) {
            Ok(index) => {
                if bindings[index].1 != value {
                    return None;
                }
            }
            Err(index) => bindings.insert(index, (parameter, value)),
        }
        Some(environment)
    }
}

pub(crate) fn ground_result_rekey_witness(
    mapped_result_recipe: RuntimeTypeRecipe,
    arm_parameter: StableTypeParameterRef,
    source_arm: RuntimeTypeRef,
    source_surface: RuntimeTypeRef,
    target_surface: RuntimeTypeRef,
    base_environment: &RuntimeTypeEnvironment,
) -> Option<RuntimeResultRekeyWitness> {
    if !source_key.intercepted || source_key.surface != source_surface {
        return None;
    }
    let environment = base_environment
        .with_binding_checked(arm_parameter, source_arm)?;
    let mapped_result = instantiate_ground_type_recipe(
        mapped_result_recipe,
        &environment,
        context,
        registry,
    )?;
    Some(RuntimeResultRekeyWitness::new(
        source_surface,
        target_surface,
        mapped_result,
    ))
}
"""

GOOD_ROUTE = r"""
fn arm_result_template(
    vm: &VM,
    method: ObjRef,
) -> Option<RuntimeTypeRef> {
    result_template()
}

pub(crate) fn instantiate_route_arm(
    vm: &mut VM,
    arm: ObjRef,
) -> PhResult<InstantiatedArm> {
    let result_type = match arm_result_template(vm, arm) {
        Some(template) => Some(
            crate::typing::instantiate_type_recipe(
                crate::typing::RuntimeTypeRecipe::Template(template),
                &environment,
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
            )?
        ),
        None => None,
    };
    result(result_type)
}
"""

GOOD_IDENTITY = r"""
pub struct DispatchUniverseIds {
    pub call_key: DeclarationId,
    pub call: DeclarationId,
    pub intercepted: DeclarationId,
    pub rekey: DeclarationId,
}
impl DispatchUniverseIds {
    pub fn new() -> Self {
        let module = universe_module(&["type", "dispatch"]);
        Self {
            call_key: DeclarationId::new(module.clone(), "CallKey".into()),
            call: DeclarationId::new(module.clone(), "Call".into()),
            intercepted: DeclarationId::new(module.clone(), "Intercepted".into()),
            rekey: DeclarationId::new(module, "Rekey".into()),
        }
    }
    pub fn is_rekey(&self, decl: &DeclarationId) -> bool {
        decl == &self.rekey
    }
    pub fn is_canonical_rekey(decl: &DeclarationId) -> bool {
        static IDS: OnceLock<DispatchUniverseIds> = OnceLock::new();
        IDS.get_or_init(DispatchUniverseIds::new).is_rekey(decl)
    }
}
"""

GOOD_OVERLAY = r"""
pub(crate) struct RuntimeResultRekeyWitness {
    source_surface: RuntimeTypeRef,
    target_surface: RuntimeTypeRef,
    mapped_result: RuntimeTypeRef,
}
impl RuntimeTypingOverlay {
    pub(crate) fn rekey_result_call_key(
        &mut self,
        source_arm: RuntimeTypeRef,
        witness: &RuntimeResultRekeyWitness,
    ) -> Option<RuntimeTypeRef> {
        if !source.intercepted || source.surface != witness.source_surface {
            return None;
        }
        Some(self.type_ref(RuntimeOverlayTypeNode::CallKey(Box::new(
            RuntimeCallKey {
                surface: witness.target_surface,
                selector: source.selector,
                generics: source.generics.clone(),
                pack: source.pack.clone(),
                result: witness.mapped_result,
                intercepted: false,
            },
        ))))
    }
}
"""

GOOD_TYPE_NODE = r"""
pub enum TypeNode {
    Never,
    Unit,
    Any,
    Nominal,
    Applied,
    TypeLambda,
    AssociatedProjection,
    StaticApplication,
    Tuple,
    Callable,
}
"""


class RekeyEvaluationAuditTests(unittest.TestCase):
    def audit(
        self,
        *,
        projection=GOOD_PROJECTION,
        store=GOOD_STORE,
        runtime_env=GOOD_RUNTIME_ENV,
        route=GOOD_ROUTE,
        type_node=GOOD_TYPE_NODE,
        identity=GOOD_IDENTITY,
        overlay=GOOD_OVERLAY,
    ):
        return audit_sources(
            projection_source=projection,
            store_source=store,
            runtime_environment_source=runtime_env,
            route_reflection_source=route,
            type_node_source=type_node,
            dispatch_identity_source=identity,
            runtime_overlay_source=overlay,
        )

    def test_current_minimal_seam_is_accepted(self):
        result = self.audit()
        self.assertTrue(result.source_correspondence_ok, result.reasons)
        self.assertTrue(result.canonical_rekey_identity_available)
        self.assertTrue(result.runtime_rekey_constructor_available)
        self.assertTrue(result.runtime_rekey_recipe_grounding_available)
        self.assertTrue(result.runtime_late_binding_merge_available)
        self.assertTrue(result.semantic_transform_prelowered)
        self.assertTrue(result.runtime_template_grounding_available)
        self.assertFalse(result.runtime_general_lambda_grounding)
        self.assertFalse(result.runtime_surface_rows_available)
        self.assertIn(
            "REKEY_PRELOWERED_RESULT_RECIPE_IS_MINIMAL_CURRENT_SEAM",
            result.observations,
        )

    def test_canonical_rekey_identity_is_required(self):
        identity = GOOD_IDENTITY.replace(
            '    pub rekey: DeclarationId,\n',
            '',
        )
        result = self.audit(identity=identity)
        self.assertFalse(result.canonical_rekey_identity_available)
        self.assertIn(
            "REKEY_CANONICAL_DISPATCH_IDENTITY_MISSING",
            result.reasons,
        )

    def test_ground_rekey_constructor_is_required(self):
        overlay = GOOD_OVERLAY.replace(
            "pub(crate) fn rekey_result_call_key",
            "pub(crate) fn unrelated_call_key",
        )
        result = self.audit(overlay=overlay)
        self.assertFalse(result.runtime_rekey_constructor_available)
        self.assertIn(
            "REKEY_RUNTIME_GROUND_CONSTRUCTOR_MISSING",
            result.reasons,
        )

    def test_conflict_safe_late_binding_merge_is_required(self):
        runtime_env = GOOD_RUNTIME_ENV.replace(
            "pub(crate) fn with_binding_checked",
            "pub(crate) fn overwrite_binding",
        )
        result = self.audit(runtime_env=runtime_env)
        self.assertFalse(result.runtime_late_binding_merge_available)
        self.assertIn(
            "REKEY_RUNTIME_LATE_BINDING_MERGE_MISSING",
            result.reasons,
        )

    def test_rekey_recipe_grounding_helper_is_required(self):
        runtime_env = GOOD_RUNTIME_ENV.replace(
            "pub(crate) fn ground_result_rekey_witness",
            "pub(crate) fn unrelated_rekey_helper",
        )
        result = self.audit(runtime_env=runtime_env)
        self.assertFalse(result.runtime_rekey_recipe_grounding_available)
        self.assertIn(
            "REKEY_RUNTIME_RECIPE_GROUNDING_HELPER_MISSING",
            result.reasons,
        )

    def test_semantic_transform_must_be_applied_before_runtime(self):
        projection = GOOD_PROJECTION.replace(
            "store.apply_type_form(transform_fn, &[payload])",
            "payload",
        )
        result = self.audit(projection=projection)
        self.assertIn(
            "REKEY_SEMANTIC_TRANSFORM_NOT_PRELOWERED",
            result.reasons,
        )

    def test_semantic_lambda_beta_reduction_is_required(self):
        store = GOOD_STORE.replace("arena.beta_reduce", "arena.defer_reduce")
        result = self.audit(store=store)
        self.assertIn(
            "REKEY_SEMANTIC_TYPE_LAMBDA_BETA_REDUCTION_MISSING",
            result.reasons,
        )

    def test_arm_result_projection_grounding_is_required(self):
        runtime_env = GOOD_RUNTIME_ENV.replace(
            "call_key_projection(",
            "unrelated_projection(",
        )
        result = self.audit(runtime_env=runtime_env)
        self.assertIn(
            "REKEY_RUNTIME_ARM_PROJECTION_GROUNDING_MISSING",
            result.reasons,
        )

    def test_existing_result_template_grounding_is_required(self):
        route = GOOD_ROUTE.replace(
            "RuntimeTypeRecipe::Template(template)",
            "RuntimeTypeRecipe::Closed(template)",
        )
        result = self.audit(route=route)
        self.assertIn(
            "REKEY_RUNTIME_RESULT_TEMPLATE_GROUNDING_MISSING",
            result.reasons,
        )

    def test_raw_runtime_lambda_support_is_future_capability_not_requirement(self):
        runtime_env = GOOD_RUNTIME_ENV.replace(
            "RuntimeOverlayTypeNode::TypeLambda { .. }\n            | RuntimeOverlayTypeNode::SelfType(_) =>\n                (mode != RecipeInstantiationMode::Ground).then_some(ty),",
            "RuntimeOverlayTypeNode::TypeLambda { .. } => Some(beta_reduce_runtime()),\n            RuntimeOverlayTypeNode::SelfType(_) => None,",
        )
        result = self.audit(runtime_env=runtime_env)
        self.assertTrue(result.runtime_general_lambda_grounding)
        self.assertIn(
            "REKEY_RUNTIME_GENERAL_TYPE_EVALUATION_PRESENT",
            result.observations,
        )

    def test_portable_surface_row_node_is_observation_not_required(self):
        type_node = GOOD_TYPE_NODE.replace(
            "Callable,",
            "Callable,\n    SurfaceRow { entries: Box<[SurfaceEntry]> },",
        )
        result = self.audit(type_node=type_node)
        self.assertTrue(result.runtime_surface_rows_available)
        self.assertIn(
            "REKEY_PORTABLE_RUNTIME_SURFACE_ROW_NODE_PRESENT",
            result.observations,
        )


if __name__ == "__main__":
    unittest.main()
