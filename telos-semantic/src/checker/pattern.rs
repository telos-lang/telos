use std::collections::{BTreeMap, BTreeSet};
use telos_ast::ast::{Pattern, VariantPattern, VariantPatternMode};
use telos_ast::selector::{selector_from_exact_variant_pattern, selector_pattern_from_variant_pattern};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase, SelectorKind};

use crate::checker::context::CheckingContext;
use crate::enum_semantics::VariantShape;
use crate::identity::{BindingId, DeclarationId, VariantFamilyId};
use crate::match_semantics::{
    MapPatternMode, PatternBindingResolution, PatternResolution, PatternUsefulness, RecordRestResolution, ResolvedFieldPattern, ResolvedLiteralPattern,
    ResolvedMapEntryPattern, ResolvedMapKey, ResolvedMapPattern, ResolvedOrAlternative, ResolvedOrPattern, ResolvedRecordFieldPattern, ResolvedRecordPattern,
    ResolvedSequencePattern, ResolvedTupleLabeledEntry, ResolvedTuplePattern, ResolvedTuplePositionalEntry, ResolvedTypeTestPattern, ResolvedVariantCandidate,
    ResolvedVariantPattern, SequenceOwnerMask, SequenceRestResolution, TupleRestResolution, VariantSelectorConstraint,
};
use crate::types::annotation::TypeResolver;
use crate::types::denotation::ValueSemanticFact;
use crate::types::evidence::{EvidenceOrigin, TypeKnowledge};
use crate::types::id::{KindId, TypeId};
use crate::types::rigid::LocalType;
use crate::types::store::TypeData;

use crate::checker::coverage::CoverageSubject;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum BindingMode {
    Live,
    Detached,
    ForbidBindings,
}

impl BindingMode {
    fn detached(self) -> Self {
        match self {
            Self::ForbidBindings => Self::ForbidBindings,
            Self::Live | Self::Detached => Self::Detached,
        }
    }

    fn forbids_bindings(self) -> bool {
        matches!(self, Self::ForbidBindings)
    }
}

fn emit_matches_binding_not_allowed(ctx: &mut CheckingContext<'_>, message: impl Into<String>, range: SourceRange) {
    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        crate::diagnostic::DiagnosticCode::MatchesBindingNotAllowed,
        message.into(),
        range,
    ));
}

fn type_union_diagnostic(ctx: &CheckingContext<'_>, name: &str, name_range: SourceRange) -> crate::diagnostic::SemanticDiagnostic {
    crate::diagnostic::SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        crate::diagnostic::DiagnosticCode::PatternTypeUnionParens,
        format!("ambiguous type test followed by `| {name}`; use `is (... | {name})` for a union target or `is ... | is {name}` for an or-pattern"),
        name_range,
    )
}

/// Resolves a pattern in a binding-free `matches` / `not matches` predicate (`MATCH-I19`).
/// Contextual nullary variants and binding-free wildcards/rests are permitted; any binding
/// or shorthand pun emits `matches.binding-not-allowed`.
pub(crate) fn resolve_match_test_pattern(
    ctx: &mut CheckingContext<'_>,
    pattern: &Pattern,
    subject: &CoverageSubject,
) -> Result<PatternResolution, crate::diagnostic::SemanticDiagnostic> {
    // Check the whole disjunction before rejecting a binding in its first type test.
    // A wildcard recovery here would also manufacture an always-true predicate.
    if let Pattern::Or { alternatives, .. } = pattern {
        let mut saw_type_test = false;
        for alternative in alternatives {
            if saw_type_test
                && let Pattern::Name { name, range } = alternative
                && ctx.resolve_type_name(name).is_some()
                && try_resolve_contextual_singleton(ctx, name, *range, subject).is_none()
            {
                return Err(type_union_diagnostic(ctx, name, *range));
            }
            saw_type_test |= matches!(alternative, Pattern::TypeTest { .. });
        }
    }
    let mut bindings = Vec::new();
    Ok(resolve_pattern_with_mode(ctx, pattern, subject, &mut bindings, BindingMode::ForbidBindings))
}

/// Resolves an AST pattern against one canonical + query-local subject.
///
/// The returned semantic product contains canonical branch bindings. Candidate
/// and or-pattern alternatives are analyzed with detached temporary identities,
/// then joined and committed exactly once to the surrounding branch scope.
pub(crate) fn resolve_pattern(
    ctx: &mut CheckingContext<'_>,
    pattern: &Pattern,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
) -> PatternResolution {
    resolve_pattern_with_mode(ctx, pattern, subject, bindings, BindingMode::Live)
}

/// Check whether this declaration uses unified coverage-checked destructuring
/// (nominal products, proven-total OR patterns, or refutable-checked sites).
/// Detached bindings are committed only after the complete pattern is proven irrefutable.
pub(crate) fn resolve_declaration_product(
    ctx: &mut CheckingContext<'_>,
    pattern: &Pattern,
    knowledge: &TypeKnowledge,
    local_type: Option<LocalType>,
) -> Option<(PatternResolution, Vec<PatternBindingResolution>)> {
    let uses_unified_site = match pattern {
        Pattern::QualifiedProduct { .. } | Pattern::Or { .. } => true,
        Pattern::Tuple { .. } => knowledge.ty().is_some_and(|ty| {
            matches!(ctx.store.get(ty), crate::types::store::TypeData::Tuple(_))
                || ctx
                    .store
                    .nominal_origin_declaration(ty)
                    .and_then(|owner| ctx.data_info(&owner))
                    .is_some_and(|info| info.static_data.is_none())
        }),
        Pattern::Record { .. } => knowledge.ty().is_some_and(|ty| {
            matches!(ctx.store.get(ty), crate::types::store::TypeData::Record(_))
                || ctx
                    .store
                    .nominal_origin_declaration(ty)
                    .and_then(|owner| ctx.data_info(&owner))
                    .is_some_and(|info| info.static_data.is_none())
        }),
        Pattern::List { .. } => knowledge.ty().is_some_and(|ty| {
            // Fixed-extent `Vector<T, ConstInt(n)>` can be statically proven irrefutable via CoverageEngine.
            ctx.store
                .applied_nominal_static_parts(ty)
                .is_some_and(|(owner, args)| owner == ctx.core_ids.vector && args.get(1).copied().is_some_and(|a| ctx.store.int_argument_value(a).is_some()))
        }),
        Pattern::Variant(pattern) if pattern.owner.is_none() => ctx
            .resolve_type_name(&pattern.base)
            .and_then(|owner| ctx.data_info(&owner))
            .is_some_and(|info| info.static_data.is_none()),
        _ => false,
    };
    if !uses_unified_site {
        return None;
    }
    let invalid = |ctx: &mut CheckingContext<'_>| {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
            "declaration destructuring pattern must be statically irrefutable",
            pattern.range(),
        ));
    };
    let Some(ty) = knowledge.ty() else {
        invalid(ctx);
        return Some((PatternResolution::Wildcard, Vec::new()));
    };
    let subject = CoverageSubject::from_parts(ty, local_type.unwrap_or(LocalType::Canonical(ty)));
    let mut bindings = Vec::new();
    let resolution = resolve_pattern_with_mode(ctx, pattern, &subject, &mut bindings, BindingMode::Detached);
    fn declaration_blocked(pattern: &PatternResolution) -> bool {
        match pattern {
            PatternResolution::Product(product) => product.blocked.is_some() || product.fields.iter().any(|field| declaration_blocked(&field.child)),
            PatternResolution::Variant(variant) => {
                variant.blocked.is_some() || variant.candidates.iter().any(|c| c.fields.iter().any(|f| declaration_blocked(&f.child)))
            }
            PatternResolution::Or(or_pat) => or_pat.alternatives.iter().any(|a| declaration_blocked(&a.pattern)),
            PatternResolution::Tuple(tuple) => {
                tuple.positional.iter().any(|e| declaration_blocked(&e.child)) || tuple.labeled.iter().any(|e| declaration_blocked(&e.child))
            }
            PatternResolution::Record(rec) => rec.fields.iter().any(|f| declaration_blocked(&f.child)),
            PatternResolution::Sequence(seq) => {
                seq.blocked.is_some()
                    || seq.prefix.iter().any(declaration_blocked)
                    || matches!(seq.rest.as_ref(), Some(SequenceRestResolution::Capture { pattern, .. }) if declaration_blocked(pattern))
            },
            PatternResolution::TypeTest(tt) => tt.classification.is_err() || declaration_blocked(&tt.inner),
            _ => false,
        }
    }
    if declaration_blocked(&resolution) {
        invalid(ctx);
        return Some((PatternResolution::Wildcard, Vec::new()));
    }
    let mut engine = crate::checker::coverage::CoverageEngine::new(subject, ctx.control.clone());
    let coverage = coverage_pattern_for_resolution(engine.arena_mut(), &resolution);
    engine.commit_arm(coverage);
    if !matches!(
        engine.finalize_exhaustiveness(ctx.declarations, ctx.store, &ctx.hierarchy, &mut ctx.rigids, ctx.enum_table, ctx.data_table),
        crate::match_semantics::ExhaustivenessResult::Proven
    ) {
        invalid(ctx);
        return Some((PatternResolution::Wildcard, Vec::new()));
    }
    Some((resolution, bindings))
}

/// Resolves a pattern against a subject whose knowledge may be unavailable.
///
/// A known subject resolves exactly like [`resolve_pattern`]. An unknown or
/// dynamic subject has no established type to decompose: the pattern structure
/// is still resolved against the conservative `subject` so the pattern site
/// stays complete, but each binding it introduces is committed with the
/// subject's own epistemic reason instead of a fabricated decomposition fact.
/// Unknown and dynamic knowledge decompose to themselves, so every component
/// binding carries the same reason.
pub(crate) fn resolve_pattern_for_knowledge(
    ctx: &mut CheckingContext<'_>,
    pattern: &Pattern,
    subject: &CoverageSubject,
    knowledge: &TypeKnowledge,
    bindings: &mut Vec<PatternBindingResolution>,
) -> PatternResolution {
    if matches!(knowledge, TypeKnowledge::Known(_)) {
        return resolve_pattern(ctx, pattern, subject, bindings);
    }
    let mut detached = Vec::new();
    let mut resolution = resolve_pattern_with_mode(ctx, pattern, subject, &mut detached, BindingMode::Detached);
    let mut replacements = BTreeMap::new();
    for binding in detached {
        let live = declare_pattern_binding(ctx, &binding.name, binding.source, knowledge, BindingMode::Live);
        replacements.insert(binding.name.to_string(), (live, knowledge.clone()));
        bindings.push(PatternBindingResolution {
            binding: live,
            name: binding.name,
            knowledge: knowledge.clone(),
            local_type: None,
            source: binding.source,
        });
    }
    remap_pattern_bindings(&mut resolution, &replacements);
    resolution
}

/// Returns the coverage block an unavailable subject imposes on its pattern site.
///
/// Patterns checked against unknown or dynamic knowledge cannot be proven
/// impossible, redundant, or exhaustive; the reason is retained instead.
pub(crate) fn subject_knowledge_block(knowledge: &TypeKnowledge) -> Option<crate::types::outcome::BlockReason> {
    match knowledge {
        TypeKnowledge::Unknown(reason) => Some(crate::types::outcome::BlockReason::UnknownType(reason.clone())),
        TypeKnowledge::Dynamic(_) => Some(crate::types::outcome::BlockReason::ReflectionBoundary),
        TypeKnowledge::Known(_) => None,
    }
}

/// Element, owner-preserving `*rest`, and family mask for recognized sequence patterns (`List`, `Array`, `Vector`).
pub(crate) struct SequencePatternTyping {
    pub(crate) admitted_owners: SequenceOwnerMask,
    pub(crate) element_type: TypeId,
    pub(crate) rest_type: TypeId,
    pub(crate) impossible: bool,
    pub(crate) blocked: Option<crate::types::outcome::BlockReason>,
}

/// Computes owner-preserving element and `*rest` types for `List`, `Array`, and `Vector<T, N>`
/// patterns with fixed prefix length `prefix_len` (Ruling R6).
pub(crate) fn sequence_pattern_typing(ctx: &mut CheckingContext<'_>, subject: TypeId, prefix_len: usize) -> Option<SequencePatternTyping> {
    let members: Vec<TypeId> = match ctx.store.get(subject) {
        TypeData::Union(ms) => ms.to_vec(),
        _ => vec![subject],
    };
    let mut owner_bits = 0u8;
    let mut elem_types = Vec::new();
    let mut rest_types = Vec::new();
    let mut saw_any_member = false;
    let mut blocked = None;

    for member in members {
        let Some((declaration, arguments)) = ctx.store.applied_nominal_static_parts(member) else {
            continue;
        };
        if declaration == ctx.core_ids.list {
            let Some(element) = arguments.first().cloned().and_then(|a| a.as_type_id()) else {
                continue;
            };
            saw_any_member = true;
            owner_bits |= SequenceOwnerMask::LIST;
            elem_types.push(element);
            if let Some(list_origin) = ctx.core_type(&ctx.core_ids.list.clone())
                && let Ok(rest) = ctx.store.apply_type_form(list_origin, &[element])
            {
                rest_types.push(rest);
            }
        } else if declaration == ctx.core_ids.array {
            let Some(element) = arguments.first().cloned().and_then(|a| a.as_type_id()) else {
                continue;
            };
            saw_any_member = true;
            owner_bits |= SequenceOwnerMask::ARRAY;
            elem_types.push(element);
            if let Some(array_origin) = ctx.core_type(&ctx.core_ids.array.clone())
                && let Ok(rest) = ctx.store.apply_type_form(array_origin, &[element])
            {
                rest_types.push(rest);
            }
        } else if declaration == ctx.core_ids.vector {
            let Some(element) = arguments.first().cloned().and_then(|a| a.as_type_id()) else {
                continue;
            };
            saw_any_member = true;
            owner_bits |= SequenceOwnerMask::VECTOR;
            elem_types.push(element);
            if arguments.len() >= 2 {
                if let Some(extent) = ctx.store.int_argument_value(arguments[1]) {
                    let extent_big = extent.to_bigint();
                    let prefix_big = num_bigint::BigInt::from(prefix_len);
                    if extent_big >= prefix_big {
                        let rem = crate::scalar::StaticInt::new(extent_big - prefix_big);
                        let rem_arg = ctx.store.int_argument(rem);
                        if let Some(vector_origin) = ctx.core_type(&ctx.core_ids.vector.clone())
                            && let Ok(rest) = ctx
                                .store
                                .apply_static_form(vector_origin, &[crate::types::store::StaticArgument::Term(element), rem_arg])
                        {
                            rest_types.push(rest);
                        }
                    }
                } else if prefix_len == 0 {
                    rest_types.push(member);
                } else {
                    blocked.get_or_insert(crate::types::outcome::BlockReason::ReflectionBoundary);
                    rest_types.push(ctx.store.any());
                }
            } else {
                rest_types.push(member);
            }
        }
    }

    if !saw_any_member {
        return None;
    }
    let element_type = if elem_types.len() == 1 { elem_types[0] } else { ctx.store.union(&elem_types) };
    let impossible = rest_types.is_empty();
    let rest_type = if rest_types.is_empty() {
        ctx.store.never()
    } else if rest_types.len() == 1 {
        rest_types[0]
    } else {
        ctx.store.union(&rest_types)
    };
    Some(SequencePatternTyping {
        admitted_owners: SequenceOwnerMask(owner_bits),
        element_type,
        rest_type,
        impossible,
        blocked,
    })
}

