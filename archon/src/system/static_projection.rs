//! Projection from `PackageCompilerImage` and `PortableApiSurface` to wire DTOs.
//!
//! All structural and signature knowledge is read directly from compiler/semantic
//! authority; never reconstruct types or relations from rendered strings.

use crate::cli::ArchonError;
use crate::graph::{NodeId, ResolvedPackageGraph};
use crate::system::identity::{ArtifactProductTarget, StaticIdentityRegistry, StaticMemberTarget};
use crate::system::protocol::{
    BrowserArtifactProductDto, BrowserDeclarationDto, BrowserDeclarationKindDto, BrowserMemberDto,
    BrowserMemberKindDto, BrowserModuleDto, BrowserRelationDto, BrowserRelationKindDto,
    BrowserSnapshotDto, CallableParameterViewDto, CallableSelectorDto, MemberSignatureViewDto,
    PackageChoiceDto, ParameterContractDto, PublishedTypeFactDto, ReturnValidationDto,
    SelectorBaseDto, SelectorSlotDto, SignatureEvidenceDto, SignatureUnknownReasonDto,
};
use crate::system::static_world::{StaticWorld, build_artifact_product_payloads};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;
use telos_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiDeclarationShapeV1, PortableApiEntityRefV1,
    PortableApiMemberKindV1, PortableApiRelationshipKind, PortableApiSymbolKind,
};
use telos_common::selector::{SelectorBase, SelectorSlot};
use telos_core::modules::package_image::PackageCompilerImage;
use telos_modules::{ModuleId, ProjectIdentity, ResolvedProjectId};
use telos_semantic::api_surface::build_api_surface;
use telos_semantic::identity::{CallableId, DeclarationId, FieldId};
use telos_semantic::metadata::stable_identity::{
    StableIdentityContext, artifact_scope, from_stable_callable, from_stable_declaration,
    from_stable_dispatch_side, from_stable_module,
};

