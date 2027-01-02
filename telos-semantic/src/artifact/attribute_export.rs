//! Canonical semantic attribute export to `PortableModuleAttributeSemanticV1`.
//!
//! Exports normalized declaration-scoped `AttributePublicationProduct`s
//! without source-range dependence on executable bodies and without ever
//! lowering hooks at export time.

use super::export::{CallableConformanceEvidenceExport, export_generic_conformance_key, referential};
use super::projection::ArtifactProjectionScope;
use crate::attribute_analysis::{AttributeAnalysisContext, AttributeApplicationId, AttributeArgumentId, AttributeOwnerId, AttributeStorageId};
use crate::attribute_context::{HookOutcome, StagedCallEvidence, StagedHookEffect, WrapperFrame};
use crate::attribute_publication::{AttributeEffectKind, AttributeStageKind};
use crate::attribute_staging::{PrivilegedProtocol, TargetViewKind};
use crate::db::fingerprint::{attribute_publication_input_fingerprint, attribute_publication_product_fingerprint};
use crate::field_key::FieldKey;
use crate::metadata::stable_identity::{
    to_stable_callable_with_context, to_stable_data_component_with_context, to_stable_declaration_with_context, to_stable_field_with_context,
    to_stable_module_with_context, to_stable_variant_with_context,
};
use crate::snapshot::SemanticSnapshot;
use crate::static_value::{StaticSequenceFamily, StaticValueData, StaticValueRef, StaticValueStore};
use crate::types::store::artifact::TypeExportContext;
use std::collections::BTreeMap;
use telos_compiler_artifact::attribute::{
    PortableAttributeAnalysisContextV1, PortableAttributeApplicationIdV1, PortableAttributeArgumentIdV1, PortableAttributeArgumentSummaryV1,
    PortableAttributeEffectKindV1, PortableAttributeOwnerV1, PortableAttributePublicationAppV1, PortableAttributeStageKindV1,
    PortableAttributeStaticDataComponentV1, PortableAttributeStaticLabeledEntryV1, PortableAttributeStaticRecordEntryV1, PortableAttributeStaticValueV1,
    PortableAttributeStaticVariantFieldV1, PortableAttributeStorageIdV1, PortableCallableArgumentPackV1, PortableDeclarationAttributePublicationV1,
    PortableHookOutcomeV1, PortableModuleAttributeSemanticV1, PortablePrivilegedApplicationV1, PortablePrivilegedProtocolV1, PortableProtocolApplicationV1,
    PortableSemanticConformanceEntryV1, PortableSemanticHiddenSlotV1, PortableSemanticTypeBindingV1, PortableStagedCallEvidenceV1, PortableStagedHookEffectV1,
    PortableStagedHookV1, PortableTargetViewKindV1, PortableWrapperFrameV1,
};
use telos_compiler_artifact::semantic::static_value::{FieldKeyV1, SequenceFamilyV1};
use telos_compiler_artifact::{ArtifactError, ValidationLimits};

