//! Distributed static registry for native primitive descriptors.

use super::descriptor::{ModuleFunctionPrimitiveDescriptor, PrimitiveDescriptor};
use linkme::distributed_slice;
use std::collections::HashSet;
use telos_native_meta::PrimitiveKey;
use telos_native_surface::NATIVE_SURFACES;
use telos_semantic::identity::{CallableId, DispatchSide, module_behavior_declaration};

#[distributed_slice]
pub static PRIMITIVES: [PrimitiveDescriptor];

/// Distributed registry of module-owned native function implementations.
#[distributed_slice]
pub static MODULE_FUNCTION_PRIMITIVES: [ModuleFunctionPrimitiveDescriptor];

#[distributed_slice]
pub static TRAIT_DEFAULT_PRIMITIVES: [super::descriptor::TraitDefaultPrimitiveDescriptor];

pub fn trait_default_binding_key(key: telos_native_meta::NativeTraitDefaultKey) -> String {
    format!(
        "universe:trait:{}:{}/{}:{}/instance/{}:{}",
        key.module_path.len(),
        key.module_path,
        key.trait_name.len(),
        key.trait_name,
        key.selector.len(),
        key.selector
    )
}

pub use telos_semantic::core_surface::trait_default_callable;

pub fn trait_default_primitive_for_callable(callable: &CallableId) -> Option<&'static super::descriptor::TraitDefaultPrimitiveDescriptor> {
    TRAIT_DEFAULT_PRIMITIVES
        .iter()
        .find(|descriptor| trait_default_callable(descriptor.key).as_ref() == Ok(callable))
}

/// Validates that all registered descriptors have unique (owner, side, selector) keys.
pub fn validate_registry() {
    let mut defaults = std::collections::BTreeSet::new();
    for descriptor in TRAIT_DEFAULT_PRIMITIVES {
        assert!(defaults.insert(descriptor.key), "duplicate native trait default {:?}", descriptor.key);
        trait_default_callable(descriptor.key).expect("invalid native trait default identity");
    }
    assert_eq!(
        defaults,
        telos_native_surface::NATIVE_TRAIT_DEFAULTS.iter().copied().collect(),
        "native trait defaults differ from catalog"
    );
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

/// Durable executable-artifact identity for one native primitive row.
///
/// Ordinary native entries retain their established key. Typed arms append
/// their arm label, because several distinct native implementations may share
/// one owner, dispatch side, and selector.
pub fn primitive_binding_key(key: PrimitiveKey) -> String {
    let owner = key.owner.name();
    let side = match key.side {
        telos_native_meta::NativeDispatch::Instance => "instance",
        telos_native_meta::NativeDispatch::Class => "class",
    };
    let mut binding = format!("universe:{}:{}/{}/{}:{}", owner.len(), owner, side, key.selector.len(), key.selector);
    if !key.arm.is_empty() {
        use std::fmt::Write as _;
        write!(binding, ":arm:{}:{}", key.arm.len(), key.arm).expect("writing to a String cannot fail");
    }
    binding
}

/// Durable executable-artifact identity for one native Universe module function.
pub fn module_function_binding_key(key: telos_native_meta::NativeModuleFunctionKey) -> String {
    format!(
        "universe:module:{}:{}/{}:{}",
        key.module_path.len(),
        key.module_path,
        key.selector.len(),
        key.selector
    )
}

/// Resolves the canonical Universe module identity for a native module function key.
pub fn module_function_module_id(key: telos_native_meta::NativeModuleFunctionKey) -> Result<telos_modules::ModuleId, String> {
    telos_semantic::core_surface::native_universe_module_id(key.module_path)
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

    let surfaced = telos_native_surface::NATIVE_MODULE_FUNCTIONS
        .iter()
        .copied()
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(registered, surfaced, "native module-function surface and implementation registries differ");
}

/// Finds one exact native module function only when the canonical module
/// belongs to the built-in Universe project.
pub fn module_function_primitive(module: &telos_modules::ModuleId, selector: &str) -> Option<&'static ModuleFunctionPrimitiveDescriptor> {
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

#[cfg(test)]
mod primitive_binding_key_tests {
    use super::primitive_binding_key;
    use telos_native_meta::{NativeDispatch, PrimitiveKey, UniverseKey};

    #[test]
    fn typed_arm_anchor_identity_includes_the_arm_label() {
        let key = |arm| PrimitiveKey {
            owner: UniverseKey::Number,
            side: NativeDispatch::Instance,
            selector: "~(_)",
            arm,
        };
        let int = primitive_binding_key(key("Int"));
        let float = primitive_binding_key(key("Float"));

        assert_ne!(int, float);
        assert!(float.ends_with(":arm:5:Float"));
    }
}
