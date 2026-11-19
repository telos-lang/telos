import unittest

from .interception_artifact_portability_audit import audit_sources


GOOD_PROJECTION = """
fn project_proxy_creation() {
    proxy_constructions.push(projected);
}
"""

GOOD_PORTABLE = """
pub struct PortableProxyConstruction {
    handler_requirement: PortableTraitRequirement,
    mapped_provenance: PortableMappedArmProvenance,
    rest_topology: PortableRestTopology,
}
record!(PortableSemanticPoolV1 {
    proxy_constructions: Vec<PortableProxyConstruction>,
});
"""

GOOD_MATERIALIZE = """
fn materialize_proxy_creation(row: &PortableProxyConstruction) {
    let _ = row;
}
fn load(pool: PortableSemanticPoolV1) {
    for row in pool.proxy_constructions {
        materialize_proxy_creation(&row);
    }
}
"""


class ArtifactPortabilityAuditTests(unittest.TestCase):
    def test_portable_semantic_recipe_shape_passes(self):
        result = audit_sources(
            projection_source=GOOD_PROJECTION,
            portable_semantic_source=GOOD_PORTABLE,
            materialize_source=GOOD_MATERIALIZE,
        )
        self.assertFalse(result.reasons)
        self.assertTrue(result.proxy_creation_projectable)
        self.assertTrue(result.mapped_provenance_portable)
        self.assertTrue(result.process_local_runtime_identity_absent)

    def test_current_style_unportable_proxy_rejection_is_not_final_state(self):
        result = audit_sources(
            projection_source=(
                "return Err(ExecutableProjectionError::UnportableProxyCreation);"
            ),
            portable_semantic_source="record!(PortableSemanticPoolV1 {});",
            materialize_source="",
        )
        self.assertIn(
            "ARTIFACT_PROXY_CREATION_NOT_PROJECTABLE",
            result.reasons,
        )
        self.assertIn("ARTIFACT_PORTABLE_PROXY_POOL_MISSING", result.reasons)
        self.assertIn(
            "ARTIFACT_LOADER_PROXY_RECONSTRUCTION_MISSING",
            result.reasons,
        )

    def test_process_local_overlay_identity_is_forbidden_in_portable_schema(self):
        result = audit_sources(
            projection_source=GOOD_PROJECTION,
            portable_semantic_source=GOOD_PORTABLE
            + "\nfield: RuntimeTypeRef::Overlay",
            materialize_source=GOOD_MATERIALIZE,
        )
        self.assertFalse(result.process_local_runtime_identity_absent)
        self.assertTrue(
            any(
                reason.startswith("ARTIFACT_PROCESS_LOCAL_IDENTITIES_PRESENT")
                for reason in result.reasons
            )
        )


if __name__ == "__main__":
    unittest.main()
