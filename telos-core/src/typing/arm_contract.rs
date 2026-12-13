//! Instantiated physical argument contracts shared by checked dispatch and
//! descriptive reflection. This layer consumes callable metadata directly;
//! it never reifies guest-visible method or type descriptors.

use crate::error::{PhResult, RuntimeError};
use crate::heap::ObjRef;
use crate::typing::membership::{ReflectedMembership, reflected_value_membership_with_viewer};
use crate::typing::{RuntimeTypeEnvironment, RuntimeTypeRecipe, RuntimeTypeRef};
use crate::value::Value;
use crate::vm::VM;
use telos_common::selector::{Selector, SelectorKind, SelectorSlot};

/// Proves an operand cannot satisfy a generic member's rigid product head,
/// without solving its generic arguments. Anything other than two known,
/// distinct nominal products is left to ordinary entry checking.
pub(crate) fn rejects_generic_product_operand(vm: &VM, method: ObjRef, actual: Value) -> bool {
    use telos_type_meta::declaration::{AlgebraicPhaseRef, AlgebraicShapeRef, CallableParameterRoleRef, PublishedTypeAuthority, PublishedTypeSlot};
    use telos_type_meta::type_node::TypeNode;

    (|| {
        if !matches!(vm.heap.method(method).kind, crate::method::MethodKind::Closure(_))
            || !(actual.as_data_singleton().is_some() || actual.as_obj().is_some_and(|obj| vm.heap.as_data(obj).is_some()))
        {
            return None;
        }
        let handle = vm.typing_registry.method_semantics.get(method)?;
        let bundle = &vm.typing_registry.get_pool(handle.pool)?.bundle;
        let callable = bundle.callables.get(handle.record.0 as usize)?;
        callable.generic_signature?;
        let [parameter] = callable.parameters.as_ref() else { return None };
        if !matches!(parameter.role, Some(CallableParameterRoleRef::Positional | CallableParameterRoleRef::Labeled)) {
            return None;
        }
        let PublishedTypeSlot::Known {
            form,
            authority: PublishedTypeAuthority::DeclaredAnnotation,
        } = &parameter.ty
        else {
            return None;
        };
        let TypeNode::Applied { origin, .. } = &bundle.types.get(form.0 as usize)?.form else {
            return None;
        };
        let TypeNode::Nominal { declaration } = &bundle.types.get(origin.0 as usize)?.form else {
            return None;
        };
        let expected = vm.typing_registry.resolve_nominal(declaration)?;
        let metadata = vm.typing_registry.lookup_declaration_metadata(declaration)?;
        let algebraic = vm
            .typing_registry
            .get_pool(metadata.pool)?
            .bundle
            .declarations
            .get(metadata.record.0 as usize)?
            .algebraic
            .as_ref()?;
        if algebraic.phase != AlgebraicPhaseRef::Runtime || algebraic.shape != AlgebraicShapeRef::Product {
            return None;
        }
        let actual = actual.class(vm);
        Some(actual != expected && !crate::heap::is_strict_subclass(&vm.heap, actual, expected))
    })()
    .unwrap_or(false)
}

/// An instantiated physical argument contract. Lane constraints are kept as
/// lane constraints rather than incorrectly distributed over their elements.
pub(crate) struct ArgumentContract {
    pub(crate) slots: Vec<Option<RuntimeTypeRef>>,
    lanes: Vec<(Vec<usize>, RuntimeTypeRef)>,
}

impl ArgumentContract {
    pub(crate) fn has_lanes(&self) -> bool {
        !self.lanes.is_empty()
    }
}

/// Uninstantiated argument contract. Fixed observations deliberately exclude
/// rest captures, as required by the shared Dynamic-G kernel.
pub(crate) struct ArgumentTemplates {
    pub(crate) fixed: Vec<Option<RuntimeTypeRef>>,
    rest_elements: Vec<(usize, RuntimeTypeRef)>,
    lanes: Vec<(Vec<usize>, RuntimeTypeRef)>,
}

