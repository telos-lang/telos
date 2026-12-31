//! Source type annotation resolution.

use super::application::TypeApplicationError;
use super::classifier::ClassifierPosition;
use super::evidence::{DynamicReason, EvidenceOrigin, TypeKnowledge, UnknownReason};
use super::id::{KindId, TypeId, TypeParameterId};
use super::kind::{KindApplicationError, KindData};
use super::outcome::{BlockReason, BudgetReport};
use super::parameter::{
    GenericBinderHeader, GenericConstraint, GenericParameterMode, GenericSignature, SelfRole, SelfTypeTerm, TypeParameterData, TypeParameterOwner, TypeTerm,
};
use super::row::{RecordRowTail, SurfaceRestEntry, SurfaceRouteArm, SurfaceRowData, SurfaceRowEntry, SurfaceRowTail, declared_rest_domain};
use super::store::{CallableParameterType, CallableType, StaticArgument, TypeData, TypeStore};
use super::type_lambda::{
    ScopedCallableParameter, ScopedCallableType, ScopedLabeledTypePackElement, ScopedOpenRecord, ScopedPackProjectionLane, ScopedPackRemainder, ScopedPackType,
    ScopedRecordField, ScopedRecordRow, ScopedRecordRowTail, ScopedRecordTail, ScopedTupleElement, ScopedTypeData, TypeLambdaProvenance,
};
use super::type_member::{
    IntrinsicTypeOperation, IntrinsicTypeOwner, ProjectionSubject, TypeLevelProjection, TypeMemberArgument, TypeMemberSelector, lookup_intrinsic_type_operation,
};
use super::variance::Variance;
use crate::declarations::{DeclarationSemanticForm, DeclarationTypeTable, IntrinsicTypeApplication};
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
use crate::field_key::FieldKey;
use crate::identity::{DeclarationId, DispatchSide, ModuleId};
use crate::scalar::StaticInt;
use crate::traits::{AssociatedTypeRequirementId, TraitRef, TraitSurfaceTable};
use num_bigint::BigInt;
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_ast::ast::{
    ClassifierSyntax, ExpansionMode, Expr, GenericArgumentSyntax, GenericConstraintSyntax, GenericParameterBoundSyntax, GenericParameterSyntax,
    ParameterAnnotationSyntax, ParameterDef, ProtocolMember, ProtocolMemberKind, RestMode, TypeAnnotation, TypeAnnotationExpr, VarianceSyntax,
    WhereClauseSyntax,
};
use telos_common::selector::{Selector, SelectorSlot};

/// Lexical type-level binding domain. Row binders cannot be represented as proper value type forms.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypeLevelBinding {
    TypeForm(TypeId),
    RecordRow(TypeParameterId),
    SelectorRow(TypeParameterId),
    StaticValue { index: u32, value_type: TypeId },
}

/// Exact module-route lookup result.
///
/// `Unavailable` means no current linked interface or internal behavior
/// surface can answer the lookup. `AvailableAbsent` is a conclusive negative
/// fact for the exact selector. `AvailablePresent` carries the route owned by
/// that authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModuleRouteResolution<T> {
    /// The module's route authority is not available in this semantic view.
    Unavailable,
    /// The current authority is available and has no exact matching route.
    AvailableAbsent,
    /// The current authority contains the exact route.
    AvailablePresent(T),
}

/// Collects the trait declarations whose surfaces a formation consulted, so the
/// owning checker context can record them as query dependencies. A rejected
/// `any Tr` forms no type, which is why the read is recorded here rather than
/// derived from the formed type.
///
/// Clones share one collection. Equality ignores the collected contents: the
/// sink is an output channel, not part of a site's identity.
#[derive(Clone, Default)]
pub struct SurfaceReadSink(Arc<std::sync::Mutex<std::collections::BTreeSet<DeclarationId>>>);

impl SurfaceReadSink {
    /// Records that the surface of `declaration` was consulted.
    pub fn record(&self, declaration: &DeclarationId) {
        if let Ok(mut reads) = self.0.lock() {
            reads.insert(declaration.clone());
        }
    }

    /// Returns every declaration recorded so far.
    pub fn snapshot(&self) -> Vec<DeclarationId> {
        self.0.lock().map(|reads| reads.iter().cloned().collect()).unwrap_or_default()
    }
}

impl std::fmt::Debug for SurfaceReadSink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("SurfaceReadSink")
    }
}

impl PartialEq for SurfaceReadSink {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for SurfaceReadSink {}

/// Context used while lowering source type forms.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypeFormationSite {
    pub module: ModuleId,
    pub self_term: Option<SelfTypeTerm>,
    pub self_type_override: Option<TypeId>,
    /// Exact trait contexts available to this source declaration.
    pub associated_type_contexts: Vec<AssociatedTypeFormationContext>,
    pub generic_evidence: Option<crate::generic_evidence::GenericEvidenceEnvironment>,
    /// Lexically scoped type forms supplied by static iteration or another
    /// checker-owned static binding overlay. These shadow resolver bindings.
    pub type_level_binding_overrides: BTreeMap<String, TypeLevelBinding>,
    /// Elaborated trait surfaces, when the caller has them. Formation of
    /// `any Tr` checks dispatchability against them; without a handle the
    /// existential forms optimistically and use sites still refuse it.
    pub trait_surfaces: Option<Arc<TraitSurfaceTable>>,
    /// Receives the declaration of every trait surface this formation reads.
    pub surface_reads: Option<SurfaceReadSink>,
}

/// Trait-owned context used to form symbolic associated-type projections.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssociatedTypeFormationContext {
    pub trait_ref: TraitRef,
    pub associated_types: BTreeMap<String, AssociatedTypeRequirementId>,
}

impl TypeFormationSite {
    pub fn module(module: ModuleId) -> Self {
        Self {
            module,
            self_term: None,
            self_type_override: None,
            associated_type_contexts: Vec::new(),
            generic_evidence: None,
            type_level_binding_overrides: BTreeMap::new(),
            trait_surfaces: None,
            surface_reads: None,
        }
    }

    pub fn member(module: ModuleId, owner: DeclarationId, side: DispatchSide) -> Self {
        Self {
            module,
            self_term: Some(SelfTypeTerm {
                owner,
                side,
                role: SelfRole::InstanceType,
            }),
            self_type_override: None,
            associated_type_contexts: Vec::new(),
            generic_evidence: None,
            type_level_binding_overrides: BTreeMap::new(),
            trait_surfaces: None,
            surface_reads: None,
        }
    }

    pub fn trait_member(
        module: ModuleId,
        owner: DeclarationId,
        side: DispatchSide,
        trait_ref: TraitRef,
        associated_types: BTreeMap<String, AssociatedTypeRequirementId>,
    ) -> Self {
        Self {
            module,
            self_term: Some(SelfTypeTerm {
                owner,
                side,
                role: SelfRole::InstanceType,
            }),
            self_type_override: None,
            associated_type_contexts: vec![AssociatedTypeFormationContext { trait_ref, associated_types }],
            generic_evidence: None,
            type_level_binding_overrides: BTreeMap::new(),
            trait_surfaces: None,
            surface_reads: None,
        }
    }

    /// Supplies the exact trait contexts available to a source member shared
    /// by multiple conformances.
    pub fn with_associated_type_contexts(mut self, contexts: Vec<AssociatedTypeFormationContext>) -> Self {
        self.associated_type_contexts = contexts;
        self
    }

    /// Supplies the sink that records which trait surfaces formation reads.
    pub fn with_surface_reads(mut self, sink: SurfaceReadSink) -> Self {
        self.surface_reads = Some(sink);
        self
    }

    /// Supplies the elaborated trait surfaces used to check `any Tr` formation.
    pub fn with_trait_surfaces(mut self, surfaces: Arc<TraitSurfaceTable>) -> Self {
        self.trait_surfaces = Some(surfaces);
        self
    }

    pub fn with_self_type_override(mut self, self_type: TypeId) -> Self {
        self.self_type_override = Some(self_type);
        self
    }

    pub fn with_self_dispatch_side(mut self, side: DispatchSide) -> Self {
        if let Some(self_term) = &mut self.self_term {
            self_term.side = side;
        }
        self
    }

    pub fn with_generic_evidence(mut self, generic_evidence: crate::generic_evidence::GenericEvidenceEnvironment) -> Self {
        self.generic_evidence = Some(generic_evidence);
        self
    }

    /// Adds checker-owned lexical type-level bindings, with later overlays
    /// shadowing earlier resolver bindings of the same name.
    pub fn with_type_level_binding_overrides(mut self, bindings: &BTreeMap<String, TypeLevelBinding>) -> Self {
        self.type_level_binding_overrides.extend(bindings.clone());
        self
    }

    pub(crate) fn resolve_type_level_binding(&self, resolver: &dyn TypeResolver, name: &str) -> Option<TypeLevelBinding> {
        self.type_level_binding_overrides
            .get(name)
            .copied()
            .or_else(|| resolver.resolve_type_level_binding(name))
    }

    fn active_associated_type_contexts(&self) -> impl Iterator<Item = &AssociatedTypeFormationContext> {
        self.associated_type_contexts.iter()
    }
}

/// Builds the binding used by a generic resolver without constructing `TypeData::Parameter` for rows.
pub fn type_level_binding_for_parameter(store: &mut TypeStore, parameter_id: TypeParameterId) -> TypeLevelBinding {
    let kind = store.type_parameter(parameter_id).kind;
    if kind == KindId::RECORD_ROW {
        TypeLevelBinding::RecordRow(parameter_id)
    } else if kind == KindId::SELECTOR_ROW {
        TypeLevelBinding::SelectorRow(parameter_id)
    } else {
        TypeLevelBinding::TypeForm(store.parameter_form(parameter_id))
    }
}

/// Resolves type names to declaration identities or builtins.
pub trait TypeResolver {
    /// Resolve an unqualified or qualified nominal type name to a DeclarationId.
    fn resolve_type_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId>;

    /// Returns an owner-computed projection for this exact computed Record
    /// key syntax node. This is a read-only handoff: implementations must not
    /// check or evaluate the key expression here.
    fn projected_record_key(&self, _syntax: &telos_ast::ast::RecordKeySyntax) -> Option<crate::static_key::ProjectedRecordKeyFact> {
        None
    }

    /// Resolve a trait name at a conformance-bound formation site.
    ///
    /// Implementations that track semantic dependencies may distinguish the
    /// trait-header contract from an ordinary nominal declaration shell.
    fn resolve_trait_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        self.resolve_type_name(current_module, root, members)
    }

    /// Retrieves the published generic contract for a resolved trait.
    fn resolve_trait_header(&self, _declaration: &DeclarationId) -> Option<Arc<crate::traits::TraitHeader>> {
        None
    }

    /// Resolve an in-scope type-level binding, including row-domain binders.
    fn resolve_type_level_binding(&self, _name: &str) -> Option<TypeLevelBinding> {
        None
    }

    /// Resolve a declaration-backed transparent alias form after name lookup.
    fn resolve_alias_form(&self, _declaration: &DeclarationId) -> Option<TypeId> {
        None
    }

    /// Retrieves the canonical static-definition signature for an already
    /// resolved declaration. Static-application checking uses this exact
    /// product instead of looking up parameter names or reconstructing domains.
    fn resolve_static_definition(&self, _declaration: &DeclarationId) -> Option<std::sync::Arc<crate::static_definition::StaticDefinitionProduct>> {
        None
    }

    /// Returns the snapshot's shared static definition table if available.
    fn static_definitions_table(&self) -> Option<std::sync::Arc<crate::static_definition::StaticDefinitionTable>> {
        None
    }

    /// Returns the snapshot's shared static constant table if available.
    fn static_constants_table(&self) -> Option<std::sync::Arc<crate::static_constant::StaticConstantTable>> {
        None
    }

    /// Returns the snapshot's shared static value store if available.
    fn static_values_store(&self) -> Option<crate::static_value::StaticValueStore> {
        None
    }

    /// Resolves a module-scoped `const` binding referenced inside a type annotation
    /// value argument, returning its canonical identity and evaluated product.
    fn resolve_static_constant(
        &self,
        _current_module: &ModuleId,
        _root: &str,
        _members: &[String],
    ) -> Option<(
        crate::static_constant::StaticConstantId,
        std::sync::Arc<crate::static_constant::StaticConstantProduct>,
    )> {
        None
    }

    /// Records declaration products consumed by exact inhabitance proofs.
    /// Tracking resolver overlays forward this to their query owner.
    fn observe_inhabitance_owner(&self, _owner: &DeclarationId, _is_enum: bool) {}

    /// Notifies the resolver when an exact inhabitance proof finds no checked
    /// data or enum product for `owner`. Used by the scheduler's pending-owner
    /// guard; non-recording for ordinary non-algebraic declarations.
    fn observe_missing_inhabitance_owner(&self, _owner: &DeclarationId) {}

    /// Returns the snapshot's shared checked data table if available.
    fn data_semantics_table(&self) -> Option<std::sync::Arc<crate::data_semantics::DataSemanticTable>> {
        None
    }

    /// Returns the snapshot's shared checked enum table if available.
    fn enum_semantics_table(&self) -> Option<std::sync::Arc<crate::enum_semantics::EnumSemanticTable>> {
        None
    }

    /// Returns the snapshot's class hierarchy if available.
    fn class_hierarchy(&self) -> Option<std::sync::Arc<crate::types::relation::MapTypeHierarchy>> {
        None
    }

    /// Returns the snapshot's portable static callable programs if available.
    fn static_callable_programs_table(&self) -> Option<std::sync::Arc<crate::static_callable::StaticCallableProgramTable>> {
        None
    }

    /// Compatibility lookup for expression/type-form consumers that accept only ordinary type forms.
    fn resolve_type_parameter(&self, name: &str) -> Option<TypeId> {
        match self.resolve_type_level_binding(name) {
            Some(TypeLevelBinding::TypeForm(form)) => Some(form),
            Some(TypeLevelBinding::RecordRow(_)) | Some(TypeLevelBinding::SelectorRow(_)) | Some(TypeLevelBinding::StaticValue { .. }) | None => None,
        }
    }

    /// Resolve an imported module alias in the current module context.
    fn resolve_module_alias(&self, _current_module: &ModuleId, _alias: &str) -> Option<ModuleId> {
        None
    }

    /// Resolve an imported callable capability by name and exact selector in the current module context.
    fn resolve_imported_capability(
        &self,
        _current_module: &ModuleId,
        _name: &str,
        _selector: &telos_common::selector::Selector,
    ) -> Option<telos_modules::linker::SymbolicImportBinding> {
        None
    }

    /// Resolve an exact public route in `module`.
    fn resolve_module_route(
        &self,
        _module: &ModuleId,
        _selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<telos_modules::interface::LinkedModuleRoute> {
        ModuleRouteResolution::Unavailable
    }

    /// Resolve an exact route on the module's internal behavior surface.
    fn resolve_internal_module_route(
        &self,
        _module: &ModuleId,
        _selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<crate::module_functions::ModuleBehaviorRoute> {
        ModuleRouteResolution::Unavailable
    }

    /// Resolve an imported binding identity for this root name in the current module context.
    fn resolve_import_binding_id(&self, _current_module: &ModuleId, _name: &str) -> Option<telos_modules::identity::SourceImportBindingId> {
        None
    }

    /// Resolve an associated type requirement by trait declaration and member name.
    fn resolve_associated_type_requirement(&self, _trait_declaration: &DeclarationId, _name: &str) -> Option<AssociatedTypeRequirementId> {
        None
    }

    /// Selects a source type-member only through the published associated
    /// surface, then returns its checked declaration product by stable identity.
    fn resolve_associated_type_member(
        &self,
        _owner: &DeclarationId,
        _selector: &TypeMemberSelector,
    ) -> Option<std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>> {
        None
    }

    /// Resolves the stable identity selected by the published associated
    /// surface, independently of whether its checked product is available.
    fn resolve_associated_type_member_id(
        &self,
        owner: &DeclarationId,
        selector: &TypeMemberSelector,
    ) -> Option<crate::types::type_member::TypeMemberDeclarationId> {
        self.resolve_associated_type_member(owner, selector).map(|product| product.id.clone())
    }

    /// Retrieves the declaration-owned case set for an already resolved static domain.
    fn resolve_static_case_catalog(
        &self,
        _domain: &crate::identity::StaticDomainDeclarationId,
    ) -> Option<std::sync::Arc<crate::static_case::StaticDomainCaseCatalogProduct>> {
        None
    }

    /// Retrieves the checked constructor contract for one selected static case.
    fn resolve_static_case_signature(&self, _case: &crate::identity::StaticCaseId) -> Option<std::sync::Arc<crate::static_case::StaticCaseSignatureProduct>> {
        None
    }

    /// Selects an associated static domain only through the owner's namespace surface.
    fn resolve_associated_static_domain(&self, _owner: &DeclarationId, _name: &str) -> Option<crate::identity::AssociatedStaticDomainDeclarationId> {
        None
    }

    /// Retrieves checked enum semantics for an already resolved nominal declaration.
    fn resolve_enum_info(&self, _owner: &DeclarationId) -> Option<std::sync::Arc<crate::enum_semantics::EnumInfo>> {
        None
    }

    /// Retrieves checked variant semantics for one exact variant identity.
    fn resolve_variant_info(&self, _variant: &crate::identity::VariantId) -> Option<std::sync::Arc<crate::enum_semantics::VariantInfo>> {
        None
    }
}

/// Resolver overlay for owner-computed Record key facts. The publishing owner
/// checks and projects expressions before constructing this view; normal type
/// resolution continues through `parent` unchanged.
pub struct ProjectedRecordKeyResolver<'a> {
    pub parent: &'a dyn TypeResolver,
    pub projections: &'a crate::static_key::ProjectedRecordKeySet<'a>,
}

impl TypeResolver for ProjectedRecordKeyResolver<'_> {
    fn resolve_type_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        self.parent.resolve_type_name(current_module, root, members)
    }

    fn projected_record_key(&self, syntax: &telos_ast::ast::RecordKeySyntax) -> Option<crate::static_key::ProjectedRecordKeyFact> {
        self.projections.fact_for(syntax).cloned()
    }

    fn resolve_trait_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        self.parent.resolve_trait_name(current_module, root, members)
    }

    fn resolve_trait_header(&self, declaration: &DeclarationId) -> Option<Arc<crate::traits::TraitHeader>> {
        self.parent.resolve_trait_header(declaration)
    }

    fn resolve_type_level_binding(&self, name: &str) -> Option<TypeLevelBinding> {
        self.parent.resolve_type_level_binding(name)
    }

    fn resolve_alias_form(&self, declaration: &DeclarationId) -> Option<TypeId> {
        self.parent.resolve_alias_form(declaration)
    }

    fn resolve_static_definition(&self, declaration: &DeclarationId) -> Option<std::sync::Arc<crate::static_definition::StaticDefinitionProduct>> {
        self.parent.resolve_static_definition(declaration)
    }

    fn static_definitions_table(&self) -> Option<std::sync::Arc<crate::static_definition::StaticDefinitionTable>> {
        self.parent.static_definitions_table()
    }

    fn static_constants_table(&self) -> Option<std::sync::Arc<crate::static_constant::StaticConstantTable>> {
        self.parent.static_constants_table()
    }

    fn static_values_store(&self) -> Option<crate::static_value::StaticValueStore> {
        self.parent.static_values_store()
    }

    fn resolve_static_constant(
        &self,
        current_module: &ModuleId,
        root: &str,
        members: &[String],
    ) -> Option<(
        crate::static_constant::StaticConstantId,
        std::sync::Arc<crate::static_constant::StaticConstantProduct>,
    )> {
        self.parent.resolve_static_constant(current_module, root, members)
    }

    fn observe_inhabitance_owner(&self, owner: &DeclarationId, is_enum: bool) {
        self.parent.observe_inhabitance_owner(owner, is_enum);
    }

    fn observe_missing_inhabitance_owner(&self, owner: &DeclarationId) {
        self.parent.observe_missing_inhabitance_owner(owner);
    }

    fn data_semantics_table(&self) -> Option<std::sync::Arc<crate::data_semantics::DataSemanticTable>> {
        self.parent.data_semantics_table()
    }

    fn enum_semantics_table(&self) -> Option<std::sync::Arc<crate::enum_semantics::EnumSemanticTable>> {
        self.parent.enum_semantics_table()
    }

    fn class_hierarchy(&self) -> Option<std::sync::Arc<crate::types::relation::MapTypeHierarchy>> {
        self.parent.class_hierarchy()
    }

    fn static_callable_programs_table(&self) -> Option<std::sync::Arc<crate::static_callable::StaticCallableProgramTable>> {
        self.parent.static_callable_programs_table()
    }

    fn resolve_module_alias(&self, current_module: &ModuleId, alias: &str) -> Option<ModuleId> {
        self.parent.resolve_module_alias(current_module, alias)
    }

    fn resolve_imported_capability(
        &self,
        current_module: &ModuleId,
        name: &str,
        selector: &telos_common::selector::Selector,
    ) -> Option<telos_modules::linker::SymbolicImportBinding> {
        self.parent.resolve_imported_capability(current_module, name, selector)
    }

    fn resolve_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<telos_modules::interface::LinkedModuleRoute> {
        self.parent.resolve_module_route(module, selector)
    }

    fn resolve_internal_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<crate::module_functions::ModuleBehaviorRoute> {
        self.parent.resolve_internal_module_route(module, selector)
    }

    fn resolve_associated_type_requirement(&self, trait_declaration: &DeclarationId, name: &str) -> Option<AssociatedTypeRequirementId> {
        self.parent.resolve_associated_type_requirement(trait_declaration, name)
    }

    fn resolve_associated_type_member(
        &self,
        owner: &DeclarationId,
        selector: &TypeMemberSelector,
    ) -> Option<std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>> {
        self.parent.resolve_associated_type_member(owner, selector)
    }

    fn resolve_associated_type_member_id(
        &self,
        owner: &DeclarationId,
        selector: &TypeMemberSelector,
    ) -> Option<crate::types::type_member::TypeMemberDeclarationId> {
        self.parent.resolve_associated_type_member_id(owner, selector)
    }

    fn resolve_static_case_catalog(
        &self,
        domain: &crate::identity::StaticDomainDeclarationId,
    ) -> Option<std::sync::Arc<crate::static_case::StaticDomainCaseCatalogProduct>> {
        self.parent.resolve_static_case_catalog(domain)
    }

    fn resolve_static_case_signature(&self, case: &crate::identity::StaticCaseId) -> Option<std::sync::Arc<crate::static_case::StaticCaseSignatureProduct>> {
        self.parent.resolve_static_case_signature(case)
    }

    fn resolve_associated_static_domain(&self, owner: &DeclarationId, name: &str) -> Option<crate::identity::AssociatedStaticDomainDeclarationId> {
        self.parent.resolve_associated_static_domain(owner, name)
    }

    fn resolve_enum_info(&self, owner: &DeclarationId) -> Option<std::sync::Arc<crate::enum_semantics::EnumInfo>> {
        self.parent.resolve_enum_info(owner)
    }

    fn resolve_variant_info(&self, variant: &crate::identity::VariantId) -> Option<std::sync::Arc<crate::enum_semantics::VariantInfo>> {
        self.parent.resolve_variant_info(variant)
    }
}

/// A scoped type resolver overlaying lexical type parameters on top of a parent resolver.
pub struct ScopedTypeResolver<'a> {
    pub parent: &'a dyn TypeResolver,
    pub type_parameters: std::collections::HashMap<String, TypeLevelBinding>,
}

impl<'a> TypeResolver for ScopedTypeResolver<'a> {
    fn resolve_type_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        self.parent.resolve_type_name(current_module, root, members)
    }

    fn projected_record_key(&self, syntax: &telos_ast::ast::RecordKeySyntax) -> Option<crate::static_key::ProjectedRecordKeyFact> {
        self.parent.projected_record_key(syntax)
    }

    fn resolve_trait_name(&self, current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        self.parent.resolve_trait_name(current_module, root, members)
    }

    fn resolve_trait_header(&self, declaration: &DeclarationId) -> Option<Arc<crate::traits::TraitHeader>> {
        self.parent.resolve_trait_header(declaration)
    }

    fn resolve_type_level_binding(&self, name: &str) -> Option<TypeLevelBinding> {
        if let Some(&binding) = self.type_parameters.get(name) {
            Some(binding)
        } else {
            self.parent.resolve_type_level_binding(name)
        }
    }

    fn resolve_alias_form(&self, declaration: &DeclarationId) -> Option<TypeId> {
        self.parent.resolve_alias_form(declaration)
    }

    fn resolve_static_definition(&self, declaration: &DeclarationId) -> Option<std::sync::Arc<crate::static_definition::StaticDefinitionProduct>> {
        self.parent.resolve_static_definition(declaration)
    }

    fn static_definitions_table(&self) -> Option<std::sync::Arc<crate::static_definition::StaticDefinitionTable>> {
        self.parent.static_definitions_table()
    }

    fn static_constants_table(&self) -> Option<std::sync::Arc<crate::static_constant::StaticConstantTable>> {
        self.parent.static_constants_table()
    }

    fn static_values_store(&self) -> Option<crate::static_value::StaticValueStore> {
        self.parent.static_values_store()
    }

    fn resolve_static_constant(
        &self,
        current_module: &ModuleId,
        root: &str,
        members: &[String],
    ) -> Option<(
        crate::static_constant::StaticConstantId,
        std::sync::Arc<crate::static_constant::StaticConstantProduct>,
    )> {
        self.parent.resolve_static_constant(current_module, root, members)
    }

    fn observe_inhabitance_owner(&self, owner: &DeclarationId, is_enum: bool) {
        self.parent.observe_inhabitance_owner(owner, is_enum);
    }

    fn observe_missing_inhabitance_owner(&self, owner: &DeclarationId) {
        self.parent.observe_missing_inhabitance_owner(owner);
    }

    fn data_semantics_table(&self) -> Option<std::sync::Arc<crate::data_semantics::DataSemanticTable>> {
        self.parent.data_semantics_table()
    }

    fn enum_semantics_table(&self) -> Option<std::sync::Arc<crate::enum_semantics::EnumSemanticTable>> {
        self.parent.enum_semantics_table()
    }

    fn class_hierarchy(&self) -> Option<std::sync::Arc<crate::types::relation::MapTypeHierarchy>> {
        self.parent.class_hierarchy()
    }

    fn static_callable_programs_table(&self) -> Option<std::sync::Arc<crate::static_callable::StaticCallableProgramTable>> {
        self.parent.static_callable_programs_table()
    }

    fn resolve_module_alias(&self, current_module: &ModuleId, alias: &str) -> Option<ModuleId> {
        self.parent.resolve_module_alias(current_module, alias)
    }

    fn resolve_imported_capability(
        &self,
        current_module: &ModuleId,
        name: &str,
        selector: &telos_common::selector::Selector,
    ) -> Option<telos_modules::linker::SymbolicImportBinding> {
        self.parent.resolve_imported_capability(current_module, name, selector)
    }

    fn resolve_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<telos_modules::interface::LinkedModuleRoute> {
        self.parent.resolve_module_route(module, selector)
    }

    fn resolve_internal_module_route(
        &self,
        module: &ModuleId,
        selector: &telos_common::selector::Selector,
    ) -> ModuleRouteResolution<crate::module_functions::ModuleBehaviorRoute> {
        self.parent.resolve_internal_module_route(module, selector)
    }

    fn resolve_import_binding_id(&self, current_module: &ModuleId, name: &str) -> Option<telos_modules::identity::SourceImportBindingId> {
        self.parent.resolve_import_binding_id(current_module, name)
    }

    fn resolve_associated_type_requirement(&self, trait_declaration: &DeclarationId, name: &str) -> Option<AssociatedTypeRequirementId> {
        self.parent.resolve_associated_type_requirement(trait_declaration, name)
    }

    fn resolve_associated_type_member(
        &self,
        owner: &DeclarationId,
        selector: &TypeMemberSelector,
    ) -> Option<std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>> {
        self.parent.resolve_associated_type_member(owner, selector)
    }

    fn resolve_associated_type_member_id(
        &self,
        owner: &DeclarationId,
        selector: &TypeMemberSelector,
    ) -> Option<crate::types::type_member::TypeMemberDeclarationId> {
        self.parent.resolve_associated_type_member_id(owner, selector)
    }

    fn resolve_static_case_catalog(
        &self,
        domain: &crate::identity::StaticDomainDeclarationId,
    ) -> Option<std::sync::Arc<crate::static_case::StaticDomainCaseCatalogProduct>> {
        self.parent.resolve_static_case_catalog(domain)
    }

    fn resolve_static_case_signature(&self, case: &crate::identity::StaticCaseId) -> Option<std::sync::Arc<crate::static_case::StaticCaseSignatureProduct>> {
        self.parent.resolve_static_case_signature(case)
    }

    fn resolve_associated_static_domain(&self, owner: &DeclarationId, name: &str) -> Option<crate::identity::AssociatedStaticDomainDeclarationId> {
        self.parent.resolve_associated_static_domain(owner, name)
    }

    fn resolve_enum_info(&self, owner: &DeclarationId) -> Option<std::sync::Arc<crate::enum_semantics::EnumInfo>> {
        self.parent.resolve_enum_info(owner)
    }

    fn resolve_variant_info(&self, variant: &crate::identity::VariantId) -> Option<std::sync::Arc<crate::enum_semantics::VariantInfo>> {
        self.parent.resolve_variant_info(variant)
    }
}

/// A standard resolver holding local declarations, imported declarations, and builtins.
#[derive(Clone, Debug, Default)]
pub struct SimpleTypeResolver {
    pub declarations: std::collections::HashMap<String, DeclarationId>,
    pub type_parameters: std::collections::HashMap<String, TypeLevelBinding>,
    pub associated_types: std::collections::HashMap<(DeclarationId, String), AssociatedTypeRequirementId>,
    pub associated_surfaces: std::collections::HashMap<DeclarationId, std::sync::Arc<crate::associated::AssociatedSurface>>,
    pub type_member_declarations:
        std::collections::HashMap<super::type_member::TypeMemberDeclarationId, std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>>,
}

impl SimpleTypeResolver {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, name: impl Into<String>, decl: DeclarationId) {
        self.declarations.insert(name.into(), decl);
    }

    pub fn insert_associated_type(&mut self, trait_decl: DeclarationId, name: impl Into<String>, req: AssociatedTypeRequirementId) {
        self.associated_types.insert((trait_decl, name.into()), req);
    }

    pub fn insert_parameter(&mut self, name: impl Into<String>, ty: crate::types::id::TypeId) {
        self.insert_type_form_binding(name, ty);
    }

    pub fn insert_type_form_binding(&mut self, name: impl Into<String>, form: TypeId) {
        self.type_parameters.insert(name.into(), TypeLevelBinding::TypeForm(form));
    }

    pub fn insert_record_row_binding(&mut self, name: impl Into<String>, parameter_id: TypeParameterId) {
        self.type_parameters.insert(name.into(), TypeLevelBinding::RecordRow(parameter_id));
    }
}

impl TypeResolver for SimpleTypeResolver {
    fn resolve_type_name(&self, _current_module: &ModuleId, root: &str, members: &[String]) -> Option<DeclarationId> {
        if members.is_empty() {
            self.declarations.get(root).cloned()
        } else {
            let full = format!("{}.{}", root, members.join("."));
            self.declarations.get(&full).cloned()
        }
    }

    fn resolve_type_level_binding(&self, name: &str) -> Option<TypeLevelBinding> {
        self.type_parameters.get(name).copied()
    }

    fn resolve_associated_type_requirement(&self, trait_declaration: &DeclarationId, name: &str) -> Option<AssociatedTypeRequirementId> {
        self.associated_types.get(&(trait_declaration.clone(), name.to_string())).cloned()
    }

    fn resolve_associated_type_member(
        &self,
        owner: &DeclarationId,
        selector: &TypeMemberSelector,
    ) -> Option<std::sync::Arc<crate::db::product::TypeMemberDeclarationProduct>> {
        let base = match selector {
            TypeMemberSelector::Named(name) => telos_common::selector::SelectorBase::Named(name.to_string()),
            TypeMemberSelector::Subscript => telos_common::selector::SelectorBase::Subscript,
        };
        let family = self.associated_surfaces.get(owner)?.families.get(&base)?;
        let crate::associated::AssociatedMemberId::TypeMember(id) = family.members.first()? else {
            return None;
        };
        self.type_member_declarations.get(id).cloned()
    }
}

/// Reason a source type form is unavailable because its declaration product is absent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeFormationMissing {
    Annotation,
    DeclarationProduct(DeclarationId),
}

/// Reason source type-form resolution cannot identify a declaration yet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeFormationUnresolved {
    Name(Box<str>),
    SelfOutsideOwner,
    ComputedStaticKey(crate::static_key::RecordKeyUseId),
}

/// Reason a source type form is malformed or violates formation rules.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeFormationInvalid {
    Syntax,
    InvalidKindSyntax,
    ExpectedProperType { actual: KindId },
    ExpectedStaticDomain { actual: KindId },
    NotAConstructor,
    TooManyTypeArguments,
    TypeArgumentKindMismatch,
    MalformedTypeLambda,
    DuplicateRecordField(FieldKey),
    RecordKeyNotStatic,
    InvalidRecordFieldKey,
    GenericConstraintOperandNotType,
    InvalidVariance,
    RecordRowTailKindMismatch { actual: KindId },
    UnsupportedRecordRowBinderSite,
    UnsupportedTraitStaticDomainBinder,
}

/// Result of resolving an AST type annotation into a type form.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeFormationOutcome<T> {
    Ready(T),
    Dynamic,
    Missing(TypeFormationMissing),
    Unresolved(TypeFormationUnresolved),
    Invalid(TypeFormationInvalid),
    Blocked(BlockReason),
    Cancelled,
    BudgetExceeded(BudgetReport),
    InternalFailure(String),
}

pub type TypeFormResolution = TypeFormationOutcome<TypeId>;
pub type KindResolution = TypeFormationOutcome<KindId>;

impl<T> TypeFormationOutcome<T> {
    pub fn ready(value: T) -> Self {
        Self::Ready(value)
    }

    pub fn as_ready(&self) -> Option<&T> {
        match self {
            Self::Ready(value) => Some(value),
            _ => None,
        }
    }

    pub fn into_ready(self) -> Option<T> {
        match self {
            Self::Ready(value) => Some(value),
            _ => None,
        }
    }

    pub fn is_terminal_failure(&self) -> bool {
        matches!(
            self,
            Self::Missing(_) | Self::Unresolved(_) | Self::Invalid(_) | Self::Blocked(_) | Self::Cancelled | Self::BudgetExceeded(_) | Self::InternalFailure(_)
        )
    }

    pub fn map_ready<U>(self, map: impl FnOnce(T) -> U) -> TypeFormationOutcome<U> {
        match self {
            Self::Ready(value) => TypeFormationOutcome::Ready(map(value)),
            Self::Dynamic => TypeFormationOutcome::Dynamic,
            Self::Missing(reason) => TypeFormationOutcome::Missing(reason),
            Self::Unresolved(reason) => TypeFormationOutcome::Unresolved(reason),
            Self::Invalid(reason) => TypeFormationOutcome::Invalid(reason),
            Self::Blocked(reason) => TypeFormationOutcome::Blocked(reason),
            Self::Cancelled => TypeFormationOutcome::Cancelled,
            Self::BudgetExceeded(report) => TypeFormationOutcome::BudgetExceeded(report),
            Self::InternalFailure(failure) => TypeFormationOutcome::InternalFailure(failure),
        }
    }

    pub fn and_then<U>(self, next: impl FnOnce(T) -> TypeFormationOutcome<U>) -> TypeFormationOutcome<U> {
        match self {
            Self::Ready(value) => next(value),
            Self::Dynamic => TypeFormationOutcome::Dynamic,
            Self::Missing(reason) => TypeFormationOutcome::Missing(reason),
            Self::Unresolved(reason) => TypeFormationOutcome::Unresolved(reason),
            Self::Invalid(reason) => TypeFormationOutcome::Invalid(reason),
            Self::Blocked(reason) => TypeFormationOutcome::Blocked(reason),
            Self::Cancelled => TypeFormationOutcome::Cancelled,
            Self::BudgetExceeded(report) => TypeFormationOutcome::BudgetExceeded(report),
            Self::InternalFailure(failure) => TypeFormationOutcome::InternalFailure(failure),
        }
    }
}

/// Resolves a kind syntax node to a canonical [`KindId`] without recovering invalid syntax.
pub fn resolve_kind_syntax(store: &mut TypeStore, kind: &ClassifierSyntax) -> KindResolution {
    if let Some(resolved) = legacy_kind_spelling(kind.bare_name()) {
        return KindResolution::Ready(resolved);
    }
    match kind {
        ClassifierSyntax::Form(form) if matches!(form.expr, TypeAnnotationExpr::Application { .. }) => {
            // During canonical Universe bootstrap the pack aliases have not
            // been lowered yet. Recognize their closed classifier spellings
            // here, without creating a second alias-resolution path for
            // ordinary user code.
            let TypeAnnotationExpr::Application { origin, arguments, .. } = &form.expr else {
                unreachable!()
            };
            let TypeAnnotationExpr::Reference(reference) = &origin.expr else {
                return KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax);
            };
            let Some(GenericArgumentSyntax::Single(argument)) = arguments.first() else {
                return KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax);
            };
            let TypeAnnotationExpr::Reference(argument) = &argument.expr else {
                return KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax);
            };
            if argument.root != "Type" || !argument.members.is_empty() || arguments.len() != 1 || !reference.members.is_empty() {
                return KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax);
            }
            match reference.root.as_str() {
                "PositionalPack" => KindResolution::Ready(KindId::POSITIONAL_TYPE_PACK),
                "LabeledPack" => KindResolution::Ready(KindId::LABELED_TYPE_PACK),
                "CompletePack" => KindResolution::Ready(KindId::COMPLETE_TYPE_PACK),
                _ => KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax),
            }
        }
        ClassifierSyntax::Form(form) => {
            // The canonical Universe bootstrap has no declaration resolver yet,
            // so intrinsic static domains must be recognized from their source
            // spelling at this boundary. Ordinary contextual resolution below
            // remains responsible for user-defined and associated domains.
            if matches!(&form.expr, TypeAnnotationExpr::Reference(reference) if reference.root == "Int" && reference.members.is_empty()) {
                KindResolution::Ready(store.static_domain_kind(store.const_int_domain()))
            } else {
                KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax)
            }
        }
        ClassifierSyntax::Grouped { inner, .. } => resolve_kind_syntax(store, inner),
        ClassifierSyntax::Arrow { parameters, result, .. } => {
            let mut parameter_kinds = Vec::with_capacity(parameters.len());
            for parameter in parameters {
                if parameter.mode.is_some() {
                    return KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax);
                }
                match resolve_kind_syntax(store, &parameter.classifier) {
                    KindResolution::Ready(kind) => parameter_kinds.push(kind),
                    other => return other,
                }
            }
            match resolve_kind_syntax(store, result) {
                KindResolution::Ready(result) => KindResolution::Ready(store.arrow_kind_from_kinds(&parameter_kinds, result)),
                other => other,
            }
        }
        ClassifierSyntax::Invalid { .. } => KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax),
    }
}

