import unittest

from .interception_ratified_surface_audit import audit_sources


RATIFIED_DISPATCH = """
trait CallSite<S> {}
trait Call<S> |= CallSite<S> {}
trait ArmOf<S> |= CallSite<S> {}
trait Intercepted<S> |= ArmOf<S> {}
trait MappedArmOf<S, FA, FR> |= ArmOf<TransformedSurface<S, FA, FR>> {}
class Invocation<S, Site |= CallSite<S>, Arm |= Intercepted<S>> {}
class Transformation<S, FA, FR, Site, ExposedArm> {}
trait LowerArguments<FA> {}
trait TransformSend<S, FA, FR> {}
type TransformedSurface<S, FA, FR>
"""

RATIFIED_FUNCTION = """
class Proceed<S, Arm |= ArmOf<S>> {}
"""

RATIFIED_PROXY = """
class Proxy {
  Self.transforming<S, T, FA, FR, X>() -> TransformedSurface<S, FA, FR>
}
"""


class RatifiedSurfaceAuditTests(unittest.TestCase):
    def test_ratified_shape_passes_without_withdrawn_residue(self):
        audit = audit_sources(
            dispatch_universe=RATIFIED_DISPATCH,
            function_universe=RATIFIED_FUNCTION,
            proxy_universe=RATIFIED_PROXY,
            runtime_sources=("live requirement dispatch",),
        )
        self.assertFalse(audit.reasons)
        self.assertTrue(audit.universe_evidence_hierarchy)
        self.assertTrue(audit.runtime_rekey_absent)
        self.assertTrue(audit.handler_text_lookup_absent)

    def test_pre_ratification_shape_reports_precise_failures(self):
        audit = audit_sources(
            dispatch_universe=(
                "trait Call<S> {}\n"
                "trait Intercepted<S> |= Call<S> {}\n"
                "intrinsic type Rekey<C,T>\n"
                "class Invocation<S, Site |= Call<S>, Arm |= Intercepted<S>> {}\n"
            ),
            function_universe="class Proceed<S, Arm |= Call<S>> {}",
            proxy_universe="Rekey<Arm,T> rekeyedResult",
            runtime_sources=(
                "RuntimeResultRekeyWitness rekey_result_call_key "
                "InterceptionHandler::Lookup AROUND_SELECTOR",
            ),
        )
        self.assertIn("RATIFIED_EVIDENCE_HIERARCHY_MISSING", audit.reasons)
        self.assertIn("INVOCATION_CALLSITE_BOUND_MISSING", audit.reasons)
        self.assertIn("PROCEED_ARMOF_BOUND_MISSING", audit.reasons)
        self.assertIn("TRANSFORMATION_SURFACE_MISSING", audit.reasons)
        self.assertIn("EXECUTABLE_REKEY_STILL_PRESENT", audit.reasons)
        self.assertIn("RUNTIME_REKEY_STILL_PRESENT", audit.reasons)
        self.assertIn("HANDLER_TEXT_LOOKUP_STILL_PRESENT", audit.reasons)


if __name__ == "__main__":
    unittest.main()
