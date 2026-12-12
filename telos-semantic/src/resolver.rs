//! Linked project-aware type resolver.

use crate::identity::{DeclarationId, ModuleId};
use crate::prelude::PreludeTypeMap;
use crate::types::annotation::{ModuleRouteResolution, TypeResolver};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::{Arc, RwLock};
use telos_modules::linker::{LinkedProgram, LinkedReadSpec, SemanticLinkedProgram, SymbolicImportTarget};

#[derive(Clone, Debug, Default)]
struct AssociatedTypeMemberProducts {
    surfaces: BTreeMap<DeclarationId, Arc<crate::associated::AssociatedSurface>>,
    declarations: crate::parent_map::ParentMap<crate::types::type_member::TypeMemberDeclarationId, Arc<crate::db::product::TypeMemberDeclarationProduct>>,
}

/// A project-aware type resolver that resolves type names through the linker layout
/// and known declaration tables without resorting to global heuristics.
#[derive(Clone, Debug)]
pub struct LinkedTypeResolver {
    linked: Option<Arc<LinkedProgram>>,
    semantic_linked: Option<Arc<SemanticLinkedProgram>>,
    canonical_linked: Option<Arc<LinkedProgram>>,
    external_modules: Option<Arc<dyn telos_modules::ExternalModuleAuthority>>,
    module_behaviors: Option<Arc<BTreeMap<ModuleId, Arc<crate::module_functions::ModuleBehaviorSurface>>>>,
    known_declarations: HashSet<DeclarationId>,
    prelude_types: Arc<PreludeTypeMap>,
    retained_alias_forms: Arc<BTreeMap<DeclarationId, crate::types::id::TypeId>>,
    alias_form_overrides: RefCell<BTreeMap<DeclarationId, Option<crate::types::id::TypeId>>>,
    trait_associated_types: Arc<BTreeMap<DeclarationId, BTreeMap<String, crate::traits::AssociatedTypeRequirementId>>>,
    trait_headers: Arc<RwLock<crate::traits::TraitHeaderTable>>,
    associated_type_members: Arc<RwLock<AssociatedTypeMemberProducts>>,
    static_case_catalogs: Arc<RwLock<BTreeMap<crate::identity::StaticDomainDeclarationId, Arc<crate::static_case::StaticDomainCaseCatalogProduct>>>>,
    static_case_signatures: Arc<RwLock<crate::ordered_map::OrderedMap<crate::identity::StaticCaseId, Arc<crate::static_case::StaticCaseSignatureProduct>>>>,
    static_definitions: Arc<RwLock<Arc<crate::static_definition::StaticDefinitionTable>>>,
    static_constants: Arc<RwLock<Arc<crate::static_constant::StaticConstantTable>>>,
    static_values: Arc<RwLock<Arc<crate::static_value::StaticValueStore>>>,
    enum_semantics: Arc<RwLock<Arc<crate::enum_semantics::EnumSemanticTable>>>,
    data_semantics: Arc<RwLock<Arc<crate::data_semantics::DataSemanticTable>>>,
    hierarchy: Arc<RwLock<Option<Arc<crate::types::relation::MapTypeHierarchy>>>>,
    callable_programs: Arc<RwLock<Option<Arc<crate::static_callable::StaticCallableProgramTable>>>>,
    pending_algebraic_owners: Arc<RwLock<BTreeSet<DeclarationId>>>,
    pending_owner_guard_hits: Arc<RwLock<Vec<DeclarationId>>>,
    observed_inhabitance_owners: Arc<RwLock<Option<Vec<(DeclarationId, bool)>>>>,
}

impl LinkedTypeResolver {
    /// Constructs a resolver with the canonical source-backed Universe prelude.
    ///
    /// The third parameter is retained temporarily for source compatibility
    /// with session/bootstrap call sites that historically supplied a fake
    /// prelude module. It is deliberately ignored: prelude identity is now
    /// represented by `PreludeTypeMap`, never by synthetic declarations in a
    /// chosen module.
    pub fn new(linked: Arc<LinkedProgram>, known_declarations: HashSet<DeclarationId>, _legacy_prelude_module: ModuleId) -> Self {
        Self::with_prelude(linked, known_declarations, PreludeTypeMap::shared_canonical_universe())
    }

