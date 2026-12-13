use super::*;
use crate::match_semantics as native;
use crate::types::TypeKnowledge;
use crate::types::proof::*;
use crate::types::rigid::{LocalCallableParameter, LocalConstraint, LocalRecordField, LocalTupleElement, LocalType, RigidOrigin};
use telos_compiler_artifact::semantic::world as wire;

pub(in crate::artifact) struct ImportedCallableProofs {
    pub graph: Arc<CallableProofGraph>,
    pub matches: Arc<FrozenMatchResolutionIndex>,
    pub sites: Arc<FrozenPatternSiteResolutionIndex>,
}

#[allow(dead_code, reason = "legacy V1 proof payload importer retained for artifact compatibility")]
pub(in crate::artifact) fn import_callable_proofs(
    record: &wire::CallableAnalysisRecordV1,
    body: crate::identity::BodyId,
    relocation: &TypeRelocation,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<ImportedCallableProofs, ArtifactError> {
    record.validate_proof_graph(limits)?;
    import_callable_proofs_parts(
        &record.local_proof_graph,
        &record.match_resolutions,
        &record.pattern_site_resolutions,
        body,
        relocation,
        CallableBindingRelocation::default(),
        allocations,
    )
}

pub(super) fn import_callable_proofs_v2(
    record: &wire::CallableAnalysisRecordV2,
    body: crate::identity::BodyId,
    relocation: &TypeRelocation,
    limits: &ValidationLimits,
    binding_relocation: CallableBindingRelocation<'_>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedCallableProofs, ArtifactError> {
    record.validate_proof_graph(limits)?;
    import_callable_proofs_parts(
        &record.local_proof_graph,
        &record.match_resolutions,
        &record.pattern_site_resolutions,
        body,
        relocation,
        binding_relocation,
        allocations,
    )
}

fn import_callable_proofs_parts(
    local_proof_graph: &Option<wire::CallableProofGraphV1>,
    match_resolutions: &[wire::CallableMatchResolutionV1],
    pattern_site_resolutions: &[wire::CallablePatternSiteResolutionV1],
    body: crate::identity::BodyId,
    relocation: &TypeRelocation,
    binding_relocation: CallableBindingRelocation<'_>,
    allocations: &mut AllocationBudget,
) -> Result<ImportedCallableProofs, ArtifactError> {
    let mut child = allocations.child(allocations.remaining());
    let mut import = ProofImport {
        binding_relocation,
        relocation,
        allocations: &mut child,
    };
    let graph = if let Some(graph) = local_proof_graph {
        CallableProofGraph {
            scopes: import.map(&graph.scopes, |_, scope| {
                Ok(CallableProofScope {
                    parent: scope.parent.map(ProofScopeOrdinal),
                })
            })?,
            rigids: import.map(&graph.rigids, |import, rigid| {
                Ok(CallableRigid {
                    scope: ProofScopeOrdinal(rigid.scope),
                    kind: import.relocation.kind(rigid.kind)?,
                    origin: match &rigid.origin {
                        wire::CallableRigidOriginV1::Synthetic => RigidOrigin::Synthetic,
                        wire::CallableRigidOriginV1::VariantParameter { variant, parameter } => RigidOrigin::VariantParameter {
                            variant: import_stable_variant_with_allocation_budget(variant, import.allocations)?,
                            parameter: import.relocation.parameter(*parameter)?,
                        },
                    },
                })
            })?,
        }
    } else {
        CallableProofGraph::default()
    };
    graph.validate().map_err(|_| referential("imported callable proof graph is invalid"))?;
    let graph = import.allocations.arc(graph).map_err(allocation_error)?;
    let rows = import.map(match_resolutions, |import, resolution| {
        let expression = crate::identity::ExpressionId::new(body, crate::identity::LocalExpressionId(resolution.expression));
        Ok((
            expression,
            native::MatchResolution {
                expression,
                scrutinee_expression: resolution
                    .scrutinee_expression
                    .0
                    .map(|ordinal| crate::identity::ExpressionId::new(body, crate::identity::LocalExpressionId(ordinal))),
                scrutinee: import.knowledge(&resolution.scrutinee)?,
                initial_space: import.space(&resolution.initial_space)?,
                arms: import.map_boxed(&resolution.arms, |import, arm| {
                    Ok(native::MatchArmResolution {
                        arm_index: arm.arm_index,
                        pattern: import.pattern(&arm.pattern)?,
                        reachable_space: import.space(&arm.reachable_space)?,
                        residual_after: import.space(&arm.residual_after)?,
                        bindings: import.bindings(&arm.bindings)?,
                        proof: import.proof(&arm.proof)?,
                        usefulness: usefulness(&arm.usefulness),
                        branch_result: import.knowledge(&arm.branch_result)?,
                    })
                })?,
                result: import.knowledge(&resolution.result)?,
                exhaustiveness: match &resolution.exhaustiveness {
                    wire::CallableExhaustivenessV1::Proven => native::ExhaustivenessResult::Proven,
                    wire::CallableExhaustivenessV1::Blocked { reason } => native::ExhaustivenessResult::Blocked(import.reason(reason)?),
                    wire::CallableExhaustivenessV1::Missing { witnesses } => {
                        native::ExhaustivenessResult::Missing(import.map_boxed(witnesses, |import, witness| import.witness(witness))?)
                    }
                },
            },
        ))
    })?;
    let matches = import_analysis_map(rows, import.allocations, "imported match expressions are not canonical")?;
    let matches = import.allocations.arc(matches).map_err(allocation_error)?;
    let rows = import.map(pattern_site_resolutions, |import, site| {
        let kind = match site.kind {
            wire::CallablePatternSiteKindV1::IfLet => native::PatternSiteKind::IfLet,
            wire::CallablePatternSiteKindV1::WhileLet => native::PatternSiteKind::WhileLet,
            wire::CallablePatternSiteKindV1::ForLane => native::PatternSiteKind::ForLane,
            wire::CallablePatternSiteKindV1::Declaration => native::PatternSiteKind::Declaration,
        };
        let range = import_callable_range(&site.range)?;
        Ok((
            native::PatternSiteKey::new(kind, range),
            native::PatternSiteResolution {
                kind,
                range,
                subject: import.knowledge(&site.subject)?,
                pattern: import.pattern(&site.pattern)?,
                bindings: import.bindings(&site.bindings)?,
                usefulness: usefulness(&site.usefulness),
            },
        ))
    })?;
    let sites = import_analysis_map(rows, import.allocations, "imported pattern sites are not canonical")?;
    let sites = import.allocations.arc(sites).map_err(allocation_error)?;
    allocations.commit_child(child).map_err(allocation_error)?;
    Ok(ImportedCallableProofs { graph, matches, sites })
}

fn usefulness(value: &wire::CallablePatternUsefulnessV1) -> native::PatternUsefulness {
    match value {
        wire::CallablePatternUsefulnessV1::Useful => native::PatternUsefulness::Useful,
        wire::CallablePatternUsefulnessV1::Redundant => native::PatternUsefulness::Redundant,
        wire::CallablePatternUsefulnessV1::Impossible => native::PatternUsefulness::Impossible,
    }
}
struct ProofImport<'a> {
    binding_relocation: CallableBindingRelocation<'a>,
    relocation: &'a TypeRelocation,
    allocations: &'a mut AllocationBudget,
}

