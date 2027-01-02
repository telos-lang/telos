//! Relocate all checked sites in isolation before publishing any recipe.
use super::identity::StableOwnerCatalog;
use super::import::{
    allocation_error, import_stable_callable_with_allocation_budget, import_stable_declaration_with_allocation_budget,
    import_stable_variant_with_allocation_budget, referential,
};
use crate::console_intrinsic::{FormatSpec, FormatType};
use crate::core_surface::{registered_error_trait, universe_declaration};
use crate::error_recipe::{Cause, Component, ErrorRecipe, Segment, Site, attribute_id, formatter, valid_code};
use crate::identity::{CallableId, DeclarationId, DispatchSide};
use crate::impls::{ConformanceCompleteness, ConformanceTarget};
use crate::snapshot::SemanticSnapshot;
use std::collections::{BTreeMap, BTreeSet};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorSlot};
use telos_compiler_artifact::ArtifactError;
use telos_compiler_artifact::attribute::{MAX_ERROR_TEMPLATE_SEGMENTS, PortableErrorRecipeV1, PortableErrorSegmentV1};
use telos_compiler_artifact::module_world::SpanV1;
use telos_native_meta::UniverseKey;
use telos_type_meta::allocation::AllocationBudget;

fn span(raw: &SpanV1, within: Option<SourceRange>) -> Result<SourceRange, ArtifactError> {
    if raw.start >= raw.end || raw.end > u32::MAX as u64 {
        return Err(referential("invalid error recipe range"));
    }
    let range = SourceRange {
        start: raw.start as usize,
        end: raw.end as usize,
    };
    if within.is_some_and(|outer| !outer.contains_range(&range)) {
        return Err(referential("error recipe reference outside application"));
    }
    Ok(range)
}

