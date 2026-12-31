//! Native protocol for live selector Families (`Family`, `UnboundFamily`,
//! `AssociatedFamily`).

use crate::error::{PhResult, RuntimeError};
use crate::heap::{FamilyObject, FamilySpec, Object, SelectorPatternObject, TraitFamilyDispatch};
use crate::method::{ArgumentView, CallOutcome};
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorBase, SelectorKind, SelectorKindPattern, SelectorPattern, SelectorSlot};
use telos_semantic::identity::DispatchSide;

fn spec_module_declaration(name: &str) -> telos_semantic::identity::DeclarationId {
    crate::primitive::route_reflection::universe_declaration(&["callable", "spec"], name)
}

fn family_id(vm: &VM, receiver: &Value) -> Result<crate::heap::ObjRef, RuntimeError> {
    if let Some(id) = receiver.as_obj() {
        if matches!(vm.heap.get(id), Object::Family(_) | Object::AssociatedFamily(_)) {
            return Ok(id);
        }
    }
    Err(RuntimeError::Type {
        expected: "Family",
        found: receiver.type_name(),
    })
}

fn unbound_family_id(vm: &VM, receiver: &Value) -> Result<crate::heap::ObjRef, RuntimeError> {
    if let Some(id) = receiver.as_obj()
        && matches!(vm.heap.get(id), Object::UnboundFamily(_))
    {
        return Ok(id);
    }
    Err(RuntimeError::Type {
        expected: "UnboundFamily",
        found: receiver.type_name(),
    })
}

fn associated_family<'a>(vm: &'a VM, receiver: &Value) -> Option<&'a crate::heap::AssociatedFamilyObject> {
    receiver.as_obj().and_then(|id| match vm.heap.get(id) {
        Object::AssociatedFamily(family) => Some(family.as_ref()),
        _ => None,
    })
}

fn selector_pattern_from_exact_symbol(vm: &mut VM, symbol: crate::interner::Symbol) -> Result<Value, RuntimeError> {
    let text = vm.resolve_symbol(symbol).to_string();
    let selector = Selector::try_decode_exact(&text).map_err(|_| RuntimeError::Internal(format!("selector `{text}` is not an exact selector")))?;
    let pattern = SelectorPattern::new(
        match selector.base {
            SelectorBase::Named(name) => telos_common::selector::SelectorBasePattern::Named(name),
            SelectorBase::Subscript => telos_common::selector::SelectorBasePattern::Subscript,
        },
        SelectorKindPattern::Exact(selector.kind),
        selector.slots.to_vec(),
        Vec::new(),
        false,
    )
    .map_err(|error| RuntimeError::Internal(format!("invalid exact selector pattern `{text}`: {error}")))?;
    let compiled = SelectorPatternObject::compile(pattern, &mut vm.interner);
    Ok(Value::obj(vm.heap.alloc(Object::SelectorPattern(Box::new(compiled)))))
}

fn build_family_spec_value(vm: &mut VM, spec: FamilySpec, side: DispatchSide) -> PhResult<Value> {
    let pattern_val = match spec {
        FamilySpec::Exact(sym) => selector_pattern_from_exact_symbol(vm, sym)?,
        FamilySpec::Pattern(pat_ref) => Value::obj(pat_ref),
    };
    let root_depth = vm.temp_root_depth();
    vm.push_temp_root(pattern_val);
    let side_decl = spec_module_declaration("DispatchSide");
    let variant_name = match side {
        DispatchSide::Instance => "Instance",
        DispatchSide::Class => "Class",
    };
    let side_val = match crate::primitive::route_reflection::construct_variant(vm, &side_decl, variant_name, Vec::new()) {
        Ok(value) => value,
        Err(error) => {
            vm.truncate_temp_roots(root_depth);
            return Err(error.into());
        }
    };
    vm.push_temp_root(side_val);
    let spec_decl = spec_module_declaration("FamilySpec");
    let descriptor = vm
        .data_registry
        .declaration(&spec_decl)
        .and_then(|decl| decl.fixed_descriptor)
        .ok_or_else(|| RuntimeError::Internal("canonical Universe data FamilySpec is not registered".into()));
    let result = match descriptor {
        Ok(descriptor) => vm.construct_data_value(descriptor, vec![pattern_val, side_val]),
        Err(error) => Err(error),
    };
    vm.truncate_temp_roots(root_depth);
    Ok(result?)
}