pub(in crate::artifact) fn import_static_definition_pattern_table(
    table: &wire::CanonicalStaticPatternTableV1,
    owner: &crate::identity::DeclarationId,
    local_count: u32,
    relocation: &TypeRelocation,
    allocations: &mut AllocationBudget,
) -> Result<(Arc<CallableProofGraph>, Arc<[crate::static_definition::CanonicalStaticPattern]>), ArtifactError> {
    let mut child = allocations.child(allocations.remaining());
    let graph = if let Some(graph) = &table.local_proof_graph {
        let graph_owner = import_stable_declaration_with_allocation_budget(&graph.owner, &mut child)?;
        if &graph_owner != owner {
            return Err(referential("imported static definition proof graph belongs to another declaration"));
        }
        let mut import = ProofImport {
            binding_relocation: CallableBindingRelocation::default(),
            relocation,
            allocations: &mut child,
        };
        CallableProofGraph {
            scopes: import.map(&graph.scopes, |_, scope| {
                Ok(CallableProofScope {
                    parent: scope.parent.map(ProofScopeOrdinal),
                })
            })?,
            rigids: import.map(&graph.rigids, |import, rigid| {
                Ok(CallableRigid {
                    scope: ProofScopeOrdinal(rigid.scope),
                    kind: import.relocation.kind(rigid.kind)?,
                    origin: match &rigid.origin {
                        wire::CallableRigidOriginV1::Synthetic => RigidOrigin::Synthetic,
                        wire::CallableRigidOriginV1::VariantParameter { variant, parameter } => RigidOrigin::VariantParameter {
                            variant: import_stable_variant_with_allocation_budget(variant, import.allocations)?,
                            parameter: import.relocation.parameter(*parameter)?,
                        },
                    },
                })
            })?,
        }
    } else {
        CallableProofGraph::default()
    };
    graph.validate().map_err(|_| referential("imported static definition proof graph is invalid"))?;
    let graph = child.arc(graph).map_err(allocation_error)?;

    let mut patterns = child.vector(table.patterns.len()).map_err(allocation_error)?;
    for row in &table.patterns {
        let mut bindings = child.vector(row.bindings.len()).map_err(allocation_error)?;
        for (index, binding) in row.bindings.iter().enumerate() {
            if usize::try_from(binding.binding).ok() != Some(index) || binding.slot >= local_count {
                return Err(referential("imported static definition pattern binding or slot is invalid"));
            }
            bindings.push((crate::identity::BindingId(binding.binding), binding.slot));
        }
        let pattern = ProofImport {
            binding_relocation: CallableBindingRelocation::default(),
            relocation,
            allocations: &mut child,
        }
        .pattern(&row.pattern)?;
        patterns.push(crate::static_definition::CanonicalStaticPattern {
            pattern,
            arm_index: row.arm_index,
            bindings: child.boxed_slice(bindings).map_err(allocation_error)?,
        });
    }
    let patterns = child.arc_slice(patterns).map_err(allocation_error)?;
    allocations.commit_child(child).map_err(allocation_error)?;
    Ok((graph, patterns))
}