impl ArgumentTemplates {
    pub(crate) fn instantiate(self, vm: &mut VM, environment: &RuntimeTypeEnvironment) -> Result<ArgumentContract, RuntimeError> {
        let instantiate = |vm: &mut VM, ty| {
            crate::typing::instantiate_type_recipe(
                RuntimeTypeRecipe::Template(ty),
                environment,
                &mut vm.runtime_typing_context,
                &vm.typing_registry,
            )
            .ok_or_else(|| RuntimeError::Message("argument contract cannot be instantiated under fixed generic arguments".into()))
        };
        let mut slots = self
            .fixed
            .into_iter()
            .map(|ty| ty.map(|ty| instantiate(vm, ty)).transpose())
            .collect::<Result<Vec<_>, _>>()?;
        for (slot, ty) in self.rest_elements {
            slots[slot] = Some(instantiate(vm, ty)?);
        }
        let mut lanes = Vec::with_capacity(self.lanes.len());
        for (indexes, ty) in self.lanes {
            lanes.push((indexes, instantiate_lane(vm, environment, ty)?));
        }
        Ok(ArgumentContract { slots, lanes })
    }
}

/// Map declaration roles against the exact incoming selector without
/// substituting generic parameters. Admission, site projection and inference
/// all consume this mapping.
pub(crate) fn argument_templates(
    vm: &mut VM,
    method: ObjRef,
    selector: &Selector,
    arity: usize,
    strict: bool,
) -> Result<Option<ArgumentTemplates>, RuntimeError> {
    use telos_type_meta::declaration::{CallableParameterRoleRef as Role, PublishedTypeSlot, RestContractRef, RestModeRef};
    let assigned = matches!(selector.kind, SelectorKind::Setter | SelectorKind::SubscriptSet);
    if arity != selector.slots.len() + usize::from(assigned) {
        return Ok(None);
    }
    let method = vm.resolve_inherited_alias_leaf(method, "argument contract alias has no delegate")?;
    if let Some(arms) = vm
        .structural_proxy_stub_arms(method, selector)
        .map_err(|error| RuntimeError::NotAllowed(format!("structural proxy argument contract is unavailable: {error:?}")))?
    {
        let domain = vm.heap.method(method).proxy_stub.as_ref().and_then(|spec| spec.rest_domain()).cloned();
        if arms.is_empty() && domain.is_some() {
            return Ok(None);
        }
        let contracts = vm
            .structural_proxy_contracts(selector, &arms, arity)
            .map_err(|error| RuntimeError::NotAllowed(format!("structural proxy argument contract is unavailable: {error:?}")))?;
        let [(lanes, _)] = contracts.as_slice() else {
            return Err(RuntimeError::NotAllowed("structural overload requires whole-arm admission".into()));
        };
        let mut templates = ArgumentTemplates {
            fixed: lanes.iter().copied().map(Some).collect(),
            rest_elements: Vec::new(),
            lanes: Vec::new(),
        };
        if let Some(domain) = domain {
            let fixed_positionals = domain.fixed().slots.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
            let fixed_labels_len = domain.fixed().slots.len() - fixed_positionals;
            let selector_positionals = selector.slots.iter().take_while(|slot| **slot == SelectorSlot::Positional).count();
            for (index, slot) in selector.slots.iter().enumerate() {
                let captured = match slot {
                    SelectorSlot::Positional => index >= fixed_positionals,
                    SelectorSlot::Label(_) => index >= selector_positionals + fixed_labels_len,
                };
                if captured {
                    if let Some(ty) = templates.fixed[index].take() {
                        templates.rest_elements.push((index, ty));
                    }
                }
            }
        }
        return Ok(Some(templates));
    }
    let record = vm.typing_registry.method_semantics.get(method).and_then(|callable| {
        let pool = callable.pool;
        vm.typing_registry
            .get_pool(pool)?
            .bundle
            .callables
            .get(callable.record.0 as usize)
            .map(|record| (pool, record))
    });
    let Some((pool, record)) = record else {
        let method_obj = vm.heap.method(method);
        let holder_name = method_obj
            .holder
            .map(|holder| vm.heap.class(holder).name.clone())
            .unwrap_or_else(|| "<none>".to_owned());
        let declared_selector = vm.resolve_symbol(method_obj.signature.selector).to_owned();
        let kind_detail = match &method_obj.kind {
            crate::method::MethodKind::Closure(closure) => {
                let closure = vm.heap.closure(*closure);
                format!(
                    "Closure(name={}, module={})",
                    vm.resolve_symbol(closure.callable.name_sym),
                    vm.heap.module(closure.module).id
                )
            }
            crate::method::MethodKind::AttributeProvided => "AttributeProvided".to_owned(),
            crate::method::MethodKind::Primitive(_) => "Primitive".to_owned(),
            crate::method::MethodKind::ModuleProjection(_) => "ModuleProjection".to_owned(),
            crate::method::MethodKind::RouteHead => "RouteHead".to_owned(),
            crate::method::MethodKind::ProxyStub => "ProxyStub".to_owned(),
            _ => "Other".to_owned(),
        };
        return Err(RuntimeError::Message(format!(
            "argument contract requires semantic callable metadata (holder={holder_name}, declared={declared_selector}, incoming={}, kind={kind_detail})",
            selector.encode(),
        )));
    };
    let slot_type = |slot: &PublishedTypeSlot| -> Result<Option<RuntimeTypeRef>, RuntimeError> {
        match slot {
            PublishedTypeSlot::Known { form, .. } => Ok(Some(RuntimeTypeRef::Base { pool, node: *form })),
            _ if !strict => Ok(None),
            _ => Err(RuntimeError::Message("argument contract has an unpublished parameter type".into())),
        }
    };
    let mut contract = ArgumentTemplates {
        fixed: vec![None; arity],
        rest_elements: Vec::new(),
        lanes: Vec::new(),
    };
    let mut consumed = vec![false; arity];
    let mut rests = Vec::new();
    for parameter in &record.parameters {
        let index = match parameter.role.as_ref() {
            Some(Role::Positional) => selector
                .slots
                .iter()
                .enumerate()
                .position(|(i, slot)| !consumed[i] && matches!(slot, SelectorSlot::Positional)),
            Some(Role::Labeled) => {
                let label = parameter
                    .external_label
                    .as_deref()
                    .ok_or_else(|| RuntimeError::Internal("labeled parameter has no label".into()))?;
                selector
                    .slots
                    .iter()
                    .enumerate()
                    .position(|(i, slot)| !consumed[i] && matches!(slot, SelectorSlot::Label(name) if name == label))
            }
            Some(Role::Assigned) => assigned.then_some(selector.slots.len()),
            Some(Role::Rest { mode, contract }) => {
                rests.push((*mode, contract));
                continue;
            }
            None => return Err(RuntimeError::Message("argument contract lacks canonical parameter roles".into()).into()),
        };
        let Some(index) = index else { return Ok(None) };
        if consumed[index] {
            return Ok(None);
        }
        consumed[index] = true;
        contract.fixed[index] = slot_type(&parameter.ty)?;
    }
    for (mode, rest) in rests {
        let indexes = selector
            .slots
            .iter()
            .enumerate()
            .filter_map(|(i, slot)| {
                let accepts = match mode {
                    RestModeRef::Positional => matches!(slot, SelectorSlot::Positional),
                    RestModeRef::Labeled => matches!(slot, SelectorSlot::Label(_)),
                    RestModeRef::Complete => true,
                    _ => false,
                };
                (!consumed[i] && accepts).then_some(i)
            })
            .collect::<Vec<_>>();
        match mode {
            RestModeRef::Positional | RestModeRef::Labeled | RestModeRef::Complete => {}
            _ => return Err(RuntimeError::Message("argument contract has a legacy rest mode".into()).into()),
        }
        match rest {
            RestContractRef::Unconstrained => {}
            RestContractRef::Element(slot) => {
                if let Some(expected) = slot_type(slot)? {
                    contract.rest_elements.extend(indexes.iter().map(|&index| (index, expected)));
                }
            }
            RestContractRef::Lane(node) => contract.lanes.push((indexes.clone(), RuntimeTypeRef::Base { pool, node: *node })),
            RestContractRef::Invalid => return Err(RuntimeError::Message("argument contract has an invalid rest annotation".into()).into()),
        }
        for index in indexes {
            consumed[index] = true;
        }
    }
    Ok(consumed.iter().all(|value| *value).then_some(contract))
}

