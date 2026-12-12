//! Artifact export, import, and lowering for checked operational static templates (`PERF003.C2.P7.T7.B`).

use super::import::{
    import_generic_conformance_key_with_allocation_budget, import_generic_signature_with_allocation_budget, import_stable_declaration_with_allocation_budget,
    import_stable_module_with_allocation_budget, import_stable_selector_with_allocation_budget, import_type_member_selector_with_allocation_budget,
};
use crate::identity::VariantId;
use crate::metadata::stable_identity::{to_stable_callable_with_context, to_stable_declaration_with_context, to_stable_module_with_context};
use crate::static_definition::{
    CanonicalCheckedStaticApplication, CanonicalStaticApplicationArgument, CanonicalStaticPattern, CanonicalStaticProgram, CheckedStaticApplication,
    CheckedStaticApplicationArgument, CheckedStaticBody, OperationalMatchArm, OperationalNode, OperationalTarget, OperationalTemplate, StaticBinaryOp,
    StaticBodyId, StaticDefinitionBodyRepr, StaticDefinitionSignature, StaticUnaryOp,
};
use crate::static_domain::StaticValueDomain;
use crate::static_eval::machine::canonical_symbol_spelling;
use crate::static_value::{StaticExportContext, StaticFloat, StaticRelocation, StaticValueStore};
use crate::types::store::TypeStore;
use crate::types::store::artifact::{TypeExportContext, TypeRelocation};
use num_bigint::BigInt;
use telos_ast::ast::{BinaryOp, BracketLiteralElement, Expr, LexicalBlock, MatchArmBody, Pattern, Statement, TupleLiteralEntry, UnaryOp};
use telos_compiler_artifact::semantic::operational::*;
use telos_compiler_artifact::{ArtifactError, ValidationError};
use telos_type_meta::allocation::AllocationBudget;

fn referential(message: impl Into<String>) -> ArtifactError {
    ValidationError::ReferentialIntegrity(message.into()).into()
}

impl CanonicalStaticProgram {
    pub fn from_checked_body(body: &CheckedStaticBody, values: &mut StaticValueStore, types: &TypeStore) -> Result<Self, ArtifactError> {
        if body
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == crate::diagnostic::DiagnosticCode::AnalysisInternalFailure)
        {
            return Err(referential("checked static body has failed semantic proof publication"));
        }
        let parameter_count = body
            .parameter_bindings
            .keys()
            .chain(body.kinded_parameters.keys())
            .max()
            .map_or(0, |idx| *idx + 1);
        let local_count = body.local_slots.len() as u32;
        body.local_proof_graph
            .validate()
            .map_err(|_| referential("checked static body has an invalid local proof graph"))?;
        let mut patterns = Vec::new();
        let root = match &body.root {
            StaticDefinitionBodyRepr::Operational(program) => return Ok((**program).clone()),
            StaticDefinitionBodyRepr::Expression(expr) => lower_expr(expr, body, values, types, &mut patterns)?,
            StaticDefinitionBodyRepr::Block(block) => lower_block(block, body, values, types, &mut patterns)?,
            StaticDefinitionBodyRepr::TypeForm(annotation) => lower_expr(&Expr::TypeForm(Box::new(annotation.clone())), body, values, types, &mut patterns)?,
        };

        let mut ordered_rows = body.static_applications.iter().collect::<Vec<_>>();
        ordered_rows.sort_unstable_by_key(|application| application.id.ordinal);
        let mut applications = Vec::with_capacity(ordered_rows.len());
        for (index, application) in ordered_rows.into_iter().enumerate() {
            let expected = u32::try_from(index).map_err(|_| referential("static application ordinal overflow"))?;
            if application.id.body != body.owner || application.id.ordinal != expected {
                return Err(referential("checked static application rows are not canonical for their body"));
            }
            let mut canonical_arguments = Vec::with_capacity(application.arguments.len());
            for argument in application.arguments.iter() {
                canonical_arguments.push(match argument {
                    CheckedStaticApplicationArgument::Kinded { parameter_index, term } => CanonicalStaticApplicationArgument::KindedTerm {
                        parameter_index: *parameter_index,
                        term: *term,
                    },
                    CheckedStaticApplicationArgument::KindedExpression { parameter_index, expression } => {
                        let nested = unique_application_for_expression(body, *expression)?;
                        CanonicalStaticApplicationArgument::KindedExpression {
                            parameter_index: *parameter_index,
                            application_ordinal: nested.id.ordinal,
                        }
                    }
                    CheckedStaticApplicationArgument::Value { parameter_index, .. } => CanonicalStaticApplicationArgument::Value {
                        parameter_index: *parameter_index,
                    },
                });
            }
            if application.signature.parameters.len() != canonical_arguments.len()
                || canonical_arguments.iter().enumerate().any(|(index, argument)| {
                    let parameter_index = match argument {
                        CanonicalStaticApplicationArgument::KindedTerm { parameter_index, .. }
                        | CanonicalStaticApplicationArgument::KindedExpression { parameter_index, .. }
                        | CanonicalStaticApplicationArgument::Value { parameter_index } => *parameter_index,
                    };
                    parameter_index as usize != index
                })
            {
                return Err(referential("checked static application arguments disagree with the target signature"));
            }
            for (parameter, argument) in application.signature.parameters.iter().zip(&canonical_arguments) {
                match (parameter.domain, argument) {
                    (StaticValueDomain::Kind(expected), CanonicalStaticApplicationArgument::KindedTerm { term, .. }) if types.kind_of(*term) == expected => {}
                    (StaticValueDomain::Kind(expected), CanonicalStaticApplicationArgument::KindedExpression { application_ordinal, .. }) => {
                        let nested = body
                            .static_applications
                            .iter()
                            .find(|candidate| candidate.id.ordinal == *application_ordinal)
                            .ok_or_else(|| referential("kinded-expression child application is missing"))?;
                        if nested.signature.result_domain.as_kind() != Some(expected) {
                            return Err(referential("kinded-expression child result kind disagrees with its parameter"));
                        }
                    }
                    (StaticValueDomain::ValueType(_), CanonicalStaticApplicationArgument::Value { .. }) => {}
                    _ => return Err(referential("checked static application argument category disagrees with its parameter")),
                }
            }
            applications.push(CanonicalCheckedStaticApplication {
                id: application.id.clone(),
                source_range: application.source_range,
                target: application.target.clone(),
                signature: application.signature.clone(),
                arguments: canonical_arguments.into_boxed_slice(),
            });
        }

        Ok(Self {
            owner: body.owner.clone(),
            parameter_count,
            local_count,
            root,
            applications: applications.into(),
            patterns: patterns.into(),
            local_proof_graph: body.local_proof_graph.clone(),
            kinded_parameters: body.kinded_parameters.keys().copied().collect::<Vec<_>>().into(),
            static_constant_reads: body.static_constant_reads.clone(),
            dependencies: body.dependencies.clone(),
            result: body.result,
            input_fingerprint: body.input_fingerprint,
            module_binding_fingerprint: body.module_binding_fingerprint,
        })
    }
}

fn unique_application_for_expression(body: &CheckedStaticBody, expression: crate::identity::ExpressionId) -> Result<&CheckedStaticApplication, ArtifactError> {
    let mut matches = body.static_applications.iter().filter(|application| application.expression == expression);
    let Some(application) = matches.next() else {
        return Err(referential("checked static application reference has no row"));
    };
    if matches.next().is_some() {
        return Err(referential("checked static application reference is ambiguous"));
    }
    Ok(application)
}

fn checked_application_for_range(
    body: &CheckedStaticBody,
    range: telos_common::range::SourceRange,
) -> Result<Option<&CheckedStaticApplication>, ArtifactError> {
    let mut expressions = body.expressions.iter().filter(|(_, analysis)| analysis.range == range).map(|(id, _)| *id);
    let Some(expression) = expressions.next() else {
        return Ok(None);
    };
    if expressions.next().is_some() {
        return Err(referential("static application expression range is ambiguous"));
    }
    let mut applications = body.static_applications.iter().filter(|application| application.expression == expression);
    let Some(application) = applications.next() else {
        return Ok(None);
    };
    if applications.next().is_some() {
        return Err(referential("static application expression maps to multiple checked rows"));
    }
    Ok(Some(application))
}

fn find_expression_analysis<'a>(
    body: &'a CheckedStaticBody,
    range: telos_common::range::SourceRange,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
) -> Option<&'a crate::checker::analysis::ExpressionAnalysis> {
    if !iteration_path.is_empty() {
        if let Some(scoped) = body.static_iteration_products.get(iteration_path) {
            if let Some((_, analysis)) = scoped.expressions.iter().find(|(_, analysis)| analysis.range == range) {
                return Some(analysis);
            }
        }
    }
    body.expressions
        .iter()
        .find(|(_, analysis)| analysis.range == range)
        .map(|(_, analysis)| analysis)
}

fn find_expression_analysis_entry<'a>(
    body: &'a CheckedStaticBody,
    range: telos_common::range::SourceRange,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
) -> Result<Option<(crate::identity::ExpressionId, &'a crate::checker::analysis::ExpressionAnalysis)>, ArtifactError> {
    if !iteration_path.is_empty() {
        if let Some(scoped) = body.static_iteration_products.get(iteration_path) {
            let mut matches = scoped.expressions.iter().filter(|(_, analysis)| analysis.range == range);
            if let Some((id, analysis)) = matches.next() {
                if matches.next().is_some() {
                    return Err(referential("static iteration expression range is ambiguous"));
                }
                return Ok(Some((*id, analysis)));
            }
        }
    }
    let mut matches = body.expressions.iter().filter(|(_, analysis)| analysis.range == range);
    let Some((id, analysis)) = matches.next() else {
        return Ok(None);
    };
    if matches.next().is_some() {
        return Err(referential("checked expression range is ambiguous"));
    }
    Ok(Some((*id, analysis)))
}

fn checked_expression_for_lowering<'a>(
    body: &'a CheckedStaticBody,
    range: telos_common::range::SourceRange,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
) -> Result<(crate::identity::ExpressionId, &'a crate::checker::analysis::ExpressionAnalysis), ArtifactError> {
    let (id, analysis) =
        find_expression_analysis_entry(body, range, iteration_path)?.ok_or_else(|| referential("missing checked expression analysis for static operation"))?;
    if !matches!(analysis.status, crate::checker::analysis::AnalysisStatus::Ready) {
        return Err(referential("static operation expression is not semantically ready"));
    }
    Ok((id, analysis))
}

fn checked_proof_predicate_for_range<'a>(
    body: &'a CheckedStaticBody,
    range: telos_common::range::SourceRange,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
) -> Result<Option<&'a crate::checker::proof_predicate::ProofPredicateResolution>, ArtifactError> {
    if !iteration_path.is_empty() {
        if let Some(scoped) = body.static_iteration_products.get(iteration_path) {
            if let Some(predicate) = scoped.proof_predicates.values().find(|p| p.range == range) {
                return Ok(Some(predicate));
            }
        }
    }
    let mut expressions = body.expressions.iter().filter(|(_, analysis)| analysis.range == range).map(|(id, _)| *id);
    let Some(expression) = expressions.next() else {
        return Ok(None);
    };
    if expressions.next().is_some() {
        return Err(referential("proof predicate expression range is ambiguous"));
    }
    let Some(predicate) = body.proof_predicates.get(&expression) else {
        return Ok(None);
    };
    if predicate.expression != expression || predicate.range != range {
        return Err(referential("proof predicate resolution disagrees with its checked expression"));
    }
    Ok(Some(predicate))
}

#[allow(clippy::too_many_arguments)]
fn lower_application_node(
    annotation: &telos_ast::ast::TypeAnnotation,
    body: &CheckedStaticBody,
    application: &CheckedStaticApplication,
    values: &mut StaticValueStore,
    types: &TypeStore,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
    lane: ExpressionLane,
    patterns: &mut Vec<CanonicalStaticPattern>,
    path: &mut std::collections::BTreeSet<u32>,
) -> Result<OperationalNode, ArtifactError> {
    use telos_ast::ast::{GenericArgumentSyntax, TypeAnnotationExpr};

    if !path.insert(application.id.ordinal) {
        return Err(referential("checked static application graph contains a cycle"));
    }
    let TypeAnnotationExpr::Application {
        arguments: syntax_arguments, ..
    } = &annotation.expr
    else {
        return Err(referential("checked static application syntax is not an application"));
    };
    if syntax_arguments.len() != application.arguments.len() {
        return Err(referential("checked static application argument count disagrees with syntax"));
    }
    let mut arguments = Vec::with_capacity(application.arguments.len());
    for (argument, syntax) in application.arguments.iter().zip(syntax_arguments.iter()) {
        arguments.push(match argument {
            CheckedStaticApplicationArgument::Kinded { term, .. } => OperationalNode::TypeForm(*term),
            CheckedStaticApplicationArgument::KindedExpression { parameter_index, expression } => {
                let expected_kind = application
                    .signature
                    .parameters
                    .get(*parameter_index as usize)
                    .and_then(|parameter| parameter.domain.as_kind())
                    .ok_or_else(|| referential("kinded-expression static argument has no expected kind"))?;
                let nested = unique_application_for_expression(body, *expression)?;
                let child_annotation = match syntax {
                    GenericArgumentSyntax::Single(ann) => ann,
                    GenericArgumentSyntax::Value(expr) => match expr.as_ref() {
                        Expr::TypeForm(ann) => ann.as_ref(),
                        _ => return Err(referential("kinded-expression static argument is not a type form")),
                    },
                    _ => return Err(referential("unsupported kinded-expression static argument syntax")),
                };
                lower_application_node(
                    child_annotation,
                    body,
                    nested,
                    values,
                    types,
                    iteration_path,
                    ExpressionLane::Kinded(expected_kind),
                    patterns,
                    path,
                )?
            }
            CheckedStaticApplicationArgument::Value { expression, .. } => {
                let analysis = body
                    .expressions
                    .get(expression)
                    .ok_or_else(|| referential("checked static value argument has no expression authority"))?;
                if !matches!(analysis.status, crate::checker::analysis::AnalysisStatus::Ready) {
                    return Err(referential("checked static value argument is not ready"));
                }
                match syntax {
                    GenericArgumentSyntax::Value(arg_expr) => {
                        lower_expr_with_path(arg_expr, body, values, types, iteration_path, ExpressionLane::Value, patterns)?
                    }
                    GenericArgumentSyntax::Single(type_form) => lower_expr_with_path(
                        &Expr::TypeForm(Box::new(type_form.clone())),
                        body,
                        values,
                        types,
                        iteration_path,
                        ExpressionLane::Value,
                        patterns,
                    )?,
                    _ => return Err(referential("unsupported static value argument syntax")),
                }
            }
        });
    }
    path.remove(&application.id.ordinal);
    let node = OperationalNode::StaticApplication {
        application_ordinal: application.id.ordinal,
        arguments,
    };
    if lane == ExpressionLane::Value && application.signature.result_domain.is_kind() {
        Ok(OperationalNode::ReifyKindedResult(Box::new(node)))
    } else {
        Ok(node)
    }
}

