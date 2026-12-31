use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, OnceLock};

use telos_ast::ast::{Statement, TraitMember};
use telos_modules::ModuleId;
use telos_modules::linker::LinkedProgram;

use crate::associated::{AssociatedFamilyTable, AssociatedSurface, build_associated_surface};
use crate::checker::context::CheckingContext;
use crate::data_semantics::DataSemanticTable;
use crate::db::product::{DataDeclarationProduct, EnumDeclarationProduct, EnumRequirementsProduct, TypeMemberDeclarationProduct};
use crate::declarations::{DeclarationTypeInfo, DeclarationTypeTable, GenericSupertypeTemplate, bootstrap_universe_declarations};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::dispatch::{DispatchSide, SurfaceDispatchResolver};
use crate::enum_requirements::{EnumRequirementTable, check_enum_requirements};
use crate::enum_semantics::{EnumSemanticTable, VariantInfo};
use crate::identity::{CallableId, DeclarationId, WorkspaceId};
use crate::resolver::LinkedTypeResolver;
use crate::session::{SemanticWorkspaceSession, canonical_universe_linked_program, implementation_owner, ready_kind_for_predeclaration};
use crate::signature::CallableSignatureTable;
use crate::types::annotation::TypeResolver;
use crate::types::id::KindId;
use crate::types::native::register_native_surfaces;
use crate::types::parameter::{GenericBinderHeader, TypeParameterData, TypeParameterOwner};
use crate::types::relation::MapTypeHierarchy;
use crate::types::store::TypeStore;
use crate::types::type_member::TypeMemberDeclarationId;

/// Process-shared, precomputed semantic products derived from the canonical Universe source.
///
/// Constructed at most once per process and reused across all workspace sessions,
/// eliminating repeated cold Universe semantic analysis.
#[derive(Clone, Debug)]
pub struct CanonicalUniverseSemanticBaseline {
    pub(crate) provider: telos_modules::UniverseSourceProvider,
    pub(crate) linked: Arc<LinkedProgram>,
    pub(crate) store: TypeStore,
    pub(crate) base_declarations: DeclarationTypeTable,
    pub(crate) base_hierarchy: MapTypeHierarchy,
    pub(crate) base_dispatch: SurfaceDispatchResolver,
    pub(crate) base_callable_signatures: CallableSignatureTable,
    pub(crate) base_callable_contract_fingerprints: Arc<BTreeMap<CallableId, crate::db::fingerprint::BaselineCallableContractFingerprintProof>>,
    pub(crate) base_data_semantics: DataSemanticTable,
    pub(crate) base_data_products: Vec<Arc<DataDeclarationProduct>>,
    pub(crate) base_enum_semantics: EnumSemanticTable,
    pub(crate) base_enum_products: Vec<Arc<EnumDeclarationProduct>>,
    pub(crate) base_associated_surfaces: AssociatedFamilyTable,
    pub(crate) base_associated_surface_products: Vec<Arc<AssociatedSurface>>,
    pub(crate) base_type_member_declarations: BTreeMap<TypeMemberDeclarationId, Arc<TypeMemberDeclarationProduct>>,
    pub(crate) base_type_member_products: Vec<Arc<TypeMemberDeclarationProduct>>,
    /// Universe type members whose signatures could not be checked before the
    /// canonical aliases they name are lowered; the session completes them on
    /// its first update.
    pub(crate) canonical_pending_type_members: BTreeMap<TypeMemberDeclarationId, (ModuleId, telos_ast::ast::TypeMemberDef)>,
    pub(crate) base_enum_requirements: EnumRequirementTable,
    pub(crate) base_class_instantiation: crate::class_instantiation::ClassInstantiationTable,
    pub(crate) base_enum_requirement_products: Vec<(DeclarationId, Arc<EnumRequirementsProduct>)>,
    pub(crate) canonical_alias_sources: BTreeMap<DeclarationId, (ModuleId, telos_ast::ast::TypeAliasDef)>,
    pub(crate) canonical_native_diagnostics: BTreeMap<ModuleId, Vec<SemanticDiagnostic>>,
}

static CANONICAL_UNIVERSE_SEMANTIC_BASELINE: OnceLock<CanonicalUniverseSemanticBaseline> = OnceLock::new();

fn canonical_source_class_supertype_template(
    store: &mut TypeStore,
    base_declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    declaration: &DeclarationId,
    class_def: &telos_ast::ast::ClassDef,
    superclass: &DeclarationId,
) -> Option<GenericSupertypeTemplate> {
    let annotation = class_def.superclass.as_ref()?;
    let type_params_map = if let Some(sig) = base_declarations.get(declaration).and_then(|info| info.generic_signature.as_ref()) {
        let mut map = std::collections::HashMap::new();
        for &param_id in sig.parameters.iter() {
            let name = store.type_parameter(param_id).name.to_string();
            let binding = crate::types::annotation::type_level_binding_for_parameter(store, param_id);
            map.insert(name, binding);
        }
        map
    } else {
        std::collections::HashMap::new()
    };
    let scoped_resolver = crate::types::annotation::ScopedTypeResolver {
        parent: resolver,
        type_parameters: type_params_map,
    };
    let formation_site = crate::types::annotation::TypeFormationSite::member(declaration.module.clone(), declaration.clone(), DispatchSide::Instance);
    let mut diags = Vec::new();
    let super_ty = match crate::types::annotation::resolve_type_form(store, base_declarations, &scoped_resolver, &formation_site, annotation, &mut diags) {
        crate::types::annotation::TypeFormResolution::Ready(ty) if store.kind_of(ty) == KindId::TYPE => ty,
        _ if matches!(&annotation.expr, telos_ast::ast::TypeAnnotationExpr::Reference(_)) => {
            // Preserve the narrow native-meta prelude fallback for bare
            // nominal edges (`Value is Any`, `Object is Any`) whose root may
            // not be exposed as an explicit import in the linked program.
            store.nominal_type(superclass.clone())
        }
        other => {
            panic!("canonical Universe class {declaration:?} has unresolvable superclass template {annotation:?}: {other:?} (diags: {diags:?})");
        }
    };
    Some(GenericSupertypeTemplate::from_type(store, declaration.clone(), super_ty))
}

/// Returns the process-shared canonical semantic Universe baseline, building it on first access.
pub fn canonical_universe_semantic_baseline() -> &'static CanonicalUniverseSemanticBaseline {
    CANONICAL_UNIVERSE_SEMANTIC_BASELINE.get_or_init(|| {
        #[cfg(any(test, feature = "test-timings"))]
        crate::instrumentation::record_baseline_build();
        #[cfg(feature = "perf-observability")]
        {
            let perf = telos_observability::PerfContext::current_thread();
            if perf.collects_details() {
                return perf.with_span(telos_observability::PerfPhase::CanonicalUniverseBaselineBuild, |_| {
                    CanonicalUniverseSemanticBaseline::build_with_provider(telos_modules::UniverseSourceProvider::new())
                });
            }
        }
        CanonicalUniverseSemanticBaseline::build_with_provider(telos_modules::UniverseSourceProvider::new())
    })
}