    /// Constructs a resolver with an explicitly shared prelude map.
    pub fn with_prelude(linked: Arc<LinkedProgram>, known_declarations: HashSet<DeclarationId>, prelude_types: Arc<PreludeTypeMap>) -> Self {
        Self {
            linked: Some(linked),
            semantic_linked: None,
            canonical_linked: None,
            external_modules: None,
            module_behaviors: None,
            known_declarations,
            prelude_types,
            retained_alias_forms: Arc::new(BTreeMap::new()),
            alias_form_overrides: RefCell::new(BTreeMap::new()),
            trait_associated_types: Arc::new(BTreeMap::new()),
            trait_headers: Arc::default(),
            associated_type_members: Arc::new(RwLock::new(AssociatedTypeMemberProducts::default())),
            static_case_catalogs: Arc::new(RwLock::new(BTreeMap::new())),
            static_case_signatures: Arc::new(RwLock::new(crate::ordered_map::OrderedMap::default())),
            static_definitions: Arc::new(RwLock::new(Arc::new(crate::static_definition::StaticDefinitionTable::new()))),
            static_constants: Arc::new(RwLock::new(Arc::new(crate::static_constant::StaticConstantTable::new()))),
            static_values: Arc::new(RwLock::new(Arc::new(crate::static_value::StaticValueStore::new()))),
            enum_semantics: Arc::new(RwLock::new(Arc::new(crate::enum_semantics::EnumSemanticTable::new()))),
            data_semantics: Arc::new(RwLock::new(Arc::new(crate::data_semantics::DataSemanticTable::new()))),
            hierarchy: Arc::new(RwLock::new(None)),
            callable_programs: Arc::new(RwLock::new(None)),
            pending_algebraic_owners: Arc::new(RwLock::new(BTreeSet::new())),
            pending_owner_guard_hits: Arc::new(RwLock::new(Vec::new())),
            observed_inhabitance_owners: Arc::new(RwLock::new(None)),
        }
    }

    /// Constructs a resolver with alias forms retained from the previous
    /// semantic revision. Changed aliases are applied through the small
    /// override map, so an ordinary non-alias edit does not rebuild the full
    /// alias table just to make the resolver usable.
    pub fn with_retained_alias_forms(
        linked: Arc<LinkedProgram>,
        known_declarations: HashSet<DeclarationId>,
        _legacy_prelude_module: ModuleId,
        retained_alias_forms: Arc<BTreeMap<DeclarationId, crate::types::id::TypeId>>,
    ) -> Self {
        Self {
            linked: Some(linked),
            semantic_linked: None,
            canonical_linked: None,
            external_modules: None,
            module_behaviors: None,
            known_declarations,
            prelude_types: PreludeTypeMap::shared_canonical_universe(),
            retained_alias_forms,
            alias_form_overrides: RefCell::new(BTreeMap::new()),
            trait_associated_types: Arc::new(BTreeMap::new()),
            trait_headers: Arc::default(),
            associated_type_members: Arc::new(RwLock::new(AssociatedTypeMemberProducts::default())),
            static_case_catalogs: Arc::new(RwLock::new(BTreeMap::new())),
            static_case_signatures: Arc::new(RwLock::new(crate::ordered_map::OrderedMap::default())),
            static_definitions: Arc::new(RwLock::new(Arc::new(crate::static_definition::StaticDefinitionTable::new()))),
            static_constants: Arc::new(RwLock::new(Arc::new(crate::static_constant::StaticConstantTable::new()))),
            static_values: Arc::new(RwLock::new(Arc::new(crate::static_value::StaticValueStore::new()))),
            enum_semantics: Arc::new(RwLock::new(Arc::new(crate::enum_semantics::EnumSemanticTable::new()))),
            data_semantics: Arc::new(RwLock::new(Arc::new(crate::data_semantics::DataSemanticTable::new()))),
            hierarchy: Arc::new(RwLock::new(None)),
            callable_programs: Arc::new(RwLock::new(None)),
            pending_algebraic_owners: Arc::new(RwLock::new(BTreeSet::new())),
            pending_owner_guard_hits: Arc::new(RwLock::new(Vec::new())),
            observed_inhabitance_owners: Arc::new(RwLock::new(None)),
        }
    }

