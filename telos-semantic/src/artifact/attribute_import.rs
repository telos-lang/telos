//! Fail-closed semantic attribute import from `PortableModuleAttributeSemanticV1`.
//!
//! Validates ownership, canonical ordering, relocated type/conformance/static-value
//! integrity, and normalized publication digests. Never replays attribute hooks.

use super::identity::StableOwnerCatalog;
use super::import::{
    CallableEvidenceImporter, allocation_error, import_generic_conformance_key_with_allocation_budget, import_stable_callable_with_allocation_budget,
    import_stable_declaration_with_allocation_budget, import_stable_field_identity_with_allocation_budget, import_stable_module_with_allocation_budget,
    import_stable_variant_with_allocation_budget, referential,
};
use crate::attribute_analysis::{AttributeAnalysisContext, AttributeApplicationId, AttributeArgumentId, AttributeOwnerId, AttributeStorageId};
use crate::attribute_context::{HookOutcome, StagedCallEvidence, StagedHook, StagedHookEffect, WrapperFrame};
use crate::attribute_publication::{
    AttributeEffectKind, AttributeHiddenSlotPublication, AttributePublicationApplication, AttributePublicationProduct, AttributeStageKind,
    compute_publication_digest,
};
use crate::attribute_staging::{
    PendingAttributeProviders, PrivilegedAttributeApplication, PrivilegedProtocol, ProtocolApplication, TargetView, TargetViewKind,
};
use crate::db::fingerprint::attribute_publication_product_fingerprint;
use crate::field_key::FieldKey;
use crate::generic_evidence::GenericConformanceEvidence;
use crate::identity::{CallableId, DataComponentId, DataConstructorId, DeclarationId, VariantFieldId};
use crate::static_value::{StaticFloat, StaticSequenceFamily, StaticValueRef, StaticValueStore};
use crate::types::id::TypeId;
use crate::types::store::{TypeStore, artifact::TypeRelocation};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_common::range::SourceRange;
use telos_compiler_artifact::attribute::{
    PortableAttributeAnalysisContextV1, PortableAttributeApplicationIdV1, PortableAttributeArgumentIdV1, PortableAttributeEffectKindV1,
    PortableAttributeOwnerV1, PortableAttributeStageKindV1, PortableAttributeStaticValueV1, PortableAttributeStorageIdV1, PortableHookOutcomeV1,
    PortableModuleAttributeSemanticV1, PortablePrivilegedApplicationV1, PortablePrivilegedProtocolV1, PortableStagedCallEvidenceV1, PortableStagedHookEffectV1,
    PortableTargetViewKindV1, PortableWrapperFrameV1,
};
use telos_compiler_artifact::semantic::static_value::{FieldKeyV1, SequenceFamilyV1};
use telos_compiler_artifact::{ArtifactError, ValidationLimits};
use telos_type_meta::allocation::AllocationBudget;

