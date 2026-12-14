//! ACQ-035-A: in-memory source-only send-fact relocation experiment.
//!
//! This is deliberately diagnostic-only. It is neither a persistent cache format
//! nor permission to publish an imported analysis as a source-checker value.

use super::checked_body_frontier::CheckedBodyDependencyFrontier;
use super::*;
use crate::bilateral::{self, BilateralDispatchPlan, OrientationPlan, ResultEvidence};
use crate::caller_contract::{CallBoundaryAnalysis, CallerSendContract, ProvenSendContract};
use crate::checker::analysis::{CallableAnalysis, ExpressionAnalysisIndex};
#[cfg(test)]
use crate::identity::ExpressionId;
use crate::types::TypeId;
use crate::types::store::artifact::TypeRelocation;
use telos_common::range::SourceRange;
use telos_compiler_artifact::semantic::type_store::ArtifactTypeId;
use telos_compiler_artifact::semantic::world::StaticSemanticDependencyV1;
use telos_type_meta::identity::StableDeclarationRef;

#[derive(Clone, Debug, Eq, PartialEq)]
enum Boundary {
    Proven {
        arguments: Option<ArtifactTypeId>,
        result: Option<ArtifactTypeId>,
    },
    Checked {
        message: ArtifactTypeId,
        arguments: ArtifactTypeId,
        result: ArtifactTypeId,
    },
}

impl Boundary {
    fn capture(value: CallBoundaryAnalysis, types: &TypeExportContext<'_>) -> Result<Self, ArtifactError> {
        Ok(match value {
            CallBoundaryAnalysis::Proven(value) => Self::Proven {
                arguments: value.arguments.map(|ty| types.ty(ty)).transpose()?,
                result: value.result.map(|ty| types.ty(ty)).transpose()?,
            },
            CallBoundaryAnalysis::Checked(value) => Self::Checked {
                message: types.ty(value.message_type)?,
                arguments: types.ty(value.arguments)?,
                result: types.ty(value.result)?,
            },
        })
    }