/// Returns the element and owner-preserving `*rest` types a sequence pattern binds from `subject`.
pub(crate) fn sequence_pattern_types(ctx: &mut CheckingContext<'_>, subject: TypeId) -> Option<(TypeId, TypeId)> {
    let typing = sequence_pattern_typing(ctx, subject, 0)?;
    Some((typing.element_type, typing.rest_type))
}

fn resolve_pattern_with_mode(
    ctx: &mut CheckingContext<'_>,
    pattern: &Pattern,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    match pattern {
        Pattern::Wildcard { .. } => PatternResolution::Wildcard,
        Pattern::Bool { value, .. } => PatternResolution::Literal(ResolvedLiteralPattern::Bool(*value)),
        Pattern::Char { value, .. } => PatternResolution::Literal(ResolvedLiteralPattern::Char(*value)),
        Pattern::Int {
            digits,
            radix,
            negative,
            range,
        } => match parse_pattern_int(digits, *radix, *negative) {
            Some(value) => PatternResolution::Literal(ResolvedLiteralPattern::Int(value)),
            None => {
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
                    format!("invalid integer literal pattern `{digits}`"),
                    *range,
                ));
                PatternResolution::Wildcard
            }
        },
        Pattern::String { value, .. } => PatternResolution::Literal(ResolvedLiteralPattern::String(value.clone().into_boxed_str())),
        Pattern::Symbol { value, .. } => PatternResolution::Literal(ResolvedLiteralPattern::Symbol(value.clone().into_boxed_str())),
        Pattern::Selector { spec, range } => resolve_selector_pattern(ctx, spec, *range, subject),
        Pattern::Range {
            lower,
            upper,
            inclusive,
            range,
            ..
        } => resolve_range_pattern(ctx, lower.as_ref(), upper.as_ref(), *inclusive, *range),
        Pattern::Name { name, range } => {
            if let Some(var_res) = try_resolve_contextual_singleton(ctx, name, *range, subject) {
                PatternResolution::Variant(var_res)
            } else {
                bind_name_pattern(ctx, name, *range, subject, bindings, binding_mode)
            }
        }
        Pattern::TypeTest { inner, target, range, .. } => resolve_type_test_pattern(ctx, inner, target, *range, subject, bindings, binding_mode),
        Pattern::Variant(variant_pat) => {
            if let Some(product) = resolve_named_product(ctx, variant_pat, subject, bindings, binding_mode) {
                product
            } else {
                PatternResolution::Variant(resolve_variant_pattern(ctx, variant_pat, subject, bindings, binding_mode))
            }
        }
        Pattern::QualifiedProduct { target, shape, range } => resolve_explicit_product(ctx, target, shape, *range, subject, bindings, binding_mode),
        Pattern::Or { alternatives, range } => {
            let mut resolved_alternatives = Vec::with_capacity(alternatives.len());
            let mut alternative_bindings = Vec::with_capacity(alternatives.len());
            let mut syntactic_binding_sets = Vec::with_capacity(alternatives.len());
            let mut saw_type_test = false;
            let mut saw_type_union_parens = false;

            for alternative in alternatives {
                let mut local_bindings = Vec::new();
                let resolution = if saw_type_test
                    && let Pattern::Name { name, range: name_range } = alternative
                    && try_resolve_contextual_singleton(ctx, name, *name_range, subject).is_none()
                    && ctx.resolve_type_name(name).is_some()
                {
                    ctx.emit_diagnostic(type_union_diagnostic(ctx, name, *name_range));
                    saw_type_union_parens = true;
                    PatternResolution::Wildcard
                } else {
                    resolve_pattern_with_mode(ctx, alternative, subject, &mut local_bindings, binding_mode.detached())
                };
                if matches!(alternative, Pattern::TypeTest { .. }) || matches!(resolution, PatternResolution::TypeTest(_)) {
                    saw_type_test = true;
                }
                let mut syntactic_names = BTreeSet::new();
                collect_syntactic_or_bindings(alternative, &resolution, &mut syntactic_names);
                syntactic_binding_sets.push(syntactic_names);
                resolved_alternatives.push(resolution);
                alternative_bindings.push(local_bindings);
            }

            let syntactic_coherent = syntactic_binding_sets
                .first()
                .is_none_or(|first| syntactic_binding_sets.iter().all(|set| set == first));
            let replacements = if saw_type_union_parens || binding_mode.forbids_bindings() {
                BTreeMap::new()
            } else if !syntactic_coherent {
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::MatchPatternOrBindingMismatch,
                    "or-pattern alternatives must introduce the same binding names",
                    *range,
                ));
                BTreeMap::new()
            } else {
                let reachable_bindings: Vec<Vec<PatternBindingResolution>> = alternative_bindings.iter().filter(|alt| !alt.is_empty()).cloned().collect();
                let bindings_to_commit = if reachable_bindings.is_empty() {
                    &alternative_bindings[..]
                } else {
                    &reachable_bindings[..]
                };
                commit_shared_bindings(
                    ctx,
                    bindings_to_commit,
                    bindings,
                    *range,
                    binding_mode,
                    crate::diagnostic::DiagnosticCode::MatchPatternOrBindingMismatch,
                    "or-pattern alternatives must introduce the same binding names",
                )
            };
            for resolution in &mut resolved_alternatives {
                remap_pattern_bindings(resolution, &replacements);
            }

            PatternResolution::Or(ResolvedOrPattern {
                alternatives: resolved_alternatives
                    .into_iter()
                    .map(|pattern| ResolvedOrAlternative {
                        pattern,
                        usefulness: PatternUsefulness::Useful,
                    })
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
            })
        }
        Pattern::Tuple {
            positionals,
            labeled,
            positional_rest,
            labeled_rest,
            complete_rest,
            range,
        } => {
            use crate::data_semantics::DataProjectionCoordinate;
            let mut coordinates = positionals
                .iter()
                .enumerate()
                .map(|(ordinal, pattern)| (DataProjectionCoordinate::Positional(ordinal), pattern))
                .collect::<Vec<_>>();
            coordinates.extend(
                labeled
                    .iter()
                    .map(|entry| (DataProjectionCoordinate::Labeled(entry.label.clone().into_boxed_str()), &entry.pattern)),
            );
            let is_nominal_tuple = ctx
                .store
                .applied_nominal_static_parts(subject.canonical)
                .and_then(|(owner, _)| ctx.data_info(&owner))
                .is_some_and(|info| info.static_data.is_none() && info.shape == crate::data_semantics::DataShape::Tuple);
            let has_capture_rest = [positional_rest, labeled_rest, complete_rest]
                .into_iter()
                .any(|r| matches!(r, Some(telos_ast::ast::TuplePatternRest::Capture { .. })));
            if is_nominal_tuple && has_capture_rest {
                let owner = ctx.store.applied_nominal_static_parts(subject.canonical).unwrap().0;
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::PatternNominalBindingRest,
                    "binding rest (`*`/`**`/`***`) is not allowed on nominal data products; use `...` to discard unmatched visible components",
                    *range,
                ));
                return PatternResolution::Product(crate::match_semantics::ResolvedProductPattern {
                    owner,
                    ty: subject.canonical,
                    membership: None,
                    fields: Box::new([]),
                    has_rest: false,
                    blocked: Some(crate::types::outcome::BlockReason::ReflectionBoundary),
                });
            }
            let complete = positional_rest.is_none() && labeled_rest.is_none() && complete_rest.is_none();
            if is_nominal_tuple
                && let Some(product) = resolve_contextual_product(
                    ctx,
                    subject,
                    &coordinates,
                    *range,
                    crate::data_semantics::DataShape::Tuple,
                    complete,
                    bindings,
                    binding_mode,
                )
            {
                return product;
            }
            let mut seen_labels = BTreeSet::new();
            for entry in labeled {
                if !seen_labels.insert(entry.label.as_str()) {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::PatternDuplicateKey,
                        format!("duplicate tuple label `{}` in pattern", entry.label),
                        entry.range,
                    ));
                }
            }
            let fallback_ty = ctx.store.any();
            let tuple_data = match ctx.store.get(subject.canonical).clone() {
                TypeData::Tuple(t) => Some(t),
                TypeData::Unit => Some(crate::types::store::TupleType {
                    elements: Box::new([]),
                    positional_remainder: crate::types::store::AnonymousTupleRemainder::None,
                    labeled_remainder: crate::types::store::AnonymousTupleRemainder::None,
                }),
                _ => None,
            };
            let mut positional_res = Vec::with_capacity(positionals.len());
            for (index, child) in positionals.iter().enumerate() {
                let (physical_index, elem_ty, elem_local_ty) =
                    tuple_positional_component(ctx.store, &subject.local, subject.canonical, index).unwrap_or_else(|| {
                        let ty = match tuple_data.as_ref().map(|t| t.positional_remainder) {
                            Some(crate::types::store::AnonymousTupleRemainder::Typed(t)) => t,
                            _ => fallback_ty,
                        };
                        (None, ty, LocalType::Canonical(ty))
                    });
                let elem_subject = CoverageSubject::from_parts(elem_ty, elem_local_ty);
                let elem_res = resolve_pattern_with_mode(ctx, child, &elem_subject, bindings, binding_mode);
                positional_res.push(ResolvedTuplePositionalEntry {
                    index,
                    component_index: physical_index,
                    child: elem_res,
                });
            }
            let mut labeled_res = Vec::with_capacity(labeled.len());
            for (labeled_index, entry) in labeled.iter().enumerate() {
                let (physical_index, elem_ty, elem_local_ty) = tuple_labeled_component(ctx.store, &subject.local, subject.canonical, &entry.label)
                    .unwrap_or_else(|| {
                        let ty = match tuple_data.as_ref().map(|t| t.labeled_remainder) {
                            Some(crate::types::store::AnonymousTupleRemainder::Typed(t)) => t,
                            _ => fallback_ty,
                        };
                        (None, ty, LocalType::Canonical(ty))
                    });
                let elem_subject = CoverageSubject::from_parts(elem_ty, elem_local_ty);
                let elem_res = if entry.punned && binding_mode.forbids_bindings() {
                    emit_matches_binding_not_allowed(
                        ctx,
                        format!("binding pun `(_: {})` is not allowed in `matches`; use `{}: _`", entry.label, entry.label),
                        entry.range,
                    );
                    PatternResolution::Wildcard
                } else {
                    resolve_pattern_with_mode(ctx, &entry.pattern, &elem_subject, bindings, binding_mode)
                };
                labeled_res.push(ResolvedTupleLabeledEntry {
                    labeled_index,
                    label: entry.label.clone().into_boxed_str(),
                    component_index: physical_index,
                    child: elem_res,
                });
            }
            let make_pos_rest_ty = |store: &mut crate::types::store::TypeStore| -> TypeId {
                match &tuple_data {
                    Some(t) => {
                        let rem: Box<[_]> = t.elements.iter().filter(|e| e.label.is_none()).skip(positionals.len()).cloned().collect();
                        store.open_tuple(rem, t.positional_remainder, crate::types::store::AnonymousTupleRemainder::None)
                    }
                    None => store.open_tuple(
                        Box::new([]),
                        crate::types::store::AnonymousTupleRemainder::Unconstrained,
                        crate::types::store::AnonymousTupleRemainder::None,
                    ),
                }
            };
            let make_lab_rest_ty = |store: &mut crate::types::store::TypeStore| -> TypeId {
                match &tuple_data {
                    Some(t) => {
                        let rem: Box<[_]> = t.elements.iter().filter(|e| e.label.is_some()).skip(labeled.len()).cloned().collect();
                        store.open_tuple(rem, crate::types::store::AnonymousTupleRemainder::None, t.labeled_remainder)
                    }
                    None => store.open_tuple(
                        Box::new([]),
                        crate::types::store::AnonymousTupleRemainder::None,
                        crate::types::store::AnonymousTupleRemainder::Unconstrained,
                    ),
                }
            };
            let make_all_rest_ty = |store: &mut crate::types::store::TypeStore| -> TypeId {
                match &tuple_data {
                    Some(t) => {
                        let mut rem: Vec<_> = t.elements.iter().filter(|e| e.label.is_none()).skip(positionals.len()).cloned().collect();
                        rem.extend(t.elements.iter().filter(|e| e.label.is_some()).skip(labeled.len()).cloned());
                        store.open_tuple(rem.into_boxed_slice(), t.positional_remainder, t.labeled_remainder)
                    }
                    None => store.open_tuple(
                        Box::new([]),
                        crate::types::store::AnonymousTupleRemainder::Unconstrained,
                        crate::types::store::AnonymousTupleRemainder::Unconstrained,
                    ),
                }
            };
            let pos_rest_res = positional_rest.as_ref().map(|r| match r {
                telos_ast::ast::TuplePatternRest::Discard { .. } => TupleRestResolution::Discard,
                telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. } => {
                    let rem_ty = make_pos_rest_ty(ctx.store);
                    let rest_subject = CoverageSubject::canonical(rem_ty);
                    TupleRestResolution::Capture {
                        remainder_type: TypeKnowledge::established(rem_ty, EvidenceOrigin::PatternDecomposition),
                        pattern: Box::new(resolve_pattern_with_mode(ctx, rest_pat, &rest_subject, bindings, binding_mode)),
                    }
                }
            });
            let lab_rest_res = labeled_rest.as_ref().map(|r| match r {
                telos_ast::ast::TuplePatternRest::Discard { .. } => TupleRestResolution::Discard,
                telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. } => {
                    let rem_ty = make_lab_rest_ty(ctx.store);
                    let rest_subject = CoverageSubject::canonical(rem_ty);
                    TupleRestResolution::Capture {
                        remainder_type: TypeKnowledge::established(rem_ty, EvidenceOrigin::PatternDecomposition),
                        pattern: Box::new(resolve_pattern_with_mode(ctx, rest_pat, &rest_subject, bindings, binding_mode)),
                    }
                }
            });
            let all_rest_res = complete_rest.as_ref().map(|r| match r {
                telos_ast::ast::TuplePatternRest::Discard { .. } => TupleRestResolution::Discard,
                telos_ast::ast::TuplePatternRest::Capture { pattern: rest_pat, .. } => {
                    let rem_ty = make_all_rest_ty(ctx.store);
                    let rest_subject = CoverageSubject::canonical(rem_ty);
                    TupleRestResolution::Capture {
                        remainder_type: TypeKnowledge::established(rem_ty, EvidenceOrigin::PatternDecomposition),
                        pattern: Box::new(resolve_pattern_with_mode(ctx, rest_pat, &rest_subject, bindings, binding_mode)),
                    }
                }
            });
            PatternResolution::Tuple(ResolvedTuplePattern {
                positional: positional_res.into_boxed_slice(),
                positional_rest: pos_rest_res,
                labeled: labeled_res.into_boxed_slice(),
                labeled_rest: lab_rest_res,
                complete_rest: all_rest_res,
            })
        }
        Pattern::List { elements, rest, .. } => {
            let sequence_typing = sequence_pattern_typing(ctx, subject.canonical, elements.len());
            let elem_ty = sequence_typing.as_ref().map(|t| t.element_type).unwrap_or_else(|| ctx.store.any());
            let admitted_owners = sequence_typing.as_ref().map_or(SequenceOwnerMask::ALL, |t| t.admitted_owners);
            let impossible = sequence_typing.as_ref().is_some_and(|t| t.impossible);
            let blocked = sequence_typing.as_ref().and_then(|t| t.blocked.clone());
            let elem_local_ty = match &subject.local {
                LocalType::Applied { arguments, .. } if !arguments.is_empty() => Some(arguments[0].clone()),
                _ => None,
            };
            let mut prefix_res = Vec::with_capacity(elements.len());
            for elem in elements {
                let elem_subject = CoverageSubject::from_parts(elem_ty, elem_local_ty.clone().unwrap_or(LocalType::Canonical(elem_ty)));
                let elem_res = resolve_pattern_with_mode(ctx, elem, &elem_subject, bindings, binding_mode);
                prefix_res.push(elem_res);
            }
            let rest_res = rest.as_ref().map(|rest_kind| {
                let rest_subject = match sequence_typing.as_ref() {
                    Some(t) => CoverageSubject::from_parts(t.rest_type, LocalType::Canonical(t.rest_type)),
                    None => subject.clone(),
                };
                match rest_kind {
                    telos_ast::ast::SequencePatternRest::Discard { .. } => SequenceRestResolution::Discard,
                    telos_ast::ast::SequencePatternRest::Capture { pattern: rest_pattern, .. } => SequenceRestResolution::Capture {
                        remainder_type: TypeKnowledge::established(rest_subject.canonical, EvidenceOrigin::PatternDecomposition),
                        pattern: Box::new(resolve_pattern_with_mode(ctx, rest_pattern, &rest_subject, bindings, binding_mode)),
                    },
                }
            });

            PatternResolution::Sequence(ResolvedSequencePattern {
                admitted_owners,
                prefix: prefix_res.into_boxed_slice(),
                rest: rest_res,
                impossible,
                blocked,
            })
        }
        Pattern::Record { entries, rest, range } => {
            use crate::data_semantics::DataProjectionCoordinate;
            let is_nominal_record = ctx
                .store
                .applied_nominal_static_parts(subject.canonical)
                .and_then(|(owner, _)| ctx.data_info(&owner))
                .is_some_and(|info| info.static_data.is_none() && info.shape == crate::data_semantics::DataShape::Record);
            if is_nominal_record {
                if matches!(rest, Some(telos_ast::ast::RecordPatternRest::Capture { .. })) {
                    let owner = ctx.store.applied_nominal_static_parts(subject.canonical).unwrap().0;
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::PatternNominalBindingRest,
                        "binding rest (`**rest`) is not allowed on nominal data products; use `...` to discard unmatched visible components",
                        *range,
                    ));
                    return PatternResolution::Product(crate::match_semantics::ResolvedProductPattern {
                        owner,
                        ty: subject.canonical,
                        membership: None,
                        fields: Box::new([]),
                        has_rest: false,
                        blocked: Some(crate::types::outcome::BlockReason::ReflectionBoundary),
                    });
                }
                let coordinates = entries
                    .iter()
                    .filter_map(|entry| {
                        let key = resolve_record_key_syntax(ctx, &entry.key, entry.range)?;
                        Some((DataProjectionCoordinate::Key(key), &entry.pattern))
                    })
                    .collect::<Vec<_>>();
                if coordinates.len() == entries.len()
                    && let Some(product) = resolve_contextual_product(
                        ctx,
                        subject,
                        &coordinates,
                        *range,
                        crate::data_semantics::DataShape::Record,
                        rest.is_none(),
                        bindings,
                        binding_mode,
                    )
                {
                    return product;
                }
            }
            resolve_record_pattern(ctx, entries, rest.as_ref(), *range, subject, bindings, binding_mode)
        }
        Pattern::Map { entries, rest_range, range } => resolve_map_pattern(ctx, entries, *rest_range, *range, subject, bindings, binding_mode),
    }
}

