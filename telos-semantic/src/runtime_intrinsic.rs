//! Canonical semantic runtime-intrinsic registry (opt.proof.runtime-intrinsic-identity-and-proof).
//!
//! Maps exact canonical [`CallableId`] and [`PrimitiveKey`] identities to
//! [`RuntimeIntrinsicBinding`] descriptors derived strictly from the trusted
//! canonical native surface catalog. Selector spelling never authorizes an
//! intrinsic binding.

use crate::canonical_baseline::canonical_universe_semantic_baseline;
use crate::core_surface::universe_declaration;
use crate::identity::{CallableId, CallableOwnerId};
use crate::signature::CallableSignatureTable;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use telos_common::runtime_intrinsic::{
    RuntimeIntrinsicCoverage, RuntimeIntrinsicDomainRepresentation, RuntimeIntrinsicExecutionLaneContract, RuntimeIntrinsicFastShape, RuntimeIntrinsicOperation,
};
use telos_native_meta::PrimitiveKey;
use telos_native_surface::{NATIVE_SURFACE_CATALOG, NativeSurfaceCatalog, runtime_intrinsic_shape_spec};

/// Canonical runtime-intrinsic binding attached to one exact callable identity.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeIntrinsicBinding {
    pub operation: RuntimeIntrinsicOperation,
    pub native_key: Option<PrimitiveKey>,
    pub supported_shapes: &'static [RuntimeIntrinsicFastShape],
    pub domain_representation: RuntimeIntrinsicDomainRepresentation,
}

impl RuntimeIntrinsicBinding {
    /// Whether `shape` is a legal fast representation lane for this exact binding.
    pub fn supports_shape(&self, shape: RuntimeIntrinsicFastShape) -> bool {
        self.supported_shapes.contains(&shape)
    }

    /// Whether this exact callable domain proves that every legal operand value
    /// has physical representation `shape` under the runtime ABI.
    pub const fn proves_canonical_domain(&self, shape: RuntimeIntrinsicFastShape) -> bool {
        matches!(
            self.domain_representation,
            RuntimeIntrinsicDomainRepresentation::Canonical(canonical) if canonical as u8 == shape as u8
        )
    }
}

/// Resolves the trusted lane-specific execution contract for `(binding, shape, coverage)`.
///
/// Enforces both exact-binding shape legality and trusted operation-lane
/// availability, so an `Int`-arm binding can never acquire a `FloatFloat` lane
/// contract (or vice versa).
pub fn execution_lane_contract(
    binding: &RuntimeIntrinsicBinding,
    shape: RuntimeIntrinsicFastShape,
    coverage: RuntimeIntrinsicCoverage,
) -> Option<RuntimeIntrinsicExecutionLaneContract> {
    if !binding.supports_shape(shape) {
        return None;
    }
    binding.operation.lane_contract(shape, coverage)
}

/// Semantic half of a receiver-forwarding wrapper proof (opt.runtime.source-wrapper-intrinsics).
///
/// This is deliberately not intrinsic authority. The compiler must still prove
/// the executable body, installed method identity, boundary/traceback behavior,
/// and the actual call site. In particular, imported analysis does not retain
/// every source send-boundary fact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeIntrinsicWrapperTarget {
    pub wrapper: CallableId,
    pub delegated: CallableId,
    pub binding: RuntimeIntrinsicBinding,
    pub shape: RuntimeIntrinsicFastShape,
}

pub const WRAPPER_SEMANTIC_NORMALIZATION_VERSION: u32 = 3;

