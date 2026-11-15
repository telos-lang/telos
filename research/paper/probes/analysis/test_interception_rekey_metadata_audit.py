"""Authored controls for Rekey metadata-placement audit.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .interception_rekey_metadata_audit import audit_sources


GOOD_LOWERING = r"""
pub struct RouteArmLoweringSpec {
    pub rank: u16,
    pub arm_count: u16,
    pub slots: Box<[(u16, Box<[DeclarationId]>)]>,
    pub expected: Arc<[RouteExpectedSlotLoweringSpec]>,
}
"""

GOOD_CHUNK_BASE = r"""
pub struct ExecutableTraitInvocationSpec {
    pub selection: ExecutableTraitSelectionTarget,
    pub type_bindings: Box<[(StableTypeParameterRef, RuntimeTypeRecipe)]>,
}
pub struct ExecutableSemanticPool {
    pub trait_invocations: Vec<TraitInvocationSpec>,
    pub runtime_trait_invocations: Vec<ExecutableTraitInvocationSpec>,
    pub exact_value_types: Vec<RuntimeTypeRecipe>,
}
"""

GOOD_PORTABLE_BASE = r"""
record!(PortableTraitInvocationV1 {
    source_impl: StableImplRef,
});
record!(PortableSemanticPoolV1 {
    trait_invocations: Vec<PortableTraitInvocationV1>,
    exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
});
record!(PortableSemanticPoolPreExactValueTypesV1 {
    trait_invocations: Vec<PortableTraitInvocationV1>,
});
record!(PortableSemanticPoolPreReifiedV1 {
    trait_invocations: Vec<PortableTraitInvocationV1>,
});
impl From<PortableSemanticPoolPreExactValueTypesV1>
    for PortableSemanticPoolV1
{
}
"""

GOOD_MATERIALIZE = r"""
fn runtime_type_recipe(
    &mut self,
    row: &PortableRuntimeTypeRecipeV1,
) -> PhResult<RuntimeTypeRecipe> {
    match row {
        PortableRuntimeTypeRecipeV1::Template { ty } =>
            Ok(RuntimeTypeRecipe::Template(self.type_recipe(*ty)?)),
        PortableRuntimeTypeRecipeV1::Closed { ty } =>
            Ok(RuntimeTypeRecipe::Closed(self.type_recipe(*ty)?)),
    }
}
"""

GOOD_ARTIFACT_SEMANTIC = r"""
fn remap_runtime_type_recipe(
    recipe: &mut PortableRuntimeTypeRecipeV1,
    remap: &[PortableTypeRecipeId],
) -> ProjectionResult<()> {
    Ok(())
}
"""

GOOD_METADATA_EXPORT = r"""
match scoped {
    ScopedTypeData::Surface(_)
    | ScopedTypeData::SurfaceRow(_)
    | ScopedTypeData::RecursiveSurface(_)
    | ScopedTypeData::SurfaceSelf(_) =>
        return Err(MetadataExportError::QueryOnlyTypeProjection),
    _ => {}
}
"""

GOOD_MEMBERSHIP = r"""
pub struct SurfaceTestSpec {
    pub surfaces: Box<[SurfaceRowSpec]>,
}
pub struct SurfaceRowSpec {
    pub closed: bool,
}
pub enum SurfaceTypeTerm {
    Surface(SurfaceRowSpec),
}
"""

GOOD_METHOD_BASE = r"""
pub enum MethodKind {
    RouteHead,
    ProxyStub,
}
"""

GOOD_INTERCEPTION_BASE = r"""
pub struct InterceptionRequest {
    pub target: Value,
    pub site_contract: Arc<DataConstructionLoweringSpec>,
}
impl VM {
    pub fn deliver_interception(&mut self) {
        let selector = self.interner.intern(AROUND_SELECTOR);
        let resolved = self.resolve_interception_target(
            interceptor,
            selector,
            &[],
            supply,
            None,
            Default::default(),
            "handler",
        );
    }
}
"""


class RekeyMetadataPlacementAuditTests(unittest.TestCase):
    def audit(
        self,
        *,
        lowering=GOOD_LOWERING,
        chunk=GOOD_CHUNK_BASE,
        portable=GOOD_PORTABLE_BASE,
        materialize=GOOD_MATERIALIZE,
        artifact_semantic=GOOD_ARTIFACT_SEMANTIC,
        metadata_export=GOOD_METADATA_EXPORT,
        membership=GOOD_MEMBERSHIP,
        method=GOOD_METHOD_BASE,
        interception=GOOD_INTERCEPTION_BASE,
    ):
        return audit_sources(
            semantic_lowering_source=lowering,
            chunk_source=chunk,
            portable_semantic_source=portable,
            artifact_materialize_source=materialize,
            artifact_semantic_source=artifact_semantic,
            metadata_export_source=metadata_export,
            membership_source=membership,
            method_source=method,
            interception_source=interception,
        )

    def test_current_architecture_has_reusable_infrastructure_but_missing_transport(self):
        result = self.audit()
        self.assertTrue(result.route_arm_clean)
        self.assertTrue(result.runtime_type_recipe_reusable)
        self.assertTrue(result.exact_trait_witness_reusable)
        self.assertTrue(result.portable_schema_support)
        self.assertFalse(result.proxy_stub_has_descriptor_link)
        self.assertFalse(result.request_has_transform_witness)
        self.assertFalse(result.transport_ready)
        self.assertIn(
            "REKEY_METADATA_EXECUTABLE_PROXY_POOL_MISSING",
            result.reasons,
        )
        self.assertIn(
            "REKEY_METADATA_PORTABLE_PROXY_POOL_MISSING",
            result.reasons,
        )

    def test_rekey_must_not_be_attached_to_ordinary_route_arm_lowering(self):
        lowering = GOOD_LOWERING.replace(
            "pub expected: Arc<[RouteExpectedSlotLoweringSpec]>,",
            """pub expected: Arc<[RouteExpectedSlotLoweringSpec]>,
    pub mapped_result: RuntimeTypeRecipe,""",
        )
        result = self.audit(lowering=lowering)
        self.assertFalse(result.route_arm_clean)
        self.assertIn(
            "REKEY_METADATA_WRONGLY_ATTACHED_TO_ROUTE_ARM",
            result.reasons,
        )

    def test_runtime_type_recipe_pipeline_is_required(self):
        result = self.audit(materialize="", artifact_semantic="")
        self.assertFalse(result.runtime_type_recipe_reusable)
        self.assertIn(
            "REKEY_METADATA_RUNTIME_TYPE_RECIPE_PIPELINE_MISSING",
            result.reasons,
        )

    def test_exact_trait_witness_pipeline_is_reusable_authority(self):
        result = self.audit(
            chunk=GOOD_CHUNK_BASE.replace(
                "pub struct ExecutableTraitInvocationSpec",
                "pub struct OtherInvocationSpec",
            )
        )
        self.assertFalse(result.exact_trait_witness_reusable)
        self.assertIn(
            "REKEY_METADATA_EXACT_TRAIT_WITNESS_PIPELINE_MISSING",
            result.reasons,
        )

    def test_surface_rows_must_not_be_smuggled_through_ordinary_type_export(self):
        result = self.audit(
            metadata_export=GOOD_METADATA_EXPORT.replace(
                "MetadataExportError::QueryOnlyTypeProjection",
                "MetadataExportError::Other",
            )
        )
        self.assertIn(
            "REKEY_METADATA_SURFACE_QUERY_ONLY_BOUNDARY_NOT_FOUND",
            result.reasons,
        )

    def test_complete_dedicated_transport_seam_is_recognized(self):
        chunk = GOOD_CHUNK_BASE.replace(
            "pub exact_value_types: Vec<RuntimeTypeRecipe>,",
            """pub exact_value_types: Vec<RuntimeTypeRecipe>,
    pub proxy_constructions: Vec<ExecutableProxyConstructionSpec>,""",
        )
        portable = GOOD_PORTABLE_BASE.replace(
            "exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,",
            """exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_constructions: Vec<PortableProxyConstructionV1>,""",
        )
        method = GOOD_METHOD_BASE.replace(
            "ProxyStub,",
            "ProxyStub(ProxyStubSpecId),",
        )
        interception = GOOD_INTERCEPTION_BASE.replace(
            "pub site_contract: Arc<DataConstructionLoweringSpec>,",
            """pub site_contract: Arc<DataConstructionLoweringSpec>,
    pub transform: Option<RuntimeTransformInvocation>,""",
        )
        result = self.audit(
            chunk=chunk,
            portable=portable,
            method=method,
            interception=interception,
        )
        self.assertTrue(result.transport_ready, result.reasons)
        self.assertTrue(result.proxy_stub_has_descriptor_link)
        self.assertTrue(result.request_has_transform_witness)

    def test_proxy_pool_without_stub_link_is_not_ready(self):
        chunk = GOOD_CHUNK_BASE.replace(
            "pub exact_value_types: Vec<RuntimeTypeRecipe>,",
            """pub exact_value_types: Vec<RuntimeTypeRecipe>,
    pub proxy_constructions: Vec<ExecutableProxyConstructionSpec>,""",
        )
        portable = GOOD_PORTABLE_BASE.replace(
            "exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,",
            """exact_value_types: Vec<PortableRuntimeTypeRecipeV1>,
    proxy_constructions: Vec<PortableProxyConstructionV1>,""",
        )
        interception = GOOD_INTERCEPTION_BASE.replace(
            "pub site_contract: Arc<DataConstructionLoweringSpec>,",
            """pub site_contract: Arc<DataConstructionLoweringSpec>,
    pub transform: Option<RuntimeTransformInvocation>,""",
        )
        result = self.audit(
            chunk=chunk,
            portable=portable,
            interception=interception,
        )
        self.assertFalse(result.transport_ready)
        self.assertIn(
            "REKEY_METADATA_PROXY_STUB_DESCRIPTOR_LINK_MISSING",
            result.reasons,
        )

    def test_schema_compatibility_pattern_is_required_for_portable_pool_growth(self):
        portable = GOOD_PORTABLE_BASE.replace(
            "PortableSemanticPoolPreExactValueTypesV1",
            "OldPoolA",
        ).replace(
            "PortableSemanticPoolPreReifiedV1",
            "OldPoolB",
        )
        result = self.audit(portable=portable)
        self.assertFalse(result.portable_schema_support)
        self.assertIn(
            "REKEY_METADATA_SCHEMA_COMPATIBILITY_PATTERN_MISSING",
            result.reasons,
        )


if __name__ == "__main__":
    unittest.main()