pub(super) fn import(
    rows: &[PortableErrorRecipeV1],
    catalog: &StableOwnerCatalog<'_>,
    modules: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    snapshot: &SemanticSnapshot,
    allocations: &mut AllocationBudget,
) -> Result<BTreeMap<DeclarationId, ErrorRecipe>, ArtifactError> {
    let mut result = BTreeMap::new();
    let mut codes = BTreeSet::new();
    allocations
        .reserve_array::<(DeclarationId, ErrorRecipe)>(rows.len())
        .map_err(allocation_error)?;
    if rows.windows(2).any(|w| w[0].owner >= w[1].owner) {
        return Err(referential("noncanonical error recipe owner order"));
    }
    for row in rows {
        let owner = catalog.declaration_with_allocation_budget(&row.owner, allocations)?;
        let display = catalog.conformance_head(&row.display)?;
        let error = catalog.conformance_head(&row.error)?;
        let data = snapshot.data_semantics.data_info(&owner);
        let sum = snapshot.enum_semantics.enum_info(&owner);
        if row.sites.is_empty() || data.is_some() == sum.is_some() || row.sites.len() != sum.map_or(1, |s| s.variants.len()) {
            return Err(referential("error recipe layout or case set is incomplete"));
        }
        for (head, required) in [(&display, formatter("Display")), (&error, registered_error_trait().declaration)] {
            let c = snapshot
                .conformance_index
                .get(head)
                .ok_or_else(|| referential("missing error recipe witness"))?;
            let plan = snapshot
                .conformance_witness_plans
                .get(head)
                .ok_or_else(|| referential("missing error recipe witness plan"))?;
            if !c.eligible
                || !c.authorized
                || c.target != ConformanceTarget::Declaration(owner.clone())
                || c.trait_ref.declaration != required
                || plan.trait_ref_template != c.trait_ref
                || !matches!(plan.completeness, ConformanceCompleteness::Complete)
            {
                return Err(referential("error recipe witness disagrees with owner or requirement"));
            }
        }
        let mut sites = allocations.vector(row.sites.len()).map_err(allocation_error)?;
        let mut seen = BTreeSet::new();
        for raw in &row.sites {
            let range = span(&raw.range, None)?;
            let variant = raw
                .variant
                .as_ref()
                .map(|id| import_stable_variant_with_allocation_budget(id, allocations))
                .transpose()?;
            let case = if let Some(id) = &variant {
                if !sum.is_some_and(|s| s.variants.contains(id)) || !seen.insert(id.clone()) {
                    return Err(referential("wrong or duplicate error recipe case"));
                }
                Some(snapshot.enum_semantics.variant_info(id).ok_or_else(|| referential("missing recipe variant"))?)
            } else if data.is_some() {
                None
            } else {
                return Err(referential("missing recipe variant"));
            };
            let field = |index: u32| {
                let i = index as usize;
                if let Some(c) = case.and_then(|v| v.fields.get(i)).filter(|c| c.is_projectable()) {
                    return Ok((Component::Case(c.id.clone()), c.declared_type.canonical_type()));
                }
                if let Some(c) = data.and_then(|d| d.components.get(i)).filter(|c| c.is_projectable()) {
                    return Ok((Component::Product(c.id.clone()), c.declared_type.canonical_type()));
                }
                Err(referential("invalid error recipe component"))
            };
            let cause = if let Some(c) = &raw.cause {
                let (component, ty) = field(c.component)?;
                let ty = ty.ok_or_else(|| referential("untyped error cause"))?;
                let optional = snapshot.store.nominal_origin_declaration(ty) == Some(&universe_declaration(UniverseKey::Option));
                let arity = case.map_or_else(|| data.map_or(0, |d| d.components.len()), |v| v.fields.len());
                if optional != c.optional || ((c.conversion || raw.forward) && (arity != 1 || optional)) {
                    return Err(referential("invalid error cause shape"));
                }
                Some(Cause {
                    component,
                    optional,
                    conversion: c.conversion,
                    range: span(&c.range, Some(range))?,
                })
            } else {
                None
            };
            let code = match (&raw.code, &raw.code_range) {
                (None, None) => None,
                (Some(text), Some(r)) if valid_code(text) && codes.insert((owner.module.project, text.as_str())) => {
                    Some((allocations.string(text).map_err(allocation_error)?, span(r, Some(range))?))
                }
                _ => return Err(referential("invalid or duplicate package error code")),
            };
            let mut segments = |items: &[PortableErrorSegmentV1], help: bool| -> Result<Vec<Segment>, ArtifactError> {
                if items.len() > MAX_ERROR_TEMPLATE_SEGMENTS {
                    return Err(referential("error template segment limit exceeded"));
                }
                let mut result = allocations.vector(items.len()).map_err(allocation_error)?;
                for segment in items {
                    result.push(match segment {
                        PortableErrorSegmentV1::Literal { text } => {
                            if text.is_empty() || help && text.chars().any(char::is_control) {
                                return Err(referential("invalid error template literal"));
                            }
                            Segment::Literal(allocations.string(text).map_err(allocation_error)?)
                        }
                        PortableErrorSegmentV1::Field {
                            component,
                            range: r,
                            spec,
                            spec_range,
                            formatter: decl,
                        } => {
                            let (component, ty) = field(*component)?;
                            let spec_range = spec_range.as_ref().map(|r| span(r, Some(range))).transpose()?;
                            let fmt = FormatSpec::parse(spec.as_deref().unwrap_or("")).map_err(|_| referential("invalid recipe format specification"))?;
                            let required = import_stable_declaration_with_allocation_budget(decl, allocations)?;
                            if ty.is_none()
                                || cause.as_ref().is_some_and(|c| c.component == component)
                                || fmt.fmt_type == FormatType::Debug
                                || required != formatter(fmt.fmt_type.trait_name())
                                || spec.as_ref().map(String::len) != spec_range.map(|r| r.len())
                            {
                                return Err(referential("invalid error template obligation"));
                            }
                            Segment::Field {
                                component,
                                name_range: span(r, Some(range))?,
                                spec_range,
                                formatter: required,
                                spec: spec.as_ref().map(|s| allocations.boxed_str(s).map_err(allocation_error)).transpose()?,
                            }
                        }
                    })
                }
                Ok(result)
            };
            let message = segments(&raw.message, false)?;
            let help = segments(&raw.help, true)?;
            if raw.forward && (!message.is_empty() || !help.is_empty() || code.is_some() || cause.is_none())
                || !raw.forward && message.is_empty() && variant.is_some()
            {
                return Err(referential("invalid forwarding or display recipe"));
            }
            let mut slots = Vec::new();
            if !message.is_empty() {
                slots.push(SelectorSlot::Positional)
            }
            if code.is_some() {
                slots.push(SelectorSlot::Label("code".into()))
            }
            if !help.is_empty() {
                slots.push(SelectorSlot::Label("help".into()))
            }
            if let Some(c) = &cause
                && (c.conversion || !raw.forward)
            {
                slots.push(SelectorSlot::Label(if c.conversion { "convert" } else { "cause" }.into()))
            }
            let selector = if raw.forward && slots.is_empty() {
                Selector::getter("forward")
            } else {
                Selector::method(if raw.forward { "forward" } else { "call" }, slots)
            }
            .map_err(|_| referential("invalid recipe selector"))?;
            let constructor = import_stable_callable_with_allocation_budget(&raw.constructor, allocations)?;
            if constructor != CallableId::method(attribute_id(), selector, DispatchSide::Class) {
                return Err(referential("error recipe selector or owner mismatch"));
            }
            sites.push(Site {
                variant,
                constructor,
                range,
                message,
                help,
                code,
                cause,
                forward: raw.forward,
            });
        }
        // Imported snapshots do not carry a live linked-module query table.
        // Use the same checked module exports as package documentation.
        let module = modules
            .modules
            .iter()
            .find(|m| m.identity == row.owner.module)
            .ok_or_else(|| referential("foreign error recipe module"))?;
        let exported = module.exports.iter().any(|export| export.internal_name.as_str() == owner.name.as_ref());
        result.insert(
            owner,
            ErrorRecipe {
                exported,
                sites,
                display,
                error,
            },
        );
    }
    Ok(result)
}
