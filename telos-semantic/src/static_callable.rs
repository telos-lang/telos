//! Canonical static programs for Telos-bodied callables (Static Evaluation §15).
//!
//! A callable program is lowered from the ordinary checked [`CallableAnalysis`]
//! of one callable and its source body. Lowering consumes the checker's
//! products and never re-resolves a name, a selector, or an operator:
//!
//! - every call-shaped expression becomes an [`OperationalNode::Call`] whose
//!   call-table row carries the checker's exact callable, specialization, and
//!   trait evidence;
//! - data constructions, variant constructions, and component reads follow
//!   the associated resolution recorded for the expression;
//! - `match` arms carry the checker's frozen pattern resolutions.
//!
//! A construct outside the static subset of §15.1 blocks the whole program
//! with the construct's range. Blocking is a property of the body; whether a
//! call reaches the blocked construct is decided by the evaluator.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use telos_ast::ast::{
    BehaviorMember, BinaryExpr, BinaryOp, ClassMember, Expr, ImplMember, InitializerDef, LetExpr, LexicalBlock, MatchArmBody, MemberBody, PackItem, Pattern,
    Statement,
};
use telos_common::range::SourceRange;
use telos_modules::linker::SymbolId;

use crate::associated::AssociatedMemberId;
use crate::checker::analysis::{CallSpecialization, CallableAnalysis, CallableBindingOrigin, ExpressionAnalysis};
use crate::checker::associated::AssociatedResolutionKind;
use crate::identity::{BindingId, CallableId, DispatchSide, ExpressionId, InvocationTargetId};
use crate::impls::RequirementSelectionTemplate;
use crate::static_definition::{OperationalMatchArm, OperationalNode, OperationalTarget};
use crate::static_value::StaticValueStore;
use crate::trait_dispatch::TraitDispatchSite;
use crate::types::proof::FrozenPatternResolution;

/// How a call site selects the callable that executes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaticCallDispatch {
    /// The checker selected the site's target exactly.
    Exact,
    /// The checker selected a trait requirement through a generic conformance
    /// assumption of the enclosing callable. The executing frame's conformance
    /// evidence names the witness.
    Assumed {
        /// The assumed conformance, in the enclosing callable's generic terms.
        conformance: crate::generic_evidence::GenericConformanceKey,
        /// The selected requirement of that conformance's trait.
        requirement: crate::traits::TraitRequirementId,
    },
}

/// One row of a program's call table.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StaticCallSite {
    /// The callable selected by the checker. For an assumed trait dispatch
    /// this is the requirement's callable; the witness is chosen at execution.
    pub target: CallableId,
    /// Canonical generic arguments and conformance bindings of the call.
    pub specialization: Option<CallSpecialization>,
    /// How the executing callable is selected.
    pub dispatch: StaticCallDispatch,
    /// The selected conditional inherent implementation, with its exact impl
    /// bindings and conformance provenance.
    pub conditional: Option<crate::dispatch::ConditionalSelectedCallCapability>,
    /// The checked type of the call expression, in the caller's generic terms.
    pub result_type: Option<crate::types::id::TypeId>,
    /// The call expression's source range.
    pub source_range: SourceRange,
}

/// One row of a program's pattern table.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticCallablePattern {
    /// The checker's frozen pattern resolution.
    pub pattern: FrozenPatternResolution,
    /// Exact checked match-expression row from which `pattern` was read.
    pub match_expression: ExpressionId,
    /// Arm within that checked match row.
    pub arm_index: u32,
    /// Local slots receiving the pattern's bindings.
    pub bindings: Box<[(BindingId, u32)]>,
}

/// An application row owned by a static callable program. The program's
/// CallableId and row ordinal jointly identify it; declaration-owned static
/// body identities are intentionally not reused.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticCallableApplicationSite {
    pub expression: ExpressionId,
    pub source_range: SourceRange,
    pub target: crate::identity::DeclarationId,
    pub signature: crate::static_definition::StaticDefinitionSignature,
    pub arguments: Box<[crate::static_definition::CanonicalStaticApplicationArgument]>,
}

/// Executable static program of one Telos-bodied callable.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticCallableProgram {
    /// The callable this program executes.
    pub callable: CallableId,
    /// Number of ordinary value parameters, excluding the receiver.
    pub parameter_count: u32,
    /// Number of body-local slots.
    pub local_count: u32,
    /// The body.
    pub root: OperationalNode,
    /// Checked call sites, indexed by [`OperationalNode::Call::site`].
    pub calls: Arc<[StaticCallSite]>,
    /// Owner-local application rows for OperationalNode::StaticApplication.
    pub applications: Arc<[StaticCallableApplicationSite]>,
    /// Checked `match` patterns, indexed by [`OperationalMatchArm::pattern`].
    pub patterns: Arc<[StaticCallablePattern]>,
    /// Module `const` bindings read by the body.
    pub static_constant_reads: Arc<[SymbolId]>,
}

/// Why a callable body is outside the static subset (§15.1).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaticBlockReason {
    /// The callable has no Telos body available to the compiler.
    NoBody,
    /// The callable is not static-callable for another reason.
    NotStaticCallable,
    /// The body reads a module runtime binding.
    RuntimeBindingRead(SymbolId),
    /// The expression has no exact checked callable or construction authority.
    MissingAuthority,
    /// Same-range analyses disagree on the selected authority.
    AmbiguousAuthority,
    /// A send whose target is chosen at runtime.
    DynamicSend,
    /// The call selected a conditional inherent implementation.
    ConditionalDispatch,
    /// A call enters another package without its declared static contract.
    CrossPackageNonConst,
    /// Class instantiation outside a `throw`.
    ClassInstantiation,
    /// A syntactic construct outside the static subset.
    Construct(&'static str),
}

impl std::fmt::Display for StaticBlockReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoBody => f.write_str("the callable has no static body"),
            Self::NotStaticCallable => f.write_str("the callable is not static-callable"),
            Self::RuntimeBindingRead(symbol) => write!(f, "reads runtime module binding `{}`", symbol.name),
            Self::MissingAuthority => f.write_str("the expression has no exact checked authority"),
            Self::AmbiguousAuthority => f.write_str("the expression has ambiguous checked authority"),
            Self::DynamicSend => f.write_str("a Dynamic send is not static"),
            Self::ConditionalDispatch => f.write_str("conditional dispatch is not static"),
            Self::CrossPackageNonConst => f.write_str("a cross-package static call requires a declared `const` callee"),
            Self::ClassInstantiation => f.write_str("class instantiation is not static"),
            Self::Construct(construct) => write!(f, "{construct} is not static"),
        }
    }
}

/// The construct that blocks a callable body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StaticBlock {
    /// The callable whose body is blocked.
    pub callable: CallableId,
    /// The blocking construct's range in that callable's module.
    pub range: SourceRange,
    /// Why the construct blocks.
    pub reason: StaticBlockReason,
}

/// Lowering result for one callable.
#[derive(Clone, Debug, PartialEq)]
pub enum StaticCallableLowering {
    /// The body is inside the static subset.
    Program(Arc<StaticCallableProgram>),
    /// The body is outside the static subset.
    Blocked(StaticBlock),
}

/// Executable static programs of every callable reachable from a static use.
#[derive(Clone, Debug, Default)]
pub struct StaticCallableProgramTable {
    entries: Arc<crate::parent_map::ParentMap<CallableId, StaticCallableLowering>>,
}

impl StaticCallableProgramTable {
    /// Publishes validated portable programs with allocation-accounted map storage.
    /// Duplicate owners are rejected before the table becomes authoritative.
    pub fn from_frozen_entries_with_allocation_budget(
        entries: Vec<(CallableId, StaticCallableLowering)>,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, crate::parent_map::FrozenParentMapError> {
        let entries = crate::parent_map::ParentMap::from_frozen_entries_with_allocation_budget(entries, allocations)?;
        Ok(Self {
            entries: allocations.arc(entries).map_err(crate::parent_map::FrozenParentMapError::Allocation)?,
        })
    }

    /// Shares immutable imported authority; new entries belong only to this table.
    pub fn with_parent(parent: Arc<Self>) -> Self {
        Self {
            entries: Arc::new(crate::parent_map::ParentMap::with_parent(Arc::clone(&parent.entries))),
        }
    }

    /// Inserts one source-owned or validated imported lowering.
    /// Canonical parent identities cannot be overwritten.
    pub fn insert(&mut self, callable: CallableId, lowering: StaticCallableLowering) -> Option<StaticCallableLowering> {
        Arc::make_mut(&mut self.entries).insert(callable, lowering)
    }

    /// The lowering of `callable`, if it was reached.
    pub fn get(&self, callable: &CallableId) -> Option<&StaticCallableLowering> {
        self.entries.get(callable)
    }

    /// Every reached callable and its lowering.
    pub fn iter(&self) -> impl Iterator<Item = (&CallableId, &StaticCallableLowering)> {
        self.entries.iter()
    }

    /// Lowers every checked callable body in `bodies`.
    ///
    /// Witness selection through an assumed conformance depends on the
    /// caller's evidence, so the table covers every callable body of the
    /// analyzed source modules rather than a statically reachable subset.
    /// `is_static_constant` decides whether a module binding is a `const`.
    pub fn build<'s>(
        bodies: impl IntoIterator<Item = (&'s CallableAnalysis, CallableBodySyntax<'s>)>,
        is_static_constant: &dyn Fn(&SymbolId) -> bool,
        is_static_algebraic: &dyn Fn(&crate::identity::DeclarationId) -> bool,
        values: &mut StaticValueStore,
    ) -> Self {
        let mut table = Self::default();
        for (analysis, syntax) in bodies {
            let lowering = lower_callable(analysis, syntax, is_static_constant, is_static_algebraic, values);
            table.insert(analysis.callable.clone(), lowering);
        }
        table
    }