pub fn project_static_browser_snapshot(
    image: Arc<PackageCompilerImage>,
    resolved_graph: &Arc<ResolvedPackageGraph>,
    closure_node_ids: &[NodeId],
    _closure_filter: &BTreeSet<NodeId>,
    root_project_id: ResolvedProjectId,
    session_id: &str,
) -> Result<Arc<StaticWorld>, ArchonError> {
    let mut identity = StaticIdentityRegistry::new();
    let mut package_dtos = Vec::new();

    // Register root and closure projects in deterministic order.
    let root_package_identity_key = identity
        .packages
        .get_or_insert(ProjectIdentity::Resolved(root_project_id));
    for proj_meta in image.projects.projects() {
        let key = identity
            .packages
            .get_or_insert(ProjectIdentity::Resolved(proj_meta.id));
        let version = resolved_graph
            .nodes
            .iter()
            .find(|n| n.name.to_string() == proj_meta.name)
            .map(|n| n.version.to_string())
            .unwrap_or_else(|| "0.0.0".to_string());
        package_dtos.push(PackageChoiceDto {
            identity_key: key,
            name: proj_meta.name.clone(),
            version,
        });
    }

    // Collect all modules visible in the analyzed closure snapshot.
    let mut module_set = BTreeSet::new();
    for m in image.snapshot.module_products.linked.keys() {
        module_set.insert(m.clone());
    }
    for (d, _) in image.snapshot.declarations.iter() {
        module_set.insert(d.module.clone());
    }
    for m in image.snapshot.module_function_tables.keys() {
        module_set.insert(m.clone());
    }
    for (c, _) in image.snapshot.static_constants.iter() {
        module_set.insert(c.module().clone());
    }
    let scope_modules: Vec<ModuleId> = module_set.into_iter().collect();

    let mut module_dtos = Vec::new();
    for module_id in &scope_modules {
        let mod_key = identity.modules.get_or_insert(module_id.clone());
        let pkg_key = identity.packages.get_or_insert(module_id.project);
        let path = module_id
            .path
            .components()
            .iter()
            .map(|c| c.as_str().to_string())
            .collect();
        module_dtos.push(BrowserModuleDto {
            identity_key: mod_key,
            package_identity_key: pkg_key,
            path,
        });
    }

    let _artifact_scope = artifact_scope::ArtifactIdentityScope::enter(
        &image.snapshot.module_products.universe,
        None,
    );
    let id_ctx = StableIdentityContext::new(&image.snapshot.module_products.universe);
    let api_surface = build_api_surface(
        &image.snapshot,
        &scope_modules,
        DocumentationRetentionV1::All,
        &|_, _| true,
        &id_ctx,
    )
    .map_err(|e| ArchonError::Run(format!("API surface projection failed: {e}")))?;

    let mut declaration_dtos = Vec::new();
    let mut declaration_by_key = HashMap::new();
    let mut member_dtos = Vec::new();
    let mut member_by_key = HashMap::new();
    let mut member_idx_by_key: HashMap<String, usize> = HashMap::new();

    // Index canonical entity ref -> published wire key for edge projection.
    let mut entity_to_wire_key: HashMap<PortableApiEntityRefV1, String> = HashMap::new();
    let mut metaclass_wire_keys: HashSet<String> = HashSet::new();
    let mut anchor_to_member_key: HashMap<String, String> = HashMap::new();
    let mut decl_wire_by_id: HashMap<DeclarationId, String> = HashMap::new();
    let mut meta_wire_by_decl_id: HashMap<DeclarationId, String> = HashMap::new();
    let mut field_member_keys: HashMap<(String, String), String> = HashMap::new();
    let mut pending_member_parents: Vec<(usize, PortableApiEntityRefV1)> = Vec::new();

    for sym in &api_surface.symbols {
        let pkg_key;
        let mod_key;
        let wire_key: String;
        let decl_kind: BrowserDeclarationKindDto;

        match &sym.entity {
            PortableApiEntityRefV1::Declaration(stable_decl) => {
                let Ok(decl_id) = from_stable_declaration(stable_decl) else {
                    continue;
                };
                pkg_key = identity.packages.get_or_insert(decl_id.module.project);
                mod_key = identity.modules.get_or_insert(decl_id.module.clone());
                wire_key = identity.declarations.get_or_insert(decl_id.clone());
                decl_wire_by_id.insert(decl_id, wire_key.clone());
                decl_kind = match (&sym.kind, &sym.shape) {
                    (PortableApiSymbolKind::Class, _) => BrowserDeclarationKindDto::Class,
                    (PortableApiSymbolKind::Trait, _) => BrowserDeclarationKindDto::Trait,
                    (PortableApiSymbolKind::TypeAlias, _) => BrowserDeclarationKindDto::TypeAlias,
                    (_, PortableApiDeclarationShapeV1::DataSum) => BrowserDeclarationKindDto::DataSum,
                    (_, PortableApiDeclarationShapeV1::DataProduct) => {
                        BrowserDeclarationKindDto::DataProduct
                    }
                    (PortableApiSymbolKind::Data, _) => BrowserDeclarationKindDto::DataProduct,
                    _ => BrowserDeclarationKindDto::Class,
                };
            }
            PortableApiEntityRefV1::Metaclass(stable_decl) => {
                let Ok(decl_id) = from_stable_declaration(stable_decl) else {
                    continue;
                };
                let meta_decl = DeclarationId::new(
                    decl_id.module.clone(),
                    format!("{}.metaclass", decl_id.name).into(),
                );
                pkg_key = identity.packages.get_or_insert(decl_id.module.project);
                mod_key = identity.modules.get_or_insert(decl_id.module.clone());
                wire_key = identity.declarations.get_or_insert(meta_decl);
                meta_wire_by_decl_id.insert(decl_id, wire_key.clone());
                metaclass_wire_keys.insert(wire_key.clone());
                decl_kind = BrowserDeclarationKindDto::Metaclass;
            }
            PortableApiEntityRefV1::Callable(stable_callable) => {
                let Ok(callable_id) = from_stable_callable(stable_callable) else {
                    continue;
                };
                pkg_key = identity.packages.get_or_insert(callable_id.module().project);
                mod_key = identity.modules.get_or_insert(callable_id.module().clone());
                wire_key = identity.callables.get_or_insert(callable_id);
                decl_kind = BrowserDeclarationKindDto::Function;
            }
            PortableApiEntityRefV1::ModuleBinding { module, name } => {
                let Ok(mod_id) = from_stable_module(module) else {
                    continue;
                };
                pkg_key = identity.packages.get_or_insert(mod_id.project);
                mod_key = identity.modules.get_or_insert(mod_id.clone());
                wire_key = identity.constants.get_or_insert((mod_id, name.to_string()));
                decl_kind = BrowserDeclarationKindDto::Constant;
            }
            PortableApiEntityRefV1::Module(_) => {
                // Modules are already emitted in `modules` list.
                if let PortableApiEntityRefV1::Module(stable_mod) = &sym.entity
                    && let Ok(mod_id) = from_stable_module(stable_mod)
                {
                    let mk = identity.modules.get_or_insert(mod_id);
                    entity_to_wire_key.insert(sym.entity.clone(), mk);
                }
                continue;
            }
            _ => continue,
        }

        entity_to_wire_key.insert(sym.entity.clone(), wire_key.clone());

        let decl_dto = BrowserDeclarationDto {
            identity_key: wire_key.clone(),
            package_identity_key: pkg_key.clone(),
            module_identity_key: mod_key.clone(),
            name: sym.name.to_string(),
            kind: decl_kind,
        };
        if !matches!(
            decl_kind,
            BrowserDeclarationKindDto::Function | BrowserDeclarationKindDto::Constant
        ) {
            declaration_by_key.insert(wire_key.clone(), decl_dto.clone());
        }
        declaration_dtos.push(decl_dto);

        // Emit members belonging to nominal declarations and metaclasses.
        let member_owner_decl_id = match &sym.entity {
            PortableApiEntityRefV1::Declaration(stable_decl) => {
                from_stable_declaration(stable_decl).ok()
            }
            PortableApiEntityRefV1::Metaclass(stable_decl) => {
                from_stable_declaration(stable_decl).ok().map(|decl_id| {
                    DeclarationId::new(
                        decl_id.module,
                        format!("{}.metaclass", decl_id.name).into(),
                    )
                })
            }
            _ => None,
        };
        if let Some(owner_decl_id) = member_owner_decl_id {
            for member in &sym.members {
                let mem_target = StaticMemberTarget {
                    owner: owner_decl_id.clone(),
                    stable_member_id: format!("{:?}", member.entity),
                    package: owner_decl_id.module.project,
                    module: owner_decl_id.module.clone(),
                };
                let mem_key = identity.members.get_or_insert(mem_target);
                entity_to_wire_key.insert(member.entity.clone(), mem_key.clone());
                anchor_to_member_key.insert(member.anchor.to_string(), mem_key.clone());

                if matches!(
                    member.kind,
                    PortableApiMemberKindV1::InstanceField
                        | PortableApiMemberKindV1::ClassField
                        | PortableApiMemberKindV1::VariantField
                        | PortableApiMemberKindV1::DataComponent
                ) {
                    field_member_keys
                        .insert((wire_key.clone(), member.name.to_string()), mem_key.clone());
                }

                if let Some(parent_ref) = &member.parent {
                    pending_member_parents.push((member_dtos.len(), parent_ref.clone()));
                }

                let signature = project_member_signature(&image, &member.entity, &member.kind);
                let member_dto = BrowserMemberDto {
                    identity_key: mem_key.clone(),
                    owner_identity_key: wire_key.clone(),
                    parent_identity_key: None,
                    package_identity_key: pkg_key.clone(),
                    module_identity_key: mod_key.clone(),
                    name: member.name.to_string(),
                    kind: map_member_kind(member.kind),
                    signature,
                };
                member_by_key.insert(mem_key.clone(), member_dto.clone());
                member_idx_by_key.insert(mem_key, member_dtos.len());
                member_dtos.push(member_dto);
            }
        }
    }

    // Second pass over member parents when `parent` itself resolves to a published member
    // (e.g., VariantField -> Variant), ignoring owner-declaration `parent` refs (`decl_...`).
    for (idx, parent_ref) in pending_member_parents {
        if let Some(parent_key) = entity_to_wire_key.get(&parent_ref).cloned()
            && member_by_key.contains_key(&parent_key)
        {
            let mem_key = member_dtos[idx].identity_key.clone();
            member_dtos[idx].parent_identity_key = Some(parent_key.clone());
            if let Some(entry) = member_by_key.get_mut(&mem_key) {
                entry.parent_identity_key = Some(parent_key);
            }
        }
    }

    // Collect distinct published relations.
    let mut relations = Vec::new();
    let mut relation_edges = HashSet::new();
    for rel in &api_surface.relationships {
        let Some(src_key) = entity_to_wire_key
            .get(&rel.source_entity)
            .or_else(|| anchor_to_member_key.get(rel.source.as_ref()))
            .cloned()
        else {
            continue;
        };
        let Some(dst_key) = entity_to_wire_key
            .get(&rel.target_entity)
            .or_else(|| anchor_to_member_key.get(rel.target.as_ref()))
            .cloned()
        else {
            continue;
        };
        let kind = match rel.kind {
            PortableApiRelationshipKind::Contains => BrowserRelationKindDto::Contains,
            PortableApiRelationshipKind::Inherits => {
                if metaclass_wire_keys.contains(&src_key) {
                    BrowserRelationKindDto::MetaclassInheritance
                } else {
                    BrowserRelationKindDto::ClassInheritance
                }
            }
            PortableApiRelationshipKind::MetaclassOf => BrowserRelationKindDto::MetaclassOf,
            PortableApiRelationshipKind::InstanceOf => BrowserRelationKindDto::InstanceOf,
            PortableApiRelationshipKind::Subtypes => BrowserRelationKindDto::ProperSubtype,
            PortableApiRelationshipKind::ConformsTo => BrowserRelationKindDto::TraitConformance,
            PortableApiRelationshipKind::Refines => BrowserRelationKindDto::TraitRefinement,
            PortableApiRelationshipKind::Requires => BrowserRelationKindDto::TraitRequirement,
            PortableApiRelationshipKind::Implements => BrowserRelationKindDto::TraitImplementation,
            PortableApiRelationshipKind::Overrides => BrowserRelationKindDto::MemberOverride,
        };
        if kind == BrowserRelationKindDto::MemberOverride
            && member_by_key.contains_key(&dst_key)
            && let Some(&idx) = member_idx_by_key.get(&src_key)
        {
            member_dtos[idx].parent_identity_key = Some(dst_key.clone());
            if let Some(entry) = member_by_key.get_mut(&src_key) {
                entry.parent_identity_key = Some(dst_key.clone());
            }
        }
        if relation_edges.insert((kind, src_key.clone(), dst_key.clone())) {
            relations.push(BrowserRelationDto {
                source_identity_key: src_key,
                target_identity_key: dst_key,
                kind,
            });
        }
    }

    // Build conformance lookup pairs from TraitConformance edges.
    let mut conformance_pairs = HashMap::new();
    for (kind, src, dst) in &relation_edges {
        if *kind == BrowserRelationKindDto::TraitConformance {
            conformance_pairs.insert((src.clone(), dst.clone()), true);
        }
    }

    // Project inspectable compiler artifact products.
    let product_payloads =
        build_artifact_product_payloads(&image, &api_surface, closure_node_ids, resolved_graph);
    let mut artifact_product_dtos = Vec::new();
    let mut artifact_products = HashMap::new();
    for (kind, label, value) in product_payloads {
        let target = ArtifactProductTarget {
            package: ProjectIdentity::Resolved(root_project_id),
            kind: kind.clone(),
        };
        let key = identity.artifact_products.get_or_insert(target.clone());
        artifact_product_dtos.push(BrowserArtifactProductDto {
            identity_key: key.clone(),
            package_identity_key: root_package_identity_key.clone(),
            kind,
            label,
        });
        artifact_products.insert(key, (target, value));
    }

    let snap_hash = blake3::hash(format!("snap:{session_id}:{:?}", image.source_digest).as_bytes());
    let snapshot_version = format!("snap_{}", &snap_hash.to_hex()[..16]);

    let browser_snapshot = BrowserSnapshotDto {
        snapshot_version: snapshot_version.clone(),
        packages: package_dtos,
        modules: module_dtos,
        declarations: declaration_dtos,
        members: member_dtos,
        relations,
        artifact_products: artifact_product_dtos,
    };

    let mut all_decl_ids: HashSet<DeclarationId> = decl_wire_by_id.keys().cloned().collect();
    all_decl_ids.extend(meta_wire_by_decl_id.keys().cloned());
    let runtime_declarations = all_decl_ids
        .into_iter()
        .map(|decl_id| {
            let decl_key = decl_wire_by_id.get(&decl_id).cloned();
            let meta_key = meta_wire_by_decl_id.get(&decl_id).cloned();
            (decl_id, decl_key, meta_key)
        })
        .collect();
    let runtime_links = Arc::new(crate::system::static_world::RuntimeStaticLinks {
        declarations: runtime_declarations,
        field_member_keys,
    });

    Ok(Arc::new(StaticWorld {
        snapshot_version,
        root_package_identity_key,
        root_project_id,
        closure_node_ids: closure_node_ids.to_vec(),
        image,
        api_surface,
        identity,
        browser_snapshot,
        declaration_by_key,
        member_by_key,
        relation_edges,
        conformance_pairs,
        artifact_products,
        runtime_links,
    }))
}