fn collect_ast_binding_names(pattern: &Pattern, out: &mut BTreeSet<String>) {
    match pattern {
        Pattern::Wildcard { .. }
        | Pattern::Bool { .. }
        | Pattern::Char { .. }
        | Pattern::Int { .. }
        | Pattern::String { .. }
        | Pattern::Symbol { .. }
        | Pattern::Selector { .. }
        | Pattern::Range { .. } => {}
        Pattern::Name { name, .. } => {
            if name != "_" {
                out.insert(name.clone());
            }
        }
        Pattern::TypeTest { inner, .. } => collect_ast_binding_names(inner, out),
        Pattern::Variant(v) => match &v.mode {
            VariantPatternMode::Singleton | VariantPatternMode::WholeFamily { .. } => {}
            VariantPatternMode::ExactCall { arguments } => {
                for arg in arguments {
                    collect_ast_binding_names(&arg.pattern, out);
                }
            }
            VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
                for arg in prefix.iter().chain(suffix.iter()) {
                    collect_ast_binding_names(&arg.pattern, out);
                }
            }
        },
        Pattern::QualifiedProduct { shape, .. } => collect_ast_binding_names(shape, out),
        Pattern::Or { alternatives, .. } => {
            for alt in alternatives {
                collect_ast_binding_names(alt, out);
            }
        }
        Pattern::Tuple {
            positionals,
            labeled,
            positional_rest,
            labeled_rest,
            complete_rest,
            ..
        } => {
            for p in positionals {
                collect_ast_binding_names(p, out);
            }
            for e in labeled {
                collect_ast_binding_names(&e.pattern, out);
            }
            for rest in [positional_rest, labeled_rest, complete_rest].into_iter().flatten() {
                if let telos_ast::ast::TuplePatternRest::Capture { pattern, .. } = rest {
                    collect_ast_binding_names(pattern, out);
                }
            }
        }
        Pattern::List { elements, rest, .. } => {
            for e in elements {
                collect_ast_binding_names(e, out);
            }
            if let Some(telos_ast::ast::SequencePatternRest::Capture { pattern, .. }) = rest {
                collect_ast_binding_names(pattern, out);
            }
        }
        Pattern::Record { entries, rest, .. } => {
            for e in entries {
                collect_ast_binding_names(&e.pattern, out);
            }
            if let Some(telos_ast::ast::RecordPatternRest::Capture { pattern, .. }) = rest {
                collect_ast_binding_names(pattern, out);
            }
        }
        Pattern::Map { entries, .. } => {
            for e in entries {
                collect_ast_binding_names(&e.pattern, out);
            }
        }
    }
}

fn collect_syntactic_or_bindings(pattern: &Pattern, resolution: &PatternResolution, out: &mut BTreeSet<String>) {
    match (pattern, resolution) {
        (Pattern::Name { .. }, PatternResolution::Variant(_)) => {}
        (Pattern::Name { name, .. }, _) => {
            if name != "_" {
                out.insert(name.clone());
            }
        }
        (Pattern::Or { alternatives, .. }, PatternResolution::Or(res_or)) if alternatives.len() == res_or.alternatives.len() => {
            for (alt, res_alt) in alternatives.iter().zip(res_or.alternatives.iter()) {
                collect_syntactic_or_bindings(alt, &res_alt.pattern, out);
            }
        }
        (Pattern::Variant(v), PatternResolution::Variant(rv)) if !rv.candidates.is_empty() => {
            let mut visited = false;
            if let Some(cand) = rv.candidates.first() {
                match &v.mode {
                    VariantPatternMode::Singleton | VariantPatternMode::WholeFamily { .. } => {
                        visited = true;
                    }
                    VariantPatternMode::ExactCall { arguments } if arguments.len() == cand.fields.len() => {
                        for (arg, field) in arguments.iter().zip(cand.fields.iter()) {
                            collect_syntactic_or_bindings(&arg.pattern, &field.child, out);
                        }
                        visited = true;
                    }
                    _ => {}
                }
            }
            if !visited {
                collect_ast_binding_names(pattern, out);
            }
        }
        _ => collect_ast_binding_names(pattern, out),
    }
}

fn parse_pattern_int(digits: &str, radix: u32, negative: bool) -> Option<crate::scalar::StaticInt> {
    let cleaned = digits.replace('_', "");
    let value = num_bigint::BigInt::parse_bytes(cleaned.as_bytes(), radix)?;
    let signed = if negative { -value } else { value };
    Some(crate::scalar::StaticInt::new(signed))
}

fn resolve_range_pattern(
    ctx: &mut CheckingContext<'_>,
    lower: Option<&telos_ast::ast::PatternRangeEndpoint>,
    upper: Option<&telos_ast::ast::PatternRangeEndpoint>,
    inclusive: bool,
    range: SourceRange,
) -> PatternResolution {
    use crate::checker::coverage::intervals::{CharInterval, IntInterval};
    use crate::diagnostic::{DiagnosticCode, SemanticDiagnostic};
    use crate::match_semantics::ResolvedRangePattern;
    use telos_ast::ast::PatternRangeEndpoint;

    match (lower, upper) {
        (Some(PatternRangeEndpoint::Int { .. }) | None, Some(PatternRangeEndpoint::Int { .. }) | None) if lower.is_some() || upper.is_some() => {
            let lo = match lower {
                Some(PatternRangeEndpoint::Int {
                    digits,
                    radix,
                    negative,
                    range: ep_range,
                }) => match parse_pattern_int(digits, *radix, *negative) {
                    Some(v) => Some(v),
                    None => {
                        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::MatchPatternUnresolved,
                            format!("invalid integer range bound `{digits}`"),
                            *ep_range,
                        ));
                        return PatternResolution::Wildcard;
                    }
                },
                None => None,
                Some(PatternRangeEndpoint::Char { .. }) => unreachable!(),
            };
            let hi = match upper {
                Some(PatternRangeEndpoint::Int {
                    digits,
                    radix,
                    negative,
                    range: ep_range,
                }) => match parse_pattern_int(digits, *radix, *negative) {
                    Some(v) => Some(v),
                    None => {
                        ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                            ctx.current_module.clone(),
                            DiagnosticCode::MatchPatternUnresolved,
                            format!("invalid integer range bound `{digits}`"),
                            *ep_range,
                        ));
                        return PatternResolution::Wildcard;
                    }
                },
                None => None,
                Some(PatternRangeEndpoint::Char { .. }) => unreachable!(),
            };
            let lo_big = lo.as_ref().map(|v| v.to_bigint());
            let hi_big = hi.as_ref().map(|v| v.to_bigint());
            let Some(interval) = IntInterval::from_bounds(lo_big, hi_big, inclusive) else {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::PatternEmptyRange,
                    "empty integer range pattern cannot match any value",
                    range,
                ));
                return PatternResolution::Wildcard;
            };
            if let (crate::checker::coverage::intervals::IntLower::Included(l), crate::checker::coverage::intervals::IntUpper::Included(h)) =
                (&interval.lo, &interval.hi)
                && l == h
            {
                ctx.emit_diagnostic(SemanticDiagnostic::warning_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::PatternSingletonRange,
                    format!("singleton range pattern matches only `{l}`; prefer exact literal `{l}`"),
                    range,
                ));
            }
            PatternResolution::Range(ResolvedRangePattern::Int { start: lo, end: hi, inclusive })
        }
        (Some(PatternRangeEndpoint::Char { .. }) | None, Some(PatternRangeEndpoint::Char { .. }) | None) if lower.is_some() || upper.is_some() => {
            let lo = lower.and_then(|ep| match ep {
                PatternRangeEndpoint::Char { value, .. } => Some(*value),
                _ => None,
            });
            let hi = upper.and_then(|ep| match ep {
                PatternRangeEndpoint::Char { value, .. } => Some(*value),
                _ => None,
            });
            let Some(interval) = CharInterval::from_bounds(lo, hi, inclusive) else {
                ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    DiagnosticCode::PatternEmptyRange,
                    "empty character range pattern cannot match any value",
                    range,
                ));
                return PatternResolution::Wildcard;
            };
            if interval.lo_ord == interval.hi_ord {
                if let Some(ch) = crate::checker::coverage::intervals::ord_to_scalar(interval.lo_ord) {
                    ctx.emit_diagnostic(SemanticDiagnostic::warning_in(
                        ctx.current_module.clone(),
                        DiagnosticCode::PatternSingletonRange,
                        format!("singleton range pattern matches only `{ch:?}`; prefer exact character literal"),
                        range,
                    ));
                }
            }
            PatternResolution::Range(ResolvedRangePattern::Char { start: lo, end: hi, inclusive })
        }
        _ => {
            ctx.emit_diagnostic(SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                DiagnosticCode::PatternRangeDomainMismatch,
                "range pattern endpoints must share the same discrete domain (`Int` or `Char`)",
                range,
            ));
            PatternResolution::Wildcard
        }
    }
}

fn tuple_component_by_index(
    store: &crate::types::store::TypeStore,
    local: &LocalType,
    canonical: TypeId,
    element_index: usize,
) -> Option<(Option<usize>, TypeId, LocalType)> {
    let TypeData::Tuple(tuple) = store.get(canonical) else {
        return None;
    };
    let element = tuple.elements.get(element_index)?;
    let local_type = match local {
        LocalType::Tuple(elements) => elements.get(element_index).map(|element| element.ty.clone()),
        _ => None,
    }
    .unwrap_or(LocalType::Canonical(element.ty));
    Some((Some(element_index), element.ty, local_type))
}

fn tuple_positional_component(
    store: &crate::types::store::TypeStore,
    local: &LocalType,
    canonical: TypeId,
    index: usize,
) -> Option<(Option<usize>, TypeId, LocalType)> {
    let element_index = tuple_positional_component_index(store, canonical, index)?;
    tuple_component_by_index(store, local, canonical, element_index)
}

fn tuple_labeled_component(
    store: &crate::types::store::TypeStore,
    local: &LocalType,
    canonical: TypeId,
    label: &str,
) -> Option<(Option<usize>, TypeId, LocalType)> {
    let element_index = tuple_labeled_component_index(store, canonical, label)?;
    tuple_component_by_index(store, local, canonical, element_index)
}

pub(crate) fn tuple_positional_component_index(store: &crate::types::store::TypeStore, canonical: TypeId, index: usize) -> Option<usize> {
    let TypeData::Tuple(tuple) = store.get(canonical) else {
        return None;
    };
    tuple
        .elements
        .iter()
        .enumerate()
        .filter(|(_, element)| element.label.is_none())
        .nth(index)
        .map(|(idx, _)| idx)
}

pub(crate) fn tuple_labeled_component_index(store: &crate::types::store::TypeStore, canonical: TypeId, label: &str) -> Option<usize> {
    let TypeData::Tuple(tuple) = store.get(canonical) else {
        return None;
    };
    tuple.elements.iter().position(|element| element.label.as_deref() == Some(label))
}

