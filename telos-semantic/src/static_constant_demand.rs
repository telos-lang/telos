//! Session-owned, depth-first forcing for constants selected by static keys.

use crate::checker::context::CheckingContext;
use crate::db::budget::{CancellationToken, QueryBudget};
use crate::db::key::{InputFingerprint, ProductFingerprint, QueryKey};
use crate::db::query::FormalQueryInputs;
use crate::db::{QueryOutcome, SemanticDb};
use crate::declarations::DeclarationTypeTable;
use crate::dispatch::SurfaceDispatchResolver;
use crate::identity::{CallableId, ModuleId};
use crate::module_bindings::{ModuleStaticBindingCatalog, find_constant_declaration};
use crate::signature::{CallableSignatureTable, FieldSignatureTable};
use crate::source::ParsedModuleUnit;
use crate::static_constant::{CheckedStaticExpression, StaticConstantId, StaticConstantProduct, StaticConstantTable};
use crate::static_definition::StaticDefinitionTable;
use crate::static_intrinsic::StaticIntrinsicRegistry;
use crate::static_key::{ProjectedRecordKeySet, project_checked_static_key_with_authority, type_record_key_expressions};
use crate::static_value::StaticValueStore;
use crate::type_alias::TypeAliasTable;
use crate::types::annotation::{ProjectedRecordKeyResolver, TypeFormationSite, TypeResolver, resolve_type_annotation};
use crate::types::relation::TypeHierarchy;
use crate::types::store::TypeStore;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_ast::ast::TypeAnnotation;
use telos_modules::identity::ImportSiteId;
use telos_modules::linker::LinkedProgram;
use telos_modules::resolver::ImportResolutionProduct;
use telos_modules::topology::ModuleTopology;

/// Control result for constant/key work that may suspend on an exact semantic owner.
pub(crate) enum StaticDemandOutcome<T> {
    Ready(T),
    Awaiting(BTreeSet<QueryKey>),
    Blocked(crate::types::outcome::BlockReason),
    Cancelled,
    BudgetExceeded(crate::types::outcome::BudgetReport),
    Failed(String),
}

impl<T> From<QueryOutcome<T>> for StaticDemandOutcome<T> {
    fn from(outcome: QueryOutcome<T>) -> Self {
        match outcome {
            QueryOutcome::Ready(value) => Self::Ready(value),
            QueryOutcome::Blocked(reason) => Self::Blocked(reason),
            QueryOutcome::Cancelled => Self::Cancelled,
            QueryOutcome::BudgetExceeded(report) => Self::BudgetExceeded(report),
            QueryOutcome::Failed(error) => Self::Failed(error),
        }
    }
}

/// Current session inputs used while a type owner is suspended on exact key demands.
pub(crate) struct StaticConstantDemandDriver<'a> {
    pub db: &'a mut SemanticDb,
    pub store: &'a mut TypeStore,
    pub values: &'a mut StaticValueStore,
    pub constants: &'a mut StaticConstantTable,
    pub imported_static_constants: Option<&'a StaticConstantTable>,
    pub imported_static_definitions: Option<&'a StaticDefinitionTable>,
    pub definitions: &'a StaticDefinitionTable,
    pub catalogs: &'a BTreeMap<ModuleId, Arc<ModuleStaticBindingCatalog>>,
    pub sources: &'a BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
    pub linked: &'a LinkedProgram,
    pub topology: &'a ModuleTopology,
    pub import_products: &'a BTreeMap<ImportSiteId, Arc<ImportResolutionProduct>>,
    pub source_resolution_input: InputFingerprint,
    pub linked_component_product: ProductFingerprint,
    pub hierarchy: &'a dyn TypeHierarchy,
    pub resolver: &'a dyn TypeResolver,
    pub declarations: &'a DeclarationTypeTable,
    pub type_aliases: &'a TypeAliasTable,
    pub dispatch: &'a SurfaceDispatchResolver,
    pub field_signatures: &'a FieldSignatureTable,
    pub callable_signatures: &'a CallableSignatureTable,
    pub callable_definitions: &'a crate::parent_map::ParentMap<CallableId, crate::impls::EffectiveCallableDefinition>,
    pub data_semantics: &'a crate::data_semantics::DataSemanticTable,
    pub enum_semantics: &'a crate::enum_semantics::EnumSemanticTable,
    pub associated_families: &'a crate::associated::AssociatedFamilyTable,
    pub intrinsics: &'a StaticIntrinsicRegistry,
    pub budget: QueryBudget,
    pub cancel: &'a CancellationToken,
    pub(crate) active_constants: Vec<StaticConstantId>,
    pub(crate) deferred_static_definitions: &'a BTreeSet<crate::identity::DeclarationId>,
}