    /// Copy-on-write variant of [`Self::build`] that avoids cloning `values`
    /// when every lowered literal is already interned.
    pub fn build_cow<'s>(
        bodies: impl IntoIterator<Item = (&'s CallableAnalysis, CallableBodySyntax<'s>)>,
        is_static_constant: &dyn Fn(&SymbolId) -> bool,
        is_static_algebraic: &dyn Fn(&crate::identity::DeclarationId) -> bool,
        values: &mut Arc<StaticValueStore>,
    ) -> Self {
        let mut table = Self::default();
        for (analysis, syntax) in bodies {
            let lowering = lower_callable_with_sink(analysis, syntax, is_static_constant, is_static_algebraic, StaticValueSink::Cow(values));
            table.insert(analysis.callable.clone(), lowering);
        }
        table
    }
}

/// Source syntax of one callable body.
#[derive(Clone, Copy, Debug)]
pub struct CallableBodySyntax<'s> {
    /// Source-preserving executable body form.
    pub body: CallableBodyContent<'s>,
    /// Whether the member is a class constructor.
    pub is_constructor: bool,
}

/// The syntax-level body payload indexed for one semantic callable.
#[derive(Clone, Copy, Debug)]
pub enum CallableBodyContent<'s> {
    /// A statement block body.
    Block(&'s [Statement]),
    /// An expression body, retained as an expression node.
    Expression(&'s Expr),
}

/// Indexes every Telos-bodied member of `statements` by its declaration range,
/// which is the `body_range` of its [`CallableAnalysis`].
pub fn index_callable_bodies(statements: &[Statement]) -> BTreeMap<(usize, usize), CallableBodySyntax<'_>> {
    fn add<'s>(index: &mut BTreeMap<(usize, usize), CallableBodySyntax<'s>>, range: SourceRange, body: &'s MemberBody, is_constructor: bool) {
        let body = match body {
            MemberBody::Block(statements) => CallableBodyContent::Block(statements),
            MemberBody::Expression(expression) => CallableBodyContent::Expression(expression),
            MemberBody::Declaration => return,
        };
        index.insert((range.start, range.end), CallableBodySyntax { body, is_constructor });
    }
    fn behavior<'s>(index: &mut BTreeMap<(usize, usize), CallableBodySyntax<'s>>, member: &'s BehaviorMember) {
        match member {
            BehaviorMember::Method(method) => add(index, method.range, &method.body, false),
            BehaviorMember::Getter(getter) => add(index, getter.range, &getter.body, false),
            BehaviorMember::Setter(setter) => add(index, setter.range, &setter.body, false),
            BehaviorMember::Index(subscript) => add(index, subscript.range, &subscript.body, false),
        }
    }
    let mut index = BTreeMap::new();
    for statement in statements {
        match statement {
            Statement::Impl(impl_def) => {
                for member in &impl_def.members {
                    if let ImplMember::Behavior(member) = member {
                        behavior(&mut index, member);
                    }
                }
            }
            Statement::Class(class_def) => {
                for member in &class_def.members {
                    match member {
                        ClassMember::Method(method) => add(&mut index, method.range, &method.body, false),
                        ClassMember::Initializer(initializer) => add_initializer(&mut index, initializer),
                        ClassMember::Getter(getter) => add(&mut index, getter.range, &getter.body, false),
                        ClassMember::Setter(setter) => add(&mut index, setter.range, &setter.body, false),
                        ClassMember::Index(subscript) => add(&mut index, subscript.range, &subscript.body, false),
                        ClassMember::Field(_) | ClassMember::StoredProperty(_) | ClassMember::Delegation(_) | ClassMember::TypeMember(_) => {}
                    }
                }
            }
            Statement::Function(function) => {
                behavior(&mut index, function.behavior());
            }
            _ => {}
        }
    }
    index
}

fn add_initializer<'s>(index: &mut BTreeMap<(usize, usize), CallableBodySyntax<'s>>, initializer: &'s InitializerDef) {
    let body = match &initializer.body {
        MemberBody::Block(statements) => CallableBodyContent::Block(statements),
        MemberBody::Expression(expression) => CallableBodyContent::Expression(expression),
        MemberBody::Declaration => return,
    };
    index.insert(
        (initializer.range.start, initializer.range.end),
        CallableBodySyntax { body, is_constructor: true },
    );
}

/// Lowers one checked callable body.
enum StaticValueSink<'a> {
    Mut(&'a mut StaticValueStore),
    Cow(&'a mut Arc<StaticValueStore>),
}

impl StaticValueSink<'_> {
    fn intern_unit(&mut self) -> crate::static_value::StaticValueRef {
        match self {
            Self::Mut(store) => store.intern_unit(),
            Self::Cow(arc) => Arc::make_mut(arc).intern_unit(),
        }
    }

    fn intern_bool(&mut self, value: bool) -> crate::static_value::StaticValueRef {
        match self {
            Self::Mut(store) => store.intern_bool(value),
            Self::Cow(arc) => arc.lookup_bool(value).unwrap_or_else(|| Arc::make_mut(arc).intern_bool(value)),
        }
    }

    fn intern_char(&mut self, value: char) -> crate::static_value::StaticValueRef {
        match self {
            Self::Mut(store) => store.intern_char(value),
            Self::Cow(arc) => arc.lookup_char(value).unwrap_or_else(|| Arc::make_mut(arc).intern_char(value)),
        }
    }

    fn intern_int(&mut self, value: num_bigint::BigInt) -> crate::static_value::StaticValueRef {
        match self {
            Self::Mut(store) => store.intern_int(value),
            Self::Cow(arc) => arc.lookup_int(value.clone()).unwrap_or_else(|| Arc::make_mut(arc).intern_int(value)),
        }
    }

    fn intern_float(&mut self, value: crate::static_value::StaticFloat) -> crate::static_value::StaticValueRef {
        match self {
            Self::Mut(store) => store.intern_float(value),
            Self::Cow(arc) => arc.lookup_float(value).unwrap_or_else(|| Arc::make_mut(arc).intern_float(value)),
        }
    }

    fn intern_string(&mut self, value: &str) -> crate::static_value::StaticValueRef {
        match self {
            Self::Mut(store) => store.intern_string(value),
            Self::Cow(arc) => arc.lookup_string(value).unwrap_or_else(|| Arc::make_mut(arc).intern_string(value)),
        }
    }

    fn intern_symbol(&mut self, spelling: impl AsRef<str>) -> crate::static_value::StaticValueRef {
        let spelling = spelling.as_ref();
        match self {
            Self::Mut(store) => store.intern_symbol(spelling),
            Self::Cow(arc) => arc.lookup_symbol(spelling).unwrap_or_else(|| Arc::make_mut(arc).intern_symbol(spelling)),
        }
    }
}

pub fn lower_callable(
    analysis: &CallableAnalysis,
    syntax: CallableBodySyntax<'_>,
    is_static_constant: &dyn Fn(&SymbolId) -> bool,
    is_static_algebraic: &dyn Fn(&crate::identity::DeclarationId) -> bool,
    values: &mut StaticValueStore,
) -> StaticCallableLowering {
    lower_callable_with_sink(analysis, syntax, is_static_constant, is_static_algebraic, StaticValueSink::Mut(values))
}

fn lower_callable_with_sink(
    analysis: &CallableAnalysis,
    syntax: CallableBodySyntax<'_>,
    is_static_constant: &dyn Fn(&SymbolId) -> bool,
    is_static_algebraic: &dyn Fn(&crate::identity::DeclarationId) -> bool,
    values: StaticValueSink<'_>,
) -> StaticCallableLowering {
    let block = |range: SourceRange, reason: StaticBlockReason| {
        StaticCallableLowering::Blocked(StaticBlock {
            callable: analysis.callable.clone(),
            range,
            reason,
        })
    };
    if syntax.is_constructor {
        return block(analysis.body_range, StaticBlockReason::ClassInstantiation);
    }
    let mut lowerer = Lowerer::new(analysis, is_static_constant, is_static_algebraic, values);
    let root = match syntax.body {
        CallableBodyContent::Block(statements) => lowerer.lower_body(statements, analysis.body_range),
        CallableBodyContent::Expression(expression) => lowerer.lower_expr(expression),
    };
    match root {
        Ok(root) => StaticCallableLowering::Program(Arc::new(StaticCallableProgram {
            callable: analysis.callable.clone(),
            parameter_count: lowerer.parameter_count,
            local_count: lowerer.local_count,
            root,
            calls: lowerer.calls.into(),
            applications: lowerer.applications.into(),
            patterns: lowerer.patterns.into(),
            static_constant_reads: lowerer.static_constant_reads.into_iter().collect::<Vec<_>>().into(),
        })),
        Err((range, reason)) => block(range, reason),
    }
}

type Lowered = Result<OperationalNode, (SourceRange, StaticBlockReason)>;

struct Lowerer<'a> {
    analysis: &'a CallableAnalysis,
    is_static_constant: &'a dyn Fn(&SymbolId) -> bool,
    is_static_algebraic: &'a dyn Fn(&crate::identity::DeclarationId) -> bool,
    values: StaticValueSink<'a>,
    by_range: BTreeMap<(usize, usize), Vec<&'a ExpressionAnalysis>>,
    expression_ordinals: BTreeMap<ExpressionId, usize>,
    parameters: BTreeMap<BindingId, u32>,
    slots: BTreeMap<BindingId, u32>,
    parameter_count: u32,
    local_count: u32,
    calls: Vec<StaticCallSite>,
    applications: Vec<StaticCallableApplicationSite>,
    patterns: Vec<StaticCallablePattern>,
    static_constant_reads: BTreeSet<SymbolId>,
}

