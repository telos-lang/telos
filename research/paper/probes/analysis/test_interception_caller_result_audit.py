"""Authored controls for transformed caller Result source correspondence.

Status: AUTHORED_NOT_RUN / UNCHECKED.
"""

import unittest

from .interception_caller_result_audit import audit_sources


GOOD_PROJECTION = r"""
match operation {
  IntrinsicTypeOperation::ProtocolMapResults
  | IntrinsicTypeOperation::ProtocolMapArguments => {
    let results = operation == IntrinsicTypeOperation::ProtocolMapResults;
    entry.arms = map_surface_arms(store, &entry.arms, transform, results, context)?;
  }
}

fn map_surface_arms(
    store: &mut TypeStore,
    arms: &[SurfaceRouteArm],
    transform: TypeId,
    results: bool,
    context: &mut ProjectionNormalizationContext<'_>,
) -> Option<Box<[SurfaceRouteArm]>> {
  for arm in arms {
    if arm.is_final || !arm.routable {
      mapped.push(*arm);
      continue;
    }
    let signature = match store.get(arm.signature).clone() {
      TypeData::Callable(callable) => {
        let mut callable = callable;
        if results {
          callable.return_type = apply(store, callable.return_type)?;
        } else {
          let mut parameters = callable.parameters.to_vec();
          for parameter in &mut parameters {
            parameter.ty = apply(store, parameter.ty)?;
          }
          callable.parameters = parameters.into_boxed_slice();
        }
        store.callable(callable)
      }
      _ => return None,
    };
  }
}
fn normalize_type_pack_lane() {}
"""

GOOD_CALL = r"""
fn apply_route_call(
    ctx: &mut CheckingContext<'_>,
    target: &CallableApplicationTarget,
    route: &DeclaredRouteSet,
    arguments: &[ApplicationArgument<'_>],
    expected: &ExpectedType,
) -> CallCheckResult {
  let application = crate::routes::apply_route(
    &mut env,
    route,
    &route_arguments
  );
  match application {
    Ok(RouteApplication::Static { arm }) => {
      let signature = arm_signatures[arm].clone();
      apply_resolved_callable_unnormalized(signature)
    }
    Ok(RouteApplication::Residual { candidates, results, .. }) => {
      let mut residual = arm_signatures[candidates[0]].clone();
      let result_types = results
        .iter()
        .filter_map(|&arm| arm_signatures[arm].return_type.ty())
        .collect::<Vec<_>>();
      residual.return_type = TypeKnowledge::assumed(
        ctx.store.union(&result_types),
        EvidenceOrigin::CallableSignature
      );
      apply_resolved_callable_unnormalized(residual)
    }
    Err(error) => failure(error),
  }
}

fn apply_resolved_callable_unnormalized() {}
"""

GOOD_STORE = r"""
pub fn union(&mut self, members: &[TypeId]) -> TypeId {
  let mut flattened = Vec::new();
  self.collect_union_members(members, &mut flattened);
  flattened.sort_unstable_by_key(|t| t.0);
  flattened.dedup();
  if flattened.iter().any(|&t| t == self.any()) {
    return self.any();
  }
  if flattened.len() > 1 {
    flattened.retain(|&t| t != self.never());
  }
  self.intern_with_kind(TypeData::Union(flattened.into_boxed_slice()), KindId::TYPE)
}

fn collect_union_members() {}
"""

GOOD_PROXY = r"""
export class Proxy {
  Self.transforming<T, U, X>(_ target: T, via transformer: X) -> U
    where U |= Protocol, X |= Transformer<T::Surface, U>
  {
    target
  }
}
"""


class CallerResultSourceAuditTests(unittest.TestCase):
    def audit(
        self,
        *,
        projection=GOOD_PROJECTION,
        call=GOOD_CALL,
        store=GOOD_STORE,
        proxy=GOOD_PROXY,
        runtime=(),
    ):
        return audit_sources(
            projection_source=projection,
            call_source=call,
            store_source=store,
            proxy_source=proxy,
            proxy_runtime_sources=runtime,
        )

    def test_current_shape_is_accepted_as_source_correspondence(self):
        result = self.audit()
        self.assertTrue(result.source_correspondence_ok, result.reasons)
        self.assertFalse(result.executable_transform_ready)
        self.assertIn(
            "CALLER_RESULT_PROXY_TRANSFORMING_PLACEHOLDER_TARGET",
            result.observations,
        )

    def test_result_mapping_must_not_mutate_argument_domain(self):
        projection = GOOD_PROJECTION.replace(
            "callable.return_type = apply(store, callable.return_type)?;",
            """callable.return_type = apply(store, callable.return_type)?;
          callable.parameters = rewritten_parameters;""",
        )
        result = self.audit(projection=projection)
        self.assertIn(
            "CALLER_RESULT_RESULT_MAP_MUTATES_ARGUMENT_DOMAIN",
            result.reasons,
        )

    def test_mapping_must_skip_final_and_nonroutable_arms(self):
        projection = GOOD_PROJECTION.replace(
            "if arm.is_final || !arm.routable {",
            "if false {",
        )
        result = self.audit(projection=projection)
        self.assertIn(
            "CALLER_RESULT_MAP_DOES_NOT_SKIP_FINAL_OR_NONROUTABLE",
            result.reasons,
        )

    def test_residual_result_must_use_least_covering_result_arms(self):
        call = GOOD_CALL.replace(
            "let result_types = results",
            "let result_types = candidates",
        )
        result = self.audit(call=call)
        self.assertIn(
            "CALLER_RESULT_RESIDUAL_NOT_KEYED_BY_RESULT_ARMS",
            result.reasons,
        )
        self.assertIn(
            "CALLER_RESULT_RESIDUAL_USES_CANDIDATES_FOR_RESULTS",
            result.reasons,
        )

    def test_residual_result_must_use_canonical_union(self):
        call = GOOD_CALL.replace(
            "ctx.store.union(&result_types)",
            "ctx.store.any()",
        )
        result = self.audit(call=call)
        self.assertIn(
            "CALLER_RESULT_RESIDUAL_NOT_CANONICAL_UNION",
            result.reasons,
        )

    def test_union_normalization_shape_is_part_of_correspondence(self):
        store = GOOD_STORE.replace(
            "flattened.dedup();",
            "",
        )
        result = self.audit(store=store)
        self.assertIn(
            "CALLER_RESULT_UNION_NOT_DEDUPED",
            result.reasons,
        )

    def test_runtime_hook_candidate_does_not_change_static_result_proof(self):
        result = self.audit(
            runtime=("fn synthesize_proxy() { /* ProxyStub */ }",)
        )
        self.assertTrue(result.source_correspondence_ok, result.reasons)
        self.assertTrue(result.executable_transform_ready)
        self.assertIn(
            "CALLER_RESULT_PROXY_RUNTIME_HOOK_CANDIDATE_PRESENT",
            result.observations,
        )


if __name__ == "__main__":
    unittest.main()
