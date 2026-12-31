//! Semantic static definitions, signatures, and alias projection.
//!
//! (LANG007.C4.P2 Task 3)

use crate::declarations::DeclarationTypeTable;
use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic, SemanticSourceSpan};
use crate::identity::{BindingId, DeclarationId, ExpressionId, ModuleId, VariantId};
use crate::member_projection::MemberProjection;
use crate::static_domain::{StaticValueDomain, resolve_static_domain};
use crate::type_alias::TypeAliasInfo;
use crate::types::annotation::{
    GenericBinderSite, TypeFormationOutcome, TypeFormationSite, TypeResolver, lower_scoped_type_alias_form, resolve_generic_signature, resolve_type_form,
};
use crate::types::id::{KindId, TypeParameterId};
use crate::types::parameter::{GenericSignature, TypeParameterOwner};
use crate::types::store::{TypeData, TypeStore};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use telos_ast::ast::{Expr, GenericConstraintSyntax, LexicalBlock, StaticDefinitionBody, TypeAnnotation, TypeDefinitionDef, WhereClauseSyntax};
use telos_common::range::SourceRange;

/// A parameter of a static definition with its semantic static domain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StaticParameter {
    pub name: String,
    /// For kinded parameters, the resolved aggregate kind of the formal argument.
    /// For value parameters, the declared element value type; variadic value
    /// capture is handled separately by the static body/application machinery.
    pub domain: StaticValueDomain,
    pub mode: crate::types::parameter::GenericParameterMode,
    pub index: u32,
    /// Allocated only when `domain` is in the kinded lane (`StaticValueDomain::Kind`).
    /// Ordinary value parameters (Int, Bool, etc.) have `None`.
    pub type_parameter_id: Option<TypeParameterId>,
    pub range: SourceRange,
}

