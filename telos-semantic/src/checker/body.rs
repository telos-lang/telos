//! Full callable body type checking and CallableAnalysis generation (Spec 04.5 / Wave 5).

use crate::checker::analysis::{AnalysisStatus, CallableAnalysis, CallableAnalysisStatus, NormalReturnFact};
use crate::checker::causal::CausalInvalidity;
use crate::checker::context::{CallableReturnContract, CheckerControl, CheckingContext};
use crate::checker::flow::graph::FlowGraph;
use crate::checker::statement::check_statement;
use crate::db::budget::{CancellationToken, QueryBudget};
use crate::declarations::DeclarationTypeTable;
use crate::identity::{CallableId, ModuleId};
use crate::types::annotation::{ScopedTypeResolver, TypeResolver, type_level_binding_for_parameter};
use crate::types::evidence::DynamicReason;
use crate::types::outcome::RelationOutcome;
use crate::types::parameter::GenericSignature;
use crate::types::relation::TypeHierarchy;
use crate::types::store::TypeStore;
use std::sync::Arc;
use telos_ast::ast::Statement;
use telos_common::range::SourceRange;

#[allow(deprecated)]
fn stmt_range(stmt: &Statement) -> SourceRange {
    match stmt {
        Statement::Function(function) => function.fn_range,
        Statement::Class(c) => c.range,
        Statement::Data(d) => d.range,
        Statement::Trait(t) => t.range,
        Statement::Protocol(p) => p.range,
        Statement::TypeDefinition(t) => t.range,
        Statement::TypeAlias(t) => t.range,
        Statement::Let(l) => l.range,
        Statement::Return(r) => r.range,
        Statement::Expr { range, .. } => *range,
        Statement::For(f) => f.range,
        Statement::Break { range } => *range,
        Statement::Continue { range } => *range,
        Statement::Throw { range, .. } => *range,
        Statement::Export(e) => e.range,
        Statement::Impl(i) => i.range,
    }
}

use crate::dispatch::SurfaceDispatchResolver;

/// Context holding canonical published semantic inputs for callable body checking.
pub struct BodyAnalysisContext<'a> {
    pub store: &'a mut TypeStore,
    pub hierarchy: &'a dyn TypeHierarchy,
    pub resolver: &'a dyn TypeResolver,
    pub declarations: &'a DeclarationTypeTable,
    pub dispatch: &'a SurfaceDispatchResolver,
    pub trait_surface: Option<&'a crate::traits::TraitSurface>,
    pub conformance_semantics: Option<&'a crate::trait_dispatch::ConformanceSemanticView<'a>>,
    pub observation_db: Option<&'a crate::db::SemanticDb>,
    pub module: ModuleId,
    pub caller_package: Option<ModuleId>,
    pub access_topology: Option<&'a telos_modules::topology::ModuleTopology>,
    pub module_values: Option<crate::module_bindings::ModuleValueEnvironment<'a>>,
    pub linked_module: Option<&'a telos_modules::linker::LinkedModule>,
    pub semantic_linked_module: Option<&'a telos_modules::linker::SemanticLinkedModule>,
}

/// Inputs specific to one callable-body analysis.
pub struct CallableBodyRequest<'a> {
    pub callable: CallableId,
    pub body: &'a [Statement],
    pub body_range: SourceRange,
    /// Explicit owner generic metadata for non-nominal callable owners.
    ///
    /// When absent, nominal instance callables retain the historical lookup
    /// through `DeclarationTypeTable`. When present, this is the sole source
    /// for owner binders in the body lexical scope.
    pub owner_generic_signature: Option<&'a GenericSignature>,
    /// Explicit receiver type for non-nominal callable owners such as
    /// conformance-local witnesses.
    pub receiver_value_override: Option<crate::types::id::TypeId>,
    /// Source-relative type for type-level `Self`; it does not alter the
    /// runtime lowercase `self` value.
    pub instance_self_override: Option<crate::types::id::TypeId>,
    pub declared_contract: Option<(&'a CallableId, &'a crate::signature::CallableDeclarationContract)>,
    pub budget: QueryBudget,
    pub cancel: &'a CancellationToken,
    pub field_signatures: Option<&'a crate::signature::FieldSignatureTable>,
    pub field_lifecycle: Option<&'a crate::checker::field_lifecycle::FieldLifecycleTable>,
    pub constructor_initializations: Option<&'a crate::signature::ConstructorInitializationTable>,
    pub callable_signatures: Option<&'a crate::signature::CallableSignatureTable>,
    pub enum_semantics: Option<&'a crate::enum_semantics::EnumSemanticTable>,
    pub data_semantics: Option<&'a crate::data_semantics::DataSemanticTable>,
    pub associated_families: Option<&'a crate::associated::AssociatedFamilyTable>,
    pub conformance_semantics: Option<&'a crate::trait_dispatch::ConformanceSemanticView<'a>>,
}

