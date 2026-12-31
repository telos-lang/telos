//! Stable identity and retained semantic products for executable attribute
//! arguments.

use crate::checker::CallableAnalysis;
use crate::identity::{CallableId, DataComponentId, DeclarationId, FieldId, ModuleId};
use std::collections::BTreeMap;
use std::sync::Arc;
use telos_ast::ast::{AttrKind, Attribute, ClassMember, Expr, GetPropertyExpr, InvocationAuthority, MethodCallExpr, Program, Statement, UnqualifiedCallExpr};

/// Canonical source owner of an attribute site.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttributeOwnerId {
    Module(ModuleId),
    Declaration(DeclarationId),
    Callable(CallableId),
    Field(FieldId),
    StoredProperty(CallableId),
    DataComponent(DataComponentId),
    Parameter { callable: CallableId, index: u32 },
}

impl AttributeOwnerId {
    /// The nominal declaration containing this site, when there is one.
    pub fn declaration(&self) -> Option<&DeclarationId> {
        match self {
            Self::Module(_) => None,
            Self::Declaration(declaration) => Some(declaration),
            Self::Callable(callable) | Self::StoredProperty(callable) | Self::Parameter { callable, .. } => callable.try_declaration_owner(),
            Self::Field(field) => Some(&field.owner),
            Self::DataComponent(component) => Some(&component.owner),
        }
    }
}

/// The semantic identity of existing logical storage.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttributeStorageId {
    Field(FieldId),
    DataComponent(DataComponentId),
}

impl std::fmt::Display for AttributeStorageId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Field(field) => write!(f, "{}", field.name),
            Self::DataComponent(component) => write!(f, "{} component {}", component.owner.name, component.index),
        }
    }
}

/// Stable identity of an attribute application, independent of source spans
/// and of the current ordering of applications on the host.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AttributeApplicationId {
    pub owner: AttributeOwnerId,
    pub declaration: DeclarationId,
    pub name: Box<str>,
    pub occurrence: u32,
}

/// Context in which the compiler evaluates an attribute argument.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttributeAnalysisContext {
    /// Attribute construction runs as part of module initialization.
    ModuleInitialization,
    /// A method contract is retained as a receiver-shaped closure.
    RequiresContract,
    /// A method contract is retained as a receiver-shaped closure.
    EnsuresContract,
    /// A class invariant is woven into one receiver callable in Debug mode.
    ClassInvariant,
}

/// Runtime mode used when projecting semantic evidence into executable phase
/// requirements. Semantic checking itself remains mode-independent.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum AttributeExecutionMode {
    /// All runtime contracts and invariants are emitted.
    #[default]
    Debug,
    /// Requirements for stripped ensures contracts and invariants are omitted.
    Release,
    /// Requirements for all stripped contract guards are omitted.
    Unchecked,
}

impl AttributeAnalysisContext {
    /// Returns whether this site's expression is executed in the given mode.
    pub const fn is_emitted_in(self, mode: AttributeExecutionMode) -> bool {
        match self {
            Self::ModuleInitialization => true,
            Self::RequiresContract => !matches!(mode, AttributeExecutionMode::Unchecked),
            Self::EnsuresContract | Self::ClassInvariant => matches!(mode, AttributeExecutionMode::Debug),
        }
    }
}

/// Stable identity for one argument of one attribute occurrence.
///
/// The range is deliberately excluded: it is source metadata and can change
/// when preceding text is edited. `occurrence` distinguishes repeated
/// attributes with the same name on one canonical owner.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AttributeArgumentId {
    pub owner: AttributeOwnerId,
    pub attribute_name: Box<str>,
    pub occurrence: u32,
    pub argument: u32,
    pub context: AttributeAnalysisContext,
    /// Callable receiving a class invariant. Invariants are shared source
    /// expressions woven into multiple callables, so this is part of identity.
    pub consumer_callable: Option<CallableId>,
}

/// Reserved argument identity for the complete runtime attribute construction.
pub const ATTRIBUTE_CONSTRUCTION_ARGUMENT: u32 = u32::MAX;

/// Canonical marker declaration, independent of native runtime class catalogs.
pub fn attribute_trait_declaration() -> DeclarationId {
    DeclarationId::new(crate::core_surface::universe_module(&["attribute"]), "Attribute".into())
}