/// The checked signature of a static definition.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticDefinitionSignature {
    pub parameters: Box<[StaticParameter]>,
    pub result_domain: StaticValueDomain,
    /// C3 kinded generic signature bridging kinded parameters only.
    pub generic_signature: Option<GenericSignature>,
    pub where_clause: Option<WhereClauseSyntax>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaticBinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    NotEq,
    Less,
    LessEq,
    Greater,
    GreaterEq,
    And,
    Or,
    Same,
    TypeSubtype,
    TypeEquivalent,
    TypeUnion,
    TypeIntersection,
    TypeFormEqual,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StaticUnaryOp {
    Neg,
    Not,
    BitNot,
    TypeFormHash,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OperationalTarget {
    Declaration(DeclarationId),
    DataConstructor(DeclarationId),
    VariantConstructor(VariantId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OperationalNode {
    Constant(crate::static_value::StaticValueRef),
    ReadParameter(u32),
    ReadLocal(u32),
    ReadStaticConstant(telos_modules::linker::SymbolId),
    WriteLocal(u32, Box<OperationalNode>),
    TypeForm(crate::types::id::TypeId),
    /// A first-class descriptor value, not a kinded result register write.
    TypeValue(crate::types::id::TypeId),
    /// Explicitly adapts a checked kinded-result operational computation into
    /// a first-class descriptor value via `evaluate_reified_type_value`.
    ReifyKindedResult(Box<OperationalNode>),
    /// Explicitly adapts a checked first-class TypeForm value back into the
    /// kinded-result lane. This is the inverse operational boundary of
    /// `ReifyKindedResult`; the evaluator validates that the produced value
    /// actually denotes a type-level entity before publishing the kinded term.
    DenoteTypeValue {
        inner: Box<OperationalNode>,
        expected_kind: crate::types::id::KindId,
    },
    /// Checked proper-type membership. Re-evaluate the canonical relation
    /// after specialization rather than trusting a serialized Boolean proof.
    Membership {
        subject: Box<OperationalNode>,
        target: crate::types::id::TypeId,
        negated: bool,
    },
    /// A checked compiler-owned proof predicate. It carries only the canonical
    /// symbolic goal; evaluation-time proof evidence is captured separately.
    ProofPredicate {
        goal: crate::checker::proof_predicate::ProofPredicateGoal,
        result_type: crate::types::id::TypeId,
    },
    Binary {
        op: StaticBinaryOp,
        left: Box<OperationalNode>,
        right: Box<OperationalNode>,
    },
    Unary {
        op: StaticUnaryOp,
        operand: Box<OperationalNode>,
    },
    StaticApplication {
        application_ordinal: u32,
        arguments: Vec<OperationalNode>,
    },
    StaticConstruction {
        target: OperationalTarget,
        result_type: crate::types::id::TypeId,
        arguments: Vec<OperationalNode>,
    },
    MemberProjection {
        target: Box<OperationalNode>,
        member: Box<str>,
    },
    TypeMemberProjection {
        subject: Box<OperationalNode>,
        selector: crate::types::type_member::TypeMemberSelector,
        arguments: Vec<OperationalNode>,
    },
    If {
        condition: Box<OperationalNode>,
        then_branch: Box<OperationalNode>,
        else_branch: Option<Box<OperationalNode>>,
    },
    Sequence {
        result_type: crate::types::id::TypeId,
        elements: Vec<OperationalNode>,
    },
    Tuple {
        elements: Vec<OperationalNode>,
    },
    Block {
        local_count: u32,
        statements: Vec<OperationalNode>,
        result: Option<Box<OperationalNode>>,
    },
    Return(Option<Box<OperationalNode>>),
    /// The receiver of the executing callable frame.
    ReadReceiver,
    /// A checked call whose exact target, specialization, and evidence are row
    /// `site` of the executing program's call table. `receiver` is absent for
    /// a class-side target, whose receiver is not a static value.
    Call {
        site: u32,
        receiver: Option<Box<OperationalNode>>,
        arguments: Vec<OperationalNode>,
    },
    /// Constructs one live bound Family capability from checked acquisition
    /// evidence. The allocation identity is generated by the owning static
    /// evaluation root when this node executes; it is not part of the program.
    BoundFamily {
        /// Owner-local checked expression ordinal in canonical analysis order.
        provenance: u32,
        receiver: Box<OperationalNode>,
        receiver_type: crate::types::id::TypeId,
        family_type: crate::types::id::TypeId,
        spec: crate::checker::associated::BehavioralFamilySpec,
        viewer: crate::identity::ModuleId,
        members: Box<[crate::identity::CallableId]>,
    },
    /// Activates a previously acquired bound Family. `site` selects the
    /// checker-proven callable row while the Family itself supplies the hidden
    /// receiver and immutable acquisition authority.
    FamilyCall {
        /// Owner-local checked Family application ordinal.
        provenance: u32,
        site: u32,
        family: Box<OperationalNode>,
        family_type: crate::types::id::TypeId,
        operation: crate::types::family::FamilyOperationShape,
        arguments: Vec<OperationalNode>,
    },
    /// Direct immutable slot read on the current exact-case receiver.
    VariantSlotRead(crate::identity::VariantFieldId),
    /// Projection of the declared data component at `index`.
    ComponentProjection {
        target: Box<OperationalNode>,
        index: u32,
    },
    /// A lexical `while` loop; its value is unit.
    While {
        condition: Box<OperationalNode>,
        body: Box<OperationalNode>,
    },
    /// Leaves the innermost enclosing loop.
    Break,
    /// Continues the innermost enclosing loop.
    Continue,
    /// A checked `match`; arm patterns are rows of the executing program's
    /// pattern table.
    Match {
        scrutinee: Box<OperationalNode>,
        arms: Vec<OperationalMatchArm>,
    },
    /// `throw`: a static raise. The raised value is never constructed
    /// (Static Evaluation §15.1).
    Raise,
}

/// One arm of an operational `match`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OperationalMatchArm {
    /// Row of the executing program's pattern table.
    pub pattern: u32,
    /// The arm body, evaluated with the pattern's bindings stored.
    pub body: OperationalNode,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CanonicalCheckedStaticApplication {
    pub id: StaticApplicationId,
    pub source_range: SourceRange,
    pub target: DeclarationId,
    pub signature: StaticDefinitionSignature,
    pub arguments: Box<[CanonicalStaticApplicationArgument]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CanonicalStaticApplicationArgument {
    KindedTerm { parameter_index: u32, term: crate::types::id::TypeId },
    KindedExpression { parameter_index: u32, application_ordinal: u32 },
    Value { parameter_index: u32 },
}

/// One row of a canonical static definition program's owned pattern table.
#[derive(Clone, Debug, PartialEq)]
pub struct CanonicalStaticPattern {
    /// The checker's frozen pattern resolution.
    pub pattern: crate::types::proof::FrozenPatternResolution,
    /// Source-ordered arm index within the owning `match`.
    pub arm_index: u32,
    /// Local slots receiving the pattern's bindings.
    pub bindings: Box<[(BindingId, u32)]>,
}

/// Source-independent executable owner derived from one checked static body.
/// The body-local application rows remain the authority for target and checked
/// signature; operational nodes carry only their ordinal within this owner.
#[derive(Clone, Debug, PartialEq)]
pub struct CanonicalStaticProgram {
    pub owner: StaticBodyId,
    pub parameter_count: u32,
    pub local_count: u32,
    pub root: OperationalNode,
    pub applications: Arc<[CanonicalCheckedStaticApplication]>,
    pub patterns: Arc<[CanonicalStaticPattern]>,
    pub local_proof_graph: Arc<crate::types::proof::CallableProofGraph>,
    pub kinded_parameters: Arc<[u32]>,
    pub static_constant_reads: Arc<[telos_modules::linker::SymbolId]>,
    pub dependencies: Arc<[crate::checker::analysis::SemanticDependency]>,
    pub result: StaticValueDomain,
    pub input_fingerprint: crate::db::key::InputFingerprint,
    pub module_binding_fingerprint: Option<crate::db::key::ProductFingerprint>,
}

/// Compatibility name for the operational root carried by existing artifact
/// codec helpers. The canonical program is the owner, not a detached template.
pub type OperationalTemplate = CanonicalStaticProgram;

/// Body representation of a static definition.
#[derive(Clone, Debug)]
pub enum StaticDefinitionBodyRepr {
    /// Legacy/direct type form body.
    TypeForm(TypeAnnotation),
    /// Ordinary expression body.
    Expression(Expr),
    /// Lexical block body.
    Block(LexicalBlock),
    /// Source-independent operational template for persistent compiler artifacts.
    Operational(std::sync::Arc<OperationalTemplate>),
}

impl StaticDefinitionBodyRepr {
    pub fn range(&self) -> SourceRange {
        match self {
            Self::TypeForm(ann) => ann.range,
            Self::Expression(expr) => expr.range(),
            Self::Block(block) => block.range,
            Self::Operational(_) => telos_common::range::SourceRange::default(),
        }
    }
}

/// Checked semantic static definition product.
#[derive(Clone, Debug)]
pub struct StaticDefinition {
    pub id: DeclarationId,
    pub signature: StaticDefinitionSignature,
    pub body: StaticDefinitionBodyRepr,
    pub source_range: SourceRange,
}

/// Stable owner identity for checked static-body facts.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticBodyId(pub DeclarationId);

impl StaticBodyId {
    pub fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        Ok(Self(self.0.clone_with_allocation_budget(allocations)?))
    }
}

/// Query-local identity for one nested static-definition application in a
/// checked static body. The ordinal follows the body's structural walk; source
/// ranges remain provenance and are not used as target identity.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticApplicationId {
    pub body: StaticBodyId,
    pub ordinal: u32,
}

impl StaticApplicationId {
    pub fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        Ok(Self {
            body: self.body.clone_with_allocation_budget(allocations)?,
            ordinal: self.ordinal,
        })
    }
}

/// One already-checked argument aligned with its target parameter.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedStaticApplicationArgument {
    /// A kinded argument resolved through the canonical TypeStore.
    Kinded { parameter_index: u32, term: crate::types::id::TypeId },
    /// A kinded argument whose TypeForm is itself a checked static application.
    KindedExpression { parameter_index: u32, expression: ExpressionId },
    /// An ordinary value argument whose expression has ordinary checker facts.
    Value { parameter_index: u32, expression: ExpressionId },
}

