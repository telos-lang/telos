use std::collections::{BTreeMap, BTreeSet};
use telos_ast::ast::{Pattern, TuplePatternEntry, VariantPattern, VariantPatternMode};
use telos_ast::selector::{selector_from_exact_variant_pattern, selector_pattern_from_variant_pattern};
use telos_common::range::SourceRange;
use telos_common::selector::{Selector, SelectorBase, SelectorKind};

use crate::checker::context::CheckingContext;
use crate::enum_semantics::VariantShape;
use crate::identity::{BindingId, DeclarationId, VariantFamilyId};
use crate::match_semantics::{
    PatternBindingResolution, PatternResolution, ResolvedFieldPattern, ResolvedListPattern, ResolvedOrPattern, ResolvedTypeTestPattern,
    ResolvedVariantCandidate, ResolvedVariantPattern, VariantSelectorConstraint,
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

/// Check whether this declaration uses nominal product observation rather than
/// the legacy anonymous destructuring path. Detached bindings are committed
/// only after the complete pattern is proven irrefutable.
pub(crate) fn resolve_declaration_product(
    ctx: &mut CheckingContext<'_>,
    pattern: &Pattern,
    knowledge: &TypeKnowledge,
    local_type: Option<LocalType>,
) -> Option<(PatternResolution, Vec<PatternBindingResolution>)> {
    let nominal = match pattern {
        Pattern::QualifiedProduct { .. } => true,
        Pattern::Tuple { .. } | Pattern::Record { .. } => knowledge
            .ty()
            .and_then(|ty| ctx.store.nominal_origin_declaration(ty).cloned())
            .and_then(|owner| ctx.data_info(&owner))
            .is_some_and(|info| info.static_data.is_none()),
        Pattern::Variant(pattern) if pattern.owner.is_none() => ctx
            .resolve_type_name(&pattern.base)
            .and_then(|owner| ctx.data_info(&owner))
            .is_some_and(|info| info.static_data.is_none()),
        _ => false,
    };
    if !nominal {
        return None;
    }
    let invalid = |ctx: &mut CheckingContext<'_>| {
        ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
            ctx.current_module.clone(),
            crate::diagnostic::DiagnosticCode::DeclarationPatternRefutable,
            "nominal declaration destructuring must be statically irrefutable",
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
    // The existing declaration rules do not admit variant, literal, or
    // disjunctive subpatterns. This initial lane also requires every nested
    // observation to be certified nominal product structure.
    fn declaration_shape(pattern: &PatternResolution) -> bool {
        match pattern {
            PatternResolution::Wildcard | PatternResolution::Binding { .. } => true,
            PatternResolution::Product(product) => product.blocked.is_none() && product.fields.iter().all(|field| declaration_shape(&field.child)),
            _ => false,
        }
    }
    if !matches!(resolution, PatternResolution::Product(_)) || !declaration_shape(&resolution) {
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

/// Returns the element and `*rest` types a list pattern binds from `subject`.
///
/// A list pattern reads a `List`, `Array`, or `Vector` through `size` and
/// `at(_)` and always builds `*rest` as a fresh `List`, so every family binds
/// `T` and `List<T>`.
pub(crate) fn sequence_pattern_types(ctx: &mut CheckingContext<'_>, subject: TypeId) -> Option<(TypeId, TypeId)> {
    let (declaration, arguments) = ctx.store.applied_nominal_static_parts(subject)?;
    if declaration != ctx.core_ids.list && declaration != ctx.core_ids.array && declaration != ctx.core_ids.vector {
        return None;
    }
    let element = arguments.first().cloned()?.as_type_id()?;
    let list_origin = ctx.core_type(&ctx.core_ids.list.clone())?;
    let rest = ctx.store.apply_type_form(list_origin, &[element]).ok()?;
    Some((element, rest))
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
        Pattern::Char { value, .. } => PatternResolution::Char(*value),
        Pattern::Name { name, range } => {
            if let Some(var_res) = try_resolve_contextual_singleton(ctx, name, *range, subject) {
                PatternResolution::Variant(var_res)
            } else {
                bind_name_pattern(ctx, name, *range, subject, bindings, binding_mode)
            }
        }
        Pattern::TypeTest {
            name,
            name_range,
            target,
            range,
            ..
        } => bind_type_test_pattern(ctx, name, *name_range, target, *range, subject, bindings, binding_mode),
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
            let mut engine = crate::checker::coverage::CoverageEngine::new(subject.clone(), ctx.control.clone());
            let mut prior_coverage_alts = Vec::new();

            for alternative in alternatives {
                let mut local_bindings = Vec::new();
                let resolution = resolve_pattern_with_mode(ctx, alternative, subject, &mut local_bindings, BindingMode::Detached);

                if let Some(reason) = blocked_reason_for_resolution(&resolution) {
                    engine.retain_blocked(reason.clone());
                }
                let cov_alt = coverage_pattern_for_resolution(engine.arena_mut(), &resolution);
                let usefulness = engine.check_or_alternative(
                    ctx.declarations,
                    ctx.store,
                    &ctx.hierarchy,
                    &mut ctx.rigids,
                    ctx.enum_table,
                    ctx.data_table,
                    &prior_coverage_alts,
                    cov_alt,
                );
                if usefulness == crate::match_semantics::PatternUsefulness::Redundant {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchPatternOrRedundant,
                        "redundant or-pattern alternative: earlier alternatives already cover its reachable value space",
                        *range,
                    ));
                } else if usefulness == crate::match_semantics::PatternUsefulness::Impossible
                    && !pattern_is_variant_of_scrutinee_family(ctx.store, &resolution, subject.canonical)
                {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchPatternImpossible,
                        "impossible or-pattern alternative: it cannot match any value of the scrutinee type",
                        alternative.range(),
                    ));
                }
                prior_coverage_alts.push(cov_alt);

                resolved_alternatives.push(resolution);
                alternative_bindings.push(local_bindings);
            }

            let active_bindings: Vec<Vec<PatternBindingResolution>> = alternative_bindings.iter().filter(|alt| !alt.is_empty()).cloned().collect();
            let bindings_to_commit = if active_bindings.is_empty() {
                &alternative_bindings[..]
            } else {
                &active_bindings[..]
            };

            let replacements = commit_shared_bindings(
                ctx,
                bindings_to_commit,
                bindings,
                *range,
                binding_mode,
                crate::diagnostic::DiagnosticCode::MatchPatternOrBindingMismatch,
                "or-pattern alternatives must introduce the same binding names",
            );
            for resolution in &mut resolved_alternatives {
                remap_pattern_bindings(resolution, &replacements);
            }

            PatternResolution::Or(ResolvedOrPattern {
                alternatives: resolved_alternatives.into_boxed_slice(),
            })
        }
        Pattern::Tuple { entries, range } => {
            use crate::data_semantics::DataProjectionCoordinate;
            let mut ordinal = 0;
            let coordinates = entries
                .iter()
                .map(|entry| match entry {
                    TuplePatternEntry::Positional { pattern, .. } => {
                        let coordinate = DataProjectionCoordinate::Positional(ordinal);
                        ordinal += 1;
                        (coordinate, pattern)
                    }
                    TuplePatternEntry::Labeled { label, pattern, .. } => (DataProjectionCoordinate::Labeled(label.clone().into_boxed_str()), pattern),
                })
                .collect::<Vec<_>>();
            if let Some(product) = resolve_contextual_product(
                ctx,
                subject,
                &coordinates,
                *range,
                crate::data_semantics::DataShape::Tuple,
                true,
                bindings,
                binding_mode,
            ) {
                return product;
            }
            let mut tuple_res = Vec::with_capacity(entries.len());
            let mut positional_index = 0usize;
            for entry in entries {
                let (coordinate, _label, child) = match entry {
                    TuplePatternEntry::Positional { pattern, .. } => {
                        let index = positional_index;
                        positional_index += 1;
                        (crate::match_semantics::TuplePatternCoordinate::Positional { index }, None, pattern)
                    }
                    TuplePatternEntry::Labeled { label, pattern, .. } => (
                        crate::match_semantics::TuplePatternCoordinate::Labeled {
                            label: label.clone().into_boxed_str(),
                        },
                        Some(label.as_str()),
                        pattern,
                    ),
                };
                let (physical_index, elem_ty, elem_local_ty) =
                    tuple_component(ctx.store, &subject.local, subject.canonical, &coordinate).unwrap_or_else(|| {
                        let fallback = ctx.core_type(&ctx.core_ids.object.clone()).unwrap_or(subject.canonical);
                        (None, fallback, LocalType::Canonical(fallback))
                    });
                let elem_subject = CoverageSubject::from_parts(elem_ty, elem_local_ty);
                let elem_res = resolve_pattern_with_mode(ctx, child, &elem_subject, bindings, binding_mode);
                tuple_res.push(crate::match_semantics::ResolvedTuplePatternEntry {
                    coordinate,
                    component_index: physical_index,
                    child: elem_res,
                });
            }
            PatternResolution::Tuple(tuple_res.into_boxed_slice())
        }
        Pattern::List { elements, rest, .. } => {
            let sequence_types = sequence_pattern_types(ctx, subject.canonical);
            let elem_ty = sequence_types
                .map(|(element, _)| element)
                .or_else(|| ctx.core_type(&ctx.core_ids.object.clone()))
                .unwrap_or(subject.canonical);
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
            let rest_res = rest.as_ref().map(|rest_pattern| {
                // `*rest` binds the remaining sequence, not one element. A List
                // subject keeps its own root so binding knowledge and
                // residual-space elimination agree; other families bind the
                // fresh `List<T>` that the pattern builds.
                let rest_subject = match sequence_types {
                    Some((_, rest_ty)) if rest_ty != subject.canonical => CoverageSubject::from_parts(rest_ty, LocalType::Canonical(rest_ty)),
                    _ => subject.clone(),
                };
                Box::new(resolve_pattern_with_mode(ctx, rest_pattern, &rest_subject, bindings, binding_mode))
            });

            PatternResolution::List(ResolvedListPattern {
                prefix: prefix_res.into_boxed_slice(),
                rest: rest_res,
            })
        }
        Pattern::Record { entries, rest, range } => {
            use crate::data_semantics::DataProjectionCoordinate;
            let coordinates = entries
                .iter()
                .map(|entry| {
                    (
                        DataProjectionCoordinate::Key(crate::field_key::FieldKey::symbol(entry.label().unwrap_or(""))),
                        &entry.pattern,
                    )
                })
                .collect::<Vec<_>>();
            if let Some(product) = resolve_contextual_product(
                ctx,
                subject,
                &coordinates,
                *range,
                crate::data_semantics::DataShape::Record,
                rest.is_none(),
                bindings,
                binding_mode,
            ) {
                return product;
            }
            let record_res = resolve_record_pattern(ctx, entries, *range, subject, bindings, binding_mode);
            if let Some(rest_pat) = rest {
                let remainder_ty = match ctx.store.get(subject.canonical).clone() {
                    TypeData::Record(row_id) => {
                        let row = ctx.store.record_row(row_id).clone();
                        let remainder_fields: Vec<crate::types::row::RecordRowField> = row
                            .fields
                            .iter()
                            .filter(|f| {
                                !entries
                                    .iter()
                                    .any(|e| e.label().is_some_and(|name| f.key == crate::field_key::FieldKey::symbol(name)))
                            })
                            .cloned()
                            .collect();
                        let remainder_row_id = ctx.store.record_row_checked(remainder_fields, row.tail).unwrap_or(row_id);
                        ctx.store.intern_with_kind(TypeData::Record(remainder_row_id), KindId::TYPE)
                    }
                    _ => subject.canonical,
                };
                let rest_subject = CoverageSubject::from_parts(remainder_ty, LocalType::Canonical(remainder_ty));
                let _ = resolve_pattern_with_mode(ctx, rest_pat, &rest_subject, bindings, binding_mode);
            }
            record_res
        }
        Pattern::Map { entries, range } => resolve_map_pattern(ctx, entries, *range, subject, bindings, binding_mode),
    }
}