    /// Constructs a resolver backed by a symbolic semantic link product without
    /// requiring executable runtime slots or initialization order.
    pub fn from_semantic(semantic_linked: Arc<SemanticLinkedProgram>, known_declarations: HashSet<DeclarationId>) -> Self {
        Self::from_semantic_with_prelude(semantic_linked, known_declarations, PreludeTypeMap::shared_canonical_universe())
    }

    /// Constructs a resolver backed by a symbolic semantic link product with an
    /// explicitly shared prelude map.
    pub fn from_semantic_with_prelude(
        semantic_linked: Arc<SemanticLinkedProgram>,
        known_declarations: HashSet<DeclarationId>,
        prelude_types: Arc<PreludeTypeMap>,
    ) -> Self {
        Self {
            linked: None,
            semantic_linked: Some(semantic_linked),
            canonical_linked: None,
            external_modules: None,
            module_behaviors: None,
            known_declarations,
            prelude_types,
            retained_alias_forms: Arc::new(BTreeMap::new()),
            alias_form_overrides: RefCell::new(BTreeMap::new()),
            trait_associated_types: Arc::new(BTreeMap::new()),
            trait_headers: Arc::default(),
            associated_type_members: Arc::new(RwLock::new(AssociatedTypeMemberProducts::default())),
            static_case_catalogs: Arc::new(RwLock::new(BTreeMap::new())),
            static_case_signatures: Arc::new(RwLock::new(crate::ordered_map::OrderedMap::default())),
            static_definitions: Arc::new(RwLock::new(Arc::new(crate::static_definition::StaticDefinitionTable::new()))),
            static_constants: Arc::new(RwLock::new(Arc::new(crate::static_constant::StaticConstantTable::new()))),
            static_values: Arc::new(RwLock::new(Arc::new(crate::static_value::StaticValueStore::new()))),
            enum_semantics: Arc::new(RwLock::new(Arc::new(crate::enum_semantics::EnumSemanticTable::new()))),
            data_semantics: Arc::new(RwLock::new(Arc::new(crate::data_semantics::DataSemanticTable::new()))),
            hierarchy: Arc::new(RwLock::new(None)),
            callable_programs: Arc::new(RwLock::new(None)),
            pending_algebraic_owners: Arc::new(RwLock::new(BTreeSet::new())),
            pending_owner_guard_hits: Arc::new(RwLock::new(Vec::new())),
            observed_inhabitance_owners: Arc::new(RwLock::new(None)),
        }
    }

    pub fn with_semantic_linked(mut self, semantic_linked: impl Into<Option<Arc<SemanticLinkedProgram>>>) -> Self {
        self.semantic_linked = semantic_linked.into();
        self
    }

    pub fn with_canonical_linked(mut self, canonical_linked: Arc<LinkedProgram>) -> Self {
        self.canonical_linked = Some(canonical_linked);
        self
    }

    /// Adds exact immutable linked-module authority from one or more compiler
    /// artifacts. Local workspace linking remains first; external authority is
    /// consulted only when the module is not locally owned.
    pub fn with_external_modules(mut self, external: Arc<dyn telos_modules::ExternalModuleAuthority>) -> Self {
        self.external_modules = Some(external);
        self
    }

    /// Attaches the current source-backed internal module behavior surfaces.
    pub fn with_module_behaviors(mut self, module_behaviors: Arc<BTreeMap<ModuleId, Arc<crate::module_functions::ModuleBehaviorSurface>>>) -> Self {
        self.module_behaviors = Some(module_behaviors);
        self
    }

    fn linked_module(&self, module: &ModuleId) -> Option<&telos_modules::linker::LinkedModule> {
        self.linked
            .as_ref()
            .and_then(|linked| linked.modules.get(module))
            .or_else(|| self.external_modules.as_ref().and_then(|external| external.linked_module(module)))
            .or_else(|| self.canonical_linked.as_ref().and_then(|canonical| canonical.modules.get(module)))
    }

    pub fn with_trait_associated_types(
        mut self,
        trait_associated_types: Arc<BTreeMap<DeclarationId, BTreeMap<String, crate::traits::AssociatedTypeRequirementId>>>,
    ) -> Self {
        self.trait_associated_types = trait_associated_types;
        self
    }

    pub fn prelude_types(&self) -> &Arc<PreludeTypeMap> {
        &self.prelude_types
    }

    pub fn insert_alias_form(&self, declaration: DeclarationId, form: crate::types::id::TypeId) {
        self.alias_form_overrides.borrow_mut().insert(declaration, Some(form));
    }

