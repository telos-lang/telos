"""Authored mutation controls for production proxy-stub synthesis audit.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .interception_proxy_synthesis_audit import audit_proxy_synthesis


CURRENT_PROXY = """
export class Proxy {
  Self.of<T, I>(target: T, via interceptor: I) -> T::Surface
  where T: Object, T: Surface, I: Interceptor<T::Surface> {
    target
  }

  Self.transforming<T, U, X>(target: T, via transformer: X) -> U
  where T: Object, T: Surface, U: Protocol, X: Transformer<T::Surface, U> {
    target
  }
}
"""

METHOD_WITH_STUB = """
pub enum MethodKind {
    Bytecode,
    Native,
    ProxyStub,
}
"""

INTERCEPTION = """
pub struct InterceptionRequest {
    pub target: Value,
    pub selector: Symbol,
    pub arguments: Vec<Value>,
    pub type_arguments: Option<Vec<RuntimeTypeRef>>,
    pub surface: RuntimeTypeRef,
    pub site_contract: Arc<DataConstructionLoweringSpec>,
    pub caller_environment: RuntimeTypeEnvironmentId,
    pub access_class: Option<ClassId>,
    pub access_origin: RuntimeAccessOrigin,
}
pub fn deliver_interception(&mut self, request: InterceptionRequest) {}
fn resolve_interception_target(&mut self, selector: Symbol) {
    self.lookup_rest_method(selector);
}
"""

READY_PROXY = """
export class Proxy {
  native Self.of<T, I>(target: T, via interceptor: I) -> T::Surface
  where T: Object, T: Surface, I: Interceptor<T::Surface>

  native Self.transforming<T, U, X>(target: T, via transformer: X) -> U
  where T: Object, T: Surface, U: Protocol, X: Transformer<T::Surface, U>
}
"""


class ProxySynthesisAuditTests(unittest.TestCase):
    def audit(
        self,
        proxy_source=CURRENT_PROXY,
        synthesis_sources=("",),
        dispatch_sources=("",),
        interception_source=INTERCEPTION,
    ):
        return audit_proxy_synthesis(
            proxy_source=proxy_source,
            method_source=METHOD_WITH_STUB,
            interception_source=interception_source,
            synthesis_sources=tuple(synthesis_sources),
            dispatch_sources=tuple(dispatch_sources),
        )

    def test_current_shape_has_plumbing_but_no_synthesis(self):
        result = self.audit()
        self.assertFalse(result.ordinary_ready)
        self.assertFalse(result.transforming_ready)
        self.assertIn(
            "PROXY_OF_PLACEHOLDER_RETURNS_TARGET",
            result.reasons,
        )
        self.assertIn(
            "PROXY_STUB_CONSTRUCTION_NOT_FOUND",
            result.reasons,
        )
        self.assertIn(
            "PROXY_STUB_DISPATCH_DIVERSION_NOT_FOUND",
            result.reasons,
        )
        self.assertIn(
            "PROXY_STUB_METHOD_KIND_EXISTS",
            result.observations,
        )
        self.assertIn(
            "PROXY_INTERCEPTION_DELIVERY_PLUMBING_EXISTS",
            result.observations,
        )

    def test_method_kind_without_stub_installation_is_insufficient(self):
        result = self.audit(
            proxy_source=READY_PROXY,
        )
        self.assertFalse(result.ordinary_ready)
        self.assertIn(
            "PROXY_STUB_CONSTRUCTION_NOT_FOUND",
            result.reasons,
        )

    def test_stub_installation_without_dispatch_diversion_is_insufficient(self):
        result = self.audit(
            proxy_source=READY_PROXY,
            synthesis_sources=(
                "kind: MethodKind::ProxyStub",
                "rekey_result_only",
            ),
            interception_source=INTERCEPTION.replace(
                "pub site_contract:",
                "pub source_site_contract:"
                "\n    pub external_caller_contract:"
                "\n    pub caller_result_type:"
                "\n    pub site_contract:",
            ),
        )
        self.assertFalse(result.ordinary_ready)
        self.assertIn(
            "PROXY_STUB_DISPATCH_DIVERSION_NOT_FOUND",
            result.reasons,
        )

    def test_transformer_needs_source_site_and_external_caller_contracts(self):
        result = self.audit(
            proxy_source=READY_PROXY,
            synthesis_sources=(
                "kind: MethodKind::ProxyStub",
                "rekey_result_only",
            ),
            dispatch_sources=(
                "let request = InterceptionRequest { ... };"
                " vm.deliver_interception(request);",
            ),
        )
        self.assertTrue(result.ordinary_ready, result.reasons)
        self.assertFalse(result.transforming_ready)
        self.assertIn(
            "PROXY_TRANSFORM_SOURCE_SITE_AND_EXTERNAL_CALLER_CONFLATED",
            result.reasons,
        )

    def test_complete_source_shape_closes_static_audit(self):
        interception = INTERCEPTION.replace(
            "pub site_contract: Arc<DataConstructionLoweringSpec>,",
            "pub source_site_contract: Arc<DataConstructionLoweringSpec>,"
            "\n    pub external_caller_contract: Arc<DataConstructionLoweringSpec>,"
            "\n    pub caller_result_type: RuntimeTypeRef,"
            "\n    pub site_contract: Arc<DataConstructionLoweringSpec>,",
        )
        result = self.audit(
            proxy_source=READY_PROXY,
            synthesis_sources=(
                "kind: MethodKind::ProxyStub",
                "rekey_result_only",
            ),
            dispatch_sources=(
                "let request = InterceptionRequest { ... };"
                " vm.deliver_interception(request);",
            ),
            interception_source=interception,
        )
        self.assertTrue(result.ordinary_ready, result.reasons)
        self.assertTrue(result.transforming_ready, result.reasons)

    def test_runtime_request_retains_rest_and_creator_authority_inputs(self):
        result = self.audit()
        self.assertIn(
            "PROXY_REQUEST_EXACT_SELECTOR_PRESENT",
            result.observations,
        )
        self.assertIn(
            "PROXY_REQUEST_FIXED_G_PRESENT",
            result.observations,
        )
        self.assertIn(
            "PROXY_REQUEST_CREATOR_CLASS_AUTHORITY_PRESENT",
            result.observations,
        )
        self.assertIn(
            "PROXY_VM_CAN_RESOLVE_REST_FROM_EXACT_SELECTOR",
            result.observations,
        )


if __name__ == "__main__":
    unittest.main()
