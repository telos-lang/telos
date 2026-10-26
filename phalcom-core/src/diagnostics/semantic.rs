//! Shared, pure terminal and JSON presentation for semantic diagnostics.
//!
//! This module projects evidence already produced by `phalcom-semantic`; it
//! does not run inference, type comparison, or name resolution.

use phalcom_diagnostics::{
    Label, LabelKind, LabelRole, RenderConfig, ReportNote, ReportSection, ReportSectionKind, Severity, SourceSnippet, format_diagnostic,
};
use phalcom_modules::{identity::ModuleId, source::ParsedModuleUnit};
use phalcom_semantic::{
    DiagnosticDetail, DiagnosticGuidance, DiagnosticPresenter, DiagnosticSeverity, ExplanationRef, SemanticDiagnostic, SemanticSnapshot,
    explain::{CallShapeExplanation, ExplanationNode, ExplanationStep, GenericConstraintRelation, causal_trace},
    presentation::TypePresenter,
    types::{EvidenceStatus, TypeKnowledge},
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Source files available to a semantic diagnostic presenter.
pub struct SemanticDiagnosticSources<'a> {
    pub sources: &'a BTreeMap<ModuleId, Arc<ParsedModuleUnit>>,
}

impl<'a> SemanticDiagnosticSources<'a> {
    pub fn new(sources: &'a BTreeMap<ModuleId, Arc<ParsedModuleUnit>>) -> Self {
        Self { sources }
    }

    fn resolve(&self, module: &ModuleId) -> Option<(&'a str, Option<String>)> {
        let unit = self.sources.get(module)?;
        let path = unit.source.as_ref().map(|source| source.display_path.display().to_string());
        Some((unit.text.as_ref(), path))
    }
}

const MAX_RELATED_SNIPPETS: usize = 8;

/// Renders one rich semantic diagnostic without writing to a process stream.
pub fn render_semantic_diagnostic(
    diagnostic: &SemanticDiagnostic,
    snapshot: &SemanticSnapshot,
    sources: &SemanticDiagnosticSources<'_>,
    detail: DiagnosticDetail,
    config: &RenderConfig,
) -> String {
    let presented = DiagnosticPresenter::new(snapshot).present(diagnostic, detail);
    let nodes = diagnostic_nodes(diagnostic, snapshot);
    let (snippets, unresolved, omitted) = semantic_snippets(&presented, sources);
    let mut notes = diagnostic
        .notes
        .iter()
        .map(|message| ReportNote {
            message: message.clone(),
            is_help: false,
        })
        .collect::<Vec<_>>();
    notes.extend(diagnostic.helps.iter().map(|message| ReportNote {
        message: message.clone(),
        is_help: true,
    }));
    notes.extend(unresolved.into_iter().map(|message| ReportNote { message, is_help: false }));
    if omitted > 0 {
        notes.push(ReportNote {
            message: format!("{omitted} related source location(s) omitted"),
            is_help: false,
        });
    }

    let mut sections = Vec::new();
    let comparisons = comparison_lines(diagnostic, &nodes, snapshot);
    push_section(&mut sections, ReportSectionKind::Comparison, comparisons);
    let inference = inference_lines(&nodes, snapshot);
    push_section(&mut sections, ReportSectionKind::Inference, inference);
    let call_shape = call_shape_lines(&nodes);
    push_section(&mut sections, ReportSectionKind::CallShape, call_shape);
    let explanation = semantic_explanation_lines(diagnostic, &presented.explanation, &comparison_facts(diagnostic, &nodes, snapshot));
    push_section(&mut sections, ReportSectionKind::Because, explanation);
    push_section(
        &mut sections,
        ReportSectionKind::Guidance,
        presented.guidance.iter().map(|line| line.text.clone()).collect(),
    );
    let mut context = presented.context.iter().map(|line| line.text.clone()).collect::<Vec<_>>();
    context.extend(blocked_state_lines(&nodes));
    push_section(&mut sections, ReportSectionKind::Context, context);
    if detail == DiagnosticDetail::Trace {
        push_section(
            &mut sections,
            ReportSectionKind::Trace,
            presented
                .trace
                .iter()
                .map(|node| {
                    format!(
                        "[e{}] {} {:?}/{:?}  {}",
                        node.reference.explanation.0,
                        node.rule.as_str(),
                        node.status,
                        node.origin,
                        node.text
                    )
                })
                .collect(),
        );
    }
    format_diagnostic(
        Some(presented.code.as_str()),
        map_severity(presented.severity),
        &presented.headline,
        &snippets,
        &notes,
        &sections,
        config,
    )
}