    pub fn remove_alias_form(&self, declaration: DeclarationId) {
        self.alias_form_overrides.borrow_mut().insert(declaration, None);
    }

    /// Replaces the associated member query view after declaration surfaces and
    /// their checked member products have been published for this snapshot.
    pub fn update_associated_type_members(
        &self,
        surfaces: &crate::associated::AssociatedFamilyTable,
        declarations: &crate::parent_map::ParentMap<crate::types::type_member::TypeMemberDeclarationId, Arc<crate::db::product::TypeMemberDeclarationProduct>>,
    ) {
        if let Ok(mut products) = self.associated_type_members.write() {
            products.surfaces = surfaces.surfaces.iter().map(|(owner, surface)| (owner.clone(), surface.clone())).collect();
            products.declarations = declarations.clone();
        }
    }

    pub(crate) fn update_trait_headers(&self, headers: &crate::traits::TraitHeaderTable) {
        if let Ok(mut current) = self.trait_headers.write() {
            *current = headers.clone();
        }
    }

    pub(crate) fn publish_trait_header(&self, header: Arc<crate::traits::TraitHeader>) {
        if let Ok(mut current) = self.trait_headers.write() {
            current.insert(header);
        }
    }

    pub fn update_static_case_catalogs(
        &self,
        catalogs: &BTreeMap<crate::identity::StaticDomainDeclarationId, Arc<crate::static_case::StaticDomainCaseCatalogProduct>>,
    ) {
        if let Ok(mut current) = self.static_case_catalogs.write() {
            *current = catalogs.clone();
        }
    }

    pub fn update_static_case_signatures(
        &self,
        signatures: &crate::ordered_map::OrderedMap<crate::identity::StaticCaseId, Arc<crate::static_case::StaticCaseSignatureProduct>>,
    ) {
        if let Ok(mut current) = self.static_case_signatures.write() {
            *current = signatures.clone();
        }
    }

    /// Publishes the snapshot's exact static-definition signature products to
    /// type-form resolution. Checked body products may be composed later; the
    /// stable declaration and signature are already final at this stage.
    pub fn update_static_definitions(&self, definitions: &crate::static_definition::StaticDefinitionTable) {
        if let Ok(mut current) = self.static_definitions.write() {
            *current = Arc::new(definitions.clone());
        }
    }

    /// Publishes the snapshot's evaluated static constant products.
    pub fn update_static_constants(&self, constants: &crate::static_constant::StaticConstantTable) {
        if let Ok(mut current) = self.static_constants.write() {
            *current = Arc::new(constants.clone());
        }
    }

    /// Publishes the snapshot's static value store.
    pub fn update_static_values(&self, values: &crate::static_value::StaticValueStore) {
        if let Ok(mut current) = self.static_values.write() {
            *current = Arc::new(values.clone());
        }
    }

    /// Publishes the checked enum and variant declarations for type-form resolution.
    pub fn update_enum_semantics(&self, enum_semantics: &crate::enum_semantics::EnumSemanticTable) {
        if let Ok(mut current) = self.enum_semantics.write() {
            *current = Arc::new(enum_semantics.clone());
        }
    }

    /// Publishes the checked data declarations for static-definition evaluation during type formation.
    pub fn update_data_semantics(&self, data_semantics: &crate::data_semantics::DataSemanticTable) {
        if let Ok(mut current) = self.data_semantics.write() {
            *current = Arc::new(data_semantics.clone());
        }
    }

    pub fn set_pending_algebraic_owners(&self, pending: &BTreeSet<DeclarationId>) {
        if let Ok(mut guard) = self.pending_algebraic_owners.write() {
            *guard = pending.clone();
        }
    }

    pub fn take_pending_owner_guard_hits(&self) -> Vec<DeclarationId> {
        self.pending_owner_guard_hits
            .write()
            .map(|mut hits| std::mem::take(&mut *hits))
            .unwrap_or_default()
    }

    pub fn begin_inhabitance_observation(&self) {
        if let Ok(mut guard) = self.observed_inhabitance_owners.write() {
            *guard = Some(Vec::new());
        }
    }

    pub fn take_inhabitance_observations(&self) -> Vec<(DeclarationId, bool)> {
        self.observed_inhabitance_owners
            .write()
            .ok()
            .and_then(|mut guard| guard.take())
            .unwrap_or_default()
    }