/// The ordinary constructor, getter or member call shared by runtime and
/// static attribute checking and lowering.
pub fn runtime_attribute_construction(attribute: &Attribute) -> Expr {
    if let AttrKind::UserMember { root, members, call, .. } = &attribute.kind {
        let mut object = Expr::Var {
            value: root.name.clone(),
            range: root.range,
        };
        for (index, member) in members.iter().enumerate() {
            let terminal = index + 1 == members.len();
            let range = if terminal {
                attribute.range
            } else {
                (root.range.start..member.range.end).into()
            };
            object = if terminal && *call {
                Expr::MethodCall(Box::new(MethodCallExpr {
                    object,
                    method: member.name.clone(),
                    method_range: Some(member.range),
                    args: attribute.arguments.clone(),
                    type_arguments: None,
                    invocation_authority: InvocationAuthority::Ordinary,
                    range,
                }))
            } else {
                Expr::GetProperty(Box::new(GetPropertyExpr {
                    object,
                    property: member.name.clone().into(),
                    property_range: Some(member.range),
                    interpolation_site: None,
                    format_spec: None,
                    range,
                }))
            };
        }
        return object;
    }
    Expr::UnqualifiedCall(Box::new(UnqualifiedCallExpr {
        name: attribute.name.clone(),
        name_range: None,
        type_arguments: None,
        args: attribute.arguments.clone(),
        range: attribute.range,
    }))
}

impl AttributeArgumentId {
    pub fn is_construction(&self) -> bool {
        self.argument == ATTRIBUTE_CONSTRUCTION_ARGUMENT
    }

    pub fn module(&self) -> &ModuleId {
        match &self.owner {
            AttributeOwnerId::Module(module) => module,
            AttributeOwnerId::Declaration(declaration) => &declaration.module,
            AttributeOwnerId::Callable(callable) | AttributeOwnerId::StoredProperty(callable) | AttributeOwnerId::Parameter { callable, .. } => {
                callable.module()
            }
            AttributeOwnerId::Field(field) => &field.owner.module,
            AttributeOwnerId::DataComponent(component) => &component.owner.module,
        }
    }
}

/// Checks the constructed value against the canonical marker contract.
pub(crate) fn validate_runtime_attribute_conformance(
    analysis: &mut CallableAnalysis,
    id: &AttributeArgumentId,
    store: &mut crate::types::store::TypeStore,
    declarations: &crate::declarations::DeclarationTypeTable,
    hierarchy: &dyn crate::types::relation::TypeHierarchy,
    conformance: Option<&crate::trait_dispatch::ConformanceSemanticView<'_>>,
) {
    use crate::checker::analysis::SemanticDependency;
    let marker = attribute_trait_declaration();
    let mut dependencies = analysis.semantic_dependencies.to_vec();
    dependencies.push(SemanticDependency::TraitSurface(marker.clone()));
    if id.attribute_name.as_ref() == "suite" && !matches!(id.owner, AttributeOwnerId::Module(_)) {
        let mut diagnostics = analysis.diagnostics.to_vec();
        diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
            id.module().clone(),
            crate::diagnostic::DiagnosticCode::AttributeIllegalTarget,
            "`suite` is a module-level attribute; write `@!suite(\"name\")` in the module header",
            analysis.body_range,
        ));
        analysis.diagnostics = diagnostics.into();
        dependencies.sort();
        dependencies.dedup();
        analysis.semantic_dependencies = dependencies.into();
        return;
    }
    let result_type = analysis.exits.normal_returns.last().and_then(|result| result.publication_knowledge().ty());
    let evidence = result_type.zip(conformance).and_then(|(target, conformance)| {
        match crate::impls::resolve_conformance_evidence_with_surfaces(
            conformance.conformance_index,
            conformance.witness_plans,
            conformance.trait_surfaces,
            declarations,
            store,
            hierarchy,
            target,
            &crate::traits::TraitRef::new(marker, Vec::new()),
        ) {
            crate::impls::ConformanceResolution::Proven(evidence) => Some(evidence),
            _ => None,
        }
    });
    if let Some(evidence) = evidence {
        dependencies.push(SemanticDependency::ConformanceDispatch(evidence.source_head.clone()));
    } else if !analysis
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == crate::diagnostic::DiagnosticSeverity::Error)
    {
        let mut diagnostics = analysis.diagnostics.to_vec();
        diagnostics.push(crate::diagnostic::SemanticDiagnostic::error_in(
            id.module().clone(),
            crate::diagnostic::DiagnosticCode::AttributeConformanceRequired,
            format!(
                "attribute `@{}` requires its constructed type to implement `universe.attribute::Attribute`",
                id.attribute_name
            ),
            analysis.body_range,
        ));
        analysis.diagnostics = diagnostics.into();
    }
    dependencies.sort();
    dependencies.dedup();
    analysis.semantic_dependencies = dependencies.into();
}