/// Renders structured semantic fields when a completed snapshot is unavailable.
/// It intentionally omits proof and inference claims that need snapshot evidence.
pub fn render_semantic_fallback(diagnostic: &SemanticDiagnostic, sources: &SemanticDiagnosticSources<'_>, config: &RenderConfig) -> String {
    let mut snippets = Vec::new();
    let mut labels_by_module: BTreeMap<ModuleId, Vec<Label<'_>>> = BTreeMap::new();
    if let Some((_, path)) = sources.resolve(&diagnostic.primary.module) {
        labels_by_module.entry(diagnostic.primary.module.clone()).or_default().push(Label {
            span: diagnostic.primary_range,
            text: diagnostic.message.as_str(),
            kind: LabelKind::Primary,
        });
        for label in diagnostic.labels.iter().filter(|label| label.span.module == diagnostic.primary.module) {
            labels_by_module.entry(label.span.module.clone()).or_default().push(Label {
                span: label.range,
                text: label.message.as_str(),
                kind: LabelKind::Secondary(LabelRole::Supporting),
            });
        }
        if let Some((source, _)) = sources.resolve(&diagnostic.primary.module) {
            snippets.push(SourceSnippet {
                file: path,
                source,
                labels: labels_by_module.remove(&diagnostic.primary.module).unwrap_or_default(),
            });
        }
    }
    let mut notes = diagnostic
        .notes
        .iter()
        .map(|message| ReportNote {
            message: message.clone(),
            is_help: false,
        })
        .collect::<Vec<_>>();
    notes.extend(diagnostic.helps.iter().map(|message| ReportNote {
        message: message.clone(),
        is_help: true,
    }));
    for label in diagnostic.labels.iter().filter(|label| label.span.module != diagnostic.primary.module) {
        if sources.resolve(&label.span.module).is_none() {
            notes.push(ReportNote {
                message: format!("related [{}] byte {}: {}", label.span.module, label.range.start, label.message),
                is_help: false,
            });
        }
    }
    format_diagnostic(
        Some(diagnostic.code.as_str()),
        map_severity(diagnostic.severity),
        &diagnostic.message,
        &snippets,
        &notes,
        &[],
        config,
    )
}