    /// Publishes the class hierarchy for static-definition evaluation during type formation.
    pub fn update_hierarchy(&self, hierarchy: &crate::types::relation::MapTypeHierarchy) {
        if let Ok(mut current) = self.hierarchy.write() {
            *current = Some(Arc::new(hierarchy.clone()));
        }
    }

    /// Publishes portable static callable programs for static-definition evaluation during type formation.
    pub fn update_static_callable_programs(&self, programs: &crate::static_callable::StaticCallableProgramTable) {
        if let Ok(mut current) = self.callable_programs.write() {
            *current = Some(Arc::new(programs.clone()));
        }
    }

    fn is_known_declaration(&self, decl: &DeclarationId) -> bool {
        self.known_declarations.contains(decl) || self.static_definitions.read().ok().is_some_and(|defs| defs.contains_key(decl))
    }
}

impl TypeResolver for LinkedTypeResolver {
    fn resolve_trait_header(&self, declaration: &DeclarationId) -> Option<Arc<crate::traits::TraitHeader>> {
        self.trait_headers.read().ok()?.get(declaration).cloned()
    }

    fn resolve_static_definition(&self, declaration: &DeclarationId) -> Option<Arc<crate::static_definition::StaticDefinitionProduct>> {
        self.static_definitions.read().ok()?.get(declaration).cloned()
    }

    fn static_definitions_table(&self) -> Option<Arc<crate::static_definition::StaticDefinitionTable>> {
        self.static_definitions.read().ok().map(|d| Arc::clone(&*d))
    }

    fn static_constants_table(&self) -> Option<Arc<crate::static_constant::StaticConstantTable>> {
        self.static_constants.read().ok().map(|c| Arc::clone(&*c))
    }

    fn static_values_store(&self) -> Option<crate::static_value::StaticValueStore> {
        self.static_values.read().ok().map(|v| (**v).clone())
    }

