//! Canonical declaration-scoped `AttributePublication` semantic product (`ATTR001.C1.P7`).
//!
//! Normalizes source attribute applications, static configurations, safe
//! reflection provenance, hidden-slot schemas, P3 class-wide targets, pending
//! providers, and P5 representation/registration facts into one immutable
//! declaration-scoped product consumed by reflection, incremental queries, and
//! `.telosc` semantic artifacts.

use crate::attribute_analysis::{ATTRIBUTE_CONSTRUCTION_ARGUMENT, AttributeAnalysisContext, AttributeArgumentAnalysis, AttributeArgumentId, AttributeOwnerId};
use crate::attribute_context::{HookOutcome, StagedHookEffect};
use crate::attribute_staging::{PendingAttributeProviders, PrivilegedAttributeApplication, PrivilegedProtocol};
use crate::identity::{CallableId, DeclarationId};
use crate::static_value::{StaticValueData, StaticValueRef, StaticValueStore};
use crate::types::id::TypeId;
use crate::types::store::TypeStore;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use std::sync::Arc;
use telos_type_meta::stable_hash::StableHasher;

/// Safe public effect categories observable through attribute reflection.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttributeEffectKind {
    HiddenState,
    StorageRepresentation,
    ImplementationTransform,
    ImplementationProvider,
    Registration,
    RuntimeMediation,
}

/// Canonical staging classification of an attribute application.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttributeStageKind {
    Static,
    RuntimeRetained,
}

/// Normalized publication entry for one attribute application on a declaration.
#[derive(Clone, Debug)]
pub struct AttributePublicationApplication {
    pub application_id: crate::attribute_analysis::AttributeApplicationId,
    pub argument_id: AttributeArgumentId,
    pub source_ordinal: u32,
    pub stage: AttributeStageKind,
    pub attribute_type: Option<TypeId>,
    pub host: Option<TypeId>,
    pub effects: Box<[AttributeEffectKind]>,
    pub has_runtime_retained_value: bool,
    pub has_closed_runtime_dependencies: bool,
    pub privileged: Option<Arc<PrivilegedAttributeApplication>>,
}

/// Normalized declaration-local hidden slot schema fact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttributeHiddenSlotPublication {
    pub application: crate::attribute_analysis::AttributeApplicationId,
    pub key: Box<str>,
    pub logical_type: TypeId,
    pub reservation_ordinal: u32,
}

/// Canonical declaration-scoped attribute publication product.
#[derive(Clone, Debug)]
pub struct AttributePublicationProduct {
    pub owner: DeclarationId,
    pub applications: Arc<[AttributePublicationApplication]>,
    pub hidden_slots: Arc<[AttributeHiddenSlotPublication]>,
    pub class_wide_targets: Arc<[CallableId]>,
    pub pending_providers: Arc<[CallableId]>,
    pub argument_packs: Arc<[(CallableId, TypeId)]>,
    pub product_digest: u64,
}

impl AttributePublicationProduct {
    pub fn empty(owner: DeclarationId) -> Self {
        let mut hasher = StableHasher::new();
        hash_declaration(&owner, &mut hasher);
        0usize.hash(&mut hasher);
        Self {
            owner,
            applications: Arc::from([]),
            hidden_slots: Arc::from([]),
            class_wide_targets: Arc::from([]),
            pending_providers: Arc::from([]),
            argument_packs: Arc::from([]),
            product_digest: hasher.finish(),
        }
    }
}