/// Returns a JSON value with the same semantic evidence used by text output.
pub fn semantic_diagnostic_json(
    diagnostic: &SemanticDiagnostic,
    snapshot: &SemanticSnapshot,
    sources: &SemanticDiagnosticSources<'_>,
    detail: DiagnosticDetail,
) -> Value {
    let presenter = DiagnosticPresenter::new(snapshot);
    let presented = presenter.present(diagnostic, detail);
    let full = presenter.present(diagnostic, DiagnosticDetail::Trace);
    let primary_source = sources.resolve(&diagnostic.primary.module);
    let nodes = diagnostic_nodes(diagnostic, snapshot);
    let type_facts = comparison_facts(diagnostic, &nodes, snapshot);
    let explanation = semantic_explanation_lines(diagnostic, &presented.explanation, &type_facts)
        .into_iter()
        .map(|message| {
            if let Some(metadata) = full.trace.iter().find(|node| node.text == message) {
                json!({
                    "rule": metadata.rule.as_str(),
                    "status": format!("{:?}", metadata.status),
                    "origin": format!("{:?}", metadata.origin),
                    "message": message,
                })
            } else {
                json!({ "evidence": "diagnostic_type_facts", "message": message })
            }
        })
        .collect::<Vec<_>>();
    let related = presented
        .labels
        .iter()
        .filter(|label| label.span.module != presented.primary.module)
        .map(|label| {
            let source = sources.resolve(&label.span.module);
            json!({
                "module": label.span.module.to_string(),
                "source": source.as_ref().and_then(|(_, path)| path.clone()),
                "range": json_range(source.as_ref().map(|(text, _)| *text), label.span.range.start..label.span.range.end),
                "message": label.message,
                "role": label.role.as_str(),
            })
        })
        .collect::<Vec<_>>();
    let generic = generic_json(&nodes, snapshot);
    let comparison = comparison_json(diagnostic, &nodes, snapshot);
    let call_shape = call_shape_json(&nodes);
    let (snippets, unresolved, omitted) = semantic_snippets(&presented, sources);
    let _ = snippets;
    json!({
        "severity": severity_name(presented.severity),
        "code": presented.code.as_str(),
        "message": presented.headline,
        "family": "semantic",
        "primary": {
            "module": presented.primary.module.to_string(),
            "source": primary_source.as_ref().and_then(|(_, path)| path.clone()),
            "range": json_range(primary_source.as_ref().map(|(text, _)| *text), presented.primary.range.start..presented.primary.range.end),
        },
        "related": related,
        "labels": presented.labels.iter().map(|label| json!({
            "module": label.span.module.to_string(),
            "range": json_range(sources.resolve(&label.span.module).as_ref().map(|(text, _)| *text), label.span.range.start..label.span.range.end),
            "message": label.message,
            "role": label.role.as_str(),
        })).collect::<Vec<_>>(),
        "types": comparison,
        "inference": generic,
        "call_shape": call_shape,
        "explanation": explanation,
        "guidance": presented.guidance.iter().map(|line| line.text.clone()).collect::<Vec<_>>(),
        "context": presented.context.iter().map(|line| line.text.clone()).collect::<Vec<_>>(),
        "trace": presented.trace.iter().map(|node| json!({
            "id": node.reference.explanation.0,
            "rule": node.rule.as_str(),
            "status": format!("{:?}", node.status),
            "origin": format!("{:?}", node.origin),
            "message": node.text,
        })).collect::<Vec<_>>(),
        "fixes": presented.fixes.iter().map(|fix| json!({ "message": fix.message, "range": fix.replacement.as_ref().map(|(range, _)| json_range(primary_source.as_ref().map(|(text, _)| *text), range.start..range.end)), "replacement": fix.replacement.as_ref().map(|(_, text)| text) })).collect::<Vec<_>>(),
        "notes": diagnostic.notes,
        "helps": diagnostic.helps,
        "unresolved_related": unresolved,
        "omitted_related": omitted,
    })
}

/// Structured fallback JSON when no semantic snapshot was published.
pub fn semantic_diagnostic_fallback_json(diagnostic: &SemanticDiagnostic, sources: &SemanticDiagnosticSources<'_>) -> Value {
    let primary = sources.resolve(&diagnostic.primary.module);
    let related = diagnostic
        .labels
        .iter()
        .map(|label| {
            let source = sources.resolve(&label.span.module);
            json!({
                "module": label.span.module.to_string(),
                "source": source.as_ref().and_then(|(_, path)| path.clone()),
                "range": json_range(source.as_ref().map(|(text, _)| *text), label.range.start..label.range.end),
                "message": label.message,
                "role": "supporting",
            })
        })
        .collect::<Vec<_>>();
    json!({
        "severity": severity_name(diagnostic.severity),
        "code": diagnostic.code.as_str(),
        "message": diagnostic.message,
        "family": "semantic",
        "primary": {
            "module": diagnostic.primary.module.to_string(),
            "source": primary.as_ref().and_then(|(_, path)| path.clone()),
            "range": json_range(primary.as_ref().map(|(text, _)| *text), diagnostic.primary_range.start..diagnostic.primary_range.end),
        },
        "related": related,
        "context": [],
        "notes": diagnostic.notes,
        "helps": diagnostic.helps,
        "fixes": diagnostic.fixes.iter().map(|fix| json!({ "message": fix.message })).collect::<Vec<_>>(),
    })
}