impl<'a> Lowerer<'a> {
    fn new(
        analysis: &'a CallableAnalysis,
        is_static_constant: &'a dyn Fn(&SymbolId) -> bool,
        is_static_algebraic: &'a dyn Fn(&crate::identity::DeclarationId) -> bool,
        values: StaticValueSink<'a>,
    ) -> Self {
        let mut by_range: BTreeMap<(usize, usize), Vec<&'a ExpressionAnalysis>> = BTreeMap::new();
        for expression in analysis.expressions.values() {
            by_range.entry((expression.range.start, expression.range.end)).or_default().push(expression);
        }
        let mut parameters = BTreeMap::new();
        let mut parameter_count = 0;
        for (binding, state) in analysis.bindings.iter() {
            if let Some(parameter) = &state.parameter {
                parameters.insert(*binding, parameter.index);
                parameter_count = parameter_count.max(parameter.index + 1);
            }
        }
        Self {
            analysis,
            is_static_constant,
            is_static_algebraic,
            values,
            by_range,
            expression_ordinals: analysis.expressions.keys().copied().enumerate().map(|(ordinal, id)| (id, ordinal)).collect(),
            parameters,
            slots: BTreeMap::new(),
            parameter_count,
            local_count: 0,
            calls: Vec::new(),
            applications: Vec::new(),
            patterns: Vec::new(),
            static_constant_reads: BTreeSet::new(),
        }
    }

    fn lower_body(&mut self, statements: &[Statement], range: SourceRange) -> Lowered {
        self.lower_statements(statements, range)
    }

    fn slot(&mut self, binding: BindingId) -> u32 {
        if let Some(slot) = self.slots.get(&binding) {
            return *slot;
        }
        let slot = self.local_count;
        self.local_count += 1;
        self.slots.insert(binding, slot);
        slot
    }

    fn analyses_at(&self, range: SourceRange) -> &[&'a ExpressionAnalysis] {
        self.by_range.get(&(range.start, range.end)).map_or(&[], Vec::as_slice)
    }