impl StaticConstantDemandDriver<'_> {
    /// Forces one checker-selected constant and its transitive constant reads.
    pub(crate) fn force(&mut self, id: &StaticConstantId) -> StaticDemandOutcome<Arc<StaticConstantProduct>> {
        if self.cancel.is_cancelled() {
            return StaticDemandOutcome::Cancelled;
        }
        let key = QueryKey::StaticConstant(id.clone());
        // The immutable imported owner table is the same authority used by
        // formal semantic dependency replay. Its products may have no source
        // or local DB query state. Never force their initializers from source.
        if let Some(product) = self.imported_static_constants.and_then(|table| table.get(id)).cloned() {
            if !product.is_authoritative_reduced_leaf(id) || !product.value.is_some_and(|value| self.values.get(value).is_ok()) {
                return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
            }
            if let Some(existing) = self.constants.get(id) {
                if !Arc::ptr_eq(existing, &product) {
                    return StaticDemandOutcome::Failed(format!("conflicting immutable static constant owner {id:?}"));
                }
            } else {
                self.constants.insert(product.clone());
            }
            return StaticDemandOutcome::Ready(product);
        }
        if self.db.validate_ready(&key) {
            if let Some(product) = self.db.product(&key).and_then(|product| product.as_static_constant()) {
                // A current product can already be inherited from a frozen
                // parent; inserting it again would overwrite its authority.
                if !self.constants.get(id).is_some_and(|existing| Arc::ptr_eq(existing, product)) {
                    self.constants.insert(product.clone());
                }
                return StaticDemandOutcome::Ready(product.clone());
            }
        }

        if let Some(cycle_start) = self.active_constants.iter().position(|active| active == id) {
            let cycle = self.active_constants[cycle_start..].iter().cloned().collect::<BTreeSet<_>>();
            match self.publish_recursive_cycle(&cycle) {
                QueryOutcome::Ready(()) => {
                    return self.constants.get(id).cloned().map_or_else(
                        || StaticDemandOutcome::Failed(format!("recursive constant cycle omitted {id:?}")),
                        StaticDemandOutcome::Ready,
                    );
                }
                QueryOutcome::Blocked(reason) => return StaticDemandOutcome::Blocked(reason),
                QueryOutcome::Cancelled => return StaticDemandOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => return StaticDemandOutcome::BudgetExceeded(report),
                QueryOutcome::Failed(error) => return StaticDemandOutcome::Failed(error),
            }
        }

        self.active_constants.push(id.clone());
        let outcome = self.compute(id);
        let popped = self.active_constants.pop();
        debug_assert_eq!(popped.as_ref(), Some(id), "static-constant demand stack must unwind in LIFO order");
        outcome
    }

    /// Checks, recursively forces, then projects each computed key in one owner annotation.
    pub(crate) fn project_annotation<'a>(
        &mut self,
        owner: QueryKey,
        module: &ModuleId,
        annotation: &'a TypeAnnotation,
    ) -> StaticDemandOutcome<ProjectedRecordKeySet<'a>> {
        self.project_annotations(owner, module, std::iter::once(annotation))
    }

    /// Projects computed keys across a deterministic set of annotations owned
    /// by one signature query, assigning ordinals across the complete owner.
    pub(crate) fn project_annotations<'a>(
        &mut self,
        owner: QueryKey,
        module: &ModuleId,
        annotations: impl IntoIterator<Item = &'a TypeAnnotation>,
    ) -> StaticDemandOutcome<ProjectedRecordKeySet<'a>> {
        let Some(catalog) = self.catalogs.get(module).cloned() else {
            return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
        };
        let runtime_states = BTreeMap::new();
        let discovery_states = crate::session::static_constant_binding_states(&catalog, &runtime_states, None);
        let mut sites = Vec::new();
        let mut next_ordinal = 0;
        for annotation in annotations {
            let annotation_sites = type_record_key_expressions(annotation, next_ordinal);
            if let Some(last) = annotation_sites.last() {
                next_ordinal = last.ordinal.saturating_add(1);
            }
            sites.extend(annotation_sites);
        }

        // The first ordinary-checker pass only discovers checker-selected stable
        // constant identities. No unresolved constant is given a speculative type.
        let mut demands = BTreeSet::new();
        for site in &sites {
            let checked = {
                let intrinsics = self.intrinsics;
                let context = demand_checking_context(
                    &mut *self.store,
                    self.hierarchy,
                    self.resolver,
                    self.declarations,
                    self.dispatch,
                    self.topology,
                    self.field_signatures,
                    self.data_semantics,
                    self.enum_semantics,
                    self.associated_families,
                    self.deferred_static_definitions,
                    module,
                    self.budget,
                    self.cancel,
                );
                let checked = crate::checker::static_body::check_static_expression(context, site.expression, None, &catalog, &discovery_states, intrinsics);
                match checked {
                    crate::checker::static_body::StaticExpressionCheckOutcome::Ready(checked)
                    | crate::checker::static_body::StaticExpressionCheckOutcome::Invalid(checked) => checked,
                    crate::checker::static_body::StaticExpressionCheckOutcome::Awaiting(demands) => {
                        return StaticDemandOutcome::Awaiting(demands);
                    }
                }
            };
            demands.extend(checked.static_constant_reads.iter().cloned().map(StaticConstantId));
        }
        for demand in demands {
            match self.force(&demand) {
                StaticDemandOutcome::Ready(_) => {}
                StaticDemandOutcome::Awaiting(demands) => return StaticDemandOutcome::Awaiting(demands),
                StaticDemandOutcome::Blocked(reason) => return StaticDemandOutcome::Blocked(reason),
                StaticDemandOutcome::Cancelled => return StaticDemandOutcome::Cancelled,
                StaticDemandOutcome::BudgetExceeded(report) => return StaticDemandOutcome::BudgetExceeded(report),
                StaticDemandOutcome::Failed(error) => return StaticDemandOutcome::Failed(error),
            }
        }

        let checked_states = crate::session::static_constant_binding_states(&catalog, &runtime_states, Some((self.constants, self.values)));
        let mut projections = ProjectedRecordKeySet::new(owner);
        for site in sites {
            let checked = {
                let intrinsics = self.intrinsics;
                let context = demand_checking_context(
                    &mut *self.store,
                    self.hierarchy,
                    self.resolver,
                    self.declarations,
                    self.dispatch,
                    self.topology,
                    self.field_signatures,
                    self.data_semantics,
                    self.enum_semantics,
                    self.associated_families,
                    self.deferred_static_definitions,
                    module,
                    self.budget,
                    self.cancel,
                );
                let checked = crate::checker::static_body::check_static_expression(context, site.expression, None, &catalog, &checked_states, intrinsics);
                match checked {
                    crate::checker::static_body::StaticExpressionCheckOutcome::Ready(checked)
                    | crate::checker::static_body::StaticExpressionCheckOutcome::Invalid(checked) => Arc::new(checked),
                    crate::checker::static_body::StaticExpressionCheckOutcome::Awaiting(demands) => {
                        return StaticDemandOutcome::Awaiting(demands);
                    }
                }
            };
            let mut budget = self.budget;
            let projection = match project_checked_static_key_with_authority(
                &checked,
                self.constants,
                self.definitions,
                self.store,
                self.hierarchy,
                self.declarations,
                self.data_semantics,
                self.enum_semantics,
                self.values,
                &mut budget,
                self.cancel,
            ) {
                QueryOutcome::Ready(projection) => projection,
                QueryOutcome::Blocked(reason) => return StaticDemandOutcome::Blocked(reason),
                QueryOutcome::Cancelled => return StaticDemandOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => return StaticDemandOutcome::BudgetExceeded(report),
                QueryOutcome::Failed(error) => return StaticDemandOutcome::Failed(error),
            };
            if projections.insert(site.syntax, site.ordinal, checked, projection).is_err() {
                return StaticDemandOutcome::Failed("duplicate computed Record key identity".to_owned());
            }
        }
        StaticDemandOutcome::Ready(projections)
    }

    fn compute(&mut self, id: &StaticConstantId) -> StaticDemandOutcome<Arc<StaticConstantProduct>> {
        let Some(catalog) = self.catalogs.get(id.module()).cloned() else {
            return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
        };
        let Some(seed) = catalog.get(id.symbol()).cloned() else {
            return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
        };
        let Some(source) = self.sources.get(id.module()).cloned() else {
            return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
        };
        let Some(binding) = find_constant_declaration(&source.program, id.symbol(), seed.declaration_range, seed.initializer_range) else {
            return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
        };
        let Some(initializer) = binding.value.as_ref() else {
            return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
        };
        let runtime_states = BTreeMap::new();
        let discovery_states = crate::session::static_constant_binding_states(&catalog, &runtime_states, None);

        // Discover initializer reads before checking again against current product types.
        let discovered = {
            let intrinsics = self.intrinsics;
            let mut context = demand_checking_context(
                &mut *self.store,
                self.hierarchy,
                self.resolver,
                self.declarations,
                self.dispatch,
                self.topology,
                self.field_signatures,
                self.data_semantics,
                self.enum_semantics,
                self.associated_families,
                self.deferred_static_definitions,
                id.module(),
                self.budget,
                self.cancel,
            );
            context.current_static_body_owner = Some(crate::static_definition::StaticBodyId(crate::identity::DeclarationId::new(
                id.module().clone(),
                id.symbol().name.clone(),
            )));
            crate::checker::static_body::check_static_expression(context, initializer, None, &catalog, &discovery_states, intrinsics)
        };
        let discovered = match discovered {
            crate::checker::static_body::StaticExpressionCheckOutcome::Ready(checked)
            | crate::checker::static_body::StaticExpressionCheckOutcome::Invalid(checked) => checked,
            crate::checker::static_body::StaticExpressionCheckOutcome::Awaiting(demands) => {
                return StaticDemandOutcome::Awaiting(demands);
            }
        };
        for symbol in discovered.static_constant_reads.iter() {
            let dependency = StaticConstantId(symbol.clone());
            if dependency == *id {
                return self.recursive_cycle_outcome(id).into();
            }
            match self.force(&dependency) {
                StaticDemandOutcome::Ready(_) => {}
                StaticDemandOutcome::Awaiting(demands) => return StaticDemandOutcome::Awaiting(demands),
                StaticDemandOutcome::Blocked(reason) => return StaticDemandOutcome::Blocked(reason),
                StaticDemandOutcome::Cancelled => return StaticDemandOutcome::Cancelled,
                StaticDemandOutcome::BudgetExceeded(report) => return StaticDemandOutcome::BudgetExceeded(report),
                StaticDemandOutcome::Failed(error) => return StaticDemandOutcome::Failed(error),
            }
        }

        let (expected_type, key_expressions, annotation_diagnostics) = if let Some(annotation) = binding.annotation.as_ref() {
            let key_sites = type_record_key_expressions(annotation, 0);
            if key_sites.is_empty() {
                let mut diagnostics = Vec::new();
                if crate::checker::annotation_elaboration::annotation_contains_inference_hole(annotation) {
                    return self.check_evaluate_publish_with_expected(id, binding, crate::checker::expected::ExpectedType::None, Vec::new(), diagnostics);
                }
                let knowledge = resolve_type_annotation(
                    self.store,
                    self.declarations,
                    self.resolver,
                    &TypeFormationSite::module(id.module().clone()),
                    annotation,
                    &mut diagnostics,
                );
                (knowledge.ty(), Vec::<Arc<CheckedStaticExpression>>::new(), diagnostics)
            } else {
                let projections = match self.project_annotation(QueryKey::StaticConstant(id.clone()), id.module(), annotation) {
                    StaticDemandOutcome::Ready(projections) => projections,
                    StaticDemandOutcome::Awaiting(demands) => return StaticDemandOutcome::Awaiting(demands),
                    StaticDemandOutcome::Blocked(reason) => return StaticDemandOutcome::Blocked(reason),
                    StaticDemandOutcome::Cancelled => return StaticDemandOutcome::Cancelled,
                    StaticDemandOutcome::BudgetExceeded(report) => return StaticDemandOutcome::BudgetExceeded(report),
                    StaticDemandOutcome::Failed(error) => return StaticDemandOutcome::Failed(error),
                };
                let mut diagnostics = Vec::new();
                let projected_resolver = ProjectedRecordKeyResolver {
                    parent: self.resolver,
                    projections: &projections,
                };
                let knowledge = resolve_type_annotation(
                    self.store,
                    self.declarations,
                    &projected_resolver,
                    &TypeFormationSite::module(id.module().clone()),
                    annotation,
                    &mut diagnostics,
                );
                let checked = projections.facts().map(|fact| fact.checked.clone()).collect::<Vec<_>>();
                let expected = knowledge.ty();
                // Reuse the checked owner facts when capturing exact key reads.
                return self.compute_with_projected_keys(id, binding, expected, checked, diagnostics);
            }
        } else {
            (None, Vec::<Arc<CheckedStaticExpression>>::new(), Vec::new())
        };
        let _ = &key_expressions;
        self.check_evaluate_publish(id, binding, expected_type, Vec::new(), annotation_diagnostics)
    }

    fn compute_with_projected_keys(
        &mut self,
        id: &StaticConstantId,
        binding: &telos_ast::ast::LetBinding,
        expected_type: Option<crate::types::id::TypeId>,
        key_expressions: Vec<Arc<crate::static_constant::CheckedStaticExpression>>,
        annotation_diagnostics: Vec<crate::diagnostic::SemanticDiagnostic>,
    ) -> StaticDemandOutcome<Arc<StaticConstantProduct>> {
        self.check_evaluate_publish(id, binding, expected_type, key_expressions, annotation_diagnostics)
    }

    fn check_evaluate_publish(
        &mut self,
        id: &StaticConstantId,
        binding: &telos_ast::ast::LetBinding,
        expected_type: Option<crate::types::id::TypeId>,
        key_expressions: Vec<Arc<crate::static_constant::CheckedStaticExpression>>,
        annotation_diagnostics: Vec<crate::diagnostic::SemanticDiagnostic>,
    ) -> StaticDemandOutcome<Arc<StaticConstantProduct>> {
        let expected = match expected_type {
            Some(ty) => crate::checker::expected::ExpectedType::proper_from(ty, crate::checker::expected::ExpectationOrigin::DeclarationContract),
            None => crate::checker::expected::ExpectedType::None,
        };
        self.check_evaluate_publish_with_expected(id, binding, expected, key_expressions, annotation_diagnostics)
    }

    fn check_evaluate_publish_with_expected(
        &mut self,
        id: &StaticConstantId,
        binding: &telos_ast::ast::LetBinding,
        expected: crate::checker::expected::ExpectedType,
        key_expressions: Vec<Arc<crate::static_constant::CheckedStaticExpression>>,
        annotation_diagnostics: Vec<crate::diagnostic::SemanticDiagnostic>,
    ) -> StaticDemandOutcome<Arc<StaticConstantProduct>> {
        let Some(catalog) = self.catalogs.get(id.module()).cloned() else {
            return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
        };
        let Some(initializer) = binding.value.as_ref() else {
            return StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
        };
        let binding_states = crate::session::static_constant_binding_states(&catalog, &BTreeMap::new(), Some((self.constants, self.values)));
        let expression_check = {
            let intrinsics = self.intrinsics;
            let mut context = demand_checking_context(
                &mut *self.store,
                self.hierarchy,
                self.resolver,
                self.declarations,
                self.dispatch,
                self.topology,
                self.field_signatures,
                self.data_semantics,
                self.enum_semantics,
                self.associated_families,
                self.deferred_static_definitions,
                id.module(),
                self.budget,
                self.cancel,
            );
            context.current_static_body_owner = Some(crate::static_definition::StaticBodyId(crate::identity::DeclarationId::new(
                id.module().clone(),
                id.symbol().name.clone(),
            )));
            let diagnostic_start = context.diagnostics.len();
            let expected = if let Some(annotation) = binding
                .annotation
                .as_ref()
                .filter(|annotation| crate::checker::annotation_elaboration::annotation_contains_inference_hole(annotation))
            {
                let (elaboration, _) = context.elaborate_type_annotation(self.resolver, annotation);
                match elaboration {
                    Some(crate::checker::annotation_elaboration::AnnotationElaboration::Inference { context: inf_ctx, term, .. }) => {
                        crate::checker::expected::ExpectedType::inference_from(inf_ctx, term, crate::checker::expected::ExpectationOrigin::DeclarationContract)
                    }
                    Some(crate::checker::annotation_elaboration::AnnotationElaboration::Canonical(ty)) => {
                        crate::checker::expected::ExpectedType::proper_from(ty, crate::checker::expected::ExpectationOrigin::DeclarationContract)
                    }
                    None => crate::checker::expected::ExpectedType::None,
                }
            } else {
                expected
            };
            crate::checker::static_body::check_static_expression_with_expected_and_diagnostic_start(
                context,
                initializer,
                expected,
                &catalog,
                &binding_states,
                intrinsics,
                diagnostic_start,
            )
        };
        let expression = match expression_check {
            crate::checker::static_body::StaticExpressionCheckOutcome::Ready(checked)
            | crate::checker::static_body::StaticExpressionCheckOutcome::Invalid(checked) => checked,
            crate::checker::static_body::StaticExpressionCheckOutcome::Awaiting(demands) => {
                return StaticDemandOutcome::Awaiting(demands);
            }
        };
        let expected_type = expression.result_type;
        let input_fingerprint =
            crate::db::fingerprint::static_constant_input_fingerprint(id, initializer, binding.annotation.as_ref(), expected_type, self.store);
        let checked = crate::static_constant::CheckedStaticConstantInitializer {
            id: id.clone(),
            declaration_range: binding.range,
            initializer_range: initializer.range(),
            expression,
            record_key_static_constant_reads: Arc::from([]),
            input_fingerprint,
        };
        let mut checked = checked;
        if !annotation_diagnostics.is_empty() {
            let mut diagnostics = checked.diagnostics.to_vec();
            for diagnostic in annotation_diagnostics {
                if !diagnostics.contains(&diagnostic) {
                    diagnostics.push(diagnostic);
                }
            }
            checked.expression.diagnostics = Arc::from(diagnostics.into_boxed_slice());
        }
        if !key_expressions.is_empty() {
            let mut dependencies = checked.dependencies.to_vec();
            let mut reads = checked.static_constant_reads.to_vec();
            let mut record_key_reads = Vec::new();
            for key_expression in key_expressions {
                dependencies.extend(key_expression.dependencies.iter().cloned());
                reads.extend(key_expression.static_constant_reads.iter().cloned());
                record_key_reads.extend(key_expression.static_constant_reads.iter().cloned());
            }
            dependencies.sort();
            dependencies.dedup();
            reads.sort();
            reads.dedup();
            record_key_reads.sort();
            record_key_reads.dedup();
            checked.expression.dependencies = Arc::from(dependencies.into_boxed_slice());
            checked.expression.static_constant_reads = Arc::from(reads.into_boxed_slice());
            checked.record_key_static_constant_reads = Arc::from(record_key_reads.into_boxed_slice());
        }
        let checked = Arc::new(checked);
        for symbol in checked.static_constant_reads.iter() {
            let dependency = StaticConstantId(symbol.clone());
            if dependency == *id {
                return self.recursive_cycle_outcome(id).into();
            }
            match self.force(&dependency) {
                StaticDemandOutcome::Ready(_) => {}
                StaticDemandOutcome::Awaiting(demands) => return StaticDemandOutcome::Awaiting(demands),
                StaticDemandOutcome::Blocked(reason) => return StaticDemandOutcome::Blocked(reason),
                StaticDemandOutcome::Cancelled => return StaticDemandOutcome::Cancelled,
                StaticDemandOutcome::BudgetExceeded(report) => return StaticDemandOutcome::BudgetExceeded(report),
                StaticDemandOutcome::Failed(error) => return StaticDemandOutcome::Failed(error),
            }
        }

        let (prepared_definitions, programs, frontier) = match self.prepare_source_execution(&checked.expression) {
            Ok(value) => value,
            Err(outcome) => return outcome,
        };
        for dependency in frontier.constant_reads.iter().cloned().map(StaticConstantId) {
            match self.force(&dependency) {
                StaticDemandOutcome::Ready(_) => {}
                StaticDemandOutcome::Awaiting(demands) => return StaticDemandOutcome::Awaiting(demands),
                StaticDemandOutcome::Blocked(reason) => return StaticDemandOutcome::Blocked(reason),
                StaticDemandOutcome::Cancelled => return StaticDemandOutcome::Cancelled,
                StaticDemandOutcome::BudgetExceeded(report) => return StaticDemandOutcome::BudgetExceeded(report),
                StaticDemandOutcome::Failed(error) => return StaticDemandOutcome::Failed(error),
            }
        }
        if let Some(product) = self.constants.get(id)
            && matches!(product.outcome, crate::static_eval::StaticEvalOutcome::Recursive(_))
            && self.db.is_current(&QueryKey::StaticConstant(id.clone()))
        {
            return StaticDemandOutcome::Ready(product.clone());
        }
        let mut checked = checked;
        let execution_dependencies = frontier.bodies.clone();
        crate::static_callable::merge_execution_frontier(Arc::make_mut(&mut checked), frontier);

        let (outcome, residuals) = {
            let mut budget = self.budget;
            let lookup_definition = |callable: &CallableId| self.callable_definitions.get(callable);
            let authorized = |caller: &ModuleId, callee: &CallableId| {
                caller.project == callee.module().project
                    || crate::const_native::ConstNativeRegistry::canonical().operation(callee).is_some()
                    || self
                        .callable_signatures
                        .get(callee)
                        .is_some_and(|signature| signature.static_call_contract == crate::signature::StaticCallContract::DeclaredConst)
            };
            let mut evaluator = crate::static_eval::StaticEvaluator::for_constant(&checked, self.values, &mut budget, self.cancel)
                .with_static_constants(self.constants)
                .with_static_definitions(prepared_definitions.as_ref().unwrap_or(self.definitions))
                .with_callable_programs(&programs)
                .with_callable_definitions(&lookup_definition)
                .with_static_call_authority(id.module(), &authorized)
                .with_hierarchy(self.hierarchy)
                .with_declarations(self.declarations)
                .with_semantic_tables_mut(self.store, self.data_semantics, self.enum_semantics);
            let outcome = evaluator.evaluate();
            let residuals = if matches!(outcome, crate::static_eval::StaticEvalOutcome::Symbolic(_)) {
                evaluator.take_residuals().map(Arc::new)
            } else {
                None
            };
            (outcome, residuals)
        };
        let value = match &outcome {
            crate::static_eval::StaticEvalOutcome::Reduced(value) => Some(*value),
            _ => None,
        };
        let outcome_diagnostics = crate::session::static_constant_outcome_diagnostics(&checked, id.module(), &outcome);
        let product = Arc::new(StaticConstantProduct {
            id: id.clone(),
            declaration_range: binding.range,
            initializer_range: initializer.range(),
            checked: Some(checked.clone()),
            authority: Some(crate::static_constant::StaticConstantAuthority::from_checked(&checked)),
            outcome,
            residuals,
            value,
            lkg_value: value,
            diagnostics: outcome_diagnostics,
            imported: None,
        });
        let inputs = FormalQueryInputs {
            module_behaviors: None,
            static_values: self.values,
            imported_static_constants: self.imported_static_constants,
            sources: self.sources,
            source_resolution_input: self.source_resolution_input,
            linked_component_product: self.linked_component_product,
            linked: self.linked,
            topology: self.topology,
            import_products: self.import_products,
            hierarchy: self.hierarchy,
            base_resolver: self.resolver,
            declarations: self.declarations,
            type_aliases: self.type_aliases,
            field_signatures: Some(self.field_signatures),
            field_lifecycle: None,
            constructor_initializations: None,
            callable_signatures: Some(self.callable_signatures),
            data_semantics: Some(self.data_semantics),
            enum_semantics: Some(self.enum_semantics),
            associated_families: Some(self.associated_families),
            type_member_declarations: None,
            conformance_semantics: None,
            module_values: None,
            semantic_linked: None,
        };
        let published = match crate::db::query::query_static_constant_with_execution_dependencies(
            self.db,
            product,
            self.values,
            &inputs,
            self.store,
            &execution_dependencies,
        ) {
            QueryOutcome::Ready(product) => product,
            QueryOutcome::Blocked(reason) => return StaticDemandOutcome::Blocked(reason),
            QueryOutcome::Cancelled => return StaticDemandOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => return StaticDemandOutcome::BudgetExceeded(report),
            QueryOutcome::Failed(error) => return StaticDemandOutcome::Failed(error),
        };
        self.constants.insert(published.clone());
        StaticDemandOutcome::Ready(published)
    }

    /// Acquire one mixed graph of exact source owners. Acquisition and bulk
    /// reachability share edge extraction; neither re-resolves application names.
    fn prepare_source_execution(
        &mut self,
        checked: &CheckedStaticExpression,
    ) -> Result<
        (
            Option<StaticDefinitionTable>,
            crate::static_callable::StaticCallableProgramTable,
            crate::static_callable::StaticExecutionFrontier,
        ),
        StaticDemandOutcome<Arc<StaticConstantProduct>>,
    > {
        use crate::static_callable::{StaticExecutionFrontier, StaticExecutionOwner};
        let roots = crate::static_callable::static_expression_execution_edges(checked);
        if roots.has_assumed_calls() {
            return Err(StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency));
        }
        let mut pending = roots.owners(&|_| Vec::new());
        let mut visited = BTreeSet::new();
        let mut frontier = StaticExecutionFrontier::default();
        let mut definitions = None;
        let mut programs = crate::static_callable::StaticCallableProgramTable::default();
        let mut budget = self.budget;
        while let Some(owner) = pending.pop_first() {
            if self.cancel.is_cancelled() {
                return Err(StaticDemandOutcome::Cancelled);
            }
            if !visited.insert(owner.clone()) {
                continue;
            }
            budget.charge_step().map_err(StaticDemandOutcome::BudgetExceeded)?;
            let edges = match &owner {
                StaticExecutionOwner::Definition(id) => {
                    let product = self.acquire_source_static_definition(id)?;
                    let edges = crate::static_callable::static_definition_execution_edges(&product);
                    // Imported definitions already belong to the immutable
                    // parent. Only source-owned prepared bodies need an
                    // overlay; reinserting a parent owner is invalid.
                    if !self.definitions.get(id).is_some_and(|existing| Arc::ptr_eq(existing, &product)) {
                        definitions.get_or_insert_with(|| self.definitions.clone()).insert(product);
                    }
                    edges
                }
                StaticExecutionOwner::Callable(id) => {
                    let Some(lowering) = self.acquire_source_callable(id)? else { continue };
                    let edges = crate::static_callable::static_callable_execution_edges(&lowering);
                    programs.insert(id.clone(), lowering);
                    edges
                }
            };
            if edges.has_assumed_calls() {
                return Err(StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency));
            }
            pending.extend(edges.owners(&|_| Vec::new()).into_iter().filter(|owner| !visited.contains(owner)));
            frontier.record(owner, edges.constant_reads);
        }
        Ok((definitions, programs, frontier))
    }

    fn acquire_source_static_definition(
        &mut self,
        id: &crate::identity::DeclarationId,
    ) -> Result<Arc<crate::static_definition::StaticDefinitionProduct>, StaticDemandOutcome<Arc<StaticConstantProduct>>> {
        use crate::static_definition::StaticBodyId;
        use crate::types::outcome::BlockReason;
        let key = QueryKey::StaticDefinition(id.clone());
        let Some(product) = self.definitions.get(id).cloned() else {
            return Err(StaticDemandOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(key))));
        };
        if let Some(imported) = self.imported_static_definitions.and_then(|table| table.get(id)) {
            // The immutable table comes from the validated receiving image
            // or external generation, not a source-backed analysis cache.
            // The composed table and resolver must expose that same owner
            // for evaluation and subsequent dependency publication.
            let resolved = self.resolver.resolve_static_definition(id);
            if !matches_immutable_definition(id, imported, &product, resolved.as_ref()) {
                return Err(StaticDemandOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(key))));
            }
            return Ok(Arc::clone(imported));
        }
        if !self.sources.contains_key(&id.module) {
            // No immutable imported program and no source owner: never
            // synthesize or re-open a body in an attempt to satisfy demand.
            return Err(StaticDemandOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(key))));
        }
        let binding_key = QueryKey::ModuleStaticBindings(id.module.clone());
        if !self.db.validate_ready(&binding_key) {
            return Err(StaticDemandOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(binding_key))));
        }
        let Some(bindings) = self.db.product(&binding_key).and_then(|p| p.as_module_static_bindings()).cloned() else {
            return Err(StaticDemandOutcome::Blocked(BlockReason::UnavailableSemanticOwner(Box::new(binding_key))));
        };
        let fingerprint = crate::db::fingerprint::checked_static_body_source_input_fingerprint(
            &product.definition,
            Some(bindings.product_fingerprint(self.store)),
            self.store,
        );
        let body_id = StaticBodyId(id.clone());
        let body = if let Some(cached) = crate::db::query::cached_checked_static_body(self.db, &body_id, fingerprint) {
            cached
        } else {
            let mut parameters = std::collections::HashMap::new();
            for parameter in product.definition.signature.parameters.iter() {
                if let Some(type_parameter) = parameter.type_parameter_id {
                    parameters.insert(
                        parameter.name.clone(),
                        crate::types::annotation::type_level_binding_for_parameter(self.store, type_parameter),
                    );
                }
            }
            let scoped = crate::types::annotation::ScopedTypeResolver {
                parent: self.resolver,
                type_parameters: parameters,
            };
            let mut context = demand_checking_context(
                self.store,
                self.hierarchy,
                &scoped,
                self.declarations,
                self.dispatch,
                self.topology,
                self.field_signatures,
                self.data_semantics,
                self.enum_semantics,
                self.associated_families,
                self.deferred_static_definitions,
                &id.module,
                self.budget,
                self.cancel,
            );
            context.attach_callable_signatures(self.callable_signatures);
            let checked = Arc::new(crate::checker::static_body::analyze_static_body_with_module_bindings(
                context,
                &product.definition,
                &bindings,
                self.intrinsics,
            ));
            let inputs = FormalQueryInputs {
                module_behaviors: None,
                static_values: self.values,
                imported_static_constants: self.imported_static_constants,
                sources: self.sources,
                source_resolution_input: self.source_resolution_input,
                linked_component_product: self.linked_component_product,
                linked: self.linked,
                topology: self.topology,
                import_products: self.import_products,
                hierarchy: self.hierarchy,
                base_resolver: self.resolver,
                declarations: self.declarations,
                type_aliases: self.type_aliases,
                field_signatures: Some(self.field_signatures),
                field_lifecycle: None,
                constructor_initializations: None,
                callable_signatures: Some(self.callable_signatures),
                data_semantics: Some(self.data_semantics),
                enum_semantics: Some(self.enum_semantics),
                associated_families: Some(self.associated_families),
                type_member_declarations: None,
                conformance_semantics: None,
                module_values: None,
                semantic_linked: None,
            };
            match crate::db::query::query_checked_static_body(self.db, checked, &inputs, self.store) {
                QueryOutcome::Ready(body) => body,
                QueryOutcome::Blocked(reason) => return Err(StaticDemandOutcome::Blocked(reason)),
                QueryOutcome::Cancelled => return Err(StaticDemandOutcome::Cancelled),
                QueryOutcome::BudgetExceeded(report) => return Err(StaticDemandOutcome::BudgetExceeded(report)),
                QueryOutcome::Failed(error) => return Err(StaticDemandOutcome::Failed(error)),
            }
        };
        let mut entry = (*product).clone();
        entry.checked_body = Some(body);
        Ok(Arc::new(entry))
    }

    fn acquire_source_callable(
        &mut self,
        callable: &CallableId,
    ) -> Result<Option<crate::static_callable::StaticCallableLowering>, StaticDemandOutcome<Arc<StaticConstantProduct>>> {
        if crate::const_native::ConstNativeRegistry::canonical().operation(callable).is_some()
            || self.callable_definitions.get(callable).is_some_and(|definition| {
                matches!(
                    definition.body_provenance,
                    crate::impls::CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { .. }
                )
            })
        {
            return Ok(None);
        }
        let key = QueryKey::CallableBody(callable.clone());
        // External callable execution needs its own executable dependency
        // authority; requesting a source body for an imported owner cannot
        // satisfy that obligation.
        let Some(source) = self.sources.get(callable.module()) else {
            return Err(StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::UnavailableSemanticOwner(
                Box::new(key),
            )));
        };
        if !self.db.is_current(&key) {
            return Err(StaticDemandOutcome::Awaiting(BTreeSet::from([key])));
        }
        let Some(analysis) = self.db.product(&key).and_then(|product| product.as_callable_body()).cloned() else {
            return Err(StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::UnavailableSemanticOwner(
                Box::new(key),
            )));
        };
        if !analysis.status.is_complete() {
            return Err(StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::UnavailableSemanticOwner(
                Box::new(key),
            )));
        }
        let index = crate::static_callable::index_callable_bodies(&source.program.statements);
        let Some(syntax) = index.get(&(analysis.body_range.start, analysis.body_range.end)).copied() else {
            return Err(StaticDemandOutcome::Blocked(crate::types::outcome::BlockReason::UnavailableSemanticOwner(
                Box::new(key),
            )));
        };
        let is_constant = |symbol: &telos_modules::linker::SymbolId| {
            self.catalogs.get(&symbol.module).is_some_and(|catalog| {
                catalog
                    .get(symbol)
                    .is_some_and(|seed| seed.phase == crate::module_bindings::ModuleBindingPhase::StaticConstant)
            }) || self.constants.get_by_symbol(symbol).is_some()
        };
        let is_static_algebraic = |declaration: &crate::identity::DeclarationId| {
            self.declarations
                .algebraic_static_capability(declaration)
                .is_some_and(crate::algebraic_semantics::AlgebraicStaticCapability::is_static_capable)
        };
        let lowering = crate::static_callable::lower_callable(&analysis, syntax, &is_constant, &is_static_algebraic, self.values);
        Ok(Some(lowering))
    }

    fn recursive_cycle_outcome(&mut self, id: &StaticConstantId) -> QueryOutcome<Arc<StaticConstantProduct>> {
        let Some(start) = self.active_constants.iter().position(|active| active == id) else {
            return QueryOutcome::Failed(format!("recursive constant owner is not active: {id:?}"));
        };
        let cycle = self.active_constants[start..].iter().cloned().collect::<BTreeSet<_>>();
        match self.publish_recursive_cycle(&cycle) {
            QueryOutcome::Ready(()) => self
                .constants
                .get(id)
                .cloned()
                .map_or_else(|| QueryOutcome::Failed(format!("recursive constant cycle omitted {id:?}")), QueryOutcome::Ready),
            QueryOutcome::Blocked(reason) => QueryOutcome::Blocked(reason),
            QueryOutcome::Cancelled => QueryOutcome::Cancelled,
            QueryOutcome::BudgetExceeded(report) => QueryOutcome::BudgetExceeded(report),
            QueryOutcome::Failed(error) => QueryOutcome::Failed(error),
        }
    }

    fn publish_recursive_cycle(&mut self, cycle: &BTreeSet<StaticConstantId>) -> QueryOutcome<()> {
        for id in cycle {
            if self
                .constants
                .get(id)
                .is_some_and(|product| matches!(product.outcome, crate::static_eval::StaticEvalOutcome::Recursive(_)))
            {
                continue;
            }
            let Some(catalog) = self.catalogs.get(id.module()).cloned() else {
                return QueryOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
            };
            let Some(seed) = catalog.get(id.symbol()).cloned() else {
                return QueryOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
            };
            let Some(source) = self.sources.get(id.module()).cloned() else {
                return QueryOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
            };
            let Some(binding) = find_constant_declaration(&source.program, id.symbol(), seed.declaration_range, seed.initializer_range) else {
                return QueryOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
            };
            let Some(initializer) = binding.value.as_ref() else {
                return QueryOutcome::Blocked(crate::types::outcome::BlockReason::SuppressedDependency);
            };
            let checked = {
                let intrinsics = self.intrinsics;
                let context = demand_checking_context(
                    &mut *self.store,
                    self.hierarchy,
                    self.resolver,
                    self.declarations,
                    self.dispatch,
                    self.topology,
                    self.field_signatures,
                    self.data_semantics,
                    self.enum_semantics,
                    self.associated_families,
                    self.deferred_static_definitions,
                    id.module(),
                    self.budget,
                    self.cancel,
                );
                crate::checker::static_body::analyze_static_constant_initializer(
                    context,
                    id,
                    seed.declaration_range,
                    seed.initializer_range.unwrap_or_else(|| initializer.range()),
                    initializer,
                    binding.annotation.as_ref(),
                    None,
                    &catalog,
                    &crate::session::static_constant_binding_states(&catalog, &BTreeMap::new(), None),
                    intrinsics,
                )
            };
            let mut diagnostics = checked.diagnostics.to_vec();
            diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
                id.module().clone(),
                crate::diagnostic::DiagnosticCode::StaticConstantCycle,
                format!("static constant `{}` participates in a cycle through computed Record-key demand", id.name()),
                seed.declaration_range,
            ));
            let checked = Arc::new(checked);
            let authority = crate::static_constant::StaticConstantAuthority::from_checked(&checked);
            let product = Arc::new(StaticConstantProduct {
                id: id.clone(),
                declaration_range: seed.declaration_range,
                initializer_range: seed.initializer_range.unwrap_or_else(|| initializer.range()),
                checked: Some(checked),
                authority: Some(authority),
                outcome: crate::static_eval::StaticEvalOutcome::Recursive(crate::static_eval::StaticCycle::empty()),
                residuals: None,
                value: None,
                lkg_value: None,
                diagnostics: Arc::from(diagnostics.into_boxed_slice()),
                imported: None,
            });
            let inputs = FormalQueryInputs {
                module_behaviors: None,
                static_values: self.values,
                imported_static_constants: self.imported_static_constants,
                sources: self.sources,
                source_resolution_input: self.source_resolution_input,
                linked_component_product: self.linked_component_product,
                linked: self.linked,
                topology: self.topology,
                import_products: self.import_products,
                hierarchy: self.hierarchy,
                base_resolver: self.resolver,
                declarations: self.declarations,
                type_aliases: self.type_aliases,
                field_signatures: Some(self.field_signatures),
                field_lifecycle: None,
                constructor_initializations: None,
                callable_signatures: Some(self.callable_signatures),
                data_semantics: Some(self.data_semantics),
                enum_semantics: Some(self.enum_semantics),
                associated_families: Some(self.associated_families),
                type_member_declarations: None,
                conformance_semantics: None,
                module_values: None,
                semantic_linked: None,
            };
            let published = match crate::db::query::query_static_constant(self.db, product, self.values, &inputs, self.store) {
                QueryOutcome::Ready(product) => product,
                QueryOutcome::Blocked(reason) => return QueryOutcome::Blocked(reason),
                QueryOutcome::Cancelled => return QueryOutcome::Cancelled,
                QueryOutcome::BudgetExceeded(report) => return QueryOutcome::BudgetExceeded(report),
                QueryOutcome::Failed(error) => return QueryOutcome::Failed(error),
            };
            self.constants.insert(published);
        }
        QueryOutcome::Ready(())
    }
}