fn semantic_snippets<'a>(
    presented: &'a phalcom_semantic::PresentedDiagnostic,
    sources: &SemanticDiagnosticSources<'a>,
) -> (Vec<SourceSnippet<'a>>, Vec<String>, usize) {
    let mut snippets = Vec::new();
    let mut unresolved = Vec::new();
    let primary = presented.primary.module.clone();
    if let Some((source, path)) = sources.resolve(&primary) {
        let labels = presented
            .labels
            .iter()
            .filter(|label| label.span.module == primary)
            .map(|label| Label {
                span: label.span.range,
                text: label.message.as_str(),
                kind: if label.role == phalcom_semantic::PresentedLabelRole::Primary {
                    LabelKind::Primary
                } else {
                    LabelKind::Secondary(map_label_role(label.role))
                },
            })
            .collect::<Vec<_>>();
        snippets.push(SourceSnippet { file: path, source, labels });
    }

    let mut related_modules = presented
        .labels
        .iter()
        .filter(|label| label.span.module != primary)
        .map(|label| label.span.module.clone())
        .collect::<Vec<_>>();
    related_modules.sort_by(|left, right| {
        let left_path = sources.resolve(left).and_then(|(_, path)| path);
        let right_path = sources.resolve(right).and_then(|(_, path)| path);
        left_path.cmp(&right_path).then_with(|| left.cmp(right))
    });
    related_modules.dedup();
    let omitted = related_modules.len().saturating_sub(MAX_RELATED_SNIPPETS);
    related_modules.truncate(MAX_RELATED_SNIPPETS);
    for module in related_modules {
        let labels = presented.labels.iter().filter(|label| label.span.module == module).collect::<Vec<_>>();
        let Some((source, path)) = sources.resolve(&module) else {
            for label in labels {
                unresolved.push(format!(
                    "related [{}] byte {}: {} (source unavailable)",
                    module, label.span.range.start, label.message
                ));
            }
            continue;
        };
        let snippet_labels = labels
            .into_iter()
            .map(|label| Label {
                span: label.span.range,
                text: label.message.as_str(),
                kind: LabelKind::Secondary(map_label_role(label.role)),
            })
            .collect();
        snippets.push(SourceSnippet {
            file: path,
            source,
            labels: snippet_labels,
        });
    }
    (snippets, unresolved, omitted)
}

fn diagnostic_nodes<'a>(diagnostic: &SemanticDiagnostic, snapshot: &'a SemanticSnapshot) -> Vec<(ExplanationRef, &'a ExplanationNode)> {
    let mut result = Vec::new();
    for root in &diagnostic.explanations {
        let Some(arena) = snapshot.explanation_arena(&root.callable) else {
            continue;
        };
        for node in causal_trace(arena, root.explanation) {
            let reference = ExplanationRef::new(root.callable.clone(), node.id);
            if !result.iter().any(|(existing, _)| existing == &reference) {
                result.push((reference, node));
            }
        }
    }
    result
}

fn comparison_facts(diagnostic: &SemanticDiagnostic, nodes: &[(ExplanationRef, &ExplanationNode)], snapshot: &SemanticSnapshot) -> Vec<(String, String)> {
    let types = TypePresenter::new(snapshot.store.as_ref());
    let mut facts = Vec::<(String, String)>::new();
    let mut add = |label: &str, ty: String| {
        let fact = (label.to_string(), ty);
        if !facts.contains(&fact) {
            facts.push(fact);
        }
    };
    for (_, node) in nodes {
        match &node.step {
            ExplanationStep::TypeRequirement { expected, .. } => add("required", types.present_type(*expected)),
            ExplanationStep::TypeRelation { actual, expected, .. } | ExplanationStep::ArgumentCheck { actual, expected, .. } => {
                add(knowledge_label(actual), present_knowledge(actual, &types));
                add("required", types.present_type(*expected));
            }
            ExplanationStep::BindingContract { actual, contract, .. } => {
                add(knowledge_label(actual), present_knowledge(actual, &types));
                add("declared", types.present_type(*contract));
            }
            ExplanationStep::Declared { ty, .. } => add("declared", types.present_type(*ty)),
            ExplanationStep::ExpressionResult { knowledge, .. } | ExplanationStep::BindingRead { knowledge, .. } => {
                add(knowledge_label(knowledge), present_knowledge(knowledge, &types));
            }
            ExplanationStep::ReturnCheck { actual, expected } => {
                add(knowledge_label(actual), present_knowledge(actual, &types));
                if let Some(expected) = expected {
                    add("required", types.present_type(*expected));
                }
            }
            ExplanationStep::CallableReturn { ty, .. } => add("inferred", types.present_type(*ty)),
            _ => {}
        }
    }
    for guidance in &diagnostic.guidance {
        match guidance {
            DiagnosticGuidance::ChangeAnnotation { ty, .. } => add("proven", types.present_type(*ty)),
            DiagnosticGuidance::SupplyAssignableValue { expected } => add("required", types.present_type(*expected)),
            _ => {}
        }
    }
    facts
}