fn family_dispatch_side(vm: &VM, family: &FamilyObject) -> DispatchSide {
    if let Some(dispatch) = family.trait_dispatch.as_deref() {
        return match dispatch {
            TraitFamilyDispatch::Assumed { requirement, .. } => requirement.side,
            TraitFamilyDispatch::Selected(entry) => entry.invocation.requirement.side,
            TraitFamilyDispatch::Existential(spec) => spec.requirement.side,
        };
    }
    if family.receiver.as_obj().is_some_and(|id| vm.heap.as_class(id).is_some()) {
        DispatchSide::Class
    } else {
        DispatchSide::Instance
    }
}

/// The legacy FamilySpec can describe a single exact selector or a pattern,
/// but not an arbitrary restricted union. Never reflect the original broader
/// pattern for a restricted capability.
fn reflected_bound_family_spec(vm: &mut VM, id: crate::heap::ObjRef) -> Option<FamilySpec> {
    let family = vm.heap.family(id);
    let Some(scope) = &family.restricted_scope else {
        return Some(family.spec);
    };
    let selector = scope.single_exact()?.encode();
    Some(FamilySpec::Exact(vm.get_or_intern(&selector)))
}

#[telos_native_macros::primitive(Family, "spec", effects = pure)]
pub fn family_spec(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    if associated_family(vm, receiver).is_some() {
        return associated_family_spec(vm, receiver, _args);
    }
    let id = family_id(vm, receiver)?;
    let side = family_dispatch_side(vm, vm.heap.family(id));
    let spec = reflected_bound_family_spec(vm, id)
        .ok_or_else(|| RuntimeError::NotAllowed("restricted Family scope cannot be represented by the legacy FamilySpec".into()))?;
    build_family_spec_value(vm, spec, side)
}

#[telos_native_macros::primitive(Family, "restrict()", types = "<Q>() -> Unknown")]
pub fn family_restrict(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    if !args.is_empty() {
        return Err(RuntimeError::Arity {
            signature: "Family.restrict()",
            found: args.len(),
            expected: 0,
        }
        .into());
    }
    let id = family_id(vm, receiver)?;
    let Some(spec) = vm.family_restriction_site() else {
        return Err(RuntimeError::NotAllowed("Family.restrict() requires compiler-certified restriction evidence at this call site".into()).into());
    };
    let scope = vm.family_restriction_scope(&spec)?;
    let restricted = vm.restrict_acquired_family(id, scope)?;
    vm.retain_family_restriction_result_type(restricted, &spec)?;
    Ok(restricted)
}

#[telos_native_macros::primitive(UnboundFamily, "spec", effects = pure)]
pub fn unbound_family_spec(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = unbound_family_id(vm, receiver)?;
    let (spec, side) = {
        let family = vm.heap.unbound_family(id);
        (family.spec, family.side)
    };
    build_family_spec_value(vm, spec, side)
}

#[telos_native_macros::primitive(UnboundFamily, "bind(_)")]
pub fn unbound_family_bind(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = unbound_family_id(vm, receiver)?;
    let bound_receiver = *args.first().ok_or(RuntimeError::Arity {
        signature: "bind(_)",
        expected: 1,
        found: args.len(),
    })?;
    Ok(vm.bind_unbound_family_value(id, bound_receiver))
}