/// Maps the retired built-in kind spellings to their canonical [`KindId`] until P1 phase 2 replaces them.
fn legacy_kind_spelling(name: Option<&str>) -> Option<KindId> {
    match name? {
        "Type" => Some(KindId::TYPE),
        "RecordRow" | "RecordFields" => Some(KindId::RECORD_ROW),
        "SelectorRow" => Some(KindId::SELECTOR_ROW),
        "TypePack" => Some(KindId::TYPE_PACK),
        "LabeledTypePack" => Some(KindId::LABELED_TYPE_PACK),
        "CompleteTypePack" => Some(KindId::COMPLETE_TYPE_PACK),
        _ => None,
    }
}

/// Interns a literal for a value-classified generic parameter. Application
/// formation checks whether that canonical value inhabits the classifier.
pub fn resolve_static_generic_value_argument(
    store: &mut TypeStore,
    parameter_classifier: Option<super::kind::ParameterClassifier>,
    expected_kind: KindId,
    expression: &Expr,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
    current_module: &ModuleId,
) -> TypeFormationOutcome<StaticArgument> {
    use crate::static_domain::StaticValueDomain;
    use crate::static_value::{StaticFloat, StaticValueData};

    let value_classifier = parameter_classifier.is_some_and(|parameter| matches!(store.split_classifier(parameter.element), StaticValueDomain::ValueType(_)));
    let legacy_const_int = matches!(
        store.get_kind(expected_kind),
        KindData::StaticDomain(domain) if *domain == store.const_int_domain()
    );
    if !value_classifier && !legacy_const_int {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::ApplicationArgumentKindMismatch,
            "literal generic arguments require a value classifier",
            range,
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
    }

    let values = store.values_mut();
    let value = match expression {
        Expr::Int { digits, radix, .. } => BigInt::parse_bytes(digits.as_bytes(), *radix).map(|value| values.intern_int(value)),
        Expr::Unary(unary) if matches!(unary.op, telos_ast::ast::UnaryOp::Minus) => match &unary.expr {
            Expr::Int { digits, radix, .. } => BigInt::parse_bytes(digits.as_bytes(), *radix).map(|value| values.intern_int(-value)),
            Expr::Float { value, .. } => Some(values.intern_float(StaticFloat::from_f64(-value))),
            _ => None,
        },
        Expr::Float { value, .. } => Some(values.intern_float(StaticFloat::from_f64(*value))),
        Expr::Boolean { value, .. } => Some(values.intern_bool(*value)),
        Expr::Char { value, .. } => Some(values.intern_char(*value)),
        Expr::String { value, .. } => Some(values.intern_string(value)),
        Expr::Symbol(symbol) => crate::static_eval::machine::canonical_symbol_spelling(&symbol.kind).map(|spelling| values.intern_symbol(spelling)),
        _ => None,
    };
    let Some(value) = value.filter(|value| value_classifier || matches!(values.get(*value), Ok(StaticValueData::Int(_)))) else {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::ApplicationArgumentKindMismatch,
            "unsupported static generic argument expression",
            range,
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
    };
    TypeFormationOutcome::Ready(StaticArgument::Value(value.value_id()))
}

pub(crate) fn resolve_trait_literal_argument(
    store: &mut TypeStore,
    parameter: TypeParameterId,
    expression: &Expr,
    diagnostics: &mut Vec<SemanticDiagnostic>,
    module: &ModuleId,
) -> TypeFormResolution {
    let parameter = store.type_parameter(parameter);
    let kind = parameter.kind;
    let classifier = parameter.value_classifier.map(super::kind::ParameterClassifier::single);
    resolve_static_generic_value_argument(store, classifier, kind, expression, expression.range(), diagnostics, module).map_ready(|argument| {
        let StaticArgument::Value(value) = argument else {
            unreachable!("literal arguments produce exact values")
        };
        store.intern_with_kind(TypeData::Exact(value), KindId::TYPE)
    })
}

/// Resolves a value-shaped generic argument in the parameter's declared static
/// domain. The returned `TypeId` is the canonical static term, not the
/// ordinary expression type of the source expression.
pub fn resolve_static_generic_value(
    store: &mut TypeStore,
    expected_kind: KindId,
    expression: &Expr,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
    current_module: &ModuleId,
) -> TypeFormResolution {
    resolve_static_generic_value_argument(store, None, expected_kind, expression, range, diagnostics, current_module).map_ready(|arg| match arg {
        StaticArgument::Value(val) => store.intern_with_kind(TypeData::Exact(val), KindId::TYPE),
        StaticArgument::Term(ty) => ty,
        _ => unreachable!(),
    })
}

/// Lowers an AST variance marker into semantic [`Variance`].
pub fn lower_variance(variance: VarianceSyntax) -> Variance {
    match variance {
        VarianceSyntax::Invariant => Variance::Invariant,
        VarianceSyntax::Covariant => Variance::Covariant,
        VarianceSyntax::Contravariant => Variance::Contravariant,
    }
}

pub(crate) fn resolve_contextual_kind_syntax(
    store: &mut TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    resolver: Option<&dyn TypeResolver>,
    site: &TypeFormationSite,
    kind: &ClassifierSyntax,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> KindResolution {
    resolve_contextual_kind_syntax_at(store, declarations, resolver, site, kind, ClassifierPosition::Binder, diagnostics)
}

/// Like [`resolve_contextual_kind_syntax`], for a classifier at an explicit syntactic position.
pub(crate) fn resolve_contextual_kind_syntax_at(
    store: &mut TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    resolver: Option<&dyn TypeResolver>,
    site: &TypeFormationSite,
    kind: &ClassifierSyntax,
    position: ClassifierPosition,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> KindResolution {
    let shadowed_type = kind.bare_name() == Some("Type") && resolver.is_some_and(|resolver| !super::classifier::type_spelling_is_builtin(resolver, site));
    if !shadowed_type && legacy_kind_spelling(kind.bare_name()).is_some() {
        return resolve_kind_syntax(store, kind);
    }
    if let (ClassifierSyntax::Arrow { .. } | ClassifierSyntax::Grouped { .. }, Some(declarations), Some(resolver), Some(builtins)) =
        (kind, declarations, resolver, crate::typing_builtins::TypingBuiltins::shared())
    {
        return elaborate_binder_classifier(store, declarations, resolver, &builtins, site, kind, position, diagnostics);
    }
    match kind {
        ClassifierSyntax::Form(form) => {
            let (Some(declarations), Some(resolver)) = (declarations, resolver) else {
                return KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax);
            };
            if let TypeAnnotationExpr::Reference(symbol) = &form.expr {
                let members = symbol.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
                if let Some(declaration) = resolver.resolve_type_name(&site.module, &symbol.root, &members)
                    && let Some(kind) = declarations.intrinsic_static_domain_kind(&declaration)
                {
                    return KindResolution::Ready(kind);
                }
            }
            let ty = match resolve_type_form(store, declarations, resolver, site, form, diagnostics) {
                TypeFormResolution::Ready(ty) => ty,
                TypeFormResolution::Dynamic => return KindResolution::Dynamic,
                TypeFormResolution::Missing(reason) => return KindResolution::Missing(reason),
                TypeFormResolution::Unresolved(reason) => return KindResolution::Unresolved(reason),
                TypeFormResolution::Invalid(reason) => return KindResolution::Invalid(reason),
                TypeFormResolution::Blocked(reason) => return KindResolution::Blocked(reason),
                TypeFormResolution::Cancelled => return KindResolution::Cancelled,
                TypeFormResolution::BudgetExceeded(report) => return KindResolution::BudgetExceeded(report),
                TypeFormResolution::InternalFailure(failure) => return KindResolution::InternalFailure(failure),
            };
            let kind = static_domain_kind_of_form(store, ty);
            if matches!(store.get_kind(kind), KindData::StaticDomain(_)) {
                KindResolution::Ready(kind)
            } else {
                KindResolution::Invalid(TypeFormationInvalid::ExpectedStaticDomain { actual: kind })
            }
        }
        ClassifierSyntax::Grouped { inner, .. } => resolve_contextual_kind_syntax(store, declarations, resolver, site, inner, diagnostics),
        ClassifierSyntax::Arrow { parameters, result, .. } => {
            let mut parameter_kinds = Vec::with_capacity(parameters.len());
            for parameter in parameters {
                if parameter.mode.is_some() {
                    return KindResolution::Invalid(TypeFormationInvalid::InvalidKindSyntax);
                }
                match resolve_contextual_kind_syntax(store, declarations, resolver, site, &parameter.classifier, diagnostics) {
                    KindResolution::Ready(kind) => parameter_kinds.push(kind),
                    other => return other,
                }
            }
            resolve_contextual_kind_syntax(store, declarations, resolver, site, result, diagnostics)
                .map_ready(|result| store.arrow_kind_from_kinds(&parameter_kinds, result))
        }
        _ => resolve_kind_syntax(store, kind),
    }
}

/// Elaborates a classifier through the classifier elaborator and projects it to a kind.
///
/// A classifier that is not `TypeForm<k>` (an ordinary value type) is not a kind and keeps the
/// established `ExpectedStaticDomain` rejection.
#[allow(clippy::too_many_arguments)]
fn elaborate_binder_classifier(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    builtins: &crate::typing_builtins::TypingBuiltins,
    site: &TypeFormationSite,
    syntax: &ClassifierSyntax,
    position: ClassifierPosition,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> KindResolution {
    use crate::static_domain::StaticValueDomain;
    use crate::types::classifier::{ClassifierContext, elaborate_classifier};

    let mut cx = ClassifierContext {
        store,
        declarations,
        resolver,
        builtins,
        site,
        telescope: &[],
        position,
        diagnostics,
    };
    match elaborate_classifier(&mut cx, syntax) {
        TypeFormResolution::Ready(classifier) => match cx.store.split_classifier(classifier) {
            StaticValueDomain::Kind(kind) => KindResolution::Ready(kind),
            StaticValueDomain::ValueType(ty) => {
                let actual = static_domain_kind_of_form(cx.store, ty);
                if matches!(cx.store.get_kind(actual), KindData::StaticDomain(_)) {
                    KindResolution::Ready(actual)
                } else {
                    KindResolution::Invalid(TypeFormationInvalid::ExpectedStaticDomain { actual })
                }
            }
        },
        other => other.map_ready(|_| unreachable!("ready outcomes are handled above")),
    }
}

/// Classifies a resolved source form in the canonical type-level domain model.
///
/// `Int` is the source spelling for the compile-time integer domain; all other forms retain
/// their interned kind. This is shared by generic/static declarations and type-member
/// signatures so they cannot invent separate domain identities.
pub(crate) fn static_domain_kind_of_form(store: &mut TypeStore, form: TypeId) -> KindId {
    if let TypeData::Nominal { declaration } = store.get(form) {
        if declaration == &crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int) {
            let domain = store.const_int_domain();
            return store.static_domain_kind(domain);
        }
    }
    store.kind_of(form)
}

#[allow(clippy::too_many_arguments)]
fn resolve_static_case_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    enum_target: &TypeAnnotation,
    variant_name: &str,
    generic_arguments: &[TypeAnnotation],
    payload_shape: Option<&telos_ast::ast::ExactCasePayloadSyntax>,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> Option<TypeFormResolution> {
    // The parser deliberately keeps `A::B` ambiguous. Probe the semantic
    // kind without leaking diagnostics into a non-static projection path.
    let mut probe_diagnostics = Vec::new();
    let TypeFormResolution::Ready(owner_form) = resolve_type_form(store, declarations, resolver, site, enum_target, &mut probe_diagnostics) else {
        return None;
    };
    let KindData::StaticDomain(domain) = store.get_kind(store.kind_of(owner_form)) else {
        return None;
    };
    let domain = *domain;
    let identity = match store.static_domain(domain)? {
        crate::types::store::StaticDomainData::Nominal { declaration } => crate::identity::StaticDomainDeclarationId::Nominal(declaration.clone()),
        crate::types::store::StaticDomainData::Associated { declaration, .. } => crate::identity::StaticDomainDeclarationId::Associated(declaration.clone()),
        crate::types::store::StaticDomainData::ConstInt => return None,
    };
    let Some(catalog) = resolver.resolve_static_case_catalog(&identity) else {
        return Some(TypeFormResolution::Blocked(BlockReason::SuppressedDependency));
    };
    let selected = if payload_shape.is_none() && !generic_arguments.is_empty() {
        catalog.select_constructor(variant_name, generic_arguments.len()).ok_or(())
    } else {
        let selector = telos_ast::selector::selector_from_exact_case_target(variant_name, payload_shape);
        crate::static_case::select_static_case(&catalog, &selector).map_err(|_| ())
    };
    let case = match selected {
        Ok(case) => case,
        Err(()) => {
            let selector = telos_ast::selector::selector_from_exact_case_target(variant_name, payload_shape);
            let error = crate::static_case::select_static_case(&catalog, &selector).err();
            let message = match error {
                Some(crate::static_case::StaticCaseSelectionError::Missing) | None => format!("static case `{variant_name}` was not declared in this domain"),
                Some(crate::static_case::StaticCaseSelectionError::WrongShape) => {
                    format!("static case `{variant_name}` requires a different constructor shape")
                }
                Some(crate::static_case::StaticCaseSelectionError::Ambiguous) => {
                    format!("static case `{variant_name}` is declared more than once")
                }
            };
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                message,
                range,
            ));
            return Some(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
        }
    };
    let term = match &case.shape {
        crate::static_case::StaticCaseShape::Singleton => {
            if !generic_arguments.is_empty() || payload_shape.is_some() {
                diagnostics.push(SemanticDiagnostic::error_in(
                    site.module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!("static singleton `{variant_name}` does not accept constructor arguments"),
                    range,
                ));
                return Some(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
            }
            crate::static_case::materialize_static_singleton(store, domain, case)
        }
        crate::static_case::StaticCaseShape::Constructor { .. } => {
            let Some(signature) = resolver.resolve_static_case_signature(&case.id) else {
                return Some(TypeFormResolution::Blocked(BlockReason::SuppressedDependency));
            };
            if signature.parameter_kinds.len() != generic_arguments.len() {
                diagnostics.push(SemanticDiagnostic::error_in(
                    site.module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!(
                        "static case `{variant_name}` expects {} payload arguments, got {}",
                        signature.parameter_kinds.len(),
                        generic_arguments.len()
                    ),
                    range,
                ));
                return Some(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
            }
            let mut arguments = Vec::with_capacity(generic_arguments.len());
            for (index, (annotation, expected)) in generic_arguments.iter().zip(signature.parameter_kinds.iter()).enumerate() {
                let TypeFormResolution::Ready(argument) = resolve_type_form(store, declarations, resolver, site, annotation, diagnostics) else {
                    return Some(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
                };
                let static_argument = match store.get(argument) {
                    TypeData::Record(row) => StaticArgument::RecordRow(*row),
                    _ => StaticArgument::Term(argument),
                };
                let actual = match static_argument {
                    StaticArgument::Term(term) => store.kind_of(term),
                    StaticArgument::RecordRow(_) => KindId::RECORD_ROW,
                    StaticArgument::DynamicType | StaticArgument::Value(_) => KindId::TYPE,
                };
                if actual != *expected {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        site.module.clone(),
                        DiagnosticCode::KindExpectedType,
                        format!(
                            "payload argument {} for static case `{variant_name}` has kind {}, expected {}",
                            index + 1,
                            store.format_kind(actual),
                            store.format_kind(*expected)
                        ),
                        annotation.range,
                    ));
                    return Some(TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
                }
                arguments.push(static_argument);
            }
            crate::static_case::materialize_static_constructor(store, domain, case, &signature, arguments.into_boxed_slice())
        }
    };
    let Some(term) = term else {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            format!("could not materialize static case `{variant_name}`"),
            range,
        ));
        return Some(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
    };
    Some(TypeFormResolution::Ready(term))
}

fn resolve_associated_static_domain_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    owner_annotation: &TypeAnnotation,
    name: &str,
) -> Option<TypeFormResolution> {
    let mut probe_diagnostics = Vec::new();
    let TypeFormResolution::Ready(owner_form) = resolve_type_form(store, declarations, resolver, site, owner_annotation, &mut probe_diagnostics) else {
        return None;
    };
    let (owner, arguments) = store.applied_nominal_static_parts(owner_form)?;
    let declaration = resolver.resolve_associated_static_domain(&owner, name)?;
    let domain = store.associated_static_domain(declaration, arguments.into_boxed_slice());
    Some(TypeFormResolution::Ready(store.associated_static_domain_form(domain)))
}

fn validate_exact_enum_case_variant(
    _store: &mut TypeStore,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    owner_decl: &DeclarationId,
    enum_info: &crate::enum_semantics::EnumInfo,
    owner_display: &str,
    variant_name: &str,
    generic_arguments: &[TypeAnnotation],
    payload_shape: Option<&telos_ast::ast::ExactCasePayloadSyntax>,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> Result<crate::identity::VariantId, TypeFormationInvalid> {
    if !generic_arguments.is_empty() {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::AnnotationUnsupported,
            format!(
                "variant-local generic arguments cannot be supplied in exact-case type `{owner_display}::{variant_name}<...>`; omit `<...>` to denote the existential exact case"
            ),
            range,
        ));
        return Err(TypeFormationInvalid::Syntax);
    }
    let selector = telos_ast::selector::selector_from_exact_case_target(variant_name, payload_shape);
    let variant_id = crate::identity::VariantId::new(owner_decl.clone(), selector);
    if resolver.resolve_variant_info(&variant_id).is_none() {
        let matching_shapes: Vec<String> = enum_info
            .variants
            .iter()
            .filter(|v| matches!(&v.selector.base, telos_common::selector::SelectorBase::Named(name) if name == variant_name))
            .map(|v| format!("`{owner_display}::{}`", v.selector.encode()))
            .collect();
        let message = if matching_shapes.is_empty() {
            format!("enum `{}` has no variant `{variant_name}`", owner_decl.name)
        } else {
            format!(
                "variant `{variant_name}` on `{}` requires exact selector shape {}",
                owner_decl.name,
                matching_shapes.join(" or ")
            )
        };
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            message,
            range,
        ));
        return Err(TypeFormationInvalid::Syntax);
    }
    Ok(variant_id)
}

fn resolve_exact_enum_case_type_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    enum_target: &TypeAnnotation,
    variant_name: &str,
    generic_arguments: &[TypeAnnotation],
    payload_shape: Option<&telos_ast::ast::ExactCasePayloadSyntax>,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> Option<TypeFormResolution> {
    let mut probe_diagnostics = Vec::new();
    let owner_resolution = resolve_type_form(store, declarations, resolver, site, enum_target, &mut probe_diagnostics);
    let owner_form = match owner_resolution {
        TypeFormResolution::Ready(ty) => ty,
        other => {
            if payload_shape.is_some() || !generic_arguments.is_empty() {
                diagnostics.extend(probe_diagnostics);
                return Some(other);
            }
            return None;
        }
    };
    let owner_decl = store.nominal_origin_declaration(owner_form).cloned()?;
    let enum_info = resolver.resolve_enum_info(&owner_decl)?;
    let has_variant_named = enum_info
        .variants
        .iter()
        .any(|variant| matches!(&variant.selector.base, telos_common::selector::SelectorBase::Named(name) if name == variant_name));
    if !has_variant_named && payload_shape.is_none() && generic_arguments.is_empty() {
        return None;
    }

    let owner_kind = store.kind_of(owner_form);
    if owner_kind != KindId::TYPE {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::KindExpectedType,
            format!("generic enum `{}` requires type arguments before `::{variant_name}`", owner_decl.name),
            enum_target.range,
        ));
        return Some(TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: owner_kind }));
    }

    let owner_display = store.format_type(owner_form);
    let variant_id = match validate_exact_enum_case_variant(
        store,
        resolver,
        site,
        &owner_decl,
        &enum_info,
        &owner_display,
        variant_name,
        generic_arguments,
        payload_shape,
        range,
        diagnostics,
    ) {
        Ok(id) => id,
        Err(invalid) => return Some(TypeFormResolution::Invalid(invalid)),
    };
    if let Some(variant_info) = resolver.resolve_variant_info(&variant_id) {
        let proof = crate::checker::gadt_proof::solve_gadt_branch_proof(store, &crate::types::fits::NoHierarchy, &owner_decl, &variant_info, owner_form);
        if matches!(proof, crate::checker::gadt_proof::GadtProofResult::Refuted) {
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::AssociatedGadtOwnerConflict,
                format!("GADT variant `{}` cannot inhabit `{owner_display}`", variant_id.selector.encode()),
                range,
            ));
            return Some(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
        }
    }
    match store.exact_case_type(&variant_id, owner_form) {
        Ok(exact_ty) => Some(TypeFormResolution::Ready(exact_ty)),
        Err(_) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                format!("invalid exact-case type `{owner_display}::{}`", variant_id.selector.encode()),
                range,
            ));
            Some(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax))
        }
    }
}

fn lower_scoped_exact_enum_case_type_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    binders: &mut ScopedBinderStack,
    enum_target: &TypeAnnotation,
    variant_name: &str,
    generic_arguments: &[TypeAnnotation],
    payload_shape: Option<&telos_ast::ast::ExactCasePayloadSyntax>,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> Option<TypeFormationOutcome<crate::types::id::ScopedTypeId>> {
    let origin_annotation = match &enum_target.expr {
        TypeAnnotationExpr::Application { origin, .. } => origin.as_ref(),
        _ => enum_target,
    };
    let mut probe_diagnostics = Vec::new();
    let origin_form = match resolve_type_form(store, declarations, resolver, site, origin_annotation, &mut probe_diagnostics) {
        TypeFormResolution::Ready(ty) => ty,
        _ => return None,
    };
    let owner_decl = store.nominal_origin_declaration(origin_form).cloned()?;
    let enum_info = resolver.resolve_enum_info(&owner_decl)?;
    let has_variant_named = enum_info
        .variants
        .iter()
        .any(|variant| matches!(&variant.selector.base, telos_common::selector::SelectorBase::Named(name) if name == variant_name));
    if !has_variant_named && payload_shape.is_none() && generic_arguments.is_empty() {
        return None;
    }

    let owner_display = owner_decl.name.to_string();
    let variant_id = match validate_exact_enum_case_variant(
        store,
        resolver,
        site,
        &owner_decl,
        &enum_info,
        &owner_display,
        variant_name,
        generic_arguments,
        payload_shape,
        range,
        diagnostics,
    ) {
        Ok(id) => id,
        Err(invalid) => return Some(TypeFormationOutcome::Invalid(invalid)),
    };

    let enum_scoped = match lower_scoped_type_form(store, declarations, resolver, site, binders, enum_target, diagnostics) {
        TypeFormationOutcome::Ready(scoped) => scoped,
        other => return Some(other),
    };
    if let ScopedTypeData::Free(owner_form) = store.arena().get_scoped(enum_scoped).clone() {
        let owner_kind = store.kind_of(owner_form);
        if owner_kind != KindId::TYPE {
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::KindExpectedType,
                format!("generic enum `{}` requires type arguments before `::{variant_name}`", owner_decl.name),
                enum_target.range,
            ));
            return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::ExpectedProperType { actual: owner_kind }));
        }
        if let Some(variant_info) = resolver.resolve_variant_info(&variant_id) {
            let proof = crate::checker::gadt_proof::solve_gadt_branch_proof(store, &crate::types::fits::NoHierarchy, &owner_decl, &variant_info, owner_form);
            if matches!(proof, crate::checker::gadt_proof::GadtProofResult::Refuted) {
                diagnostics.push(SemanticDiagnostic::error_in(
                    site.module.clone(),
                    DiagnosticCode::AssociatedGadtOwnerConflict,
                    format!(
                        "GADT variant `{}` cannot inhabit `{}`",
                        variant_id.selector.encode(),
                        store.format_type(owner_form)
                    ),
                    range,
                ));
                return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax));
            }
        }
        return match store.exact_case_type(&variant_id, owner_form) {
            Ok(exact_ty) => Some(TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Free(exact_ty)))),
            Err(_) => Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax)),
        };
    }

    let variant_type_id = store.intern_variant_identity(variant_id);
    Some(TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::ExactCase {
        variant: variant_type_id,
        enum_type: enum_scoped,
    })))
}

fn resolve_const_enum_singleton_value_argument(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    enum_target: &TypeAnnotation,
    variant_name: &str,
    generic_arguments: &[TypeAnnotation],
    payload_shape: Option<&telos_ast::ast::ExactCasePayloadSyntax>,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> Option<TypeFormationOutcome<StaticArgument>> {
    let mut probe_diagnostics = Vec::new();
    let TypeFormResolution::Ready(owner_form) = resolve_type_form(store, declarations, resolver, site, enum_target, &mut probe_diagnostics) else {
        return None;
    };
    let owner_decl = store.nominal_origin_declaration(owner_form).cloned()?;
    let enum_info = resolver.resolve_enum_info(&owner_decl)?;
    let has_variant_named = enum_info
        .variants
        .iter()
        .any(|variant| matches!(&variant.selector.base, telos_common::selector::SelectorBase::Named(name) if name == variant_name));
    if !has_variant_named {
        return None;
    }
    if payload_shape.is_some() || !generic_arguments.is_empty() {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::ApplicationArgumentKindMismatch,
            format!("only singleton variants of `const data` enums can be used as static value arguments, found `{variant_name}`"),
            range,
        ));
        return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
    }
    let Ok(selector) = telos_common::selector::Selector::getter(variant_name) else {
        return None;
    };
    let variant_id = crate::identity::VariantId::new(owner_decl.clone(), selector);
    let Some(variant_info) = resolver.resolve_variant_info(&variant_id) else {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::ApplicationArgumentKindMismatch,
            format!("variant `{variant_name}` on `{}` is not a singleton static value", owner_decl.name),
            range,
        ));
        return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
    };
    if variant_info.shape != crate::enum_semantics::VariantShape::Singleton || !variant_info.fields.is_empty() {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::ApplicationArgumentKindMismatch,
            format!(
                "variant `{variant_name}` on `{}` is a constructor and cannot be used as a singleton static value",
                owner_decl.name
            ),
            range,
        ));
        return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
    }
    if !enum_info.is_static_capable() {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::ApplicationArgumentKindMismatch,
            format!(
                "runtime-only data `{}` variant `{variant_name}` cannot be used as a compile-time generic argument",
                owner_decl.name
            ),
            range,
        ));
        return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
    }
    let result_type = match store.get(owner_form).clone() {
        TypeData::Nominal { .. } => {
            if enum_info.generic_signature.as_ref().is_some_and(|sig| !sig.parameters.is_empty()) {
                diagnostics.push(SemanticDiagnostic::error_in(
                    site.module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!("generic enum `{}` requires type arguments before `::{variant_name}`", owner_decl.name),
                    range,
                ));
                return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
            }
            variant_info.exact_case_template
        }
        TypeData::Applied { arguments, .. } => {
            let Some(signature) = enum_info.generic_signature.as_ref() else {
                return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
            };
            if signature.parameters.len() != arguments.len() {
                diagnostics.push(SemanticDiagnostic::error_in(
                    site.module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!("generic enum `{}` requires all type arguments before `::{variant_name}`", owner_decl.name),
                    range,
                ));
                return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch));
            }
            let mut subst = crate::types::substitution::TypeSubstitution::new();
            for (&parameter, argument) in signature.parameters.iter().zip(arguments.iter()) {
                match argument {
                    StaticArgument::Term(ty) => subst.bind_classified_term(store, parameter, *ty),
                    StaticArgument::Value(value) => subst.bind_value(parameter, *value),
                    _ => return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch)),
                }
            }
            match subst.try_apply(store, variant_info.exact_case_template) {
                Ok(ty) if store.kind_of(ty) == KindId::TYPE => ty,
                _ => return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch)),
            }
        }
        _ => return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch)),
    };
    match store.intern_const_singleton_variant(&enum_info, &variant_info, result_type) {
        Ok(value_id) => Some(TypeFormationOutcome::Ready(StaticArgument::Value(value_id))),
        Err(error) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::ApplicationArgumentKindMismatch,
                format!("cannot form static value `{variant_name}` on `{}`: {error}", owner_decl.name),
                range,
            ));
            Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch))
        }
    }
}

