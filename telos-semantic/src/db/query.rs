//! Semantic database high-level query execution and caching (Spec 04.5 / Wave 5).

use crate::advisory::{AdvisoryCallableSummary, AdvisoryModuleProduct};
use crate::checker::analysis::{CallableAnalysis, CallableAnalysisStatus};
use crate::db::budget::{CancellationToken, QueryBudget};
use crate::db::key::{EffectiveWitnessRouteKey, InputFingerprint, ProductFingerprint, QueryKey};
use crate::db::product::{DeclarationSurfaceProduct, EffectiveWitnessRouteProduct};
use crate::db::state::{QueryOutcome, QueryState};
use crate::db::{DependencyEdge, SemanticDb, SemanticProduct};
use crate::declarations::{DeclarationTypeTable, TypeDeclarationShell};
use crate::diagnostic::SemanticDiagnostic;
use crate::dispatch::SurfaceDispatchResolver;
use crate::hierarchy_product::HierarchyEdgeProduct;
use crate::identity::{CallableId, DeclarationId, FieldId, ModuleId, TypeId};
use crate::module_product::ResolvedImportsProduct;
use crate::signature::{CallableSemanticSignature, FieldSemanticSignature};
use crate::source::ParsedModuleUnit;
use crate::source_index::{CallableSourceAttachment, ModuleSourceIndex};
use crate::surface::DeclarationSurface;
use crate::types::annotation::TypeResolver;
use crate::types::outcome::{BlockReason, DiscoveryControl, DiscoveryStop};
use crate::types::relation::TypeHierarchy;
use crate::types::store::TypeStore;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hash;
use std::sync::Arc;
use std::time::Instant;
use telos_ast::ast::{ClassDef, Statement};
use telos_common::range::SourceRange;
use telos_modules::interface::{InterfaceBuilder, LinkedModuleInterface, UnlinkedModuleInterface};
use telos_modules::linker::LinkedProgram;
use telos_type_meta::stable_hash::StableHasher;

/// Borrowed formal inputs used when a query must evaluate a missing prerequisite.
///
/// This view owns no workspace state and constructs no parallel resolver, linker,
/// or type store. It only exposes the current session inputs to prerequisite
/// helpers.
#[derive(Clone, Copy)]
pub struct FormalQueryInputs<'a> {
    /// Canonical source-local behavior surfaces retained by the workspace.
    pub module_behaviors: Option<&'a BTreeMap<ModuleId, Arc<crate::module_functions::ModuleBehaviorSurface>>>,
    pub static_values: &'a crate::static_value::StaticValueStore,
    /// Immutable imported/canonical static constants whose checked authority
    /// is available without a reusable per-constant DB query root.
    pub imported_static_constants: Option<&'a crate::static_constant::StaticConstantTable>,
    pub sources: &'a BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
    pub source_resolution_input: InputFingerprint,
    pub linked_component_product: ProductFingerprint,
    pub linked: &'a LinkedProgram,
    pub topology: &'a telos_modules::topology::ModuleTopology,
    pub import_products: &'a BTreeMap<telos_modules::identity::ImportSiteId, Arc<telos_modules::resolver::ImportResolutionProduct>>,
    pub hierarchy: &'a dyn TypeHierarchy,
    pub base_resolver: &'a dyn TypeResolver,
    pub declarations: &'a DeclarationTypeTable,
    pub type_aliases: &'a crate::type_alias::TypeAliasTable,
    pub field_signatures: Option<&'a crate::signature::FieldSignatureTable>,
    pub field_lifecycle: Option<&'a crate::checker::field_lifecycle::FieldLifecycleTable>,
    pub constructor_initializations: Option<&'a crate::signature::ConstructorInitializationTable>,
    pub callable_signatures: Option<&'a crate::signature::CallableSignatureTable>,
    pub data_semantics: Option<&'a crate::data_semantics::DataSemanticTable>,
    pub enum_semantics: Option<&'a crate::enum_semantics::EnumSemanticTable>,
    pub associated_families: Option<&'a crate::associated::AssociatedFamilyTable>,
    pub type_member_declarations:
        Option<&'a crate::parent_map::ParentMap<crate::types::type_member::TypeMemberDeclarationId, Arc<crate::db::product::TypeMemberDeclarationProduct>>>,
    pub conformance_semantics: Option<&'a crate::trait_dispatch::ConformanceSemanticView<'a>>,
    /// Checked module value facts used by the ordinary callable body checker.
    pub module_values: Option<crate::module_bindings::ModuleValueEnvironment<'a>>,
    pub semantic_linked: Option<&'a telos_modules::linker::SemanticLinkedProgram>,
}

pub struct HierarchyEdgeQueryInputs<'a> {
    pub linked_interface: Arc<LinkedModuleInterface>,
    pub resolver: &'a dyn TypeResolver,
    pub linked: &'a LinkedProgram,
    pub declarations: &'a DeclarationTypeTable,
    pub import_products: &'a BTreeMap<telos_modules::identity::ImportSiteId, Arc<telos_modules::resolver::ImportResolutionProduct>>,
    pub store: Option<&'a TypeStore>,
    /// Hierarchy published before this query, consulted for the inheritance
    /// policy of a superclass whose edge this database does not own (for
    /// example a source-free imported Universe class).
    pub hierarchy: Option<&'a dyn TypeHierarchy>,
}

pub struct SignatureQueryInputs<'a> {
    pub store: &'a mut TypeStore,
    pub hierarchy: &'a dyn TypeHierarchy,
    pub resolver: &'a dyn TypeResolver,
    /// Owner-relative computed Record-key facts prepared by the session demand
    /// driver before this signature query forms any canonical rows.
    pub record_key_projections: Option<&'a crate::static_key::ProjectedRecordKeySet<'a>>,
    pub declarations: &'a DeclarationTypeTable,
    pub linked: Option<&'a LinkedProgram>,
    pub type_aliases: Option<&'a crate::type_alias::TypeAliasTable>,
    pub import_products: Option<&'a BTreeMap<telos_modules::identity::ImportSiteId, Arc<telos_modules::resolver::ImportResolutionProduct>>>,
    /// Published trait surfaces, so `any Tr` annotations in the signature are
    /// checked for dispatchability. `None` skips the check (and the
    /// `TraitSurface` dependency it would record).
    pub trait_surfaces: Option<&'a crate::traits::TraitSurfaceTable>,
}

/// Canonical tables made available while inferring a stored property's type
/// from its declaration initializer.
pub struct FieldInitializerInferenceContext<'a> {
    /// Canonical field products visible while checking the initializer.
    pub field_signatures: &'a crate::signature::FieldSignatureTable,
    /// Canonical callable products visible while checking the initializer.
    pub callable_signatures: &'a crate::signature::CallableSignatureTable,
    /// Canonical construction paths visible to callable initializer expressions.
    pub constructor_initializations: &'a crate::signature::ConstructorInitializationTable,
    /// Canonical data and enum products used by constructor expressions.
    pub data_semantics: &'a crate::data_semantics::DataSemanticTable,
    pub enum_semantics: &'a crate::enum_semantics::EnumSemanticTable,
    /// Canonical associated families used to resolve constructor selectors.
    pub associated_families: &'a crate::associated::AssociatedFamilyTable,
    /// Current formal dispatch surface used by callable initializer expressions.
    pub dispatch: &'a crate::dispatch::SurfaceDispatchResolver,
    /// Members of the initializer dependency SCC being kept unknown. Edges
    /// within this set are intentionally not recorded in the query graph, so
    /// cyclic type inference does not create query dependency cycles.
    pub cyclic_fields: Option<&'a BTreeSet<FieldId>>,
}

/// Full inputs for field-signature queries, with initializer inference enabled
/// only when the current session can supply its canonical field and callable
/// tables. Existing annotation-only callers can continue passing
/// [`SignatureQueryInputs`] directly.
pub struct FieldSignatureQueryInputs<'a> {
    /// Ordinary source and type-resolution inputs for the query.
    pub signature: SignatureQueryInputs<'a>,
    /// Canonical tables enabling initializer-based inference, when available.
    pub initializer_inference: Option<FieldInitializerInferenceContext<'a>>,
}

impl<'a> From<SignatureQueryInputs<'a>> for FieldSignatureQueryInputs<'a> {
    fn from(signature: SignatureQueryInputs<'a>) -> Self {
        Self {
            signature,
            initializer_inference: None,
        }
    }
}

fn signature_projection_resolver<'a>(
    resolver: &'a dyn TypeResolver,
    projections: Option<&'a crate::static_key::ProjectedRecordKeySet<'a>>,
    owner: &QueryKey,
) -> Result<Option<crate::types::annotation::ProjectedRecordKeyResolver<'a>>, String> {
    let Some(projections) = projections else {
        return Ok(None);
    };
    if projections.owner() != owner {
        return Err(format!(
            "computed Record-key projections belong to {:?}, expected {owner:?}",
            projections.owner()
        ));
    }
    Ok(Some(crate::types::annotation::ProjectedRecordKeyResolver { parent: resolver, projections }))
}

fn require_current_projection_dependencies(db: &SemanticDb, projections: &crate::static_key::ProjectedRecordKeySet<'_>) -> QueryOutcome<()> {
    for dependency in projections.dependencies() {
        let key = semantic_dependency_query_key(&dependency);
        if !db.is_dependency_current(&key) {
            return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
        }
    }
    QueryOutcome::Ready(())
}

/// Translates a checker dependency subject into its exact database query key.
/// This projection does not acquire a product fingerprint or prove currentness.
///
/// Architecture: `docs/spec/arch/semantic/queries/dependency-observation.md`.
pub(crate) fn semantic_dependency_query_key(dependency: &crate::checker::analysis::SemanticDependency) -> QueryKey {
    match dependency {
        crate::checker::analysis::SemanticDependency::DeclarationShell(declaration) => QueryKey::DeclarationShell(declaration.clone()),
        crate::checker::analysis::SemanticDependency::TraitHeader(declaration) => QueryKey::TraitHeader(declaration.clone()),
        crate::checker::analysis::SemanticDependency::CallableDeclarationContract(callable) => QueryKey::CallableDeclarationContract(callable.clone()),
        crate::checker::analysis::SemanticDependency::CallableSignature(callable) => QueryKey::CallableSignature(callable.clone()),
        crate::checker::analysis::SemanticDependency::FieldSignature(field) => QueryKey::FieldSignature(field.clone()),
        crate::checker::analysis::SemanticDependency::ConstructorInitialization(owner) => QueryKey::ConstructorInitialization(owner.clone()),
        crate::checker::analysis::SemanticDependency::DeclarationSurface(declaration) => QueryKey::DeclarationSurface(declaration.clone()),
        crate::checker::analysis::SemanticDependency::TraitSurface(declaration) => QueryKey::TraitSurface(declaration.clone()),
        crate::checker::analysis::SemanticDependency::ConformanceDispatch(impl_id) => QueryKey::ConformanceDispatch(impl_id.clone()),
        crate::checker::analysis::SemanticDependency::TraitDispatchBucket(bucket) => QueryKey::TraitDispatchBucket(bucket.clone()),
        crate::checker::analysis::SemanticDependency::GenericConformance(key) => QueryKey::GenericConformance(key.clone()),
        crate::checker::analysis::SemanticDependency::HierarchyEdge(declaration) => QueryKey::HierarchyEdge(declaration.clone()),
        crate::checker::analysis::SemanticDependency::LinkedInterface(module) => QueryKey::LinkedInterface(module.clone()),
        crate::checker::analysis::SemanticDependency::DataDeclaration(declaration) => QueryKey::DataDeclaration(declaration.clone()),
        crate::checker::analysis::SemanticDependency::EnumDeclaration(declaration) => QueryKey::EnumDeclaration(declaration.clone()),
        crate::checker::analysis::SemanticDependency::AssociatedSurface(declaration) => QueryKey::AssociatedSurface(declaration.clone()),
        crate::checker::analysis::SemanticDependency::TypeMemberDeclaration(declaration) => QueryKey::TypeMemberDeclaration(declaration.clone()),
        crate::checker::analysis::SemanticDependency::StaticDomainCaseCatalog(domain) => QueryKey::StaticDomainCaseCatalog(domain.clone()),
        crate::checker::analysis::SemanticDependency::StaticCaseSignature(case) => QueryKey::StaticCaseSignature(case.clone()),
        crate::checker::analysis::SemanticDependency::StaticDefinition(declaration) => QueryKey::StaticDefinition(declaration.clone()),
        crate::checker::analysis::SemanticDependency::ResolvedImport(site) => QueryKey::ResolvedImport(site.clone()),
        crate::checker::analysis::SemanticDependency::LinkedName(module, name) => QueryKey::LinkedName(module.clone(), name.clone()),
        crate::checker::analysis::SemanticDependency::PublicExport(module, name) => QueryKey::PublicExport(module.clone(), name.clone()),
        crate::checker::analysis::SemanticDependency::ModuleStaticBindingCatalog(module) => QueryKey::ModuleStaticBindingCatalog(module.clone()),
        crate::checker::analysis::SemanticDependency::ModuleStaticBindings(module) => QueryKey::ModuleStaticBindings(module.clone()),
        crate::checker::analysis::SemanticDependency::StaticConstant(id) => QueryKey::StaticConstant(id.clone()),
        crate::checker::analysis::SemanticDependency::ModuleBehaviorCatalog(module) => QueryKey::ModuleBehaviorCatalog(module.clone()),
        crate::checker::analysis::SemanticDependency::ModuleBehaviorRoute(module, selector) => QueryKey::ModuleBehaviorRoute(module.clone(), selector.clone()),
    }
}

fn semantic_dependency_from_query_key(key: &QueryKey) -> Option<crate::checker::analysis::SemanticDependency> {
    match key {
        QueryKey::DeclarationShell(declaration) => Some(crate::checker::analysis::SemanticDependency::DeclarationShell(declaration.clone())),
        QueryKey::TraitHeader(declaration) => Some(crate::checker::analysis::SemanticDependency::TraitHeader(declaration.clone())),
        QueryKey::CallableDeclarationContract(callable) => Some(crate::checker::analysis::SemanticDependency::CallableDeclarationContract(callable.clone())),
        QueryKey::CallableSignature(callable) => Some(crate::checker::analysis::SemanticDependency::CallableSignature(callable.clone())),
        QueryKey::FieldSignature(field) => Some(crate::checker::analysis::SemanticDependency::FieldSignature(field.clone())),
        QueryKey::ConstructorInitialization(owner) => Some(crate::checker::analysis::SemanticDependency::ConstructorInitialization(owner.clone())),
        QueryKey::DeclarationSurface(declaration) => Some(crate::checker::analysis::SemanticDependency::DeclarationSurface(declaration.clone())),
        QueryKey::TraitSurface(declaration) => Some(crate::checker::analysis::SemanticDependency::TraitSurface(declaration.clone())),
        QueryKey::ConformanceDispatch(impl_id) => Some(crate::checker::analysis::SemanticDependency::ConformanceDispatch(impl_id.clone())),
        QueryKey::TraitDispatchBucket(bucket) => Some(crate::checker::analysis::SemanticDependency::TraitDispatchBucket(bucket.clone())),
        QueryKey::GenericConformance(key) => Some(crate::checker::analysis::SemanticDependency::GenericConformance(key.clone())),
        QueryKey::HierarchyEdge(declaration) => Some(crate::checker::analysis::SemanticDependency::HierarchyEdge(declaration.clone())),
        QueryKey::LinkedInterface(module) => Some(crate::checker::analysis::SemanticDependency::LinkedInterface(module.clone())),
        QueryKey::DataDeclaration(declaration) => Some(crate::checker::analysis::SemanticDependency::DataDeclaration(declaration.clone())),
        QueryKey::EnumDeclaration(declaration) => Some(crate::checker::analysis::SemanticDependency::EnumDeclaration(declaration.clone())),
        QueryKey::AssociatedSurface(declaration) => Some(crate::checker::analysis::SemanticDependency::AssociatedSurface(declaration.clone())),
        QueryKey::TypeMemberDeclaration(declaration) => Some(crate::checker::analysis::SemanticDependency::TypeMemberDeclaration(declaration.clone())),
        QueryKey::StaticDomainCaseCatalog(domain) => Some(crate::checker::analysis::SemanticDependency::StaticDomainCaseCatalog(domain.clone())),
        QueryKey::StaticCaseSignature(case) => Some(crate::checker::analysis::SemanticDependency::StaticCaseSignature(case.clone())),
        QueryKey::StaticDefinition(declaration) => Some(crate::checker::analysis::SemanticDependency::StaticDefinition(declaration.clone())),
        QueryKey::ResolvedImport(site) => Some(crate::checker::analysis::SemanticDependency::ResolvedImport(site.clone())),
        QueryKey::LinkedName(module, name) => Some(crate::checker::analysis::SemanticDependency::LinkedName(module.clone(), name.clone())),
        QueryKey::PublicExport(module, name) => Some(crate::checker::analysis::SemanticDependency::PublicExport(module.clone(), name.clone())),
        QueryKey::ModuleBehaviorCatalog(module) => Some(crate::checker::analysis::SemanticDependency::ModuleBehaviorCatalog(module.clone())),
        QueryKey::ModuleBehaviorRoute(module, selector) => Some(crate::checker::analysis::SemanticDependency::ModuleBehaviorRoute(
            module.clone(),
            selector.clone(),
        )),
        QueryKey::ModuleStaticBindingCatalog(module) => Some(crate::checker::analysis::SemanticDependency::ModuleStaticBindingCatalog(module.clone())),
        QueryKey::ModuleStaticBindings(module) => Some(crate::checker::analysis::SemanticDependency::ModuleStaticBindings(module.clone())),
        QueryKey::StaticConstant(id) => Some(crate::checker::analysis::SemanticDependency::StaticConstant(id.clone())),
        _ => None,
    }
}

fn immutable_canonical_terminal_failure(db: &SemanticDb, key: &QueryKey, attempted: &str) -> String {
    format!(
        "immutable canonical query {key:?} cannot record local {attempted}; canonical input fingerprint {:?}, canonical product fingerprint {:?}",
        db.canonical_query_input_fingerprint(key),
        db.canonical_query_product_fingerprint(key),
    )
}

fn canonical_query_reuse_failure<T>(db: &SemanticDb, key: &QueryKey, input_fingerprint: InputFingerprint, expected_product: &str) -> Option<QueryOutcome<T>> {
    if !db.is_canonical_query(key) {
        return None;
    }
    Some(QueryOutcome::Failed(format!(
        "immutable canonical query {key:?} could not satisfy {expected_product} reuse: requested input fingerprint {input_fingerprint:?}, canonical input fingerprint {:?}, canonical product fingerprint {:?}; canonical query roots cannot be recomputed locally",
        db.canonical_query_input_fingerprint(key),
        db.canonical_query_product_fingerprint(key),
    )))
}

enum QueryFailureCause {
    Failure(String),
    Publication(crate::db::LivePublicationError),
}

impl From<String> for QueryFailureCause {
    fn from(value: String) -> Self {
        Self::Failure(value)
    }
}

impl From<&str> for QueryFailureCause {
    fn from(value: &str) -> Self {
        Self::Failure(value.to_owned())
    }
}

impl From<crate::db::LivePublicationError> for QueryFailureCause {
    fn from(value: crate::db::LivePublicationError) -> Self {
        Self::Publication(value)
    }
}

/// Maps structured stale publication errors to suppressed dependency;
/// immutable roots never acquire local terminal states through this helper.
fn query_failure<T>(db: &mut SemanticDb, key: QueryKey, failure: impl Into<QueryFailureCause>) -> QueryOutcome<T> {
    let failure = match failure.into() {
        QueryFailureCause::Publication(
            error @ (crate::db::LivePublicationError::StaleObservation { .. } | crate::db::LivePublicationError::StaleRevision { .. }),
        ) => {
            if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                eprintln!("query publication deferred: {key:?}: {error:?}");
            }
            return query_blocked(db, key, BlockReason::SuppressedDependency);
        }
        QueryFailureCause::Publication(error) => error.to_string(),
        QueryFailureCause::Failure(failure) => failure,
    };
    if db.is_canonical_query(&key) {
        return QueryOutcome::Failed(format!(
            "{}; original failure: {failure}",
            immutable_canonical_terminal_failure(db, &key, "failure state")
        ));
    }
    let revision = db.revision();
    db.set_state(
        key,
        QueryState::Failed {
            revision,
            failure: failure.clone(),
        },
    );
    QueryOutcome::Failed(failure)
}

/// Records non-ready local state without installing a new observed frontier.
/// A provider retaining exact wake-up evidence uses observed blocked publication.
#[allow(dead_code)]
fn query_blocked<T>(db: &mut SemanticDb, key: QueryKey, reason: BlockReason) -> QueryOutcome<T> {
    if db.is_canonical_query(&key) {
        return QueryOutcome::Failed(format!(
            "{}; original block reason: {reason:?}",
            immutable_canonical_terminal_failure(db, &key, "blocked state")
        ));
    }
    let revision = db.revision();
    db.set_state(
        key,
        QueryState::Blocked {
            revision,
            reason: reason.clone(),
        },
    );
    QueryOutcome::Blocked(reason)
}

fn query_cancelled<T>(db: &mut SemanticDb, key: QueryKey) -> QueryOutcome<T> {
    if db.is_canonical_query(&key) {
        return QueryOutcome::Failed(immutable_canonical_terminal_failure(db, &key, "cancelled state"));
    }
    db.set_state(key, QueryState::Cancelled { revision: db.revision() });
    QueryOutcome::Cancelled
}

fn query_budget_exceeded<T>(db: &mut SemanticDb, key: QueryKey, report: crate::db::budget::BudgetReport) -> QueryOutcome<T> {
    if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
        eprintln!("query budget exceeded: {key:?}: {report:?}");
    }
    if db.is_canonical_query(&key) {
        return QueryOutcome::Failed(format!(
            "{}; original budget report: {report:?}",
            immutable_canonical_terminal_failure(db, &key, "budget-exceeded state")
        ));
    }
    db.set_state(
        key,
        QueryState::BudgetExceeded {
            revision: db.revision(),
            report: report.clone(),
        },
    );
    QueryOutcome::BudgetExceeded(report)
}

fn class_definition_for<'a>(unit: &'a ParsedModuleUnit, declaration: &DeclarationId) -> Option<&'a ClassDef> {
    if unit.id != declaration.module {
        return None;
    }
    unit.program.statements.iter().find_map(|statement| match statement {
        Statement::Class(class_def) if class_def.name == declaration.name.as_ref() => Some(class_def),
        _ => None,
    })
}

fn source_callable_member<'a>(class_def: &'a ClassDef, callable: &CallableId) -> Option<&'a telos_ast::ast::ClassMember> {
    use telos_ast::ast::ClassMember;
    let owner = callable.declaration_owner();
    let mut ordinal = 0usize;
    for member in &class_def.members {
        let Some(base) = crate::checker::declaration_signature::callable_id_for_member(owner, member) else {
            continue;
        };
        if matches!(member, ClassMember::Initializer(_)) {
            if base == *callable {
                return Some(member);
            }
        } else if base.same_entry(callable) {
            if u32::try_from(ordinal).unwrap_or(u32::MAX) == callable.local.0 {
                return Some(member);
            }
            ordinal += 1;
        }
    }
    None
}

fn source_callable_function<'a>(unit: &'a ParsedModuleUnit, callable: &CallableId) -> Option<&'a telos_ast::ast::FunctionDef> {
    let mut ordinal = 0u32;
    for statement in &unit.program.statements {
        let Statement::Function(function) = statement else { continue };
        if crate::module_functions::callable_id_for_function(unit.id.clone(), function).is_some_and(|base| base.same_entry(callable)) {
            if ordinal == callable.local.0 {
                return Some(function);
            }
            ordinal += 1;
        }
    }
    None
}

fn callable_source_has_computed_record_key(
    unit: &ParsedModuleUnit,
    callable: &CallableId,
    source_member: Option<&telos_ast::ast::ClassMember>,
    effective_definition: Option<&crate::impls::EffectiveCallableDefinition>,
) -> bool {
    if source_member.is_some_and(|member| {
        crate::checker::declaration_signature::callable_type_annotations(member)
            .into_iter()
            .any(crate::checker::declaration_signature::annotation_has_computed_record_key)
    }) {
        return true;
    }

    let Some(effective_definition) = effective_definition else {
        return false;
    };
    let crate::impls::CallableDefinitionOrigin::InherentImpl(impl_id) = &effective_definition.origin else {
        return false;
    };
    if impl_id.module != unit.id {
        return false;
    }
    let Some(Statement::Impl(impl_def)) = unit.program.statements.get(impl_id.local.0 as usize) else {
        return false;
    };
    let Some(member) = impl_def
        .members
        .get(effective_definition.source_member_index)
        .and_then(telos_ast::ast::ImplMember::behavior)
    else {
        return false;
    };
    let syntax = crate::checker::declaration_signature::CallableSyntaxRef::from(member);
    crate::checker::declaration_signature::callable_id_for_syntax(&callable.owner, syntax, callable.side).as_ref() == Some(callable)
        && crate::checker::declaration_signature::callable_syntax_type_annotations(syntax)
            .into_iter()
            .any(crate::checker::declaration_signature::annotation_has_computed_record_key)
}

fn enum_definition_for<'a>(unit: &'a ParsedModuleUnit, declaration: &DeclarationId) -> Option<&'a telos_ast::ast::EnumDef> {
    if unit.id != declaration.module {
        return None;
    }
    unit.program.statements.iter().find_map(|statement| match statement {
        Statement::Data(data_def) if data_def.is_sum() && data_def.name == declaration.name.as_ref() => Some(data_def),
        _ => None,
    })
}

fn data_definition_for<'a>(unit: &'a ParsedModuleUnit, declaration: &DeclarationId) -> Option<&'a telos_ast::ast::DataDef> {
    if unit.id != declaration.module {
        return None;
    }
    unit.program.statements.iter().find_map(|statement| match statement {
        Statement::Data(data_def) if data_def.is_product() && data_def.name == declaration.name.as_ref() => Some(data_def),
        _ => None,
    })
}

fn is_data_declaration(declaration: &DeclarationId, unit: &ParsedModuleUnit, _linked: &LinkedProgram) -> bool {
    if unit.id == declaration.module {
        data_definition_for(unit, declaration).is_some()
    } else {
        false
    }
}

fn superclass_source<'a>(unit: &'a ParsedModuleUnit, class_def: &ClassDef) -> Option<&'a str> {
    let range = class_def.superclass.as_ref()?.range;
    unit.text.get(range.start..range.end)
}

#[inline]
fn validate_reuse_timed(db: &mut SemanticDb, key: &QueryKey, input_fingerprint: InputFingerprint, start: Instant) -> bool {
    let elapsed = start.elapsed().as_nanos() as u64;
    db.record_time_before_reuse(key.kind(), elapsed);
    #[cfg(feature = "perf-observability")]
    let reuse_span = matches!(key, QueryKey::CallableBody(_))
        .then(|| CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyReuseValidation))
        .flatten();
    let reused = db.validate_reuse(key, input_fingerprint);
    #[cfg(feature = "perf-observability")]
    if let Some(span) = reuse_span {
        span.finish(telos_observability::PerfOutcome::Success);
    }
    reused
}

/// Adapts captured edges to live typed publication without changing their
/// fingerprints. Does not independently authenticate read-site coverage.
///
/// Architecture: `docs/spec/arch/semantic/queries/query-publication.md`.
fn publish_current_product(
    db: &mut SemanticDb,
    key: QueryKey,
    input_fingerprint: InputFingerprint,
    product_fingerprint: ProductFingerprint,
    product: SemanticProduct,
    dependencies: Vec<DependencyEdge>,
) -> Result<(), crate::db::LivePublicationError> {
    let revision = db.revision();
    let observations = dependencies.into_iter().map(|edge| crate::db::SemanticObservation {
        dependency: edge.dependency,
        observed_fingerprint: edge.observed_fingerprint,
    });
    db.publish_observed_product_ready(key, revision, input_fingerprint, product_fingerprint, product, observations)
}

/// Publishes compiler-owned source structure as a typed incremental product.
pub fn query_source_structure(db: &mut SemanticDb, module: ModuleId, product: Arc<ModuleSourceIndex>) -> QueryOutcome<Arc<ModuleSourceIndex>> {
    let query_start = Instant::now();
    let key = QueryKey::SourceStructure(module);
    let input_fingerprint = crate::db::fingerprint::source_structure_input_fingerprint(&product);
    let product_fingerprint = crate::db::fingerprint::source_structure_product_fingerprint(&product);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_source_structure()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::SourceStructure(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes exact formal-to-source attachment with an explicit structure edge.
pub fn query_source_formal_attachment(
    db: &mut SemanticDb,
    callable: CallableId,
    attachment: Arc<CallableSourceAttachment>,
) -> QueryOutcome<Arc<CallableSourceAttachment>> {
    let query_start = Instant::now();
    let key = QueryKey::SourceFormalAttachment(callable.clone());
    let structure_key = QueryKey::SourceStructure(callable.module().clone());
    let product_fingerprint = crate::db::fingerprint::source_formal_attachment_fingerprint(&attachment);
    let input_fingerprint = InputFingerprint::new(attachment_fingerprint(&attachment));
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_source_formal_attachment()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if let Err(error) = db.record_dependency(&mut recorder, structure_key) {
        return query_failure(db, key, error);
    }
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::SourceFormalAttachment(attachment.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(attachment)
}

/// Publishes one advisory callable summary and records canonical callable
/// dependencies. SCC-internal edges may be omitted during bootstrap and are
/// added by callers once all members have a current product.
pub fn query_advisory_callable(db: &mut SemanticDb, summary: Arc<AdvisoryCallableSummary>) -> QueryOutcome<Arc<AdvisoryCallableSummary>> {
    let query_start = Instant::now();
    let key = QueryKey::AdvisoryCallable(summary.callable.clone());
    let input_fingerprint = crate::db::fingerprint::advisory_callable_input_fingerprint(&summary);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_advisory_callable()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    for dependency in summary.dependencies.iter().filter(|dependency| **dependency != summary.callable) {
        let dependency_key = QueryKey::AdvisoryCallable(dependency.clone());
        if let Err(error) = db.record_dependency(&mut recorder, dependency_key) {
            return query_failure(db, key, error);
        }
    }
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        crate::db::fingerprint::advisory_callable_product_fingerprint(&summary),
        SemanticProduct::AdvisoryCallable(summary.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(summary)
}

/// Seeds one advisory callable product without dependency edges. Callers use
/// this only to bootstrap an SCC, then refresh through
/// [`query_advisory_callable`] once every SCC member is current.
pub fn bootstrap_advisory_callable(db: &mut SemanticDb, summary: Arc<AdvisoryCallableSummary>) -> QueryOutcome<Arc<AdvisoryCallableSummary>> {
    let key = QueryKey::AdvisoryCallable(summary.callable.clone());
    let input_fingerprint = crate::db::fingerprint::advisory_callable_input_fingerprint(&summary);
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        crate::db::fingerprint::advisory_callable_product_fingerprint(&summary),
        SemanticProduct::AdvisoryCallable(summary.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(summary)
}

/// Publishes one advisory module shard after source and callable products.
pub fn query_advisory_module(
    db: &mut SemanticDb,
    product: Arc<AdvisoryModuleProduct>,
    source_structure: Arc<ModuleSourceIndex>,
    callables: impl IntoIterator<Item = CallableId>,
) -> QueryOutcome<Arc<AdvisoryModuleProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::AdvisoryModule(product.module.clone());
    match query_source_structure(db, product.module.clone(), source_structure) {
        QueryOutcome::Ready(_) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => {
            return QueryOutcome::Blocked(reason);
        }
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }
    let input_fingerprint = crate::db::fingerprint::advisory_module_input_fingerprint(&product);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_advisory_module()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    let dependency = QueryKey::SourceStructure(product.module.clone());
    if let Err(error) = db.record_dependency(&mut recorder, dependency) {
        return query_failure(db, key, error);
    }
    for callable in callables {
        if let Err(error) = db.record_dependency(&mut recorder, QueryKey::AdvisoryCallable(callable)) {
            return query_failure(db, key, error);
        }
    }
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        crate::db::fingerprint::advisory_module_product_fingerprint(&product),
        SemanticProduct::AdvisoryModule(product.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

fn attachment_fingerprint(attachment: &CallableSourceAttachment) -> u64 {
    use std::hash::{Hash, Hasher};
    use telos_type_meta::stable_hash::StableHasher;
    let mut hasher = StableHasher::new();
    attachment.callable.hash(&mut hasher);
    attachment.expression_sites.hash(&mut hasher);
    attachment.formal_bindings.hash(&mut hasher);
    attachment.formal_expressions.hash(&mut hasher);
    attachment.exact_targets.hash(&mut hasher);
    hasher.finish()
}

/// Evaluates or retrieves the cached `ParsedModuleUnit` for a given module.
pub fn query_parsed_module(db: &mut SemanticDb, module: ModuleId, unit: Arc<ParsedModuleUnit>) -> QueryOutcome<Arc<ParsedModuleUnit>> {
    let query_start = Instant::now();
    let key = QueryKey::ParsedModule(module);
    let input_fingerprint = crate::db::fingerprint::parsed_module_input_fingerprint(&unit.id, unit.kind, &unit.text);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|p| p.as_parsed_module()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = ProductFingerprint::new(input_fingerprint.raw());
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::ParsedModule(unit.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(unit)
}

/// Evaluates or retrieves the cached `UnlinkedModuleInterface` for a given module.
pub fn query_unlinked_interface(
    db: &mut SemanticDb,
    module: ModuleId,
    unit: Arc<ParsedModuleUnit>,
    precomputed: Option<Arc<UnlinkedModuleInterface>>,
) -> QueryOutcome<Arc<UnlinkedModuleInterface>> {
    let query_start = Instant::now();
    let key = QueryKey::UnlinkedInterface(module.clone());
    let input_fingerprint = crate::db::fingerprint::parsed_module_input_fingerprint(&unit.id, unit.kind, &unit.text);

    // A dependent may only validate after its prerequisite is current. This
    // prevents an old Ready dependency from making transitive reuse appear safe.
    match query_parsed_module(db, module.clone(), unit.clone()) {
        QueryOutcome::Ready(_) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => {
            return QueryOutcome::Blocked(reason);
        }
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }

    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|p| p.as_unlinked_interface()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if let Err(error) = db.record_dependency(&mut recorder, QueryKey::ParsedModule(module.clone())) {
        return query_failure(db, key, error);
    }

    let unlinked_arc = match precomputed {
        Some(iface) => iface,
        None => match InterfaceBuilder::build(module.clone(), unit.kind, &unit.program) {
            Ok(unlinked) => Arc::new(unlinked),
            Err(err) => {
                let query_err = format!("failed to build unlinked interface: {err:?}");
                return query_failure(db, key, query_err);
            }
        },
    };

    let product_fingerprint = crate::db::fingerprint::unlinked_interface_product_fingerprint(&unlinked_arc);
    let deps = recorder.finish();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::UnlinkedInterface(unlinked_arc.clone()),
        deps,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(unlinked_arc)
}

/// Evaluates or retrieves the cached `ResolvedImportsProduct` for a given module.
pub fn query_resolved_imports<P: telos_modules::source::SourceProvider>(
    db: &mut SemanticDb,
    module: ModuleId,
    unlinked: Arc<UnlinkedModuleInterface>,
    resolver: &mut telos_modules::resolver::ModuleResolver<'_, P>,
) -> QueryOutcome<Arc<ResolvedImportsProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::ResolvedImports(module.clone());
    let input_fingerprint = crate::db::fingerprint::unlinked_interface_input_fingerprint(&unlinked);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|p| p.as_resolved_imports()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if let Err(error) = db.record_dependency(&mut recorder, QueryKey::UnlinkedInterface(module.clone())) {
        return query_failure(db, key, error);
    }

    let mut imports = std::collections::BTreeMap::new();
    let mut unresolved_diagnostics = Vec::new();

    for import_surface in &unlinked.imports {
        let import_path = match import_surface {
            telos_modules::interface::ImportSurface::Module(m) => &m.path,
            telos_modules::interface::ImportSurface::Selective(s) => &s.path,
            telos_modules::interface::ImportSurface::ReExport(r) => &r.path,
        };
        let path_str = import_path.to_string();
        match resolver.resolve_import_with_trace(&module, import_path) {
            Ok(trace) => {
                for pkg_mod in trace.package_interfaces {
                    if let Err(error) = db.record_dependency(&mut recorder, QueryKey::UnlinkedInterface(pkg_mod)) {
                        return query_failure(db, key, error);
                    }
                }
                imports.insert(path_str, trace.target.id);
            }
            Err(err) => {
                unresolved_diagnostics.push((format!("unresolved import `{path_str}`: {err:?}"), import_path.range));
            }
        }
    }

    let product = Arc::new(ResolvedImportsProduct::new(module, imports, unresolved_diagnostics));
    let product_fingerprint = crate::db::fingerprint::resolved_imports_product_fingerprint(&product);
    let deps = recorder.finish();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::ResolvedImports(product.clone()),
        deps,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Evaluates or retrieves the cached `LinkedProgram` for a semantic component entry.
pub fn query_semantic_component(
    db: &mut SemanticDb,
    entry: ModuleId,
    universe: Arc<telos_modules::project::ProjectUniverse>,
    interfaces: std::collections::BTreeMap<ModuleId, UnlinkedModuleInterface>,
    resolved: &std::collections::BTreeMap<(ModuleId, String), ModuleId>,
) -> QueryOutcome<Arc<LinkedProgram>> {
    let query_start = Instant::now();
    let key = QueryKey::SemanticComponent(entry.clone());
    let input_fingerprint = crate::db::fingerprint::semantic_component_input_fingerprint(&entry, &universe, &interfaces, resolved);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|p| p.as_semantic_component()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    for mod_id in interfaces.keys() {
        for dependency in [QueryKey::UnlinkedInterface(mod_id.clone()), QueryKey::ResolvedImports(mod_id.clone())] {
            if let Err(error) = db.record_dependency(&mut recorder, dependency) {
                return query_failure(db, key, error);
            }
        }
    }

    let linker = telos_modules::linker::ModuleLinker::new(universe, interfaces);
    match linker.link(entry, resolved) {
        Ok(linked_program) => {
            let linked_arc = Arc::new(linked_program);
            let deps = recorder.finish();
            let prod_fp = crate::db::fingerprint::semantic_component_product_fingerprint(&linked_arc);
            if let Err(error) = publish_current_product(
                db,
                key.clone(),
                input_fingerprint,
                prod_fp,
                SemanticProduct::SemanticComponent(linked_arc.clone()),
                deps,
            ) {
                return query_failure(db, key, error);
            }
            for (mod_id, linked_mod) in &linked_arc.modules {
                let projection_key = QueryKey::LinkedInterface(mod_id.clone());
                let mod_iface_arc = Arc::new(linked_mod.interface.clone());
                let mod_fp = crate::db::fingerprint::linked_interface_product_fingerprint(&mod_iface_arc);
                if let Err(error) = publish_current_product(
                    db,
                    projection_key.clone(),
                    crate::db::fingerprint::linked_interface_input_fingerprint(&mod_iface_arc),
                    mod_fp,
                    SemanticProduct::LinkedInterface(mod_iface_arc),
                    Vec::new(),
                ) {
                    return query_failure(db, projection_key, error);
                }
            }
            QueryOutcome::Ready(linked_arc)
        }
        Err(err) => {
            let query_err = format!("linker error: {err:?}");
            query_failure(db, key, query_err)
        }
    }
}

/// Evaluates or computes the direct superclass edge for a source declaration.
pub fn query_hierarchy_edge(
    db: &mut SemanticDb,
    class_decl: DeclarationId,
    unit: Arc<ParsedModuleUnit>,
    inputs: HierarchyEdgeQueryInputs<'_>,
) -> QueryOutcome<Arc<HierarchyEdgeProduct>> {
    let query_start = Instant::now();
    let HierarchyEdgeQueryInputs {
        linked_interface,
        resolver,
        linked,
        declarations,
        import_products,
        store,
        hierarchy,
    } = inputs;
    let key = QueryKey::HierarchyEdge(class_decl.clone());
    if unit.id != class_decl.module || linked_interface.module != class_decl.module {
        return query_failure(db, key, format!("hierarchy query inputs do not belong to declaration {class_decl:?}"));
    }

    match query_linked_interface(db, linked_interface.module.clone(), linked_interface.clone()) {
        QueryOutcome::Ready(_) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => {
            return QueryOutcome::Blocked(reason);
        }
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }

    let class_def = class_definition_for(&unit, &class_decl);
    if class_def.is_none() && enum_definition_for(&unit, &class_decl).is_none() && data_definition_for(&unit, &class_decl).is_none() {
        return query_failure(db, key, format!("source declaration {class_decl:?} was not found in its parsed module"));
    }
    let superclass_syntax = class_def.and_then(|class_def| superclass_source(&unit, class_def));

    // ARTF003 S6: reuse is decided from syntax-derived direct input before
    // superclass resolution runs; prior resolution edges are made current
    // first so validation can compare them.
    match ensure_cached_semantic_dependencies_current(db, &key, Some(linked), declarations, None, Some(import_products), store, resolver) {
        QueryOutcome::Ready(()) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }
    let form = if class_def.is_some() {
        0
    } else if enum_definition_for(&unit, &class_decl).is_some() {
        1
    } else {
        2
    };
    let inheritance_policy = class_def.map_or_else(crate::types::relation::ClassInheritancePolicy::default, |class_def| {
        crate::types::relation::ClassInheritancePolicy {
            is_base: class_def.is_base,
            is_sealed: class_def.is_sealed,
        }
    });
    let input_fingerprint = crate::db::fingerprint::hierarchy_edge_direct_input_fingerprint(
        &class_decl,
        form,
        superclass_syntax,
        inheritance_policy,
        db.ready_product_fingerprint(&QueryKey::LinkedInterface(class_decl.module.clone())),
        db.ready_product_fingerprint(&QueryKey::ResolvedImports(class_decl.module.clone())),
    );
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_hierarchy_edge()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    db.metrics().record_provider_execution(crate::db::QueryKind::HierarchyEdge);
    let (super_decl, mut captured_dependencies) = if let Some(class_def) = class_def {
        crate::checker::context::resolve_source_class_superclass(&class_decl, class_def, resolver)
    } else if enum_definition_for(&unit, &class_decl).is_some() {
        (
            Some(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::SumData)),
            BTreeSet::new(),
        )
    } else if data_definition_for(&unit, &class_decl).is_some() {
        (
            Some(crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Data)),
            BTreeSet::new(),
        )
    } else {
        let any = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Any);
        let object = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Object);
        let value = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Value);
        let data = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::Data);
        let sum_data = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::SumData);
        let fallback = if class_decl == any {
            None
        } else if class_decl == object || class_decl == value {
            Some(any)
        } else if class_decl == data {
            Some(value)
        } else if class_decl == sum_data {
            Some(data)
        } else {
            Some(object)
        };
        (fallback, BTreeSet::new())
    };
    // The data-superclass rejection reads the superclass's declaration kind,
    // which the resolved super's shell carries; record it so reuse sees a
    // class-to-data change in another module.
    if class_def.is_some()
        && let Some(super_decl) = &super_decl
        && super_decl != &class_decl
    {
        captured_dependencies.insert(crate::checker::analysis::SemanticDependency::DeclarationShell(super_decl.clone()));
        captured_dependencies.insert(crate::checker::analysis::SemanticDependency::HierarchyEdge(super_decl.clone()));
    }

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    for dependency in captured_dependencies {
        let dependency_key = semantic_dependency_query_key(&dependency);
        match ensure_semantic_dependency_current(db, &dependency, Some(linked), declarations, None, Some(import_products), store, resolver) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Blocked(BlockReason::SuppressedDependency)
                if matches!(dependency, crate::checker::analysis::SemanticDependency::HierarchyEdge(_)) =>
            {
                // Callers publish superclass edges before subclass edges, so a
                // superclass edge that is not current here belongs to an
                // inheritance cycle (or an unqueried parent): its own query
                // depends on this one. The cycle is diagnosed from the published
                // hierarchy, and this edge's reuse still keys on its syntax and shells.
                continue;
            }
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => {
                return QueryOutcome::Blocked(reason);
            }
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
        if let Err(error) = db.record_dependency(&mut recorder, dependency_key) {
            return query_failure(db, key, error);
        }
    }

    let is_rejected_data = if let Some(ref id) = super_decl {
        is_data_declaration(id, &unit, linked)
    } else {
        false
    };

    let superclass_policy = super_decl.as_ref().and_then(|super_decl| {
        if super_decl == &class_decl {
            Some(inheritance_policy)
        } else {
            let super_key = QueryKey::HierarchyEdge(super_decl.clone());
            if db.is_dependency_current(&super_key) {
                db.product(&super_key)
                    .and_then(|product| product.as_hierarchy_edge())
                    .map(|product| product.inheritance_policy())
            } else {
                None
            }
            // A superclass not yet current in this revision (a cycle peer or a
            // source-free imported declaration) uses its seeded current-revision
            // declaration policy rather than a stale previous-revision product.
            .or_else(|| hierarchy.and_then(|hierarchy| hierarchy.inheritance_policy(super_decl)))
        }
    });
    // `SumData` is a base class whose only subclasses are data sum roots,
    // which never take this source-class path.
    let sum_data = crate::core_surface::universe_declaration(telos_native_meta::UniverseKey::SumData);
    let is_rejected_sum_data = class_def.is_some() && !is_rejected_data && super_decl.as_ref() == Some(&sum_data);
    let is_rejected_class_policy = class_def.is_some()
        && !is_rejected_data
        && super_decl.as_ref().is_some_and(|super_decl| {
            superclass_policy.is_none_or(|policy| !policy.is_base)
                || superclass_policy.is_some_and(|policy| policy.is_sealed && super_decl.module != class_decl.module)
        })
        || is_rejected_sum_data;

    let (effective_super_decl, diagnostics) = if is_rejected_data {
        let id = super_decl.as_ref().unwrap();
        let range = class_def
            .and_then(|c| c.superclass.as_ref())
            .map(|sc| sc.range)
            .unwrap_or(SourceRange::new(0, 0));
        let diag = SemanticDiagnostic::data_used_as_superclass(id.clone(), range);
        (None, vec![diag])
    } else if is_rejected_class_policy {
        if let Some(id) = super_decl.as_ref() {
            let range = class_def
                .and_then(|class| class.superclass.as_ref())
                .map(|superclass| superclass.range)
                .or_else(|| class_def.map(|class| class.name_range))
                .unwrap_or(SourceRange::new(0, 0));
            let policy = superclass_policy.unwrap_or_default();
            let diagnostic = if is_rejected_sum_data {
                SemanticDiagnostic::sum_data_superclass(class_decl.clone(), range)
            } else if !policy.is_base {
                SemanticDiagnostic::superclass_not_base(class_decl.clone(), id.clone(), range)
            } else {
                SemanticDiagnostic::sealed_superclass_outside_module(class_decl.clone(), id.clone(), range)
            };
            (None, vec![diagnostic])
        } else {
            (None, Vec::new())
        }
    } else {
        (super_decl, Vec::new())
    };

    let product = Arc::new(if let Some(diagnostic) = diagnostics.into_iter().next() {
        HierarchyEdgeProduct::new_rejected_with_policy(class_decl.clone(), diagnostic, inheritance_policy)
    } else {
        HierarchyEdgeProduct::new_with_policy(class_decl.clone(), effective_super_decl, inheritance_policy)
    });
    let product_fingerprint =
        crate::db::fingerprint::hierarchy_edge_product_fingerprint(&class_decl, form, product.super_decl.as_ref(), superclass_syntax, inheritance_policy);
    let dependencies = recorder.finish();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::HierarchyEdge(product.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes one canonical bootstrap hierarchy edge before source-owned
/// hierarchy queries consume it as a dependency.
pub fn query_bootstrap_hierarchy_edge(
    db: &mut SemanticDb,
    class_decl: DeclarationId,
    super_decl: Option<DeclarationId>,
    inheritance_policy: crate::types::relation::ClassInheritancePolicy,
) -> QueryOutcome<Arc<HierarchyEdgeProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::HierarchyEdge(class_decl.clone());
    let input_fingerprint = crate::db::fingerprint::hierarchy_edge_input_fingerprint(&class_decl, None, &super_decl, inheritance_policy);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_hierarchy_edge()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if let Some(failure) = canonical_query_reuse_failure(db, &key, input_fingerprint, "HierarchyEdge") {
        return failure;
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let product = Arc::new(HierarchyEdgeProduct::new_with_policy(
        class_decl.clone(),
        super_decl.clone(),
        inheritance_policy,
    ));
    let product_fingerprint = crate::db::fingerprint::hierarchy_edge_product_fingerprint(&class_decl, 0, super_decl.as_ref(), None, inheritance_policy);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::HierarchyEdge(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Evaluates or retrieves canonical declaration type metadata for one declaration.
pub fn query_declaration_shell(db: &mut SemanticDb, shell: Arc<TypeDeclarationShell>, store: &TypeStore) -> QueryOutcome<Arc<TypeDeclarationShell>> {
    let query_start = Instant::now();
    let key = QueryKey::DeclarationShell(shell.declaration().clone());
    let input_fingerprint = crate::db::fingerprint::declaration_shell_input_fingerprint(shell.as_ref(), store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_declaration_shell()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if let Some(failure) = canonical_query_reuse_failure(db, &key, input_fingerprint, "DeclarationShell") {
        return failure;
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let product_fingerprint = crate::db::fingerprint::declaration_shell_product_fingerprint(shell.as_ref(), store);
    let dependencies = match shell.as_ref() {
        TypeDeclarationShell::Nominal(_) => Vec::new(),
        TypeDeclarationShell::Alias(info) => {
            let mut edges = Vec::with_capacity(info.dependencies.len());
            for dependency in &info.dependencies {
                let dependency_key = QueryKey::DeclarationShell(dependency.clone());
                let Some(observed_fingerprint) = db.ready_product_fingerprint(&dependency_key) else {
                    return query_failure(db, key, format!("alias dependency {dependency:?} is not published"));
                };
                edges.push(DependencyEdge {
                    dependent: key.clone(),
                    observed_fingerprint,
                    dependency: dependency_key,
                });
            }
            edges
        }
    };
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::DeclarationShell(shell.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(shell)
}

/// Publishes one canonical bootstrap declaration surface before source-owned
/// surface queries consume it as a dependency.
pub fn query_bootstrap_declaration_surface(
    db: &mut SemanticDb,
    declaration: DeclarationId,
    surface: Arc<crate::surface::DeclarationSurface>,
    store: &TypeStore,
) -> QueryOutcome<Arc<crate::surface::DeclarationSurface>> {
    query_bootstrap_declaration_surface_with_routes(db, declaration, surface, &[], None, store)
}

/// Publishes one canonical bootstrap declaration surface with its effective
/// receiver-relative routes and callable signatures.
pub fn query_bootstrap_declaration_surface_with_routes(
    db: &mut SemanticDb,
    declaration: DeclarationId,
    surface: Arc<crate::surface::DeclarationSurface>,
    effective_routes: &[Arc<crate::routes::EffectiveRouteSet>],
    callable_signatures: Option<&crate::CallableSignatureTable>,
    store: &TypeStore,
) -> QueryOutcome<Arc<crate::surface::DeclarationSurface>> {
    let query_start = Instant::now();
    let key = QueryKey::DeclarationSurface(declaration);
    let diagnostics = Arc::<[SemanticDiagnostic]>::from(Vec::new());
    let input_fingerprint = crate::db::fingerprint::declaration_surface_query_input_fingerprint(&surface, &diagnostics, store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_declaration_surface()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if let Some(failure) = canonical_query_reuse_failure(db, &key, input_fingerprint, "DeclarationSurface") {
        return failure;
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let product_fingerprint = crate::db::fingerprint::declaration_surface_product_fingerprint_with_routes(
        &surface,
        |callable| callable_signatures.and_then(|table| table.get(callable)),
        effective_routes,
        store,
    );
    let mut product = DeclarationSurfaceProduct::new(surface.clone(), diagnostics);
    product.effective_routes = effective_routes.to_vec().into();
    let product = Arc::new(product);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::DeclarationSurface(product),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(surface)
}

/// Publishes one canonical trait header product. Trait headers are semantic
/// contract metadata and deliberately have no nominal declaration-shell edge.
pub fn query_bootstrap_trait_header(
    db: &mut SemanticDb,
    header: Arc<crate::traits::TraitHeader>,
    store: &TypeStore,
) -> QueryOutcome<Arc<crate::traits::TraitHeader>> {
    query_bootstrap_trait_header_with_dependencies(db, header, store, Vec::new())
}

pub fn query_bootstrap_trait_header_with_dependencies(
    db: &mut SemanticDb,
    header: Arc<crate::traits::TraitHeader>,
    store: &TypeStore,
    dependencies: Vec<DependencyEdge>,
) -> QueryOutcome<Arc<crate::traits::TraitHeader>> {
    let query_start = Instant::now();
    let key = QueryKey::TraitHeader(header.declaration.clone());
    let input_fingerprint = crate::db::fingerprint::trait_header_input_fingerprint(&header, store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|product| product.as_trait_header()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        crate::db::fingerprint::trait_header_product_fingerprint(&header, store),
        SemanticProduct::TraitHeader(header.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(header)
}

/// Publishes one complete body-independent trait surface and records its
/// header prerequisite. Default bodies are separate `CallableBody` products.
pub fn query_bootstrap_trait_surface(
    db: &mut SemanticDb,
    surface: Arc<crate::traits::TraitSurface>,
    store: &TypeStore,
) -> QueryOutcome<Arc<crate::traits::TraitSurface>> {
    let query_start = Instant::now();
    let key = QueryKey::TraitSurface(surface.declaration.clone());
    let header_key = QueryKey::TraitHeader(surface.declaration.clone());
    if !db.is_dependency_current(&header_key) || db.product(&header_key).and_then(|product| product.as_trait_header()).is_none() {
        return query_failure(db, key, format!("trait surface prerequisite {header_key:?} is not current"));
    }
    let input_fingerprint = crate::db::fingerprint::trait_surface_input_fingerprint(&surface, store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|product| product.as_trait_surface()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if let Err(error) = db.record_dependency(&mut recorder, header_key) {
        return query_failure(db, key, error);
    }
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        crate::db::fingerprint::trait_surface_product_fingerprint(&surface, store),
        SemanticProduct::TraitSurface(surface.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(surface)
}

/// Resolves and publishes one exact inherent witness route for an admitted
/// conformance requirement.
///
/// The route product owns selection/applicability only. Candidate declaration
/// contracts remain separate dependencies of the consuming conformance plan.
#[allow(clippy::too_many_arguments)]
pub(crate) fn query_effective_witness_route(
    db: &mut SemanticDb,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    dispatch: &SurfaceDispatchResolver,
    conformance_index: &crate::impls::ConformanceIndex,
    trait_surfaces: &crate::traits::TraitSurfaceTable,
    key: EffectiveWitnessRouteKey,
) -> QueryOutcome<Arc<EffectiveWitnessRouteProduct>> {
    let query_start = Instant::now();
    let query_key = QueryKey::EffectiveWitnessRoute(key.clone());
    let Some(contribution) = conformance_index.get(&key.head) else {
        return query_blocked(db, query_key, BlockReason::SuppressedDependency);
    };
    if !contribution.is_lookup_eligible() {
        return query_blocked(db, query_key, BlockReason::SuppressedDependency);
    }
    let requirement_in_trait = key.requirement.owner == contribution.trait_ref.declaration
        || trait_surfaces
            .get(&contribution.trait_ref.declaration)
            .is_some_and(|surface| surface.members.contains_key(&key.requirement))
        || db
            .product(&QueryKey::TraitSurface(contribution.trait_ref.declaration.clone()))
            .and_then(|product| product.as_trait_surface())
            .is_some_and(|surface| surface.members.contains_key(&key.requirement));
    if !requirement_in_trait {
        return query_failure(
            db,
            query_key,
            format!(
                "witness-route requirement owner {:?} does not match conformance trait {:?}",
                key.requirement.owner, contribution.trait_ref.declaration
            ),
        );
    }

    let input_fingerprint = crate::db::fingerprint::effective_witness_route_input_fingerprint(&key, contribution);

    if validate_reuse_timed(db, &query_key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&query_key).and_then(|product| product.as_effective_witness_route()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&query_key).is_some() {
        db.discard_for_recompute(&query_key);
    }
    db.metrics().record_miss();

    let receiver_type = contribution.target_head;
    let lookup_owner = contribution.target.declaration();
    let ambient_constraints = contribution
        .generic_signature
        .as_ref()
        .map(|signature| signature.constraints.as_ref())
        .unwrap_or(&[]);

    let mut recorder = crate::db::DependencyRecorder::new(query_key.clone());
    let mut owners = dispatch.dispatch_owners(hierarchy, lookup_owner, key.requirement.side);
    if owners.iter().all(|owner| &owner.declaration != lookup_owner) {
        owners.insert(
            0,
            crate::dispatch::DispatchOwner {
                declaration: lookup_owner.clone(),
                side: key.requirement.side,
            },
        );
    }

    let mut observed_surfaces = BTreeSet::new();
    let mut observed_modules = BTreeSet::new();
    for owner in owners {
        if observed_surfaces.insert(owner.declaration.clone()) {
            let surface_key = QueryKey::DeclarationSurface(owner.declaration.clone());
            if db.dependency_fingerprint(&surface_key).is_some()
                && let Err(error) = db.record_dependency(&mut recorder, surface_key)
            {
                return query_failure(db, query_key, error);
            }

            let hierarchy_key = QueryKey::HierarchyEdge(owner.declaration.clone());
            if db.dependency_fingerprint(&hierarchy_key).is_some()
                && let Err(error) = db.record_dependency(&mut recorder, hierarchy_key)
            {
                return query_failure(db, query_key, error);
            }
        }

        if observed_modules.insert(owner.declaration.module.clone()) {
            let source_key = QueryKey::SourceStructure(owner.declaration.module.clone());
            if db.dependency_fingerprint(&source_key).is_some()
                && let Err(error) = db.record_dependency(&mut recorder, source_key)
            {
                return query_failure(db, query_key, error);
            }
        }
    }

    // A conformance may be declared from the trait side rather than the target
    // side. Ambient constraints participate in conditional applicability, so
    // retain source-structure evidence for the source impl module as well.
    if observed_modules.insert(contribution.source_module.clone()) {
        let source_key = QueryKey::SourceStructure(contribution.source_module.clone());
        if db.dependency_fingerprint(&source_key).is_some()
            && let Err(error) = db.record_dependency(&mut recorder, source_key)
        {
            return query_failure(db, query_key, error);
        }
    }

    let fact = match crate::impls::resolve_effective_inherent_witness_route(
        store,
        hierarchy,
        dispatch,
        receiver_type,
        lookup_owner,
        &key.requirement.selector,
        key.requirement.side,
        ambient_constraints,
    ) {
        Ok(fact) => fact,
        Err(crate::impls::EffectiveWitnessRouteTerminal::Cancelled) => {
            return query_cancelled(db, query_key);
        }
        Err(crate::impls::EffectiveWitnessRouteTerminal::BudgetExceeded(report)) => {
            return query_budget_exceeded(db, query_key, report);
        }
        Err(crate::impls::EffectiveWitnessRouteTerminal::InternalFailure(message)) => {
            return query_failure(db, query_key, String::from(message));
        }
    };

    let product_fingerprint = crate::db::fingerprint::effective_witness_route_product_fingerprint(&key, &fact, store);
    let product = Arc::new(EffectiveWitnessRouteProduct { key, fact });
    if let Err(error) = publish_current_product(
        db,
        query_key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::EffectiveWitnessRoute(product.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, query_key, error);
    }
    QueryOutcome::Ready(product)
}

pub fn query_data_declaration(
    db: &mut SemanticDb,
    product: Arc<crate::db::product::DataDeclarationProduct>,
    store: &TypeStore,
) -> QueryOutcome<Arc<crate::db::product::DataDeclarationProduct>> {
    query_data_declaration_with_dependencies(db, product, store, Vec::new())
}

pub fn query_data_declaration_with_dependencies(
    db: &mut SemanticDb,
    product: Arc<crate::db::product::DataDeclarationProduct>,
    store: &TypeStore,
    dependencies: Vec<DependencyEdge>,
) -> QueryOutcome<Arc<crate::db::product::DataDeclarationProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::DataDeclaration(product.info.owner.clone());
    let input_fingerprint = crate::db::fingerprint::data_declaration_input_fingerprint(&product, store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|p| p.as_data_declaration()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = crate::db::fingerprint::data_declaration_product_fingerprint(&product, store);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::DataDeclaration(product.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

pub fn query_enum_declaration(
    db: &mut SemanticDb,
    product: Arc<crate::db::product::EnumDeclarationProduct>,
    store: &TypeStore,
) -> QueryOutcome<Arc<crate::db::product::EnumDeclarationProduct>> {
    query_enum_declaration_with_dependencies(db, product, store, Vec::new())
}

pub fn query_enum_declaration_with_dependencies(
    db: &mut SemanticDb,
    product: Arc<crate::db::product::EnumDeclarationProduct>,
    store: &TypeStore,
    dependencies: Vec<DependencyEdge>,
) -> QueryOutcome<Arc<crate::db::product::EnumDeclarationProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::EnumDeclaration(product.info.owner.clone());
    let input_fingerprint = crate::db::fingerprint::enum_declaration_input_fingerprint(&product, store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|p| p.as_enum_declaration()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = crate::db::fingerprint::enum_declaration_product_fingerprint(&product, store);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::EnumDeclaration(product.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

pub fn query_enum_requirements(
    db: &mut SemanticDb,
    owner: DeclarationId,
    product: Arc<crate::db::product::EnumRequirementsProduct>,
) -> QueryOutcome<Arc<crate::db::product::EnumRequirementsProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::EnumRequirements(owner.clone());
    let input_fingerprint = crate::db::fingerprint::enum_requirements_input_fingerprint(&owner);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|p| p.as_enum_requirements()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = crate::db::fingerprint::enum_requirements_product_fingerprint(&product);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::EnumRequirements(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes one checked source type-member signature under its stable declaration identity.
pub fn query_type_member_declaration(
    db: &mut SemanticDb,
    unit: Option<&ParsedModuleUnit>,
    product: Arc<crate::db::product::TypeMemberDeclarationProduct>,
) -> QueryOutcome<Arc<crate::db::product::TypeMemberDeclarationProduct>> {
    query_type_member_declaration_with_dependencies(db, unit, product, Vec::new())
}

pub fn query_type_member_declaration_with_dependencies(
    db: &mut SemanticDb,
    unit: Option<&ParsedModuleUnit>,
    product: Arc<crate::db::product::TypeMemberDeclarationProduct>,
    dependencies: Vec<DependencyEdge>,
) -> QueryOutcome<Arc<crate::db::product::TypeMemberDeclarationProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::TypeMemberDeclaration(product.id.clone());
    let input_fingerprint = crate::db::fingerprint::type_member_declaration_input_fingerprint(unit, &product);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_type_member_declaration()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = crate::db::fingerprint::type_member_declaration_product_fingerprint(&product);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::TypeMemberDeclaration(product.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes the ordinary module binding handoff for static-body consumers.
pub fn query_module_static_binding_catalog(
    db: &mut SemanticDb,
    product: Arc<crate::module_bindings::ModuleStaticBindingCatalog>,
) -> QueryOutcome<Arc<crate::module_bindings::ModuleStaticBindingCatalog>> {
    let query_start = Instant::now();
    let key = QueryKey::ModuleStaticBindingCatalog(product.module().clone());
    let input_fingerprint = product.input_fingerprint();
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_module_static_binding_catalog()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = product.product_fingerprint();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::ModuleStaticBindingCatalog(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes the ordinary module binding handoff for static-body consumers.
pub fn query_module_static_bindings(
    db: &mut SemanticDb,
    product: Arc<crate::module_bindings::ModuleStaticBindingIndex>,
    store: &TypeStore,
) -> QueryOutcome<Arc<crate::module_bindings::ModuleStaticBindingIndex>> {
    let query_start = Instant::now();
    let key = QueryKey::ModuleStaticBindings(product.module().clone());
    let input_fingerprint = product.input_fingerprint(store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_module_static_bindings()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = product.product_fingerprint(store);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::ModuleStaticBindings(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes the sole cached owner of ordinary checker facts for one static body.
/// Every recorded semantic dependency and the module binding handoff must be
/// current before the body product can be reused or published.
pub fn query_checked_static_body(
    db: &mut SemanticDb,
    product: Arc<crate::static_definition::CheckedStaticBody>,
    inputs: &FormalQueryInputs<'_>,
    store: &mut TypeStore,
) -> QueryOutcome<Arc<crate::static_definition::CheckedStaticBody>> {
    let query_start = Instant::now();
    let key = QueryKey::CheckedStaticBody(product.owner.clone());
    let input_fingerprint = crate::db::fingerprint::checked_static_body_input_fingerprint(&product);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_checked_static_body()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let mut semantic_dependencies = product.dependencies.iter().cloned().collect::<BTreeSet<_>>();
    semantic_dependencies.insert(crate::checker::analysis::SemanticDependency::ModuleStaticBindings(
        product.owner.0.module.clone(),
    ));
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    for semantic_dependency in semantic_dependencies {
        match ensure_formal_semantic_dependency_current(db, &semantic_dependency, inputs, store, None, None) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
        let dependency_key = semantic_dependency_query_key(&semantic_dependency);
        if dependency_key == key {
            return query_failure(db, key, "checked static body captured a self-dependency");
        }
        if let crate::checker::analysis::SemanticDependency::ConformanceDispatch(impl_id) = &semantic_dependency {
            let Some(fingerprint) = inputs.conformance_semantics.and_then(|view| view.fingerprint_for(impl_id)) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            recorder.record(dependency_key, fingerprint);
        } else if let crate::checker::analysis::SemanticDependency::TraitDispatchBucket(bucket_key) = &semantic_dependency {
            let Some(fingerprint) = inputs.conformance_semantics.map(|view| view.bucket_fingerprint(bucket_key)) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            recorder.record(dependency_key, fingerprint);
        } else if let Err(error) = db.record_dependency(&mut recorder, dependency_key) {
            return query_failure(db, key, error);
        }
    }
    let dependencies = recorder.finish();
    let product_fingerprint =
        match crate::db::fingerprint::checked_static_body_product_fingerprint(&product, store, inputs.static_values, &inputs.linked.universe) {
            Ok(fingerprint) => fingerprint,
            Err(error) => return query_failure(db, key, error),
        };
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CheckedStaticBody(product.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Returns a current checked-body product when its exact source and dependency
/// fingerprints remain valid. Session builders call this before constructing a
/// checker context so valid bodies avoid being analyzed again.
pub fn cached_checked_static_body(
    db: &mut SemanticDb,
    owner: &crate::static_definition::StaticBodyId,
    input_fingerprint: InputFingerprint,
) -> Option<Arc<crate::static_definition::CheckedStaticBody>> {
    let query_start = Instant::now();
    let key = QueryKey::CheckedStaticBody(owner.clone());
    if !validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        return None;
    }
    let product = db.product(&key).and_then(|value| value.as_checked_static_body()).cloned();
    if product.is_some() {
        db.metrics().record_hit();
    }
    product
}

/// Returns a current static constant product when its exact source and dependency
/// fingerprints remain valid.
pub fn cached_static_constant(
    db: &mut SemanticDb,
    id: &crate::static_constant::StaticConstantId,
    input_fingerprint: InputFingerprint,
) -> Option<Arc<crate::static_constant::StaticConstantProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::StaticConstant(id.clone());
    if !validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        return None;
    }
    let product = db.product(&key).and_then(|value| value.as_static_constant()).cloned();
    if product.is_some() {
        db.metrics().record_hit();
    }
    product
}

/// Publishes one checked static constant product under its stable identity.
/// Every recorded semantic dependency must be current before the constant product
/// can be reused or published.
pub fn query_static_constant(
    db: &mut SemanticDb,
    product: Arc<crate::static_constant::StaticConstantProduct>,
    value_store: &crate::static_value::StaticValueStore,
    inputs: &FormalQueryInputs<'_>,
    type_store: &mut TypeStore,
) -> QueryOutcome<Arc<crate::static_constant::StaticConstantProduct>> {
    query_static_constant_with_execution_dependencies(db, product, value_store, inputs, type_store, &std::collections::BTreeSet::new())
}

/// Static evaluation may execute checked source callables. These are local
/// execution dependencies, not reusable imported StaticConstant roots.
pub(crate) fn query_static_constant_with_execution_dependencies(
    db: &mut SemanticDb,
    product: Arc<crate::static_constant::StaticConstantProduct>,
    value_store: &crate::static_value::StaticValueStore,
    inputs: &FormalQueryInputs<'_>,
    type_store: &mut TypeStore,
    execution_dependencies: &std::collections::BTreeSet<CallableId>,
) -> QueryOutcome<Arc<crate::static_constant::StaticConstantProduct>> {
    let query_start = Instant::now();
    match &product.outcome {
        crate::static_eval::StaticEvalOutcome::Cancelled => return QueryOutcome::Cancelled,
        crate::static_eval::StaticEvalOutcome::BudgetExceeded(report) => {
            return QueryOutcome::BudgetExceeded(report.clone());
        }
        _ => {}
    }
    let key = QueryKey::StaticConstant(product.id.clone());
    let input_fingerprint = product.checked.as_ref().map_or(crate::db::key::InputFingerprint::ZERO, |c| c.input_fingerprint);
    let retained_execution_frontier = db
        .index()
        .dependencies_of(&key)
        .into_iter()
        .flatten()
        .filter_map(|edge| match &edge.dependency {
            QueryKey::CallableBody(callable) => Some(callable.clone()),
            _ => None,
        })
        .collect::<std::collections::BTreeSet<_>>();
    let execution_frontier_matches = &retained_execution_frontier == execution_dependencies;
    if execution_frontier_matches && validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_static_constant()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if !matches!(product.outcome, crate::static_eval::StaticEvalOutcome::Recursive(_)) {
        if let Some(checked) = &product.checked {
            for semantic_dependency in checked.dependencies.iter() {
                match ensure_formal_semantic_dependency_current(db, semantic_dependency, inputs, type_store, None, None) {
                    QueryOutcome::Ready(()) => {}
                    QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                    QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report.clone()),
                    QueryOutcome::Blocked(reason) => {
                        if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                            eprintln!("static constant {key:?} blocked on {semantic_dependency:?}: {reason:?}");
                        }
                        return QueryOutcome::Blocked(reason);
                    }
                    QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
                }
                let dependency_key = semantic_dependency_query_key(semantic_dependency);
                if dependency_key == key {
                    return query_failure(db, key, "static constant captured a self-dependency");
                }
                if let crate::checker::analysis::SemanticDependency::StaticConstant(imported_id) = semantic_dependency
                    && !db.is_dependency_current(&dependency_key)
                {
                    let Some(imported) = imported_static_constant_leaf(inputs.imported_static_constants, imported_id) else {
                        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
                    };
                    let fingerprint = match crate::db::fingerprint::static_constant_product_fingerprint(
                        imported,
                        inputs.static_values,
                        type_store,
                        &inputs.linked.universe,
                    ) {
                        Ok(fingerprint) => fingerprint,
                        Err(error) => return query_failure(db, key, error),
                    };
                    recorder.record(dependency_key, fingerprint);
                } else if let crate::checker::analysis::SemanticDependency::ConformanceDispatch(impl_id) = semantic_dependency {
                    let Some(fingerprint) = inputs.conformance_semantics.and_then(|view| view.fingerprint_for(impl_id)) else {
                        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
                    };
                    recorder.record(dependency_key, fingerprint);
                } else if let crate::checker::analysis::SemanticDependency::TraitDispatchBucket(bucket_key) = semantic_dependency {
                    let Some(fingerprint) = inputs.conformance_semantics.map(|view| view.bucket_fingerprint(bucket_key)) else {
                        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
                    };
                    recorder.record(dependency_key, fingerprint);
                } else if let Err(error) = db.record_dependency(&mut recorder, dependency_key) {
                    return query_failure(db, key, error);
                }
            }
        }
    } else {
        if let Some(checked) = &product.checked {
            for semantic_dependency in checked.dependencies.iter() {
                let dependency_key = semantic_dependency_query_key(semantic_dependency);
                if dependency_key == key {
                    continue;
                }
                if db.is_dependency_current(&dependency_key) {
                    let _ = db.record_dependency(&mut recorder, dependency_key);
                }
            }
        }
    }
    for callable in execution_dependencies {
        let dependency = QueryKey::CallableBody(callable.clone());
        if !db.is_current(&dependency) {
            return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(dependency)));
        }
        if let Err(error) = db.record_dependency(&mut recorder, dependency) {
            return query_failure(db, key, error);
        }
    }
    let dependencies = recorder.finish();
    let product_fingerprint = match crate::db::fingerprint::static_constant_product_fingerprint(&product, value_store, type_store, &inputs.linked.universe) {
        Ok(fingerprint) => fingerprint,
        Err(error) => return query_failure(db, key, error),
    };
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::StaticConstant(product.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes one checked static definition product under its declaration identity.
pub fn query_static_definition(
    db: &mut SemanticDb,
    product: Arc<crate::static_definition::StaticDefinitionProduct>,
    store: &TypeStore,
    values: &crate::static_value::StaticValueStore,
    projects: &telos_modules::ProjectUniverse,
) -> QueryOutcome<Arc<crate::static_definition::StaticDefinitionProduct>> {
    query_static_definition_with_dependencies(db, product, store, values, projects, Vec::new())
}

pub fn query_static_definition_with_dependencies(
    db: &mut SemanticDb,
    product: Arc<crate::static_definition::StaticDefinitionProduct>,
    store: &TypeStore,
    values: &crate::static_value::StaticValueStore,
    projects: &telos_modules::ProjectUniverse,
    dependencies: Vec<DependencyEdge>,
) -> QueryOutcome<Arc<crate::static_definition::StaticDefinitionProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::StaticDefinition(product.definition.id.clone());
    let input_fingerprint = crate::db::fingerprint::static_definition_input_fingerprint(&product, store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start)
        && let Some(cached) = db.product(&key).and_then(|value| value.as_static_definition())
        && static_definition_outcome_matches(cached, &product, store, values, projects)
    {
        db.metrics().record_hit();
        return QueryOutcome::Ready(cached.clone());
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = match crate::db::fingerprint::static_definition_product_fingerprint(&product, store, values, projects) {
        Ok(fingerprint) => fingerprint,
        Err(error) => return query_failure(db, key, error),
    };
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::StaticDefinition(product.clone()),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Reports whether a cached static-definition product publishes the same
/// outcome as a freshly resolved one.
///
/// The input fingerprint covers only the definition's own source, so an edit
/// to a provider it reads (an alias target, a static-case catalog) can change
/// the resolved alias form or diagnostics without changing that input. The
/// fresh product is already computed; the cached one is reused only when it
/// is interchangeable with it.
fn static_definition_outcome_matches(
    cached: &crate::static_definition::StaticDefinitionProduct,
    fresh: &crate::static_definition::StaticDefinitionProduct,
    store: &TypeStore,
    values: &crate::static_value::StaticValueStore,
    projects: &telos_modules::ProjectUniverse,
) -> bool {
    let Ok(cached_fingerprint) = crate::db::fingerprint::static_definition_product_fingerprint(cached, store, values, projects) else {
        return false;
    };
    let Ok(fresh_fingerprint) = crate::db::fingerprint::static_definition_product_fingerprint(fresh, store, values, projects) else {
        return false;
    };
    cached_fingerprint == fresh_fingerprint && cached.alias_info == fresh.alias_info && cached.diagnostics == fresh.diagnostics
}

/// Publishes a type-alias static definition formed with owner-relative
/// computed Record-key facts and records the exact semantic products selected
/// while checking those keys.
pub fn query_static_definition_with_record_key_projections(
    db: &mut SemanticDb,
    product: Arc<crate::static_definition::StaticDefinitionProduct>,
    projections: &crate::static_key::ProjectedRecordKeySet<'_>,
    alias_dependencies: &[crate::identity::DeclarationId],
    conformance_semantics: Option<&crate::trait_dispatch::ConformanceSemanticView<'_>>,
    store: &TypeStore,
    values: &crate::static_value::StaticValueStore,
    projects: &telos_modules::ProjectUniverse,
) -> QueryOutcome<Arc<crate::static_definition::StaticDefinitionProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::StaticDefinition(product.definition.id.clone());
    if projections.owner() != &key {
        return query_failure(
            db,
            key.clone(),
            format!("computed Record-key projections belong to {:?}, expected {key:?}", projections.owner()),
        );
    }
    for declaration in alias_dependencies {
        let dependency_key = QueryKey::StaticDefinition(declaration.clone());
        if dependency_key == key {
            return query_failure(db, key, "static definition projection captured a self-dependency");
        }
        if !db.is_dependency_current(&dependency_key) {
            return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
        }
    }
    for dependency in projections.dependencies() {
        let dependency_key = semantic_dependency_query_key(&dependency);
        if dependency_key == key {
            return query_failure(db, key, "static definition key projection captured a self-dependency");
        }
        if let crate::checker::analysis::SemanticDependency::ConformanceDispatch(impl_id) = dependency {
            if conformance_semantics.and_then(|view| view.fingerprint_for(&impl_id)).is_none() {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            }
        } else if let crate::checker::analysis::SemanticDependency::TraitDispatchBucket(_) = dependency {
            if conformance_semantics.is_none() {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            }
        } else if !db.is_dependency_current(&dependency_key) {
            return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
        }
    }

    let input_fingerprint = crate::db::fingerprint::signature_projection_input_fingerprint(
        crate::db::fingerprint::static_definition_input_fingerprint(&product, store),
        Some(projections),
        store,
    );
    if validate_reuse_timed(db, &key, input_fingerprint, query_start)
        && let Some(cached) = db.product(&key).and_then(|value| value.as_static_definition())
    {
        db.metrics().record_hit();
        return QueryOutcome::Ready(cached.clone());
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    for declaration in alias_dependencies {
        if let Err(error) = db.record_dependency(&mut recorder, QueryKey::StaticDefinition(declaration.clone())) {
            return query_failure(db, key, error);
        }
    }
    for dependency in projections.dependencies() {
        let dependency_key = semantic_dependency_query_key(&dependency);
        if let crate::checker::analysis::SemanticDependency::ConformanceDispatch(impl_id) = dependency {
            let Some(fingerprint) = conformance_semantics.and_then(|view| view.fingerprint_for(&impl_id)) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            recorder.record(dependency_key, fingerprint);
        } else if let crate::checker::analysis::SemanticDependency::TraitDispatchBucket(bucket_key) = dependency {
            let Some(fingerprint) = conformance_semantics.map(|view| view.bucket_fingerprint(&bucket_key)) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            recorder.record(dependency_key, fingerprint);
        } else if let Err(error) = db.record_dependency(&mut recorder, dependency_key) {
            return query_failure(db, key, error);
        }
    }
    let product_fingerprint = match crate::db::fingerprint::static_definition_product_fingerprint(&product, store, values, projects) {
        Ok(fingerprint) => fingerprint,
        Err(error) => return query_failure(db, key, error),
    };
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::StaticDefinition(product.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes source-structural case membership before payload signature checks.
pub fn query_static_domain_case_catalog(
    db: &mut SemanticDb,
    product: Arc<crate::static_case::StaticDomainCaseCatalogProduct>,
) -> QueryOutcome<Arc<crate::static_case::StaticDomainCaseCatalogProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::StaticDomainCaseCatalog(product.domain.clone());
    let input_fingerprint = crate::db::fingerprint::static_domain_case_catalog_input_fingerprint(&product);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_static_domain_case_catalog()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = crate::db::fingerprint::static_domain_case_catalog_product_fingerprint(&product);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::StaticDomainCaseCatalog(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes one checked static-case constructor contract.
pub fn query_static_case_signature(
    db: &mut SemanticDb,
    unit: &ParsedModuleUnit,
    product: Arc<crate::static_case::StaticCaseSignatureProduct>,
) -> QueryOutcome<Arc<crate::static_case::StaticCaseSignatureProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::StaticCaseSignature(product.id.clone());
    let input_fingerprint = crate::db::fingerprint::static_case_signature_input_fingerprint(unit, &product);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_static_case_signature()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = crate::db::fingerprint::static_case_signature_product_fingerprint(&product);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::StaticCaseSignature(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes the checked case set for one associated static-domain declaration.
pub fn query_associated_static_domain_declaration(
    db: &mut SemanticDb,
    unit: &ParsedModuleUnit,
    product: Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>,
    store: &TypeStore,
) -> QueryOutcome<Arc<crate::db::product::AssociatedStaticDomainDeclarationProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::AssociatedStaticDomainDeclaration(product.id.clone());
    let input_fingerprint = crate::db::fingerprint::associated_static_domain_declaration_input_fingerprint(unit, &product, store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_associated_static_domain_declaration()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = crate::db::fingerprint::associated_static_domain_declaration_product_fingerprint(&product, store);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::AssociatedStaticDomainDeclaration(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

pub fn query_associated_surface(
    db: &mut SemanticDb,
    surface: Arc<crate::associated::AssociatedSurface>,
) -> QueryOutcome<Arc<crate::associated::AssociatedSurface>> {
    let query_start = Instant::now();
    let key = QueryKey::AssociatedSurface(surface.owner.clone());
    let input_fingerprint = crate::db::fingerprint::associated_surface_input_fingerprint(&surface);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|p| p.as_associated_surface()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let recorder = crate::db::DependencyRecorder::new(key.clone());
    let product_fingerprint = crate::db::fingerprint::associated_surface_product_fingerprint(&surface);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::AssociatedSurface(surface.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(surface)
}

/// Inputs for one declaration-surface query.
pub struct DeclarationSurfaceQuery<'a> {
    pub decl_id: DeclarationId,
    pub unit: Arc<ParsedModuleUnit>,
    pub linked_interface: Arc<LinkedModuleInterface>,
    pub store: &'a mut TypeStore,
    pub hierarchy: &'a dyn TypeHierarchy,
    pub resolver: &'a dyn TypeResolver,
    pub declarations: &'a DeclarationTypeTable,
    pub field_signatures: Option<&'a crate::signature::FieldSignatureTable>,
    pub callable_signatures: Option<&'a crate::signature::CallableSignatureTable>,
    pub type_aliases: Option<&'a crate::type_alias::TypeAliasTable>,
    pub linked: Option<&'a LinkedProgram>,
    pub import_products: Option<&'a BTreeMap<telos_modules::identity::ImportSiteId, Arc<telos_modules::resolver::ImportResolutionProduct>>>,
}

fn unavailable_computed_signature_owner(
    db: &SemanticDb,
    declaration: &DeclarationId,
    class_def: &ClassDef,
    field_signatures: Option<&crate::signature::FieldSignatureTable>,
    _callable_signatures: Option<&crate::signature::CallableSignatureTable>,
) -> Option<QueryKey> {
    for member in &class_def.members {
        let owner = match member {
            telos_ast::ast::ClassMember::Field(_) | telos_ast::ast::ClassMember::StoredProperty(_)
                if crate::checker::declaration_signature::field_id_for_member(declaration, member)
                    .and(match member {
                        telos_ast::ast::ClassMember::Field(field) => field.annotation.as_ref(),
                        telos_ast::ast::ClassMember::StoredProperty(property) => property.annotation.as_ref(),
                        _ => None,
                    })
                    .is_some_and(crate::checker::declaration_signature::annotation_has_computed_record_key) =>
            {
                let field = crate::checker::declaration_signature::field_id_for_member(declaration, member)?;
                let key = QueryKey::FieldSignature(field.clone());
                let published = field_signatures.and_then(|signatures| signatures.get(&field)).is_some();
                Some((published, key))
            }
            _ if crate::checker::declaration_signature::callable_id_for_member_in(declaration, &class_def.members, member).is_some()
                && crate::checker::declaration_signature::callable_type_annotations(member)
                    .into_iter()
                    .any(crate::checker::declaration_signature::annotation_has_computed_record_key) =>
            {
                let callable = crate::checker::declaration_signature::callable_id_for_member_in(declaration, &class_def.members, member)?;
                let key = QueryKey::CallableDeclarationContract(callable);
                let published = db.product(&key).and_then(|product| product.as_callable_declaration_contract()).is_some();
                Some((published, key))
            }
            _ => None,
        };
        let Some((present_in_table, key)) = owner else {
            continue;
        };
        let current_in_db = db.is_dependency_current(&key);
        if !present_in_table || !current_in_db {
            return Some(key);
        }
    }
    None
}

fn declaration_signature_owner_diagnostics(
    db: &SemanticDb,
    declaration: &DeclarationId,
    class_def: &ClassDef,
    field_signatures: Option<&crate::signature::FieldSignatureTable>,
    _callable_signatures: Option<&crate::signature::CallableSignatureTable>,
) -> Result<Vec<SemanticDiagnostic>, QueryKey> {
    let mut diagnostics = Vec::new();
    for member in &class_def.members {
        let owner = match member {
            telos_ast::ast::ClassMember::Field(_) | telos_ast::ast::ClassMember::StoredProperty(_) => field_signatures.and_then(|signatures| {
                crate::checker::declaration_signature::field_id_for_member(declaration, member)
                    .filter(|field| signatures.get(field).is_some())
                    .map(|field| QueryKey::FieldSignature(field.clone()))
            }),
            _ => crate::checker::declaration_signature::callable_id_for_member_in(declaration, &class_def.members, member)
                .map(QueryKey::CallableDeclarationContract),
        };
        let Some(key) = owner else {
            continue;
        };
        if !db.is_dependency_current(&key) {
            return Err(key);
        }
        let owner_diagnostics = db.product(&key).and_then(|product| match &key {
            QueryKey::FieldSignature(_) => product.as_field_signature_diagnostics(),
            QueryKey::CallableDeclarationContract(_) => product.as_callable_declaration_contract_diagnostics(),
            _ => None,
        });
        let Some(owner_diagnostics) = owner_diagnostics else {
            return Err(key);
        };
        for diagnostic in owner_diagnostics.iter() {
            if !diagnostics.contains(diagnostic) {
                diagnostics.push(diagnostic.clone());
            }
        }
    }
    Ok(diagnostics)
}

fn ensure_semantic_dependency_current(
    db: &mut SemanticDb,
    dependency: &crate::checker::analysis::SemanticDependency,
    linked: Option<&LinkedProgram>,
    declarations: &DeclarationTypeTable,
    type_aliases: Option<&crate::type_alias::TypeAliasTable>,
    import_products: Option<&BTreeMap<telos_modules::identity::ImportSiteId, Arc<telos_modules::resolver::ImportResolutionProduct>>>,
    store: Option<&TypeStore>,
    resolver: &dyn TypeResolver,
) -> QueryOutcome<()> {
    match dependency {
        crate::checker::analysis::SemanticDependency::DeclarationShell(declaration) => {
            let key = QueryKey::DeclarationShell(declaration.clone());
            if db.is_dependency_current(&key) {
                return QueryOutcome::Ready(());
            }
            let shell = declarations
                .get(declaration)
                .cloned()
                .map(TypeDeclarationShell::Nominal)
                .or_else(|| type_aliases.and_then(|aliases| aliases.get(declaration).cloned().map(TypeDeclarationShell::Alias)));
            let Some(shell) = shell else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(store) = store else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            match query_declaration_shell(db, Arc::new(shell), store) {
                QueryOutcome::Ready(_) => QueryOutcome::Ready(()),
                QueryOutcome::Cancelled => QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Blocked(reason) => QueryOutcome::Blocked(reason),
                QueryOutcome::Failed(failure) => QueryOutcome::Failed(failure),
            }
        }
        crate::checker::analysis::SemanticDependency::TraitHeader(declaration) => {
            let key = QueryKey::TraitHeader(declaration.clone());
            if db.is_dependency_current(&key) && db.product(&key).and_then(|product| product.as_trait_header()).is_some() {
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            }
        }
        crate::checker::analysis::SemanticDependency::LinkedInterface(module) => {
            let key = QueryKey::LinkedInterface(module.clone());
            if db.is_dependency_current(&key) {
                return QueryOutcome::Ready(());
            }
            let Some(linked) = linked else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            match ensure_linked_interface(db, module, linked) {
                QueryOutcome::Ready(_) => QueryOutcome::Ready(()),
                QueryOutcome::Cancelled => QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Blocked(reason) => QueryOutcome::Blocked(reason),
                QueryOutcome::Failed(failure) => QueryOutcome::Failed(failure),
            }
        }
        crate::checker::analysis::SemanticDependency::LinkedName(mod_id, name) => {
            let key = QueryKey::LinkedName(mod_id.clone(), name.clone());
            if db.is_dependency_current(&key) {
                return QueryOutcome::Ready(());
            }
            let Some(linked) = linked else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let prelude = crate::prelude::PreludeTypeMap::shared_canonical_universe();
            match query_linked_name(db, mod_id.clone(), name.clone(), linked, declarations, &prelude) {
                QueryOutcome::Ready(_) => QueryOutcome::Ready(()),
                QueryOutcome::Cancelled => QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Blocked(reason) => QueryOutcome::Blocked(reason),
                QueryOutcome::Failed(failure) => QueryOutcome::Failed(failure),
            }
        }
        crate::checker::analysis::SemanticDependency::PublicExport(mod_id, selector) => {
            let key = QueryKey::PublicExport(mod_id.clone(), selector.clone());
            if db.is_dependency_current(&key) {
                return QueryOutcome::Ready(());
            }
            match query_public_export(db, mod_id.clone(), selector.clone(), resolver) {
                QueryOutcome::Ready(_) => QueryOutcome::Ready(()),
                QueryOutcome::Cancelled => QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Blocked(reason) => QueryOutcome::Blocked(reason),
                QueryOutcome::Failed(failure) => QueryOutcome::Failed(failure),
            }
        }
        crate::checker::analysis::SemanticDependency::ResolvedImport(site) => {
            let key = QueryKey::ResolvedImport(site.clone());
            if db.is_dependency_current(&key) {
                return QueryOutcome::Ready(());
            }
            let Some(import_products) = import_products else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(product) = import_products.get(site).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            match query_resolved_import(db, site.clone(), product) {
                QueryOutcome::Ready(_) => QueryOutcome::Ready(()),
                QueryOutcome::Cancelled => QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Blocked(reason) => QueryOutcome::Blocked(reason),
                QueryOutcome::Failed(failure) => QueryOutcome::Failed(failure),
            }
        }
        crate::checker::analysis::SemanticDependency::HierarchyEdge(declaration) => {
            let key = QueryKey::HierarchyEdge(declaration.clone());
            if db.is_dependency_current(&key) {
                return QueryOutcome::Ready(());
            }
            if db.query_state(&key).is_some() {
                let mut visiting = BTreeSet::new();
                if revalidate_existing_query_dependency(db, &key, &mut visiting) {
                    return QueryOutcome::Ready(());
                }
            }
            QueryOutcome::Blocked(BlockReason::SuppressedDependency)
        }
        crate::checker::analysis::SemanticDependency::DeclarationSurface(declaration) => {
            let key = QueryKey::DeclarationSurface(declaration.clone());
            if db.is_dependency_current(&key) {
                return QueryOutcome::Ready(());
            }
            if db.query_state(&key).is_some() {
                let mut visiting = BTreeSet::new();
                if revalidate_existing_query_dependency(db, &key, &mut visiting) {
                    return QueryOutcome::Ready(());
                }
            }
            QueryOutcome::Blocked(BlockReason::SuppressedDependency)
        }
        crate::checker::analysis::SemanticDependency::ConstructorInitialization(_) => QueryOutcome::Blocked(BlockReason::SuppressedDependency),
        _ => QueryOutcome::Ready(()),
    }
}

fn unit_outcome<T>(outcome: QueryOutcome<T>) -> QueryOutcome<()> {
    match outcome {
        QueryOutcome::Ready(_) => QueryOutcome::Ready(()),
        QueryOutcome::Cancelled => QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(failure) => QueryOutcome::Failed(failure),
    }
}

fn ensure_dependency_state_current(db: &SemanticDb, key: &QueryKey) -> QueryOutcome<()> {
    if db.is_dependency_current(key) {
        QueryOutcome::Ready(())
    } else {
        QueryOutcome::Failed(format!(
            "semantic dependency {key:?} was not current after replay in revision {:?}",
            db.revision()
        ))
    }
}

/// Replays one formal semantic dependency using the complete current workspace
/// inputs. Every typed dependency has one owner query here, so body refresh,
/// cached-body validation, and publication all share the same currentness rule.
pub(crate) fn ensure_formal_semantic_dependency_current(
    db: &mut SemanticDb,
    dependency: &crate::checker::analysis::SemanticDependency,
    inputs: &FormalQueryInputs<'_>,
    store: &mut TypeStore,
    proof_budget: Option<&mut QueryBudget>,
    proof_cancel: Option<&CancellationToken>,
) -> QueryOutcome<()> {
    ensure_formal_semantic_dependency_current_with_policy(db, dependency, inputs, store, proof_budget, proof_cancel, false)
}

fn ensure_formal_semantic_dependency_current_with_policy(
    db: &mut SemanticDb,
    dependency: &crate::checker::analysis::SemanticDependency,
    inputs: &FormalQueryInputs<'_>,
    store: &mut TypeStore,
    proof_budget: Option<&mut QueryBudget>,
    proof_cancel: Option<&CancellationToken>,
    expose_body_dispatch_owner: bool,
) -> QueryOutcome<()> {
    let key = semantic_dependency_query_key(dependency);
    // A publication can revoke an already checked query in the same revision.
    // Replay its retained dependencies first: an unchanged intermediate need
    // not invoke its provider simply because a transitive input was examined.
    if db.needs_current_revalidation(&key) {
        let _ = revalidate_existing_query_dependency(db, &key, &mut BTreeSet::new());
    }
    if db.is_dependency_current(&key) {
        if let crate::checker::analysis::SemanticDependency::TraitDispatchBucket(bucket_key) = dependency {
            let Some(view) = inputs.conformance_semantics else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            if db.ready_product_fingerprint(&key) == Some(view.bucket_fingerprint(bucket_key)) {
                return QueryOutcome::Ready(());
            }
        } else if let crate::checker::analysis::SemanticDependency::ConformanceDispatch(head) = dependency {
            let Some(view) = inputs.conformance_semantics else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            if view.fingerprint_for(head) == db.dependency_fingerprint(&key) {
                return QueryOutcome::Ready(());
            }
        } else {
            return QueryOutcome::Ready(());
        }
    }

    let outcome = match dependency {
        crate::checker::analysis::SemanticDependency::DeclarationShell(_) => unit_outcome(ensure_semantic_dependency_current(
            db,
            dependency,
            Some(inputs.linked),
            inputs.declarations,
            Some(inputs.type_aliases),
            Some(inputs.import_products),
            Some(store),
            inputs.base_resolver,
        )),
        crate::checker::analysis::SemanticDependency::CallableDeclarationContract(callable) => {
            unit_outcome(ensure_callable_declaration_contract_with_inputs(db, callable, inputs, store))
        }
        crate::checker::analysis::SemanticDependency::CallableSignature(callable) => {
            if !inputs.sources.contains_key(callable.module()) && callable.module().project == telos_modules::ProjectIdentity::Universe {
                return QueryOutcome::Ready(());
            }
            let Some(unit) = inputs.sources.get(callable.module()).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let sig_outcome = query_callable_signature_with_inputs(
                db,
                callable.clone(),
                unit,
                SignatureQueryInputs {
                    store,
                    hierarchy: inputs.hierarchy,
                    resolver: inputs.base_resolver,
                    record_key_projections: None,
                    declarations: inputs.declarations,
                    linked: Some(inputs.linked),
                    type_aliases: Some(inputs.type_aliases),
                    import_products: Some(inputs.import_products),
                    trait_surfaces: inputs.conformance_semantics.map(|view| view.trait_surfaces),
                },
            );
            match sig_outcome {
                QueryOutcome::Ready(signature) => {
                    let effective_state = inputs
                        .callable_signatures
                        .and_then(|table| table.get(callable))
                        .filter(|table_sig| table_sig.declaration_contract() == signature.declaration_contract())
                        .filter(|table_sig| {
                            table_sig.return_validation != signature.return_validation || table_sig.inferred_return != signature.inferred_return
                        })
                        .map(|table_sig| (table_sig.return_validation, table_sig.inferred_return.clone()));
                    if let Some((return_validation, inferred_return)) = effective_state {
                        unit_outcome(query_callable_effective_signature(db, store, callable, return_validation, inferred_return))
                    } else {
                        QueryOutcome::Ready(())
                    }
                }
                other => unit_outcome(other),
            }
        }
        crate::checker::analysis::SemanticDependency::FieldSignature(field) => {
            if !inputs.sources.contains_key(&field.owner.module) && field.owner.module.project == telos_modules::ProjectIdentity::Universe {
                return QueryOutcome::Ready(());
            }
            let Some(unit) = inputs.sources.get(&field.owner.module).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_field_signature_with_inputs(
                db,
                field.clone(),
                unit,
                SignatureQueryInputs {
                    store,
                    hierarchy: inputs.hierarchy,
                    resolver: inputs.base_resolver,
                    record_key_projections: None,
                    declarations: inputs.declarations,
                    linked: Some(inputs.linked),
                    type_aliases: Some(inputs.type_aliases),
                    import_products: Some(inputs.import_products),
                    trait_surfaces: inputs.conformance_semantics.map(|view| view.trait_surfaces),
                },
            ))
        }
        crate::checker::analysis::SemanticDependency::ConstructorInitialization(owner) => {
            let Some(table) = inputs.constructor_initializations else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let paths = table
                .iter()
                .filter(|(factory, _)| factory.owner == *owner)
                .map(|(_, product)| product.clone())
                .collect::<Vec<_>>()
                .into_boxed_slice();
            unit_outcome(query_constructor_initialization_owner(
                db,
                Arc::new(crate::db::product::ConstructorInitializationOwnerProduct { owner: owner.clone(), paths }),
            ))
        }
        crate::checker::analysis::SemanticDependency::DeclarationSurface(declaration) => {
            if !inputs.sources.contains_key(&declaration.module) && declaration.module.project == telos_modules::ProjectIdentity::Universe {
                return QueryOutcome::Ready(());
            }
            let Some(unit) = inputs.sources.get(&declaration.module).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(linked_module) = inputs.linked.modules.get(&declaration.module) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            if let Some(class_def) = class_definition_for(&unit, declaration) {
                for member in &class_def.members {
                    match member {
                        telos_ast::ast::ClassMember::Field(_) | telos_ast::ast::ClassMember::StoredProperty(_) => {
                            if matches!(member, telos_ast::ast::ClassMember::StoredProperty(property) if matches!(&property.backing, telos_ast::ast::PropertyBackingSyntax::Existing { .. }))
                            {
                                continue;
                            }
                            if let Some(field_id) = crate::checker::declaration_signature::field_id_for_member(declaration, member)
                                && !db.is_dependency_current(&QueryKey::FieldSignature(field_id.clone()))
                            {
                                match query_field_signature_with_inputs(
                                    db,
                                    field_id,
                                    unit.clone(),
                                    SignatureQueryInputs {
                                        store: &mut *store,
                                        hierarchy: inputs.hierarchy,
                                        resolver: inputs.base_resolver,
                                        record_key_projections: None,
                                        declarations: inputs.declarations,
                                        linked: Some(inputs.linked),
                                        type_aliases: Some(inputs.type_aliases),
                                        import_products: Some(inputs.import_products),
                                        trait_surfaces: inputs.conformance_semantics.map(|view| view.trait_surfaces),
                                    },
                                ) {
                                    QueryOutcome::Ready(_) => {}
                                    other => return unit_outcome(other),
                                }
                            }
                        }
                        _ => {
                            if let Some(callable_id) = crate::checker::declaration_signature::callable_id_for_member_in(declaration, &class_def.members, member)
                                && !db.is_dependency_current(&QueryKey::CallableDeclarationContract(callable_id.clone()))
                            {
                                match ensure_callable_declaration_contract_with_inputs(db, &callable_id, inputs, store) {
                                    QueryOutcome::Ready(_) => {}
                                    other => return unit_outcome(other),
                                }
                            }
                        }
                    }
                }
            }
            unit_outcome(query_declaration_surface(
                db,
                DeclarationSurfaceQuery {
                    decl_id: declaration.clone(),
                    unit,
                    linked_interface: Arc::new(linked_module.interface.clone()),
                    store,
                    hierarchy: inputs.hierarchy,
                    resolver: inputs.base_resolver,
                    declarations: inputs.declarations,
                    field_signatures: inputs.field_signatures,
                    callable_signatures: inputs.callable_signatures,
                    type_aliases: Some(inputs.type_aliases),
                    linked: Some(inputs.linked),
                    import_products: Some(inputs.import_products),
                },
            ))
        }
        crate::checker::analysis::SemanticDependency::TraitHeader(_declaration) => {
            if db.product(&key).and_then(|product| product.as_trait_header()).is_some() {
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            }
        }
        crate::checker::analysis::SemanticDependency::TraitSurface(_) => {
            if db.product(&key).and_then(|product| product.as_trait_surface()).is_some() {
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            }
        }
        crate::checker::analysis::SemanticDependency::ConformanceDispatch(impl_id) => {
            let Some(view) = inputs.conformance_semantics else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(fingerprint) = view.fingerprint_for(impl_id) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            if view.witness_plans.get(impl_id).is_some() {
                if db.dependency_fingerprint(&key) == Some(fingerprint) || (db.ready_product_fingerprint(&key) == Some(fingerprint) && db.validate_ready(&key))
                {
                    QueryOutcome::Ready(())
                } else {
                    QueryOutcome::Blocked(BlockReason::SuppressedDependency)
                }
            } else if view.derived_conformance_rules.get_rule(impl_id).is_some() {
                refresh_guarded_conformance_root(db, impl_id, fingerprint)
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            }
        }
        crate::checker::analysis::SemanticDependency::TraitDispatchBucket(bucket_key) => {
            let Some(view) = inputs.conformance_semantics else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            refresh_trait_dispatch_bucket_root(db, bucket_key, view.bucket_fingerprint(bucket_key))
        }
        crate::checker::analysis::SemanticDependency::GenericConformance(conformance_key) => {
            let Some(view) = inputs.conformance_semantics else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let mut default_budget = QueryBudget::default();
            let budget = proof_budget.unwrap_or(&mut default_budget);
            let default_cancel = CancellationToken::new();
            // Body replay can now demand the exact admitted dispatch owner
            // that prevented a nested generic proof from publishing. Other
            // formal consumers retain the existing conservative policy.
            if expose_body_dispatch_owner {
                refresh_generic_conformance_root_for_settlement(
                    db,
                    conformance_key,
                    view,
                    inputs.declarations,
                    inputs.hierarchy,
                    store,
                    budget,
                    proof_cancel.unwrap_or(&default_cancel),
                )
            } else {
                refresh_generic_conformance_root(
                    db,
                    conformance_key,
                    view,
                    inputs.declarations,
                    inputs.hierarchy,
                    store,
                    budget,
                    proof_cancel.unwrap_or(&default_cancel),
                )
            }
        }
        crate::checker::analysis::SemanticDependency::HierarchyEdge(declaration) => {
            if !inputs.sources.contains_key(&declaration.module) && declaration.module.project == telos_modules::ProjectIdentity::Universe {
                return QueryOutcome::Ready(());
            }
            let Some(unit) = inputs.sources.get(&declaration.module).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(linked_module) = inputs.linked.modules.get(&declaration.module) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_hierarchy_edge(
                db,
                declaration.clone(),
                unit,
                HierarchyEdgeQueryInputs {
                    linked_interface: Arc::new(linked_module.interface.clone()),
                    resolver: inputs.base_resolver,
                    linked: inputs.linked,
                    declarations: inputs.declarations,
                    import_products: inputs.import_products,
                    store: Some(store),
                    hierarchy: Some(inputs.hierarchy),
                },
            ))
        }
        crate::checker::analysis::SemanticDependency::LinkedInterface(_)
        | crate::checker::analysis::SemanticDependency::LinkedName(_, _)
        | crate::checker::analysis::SemanticDependency::PublicExport(_, _)
        | crate::checker::analysis::SemanticDependency::ResolvedImport(_) => unit_outcome(ensure_semantic_dependency_current(
            db,
            dependency,
            Some(inputs.linked),
            inputs.declarations,
            Some(inputs.type_aliases),
            Some(inputs.import_products),
            Some(store),
            inputs.base_resolver,
        )),
        crate::checker::analysis::SemanticDependency::DataDeclaration(declaration) => {
            let Some(table) = inputs.data_semantics else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(info) = table.get(declaration).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_data_declaration(
                db,
                Arc::new(crate::db::product::DataDeclarationProduct {
                    info,
                    diagnostics: Arc::from(Vec::<SemanticDiagnostic>::new().into_boxed_slice()),
                }),
                store,
            ))
        }
        crate::checker::analysis::SemanticDependency::EnumDeclaration(declaration) => {
            let Some(table) = inputs.enum_semantics else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(info) = table.enums.get(declaration).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let variants = info
                .variants
                .iter()
                .filter_map(|variant| table.variants.get(variant).cloned())
                .collect::<Vec<_>>();
            unit_outcome(query_enum_declaration(
                db,
                Arc::new(crate::db::product::EnumDeclarationProduct {
                    info,
                    variants: Arc::from(variants.into_boxed_slice()),
                    diagnostics: Arc::from(Vec::<SemanticDiagnostic>::new().into_boxed_slice()),
                }),
                store,
            ))
        }
        crate::checker::analysis::SemanticDependency::AssociatedSurface(declaration) => {
            let Some(table) = inputs.associated_families else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(surface) = table.surfaces.get(declaration).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_associated_surface(db, surface))
        }
        crate::checker::analysis::SemanticDependency::TypeMemberDeclaration(declaration) => {
            if !inputs.sources.contains_key(&declaration.owner.module) && declaration.owner.module.project == telos_modules::ProjectIdentity::Universe {
                return QueryOutcome::Ready(());
            }
            let Some(table) = inputs.type_member_declarations else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(product) = table.get(declaration).cloned() else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let Some(unit) = inputs.sources.get(&declaration.owner.module) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_type_member_declaration(db, Some(unit), product))
        }
        crate::checker::analysis::SemanticDependency::StaticDomainCaseCatalog(domain) => {
            let Some(product) = inputs.base_resolver.resolve_static_case_catalog(domain) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_static_domain_case_catalog(db, product))
        }
        crate::checker::analysis::SemanticDependency::StaticCaseSignature(case) => {
            let Some(product) = inputs.base_resolver.resolve_static_case_signature(case) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            let module = match &case.domain {
                crate::identity::StaticDomainDeclarationId::Nominal(declaration) => &declaration.module,
                crate::identity::StaticDomainDeclarationId::Associated(declaration) => &declaration.owner.module,
            };
            let Some(unit) = inputs.sources.get(module) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_static_case_signature(db, unit, product))
        }
        crate::checker::analysis::SemanticDependency::StaticDefinition(declaration) => {
            let Some(product) = inputs.base_resolver.resolve_static_definition(declaration) else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_static_definition(db, product, store, inputs.static_values, &inputs.linked.universe))
        }
        crate::checker::analysis::SemanticDependency::ModuleStaticBindingCatalog(module) => {
            let key = QueryKey::ModuleStaticBindingCatalog(module.clone());
            if db.product(&key).and_then(|product| product.as_module_static_binding_catalog()).is_some() && db.validate_ready(&key) {
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            }
        }
        crate::checker::analysis::SemanticDependency::ModuleStaticBindings(module) => {
            let key = QueryKey::ModuleStaticBindings(module.clone());
            if db.product(&key).and_then(|product| product.as_module_static_bindings()).is_some() && db.validate_ready(&key) {
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            }
        }
        crate::checker::analysis::SemanticDependency::StaticConstant(id) => {
            let key = QueryKey::StaticConstant(id.clone());
            if db.product(&key).and_then(|product| product.as_static_constant()).is_some() && db.validate_ready(&key) {
                QueryOutcome::Ready(())
            } else if imported_static_constant_leaf(inputs.imported_static_constants, id).is_some() {
                // Imported artifact constants are authenticated by membership
                // in the immutable external/canonical owner table and retain
                // their source-independent checked authority. The legacy
                // `product.imported` marker belongs to a distinct metadata
                // import route and is not set by the artifact semantic-world
                // importer.
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            }
        }
        crate::checker::analysis::SemanticDependency::ModuleBehaviorCatalog(module) => {
            let surface = inputs.module_behaviors.and_then(|surfaces| surfaces.get(module)).cloned().or_else(|| {
                inputs
                    .sources
                    .get(module)
                    .map(|source| Arc::new(crate::module_functions::ModuleBehaviorSurface::collect(module.clone(), &source.program).table))
            });
            let Some(surface) = surface else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_module_behavior_catalog(db, surface))
        }
        crate::checker::analysis::SemanticDependency::ModuleBehaviorRoute(module, selector) => {
            let surface = inputs.module_behaviors.and_then(|surfaces| surfaces.get(module)).cloned().or_else(|| {
                inputs
                    .sources
                    .get(module)
                    .map(|source| Arc::new(crate::module_functions::ModuleBehaviorSurface::collect(module.clone(), &source.program).table))
            });
            let Some(surface) = surface else {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            };
            unit_outcome(query_module_behavior_route(db, &surface, selector.clone()))
        }
    };

    if matches!(dependency, crate::checker::analysis::SemanticDependency::StaticConstant(_)) {
        if db.is_dependency_current(&key) {
            return ensure_dependency_state_current(db, &key);
        }
        return outcome;
    }

    match outcome {
        QueryOutcome::Ready(()) => ensure_dependency_state_current(db, &key),
        other => other,
    }
}

fn imported_static_constant_leaf<'a>(
    constants: Option<&'a crate::static_constant::StaticConstantTable>,
    id: &crate::static_constant::StaticConstantId,
) -> Option<&'a crate::static_constant::StaticConstantProduct> {
    let product = constants?.get(id)?.as_ref();
    product.is_authoritative_reduced_leaf(id).then_some(product)
}

/// Publishes or revalidates the canonical fingerprint owner for one dispatch
/// bucket. Publishing a changed root preserves incoming client edges, allowing
/// each dependent body to compare the fingerprint it observed and recompute
/// only when that exact bucket changed.
pub(crate) fn refresh_trait_dispatch_bucket_root(
    db: &mut SemanticDb,
    bucket_key: &crate::trait_dispatch::TraitDispatchBucketKey,
    fingerprint: crate::db::ProductFingerprint,
) -> QueryOutcome<()> {
    let key = QueryKey::TraitDispatchBucket(bucket_key.clone());
    if db.ready_product_fingerprint(&key) == Some(fingerprint) && db.validate_ready(&key) {
        return QueryOutcome::Ready(());
    }

    let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
    bucket_key.hash(&mut hasher);
    let input_fingerprint = InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()));
    if let Err(error) = db.publish_observed_ready(
        key.clone(),
        db.revision(),
        input_fingerprint,
        fingerprint,
        crate::db::state::QueryValue::from_bytes([]),
        Vec::<crate::db::SemanticObservation>::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(())
}

/// Publish a live-only guarded discovery root. Its fingerprint is independent
/// of the existing portable explicit candidate bucket.
pub(crate) fn refresh_derived_dispatch_candidates_root(
    db: &mut SemanticDb,
    selector: &telos_common::selector::Selector,
    side: crate::identity::DispatchSide,
    fingerprint: ProductFingerprint,
) -> QueryOutcome<()> {
    let key = QueryKey::DerivedDispatchCandidates(selector.clone(), side);
    if db.ready_product_fingerprint(&key) == Some(fingerprint) && db.validate_ready(&key) {
        return QueryOutcome::Ready(());
    }
    let mut hasher = StableHasher::new();
    key.hash(&mut hasher);
    let input = InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()));
    if let Err(error) = db.publish_observed_ready(
        key.clone(),
        db.revision(),
        input,
        fingerprint,
        crate::db::state::QueryValue::from_bytes([]),
        Vec::<crate::db::SemanticObservation>::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(())
}

/// Publish session-local discovery membership, independent of proof results.
pub(crate) fn refresh_conformance_discovery_root(
    db: &mut SemanticDb,
    discovery: &crate::impls::ConformanceDiscoveryKey,
    fingerprint: ProductFingerprint,
) -> QueryOutcome<()> {
    let key = QueryKey::ConformanceDiscovery(discovery.clone());
    if db.ready_product_fingerprint(&key) == Some(fingerprint) && db.validate_ready(&key) {
        return QueryOutcome::Ready(());
    }
    let mut hasher = StableHasher::new();
    key.hash(&mut hasher);
    let input = InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()));
    if let Err(error) = db.publish_observed_ready(
        key.clone(),
        db.revision(),
        input,
        fingerprint,
        crate::db::state::QueryValue::from_bytes([]),
        Vec::<crate::db::SemanticObservation>::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(())
}

/// Publishes the source-owned, body-independent conformance-candidate
/// catalog for one module. Negative generic-conformance proofs observe this
/// root so adding/removing/changing a formal conformance contribution wakes
/// the exact proof consumers without depending on the late editor source index.
pub(crate) fn refresh_conformance_candidate_catalog_root(db: &mut SemanticDb, shard: &crate::semantic_shard::ModuleSemanticStructureShard) -> QueryOutcome<()> {
    let key = QueryKey::ConformanceCandidateCatalog(shard.module.clone());

    let mut input_hasher = StableHasher::new();
    "conformance-candidate-catalog-input-v1".hash(&mut input_hasher);
    shard.module.hash(&mut input_hasher);
    shard.conformance_formal_fingerprints.len().hash(&mut input_hasher);
    for (implementation, fingerprint) in shard.conformance_formal_fingerprints.iter() {
        implementation.hash(&mut input_hasher);
        fingerprint.hash(&mut input_hasher);
    }
    let input = InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(input_hasher.finish128()));

    let mut product_hasher = StableHasher::new();
    "conformance-candidate-catalog-product-v1".hash(&mut product_hasher);
    shard.module.hash(&mut product_hasher);
    shard.conformance_formal_fingerprints.len().hash(&mut product_hasher);
    for (implementation, fingerprint) in shard.conformance_formal_fingerprints.iter() {
        implementation.hash(&mut product_hasher);
        fingerprint.hash(&mut product_hasher);
    }
    let product = ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(product_hasher.finish128()));

    if db.ready_product_fingerprint(&key) == Some(product) && db.validate_reuse(&key, input) {
        return QueryOutcome::Ready(());
    }
    if let Err(error) = db.publish_observed_ready(
        key.clone(),
        db.revision(),
        input,
        product,
        crate::db::state::QueryValue::from_bytes([]),
        Vec::<crate::db::SemanticObservation>::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(())
}

/// Publishes the exact fingerprint of an already-formed guarded rule. Rule
/// formation remains owned by the conformance phase; consumers own no copy of
/// its proof and must not invent a different fingerprint.
pub(crate) fn refresh_guarded_conformance_root(
    db: &mut SemanticDb,
    head: &crate::identity::ConformanceHeadId,
    fingerprint: ProductFingerprint,
) -> QueryOutcome<()> {
    let key = QueryKey::ConformanceDispatch(head.clone());
    if db.local_query_state(&key).is_none() {
        if let Some(immutable) = db.dependency_fingerprint(&key) {
            return if immutable == fingerprint {
                QueryOutcome::Ready(())
            } else {
                query_failure(db, key, "guarded rule conflicts with immutable dependency evidence")
            };
        }
    }
    let mut hasher = StableHasher::new();
    "guarded-conformance-dispatch".hash(&mut hasher);
    head.hash(&mut hasher);
    let input = InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()));
    if db.ready_product_fingerprint(&key) == Some(fingerprint) && db.validate_reuse(&key, input) {
        return QueryOutcome::Ready(());
    }
    if let Err(error) = db.publish_observed_ready(
        key.clone(),
        db.revision(),
        input,
        fingerprint,
        crate::db::state::QueryValue::from_bytes([]),
        Vec::<crate::db::SemanticObservation>::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(())
}

/// Session-local discovery authority prepared once for a proposition.
/// Both input identity and dependency capture consume this inventory. An
/// unresolved candidate is not a missing candidate, and the inherited
/// fallback depends on target-wide membership and inspected trait surfaces.
#[derive(Default)]
struct GenericConformanceDiscoveryFrontier {
    exact: crate::impls::ConformanceDiscovery,
    inherited: Option<crate::impls::ConformanceDiscovery>,
    partitions: BTreeMap<crate::impls::ConformanceDiscoveryKey, ProductFingerprint>,
    surfaces: BTreeMap<DeclarationId, Option<ProductFingerprint>>,
    inherited_heads: BTreeSet<crate::identity::ConformanceHeadId>,
}

fn prepare_generic_conformance_discovery(
    key: &crate::generic_evidence::GenericConformanceKey,
    view: &crate::trait_dispatch::ConformanceSemanticView<'_>,
    store: &mut TypeStore,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
) -> Result<GenericConformanceDiscoveryFrontier, DiscoveryStop> {
    let mut peak = 0;
    control.enter(depth, &mut peak)?;
    let mut frontier = GenericConformanceDiscoveryFrontier::default();
    let mut surface_reads = BTreeSet::from([key.trait_ref.declaration.clone()]);
    let mut discovery_reads = BTreeSet::new();
    if let crate::types::parameter::TypeTerm::Canonical(target) = key.subject {
        frontier.exact = view
            .conformance_index
            .query_exact_controlled(store, target, &key.trait_ref, Some(&mut discovery_reads), control, depth, &mut peak)?;
        if frontier.exact.matches.is_empty() {
            let inherited = view.conformance_index.query_inherited_target_controlled(
                store,
                target,
                &key.trait_ref.declaration,
                view.trait_surfaces,
                Some(&mut discovery_reads),
                Some(&mut surface_reads),
                control,
                depth,
                &mut peak,
            )?;
            for head in &inherited.matches {
                control.step()?;
                if head.exact_trait_ref.declaration == key.trait_ref.declaration {
                    continue;
                }
                let closure = crate::traits::instantiated_supertrait_closure_controlled(
                    view.trait_surfaces,
                    &head.exact_trait_ref,
                    store,
                    Some(&mut surface_reads),
                    control,
                    depth + 1,
                    &mut peak,
                )?;
                // Only heads that can actually supply a parent witness need
                // exact plan authority. Undecided parent comparison is
                // represented by the discovery and surface observations.
                if closure.as_ref().is_some_and(|parents| parents.contains(&key.trait_ref)) {
                    frontier.inherited_heads.insert(head.head_id.clone());
                }
            }
            for unresolved in &inherited.unresolved {
                control.step()?;
                if unresolved.declaration != key.trait_ref.declaration {
                    let _ = crate::traits::instantiated_supertrait_closure_controlled(
                        view.trait_surfaces,
                        unresolved,
                        store,
                        Some(&mut surface_reads),
                        control,
                        depth + 1,
                        &mut peak,
                    )?;
                }
            }
            frontier.inherited = Some(inherited);
        }
    }
    for partition in discovery_reads {
        control.step()?;
        let fingerprint = view.conformance_index.discovery_fingerprint_controlled(&partition, control)?;
        frontier.partitions.insert(partition, fingerprint);
    }
    for declaration in surface_reads {
        control.step()?;
        let fingerprint = view
            .trait_surfaces
            .get(&declaration)
            .map(|surface| crate::db::fingerprint::trait_surface_product_fingerprint(surface, store));
        frontier.surfaces.insert(declaration, fingerprint);
    }
    control.poll()?;
    Ok(frontier)
}

fn generic_conformance_input_fingerprint(
    key: &crate::generic_evidence::GenericConformanceKey,
    view: &crate::trait_dispatch::ConformanceSemanticView<'_>,
    _store: &TypeStore,
    frontier: &GenericConformanceDiscoveryFrontier,
    control: &mut DiscoveryControl<'_>,
) -> Result<InputFingerprint, DiscoveryStop> {
    control.poll()?;
    let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
    "generic-conformance-discovery-frontier-v2".hash(&mut hasher);
    key.hash(&mut hasher);
    frontier.partitions.hash(&mut hasher);
    frontier.surfaces.hash(&mut hasher);

    // Include exact substitutions and unresolved applications, not just
    // admitted head IDs. Partition identity also retains excluded/ineligible
    // source headers and catches the emergence of a third-module subtrait.
    let mut hash_discovery = |discovery: &crate::impls::ConformanceDiscovery, hasher: &mut StableHasher| -> Result<(), DiscoveryStop> {
        discovery.matches.len().hash(hasher);
        for head in &discovery.matches {
            control.step()?;
            head.head_id.hash(hasher);
            head.exact_target.hash(hasher);
            head.exact_trait_ref.hash(hasher);
            let mut bindings = head.impl_bindings.iter().collect::<Vec<_>>();
            bindings.sort_unstable_by_key(|(parameter, _)| **parameter);
            bindings.hash(hasher);
        }
        for _ in &discovery.unresolved {
            control.step()?;
        }
        discovery.unresolved.hash(hasher);
        Ok(())
    };
    hash_discovery(&frontier.exact, &mut hasher)?;
    frontier.inherited.is_some().hash(&mut hasher);
    if let Some(inherited) = &frontier.inherited {
        hash_discovery(inherited, &mut hasher)?;
    }
    for head in frontier.exact.matches.iter().map(|head| &head.head_id).chain(frontier.inherited_heads.iter()) {
        control.step()?;
        head.hash(&mut hasher);
        view.fingerprint_for(head).hash(&mut hasher);
    }

    // The proof engine tests only rules for this trait, then substitutes the
    // exact target into each candidate. Hashing this trait-local candidate
    // superset is conservative and also covers a negative-to-positive change.
    let derived_rules = view.derived_conformance_rules.rules_for_trait(&key.trait_ref.declaration);
    derived_rules.len().hash(&mut hasher);
    for rule in derived_rules {
        control.step()?;
        rule.fingerprint.hash(&mut hasher);
    }

    control.poll()?;
    Ok(InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128())))
}

/// Builds the dependency frontier for one context-independent conformance
/// proposition. The exact and target-wide discovery roots cover membership;
/// inspected trait surfaces cover implication changes, and selected source
/// plans cover witness changes. Module catalogs retain source-owner coverage
/// for guarded rules and nominal declaration inputs.
fn generic_conformance_direct_dependency_edges(
    db: &mut SemanticDb,
    key: &crate::generic_evidence::GenericConformanceKey,
    view: &crate::trait_dispatch::ConformanceSemanticView<'_>,
    store: &mut TypeStore,
    dependent: &QueryKey,
    control: &mut DiscoveryControl<'_>,
) -> Result<Vec<DependencyEdge>, QueryOutcome<()>> {
    let frontier = prepare_generic_conformance_discovery(key, view, store, control, 0).map_err(discovery_stop_outcome)?;
    generic_conformance_direct_dependency_edges_with_frontier(db, key, view, store, dependent, &frontier, control)
}

fn discovery_stop_outcome(stop: DiscoveryStop) -> QueryOutcome<()> {
    match stop {
        DiscoveryStop::Cancelled => QueryOutcome::Cancelled,
        DiscoveryStop::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
        DiscoveryStop::InternalFailure(message) => QueryOutcome::Failed(message),
    }
}

/// A stopped refresh cannot leave a previously Ready root authorized as
/// though the new discovery inventory were complete.
fn finish_conformance_refresh_outcome(db: &mut SemanticDb, key: QueryKey, outcome: QueryOutcome<()>) -> QueryOutcome<()> {
    match outcome {
        QueryOutcome::Cancelled => query_cancelled(db, key),
        QueryOutcome::BudgetExceeded(report) => query_budget_exceeded(db, key, report),
        QueryOutcome::Failed(message) => query_failure(db, key, message),
        other => other,
    }
}

fn generic_conformance_direct_dependency_edges_with_frontier(
    db: &mut SemanticDb,
    key: &crate::generic_evidence::GenericConformanceKey,
    view: &crate::trait_dispatch::ConformanceSemanticView<'_>,
    store: &mut TypeStore,
    dependent: &QueryKey,
    frontier: &GenericConformanceDiscoveryFrontier,
    control: &mut DiscoveryControl<'_>,
) -> Result<Vec<DependencyEdge>, QueryOutcome<()>> {
    control.poll().map_err(discovery_stop_outcome)?;
    let mut recorder = crate::db::DependencyRecorder::new(dependent.clone());

    for (partition, &fingerprint) in &frontier.partitions {
        control.step().map_err(discovery_stop_outcome)?;
        match refresh_conformance_discovery_root(db, partition, fingerprint) {
            QueryOutcome::Ready(()) => {}
            other => return Err(other),
        }
        let root = QueryKey::ConformanceDiscovery(partition.clone());
        let observation = match db.observe_dependency(&root) {
            Ok(observation) if observation.observed_fingerprint == fingerprint => observation,
            _ => return Err(QueryOutcome::Blocked(BlockReason::SuppressedDependency)),
        };
        recorder.record_observation(observation);
    }
    for (declaration, expected) in &frontier.surfaces {
        control.step().map_err(discovery_stop_outcome)?;
        let Some(surface) = view.trait_surfaces.get(declaration) else {
            // No synthetic negative surface product. The proof evaluator
            // retains this missing provider as blockage; the input also
            // distinguishes it from a present surface.
            continue;
        };
        match unit_outcome(query_bootstrap_trait_surface(db, surface.clone(), store)) {
            QueryOutcome::Ready(()) => {}
            other => return Err(other),
        }
        let surface_key = QueryKey::TraitSurface(declaration.clone());
        let observation = match db.observe_dependency(&surface_key) {
            Ok(observation) if Some(observation.observed_fingerprint) == *expected => observation,
            _ => return Err(QueryOutcome::Blocked(BlockReason::SuppressedDependency)),
        };
        recorder.record_observation(observation);
    }

    let mut candidate_source_modules = BTreeSet::from([key.trait_ref.declaration.module.clone()]);
    if let crate::types::parameter::TypeTerm::Canonical(target) = &key.subject
        && let Some((declaration, _)) = store.applied_nominal_static_parts(*target)
    {
        candidate_source_modules.insert(declaration.module);
    }
    for module in candidate_source_modules {
        control.step().map_err(discovery_stop_outcome)?;
        let catalog_key = QueryKey::ConformanceCandidateCatalog(module);
        // Local source modules publish this body-independent root before any
        // conformance proof runs. Imported/canonical modules intentionally have
        // no mutable catalog root because their candidate universe is immutable
        // for the lifetime of this workspace session.
        if db.local_query_state(&catalog_key).is_some() {
            if let Err(error) = db.record_dependency(&mut recorder, catalog_key) {
                return Err(query_failure(db, dependent.clone(), error));
            }
        }
    }

    for head in frontier.exact.matches.iter().map(|head| &head.head_id).chain(frontier.inherited_heads.iter()) {
        control.step().map_err(discovery_stop_outcome)?;
        let dispatch_key = QueryKey::ConformanceDispatch(head.clone());
        let Some(expected_fingerprint) = view.fingerprint_for(head) else {
            return Err(QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(dispatch_key))));
        };
        // A retained matching plan can regain currentness without a new
        // semantic fingerprint. Only its actual owner may replace a
        // differing plan; the proof provider cannot synthesize one.
        if db.dependency_fingerprint(&dispatch_key).is_none() && db.ready_product_fingerprint(&dispatch_key) == Some(expected_fingerprint) {
            db.validate_ready(&dispatch_key);
        }
        let observation = match db.observe_dependency(&dispatch_key) {
            Ok(observation) if observation.observed_fingerprint == expected_fingerprint => observation,
            Ok(_) | Err(_) => return Err(QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(dispatch_key)))),
        };
        recorder.record_observation(observation);
    }

    // Guarded generic-target rules are trait-owned. Existing rules have exact
    // dispatch roots; a newly introduced rule is caught by the trait module's
    // ConformanceCandidateCatalog edge above.
    for rule in view.derived_conformance_rules.rules_for_trait(&key.trait_ref.declaration) {
        control.step().map_err(discovery_stop_outcome)?;
        match refresh_guarded_conformance_root(db, &rule.head_id, rule.fingerprint) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Cancelled => return Err(QueryOutcome::Cancelled),
            QueryOutcome::BudgetExceeded(report) => return Err(QueryOutcome::BudgetExceeded(report)),
            QueryOutcome::Blocked(reason) => return Err(QueryOutcome::Blocked(reason)),
            QueryOutcome::Failed(error) => return Err(QueryOutcome::Failed(error)),
        }
        let dispatch_key = QueryKey::ConformanceDispatch(rule.head_id.clone());
        let observation = match db.observe_dependency(&dispatch_key) {
            Ok(observation) if observation.observed_fingerprint == rule.fingerprint => observation,
            Ok(_) | Err(_) => return Err(QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(dispatch_key)))),
        };
        recorder.record_observation(observation);
    }

    control.poll().map_err(discovery_stop_outcome)?;
    Ok(recorder.finish())
}

fn publish_generic_conformance_suspension(
    db: &mut SemanticDb,
    query_key: QueryKey,
    reason: BlockReason,
    dependencies: Vec<DependencyEdge>,
) -> QueryOutcome<()> {
    let mut normalized = crate::db::DependencyRecorder::new(query_key.clone());
    for edge in dependencies {
        normalized.record(edge.dependency, edge.observed_fingerprint);
    }
    let observations = normalized.finish().into_iter().map(|edge| crate::db::SemanticObservation {
        dependency: edge.dependency,
        observed_fingerprint: edge.observed_fingerprint,
    });
    if let Err(error) = db.publish_observed_blocked(query_key.clone(), db.revision(), reason.clone(), observations) {
        return query_failure(db, query_key, error);
    }
    QueryOutcome::Blocked(reason)
}

fn generic_conformance_proof_fingerprint(
    key: &crate::generic_evidence::GenericConformanceKey,
    proof: &crate::generic_evidence::GenericConformanceProof,
    store: &TypeStore,
) -> ProductFingerprint {
    use crate::generic_evidence::GenericConformanceProof as Proof;
    let identity = crate::conformance_identity::PortableIdentity::new(store);
    let mut hasher = telos_type_meta::stable_hash::StableHasher::new();
    identity.generic_conformance_key(key).hash(&mut hasher);
    match proof {
        Proof::Proven(evidence) => {
            0u8.hash(&mut hasher);
            crate::db::fingerprint::hash_generic_conformance_evidence(evidence, &identity, &mut hasher);
        }
        Proof::Missing => 1u8.hash(&mut hasher),
        Proof::Ambiguous(evidences) => {
            2u8.hash(&mut hasher);
            evidences.len().hash(&mut hasher);
            for evidence in evidences.iter() {
                crate::db::fingerprint::hash_generic_conformance_evidence(evidence, &identity, &mut hasher);
            }
        }
        Proof::Incomplete(impl_id) => {
            3u8.hash(&mut hasher);
            impl_id.hash(&mut hasher);
        }
        Proof::CoherenceConflict(impl_ids) => {
            4u8.hash(&mut hasher);
            impl_ids.hash(&mut hasher);
        }
        Proof::Unknown(reason) => {
            5u8.hash(&mut hasher);
            reason.hash(&mut hasher);
        }
        Proof::Blocked(reason) => {
            6u8.hash(&mut hasher);
            crate::db::fingerprint::hash_block_reason(reason, &mut hasher);
        }
        Proof::Dynamic(obligation) => {
            7u8.hash(&mut hasher);
            obligation.reason.hash(&mut hasher);
        }
        Proof::Cancelled => 8u8.hash(&mut hasher),
        Proof::BudgetExceeded(report) => {
            9u8.hash(&mut hasher);
            crate::db::fingerprint::hash_budget_report(report, &mut hasher);
        }
        Proof::InternalFailure(message) => {
            10u8.hash(&mut hasher);
            message.hash(&mut hasher);
        }
    }
    ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

fn generic_conformance_proof_is_publishable(proof: &crate::generic_evidence::GenericConformanceProof) -> bool {
    !matches!(
        proof,
        crate::generic_evidence::GenericConformanceProof::Cancelled
            | crate::generic_evidence::GenericConformanceProof::BudgetExceeded(_)
            | crate::generic_evidence::GenericConformanceProof::Blocked(_)
            | crate::generic_evidence::GenericConformanceProof::InternalFailure(_)
    )
}

#[allow(clippy::too_many_arguments)]
fn publish_memoized_generic_conformance_node(
    db: &mut SemanticDb,
    key: &crate::generic_evidence::GenericConformanceKey,
    root: &crate::generic_evidence::GenericConformanceKey,
    memo: &BTreeMap<crate::generic_evidence::GenericConformanceKey, crate::generic_evidence::ProofMemoState>,
    edges: &BTreeMap<crate::generic_evidence::GenericConformanceKey, BTreeSet<crate::generic_evidence::GenericConformanceKey>>,
    view: &crate::trait_dispatch::ConformanceSemanticView<'_>,
    store: &mut TypeStore,
    published: &mut BTreeMap<crate::generic_evidence::GenericConformanceKey, ProductFingerprint>,
    visiting: &mut BTreeSet<crate::generic_evidence::GenericConformanceKey>,
    control: &mut DiscoveryControl<'_>,
    depth: u64,
) -> Result<Option<ProductFingerprint>, QueryOutcome<()>> {
    control.enter(depth, &mut 0).map_err(discovery_stop_outcome)?;
    if let Some(fingerprint) = published.get(key).copied() {
        return Ok(Some(fingerprint));
    }
    let Some(crate::generic_evidence::ProofMemoState::Completed(proof)) = memo.get(key) else {
        return Ok(None);
    };
    if !generic_conformance_proof_is_publishable(proof) {
        return Ok(None);
    }
    if key == root || !visiting.insert(key.clone()) {
        return Err(QueryOutcome::Blocked(BlockReason::RecursiveFixpoint));
    }

    let query_key = QueryKey::GenericConformance(key.clone());
    let frontier = prepare_generic_conformance_discovery(key, view, store, control, depth).map_err(discovery_stop_outcome)?;
    let mut dependencies = generic_conformance_direct_dependency_edges_with_frontier(db, key, view, store, &query_key, &frontier, control)?;
    if let Some(children) = edges.get(key) {
        for child in children {
            if let Some(observed_fingerprint) =
                publish_memoized_generic_conformance_node(db, child, root, memo, edges, view, store, published, visiting, control, depth + 1)?
            {
                dependencies.push(DependencyEdge {
                    dependent: query_key.clone(),
                    dependency: QueryKey::GenericConformance(child.clone()),
                    observed_fingerprint,
                });
            }
        }
    }

    dependencies.sort_by(|left, right| left.dependency.cmp(&right.dependency));
    let same_observations = db.index().dependencies_of(&query_key).is_some_and(|current| current == dependencies.as_slice());
    let input_fingerprint = generic_conformance_input_fingerprint(key, view, store, &frontier, control).map_err(discovery_stop_outcome)?;
    let product_fingerprint = generic_conformance_proof_fingerprint(key, proof, store);
    control.poll().map_err(discovery_stop_outcome)?;
    let already_current = same_observations
        && db.ready_product_fingerprint(&query_key) == Some(product_fingerprint)
        && db.validate_reuse(&query_key, input_fingerprint)
        && db.product(&query_key).and_then(|product| product.as_generic_conformance()).is_some();

    if !already_current {
        if db.query_state(&query_key).is_some() {
            db.discard_for_recompute(&query_key);
        }
        let product = Arc::new(crate::db::product::GenericConformanceQueryProduct {
            key: key.clone(),
            proof: proof.clone(),
        });
        if let Err(error) = publish_current_product(
            db,
            query_key.clone(),
            input_fingerprint,
            product_fingerprint,
            SemanticProduct::GenericConformance(product),
            dependencies,
        ) {
            visiting.remove(key);
            return Err(query_failure(db, query_key, error));
        }
    }

    visiting.remove(key);
    published.insert(key.clone(), product_fingerprint);
    Ok(Some(product_fingerprint))
}

/// Re-evaluates the globally cached, context-independent proof for one exact
/// proposition against current session inputs.
///
/// Reuse is decided from direct input identity plus the previously recorded
/// dependency graph before the proof evaluator is constructed. On a miss, one
/// proof session publishes stable nested global propositions from its memo
/// table; lexical assumptions never become database dependencies.
// Non-body formal consumers retain their conservative suppression policy.
// The session settlement driver and body replay consume the exact variant.
pub(crate) fn refresh_generic_conformance_root(
    db: &mut SemanticDb,
    key: &crate::generic_evidence::GenericConformanceKey,
    view: &crate::trait_dispatch::ConformanceSemanticView<'_>,
    declarations: &DeclarationTypeTable,
    hierarchy: &dyn TypeHierarchy,
    store: &mut TypeStore,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> QueryOutcome<()> {
    match refresh_generic_conformance_root_for_settlement(db, key, view, declarations, hierarchy, store, budget, cancel) {
        QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(owner)) if matches!(owner.as_ref(), QueryKey::ConformanceDispatch(_)) => {
            QueryOutcome::Blocked(BlockReason::SuppressedDependency)
        }
        outcome => outcome,
    }
}

/// Settlement variant exposes the exact unavailable conformance authority,
/// including a nested proposition's blocker before the proof has DB edges.
pub(crate) fn refresh_generic_conformance_root_for_settlement(
    db: &mut SemanticDb,
    key: &crate::generic_evidence::GenericConformanceKey,
    view: &crate::trait_dispatch::ConformanceSemanticView<'_>,
    declarations: &DeclarationTypeTable,
    hierarchy: &dyn TypeHierarchy,
    store: &mut TypeStore,
    budget: &mut QueryBudget,
    cancel: &CancellationToken,
) -> QueryOutcome<()> {
    let query_start = Instant::now();
    let query_key = QueryKey::GenericConformance(key.clone());
    if cancel.is_cancelled() {
        return query_cancelled(db, query_key);
    }
    // Revalidate any already-unchanged recorded dependencies whose
    // validated_revision has not yet been bumped to the current revision,
    // refreshing input-driven conformance roots with their current fingerprints
    // rather than blindly calling validate_ready on root queries.
    let stale_dep_keys: Vec<QueryKey> = db
        .index()
        .dependencies_of(&query_key)
        .map(|edges| {
            edges
                .iter()
                .filter(|edge| !db.is_dependency_current(&edge.dependency))
                .map(|edge| edge.dependency.clone())
                .collect()
        })
        .unwrap_or_default();
    if !stale_dep_keys.is_empty() {
        for dep_key in stale_dep_keys {
            match &dep_key {
                QueryKey::ConformanceDiscovery(discovery) => {
                    let fingerprint = view.conformance_index.discovery_fingerprint(discovery);
                    let _ = refresh_conformance_discovery_root(db, discovery, fingerprint);
                }
                QueryKey::DerivedDispatchCandidates(selector, side) => {
                    let fingerprint = view.derived_candidate_fingerprint(selector, *side, store);
                    let _ = refresh_derived_dispatch_candidates_root(db, selector, *side, fingerprint);
                }
                QueryKey::TraitSurface(_)
                | QueryKey::ConformanceDispatch(_)
                | QueryKey::GenericConformance(_)
                | QueryKey::CallableSignature(_)
                | QueryKey::CallableDeclarationContract(_)
                | QueryKey::DeclarationSurface(_)
                | QueryKey::FieldSignature(_)
                | QueryKey::EffectiveWitnessRoute(_) => {
                    let _ = db.validate_ready(&dep_key);
                }
                _ => {}
            }
        }
    }
    let mut control = DiscoveryControl::new(budget, cancel);
    let frontier = match prepare_generic_conformance_discovery(key, view, store, &mut control, 0) {
        Ok(frontier) => frontier,
        Err(stop) => return finish_conformance_refresh_outcome(db, query_key, discovery_stop_outcome(stop)),
    };
    let input_fingerprint = match generic_conformance_input_fingerprint(key, view, store, &frontier, &mut control) {
        Ok(fingerprint) => fingerprint,
        Err(stop) => return finish_conformance_refresh_outcome(db, query_key, discovery_stop_outcome(stop)),
    };
    if let Err(stop) = control.poll() {
        return finish_conformance_refresh_outcome(db, query_key, discovery_stop_outcome(stop));
    }

    if validate_reuse_timed(db, &query_key, input_fingerprint, query_start)
        && db.product(&query_key).and_then(|product| product.as_generic_conformance()).is_some()
    {
        return QueryOutcome::Ready(());
    }

    if cancel.is_cancelled() {
        return query_cancelled(db, query_key);
    }

    // Capture direct authority before proof execution. The prior dependency
    // frontier remains installed until this provider reaches a new terminal
    // state, so recursive suspension cannot erase the edges that wake it.
    let mut dependencies = match generic_conformance_direct_dependency_edges_with_frontier(db, key, view, store, &query_key, &frontier, &mut control) {
        Ok(dependencies) => dependencies,
        Err(outcome) => return finish_conformance_refresh_outcome(db, query_key, outcome),
    };

    drop(frontier);
    let _ = control;
    let mut proof_context = crate::generic_evidence::ConformanceProofContext::new(
        None,
        Some(view.conformance_index),
        Some(view.witness_plans),
        Some(view.trait_surfaces),
        Some(declarations),
        Some(hierarchy),
        Some(store),
    )
    .with_derived_rules(Some(view.derived_conformance_rules))
    .with_budget_and_cancellation(*budget, cancel.clone());

    db.metrics().record_provider_execution(crate::db::QueryKind::GenericConformance);
    let proof = crate::generic_evidence::prove_conformance_with_context(key, &mut proof_context);
    *budget = proof_context.budget;
    let observations = std::mem::take(&mut proof_context.observations);
    let memo = std::mem::take(&mut proof_context.memo);
    drop(proof_context);

    let mut control = DiscoveryControl::new(budget, cancel);
    use crate::generic_evidence::GenericConformanceProof as Proof;
    match &proof {
        Proof::Cancelled => return query_cancelled(db, query_key),
        Proof::BudgetExceeded(report) => {
            return query_budget_exceeded(db, query_key, report.clone());
        }
        Proof::Blocked(reason) => {
            // A blocked global proof is a suspended provider, not a semantic
            // negative. Flatten the direct authorities of every nested global
            // proposition it reached into the wake-up frontier; additionally
            // retain exact child proof products that are already publishable.
            for proposition in &observations.propositions {
                let nested = match generic_conformance_direct_dependency_edges(db, proposition, view, store, &query_key, &mut control) {
                    Ok(dependencies) => dependencies,
                    Err(outcome) => return finish_conformance_refresh_outcome(db, query_key, outcome),
                };
                dependencies.extend(nested);
                let nested_key = QueryKey::GenericConformance(proposition.clone());
                if let Ok(observation) = db.observe_dependency(&nested_key) {
                    dependencies.push(DependencyEdge {
                        dependent: query_key.clone(),
                        dependency: observation.dependency,
                        observed_fingerprint: observation.observed_fingerprint,
                    });
                }
            }
            if let Err(stop) = control.poll() {
                return finish_conformance_refresh_outcome(db, query_key, discovery_stop_outcome(stop));
            }
            return publish_generic_conformance_suspension(db, query_key, reason.clone(), dependencies);
        }
        Proof::InternalFailure(message) => {
            return query_failure(db, query_key, message.to_string());
        }
        _ => {}
    }

    let normalized_root = observations.root.as_ref().unwrap_or(key);
    let mut published = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    if let Some(children) = observations.edges.get(normalized_root) {
        for child in children {
            if let Some(observed_fingerprint) = match publish_memoized_generic_conformance_node(
                db,
                child,
                normalized_root,
                &memo,
                &observations.edges,
                view,
                store,
                &mut published,
                &mut visiting,
                &mut control,
                1,
            ) {
                Ok(fingerprint) => fingerprint,
                Err(QueryOutcome::Blocked(BlockReason::RecursiveFixpoint)) => {
                    for proposition in &observations.propositions {
                        let nested = match generic_conformance_direct_dependency_edges(db, proposition, view, store, &query_key, &mut control) {
                            Ok(dependencies) => dependencies,
                            Err(outcome) => return finish_conformance_refresh_outcome(db, query_key, outcome),
                        };
                        dependencies.extend(nested);
                    }
                    if let Err(stop) = control.poll() {
                        return finish_conformance_refresh_outcome(db, query_key, discovery_stop_outcome(stop));
                    }
                    return publish_generic_conformance_suspension(db, query_key, BlockReason::RecursiveFixpoint, dependencies);
                }
                Err(other) => return finish_conformance_refresh_outcome(db, query_key, other),
            } {
                dependencies.push(DependencyEdge {
                    dependent: query_key.clone(),
                    dependency: QueryKey::GenericConformance(child.clone()),
                    observed_fingerprint,
                });
            }
        }
    }

    let proof_fingerprint = generic_conformance_proof_fingerprint(key, &proof, store);
    if let Err(stop) = control.poll() {
        return finish_conformance_refresh_outcome(db, query_key, discovery_stop_outcome(stop));
    }
    let product = Arc::new(crate::db::product::GenericConformanceQueryProduct { key: key.clone(), proof });
    if let Err(error) = publish_current_product(
        db,
        query_key.clone(),
        input_fingerprint,
        proof_fingerprint,
        SemanticProduct::GenericConformance(product),
        dependencies,
    ) {
        return query_failure(db, query_key, error);
    }
    QueryOutcome::Ready(())
}

/// The cached replay boundary distinguishes valid observations from a frontier
/// that must be reconstructed. Temporary unavailability of an exact body
/// owner remains Blocked, not evidence that the observed owner has disappeared.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum CachedFormalDependencyReplay {
    Replayed,
    RequiresRecomputation,
}

/// Body replay exposes exact conformance-dispatch and static-constant owners
/// when their providers are temporarily unavailable, so the session can wait
/// on the selected owner instead of treating it as an untracked suppression.
fn attribute_body_dispatch_block(reason: BlockReason, dependency: &QueryKey) -> BlockReason {
    if matches!(reason, BlockReason::SuppressedDependency)
        && matches!(
            dependency,
            QueryKey::ConformanceDispatch(_) | QueryKey::GenericConformance(_) | QueryKey::StaticConstant(_)
        )
    {
        BlockReason::UnavailableSemanticOwner(Box::new(dependency.clone()))
    } else {
        reason
    }
}

/// Replays retained dependencies without discarding the old graph. A retired
/// exact conformance head cannot become Ready in this admission universe, and
/// an unavailable static constant must keep its exact owner identity for the
/// session scheduler. Leave stale observations installed so normal validation
/// rejects reuse and the provider can replace the frontier from current facts.
pub(crate) fn try_revalidate_cached_formal_semantic_dependencies(
    db: &mut SemanticDb,
    key: &QueryKey,
    inputs: &FormalQueryInputs<'_>,
    store: &mut TypeStore,
    mut proof_budget: Option<&mut QueryBudget>,
    proof_cancel: Option<&CancellationToken>,
) -> QueryOutcome<CachedFormalDependencyReplay> {
    let dependencies = db
        .index()
        .dependencies_of(key)
        .map(|edges| {
            edges
                .iter()
                .filter(|edge| !db.is_dependency_current(&edge.dependency))
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if dependencies.is_empty() {
        return QueryOutcome::Ready(CachedFormalDependencyReplay::Replayed);
    }
    if let Some(view) = inputs.conformance_semantics {
        for edge in &dependencies {
            let QueryKey::ConformanceDispatch(head) = &edge.dependency else {
                continue;
            };
            if db.local_query_state(&edge.dependency).is_none()
                && !db.is_dependency_current(&edge.dependency)
                && view.conformance_index.get(head).is_none()
                && view.witness_plans.get(head).is_none()
                && view.derived_conformance_rules.get_rule(head).is_none()
            {
                // Retirement retains incoming observations. Waiting for the
                // removed positive root would strand its consumer forever.
                // Do not replay other edges from this obsolete frontier.
                if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                    eprintln!("cached formal replay requires recomputation: {key:?} -> {:?}", edge.dependency);
                }
                return QueryOutcome::Ready(CachedFormalDependencyReplay::RequiresRecomputation);
            }
        }
    }
    for edge in dependencies {
        if db.is_dependency_current(&edge.dependency) {
            continue;
        }
        if let QueryKey::ConformanceDiscovery(discovery) = &edge.dependency {
            let Some(view) = inputs.conformance_semantics else {
                db.discard_for_recompute(key);
                return QueryOutcome::Ready(CachedFormalDependencyReplay::RequiresRecomputation);
            };
            let fingerprint = view.conformance_index.discovery_fingerprint(discovery);
            match refresh_conformance_discovery_root(db, discovery, fingerprint) {
                QueryOutcome::Ready(()) => continue,
                QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                QueryOutcome::Failed(error) => return QueryOutcome::Failed(error),
            }
        }
        if let QueryKey::DerivedDispatchCandidates(selector, side) = &edge.dependency {
            let Some(view) = inputs.conformance_semantics else {
                db.discard_for_recompute(key);
                return QueryOutcome::Ready(CachedFormalDependencyReplay::RequiresRecomputation);
            };
            let fingerprint = view.derived_candidate_fingerprint(selector, *side, store);
            match refresh_derived_dispatch_candidates_root(db, selector, *side, fingerprint) {
                QueryOutcome::Ready(()) => continue,
                QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                QueryOutcome::Failed(error) => return QueryOutcome::Failed(error),
            }
        }
        let Some(dependency) = semantic_dependency_from_query_key(&edge.dependency) else {
            continue;
        };
        match ensure_formal_semantic_dependency_current_with_policy(
            db,
            &dependency,
            inputs,
            store,
            proof_budget.as_deref_mut(),
            proof_cancel,
            matches!(key, QueryKey::CallableBody(_)),
        ) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => {
                if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                    eprintln!("cached formal replay blocked: {key:?} -> {:?}: {reason:?}", edge.dependency);
                }
                let reason = if matches!(key, QueryKey::CallableBody(_)) {
                    attribute_body_dispatch_block(reason, &edge.dependency)
                } else {
                    reason
                };
                return QueryOutcome::Blocked(reason);
            }
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
    }
    QueryOutcome::Ready(CachedFormalDependencyReplay::Replayed)
}

/// Replays every semantic dependency recorded by a cached formal query.
/// A retired observation is left installed to force a normal cache miss.
/// Other suppressed dependencies retain the existing provider-level recovery
/// behavior; session preflight still defers them until their owner is ready.
pub(crate) fn ensure_cached_formal_semantic_dependencies_current(
    db: &mut SemanticDb,
    key: &QueryKey,
    inputs: &FormalQueryInputs<'_>,
    store: &mut TypeStore,
    proof_budget: Option<&mut QueryBudget>,
    proof_cancel: Option<&CancellationToken>,
) -> QueryOutcome<()> {
    match try_revalidate_cached_formal_semantic_dependencies(db, key, inputs, store, proof_budget, proof_cancel) {
        QueryOutcome::Ready(_) => QueryOutcome::Ready(()),
        QueryOutcome::Blocked(BlockReason::SuppressedDependency) => {
            db.discard_for_recompute(key);
            QueryOutcome::Ready(())
        }
        QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(owner))
            if matches!(key, QueryKey::CallableBody(_)) && matches!(owner.as_ref(), QueryKey::ConformanceDispatch(_)) =>
        {
            // The body provider is already being invoked. Its retained
            // frontier may belong to an older source body: do not strand a
            // changed body on a dependency it no longer consumes. Session
            // preflight still returns the exact conformance blocker without
            // discarding. Static-constant owner blockers remain exact here so
            // session preflight can install a waiter for their provider.
            db.discard_for_recompute(key);
            QueryOutcome::Ready(())
        }
        QueryOutcome::Blocked(reason) => QueryOutcome::Blocked(reason),
        QueryOutcome::Cancelled => QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Failed(failure) => QueryOutcome::Failed(failure),
    }
}

fn ensure_cached_semantic_dependencies_current(
    db: &mut SemanticDb,
    key: &QueryKey,
    linked: Option<&LinkedProgram>,
    declarations: &DeclarationTypeTable,
    type_aliases: Option<&crate::type_alias::TypeAliasTable>,
    import_products: Option<&BTreeMap<telos_modules::identity::ImportSiteId, Arc<telos_modules::resolver::ImportResolutionProduct>>>,
    store: Option<&TypeStore>,
    resolver: &dyn TypeResolver,
) -> QueryOutcome<()> {
    let dependencies = db.index().dependencies_of(key).map(|edges| edges.to_vec()).unwrap_or_default();
    for edge in dependencies {
        let Some(dependency) = semantic_dependency_from_query_key(&edge.dependency) else {
            continue;
        };
        match ensure_semantic_dependency_current(db, &dependency, linked, declarations, type_aliases, import_products, store, resolver) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(BlockReason::SuppressedDependency) => {
                db.discard_for_recompute(key);
                return QueryOutcome::Ready(());
            }
            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
    }
    QueryOutcome::Ready(())
}

/// Evaluates or computes the source member surface for one declaration.
pub fn query_declaration_surface(db: &mut SemanticDb, query: DeclarationSurfaceQuery<'_>) -> QueryOutcome<Arc<DeclarationSurface>> {
    let query_start = Instant::now();
    let DeclarationSurfaceQuery {
        decl_id,
        unit,
        linked_interface,
        store,
        hierarchy,
        resolver,
        declarations,
        field_signatures,
        callable_signatures,
        type_aliases,
        linked,
        import_products,
    } = query;
    let key = QueryKey::DeclarationSurface(decl_id.clone());
    if unit.id != decl_id.module || linked_interface.module != decl_id.module {
        return query_failure(db, key, format!("declaration-surface query inputs do not belong to declaration {decl_id:?}"));
    }

    let class_def = class_definition_for(&unit, &decl_id);
    let enum_def = enum_definition_for(&unit, &decl_id);
    let data_def = data_definition_for(&unit, &decl_id);
    if class_def.is_none() && enum_def.is_none() && data_def.is_none() {
        return query_failure(db, key, format!("source declaration {decl_id:?} was not found in its parsed module"));
    }

    let Some(declaration_info) = declarations.get(&decl_id).cloned() else {
        return query_failure(db, key, format!("declaration metadata was not found for {decl_id:?}"));
    };
    if let Some(class_def) = class_def
        && let Some(owner) = unavailable_computed_signature_owner(db, &decl_id, class_def, field_signatures, callable_signatures)
    {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(owner)));
    }
    let (input_fingerprint, signature_diagnostics) = if let Some(class_def) = class_def {
        let signature_diagnostics = match declaration_signature_owner_diagnostics(db, &decl_id, class_def, field_signatures, callable_signatures) {
            Ok(diagnostics) => diagnostics,
            Err(owner) => return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(owner))),
        };
        let input_fingerprint = crate::db::fingerprint::declaration_surface_source_input_fingerprint(&unit, &decl_id, class_def);
        (
            crate::db::fingerprint::input_fingerprint_with_diagnostics(input_fingerprint, &signature_diagnostics),
            signature_diagnostics,
        )
    } else if enum_def.is_some() {
        (crate::db::fingerprint::declaration_surface_root_input_fingerprint(&decl_id, 1), Vec::new())
    } else {
        debug_assert!(data_def.is_some(), "data declaration checked above");
        (crate::db::fingerprint::declaration_surface_root_input_fingerprint(&decl_id, 2), Vec::new())
    };

    match query_declaration_shell(db, Arc::new(TypeDeclarationShell::Nominal(declaration_info)), store) {
        QueryOutcome::Ready(_) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => {
            return QueryOutcome::Blocked(reason);
        }
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }

    match query_linked_interface(db, linked_interface.module.clone(), linked_interface.clone()) {
        QueryOutcome::Ready(_) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }

    match ensure_cached_semantic_dependencies_current(db, &key, linked, declarations, type_aliases, import_products, Some(store), resolver) {
        QueryOutcome::Ready(()) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => {
            return QueryOutcome::Blocked(reason);
        }
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }

    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_declaration_surface()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    // Semantic resolution is query-owned and only runs after the source-contract
    // cache lookup misses. Body-only source edits therefore avoid this branch.
    let mut parent_dispatch = crate::dispatch::SurfaceDispatchResolver::new();
    let parent_product = if let Some(parent) = hierarchy.superclass(&decl_id) {
        let is_cyclic_ancestor = {
            let mut visited = BTreeSet::from([decl_id.clone()]);
            let mut cursor = Some(parent);
            let mut cyclic = false;
            while let Some(ancestor) = cursor {
                if !visited.insert(ancestor.clone()) {
                    cyclic = true;
                    break;
                }
                cursor = hierarchy.superclass(ancestor);
            }
            cyclic
        };
        if is_cyclic_ancestor {
            None
        } else {
            let parent_key = QueryKey::DeclarationSurface(parent.clone());
            if !db.is_dependency_current(&parent_key) && db.query_state(&parent_key).is_some() {
                let mut visiting = BTreeSet::new();
                let _ = revalidate_existing_query_dependency(db, &parent_key, &mut visiting);
            }
            if db.is_dependency_current(&parent_key) {
                if let Some(product) = db.product(&parent_key).and_then(|product| product.as_declaration_surface_product()) {
                    for route in product.effective_routes.iter() {
                        parent_dispatch.register_effective_route((**route).clone());
                    }
                    Some(parent.clone())
                } else {
                    None
                }
            } else if db.query_state(&parent_key).is_some() {
                return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
            } else {
                None
            }
        }
    } else {
        None
    };
    let (computed_surface, mut computed_diagnostics, mut captured_dependencies, generated_signatures, effective_routes) = {
        let mut context =
            crate::checker::context::CheckingContext::new_with_dispatch_ref(store, hierarchy, resolver, declarations, &parent_dispatch, decl_id.module.clone());
        if let Some(field_signatures) = field_signatures {
            context.attach_field_signatures(field_signatures);
        }
        if let Some(callable_signatures) = callable_signatures {
            context.attach_callable_signatures(callable_signatures);
        }
        let mut generated_signatures = Vec::new();
        if let Some(class_def) = class_def {
            let signatures = crate::checker::declaration::register_class_surface(&mut context, class_def);
            // Explicit members own their canonical signature queries; only the
            // accessors generated by stored properties and delegations are
            // published through this product.
            generated_signatures.extend(signatures.into_values().filter(|signature| {
                !class_def.members.iter().any(|member| {
                    crate::checker::declaration_signature::callable_id_for_member_in(&decl_id, &class_def.members, member)
                        .is_some_and(|callable| callable == signature.callable)
                })
            }));
        } else {
            // Enum and data roots own no class-style primary behavior surface
            // here. Enum behavior and inherent impl behavior are composed by
            // their dedicated semantic passes, while data components remain
            // first-class data witnesses rather than fabricated getters.
            context.register_surface(decl_id.clone(), DeclarationSurface::new(Some(decl_id.clone())));
        }
        let computed_surface = context.dispatch_ref().get_surface(&decl_id).cloned();
        let effective_routes = [crate::identity::DispatchSide::Instance, crate::identity::DispatchSide::Class]
            .into_iter()
            .flat_map(|side| context.dispatch_ref().effective_routes_for(&decl_id, side))
            .collect::<Vec<_>>();
        let captured_dependencies = context.semantic_dependencies_snapshot();
        let diagnostics = context.diagnostics;
        (computed_surface, diagnostics, captured_dependencies, generated_signatures, effective_routes)
    };
    if let Some(parent) = parent_product {
        captured_dependencies.insert(crate::checker::analysis::SemanticDependency::DeclarationSurface(parent));
    }
    let Some(computed_surface) = computed_surface else {
        return query_failure(db, key, format!("declaration-surface query did not publish {decl_id:?}"));
    };
    for diagnostic in signature_diagnostics {
        if computed_diagnostics.contains(&diagnostic) {
            continue;
        }
        let insertion = computed_diagnostics
            .iter()
            .position(|existing| existing.primary_range.start > diagnostic.primary_range.start)
            .unwrap_or(computed_diagnostics.len());
        computed_diagnostics.insert(insertion, diagnostic);
    }
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    let mut semantic_dependencies = std::collections::BTreeSet::new();
    semantic_dependencies.insert(crate::checker::analysis::SemanticDependency::DeclarationShell(decl_id.clone()));
    semantic_dependencies.extend(captured_dependencies);
    for dependency in semantic_dependencies {
        if let crate::checker::analysis::SemanticDependency::HierarchyEdge(declaration) = &dependency
            && declaration == &decl_id
            && !db.is_dependency_current(&QueryKey::HierarchyEdge(declaration.clone()))
            && let (Some(linked), Some(import_products)) = (linked, import_products)
        {
            match query_hierarchy_edge(
                db,
                decl_id.clone(),
                unit.clone(),
                HierarchyEdgeQueryInputs {
                    linked_interface: linked_interface.clone(),
                    resolver,
                    linked,
                    declarations,
                    import_products,
                    store: Some(store),
                    hierarchy: Some(hierarchy),
                },
            ) {
                QueryOutcome::Ready(_) => {}
                QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
            }
        }
        match ensure_semantic_dependency_current(db, &dependency, linked, declarations, type_aliases, import_products, Some(store), resolver) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => {
                return QueryOutcome::Blocked(reason);
            }
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
        let dependency_key = semantic_dependency_query_key(&dependency);
        if dependency_key == key {
            return query_failure(db, key, "declaration surface captured a self-surface dependency");
        }
        if let Err(error) = db.record_dependency(&mut recorder, dependency_key) {
            return query_failure(db, key, error);
        }
    }

    let surface = Arc::new(computed_surface);
    let mut product = DeclarationSurfaceProduct::new(surface.clone(), Arc::from(computed_diagnostics.into_boxed_slice()))
        .with_generated_callable_signatures(generated_signatures);
    product.effective_routes = effective_routes.into();
    let product_fingerprint = crate::db::fingerprint::declaration_surface_product_fingerprint_with_routes(
        &surface,
        |callable| product.generated_callable_signatures.iter().find(|signature| &signature.callable == callable),
        &product.effective_routes,
        store,
    );
    let product = Arc::new(product);
    let dependencies = recorder.finish();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::DeclarationSurface(product),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(surface)
}

/// Publishes the accessor signatures generated by a declaration surface as
/// ordinary `CallableSignature` queries that depend on that surface.
///
/// The surface query product is the single producer; this only mirrors its
/// `generated_callable_signatures` into the database so callers and canonical
/// freeze see the same rows they see for explicit members.
pub fn publish_generated_declaration_callable_signatures(db: &mut SemanticDb, declaration: &DeclarationId, store: &TypeStore) -> Result<(), String> {
    let surface_key = QueryKey::DeclarationSurface(declaration.clone());
    let generated = db
        .product(&surface_key)
        .and_then(|product| {
            product
                .as_declaration_surface_product()
                .map(|product| product.generated_callable_signatures.clone())
        })
        .ok_or_else(|| format!("declaration surface {declaration:?} is not published"))?;
    publish_generated_callable_signatures(db, store, &surface_key, generated.iter())
}

/// Publishes a generated callable from its structural owner product.
/// The caller supplies only signatures produced by that owner.
pub(crate) fn publish_generated_callable_signatures<'a>(
    db: &mut SemanticDb,
    store: &TypeStore,
    owner_key: &QueryKey,
    generated: impl IntoIterator<Item = &'a CallableSemanticSignature>,
) -> Result<(), String> {
    for signature in generated {
        let contract = Arc::new(signature.declaration_contract());
        let contract_key = QueryKey::CallableDeclarationContract(signature.callable.clone());
        let contract_input = crate::db::fingerprint::callable_declaration_contract_input_fingerprint(&contract, store);
        let contract_product = crate::db::fingerprint::callable_declaration_contract_product_fingerprint(&contract, store);
        let contract_current = validate_reuse_timed(db, &contract_key, contract_input, Instant::now())
            && matches!(
                db.query_state(&contract_key),
                Some(QueryState::Ready {
                    product_fingerprint: current,
                    ..
                }) if *current == contract_product
            )
            && db
                .index()
                .dependencies_of(&contract_key)
                .is_some_and(|edges| edges.iter().any(|edge| &edge.dependency == owner_key));
        if !contract_current {
            if db.query_state(&contract_key).is_some() {
                db.discard_for_recompute(&contract_key);
            }
            let mut contract_recorder = crate::db::DependencyRecorder::new(contract_key.clone());
            db.record_dependency(&mut contract_recorder, owner_key.clone())?;
            publish_current_product(
                db,
                contract_key.clone(),
                contract_input,
                contract_product,
                SemanticProduct::CallableDeclarationContract(Arc::new(crate::db::product::CallableDeclarationContractProduct::new(contract, Arc::from([])))),
                contract_recorder.finish(),
            )
            .map_err(|err| format!("{err:?}"))?;
        }

        let query_start = Instant::now();
        let key = QueryKey::CallableSignature(signature.callable.clone());
        let input_fingerprint =
            crate::db::fingerprint::callable_signature_input_fingerprint_from_contract(&signature.callable, contract_input, contract_product);
        let product_fingerprint = crate::db::fingerprint::callable_signature_product_fingerprint(signature, store);
        let has_required_edges = db.index().dependencies_of(&key).is_some_and(|edges| {
            edges.iter().any(|edge| &edge.dependency == owner_key) && edges.iter().any(|edge| edge.dependency == contract_key)
        });
        if validate_reuse_timed(db, &key, input_fingerprint, query_start)
            && has_required_edges
            && matches!(db.query_state(&key), Some(QueryState::Ready { product_fingerprint: current, .. }) if *current == product_fingerprint)
        {
            continue;
        }
        if db.query_state(&key).is_some() {
            db.discard_for_recompute(&key);
        }
        let mut recorder = crate::db::DependencyRecorder::new(key.clone());
        db.record_dependency(&mut recorder, owner_key.clone())?;
        db.record_dependency(&mut recorder, contract_key)?;
        publish_current_product(
            db,
            key,
            input_fingerprint,
            product_fingerprint,
            SemanticProduct::CallableSignature(Arc::new(crate::db::product::CallableSignatureProduct::new(
                Arc::new(signature.clone()),
                Arc::from([]),
            ))),
            recorder.finish(),
        )
        .map_err(|err| format!("{err:?}"))?;
    }
    Ok(())
}

// Detailed-only counters distinguish actual operations from provider requests.
#[cfg(feature = "perf-observability")]
pub(crate) fn record_signature_work(counter: telos_observability::PerfCounter, amount: u64) {
    let perf = telos_observability::PerfContext::current_thread();
    if perf.collects_details() {
        perf.record_counter(counter, amount);
    }
}

/// Publishes one body-independent callable declaration contract for consumers
/// that need declaration authority without observing effective/body-derived
/// signature state.
pub fn query_bootstrap_callable_declaration_contract(
    db: &mut SemanticDb,
    store: &TypeStore,
    contract: Arc<crate::signature::CallableDeclarationContract>,
) -> QueryOutcome<Arc<crate::signature::CallableDeclarationContract>> {
    query_bootstrap_callable_declaration_contract_from(
        db,
        store,
        &contract.callable,
        || {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::BootstrapContractInputHashes, 1);
            crate::db::fingerprint::callable_declaration_contract_input_fingerprint(&contract, store)
        },
        || {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::BootstrapContractProductHashes, 1);
            crate::db::fingerprint::callable_declaration_contract_product_fingerprint(&contract, store)
        },
        || contract.clone(),
    )
}

fn query_bootstrap_callable_declaration_contract_from(
    db: &mut SemanticDb,
    store: &TypeStore,
    callable: &CallableId,
    input_fingerprint: impl FnOnce() -> InputFingerprint,
    product_fingerprint: impl Fn() -> ProductFingerprint,
    materialize_contract: impl FnOnce() -> Arc<crate::signature::CallableDeclarationContract>,
) -> QueryOutcome<Arc<crate::signature::CallableDeclarationContract>> {
    let query_start = Instant::now();
    let key = QueryKey::CallableDeclarationContract(callable.clone());
    let input_fingerprint = input_fingerprint();
    // Bootstrap is not a second producer for an owner-tracked contract.
    // A compatibility caller may observe matching semantic authority, but it
    // must never replace a source/admission/generated dependency frontier with
    // a dependency-free row. Only the original owner can rebuild that row.
    if !db.is_canonical_query(&key) && db.index().dependencies_of(&key).is_some_and(|edges| !edges.is_empty()) {
        if db.validate_ready(&key) {
            if let Some(current) = db.product(&key).and_then(|product| product.as_callable_declaration_contract()) {
                let expected = product_fingerprint();
                #[cfg(feature = "perf-observability")]
                record_signature_work(telos_observability::PerfCounter::BootstrapContractProductHashes, 1);
                let actual = crate::db::fingerprint::callable_declaration_contract_product_fingerprint(current, store);
                if expected == actual {
                    return QueryOutcome::Ready(current.clone());
                }
            }
        }
        if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
            eprintln!(
                "bootstrap cannot replace tracked declaration contract {key:?}; expected={:?}; current={:?}",
                product_fingerprint(),
                db.dependency_fingerprint(&key),
            );
            if let Some(edges) = db.index().dependencies_of(&key) {
                for edge in edges {
                    eprintln!(
                        "  contract prerequisite {:?}: observed={:?}, current={:?}",
                        edge.dependency,
                        edge.observed_fingerprint,
                        db.dependency_fingerprint(&edge.dependency),
                    );
                }
            }
        }
        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
    }
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_callable_declaration_contract()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if let Some(failure) = canonical_query_reuse_failure(db, &key, input_fingerprint, "CallableDeclarationContract") {
        return failure;
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = product_fingerprint();
    let contract = materialize_contract();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CallableDeclarationContract(Arc::new(crate::db::product::CallableDeclarationContractProduct::new(
            contract.clone(),
            Arc::from([]),
        ))),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(contract)
}

/// Publishes one canonical bootstrap callable signature before source-owned
/// body queries consume it as a dependency. `store` interns the signature's
/// types and anchors its portable fingerprint.
pub fn query_bootstrap_callable_signature(
    db: &mut SemanticDb,
    store: &TypeStore,
    signature: Arc<CallableSemanticSignature>,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    query_bootstrap_callable_signature_ref(db, store, signature.as_ref())
}

/// Borrow the baseline signature: publication is owned by the declaration
/// contract and effective-signature providers, not by this input.
pub(crate) fn query_bootstrap_callable_signature_ref(
    db: &mut SemanticDb,
    store: &TypeStore,
    signature: &CallableSemanticSignature,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    query_bootstrap_callable_signature_with_proof(db, store, signature, None)
}

pub(crate) fn query_bootstrap_callable_signature_with_baseline_fingerprint(
    db: &mut SemanticDb,
    store: &TypeStore,
    signature: &CallableSemanticSignature,
    proof: &crate::db::fingerprint::BaselineCallableContractFingerprintProof,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    query_bootstrap_callable_signature_with_proof(db, store, signature, Some(proof))
}

fn query_bootstrap_callable_signature_with_proof(
    db: &mut SemanticDb,
    store: &TypeStore,
    signature: &CallableSemanticSignature,
    proof: Option<&crate::db::fingerprint::BaselineCallableContractFingerprintProof>,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    #[cfg(feature = "perf-observability")]
    let request = CallableBodyPerfScope::new(telos_observability::PerfPhase::SignatureBootstrapRequest);
    let outcome = query_bootstrap_callable_signature_inner(db, store, signature, proof);
    #[cfg(feature = "perf-observability")]
    if let Some(request) = request {
        request.finish(callable_body_perf_outcome(&outcome));
    }
    outcome
}

fn query_bootstrap_callable_signature_inner(
    db: &mut SemanticDb,
    store: &TypeStore,
    signature: &CallableSemanticSignature,
    proof: Option<&crate::db::fingerprint::BaselineCallableContractFingerprintProof>,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    let proof = proof.filter(|proof| proof.callable() == &signature.callable);
    let contract_outcome = if let Some(proof) = proof {
        #[cfg(feature = "perf-observability")]
        record_signature_work(telos_observability::PerfCounter::BaselineSignatureFingerprintProofReuses, 1);
        query_bootstrap_callable_declaration_contract_from(
            db,
            store,
            &signature.callable,
            || proof.input(),
            || proof.product(),
            || {
                #[cfg(feature = "perf-observability")]
                record_signature_work(telos_observability::PerfCounter::BootstrapSignatureContractProjections, 1);
                Arc::new(signature.declaration_contract())
            },
        )
    } else {
        query_bootstrap_callable_declaration_contract_from(
            db,
            store,
            &signature.callable,
            || {
                #[cfg(feature = "perf-observability")]
                {
                    record_signature_work(telos_observability::PerfCounter::BootstrapSignatureBorrowedContractInputHashes, 1);
                    record_signature_work(telos_observability::PerfCounter::BootstrapContractInputHashes, 1);
                }
                crate::db::fingerprint::callable_declaration_contract_input_fingerprint_from_signature(signature, store)
            },
            || {
                #[cfg(feature = "perf-observability")]
                record_signature_work(telos_observability::PerfCounter::BootstrapContractProductHashes, 1);
                crate::db::fingerprint::callable_declaration_contract_product_fingerprint_from_signature(signature, store)
            },
            || {
                #[cfg(feature = "perf-observability")]
                record_signature_work(telos_observability::PerfCounter::BootstrapSignatureContractProjections, 1);
                Arc::new(signature.declaration_contract())
            },
        )
    };
    match contract_outcome {
        QueryOutcome::Ready(_) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(error) => return QueryOutcome::Failed(error),
    }

    let key = QueryKey::CallableSignature(signature.callable.clone());
    if db.is_canonical_query(&key) {
        // This is an observation of an existing effective signature, not a
        // request to run its original provider. The frozen input fingerprint
        // describes the declaration-contract producer and need not equal the
        // standalone signature fingerprint. Require the exact frozen product
        // and its semantic fingerprint instead; never refresh canonical state.
        let Some(current) = db.product(&key).and_then(|product| product.as_callable_signature()).cloned() else {
            return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(key)));
        };
        #[cfg(feature = "perf-observability")]
        record_signature_work(telos_observability::PerfCounter::BootstrapSignatureCanonicalProductHashes, 1);
        let expected = crate::db::fingerprint::callable_signature_product_fingerprint(signature, store);
        if current.as_ref() != signature || db.canonical_query_product_fingerprint(&key) != Some(expected) {
            return QueryOutcome::Failed(format!(
                "immutable canonical query {key:?} disagrees with requested CallableSignature product: requested {expected:?}, canonical {:?}; canonical query roots cannot be recomputed locally",
                db.canonical_query_product_fingerprint(&key),
            ));
        }
        db.metrics().record_hit();
        return QueryOutcome::Ready(current);
    }

    let contract_key = QueryKey::CallableDeclarationContract(signature.callable.clone());
    let signature_input_proof = proof
        .filter(|proof| {
            db.query_state(&contract_key).and_then(QueryState::input_fingerprint) == Some(proof.input())
                && db.ready_product_fingerprint(&contract_key) == Some(proof.product())
        })
        .map(|proof| proof.signature_input());
    query_callable_effective_signature_with_input_proof(
        db,
        store,
        &signature.callable,
        signature.return_validation,
        signature.inferred_return.clone(),
        signature_input_proof,
    )
}

/// Composes and publishes the effective caller-facing signature from the current
/// declaration contract plus body-derived return state.
///
/// The session may compute convergence state, but it must not mutate declaration
/// fields or manufacture a complete signature. This provider is the single
/// composition boundary for post-body `return_validation` and `inferred_return`
/// updates. Existing dependency observations are retained exactly so refreshing
/// effective state cannot silently advance a stale observation.
pub(crate) fn query_callable_effective_signature(
    db: &mut SemanticDb,
    store: &TypeStore,
    callable: &CallableId,
    return_validation: crate::signature::ReturnContractValidation,
    inferred_return: Option<crate::types::evidence::TypeKnowledge>,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    query_callable_effective_signature_with_input_proof(db, store, callable, return_validation, inferred_return, None)
}

fn query_callable_effective_signature_with_input_proof(
    db: &mut SemanticDb,
    store: &TypeStore,
    callable: &CallableId,
    return_validation: crate::signature::ReturnContractValidation,
    inferred_return: Option<crate::types::evidence::TypeKnowledge>,
    input_fingerprint_proof: Option<InputFingerprint>,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    let key = QueryKey::CallableSignature(callable.clone());
    if db.canonical_query_product_fingerprint(&key).is_some() {
        return db
            .product(&key)
            .and_then(|product| product.as_callable_signature())
            .cloned()
            .map(QueryOutcome::Ready)
            .unwrap_or_else(|| QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(key))));
    }

    let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
    if !db.is_dependency_current(&contract_key) {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(contract_key)));
    }
    let Some(contract) = db
        .product(&contract_key)
        .and_then(|product| product.as_callable_declaration_contract())
        .cloned()
    else {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(contract_key)));
    };

    // A retained signature is only a candidate value here, never current
    // authority. Exact contract and return-state equality avoids composition;
    // portable fingerprints and dependency validation below remain mandatory.
    let signature = match db.product(&key).and_then(|product| product.as_callable_signature()).filter(|previous| {
        contract.matches_effective_signature(previous) && previous.return_validation == return_validation && previous.inferred_return == inferred_return
    }) {
        Some(previous) => {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::EffectiveSignatureRetainedCandidates, 1);
            previous.clone()
        }
        None => {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::EffectiveSignatureConstructions, 1);
            Arc::new(contract.to_effective_signature(return_validation, inferred_return))
        }
    };
    let Some(contract_fingerprint) = db.ready_product_fingerprint(&contract_key) else {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(contract_key)));
    };
    let Some(contract_input_fingerprint) = db.query_state(&contract_key).and_then(QueryState::input_fingerprint) else {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(contract_key)));
    };
    let input_fingerprint = match input_fingerprint_proof {
        Some(input_fingerprint) => {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::EffectiveSignatureInputFingerprintProofReuses, 1);
            input_fingerprint
        }
        None => {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::EffectiveSignatureInputHashes, 1);
            crate::db::fingerprint::callable_signature_input_fingerprint_from_contract(callable, contract_input_fingerprint, contract_fingerprint)
        }
    };
    let diagnostics = db
        .product(&contract_key)
        .and_then(|product| product.as_callable_declaration_contract_diagnostics())
        .cloned()
        .unwrap_or_else(|| Arc::from([]));
    let product_fingerprint = match db.retained_callable_signature_product_fingerprint(&key, input_fingerprint, &signature, &diagnostics) {
        Some(product_fingerprint) => {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::EffectiveSignatureProductFingerprintProofReuses, 1);
            product_fingerprint
        }
        None => {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::EffectiveSignatureProductHashes, 1);
            crate::db::fingerprint::callable_signature_product_fingerprint(&signature, store)
        }
    };
    if matches!(
        db.query_state(&key),
        Some(QueryState::Ready {
            validated_revision,
            input_fingerprint: current_input,
            product_fingerprint: current,
            ..
        }) if *validated_revision == db.revision()
            && *current_input == input_fingerprint
            && *current == product_fingerprint
    ) && db.is_dependency_current(&key)
    {
        if let Some(current) = db.product(&key).and_then(|product| product.as_callable_signature()) {
            #[cfg(feature = "perf-observability")]
            record_signature_work(telos_observability::PerfCounter::EffectiveSignatureCurrentHits, 1);
            return QueryOutcome::Ready(current.clone());
        }
    }

    if db.refresh_callable_signature_provenance(&key, input_fingerprint, product_fingerprint, signature.clone(), diagnostics.clone()) {
        #[cfg(feature = "perf-observability")]
        record_signature_work(telos_observability::PerfCounter::EffectiveSignatureProvenanceRefreshes, 1);
        db.metrics().record_hit();
        return QueryOutcome::Ready(signature);
    }

    // Record only authority actually consumed by this provider. The
    // declaration contract already carries transitive surface/type-resolution
    // observations; retaining historical signature edges would make effective
    // composition depend on owners it did not read.
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if let Err(error) = db.record_dependency(&mut recorder, contract_key.clone()) {
        return query_failure(db, key, error);
    }
    let dependencies = recorder.finish();

    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CallableSignature(Arc::new(crate::db::product::CallableSignatureProduct::new(signature.clone(), diagnostics))),
        dependencies,
    ) {
        return query_failure(db, key, error);
    }
    #[cfg(feature = "perf-observability")]
    record_signature_work(telos_observability::PerfCounter::EffectiveSignaturePublications, 1);
    QueryOutcome::Ready(signature)
}

/// Publishes the single conflict-admitted source definition for a callable.
/// `store` interns the embedded signature's types and anchors its portable
/// fingerprint.
pub fn query_callable_definition(
    db: &mut SemanticDb,
    store: &TypeStore,
    definition: Arc<crate::impls::EffectiveCallableDefinition>,
) -> QueryOutcome<Arc<crate::impls::EffectiveCallableDefinition>> {
    let query_start = Instant::now();
    let key = QueryKey::CallableDefinition(definition.callable.clone());
    let input_fingerprint = crate::db::fingerprint::callable_definition_input_fingerprint(&definition, store);
    let product_fingerprint = crate::db::fingerprint::callable_definition_product_fingerprint(&definition, store);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_callable_definition()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CallableDefinition(definition.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(definition)
}

/// Publishes a declaration contract from the current conflict-admitted definition.
/// Unlike a bootstrap contract, this product observes the definition that
/// authorized it. A retained but unvalidated definition is not admission evidence.
pub(crate) fn query_admitted_callable_declaration_contract(
    db: &mut SemanticDb,
    store: &TypeStore,
    callable: &CallableId,
) -> QueryOutcome<Arc<crate::signature::CallableDeclarationContract>> {
    let query_start = Instant::now();
    let key = QueryKey::CallableDeclarationContract(callable.clone());
    let definition_key = QueryKey::CallableDefinition(callable.clone());
    if !db.is_dependency_current(&definition_key) {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(definition_key)));
    }
    let Some(definition) = db.product(&definition_key).and_then(|product| product.as_callable_definition()) else {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(definition_key)));
    };
    if definition.callable != *callable || definition.contract.callable != *callable {
        return query_failure(db, key, "admitted definition and declaration contract disagree on callable identity");
    }
    let contract = Arc::new(definition.contract.clone());
    let input_fingerprint = crate::db::fingerprint::callable_declaration_contract_input_fingerprint(&contract, store);
    let observes_definition = db
        .index()
        .dependencies_of(&key)
        .is_some_and(|edges| edges.len() == 1 && edges[0].dependency == definition_key);
    if observes_definition && validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(current) = db.product(&key).and_then(|product| product.as_callable_declaration_contract()) {
            return QueryOutcome::Ready(current.clone());
        }
    }
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if let Err(error) = db.record_dependency(&mut recorder, definition_key) {
        return query_failure(db, key, error);
    }
    let product_fingerprint = crate::db::fingerprint::callable_declaration_contract_product_fingerprint(&contract, store);
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CallableDeclarationContract(Arc::new(crate::db::product::CallableDeclarationContractProduct::new(
            contract.clone(),
            Arc::from([]),
        ))),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(contract)
}

/// Evaluates or retrieves the canonical semantic signature for one source callable.
///
/// Declaration syntax and declaration/type-resolution prerequisites are the
/// authority. `DeclarationSurface` is intentionally absent from this query's
/// dependency set because dispatch is a projection of this product.
pub fn query_callable_signature(
    db: &mut SemanticDb,
    callable: CallableId,
    unit: Arc<ParsedModuleUnit>,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    resolver: &dyn TypeResolver,
    declarations: &DeclarationTypeTable,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    query_callable_signature_with_inputs(
        db,
        callable,
        unit,
        SignatureQueryInputs {
            store,
            hierarchy,
            resolver,
            record_key_projections: None,
            declarations,
            linked: None,
            type_aliases: None,
            import_products: None,
            trait_surfaces: None,
        },
    )
}

// Detailed-only query subphase boundaries. Completing the final active stage
// in the wrapper preserves blocked, cancelled, and failed terminal outcomes.
macro_rules! signature_stage {
    ($scope:ident, $phase:ident) => {
        #[cfg(feature = "perf-observability")]
        if let Some(previous) = $scope.take() {
            previous.finish(telos_observability::PerfOutcome::Success);
            *$scope = CallableBodyPerfScope::new(telos_observability::PerfPhase::$phase);
        }
    };
}

pub fn query_callable_declaration_contract_with_inputs(
    db: &mut SemanticDb,
    callable: CallableId,
    unit: Arc<ParsedModuleUnit>,
    inputs: SignatureQueryInputs<'_>,
) -> QueryOutcome<Arc<crate::signature::CallableDeclarationContract>> {
    query_callable_declaration_contract_with_inputs_cached(db, callable, unit, inputs, None)
}

fn query_callable_declaration_contract_with_inputs_cached(
    db: &mut SemanticDb,
    callable: CallableId,
    unit: Arc<ParsedModuleUnit>,
    inputs: SignatureQueryInputs<'_>,
    native_cache: Option<&mut crate::checker::context::NativeCheckingContextCache<'_>>,
) -> QueryOutcome<Arc<crate::signature::CallableDeclarationContract>> {
    #[cfg(feature = "perf-observability")]
    let request = CallableBodyPerfScope::new(telos_observability::PerfPhase::SignatureContractRequest);
    #[cfg(feature = "perf-observability")]
    let mut perf_stage = request
        .as_ref()
        .and_then(|_| CallableBodyPerfScope::new(telos_observability::PerfPhase::SignaturePreparation));
    let outcome = query_callable_declaration_contract_inner(
        db,
        callable,
        unit,
        inputs,
        native_cache,
        #[cfg(feature = "perf-observability")]
        &mut perf_stage,
    );
    #[cfg(feature = "perf-observability")]
    {
        let terminal = callable_body_perf_outcome(&outcome);
        if let Some(stage) = perf_stage {
            stage.finish(terminal);
        }
        if let Some(request) = request {
            request.finish(terminal);
        }
    }
    outcome
}

fn query_callable_declaration_contract_inner(
    db: &mut SemanticDb,
    callable: CallableId,
    unit: Arc<ParsedModuleUnit>,
    inputs: SignatureQueryInputs<'_>,
    native_cache: Option<&mut crate::checker::context::NativeCheckingContextCache<'_>>,
    #[cfg(feature = "perf-observability")] perf_stage: &mut Option<CallableBodyPerfScope>,
) -> QueryOutcome<Arc<crate::signature::CallableDeclarationContract>> {
    let query_start = Instant::now();
    let SignatureQueryInputs {
        store,
        hierarchy,
        resolver,
        record_key_projections,
        declarations,
        linked,
        type_aliases,
        import_products,
        trait_surfaces,
    } = inputs;
    let key = QueryKey::CallableDeclarationContract(callable.clone());
    if unit.id != *callable.module() {
        return query_failure(db, key, format!("source unit does not own callable {callable:?}"));
    }
    // A conformance callable is owned by an ImplId, not by the target
    // declaration. Its admitted definition is the only contract producer.
    if callable.conformance_owner().is_some() {
        return query_admitted_callable_declaration_contract(db, store, &callable);
    }
    let definition_key = QueryKey::CallableDefinition(callable.clone());
    let effective_definition = db.product(&definition_key).and_then(|product| product.as_callable_definition()).cloned();
    if let Some(definition) = &effective_definition {
        // A retained product is not proof of current admission. The owning
        // session must settle the definition before it can select the source,
        // contract, or computed-key projection coordinates.
        if !db.is_dependency_current(&definition_key) {
            return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
        }
        if definition.callable != callable || definition.contract.callable != callable {
            return query_failure(db, key, "admitted definition and declaration contract disagree on callable identity");
        }
    }
    signature_stage!(perf_stage, SignatureSourceLookup);
    let source_class = callable.try_declaration_owner().and_then(|owner| class_definition_for(&unit, owner));
    let source_member = source_class.and_then(|class_def| source_callable_member(class_def, &callable));
    let source_function = if callable.is_module_function() {
        source_callable_function(&unit, &callable)
    } else {
        None
    };
    let needs_projection =
        record_key_projections.is_none() && callable_source_has_computed_record_key(&unit, &callable, source_member, effective_definition.as_deref());
    signature_stage!(perf_stage, SignaturePreparation);
    if needs_projection {
        // A consumer without projection evidence may read the current owner,
        // but must not re-form it with a different direct input fingerprint or
        // overwrite its exact static dependencies using an unprojected resolver.
        if db.is_dependency_current(&key)
            && let Some(contract) = db.product(&key).and_then(|product| product.as_callable_declaration_contract())
            && effective_definition.as_ref().is_none_or(|definition| &definition.contract == contract.as_ref())
        {
            return QueryOutcome::Ready(contract.clone());
        }
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(key)));
    }
    let projected_resolver = match signature_projection_resolver(resolver, record_key_projections, &key) {
        Ok(projected_resolver) => projected_resolver,
        Err(error) => return query_failure(db, key, error),
    };
    if let Some(projections) = record_key_projections {
        match require_current_projection_dependencies(db, projections) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Failed(error) => return QueryOutcome::Failed(error),
        }
    }
    let name_resolver = resolver;
    let resolver = projected_resolver.as_ref().map_or(resolver, |projected| projected as &dyn TypeResolver);

    if !callable.is_module_function() {
        let Some(declaration_info) = declarations.get(callable.declaration_owner()).cloned() else {
            return query_failure(db, key, format!("missing declaration metadata for {:?}", callable.owner));
        };
        match query_declaration_shell(db, Arc::new(TypeDeclarationShell::Nominal(declaration_info)), store) {
            QueryOutcome::Ready(_) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => {
                return QueryOutcome::Blocked(reason);
            }
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
    }

    let linked_key = QueryKey::LinkedInterface(callable.module().clone());
    if let Some(linked) = linked {
        match ensure_linked_interface(db, callable.module(), linked) {
            QueryOutcome::Ready(_) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => {
                return QueryOutcome::Blocked(reason);
            }
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
    }
    if !db.is_dependency_current(&linked_key) {
        return query_failure(db, key, format!("CallableDeclarationContract prerequisite {linked_key:?} is not current"));
    }

    match ensure_cached_semantic_dependencies_current(db, &key, linked, declarations, type_aliases, import_products, Some(store), resolver) {
        QueryOutcome::Ready(()) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }

    let uses_effective_definition = effective_definition.is_some();
    // Admitted definitions already carry their own native binding. Ordinary
    // source-owned contracts must consume the baseline catalog binding before
    // publication, not acquire it later in the session's signature projection.
    let native_binding = if uses_effective_definition {
        None
    } else {
        db.source_native_callable_binding(&callable)
    };
    signature_stage!(perf_stage, SignatureInputFingerprint);
    let source_input_fingerprint = {
        if let Some(function) = source_function {
            crate::db::fingerprint::function_signature_direct_input_fingerprint(
                "CallableDeclarationContract",
                Some(function),
                uses_effective_definition,
                db.ready_product_fingerprint(&linked_key),
                db.ready_product_fingerprint(&QueryKey::ResolvedImports(callable.module().clone())),
            )
        } else {
            crate::db::fingerprint::signature_projection_input_fingerprint(
                crate::db::fingerprint::signature_direct_input_fingerprint(
                    "CallableDeclarationContract",
                    source_member,
                    uses_effective_definition,
                    db.ready_product_fingerprint(&linked_key),
                    db.ready_product_fingerprint(&QueryKey::ResolvedImports(callable.module().clone())),
                ),
                record_key_projections,
                store,
            )
        }
    };
    let source_input_fingerprint = if let Some(binding) = native_binding {
        let mut hasher = StableHasher::new();
        "SourceCallableNativeBinding/v1".hash(&mut hasher);
        source_input_fingerprint.hash(&mut hasher);
        binding.hash(&mut hasher);
        InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
    } else {
        source_input_fingerprint
    };
    // Definition product fingerprints intentionally omit source ranges.
    // Inherent contracts still need to refresh their typed provenance when
    // admission republishes a range-only definition change. Preserve the
    // source/projection fingerprint and exact dependency observations.
    let input_fingerprint = if let Some(definition) = &effective_definition {
        let mut hasher = StableHasher::new();
        "CallableContractFromEffectiveDefinition/v1".hash(&mut hasher);
        source_input_fingerprint.hash(&mut hasher);
        crate::db::fingerprint::callable_definition_input_fingerprint(definition, store).hash(&mut hasher);
        InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
    } else {
        source_input_fingerprint
    };
    signature_stage!(perf_stage, SignatureReuseValidation);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_callable_declaration_contract()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    signature_stage!(perf_stage, SignatureFormation);
    let mut uses_generated_surface = false;
    let (mut contract, mut captured_dependencies, contract_diagnostics) = if let Some(definition) = effective_definition {
        (Arc::new(definition.contract.clone()), BTreeSet::new(), Arc::from([]))
    } else if callable.is_module_function() {
        let Some(function) = source_function else {
            return query_failure(db, key, format!("source module does not declare module function {callable:?}"));
        };
        db.metrics().record_provider_execution(crate::db::QueryKind::CallableDeclarationContract);
        signature_stage!(perf_stage, SignatureContextSetup);
        let mut context = crate::checker::CheckingContext::new_with_scoped_native_dispatch(
            store,
            hierarchy,
            resolver,
            name_resolver,
            declarations,
            callable.module().clone(),
            native_cache,
        );
        signature_stage!(perf_stage, SignatureFormation);
        if let Some(table) = trait_surfaces {
            context.attach_trait_surface_table(table);
        }
        let Some(contract) = crate::checker::declaration_signature::semantic_contract_for_module_function_as(&mut context, function, callable.clone()) else {
            return query_failure(db, key, format!("source function cannot publish callable declaration contract {callable:?}"));
        };
        let dependencies = context.semantic_dependencies_snapshot();
        let diagnostics = Arc::<[SemanticDiagnostic]>::from(context.diagnostics.into_boxed_slice());
        (Arc::new(contract), dependencies, diagnostics)
    } else if source_class.is_some() {
        if let Some(member) = source_member {
            db.metrics().record_provider_execution(crate::db::QueryKind::CallableDeclarationContract);
            signature_stage!(perf_stage, SignatureContextSetup);
            let mut context = crate::checker::CheckingContext::new_with_scoped_native_dispatch(
                store,
                hierarchy,
                resolver,
                name_resolver,
                declarations,
                callable.module().clone(),
                native_cache,
            );
            signature_stage!(perf_stage, SignatureFormation);
            if let Some(table) = trait_surfaces {
                context.attach_trait_surface_table(table);
            }
            let Some(contract) =
                crate::checker::declaration_signature::semantic_contract_for_member_as(&mut context, callable.declaration_owner(), member, callable.clone())
            else {
                return query_failure(db, key, format!("source member cannot publish callable declaration contract {callable:?}"));
            };
            let dependencies = context.semantic_dependencies_snapshot();
            let diagnostics = Arc::<[SemanticDiagnostic]>::from(context.diagnostics.into_boxed_slice());
            (Arc::new(contract), dependencies, diagnostics)
        } else if let Some(signature) = generated_declaration_signature(db, &callable) {
            uses_generated_surface = true;
            (Arc::new(signature.declaration_contract()), BTreeSet::new(), Arc::from([]))
        } else {
            return query_failure(db, key, format!("missing effective definition for callable {callable:?}"));
        }
    } else {
        return query_failure(db, key, format!("missing effective definition for callable {callable:?}"));
    };

    if !uses_generated_surface {
        if let Some(binding) = native_binding {
            binding.apply(Arc::make_mut(&mut contract));
        }
    }

    if let Some(projections) = record_key_projections {
        captured_dependencies.extend(projections.dependencies());
    }

    signature_stage!(perf_stage, SignaturePublication);
    for dependency in &captured_dependencies {
        match ensure_semantic_dependency_current(db, dependency, linked, declarations, type_aliases, import_products, Some(store), resolver) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => {
                return QueryOutcome::Blocked(reason);
            }
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
    }

    let mut dependency_keys = if callable.is_module_function() {
        BTreeSet::new()
    } else {
        BTreeSet::from([QueryKey::DeclarationShell(callable.declaration_owner().clone())])
    };
    // Only the generated fallback consumes the declaration surface. A retained
    // generated signature does not make it an input to an explicit contract.
    if uses_generated_surface {
        dependency_keys.insert(QueryKey::DeclarationSurface(callable.declaration_owner().clone()));
    }
    if uses_effective_definition {
        dependency_keys.insert(QueryKey::CallableDefinition(callable.clone()));
    }
    dependency_keys.extend(
        captured_dependencies
            .iter()
            .map(semantic_dependency_query_key)
            .filter(|dependency| crate::artifact::query_root_is_reusable(dependency.kind()) || dependency.kind() == crate::db::QueryKind::HierarchyEdge),
    );
    // Computed keys consume live static authority even when that authority
    // cannot be exported as a reusable artifact root. Persistence eligibility
    // must not erase the exact observations used to form a Record type.
    if let Some(projections) = record_key_projections {
        dependency_keys.extend(projections.dependencies().iter().map(semantic_dependency_query_key));
    }
    dependency_keys.remove(&key);

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    let mut visiting = BTreeSet::new();
    for dependency in dependency_keys {
        if !db.is_dependency_current(&dependency) {
            let _ = revalidate_existing_query_dependency(db, &dependency, &mut visiting);
        }
        if let Err(error) = db.record_dependency(&mut recorder, dependency) {
            return query_failure(db, key, error);
        }
    }

    let product_fingerprint = crate::db::fingerprint::callable_declaration_contract_product_fingerprint(&contract, &*store);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CallableDeclarationContract(Arc::new(crate::db::product::CallableDeclarationContractProduct::new(
            contract.clone(),
            contract_diagnostics,
        ))),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(contract)
}

pub fn query_callable_signature_with_inputs(
    db: &mut SemanticDb,
    callable: CallableId,
    unit: Arc<ParsedModuleUnit>,
    inputs: SignatureQueryInputs<'_>,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    query_callable_signature_with_inputs_cached(db, callable, unit, inputs, None)
}

pub(crate) fn query_callable_signature_with_inputs_cached(
    db: &mut SemanticDb,
    callable: CallableId,
    unit: Arc<ParsedModuleUnit>,
    inputs: SignatureQueryInputs<'_>,
    native_cache: Option<&mut crate::checker::context::NativeCheckingContextCache<'_>>,
) -> QueryOutcome<Arc<CallableSemanticSignature>> {
    let query_start = Instant::now();
    let key = QueryKey::CallableSignature(callable.clone());
    let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
    let contract = match query_callable_declaration_contract_with_inputs_cached(
        db,
        callable.clone(),
        unit,
        SignatureQueryInputs {
            store: &mut *inputs.store,
            ..inputs
        },
        native_cache,
    ) {
        QueryOutcome::Ready(contract) => contract,
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    };

    let Some(contract_fingerprint) = db.ready_product_fingerprint(&contract_key) else {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(contract_key)));
    };
    let Some(contract_input_fingerprint) = db.query_state(&contract_key).and_then(QueryState::input_fingerprint) else {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(contract_key)));
    };
    let input_fingerprint =
        crate::db::fingerprint::callable_signature_input_fingerprint_from_contract(&callable, contract_input_fingerprint, contract_fingerprint);
    if db.is_reusable(&key, input_fingerprint) && validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_callable_signature()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }

    // A source-provenance refresh changes the declaration-contract input
    // fingerprint even when the range-free declaration contract is identical.
    // Preserve body-derived effective state across that refresh. Publishing an
    // initial (Unchecked / no inferred return) signature first would create a
    // false semantic transition, dirty exact body consumers, and then require a
    // second publication merely to restore the state we already retained.
    let retained_effective_state = db.product(&key).and_then(|product| product.as_callable_signature()).and_then(|previous| {
        let previous_contract = previous.declaration_contract();
        let previous_contract_fingerprint = crate::db::fingerprint::callable_declaration_contract_product_fingerprint(&previous_contract, &*inputs.store);
        (previous_contract_fingerprint == contract_fingerprint).then(|| (previous.return_validation, previous.inferred_return.clone()))
    });

    let signature = Arc::new(match retained_effective_state {
        Some((return_validation, inferred_return)) => contract.to_effective_signature(return_validation, inferred_return),
        None => contract.to_initial_effective_signature(),
    });
    let contract_diagnostics = db
        .product(&contract_key)
        .and_then(|product| product.as_callable_declaration_contract_diagnostics())
        .cloned()
        .unwrap_or_else(|| Arc::from([]));
    let product_fingerprint = crate::db::fingerprint::callable_signature_product_fingerprint(&signature, &*inputs.store);
    if db.refresh_callable_signature_provenance(&key, input_fingerprint, product_fingerprint, signature.clone(), contract_diagnostics.clone()) {
        db.record_time_before_reuse(key.kind(), query_start.elapsed().as_nanos() as u64);
        db.metrics().record_hit();
        return QueryOutcome::Ready(signature);
    }

    // Record a real miss only after both ordinary reuse and provenance
    // refresh have been ruled out.
    validate_reuse_timed(db, &key, input_fingerprint, query_start);
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    db.metrics().record_provider_execution(crate::db::QueryKind::CallableSignature);

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if let Err(error) = db.record_dependency(&mut recorder, contract_key) {
        return query_failure(db, key, error);
    }

    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::CallableSignature(Arc::new(crate::db::product::CallableSignatureProduct::new(
            signature.clone(),
            contract_diagnostics,
        ))),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(signature)
}

/// Returns the accessor signature a published declaration surface generated for `callable`.
fn generated_declaration_signature(db: &SemanticDb, callable: &CallableId) -> Option<Arc<CallableSemanticSignature>> {
    let product = db.product(&QueryKey::DeclarationSurface(callable.declaration_owner().clone()))?;
    let product = product.as_declaration_surface_product()?;
    product
        .generated_callable_signatures
        .iter()
        .find(|signature| &signature.callable == callable)
        .cloned()
        .map(Arc::new)
}

/// Evaluates or retrieves canonical declaration knowledge for one source field.
///
/// Source declaration syntax and type-resolution prerequisites are authoritative;
/// `DeclarationSurface` is deliberately not an input because it is a projection
/// of this product.
pub fn query_field_signature(
    db: &mut SemanticDb,
    field: FieldId,
    unit: Arc<ParsedModuleUnit>,
    store: &mut TypeStore,
    hierarchy: &dyn TypeHierarchy,
    resolver: &dyn TypeResolver,
    declarations: &DeclarationTypeTable,
) -> QueryOutcome<Arc<FieldSemanticSignature>> {
    query_field_signature_with_inputs(
        db,
        field,
        unit,
        SignatureQueryInputs {
            store,
            hierarchy,
            resolver,
            record_key_projections: None,
            declarations,
            linked: None,
            type_aliases: None,
            import_products: None,
            trait_surfaces: None,
        },
    )
}

/// Publishes the constructor paths contributed by one class owner.
///
/// Empty path sets are meaningful: they revoke a previously published
/// lifecycle and invalidate dependent explicit-super resolutions.
pub fn query_constructor_initialization_owner(
    db: &mut SemanticDb,
    product: Arc<crate::db::product::ConstructorInitializationOwnerProduct>,
) -> QueryOutcome<Arc<crate::db::product::ConstructorInitializationOwnerProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::ConstructorInitialization(product.owner.clone());
    let input_fingerprint = crate::db::fingerprint::constructor_initialization_owner_input_fingerprint(&product);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|product| product.as_constructor_initialization()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let product_fingerprint = crate::db::fingerprint::constructor_initialization_owner_product_fingerprint(&product);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::ConstructorInitialization(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

pub fn query_field_signature_with_inputs<'a>(
    db: &mut SemanticDb,
    field: FieldId,
    unit: Arc<ParsedModuleUnit>,
    inputs: impl Into<FieldSignatureQueryInputs<'a>>,
) -> QueryOutcome<Arc<FieldSemanticSignature>> {
    query_field_signature_with_inputs_cached(db, field, unit, inputs, None)
}

pub(crate) fn query_field_signature_with_inputs_cached<'a>(
    db: &mut SemanticDb,
    field: FieldId,
    unit: Arc<ParsedModuleUnit>,
    inputs: impl Into<FieldSignatureQueryInputs<'a>>,
    native_cache: Option<&mut crate::checker::context::NativeCheckingContextCache<'_>>,
) -> QueryOutcome<Arc<FieldSemanticSignature>> {
    #[cfg(feature = "perf-observability")]
    let request = CallableBodyPerfScope::new(telos_observability::PerfPhase::SignatureFieldRequest);
    #[cfg(feature = "perf-observability")]
    let mut perf_stage = request
        .as_ref()
        .and_then(|_| CallableBodyPerfScope::new(telos_observability::PerfPhase::SignaturePreparation));
    let outcome = query_field_signature_inner(
        db,
        field,
        unit,
        inputs.into(),
        native_cache,
        #[cfg(feature = "perf-observability")]
        &mut perf_stage,
    );
    #[cfg(feature = "perf-observability")]
    {
        let terminal = callable_body_perf_outcome(&outcome);
        if let Some(stage) = perf_stage {
            stage.finish(terminal);
        }
        if let Some(request) = request {
            request.finish(terminal);
        }
    }
    outcome
}

fn query_field_signature_inner<'a>(
    db: &mut SemanticDb,
    field: FieldId,
    unit: Arc<ParsedModuleUnit>,
    inputs: FieldSignatureQueryInputs<'a>,
    native_cache: Option<&mut crate::checker::context::NativeCheckingContextCache<'_>>,
    #[cfg(feature = "perf-observability")] perf_stage: &mut Option<CallableBodyPerfScope>,
) -> QueryOutcome<Arc<FieldSemanticSignature>> {
    let query_start = Instant::now();
    let FieldSignatureQueryInputs {
        signature: inputs,
        initializer_inference,
    } = inputs;
    let SignatureQueryInputs {
        store,
        hierarchy,
        resolver,
        record_key_projections,
        declarations,
        linked,
        type_aliases,
        import_products,
        trait_surfaces,
    } = inputs;
    let key = QueryKey::FieldSignature(field.clone());
    let projected_resolver = match signature_projection_resolver(resolver, record_key_projections, &key) {
        Ok(projected_resolver) => projected_resolver,
        Err(error) => return query_failure(db, key, error),
    };
    if let Some(projections) = record_key_projections {
        match require_current_projection_dependencies(db, projections) {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Failed(error) => return QueryOutcome::Failed(error),
        }
    }
    let name_resolver = resolver;
    let resolver = projected_resolver.as_ref().map_or(resolver, |projected| projected as &dyn TypeResolver);
    if unit.id != field.owner.module {
        return query_failure(db, key, format!("source unit does not own field {field:?}"));
    }

    let Some(declaration_info) = declarations.get(&field.owner).cloned() else {
        return query_failure(db, key, format!("missing declaration metadata for {:?}", field.owner));
    };
    match query_declaration_shell(db, Arc::new(TypeDeclarationShell::Nominal(declaration_info)), store) {
        QueryOutcome::Ready(_) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }

    let linked_key = QueryKey::LinkedInterface(field.owner.module.clone());
    if let Some(linked) = linked {
        match ensure_linked_interface(db, &field.owner.module, linked) {
            QueryOutcome::Ready(_) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
    }
    if !db.is_dependency_current(&linked_key) {
        return query_failure(db, key, format!("FieldSignature prerequisite {linked_key:?} is not current"));
    }

    match ensure_cached_semantic_dependencies_current(db, &key, linked, declarations, type_aliases, import_products, Some(store), resolver) {
        QueryOutcome::Ready(()) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }

    signature_stage!(perf_stage, SignatureSourceLookup);
    let Some(class_def) = class_definition_for(&unit, &field.owner) else {
        return query_failure(db, key, format!("missing class declaration for {:?}", field.owner));
    };
    let Some(member) = class_def
        .members
        .iter()
        .find(|member| crate::checker::declaration_signature::field_id_for_member(&field.owner, member).is_some_and(|candidate| candidate == field))
    else {
        if let Some(primary_header) = &class_def.primary_header
            && let Some((mutable, ty, range)) = primary_header.entries.iter().find_map(|entry| match entry {
                telos_ast::ast::ClassHeaderEntrySyntax::RawField { name, is_mut, ty, range, .. } if name == field.name.as_ref() => Some((*is_mut, ty, *range)),
                telos_ast::ast::ClassHeaderEntrySyntax::StoredProperty {
                    name,
                    is_mut,
                    via_backing,
                    ty,
                    range,
                    ..
                } if match via_backing {
                    Some((b, _)) if b != "_" => b.as_str() == field.name.as_ref(),
                    _ => format!("_{name}") == field.name.as_ref(),
                } =>
                {
                    Some((*is_mut, ty, *range))
                }
                _ => None,
            })
        {
            let owner_param_map = if let Some(sig) = declarations.get(&field.owner).and_then(|info| info.generic_signature.as_ref()) {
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
                type_parameters: owner_param_map,
            };
            let formation_site = crate::types::annotation::TypeFormationSite::member(field.owner.module.clone(), field.owner.clone(), field.side);
            let mut diags = Vec::new();
            let declared_type = match crate::types::annotation::resolve_type_form(store, declarations, &scoped_resolver, &formation_site, ty, &mut diags) {
                crate::types::annotation::TypeFormResolution::Ready(ty_id) => crate::declaration_type::DeclaredTypeFact::known(
                    crate::types::parameter::TypeTerm::Canonical(ty_id),
                    crate::declaration_type::DeclaredTypeBasis::SourceAnnotation,
                ),
                _ => crate::declaration_type::DeclaredTypeFact::unknown(crate::types::evidence::UnknownReason::NoTypeEvidence),
            };
            let signature = FieldSemanticSignature {
                field: field.clone(),
                owner: field.owner.clone(),
                side: field.side,
                name: field.name.clone(),
                mutable,
                declared_type,
                source: Some(crate::SemanticSourceSpan::new(field.owner.module.clone(), range)),
            };
            let product_fingerprint = crate::db::fingerprint::field_signature_product_fingerprint(&signature, &*store);
            let mut input_hasher = StableHasher::new();
            "PrimaryHeaderFieldSignature/v1".hash(&mut input_hasher);
            field.hash(&mut input_hasher);
            product_fingerprint.hash(&mut input_hasher);
            let input_fingerprint = InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(input_hasher.finish128()));
            let signature = Arc::new(signature);
            if let Err(error) = publish_current_product(
                db,
                key.clone(),
                input_fingerprint,
                product_fingerprint,
                SemanticProduct::FieldSignature(Arc::new(crate::db::product::FieldSignatureProduct::new(
                    signature.clone(),
                    Arc::from(diags.into_boxed_slice()),
                ))),
                Vec::new(),
            ) {
                return query_failure(db, key, error);
            }
            return QueryOutcome::Ready(signature);
        }
        return query_failure(db, key, format!("missing source declaration for field {field:?}"));
    };
    if !db.is_dependency_current(&key)
        && record_key_projections.is_none()
        && let Some(annotation) = (match member {
            telos_ast::ast::ClassMember::Field(field_member) => field_member.annotation.as_ref(),
            telos_ast::ast::ClassMember::StoredProperty(property) => property.annotation.as_ref(),
            _ => None,
        })
        && crate::checker::declaration_signature::annotation_has_computed_record_key(annotation)
    {
        return QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(key)));
    }

    // ARTF003 S6: reuse is decided from syntax-derived direct input plus the
    // current canonical field/callable table facts consumed by dependency
    // discovery. The full signature provider runs only on a cache miss.
    signature_stage!(perf_stage, SignatureInputFingerprint);
    let mut input_fingerprint = crate::db::fingerprint::signature_projection_input_fingerprint(
        crate::db::fingerprint::signature_direct_input_fingerprint(
            "FieldSignature",
            Some(member),
            false,
            db.ready_product_fingerprint(&linked_key),
            db.ready_product_fingerprint(&QueryKey::ResolvedImports(field.owner.module.clone())),
        ),
        record_key_projections,
        store,
    );
    signature_stage!(perf_stage, SignatureInitializerDiscovery);
    let initializer_table_input = if let Some(inference) = initializer_inference.as_ref() {
        // Re-discover the initializer's canonical dependencies against the
        // current batch tables before checking query reuse. Session-level SCC
        // discovery may have run before dependency-first inference advanced
        // some field facts, and a forced recomputation has no prior query
        // edges left to describe the table view used by this provider.
        let dependencies = {
            let mut dependency_context = crate::checker::CheckingContext::new_with_dispatch_ref(
                store,
                hierarchy,
                resolver,
                declarations,
                inference.dispatch,
                field.owner.module.clone(),
            );
            dependency_context.attach_field_signatures(inference.field_signatures);
            dependency_context.attach_callable_signatures(inference.callable_signatures);
            dependency_context.attach_constructor_initializations(inference.constructor_initializations);
            dependency_context.attach_data_semantics(inference.data_semantics);
            dependency_context.attach_enum_semantics(inference.enum_semantics);
            dependency_context.attach_associated_families(inference.associated_families);
            dependency_context.current_class = Some(field.owner.clone());
            dependency_context.current_side = field.side;
            let _ = crate::checker::declaration_signature::semantic_field_signature_for_member_with_initializer_dependencies(
                &mut dependency_context,
                &field.owner,
                member,
            );
            dependency_context.semantic_dependencies_snapshot()
        };
        Some(field_initializer_context_input_fingerprint(db, &dependencies, inference, store))
    } else {
        None
    };

    signature_stage!(perf_stage, SignatureInputFingerprint);
    let mut inference_mode_hasher = StableHasher::new();
    "FieldSignatureInitializerInferenceMode/v2".hash(&mut inference_mode_hasher);
    input_fingerprint.hash(&mut inference_mode_hasher);
    if let Some(table_input) = initializer_table_input {
        table_input.hash(&mut inference_mode_hasher);
        if let Some(inference) = initializer_inference.as_ref() {
            inference.cyclic_fields.hash(&mut inference_mode_hasher);
        }
    }
    initializer_inference.is_some().hash(&mut inference_mode_hasher);
    input_fingerprint = InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(inference_mode_hasher.finish128()));
    signature_stage!(perf_stage, SignatureReuseValidation);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_field_signature()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    signature_stage!(perf_stage, SignatureFormation);
    db.metrics().record_provider_execution(crate::db::QueryKind::FieldSignature);
    signature_stage!(perf_stage, SignatureContextSetup);
    let mut context = if let Some(inference) = initializer_inference.as_ref() {
        crate::checker::CheckingContext::new_with_dispatch_ref(store, hierarchy, resolver, declarations, inference.dispatch, field.owner.module.clone())
    } else {
        crate::checker::CheckingContext::new_with_scoped_native_dispatch(
            store,
            hierarchy,
            resolver,
            name_resolver,
            declarations,
            field.owner.module.clone(),
            native_cache,
        )
    };
    signature_stage!(perf_stage, SignatureFormation);
    if let Some(table) = trait_surfaces {
        context.attach_trait_surface_table(table);
    }
    if let Some(inference) = initializer_inference.as_ref() {
        context.attach_field_signatures(inference.field_signatures);
        context.attach_callable_signatures(inference.callable_signatures);
        context.attach_constructor_initializations(inference.constructor_initializations);
        context.attach_data_semantics(inference.data_semantics);
        context.attach_enum_semantics(inference.enum_semantics);
        context.attach_associated_families(inference.associated_families);
        context.current_class = Some(field.owner.clone());
        context.current_side = field.side;
    }
    let initializer_mode = initializer_inference
        .as_ref()
        .map_or(crate::checker::declaration_signature::StoredPropertyInitializerMode::Ignore, |inference| {
            if inference.cyclic_fields.is_some_and(|fields| fields.contains(&field)) {
                crate::checker::declaration_signature::StoredPropertyInitializerMode::DependenciesOnly
            } else {
                crate::checker::declaration_signature::StoredPropertyInitializerMode::Infer
            }
        });
    let Some(signature) =
        crate::checker::declaration_signature::semantic_field_signature_for_member_with_initializer_mode(&mut context, &field.owner, member, initializer_mode)
    else {
        return query_failure(db, key, format!("source member cannot publish field signature {field:?}"));
    };

    let mut captured_dependencies = context.semantic_dependencies_snapshot();
    if let Some(cyclic_fields) = initializer_inference.as_ref().and_then(|inference| inference.cyclic_fields) {
        captured_dependencies
            .retain(|dependency| !matches!(dependency, crate::checker::analysis::SemanticDependency::FieldSignature(field) if cyclic_fields.contains(field)));
    }
    let signature_diagnostics = Arc::<[SemanticDiagnostic]>::from(context.diagnostics.into_boxed_slice());

    if let Some(projections) = record_key_projections {
        captured_dependencies.extend(projections.dependencies());
    }
    signature_stage!(perf_stage, SignaturePublication);
    for dependency in &captured_dependencies {
        let outcome = initializer_inference
            .as_ref()
            .and_then(|inference| ensure_field_initializer_dependency_current(db, dependency, inference, store))
            .unwrap_or_else(|| ensure_semantic_dependency_current(db, dependency, linked, declarations, type_aliases, import_products, Some(store), resolver));
        match outcome {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
    }

    let mut dependency_keys = BTreeSet::from([QueryKey::DeclarationShell(field.owner.clone())]);
    dependency_keys.extend(
        captured_dependencies
            .iter()
            .map(semantic_dependency_query_key)
            .filter(|dependency| crate::artifact::query_root_is_reusable(dependency.kind()) || dependency.kind() == crate::db::QueryKind::HierarchyEdge),
    );
    // Computed keys consume live static authority even when that authority
    // cannot be exported as a reusable artifact root. Persistence eligibility
    // must not erase the exact observations used to form a Record type.
    if let Some(projections) = record_key_projections {
        dependency_keys.extend(projections.dependencies().iter().map(semantic_dependency_query_key));
    }
    dependency_keys.remove(&key);

    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    let mut visiting = BTreeSet::new();
    for dependency in dependency_keys {
        if !db.is_dependency_current(&dependency) {
            let _ = revalidate_existing_query_dependency(db, &dependency, &mut visiting);
        }
        if let Err(error) = db.record_dependency(&mut recorder, dependency) {
            return query_failure(db, key, error);
        }
    }

    let product_fingerprint = crate::db::fingerprint::field_signature_product_fingerprint(&signature, &*store);
    let signature = Arc::new(signature);
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::FieldSignature(Arc::new(crate::db::product::FieldSignatureProduct::new(
            signature.clone(),
            signature_diagnostics,
        ))),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(signature)
}

/// Revalidates owner products consumed from the session's current semantic
/// tables before the field query records its dependency edges.
fn ensure_field_initializer_dependency_current(
    db: &mut SemanticDb,
    dependency: &crate::checker::analysis::SemanticDependency,
    inference: &FieldInitializerInferenceContext<'_>,
    store: &TypeStore,
) -> Option<QueryOutcome<()>> {
    match dependency {
        crate::checker::analysis::SemanticDependency::FieldSignature(field) => {
            let key = QueryKey::FieldSignature(field.clone());
            Some(if revalidate_existing_query_dependency(db, &key, &mut BTreeSet::new()) {
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            })
        }
        crate::checker::analysis::SemanticDependency::CallableDeclarationContract(callable) => {
            let key = QueryKey::CallableDeclarationContract(callable.clone());
            Some(if revalidate_existing_query_dependency(db, &key, &mut BTreeSet::new()) {
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            })
        }
        crate::checker::analysis::SemanticDependency::CallableSignature(callable) => {
            let key = QueryKey::CallableSignature(callable.clone());
            Some(if revalidate_existing_query_dependency(db, &key, &mut BTreeSet::new()) {
                QueryOutcome::Ready(())
            } else {
                QueryOutcome::Blocked(BlockReason::SuppressedDependency)
            })
        }
        crate::checker::analysis::SemanticDependency::ConstructorInitialization(owner) => {
            let key = QueryKey::ConstructorInitialization(owner.clone());
            if db.is_dependency_current(&key) {
                return Some(QueryOutcome::Ready(()));
            }
            let paths = inference
                .constructor_initializations
                .iter()
                .filter(|(factory, _)| factory.owner == *owner)
                .map(|(_, product)| product.clone())
                .collect::<Vec<_>>()
                .into_boxed_slice();
            Some(unit_outcome(query_constructor_initialization_owner(
                db,
                Arc::new(crate::db::product::ConstructorInitializationOwnerProduct { owner: owner.clone(), paths }),
            )))
        }
        crate::checker::analysis::SemanticDependency::DataDeclaration(owner) => {
            let key = QueryKey::DataDeclaration(owner.clone());
            if db.is_dependency_current(&key) {
                return Some(QueryOutcome::Ready(()));
            }
            let Some(info) = inference.data_semantics.get(owner).cloned() else {
                return Some(QueryOutcome::Blocked(BlockReason::SuppressedDependency));
            };
            Some(unit_outcome(query_data_declaration(
                db,
                Arc::new(crate::db::product::DataDeclarationProduct {
                    info,
                    diagnostics: Arc::from(Vec::<SemanticDiagnostic>::new().into_boxed_slice()),
                }),
                store,
            )))
        }
        crate::checker::analysis::SemanticDependency::EnumDeclaration(owner) => {
            let key = QueryKey::EnumDeclaration(owner.clone());
            if db.is_dependency_current(&key) {
                return Some(QueryOutcome::Ready(()));
            }
            let Some(info) = inference.enum_semantics.enums.get(owner).cloned() else {
                return Some(QueryOutcome::Blocked(BlockReason::SuppressedDependency));
            };
            let variants = info
                .variants
                .iter()
                .filter_map(|variant| inference.enum_semantics.variants.get(variant).cloned())
                .collect::<Vec<_>>();
            Some(unit_outcome(query_enum_declaration(
                db,
                Arc::new(crate::db::product::EnumDeclarationProduct {
                    info,
                    variants: Arc::from(variants.into_boxed_slice()),
                    diagnostics: Arc::from(Vec::<SemanticDiagnostic>::new().into_boxed_slice()),
                }),
                store,
            )))
        }
        crate::checker::analysis::SemanticDependency::AssociatedSurface(owner) => {
            let key = QueryKey::AssociatedSurface(owner.clone());
            if db.is_dependency_current(&key) {
                return Some(QueryOutcome::Ready(()));
            }
            let surface = inference
                .associated_families
                .surfaces
                .get(owner)
                .cloned()
                .or_else(|| db.product(&key).and_then(|product| product.as_associated_surface()).cloned());
            let Some(surface) = surface else {
                return Some(QueryOutcome::Blocked(BlockReason::SuppressedDependency));
            };
            Some(unit_outcome(query_associated_surface(db, surface)))
        }
        _ => None,
    }
}

/// Revalidates an unchanged cached dependency and its exact dependency tree.
/// This lets an initializer query record a current edge to a retained field or
/// callable product without reconstructing that product from a parallel table.
fn revalidate_existing_query_dependency(db: &mut SemanticDb, key: &QueryKey, visiting: &mut BTreeSet<QueryKey>) -> bool {
    if db.is_dependency_current(key) {
        return true;
    }
    if !visiting.insert(key.clone()) {
        return false;
    }
    let dependencies = db
        .index()
        .dependencies_of(key)
        .unwrap_or_default()
        .iter()
        .map(|edge| edge.dependency.clone())
        .collect::<Vec<_>>();
    for dependency in dependencies {
        if !revalidate_existing_query_dependency(db, &dependency, visiting) {
            visiting.remove(key);
            return false;
        }
    }
    let current = db.validate_ready(key);
    visiting.remove(key);
    current
}

/// Adds the exact field/callable table values observed by current dependency
/// discovery to direct query identity. These tables are batch projections of
/// canonical products and can advance before their query products are
/// republished, so query-edge fingerprints alone do not describe the table
/// view used by the checker.
fn field_initializer_context_input_fingerprint(
    db: &SemanticDb,
    dependencies: &BTreeSet<crate::checker::analysis::SemanticDependency>,
    inference: &FieldInitializerInferenceContext<'_>,
    store: &TypeStore,
) -> InputFingerprint {
    let mut facts = BTreeMap::<QueryKey, Option<ProductFingerprint>>::new();
    for dependency in dependencies {
        match dependency {
            crate::checker::analysis::SemanticDependency::FieldSignature(field) => {
                let fingerprint = inference
                    .field_signatures
                    .get(field)
                    .map(|signature| crate::db::fingerprint::field_signature_product_fingerprint(signature, store));
                facts.insert(QueryKey::FieldSignature(field.clone()), fingerprint);
            }
            crate::checker::analysis::SemanticDependency::CallableDeclarationContract(callable) => {
                let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
                let fingerprint = db
                    .product(&contract_key)
                    .and_then(|product| product.as_callable_declaration_contract())
                    .map(|contract| crate::db::fingerprint::callable_declaration_contract_product_fingerprint(contract, store));
                facts.insert(contract_key, fingerprint);
            }
            crate::checker::analysis::SemanticDependency::CallableSignature(callable) => {
                let fingerprint = inference
                    .callable_signatures
                    .get(callable)
                    .map(|signature| crate::db::fingerprint::callable_signature_product_fingerprint(signature, store));
                facts.insert(QueryKey::CallableSignature(callable.clone()), fingerprint);
            }
            _ => {}
        }
    }

    let mut hasher = StableHasher::new();
    "FieldInitializerSemanticTableInputs/v2".hash(&mut hasher);
    for (dependency, fingerprint) in facts {
        dependency.hash(&mut hasher);
        fingerprint.hash(&mut hasher);
    }
    InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
}

pub(crate) fn declaration_signature_id_for_body(
    db: &SemanticDb,
    callable: &CallableId,
    unit: &ParsedModuleUnit,
    constructor_initializations: Option<&crate::signature::ConstructorInitializationTable>,
) -> Option<CallableId> {
    if callable.is_module_function() || callable.conformance_owner().is_some() {
        return Some(callable.clone());
    }
    // Initializer bodies have a distinct hidden instance identity. Their
    // declaration contract (including callable-local generics) belongs to the
    // paired public class-side factory recorded by the construction product.
    if let Some(factory) = constructor_initializations.and_then(|products| {
        products
            .iter()
            .find_map(|(_, product)| (product.initializer == *callable).then(|| product.factory.clone()))
    }) {
        return Some(factory);
    }
    if let Some(class_def) = class_definition_for(unit, callable.declaration_owner()) {
        if class_def.members.iter().any(|member| {
            matches!(
                member,
                telos_ast::ast::ClassMember::Initializer(initializer)
                    if crate::checker::declaration_signature::initializer_body_id(callable.declaration_owner(), initializer).as_ref() == Some(callable)
            )
        }) {
            // A source initializer without its canonical construction product
            // is incomplete. Do not reconstruct factory identity from syntax.
            return None;
        }
    }

    let definition_key = QueryKey::CallableDefinition(callable.clone());
    if db.is_dependency_current(&definition_key) && db.product(&definition_key).and_then(|product| product.as_callable_definition()).is_some() {
        return Some(callable.clone());
    }
    if let Some(class_def) = class_definition_for(unit, callable.declaration_owner()) {
        if class_def.members.iter().any(|member| {
            crate::checker::declaration_signature::callable_id_for_member_in(callable.declaration_owner(), &class_def.members, member).as_ref()
                == Some(callable)
        }) {
            return Some(callable.clone());
        }

        return None;
    }

    None
}

fn ensure_linked_interface(db: &mut SemanticDb, module: &ModuleId, linked: &LinkedProgram) -> QueryOutcome<Arc<LinkedModuleInterface>> {
    let Some(linked_module) = linked.modules.get(module) else {
        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
    };
    query_linked_interface(db, module.clone(), Arc::new(linked_module.interface.clone()))
}

fn ensure_callable_declaration_contract_with_inputs(
    db: &mut SemanticDb,
    callable: &CallableId,
    formal_inputs: &FormalQueryInputs<'_>,
    store: &mut TypeStore,
) -> QueryOutcome<Arc<crate::signature::CallableDeclarationContract>> {
    let key = QueryKey::CallableDeclarationContract(callable.clone());
    if db.validate_ready(&key) {
        if let Some(contract) = db.product(&key).and_then(|product| product.as_callable_declaration_contract()) {
            return QueryOutcome::Ready(contract.clone());
        }
    }
    let Some(unit) = formal_inputs.sources.get(callable.module()).cloned() else {
        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
    };
    query_callable_declaration_contract_with_inputs(
        db,
        callable.clone(),
        unit,
        SignatureQueryInputs {
            store,
            hierarchy: formal_inputs.hierarchy,
            resolver: formal_inputs.base_resolver,
            record_key_projections: None,
            declarations: formal_inputs.declarations,
            linked: Some(formal_inputs.linked),
            type_aliases: Some(formal_inputs.type_aliases),
            import_products: Some(formal_inputs.import_products),
            trait_surfaces: formal_inputs.conformance_semantics.map(|view| view.trait_surfaces),
        },
    )
}

/// Evaluates or retrieves the cached `LinkedModuleInterface` for a module.
pub fn query_linked_interface(db: &mut SemanticDb, module: ModuleId, linked_interface: Arc<LinkedModuleInterface>) -> QueryOutcome<Arc<LinkedModuleInterface>> {
    let query_start = Instant::now();
    let key = QueryKey::LinkedInterface(module);
    let prod_fp = crate::db::fingerprint::linked_interface_product_fingerprint(&linked_interface);
    let input_fingerprint = crate::db::fingerprint::linked_interface_input_fingerprint(&linked_interface);
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|p| p.as_linked_interface()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        prod_fp,
        SemanticProduct::LinkedInterface(linked_interface.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(linked_interface)
}

/// Evaluates or retrieves the cached `ModuleDiagnostics` for a module.
pub fn query_module_diagnostics(db: &mut SemanticDb, module: ModuleId, diagnostics: Arc<[SemanticDiagnostic]>) -> QueryOutcome<Arc<[SemanticDiagnostic]>> {
    let query_start = Instant::now();
    let key = QueryKey::ModuleDiagnostics(module.clone());
    let prod_fp = crate::db::fingerprint::module_diagnostics_product_fingerprint(&module, &diagnostics);
    let input_fingerprint = InputFingerprint::new(prod_fp.raw());
    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|p| p.as_module_diagnostics()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(product.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        prod_fp,
        SemanticProduct::ModuleDiagnostics(diagnostics.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(diagnostics)
}

/// Computes the exact `LinkedNameFact` for a module and name.
pub fn compute_linked_name_fact(
    module: &ModuleId,
    name: &str,
    linked: &LinkedProgram,
    declarations: &DeclarationTypeTable,
    prelude_types: &crate::prelude::PreludeTypeMap,
) -> crate::db::product::LinkedNameFact {
    let decl_candidate = DeclarationId::new(module.clone(), name.into());
    if declarations.contains(&decl_candidate) {
        return crate::db::product::LinkedNameFact::Local(decl_candidate);
    }

    if let Some(linked_mod) = linked.modules.get(module) {
        if let Some(&import_id) = linked_mod.bindings.imports.get::<str>(name) {
            if let Some(spec) = linked_mod.linked_reads.get(import_id.0 as usize) {
                match spec {
                    telos_modules::linker::LinkedReadSpec::Binding(sym) => {
                        let decl = DeclarationId::new(sym.module.clone(), sym.name.clone());
                        return crate::db::product::LinkedNameFact::ImportedBinding(decl);
                    }
                    telos_modules::linker::LinkedReadSpec::Module(target_mod) => {
                        return crate::db::product::LinkedNameFact::ImportedModule(target_mod.clone());
                    }
                }
            }
        }

        if let Some(route) = linked_mod.interface.getter_route(name) {
            match &route.target {
                telos_modules::interface::LinkedModuleRouteTarget::Binding { symbol: sym, .. } => {
                    let decl = DeclarationId::new(sym.module.clone(), sym.name.clone());
                    return crate::db::product::LinkedNameFact::ImportedBinding(decl);
                }
                telos_modules::interface::LinkedModuleRouteTarget::Module(target_mod) => {
                    return crate::db::product::LinkedNameFact::ImportedModule(target_mod.clone());
                }
                telos_modules::interface::LinkedModuleRouteTarget::Function { .. } => {}
            }
        }
    }

    if let Some(decl) = prelude_types.get(name) {
        if declarations.contains(decl) {
            return crate::db::product::LinkedNameFact::ImportedBinding(decl.clone());
        }
    }

    crate::db::product::LinkedNameFact::Absent
}

/// Computes the fact for one exact public route.
pub fn compute_public_export_fact(
    module: &ModuleId,
    selector: &telos_common::selector::Selector,
    resolver: &dyn TypeResolver,
) -> crate::types::annotation::ModuleRouteResolution<crate::db::product::PublicExportFact> {
    match resolver.resolve_module_route(module, selector) {
        crate::types::annotation::ModuleRouteResolution::Unavailable => crate::types::annotation::ModuleRouteResolution::Unavailable,
        crate::types::annotation::ModuleRouteResolution::AvailableAbsent => crate::types::annotation::ModuleRouteResolution::AvailableAbsent,
        crate::types::annotation::ModuleRouteResolution::AvailablePresent(route) => {
            crate::types::annotation::ModuleRouteResolution::AvailablePresent(crate::db::product::PublicExportFact::Present(route.target))
        }
    }
}

/// Evaluates or retrieves the cached `LinkedNameProduct` for a module name.
pub fn query_linked_name(
    db: &mut SemanticDb,
    module: ModuleId,
    name: String,
    linked: &LinkedProgram,
    declarations: &DeclarationTypeTable,
    prelude_types: &crate::prelude::PreludeTypeMap,
) -> QueryOutcome<Arc<crate::db::product::LinkedNameProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::LinkedName(module.clone(), name.clone());

    // Exact name facts are invalidated through the current linked interface.
    // Materialize that prerequisite before attempting reuse; otherwise a
    // cached name fact could validate against an older interface revision.
    let has_linked_interface = match linked.modules.get(&module) {
        Some(linked_mod) => match query_linked_interface(db, module.clone(), Arc::new(linked_mod.interface.clone())) {
            QueryOutcome::Ready(_) => true,
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        },
        None => false,
    };

    let fact = compute_linked_name_fact(&module, &name, linked, declarations, prelude_types);
    let product = Arc::new(crate::db::product::LinkedNameProduct {
        module: module.clone(),
        name,
        fact,
    });
    let input_fingerprint = crate::db::fingerprint::linked_name_input_fingerprint_with_module(&product, linked.modules.get(&module));
    let product_fingerprint = crate::db::fingerprint::linked_name_product_fingerprint(&product);

    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_linked_name()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    if has_linked_interface {
        if let Err(error) = db.record_dependency(&mut recorder, QueryKey::LinkedInterface(module.clone())) {
            return query_failure(db, key, error);
        }
    }

    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::LinkedName(product.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Publishes the authoritative internal behavior surface as a catalog product.
pub fn query_module_behavior_catalog(
    db: &mut SemanticDb,
    surface: Arc<crate::module_functions::ModuleBehaviorSurface>,
) -> QueryOutcome<Arc<crate::module_functions::ModuleBehaviorSurface>> {
    let query_start = Instant::now();
    let key = QueryKey::ModuleBehaviorCatalog(surface.module().clone());
    let (input, product) = crate::db::fingerprint::module_behavior_catalog_fingerprints(&surface);
    if validate_reuse_timed(db, &key, input, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_module_behavior_catalog()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input,
        product,
        SemanticProduct::ModuleBehaviorCatalog(surface.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(surface)
}

/// Publishes one exact internal route, including an absent route as a fact.
pub fn query_module_behavior_route(
    db: &mut SemanticDb,
    surface: &crate::module_functions::ModuleBehaviorSurface,
    selector: telos_common::selector::Selector,
) -> QueryOutcome<Arc<crate::db::product::ModuleBehaviorRouteProduct>> {
    use crate::db::product::{ModuleBehaviorRouteFact, ModuleBehaviorRouteProduct};
    let query_start = Instant::now();
    let key = QueryKey::ModuleBehaviorRoute(surface.module().clone(), selector.clone());
    let fact = surface
        .by_selector(&selector)
        .cloned()
        .map_or(ModuleBehaviorRouteFact::Absent, ModuleBehaviorRouteFact::Present);
    let product = Arc::new(ModuleBehaviorRouteProduct {
        module: surface.module().clone(),
        selector,
        fact,
    });
    let (input, fingerprint) = crate::db::fingerprint::module_behavior_route_fingerprints(&product);
    if validate_reuse_timed(db, &key, input, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_module_behavior_route()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input,
        fingerprint,
        SemanticProduct::ModuleBehaviorRoute(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Evaluates or retrieves the cached product for an exact public module route.
///
/// Getter selector encodings are identical to the historical name keys, so
/// existing Getter consumers remain a derived compatibility path.
pub fn query_public_export(
    db: &mut SemanticDb,
    module: ModuleId,
    selector: String,
    resolver: &dyn TypeResolver,
) -> QueryOutcome<Arc<crate::db::product::PublicExportProduct>> {
    let selector = match telos_common::selector::Selector::try_decode_exact(&selector) {
        Ok(selector) => selector,
        Err(error) => return query_failure(db, QueryKey::PublicExport(module, selector), error.to_string()),
    };
    query_public_module_route(db, module, selector, resolver)
}

/// Evaluates or retrieves the cached product for an exact public module route.
pub fn query_public_module_route(
    db: &mut SemanticDb,
    module: ModuleId,
    selector: telos_common::selector::Selector,
    resolver: &dyn TypeResolver,
) -> QueryOutcome<Arc<crate::db::product::PublicExportProduct>> {
    let query_start = Instant::now();
    let encoded_selector = selector.encode();
    let key = QueryKey::PublicExport(module.clone(), encoded_selector);

    // The session seeds this exact projection from linked-route deltas. It
    // does not depend on unrelated entries in the aggregate interface.
    let fact = match compute_public_export_fact(&module, &selector, resolver) {
        crate::types::annotation::ModuleRouteResolution::Unavailable => {
            return query_blocked(db, key, BlockReason::SuppressedDependency);
        }
        crate::types::annotation::ModuleRouteResolution::AvailableAbsent => crate::db::product::PublicExportFact::Absent,
        crate::types::annotation::ModuleRouteResolution::AvailablePresent(fact) => fact,
    };
    let product = Arc::new(crate::db::product::PublicExportProduct {
        module: module.clone(),
        selector,
        fact,
    });
    let product_fingerprint = crate::db::fingerprint::public_export_product_fingerprint(&product);
    let input_fingerprint = crate::db::fingerprint::public_export_route_input_fingerprint(&product);

    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_public_export()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::PublicExport(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

/// Evaluates or retrieves the cached `ImportResolutionProduct` for an import site.
pub fn query_resolved_import(
    db: &mut SemanticDb,
    site: telos_modules::identity::ImportSiteId,
    product: Arc<telos_modules::resolver::ImportResolutionProduct>,
) -> QueryOutcome<Arc<telos_modules::resolver::ImportResolutionProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::ResolvedImport(site);
    let input_fingerprint = crate::db::fingerprint::resolved_import_input_fingerprint(&product);
    let product_fingerprint = crate::db::fingerprint::resolved_import_product_fingerprint(&product);

    if validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(cached) = db.product(&key).and_then(|value| value.as_resolved_import()) {
            db.metrics().record_hit();
            return QueryOutcome::Ready(cached.clone());
        }
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();
    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::ResolvedImport(product.clone()),
        Vec::new(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CallableBodyDeclarationRequirement {
    Required,
    SignaturelessSynthetic,
}

/// Inputs for one callable-body query.
pub struct CallableBodyQuery<'a> {
    pub callable: CallableId,
    pub body: &'a [Statement],
    pub body_range: SourceRange,
    /// Optional canonical declaration contract supplied by a non-nominal
    /// owner such as a trait surface. Nominal bodies resolve this from the
    /// first-class declaration-contract query product.
    pub declared_contract: Option<(&'a CallableId, &'a crate::signature::CallableDeclarationContract)>,
    /// Optional explicit owner generic metadata for non-nominal callables.
    pub owner_generic_signature: Option<&'a crate::types::parameter::GenericSignature>,
    /// Optional concrete receiver used by conformance witness body checking.
    pub receiver_value_override: Option<TypeId>,
    /// Optional type-level `Self` specialization that leaves the runtime
    /// receiver value unchanged.
    pub instance_self_override: Option<TypeId>,
    /// Optional abstract trait contract used for trait default body analysis.
    pub trait_surface: Option<&'a crate::traits::TraitSurface>,
    pub store: &'a mut TypeStore,
    pub hierarchy: &'a dyn TypeHierarchy,
    pub resolver: &'a dyn TypeResolver,
    pub declarations: &'a DeclarationTypeTable,
    pub dispatch: &'a SurfaceDispatchResolver,
    pub module: ModuleId,
    pub budget: QueryBudget,
    pub cancel: &'a CancellationToken,
    pub formal_inputs: Option<&'a FormalQueryInputs<'a>>,
}

/// Scheduling-only snapshot of an attempted body read frontier. No entry
/// here is a certified dependency or a published negative observation.
#[derive(Clone, Debug)]
pub(crate) struct TentativeBodyReads {
    reads: BTreeMap<QueryKey, (Option<ProductFingerprint>, Option<ProductFingerprint>)>,
    dispatch_projections: BTreeMap<crate::identity::ConformanceHeadId, Option<ProductFingerprint>>,
    direct_dispatch_reads: BTreeSet<crate::identity::ConformanceHeadId>,
}

impl TentativeBodyReads {
    pub(crate) fn capture(
        db: &SemanticDb,
        callable: &CallableId,
        status: CallableAnalysisStatus,
        dependencies: &[crate::checker::analysis::SemanticDependency],
        observations: &BTreeMap<QueryKey, ProductFingerprint>,
        view: &crate::trait_dispatch::ConformanceSemanticView<'_>,
        declared_contract: Option<&crate::db::SemanticObservation>,
        definition: Option<&crate::db::SemanticObservation>,
    ) -> Option<Self> {
        // A nested unpublished proof can hide additional prerequisites.
        // Conformance witness bodies also consume owner-context inputs not
        // represented by ordinary dispatch reads. Do not park these yet.
        if callable.conformance_owner().is_some()
            || !status.is_complete()
            || !dependencies
                .iter()
                .any(|dependency| matches!(dependency, crate::checker::analysis::SemanticDependency::ConformanceDispatch(_)))
        {
            return None;
        }
        let mut reads = BTreeMap::new();
        let mut dispatch_projections = BTreeMap::new();
        let mut direct_dispatch_reads = BTreeSet::new();
        for dep in dependencies {
            let key = semantic_dependency_query_key(dep);
            let current = db.dependency_fingerprint(&key);
            match &key {
                QueryKey::ConformanceDispatch(head) => {
                    direct_dispatch_reads.insert(head.clone());
                    dispatch_projections.insert(head.clone(), view.fingerprint_for(head));
                }
                QueryKey::GenericConformance(_) => return None,
                // Unmaterialized or inconsistent non-dispatch reads do not
                // yet have a complete wake-up condition.
                _ if current.is_none() || observations.get(&key).copied() != current => return None,
                _ => {}
            }
            reads.insert(key.clone(), (current, db.ready_product_fingerprint(&key)));
        }
        for (key, fingerprint) in observations {
            if matches!(
                key,
                QueryKey::DerivedDispatchCandidates(..) | QueryKey::ConformanceCandidateCatalog(_) | QueryKey::ConformanceDiscovery(_)
            ) {
                let current = db.dependency_fingerprint(key);
                if current != Some(*fingerprint) {
                    return None;
                }
                reads.insert(key.clone(), (current, db.ready_product_fingerprint(key)));
            }
        }
        for observation in declared_contract.into_iter().chain(definition) {
            let key = &observation.dependency;
            let current = db.dependency_fingerprint(key);
            if current != Some(observation.observed_fingerprint) {
                return None;
            }
            reads.insert(key.clone(), (current, db.ready_product_fingerprint(key)));
        }
        Some(Self {
            reads,
            dispatch_projections,
            direct_dispatch_reads,
        })
    }

    pub(crate) fn contains_dispatch(&self, head: &crate::identity::ConformanceHeadId) -> bool {
        self.direct_dispatch_reads.contains(head)
    }

    pub(crate) fn changed(
        &self,
        db: &SemanticDb,
        plans: &crate::impls::ConformanceWitnessPlans,
        rules: &crate::derived_conformance::DerivedConformanceRuleIndex,
    ) -> bool {
        self.reads
            .iter()
            .any(|(key, previous)| *previous != (db.dependency_fingerprint(key), db.ready_product_fingerprint(key)))
            || self
                .dispatch_projections
                .iter()
                .any(|(head, previous)| *previous != crate::trait_dispatch::conformance_dispatch_fingerprint(plans, rules, head))
    }
}

/// Settlement entry retains a fresh tentative read frontier only for an
/// exact directly observed dispatch blocker. Early failures and cache hits
/// leave the caller's frontier empty.
pub(crate) fn query_callable_body_for_settlement(
    db: &mut SemanticDb,
    query: CallableBodyQuery<'_>,
    expression: Option<&telos_ast::ast::Expr>,
    tentative: &mut Option<TentativeBodyReads>,
) -> QueryOutcome<Arc<CallableAnalysis>> {
    *tentative = None;
    let outcome = query_callable_body_with_requirement(db, query, CallableBodyDeclarationRequirement::Required, expression, Some(&mut *tentative));
    if !matches!(&outcome, QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(owner))
        if matches!(owner.as_ref(), QueryKey::ConformanceDispatch(head)
            if tentative.as_ref().is_some_and(|reads| reads.contains_dispatch(head))))
    {
        *tentative = None;
    }
    outcome
}

/// Evaluates or retrieves the cached `CallableAnalysis` for a declared callable body.
///
/// Declared bodies fail closed unless their canonical
/// `CallableDeclarationContract` product is current. Tests that intentionally
/// exercise a body without a declaration must use
/// [`query_signatureless_callable_body`] explicitly.
pub fn query_callable_body(db: &mut SemanticDb, query: CallableBodyQuery<'_>) -> QueryOutcome<Arc<CallableAnalysis>> {
    query_callable_body_with_requirement(db, query, CallableBodyDeclarationRequirement::Required, None, None)
}

/// Evaluates a callable whose retained source body is one expression.
pub fn query_callable_expression_body(
    db: &mut SemanticDb,
    query: CallableBodyQuery<'_>,
    expression: &telos_ast::ast::Expr,
) -> QueryOutcome<Arc<CallableAnalysis>> {
    query_callable_body_with_requirement(db, query, CallableBodyDeclarationRequirement::Required, Some(expression), None)
}

/// Low-level query entry for synthetic DB fixtures that deliberately have no
/// source declaration and therefore no canonical callable-signature product.
pub fn query_signatureless_callable_body(db: &mut SemanticDb, query: CallableBodyQuery<'_>) -> QueryOutcome<Arc<CallableAnalysis>> {
    query_callable_body_with_requirement(db, query, CallableBodyDeclarationRequirement::SignaturelessSynthetic, None, None)
}

/// Evaluates a declared callable body while allowing missing formal prerequisites
/// to be evaluated from borrowed current workspace inputs.
pub fn query_callable_body_with_formal_inputs(db: &mut SemanticDb, query: CallableBodyQuery<'_>) -> QueryOutcome<Arc<CallableAnalysis>> {
    query_callable_body_with_requirement(db, query, CallableBodyDeclarationRequirement::Required, None, None)
}

/// Evaluates or retrieves one context-aware executable attribute argument.
/// The dedicated key prevents attribute evidence from replacing an owner's
/// ordinary body analysis.
pub fn query_attribute_argument(
    db: &mut SemanticDb,
    id: crate::attribute_analysis::AttributeArgumentId,
    query: CallableBodyQuery<'_>,
    attribute_context: crate::attribute_analysis::AttributeAnalysisContext,
) -> QueryOutcome<Arc<crate::attribute_analysis::AttributeArgumentAnalysis>> {
    let query_start = Instant::now();
    let CallableBodyQuery {
        callable,
        body,
        body_range,
        declared_contract,
        owner_generic_signature,
        receiver_value_override,
        instance_self_override,
        trait_surface,
        store,
        hierarchy,
        resolver,
        declarations,
        dispatch,
        module,
        budget,
        cancel,
        formal_inputs,
    } = query;
    let key = QueryKey::AttributeArgument(id.clone());
    let Some(inputs) = formal_inputs else {
        return query_failure(db, key, "attribute argument analysis requires current formal inputs");
    };
    let body_input = crate::db::fingerprint::callable_body_input_fingerprint_with_formal_inputs(
        &callable,
        body,
        body_range,
        store,
        crate::db::fingerprint::CallableBodyFormalInputFingerprint {
            sources: inputs.sources,
            source_resolution_input: inputs.source_resolution_input,
            linked_component_product: inputs.linked_component_product,
            lifecycle: inputs.field_lifecycle,
            owner_generic_signature,
            declared_contract: declared_contract.map(|(_, contract)| contract),
            instance_self_override,
            trait_surface,
            conformance_semantics: inputs.conformance_semantics,
        },
    );
    let mut input_hasher = StableHasher::new();
    id.hash(&mut input_hasher);
    attribute_context.hash(&mut input_hasher);
    body_input.hash(&mut input_hasher);
    let input_fingerprint = InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(input_hasher.finish128()));

    let mut budget = budget;
    match ensure_cached_formal_semantic_dependencies_current(db, &key, inputs, store, Some(&mut budget), Some(cancel)) {
        QueryOutcome::Ready(()) => {}
        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
        QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
    }
    if validate_reuse_timed(db, &key, input_fingerprint, query_start)
        && let Some(cached) = db.product(&key).and_then(|product| product.as_attribute_argument())
    {
        db.metrics().record_hit();
        return QueryOutcome::Ready(cached.clone());
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let crate::checker::body::ObservedCallableAnalysis {
        mut analysis,
        control,
        remaining_budget,
        ..
    } = crate::checker::body::analyze_attribute_argument_with_observations(
        crate::checker::body::BodyAnalysisContext {
            store,
            hierarchy,
            resolver,
            declarations,
            dispatch,
            trait_surface,
            conformance_semantics: inputs.conformance_semantics,
            observation_db: None,
            module_values: inputs.module_values,
            linked_module: inputs.linked.modules.get(&module),
            semantic_linked_module: inputs.semantic_linked.and_then(|semantic| semantic.modules.get(&module)),
            module: module.clone(),
            caller_package: Some(inputs.topology.owning_package(&module)),
            access_topology: Some(inputs.topology),
        },
        crate::checker::body::CallableBodyRequest {
            callable,
            body,
            body_range,
            owner_generic_signature,
            receiver_value_override,
            instance_self_override,
            declared_contract,
            budget,
            cancel,
            field_signatures: inputs.field_signatures,
            field_lifecycle: inputs.field_lifecycle,
            constructor_initializations: inputs.constructor_initializations,
            callable_signatures: inputs.callable_signatures,
            enum_semantics: inputs.enum_semantics,
            data_semantics: inputs.data_semantics,
            associated_families: inputs.associated_families,
            conformance_semantics: inputs.conformance_semantics,
        },
        attribute_context,
    );
    budget = remaining_budget;
    if id.is_construction() {
        crate::attribute_analysis::validate_runtime_attribute_conformance(&mut analysis, &id, store, declarations, hierarchy, inputs.conformance_semantics);
    }
    let product_fingerprint = crate::db::fingerprint::callable_body_product_fingerprint(&analysis, store);
    let mut full_product_hasher = StableHasher::new();
    id.hash(&mut full_product_hasher);
    product_fingerprint.hash(&mut full_product_hasher);
    let product_fingerprint = ProductFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(full_product_hasher.finish128()));
    let product = Arc::new(crate::attribute_analysis::AttributeArgumentAnalysis {
        id: id.clone(),
        analysis: Arc::new(analysis),
    });

    match product.analysis.status {
        CallableAnalysisStatus::Cancelled => {
            db.metrics().record_cancellation();
            query_cancelled(db, key)
        }
        CallableAnalysisStatus::BudgetExceeded => {
            let report = match control {
                crate::checker::analysis::AnalysisControlTerminal::BudgetExceeded(report) => report,
                _ => crate::db::budget::BudgetReport::new(crate::db::budget::BudgetKind::Steps, budget.max_steps, budget.steps_taken),
            };
            db.metrics().record_budget_exhaustion();
            query_budget_exceeded(db, key, report)
        }
        CallableAnalysisStatus::Blocked => query_blocked(db, key, BlockReason::SuppressedDependency),
        CallableAnalysisStatus::Complete | CallableAnalysisStatus::Partial | CallableAnalysisStatus::InternalFailure(_) => {
            let mut recorder = crate::db::DependencyRecorder::new(key.clone());
            for semantic_dependency in product.analysis.semantic_dependencies.iter() {
                match ensure_formal_semantic_dependency_current(db, semantic_dependency, inputs, store, Some(&mut budget), Some(cancel)) {
                    QueryOutcome::Ready(()) => {}
                    QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                    QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report.clone()),
                    QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                    QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
                }
                let dependency = semantic_dependency_query_key(semantic_dependency);
                if dependency == key {
                    return query_failure(db, key, "attribute argument captured a self-dependency");
                }
                if let crate::checker::analysis::SemanticDependency::ConformanceDispatch(impl_id) = semantic_dependency {
                    let Some(fingerprint) = inputs.conformance_semantics.and_then(|view| view.fingerprint_for(impl_id)) else {
                        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
                    };
                    recorder.record(dependency, fingerprint);
                } else if let crate::checker::analysis::SemanticDependency::TraitDispatchBucket(bucket) = semantic_dependency {
                    let Some(fingerprint) = inputs.conformance_semantics.map(|view| view.bucket_fingerprint(bucket)) else {
                        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
                    };
                    recorder.record(dependency, fingerprint);
                } else if let Err(error) = db.record_dependency(&mut recorder, dependency) {
                    return query_failure(db, key, error);
                }
            }
            if let Err(error) = publish_current_product(
                db,
                key.clone(),
                input_fingerprint,
                product_fingerprint,
                SemanticProduct::AttributeArgument(product.clone()),
                recorder.finish(),
            ) {
                return query_failure(db, key, error);
            }
            QueryOutcome::Ready(product)
        }
    }
}

/// Computes and caches the canonical declaration-scoped `AttributePublicationProduct`.
pub fn query_attribute_publication(
    db: &mut SemanticDb,
    owner: DeclarationId,
    attribute_analyses: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_analysis::AttributeArgumentAnalysis>>,
    privileged_attributes: &BTreeMap<crate::attribute_analysis::AttributeArgumentId, Arc<crate::attribute_staging::PrivilegedAttributeApplication>>,
    attribute_argument_packs: &BTreeMap<CallableId, TypeId>,
    class_wide_attribute_targets: &BTreeMap<DeclarationId, BTreeSet<CallableId>>,
    pending_attribute_providers: &crate::attribute_staging::PendingAttributeProviders,
    _conformance_semantics: Option<&crate::trait_dispatch::ConformanceSemanticView<'_>>,
    store: &TypeStore,
    static_values: &crate::static_value::StaticValueStore,
) -> QueryOutcome<Arc<crate::attribute_publication::AttributePublicationProduct>> {
    let query_start = Instant::now();
    let key = QueryKey::AttributePublication(owner.clone());
    let input_fingerprint = crate::db::fingerprint::attribute_publication_input_fingerprint(
        &owner,
        attribute_analyses,
        privileged_attributes,
        attribute_argument_packs,
        class_wide_attribute_targets,
        pending_attribute_providers,
        store,
        static_values,
    );

    // Publication runs after the session has settled the current structural
    // and attribute-analysis inputs. Unchanged prerequisites may still carry
    // an older validation revision because their providers were not scheduled.
    // Validate retained observations before deciding whether to discard the
    // publication; never replace an observed fingerprint to manufacture a hit.
    if db.query_state(&key).and_then(QueryState::input_fingerprint) == Some(input_fingerprint) {
        let retained_dependencies = db
            .index()
            .dependencies_of(&key)
            .unwrap_or_default()
            .iter()
            .map(|edge| edge.dependency.clone())
            .collect::<Vec<_>>();
        let mut visiting = BTreeSet::new();
        for dependency in retained_dependencies {
            if !db.is_dependency_current(&dependency) {
                let _ = revalidate_existing_query_dependency(db, &dependency, &mut visiting);
            }
        }
    }

    if validate_reuse_timed(db, &key, input_fingerprint, query_start)
        && let Some(cached) = db.product(&key).and_then(|product| product.as_attribute_publication())
    {
        db.metrics().record_hit();
        return QueryOutcome::Ready(cached.clone());
    }
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    let product = Arc::new(crate::attribute_publication::build_single_attribute_publication(
        &owner,
        attribute_analyses,
        privileged_attributes,
        attribute_argument_packs,
        class_wide_attribute_targets,
        pending_attribute_providers,
        store,
        static_values,
    ));
    let product_fingerprint = crate::db::fingerprint::attribute_publication_product_fingerprint(&product);
    let mut recorder = crate::db::DependencyRecorder::new(key.clone());
    let mut visiting = BTreeSet::new();

    if owner.name.as_ref() != "<main>" {
        for dep_key in [
            QueryKey::DeclarationShell(owner.clone()),
            QueryKey::DeclarationSurface(owner.clone()),
            QueryKey::HierarchyEdge(owner.clone()),
        ] {
            if db.query_state(&dep_key).is_some() {
                if !db.is_dependency_current(&dep_key) {
                    let _ = revalidate_existing_query_dependency(db, &dep_key, &mut visiting);
                }
                if let Err(error) = db.record_dependency(&mut recorder, dep_key) {
                    return query_failure(db, key, error);
                }
            }
        }
    }

    for (id, analysis) in attribute_analyses {
        if !crate::attribute_publication::owner_matches_declaration(id, &owner) {
            continue;
        }
        // Export-ineligible dependencies (`AttributeArgument`, `ConformanceDispatch`,
        // `TraitDispatchBucket`, etc.) are already captured by
        // `attribute_publication_input_fingerprint` via `attribute_analyses`;
        // keeping only export-eligible dependencies lets `AttributePublication`
        // survive canonical `.telosc` freeze while preserving incremental invalidation.
        for semantic_dependency in analysis.analysis.semantic_dependencies.iter() {
            let dependency = semantic_dependency_query_key(semantic_dependency);
            if dependency == key {
                continue;
            }
            if !crate::artifact::query_root_is_reusable(dependency.kind()) && dependency.kind() != crate::db::QueryKind::HierarchyEdge {
                continue;
            }
            if db.query_state(&dependency).is_some() {
                if !db.is_dependency_current(&dependency) {
                    let _ = revalidate_existing_query_dependency(db, &dependency, &mut visiting);
                }
                if let Err(error) = db.record_dependency(&mut recorder, dependency) {
                    return query_failure(db, key, error);
                }
            }
        }
    }

    if let Err(error) = publish_current_product(
        db,
        key.clone(),
        input_fingerprint,
        product_fingerprint,
        SemanticProduct::AttributePublication(product.clone()),
        recorder.finish(),
    ) {
        return query_failure(db, key, error);
    }
    QueryOutcome::Ready(product)
}

fn query_callable_body_with_requirement(
    db: &mut SemanticDb,
    query: CallableBodyQuery<'_>,
    signature_requirement: CallableBodyDeclarationRequirement,
    expression_body: Option<&telos_ast::ast::Expr>,
    tentative: Option<&mut Option<TentativeBodyReads>>,
) -> QueryOutcome<Arc<CallableAnalysis>> {
    #[cfg(feature = "perf-observability")]
    let perf = telos_observability::PerfContext::current_thread();
    #[cfg(feature = "perf-observability")]
    let perf_enabled = perf.collects_details();
    #[cfg(feature = "perf-observability")]
    if perf_enabled {
        perf.record_counter(telos_observability::PerfCounter::CallableBodyRequests, 1);
    }
    #[cfg(feature = "perf-observability")]
    let request_span = CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyRequest).map(|mut scope| {
        let family = if query.trait_surface.is_some() {
            "trait_default"
        } else if matches!(&query.callable.owner, crate::identity::CallableOwnerId::Conformance(_)) {
            "conformance_witness"
        } else if query.callable.is_module_function() {
            "module_function"
        } else if db.product(&QueryKey::CallableDefinition(query.callable.clone())).is_some() {
            "definition_backed"
        } else {
            "declaration"
        };
        scope.span.tag("body_family", family);
        scope.span.tag("callable_key", format!("{:?}", query.callable));
        if callable_acquisition_census_enabled() {
            scope.span.tag("acq_shape", callable_acquisition_source_shape(query.body, expression_body));
            let definition = db
                .product(&QueryKey::CallableDefinition(query.callable.clone()))
                .and_then(|product| product.as_callable_definition());
            let primary_source = definition.is_none_or(|definition| {
                matches!(&definition.origin, crate::impls::CallableDefinitionOrigin::PrimaryDeclaration)
                    && matches!(&definition.body_provenance, crate::impls::CallableDefinitionBodyProvenance::SourceBody)
            });
            scope.span.tag(
                "acq_primary_getter",
                ((family == "declaration" || family == "definition_backed")
                    && primary_source
                    && matches!(&query.callable.owner, crate::identity::CallableOwnerId::Declaration(_))
                    && query.callable.local.is_primary()
                    && query.callable.selector.kind == telos_common::selector::SelectorKind::Getter)
                    .to_string(),
            );
            scope.span.tag("acq_class_side", query.callable.side.is_class().to_string());
            let generic = |signature: &crate::types::parameter::GenericSignature| !signature.parameters.is_empty() || !signature.constraints.is_empty();
            let owner_generic = query.owner_generic_signature.is_some_and(generic)
                || query
                    .callable
                    .try_declaration_owner()
                    .and_then(|owner| query.declarations.generic_signature(owner))
                    .is_some_and(generic);
            scope.span.tag("acq_owner_generic", owner_generic.to_string());
            scope.span.tag(
                "acq_source_context",
                (query.formal_inputs.is_some()
                    && query.receiver_value_override.is_none()
                    && query.instance_self_override.is_none()
                    && query.trait_surface.is_none())
                .to_string(),
            );
            scope.span.tag("acq_module", format!("{:?}", query.module));
        }
        scope
    });
    #[cfg(feature = "perf-observability")]
    let mut prep_span = CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyPreparation);
    #[cfg(feature = "perf-observability")]
    let mut post_span = None;
    #[cfg(feature = "perf-observability")]
    let mut lifecycle_kind = CallableBodyLifecycleKind::Other;

    let outcome = query_callable_body_with_requirement_inner(
        db,
        query,
        signature_requirement,
        expression_body,
        tentative,
        #[cfg(feature = "perf-observability")]
        &mut prep_span,
        #[cfg(feature = "perf-observability")]
        &mut post_span,
        #[cfg(feature = "perf-observability")]
        &mut lifecycle_kind,
    );

    #[cfg(feature = "perf-observability")]
    {
        let terminal = callable_body_perf_outcome(&outcome);
        if let Some(span) = post_span.take() {
            span.finish(terminal);
        }
        if let Some(span) = prep_span.take() {
            span.finish(terminal);
        }
        if let Some(mut span) = request_span {
            if callable_acquisition_census_enabled() {
                if let QueryOutcome::Ready(analysis) = &outcome {
                    record_callable_acquisition_census(&mut span.span, db, analysis);
                }
            }
            span.span.tag(
                "lifecycle",
                match lifecycle_kind {
                    CallableBodyLifecycleKind::DirectReuse => "direct_reuse",
                    CallableBodyLifecycleKind::RevalidatedReuse => "revalidated_reuse",
                    CallableBodyLifecycleKind::RelocatedReuse => "relocated_reuse",
                    CallableBodyLifecycleKind::AcquiredPriorValue => "acquired_prior_value",
                    CallableBodyLifecycleKind::Recomputed => "recompute",
                    CallableBodyLifecycleKind::Other => "preparation_terminal",
                },
            );
            span.finish(terminal);
        }
    }
    #[cfg(feature = "perf-observability")]
    if perf_enabled {
        let counter = match &outcome {
            QueryOutcome::Ready(_) => match lifecycle_kind {
                CallableBodyLifecycleKind::DirectReuse => telos_observability::PerfCounter::CallableBodyDirectReuse,
                CallableBodyLifecycleKind::RevalidatedReuse => telos_observability::PerfCounter::CallableBodyRevalidatedReuse,
                CallableBodyLifecycleKind::RelocatedReuse => telos_observability::PerfCounter::CallableBodyRelocatedReuse,
                CallableBodyLifecycleKind::AcquiredPriorValue => telos_observability::PerfCounter::CallableBodyAcquiredPriorValue,
                CallableBodyLifecycleKind::Recomputed | CallableBodyLifecycleKind::Other => telos_observability::PerfCounter::CallableBodyRecomputed,
            },
            QueryOutcome::Blocked(_) => telos_observability::PerfCounter::CallableBodyBlocked,
            QueryOutcome::BudgetExceeded(_) => telos_observability::PerfCounter::CallableBodyBudgetExceeded,
            QueryOutcome::Cancelled => telos_observability::PerfCounter::CallableBodyCancelled,
            QueryOutcome::Failed(_) => telos_observability::PerfCounter::CallableBodyFailed,
        };
        perf.record_counter(counter, 1);
    }
    outcome
}

// Diagnostic census only: no eligibility decision can authorize reuse.
#[cfg(feature = "perf-observability")]
fn callable_acquisition_census_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("TELOS_CALLABLE_ACQUISITION_CENSUS").is_some_and(|value| value == "1"))
}

#[cfg(feature = "perf-observability")]
fn callable_acquisition_source_shape(body: &[Statement], expression_body: Option<&telos_ast::ast::Expr>) -> &'static str {
    use telos_ast::ast::Expr;
    let expression = expression_body.or_else(|| match body {
        [Statement::Expr { expr, .. }] => Some(expr),
        [Statement::Return(statement)] => statement.value.as_ref(),
        _ => None,
    });
    match expression {
        Some(Expr::Char { .. } | Expr::Int { .. } | Expr::Float { .. } | Expr::String { .. } | Expr::Boolean { .. }) => "single_literal",
        Some(Expr::Var { .. }) => "single_name",
        Some(Expr::Field { .. }) => "single_field",
        Some(_) => "single_other_expression",
        None if body.is_empty() => "empty",
        None => "statements",
    }
}

#[cfg(feature = "perf-observability")]
fn checked_body_frontier_probe_store() -> &'static std::sync::Mutex<BTreeMap<CallableId, Vec<crate::db::dependency::SemanticObservation>>> {
    static STORE: std::sync::OnceLock<std::sync::Mutex<BTreeMap<CallableId, Vec<crate::db::dependency::SemanticObservation>>>> = std::sync::OnceLock::new();
    STORE.get_or_init(|| std::sync::Mutex::new(BTreeMap::new()))
}

#[cfg(feature = "perf-observability")]
pub(crate) fn checked_body_observations_for_probe(callable: &CallableId) -> Option<Vec<crate::db::dependency::SemanticObservation>> {
    checked_body_frontier_probe_store().lock().ok()?.get(callable).cloned()
}

#[cfg(feature = "perf-observability")]
fn record_callable_acquisition_census(span: &mut telos_observability::PerfSpanGuard, db: &SemanticDb, analysis: &CallableAnalysis) {
    use crate::canonical_image::{CanonicalQueryPersistence, canonical_query_persistence};
    use crate::declaration_type::DeclaredTypeBasis;
    let key = QueryKey::CallableBody(analysis.callable.clone());
    span.tag("acq_complete", analysis.status.is_complete().to_string());
    span.tag("acq_current", db.is_current(&key).to_string());
    span.tag("acq_retained_source", db.callable_body_source(&key).is_some().to_string());
    span.tag("acq_expression_count", analysis.expressions.len().to_string());
    span.tag("acq_binding_count", analysis.bindings.len().to_string());
    span.tag("acq_diagnostic_count", analysis.diagnostics.len().to_string());
    span.tag("acq_semantic_dependency_count", analysis.semantic_dependencies.len().to_string());
    let mut omitted = BTreeMap::<&str, usize>::new();
    for (name, count) in [
        ("unreachable_statements", analysis.unreachable_statements.len()),
        ("proof_predicates", analysis.proof_predicates.len()),
        ("internal_incidents", analysis.internal_incidents.len()),
    ] {
        if count != 0 {
            omitted.insert(name, count);
        }
    }
    for expression in analysis.expressions.values() {
        for (name, present) in [
            ("interpolation_site", expression.interpolation_site.is_some()),
            ("bottom_intrinsic", expression.bottom_intrinsic.is_some()),
            ("bilateral_dispatch", expression.bilateral_dispatch.is_some()),
            ("alternate_conditional_capability", expression.alternate_conditional_capability.is_some()),
            ("call", expression.call.is_some()),
            ("call_boundary", expression.call_boundary.is_some()),
            ("caller_surface", expression.caller_surface.is_some()),
        ] {
            if present {
                *omitted.entry(name).or_default() += 1;
            }
        }
    }
    span.tag(
        "acq_omitted_fields",
        omitted.iter().map(|(name, count)| format!("{name}:{count}")).collect::<Vec<_>>().join(","),
    );
    let contract = db
        .product(&QueryKey::CallableDeclarationContract(analysis.callable.clone()))
        .and_then(|product| product.as_callable_declaration_contract());
    let explicit_contract = contract.is_some_and(|contract| {
        contract.declared_return.basis == DeclaredTypeBasis::SourceAnnotation
            && contract.declared_return.canonical_type().is_some()
            && contract
                .generics
                .as_ref()
                .is_none_or(|signature| signature.parameters.is_empty() && signature.constraints.is_empty())
            && contract.parameters.is_empty()
            && contract.implementation == telos_common::modifier::ImplementationKind::Telos
            && !contract.is_intrinsic
    });
    span.tag("acq_explicit_contract", explicit_contract.to_string());
    let edges = db.index().dependencies_of(&key).unwrap_or(&[]);
    let mut families = BTreeMap::new();
    let mut nonstructural = 0;
    let mut stale = 0;
    for edge in edges {
        let kind = edge.dependency.kind();
        *families.entry(kind).or_insert(0usize) += 1;
        if canonical_query_persistence(kind) != CanonicalQueryPersistence::EligibleStructural {
            nonstructural += 1;
        }
        if db.dependency_fingerprint(&edge.dependency) != Some(edge.observed_fingerprint) {
            stale += 1;
        }
    }
    if std::env::var_os("TELOS_CHECKED_BODY_ROUNDTRIP").is_some_and(|v| v == "1")
        && analysis.callable.is_module_function()
        && matches!(
            (
                analysis.callable.module().path.to_string().as_str(),
                analysis.callable.selector.encode().as_str()
            ),
            ("manufacturing", "requirements(_,quantity)") | ("query", "sortOrders(_,by)") | ("properties", "reserveThenReleaseRestoresEverySmallStockState()")
        )
    {
        span.tag(
            "acq_exact_native_edges",
            edges
                .iter()
                .map(|edge| {
                    format!(
                        "{:?} | observed={} | current={:?}",
                        edge.dependency,
                        edge.observed_fingerprint.fingerprint(),
                        db.dependency_fingerprint(&edge.dependency).map(|fp| fp.fingerprint())
                    )
                })
                .collect::<Vec<_>>()
                .join("\n"),
        );
        let observations = edges
            .iter()
            .map(|edge| crate::db::dependency::SemanticObservation {
                dependency: edge.dependency.clone(),
                observed_fingerprint: edge.observed_fingerprint,
            })
            .collect::<Vec<_>>();
        let frontier_current = db.validate_observations_for_acquisition(&key, observations.iter().cloned()).is_ok();
        span.tag("acq_frontier_current", frontier_current.to_string());
        if frontier_current && let Ok(mut store) = checked_body_frontier_probe_store().lock() {
            store.insert(analysis.callable.clone(), observations);
        }
        if let Some(source) = db.callable_body_source(&key) {
            span.tag(
                "acq_retained_source_digest",
                telos_compiler_artifact::ArtifactDigest::digest(source.as_bytes()).to_string(),
            );
        }
    }
    span.tag("acq_edge_count", edges.len().to_string());
    span.tag("acq_nonstructural_edges", nonstructural.to_string());
    span.tag("acq_stale_edges", stale.to_string());
    span.tag(
        "acq_edge_families",
        families.iter().map(|(kind, count)| format!("{kind:?}:{count}")).collect::<Vec<_>>().join(","),
    );
    if let Some(QueryState::Ready {
        input_fingerprint,
        product_fingerprint,
        ..
    }) = db.query_state(&key)
    {
        span.tag("acq_input_fingerprint", input_fingerprint.fingerprint().to_string());
        span.tag("acq_product_fingerprint", product_fingerprint.fingerprint().to_string());
    }
}

#[cfg(any(test, feature = "perf-observability"))]
#[derive(Clone)]
struct DetachedDependencyAuthority {
    key: QueryKey,
    input_fingerprint: InputFingerprint,
    product_fingerprint: ProductFingerprint,
    value: crate::db::QueryValue,
    fingerprint_only: bool,
}

#[cfg(any(test, feature = "perf-observability"))]
#[derive(Clone)]
struct DetachedCallableBodyCandidate {
    analysis: Arc<CallableAnalysis>,
    input_fingerprint: InputFingerprint,
    product_fingerprint: ProductFingerprint,
    source: Option<Arc<str>>,
    observations: Arc<[crate::db::dependency::SemanticObservation]>,
    dependency_authority: Arc<[DetachedDependencyAuthority]>,
}

#[cfg(any(test, feature = "perf-observability"))]
fn detached_callable_body_candidate_store() -> &'static std::sync::Mutex<BTreeMap<CallableId, DetachedCallableBodyCandidate>> {
    static STORE: std::sync::OnceLock<std::sync::Mutex<BTreeMap<CallableId, DetachedCallableBodyCandidate>>> = std::sync::OnceLock::new();
    STORE.get_or_init(|| std::sync::Mutex::new(BTreeMap::new()))
}

#[cfg(feature = "perf-observability")]
fn checked_body_acquisition_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("TELOS_CHECKED_BODY_ACQUISITION").is_some_and(|value| value == "1"))
}

#[cfg(any(test, feature = "perf-observability"))]
fn detached_callable_body_candidate(callable: &CallableId) -> Option<DetachedCallableBodyCandidate> {
    #[cfg(all(not(test), feature = "perf-observability"))]
    if !checked_body_acquisition_enabled() {
        return None;
    }
    detached_callable_body_candidate_store().lock().ok()?.get(callable).cloned()
}

#[cfg(any(test, feature = "perf-observability"))]
fn capture_ready_callable_body_candidate(db: &SemanticDb, callable: &CallableId) -> Option<DetachedCallableBodyCandidate> {
    let key = QueryKey::CallableBody(callable.clone());
    let (input_fingerprint, product_fingerprint) = match db.query_state(&key)? {
        QueryState::Ready {
            input_fingerprint,
            product_fingerprint,
            ..
        } => (*input_fingerprint, *product_fingerprint),
        _ => return None,
    };
    let analysis = db.product(&key)?.as_callable_body()?.clone();
    if analysis.callable != *callable || analysis.dependency_fingerprint != product_fingerprint || !analysis.status.is_complete() {
        return None;
    }
    let observations = db
        .index()
        .dependencies_of(&key)
        .unwrap_or_default()
        .iter()
        .map(|edge| crate::db::dependency::SemanticObservation {
            dependency: edge.dependency.clone(),
            observed_fingerprint: edge.observed_fingerprint,
        })
        .collect::<Vec<_>>();
    let dependency_authority = observations
        .iter()
        .filter_map(|observation| {
            if db.dependency_fingerprint(&observation.dependency) != Some(observation.observed_fingerprint) {
                return None;
            }
            match db.query_state(&observation.dependency) {
                Some(QueryState::Ready {
                    input_fingerprint,
                    product_fingerprint,
                    value,
                    ..
                }) if *product_fingerprint == observation.observed_fingerprint => Some(DetachedDependencyAuthority {
                    key: observation.dependency.clone(),
                    input_fingerprint: *input_fingerprint,
                    product_fingerprint: *product_fingerprint,
                    value: value.clone(),
                    fingerprint_only: false,
                }),
                // Canonical artifact authority can be current without a local
                // QueryState. The shadow receiver only needs its authenticated
                // current fingerprint to validate the detached body's original
                // observation; the empty value is an explicit diagnostic
                // placeholder and is never exposed as a typed product.
                None => Some(DetachedDependencyAuthority {
                    key: observation.dependency.clone(),
                    input_fingerprint: InputFingerprint::ZERO,
                    product_fingerprint: observation.observed_fingerprint,
                    value: crate::db::QueryValue::from_bytes([]),
                    fingerprint_only: true,
                }),
                _ => None,
            }
        })
        .collect::<Vec<_>>();
    Some(DetachedCallableBodyCandidate {
        analysis,
        input_fingerprint,
        product_fingerprint,
        source: db.callable_body_source(&key).map(Arc::from),
        observations: Arc::from(observations.into_boxed_slice()),
        dependency_authority: Arc::from(dependency_authority.into_boxed_slice()),
    })
}

#[cfg(any(test, feature = "perf-observability"))]
fn remember_ready_callable_body_candidate(db: &SemanticDb, callable: &CallableId) -> bool {
    let Some(candidate) = capture_ready_callable_body_candidate(db, callable) else {
        return false;
    };
    detached_callable_body_candidate_store()
        .lock()
        .map(|mut store| {
            store.insert(callable.clone(), candidate);
            true
        })
        .unwrap_or(false)
}

#[cfg(test)]
fn register_ready_callable_body_candidate_for_acquisition(db: &SemanticDb, callable: &CallableId) -> bool {
    remember_ready_callable_body_candidate(db, callable)
}

#[cfg(test)]
fn clear_detached_callable_body_candidates_for_test() {
    if let Ok(mut store) = detached_callable_body_candidate_store().lock() {
        store.clear();
    }
}

#[cfg(feature = "perf-observability")]
fn selected_checked_body_acquisition_target(callable: &CallableId) -> bool {
    if !callable.is_module_function() {
        return false;
    }
    matches!(
        (callable.module().path.to_string().as_str(), callable.selector.encode().as_str(),),
        ("manufacturing", "requirements(_,quantity)") | ("query", "sortOrders(_,by)") | ("properties", "reserveThenReleaseRestoresEverySmallStockState()")
    )
}

/// Diagnostic ACQ-038 qualification: clone the producer's exact Ready query
/// authority into a fresh receiving database, then install the detached body
/// through the same pre-provider acquisition validator/publication path.
///
/// Dependency roots are trusted Ready-state clones here, not independently
/// recomputed receiving-generation products. This isolates body-value
/// installation and frontier replay from cross-generation dependency
/// reconstruction.
#[cfg(any(test, feature = "perf-observability"))]
fn qualify_callable_body_candidate_in_shadow_receiver(
    callable: &CallableId,
    candidate: &DetachedCallableBodyCandidate,
    store: &TypeStore,
) -> Result<(usize, usize), String> {
    if candidate.dependency_authority.len() != candidate.observations.len() {
        return Err(format!(
            "ready dependency authority incomplete: {}/{}",
            candidate.dependency_authority.len(),
            candidate.observations.len(),
        ));
    }

    let mut receiving = SemanticDb::new();
    receiving.begin_revision();
    for authority in candidate.dependency_authority.iter() {
        receiving
            .publish_ready(
                authority.key.clone(),
                receiving.revision(),
                authority.input_fingerprint,
                authority.product_fingerprint,
                authority.value.clone(),
                std::iter::empty(),
            )
            .map_err(|error| format!("failed to seed shadow dependency {:?}: {error:?}", authority.key))?;
    }

    let key = QueryKey::CallableBody(callable.clone());
    let acquired = try_acquire_callable_body_candidate(
        &mut receiving,
        &key,
        callable,
        candidate.input_fingerprint,
        candidate.source.as_deref(),
        candidate.analysis.body_range,
        store,
        candidate,
    )
    .ok_or_else(|| "detached candidate failed shadow receiving installation".to_string())?;
    if acquired.dependency_fingerprint != candidate.product_fingerprint {
        return Err("shadow receiving product fingerprint mismatch".to_string());
    }
    let published = receiving
        .index()
        .dependencies_of(&key)
        .ok_or_else(|| "shadow receiving dependency frontier missing".to_string())?;
    if published.len() != candidate.observations.len() {
        return Err(format!(
            "shadow receiving dependency frontier length mismatch: {}/{}",
            published.len(),
            candidate.observations.len(),
        ));
    }
    Ok((
        published.len(),
        candidate.dependency_authority.iter().filter(|authority| authority.fingerprint_only).count(),
    ))
}

#[cfg(feature = "perf-observability")]
pub(crate) fn qualify_detached_callable_body_in_shadow_receiver(callable: &CallableId, store: &TypeStore) -> Result<(usize, usize), String> {
    let candidate = detached_callable_body_candidate(callable).ok_or_else(|| "detached candidate was not captured".to_string())?;
    qualify_callable_body_candidate_in_shadow_receiver(callable, &candidate, store)
}

#[cfg(any(test, feature = "perf-observability"))]
pub(crate) fn qualify_reconstructed_callable_body_in_shadow_receiver(
    callable: &CallableId,
    reconstructed: Arc<CallableAnalysis>,
    store: &TypeStore,
) -> Result<(usize, usize), String> {
    let mut candidate = detached_callable_body_candidate(callable).ok_or_else(|| "detached candidate was not captured".to_string())?;
    if reconstructed.callable != *callable {
        return Err("reconstructed checked body callable identity mismatch".to_string());
    }
    if reconstructed.body_range != candidate.analysis.body_range {
        return Err(format!(
            "reconstructed checked body range mismatch: {:?} != {:?}",
            reconstructed.body_range, candidate.analysis.body_range,
        ));
    }
    if !reconstructed.status.is_complete() {
        return Err("reconstructed checked body is incomplete".to_string());
    }
    if reconstructed.dependency_fingerprint != candidate.product_fingerprint {
        return Err(format!(
            "reconstructed stored dependency fingerprint mismatch: {} != {}",
            reconstructed.dependency_fingerprint.fingerprint(),
            candidate.product_fingerprint.fingerprint(),
        ));
    }
    let reconstructed_product = crate::db::fingerprint::callable_body_product_fingerprint(reconstructed.as_ref(), store);
    if reconstructed_product != candidate.product_fingerprint {
        return Err(format!(
            "reconstructed receiving-store product fingerprint mismatch: {} != {}",
            reconstructed_product.fingerprint(),
            candidate.product_fingerprint.fingerprint(),
        ));
    }
    candidate.analysis = reconstructed;
    qualify_callable_body_candidate_in_shadow_receiver(callable, &candidate, store)
}

#[cfg(any(test, feature = "perf-observability"))]
fn try_acquire_callable_body_candidate(
    db: &mut SemanticDb,
    key: &QueryKey,
    callable: &CallableId,
    input_fingerprint: InputFingerprint,
    current_source: Option<&str>,
    body_range: SourceRange,
    store: &TypeStore,
    candidate: &DetachedCallableBodyCandidate,
) -> Option<Arc<CallableAnalysis>> {
    if candidate.input_fingerprint != input_fingerprint
        || candidate.analysis.callable != *callable
        || candidate.analysis.body_range != body_range
        || candidate.source.as_deref() != current_source
        || !candidate.analysis.status.is_complete()
        || candidate.analysis.dependency_fingerprint != candidate.product_fingerprint
        || crate::db::fingerprint::callable_body_product_fingerprint(candidate.analysis.as_ref(), store) != candidate.product_fingerprint
        || db.validate_observations_for_acquisition(key, candidate.observations.iter().cloned()).is_err()
    {
        return None;
    }

    if db
        .publish_observed_product_ready(
            key.clone(),
            db.revision(),
            input_fingerprint,
            candidate.product_fingerprint,
            SemanticProduct::CallableBody(candidate.analysis.clone()),
            candidate.observations.iter().cloned(),
        )
        .is_err()
    {
        return None;
    }
    if let Some(source) = current_source {
        db.remember_published_callable_body_source(key, source);
    }
    Some(candidate.analysis.clone())
}

#[cfg(any(test, feature = "perf-observability"))]
fn try_acquire_detached_callable_body(
    db: &mut SemanticDb,
    key: &QueryKey,
    callable: &CallableId,
    input_fingerprint: InputFingerprint,
    current_source: Option<&str>,
    body_range: SourceRange,
    store: &TypeStore,
) -> Option<Arc<CallableAnalysis>> {
    let candidate = detached_callable_body_candidate(callable)?;
    try_acquire_callable_body_candidate(db, key, callable, input_fingerprint, current_source, body_range, store, &candidate)
}

#[cfg(feature = "perf-observability")]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CallableBodyLifecycleKind {
    DirectReuse,
    RevalidatedReuse,
    RelocatedReuse,
    AcquiredPriorValue,
    Recomputed,
    Other,
}

// Install measured scopes so nested work has the correct exclusive owner.
#[cfg(feature = "perf-observability")]
struct CallableBodyPerfScope {
    installed: telos_observability::PerfContextInstallGuard,
    span: telos_observability::PerfSpanGuard,
}

#[cfg(feature = "perf-observability")]
impl CallableBodyPerfScope {
    fn new(phase: telos_observability::PerfPhase) -> Option<Self> {
        let perf = telos_observability::PerfContext::current_thread();
        if !perf.collects_details() {
            return None;
        }
        let span = perf.span(phase);
        let installed = span.child_context().install_current_thread();
        Some(Self { installed, span })
    }

    fn finish(self, outcome: telos_observability::PerfOutcome) {
        drop(self.installed);
        self.span.finish(outcome);
    }
}

#[cfg(feature = "perf-observability")]
fn callable_body_perf_outcome<T>(outcome: &QueryOutcome<T>) -> telos_observability::PerfOutcome {
    use telos_observability::PerfOutcome;
    match outcome {
        QueryOutcome::Ready(_) => PerfOutcome::Success,
        QueryOutcome::Cancelled => PerfOutcome::Cancelled,
        QueryOutcome::BudgetExceeded(_) => PerfOutcome::BudgetExceeded,
        QueryOutcome::Blocked(_) => PerfOutcome::Blocked,
        QueryOutcome::Failed(_) => PerfOutcome::OtherFailure,
    }
}

fn query_callable_body_with_requirement_inner(
    db: &mut SemanticDb,
    query: CallableBodyQuery<'_>,
    signature_requirement: CallableBodyDeclarationRequirement,
    expression_body: Option<&telos_ast::ast::Expr>,
    tentative: Option<&mut Option<TentativeBodyReads>>,
    #[cfg(feature = "perf-observability")] prep_span: &mut Option<CallableBodyPerfScope>,
    #[cfg(feature = "perf-observability")] post_span: &mut Option<CallableBodyPerfScope>,
    #[cfg(feature = "perf-observability")] lifecycle_kind: &mut CallableBodyLifecycleKind,
) -> QueryOutcome<Arc<CallableAnalysis>> {
    let query_start = Instant::now();
    let CallableBodyQuery {
        callable,
        body,
        body_range,
        declared_contract: explicit_declared_contract,
        owner_generic_signature,
        receiver_value_override,
        instance_self_override,
        trait_surface,
        store,
        hierarchy,
        resolver,
        declarations,
        dispatch,
        module,
        mut budget,
        cancel,
        formal_inputs,
    } = query;
    let key = QueryKey::CallableBody(callable.clone());
    let definition_key = QueryKey::CallableDefinition(callable.clone());
    if db.product(&definition_key).is_some() && !db.is_dependency_current(&definition_key) {
        // Do not turn an unavailable admitted definition into a missing
        // declaration identity or silently check an obsolete body.
        return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
    }

    if let Some(inputs) = formal_inputs {
        #[cfg(feature = "perf-observability")]
        let replay_span = CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyQueryDependencyReplay);
        #[cfg(feature = "perf-observability")]
        if replay_span.is_some() {
            telos_observability::PerfContext::current_thread().record_counter(
                telos_observability::PerfCounter::CallableBodyQueryDependencyReplayEdges,
                db.index().dependencies_of(&key).map_or(0, |edges| edges.len()) as u64,
            );
        }
        let replay = ensure_cached_formal_semantic_dependencies_current(db, &key, inputs, store, Some(&mut budget), Some(cancel));
        #[cfg(feature = "perf-observability")]
        if let Some(span) = replay_span {
            span.finish(callable_body_perf_outcome(&replay));
        }
        match replay {
            QueryOutcome::Ready(()) => {}
            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
        }
    }

    // Every source callable declaration has a canonical declaration-contract
    // product, including partially-known declarations. Constructor body
    // identities remain instance-side while consuming the class-side factory
    // contract selected exclusively by ConstructorInitializationTable.
    let declared_contract = match explicit_declared_contract {
        Some((contract_id, contract)) => Some((contract_id.clone(), Arc::new(contract.clone()))),
        None => match formal_inputs {
            Some(inputs) => {
                let Some(unit) = inputs.sources.get(callable.module()).cloned() else {
                    return QueryOutcome::Blocked(BlockReason::SuppressedDependency);
                };
                let Some(contract_id) = declaration_signature_id_for_body(db, &callable, &unit, inputs.constructor_initializations) else {
                    return query_failure(db, key.clone(), format!("missing declaration contract identity for body {callable:?}"));
                };
                #[cfg(feature = "perf-observability")]
                let contract_span = {
                    let perf = telos_observability::PerfContext::current_thread();
                    if perf.collects_details() {
                        perf.record_counter(telos_observability::PerfCounter::CallableBodyDeclarationContractAcquisitions, 1);
                        CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyDeclarationContract)
                    } else {
                        None
                    }
                };
                let contract_outcome = ensure_callable_declaration_contract_with_inputs(db, &contract_id, inputs, store);
                #[cfg(feature = "perf-observability")]
                if let Some(span) = contract_span {
                    span.finish(callable_body_perf_outcome(&contract_outcome));
                }
                match contract_outcome {
                    QueryOutcome::Ready(contract) => Some((contract_id, contract)),
                    QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                    QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report.clone()),
                    QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                    QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
                }
            }
            None => {
                let current_contract = |db: &SemanticDb, contract_id: &CallableId| {
                    let contract_key = QueryKey::CallableDeclarationContract(contract_id.clone());
                    (db.is_dependency_current(&contract_key))
                        .then(|| {
                            db.product(&contract_key)
                                .and_then(|product| product.as_callable_declaration_contract())
                                .cloned()
                        })
                        .flatten()
                };
                match (current_contract(db, &callable), signature_requirement) {
                    (Some(contract), _) => Some((callable.clone(), contract)),
                    (None, CallableBodyDeclarationRequirement::SignaturelessSynthetic) => None,
                    (None, CallableBodyDeclarationRequirement::Required) => {
                        return query_failure(
                            db,
                            key.clone(),
                            format!("missing current canonical CallableDeclarationContract prerequisite for body {callable:?}"),
                        );
                    }
                }
            }
        },
    };

    let declared_contract_observation = if trait_surface.is_none() {
        match declared_contract.as_ref() {
            Some((contract_id, _)) => {
                let semantic_dependency = crate::checker::analysis::SemanticDependency::CallableDeclarationContract(contract_id.clone());
                #[cfg(feature = "perf-observability")]
                let contract_curr_span = {
                    let perf = telos_observability::PerfContext::current_thread();
                    if perf.collects_details() {
                        perf.record_counter(telos_observability::PerfCounter::CallableBodyDeclarationContractCurrentnessChecks, 1);
                        CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyContractCurrentness)
                    } else {
                        None
                    }
                };
                let outcome = if let Some(inputs) = formal_inputs {
                    ensure_formal_semantic_dependency_current(db, &semantic_dependency, inputs, store, Some(&mut budget), Some(cancel))
                } else {
                    ensure_semantic_dependency_current(db, &semantic_dependency, None, declarations, None, None, Some(store), resolver)
                };
                #[cfg(feature = "perf-observability")]
                if let Some(span) = contract_curr_span {
                    span.finish(callable_body_perf_outcome(&outcome));
                }
                match outcome {
                    QueryOutcome::Ready(()) => {}
                    QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                    QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report.clone()),
                    QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                    QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
                }
                let dependency = semantic_dependency_query_key(&semantic_dependency);
                #[cfg(feature = "perf-observability")]
                {
                    let perf = telos_observability::PerfContext::current_thread();
                    if perf.collects_details() {
                        perf.record_counter(telos_observability::PerfCounter::CallableBodyDeclarationContractObservations, 1);
                    }
                }
                match db.observe_dependency(&dependency) {
                    Ok(observation) => Some(observation),
                    Err(_) => return QueryOutcome::Blocked(BlockReason::SuppressedDependency),
                }
            }
            None => None,
        }
    } else {
        None
    };
    let callable_definition_observation = if db.product(&definition_key).is_some() {
        match db.observe_dependency(&definition_key) {
            Ok(observation) => Some(observation),
            Err(_) => return QueryOutcome::Blocked(BlockReason::SuppressedDependency),
        }
    } else {
        None
    };

    let declared_contract_for_fingerprint = declared_contract.as_ref().map(|(_, contract)| contract.as_ref());
    let formal_input_at = |inputs: &FormalQueryInputs<'_>, anchor: SourceRange, retained_source: Option<&str>| {
        #[cfg(feature = "perf-observability")]
        let fp_span = CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyFingerprint);
        #[cfg(feature = "perf-observability")]
        if fp_span.is_some() {
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::CallableBodyFingerprintCalls, 1);
        }
        let result = crate::db::fingerprint::callable_body_input_fingerprint_with_source(
            &callable,
            body,
            body_range,
            anchor,
            store,
            crate::db::fingerprint::CallableBodyFormalInputFingerprint {
                sources: inputs.sources,
                source_resolution_input: inputs.source_resolution_input,
                linked_component_product: inputs.linked_component_product,
                lifecycle: inputs.field_lifecycle,
                owner_generic_signature,
                declared_contract: declared_contract_for_fingerprint,
                instance_self_override,
                trait_surface,
                conformance_semantics: inputs.conformance_semantics,
            },
            retained_source,
        );
        #[cfg(feature = "perf-observability")]
        if let Some(span) = fp_span {
            span.finish(telos_observability::PerfOutcome::Success);
        }
        result
    };
    let input_fingerprint = match formal_inputs {
        Some(inputs) => {
            #[cfg(feature = "perf-observability")]
            if telos_observability::PerfContext::current_thread().collects_details() {
                telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::CallableBodyFingerprintInitialCalls, 1);
            }
            formal_input_at(inputs, body_range, None)
        }
        None => {
            let base = crate::db::fingerprint::callable_body_input_fingerprint_with_owner_generics(&callable, body, body_range, store, owner_generic_signature);
            if let Some(contract) = declared_contract_for_fingerprint {
                let mut hasher = StableHasher::new();
                base.hash(&mut hasher);
                crate::db::fingerprint::callable_declaration_contract_product_fingerprint(contract, store).hash(&mut hasher);
                InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
            } else {
                base
            }
        }
    };

    // Provisional requests may reuse the final module-environment product.
    // Relocation must test the same context modes at the retained anchor.
    let refined_input_fingerprint = formal_inputs.filter(|inputs| inputs.module_values.is_none()).map(|inputs| {
        #[cfg(feature = "perf-observability")]
        if telos_observability::PerfContext::current_thread().collects_details() {
            telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::CallableBodyFingerprintRefinedCalls, 1);
        }
        formal_input_at(inputs, body_range, None)
    });
    let current_source = formal_inputs
        .and_then(|inputs| inputs.sources.get(callable.module()))
        .and_then(|unit| unit.text.get(body_range.start..body_range.end));
    let complete_input = |base: InputFingerprint| {
        if let Some(expression) = expression_body {
            let mut hasher = StableHasher::new();
            base.hash(&mut hasher);
            telos_ast::StructuralHash::hash_structure(expression, &mut hasher);
            InputFingerprint::from_fingerprint(crate::db::QueryFingerprint::new(hasher.finish128()))
        } else {
            base
        }
    };
    let input_fingerprint = match refined_input_fingerprint.map(complete_input) {
        Some(refined) if db.is_reusable(&key, refined) => refined,
        _ => complete_input(input_fingerprint),
    };

    // Reuse also requires the same admission dependency frontier. A body
    // formerly owned by a primary declaration has no definition edge; it
    // cannot validate an inherent implementation just because its other
    // input fingerprints happen to match.
    let retained_definition_observation = db
        .index()
        .dependencies_of(&key)
        .and_then(|edges| edges.iter().find(|edge| edge.dependency == definition_key))
        .map(|edge| edge.observed_fingerprint);
    let current_definition_observation = callable_definition_observation.as_ref().map(|observation| observation.observed_fingerprint);
    // A relocated source product retains the original semantic computation,
    // but must publish its current absolute ranges. Reconstruct the previous
    // input from the retained bytes and current structural syntax/context.
    // The relocation visitor independently authenticates token correspondence
    // and refuses any ambiguous retained coordinate.
    // Do this before recording an ordinary reuse failure/recompute start.
    if retained_definition_observation == current_definition_observation
        && !cancel.is_cancelled()
        && !db.is_reusable(&key, input_fingerprint)
        && let Some(inputs) = formal_inputs
        && let Some(source) = current_source
        && let Some(previous_source) = db.callable_body_source(&key)
        && let Some(cached) = db.product(&key).and_then(|product| product.as_callable_body()).cloned()
        && (cached.body_range != body_range || previous_source != source)
    {
        #[cfg(feature = "perf-observability")]
        let reloc_span = CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyRelocation);
        #[cfg(feature = "perf-observability")]
        if reloc_span.is_some() {
            telos_observability::PerfContext::current_thread().record_counter(
                telos_observability::PerfCounter::CallableBodyFingerprintRelocationCalls,
                if inputs.module_values.is_none() { 4 } else { 2 },
            );
        }
        let retained_anchor = cached.body_range;
        let refined = inputs.module_values.is_none().then(|| {
            (
                complete_input(formal_input_at(inputs, retained_anchor, Some(previous_source))),
                complete_input(formal_input_at(inputs, body_range, None)),
            )
        });
        let ordinary = (
            complete_input(formal_input_at(inputs, retained_anchor, Some(previous_source))),
            complete_input(formal_input_at(inputs, body_range, None)),
        );
        let (previous_input, current_input) = refined.filter(|(previous, _)| db.is_reusable(&key, *previous)).unwrap_or(ordinary);
        if db.is_reusable(&key, previous_input)
            && let Some(refreshed) = crate::checker::provenance::relocate_callable_analysis_with_source(&cached, body_range, previous_source, source)
            && crate::db::fingerprint::callable_body_product_fingerprint(&refreshed, store) == cached.dependency_fingerprint
            && !cancel.is_cancelled()
        {
            let refreshed = Arc::new(refreshed);
            // Preserve the allocation-free retained-source comparison for
            // the common uniform relocation case. Nonuniform relocation
            // needs an owned prior slice across the mutable DB publication.
            let published = if previous_source == source {
                db.refresh_callable_body_provenance(&key, previous_input, current_input, refreshed.clone(), source)
            } else {
                let previous_source = previous_source.to_owned();
                db.refresh_callable_body_provenance_from_source(&key, previous_input, current_input, refreshed.clone(), &previous_source, source)
            };
            if published {
                db.record_time_before_reuse(key.kind(), query_start.elapsed().as_nanos() as u64);
                db.metrics().record_hit();
                #[cfg(feature = "perf-observability")]
                {
                    if let Some(span) = reloc_span {
                        span.finish(telos_observability::PerfOutcome::Success);
                    }
                    if let Some(span) = prep_span.take() {
                        span.finish(telos_observability::PerfOutcome::Success);
                    }
                    *lifecycle_kind = CallableBodyLifecycleKind::RelocatedReuse;
                }
                return QueryOutcome::Ready(refreshed);
            }
        }
        #[cfg(feature = "perf-observability")]
        if let Some(span) = reloc_span {
            span.finish(telos_observability::PerfOutcome::Success);
        }
    }

    // 1. Check if already computed and ready for the same callable input and dependency products.
    #[cfg(feature = "perf-observability")]
    if let Some(span) = prep_span.take() {
        span.finish(telos_observability::PerfOutcome::Success);
    }
    #[cfg(feature = "perf-observability")]
    let was_current_before_reuse = telos_observability::PerfContext::current_thread().collects_details() && db.is_current(&key);
    if retained_definition_observation == current_definition_observation && validate_reuse_timed(db, &key, input_fingerprint, query_start) {
        if let Some(product) = db.product(&key).and_then(|product| product.as_callable_body()) {
            db.metrics().record_hit();
            #[cfg(feature = "perf-observability")]
            {
                *lifecycle_kind = if was_current_before_reuse {
                    CallableBodyLifecycleKind::DirectReuse
                } else {
                    CallableBodyLifecycleKind::RevalidatedReuse
                };
            }
            return QueryOutcome::Ready(product.clone());
        }
    }
    #[cfg(any(test, feature = "perf-observability"))]
    if retained_definition_observation == current_definition_observation
        && let Some(acquired) = try_acquire_detached_callable_body(db, &key, &callable, input_fingerprint, current_source, body_range, store)
    {
        db.record_time_before_reuse(key.kind(), query_start.elapsed().as_nanos() as u64);
        db.metrics().record_hit();
        #[cfg(feature = "perf-observability")]
        {
            *lifecycle_kind = CallableBodyLifecycleKind::AcquiredPriorValue;
        }
        return QueryOutcome::Ready(acquired);
    }

    #[cfg(feature = "perf-observability")]
    {
        *lifecycle_kind = CallableBodyLifecycleKind::Recomputed;
        *prep_span = CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyRecomputeLifecycle);
        // Observe the old edge set before discard. These tags never feed
        // readiness, dependency ordering or publication.
        if let Some(scope) = prep_span.as_mut() {
            let reason = if retained_definition_observation != current_definition_observation {
                "DefinitionChanged".to_string()
            } else {
                db.reuse_failure_reason(&key, input_fingerprint)
                    .map_or_else(|| "Unexplained".to_string(), |reason| format!("{reason:?}"))
            };
            scope.span.tag("reason", reason);
            scope.span.tag("body_input", input_fingerprint.0.to_string());
            scope.span.tag("revision", format!("{:?}", db.revision()));
            let stale = db
                .index()
                .dependencies_of(&key)
                .into_iter()
                .flatten()
                .filter(|edge| !db.dependency_matches(edge));
            let mut count = 0;
            for edge in stale {
                if count < 8 {
                    let current = db.dependency_fingerprint(&edge.dependency);
                    scope.span.tag(
                        format!("stale_{count}"),
                        format!("{:?} {:?} -> {:?}", edge.dependency, edge.observed_fingerprint, current),
                    );
                }
                count += 1;
            }
            scope.span.tag("stale_count", count.to_string());
        }
    }

    // A ready product with a different input, or a non-ready state from an
    // earlier attempt, cannot remain current while this generation recomputes
    // it. Preserve incoming dependents: their observed product fingerprints
    // decide lazily whether they can revalidate after this body republishes.
    if db.query_state(&key).is_some() {
        db.discard_for_recompute(&key);
    }
    db.metrics().record_miss();

    // 2. Perform analysis
    let caller_package = formal_inputs.map(|inputs| inputs.topology.owning_package(&module));
    let body_context = crate::checker::body::BodyAnalysisContext {
        store,
        hierarchy,
        resolver,
        declarations,
        dispatch,
        trait_surface,
        conformance_semantics: formal_inputs.and_then(|inputs| inputs.conformance_semantics),
        observation_db: Some(&*db),
        module_values: formal_inputs.and_then(|inputs| inputs.module_values),
        linked_module: formal_inputs.and_then(|inputs| inputs.linked.modules.get(&module)),
        semantic_linked_module: formal_inputs.and_then(|inputs| inputs.semantic_linked.and_then(|sl| sl.modules.get(&module))),
        module,
        caller_package,
        access_topology: formal_inputs.map(|inputs| inputs.topology),
    };
    let body_request = crate::checker::body::CallableBodyRequest {
        callable: callable.clone(),
        body,
        body_range,
        owner_generic_signature,
        receiver_value_override,
        instance_self_override,
        declared_contract: declared_contract.as_ref().map(|(contract_id, contract)| (contract_id, contract.as_ref())),
        budget,
        cancel,
        field_signatures: formal_inputs.and_then(|inputs| inputs.field_signatures),
        field_lifecycle: formal_inputs.and_then(|inputs| inputs.field_lifecycle),
        constructor_initializations: formal_inputs.and_then(|inputs| inputs.constructor_initializations),
        callable_signatures: formal_inputs.and_then(|inputs| inputs.callable_signatures),
        enum_semantics: formal_inputs.and_then(|inputs| inputs.enum_semantics),
        data_semantics: formal_inputs.and_then(|inputs| inputs.data_semantics),
        associated_families: formal_inputs.and_then(|inputs| inputs.associated_families),
        conformance_semantics: formal_inputs.and_then(|inputs| inputs.conformance_semantics),
    };
    #[cfg(feature = "perf-observability")]
    let checker_span = CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyChecker);
    // Count actual checker entries per receiver even when performance tracing is off.
    #[cfg(test)]
    db.metrics().record_provider_execution(crate::db::QueryKind::CallableBody);
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::CallableBodyProviderInvocations, 1);
    let crate::checker::body::ObservedCallableAnalysis {
        mut analysis,
        mut observations,
        pending_query_demands,
        control,
        remaining_budget,
    } = if let Some(expression) = expression_body {
        crate::checker::body::analyze_callable_expression_body_with_observations(body_context, body_request, expression)
    } else {
        crate::checker::body::analyze_callable_body_with_observations(body_context, body_request)
    };
    #[cfg(feature = "perf-observability")]
    if let Some(mut span) = checker_span {
        if let Some(owner) = pending_query_demands.iter().find(|owner| matches!(owner, QueryKey::StaticConstant(_))) {
            span.span.tag("pending_owner", format!("{owner:?}"));
        }
        span.span.tag("observations", observations.len().to_string());
        use telos_observability::PerfOutcome;
        let outcome = match analysis.status {
            CallableAnalysisStatus::Cancelled => PerfOutcome::Cancelled,
            CallableAnalysisStatus::BudgetExceeded => PerfOutcome::BudgetExceeded,
            CallableAnalysisStatus::Blocked => PerfOutcome::Blocked,
            CallableAnalysisStatus::InternalFailure(_) => PerfOutcome::OtherFailure,
            _ => PerfOutcome::Success,
        };
        span.finish(outcome);
    }
    #[cfg(feature = "perf-observability")]
    {
        *post_span = CallableBodyPerfScope::new(telos_observability::PerfPhase::CallableBodyPostChecker);
    }
    budget = remaining_budget;

    // The checker can select an exact static-constant owner before that
    // product is available in its resolver view. Discard this attempt and let
    // the query driver service one deterministic owner before retrying; these
    // demands are not dependency observations and must not reach publication.
    if matches!(
        analysis.status,
        CallableAnalysisStatus::Complete | CallableAnalysisStatus::Partial | CallableAnalysisStatus::InternalFailure(_)
    ) && let Some(owner) = pending_query_demands.into_iter().find(|owner| matches!(owner, QueryKey::StaticConstant(_)))
    {
        return query_blocked(db, key, BlockReason::UnavailableSemanticOwner(Box::new(owner)));
    }

    if let Some(surface) = trait_surface {
        let dependency = crate::checker::analysis::SemanticDependency::TraitSurface(surface.declaration.clone());
        let trait_key = QueryKey::TraitSurface(surface.declaration.clone());
        if let Some(fp) = db.dependency_fingerprint(&trait_key) {
            observations.entry(trait_key).or_insert(fp);
        }
        if !analysis.semantic_dependencies.iter().any(|existing| existing == &dependency) {
            let mut dependencies = analysis.semantic_dependencies.to_vec();
            dependencies.push(dependency);
            analysis.semantic_dependencies = Arc::from(dependencies.into_boxed_slice());
        }
    }
    if let (crate::identity::CallableOwnerId::Conformance(impl_id), Some(view)) =
        (&callable.owner, formal_inputs.and_then(|inputs| inputs.conformance_semantics))
    {
        let mut dependencies = analysis.semantic_dependencies.to_vec();
        for declaration in view
            .conformance_index
            .iter()
            .filter(|(head_id, _)| &head_id.source_impl == impl_id)
            .map(|(_, contribution)| &contribution.trait_ref.declaration)
            .chain(
                view.derived_conformance_rules
                    .iter()
                    .filter(|rule| &rule.impl_id == impl_id)
                    .map(|rule| &rule.trait_ref.declaration),
            )
        {
            let dependency = crate::checker::analysis::SemanticDependency::TraitSurface(declaration.clone());
            let trait_key = QueryKey::TraitSurface(declaration.clone());
            if let Some(fp) = db.dependency_fingerprint(&trait_key) {
                observations.entry(trait_key).or_insert(fp);
            }
            if !dependencies.contains(&dependency) {
                dependencies.push(dependency);
            }
        }
        analysis.semantic_dependencies = Arc::from(dependencies.into_boxed_slice());
    }
    let product_fingerprint = crate::db::fingerprint::callable_body_product_fingerprint(&analysis, store);
    analysis.dependency_fingerprint = product_fingerprint;
    let arc_analysis = Arc::new(analysis);

    // Capture before lazy dependency publication can change the authority
    // that the analysis actually read. The session will compare this with
    // the final round state before deciding whether it can park the body.
    if let (Some(tentative), Some(view)) = (tentative, formal_inputs.and_then(|inputs| inputs.conformance_semantics)) {
        *tentative = TentativeBodyReads::capture(
            db,
            &arc_analysis.callable,
            arc_analysis.status,
            &arc_analysis.semantic_dependencies,
            &observations,
            view,
            declared_contract_observation.as_ref(),
            callable_definition_observation.as_ref(),
        );
    }

    match arc_analysis.status {
        CallableAnalysisStatus::Cancelled => {
            db.metrics().record_cancellation();
            query_cancelled(db, key)
        }
        CallableAnalysisStatus::BudgetExceeded => {
            let report = match control {
                crate::checker::analysis::AnalysisControlTerminal::BudgetExceeded(report) => report,
                _ => crate::db::budget::BudgetReport::new(crate::db::budget::BudgetKind::Steps, budget.max_steps, budget.steps_taken),
            };
            db.metrics().record_budget_exhaustion();
            query_budget_exceeded(db, key, report)
        }
        CallableAnalysisStatus::Blocked => query_blocked(db, key, crate::types::outcome::BlockReason::SuppressedDependency),
        // Internal failures are already contained at callable scope. Publish
        // the structured product so release/LSP queries remain operational;
        // test fixtures enforce fail-fast policy by asserting the incident
        // collection is empty. Live Ready is not the completeness or artifact
        // admission predicate.
        CallableAnalysisStatus::Complete | CallableAnalysisStatus::Partial | CallableAnalysisStatus::InternalFailure(_) => {
            let mut recorder = crate::db::DependencyRecorder::new(key.clone());
            if let Some(observation) = callable_definition_observation {
                recorder.record_observation(observation);
            }
            // Publish against exact observations captured at semantic read
            // time. Only genuine unmaterialized lazy roots are materialized
            // here; any query already present in `db` that lacked a current
            // fingerprint at read time blocks so the driver can settle it.
            // The existing-local-state guard below applies specifically to
            // conformance dispatch, trait buckets and generic conformance;
            // other uncaptured subjects use their ensure-current provider path.
            for sem_dep in arc_analysis.semantic_dependencies.iter() {
                let dependency = semantic_dependency_query_key(sem_dep);
                if dependency == key {
                    return query_failure(db, key, "callable body captured a self-dependency");
                }
                if let Some(&observed_fingerprint) = observations.get(&dependency) {
                    // A retired positive head can short-circuit retained replay
                    // before an unchanged empty bucket is revalidated. The
                    // current immutable discovery view owns bucket membership,
                    // so refresh that root even if its old state still exists.
                    // Positive witness roots keep the stricter lazy-only gate.
                    let refresh_bucket = matches!(sem_dep, crate::checker::analysis::SemanticDependency::TraitDispatchBucket(_))
                        && db.dependency_fingerprint(&dependency) != Some(observed_fingerprint);
                    let lazy_dispatch = matches!(sem_dep, crate::checker::analysis::SemanticDependency::ConformanceDispatch(_))
                        && db.local_query_state(&dependency).is_none()
                        && db.dependency_fingerprint(&dependency).is_none();
                    if (refresh_bucket || lazy_dispatch)
                        && let Some(inputs) = formal_inputs
                    {
                        let outcome = ensure_formal_semantic_dependency_current_with_policy(db, sem_dep, inputs, store, Some(&mut budget), Some(cancel), true);
                        match outcome {
                            QueryOutcome::Ready(()) => {}
                            QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                            QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report.clone()),
                            QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(attribute_body_dispatch_block(reason, &dependency)),
                            QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure),
                        }
                    }
                    recorder.record(dependency, observed_fingerprint);
                    continue;
                }
                if matches!(
                    sem_dep,
                    crate::checker::analysis::SemanticDependency::ConformanceDispatch(_)
                        | crate::checker::analysis::SemanticDependency::TraitDispatchBucket(_)
                        | crate::checker::analysis::SemanticDependency::GenericConformance(_)
                ) && db.local_query_state(&dependency).is_some()
                {
                    let reason = if formal_inputs.is_some() {
                        attribute_body_dispatch_block(BlockReason::SuppressedDependency, &dependency)
                    } else {
                        BlockReason::SuppressedDependency
                    };
                    return query_blocked(db, key, reason);
                }
                let outcome = if let Some(inputs) = formal_inputs {
                    ensure_formal_semantic_dependency_current_with_policy(db, sem_dep, inputs, store, Some(&mut budget), Some(cancel), true)
                } else {
                    ensure_semantic_dependency_current(db, sem_dep, None, declarations, None, None, Some(store), resolver)
                };
                match &outcome {
                    QueryOutcome::Ready(()) => {}
                    QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                    QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report.clone()),
                    QueryOutcome::Blocked(reason) => {
                        let reason = if formal_inputs.is_some() {
                            attribute_body_dispatch_block(reason.clone(), &dependency)
                        } else {
                            reason.clone()
                        };
                        return QueryOutcome::Blocked(reason);
                    }
                    QueryOutcome::Failed(failure) => return QueryOutcome::Failed(failure.clone()),
                }
                if let Err(error) = db.record_dependency(&mut recorder, dependency) {
                    return query_failure(db, key, error);
                }
            }
            for (dependency, fingerprint) in &observations {
                if let QueryKey::DerivedDispatchCandidates(selector, side) = dependency {
                    let Some(view) = formal_inputs.and_then(|inputs| inputs.conformance_semantics) else {
                        return query_blocked(db, key, BlockReason::SuppressedDependency);
                    };
                    let current = view.derived_candidate_fingerprint(selector, *side, store);
                    match refresh_derived_dispatch_candidates_root(db, selector, *side, current) {
                        QueryOutcome::Ready(()) => {}
                        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
                        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                        QueryOutcome::Failed(error) => return QueryOutcome::Failed(error),
                    }
                    recorder.record(dependency.clone(), *fingerprint);
                } else if let QueryKey::ConformanceDiscovery(discovery) = dependency {
                    let Some(view) = formal_inputs.and_then(|inputs| inputs.conformance_semantics) else {
                        return query_blocked(db, key, BlockReason::SuppressedDependency);
                    };
                    let current = view.conformance_index.discovery_fingerprint(discovery);
                    match refresh_conformance_discovery_root(db, discovery, current) {
                        QueryOutcome::Ready(()) => {}
                        QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                        QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
                        QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                        QueryOutcome::Failed(error) => return QueryOutcome::Failed(error),
                    }
                    recorder.record(dependency.clone(), *fingerprint);
                } else if matches!(dependency, QueryKey::ConformanceCandidateCatalog(_)) {
                    // The source owner publishes this root before checking.
                    // Preserve the actual observation, never substitute the
                    // current fingerprint or publish a contextual proof.
                    recorder.record(dependency.clone(), *fingerprint);
                }
            }
            if let Some(observation) = declared_contract_observation {
                recorder.record_observation(observation);
            }
            match db.publish_recorded_product_ready(
                db.revision(),
                input_fingerprint,
                product_fingerprint,
                SemanticProduct::CallableBody(arc_analysis.clone()),
                recorder,
            ) {
                Ok(()) => {
                    if let Some(source) = current_source {
                        db.remember_published_callable_body_source(&key, source);
                    }
                    #[cfg(feature = "perf-observability")]
                    if checked_body_acquisition_enabled() && selected_checked_body_acquisition_target(&callable) {
                        let _ = remember_ready_callable_body_candidate(db, &callable);
                    }
                    QueryOutcome::Ready(arc_analysis)
                }
                Err(crate::db::LivePublicationError::StaleObservation { dependency, current: None, .. })
                    if formal_inputs.is_some() && matches!(&dependency, QueryKey::ConformanceDispatch(_)) =>
                {
                    query_blocked(db, key, BlockReason::UnavailableSemanticOwner(Box::new(dependency)))
                }
                Err(error @ (crate::db::LivePublicationError::StaleObservation { .. } | crate::db::LivePublicationError::StaleRevision { .. })) => {
                    if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                        eprintln!("callable publication blocked: {key:?}: {error:?}");
                    }
                    query_blocked(db, key, BlockReason::SuppressedDependency)
                }
                Err(error) => query_failure(db, key, error.to_string()),
            }
        }
    }
}

#[cfg(test)]
mod exact_module_fact_tests {
    use super::*;
    use crate::db::key::QueryKey;
    use crate::db::product::{LinkedNameFact, PublicExportFact};
    use telos_modules::error::ModuleResolutionError;
    use telos_modules::interface::{InterfaceBuilder, LinkedModuleInterface, LinkedModuleRoute, LinkedModuleRouteTarget, UnlinkedModuleRouteTarget};
    use telos_modules::linker::{LinkedModule, LinkedProgram, ModuleBindingLayout, ModuleLinker, SymbolId};
    use telos_modules::metadata::ModuleMetadata;
    use telos_modules::project::ProjectUniverse;
    use telos_modules::resolver::{ImportPathIdentity, ImportResolutionProduct, ResolutionTopologyDependencies};
    use telos_modules::{ModuleComponent, ModuleId, ModuleKind, ModulePath, ResolvedProjectId};

    #[test]
    fn linear_source_lookup_matches_canonical_source_ordinals() {
        let module = ModuleId::universe_root();
        let text = r#"
class Routes {
    visit(_ value: Int) -> Int { value }
    Self.visit(_ value: Int) -> Int { value }
    other() -> Int { 1 }
    visit(_ value: String) -> String { value }
    visit(item value: Int) -> Int { value }
    visit(_ value: Bool) -> Bool { value }
}
fn visit(_ value: Int) -> Int { value }
fn other() -> Int { 1 }
fn visit(_ value: String) -> String { value }
fn visit(item value: Int) -> Int { value }
fn visit(_ value: Bool) -> Bool { value }
"#;
        let parsed = telos_ast::parse(text, 0);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let unit = ParsedModuleUnit::new(module.clone(), ModuleKind::Module, None, Arc::from(text), Arc::new(parsed.program));
        let owner = DeclarationId::new(module.clone(), "Routes".into());
        let class = class_definition_for(&unit, &owner).unwrap();
        let mut checked = 0;
        for member in &class.members {
            if let Some(id) = crate::checker::declaration_signature::callable_id_for_member_in(&owner, &class.members, member) {
                assert!(std::ptr::eq(source_callable_member(class, &id).unwrap(), member), "{id:?}");
                assert!(source_callable_member(class, &id.with_local(crate::identity::CallableLocalId(99))).is_none());
                checked += 1;
            }
        }
        assert_eq!(checked, 6);
        let mut checked = 0;
        for statement in &unit.program.statements {
            if let Statement::Function(function) = statement {
                if let Some(id) = crate::module_functions::callable_id_for_function_in(module.clone(), &unit.program.statements, function) {
                    assert!(std::ptr::eq(source_callable_function(&unit, &id).unwrap(), function), "{id:?}");
                    assert!(source_callable_function(&unit, &id.with_local(crate::identity::CallableLocalId(99))).is_none());
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 5);
    }

    #[test]
    fn module_behavior_route_products_track_present_and_absent_selectors() {
        use crate::db::product::ModuleBehaviorRouteFact;
        let provider = module("provider");
        let surface = |text: &str| {
            let parsed = telos_ast::parse(text, 0);
            assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
            Arc::new(crate::module_functions::ModuleBehaviorSurface::collect(provider.clone(), &parsed.program).table)
        };
        let empty = surface("");
        let foo = telos_common::selector::Selector::method("foo", []).unwrap();
        let bar = telos_common::selector::Selector::method("bar", []).unwrap();
        let mut db = SemanticDb::new();
        let missing = query_module_behavior_route(&mut db, &empty, foo.clone());
        assert!(matches!(missing, QueryOutcome::Ready(product) if matches!(&product.fact, ModuleBehaviorRouteFact::Absent)));
        let key = QueryKey::ModuleBehaviorRoute(provider.clone(), foo.clone());
        let missing_fingerprint = db.ready_product_fingerprint(&key).unwrap();

        db.begin_revision();
        let other_added = surface("fn bar() -> Int { 2 }\n");
        let unchanged = query_module_behavior_route(&mut db, &other_added, foo.clone());
        assert!(matches!(unchanged, QueryOutcome::Ready(product) if matches!(&product.fact, ModuleBehaviorRouteFact::Absent)));
        assert_eq!(db.ready_product_fingerprint(&key), Some(missing_fingerprint));
        assert!(
            matches!(query_module_behavior_route(&mut db, &other_added, bar), QueryOutcome::Ready(product) if matches!(&product.fact, ModuleBehaviorRouteFact::Present(_)))
        );

        db.begin_revision();
        let foo_added = surface("fn foo() -> Int { 1 }\nfn bar() -> Int { 2 }\n");
        let present = query_module_behavior_route(&mut db, &foo_added, foo);
        assert!(matches!(present, QueryOutcome::Ready(product) if matches!(&product.fact, ModuleBehaviorRouteFact::Present(_))));
        assert_ne!(db.ready_product_fingerprint(&key), Some(missing_fingerprint));
    }

    fn module(name: &str) -> ModuleId {
        ModuleId::resolved(
            ResolvedProjectId::from_raw(1),
            ModulePath::from_components(vec![ModuleComponent::from_identifier(name).expect("test module name")]),
        )
    }

    fn linked_program(module_id: ModuleId, routes: impl IntoIterator<Item = LinkedModuleRoute>) -> LinkedProgram {
        let routes = routes.into_iter().map(|route| (route.public_selector.clone(), route)).collect();
        let interface = LinkedModuleInterface {
            module: module_id.clone(),
            kind: ModuleKind::Module,
            routes,
            metadata: ModuleMetadata::default(),
        };
        let linked_module = LinkedModule {
            interface,
            bindings: ModuleBindingLayout::default(),
            linked_reads: Vec::new(),
            runtime_dependencies: Vec::new(),
        };
        LinkedProgram {
            universe: Arc::new(ProjectUniverse::new()),
            modules: telos_modules::authority::ModuleAuthorityMap::from_source(BTreeMap::from([(module_id.clone(), linked_module)])),
            graphs: Default::default(),
            entry: module_id.clone(),
            initialization_order: vec![module_id],
        }
    }

    fn binding_export(public_name: &str, target_module: ModuleId, target_name: &str) -> LinkedModuleRoute {
        let public_selector = telos_common::selector::Selector::getter(public_name).expect("test Getter selector");
        LinkedModuleRoute {
            public_selector,
            target: LinkedModuleRouteTarget::Binding {
                symbol: SymbolId {
                    module: target_module,
                    name: target_name.into(),
                },
                semantics: telos_modules::ModuleBindingSemantics::Runtime { mutable: false },
                access: telos_modules::ModuleBindingAccess::Get,
            },
            range: SourceRange::default(),
        }
    }

    fn function_route(module: &ModuleId, selector: telos_common::selector::Selector) -> LinkedModuleRoute {
        LinkedModuleRoute {
            public_selector: selector.clone(),
            target: LinkedModuleRouteTarget::Function {
                module: module.clone(),
                selector,
            },
            range: SourceRange::default(),
        }
    }

    fn linked_function_program(module: ModuleId, source: &str) -> LinkedProgram {
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
        let interface = InterfaceBuilder::build(module.clone(), ModuleKind::Module, &parsed.program).expect("function interface builds");
        let routes = interface
            .routes
            .iter()
            .map(|(_, route)| {
                let target = match &route.target {
                    UnlinkedModuleRouteTarget::LocalFunction { selector } => LinkedModuleRouteTarget::Function {
                        module: module.clone(),
                        selector: selector.clone(),
                    },
                    target => panic!("expected a local function route, got {target:?}"),
                };
                LinkedModuleRoute {
                    public_selector: route.public_selector.clone(),
                    target,
                    range: route.range,
                }
            })
            .collect::<Vec<_>>();
        linked_program(module, routes)
    }

    /// Wraps a linked test program in the resolver the route queries consume.
    fn route_resolver(linked: &LinkedProgram) -> crate::resolver::LinkedTypeResolver {
        crate::resolver::LinkedTypeResolver::new(Arc::new(linked.clone()), std::collections::HashSet::new(), module("provider"))
    }

    fn resolved_import(site: telos_modules::identity::ImportSiteId, target: ModuleId) -> Arc<telos_modules::resolver::ImportResolutionProduct> {
        Arc::new(ImportResolutionProduct::new(
            site,
            ImportPathIdentity {
                written: "dep".into(),
                is_relative: true,
            },
            Arc::from(Vec::new()),
            Ok(target),
            ResolutionTopologyDependencies::default(),
        ))
    }

    #[test]
    fn public_export_refreshes_when_current_linked_interface_changes() {
        let provider = module("provider");
        let first = linked_program(provider.clone(), [binding_export("Foo", module("a1"), "Foo")]);
        let second = linked_program(provider.clone(), [binding_export("Foo", module("a2"), "Foo")]);
        let mut db = SemanticDb::new();

        let first_product = match query_public_export(&mut db, provider.clone(), "Foo".into(), &route_resolver(&first)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("first export query was not ready: {outcome:?}"),
        };
        let key = QueryKey::PublicExport(provider.clone(), "Foo".into());
        let first_fingerprint = db.ready_product_fingerprint(&key).expect("first fingerprint");
        assert!(matches!(first_product.fact, PublicExportFact::Present(_)));
        assert!(db.index().dependencies_of(&key).is_none_or(|edges| edges.is_empty()));

        db.begin_revision();
        let second_product = match query_public_export(&mut db, provider, "Foo".into(), &route_resolver(&second)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("second export query was not ready: {outcome:?}"),
        };
        let second_fingerprint = db.ready_product_fingerprint(&key).expect("second fingerprint");

        assert_ne!(first_fingerprint, second_fingerprint);
        assert!(matches!(
            second_product.fact,
            PublicExportFact::Present(LinkedModuleRouteTarget::Binding { ref symbol, .. }) if symbol.module == module("a2")
        ));
    }

    #[test]
    fn public_export_product_stays_stable_for_unrelated_export() {
        let provider = module("provider");
        let first = linked_program(provider.clone(), [binding_export("Foo", module("a1"), "Foo")]);
        let second = linked_program(
            provider.clone(),
            [binding_export("Foo", module("a1"), "Foo"), binding_export("Bar", module("a1"), "Bar")],
        );
        let mut db = SemanticDb::new();

        assert!(matches!(
            query_public_export(&mut db, provider.clone(), "Foo".into(), &route_resolver(&first)),
            QueryOutcome::Ready(_)
        ));
        let key = QueryKey::PublicExport(provider.clone(), "Foo".into());
        let first_fingerprint = db.ready_product_fingerprint(&key).expect("first fingerprint");
        db.begin_revision();
        assert!(matches!(
            query_public_export(&mut db, provider, "Foo".into(), &route_resolver(&second)),
            QueryOutcome::Ready(_)
        ));
        let second_fingerprint = db.ready_product_fingerprint(&key).expect("second fingerprint");

        assert_eq!(first_fingerprint, second_fingerprint);
    }

    #[test]
    fn public_route_query_uses_the_exact_selector() {
        let provider = module("provider");
        let method = telos_common::selector::Selector::method("sqrt", [telos_common::selector::SelectorSlot::Positional]).unwrap();
        let linked = linked_program(provider.clone(), [function_route(&provider, method.clone())]);
        let mut db = SemanticDb::new();

        let method_product = match query_public_module_route(&mut db, provider.clone(), method.clone(), &route_resolver(&linked)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("method route query was not ready: {outcome:?}"),
        };
        let getter_product = match query_public_export(&mut db, provider, "sqrt".into(), &route_resolver(&linked)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("getter route query was not ready: {outcome:?}"),
        };

        assert!(matches!(method_product.fact, PublicExportFact::Present(_)));
        assert_eq!(method_product.selector, method);
        assert!(matches!(getter_product.fact, PublicExportFact::Absent));
    }

    #[test]
    fn public_route_query_blocks_when_interface_authority_is_unavailable() {
        let local = module("local");
        let unavailable = module("unavailable");
        let selector = telos_common::selector::Selector::method("run", []).unwrap();
        let linked = Arc::new(linked_program(local.clone(), []));
        let resolver = crate::resolver::LinkedTypeResolver::new(linked, std::collections::HashSet::new(), local);
        let mut db = SemanticDb::new();

        let result = query_public_module_route(&mut db, unavailable.clone(), selector.clone(), &resolver);
        assert!(matches!(result, QueryOutcome::Blocked(_)));
        assert!(db.product(&QueryKey::PublicExport(unavailable, selector.encode())).is_none());
    }

    #[test]
    fn public_route_query_reads_exact_routes_from_external_authority() {
        let provider = module("external_provider");
        let client = module("local_client");
        let selector = telos_common::selector::Selector::method("external", []).unwrap();
        let parsed = telos_ast::parse("export fn external() -> Int { 1 }\n", 0);
        assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
        let interface = InterfaceBuilder::build(provider.clone(), ModuleKind::Module, &parsed.program).expect("provider interface");
        let interfaces = BTreeMap::from([(provider.clone(), interface.clone())]);
        let projects = Arc::new(ProjectUniverse::new());
        let topology = Arc::new(telos_modules::ModuleTopology::from_parts(
            telos_modules::ResolverGeneration(0),
            &projects,
            &interfaces,
            &BTreeMap::new(),
        ));
        let external_linked = Arc::new(
            ModuleLinker::new(projects, interfaces.clone())
                .link(provider.clone(), &BTreeMap::new())
                .expect("external module links"),
        );
        let external_interfaces = interfaces
            .into_iter()
            .map(|(module, interface)| (module, Arc::new(interface)))
            .collect::<BTreeMap<_, _>>();
        let external_world = Arc::new(
            telos_modules::CanonicalExternalModuleWorld::from_parts(external_linked, external_interfaces, topology).expect("external module authority"),
        );
        let resolver = crate::resolver::LinkedTypeResolver::new(Arc::new(linked_program(client.clone(), [])), std::collections::HashSet::new(), client)
            .with_external_modules(external_world);
        let mut db = SemanticDb::new();

        let product = match query_public_module_route(&mut db, provider.clone(), selector.clone(), &resolver) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("external route query was not ready: {outcome:?}"),
        };

        assert!(matches!(
            &product.fact,
            PublicExportFact::Present(LinkedModuleRouteTarget::Function { module, selector: target_selector })
                if *module == provider && *target_selector == selector
        ));
    }

    #[test]
    fn public_route_product_ignores_body_edits_but_tracks_selector_and_export_edits() {
        let provider = module("provider");
        let selector = telos_common::selector::Selector::method("f", []).unwrap();
        let renamed_selector = telos_common::selector::Selector::method("g", []).unwrap();
        let first = linked_function_program(provider.clone(), "export fn f() -> Int { 1 }\n");
        // Leading blank lines move the route span as well, so this edit is range-only.
        let body_edit = linked_function_program(provider.clone(), "\n\nexport fn f() -> Int { 222222 }\n");
        let selector_edit = linked_function_program(provider.clone(), "export fn g() -> Int { 2 }\n");
        let export_edit = linked_function_program(provider.clone(), "fn f() -> Int { 2 }\n");
        let mut db = SemanticDb::new();

        let first_product = match query_public_module_route(&mut db, provider.clone(), selector.clone(), &route_resolver(&first)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("first route query was not ready: {outcome:?}"),
        };
        let first_route_range = first
            .modules
            .get(&provider)
            .and_then(|module| module.interface.route(&selector))
            .expect("first route")
            .range;
        let body_route_range = body_edit
            .modules
            .get(&provider)
            .and_then(|module| module.interface.route(&selector))
            .expect("body-edited route")
            .range;
        assert_ne!(first_route_range, body_route_range, "the edit moves the route span");
        let key = QueryKey::PublicExport(provider.clone(), selector.encode());
        let first_fingerprint = db.ready_product_fingerprint(&key).expect("first route fingerprint");

        db.begin_revision();
        let body_product = match query_public_module_route(&mut db, provider.clone(), selector.clone(), &route_resolver(&body_edit)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("body-edit route query was not ready: {outcome:?}"),
        };
        assert!(
            std::sync::Arc::ptr_eq(&first_product, &body_product),
            "range-only changes reuse the semantic authorization query"
        );
        assert_eq!(first_product.as_ref(), body_product.as_ref());
        assert_eq!(first_fingerprint, db.ready_product_fingerprint(&key).expect("body-edit route fingerprint"));

        db.begin_revision();
        let removed_by_selector = match query_public_module_route(&mut db, provider.clone(), selector.clone(), &route_resolver(&selector_edit)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("selector-edit old route query was not ready: {outcome:?}"),
        };
        let renamed = match query_public_module_route(&mut db, provider.clone(), renamed_selector, &route_resolver(&selector_edit)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("selector-edit new route query was not ready: {outcome:?}"),
        };
        assert!(matches!(removed_by_selector.fact, PublicExportFact::Absent));
        assert!(matches!(renamed.fact, PublicExportFact::Present(_)));
        assert_ne!(first_fingerprint, db.ready_product_fingerprint(&key).expect("selector-edit route fingerprint"));

        db.begin_revision();
        let removed_by_export = match query_public_module_route(&mut db, provider, selector, &route_resolver(&export_edit)) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("export-edit route query was not ready: {outcome:?}"),
        };
        assert!(matches!(removed_by_export.fact, PublicExportFact::Absent));
        assert_ne!(first_product.as_ref(), removed_by_export.as_ref());
    }

    #[test]
    fn linked_name_refreshes_absent_fact_when_interface_adds_name() {
        let provider = module("provider");
        let first = linked_program(provider.clone(), []);
        let second = linked_program(provider.clone(), [binding_export("Missing", provider.clone(), "Missing")]);
        let declarations = DeclarationTypeTable::new();
        let prelude = crate::prelude::PreludeTypeMap::shared_canonical_universe();
        let mut db = SemanticDb::new();

        let first_product = match query_linked_name(&mut db, provider.clone(), "Missing".into(), &first, &declarations, &prelude) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("first name query was not ready: {outcome:?}"),
        };
        let key = QueryKey::LinkedName(provider.clone(), "Missing".into());
        let first_fingerprint = db.ready_product_fingerprint(&key).expect("first fingerprint");
        assert_eq!(first_product.fact, LinkedNameFact::Absent);
        assert!(
            db.index()
                .dependencies_of(&key)
                .is_some_and(|edges| { edges.iter().any(|edge| edge.dependency == QueryKey::LinkedInterface(provider.clone())) })
        );

        db.begin_revision();
        let second_product = match query_linked_name(&mut db, provider, "Missing".into(), &second, &declarations, &prelude) {
            QueryOutcome::Ready(product) => product,
            outcome => panic!("second name query was not ready: {outcome:?}"),
        };
        let second_fingerprint = db.ready_product_fingerprint(&key).expect("second fingerprint");

        assert_ne!(first_fingerprint, second_fingerprint);
        assert!(matches!(second_product.fact, LinkedNameFact::ImportedBinding(_)));
    }

    #[test]
    fn resolved_import_input_tracks_canonical_resolution_product() {
        let importer = module("consumer");
        let site = telos_modules::identity::ImportSiteId::new(importer, telos_modules::identity::ImportSiteLocalId::new(0));
        let first = resolved_import(site.clone(), module("a1"));
        let second = resolved_import(site.clone(), module("a2"));
        let mut db = SemanticDb::new();

        assert!(matches!(query_resolved_import(&mut db, site.clone(), first), QueryOutcome::Ready(_)));
        let key = QueryKey::ResolvedImport(site.clone());
        let first_fingerprint = db.ready_product_fingerprint(&key).expect("first fingerprint");
        db.begin_revision();
        assert!(matches!(query_resolved_import(&mut db, site, second), QueryOutcome::Ready(_)));
        let second_fingerprint = db.ready_product_fingerprint(&key).expect("second fingerprint");

        assert_ne!(first_fingerprint, second_fingerprint);
    }

    #[test]
    fn resolved_import_product_ignores_topology_evidence_when_result_is_unchanged() {
        let importer = module("consumer");
        let site = telos_modules::identity::ImportSiteId::new(importer, telos_modules::identity::ImportSiteLocalId::new(0));
        let target = module("target");
        let first = ImportResolutionProduct::new(
            site.clone(),
            ImportPathIdentity {
                written: "dep".into(),
                is_relative: true,
            },
            Arc::from(Vec::new()),
            Ok(target.clone()),
            ResolutionTopologyDependencies::default(),
        );
        let mut changed_dependencies = ResolutionTopologyDependencies::default();
        changed_dependencies.consulted_packages.insert(module("evidence"));
        let second = ImportResolutionProduct::new(
            site,
            ImportPathIdentity {
                written: "dep".into(),
                is_relative: true,
            },
            Arc::from(Vec::new()),
            Ok(target),
            changed_dependencies,
        );

        assert_ne!(
            crate::db::fingerprint::resolved_import_input_fingerprint(&first),
            crate::db::fingerprint::resolved_import_input_fingerprint(&second)
        );
        assert_eq!(
            crate::db::fingerprint::resolved_import_product_fingerprint(&first),
            crate::db::fingerprint::resolved_import_product_fingerprint(&second)
        );
    }

    #[test]
    fn resolved_import_failure_product_ignores_diagnostic_text() {
        let importer = module("consumer");
        let site = telos_modules::identity::ImportSiteId::new(importer, telos_modules::identity::ImportSiteLocalId::new(0));
        let first = ImportResolutionProduct::new(
            site.clone(),
            ImportPathIdentity {
                written: "dep".into(),
                is_relative: true,
            },
            Arc::from(Vec::new()),
            Err(ModuleResolutionError::ModuleNotFound("first spelling".into())),
            ResolutionTopologyDependencies::default(),
        );
        let second = ImportResolutionProduct::new(
            site,
            ImportPathIdentity {
                written: "dep".into(),
                is_relative: true,
            },
            Arc::from(Vec::new()),
            Err(ModuleResolutionError::ModuleNotFound("second spelling".into())),
            ResolutionTopologyDependencies::default(),
        );

        assert_ne!(
            crate::db::fingerprint::resolved_import_input_fingerprint(&first),
            crate::db::fingerprint::resolved_import_input_fingerprint(&second)
        );
        assert_eq!(
            crate::db::fingerprint::resolved_import_product_fingerprint(&first),
            crate::db::fingerprint::resolved_import_product_fingerprint(&second)
        );
    }
}

#[cfg(test)]
mod generic_conformance_query_tests {
    use super::*;
    use crate::derived_conformance::DerivedConformanceRuleIndex;
    use crate::impls::{ConformanceIndex, ConformanceWitnessPlans};
    use crate::trait_dispatch::{ConformanceSemanticView, TraitDispatchIndex};
    use crate::traits::{TraitRef, TraitSurfaceTable};
    use crate::types::parameter::TypeTerm;
    use crate::types::relation::MapTypeHierarchy;

    fn run_with_controls(budget: QueryBudget, cancel: &CancellationToken) -> QueryOutcome<()> {
        let module = ModuleId::universe_root();
        let subject_decl = DeclarationId::new(module.clone(), "ProofSubject".into());
        let trait_decl = DeclarationId::new(module, "ProofTrait".into());

        let mut store = TypeStore::new();
        let subject = store.nominal_type(subject_decl);
        let key = crate::generic_evidence::GenericConformanceKey::new(TypeTerm::Canonical(subject), TraitRef::new(trait_decl, Vec::<TypeId>::new()));
        let trait_dispatch = TraitDispatchIndex::default();
        let conformance_index = ConformanceIndex::new();
        let witness_plans = ConformanceWitnessPlans::default();
        let trait_surfaces = TraitSurfaceTable::new();
        let derived_rules = DerivedConformanceRuleIndex::new();
        let view = ConformanceSemanticView {
            trait_dispatch: &trait_dispatch,
            conformance_index: &conformance_index,
            witness_plans: &witness_plans,
            trait_surfaces: &trait_surfaces,
            derived_conformance_rules: &derived_rules,
            derived_candidates: None,
            callable_signatures: None,
        };
        let declarations = DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut db = SemanticDb::new();
        db.begin_revision();

        let mut budget = budget;
        refresh_generic_conformance_root(&mut db, &key, &view, &declarations, &hierarchy, &mut store, &mut budget, cancel)
    }

    #[test]
    fn database_discovery_controls_preflight_reuse_and_nested_publication() {
        use crate::generic_evidence::{GenericConformanceKey, GenericConformanceProof, ProofMemoState};
        use crate::traits::{TraitHeader, TraitSurface};
        use crate::types::outcome::{BudgetKind, BudgetReport};

        let module = ModuleId::universe_root();
        let trait_decl = DeclarationId::new(module.clone(), "ControlledDbTrait".into());
        let mut store = TypeStore::new();
        let root_target = store.nominal(DeclarationId::new(module.clone(), "ControlledDbRoot".into()));
        let child_target = store.nominal(DeclarationId::new(module.clone(), "ControlledDbChild".into()));
        let leaf_target = store.nominal(DeclarationId::new(module.clone(), "ControlledDbLeaf".into()));
        let trait_ref = TraitRef::new(trait_decl.clone(), vec![]);
        let root = GenericConformanceKey::new(TypeTerm::Canonical(root_target), trait_ref.clone());
        let child = GenericConformanceKey::new(TypeTerm::Canonical(child_target), trait_ref.clone());
        let leaf = GenericConformanceKey::new(TypeTerm::Canonical(leaf_target), trait_ref);
        let root_query = QueryKey::GenericConformance(root.clone());
        let child_query = QueryKey::GenericConformance(child.clone());
        let leaf_query = QueryKey::GenericConformance(leaf.clone());
        let header = Arc::new(TraitHeader {
            declaration: trait_decl.clone(),
            generic_signature: None,
            source: crate::diagnostic::SemanticSourceSpan::new(module, SourceRange::default()),
        });
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(TraitSurface::new(trait_decl, None)));
        let dispatch = TraitDispatchIndex::default();
        let index = ConformanceIndex::new();
        let plans = ConformanceWitnessPlans::default();
        let rules = DerivedConformanceRuleIndex::new();
        let declarations = DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let view = ConformanceSemanticView {
            trait_dispatch: &dispatch,
            conformance_index: &index,
            witness_plans: &plans,
            trait_surfaces: &surfaces,
            derived_conformance_rules: &rules,
            derived_candidates: None,
            callable_signatures: None,
        };
        let cancel = CancellationToken::new();
        let mut db = SemanticDb::new();
        db.begin_revision();
        assert!(query_bootstrap_trait_header(&mut db, header.clone(), &store).is_ready());
        let mut budget = QueryBudget::default();
        assert_eq!(
            refresh_generic_conformance_root(&mut db, &root, &view, &declarations, &hierarchy, &mut store, &mut budget, &cancel),
            QueryOutcome::Ready(())
        );
        let total = budget.steps_taken;
        assert!(total > 4);
        assert!(db.is_current(&root_query));
        // A cache hit still has to authenticate its input frontier.
        let mut reuse_budget = QueryBudget::default();
        assert_eq!(
            refresh_generic_conformance_root(&mut db, &root, &view, &declarations, &hierarchy, &mut store, &mut reuse_budget, &cancel),
            QueryOutcome::Ready(())
        );
        assert!(reuse_budget.steps_taken > 0 && reuse_budget.steps_taken < total);
        let retained = db.index().dependencies_of(&root_query).unwrap().to_vec();
        let limit = reuse_budget.steps_taken - 1;
        let mut budget = QueryBudget::new(limit);
        assert_eq!(
            refresh_generic_conformance_root(&mut db, &root, &view, &declarations, &hierarchy, &mut store, &mut budget, &cancel),
            QueryOutcome::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, limit, limit + 1))
        );
        assert!(!db.is_current(&root_query));
        assert!(db.product(&root_query).is_none());
        assert_eq!(db.index().dependencies_of(&root_query).unwrap(), retained.as_slice());
        assert_eq!(budget.steps_taken, limit + 1);
        assert!(
            refresh_generic_conformance_root(
                &mut db,
                &root,
                &view,
                &declarations,
                &hierarchy,
                &mut store,
                &mut QueryBudget::default(),
                &cancel
            )
            .is_ready()
        );

        // Exercise nested publication using completed memo entries. The
        // child may publish only after its own frontier and descendant
        // dependency are complete; an interrupted parent is never Ready.
        let memo = BTreeMap::from([
            (child.clone(), ProofMemoState::Completed(GenericConformanceProof::Missing)),
            (leaf.clone(), ProofMemoState::Completed(GenericConformanceProof::Missing)),
        ]);
        let edges = BTreeMap::from([(child.clone(), BTreeSet::from([leaf.clone()]))]);
        let mut publish = |db: &mut SemanticDb, budget: &mut QueryBudget, cancel: &CancellationToken| {
            assert!(query_bootstrap_trait_header(db, header.clone(), &store).is_ready());
            publish_memoized_generic_conformance_node(
                db,
                &child,
                &root,
                &memo,
                &edges,
                &view,
                &mut store,
                &mut BTreeMap::new(),
                &mut BTreeSet::new(),
                &mut DiscoveryControl::new(budget, cancel),
                1,
            )
        };
        let mut budget = QueryBudget::default();
        assert!(publish(&mut db, &mut budget, &cancel).unwrap().is_some());
        let nested_total = budget.steps_taken;
        assert!(db.is_current(&child_query));
        assert!(db.is_current(&leaf_query));
        assert!(
            db.index()
                .dependencies_of(&child_query)
                .unwrap()
                .iter()
                .any(|edge| edge.dependency == leaf_query)
        );

        for limit in [0, 1, nested_total - 1] {
            let mut db = SemanticDb::new();
            db.begin_revision();
            let mut budget = QueryBudget::new(limit);
            assert_eq!(
                publish(&mut db, &mut budget, &cancel),
                Err(QueryOutcome::BudgetExceeded(BudgetReport::new(BudgetKind::Steps, limit, limit + 1)))
            );
            assert_eq!(budget.steps_taken, limit + 1);
            assert!(!db.is_current(&child_query));
            assert!(db.product(&child_query).is_none());
        }
        let mut db = SemanticDb::new();
        db.begin_revision();
        let mut budget = QueryBudget {
            max_type_depth: 1,
            ..QueryBudget::default()
        };
        assert_eq!(
            publish(&mut db, &mut budget, &cancel),
            Err(QueryOutcome::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, 1, 2)))
        );
        assert!(!db.is_current(&child_query));
        cancel.cancel();
        let mut budget = QueryBudget::default();
        assert_eq!(publish(&mut db, &mut budget, &cancel), Err(QueryOutcome::Cancelled));
        assert_eq!(budget.steps_taken, 0);
    }

    #[test]
    fn global_discovery_observes_unresolved_exact_head_and_retires_negative_proof() {
        use crate::generic_evidence::{GenericConformanceKey, GenericConformanceProof};
        use crate::identity::{ConformanceHeadId, ImplId, ImplLocalId};
        use crate::impls::{ConformanceContribution, ConformanceDiscoveryKey, ConformanceTarget};
        use crate::traits::{TraitHeader, TraitSurface};
        use crate::types::id::KindId;
        use crate::types::parameter::{GenericSignature, TypeParameterData, TypeParameterOwner};

        let module = ModuleId::universe_root();
        let target_decl = DeclarationId::new(module.clone(), "DiscoveryDbSubject".into());
        let trait_decl = DeclarationId::new(module.clone(), "DiscoveryDbTrait".into());
        let mut store = TypeStore::new();
        let target = store.nominal(target_decl.clone());
        let concrete = store.nominal(DeclarationId::new(module.clone(), "DiscoveryDbArgument".into()));
        let owner = TypeParameterOwner::Declaration(trait_decl.clone());
        let parameter = store.intern_type_parameter(TypeParameterData::new(owner.clone(), 0, "T", KindId::TYPE));
        let open = store.parameter_form(parameter);
        let signature = GenericSignature::new(owner, Box::new([parameter]));
        let source = crate::diagnostic::SemanticSourceSpan::new(module.clone(), telos_common::range::SourceRange::default());
        let header = Arc::new(TraitHeader {
            declaration: trait_decl.clone(),
            generic_signature: Some(signature.clone()),
            source: source.clone(),
        });
        let mut surfaces = TraitSurfaceTable::new();
        surfaces.insert(Arc::new(TraitSurface::new(trait_decl.clone(), Some(signature))));
        let key = GenericConformanceKey::new(TypeTerm::Canonical(target), TraitRef::new(trait_decl.clone(), vec![open]));
        let query = QueryKey::GenericConformance(key.clone());
        let partition = ConformanceDiscoveryKey::Exact {
            trait_key: (trait_decl.clone(), 1),
            targets: Some(vec![ConformanceTarget::Declaration(target_decl.clone())]),
        };
        let dispatch = TraitDispatchIndex::default();
        let plans = ConformanceWitnessPlans::default();
        let rules = DerivedConformanceRuleIndex::new();
        let declarations = DeclarationTypeTable::new();
        let hierarchy = MapTypeHierarchy::new();
        let mut db = SemanticDb::new();
        let mut index = ConformanceIndex::new();
        let impl_id = ImplId::new(module.clone(), ImplLocalId(77));
        let contribution = ConformanceContribution {
            head_id: ConformanceHeadId::new(impl_id.clone(), 0),
            impl_id: impl_id.clone(),
            source_module: module,
            trait_ref: TraitRef::new(trait_decl, vec![concrete]),
            target: ConformanceTarget::Declaration(target_decl),
            target_head: target,
            generic_signature: None,
            authorized: true,
            eligible: true,
            source,
            diagnostics: Box::new([]),
        };
        let mut prior = None;
        for step in 0..3 {
            if step == 1 {
                index.insert(contribution.clone());
            } else if step == 2 {
                index.remove(&impl_id);
            }
            db.begin_revision();
            assert!(matches!(query_bootstrap_trait_header(&mut db, header.clone(), &store), QueryOutcome::Ready(_)));
            let view = ConformanceSemanticView {
                trait_dispatch: &dispatch,
                conformance_index: &index,
                witness_plans: &plans,
                trait_surfaces: &surfaces,
                derived_conformance_rules: &rules,
                derived_candidates: None,
                callable_signatures: None,
            };
            let frontier = prepare_generic_conformance_discovery(&key, &view, &mut store, &mut DiscoveryControl::unbounded(), 0).unwrap();
            assert!(frontier.exact.matches.is_empty());
            assert_eq!(frontier.exact.unresolved.len(), usize::from(step == 1));
            let fingerprint = frontier.partitions[&partition];
            if let Some(previous) = prior {
                assert_ne!(previous, fingerprint);
                assert!(matches!(
                    refresh_conformance_discovery_root(&mut db, &partition, fingerprint),
                    QueryOutcome::Ready(())
                ));
                assert!(!db.is_current(&query), "changed membership invalidates the prior proof");
            }
            let outcome = refresh_generic_conformance_root(
                &mut db,
                &key,
                &view,
                &declarations,
                &hierarchy,
                &mut store,
                &mut QueryBudget::default(),
                &CancellationToken::new(),
            );
            if step == 1 {
                assert_eq!(
                    outcome,
                    QueryOutcome::Blocked(BlockReason::UnknownType(crate::types::evidence::UnknownReason::InferenceBlocked))
                );
                assert!(!db.is_current(&query), "unresolved candidate cannot publish a negative proof");
            } else {
                assert_eq!(outcome, QueryOutcome::Ready(()));
                let product = db.product(&query).and_then(|product| product.as_generic_conformance()).expect("negative proof");
                assert_eq!(product.proof, GenericConformanceProof::Missing);
            }
            assert!(
                db.index()
                    .dependencies_of(&query)
                    .unwrap()
                    .iter()
                    .any(|edge| edge.dependency == QueryKey::ConformanceDiscovery(partition.clone()) && edge.observed_fingerprint == fingerprint)
            );
            prior = Some(fingerprint);
        }
    }

    #[cfg(feature = "perf-observability")]
    #[test]
    fn generic_conformance_fingerprint_and_dependency_capture_share_exact_matches() {
        use crate::identity::{ConformanceHeadId, ImplId, ImplLocalId};
        use crate::impls::{ConformanceContribution, ConformanceTarget};
        use telos_observability::{ObservabilityLevel, PerfCounter, PerfRecorder, PerfRunMetadata};
        let module = ModuleId::universe_root();
        let declaration = DeclarationId::new(module.clone(), "PreparedSubject".into());
        let trait_decl = DeclarationId::new(module.clone(), "PreparedTrait".into());
        let mut store = TypeStore::new();
        let target = store.nominal_type(declaration.clone());
        let trait_ref = TraitRef::new(trait_decl, Vec::<TypeId>::new());
        let key = crate::generic_evidence::GenericConformanceKey::new(TypeTerm::Canonical(target), trait_ref.clone());
        let impl_id = ImplId::new(module.clone(), ImplLocalId(1));
        let head = ConformanceHeadId::new(impl_id.clone(), 0);
        let mut index = ConformanceIndex::new();
        index.insert(ConformanceContribution {
            head_id: head.clone(),
            impl_id,
            source_module: module.clone(),
            trait_ref,
            target: ConformanceTarget::Declaration(declaration),
            target_head: target,
            generic_signature: None,
            authorized: true,
            eligible: true,
            source: crate::diagnostic::SemanticSourceSpan::new(module, telos_common::range::SourceRange::new(0, 0)),
            diagnostics: Box::new([]),
        });
        let dispatch = TraitDispatchIndex::default();
        let plans = ConformanceWitnessPlans::default();
        let surfaces = TraitSurfaceTable::new();
        let rules = DerivedConformanceRuleIndex::new();
        let view = ConformanceSemanticView {
            trait_dispatch: &dispatch,
            conformance_index: &index,
            witness_plans: &plans,
            trait_surfaces: &surfaces,
            derived_conformance_rules: &rules,
            derived_candidates: None,
            callable_signatures: None,
        };
        let mut db = SemanticDb::new();
        db.begin_revision();
        let recorder = PerfRecorder::new(PerfRunMetadata::new("shared-exact-match-slice", ObservabilityLevel::Summary));
        let _guard = recorder.context().install_current_thread();
        let frontier = prepare_generic_conformance_discovery(&key, &view, &mut store, &mut DiscoveryControl::unbounded(), 0).unwrap();
        assert_eq!(frontier.exact.matches.len(), 1);
        assert_eq!(frontier.exact.matches[0].head_id, head);
        let fingerprint = generic_conformance_input_fingerprint(&key, &view, &store, &frontier, &mut DiscoveryControl::unbounded()).unwrap();
        let before = recorder.report().counters;
        let dependent = QueryKey::GenericConformance(key.clone());
        // Matching head has no witness plan: preserve exact unavailability,
        // without rescanning the bucket or creating a synthetic proof.
        assert!(
            matches!(generic_conformance_direct_dependency_edges_with_frontier(&mut db, &key, &view, &mut store, &dependent, &frontier, &mut DiscoveryControl::unbounded()),
            Err(QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(owner))) if *owner == QueryKey::ConformanceDispatch(head))
        );
        assert_eq!(
            generic_conformance_input_fingerprint(&key, &view, &store, &frontier, &mut DiscoveryControl::unbounded()).unwrap(),
            fingerprint
        );
        let after = recorder.report().counters;
        assert_eq!(before.get(&PerfCounter::ConformanceContributionsExamined), Some(&1));
        assert_eq!(after.get(&PerfCounter::ConformanceContributionsExamined), Some(&1));
        assert_eq!(
            before.get(&PerfCounter::ConformanceBucketReads),
            after.get(&PerfCounter::ConformanceBucketReads)
        );
        // Independently matching for the older dependency capture boundary
        // would inspect the contribution a second time.
        let _ = generic_conformance_direct_dependency_edges(&mut db, &key, &view, &mut store, &dependent, &mut DiscoveryControl::unbounded());
        assert_eq!(recorder.report().counters.get(&PerfCounter::ConformanceContributionsExamined), Some(&2));
    }

    #[test]
    fn body_dispatch_block_attribution_preserves_other_terminal_reasons() {
        let module = ModuleId::universe_root();
        let head = crate::identity::ConformanceHeadId::new(crate::identity::ImplId::new(module.clone(), crate::identity::ImplLocalId(3)), 0);
        let dispatch = QueryKey::ConformanceDispatch(head);
        let static_constant = QueryKey::StaticConstant(crate::static_constant::StaticConstantId::new(module.clone(), "key"));
        let generic_conformance = QueryKey::GenericConformance(crate::generic_evidence::GenericConformanceKey::new(
            crate::types::parameter::TypeTerm::Canonical(TypeId(1)),
            crate::TraitRef::new(DeclarationId::new(module.clone(), "Iterate".into()), Vec::new()),
        ));
        let unrelated = QueryKey::PublicExport(module, "other".into());
        assert_eq!(
            attribute_body_dispatch_block(BlockReason::SuppressedDependency, &dispatch),
            BlockReason::UnavailableSemanticOwner(Box::new(dispatch.clone())),
        );
        assert_eq!(
            attribute_body_dispatch_block(BlockReason::SuppressedDependency, &generic_conformance),
            BlockReason::UnavailableSemanticOwner(Box::new(generic_conformance.clone())),
        );
        assert_eq!(
            attribute_body_dispatch_block(BlockReason::SuppressedDependency, &static_constant),
            BlockReason::UnavailableSemanticOwner(Box::new(static_constant.clone())),
        );
        assert_eq!(
            attribute_body_dispatch_block(BlockReason::SuppressedDependency, &unrelated),
            BlockReason::SuppressedDependency,
        );
        assert_eq!(
            attribute_body_dispatch_block(BlockReason::RecursiveFixpoint, &dispatch),
            BlockReason::RecursiveFixpoint,
        );
        assert_eq!(
            attribute_body_dispatch_block(BlockReason::RecursiveFixpoint, &static_constant),
            BlockReason::RecursiveFixpoint,
        );
        let exact = BlockReason::UnavailableSemanticOwner(Box::new(dispatch));
        assert_eq!(attribute_body_dispatch_block(exact.clone(), &unrelated), exact);
    }

    #[test]
    fn generic_conformance_query_uses_caller_cancellation() {
        let cancel = CancellationToken::new();
        cancel.cancel();
        assert!(matches!(run_with_controls(QueryBudget::default(), &cancel), QueryOutcome::Cancelled));
    }

    #[test]
    fn generic_conformance_query_uses_caller_budget() {
        let cancel = CancellationToken::new();
        assert!(matches!(run_with_controls(QueryBudget::new(0), &cancel), QueryOutcome::BudgetExceeded(_)));
    }
}

#[cfg(test)]
mod callable_effective_signature_query_tests {
    use super::*;
    use crate::identity::DispatchSide;
    use crate::signature::{CallableDeclarationContract, ReturnContractValidation, StaticCallContract};
    use crate::types::evidence::{EvidenceOrigin, TypeKnowledge, UnknownReason};
    use telos_common::modifier::ImplementationKind;
    use telos_common::selector::Selector;
    use telos_native_meta::{EffectSpec, NativeLifecycleSpec, RaisesSpec, ReturnFlowSpec};

    fn contract(callable: CallableId) -> CallableDeclarationContract {
        CallableDeclarationContract {
            owner: callable.declaration_owner().clone(),
            side: DispatchSide::Instance,
            selector: callable.selector.clone(),
            callable,
            generics: None,
            parameters: Box::new([]),
            declared_return: crate::declaration_type::DeclaredTypeFact::unknown(UnknownReason::NoTypeEvidence),
            source: None,
            implementation: ImplementationKind::Telos,
            native_id: None,
            effects: EffectSpec::Unknown,
            raises: RaisesSpec::Unknown,
            flow: ReturnFlowSpec::Value,
            lifecycle: NativeLifecycleSpec::UNKNOWN,
            static_call_contract: StaticCallContract::RuntimeOrdinary,
            is_final: false,
            is_intrinsic: false,
        }
    }

    #[test]
    fn admitted_contract_requires_current_definition_and_retains_exact_observation() {
        let store = TypeStore::new();
        let owner = DeclarationId::new(ModuleId::universe_root(), "AdmittedOwner".into());
        let callable = CallableId::new(owner, Selector::method("value", Vec::new()).expect("selector"), DispatchSide::Instance);
        let definition = Arc::new(crate::impls::EffectiveCallableDefinition {
            callable: callable.clone(),
            origin: crate::impls::CallableDefinitionOrigin::PrimaryDeclaration,
            source_member_index: 0,
            contract: contract(callable.clone()),
            body_provenance: crate::impls::CallableDefinitionBodyProvenance::SourceBody,
            inherent_body_context: None,
        });
        let definition_key = QueryKey::CallableDefinition(callable.clone());
        let contract_key = QueryKey::CallableDeclarationContract(callable.clone());
        let mut db = SemanticDb::new();
        db.begin_revision();
        assert!(matches!(
            query_admitted_callable_declaration_contract(&mut db, &store, &callable),
            QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(owner)) if *owner == definition_key
        ));
        assert!(matches!(query_callable_definition(&mut db, &store, definition.clone()), QueryOutcome::Ready(_)));
        assert!(matches!(
            query_admitted_callable_declaration_contract(&mut db, &store, &callable),
            QueryOutcome::Ready(current) if current.as_ref() == &definition.contract
        ));
        let edges = db.index().dependencies_of(&contract_key).expect("admitted contract dependencies");
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].dependency, definition_key);
        assert_eq!(Some(edges[0].observed_fingerprint), db.dependency_fingerprint(&definition_key));
        // A compatibility bootstrap caller must not strip admission ownership.
        assert!(matches!(
            query_bootstrap_callable_declaration_contract(&mut db, &store, Arc::new(definition.contract.clone())),
            QueryOutcome::Ready(_)
        ));
        let edges = db
            .index()
            .dependencies_of(&contract_key)
            .expect("admission observation survives bootstrap access");
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].dependency, definition_key);

        let mut conflicting = definition.contract.clone();
        conflicting.is_final = !conflicting.is_final;
        assert!(matches!(
            query_bootstrap_callable_declaration_contract(&mut db, &store, Arc::new(conflicting)),
            QueryOutcome::Blocked(BlockReason::SuppressedDependency)
        ));
        assert_eq!(
            db.product(&contract_key)
                .and_then(|product| product.as_callable_declaration_contract())
                .map(AsRef::as_ref),
            Some(&definition.contract)
        );
        assert_eq!(
            db.index().dependencies_of(&contract_key).expect("retained admission observation")[0].dependency,
            definition_key
        );

        db.begin_revision();
        assert!(matches!(
            query_bootstrap_callable_declaration_contract(&mut db, &store, Arc::new(definition.contract.clone())),
            QueryOutcome::Blocked(BlockReason::SuppressedDependency)
        ));
        assert_eq!(
            db.index().dependencies_of(&contract_key).expect("retained admission observation")[0].dependency,
            definition_key
        );
        assert!(matches!(
            query_admitted_callable_declaration_contract(&mut db, &store, &callable),
            QueryOutcome::Blocked(BlockReason::UnavailableSemanticOwner(owner)) if *owner == definition_key
        ));
        assert!(matches!(query_callable_definition(&mut db, &store, definition), QueryOutcome::Ready(_)));
        assert!(matches!(
            query_admitted_callable_declaration_contract(&mut db, &store, &callable),
            QueryOutcome::Ready(_)
        ));
    }

    #[test]
    fn effective_signature_provider_owns_body_state_without_changing_declaration_input_identity() {
        let store = TypeStore::new();
        let owner = DeclarationId::new(ModuleId::universe_root(), "EffectiveOwner".into());
        let selector = Selector::method("value", Vec::new()).expect("selector");
        let callable = CallableId::new(owner, selector, DispatchSide::Instance);
        let contract = Arc::new(contract(callable.clone()));

        let mut db = SemanticDb::new();
        db.begin_revision();
        assert!(matches!(
            query_bootstrap_callable_declaration_contract(&mut db, &store, contract.clone()),
            QueryOutcome::Ready(_)
        ));

        let first = match query_callable_effective_signature(&mut db, &store, &callable, ReturnContractValidation::NotApplicable, None) {
            QueryOutcome::Ready(signature) => signature,
            other => panic!("initial effective signature must publish: {other:?}"),
        };
        assert_eq!(&first.declaration_contract(), contract.as_ref());
        let key = QueryKey::CallableSignature(callable.clone());
        let first_input = match db.query_state(&key).expect("signature state") {
            QueryState::Ready { input_fingerprint, .. } => *input_fingerprint,
            state => panic!("signature must be ready, got {state:?}"),
        };
        let first_product = db.ready_product_fingerprint(&key).expect("signature fingerprint");

        let inferred = TypeKnowledge::established(store.unit(), EvidenceOrigin::Flow);
        let second = match query_callable_effective_signature(&mut db, &store, &callable, ReturnContractValidation::NotApplicable, Some(inferred.clone())) {
            QueryOutcome::Ready(signature) => signature,
            other => panic!("updated effective signature must publish: {other:?}"),
        };
        assert_eq!(&second.declaration_contract(), contract.as_ref());
        assert_eq!(second.inferred_return, Some(inferred));

        let second_input = match db.query_state(&key).expect("updated signature state") {
            QueryState::Ready { input_fingerprint, .. } => *input_fingerprint,
            state => panic!("updated signature must be ready, got {state:?}"),
        };
        assert_eq!(
            first_input, second_input,
            "body-derived effective state must not become declaration/input authority"
        );
        assert_ne!(
            first_product,
            db.ready_product_fingerprint(&key).expect("updated signature fingerprint"),
            "body-derived effective state must still change the signature product"
        );

        let contract_key = QueryKey::CallableDeclarationContract(callable);
        let contract_fingerprint = db.ready_product_fingerprint(&contract_key).expect("contract fingerprint");
        let edges = db.index().dependencies_of(&key).expect("signature dependency edge");
        assert!(
            edges
                .iter()
                .any(|edge| { edge.dependency == contract_key && edge.observed_fingerprint == contract_fingerprint }),
            "effective signature must observe the current declaration contract exactly"
        );
    }
}

#[cfg(test)]
mod detached_callable_body_acquisition_tests {
    use super::*;
    use crate::identity::DispatchSide;
    use crate::types::annotation::SimpleTypeResolver;
    use crate::types::relation::MapTypeHierarchy;
    use telos_common::range::SourceRange;
    use telos_common::selector::Selector;
    #[cfg(feature = "perf-observability")]
    use telos_observability::{ObservabilityLevel, PerfCounter, PerfRecorder, PerfRunMetadata};

    static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn lock_candidate_store() -> std::sync::MutexGuard<'static, ()> {
        TEST_LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn run_body(db: &mut SemanticDb, store: &mut TypeStore, callable: CallableId) -> QueryOutcome<Arc<CallableAnalysis>> {
        run_body_with_source(db, store, callable, "1")
    }

    fn run_body_with_source(db: &mut SemanticDb, store: &mut TypeStore, callable: CallableId, source: &str) -> QueryOutcome<Arc<CallableAnalysis>> {
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
        let hierarchy = MapTypeHierarchy::new();
        let resolver = SimpleTypeResolver::new();
        let declarations = DeclarationTypeTable::new();
        let dispatch = SurfaceDispatchResolver::new();
        let cancel = CancellationToken::new();
        query_signatureless_callable_body(
            db,
            CallableBodyQuery {
                callable,
                body: &parsed.program.statements,
                body_range: SourceRange::new(0, source.len()),
                declared_contract: None,
                owner_generic_signature: None,
                receiver_value_override: None,
                instance_self_override: None,
                trait_surface: None,
                store,
                hierarchy: &hierarchy,
                resolver: &resolver,
                declarations: &declarations,
                dispatch: &dispatch,
                module: ModuleId::universe_root(),
                budget: QueryBudget::default(),
                cancel: &cancel,
                formal_inputs: None,
            },
        )
    }

    fn aggregate_only_dependency(image: &crate::canonical_image::CanonicalUniverseFormalImage) -> (QueryKey, ProductFingerprint) {
        image
            .dependency_fingerprints()
            .iter()
            .find(|(dependency, _)| !image.query_image().entries().any(|(root, _)| root == *dependency))
            .map(|(dependency, fingerprint)| (dependency.clone(), *fingerprint))
            .expect("Universe image retains dependency-only aggregate fingerprints")
    }

    fn capture_candidate_with_dependency(
        callable: CallableId,
        image: Arc<crate::canonical_image::CanonicalUniverseFormalImage>,
        dependency: QueryKey,
        observed_fingerprint: ProductFingerprint,
    ) -> (Arc<CallableAnalysis>, TypeStore, DetachedCallableBodyCandidate) {
        let mut store = image.snapshot().store.as_ref().clone();
        let mut producer = SemanticDb::with_canonical_image(crate::identity::WorkspaceId::from_raw(1), image);
        producer.begin_revision();
        let produced = match run_body(&mut producer, &mut store, callable.clone()) {
            QueryOutcome::Ready(value) => value,
            other => panic!("producer query did not complete: {other:?}"),
        };
        let key = QueryKey::CallableBody(callable.clone());
        let (input_fingerprint, product_fingerprint) = match producer.query_state(&key) {
            Some(QueryState::Ready {
                input_fingerprint,
                product_fingerprint,
                ..
            }) => (*input_fingerprint, *product_fingerprint),
            other => panic!("producer body state is not ready: {other:?}"),
        };
        producer
            .publish_trusted_product_ready(
                key.clone(),
                producer.revision(),
                input_fingerprint,
                product_fingerprint,
                SemanticProduct::CallableBody(produced.clone()),
                [DependencyEdge {
                    dependent: key,
                    dependency,
                    observed_fingerprint,
                }],
            )
            .expect("fixture publishes its exact observed dependency");
        let candidate = capture_ready_callable_body_candidate(&producer, &callable).expect("ready body captures as an acquisition candidate");
        assert!(register_ready_callable_body_candidate_for_acquisition(&producer, &callable));
        (produced, store, candidate)
    }

    #[derive(Debug)]
    enum BodyPath {
        Acquired,
        Recomputed,
    }

    #[track_caller]
    fn receive_body(receiver: &mut SemanticDb, store: &mut TypeStore, callable: &CallableId, source: &str, path: BodyPath) -> Arc<CallableAnalysis> {
        let key = QueryKey::CallableBody(callable.clone());
        assert!(receiver.query_state(&key).is_none());
        #[cfg(feature = "perf-observability")]
        let recorder = PerfRecorder::new(PerfRunMetadata::new("detached-body-acquisition", ObservabilityLevel::Detailed));
        #[cfg(feature = "perf-observability")]
        let _guard = recorder.context().install_current_thread();

        let body = match run_body_with_source(receiver, store, callable.clone(), source) {
            QueryOutcome::Ready(value) => value,
            other => panic!("expected {path:?} body, got {other:?}"),
        };
        assert_eq!(&body.callable, callable);
        assert!(body.status.is_complete());
        assert_eq!(receiver.ready_product_fingerprint(&key), Some(body.dependency_fingerprint));
        let provider = matches!(path, BodyPath::Recomputed).then_some(1);
        assert_eq!(
            receiver.metrics().provider_executions().get(&crate::db::QueryKind::CallableBody).copied(),
            provider
        );
        #[cfg(feature = "perf-observability")]
        {
            let counters = recorder.report().counters;
            assert_eq!(
                counters.get(&PerfCounter::CallableBodyAcquiredPriorValue).copied(),
                matches!(path, BodyPath::Acquired).then_some(1)
            );
            assert_eq!(counters.get(&PerfCounter::CallableBodyRecomputed).copied(), provider);
            assert_eq!(counters.get(&PerfCounter::CallableBodyProviderInvocations).copied(), provider);
        }
        body
    }

    #[test]
    fn detached_ready_candidate_is_served_before_callable_body_provider() {
        let _serial = lock_candidate_store();
        clear_detached_callable_body_candidates_for_test();
        let owner = DeclarationId::new(ModuleId::universe_root(), "DetachedAcquisition".into());
        let callable = CallableId::new(owner, Selector::method("value", Vec::new()).expect("selector"), DispatchSide::Instance);
        let mut store = TypeStore::new();

        let mut producer = SemanticDb::new();
        producer.begin_revision();
        let produced = match run_body(&mut producer, &mut store, callable.clone()) {
            QueryOutcome::Ready(value) => value,
            other => panic!("producer query did not complete: {other:?}"),
        };
        assert!(produced.status.is_complete());
        assert!(register_ready_callable_body_candidate_for_acquisition(&producer, &callable));

        let mut receiver = SemanticDb::new();
        receiver.begin_revision();
        let acquired = receive_body(&mut receiver, &mut store, &callable, "1", BodyPath::Acquired);
        assert_eq!(acquired.callable, produced.callable);
        assert_eq!(acquired.body_range, produced.body_range);
        assert_eq!(acquired.status, produced.status);
        assert_eq!(acquired.dependency_fingerprint, produced.dependency_fingerprint);
        assert_eq!(acquired.expressions.len(), produced.expressions.len());
        assert_eq!(acquired.bindings.len(), produced.bindings.len());
        assert_eq!(
            receiver.ready_product_fingerprint(&QueryKey::CallableBody(callable)),
            Some(produced.dependency_fingerprint),
        );
        clear_detached_callable_body_candidates_for_test();
    }

    #[test]
    fn reconstructed_candidate_from_independent_type_store_installs_in_shadow_receiver() {
        let _serial = lock_candidate_store();
        clear_detached_callable_body_candidates_for_test();
        let owner = DeclarationId::new(ModuleId::universe_root(), "DetachedReconstructedStore".into());
        let callable = CallableId::new(owner, Selector::method("value", Vec::new()).expect("selector"), DispatchSide::Instance);

        let mut producer_store = TypeStore::new();
        let mut producer = SemanticDb::new();
        producer.begin_revision();
        let produced = match run_body(&mut producer, &mut producer_store, callable.clone()) {
            QueryOutcome::Ready(value) => value,
            other => panic!("producer query did not complete: {other:?}"),
        };
        assert!(register_ready_callable_body_candidate_for_acquisition(&producer, &callable));

        let mut receiving_store = TypeStore::new();
        let mut reconstruction_db = SemanticDb::new();
        reconstruction_db.begin_revision();
        let reconstructed = match run_body(&mut reconstruction_db, &mut receiving_store, callable.clone()) {
            QueryOutcome::Ready(value) => value,
            other => panic!("independent reconstruction did not complete: {other:?}"),
        };
        assert_ne!(producer_store.id(), receiving_store.id());
        assert_eq!(
            crate::db::fingerprint::callable_body_product_fingerprint(&produced, &producer_store),
            crate::db::fingerprint::callable_body_product_fingerprint(&reconstructed, &receiving_store),
        );

        let (rows, fingerprint_only) = qualify_reconstructed_callable_body_in_shadow_receiver(&callable, reconstructed.clone(), &receiving_store)
            .expect("fresh-store reconstructed body must install");
        assert_eq!(rows, 0);
        assert_eq!(fingerprint_only, 0);
        clear_detached_callable_body_candidates_for_test();
    }

    #[test]
    fn detached_candidate_with_invalid_product_fingerprint_falls_back_without_partial_install() {
        let _serial = lock_candidate_store();
        clear_detached_callable_body_candidates_for_test();
        let owner = DeclarationId::new(ModuleId::universe_root(), "DetachedInvalidProduct".into());
        let callable = CallableId::new(owner, Selector::method("value", Vec::new()).expect("selector"), DispatchSide::Instance);
        let mut store = TypeStore::new();
        let mut producer = SemanticDb::new();
        producer.begin_revision();
        let produced = match run_body(&mut producer, &mut store, callable.clone()) {
            QueryOutcome::Ready(value) => value,
            other => panic!("producer query did not complete: {other:?}"),
        };
        assert!(register_ready_callable_body_candidate_for_acquisition(&producer, &callable));
        let invalid = ProductFingerprint::new(0xBAD);
        {
            let mut candidates = detached_callable_body_candidate_store().lock().unwrap();
            candidates.get_mut(&callable).unwrap().product_fingerprint = invalid;
        }

        let mut receiver = SemanticDb::new();
        receiver.begin_revision();
        let recomputed = receive_body(&mut receiver, &mut store, &callable, "1", BodyPath::Recomputed);
        assert_eq!(recomputed.dependency_fingerprint, produced.dependency_fingerprint);
        assert_ne!(receiver.ready_product_fingerprint(&QueryKey::CallableBody(callable)), Some(invalid));
        clear_detached_callable_body_candidates_for_test();
    }

    #[test]
    fn detached_candidate_with_missing_dependency_authority_falls_back_to_provider() {
        let _serial = lock_candidate_store();
        clear_detached_callable_body_candidates_for_test();
        let image = crate::canonical_image::canonical_universe_formal_image()
            .expect("canonical Universe image")
            .clone();
        let (dependency, observed_fingerprint) = aggregate_only_dependency(&image);
        let owner = DeclarationId::new(ModuleId::universe_root(), "DetachedMissingAuthority".into());
        let callable = CallableId::new(owner, Selector::method("value", Vec::new()).expect("selector"), DispatchSide::Instance);
        let (produced, mut store, candidate) = capture_candidate_with_dependency(callable.clone(), image, dependency.clone(), observed_fingerprint);
        assert_eq!(candidate.dependency_authority.len(), 1);
        assert!(candidate.dependency_authority[0].fingerprint_only);

        // The producer's aggregate-only authority is intentionally absent in
        // this receiver. The candidate must fall back to ordinary analysis.
        let mut receiver = SemanticDb::new();
        receiver.begin_revision();
        let recomputed = receive_body(&mut receiver, &mut store, &callable, "1", BodyPath::Recomputed);
        assert_eq!(recomputed.dependency_fingerprint, produced.dependency_fingerprint);
        let body_key = QueryKey::CallableBody(callable.clone());
        assert_eq!(receiver.ready_product_fingerprint(&body_key), Some(recomputed.dependency_fingerprint));
        assert!(
            receiver
                .index()
                .dependencies_of(&body_key)
                .is_none_or(|edges| edges.iter().all(|edge| edge.dependency != dependency))
        );
        assert_eq!(
            detached_callable_body_candidate(&callable).map(|candidate| candidate.product_fingerprint),
            Some(produced.dependency_fingerprint),
            "rejected process-local candidate remains available only as non-authoritative diagnostic state",
        );
        clear_detached_callable_body_candidates_for_test();
    }

    #[test]
    fn detached_candidate_for_changed_body_is_rejected_and_remains_non_authoritative() {
        let _serial = lock_candidate_store();
        clear_detached_callable_body_candidates_for_test();
        let owner = DeclarationId::new(ModuleId::universe_root(), "DetachedStaleSource".into());
        let callable = CallableId::new(owner, Selector::method("value", Vec::new()).expect("selector"), DispatchSide::Instance);
        let mut store = TypeStore::new();
        let mut producer = SemanticDb::new();
        producer.begin_revision();
        let stale = match run_body_with_source(&mut producer, &mut store, callable.clone(), "1") {
            QueryOutcome::Ready(value) => value,
            other => panic!("producer query did not complete: {other:?}"),
        };
        assert!(register_ready_callable_body_candidate_for_acquisition(&producer, &callable));
        let stale_input_fingerprint = detached_callable_body_candidate(&callable)
            .expect("candidate remains in the diagnostic store")
            .input_fingerprint;

        let mut receiver = SemanticDb::new();
        receiver.begin_revision();
        let recomputed = receive_body(&mut receiver, &mut store, &callable, "2", BodyPath::Recomputed);
        let body_key = QueryKey::CallableBody(callable.clone());
        let current_input_fingerprint = match receiver.query_state(&body_key) {
            Some(QueryState::Ready { input_fingerprint, .. }) => *input_fingerprint,
            other => panic!("provider result was not published ready: {other:?}"),
        };
        assert_ne!(current_input_fingerprint, stale_input_fingerprint);
        assert_eq!(receiver.ready_product_fingerprint(&body_key), Some(recomputed.dependency_fingerprint));
        assert_eq!(
            recomputed.dependency_fingerprint, stale.dependency_fingerprint,
            "literal-value changes can require provider execution without changing this semantic product",
        );
        assert_eq!(
            detached_callable_body_candidate(&callable).map(|candidate| candidate.product_fingerprint),
            Some(stale.dependency_fingerprint),
            "the stale global candidate remains physically present but cannot become authoritative",
        );
        clear_detached_callable_body_candidates_for_test();
    }

    #[test]
    fn detached_candidate_accepts_current_aggregate_only_dependency_authority() {
        let _serial = lock_candidate_store();
        clear_detached_callable_body_candidates_for_test();
        let image = crate::canonical_image::canonical_universe_formal_image()
            .expect("canonical Universe image")
            .clone();
        let (dependency, observed_fingerprint) = aggregate_only_dependency(&image);
        let owner = DeclarationId::new(ModuleId::universe_root(), "DetachedAggregateAuthority".into());
        let callable = CallableId::new(owner, Selector::method("value", Vec::new()).expect("selector"), DispatchSide::Instance);
        let (produced, mut store, candidate) = capture_candidate_with_dependency(callable.clone(), image.clone(), dependency.clone(), observed_fingerprint);
        assert_eq!(candidate.observations.len(), 1);
        assert_eq!(candidate.dependency_authority.len(), 1);
        assert!(candidate.dependency_authority[0].fingerprint_only);
        assert_eq!(candidate.dependency_authority[0].product_fingerprint, observed_fingerprint);

        let mut receiver = SemanticDb::with_canonical_image(crate::identity::WorkspaceId::from_raw(1), image);
        receiver.begin_revision();
        assert_eq!(receiver.dependency_fingerprint(&dependency), Some(observed_fingerprint));
        let acquired = receive_body(&mut receiver, &mut store, &callable, "1", BodyPath::Acquired);
        assert_eq!(acquired.dependency_fingerprint, produced.dependency_fingerprint);
        assert_eq!(
            receiver.ready_product_fingerprint(&QueryKey::CallableBody(callable)),
            Some(produced.dependency_fingerprint),
        );
        clear_detached_callable_body_candidates_for_test();
    }

    #[test]
    fn detached_candidate_with_stale_aggregate_only_authority_falls_back_to_provider() {
        let _serial = lock_candidate_store();
        clear_detached_callable_body_candidates_for_test();
        let image = crate::canonical_image::canonical_universe_formal_image()
            .expect("canonical Universe image")
            .clone();
        let (dependency, current_fingerprint) = aggregate_only_dependency(&image);
        let stale_fingerprint = ProductFingerprint::new(0x5A1E);
        assert_ne!(stale_fingerprint, current_fingerprint);
        let owner = DeclarationId::new(ModuleId::universe_root(), "DetachedStaleAggregateAuthority".into());
        let callable = CallableId::new(owner, Selector::method("value", Vec::new()).expect("selector"), DispatchSide::Instance);
        let (produced, mut store, candidate) = capture_candidate_with_dependency(callable.clone(), image.clone(), dependency.clone(), stale_fingerprint);
        assert_eq!(candidate.observations.len(), 1);
        assert!(candidate.dependency_authority.is_empty(), "stale aggregate authority must not be captured");

        let mut receiver = SemanticDb::with_canonical_image(crate::identity::WorkspaceId::from_raw(1), image);
        receiver.begin_revision();
        assert_eq!(receiver.dependency_fingerprint(&dependency), Some(current_fingerprint));
        let recomputed = receive_body(&mut receiver, &mut store, &callable, "1", BodyPath::Recomputed);
        assert_eq!(recomputed.dependency_fingerprint, produced.dependency_fingerprint);
        let body_key = QueryKey::CallableBody(callable.clone());
        assert_eq!(receiver.ready_product_fingerprint(&body_key), Some(recomputed.dependency_fingerprint));
        assert!(
            receiver
                .index()
                .dependencies_of(&body_key)
                .is_none_or(|edges| edges.iter().all(|edge| edge.dependency != dependency))
        );
        clear_detached_callable_body_candidates_for_test();
    }
}
