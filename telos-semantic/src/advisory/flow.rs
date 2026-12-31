//! One-pass advisory statement flow over compiler-owned source identities.

use std::cell::RefCell;
use std::collections::BTreeMap;

use telos_ast::ast::{Pattern, Statement};
use telos_common::range::SourceRange;
use telos_common::selector::SelectorSlot;

use crate::identity::{CallableId, CallableParameterId, DeclarationId, DispatchSide, FieldId, SourceSiteId};
use crate::source_index::SourceScopeIndex;

use super::analyzer::{
    AdvisoryBuiltins, AdvisoryCallObservation, AdvisoryExpressionContext, CallableForShapeResolver, FormalCallResultResolver, MethodFamilyResolver,
    ModuleMemberResolver, analyze_expr,
};
use super::{AdvisoryConfidence, AdvisoryFact, AdvisoryOrigin, AdvisoryParameterSlot, ValueShape};

/// Static inputs shared by one advisory callable traversal.
pub struct AdvisoryFlowContext<'a> {
    pub scope_index: &'a SourceScopeIndex,
    pub fields: &'a BTreeMap<FieldId, AdvisoryFact>,
    pub callable_returns: &'a BTreeMap<CallableId, AdvisoryFact>,
    pub builtins: &'a AdvisoryBuiltins,
    pub current_owner: Option<&'a DeclarationId>,
    pub dispatch_side: DispatchSide,
    pub source_site_for_range: &'a dyn Fn(SourceRange) -> Option<SourceSiteId>,
    pub resolved_callable_for_range: &'a dyn Fn(SourceRange) -> Option<CallableId>,
    pub resolve_callable_for_shape: Option<CallableForShapeResolver<'a>>,
    pub resolve_formal_call_result: Option<FormalCallResultResolver<'a>>,
    pub advisory_transfer_target: Option<&'a dyn Fn(&CallableId) -> CallableId>,
    pub resolve_module_member: Option<ModuleMemberResolver<'a>>,
    pub resolve_method_family: Option<MethodFamilyResolver<'a>>,
}

/// Published advisory facts collected by one callable traversal.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AdvisoryFlowProduct {
    /// Current advisory value for each canonical source binding declaration.
    pub bindings: BTreeMap<SourceSiteId, AdvisoryFact>,
    /// Expression facts keyed by canonical source occurrence site.
    pub expressions: BTreeMap<SourceSiteId, AdvisoryFact>,
    /// Advisory facts observed at normal return statements.
    pub returns: Vec<AdvisoryFact>,
    /// Canonical call targets keyed by the exact selector/name source range.
    pub call_targets: Vec<(SourceRange, CallableId)>,
    /// Closed block-target facts keyed by canonical higher-order call expression site.
    pub higher_order_calls: BTreeMap<SourceSiteId, AdvisoryFact>,
    /// Parameter facts contributed by resolved call sites in this traversal.
    pub parameter_contributions: BTreeMap<AdvisoryParameterSlot, AdvisoryFact>,
    /// Advisory facts observed for implicit field assignments.
    pub field_writes: BTreeMap<FieldId, AdvisoryFact>,
    /// Tail expression fact for implicit callable return semantics.
    pub tail: Option<AdvisoryFact>,
}

impl AdvisoryFlowProduct {
    /// Joins all observed normal return facts.
    pub fn normal_return(&self) -> AdvisoryFact {
        self.returns
            .iter()
            .cloned()
            .chain(self.tail.iter().cloned())
            .reduce(|left, right| left.join(&right))
            .unwrap_or_else(AdvisoryFact::unknown)
    }
}

/// Analyzes statements once, sharing one mutable binding environment across
/// expression, declaration, and return collection.
pub fn analyze_statements(
    statements: &[Statement],
    context: &AdvisoryFlowContext<'_>,
    mut seed_bindings: BTreeMap<SourceSiteId, AdvisoryFact>,
) -> AdvisoryFlowProduct {
    let mut product = AdvisoryFlowProduct {
        bindings: std::mem::take(&mut seed_bindings),
        ..AdvisoryFlowProduct::default()
    };
    for (index, statement) in statements.iter().enumerate() {
        let value = analyze_statement(statement, context, &mut product);
        if index + 1 == statements.len() {
            product.tail = value;
        }
    }
    product
}