/// Canonical checker evidence captured for one executable attribute argument.
#[derive(Clone, Debug)]
pub struct AttributeArgumentAnalysis {
    pub id: AttributeArgumentId,
    pub analysis: Arc<CallableAnalysis>,
}

/// Kind of declaration an attribute is written on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttributedMemberKind {
    /// The attribute is written on the class itself.
    Class,
    /// A data product.
    Data,
    /// A declared data component.
    DataComponent,
    /// A stored property.
    StoredProperty,
    /// A field declaration.
    Field,
    /// An ordinary method.
    Method,
    /// An initializer, getter, setter, or subscript.
    OtherCallable,
    /// A callable parameter.
    Parameter,
}

/// Source-level shape of the declaration carrying an attribute, captured so
/// attribute-specific static checks (such as `universe.testing`'s `@test`) need no second
/// walk over the syntax tree.
#[derive(Clone, Debug)]
pub struct AttributedMember {
    /// Which kind of declaration carries the attribute.
    pub kind: AttributedMemberKind,
    /// Declared name; the class name for [`AttributedMemberKind::Class`].
    pub name: String,
    /// Whether a method is declared on the class side (`Self.name`).
    pub is_class_side: bool,
    /// Number of declared value parameters (methods only).
    pub parameter_count: usize,
    /// Number of declared generic parameters (methods only).
    pub generic_parameter_count: usize,
    /// Whether the declared result is `Unit`: no annotation, `()`, or `Unit`.
    pub returns_unit: bool,
}

impl AttributedMember {
    fn non_callable(kind: AttributedMemberKind, name: &str) -> Self {
        Self {
            kind,
            name: name.to_string(),
            is_class_side: false,
            parameter_count: 0,
            generic_parameter_count: 0,
            returns_unit: true,
        }
    }

    fn of_member(member: &ClassMember) -> Option<Self> {
        match member {
            ClassMember::Method(method) => {
                let returns_unit = match method.return_annotation.as_ref().map(|annotation| &annotation.expr) {
                    None | Some(telos_ast::ast::TypeAnnotationExpr::Unit { .. }) => true,
                    Some(telos_ast::ast::TypeAnnotationExpr::Reference(symbol)) => symbol.root == "Unit" && symbol.members.is_empty(),
                    Some(_) => false,
                };
                Some(Self {
                    kind: AttributedMemberKind::Method,
                    name: method.name.clone(),
                    is_class_side: method.side == telos_ast::ast::MemberSideSyntax::Class,
                    parameter_count: method.params.len(),
                    generic_parameter_count: method.generic_parameters.len(),
                    returns_unit,
                })
            }
            ClassMember::Field(field) => Some(Self::non_callable(AttributedMemberKind::Field, &field.name)),
            ClassMember::Initializer(_) | ClassMember::Getter(_) | ClassMember::Setter(_) | ClassMember::Index(_) => {
                Some(Self::non_callable(AttributedMemberKind::OtherCallable, ""))
            }
            ClassMember::StoredProperty(property) => Some(Self::non_callable(AttributedMemberKind::StoredProperty, &property.name)),
            ClassMember::Delegation(_) | ClassMember::TypeMember(_) => None,
        }
    }