pub(crate) fn resolve_value_classified_type_argument(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    annotation: &TypeAnnotation,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<StaticArgument> {
    if let TypeAnnotationExpr::ExactEnumCase {
        enum_target,
        variant_name,
        variant_name_range,
        generic_arguments,
        payload_shape,
        range,
    } = &annotation.expr
    {
        if let Some(result) = resolve_static_case_form(
            store,
            declarations,
            resolver,
            site,
            enum_target,
            variant_name,
            generic_arguments,
            payload_shape.as_ref(),
            *range,
            diagnostics,
        ) {
            return result.map_ready(StaticArgument::Term);
        }
        if generic_arguments.is_empty() && payload_shape.is_none() {
            if let Some(result) = resolve_associated_static_domain_form(store, declarations, resolver, site, enum_target, variant_name) {
                return result.map_ready(StaticArgument::Term);
            }
        }
        if let Some(result) = resolve_const_enum_singleton_value_argument(
            store,
            declarations,
            resolver,
            site,
            enum_target,
            variant_name,
            generic_arguments,
            payload_shape.as_ref(),
            *range,
            diagnostics,
        ) {
            return result;
        }
        if generic_arguments.is_empty() && payload_shape.is_none() {
            return resolve_associated_type_projection(
                store,
                declarations,
                resolver,
                site,
                enum_target,
                variant_name,
                *variant_name_range,
                *range,
                diagnostics,
            )
            .map_ready(StaticArgument::Term);
        }
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            "exact enum case syntax is only valid as an inherent impl target",
            *range,
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
    }
    resolve_type_form(store, declarations, resolver, site, annotation, diagnostics).map_ready(StaticArgument::Term)
}

pub(crate) fn resolve_value_classified_term_argument(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    annotation: &TypeAnnotation,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormResolution {
    resolve_value_classified_type_argument(store, declarations, resolver, site, annotation, diagnostics).and_then(|argument| match argument {
        StaticArgument::Term(ty) => TypeFormResolution::Ready(ty),
        StaticArgument::Value(value) => TypeFormResolution::Ready(store.intern_with_kind(TypeData::Exact(value), KindId::TYPE)),
        StaticArgument::RecordRow(_) | StaticArgument::DynamicType => TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GenericBinderSite {
    NominalDeclaration,
    Callable,
    TypeAlias,
    Impl,
    Trait,
}

#[derive(Clone, Debug)]
struct ScopedBinder {
    name: Box<str>,
    kind: KindId,
}

#[derive(Default)]
struct ScopedBinderStack {
    layers: Vec<Box<[ScopedBinder]>>,
}

impl ScopedBinderStack {
    fn push(&mut self, binders: Box<[ScopedBinder]>) {
        self.layers.push(binders);
    }

    fn pop(&mut self) {
        self.layers.pop();
    }

    fn resolve(&self, name: &str) -> Option<(u32, u32, KindId)> {
        for (depth, layer) in self.layers.iter().rev().enumerate() {
            if let Some((index, binder)) = layer.iter().enumerate().find(|(_, binder)| binder.name.as_ref() == name) {
                return Some((depth as u32, index as u32, binder.kind));
            }
        }
        None
    }
}

macro_rules! scoped_ready_or_propagate {
    ($expr:expr) => {
        match $expr {
            TypeFormationOutcome::Ready(value) => value,
            TypeFormationOutcome::Dynamic => return TypeFormationOutcome::Dynamic,
            TypeFormationOutcome::Missing(reason) => return TypeFormationOutcome::Missing(reason),
            TypeFormationOutcome::Unresolved(reason) => return TypeFormationOutcome::Unresolved(reason),
            TypeFormationOutcome::Invalid(reason) => return TypeFormationOutcome::Invalid(reason),
            TypeFormationOutcome::Blocked(reason) => return TypeFormationOutcome::Blocked(reason),
            TypeFormationOutcome::Cancelled => return TypeFormationOutcome::Cancelled,
            TypeFormationOutcome::BudgetExceeded(report) => return TypeFormationOutcome::BudgetExceeded(report),
            TypeFormationOutcome::InternalFailure(failure) => return TypeFormationOutcome::InternalFailure(failure),
        }
    };
}

fn intern_scoped_free(store: &mut TypeStore, ty: TypeId) -> crate::types::id::ScopedTypeId {
    store.arena_mut().intern_scoped(ScopedTypeData::Free(ty))
}

fn static_type_definition_for_application(
    resolver: &dyn TypeResolver,
    current_module: &ModuleId,
    origin: &TypeAnnotation,
) -> Option<(DeclarationId, std::sync::Arc<crate::static_definition::StaticDefinitionProduct>)> {
    let TypeAnnotationExpr::Reference(reference) = &origin.expr else {
        return None;
    };
    let members = reference.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
    let declaration = resolver.resolve_type_name(current_module, &reference.root, &members)?;
    if resolver
        .static_definitions_table()
        .and_then(|table| table.get(&declaration).cloned())
        .is_some_and(|product| product.alias_info.is_some())
    {
        return None;
    }
    let product = resolver.resolve_static_definition(&declaration)?;
    (product.alias_info.is_none() && product.definition.signature.result_domain.as_kind().is_some()).then_some((declaration, product))
}

fn value_static_definition_for_application(
    resolver: &dyn TypeResolver,
    current_module: &ModuleId,
    origin: &TypeAnnotation,
) -> Option<(DeclarationId, std::sync::Arc<crate::static_definition::StaticDefinitionProduct>)> {
    let TypeAnnotationExpr::Reference(reference) = &origin.expr else {
        return None;
    };
    let members = reference.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
    let declaration = resolver.resolve_type_name(current_module, &reference.root, &members)?;
    let product = resolver.resolve_static_definition(&declaration)?;
    (product.alias_info.is_none()
        && matches!(
            product.definition.signature.result_domain,
            crate::static_domain::StaticValueDomain::ValueType(_)
        ))
    .then_some((declaration, product))
}

#[allow(clippy::too_many_arguments)]
fn validate_static_value_argument_domain(
    store: &mut TypeStore,
    resolver: &dyn TypeResolver,
    value_id: crate::static_value::StaticValueId,
    expected_type: TypeId,
    parameter_index: u32,
    definition_name: &str,
    range: telos_common::range::SourceRange,
    current_module: &ModuleId,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<()> {
    let hierarchy = resolver.class_hierarchy();
    let no_hierarchy = crate::types::fits::NoHierarchy;
    let hierarchy_ref: &dyn crate::types::relation::TypeHierarchy = match hierarchy.as_deref() {
        Some(h) => h,
        None => &no_hierarchy,
    };

    let data = store.value_data(value_id).cloned();
    if let Some(crate::static_value::StaticValueData::Type(value_type)) | Some(crate::static_value::StaticValueData::TestCarrier(value_type)) = data {
        let certified_test = matches!(store.value_data(value_id), Some(crate::static_value::StaticValueData::TestCarrier(_)));
        let mut budget = crate::types::outcome::QueryBudget::default();
        let cancel = crate::types::outcome::CancellationToken::new();
        match crate::static_value::membership::type_value_in_type(store, hierarchy_ref, value_type, certified_test, expected_type, &mut budget, &cancel) {
            crate::static_value::membership::StaticMembership::Member => return TypeFormationOutcome::Ready(()),
            crate::static_value::membership::StaticMembership::Unknown if store.contains_any_type_parameter(expected_type) => {
                return TypeFormationOutcome::Ready(());
            }
            crate::static_value::membership::StaticMembership::Cancelled => return TypeFormationOutcome::Cancelled,
            crate::static_value::membership::StaticMembership::BudgetExceeded(report) => return TypeFormationOutcome::BudgetExceeded(report),
            crate::static_value::membership::StaticMembership::Blocked(reason) => return TypeFormationOutcome::Blocked(reason),
            crate::static_value::membership::StaticMembership::Dynamic(_) => return TypeFormationOutcome::Dynamic,
            crate::static_value::membership::StaticMembership::NotMember
            | crate::static_value::membership::StaticMembership::Unknown
            | crate::static_value::membership::StaticMembership::InternalFailure(_) => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::ApplicationArgumentKindMismatch,
                    format!(
                        "argument {} of static definition `{}` does not inhabit expected type `{}`",
                        parameter_index + 1,
                        definition_name,
                        store.format_type(expected_type)
                    ),
                    range,
                ));
                return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
            }
        }
    }

    match crate::types::fits::argument_fits(store, hierarchy_ref, StaticArgument::Value(value_id), expected_type) {
        crate::types::fits::Fit::Yes | crate::types::fits::Fit::Unknown => TypeFormationOutcome::Ready(()),
        crate::types::fits::Fit::No(_) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::ApplicationArgumentKindMismatch,
                format!(
                    "argument {} of static definition `{}` does not inhabit expected type `{}`",
                    parameter_index + 1,
                    definition_name,
                    store.format_type(expected_type)
                ),
                range,
            ));
            TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn evaluate_static_definition_value_application(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    definition: &DeclarationId,
    product: &crate::static_definition::StaticDefinitionProduct,
    arguments: &[telos_ast::ast::GenericArgumentSyntax],
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<StaticArgument> {
    let signature = &product.definition.signature;
    if arguments.len() != signature.parameters.len() {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::ApplicationTooManyArguments,
            format!(
                "static definition `{}` expects {} arguments but received {}",
                definition.name,
                signature.parameters.len(),
                arguments.len()
            ),
            range,
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::TooManyTypeArguments);
    }

    let mut canonical_arguments = Vec::with_capacity(arguments.len());
    for (parameter, argument) in signature.parameters.iter().zip(arguments) {
        if parameter.mode != GenericParameterMode::Single {
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "static definition pack parameters are not supported in type annotations",
                argument.range(),
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
        }
        let resolved = match &parameter.domain {
            crate::static_domain::StaticValueDomain::Kind(expected_kind) => {
                let telos_ast::ast::GenericArgumentSyntax::Single(arg_ann) = argument else {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        site.module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "kinded static arguments require type-form syntax",
                        argument.range(),
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                };
                let ty = scoped_ready_or_propagate!(resolve_type_form(store, declarations, resolver, site, arg_ann, diagnostics));
                let actual_kind = store.kind_of(ty);
                if actual_kind != *expected_kind {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        site.module.clone(),
                        DiagnosticCode::ApplicationArgumentKindMismatch,
                        format!(
                            "argument {} of static definition `{}` has kind {}, expected {}",
                            parameter.index + 1,
                            definition.name,
                            store.format_kind(actual_kind),
                            store.format_kind(*expected_kind)
                        ),
                        arg_ann.range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                }
                StaticArgument::Term(ty)
            }
            crate::static_domain::StaticValueDomain::ValueType(expected_type) => {
                scoped_ready_or_propagate!(resolve_static_application_value_argument(
                    store,
                    declarations,
                    resolver,
                    site,
                    parameter.index,
                    *expected_type,
                    argument,
                    definition.name.as_ref(),
                    diagnostics,
                ))
            }
        };
        canonical_arguments.push(resolved);
    }

    let has_open_arg = canonical_arguments.iter().any(|arg| match arg {
        StaticArgument::Term(ty) => store.contains_any_type_parameter(*ty),
        StaticArgument::RecordRow(_) | StaticArgument::DynamicType => true,
        StaticArgument::Value(_) => false,
    });
    if has_open_arg {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::ApplicationArgumentKindMismatch,
            format!(
                "nested value static application `{}` must have closed arguments in a type annotation",
                definition.name
            ),
            range,
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
    }

    let Some(defs) = resolver.static_definitions_table() else {
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
    };
    let checked_body = product.checked_body.as_ref();
    let canonical_program = product.canonical_program.as_deref();
    if checked_body.is_none() && canonical_program.is_none() {
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
    }

    let mut values = resolver.static_values_store().unwrap_or_default();
    let Some(static_args) = build_evaluator_static_arguments(store, &mut values, signature, &canonical_arguments) else {
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
    };
    let mut budget = crate::types::outcome::QueryBudget::default();
    let cancel = crate::types::outcome::CancellationToken::new();
    let outcome = run_static_definition_evaluator(store, resolver, product, &defs, &mut values, &mut budget, &cancel, &static_args);
    match outcome {
        crate::static_eval::StaticEvalOutcome::Reduced(val_ref) => match store.values_mut().import_value(&values, val_ref) {
            Ok(imported) => TypeFormationOutcome::Ready(StaticArgument::Value(imported.value_id())),
            Err(_) => TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax),
        },
        crate::static_eval::StaticEvalOutcome::Cancelled => TypeFormationOutcome::Cancelled,
        crate::static_eval::StaticEvalOutcome::BudgetExceeded(report) => TypeFormationOutcome::BudgetExceeded(report),
        crate::static_eval::StaticEvalOutcome::Recursive(_) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::StaticConstantCycle,
                format!("recursive static evaluation while evaluating `{}`", definition.name),
                range,
            ));
            TypeFormationOutcome::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint)
        }
        crate::static_eval::StaticEvalOutcome::Blocked(reason) => TypeFormationOutcome::Blocked(reason),
        crate::static_eval::StaticEvalOutcome::Dynamic(_) => TypeFormationOutcome::Dynamic,
        _ => {
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::ApplicationArgumentKindMismatch,
                format!("static value application `{}` did not reduce to a compile-time value", definition.name),
                range,
            ));
            TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_static_application_value_argument(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    parameter_index: u32,
    expected_type: TypeId,
    argument: &telos_ast::ast::GenericArgumentSyntax,
    definition_name: &str,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<StaticArgument> {
    let range = argument.range();
    let current_module = &site.module;
    match argument {
        telos_ast::ast::GenericArgumentSyntax::Value(expr) => {
            let resolved = scoped_ready_or_propagate!(resolve_static_generic_value_argument(
                store,
                Some(super::kind::ParameterClassifier::single(expected_type)),
                KindId::TYPE,
                expr,
                range,
                diagnostics,
                current_module,
            ));
            if let StaticArgument::Value(val_id) = resolved {
                scoped_ready_or_propagate!(validate_static_value_argument_domain(
                    store,
                    resolver,
                    val_id,
                    expected_type,
                    parameter_index,
                    definition_name,
                    range,
                    current_module,
                    diagnostics,
                ));
            }
            TypeFormationOutcome::Ready(resolved)
        }
        telos_ast::ast::GenericArgumentSyntax::Single(arg_ann) => {
            if let TypeAnnotationExpr::Reference(sym_ref) = &arg_ann.expr {
                if sym_ref.members.is_empty() {
                    let binding = site
                        .type_level_binding_overrides
                        .get(&sym_ref.root)
                        .cloned()
                        .or_else(|| resolver.resolve_type_level_binding(&sym_ref.root));
                    if let Some(binding) = binding {
                        match binding {
                            TypeLevelBinding::TypeForm(param_ty) => {
                                if let TypeData::Parameter(param_id) = store.get(param_ty)
                                    && store.type_parameter(*param_id).value_classifier.is_some()
                                {
                                    let hierarchy = resolver.class_hierarchy();
                                    let no_hierarchy = crate::types::fits::NoHierarchy;
                                    let hierarchy_ref: &dyn crate::types::relation::TypeHierarchy = match hierarchy.as_deref() {
                                        Some(h) => h,
                                        None => &no_hierarchy,
                                    };
                                    match crate::types::fits::argument_fits(store, hierarchy_ref, StaticArgument::Term(param_ty), expected_type) {
                                        crate::types::fits::Fit::Yes | crate::types::fits::Fit::Unknown => {
                                            return TypeFormationOutcome::Ready(StaticArgument::Term(param_ty));
                                        }
                                        crate::types::fits::Fit::No(_) => {
                                            diagnostics.push(SemanticDiagnostic::error_in(
                                                current_module.clone(),
                                                DiagnosticCode::ApplicationArgumentKindMismatch,
                                                format!(
                                                    "argument {} of static definition `{}` does not inhabit expected type `{}`",
                                                    parameter_index + 1,
                                                    definition_name,
                                                    store.format_type(expected_type)
                                                ),
                                                range,
                                            ));
                                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                                        }
                                    }
                                }
                                if expected_type == store.any() || crate::types::classifier::type_value_carrier(store, expected_type).is_some() {
                                    return TypeFormationOutcome::Ready(StaticArgument::Term(param_ty));
                                }
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::ApplicationArgumentKindMismatch,
                                    format!(
                                        "argument {} of static definition `{}` expects a compile-time value of type `{}`",
                                        parameter_index + 1,
                                        definition_name,
                                        store.format_type(expected_type)
                                    ),
                                    range,
                                ));
                                return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                            }
                            TypeLevelBinding::StaticValue { .. } | TypeLevelBinding::RecordRow(_) | TypeLevelBinding::SelectorRow(_) => {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::ApplicationArgumentKindMismatch,
                                    format!(
                                        "argument {} of static definition `{}` expects a compile-time value of type `{}`",
                                        parameter_index + 1,
                                        definition_name,
                                        store.format_type(expected_type)
                                    ),
                                    range,
                                ));
                                return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                            }
                        }
                    }
                }
                let members = sym_ref.members.iter().map(|m| m.name.clone()).collect::<Vec<_>>();
                if let Some((_const_id, product)) = resolver.resolve_static_constant(current_module, &sym_ref.root, &members) {
                    if let Some(val_ref) = product.value
                        && let Some(source_values) = resolver.static_values_store()
                    {
                        let Ok(imported) = store.values_mut().import_value(&source_values, val_ref) else {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::ApplicationArgumentKindMismatch,
                                format!("failed to import static constant `{}` into type store", sym_ref.root),
                                range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                        };
                        let val_id = imported.value_id();
                        scoped_ready_or_propagate!(validate_static_value_argument_domain(
                            store,
                            resolver,
                            val_id,
                            expected_type,
                            parameter_index,
                            definition_name,
                            range,
                            current_module,
                            diagnostics,
                        ));
                        return TypeFormationOutcome::Ready(StaticArgument::Value(val_id));
                    }
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::ApplicationArgumentKindMismatch,
                        format!("static constant `{}` did not reduce to a compile-time value", sym_ref.root),
                        range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                }
            }

            if let TypeAnnotationExpr::ExactEnumCase {
                enum_target,
                variant_name,
                generic_arguments,
                payload_shape,
                range: case_range,
                ..
            } = &arg_ann.expr
                && let Some(result) = resolve_const_enum_singleton_value_argument(
                    store,
                    declarations,
                    resolver,
                    site,
                    enum_target,
                    variant_name,
                    generic_arguments,
                    payload_shape.as_ref(),
                    *case_range,
                    diagnostics,
                )
            {
                let resolved = scoped_ready_or_propagate!(result);
                if let StaticArgument::Value(val_id) = resolved {
                    scoped_ready_or_propagate!(validate_static_value_argument_domain(
                        store,
                        resolver,
                        val_id,
                        expected_type,
                        parameter_index,
                        definition_name,
                        range,
                        current_module,
                        diagnostics,
                    ));
                }
                return TypeFormationOutcome::Ready(resolved);
            }

            if let TypeAnnotationExpr::Application {
                origin,
                arguments: nested_args,
                range: app_range,
            } = &arg_ann.expr
                && let Some((nested_def, nested_product)) = value_static_definition_for_application(resolver, current_module, origin)
            {
                let resolved = scoped_ready_or_propagate!(evaluate_static_definition_value_application(
                    store,
                    declarations,
                    resolver,
                    site,
                    &nested_def,
                    &nested_product,
                    nested_args,
                    *app_range,
                    diagnostics,
                ));
                if let StaticArgument::Value(val_id) = resolved {
                    scoped_ready_or_propagate!(validate_static_value_argument_domain(
                        store,
                        resolver,
                        val_id,
                        expected_type,
                        parameter_index,
                        definition_name,
                        range,
                        current_module,
                        diagnostics,
                    ));
                }
                return TypeFormationOutcome::Ready(resolved);
            }

            if expected_type == store.any() || crate::types::classifier::type_value_carrier(store, expected_type).is_some() {
                let ty = scoped_ready_or_propagate!(resolve_type_form(store, declarations, resolver, site, arg_ann, diagnostics));
                if store.contains_any_type_parameter(ty) {
                    return TypeFormationOutcome::Ready(StaticArgument::Term(ty));
                }
                let val_id = store.values_mut().intern_type_reconstructed(ty).value_id();
                scoped_ready_or_propagate!(validate_static_value_argument_domain(
                    store,
                    resolver,
                    val_id,
                    expected_type,
                    parameter_index,
                    definition_name,
                    range,
                    current_module,
                    diagnostics,
                ));
                return TypeFormationOutcome::Ready(StaticArgument::Value(val_id));
            }

            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::ApplicationArgumentKindMismatch,
                format!(
                    "argument {} of static definition `{}` expects a compile-time value of type `{}`",
                    parameter_index + 1,
                    definition_name,
                    store.format_type(expected_type)
                ),
                range,
            ));
            TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch)
        }
        _ => {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "static definition value parameters require a compile-time value argument",
                range,
            ));
            TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax)
        }
    }
}

fn build_evaluator_static_arguments(
    store: &TypeStore,
    values: &mut crate::static_value::StaticValueStore,
    signature: &crate::static_definition::StaticDefinitionSignature,
    arguments: &[StaticArgument],
) -> Option<Vec<crate::static_eval::StaticArgument>> {
    if signature.parameters.len() != arguments.len() {
        return None;
    }
    let mut static_args = Vec::with_capacity(arguments.len());
    for (parameter, argument) in signature.parameters.iter().zip(arguments) {
        match (&parameter.domain, argument) {
            (crate::static_domain::StaticValueDomain::Kind(_), StaticArgument::Term(ty)) => {
                static_args.push(crate::static_eval::StaticArgument::Kinded(*ty));
            }
            (crate::static_domain::StaticValueDomain::ValueType(_), StaticArgument::Value(val_id)) => {
                let source_ref = crate::static_value::StaticValueRef::new(store.values().id(), *val_id);
                let imported = values.import_value(store.values(), source_ref).ok()?;
                static_args.push(crate::static_eval::StaticArgument::Value(imported));
            }
            (crate::static_domain::StaticValueDomain::ValueType(_), StaticArgument::Term(ty)) => {
                let type_val = values.intern_type(*ty, store).ok()?;
                static_args.push(crate::static_eval::StaticArgument::Value(type_val));
            }
            _ => return None,
        }
    }
    Some(static_args)
}

#[allow(clippy::too_many_arguments)]
fn run_static_definition_evaluator(
    store: &mut TypeStore,
    resolver: &dyn TypeResolver,
    product: &crate::static_definition::StaticDefinitionProduct,
    defs: &crate::static_definition::StaticDefinitionTable,
    values: &mut crate::static_value::StaticValueStore,
    budget: &mut crate::types::outcome::QueryBudget,
    cancellation: &crate::types::outcome::CancellationToken,
    static_args: &[crate::static_eval::StaticArgument],
) -> crate::static_eval::StaticEvalOutcome {
    let data_table = resolver.data_semantics_table();
    let enum_table = resolver.enum_semantics_table();
    let consts = resolver.static_constants_table();
    let callable_programs = resolver.static_callable_programs_table();
    let hierarchy = resolver.class_hierarchy();

    let checked_body = product.checked_body.as_ref();
    let canonical_program = product.canonical_program.as_deref();
    let mut evaluator = match (checked_body, canonical_program) {
        (Some(body), _) => crate::static_eval::StaticEvaluator::new(body, values, budget, cancellation, static_args),
        (None, Some(program)) => {
            crate::static_eval::StaticEvaluator::for_canonical_definition(&product.definition, program, values, budget, cancellation, static_args)
        }
        (None, None) => return crate::static_eval::StaticEvalOutcome::Unknown(crate::types::evidence::UnknownReason::UncheckedExpression),
    }
    .with_static_definitions(defs);

    if let (Some(data_table), Some(enum_table)) = (&data_table, &enum_table) {
        evaluator = evaluator.with_semantic_tables_mut(store, data_table, enum_table);
    } else {
        evaluator = evaluator.with_type_store_mut(store);
    }

    if let Some(ref consts) = consts {
        evaluator = evaluator.with_static_constants(consts);
    }
    if let Some(ref programs) = callable_programs {
        evaluator = evaluator.with_callable_programs(programs);
    }
    if let Some(ref hierarchy) = hierarchy {
        evaluator = evaluator.with_hierarchy(hierarchy.as_ref());
    }

    evaluator.evaluate()
}

#[allow(clippy::too_many_arguments)]
fn lower_scoped_static_type_application(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    binders: &mut ScopedBinderStack,
    definition: &DeclarationId,
    product: &crate::static_definition::StaticDefinitionProduct,
    arguments: &[telos_ast::ast::GenericArgumentSyntax],
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<crate::types::id::ScopedTypeId> {
    let signature = &product.definition.signature;
    let Some(result_kind) = signature.result_domain.as_kind() else {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::AnnotationUnsupported,
            format!("static definition `{}` does not return a type-level form", definition.name),
            range,
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
    };
    if arguments.len() != signature.parameters.len() {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::ApplicationTooManyArguments,
            format!(
                "static type definition `{}` expects {} arguments but received {}",
                definition.name,
                signature.parameters.len(),
                arguments.len()
            ),
            range,
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::TooManyTypeArguments);
    }

    let mut scoped_arguments = Vec::with_capacity(arguments.len());
    for (parameter, argument) in signature.parameters.iter().zip(arguments) {
        if parameter.mode != GenericParameterMode::Single {
            diagnostics.push(SemanticDiagnostic::error_in(
                site.module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "symbolic static type applications do not support pack parameters",
                argument.range(),
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
        }
        match &parameter.domain {
            crate::static_domain::StaticValueDomain::Kind(expected_kind) => {
                let telos_ast::ast::GenericArgumentSyntax::Single(argument) = argument else {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        site.module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "symbolic static type applications require single type-form arguments for kinded parameters",
                        argument.range(),
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                };
                let scoped_argument = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, argument, diagnostics,));
                let actual_kind = scoped_ready_or_propagate!(scoped_kind(store, scoped_argument, binders));
                if actual_kind != *expected_kind {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        site.module.clone(),
                        DiagnosticCode::ApplicationArgumentKindMismatch,
                        format!(
                            "argument {} of static type definition `{}` has kind {}, expected {}",
                            parameter.index + 1,
                            definition.name,
                            store.format_kind(actual_kind),
                            store.format_kind(*expected_kind)
                        ),
                        argument.range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                }
                scoped_arguments.push(crate::types::type_lambda::ScopedStaticArgument::Term(scoped_argument));
            }
            crate::static_domain::StaticValueDomain::ValueType(expected_type) => {
                if let telos_ast::ast::GenericArgumentSyntax::Single(arg_ann) = argument
                    && let TypeAnnotationExpr::Reference(sym_ref) = &arg_ann.expr
                    && sym_ref.members.is_empty()
                    && let Some((depth, index, _kind)) = binders.resolve(&sym_ref.root)
                {
                    let bound = store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth, index });
                    scoped_arguments.push(crate::types::type_lambda::ScopedStaticArgument::Term(bound));
                    continue;
                }
                let resolved = scoped_ready_or_propagate!(resolve_static_application_value_argument(
                    store,
                    declarations,
                    resolver,
                    site,
                    parameter.index,
                    *expected_type,
                    argument,
                    definition.name.as_ref(),
                    diagnostics,
                ));
                let scoped_arg = match resolved {
                    StaticArgument::Term(ty) => crate::types::type_lambda::ScopedStaticArgument::Term(intern_scoped_free(store, ty)),
                    StaticArgument::RecordRow(row) => crate::types::type_lambda::ScopedStaticArgument::RecordRow(row),
                    StaticArgument::DynamicType => crate::types::type_lambda::ScopedStaticArgument::DynamicType,
                    StaticArgument::Value(val) => crate::types::type_lambda::ScopedStaticArgument::Value(val),
                };
                scoped_arguments.push(scoped_arg);
            }
        }
    }

    TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::StaticApplication {
        definition: definition.clone(),
        arguments: scoped_arguments.into_boxed_slice(),
        result_kind,
    }))
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum RecordKeyProjectionFailure {
    NotStatic,
    InvalidFieldKey,
    DeferredToP7(crate::static_key::RecordKeyUseId),
    InvalidProjection(crate::static_key::RecordKeyUseId),
}

/// Projects the exact, already-decoded scalar literal forms into owned Record
/// keys. General expressions stay with the checker-owned static-resolution
/// path; annotation lowering never evaluates or resolves names here.
fn record_field_key_literal(expr: &Expr) -> Result<FieldKey, RecordKeyProjectionFailure> {
    match expr {
        Expr::Int { digits, radix, .. } => {
            let digits = digits.replace('_', "");
            BigInt::parse_bytes(digits.as_bytes(), *radix)
                .map(|value| FieldKey::int(StaticInt::new(value)))
                .ok_or(RecordKeyProjectionFailure::InvalidFieldKey)
        }
        Expr::String { value, .. } => Ok(FieldKey::string(value.clone())),
        Expr::Boolean { value, .. } => Ok(FieldKey::bool(*value)),
        Expr::Float { .. } => Err(RecordKeyProjectionFailure::InvalidFieldKey),
        Expr::Symbol(symbol) => telos_ast::selector::exact_symbol_spelling(&symbol.kind)
            .map(FieldKey::symbol)
            .map_err(|_| RecordKeyProjectionFailure::InvalidFieldKey),
        _ => Err(RecordKeyProjectionFailure::NotStatic),
    }
}

/// Projects only an exact literal Record key expression. Computed names and
/// binding resolution remain owned by the checker/static-query pipeline.
pub(crate) fn literal_record_field_key(expr: &Expr) -> Option<FieldKey> {
    record_field_key_literal(expr).ok()
}

fn record_key_syntax(key: &telos_ast::ast::RecordKeySyntax, resolver: &dyn TypeResolver) -> Result<FieldKey, RecordKeyProjectionFailure> {
    match key {
        telos_ast::ast::RecordKeySyntax::Symbol { name, .. } => Ok(FieldKey::symbol(name.clone())),
        telos_ast::ast::RecordKeySyntax::Computed { expr, .. } => {
            if let Some(fact) = resolver.projected_record_key(key) {
                return match fact.projection {
                    crate::static_key::StaticKeyProjection::Concrete(key) => Ok(key),
                    crate::static_key::StaticKeyProjection::DeferredToP7 => Err(RecordKeyProjectionFailure::DeferredToP7(fact.use_id)),
                    crate::static_key::StaticKeyProjection::Invalid(_) => Err(RecordKeyProjectionFailure::InvalidProjection(fact.use_id)),
                };
            }
            record_field_key_literal(expr)
        }
    }
}

fn scoped_kind(store: &mut TypeStore, scoped: crate::types::id::ScopedTypeId, binders: &ScopedBinderStack) -> KindResolution {
    match store.arena().get_scoped(scoped).clone() {
        ScopedTypeData::Bound { depth, index } => binders
            .layers
            .iter()
            .rev()
            .nth(depth as usize)
            .and_then(|layer| layer.get(index as usize))
            .map_or(KindResolution::Invalid(TypeFormationInvalid::MalformedTypeLambda), |binder| {
                KindResolution::Ready(binder.kind)
            }),
        ScopedTypeData::Free(ty) => KindResolution::Ready(store.kind_of(ty)),
        ScopedTypeData::ExactCase { .. } => KindResolution::Ready(KindId::TYPE),
        ScopedTypeData::Applied { origin, arguments } => {
            let origin_kind = scoped_ready_or_propagate!(scoped_kind(store, origin, binders));
            let mut argument_kinds = Vec::with_capacity(arguments.len());
            for argument in arguments {
                argument_kinds.push(scoped_ready_or_propagate!(scoped_kind(store, argument, binders)));
            }
            match store.apply_kind(origin_kind, &argument_kinds) {
                Ok(kind) => KindResolution::Ready(kind),
                Err(KindApplicationError::NotApplicable { .. }) => KindResolution::Invalid(TypeFormationInvalid::NotAConstructor),
                Err(KindApplicationError::TooManyArguments { .. }) => KindResolution::Invalid(TypeFormationInvalid::TooManyTypeArguments),
                Err(KindApplicationError::ArgumentKindMismatch { .. }) => KindResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                Err(KindApplicationError::ValueNotInClassifier { .. }) => KindResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
            }
        }
        ScopedTypeData::StaticApplication { result_kind, .. } => KindResolution::Ready(result_kind),
        ScopedTypeData::Union(_)
        | ScopedTypeData::Tuple(_)
        | ScopedTypeData::OpenTuple(_)
        | ScopedTypeData::Record(_)
        | ScopedTypeData::OpenRecord(_)
        | ScopedTypeData::Callable(_)
        | ScopedTypeData::Pack(_)
        | ScopedTypeData::TupleFromPacks { .. }
        | ScopedTypeData::PackFromPacks { .. }
        | ScopedTypeData::CallableFromPacks { .. } => KindResolution::Ready(KindId::TYPE),
        ScopedTypeData::RecordRow(_) => KindResolution::Ready(KindId::RECORD_ROW),
        ScopedTypeData::TypePack(_) | ScopedTypeData::OpenTypePack { .. } | ScopedTypeData::TypePackConcat(_) => KindResolution::Ready(KindId::TYPE_PACK),
        ScopedTypeData::LabeledTypePack(_) | ScopedTypeData::OpenLabeledTypePack { .. } | ScopedTypeData::LabeledTypePackConcat(_) => {
            KindResolution::Ready(KindId::LABELED_TYPE_PACK)
        }
        ScopedTypeData::CompleteTypePack { .. } => KindResolution::Ready(KindId::COMPLETE_TYPE_PACK),
        ScopedTypeData::PackProjection { lane, .. } => KindResolution::Ready(match lane {
            ScopedPackProjectionLane::Positionals => KindId::TYPE_PACK,
            ScopedPackProjectionLane::Labeled => KindId::LABELED_TYPE_PACK,
            ScopedPackProjectionLane::Complete => KindId::COMPLETE_TYPE_PACK,
        }),
        ScopedTypeData::TypeMemberProjection(proj) => KindResolution::Ready(proj.result_kind),
        ScopedTypeData::Surface(_) | ScopedTypeData::RecursiveSurface(_) | ScopedTypeData::SurfaceSelf(_) => KindResolution::Ready(KindId::TYPE),
        ScopedTypeData::SurfaceRow(_) => KindResolution::Ready(KindId::SELECTOR_ROW),
        ScopedTypeData::Lambda(lambda_id) => {
            let lambda = store.arena().get_lambda(lambda_id).clone();
            if lambda.parameter_kinds.is_empty() {
                KindResolution::Ready(lambda.result_kind)
            } else {
                KindResolution::Ready(store.arrow_kind_from_kinds(&lambda.parameter_kinds, lambda.result_kind))
            }
        }
    }
}

fn scoped_pack_projection(
    store: &mut TypeStore,
    subject: crate::types::id::ScopedTypeId,
    binders: &ScopedBinderStack,
    lane: ScopedPackProjectionLane,
) -> TypeFormationOutcome<crate::types::id::ScopedTypeId> {
    use crate::types::type_lambda::ScopedLabeledTypePackElement;

    let kind = scoped_ready_or_propagate!(scoped_kind(store, subject, binders));
    let identity = matches!(
        (kind, lane),
        (KindId::TYPE_PACK, ScopedPackProjectionLane::Positionals)
            | (KindId::LABELED_TYPE_PACK, ScopedPackProjectionLane::Labeled)
            | (KindId::COMPLETE_TYPE_PACK, ScopedPackProjectionLane::Complete)
    );
    if identity {
        return TypeFormationOutcome::Ready(subject);
    }
    if kind == KindId::COMPLETE_TYPE_PACK {
        return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::PackProjection { subject, lane }));
    }

    // A tuple type is also an explicit pack-expansion operand. Keep scoped
    // tuple literals in the scoped arena so bound element types survive until
    // the surrounding type lambda is applied. Already-canonical tuple forms
    // can use the TypeStore's canonical projection authority directly.
    match store.arena().get_scoped(subject).clone() {
        ScopedTypeData::Tuple(elements) => {
            let projected = match lane {
                ScopedPackProjectionLane::Positionals => {
                    let elements = elements
                        .iter()
                        .filter(|element| element.label.is_none())
                        .map(|element| element.ty)
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    store.arena_mut().intern_scoped(ScopedTypeData::TypePack(elements))
                }
                ScopedPackProjectionLane::Labeled => {
                    let elements = elements
                        .iter()
                        .filter_map(|element| {
                            element.label.as_ref().map(|label| ScopedLabeledTypePackElement {
                                label: label.clone(),
                                element: element.ty,
                            })
                        })
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    store.arena_mut().intern_scoped(ScopedTypeData::LabeledTypePack(elements))
                }
                ScopedPackProjectionLane::Complete => {
                    let positionals = store.arena_mut().intern_scoped(ScopedTypeData::TypePack(
                        elements
                            .iter()
                            .filter(|element| element.label.is_none())
                            .map(|element| element.ty)
                            .collect::<Vec<_>>()
                            .into_boxed_slice(),
                    ));
                    let labeled = store.arena_mut().intern_scoped(ScopedTypeData::LabeledTypePack(
                        elements
                            .iter()
                            .filter_map(|element| {
                                element.label.as_ref().map(|label| ScopedLabeledTypePackElement {
                                    label: label.clone(),
                                    element: element.ty,
                                })
                            })
                            .collect::<Vec<_>>()
                            .into_boxed_slice(),
                    ));
                    store.arena_mut().intern_scoped(ScopedTypeData::CompleteTypePack { positionals, labeled })
                }
            };
            return TypeFormationOutcome::Ready(projected);
        }
        ScopedTypeData::TupleFromPacks { positionals, labeled } => {
            let projected = match lane {
                ScopedPackProjectionLane::Positionals => positionals,
                ScopedPackProjectionLane::Labeled => labeled,
                ScopedPackProjectionLane::Complete => store.arena_mut().intern_scoped(ScopedTypeData::CompleteTypePack { positionals, labeled }),
            };
            return TypeFormationOutcome::Ready(projected);
        }
        ScopedTypeData::Free(ty) if matches!(store.get(ty), TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Unit) => {
            let projected = match lane {
                ScopedPackProjectionLane::Positionals => store.project_positionals(ty),
                ScopedPackProjectionLane::Labeled => store.project_labeled(ty),
                ScopedPackProjectionLane::Complete => store.project_complete(ty),
            };
            return match projected {
                Ok(projected) => TypeFormationOutcome::Ready(intern_scoped_free(store, projected)),
                Err(_) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
            };
        }
        _ => {}
    }
    TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax)
}

fn require_scoped_proper(
    store: &mut TypeStore,
    scoped: crate::types::id::ScopedTypeId,
    binders: &ScopedBinderStack,
    current_module: &ModuleId,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<()> {
    let kind = scoped_kind(store, scoped, binders);
    let actual = scoped_ready_or_propagate!(kind);
    if actual != KindId::TYPE {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::KindExpectedType,
            "type expression must have kind Type",
            range,
        ));
        TypeFormationOutcome::Invalid(TypeFormationInvalid::ExpectedProperType { actual })
    } else {
        TypeFormationOutcome::Ready(())
    }
}

/// Lowers a compiler-derived `Behavioral` / `Protocol` projection whose subject
/// mentions a lambda-bound binder (`S::Surface::MapResults<F>` in a generic
/// alias body). Returns `None` when the selector is not derived or the subject
/// is closed, so the caller keeps its canonical resolution path.
#[allow(clippy::too_many_arguments)]
fn lower_scoped_derived_projection(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    binders: &mut ScopedBinderStack,
    subject: &TypeAnnotation,
    selector: TypeMemberSelector,
    arguments: &[telos_ast::ast::TypeMemberArgumentSyntax],
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> Option<TypeFormationOutcome<crate::types::id::ScopedTypeId>> {
    let _owner = derived_surface_owner(&selector)?;
    let mut probe_diagnostics = Vec::new();
    let TypeFormationOutcome::Ready(scoped_subject) = lower_scoped_type_form(store, declarations, resolver, site, binders, subject, &mut probe_diagnostics)
    else {
        return None;
    };
    if !store.arena().has_free_bound(scoped_subject, 0) {
        return None;
    }
    diagnostics.extend(probe_diagnostics);
    let mut scoped_arguments = Vec::with_capacity(arguments.len());
    for argument in arguments {
        if let telos_ast::ast::TypeMemberArgumentSyntax::Selector { selector, .. } = argument {
            let Some(pattern) = canonical_selector_pattern(selector) else {
                return Some(TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax));
            };
            scoped_arguments.push(crate::types::type_lambda::ScopedTypeMemberArgument::Const(
                crate::types::type_member::ConstTerm::SelectorPattern(pattern),
            ));
            continue;
        }
        let scoped = match argument {
            telos_ast::ast::TypeMemberArgumentSyntax::TypeForm(annotation) => {
                if let TypeAnnotationExpr::Reference(reference) = &annotation.expr
                    && reference.members.is_empty()
                    && let Some(TypeLevelBinding::StaticValue { value_type, .. }) = site.resolve_type_level_binding(resolver, &reference.root)
                {
                    intern_scoped_free(store, value_type)
                } else {
                    match lower_scoped_type_form(store, declarations, resolver, site, binders, annotation, diagnostics) {
                        TypeFormationOutcome::Ready(scoped) => scoped,
                        other => return Some(other),
                    }
                }
            }
            telos_ast::ast::TypeMemberArgumentSyntax::Name { name, range } => {
                if let Some(TypeLevelBinding::StaticValue { value_type, .. }) = site.resolve_type_level_binding(resolver, name) {
                    // A value-domain static parameter is an executable
                    // projection argument, not a type binder. Retain its
                    // classifier only as the scoped formation placeholder;
                    // checked static-body lowering records ReadParameter and
                    // supplies the exact value during evaluation.
                    intern_scoped_free(store, value_type)
                } else {
                    let annotation = TypeAnnotation {
                        expr: TypeAnnotationExpr::Reference(telos_ast::ast::StaticSymbolRef {
                            root: name.clone(),
                            root_range: *range,
                            members: Vec::new(),
                            range: *range,
                        }),
                        range: *range,
                    };
                    match lower_scoped_type_form(store, declarations, resolver, site, binders, &annotation, diagnostics) {
                        TypeFormationOutcome::Ready(scoped) => scoped,
                        other => return Some(other),
                    }
                }
            }
            telos_ast::ast::TypeMemberArgumentSyntax::IntLiteral { value, .. } => {
                let exact = store.exact_int(*value);
                intern_scoped_free(store, exact)
            }
            telos_ast::ast::TypeMemberArgumentSyntax::Selector { .. } => unreachable!(),
        };
        scoped_arguments.push(crate::types::type_lambda::ScopedTypeMemberArgument::Type(scoped));
    }
    let viewer = None;
    let projection = crate::types::type_lambda::ScopedTypeMemberProjection {
        subject: crate::types::type_lambda::ScopedProjectionSubject::Type(scoped_subject),
        selector,
        arguments: scoped_arguments.into_boxed_slice(),
        source_declaration: None,
        viewer,
        result_kind: KindId::TYPE,
    };
    Some(TypeFormationOutcome::Ready(
        store.arena_mut().intern_scoped(ScopedTypeData::TypeMemberProjection(Box::new(projection))),
    ))
}

fn canonical_selector_pattern(selector: &telos_ast::ast::SelectorSpecSyntax) -> Option<telos_common::selector::SelectorPattern> {
    match selector {
        telos_ast::ast::SelectorSpecSyntax::Exact(exact) => exact.normalize().ok().map(|selector| telos_common::selector::SelectorPattern::exact(&selector)),
        telos_ast::ast::SelectorSpecSyntax::Pattern(pattern) => pattern.normalize().ok(),
    }
}