/// Resolve a qualified product target as a type, independently of construction.
fn resolve_explicit_product(
    ctx: &mut CheckingContext<'_>,
    target: &telos_ast::ast::TypeAnnotation,
    shape: &Pattern,
    range: SourceRange,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    use crate::data_semantics::{DataProjectionCoordinate as C, DataShape};
    use crate::types::outcome::RelationOutcome;
    let owner = target
        .origin_symbol_ref()
        .and_then(|symbol| ctx.resolve_type_name_with_path(&symbol.root, &symbol.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>()));
    let ty = if matches!(target.expr, telos_ast::ast::TypeAnnotationExpr::Reference(_))
        && owner
            .as_ref()
            .is_some_and(|owner| ctx.store.nominal_origin_declaration(subject.canonical) == Some(owner))
    {
        Some(subject.canonical)
    } else {
        let resolver = ctx.resolver.clone();
        ctx.resolve_type_annotation(&resolver, target).0.ty()
    };
    let result = ty.and_then(|ty| {
        let target_subject = CoverageSubject::canonical(ty);
        let (topology, entries, complete) = match shape {
            Pattern::Tuple {
                positionals,
                labeled,
                positional_rest,
                labeled_rest,
                complete_rest,
                ..
            } => {
                if [positional_rest, labeled_rest, complete_rest]
                    .into_iter()
                    .any(|r| matches!(r, Some(telos_ast::ast::TuplePatternRest::Capture { .. })))
                {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::PatternNominalBindingRest,
                        "binding rest (`*`/`**`/`***`) is not allowed on nominal data products; use `...` to discard unmatched visible components",
                        range,
                    ));
                    return None;
                }
                let mut entries = positionals
                    .iter()
                    .enumerate()
                    .map(|(ordinal, pattern)| (C::Positional(ordinal), pattern))
                    .collect::<Vec<_>>();
                entries.extend(labeled.iter().map(|entry| (C::Labeled(entry.label.clone().into_boxed_str()), &entry.pattern)));
                let complete = positional_rest.is_none() && labeled_rest.is_none() && complete_rest.is_none();
                (DataShape::Tuple, entries, complete)
            }
            Pattern::Record { entries, rest, .. } => {
                if matches!(rest, Some(telos_ast::ast::RecordPatternRest::Capture { .. })) {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::PatternNominalBindingRest,
                        "binding rest (`**rest`) is not allowed on nominal data products; use `...` to discard unmatched visible components",
                        range,
                    ));
                    return None;
                }
                let mut resolved_entries = Vec::with_capacity(entries.len());
                for entry in entries {
                    let key = resolve_record_key_syntax(ctx, &entry.key, entry.range)?;
                    resolved_entries.push((C::Key(key), &entry.pattern));
                }
                (DataShape::Record, resolved_entries, rest.is_none())
            }
            _ => return None,
        };
        let mut resolved = resolve_contextual_product(ctx, &target_subject, &entries, range, topology, complete, bindings, binding_mode)?;
        let already_subtype = matches!(
            ctx.control.relation(|budget, cancellation| {
                crate::types::relation::check_subtype_bounded(ctx.store, &ctx.hierarchy, subject.canonical, ty, budget, cancellation)
            }),
            RelationOutcome::Proven { .. }
        );
        if !already_subtype {
            let outcome = crate::checker::type_test::classify_pattern_type_test_for_type(ctx, Some(subject.canonical), ty, range);
            if let PatternResolution::Product(ref mut product) = resolved {
                match outcome {
                    crate::checker::type_test::PatternTypeTestOutcome::Classified { classification, .. } => {
                        product.membership = Some(Ok(classification));
                    }
                    crate::checker::type_test::PatternTypeTestOutcome::Blocked { reason, .. } => {
                        product.membership = Some(Err(reason));
                    }
                    crate::checker::type_test::PatternTypeTestOutcome::Invalid => {
                        product.blocked = Some(crate::types::outcome::BlockReason::SuppressedDependency);
                    }
                }
            }
        }
        Some(resolved)
    });
    if let Some(result) = result {
        return result;
    }
    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
        ctx.current_module.clone(),
        crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
        "qualified pattern requires an established nominal product target and observable shape",
        range,
    ));
    // Invalid source does not authorize a structural observation.
    PatternResolution::Wildcard
}

/// Constructor-shaped source is ambiguous until declaration-backed name resolution.
fn resolve_named_product(
    ctx: &mut CheckingContext<'_>,
    pattern: &VariantPattern,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> Option<PatternResolution> {
    use crate::data_semantics::DataProjectionCoordinate;
    use crate::match_semantics::ResolvedProductPattern;
    use crate::types::outcome::{BlockReason, RelationOutcome};
    if pattern.owner.is_some() {
        return None;
    }
    let (arguments, complete) = match &pattern.mode {
        VariantPatternMode::ExactCall { arguments } => (arguments.as_slice(), true),
        VariantPatternMode::CallablePattern { prefix, suffix, .. } if suffix.is_empty() => (prefix.as_slice(), false),
        _ => return None,
    };
    let owner = ctx.resolve_type_name(&pattern.base)?;
    let info = ctx.data_info(&owner)?.clone();
    if info.static_data.is_some() {
        return None;
    }
    let invalid = |ctx: &mut CheckingContext<'_>, message: &str| {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
            message,
            pattern.range,
        ));
        PatternResolution::Product(ResolvedProductPattern {
            owner: owner.clone(),
            ty: info.root_form,
            membership: None,
            fields: Box::new([]),
            has_rest: false,
            blocked: Some(BlockReason::ReflectionBoundary),
        })
    };
    let constraint = variant_selector_constraint(pattern);
    let contextual = super::contextual_variant::expected_owners(ctx, &super::expected::ExpectedType::proper(subject.canonical));
    let (variants, _) = super::contextual_variant::discover(ctx, &contextual, |info| matches_variant_info(info, &pattern.base, &constraint, pattern));
    if variants.iter().any(|candidate| {
        ctx.enum_table.and_then(|table| table.variant_info(&candidate.variant)).is_some_and(|info| {
            ctx.declaration_member_is_accessible(&info.id.owner, info.visibility.name)
                && ctx.declaration_member_is_accessible(&info.id.owner, info.visibility.payload)
        })
    }) {
        return Some(invalid(ctx, "constructor-shaped pattern is ambiguous between a product and a contextual case"));
    }
    // Omitted generic arguments are admitted only when the established
    // subject supplies the exact owner application. No guessed specialization.
    let target = if ctx.store.applied_nominal_static_parts(subject.canonical).is_some_and(|(decl, _)| decl == owner) {
        subject.clone()
    } else if info.generic_signature.as_ref().is_none_or(|signature| signature.parameters.is_empty()) {
        let ty = info.root_form;
        let relation = ctx.control.relation(|budget, cancellation| {
            crate::types::relation::check_subtype_bounded(ctx.store, &ctx.hierarchy, ty, subject.canonical, budget, cancellation)
        });
        if !matches!(relation, RelationOutcome::Proven { .. }) {
            return Some(invalid(ctx, "nominal product target is not established in the scrutinee domain"));
        }
        CoverageSubject::canonical(ty)
    } else {
        return Some(invalid(ctx, "nominal product specialization is not established by the scrutinee"));
    };
    let mut ordinal = 0;
    let entries = arguments
        .iter()
        .map(|argument| {
            let coordinate = match &argument.label {
                Some(label) => DataProjectionCoordinate::Labeled(label.clone().into_boxed_str()),
                None => {
                    let coordinate = DataProjectionCoordinate::Positional(ordinal);
                    ordinal += 1;
                    coordinate
                }
            };
            (coordinate, &argument.pattern)
        })
        .collect::<Vec<_>>();
    if info.shape != crate::data_semantics::DataShape::Tuple {
        return Some(invalid(ctx, "unordered nominal product requires a braced pattern"));
    }
    resolve_contextual_product(
        ctx,
        &target,
        &entries,
        pattern.range,
        crate::data_semantics::DataShape::Tuple,
        complete,
        bindings,
        binding_mode,
    )
}

/// Resolve only fixed declared components in this first executable product lane.
fn resolve_contextual_product(
    ctx: &mut CheckingContext<'_>,
    subject: &CoverageSubject,
    entries: &[(crate::data_semantics::DataProjectionCoordinate, &Pattern)],
    range: SourceRange,
    shape: crate::data_semantics::DataShape,
    complete: bool,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> Option<PatternResolution> {
    use crate::data_semantics::NominalProductProjection;
    use crate::match_semantics::{ResolvedProductField, ResolvedProductPattern};
    use crate::types::outcome::BlockReason;

    let (owner, _) = ctx.store.applied_nominal_static_parts(subject.canonical)?;
    let info = ctx.data_info(&owner)?.clone();
    // Anonymous facade and type-only declarations have their own observation rules.
    if info.static_data.is_some() || ctx.enum_info(&owner).is_some() {
        return None;
    }
    let invalid = |ctx: &mut CheckingContext<'_>| {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::MatchPatternFieldMismatch,
            "pattern does not match the observable nominal product shape",
            range,
        ));
        PatternResolution::Product(ResolvedProductPattern {
            owner: owner.clone(),
            ty: subject.canonical,
            membership: None,
            fields: Box::new([]),
            has_rest: false,
            blocked: Some(BlockReason::ReflectionBoundary),
        })
    };
    // Expansion coordinates require distinct schema evidence.
    // Do not fall through to anonymous Tuple/Record operations for nominal data.
    if info.shape != shape || info.shape_template.has_expansions() || subject.contains_local_rigids() {
        return Some(invalid(ctx));
    }
    let visible_components: std::collections::BTreeSet<crate::identity::DataComponentId> = info
        .components
        .iter()
        .filter(|comp| ctx.data_component_is_visible(&info.owner, comp))
        .map(|comp| comp.id.clone())
        .collect();
    let Ok(projection) = NominalProductProjection::form(ctx.store, &info, subject.canonical, |comp| visible_components.contains(&comp.id)) else {
        return Some(invalid(ctx));
    };
    let coordinates = entries.iter().map(|(coordinate, _)| coordinate.clone()).collect::<Vec<_>>();
    let Ok(selected) = projection.select(&coordinates, complete) else {
        return Some(invalid(ctx));
    };
    if selected.iter().any(|component| component.component.is_none() || component.ty.is_none()) {
        return Some(invalid(ctx));
    }
    let fields = selected
        .into_iter()
        .zip(entries)
        .map(|(component, (coordinate, child))| {
            let ty = component.ty.expect("preflighted canonical component type");
            ResolvedProductField {
                component: component.component.clone().expect("preflighted declared component identity"),
                coordinate: coordinate.clone(),
                ty,
                child: Box::new(resolve_pattern_with_mode(ctx, child, &CoverageSubject::canonical(ty), bindings, binding_mode)),
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    Some(PatternResolution::Product(ResolvedProductPattern {
        owner,
        ty: subject.canonical,
        membership: None,
        fields,
        has_rest: !complete,
        blocked: None,
    }))
}

fn resolve_record_key_syntax(ctx: &mut CheckingContext<'_>, key: &telos_ast::ast::RecordKeySyntax, range: SourceRange) -> Option<crate::field_key::FieldKey> {
    match key {
        telos_ast::ast::RecordKeySyntax::Symbol { name, .. } => Some(crate::field_key::FieldKey::symbol(name.as_str())),
        telos_ast::ast::RecordKeySyntax::Computed { expr, range: key_range } => {
            if let Some(k) = crate::types::annotation::literal_record_field_key(expr) {
                Some(k)
            } else {
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::RecordKeyNotStatic,
                    "record pattern key must be a static symbol, string, integer, or boolean literal",
                    if key_range.start == 0 && key_range.end == 0 { range } else { *key_range },
                ));
                None
            }
        }
    }
}

fn resolve_record_pattern(
    ctx: &mut CheckingContext<'_>,
    entries: &[telos_ast::ast::RecordPatternEntry],
    rest: Option<&telos_ast::ast::RecordPatternRest>,
    range: SourceRange,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    let known_rows: Vec<crate::types::row::RecordRowData> = match ctx.store.get(subject.canonical).clone() {
        TypeData::Record(row_id) => vec![ctx.store.record_row(row_id).clone()],
        TypeData::Union(members) => members
            .iter()
            .filter_map(|&m| match ctx.store.get(m) {
                TypeData::Record(row_id) => Some(ctx.store.record_row(*row_id).clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let mut resolved = Vec::with_capacity(entries.len());
    let mut matched_keys = BTreeSet::new();

    for entry in entries {
        let key_opt = resolve_record_key_syntax(ctx, &entry.key, entry.range);
        if let Some(ref key) = key_opt
            && !matched_keys.insert(key.clone())
        {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::PatternDuplicateKey,
                format!("duplicate key `{key}` in record pattern"),
                entry.range,
            ));
        }
        let field_ty = match key_opt.as_ref() {
            Some(key) if !known_rows.is_empty() => {
                let mut found_types = Vec::new();
                let mut all_closed_missing = true;
                for row in &known_rows {
                    if let Some(row_entry) = row.find_field_entry(key) {
                        found_types.push(row_entry.ty);
                        all_closed_missing = false;
                    } else {
                        match row.tail {
                            crate::types::row::RecordRowTail::Closed => {}
                            crate::types::row::RecordRowTail::Anonymous(crate::types::row::AnonymousRecordRemainder::Typed { value_type, .. }) => {
                                found_types.push(value_type);
                                all_closed_missing = false;
                            }
                            _ => {
                                all_closed_missing = false;
                            }
                        }
                    }
                }
                if all_closed_missing && known_rows.len() == 1 {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchPatternFieldMismatch,
                        format!("record field `{key}` is not present in scrutinee type"),
                        entry.range,
                    ));
                    None
                } else if found_types.is_empty() {
                    None
                } else if found_types.len() == 1 {
                    Some(found_types[0])
                } else {
                    Some(ctx.store.union(&found_types))
                }
            }
            _ => None,
        };
        let child_ty = field_ty.unwrap_or_else(|| conservative_pattern_type(ctx, subject.canonical));
        let child_subject = key_opt
            .as_ref()
            .map(|key| record_field_subject(subject, key, child_ty))
            .unwrap_or_else(|| CoverageSubject::canonical(child_ty));
        let child = if entry.shorthand && binding_mode.forbids_bindings() {
            let label = entry.label().unwrap_or("_");
            emit_matches_binding_not_allowed(
                ctx,
                format!("shorthand binding `{{ {label} }}` is not allowed in `matches`; use `{{ {label}: _ }}`"),
                entry.range,
            );
            PatternResolution::Wildcard
        } else {
            resolve_pattern_with_mode(ctx, &entry.pattern, &child_subject, bindings, binding_mode)
        };
        let key = key_opt.unwrap_or_else(|| crate::field_key::FieldKey::symbol(entry.label().unwrap_or("")));
        resolved.push(ResolvedRecordFieldPattern {
            key,
            field_type: TypeKnowledge::established(child_ty, EvidenceOrigin::PatternDecomposition),
            child: Box::new(child),
        });
    }

    let _ = range;
    let rest_res = rest.map(|r| match r {
        telos_ast::ast::RecordPatternRest::Discard { .. } => RecordRestResolution::Discard,
        telos_ast::ast::RecordPatternRest::Capture { pattern: rest_pat, .. } => {
            let remainder_ty = if !known_rows.is_empty() {
                let mut rem_types = Vec::new();
                for row in &known_rows {
                    let row_has_all_required = matched_keys
                        .iter()
                        .all(|k| row.find_field_entry(k).is_some() || !matches!(row.tail, crate::types::row::RecordRowTail::Closed));
                    if known_rows.len() > 1 && !row_has_all_required {
                        continue;
                    }
                    let remainder_fields: Vec<crate::types::row::RecordRowField> =
                        row.fields.iter().filter(|f| !matched_keys.contains(&f.key)).cloned().collect();
                    if let Ok(remainder_row_id) = ctx.store.record_row_checked(remainder_fields, row.tail) {
                        rem_types.push(ctx.store.intern_with_kind(TypeData::Record(remainder_row_id), KindId::TYPE));
                    }
                }
                if rem_types.is_empty() {
                    subject.canonical
                } else if rem_types.len() == 1 {
                    rem_types[0]
                } else {
                    ctx.store.union(&rem_types)
                }
            } else {
                subject.canonical
            };
            let rest_subject = CoverageSubject::canonical(remainder_ty);
            RecordRestResolution::Capture {
                remainder_type: TypeKnowledge::established(remainder_ty, EvidenceOrigin::PatternDecomposition),
                pattern: Box::new(resolve_pattern_with_mode(ctx, rest_pat, &rest_subject, bindings, binding_mode)),
            }
        }
    });

    PatternResolution::Record(ResolvedRecordPattern {
        fields: resolved.into_boxed_slice(),
        rest: rest_res,
    })
}