pub(super) fn import_static_callable_pattern(
    pattern: &wire::CallablePatternV1,
    relocation: &TypeRelocation,
    allocations: &mut AllocationBudget,
) -> Result<FrozenPatternResolution, ArtifactError> {
    ProofImport {
        binding_relocation: CallableBindingRelocation::default(),
        relocation,
        allocations,
    }
    .pattern(pattern)
}

impl ProofImport<'_> {
    fn map<T, U>(&mut self, source: &[T], mut convert: impl FnMut(&mut Self, &T) -> Result<U, ArtifactError>) -> Result<Vec<U>, ArtifactError> {
        let mut result = self.allocations.vector(source.len()).map_err(allocation_error)?;
        for element in source {
            result.push(convert(self, element)?);
        }
        Ok(result)
    }
    fn map_boxed<T, U>(&mut self, source: &[T], convert: impl FnMut(&mut Self, &T) -> Result<U, ArtifactError>) -> Result<Box<[U]>, ArtifactError> {
        let source = self.map(source, convert)?;
        self.allocations.boxed_slice(source).map_err(allocation_error)
    }
    fn knowledge(&mut self, value: &wire::TypeKnowledgeV1) -> Result<TypeKnowledge, ArtifactError> {
        import_type_knowledge_with_allocation_budget(value, self.relocation, self.allocations)
    }
    fn reason(&mut self, value: &wire::CallableBlockReasonV1) -> Result<crate::types::BlockReason, ArtifactError> {
        import_callable_block_reason(value, self.relocation, self.allocations)
    }
    fn label(&mut self, label: &Option<Box<str>>) -> Result<Option<Box<str>>, ArtifactError> {
        label
            .as_ref()
            .map(|label| self.allocations.boxed_str(label).map_err(allocation_error))
            .transpose()
    }
    fn local(&mut self, term: &wire::CallableLocalTypeV1) -> Result<FrozenLocalType, ArtifactError> {
        use wire::CallableLocalTypeV1 as L;
        Ok(match term {
            L::Canonical { ty } => LocalType::Canonical(self.relocation.ty(*ty)?),
            L::Rigid { rigid } => LocalType::Rigid(ProofRigidOrdinal(*rigid)),
            L::Applied { origin, arguments } => {
                let origin = self.local(origin)?;
                let origin = self.allocations.boxed(origin).map_err(allocation_error)?;
                LocalType::Applied {
                    origin,
                    arguments: self.map_boxed(arguments, |import, term| import.local(term))?,
                }
            }
            L::ExactCase { variant, enum_type } => {
                let variant = import_stable_variant_with_allocation_budget(variant, self.allocations)?;
                let enum_type = self.local(enum_type)?;
                LocalType::ExactCase {
                    variant,
                    enum_type: self.allocations.boxed(enum_type).map_err(allocation_error)?,
                }
            }
            L::Union { members } => LocalType::Union(self.map_boxed(members, |import, term| import.local(term))?),
            L::Intersection { members } => LocalType::Intersection(self.map_boxed(members, |import, term| import.local(term))?),
            L::Tuple { elements } => LocalType::Tuple(self.map_boxed(elements, |import, element| {
                Ok(LocalTupleElement {
                    label: import.label(&element.label)?,
                    ty: import.local(&element.ty)?,
                })
            })?),
            L::Record { fields } => LocalType::Record(self.map_boxed(fields, |import, field| {
                Ok(LocalRecordField {
                    key: import.key(&field.key)?,
                    ty: import.local(&field.ty)?,
                })
            })?),
            L::Callable { parameters, return_type } => {
                let parameters = self.map_boxed(parameters, |import, parameter| {
                    Ok(LocalCallableParameter {
                        label: import.label(&parameter.label)?,
                        ty: import.local(&parameter.ty)?,
                        rest: match if parameter.rest >= 4 { (parameter.rest - 4) / 3 + 1 } else { parameter.rest } {
                            0 => telos_ast::ast::RestMode::None,
                            1 => telos_ast::ast::RestMode::Positional,
                            2 => telos_ast::ast::RestMode::Labeled,
                            3 => telos_ast::ast::RestMode::Complete,
                            _ => return Err(referential("invalid local callable rest mode")),
                        },
                        rest_value: if parameter.rest >= 4 {
                            use telos_type_meta::declaration::RestValueKindRef as R;
                            Some(match (parameter.rest - 4) % 3 {
                                0 => R::Unconstrained,
                                1 => R::Element,
                                _ => R::Lane,
                            })
                        } else {
                            None
                        },
                    })
                })?;
                let return_type = self.local(return_type)?;
                LocalType::Callable {
                    parameters,
                    return_type: self.allocations.boxed(return_type).map_err(allocation_error)?,
                }
            }
        })
    }
    fn key(&mut self, key: &telos_compiler_artifact::semantic::type_store::FieldKeyV1) -> Result<ProofFieldKey, ArtifactError> {
        use telos_compiler_artifact::semantic::type_store::FieldKeyV1 as K;
        match key {
            K::Bool { value } => Ok(ProofFieldKey::Bool(*value)),
            K::Int { decimal } => Ok(ProofFieldKey::Int(self.allocations.boxed_str(decimal).map_err(allocation_error)?)),
            K::Symbol { value } => Ok(ProofFieldKey::Symbol(self.allocations.boxed_str(value).map_err(allocation_error)?)),
            K::String { value } => Ok(ProofFieldKey::String(self.allocations.boxed_str(value).map_err(allocation_error)?)),
        }
    }
    fn constraint(&mut self, constraint: &wire::CallableLocalConstraintV1) -> Result<FrozenLocalConstraint, ArtifactError> {
        Ok(match constraint {
            wire::CallableLocalConstraintV1::Subtype { lower, upper } => LocalConstraint::Subtype {
                lower: self.local(lower)?,
                upper: self.local(upper)?,
            },
            wire::CallableLocalConstraintV1::Equivalent { left, right } => LocalConstraint::Equivalent {
                left: self.local(left)?,
                right: self.local(right)?,
            },
            wire::CallableLocalConstraintV1::Conforms {
                subject,
                declaration,
                arguments,
            } => LocalConstraint::Conforms {
                subject: self.local(subject)?,
                trait_ref: crate::types::rigid::LocalTraitRef {
                    declaration: import_stable_declaration_with_allocation_budget(declaration, self.allocations)?,
                    arguments: self.map_boxed(arguments, |import, term| import.local(term))?,
                },
            },
        })
    }
    fn proof(&mut self, proof: &wire::CallableBranchProofV1) -> Result<FrozenBranchProof, ArtifactError> {
        let mut bindings = self.map(&proof.bindings, |import, binding| {
            Ok((import.relocation.parameter(binding.parameter)?, import.relocation.ty(binding.ty)?))
        })?;
        bindings.sort_unstable_by_key(|binding| binding.0);
        let bindings = import_analysis_map(bindings, self.allocations, "relocated proof bindings are duplicated")?;
        let mut local_bindings = self.map(&proof.local_bindings, |import, binding| {
            Ok((import.relocation.parameter(binding.parameter)?, import.local(&binding.ty)?))
        })?;
        local_bindings.sort_unstable_by_key(|binding| binding.0);
        let local_bindings = import_analysis_map(local_bindings, self.allocations, "relocated local proof bindings are duplicated")?;
        Ok(native::BranchProofEnvironment {
            bindings,
            local_bindings,
            equalities: self.map_boxed(&proof.equalities, |import, equality| {
                Ok(match equality {
                    wire::CallableProofConstraintV1::Equal { left, right } => {
                        crate::types::TypeConstraint::Equal(import.relocation.ty(*left)?, import.relocation.ty(*right)?)
                    }
                    wire::CallableProofConstraintV1::Subtype { lower, upper } => {
                        crate::types::TypeConstraint::Subtype(import.relocation.ty(*lower)?, import.relocation.ty(*upper)?)
                    }
                    wire::CallableProofConstraintV1::HasMember { ty, selector } => {
                        crate::types::TypeConstraint::HasMember(import.relocation.ty(*ty)?, import_exact_selector_with_budget(selector, import.allocations)?)
                    }
                })
            })?,
            local_equalities: self.map_boxed(&proof.local_equalities, |import, constraint| import.constraint(constraint))?,
        })
    }
    fn case(&mut self, case: &wire::CallableCaseInstantiationV1) -> Result<FrozenCaseInstantiation, ArtifactError> {
        let mut local_rigids = self.map(&case.local_rigids, |import, binder| {
            Ok((import.relocation.parameter(binder.parameter)?, ProofRigidOrdinal(binder.rigid)))
        })?;
        local_rigids.sort_unstable_by_key(|binding| binding.0);
        Ok(crate::types::CaseInstantiation {
            variant: import_stable_variant_with_allocation_budget(&case.variant, self.allocations)?,
            scope: ProofScopeOrdinal(case.scope),
            local_rigids: import_analysis_map(local_rigids, self.allocations, "relocated case rigids are duplicated")?,
            payload_types: self.map_boxed(&case.payload_types, |import, term| import.local(term))?,
            result_type: self.local(&case.result_type)?,
            constraints: self.map_boxed(&case.constraints, |import, constraint| import.constraint(constraint))?,
        })
    }
    fn bindings(&mut self, bindings: &[wire::CallablePatternBindingV1]) -> Result<Box<[FrozenPatternBinding]>, ArtifactError> {
        self.map_boxed(bindings, |import, binding| {
            Ok(native::PatternBindingResolution {
                binding: import.binding_relocation.binding(binding.binding)?,
                name: import.allocations.boxed_str(&binding.name).map_err(allocation_error)?,
                knowledge: import.knowledge(&binding.knowledge)?,
                local_type: binding.local_type.as_ref().map(|term| import.local(term)).transpose()?,
                source: import_callable_range(&binding.source)?,
            })
        })
    }
    fn pattern(&mut self, pattern: &wire::CallablePatternV1) -> Result<FrozenPatternResolution, ArtifactError> {
        use wire::CallablePatternV1 as P;
        Ok(match pattern {
            P::Wildcard => native::PatternResolution::Wildcard,
            P::Char { value } => native::PatternResolution::Char(char::from_u32(*value).ok_or_else(|| referential("invalid pattern character"))?),
            P::Binding { binding, name, knowledge } => native::PatternResolution::Binding {
                binding: self.binding_relocation.binding(*binding)?,
                name: self.allocations.boxed_str(name).map_err(allocation_error)?,
                knowledge: self.knowledge(knowledge)?,
            },
            P::TypeTest {
                binding,
                name,
                knowledge,
                subject_type,
                target_type,
                classification,
            } => {
                let classification = match classification {
                    Err(reason) => Err(self.reason(reason)?),
                    Ok(checked) => Ok(match checked {
                        wire::CallableTypeTestClassificationV1::ProvenTrue => crate::checker::type_test::TypeTestClassification::ProvenTrue,
                        wire::CallableTypeTestClassificationV1::ProvenFalse => crate::checker::type_test::TypeTestClassification::ProvenFalse,
                        wire::CallableTypeTestClassificationV1::NominalAncestry { classes } => {
                            let mut imported = self.allocations.vector(classes.len()).map_err(allocation_error)?;
                            for class in classes {
                                imported.push(import_stable_declaration_with_allocation_budget(class, self.allocations)?);
                            }
                            crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::NominalAncestry {
                                classes: imported.into_iter().collect(),
                            })
                        }
                        wire::CallableTypeTestClassificationV1::Reified { target, viewer } => {
                            crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::Reified {
                                target: self.relocation.ty(*target)?,
                                viewer: import_stable_module_with_allocation_budget(viewer, self.allocations)?,
                            })
                        }
                        wire::CallableTypeTestClassificationV1::Surface { classes, surfaces, viewer } => {
                            let mut imported_classes = self.allocations.vector(classes.len()).map_err(allocation_error)?;
                            for class in classes {
                                imported_classes.push(import_stable_declaration_with_allocation_budget(class, self.allocations)?);
                            }
                            let mut imported_surfaces = self.allocations.vector(surfaces.len()).map_err(allocation_error)?;
                            for surface in surfaces {
                                imported_surfaces.push(self.relocation.ty(*surface)?);
                            }
                            crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::Surface {
                                classes: imported_classes.into_iter().collect(),
                                surfaces: imported_surfaces.into_iter().collect(),
                                viewer: import_stable_module_with_allocation_budget(viewer, self.allocations)?,
                            })
                        }
                        wire::CallableTypeTestClassificationV1::RuntimeCarrier {
                            binding: target_binding,
                            carrier_type,
                            bound,
                            viewer,
                        } => crate::checker::type_test::TypeTestClassification::Runtime(crate::checker::type_test::TypeTestRuntimeEvidence::RuntimeCarrier {
                            binding: self.binding_relocation.binding(*target_binding)?,
                            carrier_type: self.relocation.ty(*carrier_type)?,
                            bound: self.relocation.ty(*bound)?,
                            viewer: import_stable_module_with_allocation_budget(viewer, self.allocations)?,
                        }),
                    }),
                };
                native::PatternResolution::TypeTest(native::ResolvedTypeTestPattern {
                    binding: self.binding_relocation.binding(*binding)?,
                    name: self.allocations.boxed_str(name).map_err(allocation_error)?,
                    knowledge: self.knowledge(knowledge)?,
                    subject_type: self.relocation.ty(*subject_type)?,
                    target_type: self.relocation.ty(*target_type)?,
                    classification,
                })
            }
            P::Variant {
                owner,
                family,
                owner_candidates,
                selector,
                candidates,
                blocked,
            } => native::PatternResolution::Variant(native::ResolvedVariantPattern {
                owner: owner
                    .as_ref()
                    .map(|owner| import_stable_declaration_with_allocation_budget(owner, self.allocations))
                    .transpose()?,
                family: family
                    .as_ref()
                    .map(|family| {
                        Ok::<_, ArtifactError>(crate::identity::VariantFamilyId::new(
                            import_stable_declaration_with_allocation_budget(&family.owner, self.allocations)?,
                            match &family.selector {
                                telos_compiler_artifact::semantic::type_store::TypeMemberSelectorV1::Named { name } => {
                                    self.allocations.boxed_str(name).map_err(allocation_error)?
                                }
                                _ => return Err(referential("variant family requires a named selector")),
                            },
                        ))
                    })
                    .transpose()?,
                owner_candidates: self.map_boxed(owner_candidates, |import, owner| {
                    import_stable_declaration_with_allocation_budget(owner, import.allocations)
                })?,
                selector: match selector {
                    wire::CallableVariantSelectorV1::WholeFamily => native::VariantSelectorConstraint::WholeFamily,
                    wire::CallableVariantSelectorV1::Exact { selector } => {
                        native::VariantSelectorConstraint::Exact(import_exact_selector_with_budget(selector, self.allocations)?)
                    }
                    wire::CallableVariantSelectorV1::Pattern { pattern } => {
                        native::VariantSelectorConstraint::Pattern(import_selector_pattern_with_allocation_budget(pattern, self.allocations)?)
                    }
                },
                candidates: self.map_boxed(candidates, |import, candidate| {
                    Ok(native::ResolvedVariantCandidate {
                        variant: import_stable_variant_with_allocation_budget(&candidate.variant, import.allocations)?,
                        exact_case: import.relocation.ty(candidate.exact_case)?,
                        fields: import.map_boxed(&candidate.fields, |import, field| {
                            let child = import.pattern(&field.child)?;
                            Ok(native::ResolvedFieldPattern {
                                field: crate::identity::VariantFieldId::new(
                                    import_stable_variant_with_allocation_budget(&field.variant, import.allocations)?,
                                    field.field,
                                ),
                                field_type: import.knowledge(&field.field_type)?,
                                local_type: field.local_type.as_ref().map(|term| import.local(term)).transpose()?,
                                child: import.allocations.boxed(child).map_err(allocation_error)?,
                            })
                        })?,
                        proof: import.proof(&candidate.proof)?,
                        case_instantiation: candidate.case_instantiation.as_ref().map(|case| import.case(case)).transpose()?,
                    })
                })?,
                blocked: blocked.as_ref().map(|reason| self.reason(reason)).transpose()?,
            }),
            P::Product { owner, ty, fields, blocked } => {
                let owner = import_stable_declaration_with_allocation_budget(owner, self.allocations)?;
                native::PatternResolution::Product(native::ResolvedProductPattern {
                    owner: owner.clone_with_allocation_budget(self.allocations).map_err(allocation_error)?,
                    ty: self.relocation.ty(*ty)?,
                    blocked: blocked.as_ref().map(|reason| self.reason(reason)).transpose()?,
                    fields: self.map_boxed(fields, |import, field| {
                        use crate::data_semantics::DataProjectionCoordinate as C;
                        let coordinate = match &field.coordinate {
                            wire::CallableProductCoordinateV1::Positional { index } => C::Positional(*index as usize),
                            wire::CallableProductCoordinateV1::Labeled { label } => C::Labeled(import.allocations.boxed_str(label).map_err(allocation_error)?),
                            wire::CallableProductCoordinateV1::Key { label } => C::Key(crate::field_key::FieldKey::symbol(
                                import.allocations.boxed_str(label).map_err(allocation_error)?,
                            )),
                        };
                        let child = import.pattern(&field.child)?;
                        Ok(native::ResolvedProductField {
                            component: crate::identity::DataComponentId::new(
                                owner.clone_with_allocation_budget(import.allocations).map_err(allocation_error)?,
                                field.component,
                            ),
                            coordinate,
                            ty: import.relocation.ty(field.ty)?,
                            child: import.allocations.boxed(child).map_err(allocation_error)?,
                        })
                    })?,
                })
            }
            P::Or { alternatives } => native::PatternResolution::Or(native::ResolvedOrPattern {
                alternatives: self.map_boxed(alternatives, |import, pattern| import.pattern(pattern))?,
            }),
            P::Tuple { elements } => {
                let mut entries = self.allocations.vector(elements.len()).map_err(allocation_error)?;
                for (index, pattern) in elements.iter().enumerate() {
                    entries.push(native::ResolvedTuplePatternEntry {
                        coordinate: native::TuplePatternCoordinate::Positional { index },
                        component_index: Some(index),
                        child: self.pattern(pattern)?,
                    });
                }
                native::PatternResolution::Tuple(self.allocations.boxed_slice(entries).map_err(allocation_error)?)
            }
            P::TupleCoordinates { entries: source_entries } => native::PatternResolution::Tuple(self.map_boxed(source_entries, |import, entry| {
                let coordinate = match &entry.coordinate {
                    wire::CallableTuplePatternCoordinateV1::Positional { index } => native::TuplePatternCoordinate::Positional {
                        index: usize::try_from(*index).map_err(|_| referential("tuple pattern positional coordinate overflows host index"))?,
                    },
                    wire::CallableTuplePatternCoordinateV1::Labeled { label } => native::TuplePatternCoordinate::Labeled {
                        label: import.allocations.boxed_str(label).map_err(allocation_error)?,
                    },
                };
                let child = import.pattern(&entry.child)?;
                Ok(native::ResolvedTuplePatternEntry {
                    coordinate,
                    component_index: entry
                        .component_index
                        .map(usize::try_from)
                        .transpose()
                        .map_err(|_| referential("tuple pattern component index overflows host index"))?,
                    child,
                })
            })?),
            P::List { prefix, rest } => native::PatternResolution::List(native::ResolvedListPattern {
                prefix: self.map_boxed(prefix, |import, pattern| import.pattern(pattern))?,
                rest: rest
                    .as_ref()
                    .map(|pattern| {
                        let pattern = self.pattern(pattern)?;
                        self.allocations.boxed(pattern).map_err(allocation_error)
                    })
                    .transpose()?,
            }),
            P::Record { fields } => native::PatternResolution::Record(self.map_boxed(fields, |import, field| {
                let child = import.pattern(&field.child)?;
                Ok(native::ResolvedRecordFieldPattern {
                    label: import.allocations.boxed_str(&field.label).map_err(allocation_error)?,
                    child: import.allocations.boxed(child).map_err(allocation_error)?,
                })
            })?),
            P::Map { entries } => native::PatternResolution::Map(self.map_boxed(entries, |import, entry| {
                let child = import.pattern(&entry.child)?;
                Ok(native::ResolvedMapEntryPattern {
                    key: match &entry.key {
                        wire::CallableMapPatternKeyV1::Symbol { value } => {
                            telos_ast::ast::MapPatternKey::Symbol(import.allocations.string(value).map_err(allocation_error)?)
                        }
                        wire::CallableMapPatternKeyV1::String { value } => {
                            telos_ast::ast::MapPatternKey::String(import.allocations.string(value).map_err(allocation_error)?)
                        }
                        wire::CallableMapPatternKeyV1::Int { digits, radix } => telos_ast::ast::MapPatternKey::Int {
                            digits: import.allocations.string(digits).map_err(allocation_error)?,
                            radix: *radix,
                        },
                    },
                    child: import.allocations.boxed(child).map_err(allocation_error)?,
                })
            })?),
        })
    }
    fn space(&mut self, space: &wire::CallablePatternSpaceV1) -> Result<native::PatternSpaceSummary, ArtifactError> {
        use wire::CallablePatternSpaceV1 as S;
        Ok(match space {
            S::Empty => native::PatternSpaceSummary::Empty,
            S::List => native::PatternSpaceSummary::List,
            S::Char { value } => native::PatternSpaceSummary::Char(char::from_u32(*value).ok_or_else(|| referential("invalid pattern-space character"))?),
            S::Blocked { reason } => native::PatternSpaceSummary::Blocked(self.reason(reason)?),
            S::Opaque { ty } => native::PatternSpaceSummary::Opaque(self.relocation.ty(*ty)?),
            S::Union { members } => native::PatternSpaceSummary::Union(self.map_boxed(members, |import, space| import.space(space))?),
            S::Tuple { elements } => native::PatternSpaceSummary::Tuple(self.map_boxed(elements, |import, space| import.space(space))?),
            S::Variant { variant, exact_case, fields } => native::PatternSpaceSummary::Variant {
                variant: import_stable_variant_with_allocation_budget(variant, self.allocations)?,
                exact_case: self.relocation.ty(*exact_case)?,
                fields: self.map_boxed(fields, |import, space| import.space(space))?,
            },
        })
    }
    fn witness(&mut self, witness: &wire::CallableCoverageWitnessV1) -> Result<native::CoverageWitness, ArtifactError> {
        use wire::CallableCoverageWitnessV1 as W;
        Ok(match witness {
            W::Wildcard => native::CoverageWitness::Wildcard,
            W::Char { value } => native::CoverageWitness::Char(char::from_u32(*value).ok_or_else(|| referential("invalid coverage character"))?),
            W::Opaque { ty } => native::CoverageWitness::Opaque(self.relocation.ty(*ty)?),
            W::Tuple { elements } => native::CoverageWitness::Tuple(self.map_boxed(elements, |import, witness| import.witness(witness))?),
            W::List { elements } => native::CoverageWitness::List(self.map_boxed(elements, |import, witness| import.witness(witness))?),
            W::Variant { variant, exact_case, fields } => native::CoverageWitness::Variant {
                variant: import_stable_variant_with_allocation_budget(variant, self.allocations)?,
                exact_case: self.relocation.ty(*exact_case)?,
                fields: self.map_boxed(fields, |import, witness| import.witness(witness))?,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_compiler_artifact::semantic::type_store::FieldKeyV1;

    #[test]
    fn callable_proof_record_keys_import_with_exact_charged_content_backing() {
        let limits = ValidationLimits::default();
        let store = TypeStore::new();
        let artifact_identity_projects_1 = telos_modules::ProjectUniverse::new();
        let types = crate::types::store::artifact::TypeExportContext::new_full(
            &store,
            crate::metadata::stable_identity::StableIdentityContext::new(&artifact_identity_projects_1),
        )
        .unwrap();
        let graph = types.project_graph(&store, &limits).unwrap();
        let (_, relocation) = TypeStore::import_type_graph(&graph, &limits).unwrap();
        let keys = [
            FieldKeyV1::Symbol { value: "field".into() },
            FieldKeyV1::String { value: "a label".into() },
            FieldKeyV1::Int {
                decimal: "123456789012345678901234567890".into(),
            },
            FieldKeyV1::Bool { value: true },
        ];
        let build = |budget: &mut AllocationBudget| -> Result<Vec<ProofFieldKey>, ArtifactError> {
            let mut child = budget.child(budget.remaining());
            let mut import = ProofImport {
                binding_relocation: CallableBindingRelocation::default(),
                relocation: &relocation,
                allocations: &mut child,
            };
            let keys = import.map(&keys, |import, key| import.key(key))?;
            budget.commit_child(child).map_err(allocation_error)?;
            Ok(keys)
        };
        let mut budget = AllocationBudget::new(4096);
        let imported = build(&mut budget).unwrap();
        assert_eq!(
            imported,
            vec![
                ProofFieldKey::Symbol("field".into()),
                ProofFieldKey::String("a label".into()),
                ProofFieldKey::Int("123456789012345678901234567890".into()),
                ProofFieldKey::Bool(true)
            ]
        );
        let exact = budget.requested();
        assert_eq!(build(&mut AllocationBudget::new(exact)).unwrap(), imported);
        let mut short = AllocationBudget::new(exact - 1);
        assert!(build(&mut short).is_err());
        assert_eq!(short.requested(), 0);
    }
}