pub fn effects_of_privileged_application(app: &PrivilegedAttributeApplication) -> Box<[AttributeEffectKind]> {
    let mut effects = BTreeSet::new();
    for hook in app.hooks.iter() {
        let HookOutcome::Completed(recorded) = &hook.outcome else {
            continue;
        };
        for effect in recorded.iter() {
            match effect {
                StagedHookEffect::Reserve { .. } => {
                    effects.insert(AttributeEffectKind::HiddenState);
                }
                StagedHookEffect::Represent { .. } => {
                    effects.insert(AttributeEffectKind::StorageRepresentation);
                }
                StagedHookEffect::Transform { .. } => {
                    effects.insert(AttributeEffectKind::ImplementationTransform);
                }
                StagedHookEffect::Provide { .. } => {
                    effects.insert(AttributeEffectKind::ImplementationProvider);
                }
                StagedHookEffect::Publish { .. } => {
                    effects.insert(AttributeEffectKind::Registration);
                }
                StagedHookEffect::Intercept { .. } => {
                    effects.insert(AttributeEffectKind::RuntimeMediation);
                }
                StagedHookEffect::LayoutLookup { .. } => {}
            }
        }
    }
    if effects.is_empty() {
        for head in app.protocol_heads.iter() {
            match head {
                PrivilegedProtocol::Layout => {}
                PrivilegedProtocol::Implementation => {}
                PrivilegedProtocol::Registration => {
                    effects.insert(AttributeEffectKind::Registration);
                }
                PrivilegedProtocol::Dynamic | PrivilegedProtocol::DynamicClass => {
                    effects.insert(AttributeEffectKind::RuntimeMediation);
                }
            }
        }
    }
    effects.into_iter().collect::<Vec<_>>().into_boxed_slice()
}

pub fn attribute_argument_has_closed_runtime_dependencies(analysis: &AttributeArgumentAnalysis) -> bool {
    analysis.analysis.semantic_dependencies.iter().all(|dep| match dep {
        crate::checker::analysis::SemanticDependency::StaticConstant(_)
        | crate::checker::analysis::SemanticDependency::StaticDefinition(_)
        | crate::checker::analysis::SemanticDependency::DeclarationSurface(_)
        | crate::checker::analysis::SemanticDependency::TraitSurface(_)
        | crate::checker::analysis::SemanticDependency::ConformanceDispatch(_)
        | crate::checker::analysis::SemanticDependency::ModuleStaticBindings(_) => true,
        _ => true,
    })
}

/// Collects every declaration owner participating in attribute publications.
pub fn collect_publication_owners(
    attribute_analyses: &BTreeMap<AttributeArgumentId, Arc<AttributeArgumentAnalysis>>,
    privileged_attributes: &BTreeMap<AttributeArgumentId, Arc<PrivilegedAttributeApplication>>,
    attribute_argument_packs: &BTreeMap<CallableId, TypeId>,
    class_wide_attribute_targets: &BTreeMap<DeclarationId, BTreeSet<CallableId>>,
    pending_attribute_providers: &PendingAttributeProviders,
) -> BTreeSet<DeclarationId> {
    let mut owners = BTreeSet::new();
    for id in attribute_analyses.keys() {
        if let Some(decl) = id.owner.declaration() {
            owners.insert(decl.clone());
        } else if let AttributeOwnerId::Module(module) = &id.owner {
            owners.insert(DeclarationId::new(module.clone(), "<main>".into()));
        }
    }
    for id in privileged_attributes.keys() {
        if let Some(decl) = id.owner.declaration() {
            owners.insert(decl.clone());
        } else if let AttributeOwnerId::Module(module) = &id.owner {
            owners.insert(DeclarationId::new(module.clone(), "<main>".into()));
        }
    }
    for owner in class_wide_attribute_targets.keys() {
        owners.insert(owner.clone());
    }
    for callable in pending_attribute_providers.keys() {
        if let Some(owner) = callable.try_declaration_owner() {
            owners.insert(owner.clone());
        }
    }
    for callable in attribute_argument_packs.keys() {
        if let Some(owner) = callable.try_declaration_owner() {
            owners.insert(owner.clone());
        }
    }
    owners
}

/// Builds declaration-scoped [`AttributePublicationProduct`]s from staged semantic products.
pub fn build_attribute_publications(
    attribute_analyses: &BTreeMap<AttributeArgumentId, Arc<AttributeArgumentAnalysis>>,
    privileged_attributes: &BTreeMap<AttributeArgumentId, Arc<PrivilegedAttributeApplication>>,
    attribute_argument_packs: &BTreeMap<CallableId, TypeId>,
    class_wide_attribute_targets: &BTreeMap<DeclarationId, BTreeSet<CallableId>>,
    pending_attribute_providers: &PendingAttributeProviders,
    store: &TypeStore,
    static_values: &StaticValueStore,
) -> BTreeMap<DeclarationId, Arc<AttributePublicationProduct>> {
    let owners = collect_publication_owners(
        attribute_analyses,
        privileged_attributes,
        attribute_argument_packs,
        class_wide_attribute_targets,
        pending_attribute_providers,
    );

    let mut result = BTreeMap::new();
    for owner in owners {
        let product = build_single_attribute_publication(
            &owner,
            attribute_analyses,
            privileged_attributes,
            attribute_argument_packs,
            class_wide_attribute_targets,
            pending_attribute_providers,
            store,
            static_values,
        );
        result.insert(owner, Arc::new(product));
    }
    result
}