/// Operational consumers determine the lane; a kinded result does not
/// make every intermediate expression in its body a kinded term.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ExpressionLane {
    Value,
    Kinded(crate::types::id::KindId),
}

impl ExpressionLane {
    fn result(body: &CheckedStaticBody) -> Self {
        match body.result.as_kind() {
            Some(kind) => Self::Kinded(kind),
            None => Self::Value,
        }
    }

    fn denotation(self, ty: crate::types::id::TypeId) -> OperationalNode {
        match self {
            Self::Kinded(_) => OperationalNode::TypeForm(ty),
            Self::Value => OperationalNode::TypeValue(ty),
        }
    }

    fn expected_kind(self) -> Option<crate::types::id::KindId> {
        match self {
            Self::Kinded(kind) => Some(kind),
            Self::Value => None,
        }
    }
}

fn lower_denotation_for_lane(body: &CheckedStaticBody, types: &TypeStore, lane: ExpressionLane, ty: crate::types::id::TypeId) -> OperationalNode {
    if lane == ExpressionLane::Value
        && let crate::types::store::TypeData::Parameter(parameter) = types.get(ty)
        && let Some((&index, _)) = body.kinded_parameters.iter().find(|(_, candidate)| **candidate == *parameter)
    {
        OperationalNode::ReifyKindedResult(Box::new(OperationalNode::ReadParameter(index)))
    } else {
        lane.denotation(ty)
    }
}

fn lower_definition_binding(body: &CheckedStaticBody, binding: crate::identity::BindingId) -> Result<OperationalNode, ArtifactError> {
    if let Some((&index, _)) = body.parameter_bindings.iter().find(|(_, candidate)| **candidate == binding) {
        Ok(OperationalNode::ReadParameter(index))
    } else if let Some(&slot) = body.local_slots.get(&binding) {
        Ok(OperationalNode::ReadLocal(slot))
    } else if let Some(symbol) = body.static_constant_bindings.get(&binding) {
        Ok(OperationalNode::ReadStaticConstant(symbol.clone()))
    } else {
        Err(referential(format!("unbound binding {binding:?}")))
    }
}

fn lower_definition_binding_for_lane(
    body: &CheckedStaticBody,
    binding: crate::identity::BindingId,
    lane: ExpressionLane,
) -> Result<OperationalNode, ArtifactError> {
    let node = lower_definition_binding(body, binding)?;
    let ExpressionLane::Kinded(expected_kind) = lane else {
        return Ok(node);
    };

    // Canonical kinded parameters already produce a kinded evaluator result.
    // Lexical locals, static constants, and ordinary value parameters produce
    // first-class values, so a kinded consumer must cross the explicit
    // TypeForm denotation boundary rather than bypassing the binding through
    // an attached expression denotation.
    if matches!(&node, OperationalNode::ReadParameter(index) if body.kinded_parameters.contains_key(index)) {
        Ok(node)
    } else {
        Ok(OperationalNode::DenoteTypeValue {
            inner: Box::new(node),
            expected_kind,
        })
    }
}

/// Short-circuit syntax may carry the exact canonical Bool send as its
/// checked callable. Reject other selections rather than erase dispatch.
fn checked_short_circuit(analysis: &crate::checker::analysis::ExpressionAnalysis, selector: &str) -> bool {
    analysis.callable.as_ref().is_none_or(|callable| {
        callable.owner.declaration() == &crate::core_surface::identity::CoreDeclarationIds::default().bool_
            && callable.side == crate::identity::DispatchSide::Instance
            && callable.local.is_primary()
            && callable.selector.encode() == selector
            && analysis.conditional_dispatch.is_none()
            && analysis.trait_dispatch.is_none()
    })
}

fn lower_expr(
    expr: &Expr,
    body: &CheckedStaticBody,
    values: &mut StaticValueStore,
    types: &TypeStore,
    patterns: &mut Vec<CanonicalStaticPattern>,
) -> Result<OperationalNode, ArtifactError> {
    lower_expr_with_path(expr, body, values, types, &[], ExpressionLane::result(body), patterns)
}