fn comparison_lines(diagnostic: &SemanticDiagnostic, nodes: &[(ExplanationRef, &ExplanationNode)], snapshot: &SemanticSnapshot) -> Vec<String> {
    comparison_facts(diagnostic, nodes, snapshot)
        .into_iter()
        .map(|(label, ty)| format!("{label:<10} {ty}"))
        .collect()
}

fn semantic_explanation_lines(diagnostic: &SemanticDiagnostic, presented: &[phalcom_semantic::PresentedLine], type_facts: &[(String, String)]) -> Vec<String> {
    if !presented.is_empty() {
        return presented.iter().map(|line| line.text.clone()).collect();
    }
    if diagnostic.code != phalcom_semantic::DiagnosticCode::BindingInitializerMismatch {
        return Vec::new();
    }
    let required = type_facts.iter().find(|(evidence, _)| evidence == "required").map(|(_, ty)| ty);
    let proven = type_facts.iter().find(|(evidence, _)| evidence == "proven").map(|(_, ty)| ty);
    match (proven, required) {
        (Some(proven), Some(required)) => vec![format!("initializer has type `{proven}`, while the declaration requires `{required}`")],
        _ => Vec::new(),
    }
}

fn inference_lines(nodes: &[(ExplanationRef, &ExplanationNode)], snapshot: &SemanticSnapshot) -> Vec<String> {
    let types = TypePresenter::new(snapshot.store.as_ref());
    let mut groups = BTreeMap::<usize, Vec<String>>::new();
    for (_, node) in nodes {
        match &node.step {
            ExplanationStep::GenericConstraint { parameter, origin, relation } => {
                let relation = match relation {
                    GenericConstraintRelation::Equal(ty) => format!("= {}", types.present_type(*ty)),
                    GenericConstraintRelation::SubtypeOf(ty) => format!("is a subtype of {}", types.present_type(*ty)),
                    GenericConstraintRelation::SupertypeOf(ty) => format!("is a supertype of {}", types.present_type(*ty)),
                    GenericConstraintRelation::AssignableTo(ty) => format!("is assignable to {}", types.present_type(*ty)),
                };
                let line = format!("{:?}: {relation}", origin);
                let group = groups.entry(parameter.index()).or_default();
                if !group.contains(&line) {
                    group.push(line);
                }
            }
            ExplanationStep::GenericSolution { parameter, ty, status } => {
                groups
                    .entry(parameter.index())
                    .or_default()
                    .push(format!("solution {:?} {}", status, types.present_type(*ty)));
            }
            ExplanationStep::GenericConflict { parameter, constraints } => {
                let key = parameter.map_or(usize::MAX, |parameter| parameter.index());
                groups.entry(key).or_default().push(format!("conflicting constraints ({})", constraints.len()));
            }
            _ => {}
        }
    }
    groups
        .into_iter()
        .flat_map(|(parameter, lines)| {
            let name = if parameter == usize::MAX {
                "generic parameters".to_string()
            } else {
                format!("T{parameter}")
            };
            std::iter::once(format!("inference for {name}:")).chain(lines.into_iter().map(|line| format!("  {line}")))
        })
        .collect()
}