impl CanonicalUniverseSemanticBaseline {
    /// Builds a new baseline for the default canonical Universe provider.
    pub fn build() -> Self {
        Self::build_with_provider(telos_modules::UniverseSourceProvider::new())
    }

    /// Builds a baseline for the given provider.
    #[allow(deprecated)]
    pub fn build_with_provider(provider: telos_modules::UniverseSourceProvider) -> Self {
        Self::build_with_store(provider, TypeStore::new())
    }

    /// Rebuilds source-owned bootstrap tables in an existing, compatible arena.
    /// Retained query products keep their original type indices; bootstrap
    /// declarations are derived from the current provider rather than the prior.
    #[allow(deprecated)]
    pub(crate) fn build_with_store(provider: telos_modules::UniverseSourceProvider, mut store: TypeStore) -> Self {
        let mut base_declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);

        // `Some`, `None`, `True`, and `False` are runtime support classes for the canonical
        // Option and Bool enums rather than exported class bindings. They still need
        // declaration-backed forms so superclass checks can report the
        // canonical sealed-inheritance diagnostic without making `None` or `False` a
        // value binding in expression resolution.
        for key in [
            telos_native_meta::UniverseKey::Some,
            telos_native_meta::UniverseKey::None,
            telos_native_meta::UniverseKey::True,
            telos_native_meta::UniverseKey::False,
        ] {
            let declaration = crate::core_surface::universe_declaration(key);
            let form = store.nominal_type(declaration.clone());
            let class_object_type = store.class_object_type(declaration.clone());
            base_declarations.replace_authoritative(DeclarationTypeInfo {
                declaration,
                form,
                class_object_type: Some(class_object_type),
                kind: KindId::TYPE,
                binding: crate::declarations::DeclarationTypeBinding::ordinary(),
                generic_binder_header: None,
                generic_signature: None,
                supertype_template: None,
            });
        }

        let mut base_hierarchy = MapTypeHierarchy::new();
        for relation in telos_native_meta::UNIVERSE_CLASS_RELATIONS {
            let declaration = crate::core_surface::universe_declaration(relation.class);
            base_hierarchy.insert_inheritance_policy(declaration.clone(), crate::types::relation::ClassInheritancePolicy::default());
            if let Some(superclass) = relation.superclass {
                base_hierarchy.insert(declaration, crate::core_surface::universe_declaration(superclass));
            }
        }

        let mut base_dispatch = SurfaceDispatchResolver::new();
        let mut known_declarations: HashSet<DeclarationId> = base_declarations.iter().map(|(decl_id, _)| decl_id.clone()).collect();
        known_declarations.extend(base_declarations.intrinsic_static_domain_declarations().cloned());
        for kind in [
            crate::checker::proof_predicate::ProofPredicateKind::Equivalent,
            crate::checker::proof_predicate::ProofPredicateKind::Subtype,
            crate::checker::proof_predicate::ProofPredicateKind::Conforms,
        ] {
            known_declarations.insert(crate::checker::proof_predicate::proof_predicate_declaration(kind));
        }
        let canonical_linked = canonical_universe_linked_program(&provider);
        let resolver = LinkedTypeResolver::new(canonical_linked.clone(), known_declarations, ModuleId::universe_root());
        let native_report = register_native_surfaces(&mut store, &base_declarations, &resolver, &ModuleId::universe_root(), &mut base_dispatch)
            .expect("canonical native surface must import during semantic bootstrap");
        crate::checker::context::ensure_core_object_type_tests(&mut store, &base_declarations, &mut base_dispatch);

        let mut base_callable_signatures = CallableSignatureTable::new();
        for (_, signature) in native_report.callable_signatures {
            base_callable_signatures.insert(signature);
        }

        let mut base_data_semantics = DataSemanticTable::new();
        let mut base_data_products = Vec::new();
        let mut base_enum_semantics = EnumSemanticTable::new();
        let mut base_enum_products = Vec::new();
        let mut base_associated_surfaces = AssociatedFamilyTable::new();
        let mut base_associated_surface_products = Vec::new();
        let mut base_enum_requirements = EnumRequirementTable::new();
        let mut base_enum_requirement_products = Vec::new();

        let mut canonical_alias_sources = BTreeMap::new();