#[allow(clippy::too_many_arguments)]
fn lower_scoped_type_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    binders: &mut ScopedBinderStack,
    annotation: &TypeAnnotation,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<crate::types::id::ScopedTypeId> {
    let current_module = &site.module;
    match &annotation.expr {
        TypeAnnotationExpr::Unit { .. } => {
            let unit = store.unit();
            TypeFormationOutcome::Ready(intern_scoped_free(store, unit))
        }
        TypeAnnotationExpr::SelfType { .. } => {
            let form = resolve_type_form(store, declarations, resolver, site, annotation, diagnostics);
            form.map_ready(|ty| intern_scoped_free(store, ty))
        }
        TypeAnnotationExpr::AssociatedTypeProjection {
            subject,
            name,
            name_range,
            range,
        } => {
            let selector = TypeMemberSelector::Named(name.clone().into());
            if let Some(lowered) = lower_scoped_derived_projection(store, declarations, resolver, site, binders, subject, selector, &[], diagnostics) {
                return lowered;
            }
            resolve_associated_type_projection(store, declarations, resolver, site, subject, name, *name_range, *range, diagnostics)
                .map_ready(|ty| intern_scoped_free(store, ty))
        }
        TypeAnnotationExpr::Existential { trait_ref, range } => {
            resolve_existential_type(store, declarations, resolver, site, trait_ref, *range, diagnostics).map_ready(|ty| intern_scoped_free(store, ty))
        }
        TypeAnnotationExpr::QualifiedAssociatedTypeProjection {
            subject,
            trait_ref,
            name,
            name_range,
            range,
        } => resolve_qualified_associated_projection(store, declarations, resolver, site, subject, trait_ref, name, *name_range, *range, diagnostics)
            .map_ready(|ty| intern_scoped_free(store, ty)),
        TypeAnnotationExpr::TypeMemberProjection {
            subject,
            selector,
            arguments,
            range,
        } => {
            let canonical_selector = TypeMemberSelector::from_syntax(selector);
            if let Some(lowered) = lower_scoped_derived_projection(
                store,
                declarations,
                resolver,
                site,
                binders,
                subject,
                canonical_selector,
                arguments,
                diagnostics,
            ) {
                return lowered;
            }
            resolve_type_member_projection(store, declarations, resolver, site, subject, selector, arguments, *range, diagnostics)
                .map_ready(|ty| intern_scoped_free(store, ty))
        }
        TypeAnnotationExpr::Protocol {
            super_protocols,
            members,
            tail,
            range,
        } => resolve_protocol_type_form(store, declarations, resolver, site, super_protocols, members, tail, *range, diagnostics)
            .map_ready(|ty| intern_scoped_free(store, ty)),
        TypeAnnotationExpr::Reference(sym_ref) => {
            let name = sym_ref.leaf_name();
            if sym_ref.members.is_empty() {
                if let Some((depth, index, _kind)) = binders.resolve(name) {
                    return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Bound { depth, index }));
                }
                if let Some(binding) = site.resolve_type_level_binding(resolver, name) {
                    return match binding {
                        TypeLevelBinding::TypeForm(form) => TypeFormationOutcome::Ready(intern_scoped_free(store, form)),
                        TypeLevelBinding::RecordRow(_) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "record-row generic binding cannot be used as an ordinary type",
                                annotation.range,
                            ));
                            TypeFormationOutcome::Invalid(TypeFormationInvalid::ExpectedProperType { actual: KindId::RECORD_ROW })
                        }
                        TypeLevelBinding::SelectorRow(_) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "selector-row generic binding cannot be used as an ordinary type",
                                annotation.range,
                            ));
                            TypeFormationOutcome::Invalid(TypeFormationInvalid::ExpectedProperType { actual: KindId::SELECTOR_ROW })
                        }
                        TypeLevelBinding::StaticValue { value_type, .. } => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "static value parameter cannot be used as an ordinary type",
                                annotation.range,
                            ));
                            TypeFormationOutcome::Invalid(TypeFormationInvalid::ExpectedProperType {
                                actual: store.kind_of(value_type),
                            })
                        }
                    };
                }
                match name {
                    // `Some` and `None` are the runtime behavior classes of
                    // the canonical Option variants. They are not ordinary
                    // prelude value bindings, but remain valid nominal type
                    // forms for sealed-inheritance and class annotations.
                    "Some" | "None" => {
                        let key = if name == "Some" {
                            telos_native_meta::UniverseKey::Some
                        } else {
                            telos_native_meta::UniverseKey::None
                        };
                        let declaration = crate::core_surface::universe_declaration(key);
                        if let Some(form) = declarations.form(&declaration) {
                            return TypeFormationOutcome::Ready(intern_scoped_free(store, form));
                        }
                    }
                    _ => {}
                }
            }

            let members: Vec<String> = sym_ref.members.iter().map(|member| member.name.clone()).collect();
            if let Some(declaration) = resolver.resolve_type_name(current_module, &sym_ref.root, &members) {
                if let Some(builtin) = crate::typing_builtins::TypingBuiltins::shared().and_then(|builtins| builtins.classify(&declaration)) {
                    use crate::typing_builtins::TypingBuiltin;
                    match builtin {
                        TypingBuiltin::Never => {
                            let never = store.never();
                            return TypeFormationOutcome::Ready(intern_scoped_free(store, never));
                        }
                        TypingBuiltin::Any => {
                            let any = store.any();
                            return TypeFormationOutcome::Ready(intern_scoped_free(store, any));
                        }
                        TypingBuiltin::TypeAlias => {
                            let classifier = store.type_classifier();
                            return TypeFormationOutcome::Ready(intern_scoped_free(store, classifier));
                        }
                        TypingBuiltin::Dynamic => return TypeFormationOutcome::Dynamic,
                        _ => {}
                    }
                }
                let runtime_form = declarations
                    .intrinsic_runtime_owner(&declaration)
                    .and_then(|_| declarations.runtime_form(store, &declaration));
                if let Some(form) = runtime_form
                    .or_else(|| declarations.form(&declaration))
                    .or_else(|| resolver.resolve_alias_form(&declaration))
                {
                    TypeFormationOutcome::Ready(intern_scoped_free(store, form))
                } else {
                    TypeFormationOutcome::Missing(TypeFormationMissing::DeclarationProduct(declaration))
                }
            } else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!("unresolved type `{}`", sym_ref.root),
                    annotation.range,
                ));
                TypeFormationOutcome::Unresolved(TypeFormationUnresolved::Name(name.into()))
            }
        }
        TypeAnnotationExpr::Application { origin, arguments, .. } => {
            if let Some((definition, product)) = static_type_definition_for_application(resolver, current_module, origin) {
                return lower_scoped_static_type_application(
                    store,
                    declarations,
                    resolver,
                    site,
                    binders,
                    &definition,
                    &product,
                    arguments,
                    annotation.range,
                    diagnostics,
                );
            }
            let intrinsic_constructor = if let TypeAnnotationExpr::Reference(reference) = &origin.expr {
                let members = reference.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
                resolver
                    .resolve_type_name(current_module, &reference.root, &members)
                    .filter(|declaration| matches!(declarations.semantic_form(declaration), Some(DeclarationSemanticForm::Intrinsic(_))))
                    .and_then(|declaration| declarations.form(&declaration))
            } else {
                None
            };
            let scoped_origin = if let Some(form) = intrinsic_constructor {
                intern_scoped_free(store, form)
            } else {
                scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, origin, diagnostics))
            };
            if intrinsic_application_has_domain(
                store,
                declarations,
                scoped_origin,
                IntrinsicTypeApplication::Record,
                VariadicApplicationDomain::RecordFields,
            ) {
                if arguments.is_empty() {
                    return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Record(Box::new([]))));
                }
                if arguments.len() != 1 {
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TooManyTypeArguments);
                }
                let telos_ast::ast::GenericArgumentSyntax::Expansion(expansion) = &arguments[0] else {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "RecordFields applications require an explicit `**` expansion",
                        arguments[0].range(),
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                };
                if expansion.mode != ExpansionMode::Labeled {
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                }
                if let TypeAnnotationExpr::Reference(reference) = &expansion.operand.expr
                    && reference.members.is_empty()
                {
                    if let Some((depth, index, KindId::RECORD_ROW)) = binders.resolve(reference.leaf_name()) {
                        return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::OpenRecord(ScopedOpenRecord {
                            fields: Box::new([]),
                            tail: ScopedRecordTail::Bound { depth, index },
                        })));
                    }
                    if let Some(TypeLevelBinding::RecordRow(parameter)) = site.resolve_type_level_binding(resolver, reference.leaf_name()) {
                        return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::OpenRecord(ScopedOpenRecord {
                            fields: Box::new([]),
                            tail: ScopedRecordTail::FreeParameter(parameter),
                        })));
                    }
                }
                let lowered = scoped_ready_or_propagate!(lower_scoped_type_form(
                    store,
                    declarations,
                    resolver,
                    site,
                    binders,
                    &expansion.operand,
                    diagnostics,
                ));
                if matches!(store.arena().get_scoped(lowered), ScopedTypeData::Record(_) | ScopedTypeData::OpenRecord(_))
                    || matches!(store.arena().get_scoped(lowered), ScopedTypeData::Free(ty) if matches!(store.get(*ty), TypeData::Record(_)))
                {
                    return TypeFormationOutcome::Ready(lowered);
                }
                return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
            }
            if intrinsic_application_has_domain(
                store,
                declarations,
                scoped_origin,
                IntrinsicTypeApplication::Pack,
                VariadicApplicationDomain::Complete,
            ) && arguments.iter().all(|argument| {
                matches!(
                    argument,
                    telos_ast::ast::GenericArgumentSyntax::Single(_) | telos_ast::ast::GenericArgumentSyntax::Labeled { .. }
                )
            }) {
                // Concrete structural Pack type: `Pack<A, B, label: C>`.
                let mut elements = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    let (label, annotation) = match argument {
                        telos_ast::ast::GenericArgumentSyntax::Single(annotation) => (None, annotation),
                        telos_ast::ast::GenericArgumentSyntax::Labeled { label, ty, .. } => (Some(label.as_str().into()), ty),
                        _ => unreachable!("structural Pack entries are Single or Labeled"),
                    };
                    let ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, annotation, diagnostics,));
                    scoped_ready_or_propagate!(require_scoped_proper(store, ty, binders, current_module, annotation.range, diagnostics,));
                    elements.push(ScopedTupleElement { label, ty });
                }
                let mut seen_labels = std::collections::HashSet::new();
                let mut seen_labeled = false;
                for (element, argument) in elements.iter().zip(arguments) {
                    let invalid = match &element.label {
                        Some(label) => {
                            seen_labeled = true;
                            (!seen_labels.insert(label.clone())).then_some("duplicate label in a structural Pack type")
                        }
                        None => seen_labeled.then_some("positional Pack entries must precede labeled entries"),
                    };
                    if let Some(message) = invalid {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            message,
                            argument.range(),
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                    }
                }
                return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Pack(ScopedPackType {
                    elements: elements.into_boxed_slice(),
                    positional_remainder: ScopedPackRemainder::None,
                    labeled_remainder: ScopedPackRemainder::None,
                })));
            }
            if intrinsic_application_has_domain(
                store,
                declarations,
                scoped_origin,
                IntrinsicTypeApplication::Pack,
                VariadicApplicationDomain::Complete,
            ) && arguments
                .iter()
                .any(|argument| matches!(argument, telos_ast::ast::GenericArgumentSyntax::Remainder(_)))
            {
                if arguments.len() != 1 {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "a structural Pack type accepts one anonymous remainder argument",
                        annotation.range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                }
                let telos_ast::ast::GenericArgumentSyntax::Remainder(remainder) = &arguments[0] else {
                    unreachable!("the Pack remainder branch requires one remainder argument")
                };
                let value = match &remainder.remainder {
                    telos_ast::ast::AnonymousRemainderSyntax::Unconstrained(_) => ScopedPackRemainder::Unconstrained,
                    telos_ast::ast::AnonymousRemainderSyntax::Typed { constraint, range } => {
                        let constraint =
                            scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, constraint, diagnostics,));
                        scoped_ready_or_propagate!(require_scoped_proper(store, constraint, binders, current_module, *range, diagnostics,));
                        ScopedPackRemainder::Typed(constraint)
                    }
                };
                let (positional_remainder, labeled_remainder) = match remainder.mode {
                    ExpansionMode::Positional => (value, ScopedPackRemainder::None),
                    ExpansionMode::Labeled => (ScopedPackRemainder::None, value),
                    ExpansionMode::Complete => (value, value),
                };
                return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Pack(ScopedPackType {
                    elements: Box::new([]),
                    positional_remainder,
                    labeled_remainder,
                })));
            }
            if let Some(contract) = scoped_generic_application_contract(store, declarations, scoped_origin)
                && contract.has_variadic_binder()
                && contract.variadic_domains().as_deref() == Some(&[VariadicApplicationDomain::RecordFields])
            {
                let fixed_count = contract
                    .parameter_modes
                    .iter()
                    .take_while(|mode| **mode == GenericParameterMode::Single)
                    .count();
                if arguments.len() < fixed_count || arguments.len() > fixed_count + 1 {
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TooManyTypeArguments);
                }

                let mut lowered = Vec::with_capacity(contract.parameter_modes.len());
                for argument in arguments.iter().take(fixed_count) {
                    let telos_ast::ast::GenericArgumentSyntax::Single(argument) = argument else {
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                    };
                    lowered.push(scoped_ready_or_propagate!(lower_scoped_type_form(
                        store,
                        declarations,
                        resolver,
                        site,
                        binders,
                        argument,
                        diagnostics,
                    )));
                }

                let row = if arguments.len() == fixed_count {
                    store.arena_mut().intern_scoped(ScopedTypeData::RecordRow(ScopedRecordRow {
                        fields: Box::new([]),
                        tail: ScopedRecordRowTail::Closed,
                    }))
                } else {
                    let telos_ast::ast::GenericArgumentSyntax::Expansion(expansion) = &arguments[fixed_count] else {
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                    };
                    if expansion.mode != ExpansionMode::Labeled {
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                    }
                    // Lexical lambda binders take precedence over enclosing
                    // declaration bindings. Forward their row identity rather
                    // than lowering them as an ordinary scoped type term.
                    let row = if let TypeAnnotationExpr::Reference(reference) = &expansion.operand.expr
                        && reference.members.is_empty()
                        && let Some((depth, index, KindId::RECORD_ROW)) = binders.resolve(reference.leaf_name())
                    {
                        store.arena_mut().intern_scoped(ScopedTypeData::RecordRow(ScopedRecordRow {
                            fields: Box::new([]),
                            tail: ScopedRecordRowTail::Bound { depth, index },
                        }))
                    } else if let TypeAnnotationExpr::Reference(reference) = &expansion.operand.expr
                        && reference.members.is_empty()
                        && binders.resolve(reference.leaf_name()).is_none()
                        && let Some(TypeLevelBinding::RecordRow(parameter)) = site.resolve_type_level_binding(resolver, reference.leaf_name())
                    {
                        store.arena_mut().intern_scoped(ScopedTypeData::RecordRow(ScopedRecordRow {
                            fields: Box::new([]),
                            tail: ScopedRecordRowTail::FreeParameter(parameter),
                        }))
                    } else {
                        scoped_ready_or_propagate!(lower_scoped_type_form(
                            store,
                            declarations,
                            resolver,
                            site,
                            binders,
                            &expansion.operand,
                            diagnostics,
                        ))
                    };
                    let row = match store.arena().get_scoped(row).clone() {
                        ScopedTypeData::Record(fields) => store.arena_mut().intern_scoped(ScopedTypeData::RecordRow(ScopedRecordRow {
                            fields,
                            tail: ScopedRecordRowTail::Closed,
                        })),
                        ScopedTypeData::OpenRecord(record) => {
                            let tail = match record.tail {
                                ScopedRecordTail::FreeParameter(parameter) => ScopedRecordRowTail::FreeParameter(parameter),
                                ScopedRecordTail::Bound { depth, index } => ScopedRecordRowTail::Bound { depth, index },
                                ScopedRecordTail::Anonymous(remainder) => ScopedRecordRowTail::Anonymous(remainder),
                            };
                            store
                                .arena_mut()
                                .intern_scoped(ScopedTypeData::RecordRow(ScopedRecordRow { fields: record.fields, tail }))
                        }
                        ScopedTypeData::RecordRow(_) => row,
                        ScopedTypeData::Free(ty) => match store.get(ty).clone() {
                            TypeData::Record(canonical_row) => {
                                let canonical = store.record_row(canonical_row).clone();
                                let fields = canonical
                                    .fields
                                    .iter()
                                    .map(|field| ScopedRecordField {
                                        key: field.key.clone(),
                                        ty: intern_scoped_free(store, field.ty),
                                        presence: field.presence,
                                    })
                                    .collect::<Vec<_>>()
                                    .into_boxed_slice();
                                let tail = match canonical.tail {
                                    RecordRowTail::Closed => ScopedRecordRowTail::Closed,
                                    RecordRowTail::Parameter(parameter) => ScopedRecordRowTail::FreeParameter(parameter),
                                    RecordRowTail::Projection(projection) => ScopedRecordRowTail::Projection(projection),
                                    RecordRowTail::Anonymous(remainder) => ScopedRecordRowTail::Anonymous(remainder.map(|ty| intern_scoped_free(store, ty))),
                                };
                                store.arena_mut().intern_scoped(ScopedTypeData::RecordRow(ScopedRecordRow { fields, tail }))
                            }
                            TypeData::TypeMemberProjection(_) if store.kind_of(ty) == KindId::RECORD_ROW => {
                                store.arena_mut().intern_scoped(ScopedTypeData::RecordRow(ScopedRecordRow {
                                    fields: Box::new([]),
                                    tail: ScopedRecordRowTail::Projection(ty),
                                }))
                            }
                            _ => return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                        },
                        _ => return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                    };
                    match scoped_kind(store, row, binders) {
                        TypeFormationOutcome::Ready(KindId::RECORD_ROW) => row,
                        TypeFormationOutcome::Ready(_) | TypeFormationOutcome::Invalid(_) => {
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                        }
                        TypeFormationOutcome::Dynamic => return TypeFormationOutcome::Dynamic,
                        TypeFormationOutcome::Missing(reason) => return TypeFormationOutcome::Missing(reason),
                        TypeFormationOutcome::Unresolved(reason) => return TypeFormationOutcome::Unresolved(reason),
                        TypeFormationOutcome::Blocked(reason) => return TypeFormationOutcome::Blocked(reason),
                        TypeFormationOutcome::Cancelled => return TypeFormationOutcome::Cancelled,
                        TypeFormationOutcome::BudgetExceeded(report) => return TypeFormationOutcome::BudgetExceeded(report),
                        TypeFormationOutcome::InternalFailure(failure) => return TypeFormationOutcome::InternalFailure(failure),
                    }
                };
                lowered.push(row);

                let origin_kind = scoped_ready_or_propagate!(scoped_kind(store, scoped_origin, binders));
                let mut argument_kinds = Vec::with_capacity(lowered.len());
                for &argument in &lowered {
                    argument_kinds.push(scoped_ready_or_propagate!(scoped_kind(store, argument, binders)));
                }
                return match store.apply_kind(origin_kind, &argument_kinds) {
                    Ok(_) => TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Applied {
                        origin: scoped_origin,
                        arguments: lowered.into_boxed_slice(),
                    })),
                    Err(KindApplicationError::NotApplicable { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::NotAConstructor),
                    Err(KindApplicationError::TooManyArguments { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TooManyTypeArguments),
                    Err(KindApplicationError::ArgumentKindMismatch { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                    Err(KindApplicationError::ValueNotInClassifier { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                };
            }
            if let Some(contract) = scoped_generic_application_contract(store, declarations, scoped_origin)
                && contract.has_variadic_binder()
            {
                debug_assert_eq!(contract.parameter_kinds.len(), contract.parameter_modes.len());
                let Some(domains) = contract.variadic_domains() else {
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                };
                let fixed_count = contract
                    .parameter_modes
                    .iter()
                    .take_while(|mode| **mode == GenericParameterMode::Single)
                    .count();
                let mut lowered = Vec::with_capacity(contract.parameter_modes.len());
                for argument in arguments.iter().take(fixed_count) {
                    let telos_ast::ast::GenericArgumentSyntax::Single(argument) = argument else {
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                    };
                    lowered.push(scoped_ready_or_propagate!(lower_scoped_type_form(
                        store,
                        declarations,
                        resolver,
                        site,
                        binders,
                        argument,
                        diagnostics,
                    )));
                }
                if arguments.len() < fixed_count {
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TooManyTypeArguments);
                }
                let mut positional_segments = Vec::new();
                let mut labeled_segments = Vec::new();
                for argument in arguments.iter().skip(fixed_count) {
                    match argument {
                        telos_ast::ast::GenericArgumentSyntax::Single(argument) | telos_ast::ast::GenericArgumentSyntax::Labeled { ty: argument, .. } => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "generic pack contributions require an explicit `*`, `**`, or `***` expansion",
                                argument.range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        telos_ast::ast::GenericArgumentSyntax::Value(expr) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "generic pack contributions require an explicit `*`, `**`, or `***` expansion",
                                expr.range(),
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        telos_ast::ast::GenericArgumentSyntax::Expansion(expansion) => {
                            let operand = scoped_ready_or_propagate!(lower_scoped_type_form(
                                store,
                                declarations,
                                resolver,
                                site,
                                binders,
                                &expansion.operand,
                                diagnostics,
                            ));
                            match expansion.mode {
                                ExpansionMode::Positional => positional_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                    store,
                                    operand,
                                    binders,
                                    ScopedPackProjectionLane::Positionals,
                                ))),
                                ExpansionMode::Labeled => labeled_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                    store,
                                    operand,
                                    binders,
                                    ScopedPackProjectionLane::Labeled,
                                ))),
                                ExpansionMode::Complete => {
                                    positional_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                        store,
                                        operand,
                                        binders,
                                        ScopedPackProjectionLane::Positionals,
                                    )));
                                    labeled_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                        store,
                                        operand,
                                        binders,
                                        ScopedPackProjectionLane::Labeled,
                                    )));
                                }
                            }
                        }
                        telos_ast::ast::GenericArgumentSyntax::Remainder(remainder) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "typed remainder syntax `*:` / `**:` / `***:` is only supported in structural Pack type annotations",
                                remainder.range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        telos_ast::ast::GenericArgumentSyntax::InferenceHole { range } => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "`_` requires an inference-producing context; this declaration requires a complete generic argument",
                                *range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                    }
                }
                let positionals = store
                    .arena_mut()
                    .intern_scoped(ScopedTypeData::TypePackConcat(positional_segments.into_boxed_slice()));
                let labeled = store
                    .arena_mut()
                    .intern_scoped(ScopedTypeData::LabeledTypePackConcat(labeled_segments.into_boxed_slice()));
                for domain in domains {
                    lowered.push(match domain {
                        VariadicApplicationDomain::Positionals => positionals,
                        VariadicApplicationDomain::Labeled => labeled,
                        VariadicApplicationDomain::Complete => store.arena_mut().intern_scoped(ScopedTypeData::CompleteTypePack { positionals, labeled }),
                        VariadicApplicationDomain::RecordFields => {
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                        }
                    });
                }
                if intrinsic_application_has_domain(
                    store,
                    declarations,
                    scoped_origin,
                    IntrinsicTypeApplication::Tuple,
                    VariadicApplicationDomain::Complete,
                ) && lowered.len() == 1
                {
                    if let ScopedTypeData::CompleteTypePack { positionals, labeled } = store.arena().get_scoped(lowered[0]).clone() {
                        return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::TupleFromPacks { positionals, labeled }));
                    }
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                }
                if intrinsic_application_has_domain(
                    store,
                    declarations,
                    scoped_origin,
                    IntrinsicTypeApplication::Pack,
                    VariadicApplicationDomain::Complete,
                ) && lowered.len() == 1
                {
                    if let ScopedTypeData::CompleteTypePack { positionals, labeled } = store.arena().get_scoped(lowered[0]).clone() {
                        return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::PackFromPacks { positionals, labeled }));
                    }
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                }
                let origin_kind = scoped_ready_or_propagate!(scoped_kind(store, scoped_origin, binders));
                let mut argument_kinds = Vec::with_capacity(lowered.len());
                for &argument in &lowered {
                    argument_kinds.push(scoped_ready_or_propagate!(scoped_kind(store, argument, binders)));
                }
                return match store.apply_kind(origin_kind, &argument_kinds) {
                    Ok(_) => TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Applied {
                        origin: scoped_origin,
                        arguments: lowered.into_boxed_slice(),
                    })),
                    Err(KindApplicationError::NotApplicable { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::NotAConstructor),
                    Err(KindApplicationError::TooManyArguments { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TooManyTypeArguments),
                    Err(KindApplicationError::ArgumentKindMismatch { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                    Err(KindApplicationError::ValueNotInClassifier { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                };
            }
            let origin_kind = scoped_ready_or_propagate!(scoped_kind(store, scoped_origin, binders));
            let parameter_elements = match store.get_kind(origin_kind) {
                KindData::Arrow { parameters, .. } => parameters.iter().map(|parameter| parameter.element).collect::<Vec<_>>(),
                _ => Vec::new(),
            };
            let mut scoped_arguments = Vec::with_capacity(arguments.len());
            for (index, argument) in arguments.iter().enumerate() {
                let telos_ast::ast::GenericArgumentSyntax::Single(argument) = argument else {
                    let message = match argument {
                        telos_ast::ast::GenericArgumentSyntax::InferenceHole { .. } => {
                            "`_` requires an inference-producing context; this declaration requires a complete generic argument"
                        }
                        _ => "type-pack expansion is not available in this scoped type form",
                    };
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        message,
                        argument.range(),
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                };
                if matches!(&argument.expr, TypeAnnotationExpr::ExactEnumCase { .. })
                    && let Some(&element) = parameter_elements.get(index)
                    && matches!(store.split_classifier(element), crate::static_domain::StaticValueDomain::ValueType(_))
                {
                    let ty = scoped_ready_or_propagate!(resolve_value_classified_term_argument(
                        store,
                        declarations,
                        resolver,
                        site,
                        argument,
                        diagnostics,
                    ));
                    scoped_arguments.push(intern_scoped_free(store, ty));
                    continue;
                }
                scoped_arguments.push(scoped_ready_or_propagate!(lower_scoped_type_form(
                    store,
                    declarations,
                    resolver,
                    site,
                    binders,
                    argument,
                    diagnostics,
                )));
            }
            let mut argument_kinds = Vec::with_capacity(scoped_arguments.len());
            for &argument in &scoped_arguments {
                argument_kinds.push(scoped_ready_or_propagate!(scoped_kind(store, argument, binders)));
            }
            match store.apply_kind(origin_kind, &argument_kinds) {
                Ok(_) => TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Applied {
                    origin: scoped_origin,
                    arguments: scoped_arguments.into_boxed_slice(),
                })),
                Err(KindApplicationError::NotApplicable { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::NotAConstructor),
                Err(KindApplicationError::TooManyArguments { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TooManyTypeArguments),
                Err(KindApplicationError::ArgumentKindMismatch { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                Err(KindApplicationError::ValueNotInClassifier { .. }) => TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
            }
        }
        TypeAnnotationExpr::Tuple { elements, .. } => {
            let mut positional_segments = Vec::new();
            let mut labeled_segments = Vec::new();
            let mut fixed_elements = Vec::with_capacity(elements.len());
            let mut has_expansion = false;
            let mut positional_remainder = ScopedPackRemainder::None;
            let mut labeled_remainder = ScopedPackRemainder::None;
            let mut seen_labels = std::collections::HashSet::new();
            let mut labeled_phase = false;
            for element in elements {
                match element {
                    telos_ast::ast::TypeTupleItem::Element(element) => {
                        let ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, &element.ty, diagnostics,));
                        scoped_ready_or_propagate!(require_scoped_proper(store, ty, binders, current_module, element.range, diagnostics));
                        fixed_elements.push(ScopedTupleElement {
                            label: element.label.clone().map(Into::into),
                            ty,
                        });
                        if let Some(label) = &element.label {
                            if !seen_labels.insert(label.clone()) {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::RecordDuplicateField,
                                    format!("duplicate label `{label}` in tuple type annotation"),
                                    element.range,
                                ));
                                return TypeFormationOutcome::Invalid(TypeFormationInvalid::DuplicateRecordField(FieldKey::symbol(label.clone())));
                            }
                            labeled_phase = true;
                            labeled_segments.push(
                                store.arena_mut().intern_scoped(ScopedTypeData::LabeledTypePack(
                                    vec![ScopedLabeledTypePackElement {
                                        label: label.clone().into(),
                                        element: ty,
                                    }]
                                    .into_boxed_slice(),
                                )),
                            );
                        } else {
                            if labeled_phase {
                                return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                            }
                            positional_segments.push(store.arena_mut().intern_scoped(ScopedTypeData::TypePack(vec![ty].into_boxed_slice())));
                        }
                    }
                    telos_ast::ast::TypeTupleItem::Expansion(expansion) => {
                        has_expansion = true;
                        if labeled_phase && expansion.mode != ExpansionMode::Labeled {
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        let operand = scoped_ready_or_propagate!(lower_scoped_type_form(
                            store,
                            declarations,
                            resolver,
                            site,
                            binders,
                            &expansion.operand,
                            diagnostics,
                        ));
                        match expansion.mode {
                            ExpansionMode::Positional => positional_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                store,
                                operand,
                                binders,
                                ScopedPackProjectionLane::Positionals,
                            ))),
                            ExpansionMode::Labeled => {
                                labeled_phase = true;
                                labeled_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                    store,
                                    operand,
                                    binders,
                                    ScopedPackProjectionLane::Labeled,
                                )));
                            }
                            ExpansionMode::Complete => {
                                positional_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                    store,
                                    operand,
                                    binders,
                                    ScopedPackProjectionLane::Positionals,
                                )));
                                labeled_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                    store,
                                    operand,
                                    binders,
                                    ScopedPackProjectionLane::Labeled,
                                )));
                            }
                        }
                    }
                    telos_ast::ast::TypeTupleItem::Remainder(remainder) => {
                        let value = match &remainder.remainder {
                            telos_ast::ast::AnonymousRemainderSyntax::Unconstrained(_) => ScopedPackRemainder::Unconstrained,
                            telos_ast::ast::AnonymousRemainderSyntax::Typed { constraint, range } => {
                                let ty =
                                    scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, constraint, diagnostics));
                                scoped_ready_or_propagate!(require_scoped_proper(store, ty, binders, current_module, *range, diagnostics));
                                ScopedPackRemainder::Typed(ty)
                            }
                        };
                        use telos_ast::ast::RemainderLaneMode as L;
                        let pos = matches!(remainder.mode, L::Positional | L::Complete);
                        let lab = matches!(remainder.mode, L::Labeled | L::Complete);
                        if (pos && positional_remainder != ScopedPackRemainder::None) || (lab && labeled_remainder != ScopedPackRemainder::None) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "duplicate remainder in scoped Tuple",
                                remainder.range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        if pos {
                            positional_remainder = value;
                        }
                        if lab {
                            labeled_remainder = value;
                        }
                    }
                }
            }
            if !has_expansion {
                let unit = store.unit();
                let never = store.never();
                return TypeFormationOutcome::Ready(store.arena_mut().intern_tuple_shape(
                    crate::types::type_lambda::ScopedTupleType {
                        elements: fixed_elements.into_boxed_slice(),
                        positional_remainder,
                        labeled_remainder,
                    },
                    unit,
                    never,
                ));
            }
            if positional_remainder != ScopedPackRemainder::None || labeled_remainder != ScopedPackRemainder::None {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "Tuple remainders cannot be combined with type-pack expansion",
                    annotation.range,
                ));
                return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
            }
            let positionals = store
                .arena_mut()
                .intern_scoped(ScopedTypeData::TypePackConcat(positional_segments.into_boxed_slice()));
            let labeled = store
                .arena_mut()
                .intern_scoped(ScopedTypeData::LabeledTypePackConcat(labeled_segments.into_boxed_slice()));
            TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::TupleFromPacks { positionals, labeled }))
        }
        TypeAnnotationExpr::Record { fields, tail, .. } => {
            let mut names = std::collections::HashSet::new();
            let mut scoped_fields = Vec::with_capacity(fields.len());
            for field in fields {
                let key = match record_key_syntax(&field.key, resolver) {
                    Ok(key) => key,
                    Err(RecordKeyProjectionFailure::NotStatic) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordKeyNotStatic,
                            "computed Record type key must be a supported static literal",
                            field.key.range(),
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::RecordKeyNotStatic);
                    }
                    Err(RecordKeyProjectionFailure::InvalidFieldKey) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordInvalidFieldKey,
                            "computed Record type key must be Symbol, String, Int, or Bool",
                            field.key.range(),
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidRecordFieldKey);
                    }
                    Err(RecordKeyProjectionFailure::DeferredToP7(use_id)) => {
                        return TypeFormationOutcome::Unresolved(TypeFormationUnresolved::ComputedStaticKey(use_id));
                    }
                    Err(RecordKeyProjectionFailure::InvalidProjection(_)) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordInvalidFieldKey,
                            "computed Record type key projection is invalid",
                            field.key.range(),
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidRecordFieldKey);
                    }
                };
                if !names.insert(key.clone()) {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::RecordDuplicateField,
                        format!("duplicate field `{key}` in record type annotation"),
                        field.range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::DuplicateRecordField(key));
                }
                let ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, &field.ty, diagnostics,));
                scoped_ready_or_propagate!(require_scoped_proper(store, ty, binders, current_module, field.range, diagnostics));
                let presence = if field.optional {
                    super::row::StructuralMemberPresence::Optional
                } else {
                    super::row::StructuralMemberPresence::Required
                };
                scoped_fields.push(ScopedRecordField { key, ty, presence });
            }
            let scoped_fields = scoped_fields.into_boxed_slice();
            let Some(tail) = tail else {
                return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Record(scoped_fields)));
            };
            let scoped_tail = match tail {
                telos_ast::ast::RecordRowTailSyntax::Captured(named_tail) => {
                    if let Some((depth, index, kind)) = binders.resolve(&named_tail.name) {
                        if kind != KindId::RECORD_ROW {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                format!("record row tail `{}` must have kind RecordFields", named_tail.name),
                                annotation.range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::RecordRowTailKindMismatch { actual: kind });
                        }
                        ScopedRecordTail::Bound { depth, index }
                    } else {
                        match site.resolve_type_level_binding(resolver, &named_tail.name) {
                            Some(TypeLevelBinding::RecordRow(parameter)) => ScopedRecordTail::FreeParameter(parameter),
                            Some(TypeLevelBinding::TypeForm(form)) => {
                                let actual = store.kind_of(form);
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::RecordRowTailKindMismatch,
                                    format!("record row tail `{}` must have kind RecordFields", named_tail.name),
                                    annotation.range,
                                ));
                                return TypeFormationOutcome::Invalid(TypeFormationInvalid::RecordRowTailKindMismatch { actual });
                            }
                            Some(TypeLevelBinding::SelectorRow(_)) => {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::RecordRowTailKindMismatch,
                                    format!("record row tail `{}` must have kind RecordFields, found SelectorRow", named_tail.name),
                                    annotation.range,
                                ));
                                return TypeFormationOutcome::Invalid(TypeFormationInvalid::RecordRowTailKindMismatch { actual: KindId::SELECTOR_ROW });
                            }
                            Some(TypeLevelBinding::StaticValue { value_type, .. }) => {
                                let actual = store.kind_of(value_type);
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::RecordRowTailKindMismatch,
                                    format!("record row tail `{}` must have kind RecordFields", named_tail.name),
                                    annotation.range,
                                ));
                                return TypeFormationOutcome::Invalid(TypeFormationInvalid::RecordRowTailKindMismatch { actual });
                            }
                            None => {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::RecordRowTailUnresolved,
                                    format!("unresolved record row tail `{}`", named_tail.name),
                                    annotation.range,
                                ));
                                return TypeFormationOutcome::Unresolved(TypeFormationUnresolved::Name(named_tail.name.clone().into()));
                            }
                        }
                    }
                }
                telos_ast::ast::RecordRowTailSyntax::Anonymous(telos_ast::ast::AnonymousRecordRemainderSyntax::Unconstrained(_)) => {
                    let key_ty = store.field_key_type(declarations);
                    ScopedRecordTail::Anonymous(super::row::AnonymousRecordRemainder::Unconstrained {
                        key_type: intern_scoped_free(store, key_ty),
                    })
                }
                telos_ast::ast::RecordRowTailSyntax::Anonymous(telos_ast::ast::AnonymousRecordRemainderSyntax::TypedValue { value_type, range }) => {
                    let value_ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, value_type, diagnostics));
                    scoped_ready_or_propagate!(require_scoped_proper(store, value_ty, binders, current_module, *range, diagnostics));
                    let key_ty = store.field_key_type(declarations);
                    ScopedRecordTail::Anonymous(super::row::AnonymousRecordRemainder::Typed {
                        key_type: intern_scoped_free(store, key_ty),
                        value_type: value_ty,
                    })
                }
                telos_ast::ast::RecordRowTailSyntax::Anonymous(telos_ast::ast::AnonymousRecordRemainderSyntax::TypedKey { key_type, range }) => {
                    let key_ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, key_type, diagnostics));
                    scoped_ready_or_propagate!(require_scoped_proper(store, key_ty, binders, current_module, *range, diagnostics));
                    ScopedRecordTail::Anonymous(super::row::AnonymousRecordRemainder::Unconstrained { key_type: key_ty })
                }
                telos_ast::ast::RecordRowTailSyntax::Anonymous(telos_ast::ast::AnonymousRecordRemainderSyntax::Typed { key_type, value_type, range }) => {
                    let key_ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, key_type, diagnostics));
                    scoped_ready_or_propagate!(require_scoped_proper(store, key_ty, binders, current_module, *range, diagnostics));
                    let value_ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, value_type, diagnostics));
                    scoped_ready_or_propagate!(require_scoped_proper(store, value_ty, binders, current_module, *range, diagnostics));
                    ScopedRecordTail::Anonymous(super::row::AnonymousRecordRemainder::Typed {
                        key_type: key_ty,
                        value_type: value_ty,
                    })
                }
            };
            TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::OpenRecord(ScopedOpenRecord {
                fields: scoped_fields,
                tail: scoped_tail,
            })))
        }
        TypeAnnotationExpr::Callable { parameters, result, .. } => {
            let mut positional_segments = Vec::new();
            let mut labeled_segments = Vec::new();
            let mut fixed_parameters = Vec::with_capacity(parameters.len());
            let mut has_expansion = false;
            let mut labeled_phase = false;
            for parameter in parameters {
                match parameter {
                    telos_ast::ast::TypeCallableItem::Parameter(param) => {
                        let ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, &param.ty, diagnostics,));
                        scoped_ready_or_propagate!(require_scoped_proper(store, ty, binders, current_module, param.range, diagnostics));
                        fixed_parameters.push(ScopedCallableParameter {
                            label: param.label.clone().map(Into::into),
                            ty,
                            rest: if param.rest { RestMode::Positional } else { RestMode::None },
                            rest_value: param.rest.then_some(telos_type_meta::declaration::RestValueKindRef::Element),
                        });
                        if let Some(label) = &param.label {
                            labeled_phase = true;
                            labeled_segments.push(
                                store.arena_mut().intern_scoped(ScopedTypeData::LabeledTypePack(
                                    vec![ScopedLabeledTypePackElement {
                                        label: label.clone().into(),
                                        element: ty,
                                    }]
                                    .into_boxed_slice(),
                                )),
                            );
                        } else {
                            if labeled_phase {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::AnnotationUnsupported,
                                    "positional callable parameter cannot follow labeled parameter",
                                    param.range,
                                ));
                                return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                            }
                            positional_segments.push(store.arena_mut().intern_scoped(ScopedTypeData::TypePack(vec![ty].into_boxed_slice())));
                        }
                    }
                    telos_ast::ast::TypeCallableItem::Expansion(expansion) => {
                        has_expansion = true;
                        if labeled_phase && expansion.mode != ExpansionMode::Labeled {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "positional type-pack expansion cannot follow labeled callable parameters",
                                expansion.range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        let operand = scoped_ready_or_propagate!(lower_scoped_type_form(
                            store,
                            declarations,
                            resolver,
                            site,
                            binders,
                            &expansion.operand,
                            diagnostics,
                        ));
                        match expansion.mode {
                            ExpansionMode::Positional => positional_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                store,
                                operand,
                                binders,
                                ScopedPackProjectionLane::Positionals,
                            ))),
                            ExpansionMode::Labeled => {
                                labeled_phase = true;
                                labeled_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                    store,
                                    operand,
                                    binders,
                                    ScopedPackProjectionLane::Labeled,
                                )));
                            }
                            ExpansionMode::Complete => {
                                positional_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                    store,
                                    operand,
                                    binders,
                                    ScopedPackProjectionLane::Positionals,
                                )));
                                labeled_segments.push(scoped_ready_or_propagate!(scoped_pack_projection(
                                    store,
                                    operand,
                                    binders,
                                    ScopedPackProjectionLane::Labeled,
                                )));
                            }
                        }
                    }
                    telos_ast::ast::TypeCallableItem::Remainder(remainder) => {
                        if let telos_ast::ast::AnonymousRemainderSyntax::Typed { constraint, range } = &remainder.remainder {
                            let ty = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, constraint, diagnostics));
                            scoped_ready_or_propagate!(require_scoped_proper(store, ty, binders, current_module, *range, diagnostics));
                        }
                    }
                }
            }
            let scoped_return = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, result, diagnostics,));
            scoped_ready_or_propagate!(require_scoped_proper(store, scoped_return, binders, current_module, result.range, diagnostics));
            if !has_expansion {
                return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Callable(ScopedCallableType {
                    parameters: fixed_parameters.into_boxed_slice(),
                    return_type: scoped_return,
                })));
            }
            let positionals = store
                .arena_mut()
                .intern_scoped(ScopedTypeData::TypePackConcat(positional_segments.into_boxed_slice()));
            let labeled = store
                .arena_mut()
                .intern_scoped(ScopedTypeData::LabeledTypePackConcat(labeled_segments.into_boxed_slice()));
            TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::CallableFromPacks {
                positionals,
                labeled,
                return_type: scoped_return,
            }))
        }
        TypeAnnotationExpr::Union { members, .. } => {
            let mut scoped_members = Vec::with_capacity(members.len());
            for member in members {
                let scoped = scoped_ready_or_propagate!(lower_scoped_type_form(store, declarations, resolver, site, binders, member, diagnostics,));
                scoped_ready_or_propagate!(require_scoped_proper(store, scoped, binders, current_module, member.range, diagnostics));
                scoped_members.push(scoped);
            }
            TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Union(scoped_members.into_boxed_slice())))
        }
        TypeAnnotationExpr::TypeLambda { parameters, body, range } => {
            let lambda_id = scoped_ready_or_propagate!(lower_scoped_type_lambda(
                store,
                declarations,
                resolver,
                site,
                binders,
                parameters,
                body,
                *range,
                diagnostics,
            ));
            TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Lambda(lambda_id)))
        }
        TypeAnnotationExpr::ExactEnumCase {
            enum_target,
            variant_name,
            variant_name_range,
            generic_arguments,
            payload_shape,
            range,
        } => {
            if generic_arguments.is_empty() && payload_shape.is_none() {
                let selector = TypeMemberSelector::Named(variant_name.clone().into());
                if let Some(lowered) = lower_scoped_derived_projection(store, declarations, resolver, site, binders, enum_target, selector, &[], diagnostics) {
                    return lowered;
                }
            }
            if let Some(result) = resolve_static_case_form(
                store,
                declarations,
                resolver,
                site,
                enum_target,
                variant_name,
                generic_arguments,
                payload_shape.as_ref(),
                *range,
                diagnostics,
            ) {
                let ty = scoped_ready_or_propagate!(result);
                return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Free(ty)));
            }
            if generic_arguments.is_empty() && payload_shape.is_none() {
                if let Some(result) = resolve_associated_static_domain_form(store, declarations, resolver, site, enum_target, variant_name) {
                    let ty = scoped_ready_or_propagate!(result);
                    return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Free(ty)));
                }
            }
            if let Some(lowered) = lower_scoped_exact_enum_case_type_form(
                store,
                declarations,
                resolver,
                site,
                binders,
                enum_target,
                variant_name,
                generic_arguments,
                payload_shape.as_ref(),
                *range,
                diagnostics,
            ) {
                return lowered;
            }
            if generic_arguments.is_empty() && payload_shape.is_none() {
                let res = resolve_associated_type_projection(
                    store,
                    declarations,
                    resolver,
                    site,
                    enum_target,
                    variant_name,
                    *variant_name_range,
                    *range,
                    diagnostics,
                );
                let ty = scoped_ready_or_propagate!(res);
                return TypeFormationOutcome::Ready(store.arena_mut().intern_scoped(ScopedTypeData::Free(ty)));
            }
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                "exact enum case syntax is only valid as an inherent impl target",
                *range,
            ));
            TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax)
        }
        TypeAnnotationExpr::Invalid { message, range } => {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                message.clone(),
                *range,
            ));
            TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax)
        }
    }
}