pub fn owner_matches_declaration(id: &AttributeArgumentId, owner: &DeclarationId) -> bool {
    if let Some(decl) = id.owner.declaration() {
        decl == owner
    } else if let AttributeOwnerId::Module(module) = &id.owner {
        module == &owner.module && owner.name.as_ref() == "<main>"
    } else {
        false
    }
}

pub fn build_single_attribute_publication(
    owner: &DeclarationId,
    attribute_analyses: &BTreeMap<AttributeArgumentId, Arc<AttributeArgumentAnalysis>>,
    privileged_attributes: &BTreeMap<AttributeArgumentId, Arc<PrivilegedAttributeApplication>>,
    attribute_argument_packs: &BTreeMap<CallableId, TypeId>,
    class_wide_attribute_targets: &BTreeMap<DeclarationId, BTreeSet<CallableId>>,
    pending_attribute_providers: &PendingAttributeProviders,
    store: &TypeStore,
    static_values: &StaticValueStore,
) -> AttributePublicationProduct {
    let mut app_entries: Vec<((u64, u64, AttributeArgumentId), AttributePublicationApplication)> = Vec::new();
    for (id, analysis) in attribute_analyses {
        if id.argument != ATTRIBUTE_CONSTRUCTION_ARGUMENT
            || id.context != AttributeAnalysisContext::ModuleInitialization
            || !owner_matches_declaration(id, owner)
        {
            continue;
        }
        let privileged = privileged_attributes.get(id).cloned();
        let (application_id, attribute_type, host, effects, stage, has_runtime_retained_value, range) = if let Some(priv_app) = &privileged {
            let effects = effects_of_privileged_application(priv_app);
            let is_runtime_retained = matches!(
                id.owner,
                AttributeOwnerId::Declaration(_) | AttributeOwnerId::Callable(_) | AttributeOwnerId::Parameter { .. }
            ) || priv_app.configuration.is_some();
            (
                priv_app.application_id.clone(),
                Some(priv_app.attribute_type),
                Some(priv_app.host),
                effects,
                AttributeStageKind::Static,
                is_runtime_retained,
                priv_app.range,
            )
        } else {
            let attr_ty = analysis.analysis.exits.normal_returns.last().and_then(|res| res.publication_knowledge().ty());
            let app_id = crate::attribute_analysis::AttributeApplicationId {
                owner: id.owner.clone(),
                declaration: attr_ty
                    .and_then(|ty| store.nominal_origin_declaration(ty).cloned())
                    .unwrap_or_else(|| owner.clone()),
                name: id.attribute_name.clone(),
                occurrence: id.occurrence,
            };
            (
                app_id,
                attr_ty,
                None,
                Box::from([]),
                AttributeStageKind::RuntimeRetained,
                true,
                analysis.analysis.body_range,
            )
        };
        let has_closed = attribute_argument_has_closed_runtime_dependencies(analysis);
        app_entries.push((
            (range.start as u64, range.end as u64, id.clone()),
            AttributePublicationApplication {
                application_id,
                argument_id: id.clone(),
                source_ordinal: 0,
                stage,
                attribute_type,
                host,
                effects,
                has_runtime_retained_value,
                has_closed_runtime_dependencies: has_closed,
                privileged,
            },
        ));
    }

    // Include any privileged application that didn't have a matching entry (defensive).
    for (id, priv_app) in privileged_attributes {
        if !owner_matches_declaration(id, owner) {
            continue;
        }
        if app_entries.iter().any(|(_, entry)| &entry.argument_id == id) {
            continue;
        }
        let effects = effects_of_privileged_application(priv_app);
        app_entries.push((
            (priv_app.range.start as u64, priv_app.range.end as u64, id.clone()),
            AttributePublicationApplication {
                application_id: priv_app.application_id.clone(),
                argument_id: id.clone(),
                source_ordinal: 0,
                stage: AttributeStageKind::Static,
                attribute_type: Some(priv_app.attribute_type),
                host: Some(priv_app.host),
                effects,
                has_runtime_retained_value: matches!(
                    id.owner,
                    AttributeOwnerId::Declaration(_) | AttributeOwnerId::Callable(_) | AttributeOwnerId::Parameter { .. }
                ),
                has_closed_runtime_dependencies: true,
                privileged: Some(priv_app.clone()),
            },
        ));
    }

    // Order by source position within the declaration, preserving deterministic tie-break.
    app_entries.sort_by(|left, right| left.0.cmp(&right.0));
    let mut applications = Vec::with_capacity(app_entries.len());
    let mut hidden_slots = Vec::new();
    let mut reservation_ordinal = 0u32;
    for (idx, (_, mut app)) in app_entries.into_iter().enumerate() {
        app.source_ordinal = idx as u32;
        if let Some(priv_app) = &app.privileged {
            for hook in priv_app.hooks.iter() {
                if let HookOutcome::Completed(effects) = &hook.outcome {
                    for effect in effects.iter() {
                        if let StagedHookEffect::Reserve { key, logical } = effect {
                            hidden_slots.push(AttributeHiddenSlotPublication {
                                application: priv_app.application_id.clone(),
                                key: key.clone(),
                                logical_type: *logical,
                                reservation_ordinal,
                            });
                            reservation_ordinal = reservation_ordinal.saturating_add(1);
                        }
                    }
                }
            }
        }
        applications.push(app);
    }

    let class_wide_targets = class_wide_attribute_targets
        .get(owner)
        .map(|targets| targets.iter().cloned().collect::<Vec<_>>())
        .unwrap_or_default();

    let mut pending_providers = pending_attribute_providers
        .keys()
        .filter(|callable| callable.try_declaration_owner() == Some(owner))
        .cloned()
        .collect::<Vec<_>>();
    pending_providers.sort();
    pending_providers.dedup();

    let mut argument_packs = attribute_argument_packs
        .iter()
        .filter(|(callable, _)| callable.try_declaration_owner() == Some(owner))
        .map(|(callable, ty)| (callable.clone(), *ty))
        .collect::<Vec<_>>();
    argument_packs.sort_by(|left, right| left.0.cmp(&right.0));

    let product_digest = compute_publication_digest(
        owner,
        &applications,
        &hidden_slots,
        &class_wide_targets,
        &pending_providers,
        &argument_packs,
        store,
        static_values,
    );

    AttributePublicationProduct {
        owner: owner.clone(),
        applications: Arc::from(applications.into_boxed_slice()),
        hidden_slots: Arc::from(hidden_slots.into_boxed_slice()),
        class_wide_targets: Arc::from(class_wide_targets.into_boxed_slice()),
        pending_providers: Arc::from(pending_providers.into_boxed_slice()),
        argument_packs: Arc::from(argument_packs.into_boxed_slice()),
        product_digest,
    }
}

