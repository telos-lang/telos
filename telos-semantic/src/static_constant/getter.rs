//! Reconstructs source-free acquisition evidence for direct module constants
//! that capture a public generated component getter on a scalar-field data value.

use super::StaticConstantId;
use crate::checker::associated::{BehavioralFamilySpec, CallableReferenceResolutionKind};
use crate::identity::{CallableId, DeclarationId, DispatchSide, InvocationTargetId, ModuleId};
use crate::impls::{CallableDefinitionBodyProvenance, CallableDefinitionOrigin};
use crate::module_bindings::ModuleBindingPhase;
use crate::snapshot::SemanticSnapshot;
use crate::static_domain::StaticValueDomain;
use crate::static_eval::StaticEvaluationRoot;
use crate::static_value::{StaticBoundFamily, StaticValueData, StaticValueRef};
use crate::surface::MemberVisibility;
use crate::types::store::TypeData;
use std::collections::BTreeMap;
use telos_common::selector::Selector;

/// Returns the module bindings eligible for source-free getter materialization.
/// Every alias must reach a verified acquisition through exact lexical reads.
pub fn certified_static_getter_constants(module: &ModuleId, snapshot: &SemanticSnapshot) -> Result<BTreeMap<StaticConstantId, StaticValueRef>, &'static str> {
    let mut families = snapshot
        .static_constants()
        .module_constants(module)
        .filter_map(|product| {
            let value = product.value?;
            let StaticValueData::BoundFamily(family) = snapshot.static_values().get(value).ok()? else {
                return None;
            };
            Some((product, value, family.as_ref()))
        })
        .peekable();
    if families.peek().is_none() {
        return Ok(BTreeMap::new());
    }
    let main = CallableId::new(
        DeclarationId::new(module.clone(), "<main>".into()),
        Selector::getter("<main>").unwrap(),
        DispatchSide::Instance,
    );
    let analysis = snapshot.callable_analyses.get(&main).ok_or("missing module initializer analysis")?;
    let mut expressions: Vec<_> = analysis.expressions.values().collect();
    expressions.sort_unstable_by_key(|e| (e.range.start, std::cmp::Reverse(e.range.end)));
    let mut acquisitions = Vec::new();
    let mut aliases = BTreeMap::<&str, Vec<_>>::new();
    let mut count = 0;
    for (product, value, family) in families {
        count += 1;
        let binding = snapshot.module_static_binding(product.symbol()).ok_or("missing static getter binding")?;
        let range = product.initializer_range;
        let authority = product.authority.as_ref().ok_or("missing checked constant authority")?;
        if !product.is_authoritative_reduced_leaf(&product.id)
            || binding.phase != ModuleBindingPhase::StaticConstant
            || binding.source_body != main
            || binding.state.name != product.id.name()
            || binding.initializer_range != Some(range)
            || binding.declaration_range != product.declaration_range
            || range.start >= range.end
        {
            return Err("static getter initializer disagrees with its lexical binding");
        }
        let [read] = authority.static_constant_reads.as_ref() else {
            return Err("static getter requires one checked constant read");
        };
        let target = snapshot.module_static_binding(read).ok_or("missing static getter operand binding")?;
        let operand = snapshot.static_constant_by_symbol(read).ok_or("missing static getter operand value")?;
        if &read.module != module
            || target.source_body != main
            || target.phase != ModuleBindingPhase::StaticConstant
            || target.state.name != read.name.as_ref()
            || !operand.is_authoritative_reduced_leaf(&operand.id)
        {
            return Err("static getter operand is not a local checked constant");
        }

        let start = expressions.partition_point(|e| e.range.start < range.start);
        let end = expressions.partition_point(|e| e.range.start < range.end);
        let (root, children) = expressions[start..end].split_first().ok_or("missing checked getter initializer")?;
        if root.range != range {
            return Err("static getter initializer does not match the checked expression");
        }
        match analysis.callable_reference_resolutions.get(&root.id).map(|reference| &reference.kind) {
            None if children.is_empty() && root.binding_read == Some(target.source_binding) && operand.value == Some(value) => {
                aliases.entry(operand.id.name()).or_default().push((&product.id, value));
            }
            Some(CallableReferenceResolutionKind::BoundFamily { family_type, spec, members }) => {
                let [receiver] = children else {
                    return Err("static getter requires a direct receiver binding");
                };
                let [member] = members.as_ref() else {
                    return Err("static getter requires one checked operation");
                };
                if receiver.range == range
                    || receiver.range.end > range.end
                    || receiver.binding_read != Some(target.source_binding)
                    || operand.value != Some(family.receiver)
                    || *family_type != family.family_type
                    || spec != &family.spec
                    || root.denotation != family.instance_denotation()
                    || member.conditional.is_some()
                    || member.conditional_capability.is_some()
                    || member.trait_dispatch.is_some()
                {
                    return Err("static getter disagrees with the checked acquisition");
                }
                let [callable] = family.members.as_ref() else {
                    return Err("static getter requires a single callable");
                };
                if !matches!(&member.target, InvocationTargetId::Behavioral(id) if id == callable)
                    || family.viewer != *module
                    || family.allocation.ordinal != 0
                    || family.allocation.root != StaticEvaluationRoot::for_constant(&product.id, authority.input_fingerprint)
                {
                    return Err("static getter allocation or target disagrees with its producer");
                }
                let TypeData::Callable(contract) = snapshot.store.get(member.callable_type) else {
                    return Err("missing static getter call contract");
                };
                if !contract.parameters.is_empty()
                    || member.operation != crate::types::family::FamilyOperationShape::getter()
                    || member.member_kind != crate::types::family::FamilyMemberTypeKind::Value
                {
                    return Err("invalid static getter operation");
                }
                validate_component_getter(snapshot, family, callable, contract.return_type)?;
                acquisitions.push((&product.id, value));
            }
            _ => return Err("static Family requires a checked getter acquisition or alias"),
        }
    }

    let mut certified = BTreeMap::new();
    while let Some((id, value)) = acquisitions.pop() {
        if certified.insert(id.clone(), value).is_none() {
            acquisitions.extend(aliases.remove(id.name()).into_iter().flatten());
        }
    }
    if certified.len() != count {
        return Err("static getter alias has no checked allocation root");
    }
    Ok(certified)
}