/// Lowers a generic transparent alias body into one canonical type lambda.
pub(crate) fn lower_scoped_type_alias_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    signature: &GenericSignature,
    body: &TypeAnnotation,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<TypeId> {
    let mut binders = ScopedBinderStack::default();
    let parameters = signature
        .parameters
        .iter()
        .map(|&parameter| {
            let data = store.type_parameter(parameter);
            ScopedBinder {
                name: data.name.clone(),
                kind: data.kind,
            }
        })
        .collect::<Vec<_>>();
    let parameter_kinds = parameters.iter().map(|parameter| parameter.kind).collect::<Vec<_>>();
    binders.push(parameters.into_boxed_slice());
    let lowered = lower_scoped_type_form(store, declarations, resolver, site, &mut binders, body, diagnostics);
    let result = match lowered {
        TypeFormationOutcome::Ready(scoped_body) => match scoped_kind(store, scoped_body, &binders) {
            KindResolution::Ready(result_kind) => {
                let provenance = TypeLambdaProvenance {
                    parameter_names: signature
                        .parameters
                        .iter()
                        .map(|&parameter| store.type_parameter(parameter).name.clone())
                        .collect(),
                    parameter_sources: signature
                        .parameters
                        .iter()
                        .filter_map(|&parameter| store.type_parameter(parameter).source.clone())
                        .collect(),
                    lambda_source: None,
                };
                let lambda_id = store.arena_mut().intern_lambda_with_modes(
                    parameter_kinds.into_boxed_slice(),
                    signature.parameter_modes.clone(),
                    scoped_body,
                    result_kind,
                    Some(provenance),
                );
                TypeFormationOutcome::Ready(store.type_lambda(lambda_id))
            }
            KindResolution::Dynamic => TypeFormationOutcome::Dynamic,
            KindResolution::Missing(reason) => TypeFormationOutcome::Missing(reason),
            KindResolution::Unresolved(reason) => TypeFormationOutcome::Unresolved(reason),
            KindResolution::Invalid(reason) => TypeFormationOutcome::Invalid(reason),
            KindResolution::Blocked(reason) => TypeFormationOutcome::Blocked(reason),
            KindResolution::Cancelled => TypeFormationOutcome::Cancelled,
            KindResolution::BudgetExceeded(report) => TypeFormationOutcome::BudgetExceeded(report),
            KindResolution::InternalFailure(failure) => TypeFormationOutcome::InternalFailure(failure),
        },
        TypeFormationOutcome::Dynamic => TypeFormationOutcome::Dynamic,
        TypeFormationOutcome::Missing(reason) => TypeFormationOutcome::Missing(reason),
        TypeFormationOutcome::Unresolved(reason) => TypeFormationOutcome::Unresolved(reason),
        TypeFormationOutcome::Invalid(reason) => TypeFormationOutcome::Invalid(reason),
        TypeFormationOutcome::Blocked(reason) => TypeFormationOutcome::Blocked(reason),
        TypeFormationOutcome::Cancelled => TypeFormationOutcome::Cancelled,
        TypeFormationOutcome::BudgetExceeded(report) => TypeFormationOutcome::BudgetExceeded(report),
        TypeFormationOutcome::InternalFailure(failure) => TypeFormationOutcome::InternalFailure(failure),
    };
    binders.pop();
    result
}

#[derive(Clone, Debug)]
struct GenericApplicationContract {
    parameter_kinds: Box<[KindId]>,
    parameter_modes: Box<[GenericParameterMode]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum VariadicApplicationDomain {
    Positionals,
    Labeled,
    Complete,
    RecordFields,
}

impl GenericApplicationContract {
    fn from_binder_header(header: &GenericBinderHeader, consumed: usize) -> Option<Self> {
        (consumed <= header.parameters.len()).then(|| Self {
            parameter_kinds: header.parameter_kinds[consumed..].to_vec().into_boxed_slice(),
            parameter_modes: header.parameter_modes[consumed..].to_vec().into_boxed_slice(),
        })
    }

    fn from_type_lambda(lambda: &super::type_lambda::TypeLambdaData) -> Self {
        Self {
            parameter_kinds: lambda.parameter_kinds.clone(),
            parameter_modes: lambda.parameter_modes.clone(),
        }
    }

    fn has_variadic_binder(&self) -> bool {
        self.parameter_modes.iter().any(|mode| *mode != GenericParameterMode::Single)
    }

    fn variadic_domains(&self) -> Option<Vec<VariadicApplicationDomain>> {
        if self.parameter_kinds.len() != self.parameter_modes.len() {
            return None;
        }

        let fixed_count = self.parameter_modes.iter().take_while(|mode| **mode == GenericParameterMode::Single).count();
        self.parameter_kinds
            .iter()
            .skip(fixed_count)
            .zip(self.parameter_modes.iter().skip(fixed_count))
            .map(|(kind, mode)| {
                let domain = match (*kind, *mode) {
                    (KindId::TYPE_PACK, GenericParameterMode::PositionalPack) => VariadicApplicationDomain::Positionals,
                    (KindId::LABELED_TYPE_PACK, GenericParameterMode::LabeledPack) => VariadicApplicationDomain::Labeled,
                    (KindId::RECORD_ROW, GenericParameterMode::LabeledPack) => VariadicApplicationDomain::RecordFields,
                    (KindId::COMPLETE_TYPE_PACK, GenericParameterMode::CompletePack) => VariadicApplicationDomain::Complete,
                    _ => return None,
                };
                Some(domain)
            })
            .collect()
    }
}

fn generic_application_contract(store: &TypeStore, declarations: &DeclarationTypeTable, origin: TypeId) -> Option<GenericApplicationContract> {
    match store.get(origin) {
        TypeData::Nominal { declaration } => declarations
            .generic_binder_header(declaration)
            .and_then(|header| GenericApplicationContract::from_binder_header(header, 0)),
        TypeData::Applied { origin, arguments } => {
            let declaration = store.nominal_origin_declaration(*origin)?;
            declarations
                .generic_binder_header(declaration)
                .and_then(|header| GenericApplicationContract::from_binder_header(header, arguments.len()))
        }
        TypeData::Lambda(lambda) => Some(GenericApplicationContract::from_type_lambda(store.arena().get_lambda(*lambda))),
        _ => None,
    }
}

fn intrinsic_type_application_for_form(store: &TypeStore, declarations: &DeclarationTypeTable, origin: TypeId) -> Option<IntrinsicTypeApplication> {
    let declaration = store.nominal_origin_declaration(origin)?;
    match declarations.semantic_form(declaration)? {
        DeclarationSemanticForm::Ordinary => None,
        DeclarationSemanticForm::Intrinsic(application) => Some(application),
    }
}

fn record_fields_row_from_form(store: &mut TypeStore, declarations: &DeclarationTypeTable, form: TypeId) -> Option<super::id::RecordRowId> {
    match store.get(form).clone() {
        TypeData::Record(row) => Some(row),
        TypeData::TypeMemberProjection(_) if store.kind_of(form) == KindId::RECORD_ROW => {
            crate::types::projection::selected_record_fields_row(store, Some(declarations), form)
                .or_else(|| store.record_row_checked(Vec::new(), RecordRowTail::Projection(form)).ok())
        }
        _ => None,
    }
}

fn scoped_generic_application_contract(
    store: &TypeStore,
    declarations: &DeclarationTypeTable,
    origin: crate::types::id::ScopedTypeId,
) -> Option<GenericApplicationContract> {
    match store.arena().get_scoped(origin) {
        ScopedTypeData::Free(origin) => generic_application_contract(store, declarations, *origin),
        ScopedTypeData::Lambda(lambda) => Some(GenericApplicationContract::from_type_lambda(store.arena().get_lambda(*lambda))),
        _ => None,
    }
}

fn intrinsic_type_application_for_scoped_form(
    store: &TypeStore,
    declarations: &DeclarationTypeTable,
    origin: crate::types::id::ScopedTypeId,
) -> Option<IntrinsicTypeApplication> {
    let ScopedTypeData::Free(origin) = store.arena().get_scoped(origin) else {
        return None;
    };
    intrinsic_type_application_for_form(store, declarations, *origin)
}

fn intrinsic_application_has_domain(
    store: &TypeStore,
    declarations: &DeclarationTypeTable,
    origin: crate::types::id::ScopedTypeId,
    intrinsic: IntrinsicTypeApplication,
    expected_domain: VariadicApplicationDomain,
) -> bool {
    intrinsic_type_application_for_scoped_form(store, declarations, origin) == Some(intrinsic)
        && scoped_generic_application_contract(store, declarations, origin)
            .and_then(|contract| contract.variadic_domains())
            .is_some_and(|domains| domains.as_slice() == [expected_domain])
}

fn intrinsic_application_has_type_domain(
    store: &TypeStore,
    declarations: &DeclarationTypeTable,
    origin: TypeId,
    intrinsic: IntrinsicTypeApplication,
    expected_domain: VariadicApplicationDomain,
) -> bool {
    intrinsic_type_application_for_form(store, declarations, origin) == Some(intrinsic)
        && generic_application_contract(store, declarations, origin)
            .and_then(|contract| contract.variadic_domains())
            .is_some_and(|domains| domains.as_slice() == [expected_domain])
}

#[allow(clippy::too_many_arguments)]
fn lower_scoped_type_lambda(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    binders: &mut ScopedBinderStack,
    parameters: &[telos_ast::ast::TypeLambdaParameter],
    body: &TypeAnnotation,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<crate::types::id::TypeLambdaId> {
    let current_module = &site.module;
    let mut parameter_kinds = Vec::with_capacity(parameters.len());
    for parameter in parameters {
        let kind = match parameter.kind.as_ref() {
            None => KindResolution::Ready(KindId::TYPE),
            Some(kind) => resolve_kind_syntax(store, kind),
        };
        let kind = scoped_ready_or_propagate!(kind);
        if kind == KindId::RECORD_ROW {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "RecordFields parameters are supported only on callable generic binders",
                parameter.range,
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::UnsupportedRecordRowBinderSite);
        }
        parameter_kinds.push(kind);
    }
    let scoped_binders: Vec<ScopedBinder> = parameters
        .iter()
        .zip(parameter_kinds.iter().copied())
        .map(|(parameter, kind)| ScopedBinder {
            name: parameter.name.clone().into_boxed_str(),
            kind,
        })
        .collect();
    binders.push(scoped_binders.into_boxed_slice());
    let lowered_body = lower_scoped_type_form(store, declarations, resolver, site, binders, body, diagnostics);
    let result = match lowered_body {
        TypeFormationOutcome::Ready(scoped_body) => match scoped_kind(store, scoped_body, binders) {
            TypeFormationOutcome::Ready(result_kind) => {
                let provenance = TypeLambdaProvenance {
                    parameter_names: parameters.iter().map(|parameter| parameter.name.clone().into_boxed_str()).collect(),
                    parameter_sources: parameters
                        .iter()
                        .map(|parameter| crate::diagnostic::SemanticSourceSpan::new(current_module.clone(), parameter.range))
                        .collect(),
                    lambda_source: Some(crate::diagnostic::SemanticSourceSpan::new(current_module.clone(), range)),
                };
                let lambda_id = store
                    .arena_mut()
                    .intern_lambda(parameter_kinds.into_boxed_slice(), scoped_body, result_kind, Some(provenance));
                TypeFormationOutcome::Ready(lambda_id)
            }
            TypeFormationOutcome::Dynamic => TypeFormationOutcome::Dynamic,
            TypeFormationOutcome::Missing(reason) => TypeFormationOutcome::Missing(reason),
            TypeFormationOutcome::Unresolved(reason) => TypeFormationOutcome::Unresolved(reason),
            TypeFormationOutcome::Invalid(reason) => TypeFormationOutcome::Invalid(reason),
            TypeFormationOutcome::Blocked(reason) => TypeFormationOutcome::Blocked(reason),
            TypeFormationOutcome::Cancelled => TypeFormationOutcome::Cancelled,
            TypeFormationOutcome::BudgetExceeded(report) => TypeFormationOutcome::BudgetExceeded(report),
            TypeFormationOutcome::InternalFailure(failure) => TypeFormationOutcome::InternalFailure(failure),
        },
        TypeFormationOutcome::Dynamic => TypeFormationOutcome::Dynamic,
        TypeFormationOutcome::Missing(reason) => TypeFormationOutcome::Missing(reason),
        TypeFormationOutcome::Unresolved(reason) => TypeFormationOutcome::Unresolved(reason),
        TypeFormationOutcome::Invalid(reason) => TypeFormationOutcome::Invalid(reason),
        TypeFormationOutcome::Blocked(reason) => TypeFormationOutcome::Blocked(reason),
        TypeFormationOutcome::Cancelled => TypeFormationOutcome::Cancelled,
        TypeFormationOutcome::BudgetExceeded(report) => TypeFormationOutcome::BudgetExceeded(report),
        TypeFormationOutcome::InternalFailure(failure) => TypeFormationOutcome::InternalFailure(failure),
    };
    binders.pop();
    result
}

fn effective_trait_ref_for_requirement(
    store: &mut TypeStore,
    site: &TypeFormationSite,
    trait_ref: &TraitRef,
    requirement: &AssociatedTypeRequirementId,
) -> TraitRef {
    if trait_ref.declaration == requirement.owner {
        return trait_ref.clone();
    }
    if let Some(surfaces) = site.trait_surfaces.as_ref() {
        if let Some(closure) = crate::traits::instantiated_supertrait_closure(surfaces, trait_ref, store) {
            if let Some(super_ref) = closure.into_iter().find(|t| t.declaration == requirement.owner) {
                return super_ref;
            }
        }
    }
    TraitRef::new(requirement.owner.clone(), trait_ref.arguments.clone())
}

fn resolve_associated_type_projection(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    subject: &TypeAnnotation,
    name: &str,
    name_range: telos_common::range::SourceRange,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormResolution {
    let current_module = &site.module;
    let subject_ty = match resolve_type_form(store, declarations, resolver, site, subject, diagnostics) {
        TypeFormResolution::Ready(subject) => subject,
        TypeFormResolution::Dynamic => return TypeFormResolution::Dynamic,
        TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
        TypeFormResolution::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
        TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
        TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
        TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
        TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
        TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
    };

    // Both declaration-owned and trait-associated members use `Subject::Name`.
    // Select from the applicable candidates before forming either projection.
    let selector = TypeMemberSelector::Named(name.to_string().into());
    let inherent_owner =
        source_type_member_owner(store, declarations, subject_ty).filter(|owner| resolver.resolve_associated_type_member(owner, &selector).is_some());
    let contextual_self = matches!(subject.expr, TypeAnnotationExpr::SelfType { .. });
    let mut matching_traits = Vec::new();
    if contextual_self {
        for context in site.active_associated_type_contexts() {
            if let Some(requirement) = context.associated_types.get(name) {
                let effective_trait_ref = effective_trait_ref_for_requirement(store, site, &context.trait_ref, requirement);
                if !matching_traits
                    .iter()
                    .any(|(trait_ref, candidate)| candidate == requirement && *trait_ref == effective_trait_ref)
                {
                    matching_traits.push((effective_trait_ref, requirement.clone()));
                }
            }
        }
    }
    if let Some(evidence) = site.generic_evidence.as_ref() {
        let subject_term = TypeTerm::Canonical(subject_ty);
        for conformance_key in evidence.conformances().keys() {
            if conformance_key.subject == subject_term
                || evidence.are_equivalent(&conformance_key.subject, &subject_term) == crate::generic_evidence::GenericEquivalenceProof::Proven
            {
                let contextual_requirements = site
                    .active_associated_type_contexts()
                    .filter(|context| context.trait_ref == conformance_key.trait_ref)
                    .filter_map(|context| context.associated_types.get(name).cloned())
                    .collect::<std::collections::BTreeSet<_>>();
                let requirements: std::collections::BTreeSet<_> = if contextual_requirements.is_empty() {
                    resolver
                        .resolve_associated_type_requirement(&conformance_key.trait_ref.declaration, name)
                        .into_iter()
                        .collect()
                } else {
                    contextual_requirements
                };
                for requirement in requirements {
                    let effective_trait_ref = effective_trait_ref_for_requirement(store, site, &conformance_key.trait_ref, &requirement);
                    if !matching_traits
                        .iter()
                        .any(|(trait_ref, candidate)| *candidate == requirement && *trait_ref == effective_trait_ref)
                    {
                        matching_traits.push((effective_trait_ref, requirement));
                    }
                }
            }
        }
    }
    if usize::from(inherent_owner.is_some()) + matching_traits.len() > 1 {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            format!("ambiguous type member `{name}` for subject"),
            range,
        ));
        return TypeFormResolution::Unresolved(TypeFormationUnresolved::Name(name.into()));
    }
    if inherent_owner.is_some() {
        let syntax_selector = telos_ast::ast::TypeMemberSelectorSyntax::Named {
            name: name.to_string(),
            range: name_range,
        };
        return resolve_type_member_projection(store, declarations, resolver, site, subject, &syntax_selector, &[], range, diagnostics);
    }
    if let Some((trait_ref, requirement)) = matching_traits.pop() {
        return TypeFormResolution::Ready(store.associated_projection(subject_ty, trait_ref, requirement));
    }
    // Compiler-derived `Behavioral` / `Protocol` members (`T::Surface`,
    // `P::Exact`) need no declared owner or assumed conformance.
    if !contextual_self && derived_surface_owner(&selector).is_some() {
        let syntax_selector = telos_ast::ast::TypeMemberSelectorSyntax::Named {
            name: name.to_string(),
            range: name_range,
        };
        return resolve_type_member_projection(store, declarations, resolver, site, subject, &syntax_selector, &[], range, diagnostics);
    }
    let (code, message) = if contextual_self {
        let contexts = site.active_associated_type_contexts().collect::<Vec<_>>();
        if let Some(context) = contexts.first() {
            let message = if contexts.len() == 1 {
                format!("unknown associated type `{name}` in trait `{}`", context.trait_ref.declaration.name)
            } else {
                format!("unknown associated type `{name}` in active trait contexts")
            };
            (DiagnosticCode::AssociatedTypeUnknown, message)
        } else {
            (DiagnosticCode::AnnotationUnresolved, format!("unknown type member `{name}` for subject"))
        }
    } else {
        (DiagnosticCode::AnnotationUnresolved, format!("unknown type member `{name}` for subject"))
    };
    diagnostics.push(SemanticDiagnostic::error_in(current_module.clone(), code, message, name_range));
    TypeFormResolution::Unresolved(TypeFormationUnresolved::Name(name.into()))
}

/// Compiler-derived owner (`Behavioral` before `Protocol`) whose intrinsic
/// family declares `selector`, if any.
fn derived_surface_owner(selector: &TypeMemberSelector) -> Option<IntrinsicTypeOwner> {
    [IntrinsicTypeOwner::Behavioral, IntrinsicTypeOwner::Protocol]
        .into_iter()
        .find(|owner| lookup_intrinsic_type_operation(*owner, selector).is_some())
}

/// Whether `subject` may carry `Protocol` row operators (SURF-OPS-CLOSED,
/// SURF-DERIVED-ONLY): protocol forms, surface projections, and abstract
/// subjects whose evidence is assumed or stuck.
fn is_protocol_capable_subject(store: &TypeStore, subject: TypeId) -> bool {
    match store.get(subject) {
        TypeData::Surface(_)
        | TypeData::RecursiveSurface(_)
        | TypeData::SurfaceRow(_)
        | TypeData::SurfaceSelf(_)
        | TypeData::Parameter(_)
        | TypeData::TypeMemberProjection(_)
        | TypeData::AssociatedProjection(_)
        | TypeData::StaticApplication { .. } => true,
        TypeData::Applied { .. } => store.nominal_origin_declaration(subject).is_none(),
        _ => false,
    }
}

fn source_type_member_owner(store: &TypeStore, declarations: &DeclarationTypeTable, subject: TypeId) -> Option<DeclarationId> {
    let intrinsic_owner = match store.get(subject) {
        TypeData::Tuple(_) | TypeData::TupleFromPacks { .. } | TypeData::Unit => Some(IntrinsicTypeOwner::Tuple),
        TypeData::Record(_) => Some(IntrinsicTypeOwner::Record),
        TypeData::Nominal { declaration } => return Some(declaration.clone()),
        TypeData::Applied { .. } => return store.nominal_origin_declaration(subject).cloned(),
        TypeData::SelfType(term) => return Some(term.owner.clone()),
        TypeData::TypeMemberProjection(projection) => {
            if let Some(member) = projection.source_declaration.as_ref() {
                return Some(member.owner.clone());
            }
            if let ProjectionSubject::Type(subject) = projection.subject {
                return source_type_member_owner(store, declarations, subject);
            }
            return None;
        }
        _ => match store.kind_of(subject) {
            KindId::TYPE_PACK => Some(IntrinsicTypeOwner::TypePack),
            KindId::LABELED_TYPE_PACK => Some(IntrinsicTypeOwner::LabeledTypePack),
            KindId::COMPLETE_TYPE_PACK => Some(IntrinsicTypeOwner::CompleteTypePack),
            KindId::RECORD_ROW => Some(IntrinsicTypeOwner::RecordRow),
            _ => None,
        },
    };
    intrinsic_owner.and_then(|owner| declarations.intrinsic_type_owner_declaration(owner))
}

/// Names the requirement that makes `any Tr` undispatchable.
pub(crate) fn existential_rejection_message(trait_ref: &TraitRef, rejection: &crate::traits::ExistentialRejection) -> String {
    use crate::traits::ExistentialRejection;
    let name = &trait_ref.declaration.name;
    match rejection {
        ExistentialRejection::ClassSideRequirement { requirement } => {
            format!(
                "`any {name}` is not dispatchable: class-side requirement `{:?}` has no receiver value",
                requirement.selector
            )
        }
        ExistentialRejection::SelfInInput { requirement } => format!(
            "`any {name}` is not dispatchable: requirement `{:?}` takes `Self` as an input, which the hidden concrete type cannot accept",
            requirement.selector
        ),
        ExistentialRejection::UnboundAssociatedType { requirement } => {
            format!("`any {name}` is not dispatchable: associated type `{}` is not bound", requirement.index)
        }
    }
}

/// Forms `any Tr`. Dispatchability of the trait is checked later against the
/// elaborated trait surface, because surfaces are built from annotations that
/// may themselves mention existentials.
fn resolve_existential_type(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    trait_requirement: &telos_ast::ast::TraitRequirementSyntax,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormResolution {
    if let Some(binding) = trait_requirement.associated_specializations.first() {
        diagnostics.push(SemanticDiagnostic::error_in(
            site.module.clone(),
            DiagnosticCode::ExistentialNotDispatchable,
            "associated-type bindings in `any` types are not supported yet",
            binding.range,
        ));
        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
    }
    match resolve_trait_ref_for_conformance(store, declarations, resolver, site, &trait_requirement.trait_type, diagnostics) {
        TypeFormationOutcome::Ready(trait_ref) => {
            if let Some(surface) = site.trait_surfaces.as_ref().and_then(|surfaces| surfaces.get(&trait_ref.declaration)) {
                if let Some(sink) = &site.surface_reads {
                    sink.record(&trait_ref.declaration);
                }
                let rejections = crate::traits::existential_dispatchability(surface, store, &[]);
                if !rejections.is_empty() {
                    for rejection in &rejections {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            site.module.clone(),
                            DiagnosticCode::ExistentialNotDispatchable,
                            existential_rejection_message(&trait_ref, rejection),
                            range,
                        ));
                    }
                    return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                }
            }
            TypeFormResolution::Ready(store.existential(trait_ref, std::iter::empty()))
        }
        TypeFormationOutcome::Dynamic => TypeFormResolution::Dynamic,
        TypeFormationOutcome::Missing(reason) => TypeFormResolution::Missing(reason),
        TypeFormationOutcome::Unresolved(reason) => TypeFormResolution::Unresolved(reason),
        TypeFormationOutcome::Invalid(reason) => TypeFormResolution::Invalid(reason),
        TypeFormationOutcome::Blocked(reason) => TypeFormResolution::Blocked(reason),
        TypeFormationOutcome::Cancelled => TypeFormResolution::Cancelled,
        TypeFormationOutcome::BudgetExceeded(report) => TypeFormResolution::BudgetExceeded(report),
        TypeFormationOutcome::InternalFailure(failure) => TypeFormResolution::InternalFailure(failure),
    }
}

fn resolve_qualified_associated_projection(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    subject: &TypeAnnotation,
    trait_requirement: &telos_ast::ast::TraitRequirementSyntax,
    name: &str,
    name_range: telos_common::range::SourceRange,
    _range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormResolution {
    let current_module = &site.module;
    let subject_ty = match resolve_type_form(store, declarations, resolver, site, subject, diagnostics) {
        TypeFormResolution::Ready(s) => s,
        TypeFormResolution::Dynamic => return TypeFormResolution::Dynamic,
        TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
        TypeFormResolution::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
        TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
        TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
        TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
        TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
        TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
    };

    let trait_res = resolve_trait_ref_for_conformance(store, declarations, resolver, site, &trait_requirement.trait_type, diagnostics);
    let trait_ref = match trait_res {
        TypeFormationOutcome::Ready(t) => t,
        TypeFormationOutcome::Dynamic => return TypeFormResolution::Dynamic,
        TypeFormationOutcome::Missing(reason) => return TypeFormResolution::Missing(reason),
        TypeFormationOutcome::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
        TypeFormationOutcome::Invalid(reason) => return TypeFormResolution::Invalid(reason),
        TypeFormationOutcome::Blocked(reason) => return TypeFormResolution::Blocked(reason),
        TypeFormationOutcome::Cancelled => return TypeFormResolution::Cancelled,
        TypeFormationOutcome::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
        TypeFormationOutcome::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
    };

    // Match the full trait reference so a different instantiation of the same
    // trait cannot supply a context-specific requirement mapping.
    let matching_contexts = site
        .active_associated_type_contexts()
        .filter(|context| context.trait_ref == trait_ref)
        .collect::<Vec<_>>();
    if !matching_contexts.is_empty() {
        let requirements = matching_contexts
            .iter()
            .filter_map(|context| context.associated_types.get(name).cloned())
            .collect::<std::collections::BTreeSet<_>>();
        if let Some(requirement) = requirements.iter().next().cloned() {
            if requirements.len() == 1 {
                let trait_ref = effective_trait_ref_for_requirement(store, site, &trait_ref, &requirement);
                return TypeFormResolution::Ready(store.associated_projection(subject_ty, trait_ref, requirement));
            }
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                format!("ambiguous associated type `{name}` in trait `{}`", trait_ref.declaration.name),
                name_range,
            ));
            return TypeFormResolution::Unresolved(TypeFormationUnresolved::Name(name.into()));
        }
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::AssociatedTypeUnknown,
            format!("unknown associated type `{name}` in trait `{}`", trait_ref.declaration.name),
            name_range,
        ));
        return TypeFormResolution::Unresolved(TypeFormationUnresolved::Name(name.into()));
    }

    if let Some(requirement) = resolver.resolve_associated_type_requirement(&trait_ref.declaration, name) {
        let trait_ref = effective_trait_ref_for_requirement(store, site, &trait_ref, &requirement);
        return TypeFormResolution::Ready(store.associated_projection(subject_ty, trait_ref, requirement));
    }

    let requirement = AssociatedTypeRequirementId::new(trait_ref.declaration.clone(), 0);
    TypeFormResolution::Ready(store.associated_projection(subject_ty, trait_ref, requirement))
}