/// Exports all owned `AttributePublicationProduct`s grouped canonically by module.
pub fn export_semantic_attributes(
    snapshot: &SemanticSnapshot,
    scope: &ArtifactProjectionScope,
    types: &TypeExportContext<'_>,
    limits: &ValidationLimits,
) -> Result<Vec<PortableModuleAttributeSemanticV1>, ArtifactError> {
    let identity = types.identity_context();
    let mut modules_map: BTreeMap<crate::identity::ModuleId, (Vec<PortableDeclarationAttributePublicationV1>, Vec<PortableAttributeArgumentSummaryV1>)> =
        BTreeMap::new();
    let mut covered_arguments = std::collections::BTreeSet::new();

    for (owner, product) in snapshot.attribute_publications.iter() {
        if !scope.owns_module(&owner.module) {
            continue;
        }
        let stable_owner = to_stable_declaration_with_context(owner, identity);

        let mut applications = Vec::with_capacity(product.applications.len());
        for (expected_ordinal, app) in product.applications.iter().enumerate() {
            covered_arguments.insert(app.argument_id.clone());
            if app.source_ordinal as usize != expected_ordinal {
                return Err(referential("attribute publication source_ordinal must be dense and sequential"));
            }
            let privileged = match &app.privileged {
                Some(priv_app) => Some(export_privileged_application(priv_app, snapshot, types, limits)?),
                None => None,
            };
            applications.push(PortableAttributePublicationAppV1 {
                application_id: export_application_id(&app.application_id, identity),
                argument_id: export_argument_id(&app.argument_id, identity),
                source_ordinal: app.source_ordinal,
                stage: match app.stage {
                    AttributeStageKind::Static => PortableAttributeStageKindV1::Static,
                    AttributeStageKind::RuntimeRetained => PortableAttributeStageKindV1::RuntimeRetained,
                },
                attribute_type: app.attribute_type.map(|ty| types.ty(ty)).transpose()?,
                host: app.host.map(|ty| types.ty(ty)).transpose()?,
                effects: app.effects.iter().copied().map(export_effect_kind).collect(),
                has_runtime_retained_value: app.has_runtime_retained_value,
                has_closed_runtime_dependencies: app.has_closed_runtime_dependencies,
                privileged,
            });
        }

        let mut hidden_slots = Vec::with_capacity(product.hidden_slots.len());
        for slot in product.hidden_slots.iter() {
            hidden_slots.push(PortableSemanticHiddenSlotV1 {
                application: export_application_id(&slot.application, identity),
                key: slot.key.to_string(),
                logical_type: types.ty(slot.logical_type)?,
                reservation_ordinal: slot.reservation_ordinal,
            });
        }

        let class_wide_targets = product
            .class_wide_targets
            .iter()
            .map(|c| to_stable_callable_with_context(c, identity))
            .collect();
        let pending_providers = product.pending_providers.iter().map(|c| to_stable_callable_with_context(c, identity)).collect();
        let argument_packs = product
            .argument_packs
            .iter()
            .map(|(callable, ty)| {
                Ok(PortableCallableArgumentPackV1 {
                    callable: to_stable_callable_with_context(callable, identity),
                    pack_type: types.ty(*ty)?,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;

        let input_fp = attribute_publication_input_fingerprint(
            owner,
            &snapshot.attribute_analyses,
            &snapshot.privileged_attributes,
            &snapshot.attribute_argument_packs,
            &snapshot.class_wide_attribute_targets,
            &snapshot.pending_attribute_providers,
            &snapshot.store,
            &snapshot.static_values,
        );
        let product_fp = attribute_publication_product_fingerprint(product);

        let entry = PortableDeclarationAttributePublicationV1 {
            owner: stable_owner,
            applications,
            hidden_slots,
            class_wide_targets,
            pending_providers,
            argument_packs,
            input_fingerprint: input_fp.fingerprint().raw(),
            product_fingerprint: product_fp.fingerprint().raw(),
            product_digest: product.product_digest,
        };
        modules_map
            .entry(owner.module.clone())
            .or_insert_with(|| (Vec::new(), Vec::new()))
            .0
            .push(entry);
    }

    for (id, analysis) in snapshot.attribute_analyses.iter() {
        if !scope.owns_module(id.module()) || covered_arguments.contains(id) {
            continue;
        }
        let result_type = analysis
            .analysis
            .exits
            .normal_returns
            .last()
            .and_then(|res| res.publication_knowledge().ty())
            .map(|ty| types.ty(ty))
            .transpose()?;
        let has_error = analysis
            .analysis
            .diagnostics
            .iter()
            .any(|d| d.severity == crate::diagnostic::DiagnosticSeverity::Error);
        let has_closed = crate::attribute_publication::attribute_argument_has_closed_runtime_dependencies(analysis);
        modules_map
            .entry(id.module().clone())
            .or_insert_with(|| (Vec::new(), Vec::new()))
            .1
            .push(PortableAttributeArgumentSummaryV1 {
                id: export_argument_id(id, identity),
                result_type,
                has_error,
                has_closed_runtime_dependencies: has_closed,
            });
    }

    let mut out = Vec::with_capacity(modules_map.len());
    for (module, (mut publications, extra_argument_analyses)) in modules_map {
        publications.sort_by(|a, b| a.owner.cmp(&b.owner));
        out.push(PortableModuleAttributeSemanticV1 {
            module: to_stable_module_with_context(&module, identity),
            publications,
            extra_argument_analyses,
        });
    }
    out.sort_by(|a, b| a.module.cmp(&b.module));
    Ok(out)
}

fn export_privileged_application(
    priv_app: &crate::attribute_staging::PrivilegedAttributeApplication,
    snapshot: &SemanticSnapshot,
    types: &TypeExportContext<'_>,
    limits: &ValidationLimits,
) -> Result<PortablePrivilegedApplicationV1, ArtifactError> {
    let identity = types.identity_context();
    let mut protocols = Vec::with_capacity(priv_app.protocols.len());
    for proto in priv_app.protocols.iter() {
        let mut exporter = CallableConformanceEvidenceExport::new_for_standalone(types, &snapshot.store, limits);
        let evidence = crate::generic_evidence::GenericConformanceEvidence::Exact(std::sync::Arc::clone(&proto.evidence));
        let root = exporter.evidence(&evidence, 0)?;
        protocols.push(PortableProtocolApplicationV1 {
            protocol: export_protocol(proto.protocol),
            view_kind: export_target_view_kind(proto.view.kind),
            view_ty: types.ty(proto.view.ty)?,
            evidence_nodes: exporter.into_nodes(),
            evidence_root: root,
        });
    }
    let configuration = priv_app
        .configuration
        .map(|val| export_attribute_static_value(val, &snapshot.static_values, types, limits, 0))
        .transpose()?;

    let mut hooks = Vec::with_capacity(priv_app.hooks.len());
    for hook in priv_app.hooks.iter() {
        let outcome = match &hook.outcome {
            HookOutcome::Completed(effects) => {
                let mut out_effects = Vec::with_capacity(effects.len());
                for eff in effects.iter() {
                    out_effects.push(export_hook_effect(eff, snapshot, types, limits)?);
                }
                PortableHookOutcomeV1::Completed { effects: out_effects }
            }
            HookOutcome::Rejected(msg) => PortableHookOutcomeV1::Rejected { message: msg.to_string() },
            HookOutcome::Failed(msg) => PortableHookOutcomeV1::Failed { message: msg.to_string() },
        };
        hooks.push(PortableStagedHookV1 {
            protocol: export_protocol(hook.protocol),
            outcome,
        });
    }

    Ok(PortablePrivilegedApplicationV1 {
        attribute_type: types.ty(priv_app.attribute_type)?,
        host: types.ty(priv_app.host)?,
        storage: priv_app.storage.as_ref().map(|s| export_storage_id(s, identity)),
        protocol_heads: priv_app.protocol_heads.iter().copied().map(export_protocol).collect(),
        protocols,
        configuration,
        hooks,
    })
}

fn export_hook_effect(
    effect: &StagedHookEffect,
    snapshot: &SemanticSnapshot,
    types: &TypeExportContext<'_>,
    limits: &ValidationLimits,
) -> Result<PortableStagedHookEffectV1, ArtifactError> {
    let statics = &snapshot.static_values;
    Ok(match effect {
        StagedHookEffect::Reserve { key, logical } => PortableStagedHookEffectV1::Reserve {
            key: key.to_string(),
            logical: types.ty(*logical)?,
        },
        StagedHookEffect::LayoutLookup { key, logical } => PortableStagedHookEffectV1::LayoutLookup {
            key: key.to_string(),
            logical: types.ty(*logical)?,
        },
        StagedHookEffect::Represent { representation, evidence } => PortableStagedHookEffectV1::Represent {
            representation: export_attribute_static_value(*representation, statics, types, limits, 0)?,
            evidence: export_staged_call_evidence(evidence, snapshot, types, limits)?,
        },
        StagedHookEffect::Transform { frame, transformer, evidence } => PortableStagedHookEffectV1::Transform {
            frame: export_wrapper_frame(*frame),
            transformer: export_attribute_static_value(*transformer, statics, types, limits, 0)?,
            evidence: export_staged_call_evidence(evidence, snapshot, types, limits)?,
        },
        StagedHookEffect::Provide { frame, body, evidence } => PortableStagedHookEffectV1::Provide {
            frame: export_wrapper_frame(*frame),
            body: export_attribute_static_value(*body, statics, types, limits, 0)?,
            evidence: export_staged_call_evidence(evidence, snapshot, types, limits)?,
        },
        StagedHookEffect::Intercept {
            class_wide,
            interceptor,
            evidence,
        } => PortableStagedHookEffectV1::Intercept {
            class_wide: *class_wide,
            interceptor: export_attribute_static_value(*interceptor, statics, types, limits, 0)?,
            evidence: export_staged_call_evidence(evidence, snapshot, types, limits)?,
        },
        StagedHookEffect::Publish { key, metadata, evidence } => PortableStagedHookEffectV1::Publish {
            key: export_attribute_static_value(*key, statics, types, limits, 0)?,
            metadata: export_attribute_static_value(*metadata, statics, types, limits, 0)?,
            evidence: export_staged_call_evidence(evidence, snapshot, types, limits)?,
        },
    })
}

pub fn export_staged_call_evidence(
    evidence: &StagedCallEvidence,
    snapshot: &SemanticSnapshot,
    types: &TypeExportContext<'_>,
    limits: &ValidationLimits,
) -> Result<PortableStagedCallEvidenceV1, ArtifactError> {
    let type_bindings = evidence
        .type_bindings
        .iter()
        .map(|&(parameter, ty)| {
            Ok(PortableSemanticTypeBindingV1 {
                parameter: types.parameter(parameter)?,
                ty: types.ty(ty)?,
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let mut exporter = CallableConformanceEvidenceExport::new_for_standalone(types, &snapshot.store, limits);
    let mut conformances = Vec::with_capacity(evidence.conformances.len());
    for (key, ev) in evidence.conformances.iter() {
        let portable_key = export_generic_conformance_key(key, types)?;
        let root = exporter.evidence(ev, 0)?;
        conformances.push(PortableSemanticConformanceEntryV1 {
            key: portable_key,
            evidence_root: root,
        });
    }
    Ok(PortableStagedCallEvidenceV1 {
        type_bindings,
        evidence_nodes: exporter.into_nodes(),
        conformances,
    })
}

fn export_attribute_static_value(
    value: StaticValueRef,
    store: &StaticValueStore,
    types: &TypeExportContext<'_>,
    limits: &ValidationLimits,
    depth: usize,
) -> Result<PortableAttributeStaticValueV1, ArtifactError> {
    if depth > limits.max_recursion_depth.max(64) {
        return Err(referential("attribute static value exceeds recursion limit during export"));
    }
    let data = store
        .get_value(value.value_id())
        .ok_or_else(|| referential("unknown static value ref in attribute publication"))?;
    Ok(match data {
        StaticValueData::Unit => PortableAttributeStaticValueV1::Unit,
        StaticValueData::Bool(b) => PortableAttributeStaticValueV1::Bool { value: *b },
        StaticValueData::Char(c) => PortableAttributeStaticValueV1::Char { scalar: u32::from(*c) },
        StaticValueData::Int(i) => PortableAttributeStaticValueV1::Int { decimal: i.to_string() },
        StaticValueData::Float(f) => PortableAttributeStaticValueV1::Float { bits: f.bits() },
        StaticValueData::Range(_) => return Err(referential("native Range is not admitted in attribute static values")),
        StaticValueData::String(id) => PortableAttributeStaticValueV1::String {
            text: store.get_string(*id).ok_or_else(|| referential("missing static string spelling"))?.to_owned(),
        },
        StaticValueData::Symbol(id) => PortableAttributeStaticValueV1::Symbol {
            text: store.get_symbol(*id).ok_or_else(|| referential("missing static symbol spelling"))?.to_owned(),
        },
        StaticValueData::SelectorPattern(pattern) => PortableAttributeStaticValueV1::SelectorPattern { encoded: pattern.encode() },
        StaticValueData::Type(ty) => PortableAttributeStaticValueV1::Type { ty: types.ty(*ty)? },
        StaticValueData::TestCarrier(_) => {
            return Err(referential("runtime-test carrier cannot be exported in an attribute static value"));
        }
        StaticValueData::Tuple(id) => {
            let elems = store.get_tuple(*id).map_err(|_| referential("missing static tuple"))?;
            let mut out = Vec::with_capacity(elems.len());
            for elem in elems {
                out.push(export_attribute_static_value(elem, store, types, limits, depth + 1)?);
            }
            PortableAttributeStaticValueV1::Tuple { elements: out }
        }
        StaticValueData::Sequence(id) => {
            let seq = store.get_sequence(*id).map_err(|_| referential("missing static sequence"))?;
            let family = match seq.family() {
                StaticSequenceFamily::Array => SequenceFamilyV1::Array,
                StaticSequenceFamily::Vector => SequenceFamilyV1::Vector,
            };
            let mut elements = Vec::with_capacity(seq.elements().len());
            for &elem in seq.elements() {
                elements.push(export_attribute_static_value(elem, store, types, limits, depth + 1)?);
            }
            PortableAttributeStaticValueV1::Sequence {
                family,
                result_type: types.ty(seq.result_type())?,
                elements,
            }
        }
        StaticValueData::Record(id) => {
            let fields = store.get_record(*id).map_err(|_| referential("missing static record"))?;
            let mut entries = Vec::with_capacity(fields.len());
            for field in fields {
                entries.push(PortableAttributeStaticRecordEntryV1 {
                    key: match &field.key {
                        FieldKey::Symbol(s) => FieldKeyV1::Symbol { value: s.to_string() },
                        FieldKey::String(s) => FieldKeyV1::String { value: s.to_string() },
                        FieldKey::Int(i) => FieldKeyV1::Int { decimal: i.to_string() },
                        FieldKey::Bool(b) => FieldKeyV1::Bool { value: *b },
                    },
                    value: export_attribute_static_value(field.value, store, types, limits, depth + 1)?,
                });
            }
            PortableAttributeStaticValueV1::Record { entries }
        }
        StaticValueData::Data(id) => {
            let d = store.get_data(*id).map_err(|_| referential("missing static data value"))?;
            let identity = types.identity_context();
            let mut components = Vec::with_capacity(d.components.len());
            for (comp, val) in d.components.iter() {
                components.push(PortableAttributeStaticDataComponentV1 {
                    index: comp.index,
                    value: export_attribute_static_value(*val, store, types, limits, depth + 1)?,
                });
            }
            PortableAttributeStaticValueV1::Data {
                owner: to_stable_declaration_with_context(&d.owner, identity),
                constructor_owner: to_stable_declaration_with_context(&d.constructor.owner, identity),
                result_type: types.ty(d.result_type)?,
                components,
            }
        }
        StaticValueData::Variant(id) => {
            let v = store.get_variant(*id).map_err(|_| referential("missing static variant value"))?;
            let identity = types.identity_context();
            let mut fields = Vec::with_capacity(v.fields.len());
            for (field, val) in v.fields.iter() {
                fields.push(PortableAttributeStaticVariantFieldV1 {
                    index: field.index,
                    value: export_attribute_static_value(*val, store, types, limits, depth + 1)?,
                });
            }
            PortableAttributeStaticValueV1::Variant {
                variant: to_stable_variant_with_context(&v.variant, identity),
                result_type: types.ty(v.result_type)?,
                fields,
            }
        }
        StaticValueData::Pack(id) => {
            let pos = store.pack_positionals(*id).map_err(|_| referential("missing static pack positionals"))?;
            let lab = store.pack_labeled(*id).map_err(|_| referential("missing static pack labeled"))?;
            let mut positionals = Vec::with_capacity(pos.len());
            for &item in pos {
                positionals.push(export_attribute_static_value(item, store, types, limits, depth + 1)?);
            }
            let mut labeled = Vec::with_capacity(lab.len());
            for (sym, val) in lab {
                let label = store.get_symbol(sym).ok_or_else(|| referential("missing pack label symbol"))?.to_owned();
                labeled.push(PortableAttributeStaticLabeledEntryV1 {
                    label,
                    value: export_attribute_static_value(val, store, types, limits, depth + 1)?,
                });
            }
            PortableAttributeStaticValueV1::Pack { positionals, labeled }
        }
        StaticValueData::BoundFamily(_) => return Err(referential("bound Family attribute values require graph materialization")),
        StaticValueData::LayoutSlot(id) => {
            let slot = store.get_layout_slot(*id).map_err(|_| referential("missing layout slot value"))?;
            PortableAttributeStaticValueV1::LayoutSlot {
                application: export_application_id(&slot.application, types.identity_context()),
                key: slot.key.to_string(),
                result_type: types.ty(slot.result_type)?,
            }
        }
    })
}

pub fn export_owner(owner: &AttributeOwnerId, identity: &crate::metadata::stable_identity::StableIdentityContext<'_>) -> PortableAttributeOwnerV1 {
    match owner {
        AttributeOwnerId::Module(module) => PortableAttributeOwnerV1::Module {
            module: to_stable_module_with_context(module, identity),
        },
        AttributeOwnerId::Declaration(declaration) => PortableAttributeOwnerV1::Declaration {
            declaration: to_stable_declaration_with_context(declaration, identity),
        },
        AttributeOwnerId::Callable(callable) => PortableAttributeOwnerV1::Callable {
            callable: to_stable_callable_with_context(callable, identity),
        },
        AttributeOwnerId::Field(field) => PortableAttributeOwnerV1::Field {
            field: to_stable_field_with_context(field, identity),
        },
        AttributeOwnerId::StoredProperty(callable) => PortableAttributeOwnerV1::StoredProperty {
            callable: to_stable_callable_with_context(callable, identity),
        },
        AttributeOwnerId::DataComponent(component) => PortableAttributeOwnerV1::DataComponent {
            component: to_stable_data_component_with_context(component, identity),
        },
        AttributeOwnerId::Parameter { callable, index } => PortableAttributeOwnerV1::Parameter {
            callable: to_stable_callable_with_context(callable, identity),
            index: *index,
        },
    }
}

pub fn export_application_id(
    id: &AttributeApplicationId,
    identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
) -> PortableAttributeApplicationIdV1 {
    PortableAttributeApplicationIdV1 {
        owner: export_owner(&id.owner, identity),
        declaration: to_stable_declaration_with_context(&id.declaration, identity),
        name: id.name.to_string(),
        occurrence: id.occurrence,
    }
}

fn export_argument_id(id: &AttributeArgumentId, identity: &crate::metadata::stable_identity::StableIdentityContext<'_>) -> PortableAttributeArgumentIdV1 {
    PortableAttributeArgumentIdV1 {
        owner: export_owner(&id.owner, identity),
        attribute_name: id.attribute_name.to_string(),
        occurrence: id.occurrence,
        argument: id.argument,
        context: match id.context {
            AttributeAnalysisContext::ModuleInitialization => PortableAttributeAnalysisContextV1::ModuleInitialization,
            AttributeAnalysisContext::RequiresContract => PortableAttributeAnalysisContextV1::RequiresContract,
            AttributeAnalysisContext::EnsuresContract => PortableAttributeAnalysisContextV1::EnsuresContract,
            AttributeAnalysisContext::ClassInvariant => PortableAttributeAnalysisContextV1::ClassInvariant,
        },
        consumer_callable: id.consumer_callable.as_ref().map(|c| to_stable_callable_with_context(c, identity)),
    }
}

pub fn export_storage_id(id: &AttributeStorageId, identity: &crate::metadata::stable_identity::StableIdentityContext<'_>) -> PortableAttributeStorageIdV1 {
    match id {
        AttributeStorageId::Field(field) => PortableAttributeStorageIdV1::Field {
            field: to_stable_field_with_context(field, identity),
        },
        AttributeStorageId::DataComponent(component) => PortableAttributeStorageIdV1::DataComponent {
            component: to_stable_data_component_with_context(component, identity),
        },
    }
}

fn export_protocol(protocol: PrivilegedProtocol) -> PortablePrivilegedProtocolV1 {
    match protocol {
        PrivilegedProtocol::Layout => PortablePrivilegedProtocolV1::Layout,
        PrivilegedProtocol::Implementation => PortablePrivilegedProtocolV1::Implementation,
        PrivilegedProtocol::Registration => PortablePrivilegedProtocolV1::Registration,
        PrivilegedProtocol::Dynamic => PortablePrivilegedProtocolV1::Dynamic,
        PrivilegedProtocol::DynamicClass => PortablePrivilegedProtocolV1::DynamicClass,
    }
}

fn export_target_view_kind(kind: TargetViewKind) -> PortableTargetViewKindV1 {
    match kind {
        TargetViewKind::Class => PortableTargetViewKindV1::Class,
        TargetViewKind::Data => PortableTargetViewKindV1::Data,
        TargetViewKind::Callable => PortableTargetViewKindV1::Callable,
        TargetViewKind::Getter => PortableTargetViewKindV1::Getter,
        TargetViewKind::NullaryMethod => PortableTargetViewKindV1::NullaryMethod,
        TargetViewKind::UnaryMethod => PortableTargetViewKindV1::UnaryMethod,
        TargetViewKind::Setter => PortableTargetViewKindV1::Setter,
        TargetViewKind::PendingCallable => PortableTargetViewKindV1::PendingCallable,
        TargetViewKind::PendingGetter => PortableTargetViewKindV1::PendingGetter,
        TargetViewKind::Storage => PortableTargetViewKindV1::Storage,
        TargetViewKind::MutableProperty => PortableTargetViewKindV1::MutableProperty,
        TargetViewKind::DataComponent => PortableTargetViewKindV1::DataComponent,
        TargetViewKind::Parameter => PortableTargetViewKindV1::Parameter,
    }
}

pub fn export_wrapper_frame(frame: WrapperFrame) -> PortableWrapperFrameV1 {
    match frame {
        WrapperFrame::Callable => PortableWrapperFrameV1::Callable,
        WrapperFrame::Getter => PortableWrapperFrameV1::Getter,
        WrapperFrame::Setter => PortableWrapperFrameV1::Setter,
    }
}

pub fn export_effect_kind(kind: AttributeEffectKind) -> PortableAttributeEffectKindV1 {
    match kind {
        AttributeEffectKind::HiddenState => PortableAttributeEffectKindV1::HiddenState,
        AttributeEffectKind::StorageRepresentation => PortableAttributeEffectKindV1::StorageRepresentation,
        AttributeEffectKind::ImplementationTransform => PortableAttributeEffectKindV1::ImplementationTransform,
        AttributeEffectKind::ImplementationProvider => PortableAttributeEffectKindV1::ImplementationProvider,
        AttributeEffectKind::Registration => PortableAttributeEffectKindV1::Registration,
        AttributeEffectKind::RuntimeMediation => PortableAttributeEffectKindV1::RuntimeMediation,
    }
}

/// Implementation and requirement selections are owned by the two existing
/// witness plans. A recipe only refers to those plans by stable head.
pub fn export_error_recipes(
    snapshot: &SemanticSnapshot,
    scope: &ArtifactProjectionScope,
    types: &TypeExportContext<'_>,
) -> Vec<telos_compiler_artifact::attribute::PortableErrorRecipeV1> {
    use super::identity::to_stable_conformance_head_with_context;
    use crate::error_recipe::Segment;
    use telos_compiler_artifact::attribute::{PortableErrorCauseV1, PortableErrorRecipeV1, PortableErrorSegmentV1, PortableErrorSiteV1};
    use telos_compiler_artifact::module_world::SpanV1;
    let identity = types.identity_context();
    let span = |range: telos_common::range::SourceRange| SpanV1 {
        start: range.start as u64,
        end: range.end as u64,
    };
    let segments = |items: &[Segment]| {
        items
            .iter()
            .map(|item| match item {
                Segment::Literal(text) => PortableErrorSegmentV1::Literal { text: text.clone() },
                Segment::Field {
                    component,
                    name_range,
                    spec,
                    spec_range,
                    formatter,
                } => PortableErrorSegmentV1::Field {
                    component: component.index() as u32,
                    range: span(*name_range),
                    spec: spec.as_deref().map(str::to_owned),
                    spec_range: spec_range.map(span),
                    formatter: to_stable_declaration_with_context(formatter, identity),
                },
            })
            .collect()
    };
    let mut rows = snapshot
        .error_recipes
        .iter()
        .filter(|(id, _)| scope.owns_module(&id.module))
        .map(|(id, recipe)| PortableErrorRecipeV1 {
            owner: to_stable_declaration_with_context(id, identity),
            display: to_stable_conformance_head_with_context(&recipe.display, identity),
            error: to_stable_conformance_head_with_context(&recipe.error, identity),
            sites: recipe
                .sites
                .iter()
                .map(|site| PortableErrorSiteV1 {
                    constructor: to_stable_callable_with_context(&site.constructor, identity),
                    variant: site.variant.as_ref().map(|id| to_stable_variant_with_context(id, identity)),
                    range: span(site.range),
                    message: segments(&site.message),
                    help: segments(&site.help),
                    code: site.code.as_ref().map(|(code, _)| code.clone()),
                    code_range: site.code.as_ref().map(|(_, range)| span(*range)),
                    cause: site.cause.as_ref().map(|cause| PortableErrorCauseV1 {
                        component: cause.component.index() as u32,
                        range: span(cause.range),
                        optional: cause.optional,
                        conversion: cause.conversion,
                    }),
                    forward: site.forward,
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| a.owner.cmp(&b.owner));
    rows
}
