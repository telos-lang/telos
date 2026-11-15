"""Authored mutation controls for production target-finality transport audit.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .interception_finality_audit import audit_finality_transport


SEMANTIC_ROW = """
pub struct SurfaceRouteArm {
    pub signature: TypeId,
    pub is_final: bool,
    pub routable: bool,
}
"""

CURRENT_LOWERING = """
pub struct RouteArmLoweringSpec {
    pub rank: u16,
    pub arm_count: u16,
    pub slots: Box<[(u16, Box<[DeclarationId]>)]>,
}
"""

CURRENT_METHOD = """
pub struct RouteArmRuntime {
    pub rank: u16,
    pub arm_count: u16,
}
pub struct MethodObject {
    pub kind: MethodKind,
    pub route: Option<Box<MethodRoute>>,
}
"""

CURRENT_INTERCEPTION = """
pub fn capture_intercepted_call(&mut self, request: InterceptionRequest) -> PhResult<Value> {
    let resolved = self.resolve_interception_target(...)?;
    self.make_invocation(resolved)
}
pub fn deliver_interception(&mut self, interceptor: Value, request: InterceptionRequest) -> VmDriveResult<Value> {
    let invocation = self.capture_intercepted_call(request)?;
    self.call_around(interceptor, invocation)
}
"""


class InterceptionFinalityAuditTests(unittest.TestCase):
    def audit(
        self,
        lowering=CURRENT_LOWERING,
        method=CURRENT_METHOD,
        interception=CURRENT_INTERCEPTION,
    ):
        return audit_finality_transport(
            semantic_row_source=SEMANTIC_ROW,
            semantic_lowering_source=lowering,
            method_source=method,
            interception_source=interception,
        )

    def test_current_shape_is_not_ready_for_target_final_bypass(self):
        result = self.audit()
        self.assertFalse(result.ready)
        self.assertIn(
            "FINALITY_DROPPED_BY_ROUTE_ARM_LOWERING",
            result.reasons,
        )
        self.assertIn(
            "FINALITY_NOT_RETAINED_ON_RUNTIME_SELECTED_ARM",
            result.reasons,
        )
        self.assertIn(
            "FINALITY_NOT_CHECKED_BEFORE_HANDLER_DELIVERY",
            result.reasons,
        )
        self.assertIn(
            "FINALITY_NO_ENTRY_TARGET_WITNESS_IN_INTERCEPTION_STATE",
            result.reasons,
        )

    def test_metadata_without_delivery_gate_is_insufficient(self):
        lowering = """
pub struct RouteArmLoweringSpec {
    pub rank: u16,
    pub is_final: bool,
}
"""
        method = """
pub struct RouteArmRuntime {
    pub rank: u16,
    pub is_final: bool,
}
pub struct MethodObject {
    pub kind: MethodKind,
}
"""
        result = self.audit(
            lowering=lowering,
            method=method,
        )
        self.assertFalse(result.ready)
        self.assertIn(
            "FINALITY_NOT_CHECKED_BEFORE_HANDLER_DELIVERY",
            result.reasons,
        )

    def test_source_finality_without_entry_target_witness_is_insufficient(self):
        lowering = """
pub struct RouteArmLoweringSpec {
    pub rank: u16,
    pub is_final: bool,
}
"""
        method = """
pub struct RouteArmRuntime {
    pub rank: u16,
    pub is_final: bool,
}
pub struct MethodObject {
    pub kind: MethodKind,
}
"""
        interception = """
pub fn capture_intercepted_call(&mut self, request: InterceptionRequest) -> PhResult<Value> {
    let is_final = request.source_arm_is_final;
    self.make_invocation(is_final)
}
pub fn deliver_interception(&mut self, interceptor: Value, request: InterceptionRequest) -> VmDriveResult<Value> {
    let invocation = self.capture_intercepted_call(request)?;
    if request.source_arm_is_final { return self.direct_target(); }
    self.call_around(interceptor, invocation)
}
"""
        result = self.audit(
            lowering=lowering,
            method=method,
            interception=interception,
        )
        self.assertFalse(result.ready)
        self.assertIn(
            "FINALITY_NO_ENTRY_TARGET_WITNESS_IN_INTERCEPTION_STATE",
            result.reasons,
        )

    def test_entry_target_finality_transport_closes_static_gate(self):
        lowering = """
pub struct RouteArmLoweringSpec {
    pub rank: u16,
    pub is_final: bool,
}
"""
        method = """
pub struct RouteArmRuntime {
    pub rank: u16,
    pub is_final: bool,
}
pub struct MethodObject {
    pub kind: MethodKind,
}
"""
        interception = """
pub fn capture_intercepted_call(&mut self, request: InterceptionRequest) -> PhResult<Value> {
    let entry_target = self.resolve_interception_target(...)?;
    let target_final = entry_target.is_final;
    self.make_invocation(entry_target, target_final)
}
pub fn deliver_interception(&mut self, interceptor: Value, request: InterceptionRequest) -> VmDriveResult<Value> {
    let invocation = self.capture_intercepted_call(request)?;
    if invocation.target_final {
        return self.final_bypass(invocation.entry_target);
    }
    self.call_around(interceptor, invocation)
}
"""
        result = self.audit(
            lowering=lowering,
            method=method,
            interception=interception,
        )
        self.assertTrue(result.ready, result.reasons)


if __name__ == "__main__":
    unittest.main()