fn lower_expr_with_path(
    expr: &Expr,
    body: &CheckedStaticBody,
    values: &mut StaticValueStore,
    types: &TypeStore,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
    lane: ExpressionLane,
    patterns: &mut Vec<CanonicalStaticPattern>,
) -> Result<OperationalNode, ArtifactError> {
    match expr {
        Expr::Int { digits, radix, .. } => {
            let integer = BigInt::parse_bytes(digits.as_bytes(), *radix).ok_or_else(|| referential("invalid integer literal"))?;
            let val = values.intern_int(integer);
            Ok(OperationalNode::Constant(val))
        }
        Expr::Float { value, .. } => {
            let val = values.intern_float(StaticFloat::from_f64(*value));
            Ok(OperationalNode::Constant(val))
        }
        Expr::String { value, .. } => {
            let val = values.intern_string(value);
            Ok(OperationalNode::Constant(val))
        }
        Expr::Boolean { value, .. } => {
            let val = values.intern_bool(*value);
            Ok(OperationalNode::Constant(val))
        }
        Expr::Char { value, .. } => {
            let val = values.intern_char(*value);
            Ok(OperationalNode::Constant(val))
        }
        Expr::Symbol(symbol) => {
            let spelling = canonical_symbol_spelling(&symbol.kind).ok_or_else(|| referential("unsupported symbol literal"))?;
            let val = values.intern_symbol(spelling);
            Ok(OperationalNode::Constant(val))
        }
        Expr::Var { .. } => {
            let analysis = find_expression_analysis(body, expr.range(), iteration_path).ok_or_else(|| referential("missing expression analysis for var"))?;
            // A checked lexical binding read remains authoritative in every
            // lane. A kinded consumer explicitly denotes a stored TypeForm value
            // instead of replacing the read with a potentially stale denotation.
            if let Some(binding) = analysis.binding_read {
                return lower_definition_binding_for_lane(body, binding, lane);
            }
            if let Some(crate::types::denotation::SemanticDenotation::TypeForm(ty) | crate::types::denotation::SemanticDenotation::StaticTerm(ty)) =
                analysis.denotation.as_ref()
            {
                Ok(lower_denotation_for_lane(body, types, lane, *ty))
            } else {
                Err(referential("var has neither type denotation nor binding read"))
            }
        }
        Expr::TypeForm(annotation) => {
            if let Some(predicate) = checked_proof_predicate_for_range(body, expr.range(), iteration_path)? {
                return Ok(OperationalNode::ProofPredicate {
                    goal: predicate.goal.clone(),
                    result_type: predicate.result_type,
                });
            }
            if let Some(application) = checked_application_for_range(body, expr.range())? {
                return lower_application_node(
                    annotation,
                    body,
                    application,
                    values,
                    types,
                    iteration_path,
                    lane,
                    patterns,
                    &mut std::collections::BTreeSet::new(),
                );
            }
            let analysis = find_expression_analysis(body, expr.range(), iteration_path).ok_or_else(|| referential("unresolved type form expression"))?;
            // The parser's neutral bare-name bridge can carry a lexical
            // value binding rather than a type denotation. Preserve that binding
            // in every lane and adapt first-class TypeForm values explicitly.
            if let Some(binding) = analysis.binding_read {
                return lower_definition_binding_for_lane(body, binding, lane);
            }
            if let Some(crate::types::denotation::SemanticDenotation::TypeForm(ty) | crate::types::denotation::SemanticDenotation::StaticTerm(ty)) =
                analysis.denotation.as_ref()
            {
                Ok(lower_denotation_for_lane(body, types, lane, *ty))
            } else if matches!(analysis.denotation, Some(crate::types::denotation::SemanticDenotation::StaticApplication(_))) {
                Err(referential("static application denotation has no checked row"))
            } else {
                Err(referential("unresolved type form expression"))
            }
        }
        Expr::TypeTest(test) => {
            let (id, _) = checked_expression_for_lowering(body, test.range, iteration_path)?;
            // Scope-local products take precedence, including absent authority.
            let mut path = iteration_path;
            let mut scoped_test = None;
            let mut scoped_owner = false;
            while !path.is_empty() {
                if let Some(scoped) = body.static_iteration_products.get(path) {
                    if scoped.expressions.contains_key(&id) || scoped.type_tests.contains_key(&id) {
                        scoped_test = scoped.type_tests.get(&id);
                        scoped_owner = true;
                        break;
                    }
                }
                path = &path[..path.len() - 1];
            }
            let checked = (if scoped_owner { scoped_test } else { body.type_tests.get(&id) })
                .ok_or_else(|| referential("missing checked static membership authority"))?;
            if checked.expression != id || checked.source_range != test.range || checked.negated != test.negated {
                return Err(referential("static membership authority disagrees with expression"));
            }
            let Some(target) = checked.static_target_type() else {
                return Err(referential("runtime-selected type test has no portable static operational encoding"));
            };
            Ok(OperationalNode::Membership {
                subject: Box::new(lower_expr_with_path(
                    &test.subject,
                    body,
                    values,
                    types,
                    iteration_path,
                    ExpressionLane::Value,
                    patterns,
                )?),
                target,
                negated: checked.negated,
            })
        }
        Expr::GetProperty(get)
            if find_expression_analysis(body, get.range, iteration_path)
                .and_then(|analysis| analysis.callable.as_ref())
                .and_then(|callable| crate::const_native::ConstNativeRegistry::canonical().operation(callable))
                == Some(crate::const_native::ConstNativeOperation::TypeFormHash) =>
        {
            let (_, analysis) = checked_expression_for_lowering(body, get.range, iteration_path)?;
            if analysis.trait_dispatch.is_some()
                || analysis.conditional_dispatch.is_some()
                || !matches!(analysis.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean)
            {
                return Err(referential("static TypeForm hash has non-exact call authority"));
            }
            Ok(OperationalNode::Unary {
                op: StaticUnaryOp::TypeFormHash,
                operand: Box::new(lower_expr_with_path(
                    &get.object,
                    body,
                    values,
                    types,
                    iteration_path,
                    ExpressionLane::Value,
                    patterns,
                )?),
            })
        }
        Expr::MethodCall(call)
            if find_expression_analysis(body, call.range, iteration_path)
                .and_then(|analysis| analysis.callable.as_ref())
                .and_then(|callable| crate::const_native::ConstNativeRegistry::canonical().operation(callable))
                .is_some_and(|operation| {
                    matches!(
                        operation,
                        crate::const_native::ConstNativeOperation::TypeSubtype | crate::const_native::ConstNativeOperation::TypeEquivalent
                    )
                }) =>
        {
            use crate::const_native::{ConstNativeOperation, ConstNativeRegistry};
            let (_, analysis) = checked_expression_for_lowering(body, call.range, iteration_path)?;
            let callable = analysis.callable.as_ref().ok_or_else(|| referential("static method has no checked callable"))?;
            let op = match ConstNativeRegistry::canonical().operation(callable) {
                Some(ConstNativeOperation::TypeSubtype) => StaticBinaryOp::TypeSubtype,
                Some(ConstNativeOperation::TypeEquivalent) => StaticBinaryOp::TypeEquivalent,
                _ => return Err(referential("static method has no portable native operation")),
            };
            // Only exact, checked native sends are admitted; do not infer
            // operation identity from the source method name.
            if analysis.trait_dispatch.is_some()
                || call.type_arguments.is_some()
                || !matches!(analysis.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean)
            {
                return Err(referential("static type relation has non-exact call authority"));
            }
            let [
                telos_ast::ast::PackItem::Labeled {
                    label: telos_ast::ast::PackLabel::Static { .. },
                    value,
                    ..
                },
            ] = call.args.as_slice()
            else {
                return Err(referential("static type relation requires one checked static-labeled argument"));
            };
            Ok(OperationalNode::Binary {
                op,
                left: Box::new(lower_expr_with_path(
                    &call.object,
                    body,
                    values,
                    types,
                    iteration_path,
                    ExpressionLane::Value,
                    patterns,
                )?),
                right: Box::new(lower_expr_with_path(
                    value,
                    body,
                    values,
                    types,
                    iteration_path,
                    ExpressionLane::Value,
                    patterns,
                )?),
            })
        }
        Expr::Binary(b) => {
            let (expression, analysis) = checked_expression_for_lowering(body, expr.range(), iteration_path)?;
            let op = match b.op {
                // Short-circuit boolean operators are structural forms. Their
                // exact checked expression must be ready, with no dispatch
                // other than the canonical Bool operation.
                BinaryOp::And if checked_short_circuit(analysis, "and(_)") => StaticBinaryOp::And,
                BinaryOp::Or if checked_short_circuit(analysis, "or(_)") => StaticBinaryOp::Or,
                BinaryOp::Same if analysis.callable.is_none() => StaticBinaryOp::Same,
                BinaryOp::Equal
                    if analysis
                        .callable
                        .as_ref()
                        .and_then(|callable| crate::const_native::ConstNativeRegistry::canonical().operation(callable))
                        == Some(crate::const_native::ConstNativeOperation::TypeFormEqual)
                        && analysis.trait_dispatch.is_none()
                        && analysis.conditional_dispatch.is_none()
                        && matches!(analysis.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean) =>
                {
                    StaticBinaryOp::TypeFormEqual
                }
                BinaryOp::BitOr
                    if analysis
                        .callable
                        .as_ref()
                        .and_then(|callable| crate::const_native::ConstNativeRegistry::canonical().operation(callable))
                        == Some(crate::const_native::ConstNativeOperation::TypeUnion)
                        && analysis.bilateral_dispatch.as_ref().is_some_and(|plan| {
                            matches!(
                                &plan.direct,
                                crate::bilateral::OrientationPlan::Admitted {
                                    binding,
                                    entry: crate::bilateral::EntryEvidence::Proven,
                                    ..
                                } if crate::const_native::ConstNativeRegistry::canonical().operation(binding.callable())
                                    == Some(crate::const_native::ConstNativeOperation::TypeUnion)
                            )
                        })
                        && matches!(analysis.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean) =>
                {
                    StaticBinaryOp::TypeUnion
                }
                BinaryOp::BitAnd
                    if analysis
                        .callable
                        .as_ref()
                        .and_then(|callable| crate::const_native::ConstNativeRegistry::canonical().operation(callable))
                        == Some(crate::const_native::ConstNativeOperation::TypeIntersection)
                        && analysis.bilateral_dispatch.as_ref().is_some_and(|plan| {
                            matches!(
                                &plan.direct,
                                crate::bilateral::OrientationPlan::Admitted {
                                    binding,
                                    entry: crate::bilateral::EntryEvidence::Proven,
                                    ..
                                } if crate::const_native::ConstNativeRegistry::canonical().operation(binding.callable())
                                    == Some(crate::const_native::ConstNativeOperation::TypeIntersection)
                            )
                        })
                        && matches!(analysis.causal_invalidity, crate::checker::causal::CausalInvalidity::Clean) =>
                {
                    StaticBinaryOp::TypeIntersection
                }
                BinaryOp::Add => {
                    let resolution = body
                        .static_operations
                        .get(&expression)
                        .ok_or_else(|| referential("binary operation has no checked static intrinsic authorization"))?;
                    if resolution.expression != expression
                        || analysis.callable.as_ref() != Some(&resolution.callable)
                        || resolution.operation != crate::static_intrinsic::StaticIntrinsicOperation::NumberAdd
                    {
                        return Err(referential("checked static intrinsic authorization disagrees with the binary expression"));
                    }
                    StaticBinaryOp::Add
                }
                _ => return Err(referential("binary operation has no checked static intrinsic authorization")),
            };
            let left = lower_binary_value_operand_with_path(&b.left, body, values, types, iteration_path, patterns)?;
            let right = lower_binary_value_operand_with_path(&b.right, body, values, types, iteration_path, patterns)?;
            let node = OperationalNode::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
            if matches!(op, StaticBinaryOp::TypeUnion | StaticBinaryOp::TypeIntersection)
                && let Some(expected_kind) = lane.expected_kind()
            {
                if expected_kind != crate::types::id::KindId::TYPE {
                    return Err(referential("proper-type algebra is consumed through a non-Type kinded lane"));
                }
                Ok(OperationalNode::DenoteTypeValue {
                    inner: Box::new(node),
                    expected_kind,
                })
            } else {
                Ok(node)
            }
        }
        Expr::Unary(u) => {
            let (_, analysis) = checked_expression_for_lowering(body, expr.range(), iteration_path)?;
            let op = match u.op {
                UnaryOp::Not if analysis.callable.is_none() => StaticUnaryOp::Not,
                _ => return Err(referential("unary operation has no checked static intrinsic authorization")),
            };
            let operand = lower_expr_with_path(&u.expr, body, values, types, iteration_path, ExpressionLane::Value, patterns)?;
            Ok(OperationalNode::Unary {
                op,
                operand: Box::new(operand),
            })
        }
        Expr::LexicalBlock(block) => lower_block_with_path(block, body, values, types, iteration_path, lane, patterns),
        // `let P = E1 then E2` lowers as a block: write the initializer into the
        // binding's slot once, then yield the body's value.
        Expr::Let(let_expr) => {
            let Pattern::Name { name, range } = &let_expr.pattern else {
                return Err(referential("unsupported destructuring pattern in static let expression"));
            };
            let binding_id = body
                .bindings
                .iter()
                .find(|(_, s)| s.name == *name && s.range == *range && body.local_slots.contains_key(&s.binding))
                .map(|(id, _)| *id)
                .ok_or_else(|| referential("missing let expression binding analysis"))?;
            let slot = body
                .local_slots
                .get(&binding_id)
                .copied()
                .ok_or_else(|| referential("missing local slot for let expression binding"))?;
            let value = lower_expr_with_path(&let_expr.initializer, body, values, types, iteration_path, ExpressionLane::Value, patterns)?;
            let result = lower_expr_with_path(&let_expr.body, body, values, types, iteration_path, lane, patterns)?;
            Ok(OperationalNode::Block {
                local_count: body.local_slots.len() as u32,
                statements: vec![OperationalNode::WriteLocal(slot, Box::new(value))],
                result: Some(Box::new(result)),
            })
        }
        Expr::If(if_expr) => {
            let condition = lower_expr_with_path(&if_expr.condition, body, values, types, iteration_path, ExpressionLane::Value, patterns)?;
            let then_branch = if is_unreachable_at_path(body, if_expr.then_branch.range(), iteration_path) {
                OperationalNode::Raise
            } else {
                lower_expr_with_path(&if_expr.then_branch, body, values, types, iteration_path, lane, patterns)?
            };
            let else_branch = match &if_expr.else_branch {
                Some(else_branch) if is_unreachable_at_path(body, else_branch.range(), iteration_path) => Some(Box::new(OperationalNode::Raise)),
                Some(else_branch) => Some(Box::new(lower_expr_with_path(
                    else_branch,
                    body,
                    values,
                    types,
                    iteration_path,
                    lane,
                    patterns,
                )?)),
                None => None,
            };
            Ok(OperationalNode::If {
                condition: Box::new(condition),
                then_branch: Box::new(then_branch),
                else_branch,
            })
        }
        Expr::Match(match_expr) => {
            let (match_id, _) = checked_expression_for_lowering(body, match_expr.range, iteration_path)?;
            let resolution = body
                .match_resolutions
                .get(&match_id)
                .ok_or_else(|| referential("missing checked match resolution for static match"))?;
            if resolution.expression != match_id || resolution.arms.len() != match_expr.arms.len() {
                return Err(referential("checked static match resolution disagrees with match syntax"));
            }
            let scrutinee = lower_expr_with_path(&match_expr.value, body, values, types, iteration_path, ExpressionLane::Value, patterns)?;
            let mut arms = Vec::with_capacity(match_expr.arms.len());
            for (arm, arm_resolution) in match_expr.arms.iter().zip(resolution.arms.iter()) {
                if arm_resolution.usefulness != crate::match_semantics::PatternUsefulness::Useful {
                    return Err(referential("non-useful match arm cannot be lowered into a canonical static program"));
                }
                let mut binding_ids = Vec::new();
                crate::static_callable::collect_pattern_bindings(&arm_resolution.pattern, &mut binding_ids);
                let mut bindings = Vec::with_capacity(binding_ids.len());
                for binding in binding_ids {
                    let slot = body
                        .local_slots
                        .get(&binding)
                        .copied()
                        .ok_or_else(|| referential("missing local slot for static match pattern binding"))?;
                    bindings.push((binding, slot));
                }
                let pattern_ordinal = u32::try_from(patterns.len()).map_err(|_| referential("static match pattern table overflow"))?;
                patterns.push(CanonicalStaticPattern {
                    pattern: arm_resolution.pattern.clone(),
                    arm_index: arm_resolution.arm_index,
                    bindings: bindings.into_boxed_slice(),
                });
                let arm_body = match &arm.branch {
                    MatchArmBody::Expression(expr) => lower_expr_with_path(expr, body, values, types, iteration_path, lane, patterns)?,
                    MatchArmBody::Block(block) => lower_block_with_path(block, body, values, types, iteration_path, lane, patterns)?,
                };
                arms.push(OperationalMatchArm {
                    pattern: pattern_ordinal,
                    body: arm_body,
                });
            }
            Ok(OperationalNode::Match {
                scrutinee: Box::new(scrutinee),
                arms,
            })
        }
        Expr::Assignment(assignment) => {
            let analysis =
                find_expression_analysis(body, expr.range(), iteration_path).ok_or_else(|| referential("missing expression analysis for assignment"))?;
            let binding = analysis.binding_write.ok_or_else(|| referential("missing binding_write on assignment"))?;
            let slot = body
                .local_slots
                .get(&binding)
                .copied()
                .ok_or_else(|| referential("missing local slot for binding_write"))?;
            let value = lower_expr_with_path(&assignment.value, body, values, types, iteration_path, ExpressionLane::Value, patterns)?;
            Ok(OperationalNode::WriteLocal(slot, Box::new(value)))
        }
        Expr::TupleLiteral(tuple) => {
            let mut elements = Vec::with_capacity(tuple.entries.len());
            for entry in &tuple.entries {
                match entry {
                    TupleLiteralEntry::Positional { expr, .. } => {
                        elements.push(lower_expr_with_path(
                            expr,
                            body,
                            values,
                            types,
                            iteration_path,
                            ExpressionLane::Value,
                            patterns,
                        )?);
                    }
                    _ => return Err(referential("unsupported labeled/expand tuple literal in static body")),
                }
            }
            Ok(OperationalNode::Tuple { elements })
        }
        Expr::BracketLiteral(bracket) => {
            let (id, _) = body
                .expressions
                .iter()
                .find(|(_, a)| a.range == expr.range())
                .ok_or_else(|| referential("missing expression analysis for bracket literal"))?;
            let resolution = body
                .sequence_literals
                .get(id)
                .ok_or_else(|| referential("missing sequence literal resolution"))?;
            let mut elements = Vec::with_capacity(bracket.elements.len());
            for el in &bracket.elements {
                match el {
                    BracketLiteralElement::Element { expr: e, .. } => {
                        elements.push(lower_expr_with_path(e, body, values, types, iteration_path, ExpressionLane::Value, patterns)?);
                    }
                    _ => return Err(referential("unsupported expansion in static sequence literal")),
                }
            }
            Ok(OperationalNode::Sequence {
                result_type: resolution.result_type,
                elements,
            })
        }
        _ => {
            if let Some(analysis) = find_expression_analysis(body, expr.range(), iteration_path) {
                if analysis.bottom_intrinsic.is_some() {
                    return Ok(OperationalNode::Raise);
                }
                if let Some(crate::types::denotation::SemanticDenotation::TypeForm(ty) | crate::types::denotation::SemanticDenotation::StaticTerm(ty)) =
                    analysis.denotation.as_ref()
                {
                    return Ok(lane.denotation(*ty));
                }
            }
            if let Some((id, _)) = body.expressions.iter().find(|(_, a)| a.range == expr.range()) {
                if let Some(associated) = body.associated_resolutions.get(id) {
                    if let crate::checker::associated::AssociatedResolutionKind::ExactValue {
                        member: crate::associated::AssociatedMemberId::Variant(variant),
                        value_type,
                    } = &associated.kind
                    {
                        return Ok(OperationalNode::StaticConstruction {
                            target: OperationalTarget::VariantConstructor(variant.clone()),
                            result_type: *value_type,
                            arguments: Vec::new(),
                        });
                    }
                }
                if let Some(construction) = body.static_constructions.get(id) {
                    let target = match &construction.target {
                        crate::identity::InvocationTargetId::DataConstructor(c) => OperationalTarget::DataConstructor(c.owner.clone()),
                        crate::identity::InvocationTargetId::VariantConstructor(v) => OperationalTarget::VariantConstructor(v.variant.clone()),
                        _ => return Err(referential("unsupported invocation target for static construction")),
                    };
                    let mut arguments = Vec::with_capacity(construction.arguments.len());
                    for arg in construction.arguments.iter() {
                        let binding = body.expressions.get(&arg.expression).and_then(|e| e.binding_read);
                        if let Some(binding) = binding {
                            if let Some((&idx, _)) = body.parameter_bindings.iter().find(|(_, b)| **b == binding) {
                                arguments.push(OperationalNode::ReadParameter(idx));
                            } else if let Some(&slot) = body.local_slots.get(&binding) {
                                arguments.push(OperationalNode::ReadLocal(slot));
                            } else {
                                return Err(referential("unbound static construction argument"));
                            }
                        } else {
                            return Err(referential("missing binding read on construction argument"));
                        }
                    }
                    return Ok(OperationalNode::StaticConstruction {
                        target,
                        result_type: construction.result_type,
                        arguments,
                    });
                }
            }
            Err(referential(format!("unsupported expression in static body: {:?}", expr)))
        }
    }
}