/// Certified receiver-forwarding wrapper target (`opt.runtime.source-wrapper-intrinsics`).
/// Accepts non-generic `Bytes.size` and owner-specialization-irrelevant
/// generic collection/product size getters (`List`, `Array`, `Vector`,
/// `Slice`, `Tuple`) when the delegated lane explicitly declares
/// `ignores_owner_specialization`. No recognition by wrapper name.
pub fn runtime_intrinsic_wrapper_target(snapshot: &crate::SemanticSnapshot, wrapper: &CallableId) -> Option<RuntimeIntrinsicWrapperTarget> {
    use crate::caller_contract::CallBoundaryAnalysis;
    use crate::checker::analysis::AnalysisStatus;
    use crate::types::parameter::{TypeParameterOwner, TypeTerm};
    use telos_common::runtime_intrinsic::RuntimeIntrinsicTotality;
    use telos_common::selector::SelectorKind;
    use telos_native_meta::UniverseKey;

    let signature = snapshot.callable_signatures.get(wrapper)?;
    if !signature.implementation.is_telos()
        || signature.native_id.is_some()
        || !signature.parameters.is_empty()
        || signature.generics.is_some()
        || wrapper.selector.kind != SelectorKind::Getter
        || wrapper.side != crate::identity::DispatchSide::Instance
    {
        return None;
    }
    let owner = wrapper.try_declaration_owner()?;
    let (expected_owner_key, expected_operation) = [
        (UniverseKey::Bytes, RuntimeIntrinsicOperation::BytesSize),
        (UniverseKey::List, RuntimeIntrinsicOperation::ListLength),
        (UniverseKey::Array, RuntimeIntrinsicOperation::ArrayLength),
        (UniverseKey::Vector, RuntimeIntrinsicOperation::VectorLength),
        (UniverseKey::Slice, RuntimeIntrinsicOperation::SliceLength),
        (UniverseKey::Tuple, RuntimeIntrinsicOperation::TupleSize),
    ]
    .into_iter()
    .find(|(key, _)| *owner == universe_declaration(*key))?;
    let is_generic_owner = expected_owner_key != UniverseKey::Bytes;
    // The forwarding grammar has a single exact receiver; neither a subclass
    // nor an applied owner may add dispatch or environment obligations.
    let owner_info = snapshot.declarations.get(owner)?;
    if snapshot.hierarchy.inheritance_policy(owner)?.is_base {
        return None;
    }
    if is_generic_owner {
        if owner_info.generic_signature.is_none() {
            return None;
        }
    } else if owner_info.generic_signature.is_some()
        || owner_info.generic_binder_header.is_some()
        || !matches!(snapshot.store.get(owner_info.form), crate::types::store::TypeData::Nominal { declaration } if declaration == owner)
    {
        return None;
    }
    use crate::impls::{CallableDefinitionBodyProvenance, CallableDefinitionOrigin};
    use crate::signature::{ReturnContractValidation, StaticCallContract};
    // Imported P7 does not necessarily retain a primary definition row.
    // Reject contradictory retained provenance; the executable half still
    // requires the actual installed method and its exact lexical origin.
    if snapshot.callable_definitions.get(wrapper).is_some_and(|definition| {
        !matches!(definition.origin, CallableDefinitionOrigin::PrimaryDeclaration)
            || !matches!(definition.body_provenance, CallableDefinitionBodyProvenance::SourceBody)
            || definition.inherent_body_context.is_some()
    }) || signature.static_call_contract != StaticCallContract::RuntimeOrdinary
        || !matches!(signature.return_validation, ReturnContractValidation::Satisfied(_))
        || signature.flow != telos_native_meta::ReturnFlowSpec::Value
    {
        return None;
    }
    let surface = &snapshot.surfaces.get(owner)?.instance;
    use crate::surface::MemberVisibility;
    if surface.callables_by_selector.get(&wrapper.selector) != Some(wrapper)
        || surface.callable_visibility.get(&wrapper.selector) != Some(&MemberVisibility::Public)
    {
        return None;
    }

    if snapshot
        .attribute_publications
        .get(owner)
        .is_some_and(|publication| !publication.applications.is_empty() || !publication.class_wide_targets.is_empty())
    {
        return None;
    }
    let analysis = snapshot.callable_analyses.get(wrapper)?;
    if !analysis.status.is_complete()
        || !analysis.internal_incidents.is_empty()
        || analysis.diagnostics.iter().any(|d| d.severity == crate::diagnostic::DiagnosticSeverity::Error)
        || !analysis.existential_coercions.is_empty()
    {
        return None;
    }

    // The executable normalizer independently proves GetSelf/Invoke/Return.
    // P7 supplies exactly one receiver fact and one selected call fact, not a
    // general-purpose inference from absent lowering metadata.
    if analysis.expressions.len() != 2
        || !analysis.bindings.is_empty()
        || analysis.exits.normal_returns.len() != 1
        || !analysis.exits.throws.is_empty()
        || analysis.exits.unreachable
    {
        return None;
    }
    let mut selected = None;
    let mut receiver = None;
    for expression in analysis.expressions.values() {
        if !matches!(expression.status, AnalysisStatus::Ready)
            || (!is_generic_owner && expression.call_specialization.is_some())
            || expression.checked_case_call_transfer.is_some()
            || expression.conditional_dispatch.is_some()
            || expression.conditional_capability.is_some()
            || expression.alternate_conditional_capability.is_some()
            || expression.trait_dispatch.is_some()
            || expression.case_trait_dispatch.is_some()
            || expression.bilateral_dispatch.is_some()
            || expression.bottom_intrinsic.is_some()
            || expression.contextual_realization.is_some()
            || expression.interpolation_site.is_some()
            || expression.binding_write.is_some()
            || matches!(expression.call_boundary, Some(CallBoundaryAnalysis::Checked(_)))
        {
            return None;
        }
        if let Some(callable) = &expression.callable {
            if selected.replace((callable, expression)).is_some() {
                return None;
            }
        } else if receiver.replace(expression).is_some() {
            return None;
        }
    }
    let (delegated, call) = selected?;
    let receiver = receiver?;
    use crate::types::evidence::EvidenceStatus;
    let Some(receiver_ty) = receiver.knowledge.ty() else {
        return None;
    };
    let receiver_matches_owner = if is_generic_owner {
        matches!(
            snapshot.store.get(receiver_ty),
            crate::types::store::TypeData::Applied { origin, .. } if *origin == owner_info.form
        ) || (expected_owner_key == UniverseKey::Tuple
            && matches!(snapshot.store.get(receiver_ty), crate::types::store::TypeData::Tuple(_)))
    } else {
        receiver_ty == owner_info.form
    };
    if !receiver_matches_owner
        || receiver.knowledge.status() != Some(EvidenceStatus::Established)
        || receiver.binding_read.is_some()
        || call.caller_surface.is_some_and(|ty| ty != receiver_ty)
    {
        return None;
    }
    // Source analysis must agree when the lowering-only boundary is present.
    // Imported analysis may omit it; that omission grants no authority.
    // The positive, closed-domain semantic proof here must be paired with
    // independently validated executable forwarding and boundary metadata.
    if let Some(boundary) = call.call_boundary {
        let proven = boundary.proven()?;
        if proven.arguments.is_some() || proven.result.is_some() {
            return None;
        }
    }
    if surface.callables_by_selector.get(&delegated.selector) != Some(delegated)
        || surface.callable_visibility.get(&delegated.selector) != Some(&MemberVisibility::Internal)
    {
        return None;
    }
    if delegated.owner != wrapper.owner || delegated.side != wrapper.side || delegated.selector.kind != SelectorKind::Getter || delegated == wrapper {
        return None;
    }
    let registry = RuntimeIntrinsicRegistry::canonical();
    let binding = *registry.binding_for_callable(delegated)?;
    let key = binding.native_key?;
    if key.owner != expected_owner_key
        || binding.operation != expected_operation
        || binding.operation.descriptor().operands != 1
        || binding.supported_shapes.len() != 1
    {
        return None;
    }
    if is_generic_owner {
        let spec = call.call_specialization.as_ref()?;
        if spec.callable != *delegated
            || !spec.conformances.is_empty()
            || spec.bindings.is_empty()
            || !spec
                .bindings
                .iter()
                .all(|(param, _)| snapshot.store.type_parameter(*param).owner == TypeParameterOwner::Declaration(owner.clone()))
        {
            return None;
        }
    } else if call.call_specialization.is_some() {
        return None;
    }
    let native = NATIVE_SURFACE_CATALOG.find(key)?;
    if native.visibility() != telos_native_meta::NativeVisibility::Internal {
        return None;
    }
    let target_signature = snapshot.callable_signatures.get(delegated)?;
    if target_signature.native_id != Some(telos_native_surface::NativeSurfaceId(key))
        || !target_signature.parameters.is_empty()
        || target_signature.generics.is_some()
        || target_signature.static_call_contract != StaticCallContract::RuntimeOrdinary
        || target_signature.flow != telos_native_meta::ReturnFlowSpec::Value
        || target_signature.effects != telos_native_meta::EffectSpec::Pure
    {
        return None;
    }
    let (Some(TypeTerm::Canonical(wrapper_result)), Some(TypeTerm::Canonical(delegate_result))) =
        (signature.declared_return.known_term(), target_signature.declared_return.known_term())
    else {
        return None;
    };
    if wrapper_result != delegate_result
        || !matches!(
            snapshot.store.get(*wrapper_result),
            crate::types::store::TypeData::Nominal { declaration } if *declaration == universe_declaration(UniverseKey::Int)
        )
    {
        return None;
    }
    let exit = &analysis.exits.normal_returns[0];
    if call.knowledge.ty() != Some(*delegate_result) || exit.publication_knowledge().ty() != Some(*wrapper_result) {
        return None;
    }
    let shape = binding.supported_shapes[0];
    let lane = registry.execution_lane_contract(&binding, shape, RuntimeIntrinsicCoverage::FastShapeOnly)?;
    if lane.totality != RuntimeIntrinsicTotality::TotalOnFastShape
        || lane.may_allocate
        || lane.may_raise
        || lane.may_decline
        || lane.may_reenter
        || lane.requires_call_environment
        || lane.requires_caller_authority
        || lane.requires_native_context
        || (is_generic_owner && !lane.ignores_owner_specialization)
    {
        return None;
    }
    Some(RuntimeIntrinsicWrapperTarget {
        wrapper: wrapper.clone(),
        delegated: delegated.clone(),
        binding,
        shape,
    })
}