fn associated_entry_selector(vm: &VM, entry: &crate::modules::semantic_lowering::ExecutableFamilyEntry) -> Option<Selector> {
    match &entry.target {
        crate::modules::semantic_lowering::ExecutableFamilyTarget::Singleton { variant, .. }
        | crate::modules::semantic_lowering::ExecutableFamilyTarget::VariantConstructor { variant, .. } => Some(variant.selector.clone()),
        crate::modules::semantic_lowering::ExecutableFamilyTarget::Behavioral { target } => match target {
            crate::modules::semantic_lowering::ExecutableInvocationTarget::Behavioral { callable, .. } => Some(callable.selector.clone()),
            crate::modules::semantic_lowering::ExecutableInvocationTarget::VariantConstructor { variant } => Some(variant.selector.clone()),
            crate::modules::semantic_lowering::ExecutableInvocationTarget::DataConstructor { constructor, .. } => {
                let slots: Vec<SelectorSlot> = entry.operation.slots.to_vec();
                Selector::new(SelectorBase::Named(constructor.owner.name.to_string()), SelectorKind::Method, slots.into()).ok()
            }
            crate::modules::semantic_lowering::ExecutableInvocationTarget::DataComponent { component, .. } => vm
                .data_registry
                .declaration(&component.owner)
                .and_then(|decl| decl.components.iter().find(|c| c.id.index == component.index))
                .and_then(|c| Selector::getter(c.local_name.as_ref()).ok()),
            crate::modules::semantic_lowering::ExecutableInvocationTarget::Intrinsic { callable, .. } => Some(callable.selector.clone()),
        },
        crate::modules::semantic_lowering::ExecutableFamilyTarget::DataConstructor { constructor, .. } => {
            let slots: Vec<SelectorSlot> = entry.operation.slots.to_vec();
            Selector::new(SelectorBase::Named(constructor.owner.name.to_string()), SelectorKind::Method, slots.into()).ok()
        }
        crate::modules::semantic_lowering::ExecutableFamilyTarget::DataComponent { component, .. } => vm
            .data_registry
            .declaration(&component.owner)
            .and_then(|decl| decl.components.iter().find(|c| c.id.index == component.index))
            .and_then(|c| Selector::getter(c.local_name.as_ref()).ok()),
    }
}

#[telos_native_macros::primitive(AssociatedFamily, "spec", effects = pure)]
pub fn associated_family_spec(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let Some(family) = associated_family(vm, receiver).cloned() else {
        return Err(RuntimeError::Type {
            expected: "AssociatedFamily",
            found: receiver.type_name(),
        }
        .into());
    };
    let entries = &family.descriptor.entries;
    let pattern = if let [entry] = entries.as_ref()
        && let Some(selector) = associated_entry_selector(vm, entry)
    {
        SelectorPattern::new(
            match selector.base {
                SelectorBase::Named(name) => telos_common::selector::SelectorBasePattern::Named(name),
                SelectorBase::Subscript => telos_common::selector::SelectorBasePattern::Subscript,
            },
            SelectorKindPattern::Exact(selector.kind),
            selector.slots.to_vec(),
            Vec::new(),
            false,
        )
        .map_err(|error| RuntimeError::Internal(format!("invalid associated family selector pattern: {error}")))?
    } else if let Some(first) = entries.first().and_then(|entry| associated_entry_selector(vm, entry)) {
        let (base, kind) = match first.base {
            SelectorBase::Named(name) => (telos_common::selector::SelectorBasePattern::Named(name), SelectorKindPattern::AnyNamed),
            SelectorBase::Subscript => (telos_common::selector::SelectorBasePattern::Subscript, SelectorKindPattern::AnySubscript),
        };
        SelectorPattern::new(base, kind, Vec::new(), Vec::new(), true)
            .map_err(|error| RuntimeError::Internal(format!("invalid associated family pattern: {error}")))?
    } else {
        SelectorPattern::new(
            telos_common::selector::SelectorBasePattern::Named("".into()),
            SelectorKindPattern::AnyNamed,
            Vec::new(),
            Vec::new(),
            true,
        )
        .map_err(|error| RuntimeError::Internal(format!("invalid empty associated family pattern: {error}")))?
    };
    let compiled = SelectorPatternObject::compile(pattern, &mut vm.interner);
    let pat_ref = vm.heap.alloc(Object::SelectorPattern(Box::new(compiled)));
    build_family_spec_value(vm, FamilySpec::Pattern(pat_ref), DispatchSide::Class)
}