fn tuple_component(
    store: &crate::types::store::TypeStore,
    local: &LocalType,
    canonical: TypeId,
    coordinate: &crate::match_semantics::TuplePatternCoordinate,
) -> Option<(Option<usize>, TypeId, LocalType)> {
    let element_index = tuple_component_index(store, canonical, coordinate)?;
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

pub(crate) fn tuple_component_index(
    store: &crate::types::store::TypeStore,
    canonical: TypeId,
    coordinate: &crate::match_semantics::TuplePatternCoordinate,
) -> Option<usize> {
    let TypeData::Tuple(tuple) = store.get(canonical) else {
        return None;
    };
    match coordinate {
        crate::match_semantics::TuplePatternCoordinate::Positional { index } => tuple
            .elements
            .iter()
            .enumerate()
            .filter(|(_, element)| element.label.is_none())
            .nth(*index)
            .map(|(index, _)| index),
        crate::match_semantics::TuplePatternCoordinate::Labeled { label } => {
            tuple.elements.iter().position(|element| element.label.as_deref() == Some(label.as_ref()))
        }
    }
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
        let relation = ctx.control.relation(|budget, cancellation| {
            crate::types::relation::check_subtype_bounded(ctx.store, &ctx.hierarchy, ty, subject.canonical, budget, cancellation)
        });
        if !matches!(relation, RelationOutcome::Proven { .. }) {
            return None;
        }
        let target_subject = CoverageSubject::canonical(ty);
        let (topology, entries, complete) = match shape {
            Pattern::Tuple { entries, .. } => {
                let mut ordinal = 0;
                let entries = entries
                    .iter()
                    .map(|entry| match entry {
                        TuplePatternEntry::Positional { pattern, .. } => {
                            let coordinate = C::Positional(ordinal);
                            ordinal += 1;
                            (coordinate, pattern)
                        }
                        TuplePatternEntry::Labeled { label, pattern, .. } => (C::Labeled(label.clone().into_boxed_str()), pattern),
                    })
                    .collect::<Vec<_>>();
                (DataShape::Tuple, entries, true)
            }
            Pattern::Record { entries, rest, .. } => {
                if rest.as_deref().is_some_and(|rest| !matches!(rest, Pattern::Wildcard { .. })) {
                    return None;
                }
                let entries = entries
                    .iter()
                    .map(|entry| (C::Key(crate::field_key::FieldKey::symbol(entry.label().unwrap_or(""))), &entry.pattern))
                    .collect();
                (DataShape::Record, entries, rest.is_none())
            }
            _ => return None,
        };
        resolve_contextual_product(ctx, &target_subject, &entries, range, topology, complete, bindings, binding_mode)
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
    let VariantPatternMode::ExactCall { arguments } = &pattern.mode else {
        return None;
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
            fields: Box::new([]),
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
        true,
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
            fields: Box::new([]),
            blocked: Some(BlockReason::ReflectionBoundary),
        })
    };
    // A rest binding and expansion coordinates require distinct schema evidence.
    // Do not fall through to anonymous Tuple/Record operations for nominal data.
    if !complete
        || info.shape != shape
        || info.shape_template.has_expansions()
        || subject.contains_local_rigids()
        || ctx.store.contains_any_type_parameter(subject.canonical)
    {
        return Some(invalid(ctx));
    }
    let Ok(projection) = NominalProductProjection::form(ctx.store, &info, subject.canonical, |_| true) else {
        return Some(invalid(ctx));
    };
    let coordinates = entries.iter().map(|(coordinate, _)| coordinate.clone()).collect::<Vec<_>>();
    let Ok(selected) = projection.select(&coordinates, true) else {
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
        fields,
        blocked: None,
    }))
}