    fn proof_predicate_at(
        &self,
        range: SourceRange,
    ) -> Result<Option<&'a crate::checker::proof_predicate::ProofPredicateResolution>, (SourceRange, StaticBlockReason)> {
        let mut selected = None;
        for expression in self.analyses_at(range) {
            let Some(resolution) = self.analysis.proof_predicates.get(&expression.id) else {
                continue;
            };
            match selected {
                None => selected = Some(resolution),
                Some(existing) if existing == resolution => {}
                Some(_) => return Err((range, StaticBlockReason::AmbiguousAuthority)),
            }
        }
        Ok(selected)
    }

    /// The single call authority recorded at `range`. Same-range analyses
    /// (an interpolation `+` chain) must agree exactly.
    fn call_authority(
        &self,
        range: SourceRange,
        interpolation_site: Option<telos_ast::ast::InterpolationSiteId>,
    ) -> Result<Option<&'a ExpressionAnalysis>, (SourceRange, StaticBlockReason)> {
        let mut selected: Option<&'a ExpressionAnalysis> = None;
        for candidate in self.analyses_at(range) {
            if candidate.callable.is_none() || candidate.interpolation_site != interpolation_site {
                continue;
            }
            match selected {
                None => selected = Some(candidate),
                Some(existing)
                    if existing.callable == candidate.callable
                        && existing.call_specialization == candidate.call_specialization
                        && existing.trait_dispatch == candidate.trait_dispatch
                        && existing.conditional_capability == candidate.conditional_capability
                        && existing.bilateral_dispatch == candidate.bilateral_dispatch => {}
                Some(_) => return Err((range, StaticBlockReason::AmbiguousAuthority)),
            }
        }
        Ok(selected)
    }

    /// The associated resolution recorded for an expression at `range`.
    fn associated_at(&self, range: SourceRange) -> Option<(ExpressionId, &'a AssociatedResolutionKind)> {
        self.analyses_at(range).iter().find_map(|candidate| {
            self.analysis
                .associated_resolutions
                .get(&candidate.id)
                .map(|resolution| (candidate.id, &resolution.kind))
        })
    }

    fn family_application_at(&self, range: SourceRange) -> Option<(ExpressionId, &'a crate::checker::associated::FamilyApplicationResolution)> {
        self.analyses_at(range).iter().find_map(|candidate| {
            self.analysis
                .family_applications
                .get(&candidate.id)
                .map(|application| (candidate.id, application))
        })
    }

    fn family_provenance(&self, expression: ExpressionId, range: SourceRange) -> Result<u32, (SourceRange, StaticBlockReason)> {
        self.expression_ordinals
            .get(&expression)
            .and_then(|ordinal| u32::try_from(*ordinal).ok())
            .ok_or((range, StaticBlockReason::MissingAuthority))
    }

    fn binding_read_at(&self, range: SourceRange) -> Option<BindingId> {
        self.analyses_at(range).iter().find_map(|candidate| candidate.binding_read)
    }

    fn lower_statements(&mut self, statements: &[Statement], range: SourceRange) -> Lowered {
        let (last, prefix) = match statements.split_last() {
            Some((Statement::Expr { expr, .. }, prefix)) => (Some(expr), prefix),
            _ => (None, statements),
        };
        let mut lowered = Vec::with_capacity(prefix.len());
        for statement in prefix {
            lowered.push(self.lower_statement(statement)?);
        }
        let result = match last {
            Some(expr) => Some(Box::new(self.lower_expr(expr)?)),
            None => None,
        };
        let _ = range;
        Ok(OperationalNode::Block {
            local_count: 0,
            statements: lowered,
            result,
        })
    }

    fn lower_block(&mut self, block: &LexicalBlock) -> Lowered {
        self.lower_statements(&block.body, block.range)
    }

    /// Lowers `let P = E1 then E2` as a lexical block: write the initializer
    /// into the binding's slot once, then yield the body's value. The binding
    /// is visible only to the body because it is declared in this block.
    fn lower_let_expr(&mut self, let_expr: &LetExpr) -> Lowered {
        let Pattern::Name { range, .. } = &let_expr.pattern else {
            return Err((let_expr.range, StaticBlockReason::Construct("a destructuring `let` expression")));
        };
        let Some(id) = self.declared_binding(*range) else {
            return Err((let_expr.range, StaticBlockReason::MissingAuthority));
        };
        let value = self.lower_expr(&let_expr.initializer)?;
        let slot = self.slot(id);
        let init_node = OperationalNode::WriteLocal(slot, Box::new(value));
        let body = self.lower_expr(&let_expr.body)?;
        Ok(OperationalNode::Block {
            local_count: 0,
            statements: vec![init_node],
            result: Some(Box::new(body)),
        })
    }

    fn lower_statement(&mut self, statement: &Statement) -> Lowered {
        match statement {
            Statement::Expr { expr, .. } => self.lower_expr(expr),
            Statement::Let(binding) => {
                let Pattern::Name { range, .. } = &binding.pattern else {
                    return Err((binding.range, StaticBlockReason::Construct("a destructuring binding")));
                };
                let Some(value) = &binding.value else {
                    return Err((binding.range, StaticBlockReason::Construct("an uninitialized binding")));
                };
                let Some(id) = self.declared_binding(*range).or_else(|| self.declared_binding(binding.range)) else {
                    return Err((binding.range, StaticBlockReason::MissingAuthority));
                };
                let value = self.lower_expr(value)?;
                let slot = self.slot(id);
                Ok(OperationalNode::WriteLocal(slot, Box::new(value)))
            }
            Statement::Return(statement) => {
                let value = match &statement.value {
                    Some(value) => Some(Box::new(self.lower_expr(value)?)),
                    None => None,
                };
                Ok(OperationalNode::Return(value))
            }
            Statement::Break { .. } => Ok(OperationalNode::Break),
            Statement::Continue { .. } => Ok(OperationalNode::Continue),
            Statement::Semicolon { .. } => Ok(OperationalNode::Constant(self.values.intern_unit())),
            Statement::Throw { .. } => Ok(OperationalNode::Raise),
            Statement::For(for_statement) => Err((for_statement.range, StaticBlockReason::Construct("a `for` loop"))),
            other => Err((statement_range(other), StaticBlockReason::Construct("a nested declaration"))),
        }
    }

    /// The binding a `let` declares at the name `range`.
    fn declared_binding(&self, range: SourceRange) -> Option<BindingId> {
        self.analysis
            .bindings
            .iter()
            .find(|(_, state)| state.parameter.is_none() && state.range == range)
            .map(|(binding, _)| *binding)
    }

    fn lower_expr(&mut self, expr: &Expr) -> Lowered {
        match expr {
            Expr::Int { digits, radix, range, .. } => {
                let value =
                    num_bigint::BigInt::parse_bytes(digits.as_bytes(), *radix).ok_or((*range, StaticBlockReason::Construct("an invalid integer literal")))?;
                Ok(OperationalNode::Constant(self.values.intern_int(value)))
            }
            Expr::Float { value, .. } => Ok(OperationalNode::Constant(
                self.values.intern_float(crate::static_value::StaticFloat::from_f64(*value)),
            )),
            Expr::String { value, .. } => Ok(OperationalNode::Constant(self.values.intern_string(value))),
            Expr::Boolean { value, .. } => Ok(OperationalNode::Constant(self.values.intern_bool(*value))),
            Expr::Char { value, .. } => Ok(OperationalNode::Constant(self.values.intern_char(*value))),
            Expr::SelfVar { .. } => Ok(OperationalNode::ReadReceiver),
            Expr::SelfClass { range } => Err((*range, StaticBlockReason::Construct("`Self`"))),
            Expr::Var { range, .. } => self.lower_name(*range),
            Expr::Field { range, .. } => {
                if let Some((
                    _,
                    AssociatedResolutionKind::ExactValue {
                        member: AssociatedMemberId::DataComponent(component),
                        ..
                    },
                )) = self.associated_at(*range)
                {
                    self.lower_component(*range, component, OperationalNode::ReadReceiver)
                } else if let Some((_, AssociatedResolutionKind::VariantSlotRead { field, .. })) = self.associated_at(*range) {
                    if !(self.is_static_algebraic)(&field.variant.owner) {
                        return Err((*range, StaticBlockReason::Construct("a runtime-only variant slot")));
                    }
                    Ok(OperationalNode::VariantSlotRead(field.clone()))
                } else {
                    Err((*range, StaticBlockReason::Construct("a class field")))
                }
            }
            Expr::TypeForm(annotation) => {
                if let Some(node) = self.lower_static_application(annotation)? {
                    return Ok(node);
                }
                if let Some(binding) = self.binding_read_at(expr.range()) {
                    return self.lower_binding(expr.range(), binding);
                }
                if let Some(predicate) = self.proof_predicate_at(expr.range())? {
                    return Ok(OperationalNode::ProofPredicate {
                        goal: predicate.goal.clone(),
                        result_type: predicate.result_type,
                    });
                }
                self.type_value_at(expr.range())?.ok_or((expr.range(), StaticBlockReason::MissingAuthority))
            }
            Expr::Assignment(assignment) => {
                let target = assignment.name.range();
                let Some(binding) = self
                    .analyses_at(assignment.range)
                    .iter()
                    .chain(self.analyses_at(target))
                    .find_map(|candidate| candidate.binding_write)
                else {
                    return Err((assignment.range, StaticBlockReason::Construct("assignment to a non-local")));
                };
                if self.parameters.contains_key(&binding) || !self.slots.contains_key(&binding) {
                    return Err((assignment.range, StaticBlockReason::Construct("assignment to a non-local")));
                }
                let value = self.lower_expr(&assignment.value)?;
                let slot = self.slot(binding);
                Ok(OperationalNode::WriteLocal(slot, Box::new(value)))
            }
            Expr::TypeTest(test) => {
                let mut checked = self
                    .analyses_at(test.range)
                    .iter()
                    .filter_map(|expression| self.analysis.type_tests.get(&expression.id));
                let authority = checked.next().ok_or((test.range, StaticBlockReason::MissingAuthority))?;
                if checked.next().is_some() || authority.source_range != test.range || authority.negated != test.negated {
                    return Err((test.range, StaticBlockReason::AmbiguousAuthority));
                }
                let Some(target) = authority.static_target_type() else {
                    return Err((test.range, StaticBlockReason::Construct("a runtime-selected type test")));
                };
                let subject = self.lower_expr(&test.subject)?;
                Ok(OperationalNode::Membership {
                    subject: Box::new(subject),
                    target,
                    negated: test.negated,
                })
            }
            Expr::Binary(binary) => self.lower_binary(binary),
            Expr::Unary(unary) => {
                let operand = self.lower_expr(&unary.expr)?;
                self.lower_call_at(unary.range, None, Some(operand), Vec::new())
            }
            Expr::If(if_expr) => {
                let condition = self.lower_expr(&if_expr.condition)?;
                let then_branch = self.lower_expr(&if_expr.then_branch)?;
                let else_branch = match &if_expr.else_branch {
                    Some(branch) => Some(Box::new(self.lower_expr(branch)?)),
                    None => None,
                };
                Ok(OperationalNode::If {
                    condition: Box::new(condition),
                    then_branch: Box::new(then_branch),
                    else_branch,
                })
            }
            Expr::While(while_expr) => {
                let condition = self.lower_expr(&while_expr.condition)?;
                let body = self.lower_expr(&while_expr.body)?;
                Ok(OperationalNode::While {
                    condition: Box::new(condition),
                    body: Box::new(body),
                })
            }
            Expr::LexicalBlock(block) => self.lower_block(block),
            Expr::Let(let_expr) => self.lower_let_expr(let_expr),
            Expr::Match(match_expr) => self.lower_match(match_expr),
            Expr::GetProperty(get) => {
                if self.family_application_at(get.range).is_some() {
                    let family = self.lower_expr(&get.object)?;
                    if let Some(lowered) = self.lower_family_activation(get.range, family, Vec::new()) {
                        return lowered;
                    }
                }
                if let Some((_, kind)) = self.associated_at(get.range) {
                    if let AssociatedResolutionKind::ExactValue {
                        member: AssociatedMemberId::DataComponent(component),
                        ..
                    } = kind
                    {
                        let receiver = self.lower_expr(&get.object)?;
                        return self.lower_component(get.range, component, receiver);
                    }
                    if let Some(node) = self.lower_associated_value(get.range, kind)? {
                        return Ok(node);
                    }
                }
                self.lower_send(get.range, get.interpolation_site, &get.object, &[])
            }
            Expr::MethodCall(call) => {
                let arguments = pack_expressions(&call.args, call.range)?;
                if self.family_application_at(call.range).is_some() {
                    let family = self.lower_expr(&call.object)?;
                    let lowered_arguments = arguments.iter().map(|argument| self.lower_expr(argument)).collect::<Result<Vec<_>, _>>()?;
                    if let Some(lowered) = self.lower_family_activation(call.range, family, lowered_arguments) {
                        return lowered;
                    }
                }
                // Applied data constructors are method-shaped calls on a type
                // form. The checker already recorded their exact associated
                // construction authority; consume it here rather than
                // treating the site as an ordinary dynamic send.
                if let Some((_, kind)) = self.associated_at(call.range)
                    && matches!(kind, AssociatedResolutionKind::StaticInvoke { .. })
                {
                    return self.lower_construction(call.range, kind, &arguments);
                }
                self.lower_send(call.range, None, &call.object, &arguments)
            }
            Expr::UnqualifiedCall(call) => {
                if self.analyses_at(call.range).iter().any(|analysis| analysis.bottom_intrinsic.is_some()) {
                    return Ok(OperationalNode::Raise);
                }
                let arguments = pack_expressions(&call.args, call.range)?;
                if let Some((_, kind)) = self.associated_at(call.range) {
                    return self.lower_construction(call.range, kind, &arguments);
                }
                let receiver = match call.name_range.and_then(|range| self.binding_read_at(range).map(|binding| (range, binding))) {
                    Some((range, binding)) => Some(self.lower_binding(range, binding)?),
                    None => None,
                };
                let arguments = arguments.into_iter().map(|argument| self.lower_expr(argument)).collect::<Result<Vec<_>, _>>()?;
                if self
                    .family_application_at(call.range)
                    .is_some_and(|(_, application)| application.kind == crate::checker::associated::FamilyApplicationKind::Behavioral)
                {
                    let family = receiver.ok_or((call.range, StaticBlockReason::MissingAuthority))?;
                    return self
                        .lower_family_activation(call.range, family, arguments)
                        .unwrap_or(Err((call.range, StaticBlockReason::MissingAuthority)));
                }
                let implicit = receiver.is_none();
                self.lower_call_at(call.range, None, receiver.or(implicit.then_some(OperationalNode::ReadReceiver)), arguments)
            }
            Expr::AssociatedInvoke(invoke) => {
                let arguments = pack_expressions(&invoke.args, invoke.range)?;
                match self.associated_at(invoke.range) {
                    Some((_, kind)) => self.lower_construction(invoke.range, kind, &arguments),
                    None => Err((invoke.range, StaticBlockReason::MissingAuthority)),
                }
            }
            Expr::CallableReference(_) => self
                .lower_bound_family_reference(expr)
                .unwrap_or_else(|| Err((expr.range(), StaticBlockReason::MissingAuthority))),
            Expr::AssociatedLookup(lookup) => match self.associated_at(lookup.range) {
                Some((_, kind)) => self
                    .lower_associated_value(lookup.range, kind)?
                    .ok_or((lookup.range, StaticBlockReason::MissingAuthority)),
                None => Err((lookup.range, StaticBlockReason::MissingAuthority)),
            },
            Expr::Symbol(symbol) => {
                let spelling = crate::static_eval::machine::canonical_symbol_spelling(&symbol.kind)
                    .ok_or((symbol.range, StaticBlockReason::Construct("this symbol literal")))?;
                Ok(OperationalNode::Constant(self.values.intern_symbol(spelling)))
            }
            other => Err((other.range(), StaticBlockReason::Construct(expr_construct(other)))),
        }
    }

    fn lower_binary(&mut self, binary: &BinaryExpr) -> Lowered {
        use crate::static_definition::StaticBinaryOp;

        let intrinsic = match binary.op {
            BinaryOp::And => Some(StaticBinaryOp::And),
            BinaryOp::Or => Some(StaticBinaryOp::Or),
            BinaryOp::Same => Some(StaticBinaryOp::Same),
            _ => None,
        };
        if let Some(op) = intrinsic {
            let left = self.lower_expr(&binary.left)?;
            let right = self.lower_expr(&binary.right)?;
            return Ok(OperationalNode::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            });
        }
        let authority = self.call_authority(binary.range, None)?.ok_or((binary.range, StaticBlockReason::DynamicSend))?;
        let reflected = match (authority.callable.as_ref(), authority.bilateral_dispatch.as_deref()) {
            (Some(selected), Some(plan)) => {
                let matches = |orientation: &crate::bilateral::OrientationPlan| matches!(orientation, crate::bilateral::OrientationPlan::Admitted { binding, .. } if binding.callable() == selected);
                matches(&plan.reflected) && (!matches(&plan.direct) || matches!(plan.preference, crate::bilateral::CandidatePreference::ReflectedFirst))
            }
            _ => false,
        };
        let left = self.lower_expr(&binary.left)?;
        let right = self.lower_expr(&binary.right)?;
        if !reflected {
            return self.lower_call_at(binary.range, None, Some(left), vec![right]);
        }

        // Evaluate operands in source order before sending to the right-hand
        // receiver. Swapping the expressions in the call would reverse their
        // evaluation order as well as their roles.
        let left_slot = self.local_count;
        let right_slot = left_slot.checked_add(1).ok_or((binary.range, StaticBlockReason::Construct("this body")))?;
        self.local_count = right_slot.checked_add(1).ok_or((binary.range, StaticBlockReason::Construct("this body")))?;
        let call = self.lower_call_with(
            binary.range,
            authority,
            (authority.callable.as_ref().is_none_or(|callable| callable.side != DispatchSide::Class)).then_some(OperationalNode::ReadLocal(right_slot)),
            vec![OperationalNode::ReadLocal(left_slot)],
        )?;
        Ok(OperationalNode::Block {
            local_count: 0,
            statements: vec![
                OperationalNode::WriteLocal(left_slot, Box::new(left)),
                OperationalNode::WriteLocal(right_slot, Box::new(right)),
            ],
            result: Some(Box::new(call)),
        })
    }

    fn lower_match(&mut self, match_expr: &telos_ast::ast::MatchExpr) -> Lowered {
        let Some((match_expression, resolution)) = self
            .analyses_at(match_expr.range)
            .iter()
            .find_map(|candidate| self.analysis.match_resolutions.get(&candidate.id).map(|resolution| (candidate.id, resolution)))
        else {
            return Err((match_expr.range, StaticBlockReason::MissingAuthority));
        };
        if resolution.expression != match_expression || resolution.arms.len() != match_expr.arms.len() {
            return Err((match_expr.range, StaticBlockReason::MissingAuthority));
        }
        let scrutinee = self.lower_expr(&match_expr.value)?;
        let mut arms = Vec::with_capacity(match_expr.arms.len());
        for (arm, arm_resolution) in match_expr.arms.iter().zip(resolution.arms.iter()) {
            let mut bindings = Vec::new();
            collect_pattern_bindings(&arm_resolution.pattern, &mut bindings);
            let bindings = bindings.into_iter().map(|binding| (binding, self.slot(binding))).collect::<Vec<_>>();
            let pattern = u32::try_from(self.patterns.len()).map_err(|_| (arm.range, StaticBlockReason::Construct("this match")))?;
            self.patterns.push(StaticCallablePattern {
                pattern: arm_resolution.pattern.clone(),
                match_expression,
                arm_index: arm_resolution.arm_index,
                bindings: bindings.into_boxed_slice(),
            });
            let body = match &arm.branch {
                MatchArmBody::Expression(expr) => self.lower_expr(expr)?,
                MatchArmBody::Block(block) => self.lower_block(block)?,
            };
            arms.push(OperationalMatchArm { pattern, body });
        }
        Ok(OperationalNode::Match {
            scrutinee: Box::new(scrutinee),
            arms,
        })
    }

    /// Lower a checked value-domain application. Kinded-expression arguments
    /// need an additional result-lane/owner contract and remain blocked in
    /// this source-local tranche.
    fn lower_static_application(&mut self, annotation: &telos_ast::ast::TypeAnnotation) -> Result<Option<OperationalNode>, (SourceRange, StaticBlockReason)> {
        use crate::static_definition::{CanonicalStaticApplicationArgument as C, CheckedStaticApplicationArgument as A};
        use telos_ast::ast::{GenericArgumentSyntax, TypeAnnotationExpr};
        let range = annotation.range;
        let mut rows = self.analyses_at(range).iter().filter_map(|analysis| {
            self.analysis
                .static_applications
                .get(&analysis.id)
                .map(|row| (analysis.id, row.clone(), analysis.status.clone()))
        });
        let Some((expression, row, status)) = rows.next() else { return Ok(None) };
        if rows.next().is_some() {
            return Err((range, StaticBlockReason::AmbiguousAuthority));
        }
        if !matches!(status, crate::checker::analysis::AnalysisStatus::Ready)
            || row.source_range != range
            || !matches!(row.signature.result_domain, crate::static_domain::StaticValueDomain::ValueType(_))
        {
            return Err((range, StaticBlockReason::MissingAuthority));
        }
        let TypeAnnotationExpr::Application { arguments: syntax, .. } = &annotation.expr else {
            return Err((range, StaticBlockReason::MissingAuthority));
        };
        if syntax.len() != row.arguments.len() || syntax.len() != row.signature.parameters.len() {
            return Err((range, StaticBlockReason::MissingAuthority));
        }
        let mut arguments = Vec::with_capacity(syntax.len());
        let mut checked_arguments = Vec::with_capacity(syntax.len());
        for (index, (argument, syntax)) in row.arguments.iter().zip(syntax).enumerate() {
            let A::Value { parameter_index, expression } = argument else {
                return Err((range, StaticBlockReason::Construct("a kinded static application argument")));
            };
            let checked = self.analysis.expressions.get(expression).ok_or((range, StaticBlockReason::MissingAuthority))?;
            if *parameter_index as usize != index
                || !matches!(checked.status, crate::checker::analysis::AnalysisStatus::Ready)
                || checked.range != syntax.range()
                || !matches!(row.signature.parameters[index].domain, crate::static_domain::StaticValueDomain::ValueType(_))
            {
                return Err((range, StaticBlockReason::MissingAuthority));
            }
            let node = match syntax {
                GenericArgumentSyntax::Value(expr) => self.lower_expr(expr)?,
                GenericArgumentSyntax::Single(annotation) => self.lower_expr(&Expr::TypeForm(Box::new(annotation.clone())))?,
                _ => return Err((range, StaticBlockReason::MissingAuthority)),
            };
            arguments.push(node);
            checked_arguments.push(C::Value {
                parameter_index: *parameter_index,
            });
        }
        let ordinal = u32::try_from(self.applications.len()).map_err(|_| (range, StaticBlockReason::Construct("too many static applications")))?;
        self.applications.push(StaticCallableApplicationSite {
            expression,
            source_range: range,
            target: row.target,
            signature: row.signature,
            arguments: checked_arguments.into_boxed_slice(),
        });
        Ok(Some(OperationalNode::StaticApplication {
            application_ordinal: ordinal,
            arguments,
        }))
    }

    /// Select an exact checker-denoted type form, never guess from source names.
    fn type_value_at(&self, range: SourceRange) -> Result<Option<OperationalNode>, (SourceRange, StaticBlockReason)> {
        let mut selected = None;
        for expression in self.analyses_at(range) {
            if expression.binding_read.is_some() || expression.callable.is_some() {
                continue;
            }
            let Some(crate::types::denotation::SemanticDenotation::TypeForm(ty) | crate::types::denotation::SemanticDenotation::StaticTerm(ty)) =
                expression.denotation.as_ref()
            else {
                continue;
            };
            if selected.is_some_and(|existing| existing != *ty) {
                return Err((range, StaticBlockReason::AmbiguousAuthority));
            }
            selected = Some(*ty);
        }
        Ok(selected.map(OperationalNode::TypeValue))
    }

    /// A name read: a local or parameter, a module `const`, or an implicit
    /// receiver getter.
    fn lower_name(&mut self, range: SourceRange) -> Lowered {
        if let Some(binding) = self.binding_read_at(range) {
            return self.lower_binding(range, binding);
        }
        if let Some((_, kind)) = self.associated_at(range) {
            if let AssociatedResolutionKind::ExactValue {
                member: AssociatedMemberId::DataComponent(component),
                ..
            } = kind
            {
                return self.lower_component(range, component, OperationalNode::ReadReceiver);
            }
            if let Some(node) = self.lower_associated_value(range, kind)? {
                return Ok(node);
            }
        }
        if let Some(node) = self.type_value_at(range)? {
            return Ok(node);
        }
        self.lower_call_at(range, None, Some(OperationalNode::ReadReceiver), Vec::new())
    }

    fn lower_bound_family_reference(&mut self, expr: &Expr) -> Option<Lowered> {
        use crate::checker::associated::CallableReferenceResolutionKind;
        let Expr::CallableReference(reference) = expr else {
            return None;
        };
        let telos_ast::ast::CallableReferenceTarget::Bound { receiver, .. } = &reference.target else {
            return Some(Err((reference.range, StaticBlockReason::Construct("this callable reference kind"))));
        };
        let (expression, resolution, denotation) = self.analyses_at(reference.range).iter().find_map(|candidate| {
            let resolution = self.analysis.callable_reference_resolutions.get(&candidate.id)?;
            let crate::types::denotation::SemanticDenotation::BehavioralFamily(denotation) = candidate.denotation.as_ref()? else {
                return None;
            };
            Some((candidate.id, resolution, denotation))
        })?;
        let CallableReferenceResolutionKind::BoundFamily { family_type, spec, members } = &resolution.kind else {
            return Some(Err((reference.range, StaticBlockReason::Construct("this callable reference kind"))));
        };
        let mut callables = Vec::with_capacity(members.len());
        for member in members.iter() {
            if member.conditional.is_some() || member.conditional_capability.is_some() || member.trait_dispatch.is_some() {
                return Some(Err((reference.range, StaticBlockReason::ConditionalDispatch)));
            }
            let InvocationTargetId::Behavioral(callable) = &member.target else {
                return Some(Err((reference.range, StaticBlockReason::Construct("a non-behavioral Family member"))));
            };
            callables.push(callable.clone());
        }
        let receiver = match self.lower_expr(receiver) {
            Ok(receiver) => receiver,
            Err(error) => return Some(Err(error)),
        };
        let provenance = match self.family_provenance(expression, reference.range) {
            Ok(provenance) => provenance,
            Err(error) => return Some(Err(error)),
        };
        Some(Ok(OperationalNode::BoundFamily {
            provenance,
            receiver: Box::new(receiver),
            receiver_type: denotation.receiver_type,
            family_type: *family_type,
            spec: spec.clone(),
            viewer: self.analysis.callable.module().clone(),
            members: callables.into_boxed_slice(),
        }))
    }

    fn lower_family_activation(&mut self, range: SourceRange, family: OperationalNode, arguments: Vec<OperationalNode>) -> Option<Lowered> {
        let (expression, application) = self.family_application_at(range)?;
        let application = application.clone();
        let provenance = match self.family_provenance(expression, range) {
            Ok(provenance) => provenance,
            Err(error) => return Some(Err(error)),
        };
        if application.kind != crate::checker::associated::FamilyApplicationKind::Behavioral {
            return Some(Err((range, StaticBlockReason::Construct("this Family activation kind"))));
        }
        let crate::checker::associated::FamilyApplicationSelection::Static {
            operation,
            target: Some(InvocationTargetId::Behavioral(target)),
            ..
        } = application.selection
        else {
            return Some(Err((range, StaticBlockReason::DynamicSend)));
        };
        let authority = match self.call_authority(range, None) {
            Ok(Some(authority)) => authority,
            Ok(None) => return Some(Err((range, StaticBlockReason::MissingAuthority))),
            Err(error) => return Some(Err(error)),
        };
        let site = match checked_call(authority, range) {
            Ok(CheckedCall::Site(site)) if site.target == target && matches!(site.dispatch, StaticCallDispatch::Exact) && site.conditional.is_none() => site,
            Ok(_) => return Some(Err((range, StaticBlockReason::MissingAuthority))),
            Err(reason) => return Some(Err((range, reason))),
        };
        let site_index = match u32::try_from(self.calls.len()) {
            Ok(index) => index,
            Err(_) => return Some(Err((range, StaticBlockReason::Construct("this body")))),
        };
        self.calls.push(site);
        Some(Ok(OperationalNode::FamilyCall {
            provenance,
            site: site_index,
            family: Box::new(family),
            family_type: application.family_type,
            operation,
            arguments,
        }))
    }

    fn lower_binding(&mut self, range: SourceRange, binding: BindingId) -> Lowered {
        if let Some(index) = self.parameters.get(&binding) {
            return Ok(OperationalNode::ReadParameter(*index));
        }
        if let Some(CallableBindingOrigin::ModuleValue { symbol, .. }) = self.analysis.binding_origins.get(&binding) {
            if !(self.is_static_constant)(symbol) {
                return Err((range, StaticBlockReason::RuntimeBindingRead(symbol.clone())));
            }
            self.static_constant_reads.insert(symbol.clone());
            return Ok(OperationalNode::ReadStaticConstant(symbol.clone()));
        }
        let Some(slot) = self.slots.get(&binding) else {
            return Err((range, StaticBlockReason::MissingAuthority));
        };
        Ok(OperationalNode::ReadLocal(*slot))
    }

    /// A receiver send: method call, getter, or operator-shaped call.
    fn lower_send(&mut self, range: SourceRange, site: Option<telos_ast::ast::InterpolationSiteId>, object: &Expr, arguments: &[&Expr]) -> Lowered {
        let authority = match self.call_authority(range, site)? {
            Some(authority) => authority,
            None => {
                if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                    eprintln!(
                        "static call authority missing at {range:?}; candidates={:?}",
                        self.analyses_at(range)
                            .iter()
                            .map(|analysis| (&analysis.callable, &analysis.knowledge, &analysis.status))
                            .collect::<Vec<_>>()
                    );
                }
                return Err((range, StaticBlockReason::DynamicSend));
            }
        };
        let target_side = authority.callable.as_ref().map(|callable| callable.side);
        let receiver = if target_side == Some(DispatchSide::Class) {
            if !is_type_reference(object) {
                return Err((object.range(), StaticBlockReason::Construct("a class-side call on a computed receiver")));
            }
            None
        } else {
            Some(self.lower_expr(object)?)
        };
        let arguments = arguments.iter().map(|argument| self.lower_expr(argument)).collect::<Result<Vec<_>, _>>()?;
        self.lower_call_with(range, authority, receiver, arguments)
    }

    fn lower_call_at(
        &mut self,
        range: SourceRange,
        site: Option<telos_ast::ast::InterpolationSiteId>,
        receiver: Option<OperationalNode>,
        arguments: Vec<OperationalNode>,
    ) -> Lowered {
        let authority = match self.call_authority(range, site)? {
            Some(authority) => authority,
            None => {
                if std::env::var_os("TELOS_SEMANTIC_REPLAY_TRACE").is_some() {
                    eprintln!(
                        "static call authority missing at {range:?}; candidates={:?}",
                        self.analyses_at(range)
                            .iter()
                            .map(|analysis| (&analysis.callable, &analysis.knowledge, &analysis.status))
                            .collect::<Vec<_>>()
                    );
                }
                return Err((range, StaticBlockReason::DynamicSend));
            }
        };
        let receiver = if authority.callable.as_ref().is_some_and(|callable| callable.side == DispatchSide::Class) {
            None
        } else {
            receiver
        };
        self.lower_call_with(range, authority, receiver, arguments)
    }

    fn lower_call_with(
        &mut self,
        range: SourceRange,
        authority: &'a ExpressionAnalysis,
        receiver: Option<OperationalNode>,
        arguments: Vec<OperationalNode>,
    ) -> Lowered {
        match checked_call(authority, range).map_err(|reason| (range, reason))? {
            CheckedCall::Site(call_site) => {
                let site = u32::try_from(self.calls.len()).map_err(|_| (range, StaticBlockReason::Construct("this body")))?;
                self.calls.push(call_site);
                Ok(OperationalNode::Call {
                    site,
                    receiver: receiver.map(Box::new),
                    arguments,
                })
            }
            CheckedCall::Component(component) => {
                let (Some(receiver), true) = (receiver, arguments.is_empty()) else {
                    return Err((range, StaticBlockReason::MissingAuthority));
                };
                self.lower_component(range, &component, receiver)
            }
        }
    }

    fn lower_component(&self, range: SourceRange, component: &crate::identity::DataComponentId, receiver: OperationalNode) -> Lowered {
        if !(self.is_static_algebraic)(&component.owner) {
            return Err((range, StaticBlockReason::Construct("a runtime-only data component")));
        }
        Ok(OperationalNode::ComponentProjection {
            target: Box::new(receiver),
            index: component.index,
        })
    }

    /// A data or variant construction from its associated resolution.
    fn lower_construction(&mut self, range: SourceRange, kind: &'a AssociatedResolutionKind, arguments: &[&Expr]) -> Lowered {
        match kind {
            AssociatedResolutionKind::StaticInvoke {
                target,
                result_type,
                argument_mapping,
                ..
            } => {
                let target = match target {
                    InvocationTargetId::DataConstructor(constructor) => {
                        if !(self.is_static_algebraic)(&constructor.owner) {
                            return Err((range, StaticBlockReason::Construct("a runtime-only data construction")));
                        }
                        OperationalTarget::DataConstructor(constructor.owner.clone())
                    }
                    InvocationTargetId::VariantConstructor(constructor) => {
                        if !(self.is_static_algebraic)(&constructor.variant.owner) {
                            return Err((range, StaticBlockReason::Construct("a runtime-only data construction")));
                        }
                        OperationalTarget::VariantConstructor(constructor.variant.clone())
                    }
                    InvocationTargetId::Behavioral(_) | InvocationTargetId::DataComponent(_) => return Err((range, StaticBlockReason::MissingAuthority)),
                };
                let mut lowered = arguments.iter().map(|argument| self.lower_expr(argument)).collect::<Result<Vec<_>, _>>()?;
                if let Some(mapping) = argument_mapping {
                    if mapping.len() != lowered.len() {
                        return Err((range, StaticBlockReason::MissingAuthority));
                    }
                    let mut ordered = vec![None; lowered.len()];
                    for (argument, index) in lowered.drain(..).zip(mapping.iter()) {
                        let slot = ordered.get_mut(*index as usize).ok_or((range, StaticBlockReason::MissingAuthority))?;
                        if slot.replace(argument).is_some() {
                            return Err((range, StaticBlockReason::MissingAuthority));
                        }
                    }
                    lowered = ordered
                        .into_iter()
                        .collect::<Option<Vec<_>>>()
                        .ok_or((range, StaticBlockReason::MissingAuthority))?;
                }
                Ok(OperationalNode::StaticConstruction {
                    target,
                    result_type: *result_type,
                    arguments: lowered,
                })
            }
            _ => Err((range, StaticBlockReason::MissingAuthority)),
        }
    }

    /// A nullary variant value from its associated resolution.
    fn lower_associated_value(
        &mut self,
        range: SourceRange,
        kind: &'a AssociatedResolutionKind,
    ) -> Result<Option<OperationalNode>, (SourceRange, StaticBlockReason)> {
        match kind {
            AssociatedResolutionKind::ExactValue {
                member: AssociatedMemberId::Variant(variant),
                value_type,
            } => {
                if !(self.is_static_algebraic)(&variant.owner) {
                    return Err((range, StaticBlockReason::Construct("a runtime-only data construction")));
                }
                Ok(Some(OperationalNode::StaticConstruction {
                    target: OperationalTarget::VariantConstructor(variant.clone()),
                    result_type: *value_type,
                    arguments: Vec::new(),
                }))
            }
            AssociatedResolutionKind::StaticInvoke { .. } => self.lower_construction(range, kind, &[]).map(Some),
            _ => Ok(None),
        }
    }
}