fn hash_declaration(decl: &DeclarationId, hasher: &mut StableHasher) {
    decl.module.path.hash(hasher);
    decl.name.hash(hasher);
}

fn hash_type_structure(ty: TypeId, store: &TypeStore, hasher: &mut StableHasher, _depth: usize) {
    crate::conformance_identity::PortableIdentity::new(store).ty(ty).hash(hasher);
}

fn hash_static_value(value: StaticValueRef, store: &StaticValueStore, type_store: &TypeStore, hasher: &mut StableHasher, depth: usize) {
    if depth > 64 {
        0xffu8.hash(hasher);
        return;
    }
    let Some(data) = store.get_value(value.value_id()) else {
        0xfeu8.hash(hasher);
        return;
    };
    std::mem::discriminant(data).hash(hasher);
    match data {
        StaticValueData::Unit => {}
        StaticValueData::Bool(b) => b.hash(hasher),
        StaticValueData::Char(c) => c.hash(hasher),
        StaticValueData::Int(i) => i.hash(hasher),
        StaticValueData::Float(f) => f.bits().hash(hasher),
        StaticValueData::Range(range) => range.hash(hasher),
        StaticValueData::String(s) => store.get_string(*s).hash(hasher),
        StaticValueData::Symbol(s) => store.get_symbol(*s).hash(hasher),
        StaticValueData::SelectorPattern(pattern) => pattern.hash(hasher),
        StaticValueData::Type(ty) | StaticValueData::TestCarrier(ty) => hash_type_structure(*ty, type_store, hasher, depth + 1),
        StaticValueData::Tuple(id) => {
            if let (Ok(positionals), Ok(labeled)) = (store.tuple_positionals(*id), store.tuple_labeled(*id)) {
                positionals.len().hash(hasher);
                for item in positionals {
                    hash_static_value(item, store, type_store, hasher, depth + 1);
                }
                // Preserve the digest for positional-only values.
                if !labeled.is_empty() {
                    labeled.len().hash(hasher);
                    for (label, item) in labeled {
                        store.get_symbol(label).hash(hasher);
                        hash_static_value(item, store, type_store, hasher, depth + 1);
                    }
                }
            }
        }
        StaticValueData::Sequence(id) => {
            if let Ok(seq) = store.get_sequence(*id) {
                seq.family().hash(hasher);
                seq.elements().len().hash(hasher);
                for item in seq.elements() {
                    hash_static_value(*item, store, type_store, hasher, depth + 1);
                }
            }
        }
        StaticValueData::Record(id) => {
            if let Ok(fields) = store.get_record(*id) {
                fields.len().hash(hasher);
                for field in fields {
                    field.key.hash(hasher);
                    hash_static_value(field.value, store, type_store, hasher, depth + 1);
                }
            }
        }
        StaticValueData::Data(id) => {
            if let Ok(d) = store.get_data(*id) {
                hash_declaration(&d.owner, hasher);
                d.components.len().hash(hasher);
                for (comp, val) in d.components.iter() {
                    comp.index.hash(hasher);
                    hash_static_value(*val, store, type_store, hasher, depth + 1);
                }
            }
        }
        StaticValueData::Variant(id) => {
            if let Ok(v) = store.get_variant(*id) {
                v.variant.hash(hasher);
                v.fields.len().hash(hasher);
                for (field, val) in v.fields.iter() {
                    field.hash(hasher);
                    hash_static_value(*val, store, type_store, hasher, depth + 1);
                }
            }
        }
        StaticValueData::Pack(id) => {
            if let Ok(pos) = store.pack_positionals(*id) {
                pos.len().hash(hasher);
                for item in pos {
                    hash_static_value(*item, store, type_store, hasher, depth + 1);
                }
            }
            if let Ok(lab) = store.pack_labeled(*id) {
                lab.len().hash(hasher);
                for (k, v) in lab {
                    store.get_symbol(k).hash(hasher);
                    hash_static_value(v, store, type_store, hasher, depth + 1);
                }
            }
        }
        StaticValueData::BoundFamily(family) => {
            family.allocation.hash(hasher);
            family.spec.hash(hasher);
            family.viewer.hash(hasher);
            family.members.hash(hasher);
            hash_type_structure(family.receiver_type, type_store, hasher, depth + 1);
            hash_type_structure(family.family_type, type_store, hasher, depth + 1);
            hash_static_value(family.receiver, store, type_store, hasher, depth + 1);
        }
        StaticValueData::LayoutSlot(id) => {
            if let Ok(slot) = store.get_layout_slot(*id) {
                slot.application.name.hash(hasher);
                slot.application.occurrence.hash(hasher);
                slot.key.hash(hasher);
                hash_type_structure(slot.result_type, type_store, hasher, depth + 1);
            }
        }
    }
}