/// Exact checked target and signature for one nested static application.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedStaticApplication {
    pub id: StaticApplicationId,
    /// Enclosing checked TypeForm expression.
    pub expression: ExpressionId,
    /// Application syntax site, retained only as provenance for diagnostics and
    /// the evaluator's AST continuation lookup.
    pub source_range: SourceRange,
    pub target: DeclarationId,
    pub signature: StaticDefinitionSignature,
    /// Arguments are retained in target parameter order.
    pub arguments: Box<[CheckedStaticApplicationArgument]>,
}

/// Application evidence owned by a CallableAnalysis, keyed by its local
/// ExpressionId. Unlike StaticApplicationId, this does not pretend that
/// an overloaded callable is a declaration-owned static body.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckedCallableStaticApplication {
    pub source_range: SourceRange,
    pub target: DeclarationId,
    pub signature: StaticDefinitionSignature,
    pub arguments: Box<[CheckedStaticApplicationArgument]>,
}

/// Stable payload identity selected by ordinary constructor checking.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedStaticPayloadId {
    DataComponent(crate::identity::DataComponentId),
    VariantField(crate::identity::VariantFieldId),
    PackPositional(u32),
    PackLabeled(Box<str>),
    PackExpansion(telos_ast::ast::ExpansionMode),
}