fn resolve_map_pattern(
    ctx: &mut CheckingContext<'_>,
    entries: &[telos_ast::ast::MapPatternEntry],
    rest_range: Option<SourceRange>,
    _range: SourceRange,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    let map_value_ty = match ctx.store.get(subject.canonical).clone() {
        TypeData::Union(members) => {
            let tys: Vec<TypeId> = members
                .into_iter()
                .filter_map(|m| {
                    ctx.store
                        .applied_nominal_parts(m)
                        .and_then(|(decl, args)| (decl == ctx.core_ids.map && args.len() == 2).then(|| args[1]))
                })
                .collect();
            (!tys.is_empty()).then(|| if tys.len() == 1 { tys[0] } else { ctx.store.union(&tys) })
        }
        _ => ctx.store.applied_nominal_parts(subject.canonical).and_then(|(declaration, arguments)| {
            if declaration == ctx.core_ids.map && arguments.len() == 2 {
                arguments.get(1).copied()
            } else {
                None
            }
        }),
    };
    let mut resolved = Vec::with_capacity(entries.len());
    let mut seen_keys = BTreeSet::new();

    for entry in entries {
        let child_ty = map_value_ty.unwrap_or_else(|| conservative_pattern_type(ctx, subject.canonical));
        let child_subject = CoverageSubject::canonical(child_ty);
        let child = resolve_pattern_with_mode(ctx, &entry.pattern, &child_subject, bindings, binding_mode);
        let key = match &entry.key {
            telos_ast::ast::MapPatternKey::Symbol(s) => ResolvedMapKey::Symbol(s.clone().into_boxed_str()),
            telos_ast::ast::MapPatternKey::String(s) => ResolvedMapKey::String(s.clone().into_boxed_str()),
            telos_ast::ast::MapPatternKey::Bool(b) => ResolvedMapKey::Bool(*b),
            telos_ast::ast::MapPatternKey::Int { digits, radix, negative } => {
                let parsed = parse_pattern_int(digits, *radix, *negative).unwrap_or(crate::scalar::StaticInt::Small(0));
                ResolvedMapKey::Int(parsed)
            }
        };
        let dedup_key = match &key {
            ResolvedMapKey::Symbol(s) => (0u8, s.to_string()),
            ResolvedMapKey::String(s) => (1u8, s.to_string()),
            ResolvedMapKey::Bool(b) => (2u8, b.to_string()),
            ResolvedMapKey::Int(i) => (3u8, i.to_bigint().to_string()),
        };
        if !seen_keys.insert(dedup_key) {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::PatternDuplicateKey,
                "duplicate key in map pattern",
                entry.range,
            ));
        }
        resolved.push(ResolvedMapEntryPattern { key, child: Box::new(child) });
    }

    let mode = if resolved.is_empty() {
        if rest_range.is_some() {
            MapPatternMode::AnyMap
        } else {
            MapPatternMode::ExactEmpty
        }
    } else {
        MapPatternMode::RequiredSubset
    };
    PatternResolution::Map(ResolvedMapPattern {
        entries: resolved.into_boxed_slice(),
        mode,
    })
}

fn conservative_pattern_type(ctx: &mut CheckingContext<'_>, _fallback: TypeId) -> TypeId {
    // Record/map structure is refutable against an opaque receiver. For child
    // recursion we need a canonical top type token that does not spuriously
    // prove disjointness against primitive or value types (e.g. Int, String).
    ctx.store.any()
}

fn record_field_subject(subject: &CoverageSubject, key: &crate::field_key::FieldKey, canonical: TypeId) -> CoverageSubject {
    let local = match &subject.local {
        LocalType::Record(fields) => fields.iter().find(|field| &field.key == key).map(|field| field.ty.clone()),
        _ => None,
    };
    CoverageSubject::from_parts(canonical, local.unwrap_or(LocalType::Canonical(canonical)))
}

fn resolve_selector_pattern(
    ctx: &mut CheckingContext<'_>,
    spec: &telos_ast::ast::SelectorSpecSyntax,
    range: SourceRange,
    subject: &CoverageSubject,
) -> PatternResolution {
    if spec.is_ambiguous_symbol_or_getter() {
        let name = spec.base();
        let is_never = matches!(ctx.store.get(subject.canonical), TypeData::Never);
        let selector_ty = ctx.core_type(&ctx.core_ids.selector.clone());
        let symbol_ty = ctx.core_type(&ctx.core_ids.symbol.clone());
        let may_be_selector = subject.selector_provenance.is_some()
            || (!is_never
                && selector_ty.is_some_and(|sel_ty| !crate::checker::type_test::prove_disjoint(ctx.store, &ctx.hierarchy, subject.canonical, sel_ty)));
        let may_be_symbol = subject.selector_provenance.is_none()
            && (!is_never && symbol_ty.is_some_and(|sym_ty| !crate::checker::type_test::prove_disjoint(ctx.store, &ctx.hierarchy, subject.canonical, sym_ty)));
        return match (may_be_selector, may_be_symbol) {
            (true, false) => match spec.normalize() {
                Ok(telos_ast::ast::NormalizedSelectorSpec::Exact(sel)) => PatternResolution::Selector(sel),
                Ok(telos_ast::ast::NormalizedSelectorSpec::Pattern(pat)) => PatternResolution::SelectorPattern(pat),
                Err(err) => {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
                        format!("invalid selector pattern `{name}`: {err}"),
                        range,
                    ));
                    PatternResolution::Wildcard
                }
            },
            (false, true) | (false, false) => PatternResolution::Literal(ResolvedLiteralPattern::Symbol(name.into())),
            (true, true) => {
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::PatternAmbiguousSymbolOrSelector,
                    format!("ambiguous `#{name}` pattern: write `#{name} is Symbol` or `#{name} is Selector`"),
                    range,
                ));
                PatternResolution::Wildcard
            }
        };
    }

    match spec.normalize() {
        Ok(telos_ast::ast::NormalizedSelectorSpec::Exact(sel)) => PatternResolution::Selector(sel),
        Ok(telos_ast::ast::NormalizedSelectorSpec::Pattern(pat)) => PatternResolution::SelectorPattern(pat),
        Err(err) => {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
                format!("invalid selector pattern: {err}"),
                range,
            ));
            PatternResolution::Wildcard
        }
    }
}

fn resolve_type_test_pattern(
    ctx: &mut CheckingContext<'_>,
    inner: &Pattern,
    target: &telos_ast::ast::TypeAnnotation,
    range: SourceRange,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    use crate::checker::type_test::{
        CheckedMembershipTarget, PatternTypeTestOutcome, TypeTestClassification, classify_pattern_type_test, narrow_subject_intersection,
    };
    use crate::types::outcome::BlockReason;

    let subject_opt = Some(subject.canonical);
    let outcome = classify_pattern_type_test(ctx, subject_opt, target, range);
    let (membership_target, classification, bound_type) = match outcome {
        PatternTypeTestOutcome::Classified { target, classification } => {
            let bound_ty = match &target {
                CheckedMembershipTarget::StaticType(ty) => *ty,
                CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => *upper_bound,
            };
            (target, Ok(classification), bound_ty)
        }
        PatternTypeTestOutcome::Blocked { target, reason } => {
            let target = target.unwrap_or(CheckedMembershipTarget::StaticType(subject.canonical));
            let bound_ty = match &target {
                CheckedMembershipTarget::StaticType(ty) => *ty,
                CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => *upper_bound,
            };
            (target, Err(reason), bound_ty)
        }
        PatternTypeTestOutcome::Invalid => (
            CheckedMembershipTarget::StaticType(subject.canonical),
            Err(BlockReason::SuppressedDependency),
            subject.canonical,
        ),
    };

    if matches!(classification, Ok(TypeTestClassification::ProvenTrue)) {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::warning_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::PatternTypeTestAlwaysTrue,
            "type test pattern always succeeds for the current subject type",
            range,
        ));
    }

    let refined_type = match &classification {
        Err(_) | Ok(TypeTestClassification::ProvenFalse) => bound_type,
        Ok(TypeTestClassification::ProvenTrue) => subject.canonical,
        Ok(TypeTestClassification::Runtime(_)) => narrow_subject_intersection(ctx, subject.canonical, bound_type),
    };
    let narrowed_knowledge = if classification.is_ok() {
        TypeKnowledge::established(refined_type, EvidenceOrigin::PatternDecomposition)
    } else {
        TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::SuppressedByInvalidCause)
    };
    let narrowed_subject = if classification.is_ok() {
        CoverageSubject::canonical(refined_type)
    } else {
        subject.clone()
    };

    let inner_resolution = resolve_pattern_with_mode(ctx, inner, &narrowed_subject, bindings, binding_mode);

    PatternResolution::TypeTest(ResolvedTypeTestPattern {
        subject_type: subject_opt,
        target: membership_target,
        classification,
        narrowed_subject: narrowed_knowledge,
        inner: Box::new(inner_resolution),
    })
}

fn bind_name_pattern(
    ctx: &mut CheckingContext<'_>,
    name: &str,
    range: SourceRange,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    if binding_mode.forbids_bindings() {
        emit_matches_binding_not_allowed(ctx, format!("binding `{name}` is not allowed in `matches`; use `_` or `if let`"), range);
        return PatternResolution::Wildcard;
    }
    if let Some(existing) = bindings.iter().find(|binding| binding.name.as_ref() == name).cloned() {
        ctx.emit_diagnostic(
            crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchPatternDuplicateBinding,
                format!("pattern binds `{name}` more than once in the same alternative"),
                range,
            )
            .with_label(existing.source, "first binding in this pattern alternative"),
        );
        return PatternResolution::Binding {
            binding: existing.binding,
            name: name.into(),
            knowledge: existing.knowledge,
        };
    }

    let knowledge = TypeKnowledge::established(subject.canonical, EvidenceOrigin::PatternDecomposition);
    let local_type = (!matches!(subject.local, LocalType::Canonical(_))).then(|| subject.local.clone());
    let binding_id = declare_pattern_binding(ctx, name, range, &knowledge, binding_mode);
    if let (BindingMode::Live, Some(lt)) = (binding_mode, local_type.clone()) {
        ctx.set_local_binding_type(binding_id, lt);
    }
    bindings.push(PatternBindingResolution {
        binding: binding_id,
        name: name.into(),
        knowledge: knowledge.clone(),
        local_type,
        source: range,
    });
    PatternResolution::Binding {
        binding: binding_id,
        name: name.into(),
        knowledge,
    }
}

fn declare_pattern_binding(ctx: &mut CheckingContext<'_>, name: &str, range: SourceRange, knowledge: &TypeKnowledge, mode: BindingMode) -> BindingId {
    match mode {
        BindingMode::Detached | BindingMode::ForbidBindings => ctx.alloc_binding(),
        BindingMode::Live => {
            let result = ctx.bind_pattern_binding_with_causal(
                name.to_owned(),
                ValueSemanticFact::new(knowledge.clone()),
                range,
                crate::checker::causal::CausalInvalidity::Clean,
            );
            match result {
                crate::checker::binding::BindingDeclarationResult::Inserted(binding)
                | crate::checker::binding::BindingDeclarationResult::Redeclared(binding) => binding,
            }
        }
    }
}

fn commit_shared_bindings(
    ctx: &mut CheckingContext<'_>,
    alternatives: &[Vec<PatternBindingResolution>],
    output: &mut Vec<PatternBindingResolution>,
    range: SourceRange,
    mode: BindingMode,
    mismatch_code: crate::diagnostic::DiagnosticCode,
    mismatch_message: &str,
) -> BTreeMap<String, (BindingId, TypeKnowledge)> {
    let Some(first) = alternatives.first() else {
        return BTreeMap::new();
    };

    let first_names = first.iter().map(|binding| binding.name.to_string()).collect::<BTreeSet<_>>();
    let coherent = alternatives
        .iter()
        .all(|alternative| alternative.iter().map(|binding| binding.name.to_string()).collect::<BTreeSet<_>>() == first_names);
    if !coherent {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            mismatch_code,
            mismatch_message,
            range,
        ));
        return BTreeMap::new();
    }

    let mut replacements = BTreeMap::new();
    for name in first_names {
        let matching = alternatives
            .iter()
            .filter_map(|alternative| alternative.iter().find(|binding| binding.name.as_ref() == name.as_str()))
            .collect::<Vec<_>>();
        if matching.len() != alternatives.len() {
            continue;
        }

        let knowledge = crate::types::evidence::join_type_knowledge(ctx.store, matching.iter().map(|binding| binding.knowledge.clone()).collect::<Vec<_>>());
        let source = matching.first().map(|binding| binding.source).unwrap_or(range);

        if let Some(existing) = output.iter().find(|binding| binding.name.as_ref() == name.as_str()).cloned() {
            ctx.emit_diagnostic(
                crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::MatchPatternDuplicateBinding,
                    format!("pattern binds `{name}` more than once in the same alternative"),
                    source,
                )
                .with_label(existing.source, "first binding in this pattern alternative"),
            );
            replacements.insert(name, (existing.binding, existing.knowledge));
            continue;
        }

        let local_type = joined_local_type(&matching);
        let binding = declare_pattern_binding(ctx, &name, source, &knowledge, mode);
        if let Some(local_type) = local_type.clone() {
            ctx.set_local_binding_type(binding, local_type);
        }
        output.push(PatternBindingResolution {
            binding,
            name: name.clone().into_boxed_str(),
            knowledge: knowledge.clone(),
            local_type,
            source,
        });
        replacements.insert(name, (binding, knowledge));
    }
    replacements
}

