//! Immutable semantic session seed composed from multiple artifact generations.
//!
//! Query products retain their original generation/provenance. This module only
//! composes the semantic aggregate tables required to start a mutable workspace
//! over a closed external artifact base. Every row is admitted by exact module
//! ownership and duplicate authority is rejected even when payloads compare
//! equal.

use crate::associated::AssociatedFamilyTable;
use crate::canonical_image::{CanonicalImageError, ExternalSemanticQueryCatalogue};
use crate::data_semantics::DataSemanticTable;
use crate::declarations::DeclarationTypeTable;
use crate::dispatch::SurfaceDispatchResolver;
use crate::enum_requirements::{EnumRequirementRows, EnumRequirementTable};
use crate::enum_semantics::EnumSemanticTable;
use crate::identity::{ModuleId, StaticDomainDeclarationId};
use crate::impls::{ConformanceIndex, ConformanceWitnessPlans};
use crate::signature::{CallableSignatureTable, ConstructorInitializationTable, FieldSignatureTable};
use crate::static_constant::StaticConstantTable;
use crate::static_definition::StaticDefinitionTable;
use crate::static_value::StaticValueStore;
use crate::traits::{TraitHeaderTable, TraitSurfaceTable};
use crate::type_alias::TypeAliasTable;
use crate::types::relation::MapTypeHierarchy;
use crate::types::store::TypeStore;
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_modules::{ExternalModuleAuthority, ExternalModuleAuthoritySet};

fn incomplete(message: impl Into<String>) -> CanonicalImageError {
    CanonicalImageError::IncompletePublication(message.into())
}

fn validate_owner(modules: &ExternalModuleAuthoritySet, generation: usize, module: &ModuleId, family: &'static str) -> Result<(), CanonicalImageError> {
    let Some(origin) = modules.origin(module) else {
        return Err(incomplete(format!(
            "{family} row is owned by a module outside the external artifact base: {module}"
        )));
    };
    if origin.index() != generation {
        return Err(incomplete(format!(
            "{family} row is published by immutable generation {generation} but module {module} belongs to generation {}",
            origin.index()
        )));
    }
    Ok(())
}

fn static_domain_module(domain: &StaticDomainDeclarationId) -> &ModuleId {
    match domain {
        StaticDomainDeclarationId::Nominal(owner) => &owner.module,
        StaticDomainDeclarationId::Associated(owner) => &owner.owner.module,
    }
}

fn shared_rows<T: Clone>(rows: &EnumRequirementRows<T>) -> Arc<[T]> {
    Arc::from(rows.as_ref().to_vec().into_boxed_slice())
}

/// Exact aggregate authority used to seed a mutable semantic workspace.
///
/// The original artifact snapshots remain independently owned by
/// `ExternalSemanticQueryCatalogue`; these tables are a checked composed view,
/// not a synthetic artifact generation.
#[derive(Debug)]
pub struct ExternalSemanticSessionSeed {
    modules: Arc<ExternalModuleAuthoritySet>,
    queries: Arc<ExternalSemanticQueryCatalogue>,
    store: Arc<TypeStore>,
    static_values: Arc<StaticValueStore>,

    pub(crate) declarations: Arc<DeclarationTypeTable>,
    pub(crate) hierarchy: Arc<MapTypeHierarchy>,
    pub(crate) dispatch: Arc<SurfaceDispatchResolver>,
    pub(crate) callable_signatures: Arc<CallableSignatureTable>,
    pub(crate) constructor_initializations: Arc<ConstructorInitializationTable>,
    pub(crate) callable_definitions: Arc<crate::parent_map::ParentMap<crate::identity::CallableId, crate::impls::EffectiveCallableDefinition>>,
    pub(crate) conformance_index: Arc<ConformanceIndex>,
    pub(crate) conformance_witness_plans: Arc<ConformanceWitnessPlans>,
    pub(crate) derived_conformance_rules: Arc<crate::derived_conformance::DerivedConformanceRuleIndex>,
    pub(crate) field_signatures: Arc<FieldSignatureTable>,
    pub(crate) type_aliases: Arc<TypeAliasTable>,
    pub(crate) trait_headers: Arc<TraitHeaderTable>,
    pub(crate) trait_surfaces: Arc<TraitSurfaceTable>,
    pub(crate) data_semantics: Arc<DataSemanticTable>,
    pub(crate) enum_semantics: Arc<EnumSemanticTable>,
    pub(crate) error_recipes: Arc<BTreeMap<crate::identity::DeclarationId, crate::error_recipe::ErrorRecipe>>,
    pub(crate) enum_requirements: Arc<EnumRequirementTable>,
    pub(crate) class_instantiation: Arc<crate::class_instantiation::ClassInstantiationTable>,
    pub(crate) associated_surfaces: Arc<AssociatedFamilyTable>,
    pub(crate) type_member_declarations:
        Arc<crate::parent_map::ParentMap<crate::types::type_member::TypeMemberDeclarationId, Arc<crate::db::product::TypeMemberDeclarationProduct>>>,
    pub(crate) associated_static_domains: Arc<
        crate::ordered_map::OrderedMap<crate::identity::AssociatedStaticDomainDeclarationId, Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>>,
    >,
    pub(crate) static_case_catalogs:
        Arc<crate::ordered_map::OrderedMap<crate::identity::StaticDomainDeclarationId, Arc<crate::static_case::StaticDomainCaseCatalogProduct>>>,
    pub(crate) static_case_signatures: Arc<crate::ordered_map::OrderedMap<crate::identity::StaticCaseId, Arc<crate::static_case::StaticCaseSignatureProduct>>>,
    pub(crate) static_definitions: Arc<StaticDefinitionTable>,
    pub(crate) static_constants: Arc<StaticConstantTable>,
    pub(crate) static_callable_programs: Arc<crate::static_callable::StaticCallableProgramTable>,
    pub(crate) module_static_bindings: Arc<crate::parent_map::ParentMap<ModuleId, Arc<crate::module_bindings::ModuleStaticBindingIndex>>>,
}

