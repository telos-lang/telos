"""Authored mutation controls for the interception authority source audit.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .interception_authority_audit import audit_sources


GOOD_DISPATCH = """
export native primitive class Invocation<S, Site, Arm> is Object {
  native arguments -> Arm::Arguments
  selector -> Selector { self.message.selector }
  native typeArguments -> PositionalPack<TypeDescriptor>
  native message -> Message<Site::Arguments, Site::Result>
  native proceed() -> Arm::Result
  native proceed(with arguments: Arm::Arguments) -> Arm::Result
  native forward(to target: S) -> Arm::Result
}
"""

GOOD_FUNCTION = """
export native primitive class Proceed<S, Arm> is Function {
  native callWith(_ arguments: Arm::Arguments) -> Arm::Result
}
"""

GOOD_HEAP = """
pub struct InterceptionCall {
    target: Value,
    arm: ObjRef,
    site_key: RuntimeTypeRef,
    arm_key: RuntimeTypeRef,
    access_class: Option<ClassId>,
    access_origin: RuntimeAccessOrigin,
}
"""

GOOD_DESCRIPTOR = """
match node {
    RuntimeOverlayTypeNode::CallKey(_) => Err(MaterializeError::UnsupportedRuntimeType(
        "runtime call keys have no canonical TypeDescriptor case".into(),
    )),
}
"""

GOOD_OBJECT = """
export base native primitive class Object is Any {
  internal native rawAttributes -> Dynamic
}
"""

GOOD_IMPLS = """
if StructuralUniverseIds::is_canonical_structural_capability(&trait_declaration)
    || DispatchUniverseIds::is_canonical_dispatch_capability(&trait_declaration)
{
    diagnostics.push(SemanticDiagnostic::error(
        DiagnosticCode::ConformanceCompilerDerivedTrait
    ));
}
"""

GOOD_IDENTITY = """
pub fn is_dispatch_capability(&self, decl: &DeclarationId) -> bool {
    decl == &self.call || decl == &self.intercepted
}
"""


class InterceptionAuthorityAuditTests(unittest.TestCase):
    def audit(
        self,
        dispatch=GOOD_DISPATCH,
        function_source=GOOD_FUNCTION,
        heap=GOOD_HEAP,
        descriptor=GOOD_DESCRIPTOR,
        reflection=("", ""),
        object_source=GOOD_OBJECT,
        impls_source=GOOD_IMPLS,
        identity_source=GOOD_IDENTITY,
    ):
        return audit_sources(
            dispatch_source=dispatch,
            function_source=function_source,
            heap_interception_source=heap,
            descriptor_materialize_source=descriptor,
            reflection_sources=tuple(reflection),
            object_source=object_source,
            impls_source=impls_source,
            dispatch_identity_source=identity_source,
        )

    def test_expected_current_shape_passes_source_audit(self):
        result = self.audit()
        self.assertTrue(result.ok, result.reasons)
        self.assertIn(
            "AUTH_CALL_KEY_CANONICAL_DESCRIPTOR_MATERIALIZATION_REJECTED",
            result.observations,
        )

    def test_invocation_source_constructor_is_rejected(self):
        dispatch = GOOD_DISPATCH.replace(
            "native arguments -> Arm::Arguments",
            "init Self() {}\n  native arguments -> Arm::Arguments",
        )
        result = self.audit(dispatch=dispatch)
        self.assertIn(
            "AUTH_INVOCATION_SOURCE_CONSTRUCTOR_DECLARED",
            result.reasons,
        )

    def test_proceed_source_constructor_is_rejected(self):
        function_source = GOOD_FUNCTION.replace(
            "native callWith",
            "init Self() {}\n  native callWith",
        )
        result = self.audit(function_source=function_source)
        self.assertIn(
            "AUTH_PROCEED_SOURCE_CONSTRUCTOR_DECLARED",
            result.reasons,
        )

    def test_dispatch_explicit_impl_seal_is_required(self):
        result = self.audit(impls_source="")
        self.assertIn(
            "AUTH_DISPATCH_EXPLICIT_IMPL_SEAL_MISSING",
            result.reasons,
        )

    def test_call_and_intercepted_must_both_be_in_dispatch_seal_set(self):
        result = self.audit(
            identity_source="""
pub fn is_dispatch_capability(&self, decl: &DeclarationId) -> bool {
    decl == &self.call
}
"""
        )
        self.assertIn(
            "AUTH_INTERCEPTED_NOT_IN_DISPATCH_SEAL_SET",
            result.reasons,
        )

    def test_public_target_projection_is_rejected(self):
        dispatch = GOOD_DISPATCH.replace(
            "native arguments -> Arm::Arguments",
            "native target -> S\n  native arguments -> Arm::Arguments",
        )
        result = self.audit(dispatch=dispatch)
        self.assertFalse(result.ok)
        self.assertTrue(
            any(
                reason.startswith(
                    "AUTH_INVOCATION_EXPOSES_SENSITIVE_MEMBER"
                )
                for reason in result.reasons
            )
        )

    def test_public_host_field_is_rejected(self):
        heap = GOOD_HEAP.replace(
            "    target: Value,",
            "    pub target: Value,",
        )
        result = self.audit(heap=heap)
        self.assertIn(
            "AUTH_INTERCEPTION_CALL_SENSITIVE_FIELD_PUBLIC",
            result.reasons,
        )

    def test_call_key_descriptor_materialization_is_rejected(self):
        descriptor = """
match node {
    RuntimeOverlayTypeNode::CallKey(key) =>
        materialize_call_key_descriptor(key),
}
"""
        result = self.audit(descriptor=descriptor)
        self.assertIn(
            "AUTH_CALL_KEY_DESCRIPTOR_MATERIALIZATION_BOUNDARY_MISSING",
            result.reasons,
        )

    def test_generic_reflection_branch_on_interception_is_rejected(self):
        result = self.audit(
            reflection=(
                "match object { Object::Interception(value) => value.target }",
            )
        )
        self.assertIn(
            "AUTH_GENERIC_REFLECTION_BRANCHES_ON_INTERCEPTION",
            result.reasons,
        )

    def test_public_raw_attributes_channel_is_rejected(self):
        result = self.audit(
            object_source="""
export base native primitive class Object is Any {
  native rawAttributes -> Dynamic
}
"""
        )
        self.assertIn(
            "AUTH_RAW_ATTRIBUTES_NOT_INTERNAL",
            result.reasons,
        )


if __name__ == "__main__":
    unittest.main()