    fn of_behavior_member(member: &telos_ast::ast::BehaviorMember) -> Self {
        match member {
            telos_ast::ast::BehaviorMember::Method(method) => {
                let returns_unit = match method.return_annotation.as_ref().map(|annotation| &annotation.expr) {
                    None | Some(telos_ast::ast::TypeAnnotationExpr::Unit { .. }) => true,
                    Some(telos_ast::ast::TypeAnnotationExpr::Reference(symbol)) => symbol.root == "Unit" && symbol.members.is_empty(),
                    Some(_) => false,
                };
                Self {
                    kind: AttributedMemberKind::Method,
                    name: method.name.clone(),
                    is_class_side: false,
                    parameter_count: method.params.len(),
                    generic_parameter_count: method.generic_parameters.len(),
                    returns_unit,
                }
            }
            telos_ast::ast::BehaviorMember::Getter(_) | telos_ast::ast::BehaviorMember::Setter(_) | telos_ast::ast::BehaviorMember::Index(_) => {
                Self::non_callable(AttributedMemberKind::OtherCallable, "")
            }
        }
    }
}

/// One source argument whose execution context is currently modeled by the
/// semantic attribute query.
#[derive(Clone, Debug)]
pub struct AttributeArgumentSite {
    pub id: AttributeArgumentId,
    pub module: ModuleId,
    pub expression: Expr,
    /// Present for receiver-shaped method contract closures.
    pub callable_context: Option<CallableId>,
    /// Shape of the declaration carrying the attribute; `None` for class
    /// invariants, which are not attribute declarations in this sense.
    pub member: Option<AttributedMember>,
}

/// Enumerates class, data product, and member attribute arguments with canonical owners.
/// Other declaration forms remain on the conservative phase-evidence path
/// until their execution context is explicitly modeled here.
pub fn collect_supported_attribute_argument_sites(module: &ModuleId, program: &Program) -> Vec<AttributeArgumentSite> {
    collect_supported_attribute_argument_sites_with_inherent(module, program, &[])
}