fn map_member_kind(kind: PortableApiMemberKindV1) -> BrowserMemberKindDto {
    match kind {
        PortableApiMemberKindV1::InstanceField | PortableApiMemberKindV1::ClassField => {
            BrowserMemberKindDto::Field
        }
        PortableApiMemberKindV1::VariantField => BrowserMemberKindDto::VariantField,
        PortableApiMemberKindV1::Constructor => BrowserMemberKindDto::Constructor,
        PortableApiMemberKindV1::Method => BrowserMemberKindDto::Method,
        PortableApiMemberKindV1::Operator => BrowserMemberKindDto::Operator,
        PortableApiMemberKindV1::Property => BrowserMemberKindDto::Property,
        PortableApiMemberKindV1::AssociatedType => BrowserMemberKindDto::AssociatedType,
        PortableApiMemberKindV1::Variant => BrowserMemberKindDto::Variant,
        PortableApiMemberKindV1::DataComponent => BrowserMemberKindDto::Component,
        PortableApiMemberKindV1::StaticCase => BrowserMemberKindDto::StaticCase,
        PortableApiMemberKindV1::TypeMember => BrowserMemberKindDto::TypeMember,
    }
}

fn project_member_signature(
    image: &PackageCompilerImage,
    entity: &PortableApiEntityRefV1,
    _kind: &PortableApiMemberKindV1,
) -> Option<MemberSignatureViewDto> {
    match entity {
        PortableApiEntityRefV1::Callable(stable_callable) => {
            let callable_id: CallableId = from_stable_callable(stable_callable).ok()?;
            let sig = image.snapshot.callable_signatures().get(&callable_id)?;
            let selector = CallableSelectorDto {
                base: match &callable_id.selector.base {
                    SelectorBase::Named(name) => SelectorBaseDto::Named { name: name.clone() },
                    SelectorBase::Subscript => SelectorBaseDto::Subscript,
                },
                kind: format!("{:?}", callable_id.selector.kind),
                slots: callable_id
                    .selector
                    .slots
                    .iter()
                    .map(|s| match s {
                        SelectorSlot::Positional => SelectorSlotDto::Positional,
                        SelectorSlot::Label(name) => SelectorSlotDto::Label { name: name.clone() },
                    })
                    .collect(),
            };
            let parameters = sig
                .parameters
                .iter()
                .enumerate()
                .map(|(ordinal, p)| CallableParameterViewDto {
                    ordinal,
                    local_name: p.local_name.to_string(),
                    external_label: p.external_label.as_deref().map(str::to_string),
                    rest: format!("{:?}", p.rest),
                    contract: ParameterContractDto::Simple("Fixed".to_string()),
                    declared_type: type_fact_from_option(&image.snapshot.store, p.declared_type.canonical_type()),
                    contract_type: None,
                })
                .collect();
            Some(MemberSignatureViewDto::Callable {
                side: format!("{:?}", callable_id.side),
                selector,
                parameters,
                declared_return: type_fact_from_option(
                    &image.snapshot.store,
                    sig.declared_return.canonical_type(),
                ),
                inferred_return: None,
                return_validation: ReturnValidationDto::Simple("Unchecked".to_string()),
            })
        }
        PortableApiEntityRefV1::Field(stable_field) => {
            let owner = from_stable_declaration(&stable_field.owner).ok()?;
            let side = from_stable_dispatch_side(stable_field.side);
            let field_id = FieldId::new(owner, stable_field.name.clone(), side);
            let field_sig = image.snapshot.field_signatures.get(&field_id)?;
            Some(MemberSignatureViewDto::Field {
                side: format!("{:?}", field_id.side),
                mutable: field_sig.mutable,
                declared_type: type_fact_from_option(
                    &image.snapshot.store,
                    field_sig.declared_type.canonical_type(),
                ),
            })
        }
        _ => None,
    }
}

fn type_fact_from_option(
    store: &telos_semantic::types::store::TypeStore,
    ty: Option<telos_semantic::types::TypeId>,
) -> PublishedTypeFactDto {
    match ty {
        Some(ty_id) => PublishedTypeFactDto::Known {
            display_text: store.format_type(ty_id),
            references: Vec::new(),
            evidence: SignatureEvidenceDto::Declared {
                basis: "SourceAnnotation".to_string(),
            },
        },
        None => PublishedTypeFactDto::Unknown {
            reason: SignatureUnknownReasonDto::UnannotatedDeclaration,
            display_text: None,
            evidence: None,
        },
    }
}