/// The imported table is the immutable authority supplied by the session.
/// The composed table and resolver must expose that exact product; matching
/// names or structurally equal copies do not prove immutable ownership.
fn matches_immutable_definition(
    id: &crate::identity::DeclarationId,
    imported: &Arc<crate::static_definition::StaticDefinitionProduct>,
    composed: &Arc<crate::static_definition::StaticDefinitionProduct>,
    resolved: Option<&Arc<crate::static_definition::StaticDefinitionProduct>>,
) -> bool {
    imported.definition.id == *id
        && imported.checked_body.is_none()
        && Arc::ptr_eq(imported, composed)
        && resolved.is_some_and(|resolved| Arc::ptr_eq(resolved, imported))
        && imported.canonical_program.as_ref().is_some_and(|program| {
            program.owner.0 == *id
                && matches!(&imported.definition.body,
                    crate::static_definition::StaticDefinitionBodyRepr::Operational(body)
                        if Arc::ptr_eq(body, program))
        })
}

fn demand_checking_context<'a>(
    store: &'a mut TypeStore,
    hierarchy: &'a dyn TypeHierarchy,
    resolver: &'a dyn TypeResolver,
    declarations: &'a DeclarationTypeTable,
    dispatch: &'a SurfaceDispatchResolver,
    topology: &'a ModuleTopology,
    field_signatures: &'a FieldSignatureTable,
    data_semantics: &'a crate::data_semantics::DataSemanticTable,
    enum_semantics: &'a crate::enum_semantics::EnumSemanticTable,
    associated_families: &'a crate::associated::AssociatedFamilyTable,
    deferred_static_definitions: &'a BTreeSet<crate::identity::DeclarationId>,
    module: &ModuleId,
    budget: QueryBudget,
    cancel: &CancellationToken,
) -> CheckingContext<'a> {
    let mut context = CheckingContext::new_with_dispatch_ref_and_control(
        store,
        hierarchy,
        resolver,
        declarations,
        dispatch,
        module.clone(),
        crate::checker::context::CheckerControl::new(budget, cancel),
    );
    context.set_caller_package(topology.owning_package(module));
    context.set_access_topology(topology);
    context.attach_field_signatures(field_signatures);
    context.attach_data_semantics(data_semantics);
    context.attach_enum_semantics(enum_semantics);
    context.attach_associated_families(associated_families);
    for declaration in deferred_static_definitions {
        context.resolver.track_deferred_static_definition(declaration.clone());
    }
    context.phase = crate::checker::context::EvaluationPhase::Static;
    context
}

