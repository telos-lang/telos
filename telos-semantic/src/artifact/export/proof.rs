use super::*;
use crate::match_semantics as native;
use crate::types::proof::*;
use crate::types::rigid::{LocalConstraint, LocalType, RigidOrigin};
use telos_compiler_artifact::semantic::world as wire;

pub(super) fn export_callable_proofs(
    analysis: &crate::checker::analysis::CallableAnalysis,
    ordinals: &CallableAnalysisOrdinalMap,
    types: &TypeExportContext<'_>,
) -> Result<
    (
        Option<wire::CallableProofGraphV1>,
        Vec<wire::CallableMatchResolutionV1>,
        Vec<wire::CallablePatternSiteResolutionV1>,
        wire::CallableMatchTestTableV1,
    ),
    ArtifactError,
> {
    analysis
        .local_proof_graph
        .validate()
        .map_err(|_| referential("published callable proof graph is invalid"))?;
    let mut export = ProofExport {
        types,
        bindings: &ordinals.bindings,
        allow_runtime_carrier: true,
    };
    let graph = &analysis.local_proof_graph;
    let graph = if graph.scopes().is_empty() && graph.rigids().is_empty() {
        None
    } else {
        Some(wire::CallableProofGraphV1 {
            owner: to_stable_callable_with_context(&analysis.callable, types.identity_context()),
            scopes: graph
                .scopes()
                .iter()
                .map(|scope| wire::CallableProofScopeV1 {
                    parent: scope.parent.map(|parent| parent.0),
                })
                .collect(),
            rigids: graph
                .rigids()
                .iter()
                .map(|rigid| {
                    Ok(wire::CallableRigidV1 {
                        scope: rigid.scope.0,
                        kind: types.kind(rigid.kind)?,
                        origin: match &rigid.origin {
                            RigidOrigin::Synthetic => wire::CallableRigidOriginV1::Synthetic,
                            RigidOrigin::VariantParameter { variant, parameter } => wire::CallableRigidOriginV1::VariantParameter {
                                variant: to_stable_variant_with_context(variant, types.identity_context()),
                                parameter: types.parameter(*parameter)?,
                            },
                        },
                    })
                })
                .collect::<Result<_, ArtifactError>>()?,
        })
    };
    let matches = analysis
        .match_resolutions
        .iter()
        .map(|(expression, resolution)| {
            if expression != &resolution.expression {
                return Err(referential("callable match expression disagrees with its index key"));
            }
            Ok(wire::CallableMatchResolutionV1 {
                expression: *ordinals
                    .expressions
                    .get(expression)
                    .ok_or_else(|| referential("callable match expression is absent from its owner"))?,
                scrutinee_expression: wire::CallableMatchScrutineeExpressionV1(
                    resolution
                        .scrutinee_expression
                        .map(|expression| {
                            ordinals
                                .expressions
                                .get(&expression)
                                .copied()
                                .ok_or_else(|| referential("callable match scrutinee is absent from its owner"))
                        })
                        .transpose()?,
                ),
                scrutinee: export_type_knowledge(&resolution.scrutinee, types)?,
                initial_space: export.space(&resolution.initial_space)?,
                arms: resolution
                    .arms
                    .iter()
                    .map(|arm| {
                        Ok(wire::CallableMatchArmV1 {
                            arm_index: arm.arm_index,
                            pattern: export.pattern(&arm.pattern)?,
                            reachable_space: export.space(&arm.reachable_space)?,
                            residual_after: export.space(&arm.residual_after)?,
                            bindings: export.bindings(&arm.bindings)?,
                            proof: export.proof(&arm.proof)?,
                            usefulness: usefulness(arm.usefulness),
                            branch_result: export_type_knowledge(&arm.branch_result, types)?,
                            guard: wire::CallableMatchGuardFieldV1(
                                arm.guard
                                    .as_ref()
                                    .map(|guard| {
                                        Ok::<_, ArtifactError>(wire::CallableMatchGuardV1 {
                                            guard_expr: guard
                                                .expression
                                                .map(|expr| {
                                                    ordinals
                                                        .expressions
                                                        .get(&expr)
                                                        .copied()
                                                        .ok_or_else(|| referential("callable match guard expression is absent from its owner"))
                                                })
                                                .transpose()?,
                                            range: span(guard.range)?,
                                            condition_knowledge: export_type_knowledge(&guard.condition_knowledge, types)?,
                                            disposition: match guard.classification {
                                                native::GuardClassification::ProvenTrue => wire::CallableGuardDispositionV1::ProvenTrue,
                                                native::GuardClassification::ProvenFalse => wire::CallableGuardDispositionV1::ProvenFalse,
                                                native::GuardClassification::RuntimeDependent => wire::CallableGuardDispositionV1::RuntimeDependent,
                                            },
                                            proof: export.proof(&guard.proof)?,
                                            invalidates_opaque_flow: guard.invalidates_opaque_flow,
                                            mutated_outer_bindings: guard
                                                .mutated_outer_bindings
                                                .iter()
                                                .map(|binding| {
                                                    ordinals
                                                        .bindings
                                                        .get(binding)
                                                        .copied()
                                                        .ok_or_else(|| referential("guard mutated binding is absent from its owner"))
                                                })
                                                .collect::<Result<_, _>>()?,
                                        })
                                    })
                                    .transpose()?,
                            ),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
                result: export_type_knowledge(&resolution.result, types)?,
                exhaustiveness: match &resolution.exhaustiveness {
                    native::ExhaustivenessResult::Proven => wire::CallableExhaustivenessV1::Proven,
                    native::ExhaustivenessResult::Blocked(reason) => wire::CallableExhaustivenessV1::Blocked {
                        reason: export_callable_block_reason(reason, types)?,
                    },
                    native::ExhaustivenessResult::Missing(witnesses) => wire::CallableExhaustivenessV1::Missing {
                        witnesses: witnesses.iter().map(|witness| export.witness(witness)).collect::<Result<_, _>>()?,
                    },
                },
            })
        })
        .collect::<Result<_, ArtifactError>>()?;
    let sites = analysis
        .pattern_site_resolutions
        .iter()
        .map(|(key, site)| {
            if key.kind != site.kind || key.range != site.range {
                return Err(referential("callable pattern site disagrees with its index key"));
            }
            Ok(wire::CallablePatternSiteResolutionV1 {
                ordinal: ordinals.pattern_sites[key],
                kind: match site.kind {
                    native::PatternSiteKind::IfLet => wire::CallablePatternSiteKindV1::IfLet,
                    native::PatternSiteKind::WhileLet => wire::CallablePatternSiteKindV1::WhileLet,
                    native::PatternSiteKind::ForLane => wire::CallablePatternSiteKindV1::ForLane,
                    native::PatternSiteKind::Declaration => wire::CallablePatternSiteKindV1::Declaration,
                },
                range: span(site.range)?,
                subject: export_type_knowledge(&site.subject, types)?,
                pattern: export.pattern(&site.pattern)?,
                bindings: export.bindings(&site.bindings)?,
                usefulness: usefulness(site.usefulness),
                checked_dynamic_boundary: wire::CallableDynamicBoundaryFlagV1(site.dynamic_checked_boundary),
            })
        })
        .collect::<Result<_, ArtifactError>>()?;
    let match_tests = analysis
        .match_test_resolutions
        .iter()
        .map(|(expr, test)| {
            if expr != &test.expression {
                return Err(referential("callable match test expression disagrees with its index key"));
            }
            Ok(wire::CallableMatchTestResolutionV1 {
                expression: *ordinals
                    .expressions
                    .get(expr)
                    .ok_or_else(|| referential("callable match test expression is absent from its owner"))?,
                range: span(test.source_range)?,
                subject_expression: test
                    .subject_expression
                    .map(|subject| {
                        ordinals
                            .expressions
                            .get(&subject)
                            .copied()
                            .ok_or_else(|| referential("callable match test subject is absent from its owner"))
                    })
                    .transpose()?,
                subject: export_type_knowledge(&test.subject, types)?,
                negated: test.negated,
                pattern: export.pattern(&test.pattern)?,
                classification: match test.classification {
                    native::MatchTestClassification::AlwaysTrue => wire::CallableMatchTestClassificationV1::AlwaysTrue,
                    native::MatchTestClassification::AlwaysFalse => wire::CallableMatchTestClassificationV1::AlwaysFalse,
                    native::MatchTestClassification::RuntimeDependent => wire::CallableMatchTestClassificationV1::RuntimeDependent,
                    native::MatchTestClassification::Blocked => wire::CallableMatchTestClassificationV1::Blocked,
                },
                blocked: test.blocked.as_ref().map(|reason| export_callable_block_reason(reason, types)).transpose()?,
                positive_refinement: test.positive_refinement.map(|ty| types.ty(ty)).transpose()?,
                negative_refinement: test.negative_refinement.map(|ty| types.ty(ty)).transpose()?,
            })
        })
        .collect::<Result<Vec<_>, ArtifactError>>()?;
    Ok((graph, matches, sites, wire::CallableMatchTestTableV1(match_tests)))
}

fn export_wire_bigint(value: &crate::scalar::StaticInt) -> wire::WireBigIntV1 {
    match value {
        crate::scalar::StaticInt::Small(n) => {
            let negative = *n < 0;
            let mag = n.unsigned_abs();
            let bytes = mag.to_be_bytes();
            let first = bytes.iter().position(|&b| b != 0).unwrap_or(bytes.len());
            wire::WireBigIntV1 {
                negative,
                magnitude: bytes[first..].to_vec(),
            }
        }
        crate::scalar::StaticInt::Large(big) => {
            let (sign, magnitude) = big.to_bytes_be();
            wire::WireBigIntV1 {
                negative: sign == num_bigint::Sign::Minus,
                magnitude,
            }
        }
    }
}

fn export_selector_pattern_v2(pattern: &telos_common::selector::SelectorPattern) -> wire::SelectorPatternSpecV2 {
    use telos_common::selector::{SelectorBasePattern, SelectorKindPattern};
    wire::SelectorPatternSpecV2 {
        base: match &pattern.base {
            SelectorBasePattern::Named(name) => wire::SelectorBasePatternV1::Named {
                name: name.clone().into_boxed_str(),
            },
            SelectorBasePattern::Subscript => wire::SelectorBasePatternV1::Subscript,
            SelectorBasePattern::Any => wire::SelectorBasePatternV1::Any,
        },
        kind: match pattern.kind {
            SelectorKindPattern::Any => wire::SelectorKindPatternV1::Any,
            SelectorKindPattern::AnyNamed => wire::SelectorKindPatternV1::AnyNamed,
            SelectorKindPattern::NamedAccessors => wire::SelectorKindPatternV1::NamedAccessors,
            SelectorKindPattern::AnySubscript => wire::SelectorKindPatternV1::AnySubscript,
            SelectorKindPattern::Exact(kind) => wire::SelectorKindPatternV1::Exact {
                kind: export_selector_kind(kind),
            },
        },
        prefix: pattern.prefix.iter().map(export_selector_slot).collect(),
        suffix: pattern.suffix.iter().map(export_selector_slot).collect(),
        has_gap: pattern.has_gap,
    }
}

fn span(range: telos_common::range::SourceRange) -> Result<telos_compiler_artifact::module_world::SpanV1, ArtifactError> {
    Ok(telos_compiler_artifact::module_world::SpanV1 {
        start: u64::try_from(range.start).map_err(|_| referential("pattern range start overflows"))?,
        end: u64::try_from(range.end).map_err(|_| referential("pattern range end overflows"))?,
    })
}
fn usefulness(value: native::PatternUsefulness) -> wire::CallablePatternUsefulnessV1 {
    match value {
        native::PatternUsefulness::Useful => wire::CallablePatternUsefulnessV1::Useful,
        native::PatternUsefulness::Redundant => wire::CallablePatternUsefulnessV1::Redundant,
        native::PatternUsefulness::Impossible => wire::CallablePatternUsefulnessV1::Impossible,
    }
}

pub(in crate::artifact) fn export_static_definition_pattern_table(
    owner: &crate::identity::DeclarationId,
    local_proof_graph: &CallableProofGraph,
    patterns: &[crate::static_definition::CanonicalStaticPattern],
    types: &TypeExportContext<'_>,
) -> Result<wire::CanonicalStaticPatternTableV1, ArtifactError> {
    local_proof_graph
        .validate()
        .map_err(|_| referential("published static definition proof graph is invalid"))?;
    let local_proof_graph = if local_proof_graph.scopes().is_empty() && local_proof_graph.rigids().is_empty() {
        None
    } else {
        Some(wire::StaticDefinitionProofGraphV1 {
            owner: to_stable_declaration_with_context(owner, types.identity_context()),
            scopes: local_proof_graph
                .scopes()
                .iter()
                .map(|scope| wire::CallableProofScopeV1 {
                    parent: scope.parent.map(|parent| parent.0),
                })
                .collect(),
            rigids: local_proof_graph
                .rigids()
                .iter()
                .map(|rigid| {
                    Ok(wire::CallableRigidV1 {
                        scope: rigid.scope.0,
                        kind: types.kind(rigid.kind)?,
                        origin: match &rigid.origin {
                            RigidOrigin::Synthetic => wire::CallableRigidOriginV1::Synthetic,
                            RigidOrigin::VariantParameter { variant, parameter } => wire::CallableRigidOriginV1::VariantParameter {
                                variant: to_stable_variant_with_context(variant, types.identity_context()),
                                parameter: types.parameter(*parameter)?,
                            },
                        },
                    })
                })
                .collect::<Result<_, ArtifactError>>()?,
        })
    };

    let mut exported_patterns = Vec::with_capacity(patterns.len());
    for row in patterns {
        let mut binding_ordinals = std::collections::BTreeMap::new();
        let mut wire_bindings = Vec::with_capacity(row.bindings.len());
        let mut seen_slots = std::collections::BTreeSet::new();
        for (binding, slot) in row.bindings.iter() {
            let ordinal = u32::try_from(wire_bindings.len()).map_err(|_| referential("static pattern binding ordinal overflow"))?;
            if binding_ordinals.insert(*binding, ordinal).is_some() {
                return Err(referential("static definition pattern contains duplicate bindings"));
            }
            if !seen_slots.insert(*slot) {
                return Err(referential("static definition pattern maps distinct bindings to the same local slot"));
            }
            wire_bindings.push(wire::StaticCallablePatternBindingV1 { binding: ordinal, slot: *slot });
        }
        let mut export = ProofExport {
            types,
            bindings: &binding_ordinals,
            allow_runtime_carrier: false,
        };
        let pattern = export.pattern(&row.pattern)?;
        exported_patterns.push(wire::CanonicalStaticPatternV1 {
            arm_index: row.arm_index,
            pattern,
            bindings: wire_bindings,
        });
    }

    Ok(wire::CanonicalStaticPatternTableV1 {
        local_proof_graph,
        patterns: exported_patterns,
    })
}

struct ProofExport<'borrow, 'identity> {
    types: &'borrow TypeExportContext<'identity>,
    bindings: &'borrow std::collections::BTreeMap<crate::identity::BindingId, u32>,
    allow_runtime_carrier: bool,
}

impl ProofExport<'_, '_> {
    fn local(&mut self, term: &FrozenLocalType) -> Result<wire::CallableLocalTypeV1, ArtifactError> {
        Ok(match term {
            LocalType::Canonical(ty) => wire::CallableLocalTypeV1::Canonical { ty: self.types.ty(*ty)? },
            LocalType::Rigid(rigid) => wire::CallableLocalTypeV1::Rigid { rigid: rigid.0 },
            LocalType::Applied { origin, arguments } => wire::CallableLocalTypeV1::Applied {
                origin: Box::new(self.local(origin)?),
                arguments: arguments.iter().map(|term| self.local(term)).collect::<Result<_, _>>()?,
            },
            LocalType::ExactCase { variant, enum_type } => wire::CallableLocalTypeV1::ExactCase {
                variant: to_stable_variant_with_context(variant, self.types.identity_context()),
                enum_type: Box::new(self.local(enum_type)?),
            },
            LocalType::Union(terms) => wire::CallableLocalTypeV1::Union {
                members: terms.iter().map(|term| self.local(term)).collect::<Result<_, _>>()?,
            },
            LocalType::Intersection(terms) => wire::CallableLocalTypeV1::Intersection {
                members: terms.iter().map(|term| self.local(term)).collect::<Result<_, _>>()?,
            },
            LocalType::Tuple(elements) => wire::CallableLocalTypeV1::Tuple {
                elements: elements
                    .iter()
                    .map(|element| {
                        Ok(wire::CallableLocalTupleElementV1 {
                            label: element.label.clone(),
                            ty: self.local(&element.ty)?,
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
            },
            LocalType::Record(fields) => wire::CallableLocalTypeV1::Record {
                fields: fields
                    .iter()
                    .map(|field| {
                        Ok(wire::CallableLocalRecordFieldV1 {
                            key: match &field.key {
                                ProofFieldKey::Symbol(value) => telos_compiler_artifact::semantic::type_store::FieldKeyV1::Symbol { value: value.to_string() },
                                ProofFieldKey::String(value) => telos_compiler_artifact::semantic::type_store::FieldKeyV1::String { value: value.to_string() },
                                ProofFieldKey::Int(value) => telos_compiler_artifact::semantic::type_store::FieldKeyV1::Int { decimal: value.to_string() },
                                ProofFieldKey::Bool(value) => telos_compiler_artifact::semantic::type_store::FieldKeyV1::Bool { value: *value },
                            },
                            ty: self.local(&field.ty)?,
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
            },
            LocalType::Callable { parameters, return_type } => wire::CallableLocalTypeV1::Callable {
                parameters: parameters
                    .iter()
                    .map(|parameter| {
                        Ok(wire::CallableLocalParameterV1 {
                            label: parameter.label.clone(),
                            ty: self.local(&parameter.ty)?,
                            rest: {
                                let mode = export_rest_mode(parameter.rest);
                                match parameter.rest_value {
                                    None => mode,
                                    Some(role) => {
                                        use telos_type_meta::declaration::RestValueKindRef as R;
                                        assert_ne!(mode, 0);
                                        4 + (mode - 1) * 3
                                            + match role {
                                                R::Unconstrained => 0,
                                                R::Element => 1,
                                                R::Lane => 2,
                                            }
                                    }
                                }
                            },
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
                return_type: Box::new(self.local(return_type)?),
            },
        })
    }
    fn constraint(&mut self, constraint: &FrozenLocalConstraint) -> Result<wire::CallableLocalConstraintV1, ArtifactError> {
        Ok(match constraint {
            LocalConstraint::Subtype { lower, upper } => wire::CallableLocalConstraintV1::Subtype {
                lower: self.local(lower)?,
                upper: self.local(upper)?,
            },
            LocalConstraint::Equivalent { left, right } => wire::CallableLocalConstraintV1::Equivalent {
                left: self.local(left)?,
                right: self.local(right)?,
            },
            LocalConstraint::Conforms { subject, trait_ref } => wire::CallableLocalConstraintV1::Conforms {
                subject: self.local(subject)?,
                declaration: to_stable_declaration_with_context(&trait_ref.declaration, self.types.identity_context()),
                arguments: trait_ref.arguments.iter().map(|argument| self.local(argument)).collect::<Result<_, _>>()?,
            },
        })
    }
    fn proof(&mut self, proof: &FrozenBranchProof) -> Result<wire::CallableBranchProofV1, ArtifactError> {
        let mut bindings = proof
            .bindings
            .iter()
            .map(|(parameter, ty)| {
                Ok(wire::CallableProofBindingV1 {
                    parameter: self.types.parameter(*parameter)?,
                    ty: self.types.ty(*ty)?,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        bindings.sort_unstable_by_key(|binding| binding.parameter);
        let mut local_bindings = proof
            .local_bindings
            .iter()
            .map(|(parameter, ty)| {
                Ok(wire::CallableLocalBindingV1 {
                    parameter: self.types.parameter(*parameter)?,
                    ty: self.local(ty)?,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        local_bindings.sort_unstable_by_key(|binding| binding.parameter);
        Ok(wire::CallableBranchProofV1 {
            bindings,
            local_bindings,
            equalities: proof
                .equalities
                .iter()
                .map(|constraint| {
                    Ok(match constraint {
                        crate::types::TypeConstraint::Equal(left, right) => wire::CallableProofConstraintV1::Equal {
                            left: self.types.ty(*left)?,
                            right: self.types.ty(*right)?,
                        },
                        crate::types::TypeConstraint::Subtype(lower, upper) => wire::CallableProofConstraintV1::Subtype {
                            lower: self.types.ty(*lower)?,
                            upper: self.types.ty(*upper)?,
                        },
                        crate::types::TypeConstraint::HasMember(ty, selector) => wire::CallableProofConstraintV1::HasMember {
                            ty: self.types.ty(*ty)?,
                            selector: export_exact_selector(selector),
                        },
                    })
                })
                .collect::<Result<_, ArtifactError>>()?,
            local_equalities: proof
                .local_equalities
                .iter()
                .map(|constraint| self.constraint(constraint))
                .collect::<Result<_, _>>()?,
        })
    }
    fn case(&mut self, case: &FrozenCaseInstantiation) -> Result<wire::CallableCaseInstantiationV1, ArtifactError> {
        let mut local_rigids = case
            .local_rigids
            .iter()
            .map(|(parameter, rigid)| {
                Ok(wire::CallableCaseRigidV1 {
                    parameter: self.types.parameter(*parameter)?,
                    rigid: rigid.0,
                })
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        local_rigids.sort_unstable_by_key(|binder| binder.parameter);
        Ok(wire::CallableCaseInstantiationV1 {
            variant: to_stable_variant_with_context(&case.variant, self.types.identity_context()),
            scope: case.scope.0,
            local_rigids,
            payload_types: case.payload_types.iter().map(|term| self.local(term)).collect::<Result<_, _>>()?,
            result_type: self.local(&case.result_type)?,
            constraints: case
                .constraints
                .iter()
                .map(|constraint| self.constraint(constraint))
                .collect::<Result<_, _>>()?,
        })
    }
    fn bindings(&mut self, bindings: &[FrozenPatternBinding]) -> Result<Vec<wire::CallablePatternBindingV1>, ArtifactError> {
        bindings
            .iter()
            .map(|binding| {
                Ok(wire::CallablePatternBindingV1 {
                    binding: *self
                        .bindings
                        .get(&binding.binding)
                        .ok_or_else(|| referential("pattern binding is absent from its owner"))?,
                    name: binding.name.clone(),
                    knowledge: export_type_knowledge(&binding.knowledge, self.types)?,
                    local_type: binding.local_type.as_ref().map(|term| self.local(term)).transpose()?,
                    source: span(binding.source)?,
                })
            })
            .collect()
    }
    fn pattern(&mut self, pattern: &FrozenPatternResolution) -> Result<wire::CallablePatternV1, ArtifactError> {
        use native::PatternResolution as P;
        Ok(match pattern {
            P::Wildcard => wire::CallablePatternV1::Wildcard,
            P::Literal(native::ResolvedLiteralPattern::Char(value)) => wire::CallablePatternV1::Char { value: *value as u32 },
            P::Literal(native::ResolvedLiteralPattern::Bool(value)) => wire::CallablePatternV1::Bool { value: *value },
            P::Literal(native::ResolvedLiteralPattern::Int(value)) => wire::CallablePatternV1::Int {
                value: export_wire_bigint(value),
            },
            P::Literal(native::ResolvedLiteralPattern::String(value)) => wire::CallablePatternV1::String { value: value.clone() },
            P::Literal(native::ResolvedLiteralPattern::Symbol(value)) => wire::CallablePatternV1::Symbol { value: value.clone() },
            P::Literal(native::ResolvedLiteralPattern::Unit) => wire::CallablePatternV1::Unit,
            P::Range(native::ResolvedRangePattern::Int { start, end, inclusive }) => wire::CallablePatternV1::IntRange {
                lower: start.as_ref().map(export_wire_bigint),
                upper: end.as_ref().map(export_wire_bigint),
                inclusive_upper: *inclusive,
            },
            P::Range(native::ResolvedRangePattern::Char { start, end, inclusive }) => {
                let min_scalar = start.map_or(0u32, |c| c as u32);
                let max_scalar = match end {
                    None => 0x10_FFFF,
                    Some(c) if *inclusive => *c as u32,
                    Some(c) => {
                        let code = *c as u32;
                        if code == 0xE000 { 0xD7FF } else { code.saturating_sub(1) }
                    }
                };
                wire::CallablePatternV1::CharRange { min_scalar, max_scalar }
            }
            P::Selector(selector) => wire::CallablePatternV1::ExactSelector {
                selector: export_exact_selector(selector),
            },
            P::SelectorPattern(pattern) => wire::CallablePatternV1::SelectorPattern {
                pattern: export_selector_pattern_v2(pattern),
            },
            P::Binding { binding, name, knowledge } => wire::CallablePatternV1::Binding {
                binding: *self
                    .bindings
                    .get(binding)
                    .ok_or_else(|| referential("pattern binding is absent from its owner"))?,
                name: name.clone(),
                knowledge: export_type_knowledge(knowledge, self.types)?,
            },
            P::TypeTest(pattern) => {
                let classification = match &pattern.classification {
                    Err(reason) => Err(export_callable_block_reason(reason, self.types)?),
                    Ok(checked) => Ok(match checked {
                        crate::checker::type_test::TypeTestClassification::ProvenTrue => wire::CallableTypeTestClassificationV1::ProvenTrue,
                        crate::checker::type_test::TypeTestClassification::ProvenFalse => wire::CallableTypeTestClassificationV1::ProvenFalse,
                        crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::NominalAncestry {
                            classes,
                        }) => wire::CallableTypeTestClassificationV1::NominalAncestry {
                            classes: classes
                                .iter()
                                .map(|class| to_stable_declaration_with_context(class, self.types.identity_context()))
                                .collect(),
                        },
                        crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::Reified {
                            target,
                            viewer,
                        }) => wire::CallableTypeTestClassificationV1::Reified {
                            target: self.types.ty(*target)?,
                            viewer: to_stable_module_with_context(viewer, self.types.identity_context()),
                        },
                        crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::Surface {
                            classes,
                            surfaces,
                            viewer,
                        }) => wire::CallableTypeTestClassificationV1::Surface {
                            classes: classes
                                .iter()
                                .map(|class| to_stable_declaration_with_context(class, self.types.identity_context()))
                                .collect(),
                            surfaces: surfaces.iter().map(|surface| self.types.ty(*surface)).collect::<Result<_, _>>()?,
                            viewer: to_stable_module_with_context(viewer, self.types.identity_context()),
                        },
                        crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::RuntimeCarrier {
                            binding,
                            carrier_type,
                            bound,
                            viewer,
                        }) => {
                            if !self.allow_runtime_carrier {
                                return Err(referential("runtime-carrier type pattern is not permitted in a static definition"));
                            }
                            let target_ty = match pattern.target {
                                crate::checker::type_test::CheckedMembershipTarget::StaticType(ty) => ty,
                                crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => upper_bound,
                            };
                            if *bound != target_ty {
                                return Err(referential("runtime-carrier type-pattern bound disagrees with target type"));
                            }
                            wire::CallableTypeTestClassificationV1::RuntimeCarrier {
                                binding: *self
                                    .bindings
                                    .get(binding)
                                    .ok_or_else(|| referential("runtime-carrier type-pattern binding is absent from its owner"))?,
                                carrier_type: self.types.ty(*carrier_type)?,
                                bound: self.types.ty(*bound)?,
                                viewer: to_stable_module_with_context(viewer, self.types.identity_context()),
                            }
                        }
                    }),
                };
                let target_ty = match pattern.target {
                    crate::checker::type_test::CheckedMembershipTarget::StaticType(ty) => ty,
                    crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding { upper_bound, .. } => upper_bound,
                };
                if let (Some(subject_ty), P::Binding { binding, name, knowledge }) = (pattern.subject_type, pattern.inner.as_ref()) {
                    wire::CallablePatternV1::TypeTest {
                        binding: *self
                            .bindings
                            .get(binding)
                            .ok_or_else(|| referential("type-pattern binding is absent from its owner"))?,
                        name: name.clone(),
                        knowledge: export_type_knowledge(knowledge, self.types)?,
                        subject_type: self.types.ty(subject_ty)?,
                        target_type: self.types.ty(target_ty)?,
                        classification,
                    }
                } else {
                    wire::CallablePatternV1::GeneralTypeTest {
                        inner: Box::new(self.pattern(&pattern.inner)?),
                        subject_type: pattern.subject_type.map(|ty| self.types.ty(ty)).transpose()?,
                        target_type: match pattern.target {
                            crate::checker::type_test::CheckedMembershipTarget::StaticType(ty) => Some(self.types.ty(ty)?),
                            crate::checker::type_test::CheckedMembershipTarget::RuntimeBinding { .. } => None,
                        },
                        target_carrier_expr: None,
                        narrowed_subject: export_type_knowledge(&pattern.narrowed_subject, self.types)?,
                        classification,
                    }
                }
            }
            P::Variant(variant) => wire::CallablePatternV1::Variant {
                owner: variant
                    .owner
                    .as_ref()
                    .map(|owner| to_stable_declaration_with_context(owner, self.types.identity_context())),
                family: variant.family.as_ref().map(|family| wire::AssociatedFamilyIdentityV1 {
                    owner: to_stable_declaration_with_context(&family.owner, self.types.identity_context()),
                    selector: TypeMemberSelectorV1::Named {
                        name: family.base_name.to_string(),
                    },
                }),
                owner_candidates: variant
                    .owner_candidates
                    .iter()
                    .map(|owner| to_stable_declaration_with_context(owner, self.types.identity_context()))
                    .collect(),
                selector: match &variant.selector {
                    native::VariantSelectorConstraint::Exact(selector) => wire::CallableVariantSelectorV1::Exact {
                        selector: export_exact_selector(selector),
                    },
                    native::VariantSelectorConstraint::Pattern(pattern) => wire::CallableVariantSelectorV1::Pattern {
                        pattern: export_selector_pattern(pattern),
                    },
                    native::VariantSelectorConstraint::WholeFamily => wire::CallableVariantSelectorV1::WholeFamily,
                },
                candidates: variant
                    .candidates
                    .iter()
                    .map(|candidate| {
                        Ok(wire::CallableVariantCandidateV1 {
                            variant: to_stable_variant_with_context(&candidate.variant, self.types.identity_context()),
                            exact_case: self.types.ty(candidate.exact_case)?,
                            fields: candidate
                                .fields
                                .iter()
                                .map(|field| {
                                    Ok(wire::CallableFieldPatternV1 {
                                        variant: to_stable_variant_with_context(&field.field.variant, self.types.identity_context()),
                                        field: field.field.index,
                                        field_type: export_type_knowledge(&field.field_type, self.types)?,
                                        local_type: field.local_type.as_ref().map(|term| self.local(term)).transpose()?,
                                        child: Box::new(self.pattern(&field.child)?),
                                    })
                                })
                                .collect::<Result<_, ArtifactError>>()?,
                            proof: self.proof(&candidate.proof)?,
                            case_instantiation: candidate.case_instantiation.as_ref().map(|case| self.case(case)).transpose()?,
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
                blocked: variant
                    .blocked
                    .as_ref()
                    .map(|reason| export_callable_block_reason(reason, self.types))
                    .transpose()?,
            },
            P::Product(product) => wire::CallablePatternV1::Product {
                owner: to_stable_declaration_with_context(&product.owner, self.types.identity_context()),
                ty: self.types.ty(product.ty)?,
                blocked: product
                    .blocked
                    .as_ref()
                    .map(|reason| export_callable_block_reason(reason, self.types))
                    .transpose()?,
                fields: product
                    .fields
                    .iter()
                    .map(|field| {
                        use crate::data_semantics::DataProjectionCoordinate as C;
                        let coordinate = match &field.coordinate {
                            C::Positional(index) => wire::CallableProductCoordinateV1::Positional {
                                index: u32::try_from(*index).map_err(|_| referential("product coordinate overflows artifact index"))?,
                            },
                            C::Labeled(label) => wire::CallableProductCoordinateV1::Labeled { label: label.clone() },
                            C::Key(key) => wire::CallableProductCoordinateV1::Key {
                                label: key.as_symbol().ok_or_else(|| referential("nominal product key must be a symbol"))?.into(),
                            },
                        };
                        Ok(wire::CallableProductFieldV1 {
                            component: field.component.index,
                            coordinate,
                            ty: self.types.ty(field.ty)?,
                            child: Box::new(self.pattern(&field.child)?),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
            },
            P::Or(or) => {
                if or.alternatives.iter().all(|alt| alt.usefulness == native::PatternUsefulness::Useful) {
                    wire::CallablePatternV1::Or {
                        alternatives: or.alternatives.iter().map(|alt| self.pattern(&alt.pattern)).collect::<Result<_, _>>()?,
                    }
                } else {
                    wire::CallablePatternV1::OrV2 {
                        alternatives: or
                            .alternatives
                            .iter()
                            .map(|alt| {
                                Ok(wire::CallableOrAlternativeV1 {
                                    pattern: self.pattern(&alt.pattern)?,
                                    usefulness: usefulness(alt.usefulness),
                                })
                            })
                            .collect::<Result<_, ArtifactError>>()?,
                    }
                }
            }
            P::Tuple(tuple)
                if tuple.labeled.is_empty()
                    && tuple.positional_rest.is_none()
                    && tuple.labeled_rest.is_none()
                    && tuple
                        .positional
                        .iter()
                        .enumerate()
                        .all(|(index, entry)| entry.index == index && entry.component_index == Some(index)) =>
            {
                wire::CallablePatternV1::Tuple {
                    elements: tuple.positional.iter().map(|entry| self.pattern(&entry.child)).collect::<Result<_, _>>()?,
                }
            }
            P::Tuple(tuple) => {
                let mut entries = Vec::with_capacity(tuple.positional.len() + tuple.labeled.len());
                for entry in tuple.positional.iter() {
                    entries.push(wire::CallableTuplePatternEntryV1 {
                        coordinate: wire::CallableTuplePatternCoordinateV1::Positional {
                            index: u32::try_from(entry.index).map_err(|_| referential("tuple pattern positional coordinate overflows artifact index"))?,
                        },
                        component_index: entry
                            .component_index
                            .map(u32::try_from)
                            .transpose()
                            .map_err(|_| referential("tuple pattern component index overflows artifact index"))?,
                        child: Box::new(self.pattern(&entry.child)?),
                    });
                }
                for entry in tuple.labeled.iter() {
                    entries.push(wire::CallableTuplePatternEntryV1 {
                        coordinate: wire::CallableTuplePatternCoordinateV1::Labeled { label: entry.label.clone() },
                        component_index: entry
                            .component_index
                            .map(u32::try_from)
                            .transpose()
                            .map_err(|_| referential("tuple pattern component index overflows artifact index"))?,
                        child: Box::new(self.pattern(&entry.child)?),
                    });
                }
                wire::CallablePatternV1::TupleCoordinates { entries }
            }
            P::Sequence(seq) => wire::CallablePatternV1::List {
                prefix: seq.prefix.iter().map(|pattern| self.pattern(pattern)).collect::<Result<_, _>>()?,
                rest: match seq.rest.as_ref() {
                    Some(native::SequenceRestResolution::Capture { pattern, .. }) => Some(Box::new(self.pattern(pattern)?)),
                    Some(native::SequenceRestResolution::Discard) => Some(Box::new(wire::CallablePatternV1::Wildcard)),
                    None => None,
                },
            },
            P::Record(rec) => wire::CallablePatternV1::Record {
                fields: rec
                    .fields
                    .iter()
                    .map(|field| {
                        let label: Box<str> = match &field.key {
                            crate::types::proof::ProofFieldKey::Symbol(s)
                            | crate::types::proof::ProofFieldKey::String(s)
                            | crate::types::proof::ProofFieldKey::Int(s) => s.clone(),
                            crate::types::proof::ProofFieldKey::Bool(b) => if *b { "true" } else { "false" }.into(),
                        };
                        Ok(wire::CallableRecordPatternV1 {
                            label,
                            child: Box::new(self.pattern(&field.child)?),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
            },
            P::Map(map) => wire::CallablePatternV1::Map {
                entries: map
                    .entries
                    .iter()
                    .map(|entry| {
                        Ok(wire::CallableMapPatternV1 {
                            key: match &entry.key {
                                native::ResolvedMapKey::Symbol(value) => wire::CallableMapPatternKeyV1::Symbol { value: value.clone() },
                                native::ResolvedMapKey::String(value) => wire::CallableMapPatternKeyV1::String { value: value.clone() },
                                native::ResolvedMapKey::Int(value) => wire::CallableMapPatternKeyV1::Int {
                                    digits: value.to_string().into_boxed_str(),
                                    radix: 10,
                                },
                                native::ResolvedMapKey::Bool(value) => wire::CallableMapPatternKeyV1::Symbol {
                                    value: if *value { "true" } else { "false" }.into(),
                                },
                            },
                            child: Box::new(self.pattern(&entry.child)?),
                        })
                    })
                    .collect::<Result<_, ArtifactError>>()?,
            },
        })
    }
    fn space(&mut self, space: &native::PatternSpaceSummary) -> Result<wire::CallablePatternSpaceV1, ArtifactError> {
        use native::PatternSpaceSummary as S;
        Ok(match space {
            S::Empty => wire::CallablePatternSpaceV1::Empty,
            S::List => wire::CallablePatternSpaceV1::List,
            S::Char(value) => wire::CallablePatternSpaceV1::Char { value: *value as u32 },
            S::Blocked(reason) => wire::CallablePatternSpaceV1::Blocked {
                reason: export_callable_block_reason(reason, self.types)?,
            },
            S::Opaque(ty) => wire::CallablePatternSpaceV1::Opaque { ty: self.types.ty(*ty)? },
            S::Union(members) => wire::CallablePatternSpaceV1::Union {
                members: members.iter().map(|space| self.space(space)).collect::<Result<_, _>>()?,
            },
            S::Tuple(elements) => wire::CallablePatternSpaceV1::Tuple {
                elements: elements.iter().map(|space| self.space(space)).collect::<Result<_, _>>()?,
            },
            S::Variant { variant, exact_case, fields } => wire::CallablePatternSpaceV1::Variant {
                variant: to_stable_variant_with_context(variant, self.types.identity_context()),
                exact_case: self.types.ty(*exact_case)?,
                fields: fields.iter().map(|space| self.space(space)).collect::<Result<_, _>>()?,
            },
            S::Bool(_)
            | S::CharRange { .. }
            | S::Int(_)
            | S::IntRange { .. }
            | S::Selector(_)
            | S::SelectorPattern(_)
            | S::Product { .. }
            | S::Record { .. }
            | S::MapEmpty
            | S::MapNonEmpty => wire::CallablePatternSpaceV1::Empty,
        })
    }
    fn witness(&mut self, witness: &native::CoverageWitness) -> Result<wire::CallableCoverageWitnessV1, ArtifactError> {
        use native::CoverageWitness as W;
        Ok(match witness {
            W::Wildcard => wire::CallableCoverageWitnessV1::Wildcard,
            W::Char(value) => wire::CallableCoverageWitnessV1::Char { value: *value as u32 },
            W::Opaque(ty) => wire::CallableCoverageWitnessV1::Opaque { ty: self.types.ty(*ty)? },
            W::Tuple { positional, .. } => wire::CallableCoverageWitnessV1::Tuple {
                elements: positional.iter().map(|witness| self.witness(witness)).collect::<Result<_, _>>()?,
            },
            W::Sequence { elements, .. } => wire::CallableCoverageWitnessV1::List {
                elements: elements.iter().map(|witness| self.witness(witness)).collect::<Result<_, _>>()?,
            },
            W::Variant { variant, exact_case, fields } => wire::CallableCoverageWitnessV1::Variant {
                variant: to_stable_variant_with_context(variant, self.types.identity_context()),
                exact_case: self.types.ty(*exact_case)?,
                fields: fields.iter().map(|witness| self.witness(witness)).collect::<Result<_, _>>()?,
            },
            W::Bool(_)
            | W::CharRange { .. }
            | W::Int(_)
            | W::IntRange { .. }
            | W::Selector(_)
            | W::SelectorPattern(_)
            | W::Product { .. }
            | W::Record { .. }
            | W::MapEmpty
            | W::MapNonEmpty
            | W::TypeTest { .. } => wire::CallableCoverageWitnessV1::Wildcard,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use telos_type_meta::allocation::AllocationBudget;

    #[test]
    fn callable_proof_alpha_renaming_preserves_wire_projection_and_body_fingerprint() {
        use crate::identity::{BindingId, CallableId, DeclarationId, DispatchSide, ModuleId};
        use crate::types::{KindId, RigidArena};
        use telos_common::range::SourceRange;
        use telos_common::selector::Selector;
        let store = crate::types::TypeStore::new();
        let callable = CallableId::method(
            DeclarationId::new(ModuleId::universe_root(), "AlphaProof".into()),
            Selector::getter("run").unwrap(),
            DispatchSide::Instance,
        );
        let build = |noise: usize, independent: bool| {
            let mut arena = RigidArena::new();
            for _ in 0..noise {
                let scope = arena.fresh_scope(None);
                arena.fresh(scope, KindId::TYPE, RigidOrigin::Synthetic);
            }
            let scope = arena.fresh_scope(None);
            let first = arena.fresh(scope, KindId::TYPE, RigidOrigin::Synthetic);
            let second = if independent {
                let scope = arena.fresh_scope(None);
                arena.fresh(scope, KindId::TYPE, RigidOrigin::Synthetic)
            } else {
                first
            };
            let range = SourceRange { start: 0, end: 2 };
            let knowledge = TypeKnowledge::Unknown(UnknownReason::NoTypeEvidence);
            let sites = [(
                native::PatternSiteKey::new(native::PatternSiteKind::IfLet, range),
                native::PatternSiteResolution {
                    kind: native::PatternSiteKind::IfLet,
                    range,
                    subject: knowledge.clone(),
                    pattern: native::PatternResolution::Wildcard,
                    bindings: vec![native::PatternBindingResolution {
                        binding: BindingId(0),
                        name: "value".into(),
                        knowledge: knowledge.clone(),
                        local_type: Some(LocalType::Union(vec![LocalType::Rigid(first), LocalType::Rigid(second)].into_boxed_slice())),
                        source: range,
                    }]
                    .into_boxed_slice(),
                    proof: native::BranchProofEnvironment::default(),
                    usefulness: native::PatternUsefulness::Useful,
                    dynamic_checked_boundary: false,
                    negative_refinement: None,
                },
            )]
            .into();
            let proofs = crate::types::proof::freeze_callable_proofs(
                &arena,
                &store,
                &native::MatchResolutionIndex::new(),
                &sites,
                &native::MatchTestResolutionIndex::new(),
            )
            .unwrap();
            let mut analysis = super::super::callable_analysis_status_tests::empty_callable_analysis(callable.clone());
            analysis
                .bindings
                .insert_source(
                    BindingId(0),
                    crate::checker::BindingState::new(BindingId(0), "value", range, None, knowledge, false),
                )
                .unwrap();
            analysis
                .binding_origins
                .insert_source(BindingId(0), crate::checker::analysis::CallableBindingOrigin::BodyLocal)
                .unwrap();
            analysis.match_resolutions = Arc::new(proofs.matches);
            analysis.pattern_site_resolutions = Arc::new(proofs.sites);
            analysis.local_proof_graph = Arc::new(proofs.graph);
            analysis
        };
        let first = build(0, true);
        let renamed = build(19, true);
        let shared = build(7, false);
        let artifact_identity_projects_1 = telos_modules::ProjectUniverse::new();
        let mut types = TypeExportContext::new(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_1),
        );
        crate::artifact::roots::register_callable_analysis_roots(&mut types, &first, &store).unwrap();
        types.close_graph(&store, &Default::default()).unwrap();
        let project = |analysis| {
            export_callable_proofs(
                analysis,
                &CallableAnalysisOrdinalMap::new(&callable, analysis, types.identity_context()).unwrap(),
                &types,
            )
            .unwrap()
        };
        assert_eq!(project(&first), project(&renamed));
        assert_ne!(project(&first), project(&shared));
        let fingerprint = |analysis| crate::db::fingerprint::callable_body_product_fingerprint(analysis, &store);
        assert_eq!(fingerprint(&first), fingerprint(&renamed));
        assert_ne!(fingerprint(&first), fingerprint(&shared));
    }

    #[test]
    fn callable_proof_round_trips_type_pattern_membership_authority() {
        let source: Arc<str> = Arc::from(
            r#"
class Test {
  run(_ value: Any) -> Int {
    match value {
      n is Int => n
      _ => 0
    }
  }
}
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let module = crate::identity::ModuleId::universe(crate::identity::ModulePath::from_components(vec![
            crate::identity::ModuleComponent::from_identifier("type_pattern_proof").unwrap(),
        ]));
        let analysis = crate::analyze_single_module(module, source, Arc::new(parsed)).unwrap();
        let snapshot = &analysis.snapshot;
        let callable = snapshot
            .callable_analyses
            .values()
            .find(|analysis| {
                analysis
                    .match_resolutions
                    .values()
                    .any(|resolution| matches!(resolution.arms.first().map(|arm| &arm.pattern), Some(native::PatternResolution::TypeTest(_))))
            })
            .expect("source publishes a retained type-pattern match");
        let mut authorities = BTreeMap::new();
        for (binding, state) in &callable.bindings {
            if let Some(site) = snapshot.source_index.source_site_for_binding(&callable.callable, *binding) {
                authorities.insert(
                    *binding,
                    CallableBindingSourceAuthority::Source {
                        site: site.id.clone(),
                        range: site.range,
                    },
                );
            } else if state.parameter.is_some() {
                authorities.insert(*binding, CallableBindingSourceAuthority::GeneratedReceiver);
            }
        }
        let limits = ValidationLimits::default();
        let projects = telos_modules::ProjectUniverse::new();
        let mut types = TypeExportContext::new(&snapshot.store, crate::metadata::stable_identity::StableIdentityContext::new(&projects));
        crate::artifact::roots::register_callable_analysis_roots(&mut types, callable, &snapshot.store).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        let record = export_callable_analysis_record(
            &callable.callable,
            callable,
            &authorities,
            &types,
            &snapshot.store,
            &snapshot.data_semantics,
            &limits,
        )
        .unwrap();
        record.validate_proof_graph(&limits).unwrap();
        let graph = types.project_graph(&snapshot.store, &limits).unwrap();
        let (_fresh_store, relocation) = crate::types::TypeStore::import_type_graph(&graph, &limits).unwrap();
        let mut budget = AllocationBudget::new(1 << 20);
        let restored =
            crate::artifact::import::proof::import_callable_proofs(&record, crate::identity::BodyId(900), &relocation, &limits, &mut budget).unwrap();
        let source_match = callable.match_resolutions.values().next().unwrap();
        let restored_match = restored.matches.values().next().unwrap();
        let native::PatternResolution::TypeTest(source_pattern) = &source_match.arms[0].pattern else {
            panic!("source type pattern")
        };
        let native::PatternResolution::TypeTest(restored_pattern) = &restored_match.arms[0].pattern else {
            panic!("restored type pattern")
        };
        match (source_pattern.inner.as_ref(), restored_pattern.inner.as_ref()) {
            (
                native::PatternResolution::Binding {
                    binding: src_binding,
                    name: src_name,
                    knowledge: src_knowledge,
                },
                native::PatternResolution::Binding {
                    binding: dst_binding,
                    name: dst_name,
                    knowledge: dst_knowledge,
                },
            ) => {
                assert_eq!(src_binding, dst_binding);
                assert_eq!(src_name, dst_name);
                let src_ty = src_knowledge.ty().expect("source inner binding type");
                let dst_ty = dst_knowledge.ty().expect("restored inner binding type");
                assert_eq!(relocation.ty(types.ty(src_ty).unwrap()).unwrap(), dst_ty);
            }
            (src, dst) => panic!("expected inner binding pattern, got {src:?} vs {dst:?}"),
        }
        assert_eq!(source_pattern.classification, restored_pattern.classification);
        let (
            crate::checker::type_test::CheckedMembershipTarget::StaticType(src_target),
            crate::checker::type_test::CheckedMembershipTarget::StaticType(dst_target),
        ) = (&source_pattern.target, &restored_pattern.target)
        else {
            panic!("expected static target types");
        };
        assert_eq!(relocation.ty(types.ty(*src_target).unwrap()).unwrap(), *dst_target);
        assert_eq!(
            source_pattern.subject_type.map(|t| relocation.ty(types.ty(t).unwrap()).unwrap()),
            restored_pattern.subject_type
        );

        let exact = budget.requested();
        assert!(exact > 0);
        let mut fits = AllocationBudget::new(exact);
        crate::artifact::import::proof::import_callable_proofs(&record, crate::identity::BodyId(901), &relocation, &limits, &mut fits).unwrap();
        assert_eq!(fits.requested(), exact);
        let mut short = AllocationBudget::new(exact - 1);
        assert!(crate::artifact::import::proof::import_callable_proofs(&record, crate::identity::BodyId(902), &relocation, &limits, &mut short,).is_err());
        assert_eq!(short.requested(), 0, "failed import must roll back all allocations");

        use telos_compiler_artifact::semantic::type_store::ArtifactTypeId;
        let mut bad_binding = record.clone();
        let wire::CallablePatternV1::TypeTest { binding, .. } = &mut bad_binding.match_resolutions[0].arms[0].pattern else {
            panic!("expected wire type pattern")
        };
        *binding = u32::MAX;
        assert!(bad_binding.validate_proof_graph(&limits).is_err());

        let mut bad_type = record.clone();
        let wire::CallablePatternV1::TypeTest { target_type, .. } = &mut bad_type.match_resolutions[0].arms[0].pattern else {
            panic!("expected wire type pattern")
        };
        *target_type = ArtifactTypeId(u32::MAX);
        let mut rollback = AllocationBudget::new(1 << 20);
        assert!(crate::artifact::import::proof::import_callable_proofs(&bad_type, crate::identity::BodyId(903), &relocation, &limits, &mut rollback,).is_err());
        assert_eq!(rollback.requested(), 0);

        let mut empty_evidence = record.clone();
        let wire::CallablePatternV1::TypeTest { classification, .. } = &mut empty_evidence.match_resolutions[0].arms[0].pattern else {
            panic!("expected wire type pattern")
        };
        *classification = Ok(wire::CallableTypeTestClassificationV1::NominalAncestry { classes: Vec::new() });
        assert!(empty_evidence.validate_proof_graph(&limits).is_err());

        let mut mismatched_reification = record.clone();
        let wire::CallablePatternV1::TypeTest { classification, .. } = &mut mismatched_reification.match_resolutions[0].arms[0].pattern else {
            panic!("expected wire type pattern")
        };
        *classification = Ok(wire::CallableTypeTestClassificationV1::Reified {
            target: types.ty(source_pattern.subject_type.unwrap()).unwrap(),
            viewer: match &record.callable.owner {
                telos_type_meta::identity::StableCallableOwnerRef::Declaration(owner) => owner.module.clone(),
                _ => panic!("expected declaration-owned callable"),
            },
        });
        assert!(mismatched_reification.validate_proof_graph(&limits).is_err());
    }

    #[test]
    fn callable_proof_source_publication_round_trips_gadt_authority_and_budget_rollback() {
        let source: Arc<str> = Arc::from(
            r#"
data Inner<U> { Boxed(_ value: U) -> Inner<U> }
trait Evidence<T> {}
data Expr<T> { Wrap<U>(_ value: Inner<U>) -> Expr<List<U>> where U |= Evidence<U> }
class Eval { eval<T>(_ value: Expr<T>) -> Int { match value { Expr::Wrap(Inner::Boxed(x)) => 1 Expr::Wrap(Inner::Boxed(y)) => 2 } } }
"#,
        );
        let parsed = telos_ast::parse_source(&source, 0).unwrap();
        let module = crate::identity::ModuleId::universe(crate::identity::ModulePath::from_components(vec![
            crate::identity::ModuleComponent::from_identifier("proof").unwrap(),
        ]));
        let analysis = crate::analyze_single_module(module, source, Arc::new(parsed)).unwrap();
        let snapshot = &analysis.snapshot;
        let callable = snapshot
            .callable_analyses
            .values()
            .find(|analysis| !analysis.match_resolutions.is_empty())
            .expect("real source produces a retained match");
        assert!(callable.internal_incidents.is_empty(), "{:?}", callable.internal_incidents);
        assert!(!callable.local_proof_graph.rigids().is_empty());
        let mut authorities = BTreeMap::new();
        for (binding, state) in &callable.bindings {
            if let Some(site) = snapshot.source_index.source_site_for_binding(&callable.callable, *binding) {
                authorities.insert(
                    *binding,
                    CallableBindingSourceAuthority::Source {
                        site: site.id.clone(),
                        range: site.range,
                    },
                );
            } else if state.parameter.is_some() {
                authorities.insert(*binding, CallableBindingSourceAuthority::GeneratedReceiver);
            }
        }
        let limits = ValidationLimits::default();
        let artifact_identity_projects_2 = telos_modules::ProjectUniverse::new();
        let full_types = TypeExportContext::new_full(
            &snapshot.store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_2),
        )
        .unwrap();
        let full_record = export_callable_analysis_record(
            &callable.callable,
            callable,
            &authorities,
            &full_types,
            &snapshot.store,
            &snapshot.data_semantics,
            &limits,
        )
        .unwrap();
        let full_graph = full_types.project_graph(&snapshot.store, &limits).unwrap();
        let contracts = export_structural_primary_contracts(
            &full_types,
            &snapshot.data_semantics,
            &snapshot.enum_semantics,
            &snapshot.declarations,
            &snapshot.hierarchy,
            &snapshot.type_aliases,
            &limits,
        )
        .unwrap();
        full_record.validate_proof_authority(&full_graph, &contracts, &limits).unwrap();
        let artifact_identity_projects_3 = telos_modules::ProjectUniverse::new();
        let mut types = TypeExportContext::new(
            &snapshot.store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_3),
        );
        crate::artifact::roots::register_callable_analysis_roots(&mut types, callable, &snapshot.store).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        let record = export_callable_analysis_record(
            &callable.callable,
            callable,
            &authorities,
            &types,
            &snapshot.store,
            &snapshot.data_semantics,
            &limits,
        )
        .unwrap();
        record.validate_proof_graph(&limits).unwrap();
        let graph = types.project_graph(&snapshot.store, &limits).unwrap();
        let (_fresh_store, relocation) = crate::types::TypeStore::import_type_graph(&graph, &limits).unwrap();
        let mut budget = AllocationBudget::new(1 << 20);
        let restored =
            crate::artifact::import::proof::import_callable_proofs(&record, crate::identity::BodyId(801), &relocation, &limits, &mut budget).unwrap();
        assert!(restored.matches.is_frozen());
        assert!(restored.sites.is_frozen());
        assert_eq!(restored.graph.scopes(), callable.local_proof_graph.scopes());
        assert_eq!(restored.graph.rigids().len(), callable.local_proof_graph.rigids().len());
        let source_match = callable.match_resolutions.values().next().unwrap();
        let restored_match = restored.matches.values().next().unwrap();
        assert_eq!(restored_match.expression.owner, crate::identity::BodyId(801));
        let native::PatternResolution::Variant(source_pattern) = &source_match.arms[0].pattern else {
            panic!("source variant")
        };
        let native::PatternResolution::Variant(restored_pattern) = &restored_match.arms[0].pattern else {
            panic!("restored variant")
        };
        let source_case = source_pattern.candidates[0].case_instantiation.as_ref().unwrap();
        let restored_case = restored_pattern.candidates[0].case_instantiation.as_ref().unwrap();
        assert_eq!(restored_match.arms.len(), 2);
        let native::PatternResolution::Variant(second) = &restored_match.arms[1].pattern else {
            panic!("second observation")
        };
        assert_ne!(restored_case.scope, second.candidates[0].case_instantiation.as_ref().unwrap().scope);
        let native::PatternResolution::Variant(inner) = restored_pattern.candidates[0].fields[0].child.as_ref() else {
            panic!("nested observation")
        };
        assert!(
            restored
                .graph
                .scope_contains(restored_case.scope, inner.candidates[0].case_instantiation.as_ref().unwrap().scope)
        );
        assert_eq!(source_case.scope, restored_case.scope);
        assert_eq!(source_case.constraints.len(), 1, "opening must retain the constructor conformance");
        assert_eq!(
            source_case.constraints, restored_case.constraints,
            "artifact relocation must preserve the scoped conformance"
        );
        let [
            LocalConstraint::Conforms {
                subject: LocalType::Rigid(subject),
                trait_ref,
            },
        ] = restored_case.constraints.as_ref()
        else {
            panic!("expected a conformance on the case-local rigid");
        };
        assert_eq!(trait_ref.declaration.name.as_ref(), "Evidence");
        assert_eq!(trait_ref.arguments.as_ref(), [LocalType::Rigid(*subject)]);
        assert!(restored_pattern.candidates[0].proof.local_equalities.contains(&restored_case.constraints[0]));
        let second_case = second.candidates[0].case_instantiation.as_ref().unwrap();
        let [
            LocalConstraint::Conforms {
                subject: LocalType::Rigid(second_subject),
                ..
            },
        ] = second_case.constraints.as_ref()
        else {
            panic!("expected a distinct conformance in the second arm");
        };
        assert_ne!(subject, second_subject);
        let mut cross_scope = record.clone();
        let wire::CallablePatternV1::Variant { candidates, .. } = &mut cross_scope.match_resolutions[0].arms[0].pattern else {
            panic!("expected a wire variant");
        };
        let wire::CallableLocalConstraintV1::Conforms { arguments, .. } = &mut candidates[0].case_instantiation.as_mut().unwrap().constraints[0] else {
            panic!("expected a wire conformance");
        };
        arguments[0] = wire::CallableLocalTypeV1::Rigid { rigid: second_subject.0 };
        assert!(
            cross_scope.validate_proof_graph(&limits).is_err(),
            "a sibling arm's rigid must not escape into a trait argument"
        );
        assert_eq!(
            source_case.local_rigids.values().copied().collect::<Vec<_>>(),
            restored_case.local_rigids.values().copied().collect::<Vec<_>>()
        );
        assert!(restored_case.local_rigids.is_frozen());
        assert!(restored_pattern.candidates[0].proof.local_bindings.is_frozen());
        assert_eq!(source_case.result_type.free_rigids(), restored_case.result_type.free_rigids());
        for (source, restored) in callable.local_proof_graph.rigids().iter().zip(restored.graph.rigids()) {
            assert_eq!(restored.kind, relocation.kind(types.kind(source.kind).unwrap()).unwrap());
            match (&source.origin, &restored.origin) {
                (
                    RigidOrigin::VariantParameter { variant, parameter },
                    RigidOrigin::VariantParameter {
                        variant: fresh_variant,
                        parameter: fresh_parameter,
                    },
                ) => {
                    assert_eq!(variant, fresh_variant);
                    assert_eq!(*fresh_parameter, relocation.parameter(types.parameter(*parameter).unwrap()).unwrap());
                }
                (RigidOrigin::Synthetic, RigidOrigin::Synthetic) => {}
                _ => panic!("rigid origin changed"),
            }
        }
        let exact = budget.requested();
        let mut fits = AllocationBudget::new(exact);
        crate::artifact::import::proof::import_callable_proofs(&record, crate::identity::BodyId(0), &relocation, &limits, &mut fits).unwrap();
        assert_eq!(fits.requested(), exact);
        let mut short = AllocationBudget::new(exact - 1);
        assert!(crate::artifact::import::proof::import_callable_proofs(&record, crate::identity::BodyId(0), &relocation, &limits, &mut short).is_err());
        assert_eq!(short.requested(), 0);
        let mut malformed = record.clone();
        malformed.local_proof_graph.as_mut().unwrap().rigids[0].kind = telos_compiler_artifact::semantic::type_store::ArtifactKindId(u32::MAX);
        let mut rollback = AllocationBudget::new(1 << 20);
        assert!(crate::artifact::import::proof::import_callable_proofs(&malformed, crate::identity::BodyId(0), &relocation, &limits, &mut rollback).is_err());
        assert_eq!(rollback.requested(), 0);
    }
}
