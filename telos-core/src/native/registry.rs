//! Distributed static registry for native primitive descriptors.

use super::descriptor::{ModuleFunctionPrimitiveDescriptor, PrimitiveDescriptor};
use linkme::distributed_slice;
use telos_native_meta::PrimitiveKey;
use telos_native_surface::NATIVE_SURFACES;
use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};
use std::collections::HashSet;

#[distributed_slice]
pub static PRIMITIVES: [PrimitiveDescriptor];

/// Distributed registry of module-owned native function implementations.
#[distributed_slice]
pub static MODULE_FUNCTION_PRIMITIVES: [ModuleFunctionPrimitiveDescriptor];

/// Validates that all registered descriptors have unique (owner, side, selector) keys.
pub fn validate_registry() {
    let mut seen = HashSet::new();
    for desc in PRIMITIVES {
        let key = desc.surface.key.sort_key();
        if !seen.insert(key) {
            panic!(
                "duplicate primitive descriptor registered for owner {:?}, side {:?}, selector '{}' in {}:{}",
                key.0, key.1, key.2, desc.source.file, desc.source.line
            );
        }
    }
}

/// Returns descriptor keys in registration order for census and diagnostics.
pub fn primitive_keys() -> impl Iterator<Item = PrimitiveKey> {
    PRIMITIVES.iter().map(|descriptor| descriptor.surface.key)
}

/// Returns whether descriptor installation covers the canonical native surface
/// catalog.
pub fn descriptor_floor_is_complete() -> bool {
    let descriptors = PRIMITIVES.iter().map(|descriptor| descriptor.surface.key).collect::<HashSet<_>>();
    let surfaces = NATIVE_SURFACES.iter().map(|record| record.surface.key).collect::<HashSet<_>>();
    descriptors == surfaces
}

/// Validates that every module-function surface identity has exactly one host
/// implementation descriptor, and that no descriptor duplicates an identity.
pub fn validate_module_function_registry() {
    let mut registered = std::collections::BTreeSet::new();
    for descriptor in MODULE_FUNCTION_PRIMITIVES {
        let key = descriptor.key;
        assert!(
            registered.insert(key),
            "duplicate native module-function descriptor for {}#{}",
            key.module_path,
            key.selector
        );
    }

    let surfaced = telos_native_surface::NATIVE_MODULE_FUNCTIONS.iter().copied().collect::<std::collections::BTreeSet<_>>();
    assert_eq!(registered, surfaced, "native module-function surface and implementation registries differ");
}

/// Finds one exact native module function only when the canonical module
/// belongs to the built-in Universe project.
pub fn module_function_primitive(
    module: &telos_modules::ModuleId,
    selector: &str,
) -> Option<&'static ModuleFunctionPrimitiveDescriptor> {
    if !module.project.is_universe() {
        return None;
    }
    let module_path = module.path.to_string();
    MODULE_FUNCTION_PRIMITIVES
        .iter()
        .find(|descriptor| descriptor.key.module_path == module_path && descriptor.key.selector == selector)
}

/// Finds the registered native implementation only for the exact canonical
/// module-behavior callable identity represented by `callable`.
pub fn module_function_primitive_for_callable(callable: &CallableId) -> Option<&'static ModuleFunctionPrimitiveDescriptor> {
    let module = callable.module();
    let expected_owner = module_behavior_declaration(module.clone());
    let expected = CallableId::new(expected_owner, callable.selector.clone(), DispatchSide::Instance);
    if callable != &expected || !callable.local.is_primary() {
        return None;
    }

    module_function_primitive(module, &callable.selector.encode())
}