/// One source argument paired with the canonical payload it initializes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedStaticConstructionArgument {
    pub expression: ExpressionId,
    pub payload: CheckedStaticPayloadId,
}

/// Exact ordinary-checker constructor selection for one static-body expression.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedStaticConstruction {
    pub expression: ExpressionId,
    pub target: crate::identity::InvocationTargetId,
    pub result_type: crate::types::id::TypeId,
    pub arguments: Box<[CheckedStaticConstructionArgument]>,
}

/// Canonical member-projection request attached to one checked static-body site.
pub type CheckedStaticMemberProjectionIndex = BTreeMap<ExpressionId, MemberProjection>;

/// Ordinary checker products and evaluator layout for one static definition body.
#[derive(Clone, Debug)]
pub struct CheckedStaticBody {
    pub owner: StaticBodyId,
    /// Source ranges proven unreachable by the checker, not missing analysis.
    pub unreachable_statements: Arc<std::collections::BTreeSet<SourceRange>>,
    pub root: StaticDefinitionBodyRepr,
    pub expressions: Arc<crate::checker::analysis::ExpressionAnalysisIndex>,
    pub bindings: Arc<crate::checker::analysis::BindingAnalysisIndex>,
    pub static_operations: Arc<crate::static_intrinsic::StaticOperationResolutionIndex>,
    /// Exact target/signature/domain facts for nested static applications.
    pub static_applications: Arc<[CheckedStaticApplication]>,
    /// Exact checked constructor selection and payload mapping by expression.
    pub static_constructions: Arc<BTreeMap<ExpressionId, CheckedStaticConstruction>>,
    /// Canonical structural member-projection requests by checked expression site.
    pub member_projections: Arc<CheckedStaticMemberProjectionIndex>,
    /// Lowered operational type-member projections that reference value-domain static parameters.
    pub type_member_projections: Arc<BTreeMap<ExpressionId, OperationalNode>>,
    /// Ordinary associated-resolution facts for expressions owned by this body.
    pub associated_resolutions: Arc<crate::checker::associated::AssociatedResolutionIndex>,
    /// Checked reference candidates and dispatch authority for static execution.
    pub callable_reference_resolutions: Arc<crate::checker::associated::CallableReferenceResolutionIndex>,
    /// Exact checked activation products for first-class Family values.
    pub family_applications: Arc<crate::checker::associated::FamilyApplicationResolutionIndex>,
    pub sequence_literals: Arc<crate::checker::analysis::SequenceLiteralResolutionIndex>,
    /// Checker-issued source-ordered Tuple construction authority for this body.
    pub tuple_constructions: Arc<crate::checker::analysis::TupleConstructionResolutionIndex>,
    /// Certified membership decisions for expression type tests.
    pub type_tests: Arc<crate::checker::type_test::TypeTestAnalysisIndex>,
    pub match_resolutions: Arc<crate::types::proof::FrozenMatchResolutionIndex>,
    pub pattern_site_resolutions: Arc<crate::types::proof::FrozenPatternSiteResolutionIndex>,
    pub match_test_resolutions: Arc<crate::types::proof::FrozenMatchTestResolutionIndex>,
    /// Owner-local definitions for every frozen rigid referenced by these proofs.
    pub local_proof_graph: Arc<crate::types::proof::CallableProofGraph>,
    pub static_iteration_lanes: Arc<crate::checker::static_iteration::StaticIterationLaneResolutionIndex>,
    /// Exact expression, nested-lane, and proof products by static iteration path.
    pub static_iteration_products: Arc<crate::checker::static_iteration::StaticIterationScopedProductIndex>,
    pub proof_predicates: Arc<crate::checker::proof_predicate::ProofPredicateResolutionIndex>,
    pub parameter_bindings: Arc<BTreeMap<u32, BindingId>>,
    pub kinded_parameters: Arc<BTreeMap<u32, TypeParameterId>>,
    pub local_slots: Arc<BTreeMap<BindingId, u32>>,
    /// Body-local IDs seeded from stable module constant identities.
    pub static_constant_bindings: Arc<BTreeMap<BindingId, telos_modules::linker::SymbolId>>,
    /// Stable constants read by this checked body, in identity order.
    pub static_constant_reads: Arc<[telos_modules::linker::SymbolId]>,
    /// Content fingerprint of the module binding facts used to seed this body.
    pub module_binding_fingerprint: Option<crate::db::key::ProductFingerprint>,
    /// Fingerprint of definition source/signature plus phase-readable inputs.
    pub input_fingerprint: crate::db::key::InputFingerprint,
    pub dependencies: Arc<[crate::checker::analysis::SemanticDependency]>,
    pub result: StaticValueDomain,
    pub diagnostics: Arc<[SemanticDiagnostic]>,
}

