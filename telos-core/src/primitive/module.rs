//! Native primitives for the kernel `Module` class.

use crate::error::{PhResult, RuntimeError, VmDriveResult};
use crate::heap::Object;
use crate::method::{ArgumentView, CallOutcome};
use crate::modules::{ReflectionCache, RuntimeAttributeRegistration};
use crate::primitive::object::{object_does_not_understand, object_does_not_understand_shape};
use crate::primitive::route_reflection::{positional_pack, universe_declaration};
use crate::typing::membership::{ReflectedMembership, reflected_value_membership};
use crate::value::Value;
use crate::vm::VM;
use telos_semantic::identity::CallableOwnerId;

/// `Module.class::call()`
///
/// # Errors
///
/// Always returns [`RuntimeError::NotAllowed`] — linked program materialization
/// creates `Module` values; surface code cannot construct them directly.
#[telos_native_macros::primitive(Module, "call()", side = class)]
pub fn module_class_new(_vm: &mut VM, _receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Err(RuntimeError::NotAllowed("Module instances cannot be created directly".to_string()).into())
}

#[telos_native_macros::primitive(Module, "attributeRegistrations()", types = "<K, M>() -> Unknown", effects = pure)]
pub fn module_attribute_registrations(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let Some(Object::Module(module)) = receiver.as_obj().map(|id| vm.heap.get(id)) else {
        return Err(RuntimeError::Type {
            expected: "Module",
            found: receiver.type_name(),
        }
        .into());
    };
    let key_type = vm
        .current_native_generic_type(0)
        .ok_or_else(|| RuntimeError::Message("attributeRegistrations requires a reified key type".into()))?;
    let metadata_type = vm
        .current_native_generic_type(1)
        .ok_or_else(|| RuntimeError::Message("attributeRegistrations requires a reified metadata type".into()))?;
    let registrations = vm.attribute_registrations(&module.id).unwrap_or_default().to_vec();
    let depth = vm.temp_root_depth();
    let result = (|| {
        let mut entries = Vec::new();
        'registrations: for registration in &registrations {
            for (value, ty) in [(registration.key, key_type), (registration.metadata, metadata_type)] {
                match reflected_value_membership(vm, value, ty) {
                    ReflectedMembership::Member => {}
                    ReflectedMembership::NotMember => continue 'registrations,
                    ReflectedMembership::Unavailable => {
                        return Err(RuntimeError::Message("attributeRegistrations requires runtime membership evidence for the requested types".into()).into());
                    }
                }
            }
            let depth = vm.temp_root_depth();
            let entry = registration_entry(vm, registration);
            vm.truncate_temp_roots(depth);
            let entry = entry?;
            vm.push_temp_root(entry);
            entries.push(entry);
        }
        positional_pack(vm, entries)
    })();
    vm.truncate_temp_roots(depth);
    result
}

fn registration_entry(vm: &mut VM, registration: &RuntimeAttributeRegistration) -> PhResult<Value> {
    let callable = &registration.target;
    let CallableOwnerId::Declaration(owner) = &callable.owner else {
        return Err(RuntimeError::Internal("attribute registration target must belong to a nominal declaration".into()).into());
    };
    let module = Value::obj(ReflectionCache::get_or_create_module_identity(vm, &owner.module));
    let name = Value::symbol(vm.interner.intern(&owner.name));
    let owner = vm.construct_registered_data_named(
        &universe_declaration(&["type", "identity"], "DeclarationRef"),
        [("module", module), ("name", name)],
    )?;
    vm.push_temp_root(owner);
    let selector = vm.selector_data_value(&callable.selector)?;
    let target = vm.construct_registered_data_named(
        &universe_declaration(&["attribute"], "RegistrationTargetIdentity"),
        [
            ("owner", owner),
            ("selector", selector),
            ("classSide", Value::bool(callable.side.is_class())),
            ("arm", Value::int(i64::from(callable.local.0))),
        ],
    )?;
    let fields = [("key", registration.key), ("target", target), ("metadata", registration.metadata)]
        .map(|(name, value)| (vm.interner.intern(name), value))
        .to_vec();
    crate::product::finish_tuple_value(vm, Vec::new(), fields)
}

/// `Module#doesNotUnderstand(_:)`
///
/// Export dispatch happens before class hierarchy lookup.
/// If an unknown send reaches here, it falls through directly to the `Object`
/// default `MessageNotUnderstood` raise.
#[telos_native_macros::primitive(
    Module,
    "doesNotUnderstand(_)",
    params = [Object],
    returns = Object,
    types = "(Object) -> Object",
    signature = abi_erased,
    raises = [MessageNotUnderstood],
    flow = never,
    abi = shape
)]
pub fn module_does_not_understand_shape(vm: &mut VM, receiver: Value, args: ArgumentView) -> VmDriveResult<CallOutcome> {
    object_does_not_understand_shape(vm, receiver, args)
}

/// Legacy direct helper forwarding to [`object_does_not_understand`].
pub fn module_does_not_understand(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    object_does_not_understand(vm, receiver, args)
}