/// The executable form of one checked call expression.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedCall {
    /// A call through a call-table row.
    Site(StaticCallSite),
    /// A requirement witnessed by a data component: a component read.
    Component(crate::identity::DataComponentId),
}

/// Projects the checker's authority for one call expression into its
/// executable form. Never re-resolves: the callable, specialization, and trait
/// evidence are the checker's.
pub fn checked_call(authority: &ExpressionAnalysis, range: SourceRange) -> Result<CheckedCall, StaticBlockReason> {
    let Some(target) = authority.callable.clone() else {
        return Err(StaticBlockReason::DynamicSend);
    };
    // A conditional inherent selection executes only with its published
    // applicability capability, which carries the impl's exact bindings and
    // conformance provenance.
    match (&authority.conditional_dispatch, &authority.conditional_capability) {
        (_, Some(capability)) if capability.applicability.conformance_provenance.is_some() && capability.selection.callable == target => {}
        (None, None) => {}
        _ => return Err(StaticBlockReason::ConditionalDispatch),
    }
    let (target, dispatch) = match &authority.trait_dispatch {
        None => (target, StaticCallDispatch::Exact),
        Some(TraitDispatchSite::Assumed(assumed)) => (
            target,
            StaticCallDispatch::Assumed {
                conformance: assumed.conformance.clone(),
                requirement: assumed.requirement.clone(),
            },
        ),
        Some(TraitDispatchSite::Evidenced(selection)) => match &selection.selection {
            RequirementSelectionTemplate::ConformanceCallable { callable } | RequirementSelectionTemplate::TraitDefault { callable } => {
                (callable.clone(), StaticCallDispatch::Exact)
            }
            RequirementSelectionTemplate::InherentCallable {
                callable,
                conditional_impl: None,
                ..
            } => (callable.clone(), StaticCallDispatch::Exact),
            RequirementSelectionTemplate::DataComponent { component, .. } => return Ok(CheckedCall::Component(component.clone())),
            RequirementSelectionTemplate::InherentCallable { .. } | RequirementSelectionTemplate::ConditionalInherent { .. } => {
                return Err(StaticBlockReason::ConditionalDispatch);
            }
        },
        Some(TraitDispatchSite::HeaderAssumed { .. } | TraitDispatchSite::AbstractRequirement { .. }) => return Err(StaticBlockReason::MissingAuthority),
        // The target is the packed value's own conformance, known only at runtime.
        Some(TraitDispatchSite::Existential(_)) => return Err(StaticBlockReason::DynamicSend),
    };
    Ok(CheckedCall::Site(StaticCallSite {
        target,
        specialization: authority.call_specialization.clone(),
        dispatch,
        conditional: authority.conditional_capability.clone(),
        result_type: authority.knowledge.ty(),
        source_range: range,
    }))
}

