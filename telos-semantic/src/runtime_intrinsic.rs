//! Canonical semantic runtime-intrinsic registry (RIF-001).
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
    RuntimeIntrinsicCoverage, RuntimeIntrinsicDomainRepresentation, RuntimeIntrinsicExecutionLaneContract, RuntimeIntrinsicFastShape,
    RuntimeIntrinsicOperation,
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

        Self {
            by_callable,
            by_native_key,
        }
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
    use crate::identity::{DispatchSide, DeclarationId};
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
        assert_eq!(registry.execution_lane_contract(float_binding, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly), None);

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
            registry.execution_lane_contract(
                callable_binding,
                RuntimeIntrinsicFastShape::FloatFloat,
                RuntimeIntrinsicCoverage::FastShapeOnly,
            ),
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