/// Resolves an AST [`TypeAnnotation`] into a type constructor or proper type form.
pub fn resolve_type_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    annotation: &TypeAnnotation,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormResolution {
    let current_module = &site.module;
    macro_rules! type_form_ready_or_return {
        ($result:expr) => {
            match $result {
                TypeFormResolution::Ready(ty) => ty,
                TypeFormResolution::Dynamic => return TypeFormResolution::Dynamic,
                TypeFormResolution::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
                TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
                TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
                TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
            }
        };
    }
    match &annotation.expr {
        TypeAnnotationExpr::Unit { .. } => TypeFormResolution::Ready(store.unit()),
        TypeAnnotationExpr::SelfType { range } => {
            if let Some(self_type) = site.self_type_override {
                TypeFormResolution::Ready(self_type)
            } else if let Some(term) = site.self_term.clone() {
                TypeFormResolution::Ready(store.self_type(term))
            } else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    "Self type is only valid within a class declaration or method context",
                    *range,
                ));
                TypeFormResolution::Unresolved(TypeFormationUnresolved::SelfOutsideOwner)
            }
        }
        TypeAnnotationExpr::AssociatedTypeProjection {
            subject,
            name,
            name_range,
            range,
        } => resolve_associated_type_projection(store, declarations, resolver, site, subject, name, *name_range, *range, diagnostics),
        TypeAnnotationExpr::Existential { trait_ref, range } => resolve_existential_type(store, declarations, resolver, site, trait_ref, *range, diagnostics),
        TypeAnnotationExpr::QualifiedAssociatedTypeProjection {
            subject,
            trait_ref,
            name,
            name_range,
            range,
        } => resolve_qualified_associated_projection(store, declarations, resolver, site, subject, trait_ref, name, *name_range, *range, diagnostics),
        TypeAnnotationExpr::Reference(sym_ref) => {
            let name = sym_ref.leaf_name();
            if sym_ref.members.is_empty() {
                if let Some(binding) = site.resolve_type_level_binding(resolver, name) {
                    return match binding {
                        TypeLevelBinding::TypeForm(form) => TypeFormResolution::Ready(form),
                        TypeLevelBinding::RecordRow(_) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "record-row generic binding cannot be used as an ordinary type",
                                annotation.range,
                            ));
                            TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: KindId::RECORD_ROW })
                        }
                        TypeLevelBinding::SelectorRow(_) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "selector-row generic binding cannot be used as an ordinary type",
                                annotation.range,
                            ));
                            TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: KindId::SELECTOR_ROW })
                        }
                        TypeLevelBinding::StaticValue { value_type, .. } => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "static value parameter cannot be used as an ordinary type",
                                annotation.range,
                            ));
                            TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType {
                                actual: store.kind_of(value_type),
                            })
                        }
                    };
                }
                match name {
                    "Some" | "None" => {
                        let key = if name == "Some" {
                            telos_native_meta::UniverseKey::Some
                        } else {
                            telos_native_meta::UniverseKey::None
                        };
                        let declaration = crate::core_surface::universe_declaration(key);
                        if let Some(form) = declarations.form(&declaration) {
                            return TypeFormResolution::Ready(form);
                        }
                    }
                    _ => {}
                }
            }

            let members: Vec<String> = sym_ref.members.iter().map(|m| m.name.clone()).collect();
            if let Some(decl) = resolver.resolve_type_name(current_module, &sym_ref.root, &members) {
                if let Some(builtin) = crate::typing_builtins::TypingBuiltins::shared().and_then(|builtins| builtins.classify(&decl)) {
                    use crate::typing_builtins::TypingBuiltin;
                    match builtin {
                        TypingBuiltin::Never => return TypeFormResolution::Ready(store.never()),
                        TypingBuiltin::Any => return TypeFormResolution::Ready(store.any()),
                        TypingBuiltin::TypeAlias => return TypeFormResolution::Ready(store.type_classifier()),
                        TypingBuiltin::Dynamic => return TypeFormResolution::Dynamic,
                        _ => {}
                    }
                }
                if let Some(form) = declarations.form(&decl).or_else(|| resolver.resolve_alias_form(&decl)) {
                    TypeFormResolution::Ready(form)
                } else {
                    TypeFormResolution::Missing(TypeFormationMissing::DeclarationProduct(decl))
                }
            } else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!("unresolved type `{}`", sym_ref.root),
                    annotation.range,
                ));
                TypeFormResolution::Unresolved(TypeFormationUnresolved::Name(name.into()))
            }
        }
        TypeAnnotationExpr::Application { origin, arguments, range } => {
            if let Some((definition, product)) = static_type_definition_for_application(resolver, current_module, origin) {
                let signature = &product.definition.signature;
                let result_kind = signature.result_domain.as_kind().unwrap_or(KindId::TYPE);
                if arguments.len() != signature.parameters.len() {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::ApplicationTooManyArguments,
                        format!(
                            "static type definition `{}` expects {} arguments but received {}",
                            definition.name,
                            signature.parameters.len(),
                            arguments.len()
                        ),
                        *range,
                    ));
                    return TypeFormResolution::Invalid(TypeFormationInvalid::TooManyTypeArguments);
                }

                let mut canonical_arguments = Vec::with_capacity(arguments.len());
                for (parameter, argument) in signature.parameters.iter().zip(arguments) {
                    if parameter.mode != GenericParameterMode::Single {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            "static type applications do not support pack parameters",
                            argument.range(),
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                    let resolved_arg = match &parameter.domain {
                        crate::static_domain::StaticValueDomain::Kind(expected_kind) => {
                            let telos_ast::ast::GenericArgumentSyntax::Single(argument) = argument else {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::AnnotationUnsupported,
                                    "static type applications require single type-form arguments for kinded parameters",
                                    argument.range(),
                                ));
                                return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                            };
                            let argument_range = argument.range;
                            let argument = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, argument, diagnostics));
                            let actual_kind = store.kind_of(argument);
                            if actual_kind != *expected_kind {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::ApplicationArgumentKindMismatch,
                                    format!(
                                        "argument {} of static type definition `{}` has kind {}, expected {}",
                                        parameter.index + 1,
                                        definition.name,
                                        store.format_kind(actual_kind),
                                        store.format_kind(*expected_kind)
                                    ),
                                    argument_range,
                                ));
                                return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                            }
                            StaticArgument::Term(argument)
                        }
                        crate::static_domain::StaticValueDomain::ValueType(expected_type) => {
                            match resolve_static_application_value_argument(
                                store,
                                declarations,
                                resolver,
                                site,
                                parameter.index,
                                *expected_type,
                                argument,
                                definition.name.as_ref(),
                                diagnostics,
                            ) {
                                TypeFormationOutcome::Ready(arg) => arg,
                                TypeFormationOutcome::Dynamic => return TypeFormResolution::Dynamic,
                                TypeFormationOutcome::Missing(reason) => return TypeFormResolution::Missing(reason),
                                TypeFormationOutcome::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
                                TypeFormationOutcome::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                                TypeFormationOutcome::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                                TypeFormationOutcome::Cancelled => return TypeFormResolution::Cancelled,
                                TypeFormationOutcome::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                                TypeFormationOutcome::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
                            }
                        }
                    };
                    canonical_arguments.push(resolved_arg);
                }

                let is_closed = !canonical_arguments.iter().any(|arg| match arg {
                    StaticArgument::Term(ty) => store.contains_any_type_parameter(*ty),
                    StaticArgument::RecordRow(_) | StaticArgument::DynamicType => true,
                    StaticArgument::Value(_) => false,
                });
                if is_closed
                    && (product.checked_body.is_some() || product.canonical_program.is_some())
                    && let Some(defs) = resolver.static_definitions_table()
                {
                    let mut values = resolver.static_values_store().unwrap_or_default();
                    if let Some(static_args) = build_evaluator_static_arguments(store, &mut values, signature, &canonical_arguments) {
                        let mut budget = crate::types::outcome::QueryBudget::default();
                        let cancellation = crate::types::outcome::CancellationToken::new();
                        let outcome = run_static_definition_evaluator(store, resolver, &product, &defs, &mut values, &mut budget, &cancellation, &static_args);
                        match outcome {
                            crate::static_eval::StaticEvalOutcome::Reduced(value) => {
                                if let Ok(crate::static_value::StaticValueData::Type(reduced_ty)) = values.get(value) {
                                    return TypeFormResolution::Ready(*reduced_ty);
                                }
                            }
                            crate::static_eval::StaticEvalOutcome::ReducedKinded(reduced_ty) => {
                                return TypeFormResolution::Ready(reduced_ty);
                            }
                            crate::static_eval::StaticEvalOutcome::Cancelled => {
                                return TypeFormResolution::Cancelled;
                            }
                            crate::static_eval::StaticEvalOutcome::BudgetExceeded(report) => {
                                return TypeFormResolution::BudgetExceeded(report);
                            }
                            crate::static_eval::StaticEvalOutcome::Recursive(_) => {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::StaticConstantCycle,
                                    format!("recursive static type evaluation while evaluating `{}`", definition.name),
                                    *range,
                                ));
                                return TypeFormResolution::Blocked(crate::types::outcome::BlockReason::RecursiveFixpoint);
                            }
                            crate::static_eval::StaticEvalOutcome::Blocked(reason) => {
                                return TypeFormResolution::Blocked(reason);
                            }
                            crate::static_eval::StaticEvalOutcome::Dynamic(_) => {
                                return TypeFormResolution::Dynamic;
                            }
                            crate::static_eval::StaticEvalOutcome::Invalid(err) => {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::AnnotationUnsupported,
                                    format!("static type application `{}` failed to evaluate: {err:?}", definition.name),
                                    *range,
                                ));
                                return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                            }
                            crate::static_eval::StaticEvalOutcome::Symbolic(_) | crate::static_eval::StaticEvalOutcome::Unknown(_) => {}
                        }
                    }
                }

                return TypeFormResolution::Ready(store.intern_with_kind(
                    TypeData::StaticApplication {
                        definition,
                        arguments: canonical_arguments.into_boxed_slice(),
                        result_kind,
                    },
                    result_kind,
                ));
            }
            let origin_res = if let TypeAnnotationExpr::Reference(reference) = &origin.expr {
                let members = reference.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
                resolver
                    .resolve_type_name(current_module, &reference.root, &members)
                    .filter(|declaration| matches!(declarations.semantic_form(declaration), Some(DeclarationSemanticForm::Intrinsic(_))))
                    .and_then(|declaration| declarations.form(&declaration))
                    .map(TypeFormResolution::Ready)
                    .unwrap_or_else(|| resolve_type_form(store, declarations, resolver, site, origin, diagnostics))
            } else {
                resolve_type_form(store, declarations, resolver, site, origin, diagnostics)
            };
            let origin_ty = match origin_res {
                TypeFormResolution::Ready(ty) => ty,
                TypeFormResolution::Dynamic => return TypeFormResolution::Dynamic,
                TypeFormResolution::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
                TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
                TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
                TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
            };

            // RecordRow is a separate semantic identity, not a TypeId generic
            // argument. Consume a bound row directly and form the existing
            // structural Record value at this declaration-owned boundary.
            if intrinsic_application_has_type_domain(
                store,
                declarations,
                origin_ty,
                IntrinsicTypeApplication::Record,
                VariadicApplicationDomain::RecordFields,
            ) {
                if arguments.is_empty() {
                    let row = match store.record_row_checked(Vec::new(), RecordRowTail::Closed) {
                        Ok(row) => row,
                        Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                    };
                    return TypeFormResolution::Ready(store.record_type(row));
                }
                if arguments.len() != 1 {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::ApplicationTooManyArguments,
                        "Record application accepts one RecordFields argument or one structural spread",
                        annotation.range,
                    ));
                    return TypeFormResolution::Invalid(TypeFormationInvalid::TooManyTypeArguments);
                }
                let telos_ast::ast::GenericArgumentSyntax::Expansion(expansion) = &arguments[0] else {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "RecordFields applications require an explicit `**` expansion",
                        arguments[0].range(),
                    ));
                    return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                };
                if expansion.mode != ExpansionMode::Labeled {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::KindExpectedType,
                        "RecordFields requires a labeled `**` expansion",
                        expansion.range,
                    ));
                    return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                }
                let argument = &expansion.operand;

                let row_parameter = match &argument.expr {
                    TypeAnnotationExpr::Reference(reference) if reference.members.is_empty() => {
                        match site.resolve_type_level_binding(resolver, reference.leaf_name()) {
                            Some(TypeLevelBinding::RecordRow(parameter)) => Some(parameter),
                            _ => None,
                        }
                    }
                    _ => None,
                };
                if let Some(parameter) = row_parameter {
                    let row = match store.record_row_checked(Vec::new(), RecordRowTail::Parameter(parameter)) {
                        Ok(row) => row,
                        Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                    };
                    return TypeFormResolution::Ready(store.record_type(row));
                }

                let applied_argument = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, argument, diagnostics));
                if let Some(row) = record_fields_row_from_form(store, declarations, applied_argument) {
                    // The Record family has row identity, not a labeled-pack
                    // coercion. An explicit `**` spread retains the exact row
                    // produced by the operand.
                    return TypeFormResolution::Ready(store.record_type(row));
                }
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::KindExpectedType,
                    "Record application requires a RecordFields argument",
                    argument.range,
                ));
                return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
            }

            // A RecordFields binder consumes an explicit labeled expansion,
            // but its argument remains a RecordRowId. Keep this path separate
            // from ordinary LabeledTypePack construction.
            if let Some(contract) = generic_application_contract(store, declarations, origin_ty) {
                let fixed_count = contract
                    .parameter_modes
                    .iter()
                    .take_while(|mode| **mode == GenericParameterMode::Single)
                    .count();
                let has_record_fields_parameter = contract.parameter_kinds.get(fixed_count) == Some(&KindId::RECORD_ROW)
                    && contract.parameter_modes.get(fixed_count) == Some(&GenericParameterMode::LabeledPack);
                if has_record_fields_parameter {
                    if contract.parameter_kinds.len() != fixed_count + 1 || arguments.len() < fixed_count || arguments.len() > fixed_count + 1 {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::ApplicationTooManyArguments,
                            "a RecordFields binder accepts exactly one explicit `**` expansion",
                            annotation.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }

                    let mut static_arguments = Vec::with_capacity(arguments.len());
                    for argument in arguments.iter().take(fixed_count) {
                        let telos_ast::ast::GenericArgumentSyntax::Single(argument) = argument else {
                            let message = match argument {
                                telos_ast::ast::GenericArgumentSyntax::InferenceHole { .. } => {
                                    "`_` requires an inference-producing context; this declaration requires a complete generic argument"
                                }
                                _ => "fixed generic parameters require single type arguments before a pack expansion",
                            };
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                message,
                                argument.range(),
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        };
                        let ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, argument, diagnostics));
                        static_arguments.push(StaticArgument::Term(ty));
                    }

                    let row = if arguments.len() == fixed_count {
                        match store.record_row_checked(Vec::new(), RecordRowTail::Closed) {
                            Ok(row) => row,
                            Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                        }
                    } else {
                        let telos_ast::ast::GenericArgumentSyntax::Expansion(expansion) = &arguments[fixed_count] else {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "RecordFields applications require an explicit `**` expansion",
                                arguments[fixed_count].range(),
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        };
                        if expansion.mode != ExpansionMode::Labeled {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "RecordFields requires a labeled `**` expansion",
                                expansion.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                        }

                        let row_parameter = match &expansion.operand.expr {
                            TypeAnnotationExpr::Reference(reference) if reference.members.is_empty() => {
                                match site.resolve_type_level_binding(resolver, reference.leaf_name()) {
                                    Some(TypeLevelBinding::RecordRow(parameter)) => Some(parameter),
                                    _ => None,
                                }
                            }
                            _ => None,
                        };
                        if let Some(parameter) = row_parameter {
                            match store.record_row_checked(Vec::new(), RecordRowTail::Parameter(parameter)) {
                                Ok(row) => row,
                                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                            }
                        } else {
                            let operand = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, &expansion.operand, diagnostics,));
                            match record_fields_row_from_form(store, declarations, operand) {
                                Some(row) => row,
                                None => {
                                    diagnostics.push(SemanticDiagnostic::error_in(
                                        current_module.clone(),
                                        DiagnosticCode::KindExpectedType,
                                        "RecordFields expansion requires a structural Record or RecordFields parameter",
                                        expansion.operand.range,
                                    ));
                                    return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                                }
                            }
                        }
                    };
                    static_arguments.push(StaticArgument::RecordRow(row));
                    return match store.apply_static_form(origin_ty, &static_arguments) {
                        Ok(applied) => TypeFormResolution::Ready(applied),
                        Err(error) => TypeFormResolution::Invalid(match error {
                            TypeApplicationError::NotAConstructor { .. } => TypeFormationInvalid::NotAConstructor,
                            TypeApplicationError::TooManyArguments { .. } => TypeFormationInvalid::TooManyTypeArguments,
                            TypeApplicationError::ArgumentKindMismatch { .. } => TypeFormationInvalid::TypeArgumentKindMismatch,
                            TypeApplicationError::MalformedLambda => TypeFormationInvalid::MalformedTypeLambda,
                        }),
                    };
                }
            }

            if intrinsic_application_has_type_domain(
                store,
                declarations,
                origin_ty,
                IntrinsicTypeApplication::Pack,
                VariadicApplicationDomain::Complete,
            ) && arguments.iter().all(|argument| {
                matches!(
                    argument,
                    telos_ast::ast::GenericArgumentSyntax::Single(_) | telos_ast::ast::GenericArgumentSyntax::Labeled { .. }
                )
            }) {
                // Concrete structural Pack type: `Pack<A, B, label: C>`.
                let mut elements = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    let (label, annotation) = match argument {
                        telos_ast::ast::GenericArgumentSyntax::Single(annotation) => (None, annotation),
                        telos_ast::ast::GenericArgumentSyntax::Labeled { label, ty, .. } => (Some(label.as_str().into()), ty),
                        _ => unreachable!("structural Pack entries are Single or Labeled"),
                    };
                    let ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, annotation, diagnostics));
                    elements.push(super::store::PackTypeElement { label, ty });
                }
                return match store.pack(elements.into_boxed_slice()) {
                    Ok(pack) => TypeFormResolution::Ready(pack),
                    Err(error) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            format!("invalid structural Pack type: {error}"),
                            annotation.range,
                        ));
                        TypeFormResolution::Invalid(TypeFormationInvalid::Syntax)
                    }
                };
            }

            if intrinsic_application_has_type_domain(
                store,
                declarations,
                origin_ty,
                IntrinsicTypeApplication::Pack,
                VariadicApplicationDomain::Complete,
            ) && arguments
                .iter()
                .any(|argument| matches!(argument, telos_ast::ast::GenericArgumentSyntax::Remainder(_)))
            {
                if arguments.len() != 1 {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "a structural Pack type accepts one anonymous remainder argument",
                        annotation.range,
                    ));
                    return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                }
                let telos_ast::ast::GenericArgumentSyntax::Remainder(remainder) = &arguments[0] else {
                    unreachable!("the Pack remainder branch requires one remainder argument")
                };
                let value = match &remainder.remainder {
                    telos_ast::ast::AnonymousRemainderSyntax::Unconstrained(_) => super::store::AnonymousTupleRemainder::Unconstrained,
                    telos_ast::ast::AnonymousRemainderSyntax::Typed { constraint, range } => {
                        let constraint = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, constraint, diagnostics));
                        if store.kind_of(constraint) != KindId::TYPE {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "Pack remainder type constraint must be a proper type",
                                *range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType {
                                actual: store.kind_of(constraint),
                            });
                        }
                        super::store::AnonymousTupleRemainder::Typed(constraint)
                    }
                };
                let (positional_remainder, labeled_remainder) = match remainder.mode {
                    ExpansionMode::Positional => (value, super::store::AnonymousTupleRemainder::None),
                    ExpansionMode::Labeled => (super::store::AnonymousTupleRemainder::None, value),
                    ExpansionMode::Complete => (value, value),
                };
                return match store.open_pack(Box::new([]), positional_remainder, labeled_remainder) {
                    Ok(pack) => TypeFormResolution::Ready(pack),
                    Err(error) => TypeFormResolution::InternalFailure(error.to_string()),
                };
            }

            // Canonical origins retain application mode independently from
            // their arrow kind. This also covers residual alias lambdas.
            if let Some(contract) = generic_application_contract(store, declarations, origin_ty)
                && contract.has_variadic_binder()
            {
                debug_assert_eq!(contract.parameter_kinds.len(), contract.parameter_modes.len());
                let Some(domains) = contract.variadic_domains() else {
                    return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                };
                enum Contribution {
                    Single(TypeId),
                    Positional(TypeId),
                    Labeled(TypeId),
                    Complete(TypeId),
                }

                macro_rules! ready_or_return {
                    ($result:expr) => {
                        match $result {
                            TypeFormResolution::Ready(ty) => ty,
                            TypeFormResolution::Dynamic => return TypeFormResolution::Dynamic,
                            TypeFormResolution::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
                            TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
                            TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                            TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                            TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
                            TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                            TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
                        }
                    };
                }

                let mut contributions = Vec::with_capacity(arguments.len());
                for argument in arguments {
                    let (mode, operand, range) = match argument {
                        telos_ast::ast::GenericArgumentSyntax::Single(operand) => {
                            contributions.push(Contribution::Single(ready_or_return!(resolve_type_form(
                                store,
                                declarations,
                                resolver,
                                site,
                                operand,
                                diagnostics,
                            ))));
                            continue;
                        }
                        telos_ast::ast::GenericArgumentSyntax::Labeled { ty, .. } => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "labeled generic arguments are only supported in structural Pack types",
                                ty.range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        telos_ast::ast::GenericArgumentSyntax::Expansion(expansion) => (expansion.mode, &expansion.operand, expansion.range),
                        telos_ast::ast::GenericArgumentSyntax::Value(expr) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "value generic arguments cannot be resolved as types in this context",
                                expr.range(),
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        telos_ast::ast::GenericArgumentSyntax::Remainder(remainder) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "typed remainder syntax `*:` / `**:` / `***:` is only supported in structural Pack type annotations",
                                remainder.range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                        telos_ast::ast::GenericArgumentSyntax::InferenceHole { range } => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "`_` requires an inference-producing context; this declaration requires a complete generic argument",
                                *range,
                            ));
                            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                        }
                    };
                    let operand = ready_or_return!(resolve_type_form(store, declarations, resolver, site, operand, diagnostics));
                    let projected = match mode {
                        ExpansionMode::Positional => store.project_positionals(operand).map(Contribution::Positional),
                        ExpansionMode::Labeled => store.project_labeled(operand).map(Contribution::Labeled),
                        ExpansionMode::Complete => store.project_complete(operand).map(Contribution::Complete),
                    };
                    match projected {
                        Ok(contribution) => contributions.push(contribution),
                        Err(error) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                format!("invalid type-pack expansion: {error}"),
                                range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        }
                    }
                }

                let fixed_count = contract
                    .parameter_modes
                    .iter()
                    .take_while(|mode| **mode == GenericParameterMode::Single)
                    .count();
                if contributions.len() < fixed_count {
                    if contributions.is_empty() {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::ApplicationTooManyArguments,
                            "required generic arguments are missing",
                            annotation.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                    if contributions.iter().any(|contribution| !matches!(contribution, Contribution::Single(_))) {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            "a symbolic pack cannot satisfy a preceding fixed generic binder without pack decomposition",
                            annotation.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                } else {
                    let mut canonical_arguments = Vec::with_capacity(contract.parameter_modes.len());
                    for contribution in contributions.iter().take(fixed_count) {
                        let Contribution::Single(ty) = contribution else {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "a pack expansion cannot satisfy a fixed generic binder without decomposition",
                                annotation.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        };
                        canonical_arguments.push(*ty);
                    }

                    let mut positional_segments = Vec::new();
                    let mut labeled_segments = Vec::new();
                    for contribution in contributions.into_iter().skip(fixed_count) {
                        match contribution {
                            Contribution::Single(_) => {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::AnnotationUnsupported,
                                    "generic pack contributions require an explicit `*`, `**`, or `***` expansion",
                                    annotation.range,
                                ));
                                return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                            }
                            Contribution::Positional(pack) => positional_segments.push(pack),
                            Contribution::Labeled(pack) => labeled_segments.push(pack),
                            Contribution::Complete(pack) => {
                                let positionals = match store.project_positionals(pack) {
                                    Ok(positionals) => positionals,
                                    Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                                };
                                let labeled = match store.project_labeled(pack) {
                                    Ok(labeled) => labeled,
                                    Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                                };
                                positional_segments.push(positionals);
                                labeled_segments.push(labeled);
                            }
                        }
                    }
                    let positionals = match store.type_pack_concat(&positional_segments) {
                        Ok(pack) => pack,
                        Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                    };
                    let labeled = match store.labeled_type_pack_concat(&labeled_segments) {
                        Ok(pack) => pack,
                        Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                    };
                    for domain in domains {
                        match domain {
                            VariadicApplicationDomain::Positionals => canonical_arguments.push(positionals),
                            VariadicApplicationDomain::Labeled => canonical_arguments.push(labeled),
                            VariadicApplicationDomain::Complete => match store.complete_type_pack(positionals, labeled) {
                                Ok(pack) => canonical_arguments.push(pack),
                                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                            },
                            VariadicApplicationDomain::RecordFields => {
                                return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                            }
                        }
                    }
                    if intrinsic_application_has_type_domain(
                        store,
                        declarations,
                        origin_ty,
                        IntrinsicTypeApplication::Tuple,
                        VariadicApplicationDomain::Complete,
                    ) && canonical_arguments.len() == 1
                    {
                        let complete = canonical_arguments[0];
                        let positionals = match store.project_positionals(complete) {
                            Ok(pack) => pack,
                            Err(_error) => return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                        };
                        let labeled = match store.project_labeled(complete) {
                            Ok(pack) => pack,
                            Err(_error) => return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                        };
                        return match store.tuple_from_packs(positionals, labeled) {
                            Ok(tuple) => TypeFormResolution::Ready(tuple),
                            Err(error) => TypeFormResolution::InternalFailure(error.to_string()),
                        };
                    }
                    if intrinsic_application_has_type_domain(
                        store,
                        declarations,
                        origin_ty,
                        IntrinsicTypeApplication::Pack,
                        VariadicApplicationDomain::Complete,
                    ) && canonical_arguments.len() == 1
                    {
                        let complete = canonical_arguments[0];
                        let positionals = match store.project_positionals(complete) {
                            Ok(pack) => pack,
                            Err(_error) => return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                        };
                        let labeled = match store.project_labeled(complete) {
                            Ok(pack) => pack,
                            Err(_error) => return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch),
                        };
                        return match store.pack_from_packs(positionals, labeled) {
                            Ok(pack) => TypeFormResolution::Ready(pack),
                            Err(error) => TypeFormResolution::InternalFailure(error.to_string()),
                        };
                    }
                    return match store.apply_type_form(origin_ty, &canonical_arguments) {
                        Ok(applied) => TypeFormResolution::Ready(applied),
                        Err(error) => TypeFormResolution::Invalid(match error {
                            TypeApplicationError::NotAConstructor { .. } => TypeFormationInvalid::NotAConstructor,
                            TypeApplicationError::TooManyArguments { .. } => TypeFormationInvalid::TooManyTypeArguments,
                            TypeApplicationError::ArgumentKindMismatch { .. } => TypeFormationInvalid::TypeArgumentKindMismatch,
                            TypeApplicationError::MalformedLambda => TypeFormationInvalid::MalformedTypeLambda,
                        }),
                    };
                }
            }

            let parameter_kinds = match store.get_kind(store.kind_of(origin_ty)) {
                KindData::Arrow { parameters, .. } => parameters.clone(),
                _ => Box::new([]),
            };
            let mut arg_tys = Vec::with_capacity(arguments.len());
            for (index, arg) in arguments.iter().enumerate() {
                let arg_res = match arg {
                    telos_ast::ast::GenericArgumentSyntax::Single(arg) => {
                        if let Some(param) = parameter_kinds.get(index)
                            && matches!(store.split_classifier(param.element), crate::static_domain::StaticValueDomain::ValueType(_))
                        {
                            resolve_value_classified_type_argument(store, declarations, resolver, site, arg, diagnostics)
                        } else {
                            resolve_type_form(store, declarations, resolver, site, arg, diagnostics).map_ready(StaticArgument::Term)
                        }
                    }
                    telos_ast::ast::GenericArgumentSyntax::Value(expression) => {
                        let Some(param) = parameter_kinds.get(index).copied() else {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::ApplicationTooManyArguments,
                                "generic argument has no corresponding parameter",
                                arg.range(),
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::TooManyTypeArguments);
                        };
                        let expected_kind = match store.get(param.element) {
                            TypeData::TypeForm(k) => *k,
                            _ => KindId::TYPE,
                        };
                        resolve_static_generic_value_argument(store, Some(param), expected_kind, expression, arg.range(), diagnostics, current_module)
                    }
                    _ => {
                        let message = match arg {
                            telos_ast::ast::GenericArgumentSyntax::InferenceHole { .. } => {
                                "`_` requires an inference-producing context; this declaration requires a complete generic argument"
                            }
                            _ => "type-pack expansion is not available in generic applications yet",
                        };
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            message,
                            arg.range(),
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                };
                match arg_res {
                    TypeFormationOutcome::Ready(arg) => arg_tys.push(arg),
                    TypeFormationOutcome::Dynamic => arg_tys.push(StaticArgument::DynamicType),
                    TypeFormationOutcome::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
                    TypeFormationOutcome::Missing(reason) => return TypeFormResolution::Missing(reason),
                    TypeFormationOutcome::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                    TypeFormationOutcome::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                    TypeFormationOutcome::Cancelled => return TypeFormResolution::Cancelled,
                    TypeFormationOutcome::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                    TypeFormationOutcome::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
                }
            }

            match store.apply_static_form(origin_ty, &arg_tys) {
                Ok(applied) => TypeFormResolution::Ready(applied),
                Err(err) => {
                    let code = match &err {
                        TypeApplicationError::NotAConstructor { .. } => DiagnosticCode::ApplicationNotConstructor,
                        TypeApplicationError::TooManyArguments { .. } => DiagnosticCode::ApplicationTooManyArguments,
                        TypeApplicationError::ArgumentKindMismatch { .. } => DiagnosticCode::ApplicationArgumentKindMismatch,
                        TypeApplicationError::MalformedLambda => DiagnosticCode::ApplicationNotConstructor,
                    };
                    diagnostics.push(SemanticDiagnostic::error_in(current_module.clone(), code, format!("{err}"), annotation.range));
                    TypeFormResolution::Invalid(match err {
                        TypeApplicationError::NotAConstructor { .. } => TypeFormationInvalid::NotAConstructor,
                        TypeApplicationError::TooManyArguments { .. } => TypeFormationInvalid::TooManyTypeArguments,
                        TypeApplicationError::ArgumentKindMismatch { .. } => TypeFormationInvalid::TypeArgumentKindMismatch,
                        TypeApplicationError::MalformedLambda => TypeFormationInvalid::MalformedTypeLambda,
                    })
                }
            }
        }
        TypeAnnotationExpr::Tuple { elements, range: _ } => {
            let has_expansion = elements.iter().any(|e| matches!(e, telos_ast::ast::TypeTupleItem::Expansion(_)));
            if !has_expansion {
                let mut tuple_elements = Vec::with_capacity(elements.len());
                let mut positional_remainder = super::store::AnonymousTupleRemainder::None;
                let mut labeled_remainder = super::store::AnonymousTupleRemainder::None;
                let mut labeled_phase = false;
                let mut seen_labels = std::collections::HashSet::new();

                for item in elements {
                    match item {
                        telos_ast::ast::TypeTupleItem::Element(elem) => {
                            let ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, &elem.ty, diagnostics));
                            if !is_proper_annotation_form(store, ty) {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::KindExpectedType,
                                    "tuple element must be a proper type",
                                    elem.range,
                                ));
                                return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                            }
                            if let Some(label) = &elem.label {
                                labeled_phase = true;
                                if !seen_labels.insert(label.clone()) {
                                    diagnostics.push(SemanticDiagnostic::error_in(
                                        current_module.clone(),
                                        DiagnosticCode::RecordDuplicateField,
                                        format!("duplicate label `{}` in tuple type annotation", label),
                                        elem.range,
                                    ));
                                    return TypeFormResolution::Invalid(TypeFormationInvalid::DuplicateRecordField(FieldKey::symbol(label.clone())));
                                }
                                tuple_elements.push(super::store::TupleTypeElement {
                                    label: Some(label.clone().into()),
                                    ty,
                                });
                            } else {
                                if labeled_phase {
                                    diagnostics.push(SemanticDiagnostic::error_in(
                                        current_module.clone(),
                                        DiagnosticCode::AnnotationUnsupported,
                                        "positional Tuple entries cannot follow labeled entries",
                                        elem.range,
                                    ));
                                    return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                                }
                                tuple_elements.push(super::store::TupleTypeElement { label: None, ty });
                            }
                        }
                        telos_ast::ast::TypeTupleItem::Remainder(rem) => {
                            let rem_val = match &rem.remainder {
                                telos_ast::ast::AnonymousRemainderSyntax::Unconstrained(_) => super::store::AnonymousTupleRemainder::Unconstrained,
                                telos_ast::ast::AnonymousRemainderSyntax::Typed { constraint, range } => {
                                    let ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, constraint, diagnostics));
                                    if !is_proper_annotation_form(store, ty) {
                                        diagnostics.push(SemanticDiagnostic::error_in(
                                            current_module.clone(),
                                            DiagnosticCode::KindExpectedType,
                                            "tuple remainder type constraint must be a proper type",
                                            *range,
                                        ));
                                        return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                                    }
                                    super::store::AnonymousTupleRemainder::Typed(ty)
                                }
                            };
                            match rem.mode {
                                telos_ast::ast::RemainderLaneMode::Positional => {
                                    if positional_remainder != super::store::AnonymousTupleRemainder::None {
                                        diagnostics.push(SemanticDiagnostic::error_in(
                                            current_module.clone(),
                                            DiagnosticCode::AnnotationUnsupported,
                                            "duplicate positional remainder in tuple",
                                            rem.range,
                                        ));
                                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                                    }
                                    positional_remainder = rem_val;
                                }
                                telos_ast::ast::RemainderLaneMode::Labeled => {
                                    if labeled_remainder != super::store::AnonymousTupleRemainder::None {
                                        diagnostics.push(SemanticDiagnostic::error_in(
                                            current_module.clone(),
                                            DiagnosticCode::AnnotationUnsupported,
                                            "duplicate labeled remainder in tuple",
                                            rem.range,
                                        ));
                                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                                    }
                                    labeled_remainder = rem_val;
                                }
                                telos_ast::ast::RemainderLaneMode::Complete => {
                                    if positional_remainder != super::store::AnonymousTupleRemainder::None
                                        || labeled_remainder != super::store::AnonymousTupleRemainder::None
                                    {
                                        diagnostics.push(SemanticDiagnostic::error_in(
                                            current_module.clone(),
                                            DiagnosticCode::AnnotationUnsupported,
                                            "duplicate remainder in tuple",
                                            rem.range,
                                        ));
                                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                                    }
                                    positional_remainder = rem_val;
                                    labeled_remainder = rem_val;
                                }
                            }
                        }
                        telos_ast::ast::TypeTupleItem::Expansion(_) => unreachable!(),
                    }
                }
                return match store.try_open_tuple(tuple_elements.into_boxed_slice(), positional_remainder, labeled_remainder) {
                    Ok(ty) => TypeFormResolution::Ready(ty),
                    Err(error) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            error.to_string(),
                            annotation.range,
                        ));
                        TypeFormResolution::Invalid(TypeFormationInvalid::Syntax)
                    }
                };
            }

            let mut positional_segments = Vec::new();
            let mut labeled_segments = Vec::new();
            let mut labeled_phase = false;
            for elem in elements {
                match elem {
                    telos_ast::ast::TypeTupleItem::Element(elem) => {
                        let ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, &elem.ty, diagnostics));
                        if !is_proper_annotation_form(store, ty) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "tuple element must be a proper type",
                                elem.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                        }
                        if let Some(label) = &elem.label {
                            labeled_phase = true;
                            match store.labeled_type_pack(
                                vec![super::store::LabeledTypePackElement {
                                    label: label.clone().into(),
                                    element: ty,
                                }]
                                .into_boxed_slice(),
                            ) {
                                Ok(pack) => labeled_segments.push(pack),
                                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                            }
                        } else {
                            if labeled_phase {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::AnnotationUnsupported,
                                    "positional Tuple entries cannot follow labeled entries",
                                    elem.range,
                                ));
                                return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                            }
                            match store.type_pack(vec![ty].into_boxed_slice()) {
                                Ok(pack) => positional_segments.push(pack),
                                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                            }
                        }
                    }
                    telos_ast::ast::TypeTupleItem::Expansion(expansion) => {
                        if labeled_phase && expansion.mode != ExpansionMode::Labeled {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "positional type-pack expansion cannot follow labeled Tuple entries",
                                expansion.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        }
                        let operand = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, &expansion.operand, diagnostics,));
                        let result = match expansion.mode {
                            ExpansionMode::Positional => store.project_positionals(operand).map(|pack| {
                                positional_segments.push(pack);
                            }),
                            ExpansionMode::Labeled => store.project_labeled(operand).map(|pack| {
                                labeled_phase = true;
                                labeled_segments.push(pack);
                            }),
                            ExpansionMode::Complete => store.project_complete(operand).and_then(|pack| {
                                positional_segments.push(store.project_positionals(pack)?);
                                labeled_segments.push(store.project_labeled(pack)?);
                                Ok(())
                            }),
                        };
                        if let Err(error) = result {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                format!("invalid Tuple type-pack expansion: {error}"),
                                expansion.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        }
                    }
                    telos_ast::ast::TypeTupleItem::Remainder(rem) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            "Tuple remainders cannot be combined with type-pack expansion",
                            rem.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                }
            }
            let positionals = match store.type_pack_concat(&positional_segments) {
                Ok(pack) => pack,
                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
            };
            let labeled = match store.labeled_type_pack_concat(&labeled_segments) {
                Ok(pack) => pack,
                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
            };
            match store.tuple_from_packs(positionals, labeled) {
                Ok(tuple) => TypeFormResolution::Ready(tuple),
                Err(error) => TypeFormResolution::InternalFailure(error.to_string()),
            }
        }
        TypeAnnotationExpr::Record { fields, tail, range: _ } => {
            let default_key_type = store.field_key_type(declarations);
            let record_tail = match tail {
                None => RecordRowTail::Closed,
                Some(telos_ast::ast::RecordRowTailSyntax::Captured(tail)) => match site.resolve_type_level_binding(resolver, &tail.name) {
                    Some(TypeLevelBinding::RecordRow(parameter)) => RecordRowTail::Parameter(parameter),
                    Some(TypeLevelBinding::SelectorRow(_)) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordRowTailKindMismatch,
                            format!("record row tail `{}` must have kind RecordFields, found SelectorRow", tail.name),
                            annotation.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::RecordRowTailKindMismatch { actual: KindId::SELECTOR_ROW });
                    }
                    Some(TypeLevelBinding::StaticValue { value_type, .. }) => {
                        let actual = store.kind_of(value_type);
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordRowTailKindMismatch,
                            format!("record row tail `{}` must have kind RecordFields", tail.name),
                            annotation.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::RecordRowTailKindMismatch { actual });
                    }
                    Some(TypeLevelBinding::TypeForm(form)) => {
                        let actual = store.kind_of(form);
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordRowTailKindMismatch,
                            format!("record row tail `{}` must have kind RecordFields", tail.name),
                            annotation.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::RecordRowTailKindMismatch { actual });
                    }
                    None => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordRowTailUnresolved,
                            format!("unresolved record row tail `{}`", tail.name),
                            annotation.range,
                        ));
                        return TypeFormResolution::Unresolved(TypeFormationUnresolved::Name(tail.name.clone().into()));
                    }
                },
                Some(telos_ast::ast::RecordRowTailSyntax::Anonymous(rem)) => match rem {
                    telos_ast::ast::AnonymousRecordRemainderSyntax::Unconstrained(_) => {
                        RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type: default_key_type })
                    }
                    telos_ast::ast::AnonymousRecordRemainderSyntax::TypedValue { value_type, range } => {
                        let ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, value_type, diagnostics));
                        if !is_proper_annotation_form(store, ty) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "record remainder type constraint must be a proper type",
                                *range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                        }
                        RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed {
                            key_type: default_key_type,
                            value_type: ty,
                        })
                    }
                    telos_ast::ast::AnonymousRecordRemainderSyntax::TypedKey { key_type, range } => {
                        let ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, key_type, diagnostics));
                        if !is_proper_annotation_form(store, ty) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "record remainder key constraint must be a proper type",
                                *range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                        }
                        RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Unconstrained { key_type: ty })
                    }
                    telos_ast::ast::AnonymousRecordRemainderSyntax::Typed { key_type, value_type, range } => {
                        let key_ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, key_type, diagnostics));
                        if !is_proper_annotation_form(store, key_ty) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "record remainder key constraint must be a proper type",
                                *range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(key_ty) });
                        }
                        let ty = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, value_type, diagnostics));
                        if !is_proper_annotation_form(store, ty) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "record remainder type constraint must be a proper type",
                                *range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                        }
                        RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed {
                            key_type: key_ty,
                            value_type: ty,
                        })
                    }
                },
            };
            let mut record_fields = Vec::with_capacity(fields.len());
            let mut seen_names = std::collections::HashSet::new();
            for field in fields {
                let key = match record_key_syntax(&field.key, resolver) {
                    Ok(key) => key,
                    Err(RecordKeyProjectionFailure::NotStatic) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordKeyNotStatic,
                            "computed Record type key must be a supported static literal",
                            field.key.range(),
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::RecordKeyNotStatic);
                    }
                    Err(RecordKeyProjectionFailure::InvalidFieldKey) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordInvalidFieldKey,
                            "computed Record type key must be Symbol, String, Int, or Bool",
                            field.key.range(),
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::InvalidRecordFieldKey);
                    }
                    Err(RecordKeyProjectionFailure::DeferredToP7(use_id)) => {
                        return TypeFormResolution::Unresolved(TypeFormationUnresolved::ComputedStaticKey(use_id));
                    }
                    Err(RecordKeyProjectionFailure::InvalidProjection(_)) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::RecordInvalidFieldKey,
                            "computed Record type key projection is invalid",
                            field.key.range(),
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::InvalidRecordFieldKey);
                    }
                };
                if !seen_names.insert(key.clone()) {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::RecordDuplicateField,
                        format!("duplicate field `{key}` in record type annotation"),
                        field.range,
                    ));
                    return TypeFormResolution::Invalid(TypeFormationInvalid::DuplicateRecordField(key));
                }
                let f_res = resolve_type_form(store, declarations, resolver, site, &field.ty, diagnostics);
                let ty = match f_res {
                    TypeFormResolution::Ready(ty) => {
                        if !is_proper_annotation_form(store, ty) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "record field must be a proper type",
                                field.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                        }
                        ty
                    }
                    TypeFormResolution::Dynamic => return TypeFormResolution::Dynamic,
                    TypeFormResolution::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
                    TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
                    TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                    TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                    TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
                    TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                    TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
                };
                record_fields.push(crate::types::row::RecordRowField {
                    key,
                    ty,
                    presence: if field.optional {
                        crate::types::row::StructuralMemberPresence::Optional
                    } else {
                        crate::types::row::StructuralMemberPresence::Required
                    },
                });
            }
            match store.record_row_type_checked(record_fields, record_tail) {
                Ok(record_ty) => TypeFormResolution::Ready(record_ty),
                Err(crate::types::row::RecordRowFormationError::DuplicateField(field)) => {
                    TypeFormResolution::Invalid(TypeFormationInvalid::DuplicateRecordField(field))
                }
                Err(crate::types::row::RecordRowFormationError::TailParameterWrongKind { actual, .. }) => {
                    TypeFormResolution::Invalid(TypeFormationInvalid::RecordRowTailKindMismatch { actual })
                }
                Err(crate::types::row::RecordRowFormationError::TailParameterMissing(parameter)) => {
                    TypeFormResolution::InternalFailure(format!("missing record row tail parameter {parameter:?}"))
                }
                Err(crate::types::row::RecordRowFormationError::FieldNotProperType { .. }) => {
                    TypeFormResolution::InternalFailure("record field escaped proper-type validation".into())
                }
                Err(crate::types::row::RecordRowFormationError::TailKeyDomainInvalid(key_type)) => {
                    TypeFormResolution::InternalFailure(format!("record tail key domain escaped proper-type validation: {key_type:?}"))
                }
                Err(crate::types::row::RecordRowFormationError::TailValueNotProperType(value_type)) => {
                    TypeFormResolution::InternalFailure(format!("record tail value escaped proper-type validation: {value_type:?}"))
                }
            }
        }
        TypeAnnotationExpr::Callable { parameters, result, range: _ } => {
            let mut positional_segments = Vec::new();
            let mut labeled_segments = Vec::new();
            let mut fixed_parameters = Vec::with_capacity(parameters.len());
            let mut has_expansion = false;
            let mut labeled_phase = false;
            for param in parameters {
                match param {
                    telos_ast::ast::TypeCallableItem::Parameter(param) => {
                        let param_res = resolve_type_form(store, declarations, resolver, site, &param.ty, diagnostics);
                        let ty = match param_res {
                            TypeFormResolution::Ready(ty) => {
                                if !is_proper_annotation_form(store, ty) {
                                    diagnostics.push(SemanticDiagnostic::error_in(
                                        current_module.clone(),
                                        DiagnosticCode::KindExpectedType,
                                        "callable parameter must be a proper type",
                                        param.range,
                                    ));
                                    return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                                }
                                ty
                            }
                            TypeFormResolution::Dynamic => return TypeFormResolution::Dynamic,
                            TypeFormResolution::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
                            TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
                            TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                            TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                            TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
                            TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                            TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
                        };
                        fixed_parameters.push(CallableParameterType {
                            label: param.label.clone().map(Into::into),
                            ty,
                            rest: if param.rest {
                                telos_ast::ast::RestMode::Positional
                            } else {
                                telos_ast::ast::RestMode::None
                            },
                            rest_value: param.rest.then_some(telos_type_meta::declaration::RestValueKindRef::Element),
                        });
                        if let Some(label) = &param.label {
                            labeled_phase = true;
                            match store.labeled_type_pack(
                                vec![crate::types::store::LabeledTypePackElement {
                                    label: label.clone().into(),
                                    element: ty,
                                }]
                                .into_boxed_slice(),
                            ) {
                                Ok(pack) => labeled_segments.push(pack),
                                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                            }
                        } else {
                            if labeled_phase {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::AnnotationUnsupported,
                                    "positional callable parameter cannot follow labeled parameter",
                                    param.range,
                                ));
                                return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                            }
                            match store.type_pack(vec![ty].into_boxed_slice()) {
                                Ok(pack) => positional_segments.push(pack),
                                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
                            }
                        }
                    }
                    telos_ast::ast::TypeCallableItem::Expansion(expansion) => {
                        has_expansion = true;
                        if labeled_phase && expansion.mode != ExpansionMode::Labeled {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "positional type-pack expansion cannot follow labeled callable parameters",
                                expansion.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        }
                        let operand = type_form_ready_or_return!(resolve_type_form(store, declarations, resolver, site, &expansion.operand, diagnostics,));
                        let result = match expansion.mode {
                            ExpansionMode::Positional => store.project_positionals(operand).map(|pack| {
                                positional_segments.push(pack);
                            }),
                            ExpansionMode::Labeled => store.project_labeled(operand).map(|pack| {
                                labeled_phase = true;
                                labeled_segments.push(pack);
                            }),
                            ExpansionMode::Complete => store.project_complete(operand).and_then(|pack| {
                                positional_segments.push(store.project_positionals(pack)?);
                                labeled_segments.push(store.project_labeled(pack)?);
                                Ok(())
                            }),
                        };
                        if let Err(error) = result {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                format!("invalid callable type-pack expansion: {error}"),
                                expansion.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        }
                    }
                    telos_ast::ast::TypeCallableItem::Remainder(rem) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            "callable parameters do not support remainder syntax",
                            rem.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                }
            }

            let result_res = resolve_type_form(store, declarations, resolver, site, result, diagnostics);
            let return_type = match result_res {
                TypeFormResolution::Ready(ty) => {
                    if !is_proper_annotation_form(store, ty) {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::KindExpectedType,
                            "callable return type must be a proper type",
                            result.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                    }
                    ty
                }
                TypeFormResolution::Dynamic => return TypeFormResolution::Dynamic,
                TypeFormResolution::Unresolved(reason) => return TypeFormResolution::Unresolved(reason),
                TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
                TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
                TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
            };

            if !has_expansion {
                let callable_ty = store.callable(CallableType {
                    parameters: fixed_parameters.into_boxed_slice(),
                    return_type,
                });
                return TypeFormResolution::Ready(callable_ty);
            }

            let positionals = match store.type_pack_concat(&positional_segments) {
                Ok(pack) => pack,
                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
            };
            let labeled = match store.labeled_type_pack_concat(&labeled_segments) {
                Ok(pack) => pack,
                Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
            };
            match store.callable_from_packs(positionals, labeled, return_type) {
                Ok(callable) => TypeFormResolution::Ready(callable),
                Err(error) => TypeFormResolution::InternalFailure(error.to_string()),
            }
        }
        TypeAnnotationExpr::Union { members, .. } => {
            let mut resolved_tys = Vec::new();
            for m in members {
                let k = resolve_type_form(store, declarations, resolver, site, m, diagnostics);
                match k {
                    TypeFormResolution::Ready(ty) => {
                        if !is_proper_annotation_form(store, ty) {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "union member must be a proper type",
                                m.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType { actual: store.kind_of(ty) });
                        }
                        resolved_tys.push(ty);
                    }
                    TypeFormResolution::Dynamic => {
                        return TypeFormResolution::Dynamic;
                    }
                    TypeFormResolution::Unresolved(reason) => {
                        return TypeFormResolution::Unresolved(reason);
                    }
                    TypeFormResolution::Missing(reason) => return TypeFormResolution::Missing(reason),
                    TypeFormResolution::Invalid(reason) => return TypeFormResolution::Invalid(reason),
                    TypeFormResolution::Blocked(reason) => return TypeFormResolution::Blocked(reason),
                    TypeFormResolution::Cancelled => return TypeFormResolution::Cancelled,
                    TypeFormResolution::BudgetExceeded(report) => return TypeFormResolution::BudgetExceeded(report),
                    TypeFormResolution::InternalFailure(failure) => return TypeFormResolution::InternalFailure(failure),
                }
            }
            let union_ty = store.union(&resolved_tys);
            TypeFormResolution::Ready(union_ty)
        }
        TypeAnnotationExpr::TypeLambda { parameters, body, range: _ } => {
            let mut binders = ScopedBinderStack::default();
            lower_scoped_type_lambda(
                store,
                declarations,
                resolver,
                site,
                &mut binders,
                parameters,
                body,
                annotation.range,
                diagnostics,
            )
            .map_ready(|lambda_id| store.type_lambda(lambda_id))
        }
        TypeAnnotationExpr::ExactEnumCase {
            enum_target,
            variant_name,
            variant_name_range,
            generic_arguments,
            payload_shape,
            range,
        } => {
            if let Some(result) = resolve_static_case_form(
                store,
                declarations,
                resolver,
                site,
                enum_target,
                variant_name,
                generic_arguments,
                payload_shape.as_ref(),
                *range,
                diagnostics,
            ) {
                return result;
            }
            if generic_arguments.is_empty() && payload_shape.is_none() {
                if let Some(result) = resolve_associated_static_domain_form(store, declarations, resolver, site, enum_target, variant_name) {
                    return result;
                }
            }
            if let Some(result) = resolve_exact_enum_case_type_form(
                store,
                declarations,
                resolver,
                site,
                enum_target,
                variant_name,
                generic_arguments,
                payload_shape.as_ref(),
                *range,
                diagnostics,
            ) {
                return result;
            }
            if generic_arguments.is_empty() && payload_shape.is_none() {
                return resolve_associated_type_projection(
                    store,
                    declarations,
                    resolver,
                    site,
                    enum_target,
                    variant_name,
                    *variant_name_range,
                    *range,
                    diagnostics,
                );
            }
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                "exact enum case syntax is only valid as an inherent impl target",
                *range,
            ));
            TypeFormResolution::Invalid(TypeFormationInvalid::Syntax)
        }
        TypeAnnotationExpr::TypeMemberProjection {
            subject,
            selector,
            arguments,
            range,
        } => resolve_type_member_projection(store, declarations, resolver, site, subject, selector, arguments, *range, diagnostics),
        TypeAnnotationExpr::Protocol {
            super_protocols,
            members,
            tail,
            range,
        } => resolve_protocol_type_form(store, declarations, resolver, site, super_protocols, members, tail, *range, diagnostics),
        TypeAnnotationExpr::Invalid { message, range } => {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                message.clone(),
                *range,
            ));
            TypeFormResolution::Invalid(TypeFormationInvalid::Syntax)
        }
    }
}