fn call_shape_lines(nodes: &[(ExplanationRef, &ExplanationNode)]) -> Vec<String> {
    let mut lines = Vec::new();
    for (_, node) in nodes {
        let ExplanationStep::CallShape { failures, .. } = &node.step else { continue };
        for failure in failures.iter() {
            let line = match failure {
                CallShapeExplanation::MissingRequired { parameter_index, label } => match label {
                    Some(label) => format!("missing required parameter `{label}` (parameter {})", *parameter_index + 1),
                    None => format!("missing required parameter {}", *parameter_index + 1),
                },
                CallShapeExplanation::UnexpectedPositional { argument_index } => format!("unexpected positional argument {}", *argument_index + 1),
                CallShapeExplanation::UnknownLabel { label } => format!("unknown argument label `{label}`"),
                CallShapeExplanation::DuplicateLabel { label } => format!("argument label `{label}` is supplied more than once"),
                CallShapeExplanation::DuplicateParameter { parameter_index } => format!("parameter {} is bound more than once", parameter_index + 1),
            };
            if !lines.contains(&line) {
                lines.push(line);
            }
        }
    }
    lines
}

fn call_shape_json(nodes: &[(ExplanationRef, &ExplanationNode)]) -> Vec<Value> {
    let mut facts = Vec::new();
    for (_, node) in nodes {
        let ExplanationStep::CallShape { failures, .. } = &node.step else { continue };
        for failure in failures.iter() {
            let fact = match failure {
                CallShapeExplanation::MissingRequired { parameter_index, label } => json!({
                    "kind": "missing_required",
                    "parameter": *parameter_index + 1,
                    "label": label,
                }),
                CallShapeExplanation::UnexpectedPositional { argument_index } => json!({
                    "kind": "unexpected_positional",
                    "argument": *argument_index + 1,
                }),
                CallShapeExplanation::UnknownLabel { label } => json!({
                    "kind": "unknown_label",
                    "label": label,
                }),
                CallShapeExplanation::DuplicateLabel { label } => json!({
                    "kind": "duplicate_label",
                    "label": label,
                }),
                CallShapeExplanation::DuplicateParameter { parameter_index } => json!({
                    "kind": "duplicate_parameter",
                    "parameter": *parameter_index + 1,
                }),
            };
            if !facts.contains(&fact) {
                facts.push(fact);
            }
        }
    }
    facts
}

fn blocked_state_lines(nodes: &[(ExplanationRef, &ExplanationNode)]) -> Vec<String> {
    let mut lines = Vec::new();
    for (_, node) in nodes {
        let line = match &node.step {
            ExplanationStep::UnknownBoundary { reason, .. } => Some(format!("analysis status: unknown ({reason:?})")),
            ExplanationStep::DynamicBoundary { reason, .. } => Some(format!("analysis status: dynamic ({reason:?})")),
            ExplanationStep::InternalBlocked { reason } => Some(format!("analysis status: blocked ({reason:?})")),
            _ => None,
        };
        if let Some(line) = line
            && !lines.contains(&line)
        {
            lines.push(line);
        }
    }
    lines
}

fn comparison_json(diagnostic: &SemanticDiagnostic, nodes: &[(ExplanationRef, &ExplanationNode)], snapshot: &SemanticSnapshot) -> Vec<Value> {
    comparison_facts(diagnostic, nodes, snapshot)
        .into_iter()
        .map(|(evidence, ty)| json!({ "evidence": evidence, "type": ty }))
        .collect()
}