/// Instantiate the shared exact-selector mapping.
pub(crate) fn argument_contract(
    vm: &mut VM,
    method: ObjRef,
    environment: &RuntimeTypeEnvironment,
    selector: &Selector,
    arity: usize,
    strict: bool,
) -> PhResult<Option<ArgumentContract>> {
    Ok(argument_templates(vm, method, selector, arity, strict)?
        .map(|templates| templates.instantiate(vm, environment))
        .transpose()?)
}

/// Concrete positional/labeled type packs denote captured Pack lanes. The
/// runtime membership relation takes proper value types, not kind-level terms.
pub(crate) fn instantiate_lane(vm: &mut VM, environment: &RuntimeTypeEnvironment, ty: RuntimeTypeRef) -> Result<RuntimeTypeRef, RuntimeError> {
    use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeTupleElement};
    use telos_type_meta::type_node::TypeNode;
    let instantiate = |vm: &mut VM, ty| {
        crate::typing::instantiate_type_recipe(
            RuntimeTypeRecipe::Template(ty),
            environment,
            &mut vm.runtime_typing_context,
            &vm.typing_registry,
        )
        .ok_or_else(|| RuntimeError::Message("rest lane cannot be instantiated under fixed generic arguments".into()))
    };
    let ty = instantiate(vm, ty)?;
    let RuntimeTypeRef::Base { pool, node } = ty else { return Ok(ty) };
    let form = vm
        .typing_registry
        .get_pool(pool)
        .and_then(|p| p.bundle.types.get(node.0 as usize))
        .ok_or_else(|| RuntimeError::Internal("rest lane type metadata is missing".into()))?
        .form
        .clone();
    let elements = match form {
        TypeNode::TypePack(elements) => elements
            .iter()
            .map(|node| {
                Ok(RuntimeTupleElement {
                    label: None,
                    ty: instantiate(vm, RuntimeTypeRef::Base { pool, node: *node })?,
                })
            })
            .collect::<Result<Vec<_>, RuntimeError>>()?,
        TypeNode::LabeledTypePack(elements) => elements
            .iter()
            .map(|element| {
                Ok(RuntimeTupleElement {
                    label: Some(element.label.clone()),
                    ty: instantiate(vm, RuntimeTypeRef::Base { pool, node: element.element })?,
                })
            })
            .collect::<Result<Vec<_>, RuntimeError>>()?,
        TypeNode::CompleteTypePack { positionals, labeled } => {
            let pos = instantiate_lane(vm, environment, RuntimeTypeRef::Base { pool, node: positionals })?;
            let lab = instantiate_lane(vm, environment, RuntimeTypeRef::Base { pool, node: labeled })?;
            let elements = |ty| {
                let RuntimeTypeRef::Overlay(id) = ty else { return None };
                match vm.runtime_typing_context.overlay.type_node(id)? {
                    RuntimeOverlayTypeNode::Pack(elements) => Some(elements.to_vec()),
                    _ => None,
                }
            };
            let mut pos = elements(pos).ok_or_else(|| RuntimeError::Message("complete rest positional lane is not closed".into()))?;
            let lab = elements(lab).ok_or_else(|| RuntimeError::Message("complete rest labeled lane is not closed".into()))?;
            if pos.iter().any(|element| element.label.is_some()) || lab.iter().any(|element| element.label.is_none()) {
                return Err(RuntimeError::Internal("complete rest lane has inconsistent labels".into()));
            }
            pos.extend(lab);
            pos
        }
        _ => return Ok(ty),
    };
    Ok(vm
        .runtime_typing_context
        .overlay
        .type_ref(RuntimeOverlayTypeNode::Pack(elements.into_boxed_slice())))
}