fn joined_local_type(matching: &[&PatternBindingResolution]) -> Option<crate::types::rigid::LocalType> {
    let mut joined = None;
    for binding in matching {
        match (&joined, &binding.local_type) {
            (None, candidate) => joined = candidate.clone(),
            (Some(left), Some(right)) if left.alpha_equivalent(right) => {}
            (Some(_), _) => return None,
        }
    }
    joined
}

pub(crate) fn remap_pattern_bindings(resolution: &mut PatternResolution, replacements: &BTreeMap<String, (BindingId, TypeKnowledge)>) {
    match resolution {
        PatternResolution::Wildcard
        | PatternResolution::Literal(_)
        | PatternResolution::Range(_)
        | PatternResolution::Selector(_)
        | PatternResolution::SelectorPattern(_) => {}
        PatternResolution::Binding { binding, name, knowledge } => {
            if let Some((replacement, joined)) = replacements.get(name.as_ref()) {
                *binding = *replacement;
                *knowledge = joined.clone();
            }
        }
        PatternResolution::TypeTest(pattern) => {
            remap_pattern_bindings(&mut pattern.inner, replacements);
        }
        PatternResolution::Variant(variant) => {
            for candidate in variant.candidates.iter_mut() {
                for field in candidate.fields.iter_mut() {
                    remap_pattern_bindings(&mut field.child, replacements);
                }
            }
        }
        PatternResolution::Or(or_pattern) => {
            for alternative in or_pattern.alternatives.iter_mut() {
                remap_pattern_bindings(&mut alternative.pattern, replacements);
            }
        }
        PatternResolution::Product(product) => {
            for field in product.fields.iter_mut() {
                remap_pattern_bindings(&mut field.child, replacements);
            }
        }
        PatternResolution::Tuple(tuple) => {
            for element in tuple.positional.iter_mut() {
                remap_pattern_bindings(&mut element.child, replacements);
            }
            if let Some(TupleRestResolution::Capture { pattern, .. }) = tuple.positional_rest.as_mut() {
                remap_pattern_bindings(pattern, replacements);
            }
            for element in tuple.labeled.iter_mut() {
                remap_pattern_bindings(&mut element.child, replacements);
            }
            if let Some(TupleRestResolution::Capture { pattern, .. }) = tuple.labeled_rest.as_mut() {
                remap_pattern_bindings(pattern, replacements);
            }
            if let Some(TupleRestResolution::Capture { pattern, .. }) = tuple.complete_rest.as_mut() {
                remap_pattern_bindings(pattern, replacements);
            }
        }
        PatternResolution::Sequence(seq) => {
            for element in seq.prefix.iter_mut() {
                remap_pattern_bindings(element, replacements);
            }
            if let Some(SequenceRestResolution::Capture { pattern, .. }) = seq.rest.as_mut() {
                remap_pattern_bindings(pattern, replacements);
            }
        }
        PatternResolution::Record(rec) => {
            for field in rec.fields.iter_mut() {
                remap_pattern_bindings(&mut field.child, replacements);
            }
            if let Some(RecordRestResolution::Capture { pattern, .. }) = rec.rest.as_mut() {
                remap_pattern_bindings(pattern, replacements);
            }
        }
        PatternResolution::Map(map) => {
            for entry in map.entries.iter_mut() {
                remap_pattern_bindings(&mut entry.child, replacements);
            }
        }
    }
}

fn try_resolve_contextual_singleton(
    ctx: &mut CheckingContext<'_>,
    name: &str,
    range: SourceRange,
    subject: &CoverageSubject,
) -> Option<ResolvedVariantPattern> {
    let enum_table = ctx.enum_table.cloned()?;
    let target_selector = Selector::getter(name).ok()?;

    // A union scrutinee has no single nominal origin. Keep each member's
    // declaration-backed type while looking up its variant; never construct an
    // owner from the contextual leaf spelling.
    let owners = super::contextual_variant::expected_owners(ctx, &super::expected::ExpectedType::proper(subject.canonical));
    let (discovered, _) = super::contextual_variant::discover(ctx, &owners, |info| {
        info.id.selector == target_selector && info.shape == VariantShape::Singleton
    });
    let mut matches = Vec::new();
    let mut blocked = None;
    let mut blocked_owners = Vec::new();
    for candidate in discovered {
        let owner = candidate.owner.owner;
        let owner_ty = candidate.owner.owner_type;
        let variant_id = candidate.variant;
        let Some(variant_info) = enum_table.variants.get(&variant_id).cloned() else {
            continue;
        };
        if !ctx.declaration_member_is_accessible(&owner, variant_info.visibility.name) {
            continue;
        }
        let owner_subject = contextual_owner_subject(ctx.store, subject, &owner, owner_ty);
        let opened = match crate::checker::coverage::open_variant_case(
            ctx.declarations,
            ctx.store,
            &ctx.hierarchy,
            &mut ctx.rigids,
            &owner_subject,
            &variant_info,
            &ctx.control,
        ) {
            crate::checker::coverage::VariantOpenOutcome::Reachable(opened) => opened,
            crate::checker::coverage::VariantOpenOutcome::Refuted => continue,
            crate::checker::coverage::VariantOpenOutcome::Blocked(reason) => {
                blocked.get_or_insert(reason);
                if !blocked_owners.contains(&owner) {
                    blocked_owners.push(owner);
                }
                continue;
            }
        };
        matches.push((
            owner,
            variant_id.clone(),
            variant_info,
            opened.exact_case,
            opened.proof,
            opened.case_instantiation,
        ));
    }

    if matches.is_empty() && blocked.is_none() {
        return None;
    }
    matches.sort_by(|left, right| left.1.cmp(&right.1));

    let mut owner_candidates = blocked_owners;
    let mut candidates = Vec::with_capacity(matches.len());
    for (owner, variant_id, _variant_info, exact_case, proof, case_instantiation) in matches.iter() {
        if !owner_candidates.contains(owner) {
            owner_candidates.push(owner.clone());
        }
        if !candidates
            .iter()
            .any(|existing: &ResolvedVariantCandidate| existing.variant == *variant_id && existing.exact_case == *exact_case)
        {
            candidates.push(ResolvedVariantCandidate {
                variant: variant_id.clone(),
                exact_case: *exact_case,
                fields: Box::new([]),
                proof: proof.clone(),
                case_instantiation: Some(case_instantiation.clone()),
            });
        }
    }

    if owner_candidates.len() > 1 {
        let owners = owner_candidates.iter().map(|owner| owner.name.to_string()).collect::<Vec<_>>().join(", ");
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::PatternAmbiguousVariant,
            format!("contextual variant `{name}` is ambiguous; candidate owners: {owners}"),
            range,
        ));
    }

    let family = if owner_candidates.len() == 1 {
        matches
            .first()
            .and_then(|(_, _, variant_info, _, _, _)| variant_info.family.clone())
            .or_else(|| Some(VariantFamilyId::new(owner_candidates[0].clone(), name)))
    } else {
        None
    };
    let resolution = ResolvedVariantPattern {
        owner: (owner_candidates.len() == 1).then(|| owner_candidates[0].clone()),
        family,
        owner_candidates: owner_candidates.into_boxed_slice(),
        selector: VariantSelectorConstraint::Exact(target_selector),
        candidates: candidates.into_boxed_slice(),
        blocked,
    };

    Some(resolution)
}

/// Preserve query-local terms when a contextual singleton belongs to that
/// nominal owner. Union members without a corresponding local term are
/// independent candidates and may use their declaration-backed canonical type.
/// A local union may repeat one owner at several specializations; pair the
/// local term with the exact canonical member when possible and otherwise
/// retain only canonical evidence instead of choosing a member arbitrarily.
fn contextual_owner_subject(store: &crate::types::store::TypeStore, subject: &CoverageSubject, owner: &DeclarationId, owner_ty: TypeId) -> CoverageSubject {
    match &subject.local {
        LocalType::Union(members) => {
            let owner_matches = members
                .iter()
                .filter(|member| local_nominal_owner(store, member).as_ref() == Some(owner))
                .collect::<Vec<_>>();
            match owner_matches.as_slice() {
                [] => CoverageSubject::canonical(owner_ty),
                [single] => CoverageSubject::from_parts(owner_ty, (*single).clone()),
                _ => owner_matches
                    .into_iter()
                    .find(|member| matches!(member, LocalType::Canonical(ty) if *ty == owner_ty))
                    .map(|member| CoverageSubject::from_parts(owner_ty, member.clone()))
                    .unwrap_or_else(|| CoverageSubject::canonical(owner_ty)),
            }
        }
        local if local_nominal_owner(store, local).as_ref() == Some(owner) => subject.clone(),
        _ => CoverageSubject::canonical(owner_ty),
    }
}

fn local_nominal_owner(store: &crate::types::store::TypeStore, local: &LocalType) -> Option<DeclarationId> {
    match local {
        LocalType::Canonical(ty) => store.nominal_origin_declaration(*ty).cloned(),
        LocalType::Applied { origin, .. } => local_nominal_owner(store, origin),
        LocalType::ExactCase { enum_type, .. } => local_nominal_owner(store, enum_type),
        _ => None,
    }
}

/// Returns nominal owners and the corresponding expected type for each union
/// member. The type is retained so GADT proof solving stays member-specific.
pub(crate) use super::contextual_variant::nominal_owner_types;

pub(crate) fn pattern_is_variant_of_scrutinee_family(
    store: &crate::types::store::TypeStore,
    pattern: &crate::match_semantics::PatternResolution,
    scrutinee_ty: TypeId,
) -> bool {
    let expected_owners = nominal_owner_types(store, scrutinee_ty);
    if expected_owners.is_empty() {
        return false;
    }
    match pattern {
        crate::match_semantics::PatternResolution::Variant(variant) => {
            if let Some(owner) = &variant.owner {
                expected_owners.iter().any(|(expected, _)| expected == owner)
            } else if !variant.owner_candidates.is_empty() {
                variant
                    .owner_candidates
                    .iter()
                    .any(|candidate| expected_owners.iter().any(|(expected, _)| expected == candidate))
            } else {
                false
            }
        }
        crate::match_semantics::PatternResolution::Or(or_pattern) => {
            !or_pattern.alternatives.is_empty()
                && or_pattern
                    .alternatives
                    .iter()
                    .all(|alt| pattern_is_variant_of_scrutinee_family(store, &alt.pattern, scrutinee_ty))
        }
        _ => false,
    }
}

fn variant_selector_constraint(variant_pat: &VariantPattern) -> VariantSelectorConstraint {
    match &variant_pat.mode {
        VariantPatternMode::WholeFamily { .. } => VariantSelectorConstraint::WholeFamily,
        VariantPatternMode::Singleton => {
            let selector =
                selector_from_exact_variant_pattern(variant_pat).unwrap_or_else(|_| Selector::getter(&variant_pat.base).expect("variant getter selector"));
            VariantSelectorConstraint::Exact(selector)
        }
        VariantPatternMode::ExactCall { .. } => {
            let selector = selector_from_exact_variant_pattern(variant_pat)
                .unwrap_or_else(|_| Selector::method(&variant_pat.base, vec![]).expect("variant method selector"));
            VariantSelectorConstraint::Exact(selector)
        }
        VariantPatternMode::CallablePattern { .. } => {
            let pattern = selector_pattern_from_variant_pattern(variant_pat).unwrap_or_else(|_| {
                telos_common::selector::SelectorPattern::named(
                    &variant_pat.base,
                    // Callable variant patterns select constructor methods.
                    // A same-named singleton getter is a distinct variant
                    // identity and must remain in the residual space.
                    telos_common::selector::SelectorKindPattern::Exact(SelectorKind::Method),
                    vec![],
                    vec![],
                    true,
                )
                .expect("fallback selector pattern")
            });
            VariantSelectorConstraint::Pattern(pattern)
        }
    }
}

fn format_variant_reference(variant_pat: &VariantPattern) -> String {
    let Some(owner) = variant_pat.owner.as_ref().and_then(|owner| owner.origin_symbol_ref()) else {
        return variant_pat.base.clone();
    };
    let mut reference = owner.root.clone();
    for member in &owner.members {
        reference.push('.');
        reference.push_str(&member.name);
    }
    reference.push_str("::");
    reference.push_str(&variant_pat.base);
    reference
}