fn resolve_record_pattern(
    ctx: &mut CheckingContext<'_>,
    entries: &[telos_ast::ast::RecordPatternEntry],
    _range: SourceRange,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    let known_row = match ctx.store.get(subject.canonical).clone() {
        TypeData::Record(row_id) => Some(ctx.store.record_row(row_id).clone()),
        _ => None,
    };
    let mut resolved = Vec::with_capacity(entries.len());

    for entry in entries {
        let label_opt = entry.label();
        let key_opt = label_opt.map(crate::field_key::FieldKey::symbol);
        let field_ty = match (&known_row, key_opt.as_ref()) {
            (Some(row), Some(key)) => match row.find_field(key) {
                Some(ty) => Some(ty),
                None if matches!(row.tail, crate::types::row::RecordRowTail::Closed) => {
                    ctx.emit_diagnostic(crate::diagnostic::SemanticDiagnostic::error_in(
                        ctx.current_module.clone(),
                        crate::diagnostic::DiagnosticCode::MatchPatternFieldMismatch,
                        format!("record field `{}` is not present in scrutinee type", key),
                        entry.range,
                    ));
                    None
                }
                None => None,
            },
            _ => None,
        };
        let child_ty = field_ty.unwrap_or_else(|| conservative_pattern_type(ctx, subject.canonical));
        let child_subject = key_opt
            .as_ref()
            .map(|key| record_field_subject(subject, key, child_ty))
            .unwrap_or_else(|| CoverageSubject::canonical(child_ty));
        let child = resolve_pattern_with_mode(ctx, &entry.pattern, &child_subject, bindings, binding_mode);
        resolved.push(crate::match_semantics::ResolvedRecordFieldPattern {
            label: label_opt.unwrap_or("").into(),
            child: Box::new(child),
        });
    }

    PatternResolution::Record(resolved.into_boxed_slice())
}

