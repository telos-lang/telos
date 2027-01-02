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

/// Binds a unary registration from this module's committed K/M publication.
/// An ordinal selects within the same filtered sequence as attributeRegistrations.
/// The expected argument type is supplied by the caller's reified A.
#[telos_native_macros::primitive(Module, "bindRegisteredUnary(_,_)", types = "<K, M, A>(Int, Unknown) -> Unknown")]
pub fn bind_registered_unary(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    use crate::typing::{RuntimeConformanceEnvironmentId, RuntimeTypeEnvironmentId, RuntimeTypeRecipe, RuntimeTypeRef};
    use telos_semantic::metadata::stable_identity::{
        StableIdentityContext, to_stable_callable_with_context, to_stable_declaration_with_context, to_stable_module_with_context,
    };
    use telos_type_meta::declaration::{PublishedTypeSlot, RestModeRef};
    use telos_type_meta::type_node::TypeNode;
    let reject = || RuntimeError::NotAllowed("registration is unavailable or its unary contract does not match".into());
    let stale = || RuntimeError::NotAllowed("registration target identity is stale or missing".into());
    let object = receiver.as_obj().ok_or_else(reject)?;
    let Object::Module(module) = vm.heap.get(object) else {
        return Err(reject().into());
    };
    let id = module.id.clone();
    let authority = module.registration_authority.clone();
    if vm.module_registry.get(&id).is_none_or(|r| r.object != object) {
        return Err(reject().into());
    }
    let key = vm.current_native_generic_type(0).ok_or_else(reject)?;
    let metadata = vm.current_native_generic_type(1).ok_or_else(reject)?;
    let expected = vm.current_native_generic_type(2).ok_or_else(reject)?;
    let mut index = args.first().and_then(|v| v.as_int()).and_then(|n| usize::try_from(n).ok()).ok_or_else(reject)?;
    let mut found = None;
    'outer: for row in vm.attribute_registrations(&id).ok_or_else(reject)?.to_vec() {
        for (value, ty) in [(row.key, key), (row.metadata, metadata)] {
            match reflected_value_membership(vm, value, ty) {
                ReflectedMembership::Member => {}
                ReflectedMembership::NotMember => continue 'outer,
                ReflectedMembership::Unavailable => return Err(reject().into()),
            }
        }
        if index == 0 {
            found = Some(row);
            break;
        }
        index -= 1;
    }
    let registration = found.ok_or_else(reject)?;
    let projects = vm.pending_metadata_project_universe.clone().ok_or_else(reject)?;
    let identity = StableIdentityContext::new(&projects);
    let target = &registration.target;
    let owner = target.owner.try_declaration().ok_or_else(reject)?;
    if owner.module != id
        || !matches!(&registration.application.owner, telos_semantic::attribute_analysis::AttributeOwnerId::Callable(callable) if callable == target)
    {
        return Err(reject().into());
    }
    let class = vm.resolve_declaration_class(owner)?;
    let instance = if target.side.is_class() {
        Value::obj(class)
    } else {
        let value = *args.get(1).ok_or_else(reject)?;
        if value.class(vm) != class {
            return Err(reject().into());
        }
        value
    };
    let behavior = if target.side.is_class() { vm.heap.class(class).class } else { class };
    let selector = vm.interner.intern(&target.selector.encode());
    let world = vm.capture_dispatch_world();
    // Resolve committed evidence in the same dispatch world as the handler.
    // A forwarded slot from the launcher cannot authorize a registration.
    if registration.evidence.conformance_slots.is_empty()
        || !registration.evidence.type_bindings.iter().any(|(_, recipe)| {
            matches!(recipe, crate::typing::RuntimeTypeRecipe::Closed(ty)
                if crate::typing::identity::equivalent(&vm.runtime_typing_context, &vm.typing_registry, expected, *ty))
        })
    {
        return Err(RuntimeError::NotAllowed("registration has no closed argument evidence".into()).into());
    }
    let mut expected_witnesses = Vec::with_capacity(registration.evidence.conformance_slots.len());
    for slot in &registration.evidence.conformance_slots {
        if let Some(reason) = validate_registration_slot_recipe(&slot.slot_recipe) {
            return Err(RuntimeError::NotAllowed(reason.into()).into());
        }
        if slot.trait_args.iter().any(|arg| matches!(arg, RuntimeTypeRecipe::Template(_))) {
            return Err(RuntimeError::NotAllowed("registration witness trait argument depends on an ambient type template".into()).into());
        }
        let callable = match &slot.slot_recipe {
            crate::typing::RuntimeConformanceSlotRecipe::Selection { callable, .. }
            | crate::typing::RuntimeConformanceSlotRecipe::DerivedConditional { callable, .. } => callable,
            crate::typing::RuntimeConformanceSlotRecipe::Forwarded(_) | crate::typing::RuntimeConformanceSlotRecipe::Packed(_) => {
                return Err(RuntimeError::NotAllowed("registration witness depends on forwarded authority".into()).into());
            }
        };
        if vm
            .materialize_single_conformance_slot_against(
                &slot.slot_recipe,
                RuntimeTypeEnvironmentId::EMPTY,
                RuntimeConformanceEnvironmentId::EMPTY,
                &world,
            )?
            .is_none()
        {
            return Err(RuntimeError::NotAllowed("registration witness is unavailable".into()).into());
        }
        expected_witnesses.push((
            to_stable_declaration_with_context(&slot.trait_owner, &identity),
            to_stable_callable_with_context(callable, &identity),
        ));
    }
    let stable_module = to_stable_module_with_context(&id, &identity);
    let stable_application_declaration = to_stable_declaration_with_context(&registration.application.declaration, &identity);
    let binding = world.world().local_method(behavior, selector).ok_or_else(stale)?;
    let frozen = crate::method::FrozenMethodBinding::capture(&vm.heap, binding.head());
    let candidates = match frozen.route_arms() {
        Some(arms) => arms.iter().flatten().copied().collect::<Vec<_>>(),
        None => vec![frozen.head()],
    };
    let mut selected = None;
    for method in candidates {
        vm.ensure_method_semantics(method)?;
        let Some(handle) = vm.typing_registry.method_semantics.get(method) else {
            continue;
        };
        let pool = vm.typing_registry.get_pool(handle.pool).ok_or_else(reject)?;
        let record = pool.bundle.callables.get(handle.record.0 as usize).ok_or_else(reject)?;
        let Some(stable_owner) = record.callable.owner.try_declaration() else {
            continue;
        };
        if vm.typing_registry.resolve_nominal(stable_owner) != Some(class)
            || record.callable.side != telos_semantic::metadata::stable_identity::to_stable_dispatch_side(target.side)
            || record.callable.selector.as_ref() != telos_semantic::identity::encode_source_callable_selector(&target.selector, target.local)
        {
            continue;
        }
        if !authority_matches_registration(
            authority.as_ref(),
            &stable_module,
            &record.callable,
            target.local.0,
            registration.application.name.as_ref(),
            registration.application.occurrence,
            &stable_application_declaration,
            &expected_witnesses,
        ) {
            return Err(stale().into());
        }
        let [param] = record.parameters.as_ref() else { return Err(reject().into()) };
        let PublishedTypeSlot::Known { form, .. } = &param.ty else {
            return Err(reject().into());
        };
        let Some(PublishedTypeSlot::Known { form: ret, .. }) = &record.declared_return_type else {
            return Err(reject().into());
        };
        if param.rest != RestModeRef::None
            || param.external_label.is_some()
            || record.generic_signature.is_some()
            || !matches!(pool.bundle.types.get(ret.0 as usize).map(|t| &t.form), Some(TypeNode::Unit))
            || !crate::typing::identity::equivalent(
                &vm.runtime_typing_context,
                &vm.typing_registry,
                expected,
                RuntimeTypeRef::Base {
                    pool: handle.pool,
                    node: *form,
                },
            )
            || selected.replace(method).is_some()
        {
            return Err(reject().into());
        }
    }
    let method = selected.ok_or_else(reject)?;
    vm.authorize_method_access(method)?;
    let exact = crate::method::FrozenMethodBinding::capture(&vm.heap, method);
    if exact.route_arms().is_some() {
        return Err(reject().into());
    }
    let bound = crate::heap::BoundMethodObject::from_binding(&exact, instance, RuntimeConformanceEnvironmentId::EMPTY);
    Ok(Value::obj(vm.heap.alloc(Object::BoundMethod(Box::new(bound)))))
}