/// Exact call targets of the checked call expressions in `expressions`.
pub fn expression_call_targets<'e>(expressions: impl IntoIterator<Item = &'e ExpressionAnalysis>) -> Vec<CallableId> {
    expressions
        .into_iter()
        .filter_map(|expression| match checked_call(expression, expression.range) {
            Ok(CheckedCall::Site(site)) => Some(site.target),
            _ => None,
        })
        .collect()
}

/// Reachable checked programs and their module constant reads. This is a
/// conservative executable closure, not a trace of branches actually taken.
#[derive(Default)]
pub(crate) struct StaticCallableFrontier {
    pub bodies: BTreeSet<CallableId>,
    pub constant_reads: BTreeSet<SymbolId>,
}

pub(crate) fn reachable_static_callable_frontier(
    roots: impl IntoIterator<Item = CallableId>,
    table: &StaticCallableProgramTable,
    witnesses: &dyn Fn(&crate::traits::TraitRequirementId) -> Vec<CallableId>,
) -> StaticCallableFrontier {
    let mut frontier = StaticCallableFrontier::default();
    let mut visited = BTreeSet::new();
    let mut pending = roots.into_iter().collect::<Vec<_>>();
    while let Some(callable) = pending.pop() {
        if !visited.insert(callable.clone()) {
            continue;
        }
        let Some(lowering) = table.get(&callable) else {
            continue;
        };
        // A blocked lowering is also source-dependent: an edit may make
        // the same callable eligible without changing its signature.
        frontier.bodies.insert(callable);
        let StaticCallableLowering::Program(program) = lowering else {
            continue;
        };
        frontier.constant_reads.extend(program.static_constant_reads.iter().cloned());
        for site in program.calls.iter() {
            pending.push(site.target.clone());
            if let StaticCallDispatch::Assumed { requirement, .. } = &site.dispatch {
                pending.extend(witnesses(requirement));
            }
        }
    }
    frontier
}