/// Prove a mode-specific Pack upper bound from retained generic evidence.
fn protocol_rest_pack_bound(store: &mut TypeStore, site: &TypeFormationSite, operand: TypeId, mode: RestMode) -> bool {
    use crate::types::store::AnonymousTupleRemainder::{None as Closed, Unconstrained};
    let (pos, lab) = match mode {
        RestMode::Positional => (Unconstrained, Closed),
        RestMode::Labeled => (Closed, Unconstrained),
        RestMode::Complete => (Unconstrained, Unconstrained),
        RestMode::None => return false,
    };
    let Ok(top) = store.open_pack(Box::new([]), pos, lab) else { return false };
    let hierarchy = crate::types::relation::MapTypeHierarchy::default();
    let mut queue = vec![operand];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(ty) = queue.pop() {
        if !seen.insert(ty) {
            continue;
        }
        if matches!(store.get(ty), TypeData::Pack(_) | TypeData::PackFromPacks { .. }) && crate::types::relation::is_subtype(store, &hierarchy, ty, top) {
            return true;
        }
        if let Some(evidence) = site.generic_evidence.as_ref() {
            for constraint in evidence.constraints() {
                if let GenericConstraint::Subtype {
                    lower: TypeTerm::Canonical(lower),
                    upper: TypeTerm::Canonical(upper),
                } = constraint
                {
                    if *lower == ty || evidence.are_types_equivalent(store, *lower, ty).is_proven() {
                        queue.push(*upper);
                    }
                }
            }
        }
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn resolve_protocol_type_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    super_protocols: &[TypeAnnotation],
    members: &[ProtocolMember],
    tail: &telos_ast::ast::ProtocolTail,
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormResolution {
    let current_module = &site.module;
    // PROT-NO-FINAL: finality belongs to nominal members, never to protocol rows.
    if let Some(member) = members.iter().find(|member| member.is_final) {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::AnnotationUnsupported,
            "protocol entries cannot be marked `final`",
            member.final_range.unwrap_or(member.range),
        ));
        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
    }
    let resolve_protocol_param =
        |param: &ParameterDef, store: &mut TypeStore, diagnostics: &mut Vec<SemanticDiagnostic>| -> Result<CallableParameterType, TypeFormResolution> {
            let label = param.label.clone().filter(|label| label != "_").map(Into::into);
            let ty = if param.rest_mode == RestMode::None {
                match &param.annotation {
                    Some(ParameterAnnotationSyntax::Type(ann)) => {
                        let resolved = match resolve_type_form(store, declarations, resolver, site, ann, diagnostics) {
                            TypeFormResolution::Ready(ty) => ty,
                            other => return Err(other),
                        };
                        if store.kind_of(resolved) != KindId::TYPE {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "protocol parameter type must have kind Type",
                                ann.range,
                            ));
                            return Err(TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType {
                                actual: store.kind_of(resolved),
                            }));
                        }
                        resolved
                    }
                    Some(ParameterAnnotationSyntax::RestLane(lane)) => {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            "rest lane annotation is only permitted on rest parameters",
                            lane.range,
                        ));
                        return Err(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
                    }
                    None => store.any(),
                }
            } else {
                match &param.annotation {
                    None => store.any(),
                    Some(ParameterAnnotationSyntax::Type(ann)) => {
                        let resolved = match resolve_type_form(store, declarations, resolver, site, ann, diagnostics) {
                            TypeFormResolution::Ready(ty) => ty,
                            other => return Err(other),
                        };
                        if store.kind_of(resolved) != KindId::TYPE {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::KindExpectedType,
                                "protocol rest element type must have kind Type",
                                ann.range,
                            ));
                            return Err(TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType {
                                actual: store.kind_of(resolved),
                            }));
                        }
                        resolved
                    }
                    Some(ParameterAnnotationSyntax::RestLane(lane)) => {
                        let mode = match lane.mode {
                            ExpansionMode::Positional => RestMode::Positional,
                            ExpansionMode::Labeled => RestMode::Labeled,
                            ExpansionMode::Complete => RestMode::Complete,
                        };
                        if mode != param.rest_mode {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                "protocol rest parameter mode and lane annotation mode do not match",
                                lane.range,
                            ));
                            return Err(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
                        }
                        let operand = match resolve_type_form(store, declarations, resolver, site, &lane.operand, diagnostics) {
                            TypeFormResolution::Ready(ty) => ty,
                            other => return Err(other),
                        };
                        if let Some(proper) = store.project_proper_rest_pack(operand, mode) {
                            match proper {
                                Ok(pack) => pack,
                                Err(error) => return Err(TypeFormResolution::InternalFailure(error.to_string())),
                            }
                        } else if store.is_abstract_whole_pack_operand(operand) {
                            if !protocol_rest_pack_bound(store, site, operand, mode) {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::AnnotationUnsupported,
                                    "abstract protocol whole-pack rest lane requires a retained Pack bound for its capture mode",
                                    lane.range,
                                ));
                                return Err(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
                            }
                            operand
                        } else {
                            let projected = match mode {
                                RestMode::Positional => store.project_positionals(operand).and_then(|pos| {
                                    let lab = store.labeled_type_pack(Box::new([]))?;
                                    store.pack_from_packs(pos, lab)
                                }),
                                RestMode::Labeled => store.project_labeled(operand).and_then(|lab| {
                                    let pos = store.type_pack(Box::new([]))?;
                                    store.pack_from_packs(pos, lab)
                                }),
                                RestMode::Complete => store.project_complete(operand).and_then(|complete| {
                                    let pos = store.project_positionals(complete)?;
                                    let lab = store.project_labeled(complete)?;
                                    store.pack_from_packs(pos, lab)
                                }),
                                RestMode::None => unreachable!(),
                            };
                            match projected {
                                Ok(pack) => pack,
                                Err(error) => {
                                    diagnostics.push(SemanticDiagnostic::error_in(
                                        current_module.clone(),
                                        DiagnosticCode::AnnotationUnsupported,
                                        format!("invalid protocol rest lane: {error}"),
                                        lane.range,
                                    ));
                                    return Err(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
                                }
                            }
                        }
                    }
                }
            };
            Ok(CallableParameterType {
                label,
                ty,
                rest: param.rest_mode,
                rest_value: if param.rest_mode == RestMode::None {
                    None
                } else {
                    Some(match &param.annotation {
                        None => telos_type_meta::declaration::RestValueKindRef::Unconstrained,
                        Some(ParameterAnnotationSyntax::RestLane(_)) => telos_type_meta::declaration::RestValueKindRef::Lane,
                        _ => telos_type_meta::declaration::RestValueKindRef::Element,
                    })
                },
            })
        };

    let resolve_return = |ann: Option<&TypeAnnotation>,
                          default_unit: bool,
                          store: &mut TypeStore,
                          diagnostics: &mut Vec<SemanticDiagnostic>|
     -> Result<TypeId, TypeFormResolution> {
        let Some(ann) = ann else {
            return Ok(if default_unit { store.unit() } else { store.any() });
        };
        let resolved = match resolve_type_form(store, declarations, resolver, site, ann, diagnostics) {
            TypeFormResolution::Ready(ty) => ty,
            other => return Err(other),
        };
        if store.kind_of(resolved) != KindId::TYPE {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::KindExpectedType,
                "protocol member return type must have kind Type",
                ann.range,
            ));
            return Err(TypeFormResolution::Invalid(TypeFormationInvalid::ExpectedProperType {
                actual: store.kind_of(resolved),
            }));
        }
        Ok(resolved)
    };

    let slots_for = |params: &[ParameterDef]| -> Vec<SelectorSlot> {
        params
            .iter()
            .filter(|parameter| parameter.rest_mode == RestMode::None)
            .map(|parameter| {
                parameter
                    .label
                    .as_ref()
                    .filter(|label| label.as_str() != "_")
                    .map_or(SelectorSlot::Positional, |label| SelectorSlot::Label(label.clone()))
            })
            .collect()
    };

    let mut entries: Vec<SurfaceRowEntry> = Vec::new();
    let mut inherited_entries: Vec<SurfaceRowEntry> = Vec::new();
    let mut rest_entries: Vec<SurfaceRestEntry> = Vec::new();
    let mut inherited_rest_entries: Vec<SurfaceRestEntry> = Vec::new();
    // Super-protocols contribute their rows; members declared here override
    // inherited entries with the same selector, and later supers override earlier ones.
    for super_protocol in super_protocols {
        let super_ty = match resolve_type_form(store, declarations, resolver, site, super_protocol, diagnostics) {
            TypeFormResolution::Ready(ty) => ty,
            other => return other,
        };
        let row_id = match store.get(super_ty) {
            TypeData::Surface(row_id) | TypeData::RecursiveSurface(row_id) => *row_id,
            _ => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "a protocol can only extend protocol forms",
                    super_protocol.range,
                ));
                return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
            }
        };
        let super_row = store.surface_row(row_id).clone();
        for entry in super_row.entries.iter() {
            inherited_entries.retain(|existing| existing.selector != entry.selector);
            inherited_entries.push(entry.clone());
        }
        for entry in super_row.rest_entries.iter() {
            inherited_rest_entries.retain(|existing| existing.domain != entry.domain);
            inherited_rest_entries.push(entry.clone());
        }
    }
    for member in members {
        let unsupported_rest = match &member.kind {
            ProtocolMemberKind::Setter { param, .. } => param.rest_mode != RestMode::None,
            ProtocolMemberKind::IndexGet { params, .. } => params.iter().any(|p| p.rest_mode != RestMode::None),
            ProtocolMemberKind::IndexSet { params, value, .. } => value.rest_mode != RestMode::None || params.iter().any(|p| p.rest_mode != RestMode::None),
            _ => false,
        };
        if unsupported_rest {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "only protocol methods admit rest parameters",
                member.range,
            ));
            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
        }
        let push_entry = |entries: &mut Vec<SurfaceRowEntry>,
                          diagnostics: &mut Vec<SemanticDiagnostic>,
                          selector: Result<Selector, telos_common::selector::SelectorError>,
                          signature: TypeId|
         -> Result<(), TypeFormResolution> {
            let selector = match selector {
                Ok(sel) => sel,
                Err(error) => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        format!("invalid protocol selector: {error}"),
                        member.range,
                    ));
                    return Err(TypeFormResolution::Invalid(TypeFormationInvalid::Syntax));
                }
            };
            entries.push(SurfaceRowEntry {
                selector,
                optional: member.optional,
                arms: Box::new([SurfaceRouteArm {
                    signature,
                    is_final: member.is_final,
                    routable: true,
                }]),
            });
            Ok(())
        };

        match &member.kind {
            ProtocolMemberKind::Getter { name, return_annotation, .. } => {
                let return_type = match resolve_return(return_annotation.as_ref(), false, store, diagnostics) {
                    Ok(ty) => ty,
                    Err(early) => return early,
                };
                let sig = store.callable(CallableType {
                    parameters: Box::new([]),
                    return_type,
                });
                if let Err(early) = push_entry(&mut entries, diagnostics, Selector::getter(name), sig) {
                    return early;
                }
            }
            ProtocolMemberKind::Setter {
                name,
                param,
                return_annotation,
                ..
            } => {
                let p = match resolve_protocol_param(param, store, diagnostics) {
                    Ok(p) => p,
                    Err(early) => return early,
                };
                let return_type = match resolve_return(return_annotation.as_ref(), true, store, diagnostics) {
                    Ok(ty) => ty,
                    Err(early) => return early,
                };
                let sig = store.callable(CallableType {
                    parameters: Box::new([p]),
                    return_type,
                });
                if let Err(early) = push_entry(&mut entries, diagnostics, Selector::setter(name), sig) {
                    return early;
                }
            }
            ProtocolMemberKind::Property { name, annotation, mutable, .. } => {
                let prop_ty = match resolve_return(Some(annotation), false, store, diagnostics) {
                    Ok(ty) => ty,
                    Err(early) => return early,
                };
                let getter_sig = store.callable(CallableType {
                    parameters: Box::new([]),
                    return_type: prop_ty,
                });
                if let Err(early) = push_entry(&mut entries, diagnostics, Selector::getter(name), getter_sig) {
                    return early;
                }
                if *mutable {
                    let setter_sig = store.callable(CallableType {
                        parameters: Box::new([CallableParameterType {
                            label: None,
                            ty: prop_ty,
                            rest: RestMode::None,
                            rest_value: None,
                        }]),
                        return_type: store.unit(),
                    });
                    if let Err(early) = push_entry(&mut entries, diagnostics, Selector::setter(name), setter_sig) {
                        return early;
                    }
                }
            }
            ProtocolMemberKind::Method {
                name,
                params,
                return_annotation,
                generic_parameters,
                where_clause,
                ..
            } => {
                if params.iter().any(|p| p.is_rest()) && (!generic_parameters.is_empty() || where_clause.is_some()) {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "generic protocol rest methods require a binder-aware structural route",
                        member.range,
                    ));
                    return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                }
                let mut callable_params = Vec::with_capacity(params.len());
                for param in params {
                    match resolve_protocol_param(param, store, diagnostics) {
                        Ok(p) => callable_params.push(p),
                        Err(early) => return early,
                    }
                }
                let return_type = match resolve_return(return_annotation.as_ref(), false, store, diagnostics) {
                    Ok(ty) => ty,
                    Err(early) => return early,
                };
                let selector = Selector::method(name, slots_for(params));
                if callable_params.iter().any(|p| p.is_rest()) {
                    let domain = selector.ok().and_then(|fixed| declared_rest_domain(fixed, &callable_params));
                    let Some(domain) = domain else {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            "invalid protocol rest declaration layout",
                            member.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    };
                    if rest_entries.iter().any(|existing| existing.domain.overlaps(&domain)) {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            "overlapping protocol rest declarations",
                            member.range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                    let signature = store.callable(CallableType {
                        parameters: callable_params.into_boxed_slice(),
                        return_type,
                    });
                    rest_entries.push(SurfaceRestEntry {
                        domain,
                        optional: member.optional,
                        arms: Box::new([SurfaceRouteArm {
                            signature,
                            is_final: member.is_final,
                            routable: true,
                        }]),
                    });
                } else {
                    let sig = store.callable(CallableType {
                        parameters: callable_params.into_boxed_slice(),
                        return_type,
                    });
                    if let Err(early) = push_entry(&mut entries, diagnostics, selector, sig) {
                        return early;
                    }
                }
            }
            ProtocolMemberKind::IndexGet { params, return_annotation, .. } => {
                let mut callable_params = Vec::with_capacity(params.len());
                for param in params {
                    match resolve_protocol_param(param, store, diagnostics) {
                        Ok(p) => callable_params.push(p),
                        Err(early) => return early,
                    }
                }
                let return_type = match resolve_return(return_annotation.as_ref(), false, store, diagnostics) {
                    Ok(ty) => ty,
                    Err(early) => return early,
                };
                let sig = store.callable(CallableType {
                    parameters: callable_params.into_boxed_slice(),
                    return_type,
                });
                if let Err(early) = push_entry(&mut entries, diagnostics, Selector::subscript_get(slots_for(params)), sig) {
                    return early;
                }
            }
            ProtocolMemberKind::IndexSet {
                params,
                value,
                return_annotation,
                ..
            } => {
                let mut callable_params = Vec::with_capacity(params.len() + 1);
                for param in params {
                    match resolve_protocol_param(param, store, diagnostics) {
                        Ok(p) => callable_params.push(p),
                        Err(early) => return early,
                    }
                }
                match resolve_protocol_param(value, store, diagnostics) {
                    Ok(p) => callable_params.push(p),
                    Err(early) => return early,
                }
                let return_type = match resolve_return(return_annotation.as_ref(), true, store, diagnostics) {
                    Ok(ty) => ty,
                    Err(early) => return early,
                };
                let sig = store.callable(CallableType {
                    parameters: callable_params.into_boxed_slice(),
                    return_type,
                });
                if let Err(early) = push_entry(&mut entries, diagnostics, Selector::subscript_set(slots_for(params)), sig) {
                    return early;
                }
            }
        }
    }

    for inherited in inherited_entries {
        if !entries.iter().any(|entry| entry.selector == inherited.selector) {
            entries.push(inherited);
        }
    }
    for inherited in inherited_rest_entries {
        if !rest_entries.iter().any(|entry| entry.domain == inherited.domain) {
            rest_entries.push(inherited);
        }
    }
    let mut row_tail = match tail {
        telos_ast::ast::ProtocolTail::Closed => SurfaceRowTail::Closed,
        telos_ast::ast::ProtocolTail::Open(_) => SurfaceRowTail::Open,
        telos_ast::ast::ProtocolTail::Variable { .. } => SurfaceRowTail::Open,
    };
    if let telos_ast::ast::ProtocolTail::Variable { ty: tail_ann, .. } = tail {
        let mut handled_binder = false;
        if let TypeAnnotationExpr::Reference(sym_ref) = &tail_ann.expr {
            if sym_ref.members.is_empty() {
                if let Some(binding) = site.resolve_type_level_binding(resolver, sym_ref.leaf_name()) {
                    match binding {
                        TypeLevelBinding::SelectorRow(parameter) => {
                            row_tail = SurfaceRowTail::Parameter(parameter);
                            handled_binder = true;
                        }
                        TypeLevelBinding::RecordRow(_) => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                format!("protocol row tail `{}` must have kind SelectorRow, found RecordFields", sym_ref.leaf_name()),
                                tail_ann.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        }
                        TypeLevelBinding::TypeForm(_) => {}
                        TypeLevelBinding::StaticValue { .. } => {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                current_module.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                format!("protocol row tail `{}` must have kind SelectorRow", sym_ref.leaf_name()),
                                tail_ann.range,
                            ));
                            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                        }
                    }
                }
            }
        }
        if !handled_binder {
            let tail_ty = match resolve_type_form(store, declarations, resolver, site, tail_ann, diagnostics) {
                TypeFormResolution::Ready(ty) => ty,
                other => return other,
            };
            match store.get(tail_ty).clone() {
                TypeData::SurfaceRow(row_id) | TypeData::Surface(row_id) => {
                    let tail_row = store.surface_row(row_id).clone();
                    entries.extend(tail_row.entries.iter().cloned());
                    rest_entries.extend(tail_row.rest_entries.iter().cloned());
                    row_tail = tail_row.tail;
                }
                TypeData::Parameter(parameter) if store.type_parameter(parameter).kind == KindId::SELECTOR_ROW => {
                    row_tail = SurfaceRowTail::Parameter(parameter);
                }
                _ if store.kind_of(tail_ty) == KindId::SELECTOR_ROW => {
                    row_tail = SurfaceRowTail::Projection(tail_ty);
                }
                _ => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "protocol row tail must have kind SelectorRow",
                        tail_ann.range,
                    ));
                    return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                }
            }
        }
    }

    // A row cannot claim a unique effective symbolic route where different
    // declared domains intersect (including inherited and tail declarations).
    for (index, entry) in rest_entries.iter().enumerate() {
        if rest_entries[..index]
            .iter()
            .any(|other| other.domain != entry.domain && other.domain.overlaps(&entry.domain))
        {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "overlapping inherited or extended protocol rest declarations",
                range,
            ));
            return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
        }
    }
    match SurfaceRowData::new(entries, rest_entries, row_tail) {
        Ok(row) => TypeFormResolution::Ready(store.surface(row)),
        Err(error) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                error.to_string(),
                range,
            ));
            TypeFormResolution::Invalid(TypeFormationInvalid::Syntax)
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn resolve_type_member_projection(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    subject: &TypeAnnotation,
    selector: &telos_ast::ast::TypeMemberSelectorSyntax,
    arguments: &[telos_ast::ast::TypeMemberArgumentSyntax],
    range: telos_common::range::SourceRange,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormResolution {
    let current_module = &site.module;
    let row_parameter = match &subject.expr {
        TypeAnnotationExpr::Reference(reference) if reference.members.is_empty() => match site.resolve_type_level_binding(resolver, reference.leaf_name()) {
            Some(TypeLevelBinding::RecordRow(parameter)) => Some(parameter),
            _ => None,
        },
        _ => None,
    };
    let (subject_ty, projection_subject, intrinsic_owner) = if let Some(parameter) = row_parameter {
        let row = match store.record_row_checked(Vec::new(), RecordRowTail::Parameter(parameter)) {
            Ok(row) => row,
            Err(error) => return TypeFormResolution::InternalFailure(error.to_string()),
        };
        (
            None,
            ProjectionSubject::RecordRow(row),
            Some(crate::types::type_member::IntrinsicTypeOwner::RecordRow),
        )
    } else {
        let subject_res = resolve_type_form(store, declarations, resolver, site, subject, diagnostics);
        let subject_ty = match subject_res {
            TypeFormResolution::Ready(ty) => ty,
            other => return other,
        };
        let intrinsic_owner = crate::types::type_member::intrinsic_owner_for_type(store, Some(declarations), subject_ty);
        (Some(subject_ty), ProjectionSubject::Type(subject_ty), intrinsic_owner)
    };

    let canonical_selector = TypeMemberSelector::from_syntax(selector);
    // A domain-native owner keeps selectors it declares; any other selector
    // may still name a compiler-derived `Behavioral` / `Protocol` member, so
    // `(Int, String)::Surface` resolves through `Behavioral`.
    let explicit_nominal_member = subject_ty
        .and_then(|subject_ty| store.applied_nominal_static_parts(subject_ty))
        .and_then(|(owner, _)| resolver.resolve_associated_type_member(&owner, &canonical_selector))
        .is_some();
    let viewer = None;
    let intrinsic_owner = match (intrinsic_owner, subject_ty) {
        (Some(owner), _) if lookup_intrinsic_type_operation(owner, &canonical_selector).is_some() => Some(owner),
        (specific, Some(subject_ty)) if !explicit_nominal_member && store.kind_of(subject_ty) == KindId::TYPE => {
            match derived_surface_owner(&canonical_selector) {
                Some(IntrinsicTypeOwner::Behavioral) => {
                    if matches!(store.get(subject_ty), TypeData::Never) {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AssociatedTypeUnknown,
                            format!("`Never` is not behavioral and has no `{}` projection", canonical_selector.name()),
                            range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                    let _ = current_module;
                    Some(IntrinsicTypeOwner::Behavioral)
                }
                Some(IntrinsicTypeOwner::Protocol) => {
                    if !is_protocol_capable_subject(store, subject_ty) {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AssociatedTypeUnknown,
                            format!(
                                "`{}` is a protocol row operator; apply it to a protocol form such as `T::Surface`",
                                canonical_selector.name()
                            ),
                            range,
                        ));
                        return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                    }
                    Some(IntrinsicTypeOwner::Protocol)
                }
                _ => specific,
            }
        }
        (specific, _) => specific,
    };
    let derived_owner = matches!(intrinsic_owner, Some(IntrinsicTypeOwner::Behavioral | IntrinsicTypeOwner::Protocol));
    let mut canonical_args = Vec::with_capacity(arguments.len());

    for arg in arguments {
        match arg {
            telos_ast::ast::TypeMemberArgumentSyntax::TypeForm(ann) => {
                if let TypeAnnotationExpr::Reference(reference) = &ann.expr
                    && reference.members.is_empty()
                    && let Some(TypeLevelBinding::StaticValue { value_type, .. }) = site.resolve_type_level_binding(resolver, &reference.root)
                {
                    // Value-domain static parameters remain symbolic until
                    // checked static execution. Their declared classifier is
                    // sufficient to validate a ValueType member parameter.
                    canonical_args.push(TypeMemberArgument::Type(value_type));
                    continue;
                }
                let arg_res = resolve_type_form(store, declarations, resolver, site, ann, diagnostics);
                let arg_ty = match arg_res {
                    TypeFormResolution::Ready(ty) => ty,
                    other => return other,
                };
                canonical_args.push(TypeMemberArgument::Type(arg_ty));
            }
            telos_ast::ast::TypeMemberArgumentSyntax::IntLiteral { value, .. } => {
                canonical_args.push(TypeMemberArgument::Type(store.exact_int(*value)));
            }
            telos_ast::ast::TypeMemberArgumentSyntax::Name { name, range: arg_range } => {
                // Value-domain static definition parameters are not themselves
                // type forms. Use the declared classifier only as a formation
                // placeholder; static-body lowering records the corresponding
                // ReadParameter so evaluation supplies the exact static value.
                if let Some(TypeLevelBinding::StaticValue { value_type, .. }) = site.resolve_type_level_binding(resolver, name) {
                    canonical_args.push(TypeMemberArgument::Type(value_type));
                    continue;
                }
                let dummy_ann = TypeAnnotation {
                    expr: TypeAnnotationExpr::Reference(telos_ast::ast::StaticSymbolRef {
                        root: name.clone(),
                        root_range: *arg_range,
                        members: Vec::new(),
                        range: *arg_range,
                    }),
                    range: *arg_range,
                };
                let arg_res = resolve_type_form(store, declarations, resolver, site, &dummy_ann, diagnostics);
                let arg_ty = match arg_res {
                    TypeFormResolution::Ready(ty) => ty,
                    other => return other,
                };
                canonical_args.push(TypeMemberArgument::Type(arg_ty));
            }
            telos_ast::ast::TypeMemberArgumentSyntax::Selector { selector, .. } => {
                let Some(pattern) = canonical_selector_pattern(selector) else {
                    return TypeFormResolution::Invalid(TypeFormationInvalid::Syntax);
                };
                canonical_args.push(TypeMemberArgument::Const(crate::types::type_member::ConstTerm::SelectorPattern(pattern)));
            }
        }
    }

    let intrinsic = intrinsic_owner.and_then(|owner| lookup_intrinsic_type_operation(owner, &canonical_selector));

    let mut kind = match intrinsic {
        Some(IntrinsicTypeOperation::TypePackMap) => KindId::TYPE_PACK,
        Some(IntrinsicTypeOperation::LabeledTypePackMap) => KindId::LABELED_TYPE_PACK,
        Some(IntrinsicTypeOperation::CompleteTypePackMap) => KindId::COMPLETE_TYPE_PACK,
        Some(IntrinsicTypeOperation::CompleteTypePackPositionals) => KindId::TYPE_PACK,
        Some(IntrinsicTypeOperation::CompleteTypePackLabeled) => KindId::LABELED_TYPE_PACK,
        Some(IntrinsicTypeOperation::RecordRowMap) => KindId::RECORD_ROW,
        Some(IntrinsicTypeOperation::RecordFields) => KindId::RECORD_ROW,
        _ => KindId::TYPE,
    };
    let map_operation = matches!(
        intrinsic,
        Some(
            IntrinsicTypeOperation::TupleMap
                | IntrinsicTypeOperation::RecordMap
                | IntrinsicTypeOperation::TypePackMap
                | IntrinsicTypeOperation::LabeledTypePackMap
                | IntrinsicTypeOperation::CompleteTypePackMap
                | IntrinsicTypeOperation::RecordRowMap
                | IntrinsicTypeOperation::ProtocolMapResults
                | IntrinsicTypeOperation::ProtocolMapArguments,
        )
    );
    let at_operation = matches!(intrinsic, Some(IntrinsicTypeOperation::TupleAt));
    let protocol_unary_operation = matches!(
        intrinsic,
        Some(
            IntrinsicTypeOperation::ProtocolLookup
                | IntrinsicTypeOperation::ProtocolResolve
                | IntrinsicTypeOperation::ProtocolPick
                | IntrinsicTypeOperation::ProtocolOmit
                | IntrinsicTypeOperation::ProtocolMerge
                | IntrinsicTypeOperation::ProtocolOverride
                | IntrinsicTypeOperation::ProtocolOptional,
        )
    );
    let valid_arguments = if map_operation {
        let expected_kind = store.arrow_kind_from_kinds(&[KindId::TYPE], KindId::TYPE);
        matches!(canonical_args.as_slice(), [TypeMemberArgument::Type(argument)] if store.kind_of(*argument) == expected_kind)
    } else if protocol_unary_operation {
        matches!(
            canonical_args.as_slice(),
            [TypeMemberArgument::Type(argument)]
                if store.kind_of(*argument) == KindId::TYPE || matches!(store.get_kind(store.kind_of(*argument)), KindData::StaticDomain(_))
        ) || matches!(
            (intrinsic, canonical_args.as_slice()),
            (
                Some(IntrinsicTypeOperation::ProtocolPick),
                [TypeMemberArgument::Const(crate::types::type_member::ConstTerm::SelectorPattern(_))]
            )
        )
    } else if at_operation {
        matches!(canonical_args.as_slice(), [TypeMemberArgument::Type(argument)] if store.exact_int_value(*argument).is_some() || super::type_member::is_int_value_classified_parameter(store, *argument))
    } else {
        canonical_args.is_empty()
    };
    if intrinsic.is_some() && !valid_arguments {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            "type-member arguments do not match the intrinsic member signature",
            range,
        ));
        return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
    }

    let selected_source = if derived_owner {
        // `Behavioral` and `Protocol` are compiler-derived (SURF-DERIVED-ONLY):
        // the evaluator is the only authority, with no source declaration.
        None
    } else if let Some(owner) = intrinsic_owner {
        let owner = declarations.intrinsic_type_owner_declaration(owner);
        owner.and_then(|owner| resolver.resolve_associated_type_member(&owner, &canonical_selector))
    } else {
        subject_ty
            .and_then(|subject_ty| store.applied_nominal_static_parts(subject_ty))
            .and_then(|(owner, _)| resolver.resolve_associated_type_member(&owner, &canonical_selector))
    };
    if intrinsic_owner.is_some() && !derived_owner && selected_source.as_ref().is_none_or(|product| product.signature.intrinsic != intrinsic) {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::AssociatedTypeUnknown,
            "intrinsic structural type member has no matching source declaration and evaluator",
            range,
        ));
        return TypeFormResolution::Unresolved(TypeFormationUnresolved::Name(canonical_selector.name().into()));
    }
    let source_declaration = if let Some(product) = selected_source {
        if let Err(error) = super::type_member::validate_type_member_arguments(store, &product.signature, &canonical_args) {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                format!("type-member arguments do not match the selected declaration: {error:?}"),
                range,
            ));
            return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
        }
        // Associated data shortcut: resolve directly to the applied nominal
        // rather than creating a symbolic projection term.
        if let Some(nested_decl) = &product.signature.associated_data {
            let Some(nested_form) = declarations.form(nested_decl) else {
                return TypeFormResolution::Missing(TypeFormationMissing::DeclarationProduct(nested_decl.clone()));
            };
            if let Some(subject_ty) = subject_ty {
                if let Some((_, owner_args)) = store.applied_nominal_static_parts(subject_ty) {
                    if !owner_args.is_empty() {
                        match store.apply_static_form(nested_form, &owner_args) {
                            Ok(applied) => return TypeFormResolution::Ready(applied),
                            Err(error) => {
                                diagnostics.push(SemanticDiagnostic::error_in(
                                    current_module.clone(),
                                    DiagnosticCode::AnnotationUnresolved,
                                    format!(
                                        "associated data `{}` cannot be specialized with its owner arguments: {error:?}",
                                        nested_decl.name
                                    ),
                                    range,
                                ));
                                return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
                            }
                        }
                    }
                }
            }
            return TypeFormResolution::Ready(nested_form);
        }
        match product.signature.result_domain {
            super::type_member::TypeMemberDomain::Kind(result_kind) => {
                kind = result_kind;
            }
            super::type_member::TypeMemberDomain::ValueType(_) => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "type-member with static value result domain cannot be used as a type annotation",
                    range,
                ));
                return TypeFormResolution::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
            }
        }
        Some(product.id.clone())
    } else {
        None
    };

    let projection = TypeLevelProjection {
        subject: projection_subject,
        selector: canonical_selector,
        arguments: canonical_args.into_boxed_slice(),
        source_declaration,
        viewer,
    };

    let proj_ty = store.type_member_projection(projection, kind);

    let mut budget = crate::types::outcome::QueryBudget::default();
    let cancel = crate::types::outcome::CancellationToken::new();
    let empty_hier = crate::types::relation::MapTypeHierarchy::new();
    let conformance_index = crate::impls::ConformanceIndex::new();
    let witness_plans = crate::impls::ConformanceWitnessPlans::default();
    let trait_surfaces = crate::traits::TraitSurfaceTable::new();
    let mode = crate::types::projection::ProjectionNormalizationMode::Exact {
        conformance_index: &conformance_index,
        witness_plans: &witness_plans,
        trait_surfaces: &trait_surfaces,
        derived_rules: None,
        declarations,
        hierarchy: &empty_hier,
    };
    let mut context = crate::types::projection::ProjectionNormalizationContext::new(mode, &mut budget, &cancel).with_inhabitance_resolver(resolver);
    let norm_res = crate::types::projection::normalize_type(store, proj_ty, &mut context);
    match norm_res {
        crate::types::projection::ProjectionNormalizationResult::Normalized(ty) | crate::types::projection::ProjectionNormalizationResult::Symbolic(ty) => {
            TypeFormResolution::Ready(ty)
        }
        crate::types::projection::ProjectionNormalizationResult::InternalFailure(err) => {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                err.to_string(),
                range,
            ));
            TypeFormResolution::Invalid(TypeFormationInvalid::Syntax)
        }
        crate::types::projection::ProjectionNormalizationResult::Cancelled => TypeFormResolution::Cancelled,
        crate::types::projection::ProjectionNormalizationResult::BudgetExceeded(report) => TypeFormResolution::BudgetExceeded(report),
        crate::types::projection::ProjectionNormalizationResult::Blocked(reason) => TypeFormResolution::Blocked(reason),
        _ => TypeFormResolution::Ready(proj_ty),
    }
}