/// Canonical runtime-intrinsic registry keyed by exact [`CallableId`] and
/// exact [`PrimitiveKey`] (preserving typed-arm identity).
#[derive(Clone, Debug, Default)]
pub struct RuntimeIntrinsicRegistry {
    by_callable: BTreeMap<CallableId, RuntimeIntrinsicBinding>,
    by_native_key: BTreeMap<PrimitiveKey, RuntimeIntrinsicBinding>,
}

impl RuntimeIntrinsicRegistry {
    /// Returns the process-shared canonical runtime-intrinsic registry derived
    /// from [`NATIVE_SURFACE_CATALOG`] and the canonical Universe baseline.
    pub fn canonical() -> &'static Self {
        static REGISTRY: OnceLock<RuntimeIntrinsicRegistry> = OnceLock::new();
        REGISTRY.get_or_init(|| {
            let baseline = canonical_universe_semantic_baseline();
            Self::from_catalog_and_signatures(&NATIVE_SURFACE_CATALOG, &baseline.base_callable_signatures)
        })
    }

    /// Builds a registry from an explicit native surface catalog and canonical
    /// callable signature table.
    pub fn from_catalog_and_signatures(catalog: &NativeSurfaceCatalog, signatures: &CallableSignatureTable) -> Self {
        let mut by_callable = BTreeMap::new();
        let mut by_native_key = BTreeMap::new();

        for record in catalog.iter() {
            let Some(operation) = record.runtime_intrinsic() else {
                continue;
            };
            let key = record.surface.key;
            let Some((supported_shapes, domain_representation)) = runtime_intrinsic_shape_spec(operation, key) else {
                continue;
            };
            let binding = RuntimeIntrinsicBinding {
                operation,
                native_key: Some(key),
                supported_shapes,
                domain_representation,
            };

            // Preserve the exact `PrimitiveKey`, including typed-arm identity.
            let previous_key = by_native_key.insert(key, binding);
            debug_assert!(
                previous_key.is_none(),
                "duplicate runtime_intrinsic PrimitiveKey {key:?} in canonical native catalog"
            );

            let owner = CallableOwnerId::Declaration(universe_declaration(key.owner));
            let expected_native_id = record.id();
            for (callable, signature) in signatures.iter_owner(&owner) {
                if signature.native_id == Some(expected_native_id) {
                    let previous_callable = by_callable.insert(callable.clone(), binding);
                    debug_assert!(
                        previous_callable.is_none(),
                        "duplicate runtime_intrinsic CallableId {callable:?} in canonical registry"
                    );
                }
            }
        }

        Self { by_callable, by_native_key }
    }

    /// Looks up the canonical runtime-intrinsic binding for an exact callable.
    pub fn binding_for_callable(&self, callable: &CallableId) -> Option<&RuntimeIntrinsicBinding> {
        self.by_callable.get(callable)
    }

    /// Looks up the canonical runtime-intrinsic binding for an exact native key
    /// (including typed arm).
    pub fn binding_for_native_key(&self, key: &PrimitiveKey) -> Option<&RuntimeIntrinsicBinding> {
        self.by_native_key.get(key)
    }

    /// Resolves the trusted lane contract for `(binding, shape, coverage)`.
    pub fn execution_lane_contract(
        &self,
        binding: &RuntimeIntrinsicBinding,
        shape: RuntimeIntrinsicFastShape,
        coverage: RuntimeIntrinsicCoverage,
    ) -> Option<RuntimeIntrinsicExecutionLaneContract> {
        execution_lane_contract(binding, shape, coverage)
    }

    /// Iterates over all exact-callable bindings in canonical key order.
    pub fn iter_callables(&self) -> impl Iterator<Item = (&CallableId, &RuntimeIntrinsicBinding)> {
        self.by_callable.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{DeclarationId, DispatchSide};
    use telos_common::runtime_intrinsic::RuntimeIntrinsicTotality;
    use telos_common::selector::{Selector, SelectorSlot};
    use telos_modules::identity::{ModuleId, ModulePath, ResolvedProjectId};
    use telos_native_meta::{NativeDispatch, UniverseKey};

    #[test]
    fn canonical_registry_maps_exact_number_mul_typed_arms() {
        let registry = RuntimeIntrinsicRegistry::canonical();
        let baseline = canonical_universe_semantic_baseline();

        let int_key = PrimitiveKey {
            owner: UniverseKey::Number,
            side: NativeDispatch::Instance,
            selector: "*(_)",
            arm: "Int",
        };
        let float_key = PrimitiveKey {
            owner: UniverseKey::Number,
            side: NativeDispatch::Instance,
            selector: "*(_)",
            arm: "Float",
        };

        let key_binding = registry
            .binding_for_native_key(&int_key)
            .expect("Number::*(_) Int arm must be registered by exact PrimitiveKey");
        assert_eq!(key_binding.operation, RuntimeIntrinsicOperation::NumberMul);
        assert_eq!(key_binding.native_key, Some(int_key));
        assert_eq!(key_binding.supported_shapes, &[RuntimeIntrinsicFastShape::ImmediateIntImmediateInt]);
        assert_eq!(key_binding.domain_representation, RuntimeIntrinsicDomainRepresentation::Variable);
        assert!(!key_binding.proves_canonical_domain(RuntimeIntrinsicFastShape::ImmediateIntImmediateInt));

        let float_binding = registry.binding_for_native_key(&float_key).expect("exact Float arm");
        assert_eq!(float_binding.operation, RuntimeIntrinsicOperation::NumberMul);
        assert_eq!(float_binding.supported_shapes, &[RuntimeIntrinsicFastShape::FloatFloat]);
        assert!(!float_binding.proves_canonical_domain(RuntimeIntrinsicFastShape::FloatFloat));

        let number_owner = CallableOwnerId::Declaration(universe_declaration(UniverseKey::Number));
        let int_native_id = telos_native_surface::NativeSurfaceId(int_key);
        let float_native_id = telos_native_surface::NativeSurfaceId(float_key);

        let (int_callable, _) = baseline
            .base_callable_signatures
            .iter_owner(&number_owner)
            .find(|(_, sig)| sig.native_id == Some(int_native_id))
            .expect("canonical Universe baseline must bind Number::*(_) Int arm");
        let (float_callable, _) = baseline
            .base_callable_signatures
            .iter_owner(&number_owner)
            .find(|(_, sig)| sig.native_id == Some(float_native_id))
            .expect("canonical Universe baseline must bind Number::*(_) Float arm");

        assert_ne!(int_callable, float_callable, "typed arms must have distinct CallableIds");

        let callable_binding = registry
            .binding_for_callable(int_callable)
            .expect("Number::*(_) Int arm CallableId must resolve in canonical registry");
        assert_eq!(callable_binding, key_binding);

        assert_eq!(registry.binding_for_callable(float_callable), Some(float_binding));
        assert_eq!(
            registry.execution_lane_contract(
                float_binding,
                RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
                RuntimeIntrinsicCoverage::FastShapeOnly
            ),
            None
        );

        let int_contract = registry
            .execution_lane_contract(
                callable_binding,
                RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
                RuntimeIntrinsicCoverage::FastShapeOnly,
            )
            .expect("Int arm binding must resolve ImmediateIntImmediateInt fast lane contract");
        assert_eq!(int_contract.totality, RuntimeIntrinsicTotality::TotalOnFastShape);
        assert!(int_contract.may_allocate);
        assert!(int_contract.may_raise);
        assert!(!int_contract.supports_micro_run);

        assert_eq!(
            registry.execution_lane_contract(callable_binding, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly,),
            None,
            "Int arm binding must reject FloatFloat lane contract"
        );
    }

    #[test]
    fn canonical_registry_rejects_unrelated_user_callable_with_same_selector() {
        let registry = RuntimeIntrinsicRegistry::canonical();
        let user_module = ModuleId::resolved(ResolvedProjectId::from_raw(99), ModulePath::root());
        let user_decl = DeclarationId::new(user_module, "MyNumber".into());
        let mul_selector = Selector::method("*", vec![SelectorSlot::Positional]).expect("valid selector");
        let user_callable = CallableId::new(user_decl, mul_selector, DispatchSide::Instance);

        assert_eq!(registry.binding_for_callable(&user_callable), None);
    }
}