/// Project closed captured lane contracts to physical slots when the lane
/// has a canonical fixed shape. Open or abstract lanes remain unprojected.
pub(crate) fn project_argument_slots(vm: &VM, contract: &ArgumentContract, selector: &Selector) -> Vec<Option<RuntimeTypeRef>> {
    use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeTupleElement};
    use telos_type_meta::type_node::{AnonymousTupleRemainderRef, StructuralMemberPresenceRef, TypeNode};
    let mut slots = contract.slots.clone();
    for (indexes, lane) in &contract.lanes {
        let elements = match *lane {
            RuntimeTypeRef::Overlay(id) => match vm.runtime_typing_context.overlay.type_node(id) {
                Some(RuntimeOverlayTypeNode::Pack(elements)) => elements.to_vec(),
                _ => continue,
            },
            RuntimeTypeRef::Base { pool, node } => {
                let Some(form) = vm.typing_registry.get_pool(pool).and_then(|p| p.bundle.types.get(node.0 as usize)) else {
                    continue;
                };
                let TypeNode::Pack(pack) = &form.form else { continue };
                if pack.positional_remainder != AnonymousTupleRemainderRef::None
                    || pack.labeled_remainder != AnonymousTupleRemainderRef::None
                    || pack.elements.iter().any(|element| element.presence != StructuralMemberPresenceRef::Required)
                {
                    continue;
                }
                pack.elements
                    .iter()
                    .map(|element| RuntimeTupleElement {
                        label: element.label.clone(),
                        ty: RuntimeTypeRef::Base { pool, node: element.ty },
                    })
                    .collect()
            }
        };
        if let Some(projected) = project_closed_lane_slots(selector, indexes, &elements) {
            for (&index, ty) in indexes.iter().zip(projected) {
                slots[index] = Some(ty);
            }
        }
    }
    slots
}