    fn relocate(&self, relocation: &TypeRelocation) -> Result<CallBoundaryAnalysis, ArtifactError> {
        Ok(match *self {
            Self::Proven { arguments, result } => CallBoundaryAnalysis::Proven(ProvenSendContract {
                arguments: arguments.map(|ty| relocation.ty(ty)).transpose()?,
                result: result.map(|ty| relocation.ty(ty)).transpose()?,
            }),
            Self::Checked { message, arguments, result } => CallBoundaryAnalysis::Checked(CallerSendContract {
                message_type: relocation.ty(message)?,
                arguments: relocation.ty(arguments)?,
                result: relocation.ty(result)?,
            }),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ResultFact {
    Proven(ArtifactTypeId),
    Checked(Option<ArtifactTypeId>),
}

impl ResultFact {
    fn capture(value: ResultEvidence, types: &TypeExportContext<'_>) -> Result<Self, ArtifactError> {
        Ok(match value {
            ResultEvidence::StaticallyProven(ty) => Self::Proven(types.ty(ty)?),
            ResultEvidence::RuntimeChecked { expected } => Self::Checked(expected.map(|ty| types.ty(ty)).transpose()?),
        })
    }

    fn relocate(&self, relocation: &TypeRelocation) -> Result<ResultEvidence, ArtifactError> {
        Ok(match *self {
            Self::Proven(ty) => ResultEvidence::StaticallyProven(relocation.ty(ty)?),
            Self::Checked(expected) => ResultEvidence::RuntimeChecked {
                expected: expected.map(|ty| relocation.ty(ty)).transpose()?,
            },
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum OrientationFact {
    Absent,
    ClosedMiss(StableDeclarationRef),
    Admitted {
        selector: ExactSelectorV1,
        callable: StableCallableRef,
        exact: bool,
        entry: bilateral::EntryEvidence,
        result: ResultFact,
        decline: bilateral::DeclineEvidence,
    },
    Residual {
        selector: ExactSelectorV1,
        reason: bilateral::ResidualReason,
        result: ResultFact,
        decline: bilateral::DeclineEvidence,
    },
}

impl OrientationFact {
    fn capture(value: &OrientationPlan, types: &TypeExportContext<'_>) -> Result<Self, ArtifactError> {
        use bilateral::{CandidateBinding, RefutationEvidence};
        Ok(match value {
            OrientationPlan::Refuted {
                proof: RefutationEvidence::NoOrientationInRegistry,
            } => Self::Absent,
            OrientationPlan::Refuted {
                proof: RefutationEvidence::ClosedReceiverMiss { receiver },
            } => Self::ClosedMiss(to_stable_declaration_with_context(receiver, types.identity_context())),
            OrientationPlan::Admitted {
                selector,
                binding,
                entry,
                result,
                decline,
            } => Self::Admitted {
                selector: export_exact_selector(selector),
                callable: to_stable_callable_with_context(binding.callable(), types.identity_context()),
                exact: matches!(binding, CandidateBinding::Exact(_)),
                entry: *entry,
                result: ResultFact::capture(*result, types)?,
                decline: *decline,
            },
            OrientationPlan::Residual {
                selector,
                reason,
                result,
                decline,
            } => Self::Residual {
                selector: export_exact_selector(selector),
                reason: *reason,
                result: ResultFact::capture(*result, types)?,
                decline: *decline,
            },
        })
    }

    fn relocate(&self, relocation: &TypeRelocation, budget: &mut AllocationBudget) -> Result<OrientationPlan, ArtifactError> {
        use crate::artifact::import::{
            import_exact_selector_with_budget, import_stable_callable_with_allocation_budget, import_stable_declaration_with_allocation_budget,
        };
        use bilateral::{CandidateBinding, RefutationEvidence};
        Ok(match self {
            Self::Absent => OrientationPlan::Refuted {
                proof: RefutationEvidence::NoOrientationInRegistry,
            },
            Self::ClosedMiss(receiver) => OrientationPlan::Refuted {
                proof: RefutationEvidence::ClosedReceiverMiss {
                    receiver: import_stable_declaration_with_allocation_budget(receiver, budget)?,
                },
            },
            Self::Admitted {
                selector,
                callable,
                exact,
                entry,
                result,
                decline,
            } => {
                let callable = import_stable_callable_with_allocation_budget(callable, budget)?;
                OrientationPlan::Admitted {
                    selector: import_exact_selector_with_budget(selector, budget)?,
                    binding: if *exact {
                        CandidateBinding::Exact(callable)
                    } else {
                        CandidateBinding::Virtual { declared: callable }
                    },
                    entry: *entry,
                    result: result.relocate(relocation)?,
                    decline: *decline,
                }
            }
            Self::Residual {
                selector,
                reason,
                result,
                decline,
            } => OrientationPlan::Residual {
                selector: import_exact_selector_with_budget(selector, budget)?,
                reason: *reason,
                result: result.relocate(relocation)?,
                decline: *decline,
            },
        })
    }
}

// This in-memory experiment retains the registry's static operator spelling.
// A disk format must encode and validate an explicit operator tag.
#[derive(Clone, Debug, Eq, PartialEq)]
struct BilateralFact {
    operator: &'static str,
    left: Option<ArtifactTypeId>,
    right: Option<ArtifactTypeId>,
    result: Option<ArtifactTypeId>,
    direct: OrientationFact,
    reflected: OrientationFact,
    preference: bilateral::CandidatePreference,
    transform: bilateral::BilateralResultTransform,
    direct_boundary: Option<Boundary>,
    reflected_boundary: Option<Boundary>,
    dependencies: Vec<StaticSemanticDependencyV1>,
}

impl BilateralFact {
    fn capture(value: &BilateralDispatchPlan, types: &TypeExportContext<'_>) -> Result<Self, ArtifactError> {
        Ok(Self {
            operator: value.operator,
            left: value.left_type.map(|ty| types.ty(ty)).transpose()?,
            right: value.right_type.map(|ty| types.ty(ty)).transpose()?,
            result: value.result_type.map(|ty| types.ty(ty)).transpose()?,
            direct: OrientationFact::capture(&value.direct, types)?,
            reflected: OrientationFact::capture(&value.reflected, types)?,
            preference: value.preference,
            transform: value.reflected_transform,
            direct_boundary: value.direct_boundary.map(|v| Boundary::capture(v, types)).transpose()?,
            reflected_boundary: value.reflected_boundary.map(|v| Boundary::capture(v, types)).transpose()?,
            dependencies: export_ordered_semantic_dependencies(&value.validity.dependencies, types)?,
        })
    }

    fn relocate(&self, relocation: &TypeRelocation, budget: &mut AllocationBudget) -> Result<BilateralDispatchPlan, ArtifactError> {
        let dependencies = self
            .dependencies
            .iter()
            .map(|dependency| crate::artifact::import::import_checked_body_probe_dependency(dependency, relocation, budget))
            .collect::<Result<Vec<_>, _>>()?;
        let validity = bilateral::PlanValidity::from_dependencies(dependencies);
        if validity.dependencies.len() != self.dependencies.len() {
            return Err(referential("duplicate bilateral validity dependency"));
        }
        Ok(BilateralDispatchPlan {
            operator: self.operator,
            left_type: self.left.map(|ty| relocation.ty(ty)).transpose()?,
            right_type: self.right.map(|ty| relocation.ty(ty)).transpose()?,
            result_type: self.result.map(|ty| relocation.ty(ty)).transpose()?,
            direct: self.direct.relocate(relocation, budget)?,
            reflected: self.reflected.relocate(relocation, budget)?,
            preference: self.preference,
            reflected_transform: self.transform,
            direct_boundary: self.direct_boundary.as_ref().map(|value| value.relocate(relocation)).transpose()?,
            reflected_boundary: self.reflected_boundary.as_ref().map(|value| value.relocate(relocation)).transpose()?,
            validity,
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SendRow {
    ordinal: u32,
    range: SourceRange,
    boundary: Option<Boundary>,
    caller_surface: Option<ArtifactTypeId>,
    bilateral: Option<BilateralFact>,
    interpolation: Option<telos_ast::ast::InterpolationSiteId>,
    bottom: Option<crate::bottom_intrinsic::BottomIntrinsic>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SendFacts {
    owner: StableCallableRef,
    expression_count: usize,
    rows: Vec<SendRow>,
    unreachable: std::collections::BTreeSet<SourceRange>,
}

impl SendFacts {
    fn capture(source: &CallableAnalysis, types: &TypeExportContext<'_>) -> Result<Self, ArtifactError> {
        // Unsupported source-only products must not silently disappear.
        if !source.proof_predicates.is_empty()
            || !source.internal_incidents.is_empty()
            || source
                .expressions
                .values()
                .any(|e| e.call.is_some() || e.alternate_conditional_capability.is_some())
        {
            return Err(referential("unsupported proof-predicate, incident, call handle or alternate capability"));
        }
        let ordinals = callable_analysis_identity_ordinals(&source.callable, source)?;
        let rows = source
            .expressions
            .iter()
            .filter_map(|(id, expression)| {
                if expression.call_boundary.is_none()
                    && expression.caller_surface.is_none()
                    && expression.bilateral_dispatch.is_none()
                    && expression.interpolation_site.is_none()
                    && expression.bottom_intrinsic.is_none()
                {
                    return None;
                }
                Some((|| {
                    Ok(SendRow {
                        ordinal: ordinals.expression(*id).ok_or_else(|| referential("missing source expression ordinal"))?,
                        range: expression.range,
                        boundary: expression.call_boundary.map(|boundary| Boundary::capture(boundary, types)).transpose()?,
                        caller_surface: expression.caller_surface.map(|ty| types.ty(ty)).transpose()?,
                        bilateral: expression
                            .bilateral_dispatch
                            .as_deref()
                            .map(|plan| BilateralFact::capture(plan, types))
                            .transpose()?,
                        interpolation: expression.interpolation_site,
                        bottom: expression.bottom_intrinsic,
                    })
                })())
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?;
        Ok(Self {
            owner: to_stable_callable_with_context(&source.callable, types.identity_context()),
            expression_count: source.expressions.len(),
            rows,
            unreachable: source.unreachable_statements.as_ref().clone(),
        })
    }

    // Validate before returning any reconstructed value. The imported index is
    // immutable; construct a detached map and never mutate the admitted base.
    fn reconstruct(
        &self,
        imported: &CallableAnalysis,
        receiving: &TypeStore,
        relocation: &TypeRelocation,
        identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
    ) -> Result<ExpressionAnalysisIndex, ArtifactError> {
        relocation.verify_store(receiving)?;
        if self.owner != to_stable_callable_with_context(&imported.callable, identity) || self.expression_count != imported.expressions.len() {
            return Err(referential("send-fact owner or expression count mismatch"));
        }
        let ordinals = callable_analysis_identity_ordinals(&imported.callable, imported)?;
        let by_ordinal = ordinals.expressions().map(|(id, ordinal)| (ordinal, id)).collect::<BTreeMap<_, _>>();
        let mut expressions = imported
            .expressions
            .iter()
            .map(|(id, expression)| (*id, expression.clone()))
            .collect::<BTreeMap<_, _>>();
        let mut previous = None;
        let mut budget = AllocationBudget::new(64 << 20);
        for row in &self.rows {
            if previous.is_some_and(|ordinal| row.ordinal <= ordinal)
                || (row.boundary.is_none() && row.caller_surface.is_none() && row.bilateral.is_none() && row.interpolation.is_none() && row.bottom.is_none())
            {
                return Err(referential("noncanonical send-fact row"));
            }
            previous = Some(row.ordinal);
            let id = by_ordinal.get(&row.ordinal).ok_or_else(|| referential("send-fact expression ordinal absent"))?;
            let expression = expressions.get_mut(id).ok_or_else(|| referential("send-fact expression missing"))?;
            if expression.range != row.range
                || expression.call_boundary.is_some()
                || expression.caller_surface.is_some()
                || expression.bilateral_dispatch.is_some()
                || expression.interpolation_site.is_some()
                || expression.bottom_intrinsic.is_some()
            {
                return Err(referential("send-fact attachment mismatch or already populated"));
            }
            expression.call_boundary = row.boundary.as_ref().map(|value| value.relocate(relocation)).transpose()?;
            expression.caller_surface = row.caller_surface.map(|ty| relocation.ty(ty)).transpose()?;
            expression.bilateral_dispatch = row
                .bilateral
                .as_ref()
                .map(|plan| plan.relocate(relocation, &mut budget))
                .transpose()?
                .map(Box::new);
            expression.interpolation_site = row.interpolation;
            expression.bottom_intrinsic = row.bottom;
        }
        Ok(ExpressionAnalysisIndex::from_source(expressions))
    }
}

// In-memory trust boundary, not a persistent authentication scheme.
// The receipt is retained from the authoritative live producer separately
// from the candidate. Typed equality intentionally avoids a second wire
// format or unstable Debug-based hashing of semantic facts.
#[derive(Clone)]
struct SourceAttachmentReceipt {
    callable: crate::identity::CallableId,
    stable_owner: StableCallableRef,
    module_digest: telos_compiler_artifact::ArtifactDigest,
    declaration_range: SourceRange,
    name_range: SourceRange,
    body_range: SourceRange,
    body_digest: telos_compiler_artifact::ArtifactDigest,
    graph_digest: telos_compiler_artifact::ArtifactDigest,
    record: telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2,
    supplement: SendFacts,
    bindings: Vec<crate::identity::BindingId>,
    attachment: crate::source_index::CallableSourceAttachment,
    binding_sites: Vec<(crate::identity::BindingId, crate::source_index::site::SourceSite)>,
    product: crate::db::ProductFingerprint,
}

impl SourceAttachmentReceipt {
    fn digest(text: &str, range: SourceRange) -> Result<telos_compiler_artifact::ArtifactDigest, ArtifactError> {
        let slice = text.get(range.start..range.end).ok_or_else(|| referential("source attachment range invalid"))?;
        Ok(telos_compiler_artifact::ArtifactDigest::digest(slice.as_bytes()))
    }

    fn function_coordinates(snapshot: &SemanticSnapshot, callable: &crate::identity::CallableId) -> Result<(SourceRange, SourceRange), ArtifactError> {
        let unit = snapshot.sources().get(callable.module()).ok_or_else(|| referential("parsed source missing"))?;
        let mut candidates = unit.program.statements.iter().filter_map(|statement| {
            let telos_ast::ast::Statement::Function(function) = statement else {
                return None;
            };
            (crate::module_functions::callable_id_for_function_in(unit.id.clone(), &unit.program.statements, function).as_ref() == Some(callable)
                && function.behavior.body().is_executable())
            .then_some(function)
        });
        let function = candidates.next().ok_or_else(|| referential("exact source module function absent"))?;
        if candidates.next().is_some() {
            return Err(referential("ambiguous source module function"));
        }
        Ok((function.range(), function.name_range()))
    }

    fn capture(
        snapshot: &SemanticSnapshot,
        source: &CallableAnalysis,
        identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
        record: &telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2,
        supplement: &SendFacts,
        graph_bytes: &[u8],
    ) -> Result<Self, ArtifactError> {
        let callable = &source.callable;
        if !callable.is_module_function() || !callable.local.is_primary() || !source.status.is_complete() || !source.diagnostics.is_empty() {
            return Err(referential("source attachment probe requires complete primary module function"));
        }
        let (declaration_range, name_range) = Self::function_coordinates(snapshot, callable)?;
        let unit = snapshot.sources().get(callable.module()).ok_or_else(|| referential("parsed source missing"))?;
        let text = unit.text.as_ref();
        if declaration_range != source.body_range {
            return Err(referential("source body range is not current"));
        }
        let attachment = snapshot
            .source_index
            .formal_attachment(callable)
            .ok_or_else(|| referential("formal source attachment missing"))?
            .clone();
        let stable_owner = to_stable_callable_with_context(callable, identity);
        if record.callable != stable_owner || supplement.owner != stable_owner || attachment.formal_expressions.len() != source.expressions.len() {
            return Err(referential("source owner or expression attachment census mismatch"));
        }
        let mut binding_sites = Vec::new();
        for (id, site_id) in &attachment.formal_bindings {
            let site = snapshot
                .source_index
                .source_site(site_id)
                .ok_or_else(|| referential("formal binding source site missing"))?;
            if !source.bindings.contains_key(id) || site.kind != crate::source_index::site::SourceSiteKind::BindingDeclaration {
                return Err(referential("formal binding source site invalid"));
            }
            Self::digest(text, site.range)?;
            binding_sites.push((*id, site.clone()));
        }
        for site in attachment.expression_sites.iter() {
            Self::digest(text, site.range)?;
        }
        let receipt = Self {
            callable: callable.clone(),
            stable_owner,
            module_digest: telos_compiler_artifact::ArtifactDigest::digest(text.as_bytes()),
            declaration_range,
            name_range,
            body_range: source.body_range,
            body_digest: Self::digest(text, source.body_range)?,
            graph_digest: telos_compiler_artifact::ArtifactDigest::digest_domain("telos.checked-body.probe.type-graph.v1", graph_bytes),
            record: record.clone(),
            supplement: supplement.clone(),
            bindings: callable_analysis_identity_ordinals(callable, source)?.bindings().map(|(id, _)| id).collect(),
            attachment,
            binding_sites,
            product: crate::db::fingerprint::callable_body_product_fingerprint(source, &snapshot.store),
        };
        receipt.verify_source(snapshot, identity, text)?;
        Ok(receipt)
    }

    // The supplied parsed text and scope must be from the current source
    // generation. No checker-provider execution is needed by this method.
    fn verify_source(
        &self,
        snapshot: &SemanticSnapshot,
        identity: &crate::metadata::stable_identity::StableIdentityContext<'_>,
        text: &str,
    ) -> Result<(), ArtifactError> {
        let module = snapshot
            .source_index
            .module(self.callable.module())
            .ok_or_else(|| referential("current source scope missing"))?;
        let (declaration_range, name_range) = Self::function_coordinates(snapshot, &self.callable)?;
        if to_stable_callable_with_context(&self.callable, identity) != self.stable_owner
            || telos_compiler_artifact::ArtifactDigest::digest(text.as_bytes()) != self.module_digest
            || Self::digest(text, self.body_range)? != self.body_digest
            || declaration_range != self.declaration_range
            || name_range != self.name_range
            || declaration_range != self.body_range
        {
            return Err(referential("checked body source attachment is not current"));
        }
        for (_, expected) in &self.binding_sites {
            if module.structure.site(&expected.id) != Some(expected) {
                return Err(referential("checked body binding declaration site changed"));
            }
        }
        Ok(())
    }

    fn verify_payload(
        &self,
        record: &telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2,
        supplement: &SendFacts,
        graph_bytes: &[u8],
        bindings: &[crate::identity::BindingId],
    ) -> Result<(), ArtifactError> {
        if record != &self.record
            || supplement != &self.supplement
            || bindings != self.bindings.as_slice()
            || telos_compiler_artifact::ArtifactDigest::digest_domain("telos.checked-body.probe.type-graph.v1", graph_bytes) != self.graph_digest
        {
            return Err(referential("checked body payload disagrees with trusted receipt"));
        }
        Ok(())
    }

    fn verify_recovered(&self, snapshot: &SemanticSnapshot, recovered: &CallableAnalysis, receiving: &TypeStore) -> Result<(), ArtifactError> {
        let mut index = (*snapshot.source_index).clone();
        index
            .attach_formal_analysis_with_source_owner(
                self.callable.module(),
                recovered,
                &crate::identity::SourceOwner::Module(self.callable.module().clone()),
            )
            .map_err(|_| referential("could not rebuild formal source attachments"))?;
        let rebuilt = index
            .formal_attachment(&self.callable)
            .ok_or_else(|| referential("rebuilt formal attachment absent"))?;
        if recovered.callable != self.callable
            || recovered.body_range != self.body_range
            || rebuilt.callable != self.attachment.callable
            || rebuilt.formal_bindings != self.attachment.formal_bindings
            || rebuilt.formal_expressions != self.attachment.formal_expressions
            || rebuilt.expression_sites != self.attachment.expression_sites
            || rebuilt.exact_targets != self.attachment.exact_targets
            || crate::db::fingerprint::callable_body_product_fingerprint(recovered, receiving) != self.product
        {
            return Err(referential("recovered source attachment or product mismatch"));
        }
        Ok(())
    }
}

// Keep the sidecar graph separate from ordinary artifact root collection.
// High ordinals here are experiment-local, not a persisted schema reservation.
fn register_send_roots(types: &mut TypeExportContext<'_>, source: &CallableAnalysis) -> Result<(), ArtifactError> {
    let owner = StableOwnerRef::Callable(to_stable_callable_with_context(&source.callable, types.identity_context()));
    let mut ordinal = 1u32 << 30;
    let mut register = |ty: TypeId| -> Result<(), ArtifactError> {
        types.register_type_root(
            types.expected_lineage(),
            CanonicalTypeRootKey {
                family_tag: CanonicalRootFamilyTag::CallableAnalysis,
                owner: owner.clone(),
                product_subkey: ordinal,
            },
            ty,
        )?;
        ordinal = ordinal.checked_add(1).ok_or_else(|| referential("send-fact root ordinal overflow"))?;
        Ok(())
    };
    fn boundary_roots(boundary: Option<CallBoundaryAnalysis>, register: &mut impl FnMut(TypeId) -> Result<(), ArtifactError>) -> Result<(), ArtifactError> {
        match boundary {
            Some(CallBoundaryAnalysis::Proven(contract)) => {
                for ty in [contract.arguments, contract.result].into_iter().flatten() {
                    register(ty)?;
                }
            }
            Some(CallBoundaryAnalysis::Checked(contract)) => {
                for ty in [contract.message_type, contract.arguments, contract.result] {
                    register(ty)?;
                }
            }
            None => {}
        }
        Ok(())
    }
    for expression in source.expressions.values() {
        if let Some(ty) = expression.caller_surface {
            register(ty)?;
        }
        boundary_roots(expression.call_boundary, &mut register)?;
        if let Some(plan) = expression.bilateral_dispatch.as_deref() {
            // The existing ordinary body root collector owns all of these
            // dependency identities. Do not silently accept an omitted root.
            if !plan.validity.dependencies.iter().all(|dep| source.semantic_dependencies.contains(dep)) {
                return Err(referential("bilateral validity dependency absent from body dependency set"));
            }
            for ty in [plan.left_type, plan.right_type, plan.result_type].into_iter().flatten() {
                register(ty)?;
            }
            for orientation in [&plan.direct, &plan.reflected] {
                match orientation {
                    OrientationPlan::Admitted { result, .. } | OrientationPlan::Residual { result, .. } => match result {
                        ResultEvidence::StaticallyProven(ty) => register(*ty)?,
                        ResultEvidence::RuntimeChecked { expected: Some(ty) } => register(*ty)?,
                        ResultEvidence::RuntimeChecked { expected: None } => {}
                    },
                    OrientationPlan::Refuted { .. } => {}
                }
            }
            boundary_roots(plan.direct_boundary, &mut register)?;
            boundary_roots(plan.reflected_boundary, &mut register)?;
        }
    }
    Ok(())
}

fn binding_authorities(snapshot: &SemanticSnapshot, source: &CallableAnalysis) -> BTreeMap<crate::identity::BindingId, CallableBindingSourceAuthority> {
    let callable = &source.callable;
    let source_callable = snapshot.callable_signatures.id_for_body(callable).unwrap_or_else(|| callable.clone());
    source
        .bindings
        .iter()
        .filter_map(|(binding, state)| {
            if !matches!(
                source.binding_origins.get(binding),
                Some(crate::checker::analysis::CallableBindingOrigin::BodyLocal)
            ) {
                return None;
            }
            if let Some(site) = snapshot.source_index.source_site_for_binding(callable, *binding) {
                return Some((
                    *binding,
                    CallableBindingSourceAuthority::Source {
                        site: site.id.clone(),
                        range: site.range,
                    },
                ));
            }
            assert!(
                state
                    .parameter
                    .as_ref()
                    .is_some_and(|parameter| snapshot.source_index.parameter_source_site_is_indexed(&source_callable, parameter) == Some(false)),
                "body local lacks source authority: {binding:?} {state:?}"
            );
            Some((*binding, CallableBindingSourceAuthority::GeneratedReceiver))
        })
        .collect()
}

#[cfg(test)]
fn live_module_functions() -> std::sync::Arc<SemanticSnapshot> {
    use std::sync::Arc;
    use telos_modules::{ModuleComponent, ModuleId, ModulePath, ProjectUniverse};
    let module = ModuleId::universe(ModulePath::from_components(vec![
        ModuleComponent::from_identifier("checked_body_probe").unwrap(),
    ]));
    let source = "fn helper(_ value: Int) -> Int = value\nfn applyHelper(_ value: Int) -> Int = module.helper(value)\nfn known(_ value: Int) -> String = value.toString()\nfn checked(_ value: Dynamic) -> Int = value.answer\nfn plus(_ left: Int, _ right: Int) -> Int = left + right\n";
    let parsed = telos_ast::parse(source, 0);
    assert!(parsed.errors.is_empty(), "{:?}", parsed.errors);
    let linked_module = telos_modules::linker::LinkedModule {
        interface: telos_modules::interface::LinkedModuleInterface {
            module: module.clone(),
            kind: telos_modules::source::ModuleKind::Module,
            routes: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::new()),
            metadata: telos_modules::metadata::ModuleMetadata::default(),
        },
        bindings: telos_modules::linker::ModuleBindingLayout::default(),
        linked_reads: Vec::new(),
        runtime_dependencies: Vec::new(),
    };
    let linked = Arc::new(telos_modules::linker::LinkedProgram {
        universe: Arc::new(ProjectUniverse::new()),
        modules: telos_modules::authority::ModuleAuthorityMap::Source(BTreeMap::from([(module.clone(), linked_module)])),
        graphs: telos_modules::graph::ModuleGraphs::default(),
        entry: module.clone(),
        initialization_order: vec![module.clone()],
    });
    let unit = Arc::new(crate::source::ParsedModuleUnit::new(
        module.clone(),
        telos_modules::source::ModuleKind::Module,
        None,
        Arc::from(source),
        Arc::new(parsed.program),
    ));
    let interface = telos_modules::interface::UnlinkedModuleInterface {
        id: module.clone(),
        kind: telos_modules::source::ModuleKind::Module,
        declarations: Default::default(),
        routes: Default::default(),
        route_patterns: Vec::new(),
        imports: Vec::new(),
        exposed_children: Default::default(),
        metadata: telos_modules::metadata::ModuleMetadata::default(),
    };
    let interfaces = BTreeMap::from([(module.clone(), interface)]);
    let mut input = crate::workspace::SemanticWorkspaceInput::new(linked, BTreeMap::from([(module, unit)]), 1).with_interfaces(
        interfaces
            .iter()
            .map(|(module, interface)| (module.clone(), Arc::new(interface.clone())))
            .collect(),
    );
    input.topology = Some(Arc::new(telos_modules::topology::ModuleTopology::from_parts(
        telos_modules::stabilization::ResolverGeneration(input.generation),
        &input.linked.universe,
        &interfaces,
        &BTreeMap::new(),
    )));
    crate::session::SemanticWorkspaceSession::new()
        .update(input)
        .expect("module function fixture")
        .snapshot
}

#[test]
fn portable_observed_frontier_roundtrips_selected_query_families() {
    use crate::db::dependency::SemanticObservation;
    use crate::db::key::{ProductFingerprint, QueryFingerprint, QueryKey};
    use crate::identity::DispatchSide;
    use crate::trait_dispatch::{TraitDispatchBucketKey, TraitDispatchTargetFamily};
    use telos_common::selector::Selector;
    use telos_compiler_artifact::module_world::{ArtifactModuleId, ModuleKindV1, ModuleV2, ModuleWorldV2};
    use telos_type_meta::allocation::AllocationBudget;

    let snapshot = live_module_functions();
    let callable = snapshot.callable_analyses.keys().find(|id| id.is_module_function()).unwrap().clone();
    let module = callable.module().clone();
    let declaration = crate::identity::DeclarationId::new(module.clone(), "PortableFrontierData".into());
    let enum_declaration = crate::identity::DeclarationId::new(module.clone(), "PortableFrontierEnum".into());
    let associated = crate::identity::DeclarationId::new(module.clone(), "PortableFrontierAssociated".into());
    let selector = Selector::decode("portableFrontier");
    assert_eq!(selector.encode(), "portableFrontier");

    let fingerprint = |n: u128| ProductFingerprint::from_fingerprint(QueryFingerprint::from_u128(n));
    let observations = vec![
        SemanticObservation {
            dependency: QueryKey::HierarchyEdge(declaration.clone()),
            observed_fingerprint: fingerprint(1),
        },
        SemanticObservation {
            dependency: QueryKey::CallableSignature(callable.clone()),
            observed_fingerprint: fingerprint(2),
        },
        SemanticObservation {
            dependency: QueryKey::DeclarationShell(declaration.clone()),
            observed_fingerprint: fingerprint(3),
        },
        SemanticObservation {
            dependency: QueryKey::DeclarationSurface(declaration.clone()),
            observed_fingerprint: fingerprint(4),
        },
        SemanticObservation {
            dependency: QueryKey::LinkedName(module.clone(), "portableName".into()),
            observed_fingerprint: fingerprint(5),
        },
        SemanticObservation {
            dependency: QueryKey::TraitDispatchBucket(TraitDispatchBucketKey {
                target_family: TraitDispatchTargetFamily::Declaration(declaration.clone()),
                selector: selector.clone(),
                side: DispatchSide::Instance,
            }),
            observed_fingerprint: fingerprint(6),
        },
        SemanticObservation {
            dependency: QueryKey::ModuleBehaviorRoute(module.clone(), selector.clone()),
            observed_fingerprint: fingerprint(7),
        },
        SemanticObservation {
            dependency: QueryKey::DataDeclaration(declaration.clone()),
            observed_fingerprint: fingerprint(8),
        },
        SemanticObservation {
            dependency: QueryKey::DerivedDispatchCandidates(selector.clone(), DispatchSide::Class),
            observed_fingerprint: fingerprint(9),
        },
        SemanticObservation {
            dependency: QueryKey::EnumDeclaration(enum_declaration),
            observed_fingerprint: fingerprint(10),
        },
        SemanticObservation {
            dependency: QueryKey::CallableDeclarationContract(callable.clone()),
            observed_fingerprint: fingerprint(11),
        },
        SemanticObservation {
            dependency: QueryKey::ModuleStaticBindingCatalog(module.clone()),
            observed_fingerprint: fingerprint(12),
        },
        SemanticObservation {
            dependency: QueryKey::AssociatedSurface(associated),
            observed_fingerprint: fingerprint(13),
        },
        SemanticObservation {
            dependency: QueryKey::PublicExport(module.clone(), "PortableExport".into()),
            observed_fingerprint: fingerprint(14),
        },
        SemanticObservation {
            dependency: QueryKey::ModuleStaticBindings(module.clone()),
            observed_fingerprint: fingerprint(15),
        },
    ];

    let projects = telos_modules::ProjectUniverse::new();
    let identity = crate::metadata::stable_identity::StableIdentityContext::new(&projects);
    let stable_module = crate::metadata::stable_identity::to_stable_module_with_context(&module, &identity);
    let module_world: telos_compiler_artifact::module_world_v5::ModuleWorldV5 = ModuleWorldV2 {
        entry: ArtifactModuleId(0),
        initialization_order: vec![ArtifactModuleId(0)],
        modules: vec![ModuleV2 {
            identity: stable_module,
            path: module.path.components().iter().map(ToString::to_string).collect(),
            kind: ModuleKindV1::Module,
            declarations: Vec::new(),
            exports: Vec::new(),
            imports: Vec::new(),
            exposed_children: Vec::new(),
            metadata: Vec::new(),
            linked_exports: Vec::new(),
            globals: Vec::new(),
            import_bindings: Vec::new(),
            linked_reads: Vec::new(),
            runtime_dependencies: Vec::new(),
            references: Vec::new(),
            runtime_edges: Vec::new(),
            topology_parent: None,
            topology_children: Vec::new(),
            interface_fingerprint: 0,
            linked_interface_fingerprint: 0,
            dependency_fingerprint: 0,
        }],
        semantic_rows: Vec::new(),
        external_projects: Vec::new(),
        topology_fingerprint: 0,
    }
    .into();
    let owners = crate::artifact::StableOwnerCatalog::new(&module_world, &projects).unwrap();

    let frontier = CheckedBodyDependencyFrontier::capture(&callable, &observations, &identity).unwrap();
    assert_eq!(frontier.len(), 15);
    frontier.verify_complete_against_native(&callable, &observations, &identity).unwrap();

    let mut budget = AllocationBudget::new(1 << 20);
    let relocated = frontier.relocate(&owners, &mut budget).unwrap();
    let mut expected = observations.clone();
    expected.sort();
    expected.dedup();
    assert_eq!(relocated.owner, callable);
    assert_eq!(relocated.observations, expected);
}

#[test]
fn portable_observed_frontier_rejects_conflicts_unsupported_and_incomplete_rows() {
    use crate::db::dependency::SemanticObservation;
    use crate::db::key::{ProductFingerprint, QueryFingerprint, QueryKey};

    let snapshot = live_module_functions();
    let callable = snapshot.callable_analyses.keys().find(|id| id.is_module_function()).unwrap().clone();
    let declaration = crate::identity::DeclarationId::new(callable.module().clone(), "PortableFrontierConflict".into());
    let fp = |n: u128| ProductFingerprint::from_fingerprint(QueryFingerprint::from_u128(n));
    let projects = telos_modules::ProjectUniverse::new();
    let identity = crate::metadata::stable_identity::StableIdentityContext::new(&projects);

    let exact = SemanticObservation {
        dependency: QueryKey::DeclarationShell(declaration.clone()),
        observed_fingerprint: fp(1),
    };
    let duplicate = exact.clone();
    let frontier = CheckedBodyDependencyFrontier::capture(&callable, &[exact.clone(), duplicate], &identity).unwrap();
    assert_eq!(frontier.len(), 1);

    let conflicting = SemanticObservation {
        dependency: QueryKey::DeclarationShell(declaration),
        observed_fingerprint: fp(2),
    };
    assert!(CheckedBodyDependencyFrontier::capture(&callable, &[exact.clone(), conflicting], &identity).is_err());

    let unsupported = SemanticObservation {
        dependency: QueryKey::ParsedModule(callable.module().clone()),
        observed_fingerprint: fp(3),
    };
    assert!(CheckedBodyDependencyFrontier::capture(&callable, &[unsupported], &identity).is_err());

    let empty = CheckedBodyDependencyFrontier::capture(&callable, &[], &identity).unwrap();
    assert!(empty.verify_complete_against_native(&callable, &[exact], &identity).is_err());
}

#[test]
fn source_send_facts_roundtrip_through_fresh_type_store() {
    let snapshot = live_module_functions();
    let limits = ValidationLimits::default();
    let projects = telos_modules::ProjectUniverse::new();
    let identity = crate::metadata::stable_identity::StableIdentityContext::new(&projects);
    let mut proven = 0;
    let mut checked = 0;
    let mut surfaces = 0;
    let mut lost_by_base = 0;
    let mut bilateral_count = 0;
    let mut validity_count = 0;
    for (callable, source) in snapshot.callable_analyses.iter().filter(|(id, _)| id.is_module_function()) {
        if !source
            .expressions
            .values()
            .any(|e| e.call_boundary.is_some() || e.caller_surface.is_some() || e.bilateral_dispatch.is_some())
        {
            continue;
        }
        assert!(source.status.is_complete(), "{callable:?}: {:?}", source.diagnostics);
        let mut types = TypeExportContext::new(&snapshot.store, identity);
        crate::artifact::roots::register_callable_analysis_roots(&mut types, source, &snapshot.store).unwrap();
        register_send_roots(&mut types, source).unwrap();
        types.close_graph(&snapshot.store, &limits).unwrap();
        let sidecar = SendFacts::capture(source, &types).unwrap();
        let record = export_callable_analysis_record(
            callable,
            source,
            &binding_authorities(&snapshot, source),
            &types,
            &snapshot.store,
            &snapshot.data_semantics,
            &limits,
        )
        .unwrap();
        let record = telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(record, Vec::new());
        let graph = types.project_graph(&snapshot.store, &limits).unwrap();
        let graph_bytes = graph.encode().unwrap();
        let receipt = SourceAttachmentReceipt::capture(&snapshot, source, &identity, &record, &sidecar, &graph_bytes).unwrap();
        let ids = callable_analysis_identity_ordinals(callable, source)
            .unwrap()
            .bindings()
            .map(|(id, _)| id)
            .collect::<Vec<_>>();
        receipt.verify_payload(&record, &sidecar, &graph_bytes, &ids).unwrap();
        let text = snapshot.sources().get(callable.module()).unwrap().text.as_ref();
        receipt.verify_source(&snapshot, &identity, text).unwrap();
        let mut edited = text.as_bytes().to_vec();
        edited[0] ^= 1;
        assert!(receipt.verify_source(&snapshot, &identity, std::str::from_utf8(&edited).unwrap()).is_err());
        let mut altered = record.clone();
        altered.body_range.end += 1;
        assert!(receipt.verify_payload(&altered, &sidecar, &graph_bytes, &ids).is_err());
        let mut altered = sidecar.clone();
        altered.rows.pop();
        assert!(receipt.verify_payload(&record, &altered, &graph_bytes, &ids).is_err());
        let mut altered = sidecar.clone();
        altered.rows[0].range.end += 1;
        assert!(receipt.verify_payload(&record, &altered, &graph_bytes, &ids).is_err());
        let mut altered = graph_bytes.clone();
        altered[0] ^= 1;
        assert!(receipt.verify_payload(&record, &sidecar, &altered, &ids).is_err());
        if !ids.is_empty() {
            let mut altered = ids.clone();
            altered[0].0 = altered[0].0.wrapping_add(100);
            assert!(receipt.verify_payload(&record, &sidecar, &graph_bytes, &altered).is_err());
            assert!(receipt.verify_payload(&record, &sidecar, &graph_bytes, &ids[..ids.len() - 1]).is_err());
        }
        let (receiving, relocation) = TypeStore::import_type_graph(&graph, &limits).unwrap();
        assert_ne!(receiving.id(), snapshot.store.id());
        let mut budget = AllocationBudget::new(64 << 20);
        let (table, _) = crate::artifact::import::import_checked_body_probe_records(
            std::slice::from_ref(&record),
            &relocation,
            &receiving,
            &[],
            None,
            &BTreeMap::new(),
            None,
            &limits,
            &ids,
            &mut budget,
        )
        .unwrap();
        let imported = table.get(callable).unwrap();
        assert!(
            imported
                .expressions
                .values()
                .all(|e| e.call_boundary.is_none() && e.caller_surface.is_none() && e.bilateral_dispatch.is_none())
        );
        let rebuilt = sidecar.reconstruct(imported, &receiving, &relocation, &identity).unwrap();
        let source_ordinals = callable_analysis_identity_ordinals(callable, source).unwrap();
        let imported_ordinals = callable_analysis_identity_ordinals(callable, imported).unwrap();
        let imported_ids = imported_ordinals
            .expressions()
            .map(|(id, ordinal)| (ordinal, id))
            .collect::<BTreeMap<_, ExpressionId>>();
        for (id, ordinal) in source_ordinals.expressions() {
            let before = &source.expressions[&id];
            let after = &rebuilt[&imported_ids[&ordinal]];
            let relocate_ty = |ty| relocation.ty(types.ty(ty).unwrap()).unwrap();
            let expected = before.call_boundary.map(|boundary| match boundary {
                CallBoundaryAnalysis::Proven(contract) => {
                    proven += 1;
                    CallBoundaryAnalysis::Proven(ProvenSendContract {
                        arguments: contract.arguments.map(relocate_ty),
                        result: contract.result.map(relocate_ty),
                    })
                }
                CallBoundaryAnalysis::Checked(contract) => {
                    checked += 1;
                    CallBoundaryAnalysis::Checked(CallerSendContract {
                        message_type: relocate_ty(contract.message_type),
                        arguments: relocate_ty(contract.arguments),
                        result: relocate_ty(contract.result),
                    })
                }
            });
            surfaces += usize::from(before.caller_surface.is_some());
            lost_by_base += usize::from(before.call_boundary.is_some() || before.caller_surface.is_some() || before.bilateral_dispatch.is_some());
            match (before.bilateral_dispatch.as_deref(), after.bilateral_dispatch.as_deref()) {
                (Some(before), Some(after)) => {
                    bilateral_count += 1;
                    validity_count += before.validity.dependencies.len();
                    assert_eq!(before.operator, after.operator);
                    assert_eq!(before.preference, after.preference);
                    assert_eq!(before.reflected_transform, after.reflected_transform);
                    assert_eq!(before.left_type.map(relocate_ty), after.left_type);
                    assert_eq!(before.right_type.map(relocate_ty), after.right_type);
                    assert_eq!(before.result_type.map(relocate_ty), after.result_type);
                    assert_eq!(before.validity.dependencies.len(), after.validity.dependencies.len());
                }
                (None, None) => {}
                _ => panic!("bilateral presence did not roundtrip"),
            }
            assert_eq!(after.call_boundary, expected);
            assert_eq!(after.caller_surface, before.caller_surface.map(relocate_ty));
            assert_eq!(after.range, before.range);
        }
        // Re-export the rebuilt sidecar against the same canonical type
        // graph root set. This compares every orientation/result/boundary
        // and dependency field, rather than only counting expressions.
        let mut recovered = imported.as_ref().clone();
        recovered.expressions = rebuilt;
        recovered.unreachable_statements = std::sync::Arc::new(sidecar.unreachable.clone());
        let final_product_fingerprint = crate::db::fingerprint::callable_body_product_fingerprint(&recovered, &receiving);
        recovered.dependency_fingerprint = final_product_fingerprint;
        assert_eq!(
            recovered.dependency_fingerprint,
            crate::db::fingerprint::callable_body_product_fingerprint(&recovered, &receiving),
        );
        assert_eq!(recovered.dependency_fingerprint, source.dependency_fingerprint);
        receipt.verify_recovered(&snapshot, &recovered, &receiving).unwrap();
        let mut relocated_types = TypeExportContext::new(&receiving, identity);
        crate::artifact::roots::register_callable_analysis_roots(&mut relocated_types, &recovered, &receiving).unwrap();
        register_send_roots(&mut relocated_types, &recovered).unwrap();
        relocated_types.close_graph(&receiving, &limits).unwrap();
        assert_eq!(
            SendFacts::capture(&recovered, &relocated_types).unwrap(),
            sidecar,
            "canonical send fact roundtrip for {callable:?}"
        );
        // A detached rebuild never mutates canonical imported authority.
        assert!(
            imported
                .expressions
                .values()
                .all(|e| e.call_boundary.is_none() && e.caller_surface.is_none() && e.bilateral_dispatch.is_none())
        );
        let mut invalid = sidecar.clone();
        invalid.rows[0].ordinal = u32::MAX;
        assert!(invalid.reconstruct(imported, &receiving, &relocation, &identity).is_err());
        let mut invalid = sidecar.clone();
        invalid.rows[0].caller_surface = Some(ArtifactTypeId(u32::MAX));
        assert!(invalid.reconstruct(imported, &receiving, &relocation, &identity).is_err());
        let mut invalid = sidecar.clone();
        invalid.rows.insert(0, invalid.rows[0].clone());
        assert!(invalid.reconstruct(imported, &receiving, &relocation, &identity).is_err());
        assert!(sidecar.reconstruct(imported, &snapshot.store, &relocation, &identity).is_err());
    }
    eprintln!(
        "live source-only send facts: proven={proven}, checked={checked}, receiver_surfaces={surfaces}, base_omission_sites={lost_by_base}, bilateral={bilateral_count}, validity_dependencies={validity_count}"
    );
    assert!(
        proven > 0 && checked > 0 && surfaces > 0 && bilateral_count > 0 && validity_count > 0,
        "fixture must exercise both boundaries and receiver surfaces: {:?}",
        snapshot.diagnostics
    );
}

/// Opt-in diagnostic only; no returned value is installed or serialized.
#[cfg(feature = "perf-observability")]
pub(super) fn probe_package(
    projection: super::super::projection::ArtifactSemanticProjection<'_>,
    world: &telos_compiler_artifact::semantic::world::SemanticWorldV4,
    module_world: &telos_compiler_artifact::module_world_v5::ModuleWorldV5,
    limits: &ValidationLimits,
) {
    use telos_common::selector::SelectorBase;
    let publishing_identity = *projection.identity_context();
    let snapshot = projection.snapshot();
    let target = |id: &crate::identity::CallableId| {
        if !id.is_module_function() {
            return false;
        }
        let name = match &id.selector.base {
            SelectorBase::Named(name) => name.as_ref(),
            _ => return false,
        };
        let path = id.module().path.to_string();
        matches!(
            (path.as_str(), name),
            ("manufacturing", "requirements") | ("query", "sortOrders") | ("properties", "reserveThenReleaseRestoresEverySmallStockState")
        )
    };
    let plan_fingerprints = snapshot
        .conformance_witness_plans
        .iter()
        .map(|(id, plan)| (id.clone(), plan.fingerprint))
        .collect::<Vec<_>>();
    for (callable, source) in snapshot
        .callable_analyses
        .iter()
        .filter(|(id, _)| projection.scope().owns_callable(id) && target(id))
    {
        let start = std::time::Instant::now();
        let result = (|| -> Result<String, ArtifactError> {
            // Resolve actual published row first, then use a distinct source
            // identity for this in-memory diagnostic. Never issue a receipt
            // for the not-yet-finalized package artifact.
            let stable = to_stable_callable_with_context(callable, &publishing_identity);
            let phases = world
                .callable_analyses
                .iter()
                .find(|record| record.callable == stable)
                .ok_or_else(|| referential("probe missing canonical callable record"))?
                .observed_import_phases
                .clone();
            let _scope = crate::metadata::stable_identity::artifact_scope::ArtifactIdentityScope::enter(publishing_identity.projects, None);
            let revisions = crate::metadata::stable_identity::SourceRevisionReceipt::default();
            let identity = crate::metadata::stable_identity::StableIdentityContext::new(publishing_identity.projects).with_source_revisions(&revisions);
            let mut diagnostic_world = module_world.clone();
            let prior = crate::metadata::stable_identity::to_stable_project_with_context(&callable.module().project, &publishing_identity);
            let current = crate::metadata::stable_identity::to_stable_project_with_context(&callable.module().project, &identity);
            if !matches!(&current, telos_type_meta::identity::StableProjectRef::SourceArtifact { .. })
                || identity.projects.resolve_stable_project(&current) != Some(callable.module().project.clone())
            {
                return Err(referential("source revision lacks exact project authority"));
            }
            for row in &mut diagnostic_world.modules {
                if row.identity.project == prior {
                    row.identity.project = current.clone();
                }
            }
            let catalog = crate::artifact::StableOwnerCatalog::new(&diagnostic_world, identity.projects)?;
            let native_frontier = crate::db::query::checked_body_observations_for_probe(callable)
                .ok_or_else(|| referential("exact checked-body dependency frontier was not captured"))?;
            let portable_frontier = CheckedBodyDependencyFrontier::capture(callable, &native_frontier, &identity)?;
            portable_frontier.verify_complete_against_native(callable, &native_frontier, &identity)?;
            let mut frontier_budget = AllocationBudget::new(16 << 20);
            let relocated_frontier = portable_frontier.relocate(&catalog, &mut frontier_budget)?;
            let mut expected_frontier = native_frontier.clone();
            expected_frontier.sort_unstable();
            expected_frontier.dedup();
            let frontier_equal = relocated_frontier.owner == *callable && relocated_frontier.observations == expected_frontier;
            if !frontier_equal {
                return Err(referential("portable checked-body dependency frontier did not relocate exactly"));
            }
            let frontier_family_count = relocated_frontier
                .observations
                .iter()
                .map(|observation| observation.dependency.kind())
                .collect::<std::collections::BTreeSet<_>>()
                .len();
            let mut types = TypeExportContext::new(&snapshot.store, identity);
            crate::artifact::roots::register_callable_analysis_roots(&mut types, source, &snapshot.store)?;
            register_send_roots(&mut types, source)?;
            types.close_graph(&snapshot.store, limits)?;
            let sidecar = SendFacts::capture(source, &types)?;
            let ordinals = CallableAnalysisOrdinalMap::new(callable, source, &identity)?;
            let bindings = binding_authorities(snapshot, source);
            let base = export_callable_analysis_record(callable, source, &bindings, &types, &snapshot.store, &snapshot.data_semantics, limits)?;
            let mut record =
                telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(base.clone(), phases.clone());
            record
                .case_trait_dispatches
                .rows_mut()
                .extend(export_callable_case_trait_dispatches(callable, source, &ordinals, &types)?);
            record.checked_case_operators.rows = export_callable_case_operators(source, &ordinals)?;
            let (calls, results) = export_callable_checked_case_calls(source, &ordinals, &types)?;
            record.checked_case_calls.0 = calls;
            record.checked_case_result_bindings.0 = results;
            let graph = types.project_graph(&snapshot.store, limits)?;
            let graph_bytes = graph.encode()?;
            let receipt = SourceAttachmentReceipt::capture(snapshot, source, &identity, &record, &sidecar, &graph_bytes)?;
            let graph = telos_compiler_artifact::semantic::type_store::TypeGraphV1::decode(&graph_bytes, limits)?;
            let mut budget = AllocationBudget::new(256 << 20);
            let (receiving, relocation) = TypeStore::import_type_graph_with_owner_catalog_and_allocation_budget(&graph, Some(&catalog), limits, &mut budget)?;
            let source_ordinals = callable_analysis_identity_ordinals(callable, source)?;
            let source_bindings = source_ordinals.bindings().map(|(id, _)| id).collect::<Vec<_>>();
            receipt.verify_payload(&record, &sidecar, &graph_bytes, &source_bindings)?;
            let (table, binding_ranges) = crate::artifact::identity::ambient::with_owner_scope(&diagnostic_world, identity.projects, || {
                crate::artifact::import::import_checked_body_probe_records(
                    std::slice::from_ref(&record),
                    &relocation,
                    &receiving,
                    &plan_fingerprints,
                    Some(&diagnostic_world),
                    snapshot.import_phase_products.as_ref(),
                    None,
                    limits,
                    &source_bindings,
                    &mut budget,
                )
            })?;
            let imported = table.get(callable).ok_or_else(|| referential("probe imported callable missing"))?;
            let mut recovered = imported.as_ref().clone();
            recovered.expressions = sidecar.reconstruct(imported, &receiving, &relocation, &identity)?;
            recovered.unreachable_statements = std::sync::Arc::new(sidecar.unreachable.clone());
            recovered.dependency_fingerprint = crate::db::fingerprint::callable_body_product_fingerprint(&recovered, &receiving);
            receipt.verify_recovered(snapshot, &recovered, &receiving)?;
            let mut relocated_types = TypeExportContext::new(&receiving, identity);
            crate::artifact::roots::register_callable_analysis_roots(&mut relocated_types, &recovered, &receiving)?;
            register_send_roots(&mut relocated_types, &recovered)?;
            relocated_types.close_graph(&receiving, limits)?;
            let reexported = SendFacts::capture(&recovered, &relocated_types)?;
            let sidecar_equal = reexported == sidecar;
            // Body-local binding ordinals are rebased by the ordinary importer.
            let old_ids = callable_analysis_identity_ordinals(callable, source)?;
            let new_ids = callable_analysis_identity_ordinals(callable, &recovered)?;
            let old_by_ordinal = old_ids.bindings().map(|(id, o)| (o, id)).collect::<BTreeMap<_, _>>();
            let relocated_bindings = new_ids
                .bindings()
                .filter_map(|(id, o)| bindings.get(&old_by_ordinal[&o]).map(|authority| (id, authority.clone())))
                .collect();
            let relocated_data = relocate_probe_data_semantics(&snapshot.data_semantics, &recovered, &types, &relocation);
            let recovered_base =
                export_callable_analysis_record(callable, &recovered, &relocated_bindings, &relocated_types, &receiving, &relocated_data, limits)?;
            let base_equal = recovered_base == base;
            let recovered_ordinals = CallableAnalysisOrdinalMap::new(callable, &recovered, &identity)?;
            let mut recovered_record =
                telos_compiler_artifact::semantic::world::CallableAnalysisRecordV2::from_v1_with_observed_import_phases(recovered_base, phases);
            recovered_record.case_trait_dispatches.rows_mut().extend(export_callable_case_trait_dispatches(
                callable,
                &recovered,
                &recovered_ordinals,
                &relocated_types,
            )?);
            recovered_record.checked_case_operators.rows = export_callable_case_operators(&recovered, &recovered_ordinals)?;
            let (calls, results) = export_callable_checked_case_calls(&recovered, &recovered_ordinals, &relocated_types)?;
            recovered_record.checked_case_calls.0 = calls;
            recovered_record.checked_case_result_bindings.0 = results;
            let v2_equal = recovered_record == record;
            let binding_attachments = binding_ranges.get(callable).map(|rows| rows.len()).unwrap_or(0);
            let body_fp_equal = crate::db::fingerprint::callable_body_product_fingerprint(source, &snapshot.store)
                == crate::db::fingerprint::callable_body_product_fingerprint(&recovered, &receiving);
            let phases_equal = source.observed_import_phases == recovered.observed_import_phases;
            let original_components = crate::db::fingerprint::callable_body_fingerprint_components(source, &snapshot.store);
            let recovered_components = crate::db::fingerprint::callable_body_fingerprint_components(&recovered, &receiving);
            let differing_components = original_components
                .iter()
                .filter_map(|(name, digest)| (recovered_components.get(name) != Some(digest)).then_some(*name))
                .collect::<Vec<_>>();
            let expression_ids_equal = source.expressions.keys().eq(recovered.expressions.keys());
            let binding_ids_equal = source.bindings.keys().eq(recovered.bindings.keys());
            let shadow_acquisition = if std::env::var_os("TELOS_CHECKED_BODY_ACQUISITION").is_some_and(|value| value == "1") {
                Some(
                    crate::db::query::qualify_reconstructed_callable_body_in_shadow_receiver(callable, std::sync::Arc::new(recovered.clone()), &receiving)
                        .map_err(referential)?,
                )
            } else {
                None
            };
            if !revisions.is_current(identity.projects) {
                return Err(referential("source revision changed during diagnostic"));
            }
            let module_source = snapshot
                .sources()
                .get(callable.module())
                .map(|unit| unit.text.as_ref())
                .or_else(|| snapshot.presentation_source(callable.module()));
            let attachment = module_source
                .and_then(|text| text.get(source.body_range.start..source.body_range.end))
                .map(|text| telos_compiler_artifact::ArtifactDigest::digest(text.as_bytes()).to_string());
            Ok(format!(
                "expressions={} bindings={} supplemental_rows={} graph_bytes={} sidecar_equal={} base_equal={} v2_equal={} body_fp_equal={} phases_equal={} binding_attachments={} source_receipt=true formal_attachment_equal=true frontier_equal={} frontier_rows={} frontier_families={} shadow_acquisition={:?} source_attachment={:?} differing_components={:?} expression_ids_equal={} binding_ids_equal={}",
                source.expressions.len(),
                source.bindings.len(),
                sidecar.rows.len(),
                graph_bytes.len(),
                sidecar_equal,
                base_equal,
                v2_equal,
                body_fp_equal,
                phases_equal,
                binding_attachments,
                frontier_equal,
                portable_frontier.len(),
                frontier_family_count,
                shadow_acquisition,
                attachment,
                differing_components,
                expression_ids_equal,
                binding_ids_equal
            ))
        })();
        eprintln!(
            "ACQ035C {} {} elapsed_ms={:.3} result={:?}",
            callable.module().path,
            callable.selector.encode(),
            start.elapsed().as_secs_f64() * 1000.0,
            result
        );
    }
}

#[cfg(feature = "perf-observability")]
fn relocate_probe_data_semantics(
    source_table: &crate::data_semantics::DataSemanticTable,
    recovered: &crate::checker::analysis::CallableAnalysis,
    types: &TypeExportContext<'_>,
    relocation: &crate::types::store::artifact::TypeRelocation,
) -> crate::data_semantics::DataSemanticTable {
    use crate::data_semantics::{DataConstructorParameterContribution, DataProductContribution};
    use crate::declaration_type::{DeclaredTypeFact, DeclaredTypeState};
    use crate::types::parameter::TypeTerm;

    let relocate_ty = |ty: crate::types::id::TypeId| -> Option<crate::types::id::TypeId> {
        let artifact = types.ty(ty).ok()?;
        relocation.ty(artifact).ok()
    };
    let relocate_fact = |fact: &DeclaredTypeFact| -> DeclaredTypeFact {
        let state = match &fact.state {
            DeclaredTypeState::Known(TypeTerm::Canonical(ty)) => {
                if let Some(relocated) = relocate_ty(*ty) {
                    DeclaredTypeState::Known(TypeTerm::Canonical(relocated))
                } else {
                    fact.state.clone()
                }
            }
            other => other.clone(),
        };
        DeclaredTypeFact { state, basis: fact.basis }
    };

    let mut relocated = crate::data_semantics::DataSemanticTable::default();
    for resolution in recovered.associated_resolutions.values() {
        if matches!(resolution.kind, crate::checker::associated::AssociatedResolutionKind::DataExpansionField { .. })
            && let Some(info) = source_table.data_info(&resolution.lookup_owner)
        {
            let mut cloned = info.as_ref().clone();
            if let Some(root) = relocate_ty(cloned.root_form) {
                cloned.root_form = root;
            }
            if let Some(result) = relocate_ty(cloned.constructor.result_type_template) {
                cloned.constructor.result_type_template = result;
            }
            cloned.components = cloned
                .components
                .iter()
                .map(|c| {
                    let mut c = c.clone();
                    c.declared_type = relocate_fact(&c.declared_type);
                    c
                })
                .collect();
            cloned.shape_template.contributions = cloned
                .shape_template
                .contributions
                .iter()
                .map(|contrib| match contrib {
                    DataProductContribution::Component(c) => {
                        let mut c = c.clone();
                        c.declared_type = relocate_fact(&c.declared_type);
                        DataProductContribution::Component(c)
                    }
                    DataProductContribution::Expansion(e) => {
                        let mut e = e.clone();
                        e.operand = relocate_fact(&e.operand);
                        DataProductContribution::Expansion(e)
                    }
                })
                .collect();
            if let Some(ct) = &mut cloned.constructor_template {
                if let Some(result) = relocate_ty(ct.result_type_template) {
                    ct.result_type_template = result;
                }
                ct.parameters = ct
                    .parameters
                    .iter()
                    .map(|p| match p {
                        DataConstructorParameterContribution::Parameter(param) => {
                            let mut param = param.clone();
                            param.declared_type = relocate_fact(&param.declared_type);
                            DataConstructorParameterContribution::Parameter(param)
                        }
                        DataConstructorParameterContribution::Expansion(e) => {
                            let mut e = e.clone();
                            e.operand = relocate_fact(&e.operand);
                            DataConstructorParameterContribution::Expansion(e)
                        }
                    })
                    .collect();
            }
            relocated.insert_data(std::sync::Arc::new(cloned));
        }
    }
    relocated
}