fn lower_block(
    block: &LexicalBlock,
    body: &CheckedStaticBody,
    values: &mut StaticValueStore,
    types: &TypeStore,
    patterns: &mut Vec<CanonicalStaticPattern>,
) -> Result<OperationalNode, ArtifactError> {
    lower_block_with_path(block, body, values, types, &[], ExpressionLane::result(body), patterns)
}

fn lower_binary_value_operand_with_path(
    expr: &Expr,
    body: &CheckedStaticBody,
    values: &mut StaticValueStore,
    types: &TypeStore,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
    patterns: &mut Vec<CanonicalStaticPattern>,
) -> Result<OperationalNode, ArtifactError> {
    if matches!(expr, Expr::Var { .. })
        && let Some(analysis) = find_expression_analysis(body, expr.range(), iteration_path)
        && let Some(crate::types::denotation::SemanticDenotation::TypeForm(form) | crate::types::denotation::SemanticDenotation::StaticTerm(form)) =
            analysis.denotation.as_ref()
        && let Some(value) = types.exact_int_value(*form)
    {
        return Ok(OperationalNode::Constant(values.intern_int(value.to_bigint())));
    }
    let node = lower_expr_with_path(expr, body, values, types, iteration_path, ExpressionLane::Value, patterns)?;
    // A kinded static parameter read writes the evaluator's kinded-result
    // register rather than the value stack. Binary TypeForm operations consume
    // first-class descriptor values, so adapt that exact checked parameter read
    // explicitly. Ordinary value parameters remain unwrapped.
    if let OperationalNode::ReadParameter(index) = node
        && body.kinded_parameters.contains_key(&index)
    {
        Ok(OperationalNode::ReifyKindedResult(Box::new(OperationalNode::ReadParameter(index))))
    } else {
        Ok(node)
    }
}

/// Lowers a `for` body to the statements one unrolled iteration executes. A
/// lexical block contributes its statements; a brace-less body contributes
/// its single expression.
fn lower_loop_body_with_path(
    body_expr: &Expr,
    body: &CheckedStaticBody,
    values: &mut StaticValueStore,
    types: &TypeStore,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
    patterns: &mut Vec<CanonicalStaticPattern>,
) -> Result<Vec<OperationalNode>, ArtifactError> {
    match body_expr {
        Expr::LexicalBlock(block) => lower_statements_with_path(&block.body, body, values, types, iteration_path, patterns),
        other => Ok(vec![lower_expr_with_path(
            other,
            body,
            values,
            types,
            iteration_path,
            ExpressionLane::Value,
            patterns,
        )?]),
    }
}

fn is_unreachable_at_path(
    body: &CheckedStaticBody,
    range: telos_common::range::SourceRange,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
) -> bool {
    if iteration_path.is_empty() {
        body.unreachable_statements.contains(&range)
    } else {
        body.static_iteration_products
            .get(iteration_path)
            .is_some_and(|scoped| scoped.unreachable_statements.contains(&range))
    }
}

fn lower_block_with_path(
    block: &LexicalBlock,
    body: &CheckedStaticBody,
    values: &mut StaticValueStore,
    types: &TypeStore,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
    lane: ExpressionLane,
    patterns: &mut Vec<CanonicalStaticPattern>,
) -> Result<OperationalNode, ArtifactError> {
    let (statement_body, result_expr) = match block.body.last() {
        Some(statement @ Statement::Expr { expr, .. }) if !is_unreachable_at_path(body, statement.range(), iteration_path) => {
            (&block.body[..block.body.len() - 1], Some(expr))
        }
        _ => (block.body.as_slice(), None),
    };
    let statements = lower_statements_with_path(statement_body, body, values, types, iteration_path, patterns)?;
    let result = result_expr
        .map(|expr| lower_expr_with_path(expr, body, values, types, iteration_path, lane, patterns).map(Box::new))
        .transpose()?;
    let local_count = body.local_slots.len() as u32;
    Ok(OperationalNode::Block {
        local_count,
        statements,
        result,
    })
}

fn lower_statements_with_path(
    statements_ast: &[Statement],
    body: &CheckedStaticBody,
    values: &mut StaticValueStore,
    types: &TypeStore,
    iteration_path: &[crate::checker::static_iteration::StaticIterationPathStep],
    patterns: &mut Vec<CanonicalStaticPattern>,
) -> Result<Vec<OperationalNode>, ArtifactError> {
    let mut statements = Vec::with_capacity(statements_ast.len());
    for statement in statements_ast {
        if is_unreachable_at_path(body, statement.range(), iteration_path) {
            continue;
        }
        match statement {
            Statement::Expr { expr, .. } => {
                statements.push(lower_expr_with_path(
                    expr,
                    body,
                    values,
                    types,
                    iteration_path,
                    ExpressionLane::Value,
                    patterns,
                )?);
            }
            Statement::Let(binding) => {
                if let Some(init) = &binding.value {
                    let Pattern::Name { name, range } = &binding.pattern else {
                        return Err(referential("unsupported destructuring pattern in static block let"));
                    };
                    let binding_id = body
                        .bindings
                        .iter()
                        .find(|(_, s)| s.name == *name && s.range == *range && body.local_slots.contains_key(&s.binding))
                        .map(|(id, _)| *id)
                        .ok_or_else(|| referential("missing let binding analysis"))?;
                    let slot = body
                        .local_slots
                        .get(&binding_id)
                        .copied()
                        .ok_or_else(|| referential("missing local slot for let binding"))?;
                    let val = lower_expr_with_path(init, body, values, types, iteration_path, ExpressionLane::Value, patterns)?;
                    statements.push(OperationalNode::WriteLocal(slot, Box::new(val)));
                }
            }
            Statement::Return(ret) => {
                let val = match &ret.value {
                    Some(e) => Some(Box::new(lower_expr_with_path(
                        e,
                        body,
                        values,
                        types,
                        iteration_path,
                        ExpressionLane::result(body),
                        patterns,
                    )?)),
                    None => None,
                };
                statements.push(OperationalNode::Return(val));
            }
            Statement::Throw { .. } => {
                statements.push(OperationalNode::Raise);
            }
            Statement::For(for_stmt) => {
                let lane = for_stmt.lanes.first().ok_or_else(|| referential("for loop has no lanes"))?;
                let resolution = body
                    .static_iteration_lanes
                    .values()
                    .find(|res| res.source_range == lane.iter.range())
                    .ok_or_else(|| referential("missing static iteration lane for loop"))?;
                let crate::checker::static_iteration::StaticIterationItemDomain::FiniteExact(items) = &resolution.item_domain else {
                    return Err(referential("unsupported non-exact static loop iteration"));
                };
                let source_expression = resolution.source_expression;
                for item_idx in 0..items.len() {
                    let mut step_path = iteration_path.to_vec();
                    step_path.push(crate::checker::static_iteration::StaticIterationPathStep {
                        source_expression,
                        item_index: item_idx,
                    });
                    let mut unrolled = lower_loop_body_with_path(&for_stmt.body, body, values, types, &step_path, patterns)?;
                    statements.append(&mut unrolled);
                }
            }
            _ => return Err(referential("unsupported statement in static block")),
        }
    }
    Ok(statements)
}

fn register_extra_type_root(
    type_context: &mut TypeExportContext<'_>,
    owner: &telos_compiler_artifact::semantic::type_store::StableOwnerRef,
    ordinal: &mut u32,
    ty: crate::types::id::TypeId,
) -> Result<(), ArtifactError> {
    use telos_compiler_artifact::semantic::type_store::{CanonicalRootFamilyTag, CanonicalTypeRootKey};
    let key = CanonicalTypeRootKey {
        family_tag: CanonicalRootFamilyTag::StaticDefAndBinding,
        owner: owner.clone(),
        product_subkey: *ordinal,
    };
    *ordinal = ordinal
        .checked_add(1)
        .ok_or_else(|| referential("proof predicate type-root ordinal overflow"))?;
    type_context.register_type_root(type_context.expected_lineage(), key, ty)?;
    Ok(())
}

fn register_proof_predicate_type_roots(
    goal: &crate::checker::proof_predicate::ProofPredicateGoal,
    result_type: crate::types::id::TypeId,
    key: telos_compiler_artifact::semantic::type_store::CanonicalTypeRootKey,
    owner: &telos_compiler_artifact::semantic::type_store::StableOwnerRef,
    ordinal: &mut u32,
    type_context: &mut TypeExportContext<'_>,
) -> Result<(), ArtifactError> {
    type_context.register_type_root(type_context.expected_lineage(), key, result_type)?;
    match goal {
        crate::checker::proof_predicate::ProofPredicateGoal::Equivalent { left, right } => {
            register_extra_type_root(type_context, owner, ordinal, *left)?;
            register_extra_type_root(type_context, owner, ordinal, *right)?;
        }
        crate::checker::proof_predicate::ProofPredicateGoal::Subtype { lower, upper } => {
            register_extra_type_root(type_context, owner, ordinal, *lower)?;
            register_extra_type_root(type_context, owner, ordinal, *upper)?;
        }
        crate::checker::proof_predicate::ProofPredicateGoal::Conforms { key } => {
            if let crate::types::parameter::TypeTerm::Canonical(subject) = &key.subject {
                register_extra_type_root(type_context, owner, ordinal, *subject)?;
            }
            for argument in key.trait_ref.arguments.iter() {
                register_extra_type_root(type_context, owner, ordinal, *argument)?;
            }
        }
    }
    Ok(())
}