/// A closed lane is an ordered product. Matching labels as an unordered
/// set would describe a contract for a selector that the lane cannot admit.
fn project_closed_lane_slots(selector: &Selector, indexes: &[usize], elements: &[crate::typing::overlay::RuntimeTupleElement]) -> Option<Vec<RuntimeTypeRef>> {
    if indexes.len() != elements.len() {
        return None;
    }
    indexes
        .iter()
        .zip(elements)
        .map(|(&index, element)| {
            let matches = match selector.slots.get(index)? {
                SelectorSlot::Positional => element.label.is_none(),
                SelectorSlot::Label(label) => element.label.as_deref() == Some(label.as_str()),
            };
            matches.then_some(element.ty)
        })
        .collect()
}

/// A closed Pack type describing the exact captured descriptor lane.
fn argument_lane_type(vm: &mut VM, selector: &Selector, indexes: &[usize], actuals: &[RuntimeTypeRef]) -> RuntimeTypeRef {
    use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeTupleElement};
    let elements = indexes
        .iter()
        .map(|&index| RuntimeTupleElement {
            label: match &selector.slots[index] {
                SelectorSlot::Positional => None,
                SelectorSlot::Label(label) => Some(label.clone().into_boxed_str()),
            },
            ty: actuals[index],
        })
        .collect::<Vec<_>>();
    vm.runtime_typing_context
        .overlay
        .type_ref(RuntimeOverlayTypeNode::Pack(elements.into_boxed_slice()))
}