#[cfg(test)]
mod imported_definition_tests {
    use super::*;
    use crate::identity::DeclarationId;
    use crate::static_definition::{
        CanonicalStaticProgram, OperationalNode, StaticBodyId, StaticDefinition, StaticDefinitionBodyRepr, StaticDefinitionProduct, StaticDefinitionSignature,
    };
    use crate::static_domain::StaticValueDomain;
    use crate::types::id::KindId;

    fn definition(id: &DeclarationId, program_owner: DeclarationId) -> Arc<StaticDefinitionProduct> {
        let domain = StaticValueDomain::Kind(KindId::TYPE);
        let program = Arc::new(CanonicalStaticProgram {
            owner: StaticBodyId(program_owner),
            parameter_count: 0,
            local_count: 0,
            root: OperationalNode::TypeForm(TypeStore::new().unit()),
            applications: Arc::new([]),
            patterns: Arc::new([]),
            local_proof_graph: Arc::default(),
            kinded_parameters: Arc::new([]),
            static_constant_reads: Arc::new([]),
            dependencies: Arc::new([]),
            result: domain,
            input_fingerprint: InputFingerprint::ZERO,
            module_binding_fingerprint: None,
        });
        Arc::new(StaticDefinitionProduct {
            definition: Arc::new(StaticDefinition {
                id: id.clone(),
                signature: StaticDefinitionSignature {
                    parameters: Box::new([]),
                    result_domain: domain,
                    generic_signature: None,
                    where_clause: None,
                },
                body: StaticDefinitionBodyRepr::Operational(Arc::clone(&program)),
                source_range: Default::default(),
            }),
            diagnostics: Arc::new([]),
            alias_info: None,
            canonical_program: Some(program),
            checked_body: None,
        })
    }