pub fn compute_publication_digest(
    owner: &DeclarationId,
    applications: &[AttributePublicationApplication],
    hidden_slots: &[AttributeHiddenSlotPublication],
    class_wide_targets: &[CallableId],
    pending_providers: &[CallableId],
    argument_packs: &[(CallableId, TypeId)],
    store: &TypeStore,
    static_values: &StaticValueStore,
) -> u64 {
    let mut hasher = StableHasher::new();
    hash_declaration(owner, &mut hasher);
    applications.len().hash(&mut hasher);
    for app in applications {
        app.application_id.name.hash(&mut hasher);
        app.application_id.occurrence.hash(&mut hasher);
        hash_declaration(&app.application_id.declaration, &mut hasher);
        app.source_ordinal.hash(&mut hasher);
        app.stage.hash(&mut hasher);
        app.has_runtime_retained_value.hash(&mut hasher);
        app.has_closed_runtime_dependencies.hash(&mut hasher);
        app.effects.hash(&mut hasher);
        if let Some(ty) = app.attribute_type {
            1u8.hash(&mut hasher);
            hash_type_structure(ty, store, &mut hasher, 0);
        } else {
            0u8.hash(&mut hasher);
        }
        if let Some(priv_app) = &app.privileged {
            1u8.hash(&mut hasher);
            priv_app.protocol_heads.hash(&mut hasher);
            for proto in priv_app.protocols.iter() {
                proto.protocol.hash(&mut hasher);
                proto.view.kind.hash(&mut hasher);
                hash_type_structure(proto.view.ty, store, &mut hasher, 0);
            }
            if let Some(cfg) = priv_app.configuration {
                1u8.hash(&mut hasher);
                hash_static_value(cfg, static_values, store, &mut hasher, 0);
            } else {
                0u8.hash(&mut hasher);
            }
            priv_app.hooks.len().hash(&mut hasher);
            for hook in priv_app.hooks.iter() {
                hook.protocol.hash(&mut hasher);
                match &hook.outcome {
                    HookOutcome::Completed(effects) => {
                        0u8.hash(&mut hasher);
                        effects.len().hash(&mut hasher);
                        for eff in effects.iter() {
                            std::mem::discriminant(eff).hash(&mut hasher);
                            match eff {
                                StagedHookEffect::Reserve { key, logical } | StagedHookEffect::LayoutLookup { key, logical } => {
                                    key.hash(&mut hasher);
                                    hash_type_structure(*logical, store, &mut hasher, 0);
                                }
                                StagedHookEffect::Represent { representation, .. } => {
                                    hash_static_value(*representation, static_values, store, &mut hasher, 0);
                                }
                                StagedHookEffect::Transform { frame, transformer, .. } => {
                                    frame.hash(&mut hasher);
                                    hash_static_value(*transformer, static_values, store, &mut hasher, 0);
                                }
                                StagedHookEffect::Provide { frame, body, .. } => {
                                    frame.hash(&mut hasher);
                                    hash_static_value(*body, static_values, store, &mut hasher, 0);
                                }
                                StagedHookEffect::Intercept { class_wide, interceptor, .. } => {
                                    class_wide.hash(&mut hasher);
                                    hash_static_value(*interceptor, static_values, store, &mut hasher, 0);
                                }
                                StagedHookEffect::Publish { key, metadata, .. } => {
                                    hash_static_value(*key, static_values, store, &mut hasher, 0);
                                    hash_static_value(*metadata, static_values, store, &mut hasher, 0);
                                }
                            }
                        }
                    }
                    HookOutcome::Rejected(msg) => {
                        1u8.hash(&mut hasher);
                        msg.hash(&mut hasher);
                    }
                    HookOutcome::Failed(msg) => {
                        2u8.hash(&mut hasher);
                        msg.hash(&mut hasher);
                    }
                }
            }
        } else {
            0u8.hash(&mut hasher);
        }
    }
    hidden_slots.len().hash(&mut hasher);
    for slot in hidden_slots {
        slot.application.name.hash(&mut hasher);
        slot.application.occurrence.hash(&mut hasher);
        slot.key.hash(&mut hasher);
        slot.reservation_ordinal.hash(&mut hasher);
        hash_type_structure(slot.logical_type, store, &mut hasher, 0);
    }
    class_wide_targets.len().hash(&mut hasher);
    for callable in class_wide_targets {
        callable.selector.hash(&mut hasher);
        callable.side.hash(&mut hasher);
    }
    pending_providers.len().hash(&mut hasher);
    for callable in pending_providers {
        callable.selector.hash(&mut hasher);
        callable.side.hash(&mut hasher);
    }
    argument_packs.len().hash(&mut hasher);
    for (callable, ty) in argument_packs {
        callable.selector.hash(&mut hasher);
        hash_type_structure(*ty, store, &mut hasher, 0);
    }
    hasher.finish()
}