    fn resolve_static_constant(
        &self,
        current_module: &ModuleId,
        root: &str,
        members: &[String],
    ) -> Option<(crate::static_constant::StaticConstantId, Arc<crate::static_constant::StaticConstantProduct>)> {
        let constants = self.static_constants.read().ok()?;
        let lookup = |module: ModuleId, name: &str| {
            let id = crate::static_constant::StaticConstantId::new(module, name);
            constants.get(&id).cloned().map(|product| (id, product))
        };
        if members.is_empty() {
            if let Some(found) = lookup(current_module.clone(), root) {
                return Some(found);
            }
            if let Some(semantic) = &self.semantic_linked
                && let Some(sem_mod) = semantic.modules.get(current_module)
                && let Some(binding) = sem_mod.imports.get(root)
                && let SymbolicImportTarget::Binding { symbol: sym, .. } = &binding.target
                && let Some(found) = lookup(sym.module.clone(), &sym.name)
            {
                return Some(found);
            }
            if let Some(linked_mod) = self.linked_module(current_module)
                && let Some(&import_id) = linked_mod.bindings.imports.get::<str>(root)
                && let Some(LinkedReadSpec::Binding(sym)) = linked_mod.linked_reads.get(import_id.0 as usize)
                && let Some(found) = lookup(sym.module.clone(), &sym.name)
            {
                return Some(found);
            }
            if let Some(semantic) = &self.semantic_linked
                && let Some(sem_mod) = semantic.modules.get(current_module)
                && let Some(export) = sem_mod.interface.getter_route(root)
                && let telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol: sym, .. } = &export.target
                && let Some(found) = lookup(sym.module.clone(), &sym.name)
            {
                return Some(found);
            }
            if let Some(linked_mod) = self.linked_module(current_module)
                && let Some(export) = linked_mod.interface.getter_route(root)
                && let telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol: sym, .. } = &export.target
                && let Some(found) = lookup(sym.module.clone(), &sym.name)
            {
                return Some(found);
            }
            None
        } else {
            if members.len() != 1 {
                return None;
            }
            let target_mod = self.resolve_module_alias(current_module, root)?;
            if let Some(semantic) = &self.semantic_linked {
                let export = if let Some(target) = semantic.modules.get(&target_mod) {
                    target.interface.getter_route(&members[0])
                } else if let Some(target) = self.linked_module(&target_mod) {
                    target.interface.getter_route(&members[0])
                } else {
                    None
                };
                if let Some(export) = export
                    && let telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol, .. } = &export.target
                    && let Some(found) = lookup(symbol.module.clone(), &symbol.name)
                {
                    return Some(found);
                }
            }
            if let Some(target) = self.linked_module(&target_mod)
                && let Some(export) = target.interface.getter_route(&members[0])
                && let telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol, .. } = &export.target
                && let Some(found) = lookup(symbol.module.clone(), &symbol.name)
            {
                return Some(found);
            }
            lookup(target_mod, &members[0])
        }
    }

    fn data_semantics_table(&self) -> Option<Arc<crate::data_semantics::DataSemanticTable>> {
        self.data_semantics.read().ok().map(|d| Arc::clone(&*d))
    }

    fn enum_semantics_table(&self) -> Option<Arc<crate::enum_semantics::EnumSemanticTable>> {
        self.enum_semantics.read().ok().map(|e| Arc::clone(&*e))
    }

    fn observe_inhabitance_owner(&self, owner: &DeclarationId, is_enum: bool) {
        if let Ok(mut guard) = self.observed_inhabitance_owners.write()
            && let Some(recorded) = guard.as_mut()
            && !recorded.iter().any(|(d, e)| d == owner && *e == is_enum)
        {
            recorded.push((owner.clone(), is_enum));
        }
    }

    fn observe_missing_inhabitance_owner(&self, owner: &DeclarationId) {
        if let Ok(pending) = self.pending_algebraic_owners.read()
            && pending.contains(owner)
            && let Ok(mut hits) = self.pending_owner_guard_hits.write()
            && !hits.contains(owner)
        {
            hits.push(owner.clone());
        }
    }

    fn class_hierarchy(&self) -> Option<Arc<crate::types::relation::MapTypeHierarchy>> {
        self.hierarchy.read().ok()?.clone()
    }

    fn static_callable_programs_table(&self) -> Option<Arc<crate::static_callable::StaticCallableProgramTable>> {
        self.callable_programs.read().ok()?.clone()
    }

    fn resolve_associated_static_domain(&self, owner: &DeclarationId, name: &str) -> Option<crate::identity::AssociatedStaticDomainDeclarationId> {
        let products = self.associated_type_members.read().ok()?;
        let family = products
            .surfaces
            .get(owner)?
            .families
            .get(&telos_common::selector::SelectorBase::Named(name.to_string()))?;
        if family.kind != crate::associated::AssociatedFamilyKind::StaticDomain {
            return None;
        }
        let crate::associated::AssociatedMemberId::StaticDomain(id) = family.members.first()? else {
            return None;
        };
        Some(id.clone())
    }

    fn resolve_enum_info(&self, owner: &DeclarationId) -> Option<Arc<crate::enum_semantics::EnumInfo>> {
        self.enum_semantics.read().ok()?.enum_info(owner).cloned().map(Arc::new)
    }

    fn resolve_variant_info(&self, variant: &crate::identity::VariantId) -> Option<Arc<crate::enum_semantics::VariantInfo>> {
        self.enum_semantics.read().ok()?.variant_info(variant).cloned().map(Arc::new)
    }

    fn resolve_static_case_catalog(
        &self,
        domain: &crate::identity::StaticDomainDeclarationId,
    ) -> Option<Arc<crate::static_case::StaticDomainCaseCatalogProduct>> {
        self.static_case_catalogs.read().ok()?.get(domain).cloned()
    }

    fn resolve_static_case_signature(&self, case: &crate::identity::StaticCaseId) -> Option<Arc<crate::static_case::StaticCaseSignatureProduct>> {
        self.static_case_signatures.read().ok()?.get(case).cloned()
    }
    fn resolve_associated_type_member(
        &self,
        owner: &DeclarationId,
        selector: &crate::types::type_member::TypeMemberSelector,
    ) -> Option<Arc<crate::db::product::TypeMemberDeclarationProduct>> {
        let id = self.resolve_associated_type_member_id(owner, selector)?;
        self.associated_type_members.read().ok()?.declarations.get(&id).cloned()
    }

    fn resolve_associated_type_member_id(
        &self,
        owner: &DeclarationId,
        selector: &crate::types::type_member::TypeMemberSelector,
    ) -> Option<crate::types::type_member::TypeMemberDeclarationId> {
        let base = match selector {
            crate::types::type_member::TypeMemberSelector::Named(name) => telos_common::selector::SelectorBase::Named(name.to_string()),
            crate::types::type_member::TypeMemberSelector::Subscript => telos_common::selector::SelectorBase::Subscript,
        };
        let products = self.associated_type_members.read().ok()?;
        let family = products.surfaces.get(owner)?.families.get(&base)?;
        let crate::associated::AssociatedMemberId::TypeMember(id) = family.members.first()? else {
            return None;
        };
        Some(id.clone())
    }

    fn resolve_module_alias(&self, current_module: &ModuleId, alias: &str) -> Option<ModuleId> {
        if let Some(semantic) = &self.semantic_linked {
            if let Some(sem_mod) = semantic.modules.get(current_module) {
                if let Some(binding) = sem_mod.imports.get(alias) {
                    if let SymbolicImportTarget::Module(target_mod) = &binding.target {
                        return Some(target_mod.clone());
                    }
                }
            }
        }
        if let Some(linked_mod) = self.linked_module(current_module) {
            if let Some(&import_id) = linked_mod.bindings.imports.get::<str>(alias) {
                if let Some(LinkedReadSpec::Module(target_mod)) = linked_mod.linked_reads.get(import_id.0 as usize) {
                    return Some(target_mod.clone());
                }
            }
        }
        None
    }

    fn resolve_imported_capability(
        &self,
        current_module: &ModuleId,
        name: &str,
        selector: &telos_common::selector::Selector,
    ) -> Option<telos_modules::linker::SymbolicImportBinding> {
        if let Some(semantic) = &self.semantic_linked {
            if let Some(sem_mod) = semantic.modules.get(current_module) {
                if let Some(binding) = sem_mod.imports.capability(name, selector) {
                    return Some(binding.clone());
                }
            }
        }
        None
    }

    fn resolve_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<telos_modules::interface::LinkedModuleRoute> {
        let interface = self
            .semantic_linked
            .as_ref()
            .and_then(|semantic| semantic.modules.get(module).map(|target| &target.interface))
            .or_else(|| self.linked_module(module).map(|target| &target.interface));
        let Some(interface) = interface else {
            return ModuleRouteResolution::Unavailable;
        };
        interface
            .route(selector)
            .cloned()
            .map_or(ModuleRouteResolution::AvailableAbsent, ModuleRouteResolution::AvailablePresent)
    }

    fn resolve_internal_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<crate::module_functions::ModuleBehaviorRoute> {
        let Some(surface) = self.module_behaviors.as_ref().and_then(|surfaces| surfaces.get(module)) else {
            return ModuleRouteResolution::Unavailable;
        };
        surface
            .by_selector(selector)
            .cloned()
            .map_or(ModuleRouteResolution::AvailableAbsent, ModuleRouteResolution::AvailablePresent)
    }

    fn resolve_import_binding_id(&self, current_module: &ModuleId, name: &str) -> Option<telos_modules::identity::SourceImportBindingId> {
        if let Some(semantic) = &self.semantic_linked {
            if let Some(sem_mod) = semantic.modules.get(current_module) {
                if let Some(binding) = sem_mod.imports.get(name) {
                    return Some(binding.id.clone());
                }
            }
        }
        None
    }

    fn resolve_alias_form(&self, declaration: &DeclarationId) -> Option<crate::types::id::TypeId> {
        if let Some(form) = self.alias_form_overrides.borrow().get(declaration) {
            return *form;
        }
        self.retained_alias_forms.get(declaration).copied()
    }

    fn resolve_associated_type_requirement(&self, trait_declaration: &DeclarationId, name: &str) -> Option<crate::traits::AssociatedTypeRequirementId> {
        self.trait_associated_types
            .get(trait_declaration)
            .and_then(|members| members.get(name))
            .cloned()
    }

    fn resolve_type_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        if members.is_empty() {
            // 1. Local declaration in current_module.
            let local_decl = DeclarationId::new(current_module.clone(), root.into());
            if self.is_known_declaration(&local_decl) {
                return Some(local_decl);
            }

            // 2. Selective import binding in current_module.
            if let Some(semantic) = &self.semantic_linked {
                if let Some(sem_mod) = semantic.modules.get(current_module) {
                    if let Some(binding) = sem_mod.imports.get(root) {
                        if let SymbolicImportTarget::Binding { symbol: sym, .. } = &binding.target {
                            let decl = DeclarationId::new(sym.module.clone(), sym.name.clone());
                            if self.is_known_declaration(&decl) {
                                return Some(decl);
                            }
                        }
                    }
                }
            }
            if let Some(linked_mod) = self.linked_module(current_module) {
                if let Some(&import_id) = linked_mod.bindings.imports.get::<str>(root) {
                    if let Some(LinkedReadSpec::Binding(sym)) = linked_mod.linked_reads.get(import_id.0 as usize) {
                        let decl = DeclarationId::new(sym.module.clone(), sym.name.clone());
                        if self.is_known_declaration(&decl) {
                            return Some(decl);
                        }
                    }
                }
            }

            // 3. Re-export/current linked namespace.
            if let Some(semantic) = &self.semantic_linked {
                if let Some(sem_mod) = semantic.modules.get(current_module) {
                    if let Some(export) = sem_mod.interface.getter_route(root) {
                        match &export.target {
                            telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol: sym, .. } => {
                                let decl = DeclarationId::new(sym.module.clone(), sym.name.clone());
                                if self.is_known_declaration(&decl) {
                                    return Some(decl);
                                }
                            }
                            telos_modules::interface::LinkedModuleRouteTarget::Module(_)
                            | telos_modules::interface::LinkedModuleRouteTarget::Function { .. } => {}
                        }
                    }
                }
            }
            if let Some(linked_mod) = self.linked_module(current_module) {
                if let Some(export) = linked_mod.interface.getter_route(root) {
                    match &export.target {
                        telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol: sym, .. } => {
                            let decl = DeclarationId::new(sym.module.clone(), sym.name.clone());
                            if self.is_known_declaration(&decl) {
                                return Some(decl);
                            }
                        }
                        telos_modules::interface::LinkedModuleRouteTarget::Module(_) | telos_modules::interface::LinkedModuleRouteTarget::Function { .. } => {}
                    }
                }
            }

            // 4. Canonical prelude declaration. The map contains only names
            // explicitly admitted by prelude policy and points at their real
            // source-owned DeclarationId.
            if let Some(decl) = self.prelude_types.get(root) {
                let builtin_classifier = crate::typing_builtins::TypingBuiltins::shared().is_some_and(|builtins| builtins.classify(decl).is_some());
                if self.is_known_declaration(decl) || builtin_classifier {
                    return Some(decl.clone());
                }
            }

            None
        } else {
            // Qualified lookup can currently resolve only one declaration
            // member directly from an imported module alias. Until linked
            // products expose namespace traversal for every intermediate
            // component, fail closed rather than reinterpret
            // `root.a.Leaf` as `root.Leaf`.
            if members.len() != 1 {
                return None;
            }
            if let Some(semantic) = &self.semantic_linked {
                if let Some(sem_mod) = semantic.modules.get(current_module) {
                    if let Some(binding) = sem_mod.imports.get(root) {
                        if let SymbolicImportTarget::Module(target_mod) = &binding.target {
                            let export = if let Some(target) = semantic.modules.get(target_mod) {
                                target.interface.getter_route(&members[0])
                            } else if let Some(target) = self.linked_module(target_mod) {
                                target.interface.getter_route(&members[0])
                            } else {
                                None
                            };
                            if let Some(export) = export {
                                if let telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol, .. } = &export.target {
                                    let declaration = DeclarationId::new(symbol.module.clone(), symbol.name.clone());
                                    if self.is_known_declaration(&declaration) {
                                        return Some(declaration);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if let Some(linked_mod) = self.linked_module(current_module) {
                if let Some(&import_id) = linked_mod.bindings.imports.get::<str>(root) {
                    if let Some(LinkedReadSpec::Module(target_mod)) = linked_mod.linked_reads.get(import_id.0 as usize) {
                        let target = self.linked_module(target_mod)?;
                        let export = target.interface.getter_route(&members[0])?;
                        let telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol, .. } = &export.target else {
                            return None;
                        };
                        let declaration = DeclarationId::new(symbol.module.clone(), symbol.name.clone());
                        if self.is_known_declaration(&declaration) {
                            return Some(declaration);
                        }
                    }
                }
            }

            None
        }
    }
}