/// Source-preserving body content for semantic callable indexing.
#[derive(Clone, Copy, Debug)]
pub enum CallableBodyContent<'a> {
    /// A block body containing source statements.
    Block(&'a [Statement]),
    /// An expression body retained as its source AST node.
    Expression(&'a telos_ast::ast::Expr),
}

/// Analyzed callable body paired with the exact DB observations captured at consumption time
/// and any exact operational terminal sidecar.
pub(crate) struct ObservedCallableAnalysis {
    pub analysis: CallableAnalysis,
    pub observations: std::collections::BTreeMap<crate::db::key::QueryKey, crate::db::ProductFingerprint>,
    /// Exact owner products selected by the body but unavailable in its
    /// resolver view. Query owners service these before retrying publication.
    pub pending_query_demands: std::collections::BTreeSet<crate::db::key::QueryKey>,
    pub control: crate::checker::analysis::AnalysisControlTerminal,
    pub remaining_budget: QueryBudget,
}

/// Merges a return-contract relation status into an expression's existing status,
/// preserving higher-precedence invalidity (`Invalid`) over downstream `Blocked`
/// or `DynamicBoundary` outcomes from the return-assignability check.
pub(crate) fn merge_return_relation_status(
    ctx: &mut CheckingContext<'_>,
    current: &mut AnalysisStatus,
    causal_invalidity: &mut CausalInvalidity,
    relation: &crate::checker::context::RelationApplication,
) {
    if let Some(cause) = relation.cause {
        let invalid = AnalysisStatus::Invalid(cause);
        if current.is_ready() || invalid.precedence() > current.precedence() {
            *current = invalid;
        }
        *causal_invalidity = causal_invalidity.join(CausalInvalidity::One(cause));
        return;
    }
    let candidate = match &relation.outcome {
        RelationOutcome::Blocked(reason) => AnalysisStatus::Blocked(reason.clone()),
        RelationOutcome::Cancelled => AnalysisStatus::Cancelled,
        RelationOutcome::BudgetExceeded(report) => AnalysisStatus::BudgetExceeded(report.clone()),
        RelationOutcome::InternalFailure(message) => AnalysisStatus::InternalFailure(ctx.publish_analysis_incident(message)),
        RelationOutcome::DynamicBoundary(_) if matches!(current, AnalysisStatus::DynamicBoundary(_)) => current.clone(),
        RelationOutcome::DynamicBoundary(_) => AnalysisStatus::DynamicBoundary(DynamicReason::RuntimeReflection),
        _ => return,
    };
    if current.is_ready() || candidate.precedence() > current.precedence() {
        *current = candidate;
    }
}

/// Analyzes a single callable body and returns a complete [`CallableAnalysis`].
pub fn analyze_callable_body(context: BodyAnalysisContext<'_>, request: CallableBodyRequest<'_>) -> CallableAnalysis {
    analyze_callable_body_with_attribute_context(context, request, None, None).analysis
}

/// Analyzes a single callable body and returns its [`CallableAnalysis`] plus consumption-time observations.
pub(crate) fn analyze_callable_body_with_observations(context: BodyAnalysisContext<'_>, request: CallableBodyRequest<'_>) -> ObservedCallableAnalysis {
    analyze_callable_body_with_attribute_context(context, request, None, None)
}

/// Analyzes a callable whose syntax body is a source expression.
pub fn analyze_callable_expression_body(
    context: BodyAnalysisContext<'_>,
    request: CallableBodyRequest<'_>,
    expression: &telos_ast::ast::Expr,
) -> CallableAnalysis {
    analyze_callable_body_with_attribute_context(context, request, None, Some(expression)).analysis
}

/// Analyzes an expression-bodied callable and returns its [`CallableAnalysis`] plus consumption-time observations.
pub(crate) fn analyze_callable_expression_body_with_observations(
    context: BodyAnalysisContext<'_>,
    request: CallableBodyRequest<'_>,
    expression: &telos_ast::ast::Expr,
) -> ObservedCallableAnalysis {
    analyze_callable_body_with_attribute_context(context, request, None, Some(expression))
}

/// Analyzes one attribute argument with its executable lexical context.
/// Contract arguments retain the owning receiver and generic binders, while
/// deliberately omitting the callable's value parameters.
pub fn analyze_attribute_argument(
    context: BodyAnalysisContext<'_>,
    request: CallableBodyRequest<'_>,
    attribute_context: crate::attribute_analysis::AttributeAnalysisContext,
) -> CallableAnalysis {
    analyze_callable_body_with_attribute_context(context, request, Some(attribute_context), None).analysis
}

/// Analyzes one attribute argument and returns its [`CallableAnalysis`] plus
/// consumption-time observations and exact operational terminal sidecar.
pub(crate) fn analyze_attribute_argument_with_observations(
    context: BodyAnalysisContext<'_>,
    request: CallableBodyRequest<'_>,
    attribute_context: crate::attribute_analysis::AttributeAnalysisContext,
) -> ObservedCallableAnalysis {
    analyze_callable_body_with_attribute_context(context, request, Some(attribute_context), None)
}

fn analyze_callable_body_with_attribute_context(
    context: BodyAnalysisContext<'_>,
    request: CallableBodyRequest<'_>,
    attribute_context: Option<crate::attribute_analysis::AttributeAnalysisContext>,
    expression_body: Option<&telos_ast::ast::Expr>,
) -> ObservedCallableAnalysis {
    let BodyAnalysisContext {
        store,
        hierarchy,
        resolver,
        declarations,
        dispatch,
        trait_surface,
        conformance_semantics,
        observation_db,
        module,
        caller_package,
        access_topology,
        module_values,
        linked_module,
        semantic_linked_module,
    } = context;
    let CallableBodyRequest {
        callable,
        body,
        body_range,
        owner_generic_signature,
        receiver_value_override,
        instance_self_override,
        declared_contract,
        budget,
        cancel,
        field_signatures,
        field_lifecycle,
        constructor_initializations,
        callable_signatures,
        enum_semantics,
        data_semantics,
        associated_families,
        conformance_semantics: request_conformance_semantics,
    } = request;
    let statements = if expression_body.is_some() { &[][..] } else { body };
    let control = CheckerControl::new(budget, cancel);
    // Body annotations are resolved in the callable's lexical type scope. The
    // canonical signature already owns the parameter identities; expose those
    // identities through the same resolver overlay used while lowering the
    // signature itself. Declaration parameters form the outer scope and
    // callable parameters shadow them (notably for constructors).
    let owner_parameters = owner_generic_signature.map(|signature| signature.parameters.to_vec()).unwrap_or_else(|| {
        if callable.side == crate::identity::DispatchSide::Instance {
            callable
                .try_declaration_owner()
                .and_then(|owner| declarations.generic_signature(owner))
                .map(|signature| signature.parameters.to_vec())
                .unwrap_or_default()
        } else {
            Vec::new()
        }
    });
    let callable_parameters = declared_contract
        .and_then(|(_, contract)| contract.generics.as_ref())
        .map(|signature| signature.parameters.to_vec())
        .unwrap_or_default();
    let impl_domain = match &callable.owner {
        crate::identity::CallableOwnerId::Declaration(decl) => dispatch.get_conditional_members(&crate::impls::InherentImplTarget::Declaration(decl.clone())),
        crate::identity::CallableOwnerId::Variant(var) => dispatch.get_conditional_members(&crate::impls::InherentImplTarget::ExactEnumCase(var.clone())),
        crate::identity::CallableOwnerId::Conformance(_) => None,
    }
    .and_then(|members| members.get_member(callable.side, &callable.selector))
    .map(|member| member.domain.clone());

    let mut type_parameters = std::collections::HashMap::new();
    for parameter in owner_parameters.into_iter().chain(callable_parameters) {
        let name = store.type_parameter(parameter).name.to_string();
        let binding = type_level_binding_for_parameter(store, parameter);
        type_parameters.insert(name, binding);
    }
    if let Some(domain) = &impl_domain {
        if let Some(generics) = &domain.generic_signature {
            for &parameter in generics.parameters.iter() {
                let name = store.type_parameter(parameter).name.to_string();
                let binding = type_level_binding_for_parameter(store, parameter);
                type_parameters.insert(name, binding);
            }
        }
    }
    let scoped_resolver = ScopedTypeResolver {
        parent: resolver,
        type_parameters,
    };
    let empty_surfaces = crate::traits::TraitSurfaceTable::new();
    let trait_surfaces = conformance_semantics
        .or(request_conformance_semantics)
        .map(|v| v.trait_surfaces)
        .unwrap_or(&empty_surfaces);
    let implicit_trait_receiver_env = if callable.side == crate::identity::DispatchSide::Instance
        && let Some(surface) = trait_surface
        && matches!(&callable.owner, crate::identity::CallableOwnerId::Declaration(owner) if owner == &surface.declaration)
    {
        Some(crate::generic_evidence::GenericEvidenceEnvironment::try_for_trait_default(
            surface,
            store,
            trait_surfaces,
        ))
    } else {
        None
    };
    let mut ctx = CheckingContext::new_with_dispatch_ref_and_control(store, hierarchy, &scoped_resolver, declarations, dispatch, module.clone(), control);
    if let Some(package) = caller_package {
        ctx.set_caller_package(package);
    }
    if let Some(topology) = access_topology {
        ctx.set_access_topology(topology);
    }
    if let Some(module_values) = module_values {
        ctx.attach_module_value_bindings(module_values.bindings);
        if let Some(semantic_linked_module) = semantic_linked_module {
            let linked_module = linked_module.expect("semantic import authority must include its executable linked layout");
            ctx.seed_symbolic_module_values(semantic_linked_module, linked_module, module_values.bindings);
        } else if let Some(linked_module) = linked_module {
            ctx.seed_linked_module_import_values(linked_module, module_values.bindings);
        }
    }
    if let Some(view) = conformance_semantics.or(request_conformance_semantics) {
        ctx.attach_conformance_semantics(view);
    }
    if let Some(db) = observation_db {
        ctx.attach_observation_db(db);
    }
    ctx.trait_surface = trait_surface;
    if let Some(surface) = trait_surface {
        ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::TraitSurface(surface.declaration.clone()));
        ctx.receiver_value_override = Some(ctx.store.self_type(crate::types::parameter::SelfTypeTerm {
            owner: surface.declaration.clone(),
            side: crate::identity::DispatchSide::Instance,
            role: crate::types::parameter::SelfRole::InstanceType,
        }));
    }
    if let Some(self_type) = receiver_value_override {
        ctx.receiver_value_override = Some(self_type);
    }
    ctx.instance_self_override = instance_self_override;
    if callable.side == crate::identity::DispatchSide::Instance
        && let Some(domain) = &impl_domain
    {
        ctx.receiver_value_override = Some(domain.head_type);
    }

    let mut generic_evidence = crate::generic_evidence::GenericEvidenceEnvironment::empty();
    let owner_sig = owner_generic_signature.or_else(|| {
        if callable.side == crate::identity::DispatchSide::Instance {
            callable.try_declaration_owner().and_then(|owner| declarations.generic_signature(owner))
        } else {
            None
        }
    });
    let evidence_result = (|| -> Result<(), crate::generic_evidence::GenericEvidenceLayoutError> {
        if let Some(owner_sig) = owner_sig {
            let owner_env =
                crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&owner_sig.constraints, owner_sig.owner.clone(), trait_surfaces)?;
            generic_evidence = generic_evidence.try_compose(&owner_env, trait_surfaces)?;
        }
        if let Some(receiver_env) = implicit_trait_receiver_env {
            let receiver_env = receiver_env?;
            generic_evidence = generic_evidence.try_compose(&receiver_env, trait_surfaces)?;
        }
        if let Some((_, contract)) = declared_contract {
            if let Some(generics) = &contract.generics {
                let callable_env =
                    crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&generics.constraints, generics.owner.clone(), trait_surfaces)?;
                generic_evidence = generic_evidence.try_compose(&callable_env, trait_surfaces)?;
            }
        }
        if let Some(domain) = &impl_domain {
            let domain_owner = crate::types::parameter::TypeParameterOwner::Callable(callable.clone());
            let domain_env = crate::generic_evidence::GenericEvidenceEnvironment::try_from_constraints(&domain.constraints, domain_owner, trait_surfaces)?;
            generic_evidence = generic_evidence.try_compose(&domain_env, trait_surfaces)?;
        }
        Ok(())
    })();
    if let Err(error) = evidence_result {
        ctx.current_callable = Some(callable.clone());
        let incident = ctx.publish_analysis_incident(format!("generic evidence layout error: {error:?}"));
        let observations = ctx.semantic_observations_snapshot();
        let (status, control) = ctx.promote_callable_status(CallableAnalysisStatus::InternalFailure(incident));
        let remaining_budget = ctx.control.budget.borrow().clone();
        return ObservedCallableAnalysis {
            analysis: ctx.finalize(callable, body_range, status),
            observations,
            pending_query_demands: std::collections::BTreeSet::new(),
            control,
            remaining_budget,
        };
    }
    ctx.generic_evidence = generic_evidence;
    ctx.ambient_constraints = ctx.generic_evidence.constraints().to_vec();
    if let Some(field_signatures) = field_signatures {
        ctx.attach_field_signatures(field_signatures);
    }
    if let Some(field_lifecycle) = field_lifecycle {
        ctx.attach_field_lifecycle(field_lifecycle);
    }
    if let Some(constructor_initializations) = constructor_initializations {
        ctx.attach_constructor_initializations(constructor_initializations);
    }
    if let Some(callable_signatures) = callable_signatures {
        ctx.attach_callable_signatures(callable_signatures);
    }
    if let Some(enum_semantics) = enum_semantics {
        ctx.attach_enum_semantics(enum_semantics);
    }
    if let Some(data_semantics) = data_semantics {
        ctx.attach_data_semantics(data_semantics);
    }
    if let Some(associated_families) = associated_families {
        ctx.attach_associated_families(associated_families);
    }
    let module_initialization_attribute = attribute_context == Some(crate::attribute_analysis::AttributeAnalysisContext::ModuleInitialization);
    if module_initialization_attribute {
        ctx.current_callable = None;
        ctx.current_class = None;
        ctx.receiver_context = crate::checker::context::ReceiverContext::Module { module: module.clone() };
    } else if callable.is_module_function() {
        ctx.current_callable = Some(callable.clone());
        ctx.current_class = None;
        ctx.current_side = callable.side;
        ctx.receiver_context = crate::checker::context::ReceiverContext::Module {
            module: callable.module().clone(),
        };
    } else {
        ctx.current_callable = Some(callable.clone());
        ctx.current_class = match callable.owner {
            crate::identity::CallableOwnerId::Conformance(_) => None,
            _ if trait_surface.is_none() => Some(callable.declaration_owner().clone()),
            _ => None,
        };
        ctx.current_side = callable.side;
        if let Some(owner) = ctx.current_class.clone() {
            if callable.side == crate::identity::DispatchSide::Class {
                let receiver_type = ctx
                    .declaration_info(&owner)
                    .and_then(|i| i.class_object_type)
                    .unwrap_or_else(|| ctx.store.nominal(owner.clone()));
                ctx.receiver_context = crate::checker::context::ReceiverContext::Class { owner, receiver_type };
            } else {
                let receiver_type = ctx.instance_type_of(&owner).unwrap_or_else(|| ctx.store.nominal(owner.clone()));
                ctx.receiver_context = crate::checker::context::ReceiverContext::Instance { owner, receiver_type };
            }
        } else {
            ctx.receiver_context = crate::checker::context::ReceiverContext::None;
        }
    }

    // 1. Build flow graph for the body statements
    let flow_graph = Arc::new(FlowGraph::from_statements(statements));
    ctx.flow_graph = Some(flow_graph);

    // Bind parameters and the constraining return requirement from the exact
    // canonical declaration signature. `inferred_return` is deliberately not
    // consulted here; a body-derived result can never become its own premise.
    let constructor_owner = declared_contract.and_then(|(contract_id, contract)| {
        let owner = callable.try_declaration_owner()?;
        let product = constructor_initializations?.get(contract_id)?;
        (contract.is_constructor()
            && contract.callable == *contract_id
            && contract.owner == *owner
            && &product.factory == contract_id
            && product.initializer == callable
            && contract.selector == contract_id.selector
            && contract_id.selector == contract.selector
            && contract_id.try_declaration_owner() == Some(&contract.owner)
            && contract_id.side == crate::identity::DispatchSide::Class
            && callable.side == crate::identity::DispatchSide::Instance)
            .then(|| contract.owner.clone())
    });
    let constructor_body = constructor_owner.is_some();
    ctx.current_constructor_owner = constructor_owner.clone();
    if let Some(owner) = constructor_owner.as_ref() {
        ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConstructorInitialization(owner.clone()));
    }
    if let (Some(owner), Some(products)) = (constructor_owner.as_ref(), constructor_initializations) {
        if let Some(parent) = hierarchy.superclass(owner).cloned() {
            ctx.constructor_parent_owner = Some(parent.clone());
            ctx.constructor_super_required = products.iter().any(|(factory, _)| factory.owner == parent);
            ctx.constructor_super_prologue_allowed = match statements.first() {
                Some(Statement::Expr {
                    expr: telos_ast::ast::Expr::MethodCall(call),
                    ..
                }) => matches!(&call.object, telos_ast::ast::Expr::SuperVar { .. }) && call.method == "call" && call.method_range.is_none(),
                _ => false,
            };
            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::HierarchyEdge(owner.clone()));
            // Publish the empty owner product too: a parent gaining its first
            // constructor must refresh this subclass body.
            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::ConstructorInitialization(parent));
        }
    }
    let setter_body = matches!(
        callable.selector.kind,
        telos_common::selector::SelectorKind::Setter | telos_common::selector::SelectorKind::SubscriptSet
    );
    // Class invariants run against fully constructed instances, so every
    // instance field is seeded as already initialized.
    if matches!(
        attribute_context,
        None | Some(crate::attribute_analysis::AttributeAnalysisContext::ClassInvariant)
    ) && let Some(field_lifecycle) = field_lifecycle
    {
        ctx.attach_field_lifecycle(field_lifecycle);
        if let Some(owner) = callable.try_declaration_owner() {
            if attribute_context == Some(crate::attribute_analysis::AttributeAnalysisContext::ClassInvariant) {
                field_lifecycle.seed_flow_for_constructed_owner(&mut ctx.flow, owner);
            } else {
                field_lifecycle.seed_flow_for_owner(&mut ctx.flow, owner, constructor_body);
            }
        }
    }

    if let Some((contract_id, contract)) = declared_contract {
        // Ordinary body queries record the declaration prerequisite separately
        // from semantic reads made by the checker. In particular, a recursive
        // call must remain distinguishable from binding the body's parameters.
        // Attribute queries retain their existing declaration dependency.
        if attribute_context.is_some() && trait_surface.is_none() {
            ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::CallableDeclarationContract(contract_id.clone()));
        }
        // Method contracts (`@requires`/`@ensures`) see the callable's own
        // parameters; other attribute contexts do not.
        let contract_attribute = matches!(
            attribute_context,
            Some(crate::attribute_analysis::AttributeAnalysisContext::RequiresContract | crate::attribute_analysis::AttributeAnalysisContext::EnsuresContract)
        );
        if contract_attribute {
            ctx.push_scope();
            for parameter in &contract.parameters {
                ctx.bind_canonical_callable_parameter(parameter, body_range);
            }
        }
        if attribute_context.is_none() {
            for parameter in contract.parameters.iter() {
                if let Some(ty) = parameter.declared_type.canonical_type() {
                    ctx.seed_stable_record_row_lacks(crate::checker::row_inference::collect_stable_record_row_lacks(ctx.store, ty));
                }
            }
            if let Some(ty) = contract.declared_return.canonical_type() {
                ctx.seed_stable_record_row_lacks(crate::checker::row_inference::collect_stable_record_row_lacks(ctx.store, ty));
            }
            ctx.push_scope();
            for parameter in &contract.parameters {
                ctx.bind_canonical_callable_parameter(parameter, body_range);
            }
            if !contract.is_constructor() || constructor_body {
                let is_dynamic = contract.declared_return.is_dynamic();
                let declared_return = contract.declared_return.to_knowledge();
                if let Some(ret_ty) = declared_return.ty() {
                    // Keep the published signature symbolic so callers can
                    // specialize `Self` to their receiver. Inside this body,
                    // validate against the source-relative nominal self type
                    // for this declaration instead of comparing a concrete
                    // `self` value with the unspecialized signature variable.
                    let source_self_type = instance_self_override.or_else(|| {
                        let owner = ctx.current_class.clone()?;
                        ctx.instance_type_of(&owner)
                    });
                    let ret_ty = source_self_type.map_or(ret_ty, |receiver| {
                        crate::types::substitution::specialize_self_type(ctx.store, declarations, receiver, ret_ty)
                    });
                    ctx.expected_return = Some(CallableReturnContract {
                        ty: ret_ty,
                        basis: contract.declared_return.basis,
                        origin: crate::types::evidence::EvidenceOrigin::CallableSignature,
                        is_dynamic: false,
                        source: None,
                    });
                } else if is_dynamic {
                    ctx.expected_return = Some(CallableReturnContract {
                        ty: ctx.store.unit(),
                        basis: contract.declared_return.basis,
                        origin: crate::types::evidence::EvidenceOrigin::CallableSignature,
                        is_dynamic: true,
                        source: None,
                    });
                }
            }
        }
    }

    // Ordinary methods and module functions share the hidden receiver slot.
    // Each lookup uses the same immutable positional parameter.
    // The checked application still authenticates the selected native arm, exact receiver and integer key; syntax alone grants no authority.
    let tuple_instance = callable.side == crate::identity::DispatchSide::Instance
        && callable.try_declaration_owner() == Some(&ctx.core_ids.tuple);
    if attribute_context.is_none() && !constructor_body && !setter_body
        && callable.local.is_primary()
        && matches!(callable.owner, crate::identity::CallableOwnerId::Declaration(_))
        && trait_surface.is_none() && (impl_domain.is_none() || tuple_instance)
        && declared_contract.is_some_and(|(_, contract)| {
            contract.callable == callable && contract.implementation == telos_common::modifier::ImplementationKind::Telos
                && contract.static_call_contract == crate::signature::StaticCallContract::RuntimeOrdinary
                && (!contract.parameters.is_empty() || tuple_instance)
                && contract.parameters.iter().all(|p| p.external_label.is_none() && p.rest == telos_ast::ast::RestMode::None)
                && contract.declared_return.canonical_type().is_some()
        })
    {
        use telos_ast::ast::{BindingKind, Expr, InvocationAuthority, PackItem, Pattern};
        fn lookup<'a>(ctx: &CheckingContext<'_>, expr: &'a Expr) -> Option<(&'a str, telos_common::range::SourceRange)> {
            let Expr::MethodCall(call) = expr else { return None; };
            let receiver = match &call.object {
                Expr::Var { value, .. } => value.as_str(),
                Expr::SelfVar { .. } => "self",
                _ => return None,
            };
            let [PackItem::Positional { expr: key, .. }] = call.args.as_slice() else { return None; };
            let supported = match key {
                Expr::Int { .. } | Expr::TypeForm(_) => true,
                Expr::Unary(unary) => matches!(unary.op, telos_ast::ast::UnaryOp::Plus | telos_ast::ast::UnaryOp::Minus)
                    && matches!(unary.expr, Expr::Int { .. }),
                Expr::Var { value, .. } if ctx.lookup_binding_info(value).is_none() =>
                    ctx.resolve_type_parameter(value).is_some_and(|term| crate::types::type_member::is_int_value_classified_parameter(ctx.store, term)),
                Expr::Var { value, .. } => ctx.lookup_binding_info(value).is_some_and(|binding| {
                    ctx.is_static_binding(binding.id) && matches!(ctx.seeded_module_value_origins.get(&binding.id),
                        Some(crate::checker::analysis::CallableBindingOrigin::ModuleValue { symbol, .. })
                            if ctx.current_callable.as_ref().is_some_and(|caller| caller.owner.module() == &symbol.module))
                }),
                _ => false,
            };
            (supported && call.method == "at" && call.method_range.is_some()
                && call.type_arguments.is_none() && call.invocation_authority == InvocationAuthority::Ordinary)
                .then_some((receiver, call.range))
        }
        if let Some(expr) = expression_body {
            ctx.tuple_at_precise_sites.extend(lookup(&ctx, expr).map(|(_, range)| range));
        } else {
            // Only an initial run of immutable declarations can create slots.
            // Local read identity is checked from the completed analysis.
            let count = statements.iter().take_while(|s| matches!(s, Statement::Let(_))).count();
            let (prefix, tail) = statements.split_at(count);
            let mut locals = std::collections::BTreeSet::new();
            let mut receiver = None;
            for statement in prefix {
                let Statement::Let(binding) = statement else { break };
                let Pattern::Name { name, .. } = &binding.pattern else { break };
                let Some((parameter, range)) = binding.value.as_ref().and_then(|expr| lookup(&ctx, expr)) else { break };
                if binding.kind != BindingKind::Let || *receiver.get_or_insert(parameter) != parameter { break; }
                locals.insert(name.as_str());
                ctx.tuple_at_precise_sites.insert(range);
            }
            let valid_tail = match tail {
                [Statement::Expr { expr, .. }] if let Some((parameter, range)) = lookup(&ctx, expr) => {
                    receiver.is_none_or(|name| name == parameter) && ctx.tuple_at_precise_sites.insert(range)
                }
                [Statement::Expr { expr: Expr::If(branch), .. }] if !locals.is_empty() => {
                    let local = |expr: &Expr| {
                        let leaf = match expr {
                            Expr::LexicalBlock(block) => match block.body.as_slice() {
                                [Statement::Expr { expr, .. }] => expr,
                                _ => return false,
                            },
                            other => other,
                        };
                        matches!(leaf, Expr::Var { value, .. } if locals.contains(value.as_str()))
                    };
                    matches!(&branch.condition, Expr::Var { value, .. } if ctx.lookup_binding_info(value)
                        .and_then(|info| ctx.flow.get_binding(info.id))
                        .is_some_and(|binding| binding.parameter.is_some() && !binding.mutable))
                        && local(&branch.then_branch) && branch.else_branch.as_ref().is_some_and(local)
                }
                [Statement::Return(ret)] => matches!(&ret.value, Some(Expr::Var { value, .. }) if locals.contains(value.as_str())),
                [] => false,
                reads => reads.iter().all(|s| matches!(s, Statement::Expr { expr: Expr::Var { value, .. }, .. }
                    if locals.contains(value.as_str()))),
            };
            if !valid_tail || locals.len() != count {
                ctx.tuple_at_precise_sites.clear();
            }
        }
    }

    // 2. Check each statement while charging budget and checking cancellation
    let mut status = CallableAnalysisStatus::Complete;

    for (statement_index, stmt) in statements.iter().enumerate() {
        if ctx.is_cancelled() {
            ctx.record_terminal_status(AnalysisStatus::Cancelled);
            status = CallableAnalysisStatus::Cancelled;
            break;
        }

        if !ctx.flow.is_reachable() {
            ctx.record_statements_skipped_as_unreachable(&statements[statement_index..]);
            break;
        }
        ctx.record_statement_reached(stmt);

        if let Err(report) = ctx.charge_step() {
            ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::warning_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::AnalysisBudgetExceeded,
                format!("callable body analysis exceeded step budget ({}/{})", report.used, report.limit),
                stmt_range(stmt),
            ));
            ctx.record_terminal_status(AnalysisStatus::BudgetExceeded(report));
            status = CallableAnalysisStatus::BudgetExceeded;
            break;
        }

        let is_tail = statement_index + 1 == body.len();
        if is_tail {
            if let Statement::Expr { expr, range } = stmt {
                let expected = if attribute_context.is_some() {
                    crate::checker::expected::ExpectedType::None
                } else {
                    ctx.expected_return
                        .as_ref()
                        .filter(|contract| !contract.is_dynamic)
                        .map(|contract| {
                            crate::checker::expected::ExpectedType::proper_from(contract.ty, crate::checker::expected::ExpectationOrigin::ReturnContract)
                        })
                        .unwrap_or_default()
                };
                let mut typed = crate::checker::expression::analyze_expression(&mut ctx, expr, &expected);
                // A tail expression contributes to the callable result only when it can
                // complete normally. Non-fallthrough expressions (for example an
                // unconditional loop with no reachable break) deliberately leave the
                // flow unreachable and must not be compared as an implicit Unit return.
                if attribute_context.is_none() && !constructor_body && !setter_body && ctx.flow.is_reachable() {
                    // A `Dynamic` result accepts any value, and its contract's `ty` is only a placeholder.
                    if let Some(expected_return) = ctx.expected_return.clone().filter(|contract| !contract.is_dynamic) {
                        let relation = ctx.apply_knowledge_against_type(
                            &typed.knowledge,
                            expected_return.ty,
                            crate::diagnostic::DiagnosticCode::ReturnMismatch,
                            "tail expression result is not assignable to method's declared return type",
                            *range,
                        );
                        crate::checker::body::merge_return_relation_status(&mut ctx, &mut typed.status, &mut typed.causal_invalidity, &relation);
                        ctx.sync_expression_outcome(&typed);
                    }
                }
                if ctx.control_terminal.is_terminal() {
                    status = ctx.promote_callable_status(status).0;
                    break;
                }
                if ctx.flow.is_reachable() && typed.knowledge.ty() != Some(ctx.store.never()) {
                    let fact = NormalReturnFact {
                        direct_result_dependency: crate::checker::analysis::direct_result_dependency(expr, typed.callable.as_ref()),
                        knowledge: typed.knowledge,
                        flow: ctx.current_flow_summary(),
                        status: typed.status,
                        causal_invalidity: typed.causal_invalidity,
                    };
                    ctx.record_return_exit(fact);
                }
                continue;
            }
        }

        check_statement(&mut ctx, stmt);
        if ctx.control_terminal.is_terminal() {
            status = ctx.promote_callable_status(status).0;
            break;
        }
        if is_tail && ctx.flow.is_reachable() {
            // `let`/`const` and declaration-like statements complete with
            // Unit. Their initializer is checked for diagnostics and
            // binding facts above, but never becomes the callable result.
            let initializer_never = if let Statement::Let(binding) = stmt {
                binding.value.as_ref().is_some_and(|expr| {
                    ctx.expressions
                        .values()
                        .any(|analysis| analysis.range == expr.range() && analysis.knowledge.ty() == Some(ctx.store.never()))
                })
            } else {
                false
            };
            if !initializer_never {
                let unit = crate::types::evidence::TypeKnowledge::established(ctx.store.unit(), crate::types::evidence::EvidenceOrigin::Flow);
                let mut exit_status = AnalysisStatus::Ready;
                let mut exit_causal = CausalInvalidity::Clean;
                if !constructor_body && !setter_body {
                    if let Some(expected_return) = ctx.expected_return.clone() {
                        let relation = ctx.apply_knowledge_against_type(
                            &unit,
                            expected_return.ty,
                            crate::diagnostic::DiagnosticCode::ReturnMismatch,
                            "tail statement completes with Unit, which is not assignable to method's declared return type",
                            stmt_range(stmt),
                        );
                        if let Some(cause) = relation.cause {
                            exit_status = AnalysisStatus::Invalid(cause);
                            exit_causal = exit_causal.join(CausalInvalidity::One(cause));
                        }
                    }
                }
                let fact = NormalReturnFact {
                    knowledge: unit,
                    flow: ctx.current_flow_summary(),
                    status: exit_status,
                    causal_invalidity: exit_causal,
                    direct_result_dependency: None,
                };
                ctx.record_return_exit(fact);
            }
        }
    }

    if let Some(expression) = expression_body {
        if ctx.is_cancelled() {
            ctx.record_terminal_status(AnalysisStatus::Cancelled);
            status = CallableAnalysisStatus::Cancelled;
        } else if let Err(report) = ctx.charge_step() {
            ctx.diagnostics.push(crate::diagnostic::SemanticDiagnostic::warning_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::AnalysisBudgetExceeded,
                format!("callable body analysis exceeded step budget ({}/{})", report.used, report.limit),
                expression.range(),
            ));
            ctx.record_terminal_status(AnalysisStatus::BudgetExceeded(report));
            status = CallableAnalysisStatus::BudgetExceeded;
        } else {
            let expected = if attribute_context.is_some() {
                crate::checker::expected::ExpectedType::None
            } else {
                ctx.expected_return
                    .as_ref()
                    .filter(|contract| !contract.is_dynamic)
                    .map(|contract| {
                        crate::checker::expected::ExpectedType::proper_from(contract.ty, crate::checker::expected::ExpectationOrigin::ReturnContract)
                    })
                    .unwrap_or_default()
            };
            let mut typed = crate::checker::expression::analyze_expression(&mut ctx, expression, &expected);
            if attribute_context.is_none()
                && !constructor_body
                && !setter_body
                && ctx.flow.is_reachable()
                && let Some(expected_return) = ctx.expected_return.clone().filter(|contract| !contract.is_dynamic)
            {
                let relation = ctx.apply_knowledge_against_type(
                    &typed.knowledge,
                    expected_return.ty,
                    crate::diagnostic::DiagnosticCode::ReturnMismatch,
                    "expression body result is not assignable to its declared return type",
                    expression.range(),
                );
                crate::checker::body::merge_return_relation_status(&mut ctx, &mut typed.status, &mut typed.causal_invalidity, &relation);
                ctx.sync_expression_outcome(&typed);
            }
            if ctx.control_terminal.is_terminal() {
                status = ctx.promote_callable_status(status).0;
            } else if ctx.flow.is_reachable() && typed.knowledge.ty() != Some(ctx.store.never()) {
                ctx.record_return_exit(NormalReturnFact {
                    direct_result_dependency: crate::checker::analysis::direct_result_dependency(expression, typed.callable.as_ref()),
                    knowledge: typed.knowledge,
                    flow: ctx.current_flow_summary(),
                    status: typed.status,
                    causal_invalidity: typed.causal_invalidity,
                });
            }
        }
    }

    if expression_body.is_none() && statements.is_empty() && ctx.flow.is_reachable() {
        let unit = crate::types::evidence::TypeKnowledge::established(ctx.store.unit(), crate::types::evidence::EvidenceOrigin::Flow);
        let mut exit_status = AnalysisStatus::Ready;
        let mut exit_causal = CausalInvalidity::Clean;
        if !constructor_body && !setter_body {
            if let Some(expected_return) = ctx.expected_return.clone() {
                let relation = ctx.apply_knowledge_against_type(
                    &unit,
                    expected_return.ty,
                    crate::diagnostic::DiagnosticCode::ReturnMismatch,
                    "empty callable body completes with Unit, which is not assignable to method's declared return type",
                    body_range,
                );
                if let Some(cause) = relation.cause {
                    exit_status = AnalysisStatus::Invalid(cause);
                    exit_causal = exit_causal.join(CausalInvalidity::One(cause));
                }
            }
        }
        let fact = NormalReturnFact {
            knowledge: unit,
            flow: ctx.current_flow_summary(),
            status: exit_status,
            causal_invalidity: exit_causal,
            direct_result_dependency: None,
        };
        ctx.record_return_exit(fact);
    }

    if status == CallableAnalysisStatus::Complete {
        if let (Some(owner), Some(field_signatures)) = (constructor_owner.as_ref(), field_signatures) {
            let exits = ctx.normal_return_exits();
            if !exits.is_empty() {
                let immutable_fields = field_signatures
                    .iter()
                    .filter(|(field_id, signature)| field_id.owner == *owner && field_id.side == crate::identity::DispatchSide::Instance && !signature.mutable)
                    .map(|(field_id, signature)| (field_id.clone(), signature.name.to_string()))
                    .collect::<Vec<_>>();
                for (field_id, name) in immutable_fields {
                    // Record the declaration-owned signature dependency so an
                    // incremental field edit invalidates this constructor fact.
                    let _ = ctx.resolve_field_signature(&field_id.owner, field_id.side, &name);
                    let initialized_on_every_exit = ctx.normal_return_exits().iter().all(|exit| {
                        exit.flow
                            .fields
                            .get(&field_id)
                            .is_some_and(|state| state.initialization == crate::checker::flow::FieldInitialization::DefinitelyInitialized)
                    });
                    if !initialized_on_every_exit {
                        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            crate::diagnostic::DiagnosticCode::ImmutableFieldNotInitialized,
                            format!("immutable field `{name}` is not initialized on every successful constructor path"),
                            body_range,
                        ));
                    }
                }
            }
        }
    }

    if ctx.constructor_super_required && !ctx.constructor_super_call_seen {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::ConstructorSuperRequired,
            "subclass constructor must begin with an explicit `super(...)` call",
            body_range,
        ));
    }

    let (status, control) = ctx.promote_callable_status(status);
    let observations = ctx.semantic_observations_snapshot();
    let pending_query_demands = ctx.semantic_query_demands_snapshot();
    let remaining_budget = ctx.control.budget.borrow().clone();
    ObservedCallableAnalysis {
        analysis: ctx.finalize(callable, body_range, status),
        observations,
        pending_query_demands,
        control,
        remaining_budget,
    }
}