pub fn register_operational_template_roots(
    template: &OperationalTemplate,
    static_context: &mut StaticExportContext,
    type_context: &mut TypeExportContext,
) -> Result<u32, ArtifactError> {
    fn walk(
        node: &OperationalNode,
        static_context: &mut StaticExportContext,
        type_context: &mut TypeExportContext,
        owner: &telos_compiler_artifact::semantic::type_store::StableOwnerRef,
        ordinal: &mut u32,
    ) -> Result<(), ArtifactError> {
        use telos_compiler_artifact::semantic::type_store::{CanonicalRootFamilyTag, CanonicalTypeRootKey};
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::StaticDefAndBinding,
            owner: owner.clone(),
            product_subkey: *ordinal,
        };
        *ordinal = ordinal.checked_add(1).ok_or_else(|| referential("operational root ordinal overflow"))?;
        match node {
            OperationalNode::Constant(val) => {
                static_context.register_root(key, *val)?;
            }
            OperationalNode::TypeForm(ty) | OperationalNode::TypeValue(ty) => {
                type_context.register_type_root(type_context.expected_lineage(), key, *ty)?;
            }
            OperationalNode::ReifyKindedResult(inner) => {
                walk(inner, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::DenoteTypeValue { inner, expected_kind } => {
                type_context.register_kind_root(type_context.expected_lineage(), key, *expected_kind)?;
                walk(inner, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::Membership { subject, target, .. } => {
                type_context.register_type_root(type_context.expected_lineage(), key, *target)?;
                walk(subject, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::ProofPredicate { goal, result_type } => {
                register_proof_predicate_type_roots(goal, *result_type, key, owner, ordinal, type_context)?;
            }
            OperationalNode::ReadParameter(_) | OperationalNode::ReadLocal(_) | OperationalNode::ReadStaticConstant(_) => {}
            OperationalNode::WriteLocal(_, val) => {
                walk(val, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::Binary { left, right, .. } => {
                walk(left, static_context, type_context, owner, ordinal)?;
                walk(right, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::Unary { operand, .. } => {
                walk(operand, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::If {
                condition,
                then_branch,
                else_branch,
            } => {
                walk(condition, static_context, type_context, owner, ordinal)?;
                walk(then_branch, static_context, type_context, owner, ordinal)?;
                if let Some(eb) = else_branch {
                    walk(eb, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Tuple { elements } => {
                for el in elements {
                    walk(el, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Sequence { result_type, elements } => {
                type_context.register_type_root(type_context.expected_lineage(), key, *result_type)?;
                for el in elements {
                    walk(el, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::StaticConstruction { result_type, arguments, .. } => {
                type_context.register_type_root(type_context.expected_lineage(), key, *result_type)?;
                for arg in arguments {
                    walk(arg, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::MemberProjection { target, .. } => {
                walk(target, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::TypeMemberProjection { subject, arguments, .. } => {
                walk(subject, static_context, type_context, owner, ordinal)?;
                for argument in arguments {
                    walk(argument, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::StaticApplication { arguments, .. } => {
                for arg in arguments {
                    walk(arg, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Block { statements, result, .. } => {
                for s in statements {
                    walk(s, static_context, type_context, owner, ordinal)?;
                }
                if let Some(res) = result {
                    walk(res, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Return(val) => {
                if let Some(v) = val {
                    walk(v, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Raise => {}
            OperationalNode::Match { scrutinee, arms } => {
                walk(scrutinee, static_context, type_context, owner, ordinal)?;
                for arm in arms {
                    walk(&arm.body, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::ReadReceiver
            | OperationalNode::Call { .. }
            | OperationalNode::BoundFamily { .. }
            | OperationalNode::FamilyCall { .. }
            | OperationalNode::ComponentProjection { .. }
            | OperationalNode::VariantSlotRead(_)
            | OperationalNode::While { .. }
            | OperationalNode::Break
            | OperationalNode::Continue => return Err(referential("callable operational node has no portable encoding")),
        }
        Ok(())
    }
    let owner = telos_compiler_artifact::semantic::type_store::StableOwnerRef::Declaration(to_stable_declaration_with_context(
        &template.owner.0,
        type_context.identity_context(),
    ));
    let mut ordinal = 0;
    walk(&template.root, static_context, type_context, &owner, &mut ordinal)?;
    Ok(ordinal)
}

pub(crate) fn register_static_callable_program_roots(
    program: &crate::static_callable::StaticCallableProgram,
    static_context: &mut StaticExportContext,
    type_context: &mut TypeExportContext,
) -> Result<u32, ArtifactError> {
    use telos_compiler_artifact::semantic::type_store::{CanonicalRootFamilyTag, CanonicalTypeRootKey, StableOwnerRef};

    fn walk(
        node: &OperationalNode,
        static_context: &mut StaticExportContext,
        type_context: &mut TypeExportContext,
        owner: &StableOwnerRef,
        ordinal: &mut u32,
    ) -> Result<(), ArtifactError> {
        let key = CanonicalTypeRootKey {
            family_tag: CanonicalRootFamilyTag::StaticDefAndBinding,
            owner: owner.clone(),
            product_subkey: *ordinal,
        };
        *ordinal = ordinal.checked_add(1).ok_or_else(|| referential("static callable root ordinal overflow"))?;
        match node {
            OperationalNode::Constant(value) => static_context.register_root(key, *value)?,
            OperationalNode::TypeForm(ty) | OperationalNode::TypeValue(ty) => type_context.register_type_root(type_context.expected_lineage(), key, *ty)?,
            OperationalNode::ReifyKindedResult(inner) => walk(inner, static_context, type_context, owner, ordinal)?,
            OperationalNode::DenoteTypeValue { inner, expected_kind } => {
                type_context.register_kind_root(type_context.expected_lineage(), key, *expected_kind)?;
                walk(inner, static_context, type_context, owner, ordinal)?
            }
            OperationalNode::Membership { subject, target, .. } => {
                type_context.register_type_root(type_context.expected_lineage(), key, *target)?;
                walk(subject, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::ProofPredicate { goal, result_type } => {
                register_proof_predicate_type_roots(goal, *result_type, key, owner, ordinal, type_context)?;
            }
            OperationalNode::Sequence { result_type, elements } => {
                type_context.register_type_root(type_context.expected_lineage(), key, *result_type)?;
                for element in elements {
                    walk(element, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::StaticConstruction { result_type, arguments, .. } => {
                type_context.register_type_root(type_context.expected_lineage(), key, *result_type)?;
                for argument in arguments {
                    walk(argument, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::ReadParameter(_)
            | OperationalNode::ReadLocal(_)
            | OperationalNode::ReadStaticConstant(_)
            | OperationalNode::ReadReceiver
            | OperationalNode::VariantSlotRead(_)
            | OperationalNode::Break
            | OperationalNode::Continue
            | OperationalNode::Raise => {}
            OperationalNode::WriteLocal(_, value) | OperationalNode::Unary { operand: value, .. } => {
                walk(value, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::Binary { left, right, .. } => {
                walk(left, static_context, type_context, owner, ordinal)?;
                walk(right, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::If {
                condition,
                then_branch,
                else_branch,
            } => {
                walk(condition, static_context, type_context, owner, ordinal)?;
                walk(then_branch, static_context, type_context, owner, ordinal)?;
                if let Some(else_branch) = else_branch {
                    walk(else_branch, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Tuple { elements } => {
                for element in elements {
                    walk(element, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::MemberProjection { target, .. } | OperationalNode::ComponentProjection { target, .. } => {
                walk(target, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::TypeMemberProjection { subject, arguments, .. } => {
                walk(subject, static_context, type_context, owner, ordinal)?;
                for argument in arguments {
                    walk(argument, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::StaticApplication { arguments, .. } => {
                for argument in arguments {
                    walk(argument, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Block { statements, result, .. } => {
                for statement in statements {
                    walk(statement, static_context, type_context, owner, ordinal)?;
                }
                if let Some(result) = result {
                    walk(result, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Return(value) => {
                if let Some(value) = value {
                    walk(value, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::BoundFamily {
                receiver,
                receiver_type,
                family_type,
                ..
            } => {
                type_context.register_type_root(type_context.expected_lineage(), key, *receiver_type)?;
                let family_key = CanonicalTypeRootKey {
                    family_tag: CanonicalRootFamilyTag::StaticDefAndBinding,
                    owner: owner.clone(),
                    product_subkey: *ordinal,
                };
                *ordinal = ordinal.checked_add(1).ok_or_else(|| referential("static callable root ordinal overflow"))?;
                type_context.register_type_root(type_context.expected_lineage(), family_key, *family_type)?;
                walk(receiver, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::FamilyCall {
                family,
                family_type,
                arguments,
                ..
            } => {
                type_context.register_type_root(type_context.expected_lineage(), key, *family_type)?;
                walk(family, static_context, type_context, owner, ordinal)?;
                for argument in arguments {
                    walk(argument, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::Call { receiver, arguments, .. } => {
                if let Some(receiver) = receiver {
                    walk(receiver, static_context, type_context, owner, ordinal)?;
                }
                for argument in arguments {
                    walk(argument, static_context, type_context, owner, ordinal)?;
                }
            }
            OperationalNode::While { condition, body } => {
                walk(condition, static_context, type_context, owner, ordinal)?;
                walk(body, static_context, type_context, owner, ordinal)?;
            }
            OperationalNode::Match { scrutinee, arms } => {
                walk(scrutinee, static_context, type_context, owner, ordinal)?;
                for arm in arms {
                    walk(&arm.body, static_context, type_context, owner, ordinal)?;
                }
            }
        }
        Ok(())
    }

    let owner = StableOwnerRef::Callable(to_stable_callable_with_context(&program.callable, type_context.identity_context()));
    let mut ordinal = 0;
    walk(&program.root, static_context, type_context, &owner, &mut ordinal)?;
    Ok(ordinal)
}

pub(crate) fn static_callable_artifact_lanes(
    snapshot: &crate::snapshot::SemanticSnapshot,
    scope: &super::projection::ArtifactProjectionScope,
) -> Result<std::collections::BTreeMap<crate::identity::CallableId, telos_compiler_artifact::semantic::world::StaticCallableBodyLaneV1>, ArtifactError> {
    use crate::signature::StaticCallContract;
    use crate::static_callable::{StaticCallDispatch, StaticCallableLowering};
    use telos_common::modifier::ImplementationKind;
    use telos_common::modifier::Visibility;
    use telos_compiler_artifact::semantic::world::StaticCallableBodyLaneV1 as Lane;

    let mut exported_module_functions = std::collections::BTreeSet::new();
    for interface in snapshot.module_products.linked.values() {
        for route in interface.routes.values() {
            if let telos_modules::interface::LinkedModuleRouteTarget::Function { module, selector } = &route.target {
                exported_module_functions.insert((module.clone(), selector.clone()));
            }
        }
    }

    let mut lanes = std::collections::BTreeMap::new();
    let mut pending = Vec::new();
    for (callable, signature) in snapshot.callable_signatures.iter() {
        if !scope.owns_callable(callable) || signature.static_call_contract != StaticCallContract::DeclaredConst {
            continue;
        }
        let surface_public = snapshot
            .surfaces
            .get(&signature.owner)
            .is_some_and(|surface| surface.surface(signature.side).callable_visibility.get(&signature.selector).copied() == Some(Visibility::Public));
        let conditional_target = match &callable.owner {
            crate::identity::CallableOwnerId::Declaration(owner) => Some(crate::impls::InherentImplTarget::Declaration(owner.clone())),
            crate::identity::CallableOwnerId::Variant(variant) => Some(crate::impls::InherentImplTarget::ExactEnumCase(variant.clone())),
            crate::identity::CallableOwnerId::Conformance(_) => None,
        };
        let conditional_public = conditional_target
            .as_ref()
            .and_then(|target| snapshot.dispatch.get_conditional_members(target))
            .is_some_and(|members| {
                members
                    .members
                    .iter()
                    .any(|member| member.callable == *callable && member.visibility == Visibility::Public)
            });
        let module_fn_public = callable.is_module_function() && exported_module_functions.contains(&(callable.module().clone(), callable.selector.clone()));
        let public = surface_public || conditional_public || module_fn_public;
        if !public {
            continue;
        }
        if signature.implementation != ImplementationKind::Telos {
            // `const native` targets are authorized by the registry and have
            // no Telos static body to publish here.
            continue;
        }
        if snapshot.callable_definitions.get(callable).is_some_and(|definition| {
            matches!(
                definition.body_provenance,
                crate::impls::CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { .. }
            )
        }) {
            // Generated projections execute from canonical declaration provenance,
            // not an invented source body or a second callable definition.
            continue;
        }
        // Generated exact-case getters are structurally authorized by the
        // variant field table, rather than source callable definitions.
        if let crate::identity::CallableOwnerId::Variant(variant) = &callable.owner
            && signature.is_final
            && signature.side == crate::identity::DispatchSide::Instance
            && signature.parameters.is_empty()
            && snapshot.callable_definitions.get(callable).is_none()
            && snapshot.enum_semantics.variant_info(variant).is_some_and(|info| {
                info.fields.iter().any(|field| {
                    field.is_projectable()
                        && telos_common::selector::Selector::getter(field.local_name.as_ref()).ok().as_ref() == Some(&callable.selector)
                        && signature.declared_return == field.declared_type
                })
            })
        {
            continue;
        }
        let Some(StaticCallableLowering::Program(_)) = snapshot.static_callable_programs.get(callable) else {
            return Err(referential(format!(
                "public declared-const callable `{:?}` has no executable static body",
                callable
            )));
        };
        lanes.insert(callable.clone(), Lane::PublicEntry);
        pending.push(callable.clone());
    }
    let mut privileged_hook_callables = Vec::new();
    for protocol in crate::attribute_staging::PrivilegedProtocol::ALL {
        let Ok(selector) = telos_common::selector::Selector::try_decode_exact(crate::attribute_context::hook_selector(protocol)) else {
            continue;
        };
        let requirement = crate::traits::TraitRequirementId {
            owner: protocol.declaration(),
            selector,
            side: crate::identity::DispatchSide::Instance,
        };
        let mut collect_hook = |selection: Option<&crate::impls::RequirementSelectionTemplate>| {
            let callable = match selection {
                Some(
                    crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable }
                    | crate::impls::RequirementSelectionTemplate::TraitDefault { callable },
                ) => Some(callable.clone()),
                Some(crate::impls::RequirementSelectionTemplate::InherentCallable {
                    callable,
                    conditional_impl: None,
                    ..
                }) => Some(callable.clone()),
                _ => None,
            };
            if let Some(callable) = callable {
                privileged_hook_callables.push(callable);
            }
        };
        for (_, plan) in snapshot.conformance_witness_plans.iter() {
            collect_hook(plan.requirements.get(&requirement));
        }
        for rule in snapshot.derived_conformance_rules.iter() {
            collect_hook(rule.requirements.get(&requirement));
        }
    }
    for callable in privileged_hook_callables {
        if !scope.owns_callable(&callable) || lanes.contains_key(&callable) {
            continue;
        }
        let Some(signature) = snapshot.callable_signatures.get(&callable) else {
            continue;
        };
        if signature.implementation != ImplementationKind::Telos {
            continue;
        }
        if matches!(snapshot.static_callable_programs.get(&callable), Some(StaticCallableLowering::Program(_))) {
            lanes.insert(callable.clone(), Lane::ReachableHelper);
            pending.push(callable);
        }
    }

    while let Some(callable) = pending.pop() {
        let Some(StaticCallableLowering::Program(program)) = snapshot.static_callable_programs.get(&callable) else {
            return Err(referential("static callable artifact closure reached a missing or blocked source body"));
        };
        let mut targets = Vec::new();
        for site in program.calls.iter() {
            match &site.dispatch {
                StaticCallDispatch::Exact => targets.push(site.target.clone()),
                StaticCallDispatch::Assumed { requirement, .. } => {
                    for (_, plan) in snapshot.conformance_witness_plans.iter() {
                        if let Some(selection) = plan.requirements.get(requirement) {
                            match selection {
                                crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable }
                                | crate::impls::RequirementSelectionTemplate::TraitDefault { callable }
                                | crate::impls::RequirementSelectionTemplate::InherentCallable { callable, .. } => targets.push(callable.clone()),
                                crate::impls::RequirementSelectionTemplate::DataComponent { .. }
                                | crate::impls::RequirementSelectionTemplate::ConditionalInherent { .. } => {}
                            }
                        }
                    }
                    for rule in snapshot.derived_conformance_rules.iter() {
                        if let Some(selection) = rule.requirements.get(requirement) {
                            match selection {
                                crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable }
                                | crate::impls::RequirementSelectionTemplate::TraitDefault { callable }
                                | crate::impls::RequirementSelectionTemplate::InherentCallable { callable, .. } => targets.push(callable.clone()),
                                crate::impls::RequirementSelectionTemplate::DataComponent { .. }
                                | crate::impls::RequirementSelectionTemplate::ConditionalInherent { .. } => {}
                            }
                        }
                    }
                }
            }
        }
        targets.sort_unstable();
        targets.dedup();
        for target in targets {
            if !scope.owns_callable(&target) || lanes.contains_key(&target) {
                continue;
            }
            let Some(signature) = snapshot.callable_signatures.get(&target) else {
                return Err(referential("static callable artifact edge has no canonical callable signature"));
            };
            let definition = snapshot.callable_definitions.get(&target);
            if definition.is_some_and(|definition| {
                matches!(
                    definition.body_provenance,
                    crate::impls::CallableDefinitionBodyProvenance::GeneratedDataComponentProjection { .. }
                )
            }) {
                if signature.static_call_contract != StaticCallContract::DeclaredConst {
                    return Err(referential("static callable edge activates a runtime-only generated getter"));
                }
                continue;
            }
            let has_source_body = definition.is_some();
            match snapshot.static_callable_programs.get(&target) {
                Some(StaticCallableLowering::Program(_)) => {
                    lanes.insert(target.clone(), Lane::ReachableHelper);
                    pending.push(target);
                }
                Some(StaticCallableLowering::Blocked(block)) => {
                    return Err(referential(format!(
                        "static callable artifact closure reaches blocked body `{}`: {}",
                        target.selector.encode(),
                        block.reason
                    )));
                }
                None if signature.implementation == ImplementationKind::Telos && has_source_body => {
                    return Err(referential("static callable artifact closure has an unlowered Telos body"));
                }
                None => {}
            }
        }
    }
    Ok(lanes)
}

fn export_binary_op(op: StaticBinaryOp) -> StaticBinaryOpV1 {
    match op {
        StaticBinaryOp::Add => StaticBinaryOpV1::Add,
        StaticBinaryOp::Sub => StaticBinaryOpV1::Sub,
        StaticBinaryOp::Mul => StaticBinaryOpV1::Mul,
        StaticBinaryOp::Div => StaticBinaryOpV1::Div,
        StaticBinaryOp::Mod => StaticBinaryOpV1::Mod,
        StaticBinaryOp::BitAnd => StaticBinaryOpV1::BitAnd,
        StaticBinaryOp::BitOr => StaticBinaryOpV1::BitOr,
        StaticBinaryOp::BitXor => StaticBinaryOpV1::BitXor,
        StaticBinaryOp::Shl => StaticBinaryOpV1::Shl,
        StaticBinaryOp::Shr => StaticBinaryOpV1::Shr,
        StaticBinaryOp::Eq => StaticBinaryOpV1::Eq,
        StaticBinaryOp::NotEq => StaticBinaryOpV1::NotEq,
        StaticBinaryOp::Less => StaticBinaryOpV1::Less,
        StaticBinaryOp::LessEq => StaticBinaryOpV1::LessEq,
        StaticBinaryOp::Greater => StaticBinaryOpV1::Greater,
        StaticBinaryOp::GreaterEq => StaticBinaryOpV1::GreaterEq,
        StaticBinaryOp::And => StaticBinaryOpV1::And,
        StaticBinaryOp::Or => StaticBinaryOpV1::Or,
        StaticBinaryOp::Same => StaticBinaryOpV1::Same,
        StaticBinaryOp::TypeSubtype => StaticBinaryOpV1::TypeSubtype,
        StaticBinaryOp::TypeEquivalent => StaticBinaryOpV1::TypeEquivalent,
        StaticBinaryOp::TypeUnion => StaticBinaryOpV1::TypeUnion,
        StaticBinaryOp::TypeIntersection => StaticBinaryOpV1::TypeIntersection,
        StaticBinaryOp::TypeFormEqual => StaticBinaryOpV1::TypeFormEqual,
    }
}

fn export_unary_op(op: StaticUnaryOp) -> StaticUnaryOpV1 {
    match op {
        StaticUnaryOp::Neg => StaticUnaryOpV1::Neg,
        StaticUnaryOp::Not => StaticUnaryOpV1::Not,
        StaticUnaryOp::BitNot => StaticUnaryOpV1::BitNot,
        StaticUnaryOp::TypeFormHash => StaticUnaryOpV1::TypeFormHash,
    }
}

fn export_target(target: &OperationalTarget, type_context: &TypeExportContext<'_>) -> OperationalTargetV1 {
    match target {
        OperationalTarget::Declaration(decl) => OperationalTargetV1::Declaration {
            target: to_stable_declaration_with_context(decl, type_context.identity_context()),
        },
        OperationalTarget::DataConstructor(owner) => OperationalTargetV1::DataConstructor {
            owner: to_stable_declaration_with_context(owner, type_context.identity_context()),
        },
        OperationalTarget::VariantConstructor(variant) => OperationalTargetV1::VariantConstructor {
            owner: to_stable_declaration_with_context(&variant.owner, type_context.identity_context()),
            selector: variant.selector.encode().into_boxed_str(),
        },
    }
}

pub(crate) fn export_op(
    node: &OperationalNode,
    static_context: &StaticExportContext,
    type_context: &TypeExportContext<'_>,
) -> Result<OperationalOpV1, ArtifactError> {
    Ok(match node {
        OperationalNode::Constant(val) => OperationalOpV1::Constant {
            value: static_context.value(*val)?,
        },
        OperationalNode::ReadStaticConstant(symbol) => OperationalOpV1::ReadStaticConstant {
            module: to_stable_module_with_context(&symbol.module, type_context.identity_context()),
            name: symbol.name.to_string(),
        },
        OperationalNode::ReadParameter(index) => OperationalOpV1::ReadParameter { index: *index },
        OperationalNode::ReadLocal(slot) => OperationalOpV1::ReadLocal { slot: *slot },
        OperationalNode::WriteLocal(slot, val) => OperationalOpV1::WriteLocal {
            slot: *slot,
            value: Box::new(export_op(val, static_context, type_context)?),
        },
        OperationalNode::TypeForm(ty) => OperationalOpV1::TypeForm { ty: type_context.ty(*ty)? },
        OperationalNode::TypeValue(ty) => OperationalOpV1::TypeValue { ty: type_context.ty(*ty)? },
        OperationalNode::ReifyKindedResult(inner) => OperationalOpV1::ReifyKindedResult {
            inner: Box::new(export_op(inner, static_context, type_context)?),
        },
        OperationalNode::DenoteTypeValue { inner, expected_kind } => OperationalOpV1::DenoteTypeValue {
            inner: Box::new(export_op(inner, static_context, type_context)?),
            expected_kind: type_context.kind(*expected_kind)?,
        },
        OperationalNode::Membership { subject, target, negated } => OperationalOpV1::Membership {
            subject: Box::new(export_op(subject, static_context, type_context)?),
            target: type_context.ty(*target)?,
            negated: *negated,
        },
        OperationalNode::ProofPredicate { goal, result_type } => OperationalOpV1::ProofPredicate {
            goal: match goal {
                crate::checker::proof_predicate::ProofPredicateGoal::Equivalent { left, right } => ProofPredicateGoalV1::Equivalent {
                    left: type_context.ty(*left)?,
                    right: type_context.ty(*right)?,
                },
                crate::checker::proof_predicate::ProofPredicateGoal::Subtype { lower, upper } => ProofPredicateGoalV1::Subtype {
                    lower: type_context.ty(*lower)?,
                    upper: type_context.ty(*upper)?,
                },
                crate::checker::proof_predicate::ProofPredicateGoal::Conforms { key } => ProofPredicateGoalV1::Conforms {
                    key: super::export::export_generic_conformance_key(key, type_context)?,
                },
            },
            result_type: type_context.ty(*result_type)?,
        },
        OperationalNode::Binary { op, left, right } => OperationalOpV1::Binary {
            op: export_binary_op(*op),
            left: Box::new(export_op(left, static_context, type_context)?),
            right: Box::new(export_op(right, static_context, type_context)?),
        },
        OperationalNode::Unary { op, operand } => OperationalOpV1::Unary {
            op: export_unary_op(*op),
            operand: Box::new(export_op(operand, static_context, type_context)?),
        },
        OperationalNode::If {
            condition,
            then_branch,
            else_branch,
        } => OperationalOpV1::If {
            condition: Box::new(export_op(condition, static_context, type_context)?),
            then_branch: Box::new(export_op(then_branch, static_context, type_context)?),
            else_branch: else_branch
                .as_ref()
                .map(|b| export_op(b, static_context, type_context).map(Box::new))
                .transpose()?,
        },
        OperationalNode::Tuple { elements } => OperationalOpV1::Tuple {
            elements: elements
                .iter()
                .map(|e| export_op(e, static_context, type_context))
                .collect::<Result<Vec<_>, _>>()?,
        },
        OperationalNode::Sequence { result_type, elements } => OperationalOpV1::Sequence {
            result_type: type_context.ty(*result_type)?,
            elements: elements
                .iter()
                .map(|e| export_op(e, static_context, type_context))
                .collect::<Result<Vec<_>, _>>()?,
        },
        OperationalNode::StaticConstruction {
            target,
            result_type,
            arguments,
        } => OperationalOpV1::StaticConstruction {
            target: export_target(target, type_context),
            result_type: type_context.ty(*result_type)?,
            arguments: arguments
                .iter()
                .map(|a| export_op(a, static_context, type_context))
                .collect::<Result<Vec<_>, _>>()?,
        },
        OperationalNode::MemberProjection { target, member } => OperationalOpV1::MemberProjection {
            target: Box::new(export_op(target, static_context, type_context)?),
            member: member.clone(),
        },
        OperationalNode::TypeMemberProjection { subject, selector, arguments } => OperationalOpV1::TypeMemberProjection {
            subject: Box::new(export_op(subject, static_context, type_context)?),
            selector: super::export::export_type_member_selector(selector),
            arguments: arguments
                .iter()
                .map(|a| export_op(a, static_context, type_context))
                .collect::<Result<Vec<_>, _>>()?,
        },
        OperationalNode::StaticApplication {
            application_ordinal,
            arguments,
        } => OperationalOpV1::StaticApplication {
            application_ordinal: *application_ordinal,
            arguments: arguments
                .iter()
                .map(|a| export_op(a, static_context, type_context))
                .collect::<Result<Vec<_>, _>>()?,
        },
        OperationalNode::Block {
            local_count,
            statements,
            result,
        } => OperationalOpV1::Block {
            local_count: *local_count,
            statements: statements
                .iter()
                .map(|s| export_op(s, static_context, type_context))
                .collect::<Result<Vec<_>, _>>()?,
            result: result.as_ref().map(|r| export_op(r, static_context, type_context).map(Box::new)).transpose()?,
        },
        OperationalNode::Return(val) => OperationalOpV1::Return {
            value: val.as_ref().map(|v| export_op(v, static_context, type_context).map(Box::new)).transpose()?,
        },
        OperationalNode::ReadReceiver => OperationalOpV1::ReadReceiver,
        OperationalNode::Call { site, receiver, arguments } => OperationalOpV1::Call {
            site: *site,
            receiver: receiver
                .as_ref()
                .map(|receiver| export_op(receiver, static_context, type_context).map(Box::new))
                .transpose()?,
            arguments: arguments
                .iter()
                .map(|argument| export_op(argument, static_context, type_context))
                .collect::<Result<Vec<_>, _>>()?,
        },
        OperationalNode::BoundFamily {
            provenance,
            receiver,
            receiver_type,
            family_type,
            spec,
            viewer,
            members,
        } => OperationalOpV1::BoundFamily {
            provenance: *provenance,
            receiver: Box::new(export_op(receiver, static_context, type_context)?),
            receiver_type: type_context.ty(*receiver_type)?,
            family_type: type_context.ty(*family_type)?,
            spec: match spec {
                crate::checker::associated::BehavioralFamilySpec::Exact(selector) => telos_compiler_artifact::semantic::world::BehavioralFamilySpecV1::Exact {
                    selector: super::export::export_exact_selector(selector),
                },
                crate::checker::associated::BehavioralFamilySpec::Pattern(pattern) => {
                    telos_compiler_artifact::semantic::world::BehavioralFamilySpecV1::Pattern {
                        pattern: super::export::export_selector_pattern(pattern),
                    }
                }
            },
            viewer: to_stable_module_with_context(viewer, type_context.identity_context()),
            members: members
                .iter()
                .map(|member| to_stable_callable_with_context(member, type_context.identity_context()))
                .collect(),
        },
        OperationalNode::FamilyCall {
            provenance,
            site,
            family,
            family_type,
            operation,
            arguments,
        } => OperationalOpV1::FamilyCall {
            provenance: *provenance,
            site: *site,
            family: Box::new(export_op(family, static_context, type_context)?),
            family_type: type_context.ty(*family_type)?,
            operation: super::export::export_family_operation_shape(operation),
            arguments: arguments
                .iter()
                .map(|argument| export_op(argument, static_context, type_context))
                .collect::<Result<Vec<_>, _>>()?,
        },
        OperationalNode::VariantSlotRead(field) => OperationalOpV1::VariantSlotRead {
            variant: crate::metadata::stable_identity::to_stable_variant_with_context(&field.variant, type_context.identity_context()),
            index: field.index,
        },
        OperationalNode::ComponentProjection { target, index } => OperationalOpV1::ComponentProjection {
            target: Box::new(export_op(target, static_context, type_context)?),
            index: *index,
        },
        OperationalNode::While { condition, body } => OperationalOpV1::While {
            condition: Box::new(export_op(condition, static_context, type_context)?),
            body: Box::new(export_op(body, static_context, type_context)?),
        },
        OperationalNode::Break => OperationalOpV1::Break,
        OperationalNode::Continue => OperationalOpV1::Continue,
        OperationalNode::Match { scrutinee, arms } => OperationalOpV1::Match {
            scrutinee: Box::new(export_op(scrutinee, static_context, type_context)?),
            arms: arms
                .iter()
                .map(|arm| {
                    Ok(telos_compiler_artifact::semantic::operational::OperationalMatchArmV1 {
                        pattern: arm.pattern,
                        body: export_op(&arm.body, static_context, type_context)?,
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?,
        },
        OperationalNode::Raise => OperationalOpV1::Raise,
    })
}

fn import_binary_op(op: &StaticBinaryOpV1) -> StaticBinaryOp {
    match op {
        StaticBinaryOpV1::Add => StaticBinaryOp::Add,
        StaticBinaryOpV1::Sub => StaticBinaryOp::Sub,
        StaticBinaryOpV1::Mul => StaticBinaryOp::Mul,
        StaticBinaryOpV1::Div => StaticBinaryOp::Div,
        StaticBinaryOpV1::Mod => StaticBinaryOp::Mod,
        StaticBinaryOpV1::BitAnd => StaticBinaryOp::BitAnd,
        StaticBinaryOpV1::BitOr => StaticBinaryOp::BitOr,
        StaticBinaryOpV1::BitXor => StaticBinaryOp::BitXor,
        StaticBinaryOpV1::Shl => StaticBinaryOp::Shl,
        StaticBinaryOpV1::Shr => StaticBinaryOp::Shr,
        StaticBinaryOpV1::Eq => StaticBinaryOp::Eq,
        StaticBinaryOpV1::NotEq => StaticBinaryOp::NotEq,
        StaticBinaryOpV1::Less => StaticBinaryOp::Less,
        StaticBinaryOpV1::LessEq => StaticBinaryOp::LessEq,
        StaticBinaryOpV1::Greater => StaticBinaryOp::Greater,
        StaticBinaryOpV1::GreaterEq => StaticBinaryOp::GreaterEq,
        StaticBinaryOpV1::And => StaticBinaryOp::And,
        StaticBinaryOpV1::Or => StaticBinaryOp::Or,
        StaticBinaryOpV1::Same => StaticBinaryOp::Same,
        StaticBinaryOpV1::TypeSubtype => StaticBinaryOp::TypeSubtype,
        StaticBinaryOpV1::TypeEquivalent => StaticBinaryOp::TypeEquivalent,
        StaticBinaryOpV1::TypeUnion => StaticBinaryOp::TypeUnion,
        StaticBinaryOpV1::TypeIntersection => StaticBinaryOp::TypeIntersection,
        StaticBinaryOpV1::TypeFormEqual => StaticBinaryOp::TypeFormEqual,
    }
}

fn import_unary_op(op: &StaticUnaryOpV1) -> StaticUnaryOp {
    match op {
        StaticUnaryOpV1::Neg => StaticUnaryOp::Neg,
        StaticUnaryOpV1::Not => StaticUnaryOp::Not,
        StaticUnaryOpV1::BitNot => StaticUnaryOp::BitNot,
        StaticUnaryOpV1::TypeFormHash => StaticUnaryOp::TypeFormHash,
    }
}

fn import_target(target: &OperationalTargetV1, allocations: &mut AllocationBudget) -> Result<OperationalTarget, ArtifactError> {
    Ok(match target {
        OperationalTargetV1::Declaration { target } => OperationalTarget::Declaration(import_stable_declaration_with_allocation_budget(target, allocations)?),
        OperationalTargetV1::DataConstructor { owner } => {
            OperationalTarget::DataConstructor(import_stable_declaration_with_allocation_budget(owner, allocations)?)
        }
        OperationalTargetV1::VariantConstructor { owner, selector } => {
            let decl = import_stable_declaration_with_allocation_budget(owner, allocations)?;
            let v_selector = import_stable_selector_with_allocation_budget(selector, allocations)?;
            OperationalTarget::VariantConstructor(VariantId::new(decl, v_selector))
        }
    })
}

pub(crate) fn import_op(
    op: &OperationalOpV1,
    static_relocation: &StaticRelocation,
    type_relocation: &TypeRelocation,
    allocations: &mut AllocationBudget,
) -> Result<OperationalNode, ArtifactError> {
    Ok(match op {
        OperationalOpV1::Constant { value } => OperationalNode::Constant(static_relocation.value(*value)?),
        OperationalOpV1::ReadStaticConstant { module, name } => OperationalNode::ReadStaticConstant(telos_modules::linker::SymbolId {
            module: import_stable_module_with_allocation_budget(module, allocations)?,
            name: allocations.boxed_str(name)?,
        }),
        OperationalOpV1::ReadParameter { index } => OperationalNode::ReadParameter(*index),
        OperationalOpV1::ReadLocal { slot } => OperationalNode::ReadLocal(*slot),
        OperationalOpV1::WriteLocal { slot, value } => {
            OperationalNode::WriteLocal(*slot, import_boxed_op(value, static_relocation, type_relocation, allocations)?)
        }
        OperationalOpV1::TypeForm { ty } => OperationalNode::TypeForm(type_relocation.ty(*ty)?),
        OperationalOpV1::TypeValue { ty } => OperationalNode::TypeValue(type_relocation.ty(*ty)?),
        OperationalOpV1::ReifyKindedResult { inner } => {
            OperationalNode::ReifyKindedResult(import_boxed_op(inner, static_relocation, type_relocation, allocations)?)
        }
        OperationalOpV1::DenoteTypeValue { inner, expected_kind } => OperationalNode::DenoteTypeValue {
            inner: import_boxed_op(inner, static_relocation, type_relocation, allocations)?,
            expected_kind: type_relocation.kind(*expected_kind)?,
        },
        OperationalOpV1::Membership { subject, target, negated } => OperationalNode::Membership {
            subject: import_boxed_op(subject, static_relocation, type_relocation, allocations)?,
            target: type_relocation.ty(*target)?,
            negated: *negated,
        },
        OperationalOpV1::ProofPredicate { goal, result_type } => OperationalNode::ProofPredicate {
            goal: match goal {
                ProofPredicateGoalV1::Equivalent { left, right } => crate::checker::proof_predicate::ProofPredicateGoal::Equivalent {
                    left: type_relocation.ty(*left)?,
                    right: type_relocation.ty(*right)?,
                },
                ProofPredicateGoalV1::Subtype { lower, upper } => crate::checker::proof_predicate::ProofPredicateGoal::Subtype {
                    lower: type_relocation.ty(*lower)?,
                    upper: type_relocation.ty(*upper)?,
                },
                ProofPredicateGoalV1::Conforms { key } => crate::checker::proof_predicate::ProofPredicateGoal::Conforms {
                    key: import_generic_conformance_key_with_allocation_budget(key, type_relocation, allocations)?,
                },
            },
            result_type: type_relocation.ty(*result_type)?,
        },
        OperationalOpV1::Binary { op, left, right } => OperationalNode::Binary {
            op: import_binary_op(op),
            left: import_boxed_op(left, static_relocation, type_relocation, allocations)?,
            right: import_boxed_op(right, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::Unary { op, operand } => OperationalNode::Unary {
            op: import_unary_op(op),
            operand: import_boxed_op(operand, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::If {
            condition,
            then_branch,
            else_branch,
        } => OperationalNode::If {
            condition: import_boxed_op(condition, static_relocation, type_relocation, allocations)?,
            then_branch: import_boxed_op(then_branch, static_relocation, type_relocation, allocations)?,
            else_branch: else_branch
                .as_ref()
                .map(|b| import_boxed_op(b, static_relocation, type_relocation, allocations))
                .transpose()?,
        },
        OperationalOpV1::Tuple { elements } => OperationalNode::Tuple {
            elements: import_ops(elements, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::Sequence { result_type, elements } => OperationalNode::Sequence {
            result_type: type_relocation.ty(*result_type)?,
            elements: import_ops(elements, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::StaticConstruction {
            target,
            result_type,
            arguments,
        } => OperationalNode::StaticConstruction {
            target: import_target(target, allocations)?,
            result_type: type_relocation.ty(*result_type)?,
            arguments: import_ops(arguments, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::MemberProjection { target, member } => OperationalNode::MemberProjection {
            target: import_boxed_op(target, static_relocation, type_relocation, allocations)?,
            member: allocations.boxed_str(member)?,
        },
        OperationalOpV1::TypeMemberProjection { subject, selector, arguments } => OperationalNode::TypeMemberProjection {
            subject: import_boxed_op(subject, static_relocation, type_relocation, allocations)?,
            selector: import_type_member_selector_with_allocation_budget(selector, allocations)?,
            arguments: import_ops(arguments, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::StaticApplication {
            application_ordinal,
            arguments,
        } => OperationalNode::StaticApplication {
            application_ordinal: *application_ordinal,
            arguments: import_ops(arguments, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::Block {
            local_count,
            statements,
            result,
        } => OperationalNode::Block {
            local_count: *local_count,
            statements: import_ops(statements, static_relocation, type_relocation, allocations)?,
            result: result
                .as_ref()
                .map(|r| import_boxed_op(r, static_relocation, type_relocation, allocations))
                .transpose()?,
        },
        OperationalOpV1::Return { value } => OperationalNode::Return(
            value
                .as_ref()
                .map(|v| import_boxed_op(v, static_relocation, type_relocation, allocations))
                .transpose()?,
        ),
        OperationalOpV1::ReadReceiver => OperationalNode::ReadReceiver,
        OperationalOpV1::Call { site, receiver, arguments } => OperationalNode::Call {
            site: *site,
            receiver: receiver
                .as_ref()
                .map(|receiver| import_boxed_op(receiver, static_relocation, type_relocation, allocations))
                .transpose()?,
            arguments: import_ops(arguments, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::BoundFamily {
            provenance,
            receiver,
            receiver_type,
            family_type,
            spec,
            viewer,
            members,
        } => {
            let mut imported = allocations.vector(members.len())?;
            for member in members {
                imported.push(super::import::import_stable_callable_with_allocation_budget(member, allocations)?);
            }
            OperationalNode::BoundFamily {
                provenance: *provenance,
                receiver: import_boxed_op(receiver, static_relocation, type_relocation, allocations)?,
                receiver_type: type_relocation.ty(*receiver_type)?,
                family_type: type_relocation.ty(*family_type)?,
                spec: super::import::import_behavioral_family_spec_with_allocation_budget(spec, allocations)?,
                viewer: import_stable_module_with_allocation_budget(viewer, allocations)?,
                members: allocations.boxed_slice(imported)?,
            }
        }
        OperationalOpV1::FamilyCall {
            provenance,
            site,
            family,
            family_type,
            operation,
            arguments,
        } => OperationalNode::FamilyCall {
            provenance: *provenance,
            site: *site,
            family: import_boxed_op(family, static_relocation, type_relocation, allocations)?,
            family_type: type_relocation.ty(*family_type)?,
            operation: super::import::import_family_operation_shape_with_allocation_budget(operation, allocations)?,
            arguments: import_ops(arguments, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::VariantSlotRead { variant, index } => OperationalNode::VariantSlotRead(crate::identity::VariantFieldId::new(
            super::import::import_stable_variant_with_allocation_budget(variant, allocations)?,
            *index,
        )),
        OperationalOpV1::ComponentProjection { target, index } => OperationalNode::ComponentProjection {
            target: import_boxed_op(target, static_relocation, type_relocation, allocations)?,
            index: *index,
        },
        OperationalOpV1::While { condition, body } => OperationalNode::While {
            condition: import_boxed_op(condition, static_relocation, type_relocation, allocations)?,
            body: import_boxed_op(body, static_relocation, type_relocation, allocations)?,
        },
        OperationalOpV1::Break => OperationalNode::Break,
        OperationalOpV1::Continue => OperationalNode::Continue,
        OperationalOpV1::Match { scrutinee, arms } => {
            let mut imported_arms = allocations.vector(arms.len())?;
            for arm in arms {
                imported_arms.push(OperationalMatchArm {
                    pattern: arm.pattern,
                    body: import_op(&arm.body, static_relocation, type_relocation, allocations)?,
                });
            }
            OperationalNode::Match {
                scrutinee: import_boxed_op(scrutinee, static_relocation, type_relocation, allocations)?,
                arms: imported_arms,
            }
        }
        OperationalOpV1::Raise => OperationalNode::Raise,
    })
}

fn import_boxed_op(
    op: &OperationalOpV1,
    static_relocation: &StaticRelocation,
    type_relocation: &TypeRelocation,
    allocations: &mut AllocationBudget,
) -> Result<Box<OperationalNode>, ArtifactError> {
    let node = import_op(op, static_relocation, type_relocation, allocations)?;
    Ok(allocations.boxed(node)?)
}

fn import_ops(
    ops: &[OperationalOpV1],
    static_relocation: &StaticRelocation,
    type_relocation: &TypeRelocation,
    allocations: &mut AllocationBudget,
) -> Result<Vec<OperationalNode>, ArtifactError> {
    let mut nodes = allocations.vector(ops.len())?;
    for op in ops {
        nodes.push(import_op(op, static_relocation, type_relocation, allocations)?);
    }
    Ok(nodes)
}

fn export_source_range(range: telos_common::range::SourceRange) -> Result<telos_compiler_artifact::module_world::SpanV1, ArtifactError> {
    Ok(telos_compiler_artifact::module_world::SpanV1 {
        start: u64::try_from(range.start).map_err(|_| referential("static definition source start exceeds portable range"))?,
        end: u64::try_from(range.end).map_err(|_| referential("static definition source end exceeds portable range"))?,
    })
}

pub(crate) fn import_source_range(range: &telos_compiler_artifact::module_world::SpanV1) -> Result<telos_common::range::SourceRange, ArtifactError> {
    if range.start > range.end {
        return Err(referential("static definition source range is inverted"));
    }
    Ok(telos_common::range::SourceRange {
        start: usize::try_from(range.start).map_err(|_| referential("static definition source start exceeds address space"))?,
        end: usize::try_from(range.end).map_err(|_| referential("static definition source end exceeds address space"))?,
    })
}

pub(crate) fn export_static_value_domain(
    domain: StaticValueDomain,
    types: &TypeExportContext,
) -> Result<telos_compiler_artifact::semantic::world::StaticValueDomainV1, ArtifactError> {
    use telos_compiler_artifact::semantic::world::StaticValueDomainV1 as Portable;
    Ok(match domain {
        StaticValueDomain::Kind(kind) => Portable::Kind { kind: types.kind(kind)? },
        StaticValueDomain::ValueType(ty) => Portable::ValueType { ty: types.ty(ty)? },
    })
}

pub(crate) fn import_static_value_domain(
    domain: &telos_compiler_artifact::semantic::world::StaticValueDomainV1,
    types: &TypeRelocation,
) -> Result<StaticValueDomain, ArtifactError> {
    use telos_compiler_artifact::semantic::world::StaticValueDomainV1 as Portable;
    Ok(match domain {
        Portable::Kind { kind } => StaticValueDomain::Kind(types.kind(*kind)?),
        Portable::ValueType { ty } => StaticValueDomain::ValueType(types.ty(*ty)?),
    })
}

pub(crate) fn export_static_definition_signature(
    signature: &StaticDefinitionSignature,
    types: &TypeExportContext,
) -> Result<telos_compiler_artifact::semantic::world::StaticDefinitionSignatureV1, ArtifactError> {
    use telos_compiler_artifact::semantic::world::{StaticDefinitionSignatureV1, StaticParameterV1};
    let parameters = signature
        .parameters
        .iter()
        .map(|parameter| {
            Ok(StaticParameterV1 {
                name: parameter.name.clone().into_boxed_str(),
                domain: export_static_value_domain(parameter.domain, types)?,
                mode: crate::artifact::export::export_mode(parameter.mode),
                index: parameter.index,
                type_parameter: parameter.type_parameter_id.map(|id| types.parameter(id)).transpose()?,
                source: export_source_range(parameter.range)?,
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    Ok(StaticDefinitionSignatureV1 {
        parameters,
        result_domain: export_static_value_domain(signature.result_domain, types)?,
        generic_signature: signature
            .generic_signature
            .as_ref()
            .map(|signature| crate::artifact::export::export_generic_signature(signature, types))
            .transpose()?,
    })
}

pub(crate) fn import_static_definition_signature(
    signature: &telos_compiler_artifact::semantic::world::StaticDefinitionSignatureV1,
    types: &TypeRelocation,
    store: &TypeStore,
    allocations: &mut AllocationBudget,
) -> Result<StaticDefinitionSignature, ArtifactError> {
    let mut parameters = allocations.vector(signature.parameters.len())?;
    for parameter in &signature.parameters {
        parameters.push(crate::static_definition::StaticParameter {
            name: allocations.string(&parameter.name)?,
            domain: import_static_value_domain(&parameter.domain, types)?,
            mode: crate::artifact::import::import_mode(&parameter.mode),
            index: parameter.index,
            type_parameter_id: parameter.type_parameter.map(|id| types.parameter(id)).transpose()?,
            range: import_source_range(&parameter.source)?,
        });
    }
    Ok(StaticDefinitionSignature {
        parameters: allocations.boxed_slice(parameters)?,
        result_domain: import_static_value_domain(&signature.result_domain, types)?,
        generic_signature: signature
            .generic_signature
            .as_ref()
            .map(|signature| import_generic_signature_with_allocation_budget(signature, types, store, allocations))
            .transpose()?,
        where_clause: None,
    })
}

pub(crate) fn export_canonical_static_program(
    program: &CanonicalStaticProgram,
    static_context: &StaticExportContext,
    type_context: &TypeExportContext,
    dependencies: Vec<telos_compiler_artifact::semantic::world::StaticSemanticDependencyV1>,
) -> Result<telos_compiler_artifact::semantic::world::CanonicalStaticProgramV1, ArtifactError> {
    use telos_compiler_artifact::semantic::world::{
        CanonicalCheckedStaticApplicationV1, CanonicalStaticApplicationArgumentV1 as Argument, CanonicalStaticProgramV1, StaticConstantSymbolV1,
    };
    let applications = program
        .applications
        .iter()
        .map(|application| {
            let arguments = application
                .arguments
                .iter()
                .map(|argument| {
                    Ok(match argument {
                        CanonicalStaticApplicationArgument::KindedTerm { parameter_index, term } => Argument::KindedTerm {
                            parameter_index: *parameter_index,
                            term: type_context.ty(*term)?,
                        },
                        CanonicalStaticApplicationArgument::KindedExpression {
                            parameter_index,
                            application_ordinal,
                        } => Argument::KindedExpression {
                            parameter_index: *parameter_index,
                            application_ordinal: *application_ordinal,
                        },
                        CanonicalStaticApplicationArgument::Value { parameter_index } => Argument::Value {
                            parameter_index: *parameter_index,
                        },
                    })
                })
                .collect::<Result<Vec<_>, ArtifactError>>()?;
            Ok(CanonicalCheckedStaticApplicationV1 {
                ordinal: application.id.ordinal,
                source: export_source_range(application.source_range)?,
                target: to_stable_declaration_with_context(&application.target, type_context.identity_context()),
                signature: export_static_definition_signature(&application.signature, type_context)?,
                arguments,
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    let static_constant_reads = program
        .static_constant_reads
        .iter()
        .map(|symbol| StaticConstantSymbolV1 {
            module: to_stable_module_with_context(&symbol.module, type_context.identity_context()),
            name: symbol.name.clone(),
        })
        .collect();
    let pattern_table =
        super::export::proof::export_static_definition_pattern_table(&program.owner.0, &program.local_proof_graph, &program.patterns, type_context)?;
    Ok(CanonicalStaticProgramV1 {
        owner: to_stable_declaration_with_context(&program.owner.0, type_context.identity_context()),
        parameter_count: program.parameter_count,
        local_count: program.local_count,
        root: export_op(&program.root, static_context, type_context)?,
        applications,
        kinded_parameters: program.kinded_parameters.to_vec(),
        static_constant_reads,
        dependencies,
        result: export_static_value_domain(program.result, type_context)?,
        input_fingerprint: program.input_fingerprint.raw(),
        module_binding_fingerprint: program.module_binding_fingerprint.map(|fingerprint| fingerprint.raw()),
        pattern_table,
    })
}

pub(crate) fn import_canonical_static_program(
    program: &telos_compiler_artifact::semantic::world::CanonicalStaticProgramV1,
    static_relocation: &StaticRelocation,
    type_relocation: &TypeRelocation,
    type_store: &TypeStore,
    dependencies: Vec<crate::checker::analysis::SemanticDependency>,
    allocations: &mut AllocationBudget,
) -> Result<CanonicalStaticProgram, ArtifactError> {
    use telos_compiler_artifact::semantic::world::CanonicalStaticApplicationArgumentV1 as Argument;
    let owner = StaticBodyId(import_stable_declaration_with_allocation_budget(&program.owner, allocations)?);
    let mut applications = allocations.vector(program.applications.len())?;
    for application in &program.applications {
        let mut arguments = allocations.vector(application.arguments.len())?;
        for argument in &application.arguments {
            arguments.push(match argument {
                Argument::KindedTerm { parameter_index, term } => CanonicalStaticApplicationArgument::KindedTerm {
                    parameter_index: *parameter_index,
                    term: type_relocation.ty(*term)?,
                },
                Argument::KindedExpression {
                    parameter_index,
                    application_ordinal,
                } => CanonicalStaticApplicationArgument::KindedExpression {
                    parameter_index: *parameter_index,
                    application_ordinal: *application_ordinal,
                },
                Argument::Value { parameter_index } => CanonicalStaticApplicationArgument::Value {
                    parameter_index: *parameter_index,
                },
            });
        }
        applications.push(CanonicalCheckedStaticApplication {
            id: crate::static_definition::StaticApplicationId {
                body: StaticBodyId(owner.0.clone_with_allocation_budget(allocations)?),
                ordinal: application.ordinal,
            },
            source_range: import_source_range(&application.source)?,
            target: import_stable_declaration_with_allocation_budget(&application.target, allocations)?,
            signature: import_static_definition_signature(&application.signature, type_relocation, type_store, allocations)?,
            arguments: allocations.boxed_slice(arguments)?,
        });
    }
    let mut static_constant_reads = allocations.vector(program.static_constant_reads.len())?;
    for symbol in &program.static_constant_reads {
        static_constant_reads.push(telos_modules::linker::SymbolId {
            module: import_stable_module_with_allocation_budget(&symbol.module, allocations)?,
            name: allocations.boxed_str(&symbol.name)?,
        });
    }
    let mut kinded_parameters = allocations.vector(program.kinded_parameters.len())?;
    kinded_parameters.extend_from_slice(&program.kinded_parameters);
    let (local_proof_graph, patterns) =
        super::import::proof::import_static_definition_pattern_table(&program.pattern_table, &owner.0, program.local_count, type_relocation, allocations)?;
    Ok(CanonicalStaticProgram {
        owner,
        parameter_count: program.parameter_count,
        local_count: program.local_count,
        root: import_op(&program.root, static_relocation, type_relocation, allocations)?,
        applications: allocations.arc_slice(applications)?,
        patterns,
        local_proof_graph,
        kinded_parameters: allocations.arc_slice(kinded_parameters)?,
        static_constant_reads: allocations.arc_slice(static_constant_reads)?,
        dependencies: allocations.arc_slice(dependencies)?,
        result: import_static_value_domain(&program.result, type_relocation)?,
        input_fingerprint: crate::db::key::InputFingerprint::new(program.input_fingerprint),
        module_binding_fingerprint: program.module_binding_fingerprint.map(crate::db::ProductFingerprint::new),
    })
}

#[cfg(test)]
mod proof_predicate_round_trip_tests {
    use super::{export_canonical_static_program, import_canonical_static_program};
    use crate::checker::proof_predicate::ProofPredicateGoal;
    use crate::data_semantics::DataSemanticTable;
    use crate::db::InputFingerprint;
    use crate::enum_semantics::EnumSemanticTable;
    use crate::generic_evidence::GenericConformanceKey;
    use crate::identity::DeclarationId;
    use crate::metadata::stable_identity::StableIdentityContext;
    use crate::static_definition::{CanonicalStaticProgram, OperationalNode, StaticBodyId};
    use crate::static_domain::StaticValueDomain;
    use crate::static_value::{StaticExportContext, StaticValueStore, import_static_value_graph};
    use crate::traits::TraitRef;
    use crate::types::id::KindId;
    use crate::types::parameter::TypeTerm;
    use crate::types::store::TypeStore;
    use crate::types::store::artifact::TypeExportContext;
    use std::sync::Arc;
    use telos_compiler_artifact::{ValidationError, ValidationLimits};
    use telos_modules::{ModuleId, ProjectUniverse};
    use telos_type_meta::allocation::AllocationBudget;

    #[test]
    fn canonical_program_artifact_round_trip_preserves_conformance_predicate() {
        let limits = ValidationLimits::default();
        let projects = ProjectUniverse::new();
        let identity = StableIdentityContext::new(&projects);
        let types = TypeStore::new();
        let unit = types.unit();
        let type_export = TypeExportContext::new_full(&types, identity).expect("full type export context");
        let type_graph = type_export.project_graph(&types, &limits).expect("portable type graph");

        let values = StaticValueStore::new();
        let mut static_export = StaticExportContext::new(&values);
        static_export
            .close_graph(&values, &type_export, &limits)
            .expect("empty static-value graph closes");
        let static_graph = static_export
            .project_graph(&values, &type_export, &limits)
            .expect("portable empty static-value graph");

        let owner = DeclarationId::new(ModuleId::universe_root(), "Resolve".into());
        let trait_id = DeclarationId::new(ModuleId::universe_root(), "ProductLaw".into());
        let predicate = GenericConformanceKey::new(TypeTerm::Canonical(unit), TraitRef::new(trait_id.clone(), []));
        let source_program = CanonicalStaticProgram {
            owner: StaticBodyId(owner.clone()),
            parameter_count: 0,
            local_count: 0,
            root: OperationalNode::ProofPredicate {
                goal: ProofPredicateGoal::Conforms { key: predicate },
                result_type: unit,
            },
            applications: Arc::new([]),
            patterns: Arc::new([]),
            local_proof_graph: Arc::default(),
            kinded_parameters: Arc::new([]),
            static_constant_reads: Arc::new([]),
            dependencies: Arc::new([]),
            result: StaticValueDomain::Kind(KindId::TYPE),
            input_fingerprint: InputFingerprint::ZERO,
            module_binding_fingerprint: None,
        };

        let portable = export_canonical_static_program(&source_program, &static_export, &type_export, Vec::new())
            .expect("canonical program export retains checked proof goal");
        let (imported_types, type_relocation) = TypeStore::import_type_graph(&type_graph, &limits).expect("fresh type graph import");
        let (_imported_values, static_relocation) = import_static_value_graph(
            &static_graph,
            &imported_types,
            &type_relocation,
            &DataSemanticTable::new(),
            &EnumSemanticTable::new(),
            &|_| Err(ValidationError::ReferentialIntegrity("empty static graph unexpectedly references a declaration".into()).into()),
            &|_| Err(ValidationError::ReferentialIntegrity("empty static graph unexpectedly references a variant".into()).into()),
            &limits,
        )
        .expect("fresh empty static graph import");
        let mut allocations = AllocationBudget::new(limits.max_decoded_section_bytes as usize);
        let imported = import_canonical_static_program(&portable, &static_relocation, &type_relocation, &imported_types, Vec::new(), &mut allocations)
            .expect("canonical program import preserves checked proof goal");

        let imported_unit = type_relocation
            .ty(type_export.ty(unit).expect("unit type id exports"))
            .expect("unit type id relocates");
        assert_eq!(
            imported.root,
            OperationalNode::ProofPredicate {
                goal: ProofPredicateGoal::Conforms {
                    key: GenericConformanceKey::new(TypeTerm::Canonical(imported_unit), TraitRef::new(trait_id, [])),
                },
                result_type: imported_unit,
            },
            "artifact import must preserve the exact conformance goal and relocated type identities"
        );
        assert_eq!(imported.owner, StaticBodyId(owner));
        assert_eq!(imported.result, StaticValueDomain::Kind(KindId::TYPE));
    }
}