fn resolve_variant_pattern(
    ctx: &mut CheckingContext<'_>,
    variant_pat: &VariantPattern,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> ResolvedVariantPattern {
    let expected_owners = nominal_owner_types(ctx.store, subject.canonical);
    let constraint = variant_selector_constraint(variant_pat);

    let owner_decl = if let Some(owner_ref) = variant_pat.owner.as_ref().and_then(|owner| owner.origin_symbol_ref()) {
        let members = owner_ref.members.iter().map(|member| member.name.clone()).collect::<Vec<_>>();
        let Some(decl) = ctx.resolver.resolve_type_name(&ctx.current_module, &owner_ref.root, &members) else {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
                format!("cannot resolve explicit variant owner `{}`", format_variant_reference(variant_pat)),
                variant_pat.range,
            ));
            return ResolvedVariantPattern {
                owner: None,
                family: None,
                owner_candidates: Box::new([]),
                selector: constraint,
                candidates: Box::new([]),
                blocked: None,
            };
        };
        if !expected_owners.is_empty() && !expected_owners.iter().any(|(expected, _)| expected == &decl) {
            let expected_names = expected_owners.iter().map(|(owner, _)| owner.name.to_string()).collect::<Vec<_>>().join(", ");
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchPatternContradictory,
                format!("pattern owner `{}` cannot match scrutinee owner(s) `{expected_names}`", decl.name),
                variant_pat.range,
            ));
        }
        decl
    } else if let Some(decl) = {
        let owners = super::contextual_variant::expected_owners(ctx, &super::expected::ExpectedType::proper(subject.canonical));
        let (discovered, _) = super::contextual_variant::discover(ctx, &owners, |info| matches_variant_info(info, &variant_pat.base, &constraint, variant_pat));
        let candidates = discovered
            .into_iter()
            .filter(|candidate| {
                ctx.enum_table.and_then(|table| table.variant_info(&candidate.variant)).is_some_and(|info| {
                    ctx.declaration_member_is_accessible(&info.id.owner, info.visibility.name)
                        && (matches!(&variant_pat.mode, VariantPatternMode::Singleton | VariantPatternMode::WholeFamily { .. })
                            || ctx.declaration_member_is_accessible(&info.id.owner, info.visibility.payload))
                })
            })
            .map(|candidate| candidate.owner.owner)
            .collect::<BTreeSet<_>>();
        if candidates.len() > 1 {
            ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::PatternAmbiguousVariant,
                format!(
                    "variant pattern `{}` is ambiguous between {}; qualify it with its owner",
                    variant_pat.base,
                    candidates.iter().map(|owner| owner.name.to_string()).collect::<Vec<_>>().join(", ")
                ),
                variant_pat.range,
            ));
            return ResolvedVariantPattern {
                owner: None,
                family: None,
                owner_candidates: candidates.into_iter().collect(),
                selector: constraint,
                candidates: Box::new([]),
                blocked: None,
            };
        }
        candidates
            .into_iter()
            .next()
            .or_else(|| (expected_owners.len() == 1).then(|| expected_owners[0].0.clone()))
    } {
        decl
    } else {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
            format!(
                "variant `{}` has no declaration-backed owner for scrutinee type",
                format_variant_reference(variant_pat)
            ),
            variant_pat.range,
        ));
        return ResolvedVariantPattern {
            owner: None,
            family: None,
            owner_candidates: Box::new([]),
            selector: constraint,
            candidates: Box::new([]),
            blocked: None,
        };
    };

    ctx.record_semantic_dependency(crate::checker::analysis::SemanticDependency::EnumDeclaration(owner_decl.clone()));
    let mut owner_subjects = expected_owners
        .iter()
        .filter(|(owner, _)| owner == &owner_decl)
        .map(|(_, owner_ty)| contextual_owner_subject(ctx.store, subject, &owner_decl, *owner_ty))
        .collect::<Vec<_>>();
    if owner_subjects.is_empty() {
        owner_subjects.push(subject.clone());
    }

    let enum_table = ctx.enum_table.cloned();
    let enum_info = enum_table.as_ref().and_then(|table| table.enums.get(&owner_decl).cloned());

    if enum_info.is_none() {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
            format!("type `{}` is not an enum or cannot be resolved", owner_decl.name),
            variant_pat.range,
        ));
        return ResolvedVariantPattern {
            owner: Some(owner_decl.clone()),
            family: None,
            owner_candidates: Box::new([owner_decl]),
            selector: constraint,
            candidates: Box::new([]),
            blocked: None,
        };
    }

    let mut candidate_resolutions = Vec::new();
    let mut blocked = None;
    let mut candidate_bindings = Vec::new();

    if let (Some(table), Some(info)) = (&enum_table, &enum_info) {
        let matching_base_variants = info
            .variants
            .iter()
            .filter(|variant| {
                matches!(&variant.selector.base, SelectorBase::Named(name) if name == &variant_pat.base)
                    && table
                        .variant_info(variant)
                        .is_some_and(|info| ctx.declaration_member_is_accessible(&info.id.owner, info.visibility.name))
            })
            .cloned()
            .collect::<Vec<_>>();

        let mut matched_any_variant = false;
        let mut had_shape_or_label_match = false;
        let mut had_arity_mismatch = false;
        let mut had_field_mismatch = false;

        for variant_id in &matching_base_variants {
            let Some(v_info) = table.variants.get(variant_id) else {
                continue;
            };
            if !ctx.declaration_member_is_accessible(&v_info.id.owner, v_info.visibility.name)
                || (!matches!(&variant_pat.mode, VariantPatternMode::Singleton | VariantPatternMode::WholeFamily { .. })
                    && !ctx.declaration_member_is_accessible(&v_info.id.owner, v_info.visibility.payload))
            {
                continue;
            }
            if !matches_variant_info(v_info, &variant_pat.base, &constraint, variant_pat) {
                // Detect *why* it didn't match to set precise diagnostic flags.
                if let VariantPatternMode::ExactCall { arguments } = &variant_pat.mode {
                    // Base name matched; selector kind must both be method to proceed.
                    if matches!(v_info.id.selector.kind, SelectorKind::Method) {
                        if arguments.len() != v_info.fields.iter().filter(|field| field.is_projectable()).count() {
                            had_arity_mismatch = true;
                        } else {
                            // Arity matches but labels/selector doesn't — field mismatch.
                            had_field_mismatch = true;
                        }
                    }
                }
                continue;
            }
            had_shape_or_label_match = true;

            // A repeated owner declaration may reach this pattern through
            // several specializations. Open the case against each and keep
            // every reachable instantiation, mirroring the singleton path;
            // never commit to an arbitrary member specialization.
            let mut opened_cases = Vec::new();
            for owner_subject in &owner_subjects {
                match crate::checker::coverage::open_variant_case(
                    ctx.declarations,
                    ctx.store,
                    &ctx.hierarchy,
                    &mut ctx.rigids,
                    owner_subject,
                    v_info,
                    &ctx.control,
                ) {
                    crate::checker::coverage::VariantOpenOutcome::Reachable(opened) => opened_cases.push(opened),
                    crate::checker::coverage::VariantOpenOutcome::Refuted => {}
                    crate::checker::coverage::VariantOpenOutcome::Blocked(reason) => {
                        blocked.get_or_insert(reason);
                        matched_any_variant = true;
                    }
                }
            }
            if opened_cases.is_empty() {
                continue;
            }

            for opened in opened_cases {
                matched_any_variant = true;

                let proof = opened.proof;
                let exact_case = opened.exact_case;
                let case_instantiation = opened.case_instantiation;

                let mut resolved_fields = Vec::new();
                let mut local_bindings = Vec::new();

                // Selection and decomposition use the same projection mapping.
                // In particular a projected ordinal is not a physical payload index.
                let Some(projected) = variant_projection_bindings(v_info, &constraint, variant_pat) else {
                    continue;
                };
                // Never publish a partially resolved candidate: omitting a
                // missing field would turn its child constraint into a wildcard
                // during coverage and executable lowering.
                if projected.iter().any(|(index, _)| opened.fields.get(*index).is_none()) {
                    blocked.get_or_insert(crate::types::outcome::BlockReason::UnknownType(
                        crate::types::evidence::UnknownReason::NoTypeEvidence,
                    ));
                    continue;
                }
                for (field_index, argument) in projected {
                    let field = &v_info.fields[field_index];
                    let field_subject = &opened.fields[field_index];
                    let child = if argument.punned && binding_mode.forbids_bindings() {
                        emit_matches_binding_not_allowed(ctx, "punned binding argument is not allowed in `matches`; use `_`", argument.range);
                        PatternResolution::Wildcard
                    } else {
                        resolve_pattern_with_mode(ctx, &argument.pattern, field_subject, &mut local_bindings, binding_mode.detached())
                    };
                    resolved_fields.push(ResolvedFieldPattern {
                        field: field.id.clone(),
                        field_type: TypeKnowledge::established(field_subject.canonical, EvidenceOrigin::PatternDecomposition),
                        local_type: Some(field_subject.local.clone()),
                        child: Box::new(child),
                    });
                }

                if !candidate_resolutions
                    .iter()
                    .any(|existing: &ResolvedVariantCandidate| existing.variant == *variant_id && existing.exact_case == exact_case)
                {
                    candidate_resolutions.push(ResolvedVariantCandidate {
                        variant: variant_id.clone(),
                        exact_case,
                        fields: resolved_fields.into_boxed_slice(),
                        proof,
                        case_instantiation: Some(case_instantiation),
                    });
                    candidate_bindings.push(local_bindings);
                }
            }
        }

        if !matched_any_variant {
            if matching_base_variants.is_empty() {
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
                    format!("no variant `{}` exists on enum `{}`", variant_pat.base, owner_decl.name),
                    variant_pat.range,
                ));
            } else if had_shape_or_label_match {
                // Matching variant existed in shape/label, but was refuted by GADT typing
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::MatchPatternContradictory,
                    format!("variant `{}` cannot match the scrutinee type (refuted by GADT refinement)", variant_pat.base),
                    variant_pat.range,
                ));
            } else if had_arity_mismatch {
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::MatchPatternArityMismatch,
                    format!("pattern for variant `{}` has incorrect argument arity", variant_pat.base),
                    variant_pat.range,
                ));
            } else if had_field_mismatch {
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::MatchPatternFieldMismatch,
                    format!("pattern for variant `{}` has invalid field labels", variant_pat.base),
                    variant_pat.range,
                ));
            } else {
                ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                    ctx.current_module.clone(),
                    crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
                    format!("no variant `{}` matches the given pattern selector", variant_pat.base),
                    variant_pat.range,
                ));
            }
        }
    }

    let active_candidate_bindings: Vec<Vec<PatternBindingResolution>> = candidate_bindings.iter().filter(|alt| !alt.is_empty()).cloned().collect();
    let bindings_to_commit = if active_candidate_bindings.is_empty() {
        &candidate_bindings[..]
    } else {
        &active_candidate_bindings[..]
    };

    let replacements = commit_shared_bindings(
        ctx,
        bindings_to_commit,
        bindings,
        variant_pat.range,
        binding_mode,
        crate::diagnostic::DiagnosticCode::MatchPatternOrBindingMismatch,
        "variant candidate alternatives must introduce the same binding names",
    );
    for candidate in &mut candidate_resolutions {
        for field in candidate.fields.iter_mut() {
            remap_pattern_bindings(&mut field.child, &replacements);
        }
    }

    let family = if candidate_resolutions.len() == 1 {
        candidate_resolutions
            .first()
            .and_then(|cand| enum_table.as_ref().and_then(|table| table.variants.get(&cand.variant)))
            .and_then(|v_info| v_info.family.clone())
            .or_else(|| Some(VariantFamilyId::new(owner_decl.clone(), variant_pat.base.clone())))
    } else {
        None
    };

    ResolvedVariantPattern {
        owner: Some(owner_decl.clone()),
        family,
        owner_candidates: Box::new([owner_decl]),
        selector: constraint,
        candidates: candidate_resolutions.into_boxed_slice(),
        blocked,
    }
}

fn matches_variant_info(
    v_info: &crate::enum_semantics::VariantInfo,
    base_name: &str,
    constraint: &VariantSelectorConstraint,
    variant_pat: &VariantPattern,
) -> bool {
    let matches_base = match &v_info.id.selector.base {
        SelectorBase::Named(name) => name == base_name,
        _ => false,
    };
    if !matches_base {
        return false;
    }
    variant_projection_bindings(v_info, constraint, variant_pat).is_some()
}

/// Match constructor-shaped patterns against the observable payload, while
/// retaining exact constructor identity and original field IDs for lowering.
/// A whole-family observation binds no payload, including hidden state.
fn variant_projection_bindings<'a>(
    info: &crate::enum_semantics::VariantInfo,
    constraint: &VariantSelectorConstraint,
    pattern: &'a VariantPattern,
) -> Option<Vec<(usize, &'a telos_ast::ast::VariantPatternArgument)>> {
    match &pattern.mode {
        VariantPatternMode::Singleton => {
            return (info.id.selector.kind == SelectorKind::Getter).then(Vec::new);
        }
        VariantPatternMode::WholeFamily { .. } => return Some(Vec::new()),
        _ if info.id.selector.kind != SelectorKind::Method => return None,
        _ => {}
    }
    let visible = info.projected_fields().collect::<Vec<_>>();
    let projected_selector = info.projected_selector().ok()?;
    let mut used = BTreeSet::new();
    let mut bindings = Vec::new();
    let mut add = |argument: &'a telos_ast::ast::VariantPatternArgument, ordinal: usize| -> Option<()> {
        // A selector coordinate is not a getter or backing-slot name.
        let (index, field) = visible.get(ordinal)?;
        if field.external_label.as_deref() != argument.label.as_deref() {
            return None;
        }
        if !used.insert(*index) {
            return None;
        }
        bindings.push((*index, argument));
        Some(())
    };
    match &pattern.mode {
        VariantPatternMode::ExactCall { arguments } => {
            let VariantSelectorConstraint::Exact(selector) = constraint else {
                return None;
            };
            if selector != &projected_selector || arguments.len() != visible.len() {
                return None;
            }
            for (ordinal, argument) in arguments.iter().enumerate() {
                add(argument, ordinal)?;
            }
        }
        VariantPatternMode::CallablePattern { prefix, suffix, .. } => {
            let VariantSelectorConstraint::Pattern(selector) = constraint else {
                return None;
            };
            if !selector.matches(&projected_selector) || prefix.len() + suffix.len() > visible.len() {
                return None;
            }
            for (ordinal, argument) in prefix.iter().enumerate() {
                add(argument, ordinal)?;
            }
            for (offset, argument) in suffix.iter().enumerate() {
                add(argument, visible.len() - suffix.len() + offset)?;
            }
        }
        _ => return None,
    }
    Some(bindings)
}

/// Carries uncertainty from nested pattern observations into their owning match.
pub(crate) fn blocked_reason_for_resolution(resolution: &PatternResolution) -> Option<&crate::types::outcome::BlockReason> {
    match resolution {
        PatternResolution::TypeTest(pattern) => pattern.classification.as_ref().err().or_else(|| blocked_reason_for_resolution(&pattern.inner)),
        PatternResolution::Variant(variant) => variant.blocked.as_ref().or_else(|| {
            variant
                .candidates
                .iter()
                .flat_map(|candidate| candidate.fields.iter())
                .find_map(|field| blocked_reason_for_resolution(&field.child))
        }),
        PatternResolution::Or(pattern) => pattern.alternatives.iter().find_map(|alt| blocked_reason_for_resolution(&alt.pattern)),
        PatternResolution::Product(product) => product
            .blocked
            .as_ref()
            .or_else(|| product.fields.iter().find_map(|field| blocked_reason_for_resolution(&field.child))),
        PatternResolution::Tuple(tuple) => tuple
            .positional
            .iter()
            .find_map(|entry| blocked_reason_for_resolution(&entry.child))
            .or_else(|| match tuple.positional_rest.as_ref() {
                Some(TupleRestResolution::Capture { pattern, .. }) => blocked_reason_for_resolution(pattern),
                _ => None,
            })
            .or_else(|| tuple.labeled.iter().find_map(|entry| blocked_reason_for_resolution(&entry.child)))
            .or_else(|| match tuple.labeled_rest.as_ref() {
                Some(TupleRestResolution::Capture { pattern, .. }) => blocked_reason_for_resolution(pattern),
                _ => None,
            })
            .or_else(|| match tuple.complete_rest.as_ref() {
                Some(TupleRestResolution::Capture { pattern, .. }) => blocked_reason_for_resolution(pattern),
                _ => None,
            }),
        PatternResolution::Sequence(pattern) => pattern
            .blocked
            .as_ref()
            .or_else(|| pattern.prefix.iter().find_map(blocked_reason_for_resolution))
            .or_else(|| match pattern.rest.as_ref() {
                Some(SequenceRestResolution::Capture { pattern, .. }) => blocked_reason_for_resolution(pattern),
                _ => None,
            }),
        PatternResolution::Record(rec) => rec
            .fields
            .iter()
            .find_map(|field| blocked_reason_for_resolution(&field.child))
            .or_else(|| match rec.rest.as_ref() {
                Some(RecordRestResolution::Capture { pattern, .. }) => blocked_reason_for_resolution(pattern),
                _ => None,
            }),
        PatternResolution::Map(map) => map.entries.iter().find_map(|entry| blocked_reason_for_resolution(&entry.child)),
        PatternResolution::Wildcard
        | PatternResolution::Literal(_)
        | PatternResolution::Range(_)
        | PatternResolution::Selector(_)
        | PatternResolution::SelectorPattern(_)
        | PatternResolution::Binding { .. } => None,
    }
}