/// One exact owner in the conservative mixed execution graph.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum StaticExecutionOwner {
    Definition(crate::identity::DeclarationId),
    Callable(CallableId),
}

/// A single owner's outgoing executable edges and constant reads. Used by
/// both acquisition and the post-acquisition bulk walk.
#[derive(Default)]
pub(crate) struct StaticExecutionEdges {
    pub definitions: BTreeSet<crate::identity::DeclarationId>,
    pub calls: Vec<StaticCallSite>,
    pub constant_reads: BTreeSet<SymbolId>,
}

impl StaticExecutionEdges {
    pub(crate) fn owners(&self, witnesses: &dyn Fn(&crate::traits::TraitRequirementId) -> Vec<CallableId>) -> BTreeSet<StaticExecutionOwner> {
        let mut owners = self.definitions.iter().cloned().map(StaticExecutionOwner::Definition).collect::<BTreeSet<_>>();
        for site in &self.calls {
            owners.insert(StaticExecutionOwner::Callable(site.target.clone()));
            if let StaticCallDispatch::Assumed { requirement, .. } = &site.dispatch {
                owners.extend(witnesses(requirement).into_iter().map(StaticExecutionOwner::Callable));
            }
        }
        owners
    }

    pub(crate) fn has_assumed_calls(&self) -> bool {
        self.calls.iter().any(|site| !matches!(site.dispatch, StaticCallDispatch::Exact))
    }
}

fn checked_execution_calls<'e>(expressions: impl IntoIterator<Item = &'e ExpressionAnalysis>) -> Vec<StaticCallSite> {
    expressions
        .into_iter()
        .filter_map(|expression| match checked_call(expression, expression.range) {
            Ok(CheckedCall::Site(site)) => Some(site),
            _ => None,
        })
        .collect()
}

pub(crate) fn static_expression_execution_edges(checked: &crate::static_constant::CheckedStaticExpression) -> StaticExecutionEdges {
    StaticExecutionEdges {
        definitions: checked.static_applications.iter().map(|site| site.target.clone()).collect(),
        calls: checked_execution_calls(checked.expressions.values()),
        constant_reads: Default::default(), // Direct reads are acquired separately.
    }
}

pub(crate) fn static_definition_execution_edges(product: &crate::static_definition::StaticDefinitionProduct) -> StaticExecutionEdges {
    if let Some(body) = &product.checked_body {
        StaticExecutionEdges {
            definitions: body.static_applications.iter().map(|site| site.target.clone()).collect(),
            calls: checked_execution_calls(body.expressions.values().filter(|expression| {
                // Checked intrinsic rows carry their own authority.
                !body
                    .static_operations
                    .get(&expression.id)
                    .is_some_and(|op| expression.callable.as_ref() == Some(&op.callable))
            })),
            constant_reads: body.static_constant_reads.iter().cloned().collect(),
        }
    } else if let Some(program) = &product.canonical_program {
        StaticExecutionEdges {
            definitions: program.applications.iter().map(|site| site.target.clone()).collect(),
            constant_reads: program.static_constant_reads.iter().cloned().collect(),
            ..Default::default()
        }
    } else {
        Default::default()
    }
}

pub(crate) fn static_callable_execution_edges(lowering: &StaticCallableLowering) -> StaticExecutionEdges {
    match lowering {
        StaticCallableLowering::Program(program) => StaticExecutionEdges {
            definitions: program.applications.iter().map(|site| site.target.clone()).collect(),
            calls: program.calls.to_vec(),
            constant_reads: program.static_constant_reads.iter().cloned().collect(),
        },
        StaticCallableLowering::Blocked(_) => Default::default(),
    }
}

/// Unified local definition/callable closure. The conservative reachability
/// graph is not a runtime trace: recursive owners are visited at most once.
#[derive(Default)]
pub(crate) struct StaticExecutionFrontier {
    pub definitions: BTreeSet<crate::identity::DeclarationId>,
    pub bodies: BTreeSet<CallableId>,
    pub constant_reads: BTreeSet<SymbolId>,
}

impl StaticExecutionFrontier {
    pub(crate) fn record(&mut self, owner: StaticExecutionOwner, reads: BTreeSet<SymbolId>) {
        match owner {
            StaticExecutionOwner::Definition(id) => {
                self.definitions.insert(id);
            }
            StaticExecutionOwner::Callable(id) => {
                self.bodies.insert(id);
            }
        }
        self.constant_reads.extend(reads);
    }
}

pub(crate) fn reachable_static_execution_frontier(
    checked: &crate::static_constant::CheckedStaticExpression,
    definitions: &crate::static_definition::StaticDefinitionTable,
    programs: &StaticCallableProgramTable,
    witnesses: &dyn Fn(&crate::traits::TraitRequirementId) -> Vec<CallableId>,
) -> StaticExecutionFrontier {
    let mut pending = static_expression_execution_edges(checked).owners(witnesses);
    let mut visited = BTreeSet::new();
    let mut frontier = StaticExecutionFrontier::default();
    while let Some(owner) = pending.pop_first() {
        if !visited.insert(owner.clone()) {
            continue;
        }
        let edges = match &owner {
            StaticExecutionOwner::Definition(id) => definitions
                .get(id)
                .map_or_else(StaticExecutionEdges::default, |product| static_definition_execution_edges(product)),
            StaticExecutionOwner::Callable(id) => {
                let Some(program) = programs.get(id) else { continue };
                static_callable_execution_edges(program)
            }
        };
        pending.extend(edges.owners(witnesses).into_iter().filter(|owner| !visited.contains(owner)));
        frontier.record(owner, edges.constant_reads);
    }
    frontier
}