fn analyze_statement(statement: &Statement, context: &AdvisoryFlowContext<'_>, product: &mut AdvisoryFlowProduct) -> Option<AdvisoryFact> {
    match statement {
        Statement::Let(binding) => {
            let value = binding
                .value
                .as_ref()
                .map(|expr| analyze_expression(expr, context, product))
                .unwrap_or_else(AdvisoryFact::unknown);
            bind_pattern(&binding.pattern, &value, context, product);
            None
        }
        Statement::Return(return_statement) => {
            if let Some(expr) = &return_statement.value {
                let fact = analyze_expression(expr, context, product);
                product.returns.push(fact);
            }
            None
        }
        Statement::Expr { expr, .. } => Some(analyze_expression(expr, context, product)),
        Statement::Throw { expr, .. } => {
            let _ = analyze_expression(expr, context, product);
            None
        }
        Statement::For(for_statement) => {
            for lane in &for_statement.lanes {
                let iterable = analyze_expression(&lane.iter, context, product);
                bind_pattern(&lane.pattern, &iterable.element_fact(), context, product);
                if let Some(index) = &lane.index {
                    if let Some(binding) = context.scope_index.binding_for_declaration(index.range) {
                        let fact = AdvisoryFact::new(ValueShape::Unknown, AdvisoryConfidence::Flow)
                            .derive(AdvisoryConfidence::Flow, AdvisoryOrigin::Binding(binding.declaration_site.clone()));
                        product.bindings.insert(binding.declaration_site.clone(), fact);
                    }
                }
                match &for_statement.body {
                    telos_ast::ast::Expr::LexicalBlock(block) => {
                        for body_statement in &block.body {
                            let _ = analyze_statement(body_statement, context, product);
                        }
                    }
                    body => {
                        let _ = analyze_expression(body, context, product);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

fn analyze_expression(expr: &telos_ast::ast::Expr, context: &AdvisoryFlowContext<'_>, product: &mut AdvisoryFlowProduct) -> AdvisoryFact {
    let scope = context.scope_index.scope_at(expr.range().start);
    let calls = RefCell::new(Vec::new());
    let observe_call = |call: AdvisoryCallObservation| calls.borrow_mut().push(call);
    let higher_order_calls = RefCell::new(Vec::new());
    let observe_higher_order_call = |range, fact| higher_order_calls.borrow_mut().push((range, fact));
    let expressions = RefCell::new(Vec::new());
    let observe_expression = |range, fact| expressions.borrow_mut().push((range, fact));
    let field_writes = RefCell::new(Vec::new());
    let observe_field = |field, fact| field_writes.borrow_mut().push((field, fact));
    let expression_context = AdvisoryExpressionContext {
        scope_index: context.scope_index,
        scope,
        bindings: &product.bindings,
        fields: context.fields,
        callable_returns: context.callable_returns,
        builtins: context.builtins,
        current_owner: context.current_owner,
        dispatch_side: context.dispatch_side,
        source_site_for_range: context.source_site_for_range,
        resolved_callable_for_range: context.resolved_callable_for_range,
        resolve_callable_for_shape: context.resolve_callable_for_shape,
        resolve_formal_call_result: context.resolve_formal_call_result,
        advisory_transfer_target: context.advisory_transfer_target,
        resolve_module_member: context.resolve_module_member,
        resolve_method_family: context.resolve_method_family,
        call_observer: Some(&observe_call),
        higher_order_call_observer: Some(&observe_higher_order_call),
        expression_observer: Some(&observe_expression),
        field_observer: Some(&observe_field),
    };
    let fact = analyze_expr(expr, &expression_context);
    for call in calls.into_inner() {
        record_call_contributions(product, context, call);
    }
    for (range, observed) in higher_order_calls.into_inner() {
        if let Some(site) = (context.source_site_for_range)(range) {
            product
                .higher_order_calls
                .entry(site)
                .and_modify(|old| *old = old.join(&observed))
                .or_insert(observed);
        }
    }
    for (range, observed) in expressions.into_inner() {
        if let Some(site) = (context.source_site_for_range)(range) {
            product.expressions.insert(site, observed);
        }
    }
    for (field, observed) in field_writes.into_inner() {
        product
            .field_writes
            .entry(field)
            .and_modify(|old| *old = old.join(&observed))
            .or_insert(observed);
    }
    fact
}

fn record_call_contributions(product: &mut AdvisoryFlowProduct, context: &AdvisoryFlowContext<'_>, call: AdvisoryCallObservation) {
    if let Some(range) = call.target_range {
        product.call_targets.push((range, call.target.clone()));
    }
    let mut positional = 0;
    for argument in call.arguments {
        let index = if let Some(label) = argument.label.as_deref() {
            call.target
                .selector
                .slots
                .iter()
                .position(|slot| matches!(slot, SelectorSlot::Label(candidate) if candidate == label))
        } else {
            let index = call
                .target
                .selector
                .slots
                .iter()
                .enumerate()
                .filter(|(_, slot)| matches!(slot, SelectorSlot::Positional))
                .nth(positional)
                .map(|(index, _)| index);
            positional += 1;
            index
        };
        let Some(index) = index else { continue };
        if matches!(argument.fact.shape, ValueShape::Unknown) {
            continue;
        }
        let fact = if let Some(site) = (context.source_site_for_range)(call.range) {
            argument.fact.derive(AdvisoryConfidence::Interprocedural, AdvisoryOrigin::CallSite(site))
        } else {
            argument
                .fact
                .derive(AdvisoryConfidence::Interprocedural, AdvisoryOrigin::Callable(call.target.clone()))
        };
        let slot = CallableParameterId::new(call.target.clone(), index as u32);
        product
            .parameter_contributions
            .entry(slot)
            .and_modify(|old| *old = old.join(&fact))
            .or_insert(fact);
    }
}

fn bind_pattern(pattern: &Pattern, fact: &AdvisoryFact, context: &AdvisoryFlowContext<'_>, product: &mut AdvisoryFlowProduct) {
    match pattern {
        Pattern::Name { range, .. } => {
            if let Some(binding) = context.scope_index.binding_for_declaration(*range) {
                let value = fact
                    .clone()
                    .derive(AdvisoryConfidence::Flow, AdvisoryOrigin::Binding(binding.declaration_site.clone()));
                product.bindings.insert(binding.declaration_site.clone(), value);
            }
        }
        Pattern::TypeTest { inner, .. } => {
            bind_pattern(inner, fact, context, product);
        }
        Pattern::Tuple {
            positionals,
            positional_rest,
            labeled,
            labeled_rest,
            complete_rest,
            ..
        } => {
            for (positional_index, pattern) in positionals.iter().enumerate() {
                bind_pattern(pattern, &fact.at_index(positional_index), context, product);
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = positional_rest {
                bind_pattern(pattern, &fact.rest_shape(), context, product);
            }
            for entry in labeled {
                bind_pattern(&entry.pattern, &AdvisoryFact::unknown(), context, product);
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = labeled_rest {
                bind_pattern(pattern, &AdvisoryFact::unknown(), context, product);
            }
            if let Some(telos_ast::ast::TuplePatternRest::Capture { pattern, .. }) = complete_rest {
                bind_pattern(pattern, &AdvisoryFact::unknown(), context, product);
            }
        }
        Pattern::List { elements, rest, .. } => {
            for (index, element) in elements.iter().enumerate() {
                bind_pattern(element, &fact.at_index(index), context, product);
            }
            if let Some(telos_ast::ast::SequencePatternRest::Capture { pattern, .. }) = rest {
                bind_pattern(pattern, &fact.rest_shape(), context, product);
            }
        }
        Pattern::Wildcard { .. }
        | Pattern::Bool { .. }
        | Pattern::Char { .. }
        | Pattern::Int { .. }
        | Pattern::String { .. }
        | Pattern::Symbol { .. }
        | Pattern::Selector { .. }
        | Pattern::Range { .. } => {}
        Pattern::Or { alternatives, .. } => {
            for alt in alternatives {
                bind_pattern(alt, fact, context, product);
            }
        }
        Pattern::QualifiedProduct { shape, .. } => bind_pattern(shape, &AdvisoryFact::unknown(), context, product),
        Pattern::Variant(variant) => match &variant.mode {
            telos_ast::ast::VariantPatternMode::ExactCall { arguments } => {
                for argument in arguments {
                    bind_pattern(&argument.pattern, &AdvisoryFact::unknown(), context, product);
                }
            }
            telos_ast::ast::VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
                for argument in prefix.iter().chain(suffix.iter()) {
                    bind_pattern(&argument.pattern, &AdvisoryFact::unknown(), context, product);
                }
            }
            telos_ast::ast::VariantPatternMode::Singleton | telos_ast::ast::VariantPatternMode::WholeFamily { .. } => {}
        },
        Pattern::Record { entries, .. } => {
            for entry in entries {
                bind_pattern(&entry.pattern, &AdvisoryFact::unknown(), context, product);
            }
        }
        Pattern::Map { entries, .. } => {
            for entry in entries {
                bind_pattern(&entry.pattern, &AdvisoryFact::unknown(), context, product);
            }
        }
    }
}

trait AdvisoryFactShapeExt {
    fn at_index(&self, index: usize) -> AdvisoryFact;
    fn rest_shape(&self) -> AdvisoryFact;
    fn element_fact(&self) -> AdvisoryFact;
}

impl AdvisoryFactShapeExt for AdvisoryFact {
    fn at_index(&self, index: usize) -> AdvisoryFact {
        let shape = match &self.shape {
            ValueShape::Tuple(elements) | ValueShape::ExactList(elements) => elements.get(index).cloned().unwrap_or(ValueShape::Unknown),
            _ => ValueShape::Unknown,
        };
        let mut fact = self.clone();
        fact.shape = shape;
        fact.confidence = fact.confidence.join(AdvisoryConfidence::Flow);
        fact
    }

    fn rest_shape(&self) -> AdvisoryFact {
        let mut fact = self.clone();
        fact.shape = ValueShape::List(Box::new(self.shape.element_shape()));
        fact.confidence = fact.confidence.join(AdvisoryConfidence::Flow);
        fact
    }

    fn element_fact(&self) -> AdvisoryFact {
        let mut fact = self.clone();
        fact.shape = self.shape.element_shape();
        fact.confidence = fact.confidence.join(AdvisoryConfidence::Flow);
        fact
    }
}