fn validate_registration_slot_recipe(recipe: &crate::typing::RuntimeConformanceSlotRecipe) -> Option<&'static str> {
    use crate::typing::RuntimeConformanceSlotRecipe as Slot;
    use crate::typing::RuntimeTypeRecipe;
    match recipe {
        Slot::Packed(_) | Slot::Forwarded(_) => Some("registration witness depends on forwarded authority"),
        Slot::Selection { nested_slots, .. } => nested_slots.iter().find_map(|(_, nested)| validate_registration_slot_recipe(nested)),
        Slot::DerivedConditional {
            type_bindings, nested_slots, ..
        } => {
            if type_bindings.iter().any(|(_, ty)| matches!(ty, RuntimeTypeRecipe::Template(_))) {
                return Some("registration witness depends on an ambient type template");
            }
            nested_slots.iter().find_map(|(_, nested)| validate_registration_slot_recipe(nested))
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn authority_matches_registration(
    authority: Option<&Option<std::sync::Arc<telos_compiler_artifact::registration_entries_v1::RegistrationEntriesSectionV1>>>,
    stable_module: &telos_type_meta::identity::StableModuleRef,
    handler: &telos_type_meta::identity::StableCallableRef,
    arm: u32,
    application_name: &str,
    application_occurrence: u32,
    stable_application_declaration: &telos_type_meta::identity::StableDeclarationRef,
    expected_witnesses: &[(telos_type_meta::identity::StableDeclarationRef, telos_type_meta::identity::StableCallableRef)],
) -> bool {
    let Some(entries) = authority else {
        // Source-backed modules have no artifact-encoded authority section.
        return true;
    };
    let Some(entries) = entries.as_ref() else {
        // Artifact-backed module missing REGISTRATION_ENTRIES_V1 fails closed.
        return false;
    };
    entries.entries.iter().any(|e| {
        &e.module == stable_module
            && &e.handler == handler
            && e.arm == arm
            && e.application.name == application_name
            && e.application.occurrence == application_occurrence
            && &e.application.declaration == stable_application_declaration
            && e.witnesses.len() == expected_witnesses.len()
            && e.witnesses
                .iter()
                .zip(expected_witnesses.iter())
                .all(|(wire, (trait_owner, callable))| &wire.trait_owner == trait_owner && &wire.callable == callable)
    })
}

#[cfg(test)]
mod tests {
    use super::{authority_matches_registration, validate_registration_slot_recipe};
    use crate::typing::{RuntimeConformanceSlotRecipe as Slot, RuntimeTypeRecipe};
    use telos_common::selector::Selector;
    use telos_compiler_artifact::attribute::{PortableAttributeApplicationIdV1, PortableAttributeOwnerV1};
    use telos_compiler_artifact::registration_entries_v1::{RegistrationEntriesSectionV1, RegistrationEntryV1, RegistrationWitnessV1};
    use telos_semantic::identity::{CallableId, CallableLocalId, CallableOwnerId, DeclarationId, DispatchSide, ModuleId};
    use telos_semantic::metadata::stable_identity::{to_stable_callable, to_stable_declaration, to_stable_module};
    use telos_type_meta::{StableTypeParameterOwnerRef, StableTypeParameterRef};

    fn sample_module() -> ModuleId {
        ModuleId::universe_root()
    }

    fn sample_decl(module: ModuleId, name: &str) -> DeclarationId {
        DeclarationId::new(module, name.into())
    }

    fn sample_callable(decl: DeclarationId, selector: &str) -> CallableId {
        CallableId {
            owner: CallableOwnerId::Declaration(decl),
            side: DispatchSide::Instance,
            selector: Selector::getter(selector).unwrap(),
            local: CallableLocalId::PRIMARY,
        }
    }

    #[test]
    fn registration_slot_recipe_rejects_nested_forwarded_and_template_bindings() {
        let decl = sample_decl(sample_module(), "Handler");
        let callable = sample_callable(decl, "run");

        let nested_forwarded = Slot::Selection {
            callable: callable.clone(),
            selector: Selector::getter("run").unwrap(),
            nested_slots: Box::new([(0, Slot::Forwarded(1))]),
        };
        assert_eq!(
            validate_registration_slot_recipe(&nested_forwarded),
            Some("registration witness depends on forwarded authority")
        );

        let template_param = StableTypeParameterRef {
            owner: StableTypeParameterOwnerRef::Callable(to_stable_callable(&callable)),
            index: 0,
        };
        let with_template = Slot::DerivedConditional {
            callable: callable.clone(),
            selector: Selector::getter("run").unwrap(),
            type_bindings: Box::new([(
                template_param,
                RuntimeTypeRecipe::Template(crate::typing::RuntimeTypeRef::Base {
                    pool: crate::typing::MetadataPoolId(0),
                    node: telos_type_meta::type_node::TypeNodeId(0),
                }),
            )]),
            nested_slots: Box::new([]),
        };
        assert_eq!(
            validate_registration_slot_recipe(&with_template),
            Some("registration witness depends on an ambient type template")
        );

        let valid = Slot::Selection {
            callable,
            selector: Selector::getter("run").unwrap(),
            nested_slots: Box::new([]),
        };
        assert_eq!(validate_registration_slot_recipe(&valid), None);
    }

    #[test]
    fn registration_authority_rejects_missing_section_wrong_module_decl_and_witness() {
        let mod_a = sample_module();
        let decl_handler = sample_decl(mod_a.clone(), "Handler");
        let decl_other = sample_decl(mod_a.clone(), "Other");
        let decl_trait = sample_decl(mod_a.clone(), "CliArguments");
        let decl_other_trait = sample_decl(mod_a.clone(), "OtherTrait");
        let handler = sample_callable(decl_handler.clone(), "run");
        let witness_callable = sample_callable(decl_handler.clone(), "cli");

        let stable_mod_a = to_stable_module(&mod_a);
        let mut stable_mod_b = stable_mod_a.clone();
        stable_mod_b.path = Box::new(["other".into()]);
        let stable_handler = to_stable_callable(&handler);
        let stable_decl_handler = to_stable_declaration(&decl_handler);
        let stable_decl_other = to_stable_declaration(&decl_other);
        let stable_trait = to_stable_declaration(&decl_trait);
        let stable_other_trait = to_stable_declaration(&decl_other_trait);
        let stable_witness = to_stable_callable(&witness_callable);

        let section = RegistrationEntriesSectionV1 {
            entries: vec![RegistrationEntryV1 {
                module: stable_mod_a.clone(),
                handler: stable_handler.clone(),
                arm: 0,
                application: PortableAttributeApplicationIdV1 {
                    owner: PortableAttributeOwnerV1::Callable {
                        callable: stable_handler.clone(),
                    },
                    declaration: stable_decl_handler.clone(),
                    name: "command".into(),
                    occurrence: 1,
                },
                signature_fingerprint: [0; 32],
                witnesses: vec![RegistrationWitnessV1 {
                    trait_owner: stable_trait.clone(),
                    callable: stable_witness.clone(),
                }],
            }],
        };
        let expected_witnesses = vec![(stable_trait.clone(), stable_witness.clone())];

        // Source-backed module (no authority section) is allowed.
        assert!(authority_matches_registration(
            None,
            &stable_mod_a,
            &stable_handler,
            0,
            "command",
            1,
            &stable_decl_handler,
            &expected_witnesses,
        ));
        // Artifact-backed module with missing REGISTRATION_ENTRIES_V1 fails closed.
        let missing = None;
        assert!(!authority_matches_registration(
            Some(&missing),
            &stable_mod_a,
            &stable_handler,
            0,
            "command",
            1,
            &stable_decl_handler,
            &expected_witnesses,
        ));
        // Exact match succeeds.
        let present = Some(std::sync::Arc::new(section));
        assert!(authority_matches_registration(
            Some(&present),
            &stable_mod_a,
            &stable_handler,
            0,
            "command",
            1,
            &stable_decl_handler,
            &expected_witnesses,
        ));
        // Wrong module fails.
        assert!(!authority_matches_registration(
            Some(&present),
            &stable_mod_b,
            &stable_handler,
            0,
            "command",
            1,
            &stable_decl_handler,
            &expected_witnesses,
        ));
        // Wrong application declaration fails.
        assert!(!authority_matches_registration(
            Some(&present),
            &stable_mod_a,
            &stable_handler,
            0,
            "command",
            1,
            &stable_decl_other,
            &expected_witnesses,
        ));
        // Forged/mismatched witness fails.
        let forged_witnesses = vec![(stable_other_trait, stable_witness)];
        assert!(!authority_matches_registration(
            Some(&present),
            &stable_mod_a,
            &stable_handler,
            0,
            "command",
            1,
            &stable_decl_handler,
            &forged_witnesses,
        ));
        // Empty witness list fails.
        assert!(!authority_matches_registration(
            Some(&present),
            &stable_mod_a,
            &stable_handler,
            0,
            "command",
            1,
            &stable_decl_handler,
            &[],
        ));
    }
}