/// Orders two constraint operands by their rendered shape, falling back to native
/// order only when the shapes coincide, so equality orientation does not depend on
/// the arena's allocation order.
pub(crate) fn portable_term_cmp(store: &TypeStore, left: &TypeTerm, right: &TypeTerm) -> std::cmp::Ordering {
    let shape = |term: &TypeTerm| match term {
        TypeTerm::Canonical(ty) => store.format_type(*ty),
        TypeTerm::SelfType(self_term) => format!("Self<{:?}:{:?}:{:?}>", self_term.owner, self_term.side, self_term.role),
        TypeTerm::Infer(variable) => format!("Infer<{variable:?}>"),
    };
    shape(left).cmp(&shape(right)).then_with(|| left.cmp(right))
}

/// Orders the members of a constraint conjunction by their rendered shape, falling
/// back to native order only when the shapes coincide.
pub(crate) fn portable_constraint_cmp(store: &TypeStore, left: &GenericConstraint, right: &GenericConstraint) -> std::cmp::Ordering {
    generic_constraint_shape(store, left)
        .cmp(&generic_constraint_shape(store, right))
        .then_with(|| left.cmp(right))
}

/// Resolves generic parameters and where constraints into a [`GenericSignature`].
// Each argument is a separate scope/type-resolution input, so grouping them would obscure ownership.
pub(crate) fn generic_constraint_shape(store: &TypeStore, constraint: &GenericConstraint) -> Box<str> {
    fn term_shape(store: &TypeStore, term: &TypeTerm) -> String {
        match term {
            TypeTerm::Canonical(ty) => store.format_type(*ty),
            TypeTerm::SelfType(self_term) => format!("Self<{:?}:{:?}:{:?}>", self_term.owner, self_term.side, self_term.role),
            TypeTerm::Infer(variable) => format!("Infer<{variable:?}>"),
        }
    }
    match constraint {
        GenericConstraint::Subtype { lower, upper } => format!("Subtype({}, {})", term_shape(store, lower), term_shape(store, upper)),
        GenericConstraint::Equivalent { left, right } => format!("Equivalent({}, {})", term_shape(store, left), term_shape(store, right)),
        GenericConstraint::Conforms { subject, trait_ref } => {
            let args_str = if trait_ref.arguments.is_empty() {
                String::new()
            } else {
                format!(
                    "<{}>",
                    trait_ref.arguments.iter().map(|ty| store.format_type(*ty)).collect::<Vec<_>>().join(", ")
                )
            };
            format!("Conforms({}, {}{})", term_shape(store, subject), trait_ref.declaration.name, args_str)
        }
    }
    .into_boxed_str()
}

pub(crate) fn resolve_trait_ref_for_conformance(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    annotation: &TypeAnnotation,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<TraitRef> {
    use telos_ast::ast::GenericArgumentSyntax;

    let current_module = &site.module;
    let (trait_declaration, type_arguments_syntax) = match &annotation.expr {
        TypeAnnotationExpr::Reference(sym_ref) => {
            let members: Vec<String> = sym_ref.members.iter().map(|m| m.name.clone()).collect();
            let decl = resolver.resolve_trait_name(current_module, &sym_ref.root, &members);
            let Some(decl) = decl else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!("unresolved trait `{}`", sym_ref.root),
                    annotation.range,
                ));
                return TypeFormationOutcome::Unresolved(TypeFormationUnresolved::Name(sym_ref.root.clone().into()));
            };
            (decl, &[][..])
        }
        TypeAnnotationExpr::Application { origin, arguments, .. } => {
            let TypeAnnotationExpr::Reference(sym_ref) = &origin.expr else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    "conformance trait reference origin must be a trait name",
                    origin.range,
                ));
                return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
            };
            let members: Vec<String> = sym_ref.members.iter().map(|m| m.name.clone()).collect();
            let decl = resolver.resolve_trait_name(current_module, &sym_ref.root, &members);
            let Some(decl) = decl else {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnresolved,
                    format!("unresolved trait `{}`", sym_ref.root),
                    origin.range,
                ));
                return TypeFormationOutcome::Unresolved(TypeFormationUnresolved::Name(sym_ref.root.clone().into()));
            };
            (decl, arguments.as_slice())
        }
        _ => {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnresolved,
                "conformance constraint bound must be a trait reference",
                annotation.range,
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
        }
    };

    let uses_literal = type_arguments_syntax.iter().any(|argument| matches!(argument, GenericArgumentSyntax::Value(_)));
    let header = if type_arguments_syntax.is_empty() {
        None
    } else {
        resolver.resolve_trait_header(&trait_declaration)
    };
    let parameters = header
        .as_ref()
        .and_then(|header| header.generic_signature.as_ref())
        .map_or(&[][..], |signature| signature.parameters.as_ref());
    let uses_value_classifier = parameters.iter().any(|&parameter| store.type_parameter(parameter).value_classifier.is_some());
    if (uses_literal || uses_value_classifier) && parameters.len() != type_arguments_syntax.len() {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            format!("trait `{}` requires a published parameter for each bound argument", trait_declaration.name),
            annotation.range,
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch);
    }

    let mut arg_tys = Vec::with_capacity(type_arguments_syntax.len());
    for (index, argument) in type_arguments_syntax.iter().enumerate() {
        let ty = match argument {
            GenericArgumentSyntax::Single(form) => {
                if parameters
                    .get(index)
                    .is_some_and(|&parameter| store.type_parameter(parameter).value_classifier.is_some())
                {
                    scoped_ready_or_propagate!(resolve_value_classified_term_argument(store, declarations, resolver, site, form, diagnostics))
                } else {
                    scoped_ready_or_propagate!(resolve_type_form(store, declarations, resolver, site, form, diagnostics))
                }
            }
            GenericArgumentSyntax::Value(expression) => {
                scoped_ready_or_propagate!(resolve_trait_literal_argument(
                    store,
                    parameters[index],
                    expression,
                    diagnostics,
                    current_module
                ))
            }
            other => {
                let message = match other {
                    GenericArgumentSyntax::InferenceHole { .. } => {
                        "`_` is not valid in conformance bounds; conformance bounds require a complete generic argument"
                    }
                    _ => "type-pack expansion is not available in conformance bounds",
                };
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    message,
                    other.range(),
                ));
                return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
            }
        };
        arg_tys.push(ty);
    }

    if let Some(header) = header
        && (uses_literal || uses_value_classifier)
    {
        return match TraitRef::form_identity_from_header(store, &crate::types::fits::NoHierarchy, &header, &arg_tys) {
            Ok(trait_ref) => TypeFormationOutcome::Ready(trait_ref),
            Err(error) => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::TypeMismatch,
                    error.to_string(),
                    annotation.range,
                ));
                TypeFormationOutcome::Invalid(TypeFormationInvalid::TypeArgumentKindMismatch)
            }
        };
    }

    TypeFormationOutcome::Ready(TraitRef::new(trait_declaration, arg_tys.into_boxed_slice()))
}

/// Resolves the constraint-free portion of a generic declaration. Nominal
/// shells publish this result before alias lowering; full signatures later add
/// constraints from the same canonical parameter identities.
pub fn resolve_generic_binder_header(
    store: &mut TypeStore,
    site: &TypeFormationSite,
    owner: TypeParameterOwner,
    binder_site: GenericBinderSite,
    params: &[GenericParameterSyntax],
    where_clause: Option<&WhereClauseSyntax>,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<GenericBinderHeader> {
    resolve_generic_binder_header_with_context(store, site, owner, binder_site, params, where_clause, diagnostics, None, None)
}

/// Resolves generic binders with declaration-aware static-domain kinds.
///
/// The legacy wrapper above remains useful during predeclaration, where the
/// declaration table is not available yet. Full signature formation supplies
/// both the resolver and declaration table so `N: Int`/`S: Shape` can name a
/// canonical static domain rather than being mistaken for `Type`.
/// Resolves a classifier syntax node in a generic binder or `where` `KindFact`
/// to `(KindId, Option<TypeId>)`, where `Some(ty)` is the proper value classifier
/// when the binder classifies a static value parameter (`<N: Int>`, `<S: Shape>`).
pub(crate) fn resolve_contextual_binder_classifier_at(
    store: &mut TypeStore,
    declarations: Option<&DeclarationTypeTable>,
    resolver: Option<&dyn TypeResolver>,
    site: &TypeFormationSite,
    kind: &ClassifierSyntax,
    position: ClassifierPosition,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<(KindId, Option<TypeId>)> {
    let shadowed_type = kind.bare_name() == Some("Type") && resolver.is_some_and(|resolver| !super::classifier::type_spelling_is_builtin(resolver, site));
    if !shadowed_type && let Some(resolved) = legacy_kind_spelling(kind.bare_name()) {
        return TypeFormationOutcome::Ready((resolved, None));
    }
    if let (Some(declarations), Some(resolver)) = (declarations, resolver) {
        if let ClassifierSyntax::Form(form) = kind
            && let TypeAnnotationExpr::Reference(symbol) = &form.expr
        {
            let members = symbol.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
            if let Some(declaration) = resolver.resolve_type_name(&site.module, &symbol.root, &members)
                && let Some(k) = declarations.intrinsic_static_domain_kind(&declaration)
            {
                return TypeFormationOutcome::Ready((k, None));
            }
        }
        if let Some(builtins) = crate::typing_builtins::TypingBuiltins::shared() {
            let mut cx = super::classifier::ClassifierContext {
                store,
                declarations,
                resolver,
                builtins: &builtins,
                site,
                telescope: &[],
                position,
                diagnostics,
            };
            return match super::classifier::elaborate_classifier(&mut cx, kind) {
                TypeFormResolution::Ready(classifier) => match cx.store.split_classifier(classifier) {
                    crate::static_domain::StaticValueDomain::Kind(k) => TypeFormationOutcome::Ready((k, None)),
                    crate::static_domain::StaticValueDomain::ValueType(ty) => {
                        let actual_kind = cx.store.kind_of(ty);
                        if matches!(cx.store.get_kind(actual_kind), KindData::StaticDomain(_)) {
                            TypeFormationOutcome::Ready((actual_kind, None))
                        } else if actual_kind == KindId::TYPE {
                            TypeFormationOutcome::Ready((KindId::TYPE, Some(ty)))
                        } else {
                            TypeFormationOutcome::Invalid(TypeFormationInvalid::ExpectedProperType { actual: actual_kind })
                        }
                    }
                },
                other => other.map_ready(|_| unreachable!("ready outcomes are handled above")),
            };
        }
        if let ClassifierSyntax::Form(form) = kind {
            return match resolve_type_form(store, declarations, resolver, site, form, diagnostics) {
                TypeFormResolution::Ready(ty) => {
                    let actual_kind = store.kind_of(ty);
                    if matches!(store.get_kind(actual_kind), KindData::StaticDomain(_)) {
                        TypeFormationOutcome::Ready((actual_kind, None))
                    } else if actual_kind == KindId::TYPE {
                        TypeFormationOutcome::Ready((KindId::TYPE, Some(ty)))
                    } else {
                        TypeFormationOutcome::Invalid(TypeFormationInvalid::ExpectedProperType { actual: actual_kind })
                    }
                }
                other => other.map_ready(|_| unreachable!("ready outcomes are handled above")),
            };
        }
    }
    if let ClassifierSyntax::Form(form) = kind
        && matches!(&form.expr, TypeAnnotationExpr::Reference(reference) if reference.root == "Int" && reference.members.is_empty())
    {
        let int = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Int);
        return TypeFormationOutcome::Ready((KindId::TYPE, Some(store.nominal(int))));
    }
    resolve_kind_syntax(store, kind).map_ready(|k| (k, None))
}

pub fn resolve_generic_binder_header_with_context(
    store: &mut TypeStore,
    site: &TypeFormationSite,
    owner: TypeParameterOwner,
    binder_site: GenericBinderSite,
    params: &[GenericParameterSyntax],
    where_clause: Option<&WhereClauseSyntax>,
    diagnostics: &mut Vec<SemanticDiagnostic>,
    declarations: Option<&DeclarationTypeTable>,
    resolver: Option<&dyn TypeResolver>,
) -> TypeFormationOutcome<GenericBinderHeader> {
    let current_module = &site.module;

    // Phase 1: Resolve declaration-header kind facts before interning any binder.
    let mut where_kind_facts = std::collections::HashMap::new();
    if let Some(clause) = where_clause {
        for c in &clause.constraints {
            if let GenericConstraintSyntax::KindFact {
                subject,
                subject_range,
                kind,
                range,
            } = c
            {
                if !params.iter().any(|parameter| parameter.name == *subject) {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnresolved,
                        format!("unknown generic parameter `{subject}` in kind fact"),
                        *subject_range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                }
                let resolved_kind =
                    resolve_contextual_binder_classifier_at(store, declarations, resolver, site, kind, ClassifierPosition::WhereConstraint, diagnostics);
                if let TypeFormationOutcome::Invalid(reason) = &resolved_kind {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnresolved,
                        format!("invalid generic parameter kind in where clause: {reason:?}"),
                        *range,
                    ));
                }
                let k = scoped_ready_or_propagate!(resolved_kind);
                if let Some((previous, _)) = where_kind_facts.get(subject) {
                    if *previous != k {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnresolved,
                            format!("conflicting generic parameter kind facts for `{subject}`"),
                            *range,
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                    }
                } else {
                    where_kind_facts.insert(subject.clone(), (k, *range));
                }
            }
        }
    }

    let mut pending = Vec::with_capacity(params.len());
    let mut positional_captured = false;
    let mut labeled_captured = false;
    let mut complete_captured = false;
    for p in params {
        let mode = GenericParameterMode::from_expansion(p.mode);
        let invalid_order = match mode {
            GenericParameterMode::Single => positional_captured || labeled_captured || complete_captured,
            GenericParameterMode::PositionalPack => positional_captured || labeled_captured || complete_captured,
            GenericParameterMode::LabeledPack => labeled_captured || complete_captured,
            GenericParameterMode::CompletePack => complete_captured,
        };
        if invalid_order {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "generic pack binders must have deterministic, non-overlapping lane ownership",
                p.mode_range.unwrap_or(p.range),
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
        }
        if mode != GenericParameterMode::Single && p.variance != VarianceSyntax::Invariant {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "variance on variadic generic pack binders is unsupported",
                p.mode_range.unwrap_or(p.range),
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidVariance);
        }
        match mode {
            GenericParameterMode::PositionalPack => positional_captured = true,
            GenericParameterMode::LabeledPack => labeled_captured = true,
            GenericParameterMode::CompletePack => complete_captured = true,
            GenericParameterMode::Single => {}
        }
        let binder_classifier = match p.kind.as_ref() {
            None => None,
            Some(syntax) => {
                let res = resolve_contextual_binder_classifier_at(store, declarations, resolver, site, syntax, ClassifierPosition::Binder, diagnostics);
                if let TypeFormationOutcome::Invalid(reason) = &res {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnresolved,
                        format!("invalid generic parameter kind: {reason:?}"),
                        p.range,
                    ));
                }
                Some(scoped_ready_or_propagate!(res))
            }
        };

        let default_kind = mode.default_aggregate_kind();
        let where_fact = where_kind_facts.get(&p.name);
        let (kind, value_classifier) = if mode == GenericParameterMode::Single {
            let declared = binder_classifier.unwrap_or((default_kind, None));
            match (binder_classifier, where_fact) {
                (_, None) => declared,
                (None, Some((explicit, _))) => *explicit,
                (Some(_), Some((explicit, where_range))) => {
                    if declared != *explicit {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::AnnotationUnresolved,
                            format!("conflicting generic parameter kind for `{}` between binder and where clause", p.name),
                            *where_range,
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                    }
                    declared
                }
            }
        } else {
            // Inline rest annotations classify members; where facts classify
            // the collected aggregate. They are not competing annotations.
            let member_value_classifier = match binder_classifier {
                None => None,
                Some((KindId::TYPE, classifier)) => classifier,
                Some(_) => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "rest generic parameter annotations classify each member and must be `Type` or a value type",
                        p.kind.as_ref().map_or(p.range, ClassifierSyntax::range),
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                }
            };
            let aggregate_kind = match where_fact {
                None => default_kind,
                Some(((kind, None), _)) => *kind,
                Some(((_, Some(_)), where_range)) => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnsupported,
                        "a variadic generic parameter where fact must classify the aggregate kind, not a value type",
                        *where_range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                }
            };
            (aggregate_kind, member_value_classifier)
        };

        if !super::parameter::expansion_mode_accepts_kind(mode, kind) {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "generic parameter expansion mode is incompatible with its declared kind",
                where_fact.map_or(p.mode_range.unwrap_or(p.range), |(_, range)| *range),
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
        }

        let variance = lower_variance(p.variance);
        if kind == KindId::RECORD_ROW && binder_site == GenericBinderSite::Trait {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "RecordFields generic binders on traits are unsupported until trait evidence is generalized",
                p.range,
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::UnsupportedRecordRowBinderSite);
        }
        if !matches!(binder_site, GenericBinderSite::NominalDeclaration | GenericBinderSite::Trait) && variance != Variance::Invariant {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::AnnotationUnsupported,
                "variance annotations are only valid on nominal declaration parameters",
                p.range,
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::InvalidVariance);
        }
        pending.push((p, kind, value_classifier, variance, mode));
    }

    // Phase 2: Intern parameter identities.
    let mut param_ids = Vec::with_capacity(params.len());
    for (idx, (p, kind, value_classifier, variance, mode)) in pending.iter().enumerate() {
        let data = TypeParameterData::new(owner.clone(), idx as u32, p.name.clone(), *kind)
            .with_optional_value_classifier(*value_classifier)
            .with_variance(*variance)
            .with_mode(*mode)
            .with_source(crate::diagnostic::SemanticSourceSpan::new(current_module.clone(), p.range));
        let param_id = store.intern_type_parameter(data);
        param_ids.push(param_id);
    }

    TypeFormationOutcome::Ready(GenericBinderHeader {
        owner,
        parameters: param_ids.into_boxed_slice(),
        parameter_kinds: pending.iter().map(|(_, kind, _, _, _)| *kind).collect::<Vec<_>>().into_boxed_slice(),
        parameter_variances: pending.iter().map(|(_, _, _, variance, _)| *variance).collect::<Vec<_>>().into_boxed_slice(),
        parameter_modes: pending.iter().map(|(_, _, _, _, mode)| *mode).collect::<Vec<_>>().into_boxed_slice(),
    })
}

#[allow(clippy::too_many_arguments)]
pub fn resolve_generic_signature(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    owner: TypeParameterOwner,
    binder_site: GenericBinderSite,
    params: &[GenericParameterSyntax],
    where_clause: Option<&WhereClauseSyntax>,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeFormationOutcome<GenericSignature> {
    let current_module = &site.module;
    let binders = scoped_ready_or_propagate!(resolve_generic_binder_header_with_context(
        store,
        site,
        owner.clone(),
        binder_site,
        params,
        where_clause,
        diagnostics,
        Some(declarations),
        Some(resolver),
    ));

    let mut param_map = std::collections::HashMap::new();
    for (p, &param_id) in params.iter().zip(binders.parameters.iter()) {
        let binding = type_level_binding_for_parameter(store, param_id);
        param_map.insert(p.name.clone(), binding);
    }
    let scoped_resolver = ScopedTypeResolver {
        parent: resolver,
        type_parameters: param_map,
    };

    let mut where_site = site.clone();
    if binder_site == GenericBinderSite::Trait && !binders.parameters.is_empty() {
        let arguments = binders
            .parameters
            .iter()
            .map(|&parameter| store.parameter_form(parameter))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        for context in &mut where_site.associated_type_contexts {
            if context.trait_ref.arguments.is_empty() {
                context.trait_ref.arguments = arguments.clone();
            }
        }
    }

    // Phase 3: Lower direct conformance bounds and extract specializations.
    // Inline binder bounds are syntax sugar for the same canonical constraints
    // represented by a `where` clause; no parallel constraint calculus exists.
    let mut constraints = Vec::new();
    let mut pending_specializations = Vec::new();

    // Match the canonical `where` lowering order: establish conformance
    // evidence first so later subtype bounds may name associated projections
    // justified by those conformances.
    for (parameter, &parameter_id) in params.iter().zip(binders.parameters.iter()) {
        if parameter.bounds.is_empty() {
            continue;
        }
        if store.type_parameter(parameter_id).kind != KindId::TYPE {
            diagnostics.push(SemanticDiagnostic::error_in(
                current_module.clone(),
                DiagnosticCode::KindExpectedType,
                "inline generic bounds require a proper Type parameter",
                parameter.range,
            ));
            return TypeFormationOutcome::Invalid(TypeFormationInvalid::GenericConstraintOperandNotType);
        }
        let subject = store.parameter_form(parameter_id);
        for bound in &parameter.bounds {
            let GenericParameterBoundSyntax::Conforms { bounds, .. } = bound else {
                continue;
            };
            for trait_bound in bounds {
                let trait_res = resolve_trait_ref_for_conformance(store, declarations, &scoped_resolver, &where_site, &trait_bound.trait_type, diagnostics);
                let trait_ref = scoped_ready_or_propagate!(trait_res);
                constraints.push(GenericConstraint::Conforms {
                    subject: TypeTerm::Canonical(subject),
                    trait_ref: trait_ref.clone(),
                });
                for spec in &trait_bound.associated_specializations {
                    pending_specializations.push((subject, trait_ref.clone(), spec));
                }
            }
        }
    }

    if !constraints.is_empty() {
        let empty_surfaces = crate::traits::TraitSurfaceTable::new();
        let trait_surfaces = where_site.trait_surfaces.as_deref().unwrap_or(&empty_surfaces);
        if let Ok(local_evidence) = crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&constraints, owner.clone(), trait_surfaces) {
            let combined = match site.generic_evidence.as_ref() {
                Some(parent) => parent.try_compose(&local_evidence, trait_surfaces).unwrap_or(local_evidence),
                None => local_evidence,
            };
            where_site.generic_evidence = Some(combined);
        }
    }

    for (parameter, &parameter_id) in params.iter().zip(binders.parameters.iter()) {
        // Only bounded binders need a type form. The conformance loop above
        // already rejected every bounded non-Type binder, so this never
        // reaches `parameter_form` with a row-kinded parameter.
        if parameter.bounds.is_empty() {
            continue;
        }
        let subject = store.parameter_form(parameter_id);
        for bound in &parameter.bounds {
            let GenericParameterBoundSyntax::Subtype { upper, .. } = bound else {
                continue;
            };
            let upper_res = resolve_type_form(store, declarations, &scoped_resolver, &where_site, upper, diagnostics);
            let upper_ty = scoped_ready_or_propagate!(upper_res);
            if store.kind_of(upper_ty) != KindId::TYPE {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::KindExpectedType,
                    "inline subtype bound must name a proper type",
                    upper.range,
                ));
                return TypeFormationOutcome::Invalid(TypeFormationInvalid::GenericConstraintOperandNotType);
            }
            constraints.push(GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(subject),
                upper: TypeTerm::Canonical(upper_ty),
            });
        }
    }

    if let Some(clause) = where_clause {
        for c in &clause.constraints {
            if let GenericConstraintSyntax::Conforms { subject, bounds, range: _ } = c {
                let s_res = resolve_type_form(store, declarations, &scoped_resolver, &where_site, subject, diagnostics);
                let s_ty = scoped_ready_or_propagate!(s_res);
                if store.kind_of(s_ty) != KindId::TYPE {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::KindExpectedType,
                        "generic conformance subject must be a proper type",
                        subject.range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::GenericConstraintOperandNotType);
                }
                for bound in bounds {
                    let trait_res = resolve_trait_ref_for_conformance(store, declarations, &scoped_resolver, &where_site, &bound.trait_type, diagnostics);
                    let trait_ref = scoped_ready_or_propagate!(trait_res);
                    constraints.push(GenericConstraint::Conforms {
                        subject: TypeTerm::Canonical(s_ty),
                        trait_ref: trait_ref.clone(),
                    });
                    for spec in &bound.associated_specializations {
                        pending_specializations.push((s_ty, trait_ref.clone(), spec));
                    }
                }
                let empty_surfaces = crate::traits::TraitSurfaceTable::new();
                let trait_surfaces = where_site.trait_surfaces.as_deref().unwrap_or(&empty_surfaces);
                if let Ok(local_evidence) =
                    crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&constraints, owner.clone(), trait_surfaces)
                {
                    let combined = match site.generic_evidence.as_ref() {
                        Some(parent) => parent.try_compose(&local_evidence, trait_surfaces).unwrap_or(local_evidence),
                        None => local_evidence,
                    };
                    where_site.generic_evidence = Some(combined);
                }
            }
        }
        for c in &clause.constraints {
            match c {
                GenericConstraintSyntax::Subtype { lower, upper, range: _ } => {
                    let l_res = resolve_type_form(store, declarations, &scoped_resolver, &where_site, lower, diagnostics);
                    let u_res = resolve_type_form(store, declarations, &scoped_resolver, &where_site, upper, diagnostics);
                    let l_ty = scoped_ready_or_propagate!(l_res);
                    if store.kind_of(l_ty) != KindId::TYPE {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::KindExpectedType,
                            "generic constraint operand must be a proper type",
                            lower.range,
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::GenericConstraintOperandNotType);
                    }
                    let u_ty = scoped_ready_or_propagate!(u_res);
                    if store.kind_of(u_ty) != KindId::TYPE {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::KindExpectedType,
                            "generic constraint operand must be a proper type",
                            upper.range,
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::GenericConstraintOperandNotType);
                    }
                    constraints.push(GenericConstraint::Subtype {
                        lower: TypeTerm::Canonical(l_ty),
                        upper: TypeTerm::Canonical(u_ty),
                    });
                }
                GenericConstraintSyntax::Equivalent { left, right, range: _ } => {
                    let l_res = resolve_type_form(store, declarations, &scoped_resolver, &where_site, left, diagnostics);
                    let r_res = resolve_type_form(store, declarations, &scoped_resolver, &where_site, right, diagnostics);
                    let l_ty = scoped_ready_or_propagate!(l_res);
                    if store.kind_of(l_ty) != KindId::TYPE {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::KindExpectedType,
                            "generic constraint operand must be a proper type",
                            left.range,
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::GenericConstraintOperandNotType);
                    }
                    let r_ty = scoped_ready_or_propagate!(r_res);
                    if store.kind_of(r_ty) != KindId::TYPE {
                        diagnostics.push(SemanticDiagnostic::error_in(
                            current_module.clone(),
                            DiagnosticCode::KindExpectedType,
                            "generic constraint operand must be a proper type",
                            right.range,
                        ));
                        return TypeFormationOutcome::Invalid(TypeFormationInvalid::GenericConstraintOperandNotType);
                    }
                    let left_term = TypeTerm::Canonical(l_ty);
                    let right_term = TypeTerm::Canonical(r_ty);
                    let (left, right) = if portable_term_cmp(store, &left_term, &right_term).is_le() {
                        (left_term, right_term)
                    } else {
                        (right_term, left_term)
                    };
                    constraints.push(GenericConstraint::Equivalent { left, right });
                }
                GenericConstraintSyntax::Conforms { .. } | GenericConstraintSyntax::KindFact { .. } => {}
                GenericConstraintSyntax::Invalid { message, range } => {
                    diagnostics.push(SemanticDiagnostic::error_in(
                        current_module.clone(),
                        DiagnosticCode::AnnotationUnresolved,
                        message.clone(),
                        *range,
                    ));
                    return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
                }
            }
        }
    }

    // Phase 4: Elaborate associated specializations into canonical Equivalent constraints
    for (s_ty, trait_ref, spec) in pending_specializations {
        let val_res = resolve_type_form(store, declarations, &scoped_resolver, &where_site, &spec.value, diagnostics);
        let val_ty = scoped_ready_or_propagate!(val_res);
        let req_id = resolver
            .resolve_associated_type_requirement(&trait_ref.declaration, &spec.name)
            .unwrap_or_else(|| AssociatedTypeRequirementId::new(trait_ref.declaration.clone(), 0));
        let proj_ty = store.associated_projection(s_ty, trait_ref, req_id);
        let left_term = TypeTerm::Canonical(proj_ty);
        let right_term = TypeTerm::Canonical(val_ty);
        let (left, right) = if portable_term_cmp(store, &left_term, &right_term).is_le() {
            (left_term, right_term)
        } else {
            (right_term, left_term)
        };
        constraints.push(GenericConstraint::Equivalent { left, right });
    }

    // Phase 5: Canonical sort and deduplication. The order must not follow native
    // TypeIds: a resumed session's arena allocates the same types in another order
    // than a cold one, and the published signature has to be the same either way.
    constraints.sort_by(|a, b| portable_constraint_cmp(store, a, b));
    constraints.dedup();

    let constraint_shapes = constraints
        .iter()
        .map(|constraint| generic_constraint_shape(store, constraint))
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let signature = GenericSignature::with_constraints(owner, binders.parameters.clone(), constraints.into_boxed_slice())
        .with_parameter_metadata(binders.parameter_kinds.clone(), binders.parameter_variances.clone())
        .with_parameter_modes(binders.parameter_modes.clone())
        .with_constraint_shapes(constraint_shapes);
    let signature = signature.with_parameter_kind_shapes(
        binders
            .parameter_kinds
            .iter()
            .map(|kind| store.format_kind(*kind).into_boxed_str())
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    assert!(
        binders.matches_signature(&signature),
        "generic signature must complete its published binder header"
    );
    if let Err(error) = signature.validate_publishable(store) {
        diagnostics.push(SemanticDiagnostic::error_in(
            current_module.clone(),
            DiagnosticCode::AnnotationUnresolved,
            format!("generic signature is not publishable: {error:?}"),
            params.first().map_or(telos_common::range::SourceRange::default(), |parameter| parameter.range),
        ));
        return TypeFormationOutcome::Invalid(TypeFormationInvalid::Syntax);
    }
    TypeFormationOutcome::Ready(signature)
}

/// Resolves an AST [`TypeAnnotation`] into semantic [`TypeKnowledge`] representing a proper value type.
pub fn resolve_type_annotation(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    annotation: &TypeAnnotation,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeKnowledge {
    resolve_type_annotation_form(store, declarations, resolver, site, annotation, true, diagnostics)
}

/// Resolves an AST [`TypeAnnotation`] used as an explicit generic argument
/// into semantic [`TypeKnowledge`] of any kind.
///
/// Unlike [`resolve_type_annotation`], an unsaturated constructor such as
/// `Dual` is admitted here: whether its kind fits is decided against the
/// callee binder the argument is applied to, which is not known yet.
pub fn resolve_type_argument_annotation(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    annotation: &TypeAnnotation,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeKnowledge {
    resolve_type_annotation_form(store, declarations, resolver, site, annotation, false, diagnostics)
}

/// The representation kind alone cannot distinguish a symbolic static
/// value binder from a proper type binder: both may carry KindId::TYPE.
fn is_value_parameter_form(store: &TypeStore, form: TypeId) -> bool {
    matches!(
        store.get(form),
        TypeData::Parameter(parameter) if store.type_parameter(*parameter).value_classifier.is_some()
    )
}

fn is_proper_annotation_form(store: &TypeStore, form: TypeId) -> bool {
    store.kind_of(form) == KindId::TYPE && !is_value_parameter_form(store, form)
}

fn resolve_type_annotation_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    annotation: &TypeAnnotation,
    require_proper: bool,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> TypeKnowledge {
    let current_module = &site.module;
    let form_res = resolve_type_form(store, declarations, resolver, site, annotation, diagnostics);
    match form_res {
        TypeFormResolution::Ready(ty) => {
            if require_proper && is_value_parameter_form(store, ty) {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::KindExpectedType,
                    "static value parameter cannot be used directly as a proper type",
                    annotation.range,
                ));
                TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)
            } else if require_proper && store.kind_of(ty) != KindId::TYPE {
                diagnostics.push(SemanticDiagnostic::error_in(
                    current_module.clone(),
                    DiagnosticCode::AnnotationUnsaturatedConstructor,
                    "type constructor requires type arguments and cannot be used directly as a value type",
                    annotation.range,
                ));
                TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause)
            } else {
                TypeKnowledge::assumed(ty, EvidenceOrigin::DeveloperAnnotation).with_range(annotation.range)
            }
        }
        TypeFormResolution::Dynamic => TypeKnowledge::Dynamic(DynamicReason::ExplicitEscape),
        TypeFormResolution::Unresolved(TypeFormationUnresolved::Name(name)) => TypeKnowledge::Unknown(UnknownReason::UnresolvedName(name)),
        TypeFormResolution::Unresolved(TypeFormationUnresolved::SelfOutsideOwner) => TypeKnowledge::Unknown(UnknownReason::UnresolvedName("Self".into())),
        TypeFormResolution::Unresolved(TypeFormationUnresolved::ComputedStaticKey(use_id)) => {
            TypeKnowledge::Unknown(UnknownReason::UnresolvedName(format!("computed Record key {}", use_id.ordinal).into()))
        }
        TypeFormResolution::Invalid(_) | TypeFormResolution::Missing(_) => TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause),
        TypeFormResolution::Blocked(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBlocked),
        TypeFormResolution::Cancelled => TypeKnowledge::Unknown(UnknownReason::InferenceCancelled),
        TypeFormResolution::BudgetExceeded(_) => TypeKnowledge::Unknown(UnknownReason::InferenceBudgetExceeded),
        TypeFormResolution::InternalFailure(_) => TypeKnowledge::Unknown(UnknownReason::SuppressedByInvalidCause),
    }
}

#[cfg(test)]
mod declared_protocol_rest_tests {
    use super::*;
    use crate::types::row::EffectiveSurfaceRoute;
    use telos_common::selector::SurfaceRestDomain;
    use telos_type_meta::declaration::RestValueKindRef;

    fn param(label: Option<&str>, rest_mode: RestMode) -> ParameterDef {
        ParameterDef {
            attributes: vec![],
            name: "value".into(),
            name_range: None,
            label: label.map(str::to_owned),
            label_range: None,
            rest_mode,
            annotation: None,
            range: (0..0).into(),
        }
    }

    fn method(name: &str, params: Vec<ParameterDef>, optional: bool) -> ProtocolMember {
        ProtocolMember {
            optional,
            optional_range: None,
            is_final: false,
            final_range: None,
            kind: ProtocolMemberKind::Method {
                name: name.into(),
                name_range: (0..0).into(),
                generic_parameters: vec![],
                params,
                return_annotation: None,
                where_clause: None,
            },
            range: (0..0).into(),
        }
    }

    #[test]
    fn authored_protocol_rest_preserves_all_capture_layouts_and_exact_shadowing() {
        let mut store = TypeStore::new();
        let declarations = DeclarationTypeTable::new();
        let resolver = SimpleTypeResolver::new();
        let site = TypeFormationSite::module(ModuleId::universe_root());
        let mut diagnostics = vec![];
        let members = [
            method("pos", vec![param(None, RestMode::Positional)], false),
            method("lab", vec![param(None, RestMode::Labeled)], false),
            method(
                "split",
                vec![
                    param(None, RestMode::None),
                    param(None, RestMode::Positional),
                    param(Some("mode"), RestMode::None),
                    param(None, RestMode::Labeled),
                ],
                false,
            ),
            method("complete", vec![param(None, RestMode::Complete)], false),
            method("pos", vec![], true),
        ];
        let TypeFormResolution::Ready(ty) = resolve_protocol_type_form(
            &mut store,
            &declarations,
            &resolver,
            &site,
            &[],
            &members,
            &telos_ast::ast::ProtocolTail::Closed,
            (0..0).into(),
            &mut diagnostics,
        ) else {
            panic!("{diagnostics:?}")
        };
        assert!(diagnostics.is_empty());
        let TypeData::Surface(row_id) = store.get(ty) else {
            panic!("expected surface")
        };
        let row = store.surface_row(*row_id);
        assert_eq!(row.entries.len(), 1);
        assert_eq!(row.rest_entries.len(), 4);
        for (selector, modes) in [
            ("pos(_)", vec![RestMode::Positional]),
            ("lab(option)", vec![RestMode::Labeled]),
            (
                "split(_,_,mode,option)",
                vec![RestMode::None, RestMode::Positional, RestMode::None, RestMode::Labeled],
            ),
            ("complete(_,option)", vec![RestMode::Complete]),
        ] {
            let selector = Selector::try_decode_exact(selector).unwrap();
            let EffectiveSurfaceRoute::Declared(entry) = row.effective_route(&selector) else {
                panic!("missing {selector:?}")
            };
            assert!(matches!(entry.domain, SurfaceRestDomain::Declared(_)));
            let TypeData::Callable(signature) = store.get(entry.arms[0].signature) else {
                panic!("expected callable")
            };
            assert_eq!(signature.parameters.iter().map(|p| p.rest).collect::<Vec<_>>(), modes);
            for param in signature.parameters.iter() {
                assert_eq!(param.rest_value, (param.rest != RestMode::None).then_some(RestValueKindRef::Unconstrained));
            }
        }
        assert!(matches!(row.effective_route(&Selector::try_decode_exact("pos()").unwrap()), EffectiveSurfaceRoute::Exact(entry) if entry.optional));
        assert!(matches!(
            row.effective_route(&Selector::try_decode_exact("pos(option)").unwrap()),
            EffectiveSurfaceRoute::Absent
        ));
    }

    #[test]
    fn authored_protocol_rest_rejects_overlaps_and_malformed_formal_layouts() {
        let mut store = TypeStore::new();
        let declarations = DeclarationTypeTable::new();
        let resolver = SimpleTypeResolver::new();
        let site = TypeFormationSite::module(ModuleId::universe_root());
        for members in [
            vec![
                method("r", vec![param(None, RestMode::Positional)], false),
                method("r", vec![param(None, RestMode::Complete)], false),
            ],
            vec![method("r", vec![param(None, RestMode::Positional), param(None, RestMode::None)], false)],
            vec![method("r", vec![param(Some("bad"), RestMode::Labeled)], false)],
        ] {
            let mut diagnostics = vec![];
            let result = resolve_protocol_type_form(
                &mut store,
                &declarations,
                &resolver,
                &site,
                &[],
                &members,
                &telos_ast::ast::ProtocolTail::Closed,
                (0..0).into(),
                &mut diagnostics,
            );
            assert!(matches!(result, TypeFormResolution::Invalid(_)));
            assert!(!diagnostics.is_empty());
        }
    }
}