#[telos_native_macros::primitive(AssociatedFamily, "owner", types = "() -> TypeDescriptor", effects = pure)]
pub fn associated_family_owner(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let Some(family) = associated_family(vm, receiver).cloned() else {
        return Err(RuntimeError::Type {
            expected: "AssociatedFamily",
            found: receiver.type_name(),
        }
        .into());
    };
    let owner_decl = family.descriptor.entries.iter().find_map(|entry| match &entry.target {
        crate::modules::semantic_lowering::ExecutableFamilyTarget::VariantConstructor { variant, .. }
        | crate::modules::semantic_lowering::ExecutableFamilyTarget::Singleton { variant, .. } => Some(variant.owner.clone()),
        crate::modules::semantic_lowering::ExecutableFamilyTarget::DataConstructor { constructor, .. } => Some(constructor.owner.clone()),
        crate::modules::semantic_lowering::ExecutableFamilyTarget::DataComponent { component, .. } => Some(component.owner.clone()),
        crate::modules::semantic_lowering::ExecutableFamilyTarget::Behavioral { target } => match target {
            crate::modules::semantic_lowering::ExecutableInvocationTarget::Behavioral { lookup_owner, .. } => Some(lookup_owner.clone()),
            crate::modules::semantic_lowering::ExecutableInvocationTarget::VariantConstructor { variant } => Some(variant.owner.clone()),
            crate::modules::semantic_lowering::ExecutableInvocationTarget::DataConstructor { constructor, .. } => Some(constructor.owner.clone()),
            crate::modules::semantic_lowering::ExecutableInvocationTarget::DataComponent { component, .. } => Some(component.owner.clone()),
            crate::modules::semantic_lowering::ExecutableInvocationTarget::Intrinsic { callable, .. } => match &callable.owner {
                telos_semantic::identity::CallableOwnerId::Declaration(decl) => Some(decl.clone()),
                telos_semantic::identity::CallableOwnerId::Variant(variant) => Some(variant.owner.clone()),
                telos_semantic::identity::CallableOwnerId::Conformance(_) => None,
            },
        },
    });
    let Some(owner_decl) = owner_decl else {
        return Err(RuntimeError::Message("associated family owner cannot be reified".into()).into());
    };
    let stable_decl = telos_semantic::metadata::stable_identity::to_stable_declaration(&owner_decl);
    crate::typing::descriptor_materialize::reify_declaration_type(vm, &stable_decl)
        .map_err(|error| RuntimeError::Message(format!("associated family owner cannot be reified: {error:?}")).into())
}

#[telos_native_macros::primitive(AssociatedFamily, "get()", abi = shape)]
pub fn associated_family_get(vm: &mut VM, _receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    vm.activate_family_with_kind(args, crate::vm::FamilyInvocationKind::Getter, telos_common::range::SourceRange::default())
}

#[telos_native_macros::primitive(AssociatedFamily, "value", abi = shape)]
pub fn associated_family_value(vm: &mut VM, _receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    vm.activate_family_with_kind(args, crate::vm::FamilyInvocationKind::Getter, telos_common::range::SourceRange::default())
}

#[telos_native_macros::primitive(Family, "selector")]
pub fn family_selector(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    if associated_family(vm, receiver).is_some() {
        return Ok(vm.none_value());
    }
    let id = family_id(vm, receiver)?;
    let Some(spec) = reflected_bound_family_spec(vm, id) else {
        return Ok(vm.none_value());
    };
    match spec {
        FamilySpec::Exact(selector) => Ok(Value::symbol(selector)),
        FamilySpec::Pattern(_) => Ok(vm.none_value()),
    }
}

#[telos_native_macros::primitive(Family, "pattern")]
pub fn family_pattern(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    if associated_family(vm, receiver).is_some() {
        return Ok(vm.none_value());
    }
    let id = family_id(vm, receiver)?;
    let Some(spec) = reflected_bound_family_spec(vm, id) else {
        return Ok(vm.none_value());
    };
    match spec {
        FamilySpec::Exact(_) => Ok(vm.none_value()),
        FamilySpec::Pattern(pattern) => Ok(Value::obj(pattern)),
    }
}