impl ExternalSemanticSessionSeed {
    /// Composes exact semantic aggregate authority from already validated
    /// immutable artifact generations.
    ///
    /// Query images are re-bound to the supplied final shared stores before
    /// any aggregate table is published. Module ownership and generation order
    /// must agree exactly with `ExternalModuleAuthoritySet`.
    pub fn from_validated_authorities(
        modules: Arc<ExternalModuleAuthoritySet>,
        queries: Arc<ExternalSemanticQueryCatalogue>,
        store: Arc<TypeStore>,
        static_values: Arc<StaticValueStore>,
    ) -> Result<Self, CanonicalImageError> {
        let generation_count = queries.generations().len();
        for module in modules.module_ids() {
            let origin = modules
                .origin(module)
                .ok_or_else(|| incomplete(format!("external module has no composed artifact origin: {module}")))?;
            if origin.index() >= generation_count {
                return Err(incomplete(format!(
                    "external module {module} belongs to generation {} but only {generation_count} semantic generations exist",
                    origin.index()
                )));
            }
        }

        let mut declarations = DeclarationTypeTable::new();
        let mut hierarchy = MapTypeHierarchy::new();
        let mut dispatch = SurfaceDispatchResolver::new();
        let mut callable_signatures = CallableSignatureTable::new();
        let mut constructor_initializations = ConstructorInitializationTable::default();
        let mut callable_definitions = crate::parent_map::ParentMap::default();
        let mut conformance_index = ConformanceIndex::new();
        let mut conformance_witness_plans = ConformanceWitnessPlans::default();
        let mut derived_conformance_rules = crate::derived_conformance::DerivedConformanceRuleIndex::new();
        let mut field_signatures = FieldSignatureTable::new();
        let mut type_aliases = TypeAliasTable::new();
        let mut trait_headers = TraitHeaderTable::new();
        let mut trait_surfaces = TraitSurfaceTable::new();
        let mut data_semantics = DataSemanticTable::new();
        let mut enum_semantics = EnumSemanticTable::new();
        let mut error_recipes = BTreeMap::new();
        let mut enum_requirements = EnumRequirementTable::new();
        let mut class_instantiation = crate::class_instantiation::ClassInstantiationTable::new();
        let mut associated_surfaces = AssociatedFamilyTable::new();
        let mut type_member_declarations = crate::parent_map::ParentMap::default();
        let mut associated_static_domains = crate::ordered_map::OrderedMap::default();
        let mut static_case_catalogs = crate::ordered_map::OrderedMap::default();
        let mut static_case_signatures = crate::ordered_map::OrderedMap::default();
        let mut static_definitions = StaticDefinitionTable::new();
        let mut static_constants = StaticConstantTable::new();
        let mut static_callable_programs = crate::static_callable::StaticCallableProgramTable::default();
        let mut module_static_bindings = crate::parent_map::ParentMap::default();
        let mut conditional_dispatch = BTreeMap::<crate::impls::InherentImplTarget, crate::impls::ConditionalInherentMemberSet>::new();

        for (generation_index, generation) in queries.generations().iter().enumerate() {
            generation.queries().reader(generation.world(), store.as_ref(), static_values.as_ref())?;
            let snapshot = generation.snapshot();

            for (owner, info) in snapshot.declarations.iter() {
                validate_owner(&modules, generation_index, &owner.module, "declaration")?;
                if declarations.contains(owner) {
                    return Err(incomplete(format!(
                        "declaration is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                declarations.insert(info.clone());

                if let Some(template) = snapshot.hierarchy.supertype_template(owner) {
                    if hierarchy.supertype_template(owner).is_some() {
                        return Err(incomplete(format!(
                            "supertype template is owned by multiple immutable artifact generations: {owner:?}"
                        )));
                    }
                    hierarchy.insert_template(template.clone());
                }
            }

            for declaration in snapshot.declarations.algebraic_static_capability_declarations() {
                validate_owner(&modules, generation_index, &declaration.module, "algebraic static capability")?;
                let capability = snapshot
                    .declarations
                    .algebraic_static_capability(declaration)
                    .ok_or_else(|| incomplete("algebraic static-capability declaration has no capability"))?;
                if declarations.algebraic_static_capability(declaration).is_some() {
                    return Err(incomplete(format!(
                        "algebraic static capability is owned by multiple immutable artifact generations: {declaration:?}"
                    )));
                }
                declarations.register_algebraic_static_capability(declaration.clone(), capability);
            }

            for declaration in snapshot.declarations.intrinsic_static_domain_declarations() {
                validate_owner(&modules, generation_index, &declaration.module, "intrinsic static-domain")?;
                let kind = snapshot
                    .declarations
                    .intrinsic_static_domain_kind(declaration)
                    .ok_or_else(|| incomplete("intrinsic static-domain owner has no kind"))?;
                if declarations.intrinsic_static_domain_kind(declaration).is_some() {
                    return Err(incomplete(format!(
                        "intrinsic static-domain authority is owned by multiple immutable artifact generations: {:?}",
                        declaration
                    )));
                }
                declarations.register_imported_intrinsic_static_domain(declaration.clone(), kind);
            }
            for declaration in snapshot.declarations.intrinsic_type_owner_declarations() {
                validate_owner(&modules, generation_index, &declaration.module, "intrinsic type-owner")?;
                let owner = snapshot
                    .declarations
                    .intrinsic_type_owner(declaration)
                    .ok_or_else(|| incomplete("intrinsic type-owner declaration has no owner"))?;
                declarations
                    .try_register_intrinsic_type_owner(declaration.clone(), owner)
                    .map_err(|error| incomplete(error.to_string()))?;
            }

            for (owner, superclass) in snapshot.hierarchy.iter_superclasses() {
                validate_owner(&modules, generation_index, &owner.module, "hierarchy")?;
                if hierarchy.superclass(owner).is_some() {
                    return Err(incomplete(format!(
                        "hierarchy edge is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                hierarchy.insert(owner.clone(), superclass.clone());
            }

            // Subclassing policy is authority of its own: a root class (no
            // superclass edge) or a base class still needs its policy copied,
            // or every subclass of an imported declaration is rejected.
            for (owner, policy) in snapshot.hierarchy.iter_inheritance_policies() {
                validate_owner(&modules, generation_index, &owner.module, "inheritance policy")?;
                if hierarchy.inheritance_policy(owner).is_some() {
                    return Err(incomplete(format!(
                        "inheritance policy is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                hierarchy.insert_inheritance_policy(owner.clone(), *policy);
            }

            for (ty, owner) in snapshot.dispatch.type_declarations().iter() {
                validate_owner(&modules, generation_index, &owner.module, "dispatch type registration")?;
                if let Some(existing) = dispatch.declaration_for_type(*ty) {
                    return Err(incomplete(format!(
                        "dispatch type registration is owned by multiple immutable artifact generations: {:?} -> {:?} (already {:?})",
                        ty, owner, existing
                    )));
                }
                dispatch.register_type(*ty, owner.clone());
            }
            for (impl_id, domain) in snapshot.dispatch.inherent_impl_domains().iter() {
                validate_owner(&modules, generation_index, &impl_id.module, "inherent implementation domain")?;
                if dispatch.inherent_impl_domain(impl_id).is_some() {
                    return Err(incomplete(format!(
                        "inherent implementation domain is owned by multiple immutable artifact generations: {:?}",
                        impl_id
                    )));
                }
                dispatch.register_inherent_impl_domain(impl_id.clone(), Arc::clone(domain));
            }

            for (owner, surface) in snapshot.dispatch.surfaces().iter() {
                validate_owner(&modules, generation_index, &owner.module, "dispatch surface")?;
                if dispatch.get_surface(owner).is_some() {
                    return Err(incomplete(format!(
                        "dispatch surface is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                dispatch.register_surface(owner.clone(), surface.clone());
            }

            // Effective routes are receiver-owned derived products. Their arms
            // may legitimately originate in earlier generations, but the route
            // key itself belongs to exactly one declaration owner. Preserve the
            // already-recertified receiver-relative product rather than trying
            // to rediscover inheritance from sparse declaration surfaces.
            for (key, route) in snapshot.dispatch.effective_routes().iter() {
                validate_owner(&modules, generation_index, &key.receiver.module, "effective dispatch route")?;
                if &route.key != key {
                    return Err(incomplete(format!(
                        "effective dispatch route key disagrees with its published payload: {key:?}"
                    )));
                }
                if dispatch.effective_route(&key.receiver, key.side, &key.selector).is_some() {
                    return Err(incomplete(format!(
                        "effective dispatch route is owned by multiple immutable artifact generations: {key:?}"
                    )));
                }
                dispatch.register_effective_route((**route).clone());
            }

            for (target, members) in snapshot.dispatch.conditional_members().iter() {
                if members.target.as_ref().is_some_and(|published| published != target) {
                    return Err(incomplete(format!(
                        "conditional inherent dispatch key disagrees with its published target: {:?}",
                        target
                    )));
                }
                let composed = conditional_dispatch
                    .entry(target.clone())
                    .or_insert_with(|| crate::impls::ConditionalInherentMemberSet::new(Some(target.clone())));
                for member in &members.members {
                    validate_owner(&modules, generation_index, &member.impl_id.module, "conditional inherent member")?;
                    if composed
                        .members
                        .iter()
                        .any(|existing| existing.impl_id == member.impl_id && existing.callable == member.callable)
                    {
                        return Err(incomplete(format!(
                            "conditional inherent member is owned by multiple immutable artifact generations: {:?} / {:?}",
                            member.impl_id, member.callable
                        )));
                    }
                    composed.add_member(member.clone());
                }
            }

            for (callable, signature) in snapshot.callable_signatures.iter() {
                validate_owner(&modules, generation_index, callable.module(), "callable signature")?;
                if callable_signatures.get(callable).is_some() {
                    return Err(incomplete(format!(
                        "callable signature is owned by multiple immutable artifact generations: {callable:?}"
                    )));
                }
                callable_signatures.insert(signature.clone());
            }
            for (factory, product) in snapshot.constructor_initializations.iter() {
                validate_owner(&modules, generation_index, factory.module(), "constructor initialization")?;
                if constructor_initializations.get(factory).is_some() {
                    return Err(incomplete(format!(
                        "constructor path is owned by multiple immutable artifact generations: {factory:?}"
                    )));
                }
                constructor_initializations.insert(product.clone());
            }
            for (callable, definition) in snapshot.callable_definitions.iter() {
                validate_owner(&modules, generation_index, callable.module(), "callable definition")?;
                if callable_definitions.get(callable).is_some() {
                    return Err(incomplete(format!(
                        "callable definition is owned by multiple immutable artifact generations: {callable:?}"
                    )));
                }
                callable_definitions.insert(callable.clone(), definition.clone());
            }
            for (field, signature) in snapshot.field_signatures.iter() {
                validate_owner(&modules, generation_index, &field.owner.module, "field signature")?;
                if field_signatures.get(field).is_some() {
                    return Err(incomplete(format!(
                        "field signature is owned by multiple immutable artifact generations: {:?}",
                        field
                    )));
                }
                field_signatures.insert(signature.clone());
            }

            for (owner, alias) in snapshot.type_aliases.iter() {
                validate_owner(&modules, generation_index, &owner.module, "type alias")?;
                if type_aliases.contains_key(owner) {
                    return Err(incomplete(format!("type alias is owned by multiple immutable artifact generations: {owner:?}")));
                }
                type_aliases.insert(alias.clone());
            }
            for (owner, header) in snapshot.trait_headers.iter() {
                validate_owner(&modules, generation_index, &owner.module, "trait header")?;
                if trait_headers.contains(owner) {
                    return Err(incomplete(format!(
                        "trait header is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                trait_headers.insert(Arc::clone(header));
            }
            for (owner, surface) in snapshot.trait_surfaces.iter() {
                validate_owner(&modules, generation_index, &owner.module, "trait surface")?;
                if trait_surfaces.contains(owner) {
                    return Err(incomplete(format!(
                        "trait surface is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                trait_surfaces.insert(Arc::clone(surface));
            }

            for (owner, info) in snapshot.data_semantics.data_decls.iter() {
                validate_owner(&modules, generation_index, &owner.module, "data semantics")?;
                if data_semantics.get(owner).is_some() {
                    return Err(incomplete(format!(
                        "data semantics are owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                data_semantics.insert_data(Arc::clone(info));
            }
            for (owner, recipe) in snapshot.error_recipes.iter() {
                validate_owner(&modules, generation_index, &owner.module, "error recipe")?;
                if error_recipes.insert(owner.clone(), recipe.clone()).is_some() {
                    return Err(incomplete(format!("duplicate error recipe owner {owner:?}")));
                }
            }
            for (owner, info) in snapshot.enum_semantics.enums.iter() {
                validate_owner(&modules, generation_index, &owner.module, "enum semantics")?;
                if enum_semantics.enum_info(owner).is_some() {
                    return Err(incomplete(format!(
                        "enum semantics are owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                enum_semantics.insert_enum(Arc::clone(info));
            }
            for (variant, info) in snapshot.enum_semantics.variants.iter() {
                validate_owner(&modules, generation_index, &variant.owner.module, "enum variant semantics")?;
                if enum_semantics.variant_info(variant).is_some() {
                    return Err(incomplete(format!(
                        "enum variant is owned by multiple immutable artifact generations: {variant:?}"
                    )));
                }
                enum_semantics.insert_variant(Arc::clone(info));
            }
            for (owner, requirements) in snapshot.enum_requirements.requirements.iter() {
                validate_owner(&modules, generation_index, &owner.module, "enum requirements")?;
                if enum_requirements.requirements.contains_key(owner) {
                    return Err(incomplete(format!(
                        "enum requirements are owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                let statuses = snapshot
                    .enum_requirements
                    .case_statuses
                    .get(owner)
                    .ok_or_else(|| incomplete(format!("enum requirement owner has no case-status rows: {owner:?}")))?;
                enum_requirements.insert(owner.clone(), shared_rows(requirements), shared_rows(statuses));
            }

            for (owner, product) in snapshot.class_instantiation.iter() {
                validate_owner(&modules, generation_index, &owner.module, "class instantiation")?;
                if class_instantiation.get(owner).is_some() {
                    return Err(incomplete(format!(
                        "class instantiation is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                class_instantiation.insert(owner.clone(), product.clone());
            }

            for (owner, surface) in snapshot.associated_surfaces.surfaces.iter() {
                validate_owner(&modules, generation_index, &owner.module, "associated surface")?;
                if associated_surfaces.surfaces.get(owner).is_some() {
                    return Err(incomplete(format!(
                        "associated surface is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                associated_surfaces.insert(owner.clone(), Arc::clone(surface));
            }
            for (member, product) in snapshot.type_member_declarations.iter() {
                validate_owner(&modules, generation_index, &member.owner.module, "type-member declaration")?;
                if type_member_declarations.get(member).is_some() {
                    return Err(incomplete(format!(
                        "type-member declaration is owned by multiple immutable artifact generations: {member:?}"
                    )));
                }
                type_member_declarations.insert(member.clone(), Arc::clone(product));
            }

            for (id, product) in snapshot.associated_static_domains.iter() {
                validate_owner(&modules, generation_index, &id.owner.module, "associated static domain")?;
                if associated_static_domains.contains_key(id) {
                    return Err(incomplete(format!(
                        "associated static domain is owned by multiple immutable artifact generations: {id:?}"
                    )));
                }
                associated_static_domains.insert(id.clone(), Arc::clone(product));
            }
            for (domain, product) in snapshot.static_case_catalogs.iter() {
                validate_owner(&modules, generation_index, static_domain_module(domain), "static case catalog")?;
                if static_case_catalogs.contains_key(domain) {
                    return Err(incomplete(format!(
                        "static case catalog is owned by multiple immutable artifact generations: {domain:?}"
                    )));
                }
                static_case_catalogs.insert(domain.clone(), Arc::clone(product));
            }
            for (case, product) in snapshot.static_case_signatures.iter() {
                validate_owner(&modules, generation_index, static_domain_module(&case.domain), "static case signature")?;
                if static_case_signatures.contains_key(case) {
                    return Err(incomplete(format!(
                        "static case signature is owned by multiple immutable artifact generations: {case:?}"
                    )));
                }
                static_case_signatures.insert(case.clone(), Arc::clone(product));
            }
            for (owner, product) in snapshot.static_definitions.iter() {
                validate_owner(&modules, generation_index, &owner.module, "static definition")?;
                if static_definitions.contains_key(owner) {
                    return Err(incomplete(format!(
                        "static definition is owned by multiple immutable artifact generations: {owner:?}"
                    )));
                }
                static_definitions.insert(Arc::clone(product));
            }
            for (id, product) in snapshot.static_constants.iter() {
                validate_owner(&modules, generation_index, id.module(), "static constant")?;
                if static_constants.get(id).is_some() {
                    return Err(incomplete(format!("static constant is owned by multiple immutable artifact generations: {id}")));
                }
                static_constants.insert(Arc::clone(product));
            }
            for (callable, lowering) in snapshot.static_callable_programs.iter() {
                validate_owner(&modules, generation_index, callable.module(), "static callable program")?;
                if static_callable_programs.get(callable).is_some() {
                    return Err(incomplete(format!(
                        "static callable is owned by multiple immutable artifact generations: {callable:?}"
                    )));
                }
                static_callable_programs.insert(callable.clone(), lowering.clone());
            }
            for (module, bindings) in snapshot.module_static_bindings.iter() {
                validate_owner(&modules, generation_index, module, "module static bindings")?;
                if module_static_bindings.get(module).is_some() {
                    return Err(incomplete(format!(
                        "module static bindings are owned by multiple immutable artifact generations: {module}"
                    )));
                }
                module_static_bindings.insert(module.clone(), Arc::clone(bindings));
            }

            for (impl_id, contribution) in snapshot.conformance_index.iter() {
                validate_owner(&modules, generation_index, &impl_id.source_impl.module, "conformance")?;
                if conformance_index.get(impl_id).is_some() {
                    return Err(incomplete(format!(
                        "conformance is owned by multiple immutable artifact generations: {impl_id:?}"
                    )));
                }
                conformance_index.insert(contribution.clone());
            }
            for (impl_id, plan) in snapshot.conformance_witness_plans.iter() {
                validate_owner(&modules, generation_index, &impl_id.source_impl.module, "conformance witness plan")?;
                if conformance_witness_plans.get(impl_id).is_some() {
                    return Err(incomplete(format!(
                        "conformance witness plan is owned by multiple immutable artifact generations: {impl_id:?}"
                    )));
                }
                conformance_witness_plans.insert(impl_id.clone(), Arc::clone(plan));
            }
            for rule in snapshot.derived_conformance_rules.iter() {
                validate_owner(&modules, generation_index, &rule.source_module, "derived conformance rule")?;
                if derived_conformance_rules.get_rule(&rule.head_id).is_some() {
                    return Err(incomplete(format!(
                        "derived conformance rule is owned by multiple immutable artifact generations: {:?}",
                        rule.impl_id
                    )));
                }
                derived_conformance_rules.insert((**rule).clone());
            }
        }

        // Receiver-relative inherited bindings are immediate-parent
        // capabilities, not advisory provenance. Validate the composed base
        // after every generation has contributed its receiver-owned routes so
        // cross-generation parent references cannot dangle or drift in rank.
        for (key, route) in dispatch.effective_routes().iter() {
            for arm in route.arms.iter() {
                let crate::routes::EffectiveRouteArmBinding::Inherited { parent, parent_rank } = &arm.binding else {
                    continue;
                };
                let parent_route = dispatch
                    .effective_route(&parent.receiver, parent.side, &parent.selector)
                    .ok_or_else(|| incomplete(format!("effective dispatch route {key:?} references missing parent route {parent:?}")))?;
                let parent_arm = parent_route.arms.get(usize::from(*parent_rank)).ok_or_else(|| {
                    incomplete(format!(
                        "effective dispatch route {key:?} references parent rank {parent_rank} outside {parent:?}"
                    ))
                })?;
                if parent_arm.arm.id != arm.arm.id || parent_arm.arm.source_callable != arm.arm.source_callable {
                    return Err(incomplete(format!(
                        "effective dispatch route {key:?} inherited arm rank {} disagrees with parent route {parent:?}",
                        arm.rank
                    )));
                }
            }
        }

        // Conditional dispatch sets are target-indexed derived aggregates. A
        // target can legitimately receive members from multiple source-owned
        // impl generations, so merge source-owned members first and publish one
        // rebuilt target set rather than treating the target bucket as owned.
        for (target, members) in conditional_dispatch {
            dispatch.register_conditional_members(target, Arc::new(members));
        }

        // Trait dispatch buckets are likewise derived from the complete
        // composed primary conformance + trait surface authority. They are
        // intentionally not concatenated from generation-local indexes.
        let _trait_dispatch_index = crate::trait_dispatch::TraitDispatchIndex::build(&conformance_index, &trait_surfaces);

        Ok(Self {
            modules,
            queries,
            store,
            static_values,
            declarations: Arc::new(declarations),
            hierarchy: Arc::new(hierarchy),
            dispatch: Arc::new(dispatch),
            callable_signatures: Arc::new(callable_signatures),
            constructor_initializations: Arc::new(constructor_initializations),
            callable_definitions: Arc::new(callable_definitions),
            conformance_index: Arc::new(conformance_index),
            conformance_witness_plans: Arc::new(conformance_witness_plans),
            derived_conformance_rules: Arc::new(derived_conformance_rules),
            field_signatures: Arc::new(field_signatures),
            type_aliases: Arc::new(type_aliases),
            trait_headers: Arc::new(trait_headers),
            trait_surfaces: Arc::new(trait_surfaces),
            data_semantics: Arc::new(data_semantics),
            enum_semantics: Arc::new(enum_semantics),
            error_recipes: Arc::new(error_recipes),
            enum_requirements: Arc::new(enum_requirements),
            class_instantiation: Arc::new(class_instantiation),
            associated_surfaces: Arc::new(associated_surfaces),
            type_member_declarations: Arc::new(type_member_declarations),
            associated_static_domains: Arc::new(associated_static_domains),
            static_case_catalogs: Arc::new(static_case_catalogs),
            static_case_signatures: Arc::new(static_case_signatures),
            static_definitions: Arc::new(static_definitions),
            static_constants: Arc::new(static_constants),
            static_callable_programs: Arc::new(static_callable_programs),
            module_static_bindings: Arc::new(module_static_bindings),
        })
    }

    pub fn modules(&self) -> &Arc<ExternalModuleAuthoritySet> {
        &self.modules
    }

    /// Composes a read-only runtime proof snapshot across already validated
    /// immutable artifact generations anchored on `anchor.store`.
    pub fn compose_artifact_prefix_snapshot(
        anchor: &Arc<crate::snapshot::SemanticSnapshot>,
        generations: &[Arc<crate::snapshot::SemanticSnapshot>],
    ) -> Arc<crate::snapshot::SemanticSnapshot> {
        if generations.len() <= 1 {
            return Arc::clone(anchor);
        }
        let mut declarations = DeclarationTypeTable::new();
        let mut hierarchy = MapTypeHierarchy::new();
        let mut dispatch = SurfaceDispatchResolver::new();
        let mut callable_signatures = CallableSignatureTable::new();
        let mut callable_definitions = crate::parent_map::ParentMap::default();
        let mut conformance_index = ConformanceIndex::new();
        let mut conformance_witness_plans = ConformanceWitnessPlans::default();
        let mut derived_conformance_rules = crate::derived_conformance::DerivedConformanceRuleIndex::new();
        let mut trait_headers = TraitHeaderTable::new();
        let mut trait_surfaces = TraitSurfaceTable::new();
        let mut type_aliases = TypeAliasTable::new();
        let mut type_member_declarations = crate::parent_map::ParentMap::default();
        let mut enum_semantics = EnumSemanticTable::new();
        let mut error_recipes = BTreeMap::new();
        let mut data_semantics = crate::data_semantics::DataSemanticTable::new();
        let mut static_constants = crate::static_constant::StaticConstantTable::new();
        let mut conditional_dispatch: BTreeMap<crate::impls::InherentImplTarget, crate::impls::ConditionalInherentMemberSet> = BTreeMap::new();

        for generation in generations {
            for (owner, info) in generation.declarations.iter() {
                declarations.insert(info.clone());
                if let Some(template) = generation.hierarchy.supertype_template(owner) {
                    hierarchy.insert_template(template.clone());
                }
            }
            for declaration in generation.declarations.algebraic_static_capability_declarations() {
                if let Some(capability) = generation.declarations.algebraic_static_capability(declaration) {
                    declarations.register_algebraic_static_capability(declaration.clone(), capability);
                }
            }
            for declaration in generation.declarations.intrinsic_static_domain_declarations() {
                if let Some(kind) = generation.declarations.intrinsic_static_domain_kind(declaration) {
                    declarations.register_imported_intrinsic_static_domain(declaration.clone(), kind);
                }
            }
            for declaration in generation.declarations.intrinsic_type_owner_declarations() {
                if let Some(owner) = generation.declarations.intrinsic_type_owner(declaration) {
                    let _ = declarations.try_register_intrinsic_type_owner(declaration.clone(), owner);
                }
            }
            for (owner, superclass) in generation.hierarchy.iter_superclasses() {
                hierarchy.insert(owner.clone(), superclass.clone());
            }
            for (owner, policy) in generation.hierarchy.iter_inheritance_policies() {
                hierarchy.insert_inheritance_policy(owner.clone(), *policy);
            }
            for (ty, owner) in generation.dispatch.type_declarations().iter() {
                dispatch.register_type(*ty, owner.clone());
            }
            for (impl_id, domain) in generation.dispatch.inherent_impl_domains().iter() {
                dispatch.register_inherent_impl_domain(impl_id.clone(), Arc::clone(domain));
            }
            for (owner, surface) in generation.dispatch.surfaces().iter() {
                dispatch.register_surface(owner.clone(), surface.clone());
            }
            for (_, route) in generation.dispatch.effective_routes().iter() {
                dispatch.register_effective_route((**route).clone());
            }
            for (target, members) in generation.dispatch.conditional_members().iter() {
                let composed = conditional_dispatch
                    .entry(target.clone())
                    .or_insert_with(|| crate::impls::ConditionalInherentMemberSet::new(Some(target.clone())));
                for member in &members.members {
                    if !composed
                        .members
                        .iter()
                        .any(|existing| existing.impl_id == member.impl_id && existing.callable == member.callable)
                    {
                        composed.members.push(member.clone());
                    }
                }
            }
            for (_, signature) in generation.callable_signatures.iter() {
                callable_signatures.insert(signature.clone());
            }
            for (callable, definition) in generation.callable_definitions.iter() {
                callable_definitions.insert(callable.clone(), definition.clone());
            }
            for (_, alias) in generation.type_aliases.iter() {
                type_aliases.insert(alias.clone());
            }
            // Rows have passed immutable generation ownership admission.
            // Source-free projection proof needs the same member declaration
            // authority as source checking.
            for (id, product) in generation.type_member_declarations.iter() {
                type_member_declarations.insert(id.clone(), Arc::clone(product));
            }
            for (_, header) in generation.trait_headers.iter() {
                trait_headers.insert(Arc::clone(header));
            }
            for (_, surface) in generation.trait_surfaces.iter() {
                trait_surfaces.insert(Arc::clone(surface));
            }
            for (_, info) in generation.data_semantics.data_decls.iter() {
                data_semantics.insert_data(Arc::clone(info));
            }
            for (_, constant) in generation.static_constants.iter() {
                static_constants.insert(Arc::clone(constant));
            }
            error_recipes.extend(generation.error_recipes.iter().map(|(id, recipe)| (id.clone(), recipe.clone())));
            for (_, info) in generation.enum_semantics.enums.iter() {
                enum_semantics.insert_enum(Arc::clone(info));
            }
            for (_, info) in generation.enum_semantics.variants.iter() {
                enum_semantics.insert_variant(Arc::clone(info));
            }
            for (_, contribution) in generation.conformance_index.iter() {
                conformance_index.insert(contribution.clone());
            }
            for (impl_id, plan) in generation.conformance_witness_plans.iter() {
                conformance_witness_plans.insert(impl_id.clone(), Arc::clone(plan));
            }
            for rule in generation.derived_conformance_rules.iter() {
                derived_conformance_rules.insert((**rule).clone());
            }
        }
        for (target, members) in conditional_dispatch {
            dispatch.register_conditional_members(target, Arc::new(members));
        }
        let trait_dispatch_index = crate::trait_dispatch::TraitDispatchIndex::build(&conformance_index, &trait_surfaces);

        let mut snapshot = (**anchor).clone();
        snapshot.declarations = Arc::new(declarations);
        snapshot.hierarchy = Arc::new(hierarchy);
        snapshot.dispatch = Arc::new(dispatch);
        snapshot.callable_signatures = Arc::new(callable_signatures);
        snapshot.callable_definitions = Arc::new(callable_definitions);
        snapshot.conformance_index = Arc::new(conformance_index);
        snapshot.conformance_witness_plans = Arc::new(conformance_witness_plans);
        snapshot.derived_conformance_rules = Arc::new(derived_conformance_rules);
        snapshot.trait_dispatch_index = Arc::new(trait_dispatch_index);
        snapshot.trait_headers = Arc::new(trait_headers);
        snapshot.trait_surfaces = Arc::new(trait_surfaces);
        snapshot.type_aliases = Arc::new(type_aliases);
        snapshot.type_member_declarations = Arc::new(type_member_declarations);
        snapshot.enum_semantics = Arc::new(enum_semantics);
        snapshot.error_recipes = Arc::new(error_recipes);
        snapshot.data_semantics = Arc::new(data_semantics);
        snapshot.static_constants = Arc::new(static_constants);
        Arc::new(snapshot)
    }

    pub fn trait_surfaces(&self) -> &TraitSurfaceTable {
        &self.trait_surfaces
    }

    /// Resolves exact conformance evidence across the composed artifact generations.
    pub fn resolve_conformance_evidence(&self, target: crate::types::id::TypeId, trait_ref: &crate::traits::TraitRef) -> crate::impls::ConformanceResolution {
        if !self.trait_surfaces.contains(&trait_ref.declaration) {
            return crate::impls::ConformanceResolution::InternalFailure("trait surface is unavailable for conformance evidence".into());
        }
        let mut store = (*self.store).clone();
        crate::impls::resolve_conformance_evidence_with_surfaces(
            &self.conformance_index,
            &self.conformance_witness_plans,
            &self.trait_surfaces,
            &self.declarations,
            &mut store,
            self.hierarchy.as_ref(),
            target,
            trait_ref,
        )
    }

    pub fn queries(&self) -> &Arc<ExternalSemanticQueryCatalogue> {
        &self.queries
    }

    pub fn store(&self) -> &Arc<TypeStore> {
        &self.store
    }

    pub fn static_values(&self) -> &Arc<StaticValueStore> {
        &self.static_values
    }

    fn trait_declaration_matching(&self, module_path: &str, trait_name: &str) -> Option<(&crate::identity::DeclarationId, &Arc<crate::traits::TraitSurface>)> {
        self.trait_surfaces.iter().find(|(decl, _)| {
            if decl.name.as_ref() != trait_name {
                return false;
            }
            let path = decl.module.path.components().iter().map(|c| c.as_str()).collect::<Vec<_>>().join("/");
            path == module_path
        })
    }

    fn resolve_proven_trait_callable(
        &self,
        target: crate::types::id::TypeId,
        trait_ref: &crate::traits::TraitRef,
        trait_surface: &crate::traits::TraitSurface,
        selector_name: Option<&str>,
    ) -> Option<crate::identity::CallableId> {
        let crate::impls::ConformanceResolution::Proven(evidence) = self.resolve_conformance_evidence(target, trait_ref) else {
            return None;
        };
        evidence.requirements.iter().find_map(|(req_id, template)| {
            if let Some(expected_name) = selector_name {
                let (_, member) = trait_surface.iter().find(|(id, _)| *id == req_id)?;
                let telos_common::selector::SelectorBase::Named(ref name) = member.requirement.selector.base else {
                    return None;
                };
                if name != expected_name {
                    return None;
                }
            }
            match template {
                crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable }
                | crate::impls::RequirementSelectionTemplate::InherentCallable { callable, .. } => Some(callable.clone()),
                _ => None,
            }
        })
    }

    pub fn resolve_strategy_draw_callable(
        &self,
        strategy_ty: crate::types::id::TypeId,
        target_ty: crate::types::id::TypeId,
    ) -> Option<crate::identity::CallableId> {
        let (trait_decl, trait_surface) = self.trait_declaration_matching("strategies/strategy", "Strategy")?;
        let trait_ref = crate::traits::TraitRef {
            declaration: trait_decl.clone(),
            arguments: Box::new([target_ty]),
        };
        self.resolve_proven_trait_callable(strategy_ty, &trait_ref, trait_surface, Some("draw"))
    }

    pub fn resolve_declaration_trait_slots(
        &self,
        decl: &crate::identity::DeclarationId,
        trait_module_path: &str,
        trait_name: &str,
    ) -> Option<Vec<crate::identity::CallableId>> {
        let target_ty = self.declarations.get(decl)?.form;
        let (trait_decl, trait_surface) = self.trait_declaration_matching(trait_module_path, trait_name)?;
        let contribution = self
            .conformance_index
            .iter()
            .map(|(_, contribution)| contribution)
            .find(|contribution| contribution.target_head == target_ty && contribution.trait_ref.declaration == *trait_decl)?;
        let crate::impls::ConformanceResolution::Proven(evidence) = self.resolve_conformance_evidence(target_ty, &contribution.trait_ref) else {
            return None;
        };
        let mut callables = Vec::new();
        for req_id in trait_surface.requirement_layout().ordered_requirements() {
            let template = evidence.requirements.get(req_id)?;
            let callable = match template {
                crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable }
                | crate::impls::RequirementSelectionTemplate::InherentCallable { callable, .. } => callable.clone(),
                _ => return None,
            };
            callables.push(callable);
        }
        Some(callables)
    }

    pub fn resolve_declaration_trait_requirement(
        &self,
        decl: &crate::identity::DeclarationId,
        trait_module_path: &str,
        trait_name: &str,
    ) -> Option<crate::identity::CallableId> {
        self.resolve_declaration_trait_slots(decl, trait_module_path, trait_name)?.into_iter().next()
    }
}