#[derive(Debug, Default)]
pub struct ImportedSemanticAttributes {
    pub publications: BTreeMap<DeclarationId, Arc<AttributePublicationProduct>>,
    pub input_fingerprints: BTreeMap<DeclarationId, crate::db::InputFingerprint>,
    pub privileged: BTreeMap<AttributeArgumentId, Arc<PrivilegedAttributeApplication>>,
    pub argument_packs: BTreeMap<CallableId, TypeId>,
    pub class_wide_targets: BTreeMap<DeclarationId, BTreeSet<CallableId>>,
    pub pending_providers: PendingAttributeProviders,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn import_semantic_attributes(
    modules: &[PortableModuleAttributeSemanticV1],
    _owner_catalog: Option<&StableOwnerCatalog<'_>>,
    declaration_table: &crate::declarations::DeclarationTypeTable,
    type_relocation: &TypeRelocation,
    type_store: &TypeStore,
    static_values: &mut StaticValueStore,
    source_plan_fingerprints: &[(crate::identity::ConformanceHeadId, crate::db::ProductFingerprint)],
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<ImportedSemanticAttributes, ArtifactError> {
    let mut result = ImportedSemanticAttributes::default();
    let mut seen_modules = BTreeSet::new();

    for module_row in modules {
        let module_id = import_stable_module_with_allocation_budget(&module_row.module, allocations)?;
        if !seen_modules.insert(module_id.clone()) {
            return Err(referential("duplicate module in attribute semantic section"));
        }

        let mut seen_owners = BTreeSet::new();
        for pub_row in &module_row.publications {
            let owner = import_stable_declaration_with_allocation_budget(&pub_row.owner, allocations)?;
            if owner.module != module_id {
                return Err(referential("attribute publication declaration belongs to another module"));
            }
            if !seen_owners.insert(owner.clone()) {
                return Err(referential("duplicate declaration owner in attribute publication section"));
            }
            if owner.name.as_ref() != "<main>"
                && !crate::identity::ModuleBehaviorIdentityExt::is_module_behavior(&owner)
                && declaration_table.get(&owner).is_none()
            {
                return Err(referential("attribute publication owner is absent from structural declaration table"));
            }

            let mut applications = Vec::with_capacity(pub_row.applications.len());
            let mut seen_arg_ids = BTreeSet::new();
            for (expected_ordinal, wire_app) in pub_row.applications.iter().enumerate() {
                if wire_app.source_ordinal as usize != expected_ordinal {
                    return Err(referential("attribute publication application source_ordinal is non-canonical"));
                }
                let application_id = import_application_id(&wire_app.application_id, allocations)?;
                let argument_id = import_argument_id(&wire_app.argument_id, allocations)?;
                if !seen_arg_ids.insert(argument_id.clone()) {
                    return Err(referential("duplicate attribute argument id in publication"));
                }
                let expected_owner_decl = argument_id.owner.declaration().cloned().or_else(|| match &argument_id.owner {
                    AttributeOwnerId::Module(m) => Some(DeclarationId::new(m.clone(), "<main>".into())),
                    _ => None,
                });
                if expected_owner_decl.as_ref() != Some(&owner) {
                    return Err(referential("attribute application argument owner disagrees with publication declaration"));
                }
                if application_id.owner != argument_id.owner || application_id.occurrence != argument_id.occurrence {
                    return Err(referential("attribute application id disagrees with argument id"));
                }

                let stage = match wire_app.stage {
                    PortableAttributeStageKindV1::Static => AttributeStageKind::Static,
                    PortableAttributeStageKindV1::RuntimeRetained => AttributeStageKind::RuntimeRetained,
                };
                if (stage == AttributeStageKind::Static) != wire_app.privileged.is_some() {
                    return Err(referential("attribute publication stage disagrees with privileged payload presence"));
                }

                let attribute_type = wire_app.attribute_type.map(|ty| type_relocation.ty(ty)).transpose()?;
                let host = wire_app.host.map(|ty| type_relocation.ty(ty)).transpose()?;
                let effects = wire_app.effects.iter().map(import_effect_kind).collect::<Vec<_>>().into_boxed_slice();

                let privileged = match &wire_app.privileged {
                    Some(wire_priv) => {
                        let priv_app = import_privileged_application(
                            wire_priv,
                            &argument_id,
                            &application_id,
                            type_relocation,
                            type_store,
                            static_values,
                            source_plan_fingerprints,
                            limits,
                            allocations,
                        )?;
                        let priv_arc = allocations.arc(priv_app).map_err(allocation_error)?;
                        result.privileged.insert(argument_id.clone(), Arc::clone(&priv_arc));
                        Some(priv_arc)
                    }
                    None => None,
                };

                applications.push(AttributePublicationApplication {
                    application_id,
                    argument_id,
                    source_ordinal: wire_app.source_ordinal,
                    stage,
                    attribute_type,
                    host,
                    effects,
                    has_runtime_retained_value: wire_app.has_runtime_retained_value,
                    has_closed_runtime_dependencies: wire_app.has_closed_runtime_dependencies,
                    privileged,
                });
            }

            let mut hidden_slots = Vec::with_capacity(pub_row.hidden_slots.len());
            for wire_slot in &pub_row.hidden_slots {
                hidden_slots.push(AttributeHiddenSlotPublication {
                    application: import_application_id(&wire_slot.application, allocations)?,
                    key: allocations.boxed_str(&wire_slot.key).map_err(allocation_error)?,
                    logical_type: type_relocation.ty(wire_slot.logical_type)?,
                    reservation_ordinal: wire_slot.reservation_ordinal,
                });
            }

            let mut class_wide_targets = Vec::with_capacity(pub_row.class_wide_targets.len());
            let mut cw_set = BTreeSet::new();
            for c in &pub_row.class_wide_targets {
                let callable = import_stable_callable_with_allocation_budget(c, allocations)?;
                if !cw_set.insert(callable.clone()) {
                    return Err(referential("duplicate class-wide target callable in attribute publication"));
                }
                class_wide_targets.push(callable);
            }
            if !cw_set.is_empty() {
                result.class_wide_targets.insert(owner.clone(), cw_set);
            }

            let mut pending_providers = Vec::with_capacity(pub_row.pending_providers.len());
            let mut seen_pending = BTreeSet::new();
            for c in &pub_row.pending_providers {
                let callable = import_stable_callable_with_allocation_budget(c, allocations)?;
                if !seen_pending.insert(callable.clone()) {
                    return Err(referential("duplicate pending provider callable in attribute publication"));
                }
                // Associate matching application argument ids in source order for compiler elaboration.
                let matching_args: Vec<_> = applications
                    .iter()
                    .filter(|app| app.privileged.is_some())
                    .map(|app| app.argument_id.clone())
                    .collect();
                result.pending_providers.insert(callable.clone(), matching_args);
                pending_providers.push(callable);
            }

            let mut argument_packs = Vec::with_capacity(pub_row.argument_packs.len());
            for entry in &pub_row.argument_packs {
                let callable = import_stable_callable_with_allocation_budget(&entry.callable, allocations)?;
                let pack_ty = type_relocation.ty(entry.pack_type)?;
                result.argument_packs.insert(callable.clone(), pack_ty);
                argument_packs.push((callable, pack_ty));
            }

            let computed_digest = compute_publication_digest(
                &owner,
                &applications,
                &hidden_slots,
                &class_wide_targets,
                &pending_providers,
                &argument_packs,
                type_store,
                static_values,
            );
            if computed_digest != pub_row.product_digest {
                return Err(referential("attribute publication digest mismatch during import"));
            }

            let product = AttributePublicationProduct {
                owner: owner.clone(),
                applications: Arc::from(applications.into_boxed_slice()),
                hidden_slots: Arc::from(hidden_slots.into_boxed_slice()),
                class_wide_targets: Arc::from(class_wide_targets.into_boxed_slice()),
                pending_providers: Arc::from(pending_providers.into_boxed_slice()),
                argument_packs: Arc::from(argument_packs.into_boxed_slice()),
                product_digest: computed_digest,
            };
            let product_fp = attribute_publication_product_fingerprint(&product);
            if product_fp.fingerprint().raw() != pub_row.product_fingerprint {
                return Err(referential("attribute publication product fingerprint mismatch during import"));
            }
            result
                .input_fingerprints
                .insert(owner.clone(), crate::db::InputFingerprint::new(pub_row.input_fingerprint));
            result.publications.insert(owner, allocations.arc(product).map_err(allocation_error)?);
        }
    }

    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn import_privileged_application(
    wire: &PortablePrivilegedApplicationV1,
    argument_id: &AttributeArgumentId,
    application_id: &AttributeApplicationId,
    type_relocation: &TypeRelocation,
    type_store: &TypeStore,
    static_values: &mut StaticValueStore,
    source_plan_fingerprints: &[(crate::identity::ConformanceHeadId, crate::db::ProductFingerprint)],
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<PrivilegedAttributeApplication, ArtifactError> {
    let attribute_type = type_relocation.ty(wire.attribute_type)?;
    let host = type_relocation.ty(wire.host)?;
    let storage = wire.storage.as_ref().map(|s| import_storage_id(s, allocations)).transpose()?;
    let protocol_heads = wire.protocol_heads.iter().map(import_protocol).collect::<Vec<_>>().into_boxed_slice();

    let mut protocols = Vec::with_capacity(wire.protocols.len());
    for proto in &wire.protocols {
        let mut importer = CallableEvidenceImporter::new(
            proto.evidence_nodes.len(),
            type_relocation,
            type_store,
            source_plan_fingerprints,
            allocations,
            limits.max_recursion_depth.max(64),
        )?;
        let imported = importer.evidence(&proto.evidence_nodes, proto.evidence_root, 0)?;
        let GenericConformanceEvidence::Exact(exact) = imported else {
            return Err(referential("attribute protocol application conformance evidence must be Exact"));
        };
        protocols.push(ProtocolApplication {
            protocol: import_protocol(&proto.protocol),
            view: TargetView {
                kind: import_target_view_kind(&proto.view_kind),
                ty: type_relocation.ty(proto.view_ty)?,
            },
            evidence: exact,
        });
    }

    let configuration = wire
        .configuration
        .as_ref()
        .map(|val| import_attribute_static_value(val, type_relocation, static_values, limits, allocations, 0))
        .transpose()?;

    let mut hooks = Vec::with_capacity(wire.hooks.len());
    for hook in &wire.hooks {
        let outcome = match &hook.outcome {
            PortableHookOutcomeV1::Completed { effects } => {
                let mut out_effects = Vec::with_capacity(effects.len());
                for eff in effects {
                    out_effects.push(import_hook_effect(
                        eff,
                        type_relocation,
                        type_store,
                        static_values,
                        source_plan_fingerprints,
                        limits,
                        allocations,
                    )?);
                }
                HookOutcome::Completed(out_effects.into_boxed_slice())
            }
            PortableHookOutcomeV1::Rejected { message } => HookOutcome::Rejected(allocations.boxed_str(message).map_err(allocation_error)?),
            PortableHookOutcomeV1::Failed { message } => HookOutcome::Failed(allocations.boxed_str(message).map_err(allocation_error)?),
        };
        hooks.push(StagedHook {
            protocol: import_protocol(&hook.protocol),
            outcome,
        });
    }

    Ok(PrivilegedAttributeApplication {
        id: argument_id.clone(),
        application_id: application_id.clone(),
        range: SourceRange::default(),
        attribute_type,
        host,
        storage,
        protocol_heads,
        protocols: protocols.into_boxed_slice(),
        configuration,
        diagnostics: Arc::from([]),
        hooks: hooks.into_boxed_slice(),
    })
}

#[allow(clippy::too_many_arguments)]
fn import_hook_effect(
    wire: &PortableStagedHookEffectV1,
    type_relocation: &TypeRelocation,
    type_store: &TypeStore,
    static_values: &mut StaticValueStore,
    source_plan_fingerprints: &[(crate::identity::ConformanceHeadId, crate::db::ProductFingerprint)],
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<StagedHookEffect, ArtifactError> {
    Ok(match wire {
        PortableStagedHookEffectV1::Reserve { key, logical } => StagedHookEffect::Reserve {
            key: allocations.boxed_str(key).map_err(allocation_error)?,
            logical: type_relocation.ty(*logical)?,
        },
        PortableStagedHookEffectV1::LayoutLookup { key, logical } => StagedHookEffect::LayoutLookup {
            key: allocations.boxed_str(key).map_err(allocation_error)?,
            logical: type_relocation.ty(*logical)?,
        },
        PortableStagedHookEffectV1::Represent { representation, evidence } => StagedHookEffect::Represent {
            representation: import_attribute_static_value(representation, type_relocation, static_values, limits, allocations, 0)?,
            evidence: import_staged_call_evidence(evidence, type_relocation, type_store, source_plan_fingerprints, limits, allocations)?,
        },
        PortableStagedHookEffectV1::Transform { frame, transformer, evidence } => StagedHookEffect::Transform {
            frame: import_wrapper_frame(frame),
            transformer: import_attribute_static_value(transformer, type_relocation, static_values, limits, allocations, 0)?,
            evidence: import_staged_call_evidence(evidence, type_relocation, type_store, source_plan_fingerprints, limits, allocations)?,
        },
        PortableStagedHookEffectV1::Provide { frame, body, evidence } => StagedHookEffect::Provide {
            frame: import_wrapper_frame(frame),
            body: import_attribute_static_value(body, type_relocation, static_values, limits, allocations, 0)?,
            evidence: import_staged_call_evidence(evidence, type_relocation, type_store, source_plan_fingerprints, limits, allocations)?,
        },
        PortableStagedHookEffectV1::Intercept {
            class_wide,
            interceptor,
            evidence,
        } => StagedHookEffect::Intercept {
            class_wide: *class_wide,
            interceptor: import_attribute_static_value(interceptor, type_relocation, static_values, limits, allocations, 0)?,
            evidence: import_staged_call_evidence(evidence, type_relocation, type_store, source_plan_fingerprints, limits, allocations)?,
        },
        PortableStagedHookEffectV1::Publish { key, metadata, evidence } => StagedHookEffect::Publish {
            key: import_attribute_static_value(key, type_relocation, static_values, limits, allocations, 0)?,
            metadata: import_attribute_static_value(metadata, type_relocation, static_values, limits, allocations, 0)?,
            evidence: import_staged_call_evidence(evidence, type_relocation, type_store, source_plan_fingerprints, limits, allocations)?,
        },
    })
}

pub fn import_staged_call_evidence(
    wire: &PortableStagedCallEvidenceV1,
    type_relocation: &TypeRelocation,
    type_store: &TypeStore,
    source_plan_fingerprints: &[(crate::identity::ConformanceHeadId, crate::db::ProductFingerprint)],
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<StagedCallEvidence, ArtifactError> {
    let type_bindings = wire
        .type_bindings
        .iter()
        .map(|entry| Ok((type_relocation.parameter(entry.parameter)?, type_relocation.ty(entry.ty)?)))
        .collect::<Result<Vec<_>, ArtifactError>>()?
        .into_boxed_slice();
    let mut key_roots = Vec::with_capacity(wire.conformances.len());
    for entry in &wire.conformances {
        let key = import_generic_conformance_key_with_allocation_budget(&entry.key, type_relocation, allocations)?;
        key_roots.push((key, entry.evidence_root));
    }
    let mut importer = CallableEvidenceImporter::new(
        wire.evidence_nodes.len(),
        type_relocation,
        type_store,
        source_plan_fingerprints,
        allocations,
        limits.max_recursion_depth.max(64),
    )?;
    let mut conformances = Vec::with_capacity(key_roots.len());
    for (key, root) in key_roots {
        let evidence = importer.evidence(&wire.evidence_nodes, root, 0)?;
        conformances.push((key, evidence));
    }
    Ok(StagedCallEvidence {
        type_bindings,
        conformances: conformances.into_boxed_slice(),
    })
}

fn import_attribute_static_value(
    wire: &PortableAttributeStaticValueV1,
    type_relocation: &TypeRelocation,
    static_values: &mut StaticValueStore,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
    depth: usize,
) -> Result<StaticValueRef, ArtifactError> {
    if depth > limits.max_recursion_depth.max(64) {
        return Err(referential("attribute static value exceeds recursion limit during import"));
    }
    let store_err = |e| referential(format!("attribute static value store error: {e:?}"));
    Ok(match wire {
        PortableAttributeStaticValueV1::Unit => static_values.intern_unit(),
        PortableAttributeStaticValueV1::Bool { value } => static_values.intern_bool(*value),
        PortableAttributeStaticValueV1::Char { scalar } => {
            let c = char::from_u32(*scalar).ok_or_else(|| referential("invalid char scalar in attribute static value"))?;
            static_values.intern_char(c)
        }
        PortableAttributeStaticValueV1::Int { decimal } => {
            let i = crate::types::store::artifact::integer_in_with_allocation_budget(decimal, limits, allocations)?;
            static_values.intern_int(i.to_bigint())
        }
        PortableAttributeStaticValueV1::Float { bits } => static_values.intern_float(StaticFloat::from_bits(*bits)),
        PortableAttributeStaticValueV1::String { text } => static_values.intern_string(text),
        PortableAttributeStaticValueV1::Symbol { text } => static_values.intern_symbol(text),
        PortableAttributeStaticValueV1::SelectorPattern { encoded } => {
            let pattern = telos_common::selector::SelectorPattern::try_decode_pattern(encoded)
                .map_err(|_| referential("invalid static selector pattern in attribute"))?;
            static_values.intern_selector_pattern(pattern)
        }
        PortableAttributeStaticValueV1::Type { ty } => static_values.intern_type_reconstructed(type_relocation.ty(*ty)?),
        PortableAttributeStaticValueV1::Tuple { elements } => {
            let mut elems = Vec::with_capacity(elements.len());
            for elem in elements {
                elems.push(import_attribute_static_value(
                    elem,
                    type_relocation,
                    static_values,
                    limits,
                    allocations,
                    depth + 1,
                )?);
            }
            static_values.intern_tuple(elems).map_err(store_err)?
        }
        PortableAttributeStaticValueV1::Sequence { family, result_type, elements } => {
            let family = match family {
                SequenceFamilyV1::Array => StaticSequenceFamily::Array,
                SequenceFamilyV1::Vector => StaticSequenceFamily::Vector,
            };
            let result_type = type_relocation.ty(*result_type)?;
            let mut elems = Vec::with_capacity(elements.len());
            for elem in elements {
                elems.push(import_attribute_static_value(
                    elem,
                    type_relocation,
                    static_values,
                    limits,
                    allocations,
                    depth + 1,
                )?);
            }
            static_values.intern_sequence_reconstructed(family, result_type, elems).map_err(store_err)?
        }
        PortableAttributeStaticValueV1::Record { entries } => {
            let mut fields = Vec::with_capacity(entries.len());
            for entry in entries {
                let key = match &entry.key {
                    FieldKeyV1::Symbol { value } => FieldKey::Symbol(allocations.arc_str(value).map_err(allocation_error)?),
                    FieldKeyV1::String { value } => FieldKey::String(allocations.arc_str(value).map_err(allocation_error)?),
                    FieldKeyV1::Int { decimal } => {
                        FieldKey::int(crate::types::store::artifact::integer_in_with_allocation_budget(decimal, limits, allocations)?)
                    }
                    FieldKeyV1::Bool { value } => FieldKey::bool(*value),
                };
                let value = import_attribute_static_value(&entry.value, type_relocation, static_values, limits, allocations, depth + 1)?;
                fields.push((key, value));
            }
            static_values.intern_record(fields).map_err(store_err)?
        }
        PortableAttributeStaticValueV1::Data {
            owner,
            constructor_owner,
            result_type,
            components,
        } => {
            if owner != constructor_owner {
                return Err(referential("attribute static data constructor has a foreign owner"));
            }
            let owner = import_stable_declaration_with_allocation_budget(owner, allocations)?;
            let mut comp_vals = Vec::with_capacity(components.len());
            for comp in components {
                let val = import_attribute_static_value(&comp.value, type_relocation, static_values, limits, allocations, depth + 1)?;
                comp_vals.push((DataComponentId::new(owner.clone(), comp.index), val));
            }
            let result_type = type_relocation.ty(*result_type)?;
            static_values
                .intern_data_reconstructed(owner.clone(), DataConstructorId::new(owner), result_type, comp_vals)
                .map_err(store_err)?
        }
        PortableAttributeStaticValueV1::Variant { variant, result_type, fields } => {
            let variant = import_stable_variant_with_allocation_budget(variant, allocations)?;
            let mut field_vals = Vec::with_capacity(fields.len());
            for field in fields {
                let val = import_attribute_static_value(&field.value, type_relocation, static_values, limits, allocations, depth + 1)?;
                field_vals.push((VariantFieldId::new(variant.clone(), field.index), val));
            }
            let result_type = type_relocation.ty(*result_type)?;
            static_values
                .intern_variant_reconstructed(variant, result_type, field_vals)
                .map_err(store_err)?
        }
        PortableAttributeStaticValueV1::Pack { positionals, labeled } => {
            let mut pos = Vec::with_capacity(positionals.len());
            for item in positionals {
                pos.push(import_attribute_static_value(
                    item,
                    type_relocation,
                    static_values,
                    limits,
                    allocations,
                    depth + 1,
                )?);
            }
            let mut lab = Vec::with_capacity(labeled.len());
            for entry in labeled {
                let sym = static_values.intern_symbol_id(&entry.label);
                let val = import_attribute_static_value(&entry.value, type_relocation, static_values, limits, allocations, depth + 1)?;
                lab.push((sym, val));
            }
            static_values.intern_pack(pos, lab).map_err(store_err)?
        }
        PortableAttributeStaticValueV1::LayoutSlot { application, key, result_type } => {
            let application = import_application_id(application, allocations)?;
            let result_type = type_relocation.ty(*result_type)?;
            static_values.intern_layout_slot(application, key, result_type)
        }
    })
}

pub fn import_owner(wire: &PortableAttributeOwnerV1, allocations: &mut AllocationBudget) -> Result<AttributeOwnerId, ArtifactError> {
    Ok(match wire {
        PortableAttributeOwnerV1::Module { module } => AttributeOwnerId::Module(import_stable_module_with_allocation_budget(module, allocations)?),
        PortableAttributeOwnerV1::Declaration { declaration } => {
            AttributeOwnerId::Declaration(import_stable_declaration_with_allocation_budget(declaration, allocations)?)
        }
        PortableAttributeOwnerV1::Callable { callable } => AttributeOwnerId::Callable(import_stable_callable_with_allocation_budget(callable, allocations)?),
        PortableAttributeOwnerV1::Field { field } => AttributeOwnerId::Field(import_stable_field_identity_with_allocation_budget(
            &field.owner,
            field.side,
            &field.name,
            allocations,
        )?),
        PortableAttributeOwnerV1::StoredProperty { callable } => {
            AttributeOwnerId::StoredProperty(import_stable_callable_with_allocation_budget(callable, allocations)?)
        }
        PortableAttributeOwnerV1::DataComponent { component } => AttributeOwnerId::DataComponent(DataComponentId::new(
            import_stable_declaration_with_allocation_budget(&component.owner, allocations)?,
            component.index,
        )),
        PortableAttributeOwnerV1::Parameter { callable, index } => AttributeOwnerId::Parameter {
            callable: import_stable_callable_with_allocation_budget(callable, allocations)?,
            index: *index,
        },
    })
}

pub fn import_application_id(wire: &PortableAttributeApplicationIdV1, allocations: &mut AllocationBudget) -> Result<AttributeApplicationId, ArtifactError> {
    Ok(AttributeApplicationId {
        owner: import_owner(&wire.owner, allocations)?,
        declaration: import_stable_declaration_with_allocation_budget(&wire.declaration, allocations)?,
        name: allocations.boxed_str(&wire.name).map_err(allocation_error)?,
        occurrence: wire.occurrence,
    })
}

fn import_argument_id(wire: &PortableAttributeArgumentIdV1, allocations: &mut AllocationBudget) -> Result<AttributeArgumentId, ArtifactError> {
    Ok(AttributeArgumentId {
        owner: import_owner(&wire.owner, allocations)?,
        attribute_name: allocations.boxed_str(&wire.attribute_name).map_err(allocation_error)?,
        occurrence: wire.occurrence,
        argument: wire.argument,
        context: match wire.context {
            PortableAttributeAnalysisContextV1::ModuleInitialization => AttributeAnalysisContext::ModuleInitialization,
            PortableAttributeAnalysisContextV1::RequiresContract => AttributeAnalysisContext::RequiresContract,
            PortableAttributeAnalysisContextV1::EnsuresContract => AttributeAnalysisContext::EnsuresContract,
            PortableAttributeAnalysisContextV1::ClassInvariant => AttributeAnalysisContext::ClassInvariant,
        },
        consumer_callable: wire
            .consumer_callable
            .as_ref()
            .map(|c| import_stable_callable_with_allocation_budget(c, allocations))
            .transpose()?,
    })
}

pub fn import_storage_id(wire: &PortableAttributeStorageIdV1, allocations: &mut AllocationBudget) -> Result<AttributeStorageId, ArtifactError> {
    Ok(match wire {
        PortableAttributeStorageIdV1::Field { field } => AttributeStorageId::Field(import_stable_field_identity_with_allocation_budget(
            &field.owner,
            field.side,
            &field.name,
            allocations,
        )?),
        PortableAttributeStorageIdV1::DataComponent { component } => AttributeStorageId::DataComponent(DataComponentId::new(
            import_stable_declaration_with_allocation_budget(&component.owner, allocations)?,
            component.index,
        )),
    })
}

fn import_protocol(wire: &PortablePrivilegedProtocolV1) -> PrivilegedProtocol {
    match wire {
        PortablePrivilegedProtocolV1::Layout => PrivilegedProtocol::Layout,
        PortablePrivilegedProtocolV1::Implementation => PrivilegedProtocol::Implementation,
        PortablePrivilegedProtocolV1::Registration => PrivilegedProtocol::Registration,
        PortablePrivilegedProtocolV1::Dynamic => PrivilegedProtocol::Dynamic,
        PortablePrivilegedProtocolV1::DynamicClass => PrivilegedProtocol::DynamicClass,
    }
}

fn import_target_view_kind(wire: &PortableTargetViewKindV1) -> TargetViewKind {
    match wire {
        PortableTargetViewKindV1::Class => TargetViewKind::Class,
        PortableTargetViewKindV1::Data => TargetViewKind::Data,
        PortableTargetViewKindV1::Callable => TargetViewKind::Callable,
        PortableTargetViewKindV1::Getter => TargetViewKind::Getter,
        PortableTargetViewKindV1::NullaryMethod => TargetViewKind::NullaryMethod,
        PortableTargetViewKindV1::UnaryMethod => TargetViewKind::UnaryMethod,
        PortableTargetViewKindV1::Setter => TargetViewKind::Setter,
        PortableTargetViewKindV1::PendingCallable => TargetViewKind::PendingCallable,
        PortableTargetViewKindV1::PendingGetter => TargetViewKind::PendingGetter,
        PortableTargetViewKindV1::Storage => TargetViewKind::Storage,
        PortableTargetViewKindV1::MutableProperty => TargetViewKind::MutableProperty,
        PortableTargetViewKindV1::DataComponent => TargetViewKind::DataComponent,
        PortableTargetViewKindV1::Parameter => TargetViewKind::Parameter,
    }
}

pub fn import_wrapper_frame(wire: &PortableWrapperFrameV1) -> WrapperFrame {
    match wire {
        PortableWrapperFrameV1::Callable => WrapperFrame::Callable,
        PortableWrapperFrameV1::Getter => WrapperFrame::Getter,
        PortableWrapperFrameV1::Setter => WrapperFrame::Setter,
    }
}

pub fn import_effect_kind(wire: &PortableAttributeEffectKindV1) -> AttributeEffectKind {
    match wire {
        PortableAttributeEffectKindV1::HiddenState => AttributeEffectKind::HiddenState,
        PortableAttributeEffectKindV1::StorageRepresentation => AttributeEffectKind::StorageRepresentation,
        PortableAttributeEffectKindV1::ImplementationTransform => AttributeEffectKind::ImplementationTransform,
        PortableAttributeEffectKindV1::ImplementationProvider => AttributeEffectKind::ImplementationProvider,
        PortableAttributeEffectKindV1::Registration => AttributeEffectKind::Registration,
        PortableAttributeEffectKindV1::RuntimeMediation => AttributeEffectKind::RuntimeMediation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifact::attribute_export::export_semantic_attributes;
    use crate::artifact::projection::{ArtifactProjectionScope, ArtifactSemanticProjection};
    use crate::artifact::roots::register_semantic_world_roots_scoped;
    use crate::metadata::stable_identity::StableIdentityContext;
    use crate::static_value::StaticExportContext;
    use crate::types::store::artifact::TypeExportContext;
    use telos_compiler_artifact::attribute::{ATTRIBUTE_SECTION_SCHEMA_V1, AttributeArtifactSectionV1, AttributeSectionLimitsV1};
    use telos_modules::{ModuleComponent, ModuleId, ModulePath, ProjectUniverse};

    fn test_module(name: &str) -> ModuleId {
        ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier(name).unwrap()]))
    }

    fn analyze_with_attributes(module: &ModuleId, source_str: &str, generation: u64) -> Arc<crate::snapshot::SemanticSnapshot> {
        let mut session = crate::session::SemanticWorkspaceSession::new();
        analyze_in_session(&mut session, module, source_str, generation)
    }

    fn analyze_in_session(
        session: &mut crate::session::SemanticWorkspaceSession,
        module: &ModuleId,
        source_str: &str,
        generation: u64,
    ) -> Arc<crate::snapshot::SemanticSnapshot> {
        let attr_mod = ModuleId::universe(ModulePath::from_components(vec![ModuleComponent::from_identifier("attribute").unwrap()]));
        let attr_src: Arc<str> = Arc::from("export trait Attribute {}\n");
        let attr_prog = Arc::new(telos_ast::parse_source(&attr_src, 0).unwrap());
        let attr_unlinked = telos_modules::interface::InterfaceBuilder::build(attr_mod.clone(), telos_modules::ModuleKind::Module, &attr_prog).unwrap();

        let source: Arc<str> = Arc::from(source_str);
        let program = Arc::new(telos_ast::parse_source(&source, 0).unwrap());
        let unlinked = telos_modules::interface::InterfaceBuilder::build(module.clone(), telos_modules::ModuleKind::Module, &program).unwrap();
        let universe = Arc::new(ProjectUniverse::new());
        let mut interfaces = BTreeMap::new();
        interfaces.insert(attr_mod.clone(), attr_unlinked.clone());
        interfaces.insert(module.clone(), unlinked.clone());
        let linker = telos_modules::linker::ModuleLinker::new(universe, interfaces);
        let resolved_imports = BTreeMap::from([((module.clone(), "universe.attribute".to_owned()), attr_mod.clone())]);
        let semantic_linked = Arc::new(linker.link_semantic(module.clone(), &resolved_imports).unwrap());
        let linked = semantic_linked.to_unfinalized_program();
        let mut sources = BTreeMap::new();
        sources.insert(
            attr_mod.clone(),
            Arc::new(telos_modules::source::ParsedModuleUnit::new(
                attr_mod.clone(),
                telos_modules::ModuleKind::Module,
                None,
                attr_src,
                attr_prog,
            )),
        );
        sources.insert(
            module.clone(),
            Arc::new(telos_modules::source::ParsedModuleUnit::new(
                module.clone(),
                telos_modules::ModuleKind::Module,
                None,
                source,
                program,
            )),
        );
        let input = crate::SemanticWorkspaceInput::new(linked, sources, generation)
            .with_semantic_linked(semantic_linked)
            .with_interfaces(BTreeMap::from([(attr_mod, Arc::new(attr_unlinked)), (module.clone(), Arc::new(unlinked))]));
        session.update(input).unwrap().snapshot
    }

    #[test]
    fn semantic_attribute_publication_round_trips_and_rejects_hostile_mutations() {
        let module = test_module("attr_artifact_rt");
        let source_str = r#"
from universe.attribute import Attribute

class Tag {
  init Self() {}
}
impl Attribute for Tag {}

class UnchangedMarker {
  init Self() {}
}
impl Attribute for UnchangedMarker {}

@Tag()
class Widget {
  init Self() {}
}

@UnchangedMarker()
class OtherWidget {
  init Self() {}
}
"#;
        let snapshot = analyze_with_attributes(&module, source_str, 1);

        let widget_decl = DeclarationId::new(module.clone(), "Widget".into());
        let other_decl = DeclarationId::new(module.clone(), "OtherWidget".into());
        assert!(snapshot.attribute_publications.contains_key(&widget_decl));
        assert!(snapshot.attribute_publications.contains_key(&other_decl));

        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let scope = ArtifactProjectionScope::new([module.clone()]);
        let projection = ArtifactSemanticProjection::new(&snapshot, &scope, identity);
        let limits = ValidationLimits::default();
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        let mut statics = StaticExportContext::new(&snapshot.static_values);
        register_semantic_world_roots_scoped(projection, &mut types, &mut statics).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        let type_graph = types.project_graph(&snapshot.store, &limits).unwrap();

        let semantic_modules = export_semantic_attributes(&snapshot, &scope, &types, &limits).unwrap();
        assert_eq!(semantic_modules.len(), 1);
        let wire_section = AttributeArtifactSectionV1 {
            error_recipes: Vec::new(),
            semantic_modules,
            executable: None,
        };
        let encoded = wire_section.encode().unwrap();
        let mut decode_budget = AllocationBudget::new(16 * 1024 * 1024);
        let decoded =
            AttributeArtifactSectionV1::decode_with_allocation_budget(&encoded, &limits, &AttributeSectionLimitsV1::default(), &mut decode_budget).unwrap();
        assert_eq!(decoded, wire_section);

        let mut import_budget = AllocationBudget::new(16 * 1024 * 1024);
        let (reconstructed_store, type_relocation) = TypeStore::import_type_graph_with_allocation_budget(&type_graph, &limits, &mut import_budget).unwrap();
        let mut decl_table = crate::declarations::DeclarationTypeTable::new();
        for decl in [widget_decl.clone(), other_decl.clone()] {
            decl_table.insert(snapshot.declarations.get(&decl).unwrap().clone());
        }
        let mut imported_static_values = StaticValueStore::new();
        let imported = import_semantic_attributes(
            &decoded.semantic_modules,
            None,
            &decl_table,
            &type_relocation,
            &reconstructed_store,
            &mut imported_static_values,
            &[],
            &limits,
            &mut import_budget,
        )
        .unwrap();

        assert_eq!(imported.publications.len(), snapshot.attribute_publications.len());
        let cold_widget = snapshot.attribute_publications.get(&widget_decl).unwrap();
        let imp_widget = imported.publications.get(&widget_decl).unwrap();
        assert_eq!(imp_widget.product_digest, cold_widget.product_digest);
        assert_eq!(imp_widget.applications.len(), cold_widget.applications.len());
        assert_eq!(imp_widget.applications[0].stage, AttributeStageKind::RuntimeRetained);
        assert!(imp_widget.applications[0].attribute_type.is_some());

        // Hostile case 1: tampered product_digest must fail closed without replaying hooks.
        let mut tampered_digest = decoded.clone();
        tampered_digest.semantic_modules[0].publications[0].product_digest ^= 1;
        assert!(
            import_semantic_attributes(
                &tampered_digest.semantic_modules,
                None,
                &decl_table,
                &type_relocation,
                &reconstructed_store,
                &mut StaticValueStore::new(),
                &[],
                &limits,
                &mut AllocationBudget::new(16 * 1024 * 1024),
            )
            .is_err()
        );

        // Hostile case 2: duplicate declaration owner fails closed.
        let mut dup_owner = decoded.clone();
        let first_pub = dup_owner.semantic_modules[0].publications[0].clone();
        dup_owner.semantic_modules[0].publications.push(first_pub);
        assert!(
            import_semantic_attributes(
                &dup_owner.semantic_modules,
                None,
                &decl_table,
                &type_relocation,
                &reconstructed_store,
                &mut StaticValueStore::new(),
                &[],
                &limits,
                &mut AllocationBudget::new(16 * 1024 * 1024),
            )
            .is_err()
        );

        // Hostile case 3: unknown declaration owner fails closed.
        let mut unknown_decl = decoded.clone();
        unknown_decl.semantic_modules[0].publications[0].owner.path = Box::new(["Phantom".into()]);
        assert!(
            import_semantic_attributes(
                &unknown_decl.semantic_modules,
                None,
                &decl_table,
                &type_relocation,
                &reconstructed_store,
                &mut StaticValueStore::new(),
                &[],
                &limits,
                &mut AllocationBudget::new(16 * 1024 * 1024),
            )
            .is_err()
        );

        // Hostile case 4: schema mismatch fails closed.
        let mut bad_schema = encoded.clone();
        bad_schema[0] = (ATTRIBUTE_SECTION_SCHEMA_V1 + 99) as u8;
        assert!(
            AttributeArtifactSectionV1::decode_with_allocation_budget(
                &bad_schema,
                &limits,
                &AttributeSectionLimitsV1::default(),
                &mut AllocationBudget::new(16 * 1024 * 1024),
            )
            .is_err()
        );
    }

    #[test]
    fn attribute_publication_incremental_fingerprints_isolate_changed_declarations() {
        let module = test_module("attr_incr_fp");
        let base_source = r#"
from universe.attribute import Attribute

class Tag {
  init Self() {}
}
impl Attribute for Tag {}

@Tag()
class First {
  init Self() {}
}

@Tag()
class Second {
  init Self() {}
}
"#;
        let changed_source = r#"
from universe.attribute import Attribute

class Tag {
  init Self() {}
}
impl Attribute for Tag {}

@Tag()
@Tag()
class First {
  init Self() {}
}

@Tag()
class Second {
  init Self() {}
}
"#;
        let mut session = crate::session::SemanticWorkspaceSession::new();
        let snap1 = analyze_in_session(&mut session, &module, base_source, 1);
        let snap2 = analyze_in_session(&mut session, &module, changed_source, 2);

        let first = DeclarationId::new(module.clone(), "First".into());
        let second = DeclarationId::new(module, "Second".into());
        assert_eq!(snap1.attribute_publications.get(&first).unwrap().applications.len(), 1);
        assert_eq!(snap2.attribute_publications.get(&first).unwrap().applications.len(), 2);
        assert_eq!(
            snap1.attribute_publications.get(&second).unwrap().product_digest,
            snap2.attribute_publications.get(&second).unwrap().product_digest,
            "unchanged attributed declaration keeps identical publication digest"
        );
        assert!(
            Arc::ptr_eq(
                snap1.attribute_publications.get(&second).unwrap(),
                snap2.attribute_publications.get(&second).unwrap(),
            ),
            "unchanged declaration AttributePublication must hit incremental query cache cleanly"
        );
        let second_key = crate::db::QueryKey::AttributePublication(second.clone());
        assert!(
            !session.db().revision_recomputed_keys().any(|key| key == &second_key),
            "relocated unchanged publication must not invoke its provider"
        );
        let second_input = |snapshot: &crate::snapshot::SemanticSnapshot| {
            crate::db::fingerprint::attribute_publication_input_fingerprint(
                &second,
                &snapshot.attribute_analyses,
                &snapshot.privileged_attributes,
                &snapshot.attribute_argument_packs,
                &snapshot.class_wide_attribute_targets,
                &snapshot.pending_attribute_providers,
                &snapshot.store,
                &snapshot.static_values,
            )
        };
        assert_eq!(
            second_input(&snap1),
            second_input(&snap2),
            "source relocation is not a semantic publication input"
        );
        let fp1_first = crate::db::fingerprint::attribute_publication_input_fingerprint(
            &first,
            &snap1.attribute_analyses,
            &snap1.privileged_attributes,
            &snap1.attribute_argument_packs,
            &snap1.class_wide_attribute_targets,
            &snap1.pending_attribute_providers,
            &snap1.store,
            &snap1.static_values,
        );
        let fp2_first = crate::db::fingerprint::attribute_publication_input_fingerprint(
            &first,
            &snap2.attribute_analyses,
            &snap2.privileged_attributes,
            &snap2.attribute_argument_packs,
            &snap2.class_wide_attribute_targets,
            &snap2.pending_attribute_providers,
            &snap2.store,
            &snap2.static_values,
        );
        assert_ne!(fp1_first, fp2_first, "changed attributed declaration invalidates its input fingerprint");
    }

    #[test]
    fn attribute_publication_records_only_export_eligible_dependencies_and_reuses_unrelated_edits() {
        let mut session = crate::session::SemanticWorkspaceSession::new();
        let module = test_module("attr_freeze");
        let source_v1 = r#"
from universe.attribute import Attribute

export data Tag(val: Int)
impl Attribute for Tag {}

@Tag(42)
export class Decorated {
  init Self() {}
  greet() -> Int { 1 }
}

export class Unrelated {
  init Self() {}
  compute() -> Int { 10 }
}
"#;
        let _snap1 = analyze_in_session(&mut session, &module, source_v1, 1);
        let decorated = DeclarationId::new(module.clone(), "Decorated".into());
        let key = crate::db::QueryKey::AttributePublication(decorated.clone());
        let pub1 = session
            .db()
            .product(&key)
            .and_then(|p| p.as_attribute_publication())
            .expect("Decorated AttributePublication must be ready")
            .clone();
        let deps = session
            .db()
            .index()
            .dependencies_of(&key)
            .expect("AttributePublication must record structural dependencies");
        assert!(
            deps.iter()
                .any(|edge| matches!(edge.dependency, crate::db::QueryKey::DeclarationShell(ref d) if d == &decorated)),
            "AttributePublication must record its own DeclarationShell dependency"
        );
        assert!(
            deps.iter()
                .all(|edge| crate::artifact::query_policy::query_dependency_is_admissible(edge.dependency.kind())),
            "every recorded dependency of AttributePublication must have admissible dependency evidence: {deps:?}"
        );

        // Editing an unrelated class body must hit the ready cache for Decorated's AttributePublication.
        let source_v2 = r#"
from universe.attribute import Attribute

export data Tag(val: Int)
impl Attribute for Tag {}

@Tag(42)
export class Decorated {
  init Self() {}
  greet() -> Int { 1 }
}

export class Unrelated {
  init Self() {}
  compute() -> Int { 99 }
}
"#;
        let _snap2 = analyze_in_session(&mut session, &module, source_v2, 2);
        let pub2 = session
            .db()
            .product(&key)
            .and_then(|p| p.as_attribute_publication())
            .expect("Decorated AttributePublication remains ready on unrelated edit")
            .clone();
        assert!(Arc::ptr_eq(&pub1, &pub2), "unrelated body edit must reuse cached AttributePublication product");
        assert!(
            !session.db().revision_recomputed_keys().any(|recomputed| recomputed == &key),
            "unrelated body edit must not invoke the publication provider"
        );

        // Editing attributes on Decorated must invalidate Decorated's AttributePublication.
        let source_v3 = r#"
from universe.attribute import Attribute

export data Tag(val: Int)
impl Attribute for Tag {}

@Tag(42)
@Tag(77)
export class Decorated {
  init Self() {}
  greet() -> Int { 1 }
}

export class Unrelated {
  init Self() {}
  compute() -> Int { 99 }
}
"#;
        let _snap3 = analyze_in_session(&mut session, &module, source_v3, 3);
        let pub3 = session
            .db()
            .product(&key)
            .and_then(|p| p.as_attribute_publication())
            .expect("Decorated AttributePublication must recompute after attribute edit")
            .clone();
        assert!(
            !Arc::ptr_eq(&pub2, &pub3),
            "attribute argument edit must invalidate and recompute AttributePublication"
        );
        assert_eq!(pub3.applications.len(), 2);
        assert!(
            session.db().revision_recomputed_keys().any(|recomputed| recomputed == &key),
            "changed attribute input must execute the publication provider"
        );
    }
}