#[telos_native_macros::primitive(Family, "isExact")]
pub fn family_is_exact(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    if associated_family(vm, receiver).is_some() {
        return Ok(Value::bool(false));
    }
    let id = family_id(vm, receiver)?;
    Ok(Value::bool(matches!(reflected_bound_family_spec(vm, id), Some(FamilySpec::Exact(_)))))
}

#[telos_native_macros::primitive(Family, "get()", abi = shape)]
pub fn family_get(vm: &mut VM, _receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    vm.activate_family_with_kind(args, crate::vm::FamilyInvocationKind::Getter, telos_common::range::SourceRange::default())
}

#[telos_native_macros::primitive(Family, "set(_)" , abi = shape)]
pub fn family_set(vm: &mut VM, _receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    let args = args.reclassify_unary_method_as_setter()?;
    vm.activate_family_with_kind(args, crate::vm::FamilyInvocationKind::Setter, telos_common::range::SourceRange::default())
}

#[telos_native_macros::primitive(Family, "value", abi = shape)]
pub fn family_value(vm: &mut VM, _receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    vm.activate_family_with_kind(args, crate::vm::FamilyInvocationKind::Getter, telos_common::range::SourceRange::default())
}

#[telos_native_macros::primitive(Family, "value=(_)", abi = shape)]
pub fn family_value_set(vm: &mut VM, _receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    vm.activate_family_with_kind(args, crate::vm::FamilyInvocationKind::Setter, telos_common::range::SourceRange::default())
}

#[telos_native_macros::primitive(Family, "get(_)", abi = shape)]
pub fn family_get_shape(vm: &mut VM, _receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    let shape = args.positional(vm, 0).ok_or(RuntimeError::Arity {
        signature: "get(_)",
        expected: 1,
        found: args.positional_count(),
    })?;
    let shape_id = crate::primitive::expect_tuple(vm, &shape)?;
    let tuple = vm
        .tuple_view(shape_id)
        .ok_or_else(|| RuntimeError::Internal("Tuple descriptor is unavailable".into()))?;
    let positionals = tuple.positionals();
    let labeled_values = tuple.labeled_values();
    let labels = tuple.labels().to_vec().into_boxed_slice();
    let receiver_idx = args.receiver_index();
    vm.stack.truncate(receiver_idx + 1);
    vm.stack.extend(positionals.iter().copied());
    vm.stack.extend(labeled_values);
    let view = ArgumentView::ordinary_window(receiver_idx, positionals.len(), labels, args.caller_authority().0, args.caller_authority().1);
    vm.activate_family_with_kind(view, crate::vm::FamilyInvocationKind::SubscriptGet, telos_common::range::SourceRange::default())
}

#[telos_native_macros::primitive(Family, "set(_,_)", abi = shape)]
pub fn family_set_shape(vm: &mut VM, _receiver: Value, args: ArgumentView) -> crate::error::VmDriveResult<CallOutcome> {
    let shape = args.positional(vm, 0).ok_or(RuntimeError::Arity {
        signature: "set(_,_)",
        expected: 2,
        found: args.positional_count(),
    })?;
    let value = args.positional(vm, 1).ok_or(RuntimeError::Arity {
        signature: "set(_,_)",
        expected: 2,
        found: args.positional_count(),
    })?;
    let shape_id = crate::primitive::expect_tuple(vm, &shape)?;
    let tuple = vm
        .tuple_view(shape_id)
        .ok_or_else(|| RuntimeError::Internal("Tuple descriptor is unavailable".into()))?;
    let positionals = tuple.positionals();
    let labeled_values = tuple.labeled_values();
    let labels = tuple.labels().to_vec().into_boxed_slice();
    let receiver_idx = args.receiver_index();
    vm.stack.truncate(receiver_idx + 1);
    vm.stack.extend(positionals.iter().copied());
    vm.stack.extend(labeled_values);
    vm.stack.push(value);
    let view = ArgumentView::setter_window(receiver_idx, positionals.len(), labels, args.caller_authority().0, args.caller_authority().1);
    vm.activate_family_with_kind(view, crate::vm::FamilyInvocationKind::SubscriptSet, telos_common::range::SourceRange::default())
}