fn generic_json(nodes: &[(ExplanationRef, &ExplanationNode)], snapshot: &SemanticSnapshot) -> Vec<Value> {
    let types = TypePresenter::new(snapshot.store.as_ref());
    let mut facts = Vec::new();
    for (_, node) in nodes {
        let fact = match &node.step {
            ExplanationStep::GenericConstraint { parameter, origin, relation } => match relation {
                GenericConstraintRelation::Equal(ty) => {
                    json!({ "kind": "constraint", "parameter": parameter.index(), "origin": format!("{origin:?}"), "relation": "equal", "type": types.present_type(*ty) })
                }
                GenericConstraintRelation::SubtypeOf(ty) => {
                    json!({ "kind": "constraint", "parameter": parameter.index(), "origin": format!("{origin:?}"), "relation": "subtype_of", "type": types.present_type(*ty) })
                }
                GenericConstraintRelation::SupertypeOf(ty) => {
                    json!({ "kind": "constraint", "parameter": parameter.index(), "origin": format!("{origin:?}"), "relation": "supertype_of", "type": types.present_type(*ty) })
                }
                GenericConstraintRelation::AssignableTo(ty) => {
                    json!({ "kind": "constraint", "parameter": parameter.index(), "origin": format!("{origin:?}"), "relation": "assignable_to", "type": types.present_type(*ty) })
                }
            },
            ExplanationStep::GenericSolution { parameter, ty, status } => json!({
                "kind": "solution",
                "parameter": parameter.index(),
                "status": format!("{status:?}"),
                "type": types.present_type(*ty),
            }),
            ExplanationStep::GenericConflict { parameter, constraints } => json!({
                "kind": "conflict",
                "parameter": parameter.map(|parameter| parameter.index()),
                "constraint_count": constraints.len(),
            }),
            _ => continue,
        };
        if !facts.contains(&fact) {
            facts.push(fact);
        }
    }
    facts
}

fn present_knowledge(knowledge: &TypeKnowledge, types: &TypePresenter<'_>) -> String {
    match knowledge {
        TypeKnowledge::Known(evidence) => types.present_type(evidence.ty()),
        TypeKnowledge::Unknown(_) => "Unknown".into(),
        TypeKnowledge::Dynamic(_) => "Dynamic".into(),
    }
}

fn knowledge_label(knowledge: &TypeKnowledge) -> &'static str {
    match knowledge {
        TypeKnowledge::Known(evidence) if evidence.status() == EvidenceStatus::Established => "proven",
        TypeKnowledge::Known(_) => "assumed",
        TypeKnowledge::Unknown(_) => "unknown",
        TypeKnowledge::Dynamic(_) => "dynamic",
    }
}

fn map_label_role(role: phalcom_semantic::PresentedLabelRole) -> LabelRole {
    match role {
        phalcom_semantic::PresentedLabelRole::Primary => LabelRole::Supporting,
        phalcom_semantic::PresentedLabelRole::Required => LabelRole::Required,
        phalcom_semantic::PresentedLabelRole::Established => LabelRole::Established,
        phalcom_semantic::PresentedLabelRole::Supporting => LabelRole::Supporting,
    }
}

fn push_section(sections: &mut Vec<ReportSection>, kind: ReportSectionKind, lines: Vec<String>) {
    if !lines.is_empty() {
        sections.push(ReportSection { kind, lines });
    }
}

fn map_severity(severity: DiagnosticSeverity) -> Severity {
    match severity {
        DiagnosticSeverity::Error => Severity::Error,
        DiagnosticSeverity::Warning => Severity::Warning,
        DiagnosticSeverity::Information => Severity::Information,
        DiagnosticSeverity::Hint => Severity::Hint,
    }
}

fn severity_name(severity: DiagnosticSeverity) -> &'static str {
    match severity {
        DiagnosticSeverity::Error => "error",
        DiagnosticSeverity::Warning => "warning",
        DiagnosticSeverity::Information => "information",
        DiagnosticSeverity::Hint => "hint",
    }
}

fn json_range(source: Option<&str>, range: std::ops::Range<usize>) -> Value {
    match source {
        Some(source) => {
            let (start_line, start_column) = byte_offset_to_line_col(source, range.start);
            let (end_line, end_column) = byte_offset_to_line_col(source, range.end);
            json!({
                "start": { "line": start_line, "column": start_column },
                "end": { "line": end_line, "column": end_column },
            })
        }
        None => json!({ "start": { "byte": range.start }, "end": { "byte": range.end } }),
    }
}

fn byte_offset_to_line_col(source: &str, offset: usize) -> (usize, usize) {
    let mut end = offset.min(source.len());
    while !source.is_char_boundary(end) {
        end -= 1;
    }
    let mut line = 1;
    let mut column = 1;
    for ch in source[..end].chars() {
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    (line, column)
}