fn resolve_map_pattern(
    ctx: &mut CheckingContext<'_>,
    entries: &[telos_ast::ast::MapPatternEntry],
    _range: SourceRange,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    let map_value_ty = ctx.store.applied_nominal_parts(subject.canonical).and_then(|(declaration, arguments)| {
        if declaration == ctx.core_ids.map && arguments.len() == 2 {
            arguments.get(1).copied()
        } else {
            None
        }
    });
    let mut resolved = Vec::with_capacity(entries.len());

    for entry in entries {
        let child_ty = map_value_ty.unwrap_or_else(|| conservative_pattern_type(ctx, subject.canonical));
        let child_subject = CoverageSubject::canonical(child_ty);
        let child = resolve_pattern_with_mode(ctx, &entry.pattern, &child_subject, bindings, binding_mode);
        resolved.push(crate::match_semantics::ResolvedMapEntryPattern {
            key: entry.key.clone(),
            child: Box::new(child),
        });
    }

    PatternResolution::Map(resolved.into_boxed_slice())
}

fn conservative_pattern_type(ctx: &mut CheckingContext<'_>, fallback: TypeId) -> TypeId {
    // Record/map structure is refutable against an opaque receiver. For child
    // recursion we need a canonical type token, but must not claim the field's
    // actual type is known. Object is the least-specific structural fallback
    // available in this checker; its use remains confined to pattern knowledge.
    ctx.core_type(&ctx.core_ids.object.clone()).unwrap_or(fallback)
}