fn exact_type_admitted(vm: &VM, actual: RuntimeTypeRef, expected: RuntimeTypeRef) -> PhResult<bool> {
    crate::typing::relation::subtype(&vm.runtime_typing_context, &vm.typing_registry, &vm.heap, actual, expected)
        .ok_or_else(|| RuntimeError::Message("argument admission has no exact subtype proof".into()).into())
}

pub(crate) fn descriptor_contract_admits(vm: &mut VM, contract: &ArgumentContract, selector: &Selector, arguments: &[RuntimeTypeRef]) -> PhResult<bool> {
    for (&actual, expected) in arguments.iter().zip(&contract.slots) {
        if let Some(expected) = expected {
            if !exact_type_admitted(vm, actual, *expected)? {
                return Ok(false);
            }
        }
    }
    for (indexes, expected) in &contract.lanes {
        let lane = argument_lane_type(vm, selector, indexes, arguments);
        if !exact_type_admitted(vm, lane, *expected)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Runtime value admission under a fixed environment. Unlike descriptor
/// admission, fixed and element slots use value membership (including
/// singleton values) rather than approximate runtime-class subtyping.
pub(crate) fn value_contract_admits(
    vm: &mut VM,
    contract: &ArgumentContract,
    selector: &Selector,
    arguments: &[Value],
    viewer: Option<&telos_modules::ModuleId>,
) -> PhResult<bool> {
    for (&actual, expected) in arguments.iter().zip(&contract.slots) {
        if let Some(expected) = expected {
            match reflected_value_membership_with_viewer(vm, actual, *expected, viewer) {
                ReflectedMembership::Member => {}
                ReflectedMembership::NotMember => return Ok(false),
                ReflectedMembership::Unavailable => return Err(RuntimeError::Message("argument admission requires runtime membership evidence".into()).into()),
            }
        }
    }
    for (indexes, expected) in &contract.lanes {
        let mut positionals = Vec::new();
        let mut labeled = Vec::new();
        for &index in indexes {
            match &selector.slots[index] {
                SelectorSlot::Positional => positionals.push(arguments[index]),
                SelectorSlot::Label(label) => labeled.push((vm.get_or_intern(label), arguments[index])),
            }
        }
        let lane = crate::product::finish_pack_value(vm, positionals, labeled)?;
        let roots = vm.stack.len();
        vm.stack.push(lane);
        let membership = reflected_value_membership_with_viewer(vm, lane, *expected, viewer);
        vm.stack.truncate(roots);
        match membership {
            ReflectedMembership::Member => {}
            ReflectedMembership::NotMember => return Ok(false),
            ReflectedMembership::Unavailable => return Err(RuntimeError::Message("rest lane admission requires runtime membership evidence".into()).into()),
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typing::handle::RuntimeOverlayTypeId;
    use crate::typing::overlay::RuntimeTupleElement;

    #[test]
    fn closed_rest_lane_projection_preserves_ordered_capture_shape() {
        let first = RuntimeTypeRef::Overlay(RuntimeOverlayTypeId(1));
        let second = RuntimeTypeRef::Overlay(RuntimeOverlayTypeId(2));
        let elements = [
            RuntimeTupleElement {
                label: Some("a".into()),
                ty: first,
            },
            RuntimeTupleElement {
                label: Some("b".into()),
                ty: second,
            },
        ];
        let make = |labels: &[&str]| Selector::method("route", labels.iter().map(|label| SelectorSlot::Label((*label).into())).collect::<Vec<_>>()).unwrap();
        let exact = make(&["fixed", "a", "b"]);
        assert_eq!(project_closed_lane_slots(&exact, &[1, 2], &elements), Some(vec![first, second]));
        let reversed = make(&["fixed", "b", "a"]);
        assert_eq!(project_closed_lane_slots(&reversed, &[1, 2], &elements), None);
        assert_eq!(project_closed_lane_slots(&exact, &[1], &elements), None);
        assert_eq!(project_closed_lane_slots(&exact, &[1, 3], &elements), None);
        assert_eq!(project_closed_lane_slots(&exact, &[], &[]), Some(vec![]));
    }
}