/// Includes source-backed ordinary data methods using admitted inherent
/// contribution identities. Syntax-only callers must not invent impl owners.
pub(crate) fn collect_supported_attribute_argument_sites_with_inherent(
    module: &ModuleId,
    program: &Program,
    inherent: &[crate::impls::InherentImplContribution],
) -> Vec<AttributeArgumentSite> {
    let data_owners: std::collections::BTreeSet<_> = program
        .statements
        .iter()
        .filter_map(|statement| {
            let Statement::Data(data) = statement else { return None };
            data.components()
                .is_some()
                .then(|| DeclarationId::new(module.clone(), data.name.clone().into()))
        })
        .collect();
    let inherent_by_index: BTreeMap<_, _> = inherent
        .iter()
        .filter(|contribution| {
            !contribution.is_conditionally_applicable
                && contribution.id.module == *module
                && matches!(&contribution.target, crate::impls::InherentImplTarget::Declaration(owner) if data_owners.contains(owner))
        })
        .map(|contribution| (contribution.id.local.0 as usize, contribution))
        .collect();
    let mut sites = Vec::new();
    let mut invariant_sites = Vec::new();
    let mut occurrences = BTreeMap::<(AttributeOwnerId, Box<str>, AttributeAnalysisContext), u32>::new();

    let mut append = |owner: AttributeOwnerId,
                      attribute: &Attribute,
                      context: AttributeAnalysisContext,
                      callable_context: Option<CallableId>,
                      member: Option<AttributedMember>| {
        if crate::deprecation::is_deprecated_attribute(attribute) {
            return;
        }
        let occurrence_key = (owner.clone(), attribute.name.clone().into_boxed_str(), context);
        let occurrence = occurrences.entry(occurrence_key).or_default();
        let runtime_construction = attribute.kind.is_user() && attribute.name != "__synthetic";
        let expressions = if runtime_construction {
            vec![(ATTRIBUTE_CONSTRUCTION_ARGUMENT, runtime_attribute_construction(attribute))]
        } else {
            attribute
                .args
                .iter()
                .enumerate()
                .map(|(argument, expression)| (argument as u32, expression.clone()))
                .collect()
        };
        for (argument, expression) in expressions {
            sites.push(AttributeArgumentSite {
                id: AttributeArgumentId {
                    owner: owner.clone(),
                    attribute_name: attribute.name.clone().into_boxed_str(),
                    occurrence: *occurrence,
                    argument,
                    context,
                    consumer_callable: (context == AttributeAnalysisContext::ClassInvariant)
                        .then(|| callable_context.clone())
                        .flatten(),
                },
                module: module.clone(),
                expression,
                callable_context: callable_context.clone(),
                member: member.clone(),
            });
        }
        *occurrence = occurrence.saturating_add(1);
    };

    for (statement_index, statement) in program.statements.iter().enumerate() {
        if let Statement::Impl(implementation) = statement {
            if let Some(contribution) = inherent_by_index.get(&statement_index) {
                for member in contribution.members.iter() {
                    if !member.has_executable_body_authority || member.is_requirement {
                        continue;
                    }
                    let Some(behavior @ telos_ast::ast::BehaviorMember::Method(method)) =
                        implementation.members.get(member.source_member).and_then(|member| member.behavior())
                    else {
                        continue;
                    };
                    if !method.body.is_executable() || member.callable.side != crate::identity::DispatchSide::Instance {
                        continue;
                    }
                    for attribute in behavior.attributes() {
                        // This checkpoint covers retained ordinary user attributes,
                        // not receiver-shaped contracts, providers or parameter sites.
                        if !attribute.kind.is_user() || matches!(attribute.name.as_str(), "requires" | "ensures" | "invariant") {
                            continue;
                        }
                        append(
                            AttributeOwnerId::Callable(member.callable.clone()),
                            attribute,
                            AttributeAnalysisContext::ModuleInitialization,
                            None,
                            Some(AttributedMember::of_behavior_member(behavior)),
                        );
                    }
                }
            }
            continue;
        }
        if let Statement::Trait(trait_def) = statement {
            let declaration = DeclarationId::new(module.clone(), trait_def.name.clone().into());
            for attribute in &trait_def.attributes {
                append(
                    AttributeOwnerId::Declaration(declaration.clone()),
                    attribute,
                    AttributeAnalysisContext::ModuleInitialization,
                    None,
                    Some(AttributedMember::non_callable(AttributedMemberKind::Class, &trait_def.name)),
                );
            }
            continue;
        }
        if let Statement::Data(data) = statement {
            let declaration = DeclarationId::new(module.clone(), data.name.clone().into());
            for attribute in &data.attributes {
                append(
                    AttributeOwnerId::Declaration(declaration.clone()),
                    attribute,
                    AttributeAnalysisContext::ModuleInitialization,
                    None,
                    Some(AttributedMember::non_callable(AttributedMemberKind::Data, &data.name)),
                );
            }
            if let Some(components) = data.components() {
                // The canonical data schema numbers explicit components independently
                // of pack expansions (which have no declared component identity).
                for (index, component) in components.into_iter().enumerate() {
                    let id = DataComponentId::new(declaration.clone(), index as u32);
                    for attribute in &component.attributes {
                        append(
                            AttributeOwnerId::DataComponent(id.clone()),
                            attribute,
                            AttributeAnalysisContext::ModuleInitialization,
                            None,
                            Some(AttributedMember::non_callable(AttributedMemberKind::DataComponent, &component.local_name)),
                        );
                    }
                }
            } else if let Some(cases) = data.cases() {
                for case in cases {
                    let selector = telos_ast::selector::selector_from_variant(case);
                    let callable = CallableId::method(declaration.clone(), selector, crate::identity::DispatchSide::Class);
                    for attribute in &case.attributes {
                        append(
                            AttributeOwnerId::Callable(callable.clone()),
                            attribute,
                            AttributeAnalysisContext::ModuleInitialization,
                            None,
                            Some(AttributedMember::non_callable(AttributedMemberKind::OtherCallable, &case.name)),
                        );
                    }
                }
            }
            continue;
        }
        if let Statement::Function(function) = statement {
            let Some(callable) = crate::module_functions::callable_id_for_function_in(module.clone(), &program.statements, function) else {
                continue;
            };
            let owner = AttributeOwnerId::Callable(callable.clone());
            let member = AttributedMember::of_behavior_member(&function.behavior);
            for attribute in function.behavior.attributes() {
                append(
                    owner.clone(),
                    attribute,
                    AttributeAnalysisContext::ModuleInitialization,
                    None,
                    Some(member.clone()),
                );
            }
            if let telos_ast::ast::BehaviorMember::Method(method) = &function.behavior {
                for (index, param) in method.params.iter().enumerate() {
                    let param_owner = AttributeOwnerId::Parameter {
                        callable: callable.clone(),
                        index: index as u32,
                    };
                    for attribute in &param.attributes {
                        append(
                            param_owner.clone(),
                            attribute,
                            AttributeAnalysisContext::ModuleInitialization,
                            None,
                            Some(AttributedMember::non_callable(AttributedMemberKind::Parameter, &param.name)),
                        );
                    }
                }
            }
            continue;
        }
        let Statement::Class(class) = statement else { continue };
        let declaration = DeclarationId::new(module.clone(), class.name.clone().into());
        for attribute in &class.attributes {
            // Class invariants are retained separately and woven into
            // instance method bodies by core; they are not evaluated as
            // module-initialization attributes.
            if attribute.name == "invariant" {
                continue;
            }
            append(
                AttributeOwnerId::Declaration(declaration.clone()),
                attribute,
                AttributeAnalysisContext::ModuleInitialization,
                None,
                Some(AttributedMember::non_callable(AttributedMemberKind::Class, &class.name)),
            );
        }
        for member in &class.members {
            let (owner, callable) = match member {
                ClassMember::Field(field) => (
                    AttributeOwnerId::Field(FieldId::new(
                        declaration.clone(),
                        field.name.clone(),
                        crate::checker::declaration::syntax_side(field.side),
                    )),
                    None,
                ),
                ClassMember::Method(_) | ClassMember::Initializer(_) | ClassMember::Getter(_) | ClassMember::Setter(_) | ClassMember::Index(_) => {
                    let Some(callable) = crate::checker::declaration_signature::callable_id_for_member_in(&declaration, &class.members, member) else {
                        continue;
                    };
                    (AttributeOwnerId::Callable(callable.clone()), Some(callable))
                }
                ClassMember::StoredProperty(property) => (
                    AttributeOwnerId::StoredProperty(crate::checker::declaration_signature::stored_property_getter_id(&declaration, property)),
                    None,
                ),
                ClassMember::Delegation(_) | ClassMember::TypeMember(_) => continue,
            };
            let shape = AttributedMember::of_member(member);
            for attribute in member.attributes() {
                let contract_context = match (callable.as_ref(), attribute.name.as_str()) {
                    (Some(_), "requires") => Some(AttributeAnalysisContext::RequiresContract),
                    (Some(_), "ensures") => Some(AttributeAnalysisContext::EnsuresContract),
                    (Some(_), "invariant") => Some(AttributeAnalysisContext::ClassInvariant),
                    _ => None,
                };
                if let Some(context) = contract_context {
                    append(owner.clone(), attribute, context, callable.clone(), shape.clone());
                } else {
                    append(owner.clone(), attribute, AttributeAnalysisContext::ModuleInitialization, None, shape.clone());
                }
            }
            if let (Some(callable), ClassMember::Method(method)) = (callable.as_ref(), member) {
                for (index, param) in method.params.iter().enumerate() {
                    let param_owner = AttributeOwnerId::Parameter {
                        callable: callable.clone(),
                        index: index as u32,
                    };
                    for attribute in &param.attributes {
                        append(
                            param_owner.clone(),
                            attribute,
                            AttributeAnalysisContext::ModuleInitialization,
                            None,
                            Some(AttributedMember::non_callable(AttributedMemberKind::Parameter, &param.name)),
                        );
                    }
                }
            }
        }

        // Core weaves each standalone invariant into every non-static method,
        // getter, and setter that has a body. Keep one retained semantic query
        // per consumer callable so receiver and generic context stay canonical.
        for (occurrence, (expression, _range)) in class.invariants.iter().enumerate() {
            for member in &class.members {
                let callable = match member {
                    ClassMember::Method(method) if method.side == telos_ast::ast::MemberSideSyntax::Instance && method.body.is_executable() => {
                        crate::checker::declaration_signature::callable_id_for_member_in(&declaration, &class.members, member)
                    }
                    ClassMember::Getter(getter) if getter.side == telos_ast::ast::MemberSideSyntax::Instance && getter.body.is_executable() => {
                        crate::checker::declaration_signature::callable_id_for_member_in(&declaration, &class.members, member)
                    }
                    ClassMember::Setter(setter) if setter.side == telos_ast::ast::MemberSideSyntax::Instance && setter.body.is_executable() => {
                        crate::checker::declaration_signature::callable_id_for_member_in(&declaration, &class.members, member)
                    }
                    _ => None,
                };
                let Some(callable) = callable else { continue };
                invariant_sites.push(AttributeArgumentSite {
                    id: AttributeArgumentId {
                        owner: AttributeOwnerId::Declaration(declaration.clone()),
                        attribute_name: "invariant".into(),
                        occurrence: occurrence as u32,
                        argument: 0,
                        context: AttributeAnalysisContext::ClassInvariant,
                        consumer_callable: Some(callable.clone()),
                    },
                    module: module.clone(),
                    expression: expression.clone(),
                    callable_context: Some(callable),
                    member: None,
                });
            }
        }
    }
    sites.extend(invariant_sites);
    sites
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::identity::{ModuleComponent, ModulePath, ResolvedProjectId};

    fn module() -> ModuleId {
        ModuleId::resolved(
            ResolvedProjectId::from_raw(71),
            ModulePath::from_components(vec![ModuleComponent::from_identifier("attributes").expect("valid module name")]),
        )
    }

    fn sites(source: &str) -> Vec<AttributeArgumentSite> {
        let parsed = telos_ast::parse(source, 0);
        assert!(parsed.errors.is_empty(), "fixture parse errors: {:#?}", parsed.errors);
        collect_supported_attribute_argument_sites(&module(), &parsed.program)
    }

    #[test]
    fn class_field_and_contract_arguments_get_distinct_semantic_contexts() {
        let sites = sites(
            "@custom(1)\nclass Box {\n  @requires(self.value) read() -> Unit {}\n  @ensures(self.value) read2() -> Unit {}\n  @custom(2) _value: Int\n}\n",
        );

        assert_eq!(sites.len(), 4);
        assert_eq!(sites[0].id.context, AttributeAnalysisContext::ModuleInitialization);
        assert!(matches!(sites[0].id.owner, AttributeOwnerId::Declaration(_)));
        assert_eq!(sites[1].id.context, AttributeAnalysisContext::RequiresContract);
        assert!(matches!(sites[1].id.owner, AttributeOwnerId::Callable(_)));
        assert!(sites[1].callable_context.is_some());
        assert_eq!(sites[2].id.context, AttributeAnalysisContext::EnsuresContract);
        assert!(matches!(sites[2].id.owner, AttributeOwnerId::Callable(_)));
        assert_eq!(sites[3].id.context, AttributeAnalysisContext::ModuleInitialization);
        assert!(matches!(sites[3].id.owner, AttributeOwnerId::Field(_)));
    }

    #[test]
    fn module_function_attributes_use_the_canonical_callable() {
        let source = "@custom(1)\nfn check() -> Unit {}\n";
        let found = sites(source);
        let parsed = telos_ast::parse(source, 0);
        let function = parsed
            .program
            .statements
            .iter()
            .find_map(|statement| match statement {
                Statement::Function(function) => Some(function),
                _ => None,
            })
            .unwrap();
        let callable = crate::module_functions::callable_id_for_function_in(module(), &parsed.program.statements, function).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id.owner, AttributeOwnerId::Callable(callable));
        assert_eq!(found[0].id.context, AttributeAnalysisContext::ModuleInitialization);
        assert!(found[0].callable_context.is_none());
    }

    #[test]
    fn qualified_attribute_sites_preserve_getter_and_factory_construction() {
        let source = "@policies.mode.release\n@policies.mode.release()\nfn check() -> Unit {}\n";
        let found = sites(source);
        assert_eq!(found.len(), 2);
        assert!(found.iter().all(|site| site.id.is_construction()));
        assert_ne!(found[0].id, found[1].id);
        let Expr::GetProperty(getter) = &found[0].expression else {
            panic!("getter expected")
        };
        assert_eq!(getter.property, "release");
        let Expr::GetProperty(receiver) = &getter.object else {
            panic!("nested getter expected")
        };
        assert_eq!(receiver.property, "mode");
        assert!(matches!(&receiver.object, Expr::Var { value, .. } if value == "policies"));
        let Expr::MethodCall(factory) = &found[1].expression else {
            panic!("factory expected")
        };
        assert_eq!(factory.method, "release");
        assert!(factory.args.is_empty());
    }

    #[test]
    fn qualified_attribute_factory_keeps_labeled_arguments() {
        let found = sites("@policies.make(value: 42)\nfn check() -> Unit {}\n");
        let Expr::MethodCall(factory) = &found[0].expression else {
            panic!("factory expected")
        };
        assert_eq!(factory.args.len(), 1);
        assert!(matches!(&factory.args[0], telos_ast::ast::PackItem::Labeled { .. }));
    }

    #[test]
    fn property_shape_checks_require_a_generated_parameter_and_unit_result() {
        let valid = sites("@property(1)\nfn check(value: Int) -> Unit {}\n");
        assert!(crate::testing_attribute::check_property_site(&valid[0]).is_empty());

        let nullary = sites("@property(1)\nfn check() -> Unit {}\n");
        assert_eq!(crate::testing_attribute::check_property_site(&nullary[0]).len(), 1);

        let non_unit = sites("@property(1)\nfn check(value: Int) -> Int { value }\n");
        assert_eq!(crate::testing_attribute::check_property_site(&non_unit[0]).len(), 1);
    }

    #[test]
    fn property_duplicate_occurrences_are_rejected() {
        let found = sites("@property(1)\n@property(2)\nfn check(value: Int) -> Unit {}\n");
        assert_eq!(found.len(), 2);
        assert!(crate::testing_attribute::check_property_site(&found[0]).is_empty());
        assert_eq!(crate::testing_attribute::check_property_site(&found[1]).len(), 1);
    }

    #[test]
    fn argument_identity_does_not_depend_on_source_ranges() {
        let compact = sites("@custom(1)\nclass Box {}\n");
        let shifted = sites("\n\n@custom(1)\nclass Box {}\n");

        assert_eq!(compact[0].id, shifted[0].id);
        assert_ne!(compact[0].expression.range(), shifted[0].expression.range());
    }

    #[test]
    fn repeated_attributes_have_distinct_occurrence_identity() {
        let sites = sites("@custom(1)\n@custom(2)\nclass Box {}\n");

        assert_eq!(sites.len(), 2);
        assert_eq!(sites[0].id.attribute_name, sites[1].id.attribute_name);
        assert_ne!(sites[0].id.occurrence, sites[1].id.occurrence);
    }

    #[test]
    fn class_invariants_are_not_module_initialization_attributes() {
        let sites = sites("@invariant(self.ready)\n@custom(1)\nclass Box {}\n");

        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].id.attribute_name.as_ref(), "custom");
        assert_eq!(sites[0].id.context, AttributeAnalysisContext::ModuleInitialization);
    }

    #[test]
    fn class_invariants_get_distinct_receiver_callable_sites() {
        let sites = sites("class Box {\n  @invariant(self.ready)\n  read() -> Unit {}\n  other() -> Unit {}\n}\n");

        let invariants = sites
            .iter()
            .filter(|site| site.id.context == AttributeAnalysisContext::ClassInvariant)
            .collect::<Vec<_>>();
        assert_eq!(invariants.len(), 2);
        assert!(invariants.iter().all(|site| site.callable_context.is_some()));
        assert_ne!(invariants[0].id.consumer_callable, invariants[1].id.consumer_callable);
        assert_eq!(invariants[0].id.occurrence, 0);
        assert_eq!(invariants[1].id.occurrence, 0);
    }

    #[test]
    fn runtime_guard_contexts_match_compile_mode_stripping() {
        use AttributeAnalysisContext::{ClassInvariant, EnsuresContract, ModuleInitialization, RequiresContract};
        use AttributeExecutionMode::{Debug, Release, Unchecked};

        assert!(ModuleInitialization.is_emitted_in(Debug));
        assert!(ModuleInitialization.is_emitted_in(Release));
        assert!(ModuleInitialization.is_emitted_in(Unchecked));
        assert!(RequiresContract.is_emitted_in(Debug));
        assert!(RequiresContract.is_emitted_in(Release));
        assert!(!RequiresContract.is_emitted_in(Unchecked));
        assert!(EnsuresContract.is_emitted_in(Debug));
        assert!(!EnsuresContract.is_emitted_in(Release));
        assert!(!EnsuresContract.is_emitted_in(Unchecked));
        assert!(ClassInvariant.is_emitted_in(Debug));
        assert!(!ClassInvariant.is_emitted_in(Release));
        assert!(!ClassInvariant.is_emitted_in(Unchecked));
    }
}