fn record_field_subject(subject: &CoverageSubject, key: &crate::field_key::FieldKey, canonical: TypeId) -> CoverageSubject {
    let local = match &subject.local {
        LocalType::Record(fields) => fields.iter().find(|field| &field.key == key).map(|field| field.ty.clone()),
        _ => None,
    };
    CoverageSubject::from_parts(canonical, local.unwrap_or(LocalType::Canonical(canonical)))
}

fn bind_type_test_pattern(
    ctx: &mut CheckingContext<'_>,
    name: &str,
    name_range: SourceRange,
    target: &telos_ast::ast::TypeAnnotation,
    range: SourceRange,
    subject: &CoverageSubject,
    bindings: &mut Vec<PatternBindingResolution>,
    binding_mode: BindingMode,
) -> PatternResolution {
    use crate::checker::type_test::{TypeTestClassification, classify_pattern_type_test};
    use crate::types::outcome::BlockReason;
    use crate::types::relation;

    // Every binding form shares the same per-alternative name uniqueness rule.
    // In particular, a typed binding must not silently replace an earlier
    // detached binding when an or-pattern later joins its alternatives.
    if let Some(existing) = bindings.iter().find(|binding| binding.name.as_ref() == name).cloned() {
        ctx.emit_diagnostic(
            crate::diagnostic::SemanticDiagnostic::error_in(
                ctx.current_module.clone(),
                crate::diagnostic::DiagnosticCode::MatchPatternDuplicateBinding,
                format!("pattern binds `{name}` more than once in the same alternative"),
                name_range,
            )
            .with_label(existing.source, "first binding in this pattern alternative"),
        );
        return PatternResolution::TypeTest(ResolvedTypeTestPattern {
            binding: existing.binding,
            name: name.into(),
            knowledge: TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::SuppressedByInvalidCause),
            subject_type: subject.canonical,
            target_type: subject.canonical,
            classification: Err(BlockReason::SuppressedDependency),
        });
    }

    let analysis = classify_pattern_type_test(ctx, subject.canonical, target, range);
    let (target_type, classification) = match analysis {
        Some(analysis) => (analysis.target_type, Ok(analysis.classification)),
        None => (subject.canonical, Err(BlockReason::SuppressedDependency)),
    };
    let refined_type = match &classification {
        Err(_) | Ok(TypeTestClassification::ProvenFalse) => target_type,
        Ok(TypeTestClassification::ProvenTrue) => subject.canonical,
        Ok(TypeTestClassification::Runtime(_)) => {
            if relation::is_subtype(ctx.store, &ctx.hierarchy, subject.canonical, target_type) {
                subject.canonical
            } else if relation::is_subtype(ctx.store, &ctx.hierarchy, target_type, subject.canonical) {
                target_type
            } else if let TypeData::Union(members) = ctx.store.get(subject.canonical).clone() {
                let mut overlaps = Vec::new();
                for member in members.iter().copied() {
                    let overlap = if relation::is_subtype(ctx.store, &ctx.hierarchy, member, target_type) {
                        member
                    } else if crate::checker::type_test::prove_disjoint(ctx.store, &ctx.hierarchy, member, target_type) {
                        continue;
                    } else {
                        target_type
                    };
                    if !overlaps.contains(&overlap) {
                        overlaps.push(overlap);
                    }
                }
                if overlaps.is_empty() { target_type } else { ctx.store.union(&overlaps) }
            } else {
                target_type
            }
        }
    };
    let knowledge = if classification.is_ok() {
        TypeKnowledge::established(refined_type, EvidenceOrigin::PatternDecomposition)
    } else {
        TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::SuppressedByInvalidCause)
    };
    let binding = declare_pattern_binding(ctx, name, name_range, &knowledge, binding_mode);
    bindings.push(PatternBindingResolution {
        binding,
        name: name.into(),
        knowledge: knowledge.clone(),
        local_type: None,
        source: name_range,
    });
    PatternResolution::TypeTest(ResolvedTypeTestPattern {
        binding,
        name: name.into(),
        knowledge,
        subject_type: subject.canonical,
        target_type,
        classification,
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
        BindingMode::Detached => ctx.alloc_binding(),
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
        PatternResolution::Wildcard | PatternResolution::Char(_) => {}
        PatternResolution::Binding { binding, name, knowledge } => {
            if let Some((replacement, joined)) = replacements.get(name.as_ref()) {
                *binding = *replacement;
                *knowledge = joined.clone();
            }
        }
        PatternResolution::TypeTest(pattern) => {
            if let Some((replacement, joined)) = replacements.get(pattern.name.as_ref()) {
                pattern.binding = *replacement;
                pattern.knowledge = joined.clone();
            }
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
                remap_pattern_bindings(alternative, replacements);
            }
        }
        PatternResolution::Product(product) => {
            for field in product.fields.iter_mut() {
                remap_pattern_bindings(&mut field.child, replacements);
            }
        }
        PatternResolution::Tuple(elements) => {
            for element in elements.iter_mut() {
                remap_pattern_bindings(&mut element.child, replacements);
            }
        }
        PatternResolution::List(list) => {
            for element in list.prefix.iter_mut() {
                remap_pattern_bindings(element, replacements);
            }
            if let Some(rest) = list.rest.as_mut() {
                remap_pattern_bindings(rest, replacements);
            }
        }
        PatternResolution::Record(fields) => {
            for field in fields.iter_mut() {
                remap_pattern_bindings(&mut field.child, replacements);
            }
        }
        PatternResolution::Map(entries) => {
            for entry in entries.iter_mut() {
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
            crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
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
                    .all(|alt| pattern_is_variant_of_scrutinee_family(store, alt, scrutinee_ty))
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
    let Some(owner) = variant_pat.owner.as_ref() else {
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

    let owner_decl = if let Some(ref owner_ref) = variant_pat.owner {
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
                crate::diagnostic::DiagnosticCode::MatchPatternUnresolved,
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
                    let child = resolve_pattern_with_mode(ctx, &argument.pattern, field_subject, &mut local_bindings, BindingMode::Detached);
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
        PatternResolution::TypeTest(pattern) => pattern.classification.as_ref().err(),
        PatternResolution::Variant(variant) => variant.blocked.as_ref().or_else(|| {
            variant
                .candidates
                .iter()
                .flat_map(|candidate| candidate.fields.iter())
                .find_map(|field| blocked_reason_for_resolution(&field.child))
        }),
        PatternResolution::Or(pattern) => pattern.alternatives.iter().find_map(blocked_reason_for_resolution),
        PatternResolution::Product(product) => product
            .blocked
            .as_ref()
            .or_else(|| product.fields.iter().find_map(|field| blocked_reason_for_resolution(&field.child))),
        PatternResolution::Tuple(elements) => elements.iter().find_map(|entry| blocked_reason_for_resolution(&entry.child)),
        PatternResolution::List(pattern) => pattern
            .prefix
            .iter()
            .find_map(blocked_reason_for_resolution)
            .or_else(|| pattern.rest.as_deref().and_then(blocked_reason_for_resolution)),
        PatternResolution::Record(fields) => fields.iter().find_map(|field| blocked_reason_for_resolution(&field.child)),
        PatternResolution::Map(entries) => entries.iter().find_map(|entry| blocked_reason_for_resolution(&entry.child)),
        PatternResolution::Wildcard | PatternResolution::Char(_) | PatternResolution::Binding { .. } => None,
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
            Ok(crate::checker::type_test::TypeTestClassification::ProvenTrue) => arena.wildcard(),
            Ok(crate::checker::type_test::TypeTestClassification::ProvenFalse) => arena.alloc(crate::checker::coverage::CoveragePattern::Impossible),
            Ok(crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::RuntimeCarrier {
                bound,
                ..
            })) => arena.alloc(crate::checker::coverage::CoveragePattern::BoundedTypePredicate { bound: *bound }),
            Ok(crate::checker::type_test::TypeTestClassification::Runtime(_)) => {
                arena.alloc(crate::checker::coverage::CoveragePattern::TypePredicate { target: pattern.target_type })
            }
            Err(reason) => arena.alloc(crate::checker::coverage::CoveragePattern::Blocked(reason.clone())),
        },
        PatternResolution::Char(value) => arena.alloc(crate::checker::coverage::CoveragePattern::Char(*value)),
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
        PatternResolution::Tuple(elements) => {
            let fields = elements
                .iter()
                .filter_map(|entry| entry.component_index.map(|index| (index, coverage_pattern_for_resolution(arena, &entry.child))))
                .collect();
            arena.alloc(crate::checker::coverage::CoveragePattern::Tuple(fields))
        }
        PatternResolution::List(list) => {
            let prefix = list.prefix.iter().map(|elem| coverage_pattern_for_resolution(arena, elem)).collect();
            let rest = list.rest.as_ref().map(|r| coverage_pattern_for_resolution(arena, r));
            arena.alloc(crate::checker::coverage::CoveragePattern::List { prefix, rest })
        }
        PatternResolution::Or(or_pat) => {
            let alternatives = or_pat.alternatives.iter().map(|alt| coverage_pattern_for_resolution(arena, alt)).collect();
            arena.alloc(crate::checker::coverage::CoveragePattern::Or(alternatives))
        }
        PatternResolution::Record(_) => arena.alloc(crate::checker::coverage::CoveragePattern::RecordPredicate),
        PatternResolution::Map(_) => arena.alloc(crate::checker::coverage::CoveragePattern::MapPredicate),
    }
}