pub(crate) fn merge_execution_frontier(checked: &mut crate::static_constant::CheckedStaticConstantInitializer, frontier: StaticExecutionFrontier) {
    if !frontier.definitions.is_empty() {
        let mut dependencies = checked.dependencies.to_vec();
        dependencies.extend(
            frontier
                .definitions
                .into_iter()
                .map(crate::checker::analysis::SemanticDependency::StaticDefinition),
        );
        dependencies.sort();
        dependencies.dedup();
        checked.expression.dependencies = dependencies.into();
    }
    merge_execution_constant_reads(checked, frontier.constant_reads);
}

/// Module `const` bindings read by any program reachable from `roots`.
pub fn reachable_static_constant_reads(
    roots: impl IntoIterator<Item = CallableId>,
    table: &StaticCallableProgramTable,
    witnesses: &dyn Fn(&crate::traits::TraitRequirementId) -> Vec<CallableId>,
) -> BTreeSet<SymbolId> {
    reachable_static_callable_frontier(roots, table, witnesses).constant_reads
}

/// Merge executable constant reads into the checked initializer's canonical
/// semantic dependencies. Both acquisition phases use the same evidence.
pub(crate) fn merge_execution_constant_reads(checked: &mut crate::static_constant::CheckedStaticConstantInitializer, reads: BTreeSet<SymbolId>) {
    if reads.is_empty() {
        return;
    }
    let mut dependencies = checked.dependencies.to_vec();
    let mut constant_reads = checked.static_constant_reads.to_vec();
    for symbol in reads {
        dependencies.push(crate::checker::analysis::SemanticDependency::StaticConstant(
            crate::static_constant::StaticConstantId(symbol.clone()),
        ));
        constant_reads.push(symbol);
    }
    dependencies.sort();
    dependencies.dedup();
    constant_reads.sort();
    constant_reads.dedup();
    checked.expression.dependencies = dependencies.into();
    checked.expression.static_constant_reads = constant_reads.into();
}

/// Why a lowered callable is not static-eligible (§15.1, greatest fixpoint).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaticIneligibility {
    /// The body itself contains a blocking construct.
    Blocked(StaticBlock),
    /// The body calls an ineligible callee at `range`.
    Callee {
        /// The ineligible callee.
        callee: CallableId,
        /// The call's source range.
        range: SourceRange,
    },
}

/// Static eligibility over the single callable-dependency graph.
///
/// A callable is eligible when its body lowered and every exact call edge
/// targets a registered `const native` operation or an eligible callable.
/// Recursive components are eligible unless an edge leaves them for an
/// ineligible callee (greatest fixpoint). Assumed trait dispatch edges are
/// decided by the executing evidence and are not edges here. `external`
/// decides callees without a lowered body (foreign or native callables).
/// `authorized_edge` enforces the checked package boundary even when a
/// foreign implementation helper's program is present in the table.
pub fn static_ineligibility(
    table: &StaticCallableProgramTable,
    external: &dyn Fn(&CallableId) -> bool,
    authorized_edge: &dyn Fn(&telos_modules::ModuleId, &CallableId) -> bool,
) -> BTreeMap<CallableId, StaticIneligibility> {
    let registry = crate::const_native::ConstNativeRegistry::canonical();
    let mut ineligible = BTreeMap::new();
    for (callable, lowering) in table.iter() {
        if let StaticCallableLowering::Blocked(block) = lowering {
            ineligible.insert(callable.clone(), StaticIneligibility::Blocked(block.clone()));
        }
    }
    loop {
        let mut changed = false;
        for (callable, lowering) in table.iter() {
            let StaticCallableLowering::Program(program) = lowering else { continue };
            if ineligible.contains_key(callable) {
                continue;
            }
            let failing = program.calls.iter().find(|site| {
                matches!(site.dispatch, StaticCallDispatch::Exact)
                    && (!authorized_edge(callable.module(), &site.target)
                        || (registry.operation(&site.target).is_none()
                            && match table.get(&site.target) {
                                Some(_) => ineligible.contains_key(&site.target),
                                None => !external(&site.target),
                            }))
            });
            if let Some(site) = failing {
                ineligible.insert(
                    callable.clone(),
                    StaticIneligibility::Callee {
                        callee: site.target.clone(),
                        range: site.source_range,
                    },
                );
                changed = true;
            }
        }
        if !changed {
            return ineligible;
        }
    }
}

pub(crate) fn collect_pattern_bindings(pattern: &FrozenPatternResolution, bindings: &mut Vec<BindingId>) {
    use crate::match_semantics::PatternResolution;
    match pattern {
        PatternResolution::Wildcard
        | PatternResolution::Literal(_)
        | PatternResolution::Range(_)
        | PatternResolution::Selector(_)
        | PatternResolution::SelectorPattern(_) => {}
        PatternResolution::Map(map) => {
            for entry in map.entries.iter() {
                collect_pattern_bindings(&entry.child, bindings);
            }
        }
        PatternResolution::Binding { binding, .. } => bindings.push(*binding),
        PatternResolution::TypeTest(tt) => {
            collect_pattern_bindings(&tt.inner, bindings);
        }
        PatternResolution::Variant(variant) => {
            for candidate in variant.candidates.iter() {
                for field in candidate.fields.iter() {
                    collect_pattern_bindings(&field.child, bindings);
                }
            }
        }
        PatternResolution::Or(or) => {
            for alternative in or.alternatives.iter() {
                collect_pattern_bindings(&alternative.pattern, bindings);
            }
        }
        PatternResolution::Product(product) => {
            for field in product.fields.iter() {
                collect_pattern_bindings(&field.child, bindings);
            }
        }
        PatternResolution::Tuple(tuple) => {
            for element in tuple.positional.iter() {
                collect_pattern_bindings(&element.child, bindings);
            }
            if let Some(crate::match_semantics::TupleRestResolution::Capture { pattern, .. }) = tuple.positional_rest.as_ref() {
                collect_pattern_bindings(pattern, bindings);
            }
            for element in tuple.labeled.iter() {
                collect_pattern_bindings(&element.child, bindings);
            }
            if let Some(crate::match_semantics::TupleRestResolution::Capture { pattern, .. }) = tuple.labeled_rest.as_ref() {
                collect_pattern_bindings(pattern, bindings);
            }
            if let Some(crate::match_semantics::TupleRestResolution::Capture { pattern, .. }) = tuple.complete_rest.as_ref() {
                collect_pattern_bindings(pattern, bindings);
            }
        }
        PatternResolution::Sequence(seq) => {
            for element in seq.prefix.iter() {
                collect_pattern_bindings(element, bindings);
            }
            if let Some(crate::match_semantics::SequenceRestResolution::Capture { pattern, .. }) = seq.rest.as_ref() {
                collect_pattern_bindings(pattern, bindings);
            }
        }
        PatternResolution::Record(rec) => {
            for field in rec.fields.iter() {
                collect_pattern_bindings(&field.child, bindings);
            }
            if let Some(crate::match_semantics::RecordRestResolution::Capture { pattern, .. }) = rec.rest.as_ref() {
                collect_pattern_bindings(pattern, bindings);
            }
        }
    }
    bindings.sort();
    bindings.dedup();
}

fn pack_expressions(items: &[PackItem], range: SourceRange) -> Result<Vec<&Expr>, (SourceRange, StaticBlockReason)> {
    items
        .iter()
        .map(|item| match item {
            PackItem::Positional { expr, .. } => Ok(expr),
            PackItem::Labeled { value, .. } => Ok(value),
            PackItem::Expand { .. } => Err((range, StaticBlockReason::Construct("an argument expansion"))),
        })
        .collect()
}

/// Whether a class-side call's receiver only names its owner type.
fn is_type_reference(expr: &Expr) -> bool {
    matches!(expr, Expr::Var { .. } | Expr::TypeForm(_) | Expr::AssociatedLookup(_))
}

fn statement_range(statement: &Statement) -> SourceRange {
    match statement {
        Statement::Expr { range, .. }
        | Statement::Break { range }
        | Statement::Continue { range }
        | Statement::Semicolon { range }
        | Statement::Throw { range, .. } => *range,
        Statement::Let(binding) => binding.range,
        Statement::Return(statement) => statement.range,
        Statement::For(statement) => statement.range,
        _ => SourceRange::default(),
    }
}

fn expr_construct(expr: &Expr) -> &'static str {
    match expr {
        Expr::Block(_) => "a closure",
        Expr::Field { .. } => "a class field",
        Expr::SuperVar { .. } => "`super`",
        Expr::CatchAllTarget { .. } => "a catch-all target",
        Expr::CurrentModule { .. } => "a module value",
        Expr::SetProperty(_) | Expr::SetIndex(_) => "mutation",
        Expr::Index(_) => "subscripting",
        Expr::IfLet(_) | Expr::WhileLet(_) => "a pattern conditional",
        Expr::Range(_) => "a range",
        Expr::CallableReference(_) => "a callable reference",
        Expr::BracketLiteral(_) | Expr::MapLiteral(_) | Expr::SetLiteral(_) => "a collection literal",
        Expr::RecordLiteral(_) | Expr::RecordConstruction(_) => "a record",
        Expr::TupleLiteral(_) => "a tuple",
        Expr::ComparisonChain(_) => "a comparison chain",
        Expr::TypeTest(_) | Expr::Membership(_) | Expr::IsMembership(_) => "a type test",
        _ => "this expression",
    }
}