/// Product wrapper published by static definition queries.
#[derive(Clone, Debug)]
pub struct StaticDefinitionProduct {
    pub definition: Arc<StaticDefinition>,
    pub diagnostics: Arc<[SemanticDiagnostic]>,
    /// Optimized projection for Type-valued definitions compatible with C3 alias machinery.
    pub alias_info: Option<Arc<TypeAliasInfo>>,
    /// Source-independent executable authority derived from the checked body.
    /// Imported products always carry this and have no source checked body.
    pub canonical_program: Option<Arc<CanonicalStaticProgram>>,
    /// Composed snapshot view of the distinct cached ordinary-checker body.
    pub checked_body: Option<Arc<CheckedStaticBody>>,
}

/// Table storing static definitions by declaration ID and module.
#[derive(Clone, Debug, Default)]
pub struct StaticDefinitionTable {
    parent: Option<Arc<Self>>,
    definitions: crate::ordered_map::OrderedMap<DeclarationId, Arc<StaticDefinitionProduct>>,
    module_definitions: BTreeMap<ModuleId, BTreeSet<DeclarationId>>,
}

impl StaticDefinitionTable {
    pub(crate) fn from_frozen_entries_with_allocation_budget(
        entries: Vec<(DeclarationId, Arc<StaticDefinitionProduct>)>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, crate::ordered_map::FrozenOrderedMapError> {
        Ok(Self {
            definitions: crate::ordered_map::OrderedMap::from_frozen_entries_with_allocation_budget(entries, allocations)?,
            ..Self::default()
        })
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Attaches the immutable canonical definitions without copying their entries.
    pub fn with_parent(parent: Arc<Self>) -> Self {
        Self {
            parent: Some(parent),
            ..Self::default()
        }
    }

    /// Number of workspace-owned definitions, excluding the canonical parent.
    pub fn local_len(&self) -> usize {
        self.definitions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.local_len() == 0 && self.parent.as_ref().is_none_or(|parent| parent.is_empty())
    }

    pub fn insert(&mut self, product: Arc<StaticDefinitionProduct>) {
        let decl = product.definition.id.clone();
        assert!(
            !self.parent.as_ref().is_some_and(|parent| parent.contains_key(&decl)),
            "cannot overwrite a canonical static definition"
        );
        self.module_definitions.entry(decl.module.clone()).or_default().insert(decl.clone());
        self.definitions.insert(decl, product);
    }

    pub fn remove_module(&mut self, module: &ModuleId) {
        if let Some(declarations) = self.module_definitions.remove(module) {
            for declaration in declarations {
                self.definitions.remove(&declaration);
            }
        }
    }

    pub fn remove(&mut self, declaration: &DeclarationId) {
        if self.definitions.remove(declaration).is_some() {
            if let Some(decls) = self.module_definitions.get_mut(&declaration.module) {
                decls.remove(declaration);
                if decls.is_empty() {
                    self.module_definitions.remove(&declaration.module);
                }
            }
        }
    }

    pub fn get(&self, declaration: &DeclarationId) -> Option<&Arc<StaticDefinitionProduct>> {
        self.definitions
            .get(declaration)
            .or_else(|| self.parent.as_ref().and_then(|parent| parent.get(declaration)))
    }

    pub fn contains_key(&self, declaration: &DeclarationId) -> bool {
        self.get(declaration).is_some()
    }

    /// Iterates canonical and local definitions in stable parent-then-local order.
    pub fn iter(&self) -> Box<dyn Iterator<Item = (&DeclarationId, &Arc<StaticDefinitionProduct>)> + '_> {
        match &self.parent {
            Some(parent) => Box::new(parent.iter().chain(self.definitions.iter())),
            None => Box::new(self.definitions.iter()),
        }
    }
}

/// Resolves a static definition from its AST declaration into a semantic product,
/// allocating TypeParameterIds only for kinded parameters and creating a C3 TypeAliasInfo
/// projection if compatible.
pub fn resolve_static_definition(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    resolver: &dyn TypeResolver,
    site: &TypeFormationSite,
    def: &TypeDefinitionDef,
    module_id: &ModuleId,
    dependencies: Box<[DeclarationId]>,
    diagnostics: &mut Vec<SemanticDiagnostic>,
) -> Option<StaticDefinitionProduct> {
    if matches!(&def.body, StaticDefinitionBody::Intrinsic { .. }) {
        return None;
    }
    let declaration_id = DeclarationId::new(module_id.clone(), def.name.clone().into());

    let mut parameters = Vec::with_capacity(def.parameters.len());
    let mut kinded_params = Vec::new();
    let mut kinded_indices = Vec::new();
    let mut value_param_names = BTreeSet::new();

    for (i, param) in def.parameters.iter().enumerate() {
        let domain = if let Some(domain_syntax) = &param.domain {
            match resolve_static_domain(store, declarations, resolver, site, domain_syntax, diagnostics) {
                TypeFormationOutcome::Ready(domain) => domain,
                _ => StaticValueDomain::Kind(KindId::TYPE),
            }
        } else {
            StaticValueDomain::Kind(KindId::TYPE)
        };

        if domain.is_kind() {
            kinded_params.push(param.to_generic_parameter());
            kinded_indices.push(i);
        } else {
            value_param_names.insert(param.name.clone());
        }

        let mode = crate::types::parameter::GenericParameterMode::from_expansion(param.mode);

        parameters.push(StaticParameter {
            name: param.name.clone(),
            domain,
            mode,
            index: i as u32,
            type_parameter_id: None,
            range: param.range,
        });
    }

    // Diagnose any value parameters appearing in type-level where constraints
    let sanitized_where_clause = if let Some(where_clause) = &def.where_clause {
        let mut valid_constraints = Vec::new();
        let mut had_value_param = false;
        for constraint in &where_clause.constraints {
            let mut mentions_value_param = false;
            match constraint {
                GenericConstraintSyntax::Subtype { lower, upper, range }
                | GenericConstraintSyntax::Equivalent {
                    left: lower,
                    right: upper,
                    range,
                } => {
                    if let telos_ast::ast::TypeAnnotationExpr::Reference(r) = &lower.expr {
                        if value_param_names.contains(&r.root) {
                            mentions_value_param = true;
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                format!("value parameter `{}` cannot appear in type-level constraints", r.root),
                                *range,
                            ));
                        }
                    }
                    if let telos_ast::ast::TypeAnnotationExpr::Reference(r) = &upper.expr {
                        if value_param_names.contains(&r.root) {
                            mentions_value_param = true;
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                format!("value parameter `{}` cannot appear in type-level constraints", r.root),
                                *range,
                            ));
                        }
                    }
                }
                GenericConstraintSyntax::Conforms { subject, range, .. } => {
                    if let telos_ast::ast::TypeAnnotationExpr::Reference(r) = &subject.expr {
                        if value_param_names.contains(&r.root) {
                            mentions_value_param = true;
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::AnnotationUnsupported,
                                format!("value parameter `{}` cannot appear in trait conformance constraints", r.root),
                                *range,
                            ));
                        }
                    }
                }
                GenericConstraintSyntax::KindFact { subject, range, .. } => {
                    if value_param_names.contains(subject) {
                        mentions_value_param = true;
                        diagnostics.push(SemanticDiagnostic::error_in(
                            module_id.clone(),
                            DiagnosticCode::AnnotationUnsupported,
                            format!("value parameter `{}` cannot appear in kind fact constraints", subject),
                            *range,
                        ));
                    }
                }
                GenericConstraintSyntax::Invalid { .. } => {}
            }
            if mentions_value_param {
                had_value_param = true;
            } else {
                valid_constraints.push(constraint.clone());
            }
        }
        if had_value_param && valid_constraints.is_empty() {
            None
        } else if had_value_param {
            Some(WhereClauseSyntax {
                constraints: valid_constraints,
                range: where_clause.range,
            })
        } else {
            Some(where_clause.clone())
        }
    } else {
        None
    };

    let generic_signature = if kinded_params.is_empty() {
        None
    } else {
        let outcome = resolve_generic_signature(
            store,
            declarations,
            resolver,
            site,
            TypeParameterOwner::Declaration(declaration_id.clone()),
            GenericBinderSite::TypeAlias,
            &kinded_params,
            sanitized_where_clause.as_ref(),
            diagnostics,
        );
        match outcome {
            TypeFormationOutcome::Ready(sig) => {
                for (&idx, &param_id) in kinded_indices.iter().zip(sig.parameters.iter()) {
                    let resolved = store.type_parameter(param_id);
                    // The initial domain was resolved from the inline element
                    // annotation. Kinded formal arguments use the finalized
                    // aggregate kind (including explicit where kind facts).
                    parameters[idx].domain = StaticValueDomain::Kind(resolved.kind);
                    parameters[idx].type_parameter_id = Some(param_id);
                }
                Some(sig)
            }
            TypeFormationOutcome::Dynamic => {
                diagnostics.push(SemanticDiagnostic::error_in(
                    module_id.clone(),
                    DiagnosticCode::AnnotationUnsupported,
                    "generic signature depends on a dynamic type-form boundary",
                    def.range,
                ));
                None
            }
            _ => None,
        }
    };

    let mut result_domain = if let Some(domain_syntax) = &def.result_domain {
        match resolve_static_domain(store, declarations, resolver, site, domain_syntax, diagnostics) {
            TypeFormationOutcome::Ready(domain) => domain,
            _ => StaticValueDomain::Kind(KindId::TYPE),
        }
    } else {
        StaticValueDomain::Kind(KindId::TYPE)
    };

    let body_repr = match &def.body {
        StaticDefinitionBody::Expression(expr) => match &**expr {
            Expr::TypeForm(ann) => StaticDefinitionBodyRepr::TypeForm((**ann).clone()),
            _ => StaticDefinitionBodyRepr::Expression((**expr).clone()),
        },
        StaticDefinitionBody::Block(block) => StaticDefinitionBodyRepr::Block(block.clone()),
        StaticDefinitionBody::Intrinsic { .. } => return None,
    };

    // Compatibility projection for transparent type aliases
    let explicit_result_kind = def.result_domain.is_some();
    let alias_info = if let StaticValueDomain::Kind(expected_kind) = result_domain {
        if let StaticDefinitionBodyRepr::TypeForm(ref ann) = body_repr {
            if kinded_params.len() == parameters.len() {
                // Tier-0 knot: the canonical `Type` alias is recognized by identity and
                // maps to the store's proper-type classifier, so `TypeForm<Kind::Type>`
                // (which needs `Kind`'s static cases) is never evaluated during bootstrap.
                let is_canonical_type_alias = generic_signature.is_none()
                    && crate::typing_builtins::TypingBuiltins::shared().and_then(|builtins| builtins.classify(&declaration_id))
                        == Some(crate::typing_builtins::TypingBuiltin::TypeAlias);
                let form_outcome = if is_canonical_type_alias {
                    TypeFormationOutcome::Ready(store.type_classifier())
                } else {
                    match generic_signature.as_ref() {
                        Some(sig) => lower_scoped_type_alias_form(store, declarations, resolver, site, sig, ann, diagnostics),
                        None => resolve_type_form(store, declarations, resolver, site, ann, diagnostics),
                    }
                };
                match form_outcome {
                    TypeFormationOutcome::Ready(form_type_id) => {
                        let actual_result_kind = match store.get(form_type_id) {
                            TypeData::Lambda(lambda_id) => store.arena().get_lambda(*lambda_id).result_kind,
                            _ => store.kind_of(form_type_id),
                        };
                        if explicit_result_kind && expected_kind != actual_result_kind {
                            diagnostics.push(SemanticDiagnostic::error_in(
                                module_id.clone(),
                                DiagnosticCode::AnnotationUnresolved,
                                format!(
                                    "static definition body has kind {}, expected {}",
                                    store.format_kind(actual_result_kind),
                                    store.format_kind(expected_kind)
                                ),
                                def.body.range(),
                            ));
                            None
                        } else {
                            if !explicit_result_kind {
                                result_domain = StaticValueDomain::Kind(actual_result_kind);
                            }
                            let actual_kind = store.kind_of(form_type_id);
                            Some(Arc::new(TypeAliasInfo {
                                declaration: declaration_id.clone(),
                                kind: actual_kind,
                                kind_shape: store.format_kind(actual_kind).into_boxed_str(),
                                generic_signature: generic_signature.clone(),
                                form: form_type_id,
                                structural_form: store.format_type(form_type_id).into_boxed_str(),
                                dependencies,
                                source: SemanticSourceSpan::new(module_id.clone(), def.range),
                            }))
                        }
                    }
                    _ => None,
                }
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    let signature = StaticDefinitionSignature {
        parameters: parameters.into_boxed_slice(),
        result_domain,
        generic_signature,
        where_clause: def.where_clause.clone(),
    };

    let definition = Arc::new(StaticDefinition {
        id: declaration_id,
        signature,
        body: body_repr,
        source_range: def.range,
    });

    Some(StaticDefinitionProduct {
        definition,
        diagnostics: Arc::from(diagnostics.as_slice()),
        alias_info,
        canonical_program: None,
        checked_body: None,
    })
}