/// Lowers a resolved pattern into query-local coverage arena nodes.
pub(crate) fn coverage_pattern_for_resolution(
    arena: &mut crate::checker::coverage::CoveragePatternArena,
    resolution: &PatternResolution,
) -> crate::checker::coverage::CoveragePatternId {
    match resolution {
        PatternResolution::Wildcard | PatternResolution::Binding { .. } => arena.wildcard(),
        PatternResolution::TypeTest(pattern) => match &pattern.classification {
            Ok(crate::checker::type_test::TypeTestClassification::ProvenTrue) => coverage_pattern_for_resolution(arena, &pattern.inner),
            Ok(crate::checker::type_test::TypeTestClassification::ProvenFalse) => arena.alloc(crate::checker::coverage::CoveragePattern::Impossible),
            Ok(crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::RuntimeCarrier {
                bound,
                ..
            })) => {
                let inner = coverage_pattern_for_resolution(arena, &pattern.inner);
                arena.alloc(crate::checker::coverage::CoveragePattern::BoundedTypePredicate { bound: *bound, inner })
            }
            Ok(crate::checker::type_test::TypeTestClassification::Runtime(_)) => {
                let inner = coverage_pattern_for_resolution(arena, &pattern.inner);
                match pattern.target {
                    crate::checker::type_test::CheckedMembershipTarget::StaticType(target) => {
                        arena.alloc(crate::checker::coverage::CoveragePattern::TypePredicate { target, inner })
                    }
                    crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => {
                        arena.alloc(crate::checker::coverage::CoveragePattern::BoundedTypePredicate { bound: upper_bound, inner })
                    }
                }
            }
            Err(reason) => arena.alloc(crate::checker::coverage::CoveragePattern::Blocked(reason.clone())),
        },
        PatternResolution::Literal(ResolvedLiteralPattern::Bool(value)) => arena.alloc(crate::checker::coverage::CoveragePattern::Bool(*value)),
        PatternResolution::Literal(ResolvedLiteralPattern::Char(value)) => arena.alloc(crate::checker::coverage::CoveragePattern::Char(*value)),
        PatternResolution::Literal(ResolvedLiteralPattern::Int(value)) => arena.alloc(crate::checker::coverage::CoveragePattern::Int(value.to_bigint())),
        PatternResolution::Literal(ResolvedLiteralPattern::String(value)) => arena.alloc(crate::checker::coverage::CoveragePattern::String(value.clone())),
        PatternResolution::Literal(ResolvedLiteralPattern::Symbol(value)) => arena.alloc(crate::checker::coverage::CoveragePattern::Symbol(value.clone())),
        PatternResolution::Literal(ResolvedLiteralPattern::Unit) => arena.alloc(crate::checker::coverage::CoveragePattern::Tuple(Box::new([]))),
        PatternResolution::Range(crate::match_semantics::ResolvedRangePattern::Int { start, end, inclusive }) => {
            match crate::checker::coverage::intervals::IntInterval::from_bounds(
                start.as_ref().map(|v| v.to_bigint()),
                end.as_ref().map(|v| v.to_bigint()),
                *inclusive,
            ) {
                Some(interval) => arena.alloc(crate::checker::coverage::CoveragePattern::IntRange(interval)),
                None => arena.alloc(crate::checker::coverage::CoveragePattern::Impossible),
            }
        }
        PatternResolution::Range(crate::match_semantics::ResolvedRangePattern::Char { start, end, inclusive }) => {
            match crate::checker::coverage::intervals::CharInterval::from_bounds(*start, *end, *inclusive) {
                Some(interval) => arena.alloc(crate::checker::coverage::CoveragePattern::CharRange(interval)),
                None => arena.alloc(crate::checker::coverage::CoveragePattern::Impossible),
            }
        }
        PatternResolution::Selector(selector) => arena.alloc(crate::checker::coverage::CoveragePattern::Selector(selector.clone())),
        PatternResolution::SelectorPattern(pattern) => arena.alloc(crate::checker::coverage::CoveragePattern::SelectorPattern(pattern.clone())),
        PatternResolution::Variant(variant) => {
            if variant.candidates.len() <= 1 {
                let (candidates, exact_cases, fields) = if let Some(cand) = variant.candidates.first() {
                    let arity = cand.variant.selector.parameter_count();
                    let mut fields = vec![arena.wildcard(); arity];
                    for f in cand.fields.iter() {
                        let idx = f.field.index as usize;
                        if idx < fields.len() {
                            fields[idx] = coverage_pattern_for_resolution(arena, &f.child);
                        }
                    }
                    (
                        vec![cand.variant.clone()].into_boxed_slice(),
                        vec![cand.exact_case].into_boxed_slice(),
                        fields.into_boxed_slice(),
                    )
                } else {
                    (Vec::new().into_boxed_slice(), Vec::new().into_boxed_slice(), Vec::new().into_boxed_slice())
                };
                arena.alloc(crate::checker::coverage::CoveragePattern::Variant {
                    candidates,
                    exact_cases,
                    fields,
                })
            } else {
                let alts: Box<[crate::checker::coverage::CoveragePatternId]> = variant
                    .candidates
                    .iter()
                    .map(|cand| {
                        let arity = cand.variant.selector.parameter_count();
                        let mut fields = vec![arena.wildcard(); arity];
                        for f in cand.fields.iter() {
                            let idx = f.field.index as usize;
                            if idx < fields.len() {
                                fields[idx] = coverage_pattern_for_resolution(arena, &f.child);
                            }
                        }
                        arena.alloc(crate::checker::coverage::CoveragePattern::Variant {
                            candidates: Box::new([cand.variant.clone()]),
                            exact_cases: Box::new([cand.exact_case]),
                            fields: fields.into_boxed_slice(),
                        })
                    })
                    .collect();
                arena.alloc(crate::checker::coverage::CoveragePattern::Or(alts))
            }
        }
        PatternResolution::Product(product) => {
            let fields = product
                .fields
                .iter()
                .map(|field| (field.component.index as usize, coverage_pattern_for_resolution(arena, &field.child)))
                .collect();
            arena.alloc(crate::checker::coverage::CoveragePattern::Product { ty: product.ty, fields })
        }
        PatternResolution::Tuple(tuple) => {
            let has_rest = tuple.positional_rest.is_some() || tuple.labeled_rest.is_some() || tuple.complete_rest.is_some();
            let all_indexed = tuple.positional.iter().all(|e| e.component_index.is_some()) && tuple.labeled.iter().all(|e| e.component_index.is_some());
            if !all_indexed {
                let positional = tuple.positional.iter().map(|e| coverage_pattern_for_resolution(arena, &e.child)).collect();
                let labeled = tuple
                    .labeled
                    .iter()
                    .map(|e| (e.label.clone(), coverage_pattern_for_resolution(arena, &e.child)))
                    .collect();
                return arena.alloc(crate::checker::coverage::CoveragePattern::TupleLabeled {
                    positional,
                    labeled,
                    open: has_rest,
                });
            }
            let mut fields: Vec<_> = tuple
                .positional
                .iter()
                .filter_map(|entry| entry.component_index.map(|index| (index, coverage_pattern_for_resolution(arena, &entry.child))))
                .collect();
            fields.extend(
                tuple
                    .labeled
                    .iter()
                    .filter_map(|entry| entry.component_index.map(|index| (index, coverage_pattern_for_resolution(arena, &entry.child)))),
            );
            if has_rest {
                arena.alloc(crate::checker::coverage::CoveragePattern::TupleOpen(fields.into_boxed_slice()))
            } else {
                arena.alloc(crate::checker::coverage::CoveragePattern::Tuple(fields.into_boxed_slice()))
            }
        }
        PatternResolution::Sequence(seq) => {
            if let Some(reason) = &seq.blocked {
                return arena.alloc(crate::checker::coverage::CoveragePattern::Blocked(reason.clone()));
            }
            if seq.impossible {
                return arena.alloc(crate::checker::coverage::CoveragePattern::Impossible);
            }
            let prefix = seq.prefix.iter().map(|elem| coverage_pattern_for_resolution(arena, elem)).collect();
            let rest = seq.rest.as_ref().map(|r| match r {
                SequenceRestResolution::Discard => arena.wildcard(),
                SequenceRestResolution::Capture { pattern, .. } => coverage_pattern_for_resolution(arena, pattern),
            });
            arena.alloc(crate::checker::coverage::CoveragePattern::List { prefix, rest })
        }
        PatternResolution::Or(or_pat) => {
            let alternatives = or_pat
                .alternatives
                .iter()
                .map(|alt| coverage_pattern_for_resolution(arena, &alt.pattern))
                .collect();
            arena.alloc(crate::checker::coverage::CoveragePattern::Or(alternatives))
        }
        PatternResolution::Record(rec) => {
            let fields = rec
                .fields
                .iter()
                .map(|f| (f.key.clone(), coverage_pattern_for_resolution(arena, &f.child)))
                .collect();
            let rest = rec.rest.as_ref().map(|r| match r {
                RecordRestResolution::Discard => None,
                RecordRestResolution::Capture { pattern, .. } => Some(coverage_pattern_for_resolution(arena, pattern)),
            });
            arena.alloc(crate::checker::coverage::CoveragePattern::Record { fields, rest })
        }
        PatternResolution::Map(map) => match map.mode {
            MapPatternMode::ExactEmpty => arena.alloc(crate::checker::coverage::CoveragePattern::MapEmpty),
            MapPatternMode::AnyMap => arena.alloc(crate::checker::coverage::CoveragePattern::MapAny),
            MapPatternMode::RequiredSubset => {
                let entries = map.entries.iter().map(|e| coverage_pattern_for_resolution(arena, &e.child)).collect();
                arena.alloc(crate::checker::coverage::CoveragePattern::MapSubset { entries })
            }
        },
    }
}

/// Returns `true` when `resolution` contains any runtime `TestOf<B>` carrier
/// check. Negative branch exclusion MUST be suppressed when this is true
/// (`match-predicate.md` §5, `type-tests.md` §25).
pub(crate) fn pattern_contains_runtime_carrier(resolution: &PatternResolution) -> bool {
    match resolution {
        PatternResolution::TypeTest(tt) => {
            matches!(tt.target, crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding { .. }) || pattern_contains_runtime_carrier(&tt.inner)
        }
        PatternResolution::Or(or_pat) => or_pat.alternatives.iter().any(|alt| pattern_contains_runtime_carrier(&alt.pattern)),
        PatternResolution::Variant(variant) => variant
            .candidates
            .iter()
            .any(|cand| cand.fields.iter().any(|field| pattern_contains_runtime_carrier(&field.child))),
        PatternResolution::Product(product) => product.fields.iter().any(|field| pattern_contains_runtime_carrier(&field.child)),
        PatternResolution::Tuple(tuple) => {
            tuple.positional.iter().any(|e| pattern_contains_runtime_carrier(&e.child))
                || tuple.labeled.iter().any(|e| pattern_contains_runtime_carrier(&e.child))
                || matches!(&tuple.positional_rest, Some(TupleRestResolution::Capture { pattern, .. }) if pattern_contains_runtime_carrier(pattern))
                || matches!(&tuple.labeled_rest, Some(TupleRestResolution::Capture { pattern, .. }) if pattern_contains_runtime_carrier(pattern))
                || matches!(&tuple.complete_rest, Some(TupleRestResolution::Capture { pattern, .. }) if pattern_contains_runtime_carrier(pattern))
        }
        PatternResolution::Sequence(seq) => {
            seq.prefix.iter().any(pattern_contains_runtime_carrier)
                || matches!(&seq.rest, Some(SequenceRestResolution::Capture { pattern, .. }) if pattern_contains_runtime_carrier(pattern))
        }
        PatternResolution::Record(rec) => {
            rec.fields.iter().any(|f| pattern_contains_runtime_carrier(&f.child))
                || matches!(&rec.rest, Some(RecordRestResolution::Capture { pattern, .. }) if pattern_contains_runtime_carrier(pattern))
        }
        PatternResolution::Map(map) => map.entries.iter().any(|e| pattern_contains_runtime_carrier(&e.child)),
        PatternResolution::Wildcard
        | PatternResolution::Literal(_)
        | PatternResolution::Range(_)
        | PatternResolution::Selector(_)
        | PatternResolution::SelectorPattern(_)
        | PatternResolution::Binding { .. } => false,
    }
}

/// Computes the sound narrowed type of `subject` when `resolution` FAILS to match
/// (`CurrentType \ space(P)`). Returns `None` when `resolution` contains a runtime
/// `TestOf<B>` carrier, when exclusion is blocked, or when the complement cannot be
/// narrowed to a strictly smaller type.
pub(crate) fn pattern_negative_refinement_type(ctx: &mut CheckingContext<'_>, subject: &CoverageSubject, resolution: &PatternResolution) -> Option<TypeId> {
    if pattern_contains_runtime_carrier(resolution) {
        return None;
    }

    // Collect candidate member types to test against `resolution`:
    // - Unions split into their union members.
    // - Closed enums split into their exact variant cases (e.g., `Option<T>` -> `[None, Some<T>]`).
    let members: Vec<TypeId> = match ctx.store.get(subject.canonical).clone() {
        TypeData::Union(ms) if ms.len() > 1 => ms.to_vec(),
        _ => {
            let (decl, _) = ctx.store.applied_nominal_static_parts(subject.canonical)?;
            let enum_info = ctx.enum_table.and_then(|table| table.enums.get(&decl)).cloned()?;
            if enum_info.variants.is_empty() {
                return None;
            }
            let mut cases = Vec::with_capacity(enum_info.variants.len());
            for variant_id in &enum_info.variants {
                let var_info = ctx.enum_table.and_then(|table| table.variants.get(variant_id)).cloned()?;
                match crate::checker::coverage::domain::open_variant_case(
                    ctx.declarations,
                    ctx.store,
                    &ctx.hierarchy,
                    &mut ctx.rigids,
                    subject,
                    &var_info,
                    &ctx.control,
                ) {
                    crate::checker::coverage::domain::VariantOpenOutcome::Refuted => continue,
                    crate::checker::coverage::domain::VariantOpenOutcome::Blocked(_) => return None,
                    crate::checker::coverage::domain::VariantOpenOutcome::Reachable(opened) => cases.push(opened.exact_case),
                }
            }
            if cases.len() <= 1 {
                return None;
            }
            cases
        }
    };

    let mut remaining = Vec::with_capacity(members.len());
    let mut excluded_any = false;
    for member in members {
        let member_subject = CoverageSubject::canonical(member);
        let mut engine = crate::checker::coverage::CoverageEngine::new(member_subject, ctx.control.clone());
        let cov_pat = coverage_pattern_for_resolution(engine.arena_mut(), resolution);
        let usefulness = engine.classify_arm(
            ctx.declarations,
            ctx.store,
            &ctx.hierarchy,
            &mut ctx.rigids,
            ctx.enum_table,
            ctx.data_table,
            cov_pat,
        );
        if usefulness == PatternUsefulness::Impossible {
            remaining.push(member);
            continue;
        }
        engine.commit_arm(cov_pat);
        match engine.finalize_exhaustiveness(ctx.declarations, ctx.store, &ctx.hierarchy, &mut ctx.rigids, ctx.enum_table, ctx.data_table) {
            crate::match_semantics::ExhaustivenessResult::Proven => {
                excluded_any = true;
            }
            crate::match_semantics::ExhaustivenessResult::Missing(_) => {
                remaining.push(member);
            }
            crate::match_semantics::ExhaustivenessResult::Blocked(_) => {
                return None;
            }
        }
    }

    if excluded_any && !remaining.is_empty() {
        Some(ctx.store.union(&remaining))
    } else {
        None
    }
}