    #[test]
    fn immutable_static_definition_requires_exact_operational_owner() {
        let owner = DeclarationId::new(ModuleId::universe_root(), "Imported".into());
        let other = DeclarationId::new(ModuleId::universe_root(), "Other".into());
        let imported = definition(&owner, owner.clone());
        let mut base = StaticDefinitionTable::new();
        base.insert(Arc::clone(&imported));
        let composed = StaticDefinitionTable::with_parent(Arc::new(base));
        let exact = composed.get(&owner).unwrap();
        assert!(matches_immutable_definition(&owner, &imported, exact, Some(exact)));
        assert_eq!(composed.local_len(), 0);
        let copied = Arc::new((*imported).clone());
        assert!(!matches_immutable_definition(&owner, &imported, &copied, Some(exact)));
        assert!(!matches_immutable_definition(&owner, &imported, exact, Some(&copied)));
        assert!(!matches_immutable_definition(&owner, &imported, exact, None));
        assert!(!matches_immutable_definition(&other, &imported, exact, Some(exact)));
        let wrong_owner = definition(&owner, other);
        assert!(!matches_immutable_definition(&owner, &wrong_owner, &wrong_owner, Some(&wrong_owner)));
        let mut missing = (*imported).clone();
        missing.canonical_program = None;
        let missing = Arc::new(missing);
        assert!(!matches_immutable_definition(&owner, &missing, &missing, Some(&missing)));
        let mut split = (*imported).clone();
        split.canonical_program = Some(Arc::new((**imported.canonical_program.as_ref().unwrap()).clone()));
        let split = Arc::new(split);
        assert!(!matches_immutable_definition(&owner, &split, &split, Some(&split)));
    }
}