        // Canonical source enums and data are not native-meta classes. Add their
        // declaration forms before constructing the linked resolver so
        // source users can resolve them through the same
        // core identity path as native declarations.
        for node in provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = telos_modules::ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
            // Phase 1: publish structural data/enum products for the complete
            // module before resolving any inherent impl target in that module.
            for stmt in &parsed.program.statements {
                if let Statement::Protocol(protocol_def) = stmt {
                    let declaration = DeclarationId::new(module_id.clone(), protocol_def.name.clone().into());
                    canonical_alias_sources.insert(declaration, (module_id.clone(), protocol_def.to_type_alias_def()));
                    continue;
                }
                if let Statement::TypeAlias(alias) | Statement::TypeDefinition(alias) = stmt {
                    if matches!(alias.body, telos_ast::ast::StaticDefinitionBody::Intrinsic { .. }) {
                        let decl_id = DeclarationId::new(module_id.clone(), alias.name.clone().into());
                        if base_declarations.get(&decl_id).is_some() || base_declarations.is_intrinsic_static_domain(&decl_id) {
                            continue;
                        }
                        let generic_parameters = alias.generic_parameters();
                        let mut parameter_ids = Vec::new();
                        let mut parameter_kinds = Vec::new();
                        let mut parameter_modes = Vec::new();
                        for (index, parameter) in generic_parameters.iter().enumerate() {
                            let Some((kind, value_classifier)) = ready_kind_for_predeclaration(&mut store, parameter) else {
                                parameter_ids.clear();
                                break;
                            };
                            let mode = match parameter.mode {
                                None => crate::types::parameter::GenericParameterMode::Single,
                                Some(telos_ast::ast::ExpansionMode::Positional) => crate::types::parameter::GenericParameterMode::PositionalPack,
                                Some(telos_ast::ast::ExpansionMode::Labeled) => crate::types::parameter::GenericParameterMode::LabeledPack,
                                Some(telos_ast::ast::ExpansionMode::Complete) => crate::types::parameter::GenericParameterMode::CompletePack,
                            };
                            let parameter_id = store.intern_type_parameter(
                                TypeParameterData::new(TypeParameterOwner::Declaration(decl_id.clone()), index as u32, parameter.name.clone(), kind)
                                    .with_optional_value_classifier(value_classifier)
                                    .with_mode(mode),
                            );
                            parameter_ids.push(parameter_id);
                            parameter_kinds.push(kind);
                            parameter_modes.push(mode);
                        }
                        if parameter_ids.len() != generic_parameters.len() {
                            continue;
                        }
                        let result_kind = alias.result_domain.as_ref().map_or(KindId::TYPE, |syntax| {
                            match crate::types::annotation::resolve_kind_syntax(&mut store, syntax) {
                                crate::types::annotation::KindResolution::Ready(kind) => kind,
                                _ => KindId::TYPE,
                            }
                        });
                        let (form, kind, generic_signature) = if parameter_ids.is_empty() {
                            (store.nominal_form(decl_id.clone(), result_kind), result_kind, None)
                        } else {
                            let kind = store.arrow_kind_for_parameters(&parameter_ids, result_kind);
                            let form = store.nominal_form(decl_id.clone(), kind);
                            let signature = crate::types::parameter::GenericSignature::new(
                                TypeParameterOwner::Declaration(decl_id.clone()),
                                parameter_ids.into_boxed_slice(),
                            )
                            .with_parameter_metadata(
                                parameter_kinds.clone().into_boxed_slice(),
                                vec![crate::types::variance::Variance::Invariant; parameter_kinds.len()].into_boxed_slice(),
                            )
                            .with_parameter_modes(parameter_modes.into_boxed_slice());
                            (form, kind, Some(signature))
                        };
                        base_declarations.replace_authoritative(DeclarationTypeInfo {
                            declaration: decl_id,
                            form,
                            class_object_type: None,
                            kind,
                            binding: crate::declarations::DeclarationTypeBinding::ordinary(),
                            generic_binder_header: generic_signature
                                .as_ref()
                                .map(|signature| GenericBinderHeader::from_signature(&store, signature)),
                            generic_signature,
                            supertype_template: None,
                        });
                        continue;
                    }
                    let declaration = DeclarationId::new(module_id.clone(), alias.name.clone().into());
                    canonical_alias_sources.insert(declaration, (module_id.clone(), alias.clone()));
                    continue;
                }
                if let telos_ast::ast::Statement::Data(data_def) = stmt {
                    let decl_id = DeclarationId::new(module_id.clone(), data_def.name.clone().into());
                    if !data_def.domain_facade {
                        base_declarations.register_algebraic_static_capability(
                            decl_id.clone(),
                            if data_def.is_const {
                                crate::algebraic_semantics::AlgebraicStaticCapability::DeclaredConst
                            } else {
                                crate::algebraic_semantics::AlgebraicStaticCapability::RuntimeOnly
                            },
                        );
                    }
                    if base_declarations.get(&decl_id).is_some() || base_declarations.is_intrinsic_static_domain(&decl_id) {
                        continue;
                    }
                    let mut parameter_ids = Vec::new();
                    let mut parameter_kinds = Vec::new();
                    let mut parameter_modes = Vec::new();
                    for (index, parameter) in data_def.generic_parameters.iter().enumerate() {
                        let Some((kind, value_classifier)) = ready_kind_for_predeclaration(&mut store, parameter) else {
                            parameter_ids.clear();
                            break;
                        };
                        let mode = match parameter.mode {
                            None => crate::types::parameter::GenericParameterMode::Single,
                            Some(telos_ast::ast::ExpansionMode::Positional) => crate::types::parameter::GenericParameterMode::PositionalPack,
                            Some(telos_ast::ast::ExpansionMode::Labeled) => crate::types::parameter::GenericParameterMode::LabeledPack,
                            Some(telos_ast::ast::ExpansionMode::Complete) => crate::types::parameter::GenericParameterMode::CompletePack,
                        };
                        let parameter_id = store.intern_type_parameter(
                            TypeParameterData::new(TypeParameterOwner::Declaration(decl_id.clone()), index as u32, parameter.name.clone(), kind)
                                .with_optional_value_classifier(value_classifier)
                                .with_mode(mode),
                        );
                        parameter_ids.push(parameter_id);
                        parameter_kinds.push(kind);
                        parameter_modes.push(mode);
                    }

                    if parameter_ids.len() != data_def.generic_parameters.len() {
                        continue;
                    }

                    let result_kind = if data_def.domain_facade {
                        let domain = store.nominal_static_domain(decl_id.clone());
                        store.static_domain_kind(domain)
                    } else {
                        KindId::TYPE
                    };
                    let (form, kind, generic_signature) = if parameter_ids.is_empty() {
                        (store.nominal_form(decl_id.clone(), result_kind), result_kind, None)
                    } else {
                        let kind = store.arrow_kind_for_parameters(&parameter_ids, result_kind);
                        let form = store.nominal_form(decl_id.clone(), kind);
                        let signature =
                            crate::types::parameter::GenericSignature::new(TypeParameterOwner::Declaration(decl_id.clone()), parameter_ids.into_boxed_slice())
                                .with_parameter_metadata(
                                    parameter_kinds.clone().into_boxed_slice(),
                                    vec![crate::types::variance::Variance::Invariant; parameter_kinds.len()].into_boxed_slice(),
                                )
                                .with_parameter_modes(parameter_modes.into_boxed_slice());
                        (form, kind, Some(signature))
                    };

                    base_declarations.replace_authoritative(DeclarationTypeInfo {
                        declaration: decl_id.clone(),
                        form,
                        class_object_type: Some(store.class_object_type(decl_id.clone())),
                        kind,
                        binding: crate::declarations::DeclarationTypeBinding::ordinary(),
                        generic_binder_header: generic_signature
                            .as_ref()
                            .map(|signature| GenericBinderHeader::from_signature(&store, signature)),
                        generic_signature,
                        supertype_template: None,
                    });
                    let super_key = if data_def.is_sum() {
                        telos_native_meta::UniverseKey::SumData
                    } else {
                        telos_native_meta::UniverseKey::Data
                    };
                    base_hierarchy.insert(decl_id.clone(), crate::core_surface::universe_declaration(super_key));
                    base_hierarchy.insert_inheritance_policy(decl_id, crate::types::relation::ClassInheritancePolicy::default());
                }
            }
        }

        // Rebuild the resolver after source-owned enum/data forms have been
        // predeclared. The initial native registration only needs the
        // declaration set available from the native/source bootstrap; source
        // products must see the complete canonical declaration universe.
        let mut known_declarations: HashSet<DeclarationId> = base_declarations.iter().map(|(decl_id, _)| decl_id.clone()).collect();
        known_declarations.extend(base_declarations.intrinsic_static_domain_declarations().cloned());
        known_declarations.extend(canonical_alias_sources.keys().cloned());
        for kind in [
            crate::checker::proof_predicate::ProofPredicateKind::Equivalent,
            crate::checker::proof_predicate::ProofPredicateKind::Subtype,
            crate::checker::proof_predicate::ProofPredicateKind::Conforms,
        ] {
            known_declarations.insert(crate::checker::proof_predicate::proof_predicate_declaration(kind));
        }
        let mut trait_associated_types: BTreeMap<DeclarationId, BTreeMap<String, crate::traits::AssociatedTypeRequirementId>> = BTreeMap::new();
        for node in provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = telos_modules::ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
            for stmt in &parsed.program.statements {
                let Statement::Trait(trait_def) = stmt else { continue };
                let declaration = DeclarationId::new(module_id.clone(), trait_def.name.clone().into());
                known_declarations.insert(declaration.clone());
                let mut associated_index = 0u32;
                for member in &trait_def.members {
                    if let TraitMember::AssociatedType(associated) = member {
                        trait_associated_types.entry(declaration.clone()).or_default().insert(
                            associated.name.clone(),
                            crate::traits::AssociatedTypeRequirementId::new(declaration.clone(), associated_index),
                        );
                        associated_index += 1;
                    }
                }
            }
        }
        let mut resolver = LinkedTypeResolver::new(canonical_linked.clone(), known_declarations, ModuleId::universe_root())
            .with_trait_associated_types(Arc::new(trait_associated_types.clone()));
        {
            let mut supertrait_edges: Vec<(DeclarationId, DeclarationId)> = Vec::new();
            for node in provider.nodes() {
                let path = telos_modules::ModulePath::from_components(
                    node.path
                        .iter()
                        .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                        .collect::<Vec<_>>(),
                );
                let module_id = telos_modules::ModuleId::universe(path);
                let parsed = provider
                    .load_parsed(&module_id)
                    .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
                for stmt in &parsed.program.statements {
                    let Statement::Trait(trait_def) = stmt else { continue };
                    let decl = DeclarationId::new(module_id.clone(), trait_def.name.clone().into());
                    for supertrait in &trait_def.supertraits {
                        if let Some(symbol) = supertrait.trait_type.origin_symbol_ref() {
                            let members = symbol.members.iter().map(|m| m.name.clone()).collect::<Vec<_>>();
                            if let Some(super_decl) = resolver.resolve_trait_name(&module_id, &symbol.root, &members) {
                                supertrait_edges.push((decl.clone(), super_decl));
                            }
                        }
                    }
                }
            }
            for _ in 0..supertrait_edges.len() {
                let mut changed = false;
                for (sub_decl, super_decl) in &supertrait_edges {
                    let Some(super_assoc) = trait_associated_types.get(super_decl).cloned() else {
                        continue;
                    };
                    let sub_assoc = trait_associated_types.entry(sub_decl.clone()).or_default();
                    for (name, req) in super_assoc {
                        if let std::collections::btree_map::Entry::Vacant(e) = sub_assoc.entry(name) {
                            e.insert(req);
                            changed = true;
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
            resolver = resolver.with_trait_associated_types(Arc::new(trait_associated_types.clone()));
        }

        // Universe source owns class inheritance. Native metadata contributes
        // implementation attachment and native-only relations; add each
        // source-authored class edge from the same canonical resolver used by
        // workspace HierarchyEdge queries before publishing inherited class
        // Resolve source generic where-clause headers BEFORE superclass
        // template resolution, so applied and associated-projection parents
        // (e.g. `SequentialIter<S> is IndexedCursor<S, <S as SequentialSource>::Element>
        // where S |= SequentialSource`) see finalized declaration-owned binders.
        for node in provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = telos_modules::ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
            for stmt in &parsed.program.statements {
                let Statement::Class(class_def) = stmt else { continue };
                let declaration = DeclarationId::new(module_id.clone(), class_def.name.clone().into());
                if !class_def.generic_parameters.is_empty() && class_def.where_clause.is_some() {
                    if let Some(mut info) = base_declarations.get(&declaration).cloned() {
                        let formation_site =
                            crate::types::annotation::TypeFormationSite::member(module_id.clone(), declaration.clone(), DispatchSide::Instance);
                        let mut header_diags = Vec::new();
                        if let crate::types::annotation::TypeFormationOutcome::Ready(signature) = crate::types::annotation::resolve_generic_signature(
                            &mut store,
                            &base_declarations,
                            &resolver,
                            &formation_site,
                            TypeParameterOwner::Declaration(declaration.clone()),
                            crate::types::annotation::GenericBinderSite::NominalDeclaration,
                            &class_def.generic_parameters,
                            class_def.where_clause.as_ref(),
                            &mut header_diags,
                        ) {
                            info.generic_binder_header = Some(GenericBinderHeader::from_signature(&store, &signature));
                            info.generic_signature = Some(signature);
                            base_declarations.replace_authoritative(info);
                        }
                    }
                }
            }
        }

        // Preserve canonical superclass hierarchy edges and generic supertype
        // templates (including applied generic parents and projected associated
        // types) for declarations owned by the native core surface.
        for node in provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = telos_modules::ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
            for stmt in &parsed.program.statements {
                let Statement::Class(class_def) = stmt else { continue };
                let Some(declaration) = base_declarations
                    .iter()
                    .find_map(|(declaration, _)| (declaration.module == module_id && declaration.name.as_ref() == class_def.name).then(|| declaration.clone()))
                else {
                    // Source-only classes in a private Universe provider are
                    // discovered by the workspace update. This baseline pass
                    // enriches only declarations owned by the native core
                    // surface with canonical superclass authority.
                    continue;
                };
                base_hierarchy.insert_inheritance_policy(
                    declaration.clone(),
                    crate::types::relation::ClassInheritancePolicy {
                        is_base: class_def.is_base,
                        is_sealed: class_def.is_sealed,
                    },
                );
                let (resolved_super_decl, _) = crate::checker::context::resolve_source_class_superclass(&declaration, class_def, &resolver);
                let source_super_decl = resolved_super_decl.or_else(|| {
                    // A few runtime-owned source classes spell a parent that
                    // is also represented by an exact native-meta edge. The
                    // canonical linked program may not expose that implicit
                    // prelude name as an import; accept it only when the
                    // existing edge exactly matches the source name's
                    // canonical Universe identity.
                    let super_ref = class_def.superclass_ref()?;
                    let key = telos_native_meta::UniverseKey::from_name(&super_ref.root)?;
                    let expected = crate::core_surface::universe_declaration(key);
                    (base_hierarchy.superclasses.get(&declaration) == Some(&expected)).then_some(expected)
                });
                if class_def.superclass.is_some() && source_super_decl.is_none() {
                    panic!(
                        "could not resolve canonical Universe superclass for {declaration:?}: {:?}",
                        class_def.superclass
                    );
                }
                if let Some(super_decl) = source_super_decl.as_ref() {
                    base_hierarchy.insert(declaration.clone(), super_decl.clone());
                }
                if let Some(super_decl) = source_super_decl.as_ref()
                    && let Some(template) =
                        canonical_source_class_supertype_template(&mut store, &base_declarations, &resolver, &declaration, class_def, super_decl)
                {
                    let mut info = base_declarations
                        .get(&declaration)
                        .cloned()
                        .unwrap_or_else(|| panic!("canonical Universe declaration form is missing for {declaration:?}"));
                    info.supertype_template = Some(template.clone());
                    base_declarations.replace_authoritative(info);
                    base_hierarchy.insert_template(template);
                }
            }
        }

        for node in provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = telos_modules::ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
            for stmt in &parsed.program.statements {
                if let telos_ast::ast::Statement::Data(data_def) = stmt {
                    let decl_id = DeclarationId::new(module_id.clone(), data_def.name.clone().into());
                    if data_def.is_sum() {
                        let Some(enum_product) =
                            crate::checker::enum_declaration::build_enum_semantics(&decl_id, data_def, &mut store, &base_declarations, &resolver, &module_id)
                        else {
                            continue;
                        };
                        base_enum_semantics.insert_enum(enum_product.info.clone());
                        for v in enum_product.variants.iter() {
                            base_enum_semantics.insert_variant(v.clone());
                        }
                        // Variant identities must be present before member
                        // shells are admitted, so a colliding type member
                        // cannot temporarily become callable authority.
                        let variants = data_def
                            .cases()
                            .unwrap_or_default()
                            .iter()
                            .map(|variant| crate::identity::VariantId::new(decl_id.clone(), telos_ast::selector::selector_from_variant(variant)))
                            .collect::<Vec<_>>();
                        let (assoc_surface, _diags) = build_associated_surface(
                            &decl_id,
                            Some(&variants),
                            &HashSet::new(),
                            &HashSet::new(),
                            &module_id,
                            Some(crate::diagnostic::SemanticSourceSpan::new(module_id.clone(), data_def.range)),
                        );
                        base_associated_surfaces.insert(decl_id.clone(), assoc_surface);
                        base_enum_products.push(Arc::new(enum_product));
                    } else {
                        let Some(data_product) =
                            crate::checker::data_declaration::build_data_semantics(&decl_id, data_def, &mut store, &base_declarations, &resolver, &module_id)
                        else {
                            continue;
                        };
                        base_data_semantics.insert_data(data_product.info.clone());
                        base_data_products.push(Arc::new(data_product));

                        let assoc_surface = crate::associated::build_data_associated_surface(&decl_id);
                        base_associated_surfaces.insert(decl_id.clone(), assoc_surface.clone());
                        base_associated_surface_products.push(assoc_surface);
                    }
                }
            }
        }

        // Publish structural declarations to the type resolver before forming
        // impl heads, including const singleton arguments from other modules.
        // Attaching tables to the checker alone does not make them available
        // to annotation formation through the linked resolver.
        resolver.update_enum_semantics(&base_enum_semantics);
        resolver.update_data_semantics(&base_data_semantics);

        // Collect the entire associated namespace before checking member
        // signatures. Shells identify declarations but do not certify their
        // domains; unresolved products remain pending for session acquisition.
        let mut member_inputs = Vec::new();
        let mut base_type_member_shells = BTreeMap::<DeclarationId, Vec<crate::associated::AssociatedMemberShell>>::new();
        for node in provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = telos_modules::ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
            for stmt in &parsed.program.statements {
                let (owner, definitions) = match stmt {
                    telos_ast::ast::Statement::Class(class_def) => (
                        Some(DeclarationId::new(module_id.clone(), class_def.name.clone().into())),
                        class_def
                            .members
                            .iter()
                            .filter_map(|member| match member {
                                telos_ast::ast::ClassMember::TypeMember(definition) => Some(definition),
                                _ => None,
                            })
                            .collect::<Vec<_>>(),
                    ),
                    telos_ast::ast::Statement::Impl(impl_def) if matches!(impl_def.kind, telos_ast::ast::ImplKind::Inherent) => (
                        implementation_owner(&module_id, impl_def, &resolver, &base_declarations, &store),
                        impl_def
                            .members
                            .iter()
                            .filter_map(|member| match member {
                                telos_ast::ast::ImplMember::TypeMember(definition) => Some(definition),
                                _ => None,
                            })
                            .collect::<Vec<_>>(),
                    ),
                    _ => continue,
                };
                let Some(owner) = owner else { continue };
                for definition in definitions {
                    let selector = crate::types::type_member::TypeMemberSelector::from_syntax(&definition.selector);
                    let member_id = crate::types::type_member::TypeMemberDeclarationId::new(owner.clone(), selector.clone());
                    let base = match &selector {
                        crate::types::type_member::TypeMemberSelector::Named(name) => telos_common::selector::SelectorBase::Named(name.to_string()),
                        crate::types::type_member::TypeMemberSelector::Subscript => telos_common::selector::SelectorBase::Subscript,
                    };
                    let kind = if base_declarations
                        .intrinsic_type_owner(&owner)
                        .and_then(|owner| crate::types::type_member::lookup_intrinsic_type_operation(owner, &selector))
                        .is_some()
                    {
                        crate::associated::AssociatedFamilyKind::IntrinsicTypeMember
                    } else {
                        crate::associated::AssociatedFamilyKind::TypeMember
                    };
                    base_type_member_shells
                        .entry(owner.clone())
                        .or_default()
                        .push(crate::associated::AssociatedMemberShell {
                            base,
                            kind,
                            member: crate::associated::AssociatedMemberId::TypeMember(member_id),
                            module: module_id.clone(),
                            source_range: definition.range,
                        });
                    member_inputs.push((owner.clone(), module_id.clone(), definition.clone()));
                }
            }
        }
        for (owner, shells) in &base_type_member_shells {
            let base = base_associated_surfaces
                .surfaces
                .get(owner)
                .cloned()
                .unwrap_or_else(|| Arc::new(crate::associated::AssociatedSurface::new(owner.clone())));
            let (surface, _diags) =
                crate::associated::extend_associated_surface_with_shells(owner, base, shells, &HashSet::new(), &HashSet::new(), &owner.module);
            base_associated_surfaces.insert(owner.clone(), surface);
        }
        let mut base_type_member_declarations = BTreeMap::new();
        let mut base_type_member_products = Vec::new();
        let mut canonical_pending_type_members = BTreeMap::new();
        let empty_member_index = crate::parent_map::ParentMap::default();
        resolver.update_associated_type_members(&base_associated_surfaces, &empty_member_index);
        let mut pending = member_inputs;
        while !pending.is_empty() {
            let mut waiting = Vec::new();
            let mut ready = Vec::new();
            for (owner, module_id, definition) in pending {
                let (product, _diags) = crate::checker::type_member_declaration::build_type_member_declaration(
                    &mut store,
                    &owner,
                    &definition,
                    &base_declarations,
                    &resolver,
                    &module_id,
                );
                if let Some(product) = product {
                    ready.push(Arc::new(product));
                } else {
                    waiting.push((owner, module_id, definition));
                }
            }
            if ready.is_empty() {
                for (owner, module_id, definition) in waiting {
                    let id = crate::types::type_member::TypeMemberDeclarationId::new(
                        owner,
                        crate::types::type_member::TypeMemberSelector::from_syntax(&definition.selector),
                    );
                    canonical_pending_type_members.insert(id, (module_id, definition));
                }
                break;
            }
            for product in ready {
                base_type_member_declarations.insert(product.id.clone(), product.clone());
                base_type_member_products.push(product);
            }
            let ready_index = base_type_member_declarations
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<crate::parent_map::ParentMap<_, _>>();
            resolver.update_associated_type_members(&base_associated_surfaces, &ready_index);
            pending = waiting;
        }
        let base_type_member_declarations_index = base_type_member_declarations
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<crate::parent_map::ParentMap<_, _>>();
        resolver.update_associated_type_members(&base_associated_surfaces, &base_type_member_declarations_index);
        // Publish source-authored class members into the reusable baseline.
        // Native metadata remains authoritative for colliding native members;
        // source-only members (including generic iterator constructors) are
        // added to the same declaration surface consumed by user analysis.
        let mut canonical_native_diagnostics: BTreeMap<ModuleId, Vec<SemanticDiagnostic>> = BTreeMap::new();
        for node in provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = telos_modules::ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
            for stmt in &parsed.program.statements {
                let Statement::Class(class_def) = stmt else { continue };
                let declaration = DeclarationId::new(module_id.clone(), class_def.name.clone().into());
                let mut context =
                    CheckingContext::new_with_dispatch_ref(&mut store, &base_hierarchy, &resolver, &base_declarations, &base_dispatch, module_id.clone());
                let (source_surface, source_signatures) = crate::checker::declaration::build_declared_class_surface(&mut context, class_def);
                drop(context);
                let mut merged = base_dispatch
                    .surface(&declaration)
                    .cloned()
                    .unwrap_or_else(|| crate::surface::DeclarationSurface::new(Some(declaration.clone())));
                for side in [DispatchSide::Instance, DispatchSide::Class] {
                    let source_side = source_surface.surface(side);
                    for (name, ty) in &source_side.fields {
                        if !merged.surface(side).fields.contains_key(name) {
                            merged.add_field_with_visibility(
                                side,
                                name.clone(),
                                ty.clone(),
                                *source_side.field_visibility.get(name).unwrap_or(&crate::surface::MemberVisibility::Public),
                            );
                        }
                    }
                    for (selector, signature) in &source_side.callable_signatures {
                        let replace_existing = merged.surface(side).get_callable(selector).is_none_or(|existing| {
                            (!existing.return_type.is_known() || existing.parameters.iter().any(|p| !p.ty.is_known()))
                                && (signature.return_type.is_known() || signature.parameters.iter().any(|p| p.ty.is_known()))
                        });
                        if replace_existing {
                            merged.add_callable_with_visibility(
                                side,
                                signature.clone(),
                                *source_side
                                    .callable_visibility
                                    .get(selector)
                                    .unwrap_or(&crate::surface::MemberVisibility::Public),
                            );
                        }
                    }
                }
                for mut signature in source_signatures.into_values() {
                    if signature.implementation == telos_common::modifier::ImplementationKind::Native {
                        let range = signature.source.as_ref().map(|source| source.range).unwrap_or(class_def.range);
                        let native = base_callable_signatures.get(&signature.callable);
                        let typed_arm = match native {
                            None => crate::types::native::bind_native_typed_arm(&mut store, &base_declarations, &signature),
                            Some(_) => Ok(None),
                        };
                        let mismatch = match native {
                            None if !matches!(typed_arm, Ok(None)) => match typed_arm {
                                // The arm's own row supplies its effect and
                                // flow contract; nothing is inherited from a
                                // broader sibling.
                                Ok(Some(record)) => {
                                    signature.native_id = Some(record.id());
                                    signature.effects = record.effects();
                                    signature.raises = record.raises();
                                    signature.flow = record.flow();
                                    signature.lifecycle = record.lifecycle();
                                    None
                                }
                                Ok(None) => None,
                                Err(reason) => Some(reason),
                            },
                            None => {
                                let abi_erased = telos_native_surface::NATIVE_SURFACES
                                    .iter()
                                    .filter(|record| {
                                        record.surface.signature_mode == telos_native_meta::NativeSignatureMode::AbiErased
                                            && crate::core_surface::universe_declaration(record.owner()) == signature.owner
                                            && record.selector() == signature.selector.encode()
                                            && match record.side() {
                                                telos_native_meta::NativeDispatch::Instance => signature.side == DispatchSide::Instance,
                                                telos_native_meta::NativeDispatch::Class => signature.side == DispatchSide::Class,
                                            }
                                    })
                                    .collect::<Vec<_>>();
                                match abi_erased.as_slice() {
                                    [record] => {
                                        let visibility = source_surface
                                            .surface(signature.side)
                                            .callable_visibility
                                            .get(&signature.selector)
                                            .copied()
                                            .unwrap_or(crate::surface::MemberVisibility::Public);
                                        match crate::impls::abi_erased_native_source_anchor_error(
                                            &store,
                                            &signature.owner,
                                            signature.side,
                                            visibility,
                                            &signature,
                                            record,
                                        ) {
                                            Some(reason) => Some(reason),
                                            None => {
                                                signature.native_id = Some(record.id());
                                                signature.effects = record.effects();
                                                signature.raises = record.raises();
                                                signature.flow = record.flow();
                                                signature.lifecycle = record.lifecycle();
                                                None
                                            }
                                        }
                                    }
                                    [] => Some("canonical native signature is missing".to_string()),
                                    _ => Some("ABI-erased source anchor is ambiguous".to_string()),
                                }
                            }
                            Some(native) if native.implementation != telos_common::modifier::ImplementationKind::Native => {
                                Some("canonical implementation category is not native".to_string())
                            }
                            Some(native) => {
                                let mismatch = signature.native_contract_mismatch_with_store(native, Some(&store));
                                if mismatch.is_none() {
                                    signature.native_id = native.native_id;
                                    signature.effects = native.effects;
                                    signature.raises = native.raises;
                                    signature.flow = native.flow;
                                    signature.lifecycle = native.lifecycle;
                                }
                                mismatch
                            }
                        };
                        if let Some(reason) = mismatch {
                            canonical_native_diagnostics
                                .entry(module_id.clone())
                                .or_default()
                                .push(SemanticDiagnostic::error_in(
                                    module_id.clone(),
                                    DiagnosticCode::NativeSignatureMismatch,
                                    format!(
                                        "native.signature_mismatch: {}::{} ({reason})",
                                        signature.owner.name,
                                        signature.selector.encode()
                                    ),
                                    range,
                                ));
                        }
                    }
                    let replace_existing = base_callable_signatures
                        .get(&signature.callable)
                        .is_none_or(|existing| !existing.is_complete() && signature.is_complete());
                    if replace_existing {
                        base_callable_signatures.insert(signature);
                    }
                }
                base_dispatch.register_surface(declaration.clone(), merged);
                if let Some(ty) = base_declarations.form(&declaration) {
                    base_dispatch.register_type(ty, declaration);
                }
            }
        }

        for node in provider.nodes() {
            let path = telos_modules::ModulePath::from_components(
                node.path
                    .iter()
                    .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                    .collect::<Vec<_>>(),
            );
            let module_id = telos_modules::ModuleId::universe(path);
            let parsed = provider
                .load_parsed(&module_id)
                .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));

            // Phase 2: form canonical impl contributions only after exact-case
            // target metadata exists. ImplId remains the source-statement ID;
            // the contribution owns all target and callable identity decisions.
            let mut base_inherent_contributions = Vec::new();
            for (statement_index, stmt) in parsed.program.statements.iter().enumerate() {
                let telos_ast::ast::Statement::Impl(impl_def) = stmt else {
                    continue;
                };
                if !matches!(impl_def.kind, telos_ast::ast::ImplKind::Inherent) {
                    continue;
                }
                let impl_id = crate::identity::ImplId::new(module_id.clone(), crate::identity::ImplLocalId(statement_index as u32));
                let mut impl_ctx = crate::checker::CheckingContext::new_with_dispatch_ref(
                    &mut store,
                    &base_hierarchy,
                    &resolver,
                    &base_declarations,
                    &base_dispatch,
                    module_id.clone(),
                );
                impl_ctx.attach_data_semantics(&base_data_semantics);
                impl_ctx.attach_enum_semantics(&base_enum_semantics);
                let contribution = crate::impls::build_inherent_impl_contribution(&mut impl_ctx, &impl_id, impl_def);
                base_inherent_contributions.push(contribution);
            }

            // Canonical data declarations have no source class surface of
            // their own, but their inherent impls still define ordinary
            // dispatch members. Merge those contributions into the baseline
            // surface before publishing the reusable Universe snapshot.
            let mut contributions_by_target = BTreeMap::<DeclarationId, Vec<crate::impls::InherentImplContribution>>::new();
            for contribution in &base_inherent_contributions {
                if matches!(contribution.target, crate::impls::InherentImplTarget::Declaration(_)) {
                    contributions_by_target
                        .entry(contribution.target.declaration().clone())
                        .or_default()
                        .push(contribution.clone());
                }
            }
            for (target, contributions) in contributions_by_target {
                let primary_surface = base_dispatch
                    .surface(&target)
                    .cloned()
                    .unwrap_or_else(|| crate::surface::DeclarationSurface::new(Some(target.clone())));
                let primary_signatures = base_callable_signatures
                    .iter()
                    .filter(|(callable, _)| callable.try_declaration_owner() == Some(&target))
                    .map(|(callable, signature)| (callable.clone(), signature.clone()))
                    .collect::<HashMap<_, _>>();
                let effective = crate::impls::build_effective_surface(
                    &target,
                    &primary_surface,
                    &primary_signatures,
                    &contributions,
                    base_data_semantics.data_info(&target).map(AsRef::as_ref),
                    base_associated_surfaces.surfaces.get(&target).map(AsRef::as_ref),
                );
                let mut effective_surface = (*effective.surface).clone();
                let mut route_signatures = HashMap::new();
                let mut route_visibility = HashMap::new();
                for contribution in contributions.iter().filter(|contribution| contribution.domain.is_none()) {
                    for member in &contribution.members {
                        route_signatures.insert(member.callable.clone(), member.signature.clone());
                        route_visibility.insert(member.callable.clone(), member.visibility);
                    }
                }
                let certified_route_entries = {
                    let mut route_ctx = crate::checker::CheckingContext::new_with_dispatch_ref(
                        &mut store,
                        &base_hierarchy,
                        &resolver,
                        &base_declarations,
                        &base_dispatch,
                        module_id.clone(),
                    );
                    let routes = crate::checker::route_formation::publish_declared_route_rows(
                        &mut route_ctx,
                        &mut effective_surface,
                        &route_signatures,
                        &route_visibility,
                    );
                    if !route_ctx.diagnostics.is_empty() {
                        canonical_native_diagnostics
                            .entry(module_id.clone())
                            .or_default()
                            .extend(route_ctx.diagnostics.iter().cloned());
                    }
                    routes.into_iter().map(|route| route.entry.clone()).collect::<HashSet<_>>()
                };
                base_dispatch.register_surface(target.clone(), effective_surface);
                base_dispatch.register_conditional_members(
                    crate::impls::InherentImplTarget::Declaration(target.clone()),
                    effective.conditional_members.clone(),
                );
                for contribution in &contributions {
                    for member in &contribution.members {
                        if member.signature.native_id.is_none() || certified_route_entries.contains(&member.callable.entry()) {
                            base_callable_signatures.insert(member.signature.clone());
                        }
                    }
                }
                for signature in effective.native_anchors.values() {
                    base_callable_signatures.insert(signature.clone());
                }
            }

            // Phase 3: derive enum behavior, requirements, and associated
            // surfaces from those semantic contributions. Enum syntax is
            // structural and supplies no callable fallback.
            for stmt in &parsed.program.statements {
                if let telos_ast::ast::Statement::Data(enum_def) = stmt {
                    if !enum_def.is_sum() {
                        continue;
                    }
                    let decl_id = DeclarationId::new(module_id.clone(), enum_def.name.clone().into());
                    let enum_contributions = base_inherent_contributions
                        .iter()
                        .filter(|contribution| contribution.target.declaration() == &decl_id)
                        .cloned()
                        .collect::<Vec<_>>();
                    let mut behavior_ctx = crate::checker::CheckingContext::new_with_dispatch_ref(
                        &mut store,
                        &base_hierarchy,
                        &resolver,
                        &base_declarations,
                        &base_dispatch,
                        module_id.clone(),
                    );
                    behavior_ctx.attach_data_semantics(&base_data_semantics);
                    behavior_ctx.attach_enum_semantics(&base_enum_semantics);
                    let behavior_product = crate::checker::enum_behavior::build_enum_behavior(&mut behavior_ctx, &decl_id, Some(enum_def), &enum_contributions);

                    let mut surface = base_dispatch.surface(&decl_id).cloned().unwrap_or_default();
                    for default_sig in behavior_product.root_defaults.iter() {
                        base_callable_signatures.insert(default_sig.clone());
                        let projection = crate::checker::declaration_signature::project_semantic_signature(default_sig);
                        surface.add_callable(default_sig.side, projection);
                    }
                    base_dispatch.register_surface(decl_id.clone(), surface);
                    if let Some(ty) = base_declarations.form(&decl_id) {
                        base_dispatch.register_type(ty, decl_id.clone());
                    }

                    for case_sigs in behavior_product.case_implementations.values() {
                        for case_sig in case_sigs.iter() {
                            base_callable_signatures.insert(case_sig.clone());
                        }
                    }

                    let mut behavior_bases: std::collections::HashSet<telos_common::selector::SelectorBase> = std::collections::HashSet::new();
                    for c in &enum_contributions {
                        if c.target == crate::impls::InherentImplTarget::Declaration(decl_id.clone()) {
                            for m in &c.members {
                                behavior_bases.insert(m.signature.selector.base.clone());
                            }
                        }
                    }

                    let (assoc_surface, _assoc_diags) = build_associated_surface(
                        &decl_id,
                        Some(
                            &enum_def
                                .cases()
                                .unwrap_or_default()
                                .iter()
                                .map(|v| {
                                    let sel = telos_ast::selector::selector_from_variant(v);
                                    crate::identity::VariantId::new(decl_id.clone(), sel)
                                })
                                .collect::<Vec<_>>(),
                        ),
                        &behavior_bases,
                        &std::collections::HashSet::new(),
                        &module_id,
                        Some(crate::diagnostic::SemanticSourceSpan::new(module_id.clone(), enum_def.range)),
                    );
                    let assoc_surface = if let Some(shells) = base_type_member_shells.get(&decl_id) {
                        crate::associated::extend_associated_surface_with_shells(&decl_id, assoc_surface, shells, &behavior_bases, &HashSet::new(), &module_id)
                            .0
                    } else {
                        assoc_surface
                    };
                    base_associated_surfaces.insert(decl_id.clone(), assoc_surface.clone());
                    base_associated_surface_products.push(assoc_surface);

                    let variants_info: Vec<VariantInfo> = enum_def
                        .cases()
                        .unwrap_or_default()
                        .iter()
                        .filter_map(|v| {
                            let sel = telos_ast::selector::selector_from_variant(v);
                            let vid = crate::identity::VariantId::new(decl_id.clone(), sel);
                            base_enum_semantics.variant_info(&vid).cloned()
                        })
                        .collect();

                    let mut case_methods_map: HashMap<crate::identity::VariantId, Vec<crate::signature::CallableSemanticSignature>> = HashMap::new();
                    for (v_id, sigs) in &behavior_product.case_implementations {
                        case_methods_map.insert(v_id.clone(), sigs.to_vec());
                    }

                    let (case_statuses, req_diags) = check_enum_requirements(
                        &decl_id,
                        base_enum_semantics.enum_info(&decl_id).unwrap(),
                        &variants_info,
                        &behavior_product.root_requirements,
                        &case_methods_map,
                        &mut store,
                        &base_hierarchy,
                        &module_id,
                    );
                    base_enum_requirements.insert(decl_id.clone(), Arc::from(behavior_product.root_requirements.clone()), case_statuses.clone());
                    let req_product = Arc::new(EnumRequirementsProduct {
                        requirements: Arc::from(behavior_product.root_requirements),
                        case_statuses,
                        diagnostics: req_diags,
                    });
                    base_enum_requirement_products.push((decl_id, req_product));
                }
            }
        }

        // Publish one final associated product per owner, including the merged
        // enum namespace. Earlier shell-only products are not query roots.
        base_associated_surface_products = base_associated_surfaces.surfaces.iter().map(|(_, surface)| surface.clone()).collect();
        resolver.update_associated_type_members(&base_associated_surfaces, &base_type_member_declarations_index);

        let base_class_instantiation = {
            let mut parsed_modules = Vec::new();
            for node in provider.nodes() {
                let path = telos_modules::ModulePath::from_components(
                    node.path
                        .iter()
                        .map(|p| telos_modules::ModuleComponent::from_identifier(p).expect("valid component"))
                        .collect::<Vec<_>>(),
                );
                let module_id = telos_modules::ModuleId::universe(path);
                let parsed = provider
                    .load_parsed(&module_id)
                    .unwrap_or_else(|e| panic!("failed to load universe module {module_id}: {e}"));
                parsed_modules.push((module_id, parsed));
            }
            let classes = crate::class_instantiation::collect_source_classes(parsed_modules.iter().map(|(module, parsed)| (module, &*parsed.program)));
            crate::class_instantiation::build_class_instantiation_table(
                &crate::class_instantiation::ClassInstantiationTable::new(),
                &classes,
                &base_hierarchy,
                &base_dispatch,
                &Default::default(),
            )
        };

        let base_callable_contract_fingerprints = Arc::new(
            base_callable_signatures
                .iter()
                .map(|(_, signature)| {
                    (
                        signature.callable.clone(),
                        crate::db::fingerprint::baseline_callable_contract_fingerprint_proof(signature, &store),
                    )
                })
                .collect(),
        );

        Self {
            provider,
            linked: canonical_linked,
            store,
            base_declarations,
            base_hierarchy,
            base_dispatch,
            base_callable_signatures,
            base_callable_contract_fingerprints,
            base_data_semantics,
            base_data_products,
            base_enum_semantics,
            base_enum_products,
            base_associated_surfaces,
            base_associated_surface_products,
            base_type_member_declarations,
            base_type_member_products,
            canonical_pending_type_members,
            base_enum_requirements,
            base_class_instantiation,
            base_enum_requirement_products,
            canonical_alias_sources,
            canonical_native_diagnostics,
        }
    }

    pub fn instantiate(&self, workspace: WorkspaceId) -> SemanticWorkspaceSession {
        #[cfg(any(test, feature = "test-timings"))]
        crate::instrumentation::record_session_instantiation();
        SemanticWorkspaceSession::from_baseline(self, workspace)
    }

    pub fn type_store(&self) -> &TypeStore {
        &self.store
    }

    pub fn declarations(&self) -> &DeclarationTypeTable {
        &self.base_declarations
    }

    pub fn hierarchy(&self) -> &MapTypeHierarchy {
        &self.base_hierarchy
    }

    pub fn dispatch(&self) -> &SurfaceDispatchResolver {
        &self.base_dispatch
    }

    pub fn callable_signatures(&self) -> &CallableSignatureTable {
        &self.base_callable_signatures
    }

    pub fn data_semantics(&self) -> &DataSemanticTable {
        &self.base_data_semantics
    }

    pub fn enum_semantics(&self) -> &EnumSemanticTable {
        &self.base_enum_semantics
    }

    pub fn associated_surfaces(&self) -> &AssociatedFamilyTable {
        &self.base_associated_surfaces
    }

    pub fn enum_requirements(&self) -> &EnumRequirementTable {
        &self.base_enum_requirements
    }

    pub fn linked_program(&self) -> &Arc<LinkedProgram> {
        &self.linked
    }
}