fn validate_component_getter(
    snapshot: &SemanticSnapshot,
    family: &StaticBoundFamily,
    callable: &CallableId,
    checked_result: crate::types::id::TypeId,
) -> Result<(), &'static str> {
    let values = snapshot.static_values();
    let StaticValueData::Data(data) = values.get(family.receiver).map_err(|_| "missing static getter receiver")? else {
        return Err("static getter receiver must be a const data value");
    };
    let data = values.get_data(*data).map_err(|_| "missing static data receiver")?;
    let info = snapshot.data_semantics.data_info(&data.owner).ok_or("missing static getter data declaration")?;
    let definition = snapshot.callable_definitions.get(callable).ok_or("missing static getter definition")?;
    let CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { component } = &definition.body_provenance else {
        return Err("static getter requires a generated component projection");
    };
    let field = info
        .components
        .get(component.index as usize)
        .filter(|field| field.id == *component)
        .ok_or("invalid static getter component")?;
    let selector = Selector::getter(field.local_name.as_ref()).map_err(|_| "invalid static getter selector")?;
    let signature = snapshot.callable_signatures.get(callable).ok_or("missing generated getter signature")?;
    let visibility = snapshot
        .surfaces
        .get(&data.owner)
        .and_then(|surface| surface.surface(DispatchSide::Instance).callable_visibility.get(&selector));
    if !matches!(snapshot.store.get(family.receiver_type), TypeData::Nominal { declaration } if declaration == &data.owner)
        || data.result_type != family.receiver_type
        || info.root_form != data.result_type
        || info.generic_signature.is_some()
        || !info.is_static_capable()
        || info.constructor.constructor != data.constructor
        || definition.origin != CallableDefinitionOrigin::PrimaryDeclaration
        || !signature.is_final
        || signature.generics.is_some()
        || !signature.parameters.is_empty()
        || visibility != Some(&MemberVisibility::Public)
        || callable != &CallableId::new(data.owner.clone(), selector.clone(), DispatchSide::Instance)
        || family.spec != BehavioralFamilySpec::Exact(selector)
        || signature.declared_return.canonical_type() != Some(checked_result)
        || field.declared_type.canonical_type() != Some(checked_result)
    {
        return Err("static getter disagrees with its public data component contract");
    }
    family
        .validate_shape(&snapshot.store)
        .map_err(|_| "invalid static getter structural contract")?;
    // Current acquisitions use the canonical nominal Family<P> type. Its
    // closed selector fragment retains the full getter signature; legacy
    // structural Family entries retain the value type directly.
    let store = snapshot.store.as_ref();
    let result = if let Some(fragment) = crate::types::family::bound_family_fragment(store, family.family_type) {
        let TypeData::Surface(row) = store.get(fragment) else {
            return Err("missing canonical Family selector fragment");
        };
        let [entry] = store.surface_row(*row).entries.as_ref() else {
            return Err("static getter requires one exact selector entry");
        };
        let [arm] = entry.arms.as_ref() else {
            return Err("static getter requires one exact callable contract");
        };
        let TypeData::Callable(contract) = store.get(arm.signature) else {
            return Err("missing static getter fragment call contract");
        };
        if entry.selector != callable.selector || !contract.parameters.is_empty() {
            return Err("invalid static getter fragment operation");
        }
        contract.return_type
    } else {
        let TypeData::Family(id) = store.get(family.family_type) else {
            return Err("missing structural Family type");
        };
        let [member] = store.get_family(*id).members.as_ref() else {
            return Err("static getter requires one structural member");
        };
        member.ty
    };
    if result != checked_result {
        return Err("incorrect static getter result type");
    }
    if data.components.len() != info.components.len() || data.components.iter().zip(info.components.iter()).any(|((id, value), field)| {
        id != &field.id
            || !matches!(values.domain_of(*value, &snapshot.store), Ok(StaticValueDomain::ValueType(ty)) if Some(ty) == field.declared_type.canonical_type())
    }) {
        return Err("static getter receiver requires exact scalar component values");
    }
    Ok(())
}
