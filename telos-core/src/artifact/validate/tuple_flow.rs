//! Source-free operand authority for checked calls and structural projections.
//! A slot denotes a lexical binding, a stack operand denotes an instruction.
//! Neither an equal value type nor a source span alone proves a read.
use super::*;
use PortableInstructionV1 as Op;
use ProvenanceFact::{Exact, Unknown};
use std::collections::VecDeque;
use telos_semantic::checker::analysis::{CallableAnalysis, ExpressionAnalysis};
use telos_semantic::identity::{BindingId, CallableId, ExpressionId};
use telos_semantic::signature::CallableSemanticSignature;
use telos_type_meta::identity::StableCallableRef;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Origin {
    Binding(BindingId),
    // An immutable local initialized by one independently proved formal read.
    LocalAlias(BindingId, usize),
    Reserved(BindingId),
    // Non-captured scratch slot joining checked arm values of one expression (e.g. `match`).
    MatchScratch(ExpressionId, bool),
    // Value read from an initialized `MatchScratch` slot at the expression's join span.
    MatchValue(ExpressionId),
    Scratch,
    ScratchValue(usize),
    Produced(usize),
    Receiver,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct TupleActivation {
    upvalues: Vec<ProvenanceFact<Origin>>,
    parameters: Vec<ProvenanceFact<Origin>>,
}

pub(super) struct TupleBody<'a> {
    #[allow(dead_code)]
    pub(super) root: usize,
    pub(super) stable: StableCallableRef,
    pub(super) callable: CallableId,
    pub(super) analysis: &'a CallableAnalysis,
    pub(super) signature: Option<&'a CallableSemanticSignature>,
}

impl<'a> TupleBody<'a> {
    pub(super) fn resolve(image: &ExecutableImageV1, snapshot: &'a telos_semantic::SemanticSnapshot, index: usize) -> Result<Self, ExecutableValidationError> {
        let fail = |detail: String| ExecutableValidationError::InvalidInstruction {
            prototype: index,
            instruction: 0,
            operand: "Tuple lexical body authority",
            detail,
        };
        let (root, stable) =
            crate::artifact::tuple_body_owner(image, index).ok_or_else(|| fail("prototype has no callable or module-initializer lexical root".into()))?;
        let callable = telos_semantic::metadata::stable_identity::from_stable_callable(&stable).map_err(fail)?;
        let analysis = snapshot
            .callable_analyses
            .get(&callable)
            .ok_or_else(|| fail("checked lexical-body analysis is absent".into()))?;
        let signature = snapshot.callable_signatures.get(&callable);
        Ok(Self {
            root,
            stable,
            callable,
            analysis,
            signature,
        })
    }
}

pub(super) struct TupleFlow {
    states: Vec<Option<ProvenanceState<Origin>>>,
    expressions: Vec<Option<ExpressionId>>,
}

pub(super) struct TupleFlows {
    flows: Vec<Option<TupleFlow>>,
}

fn has_scalar_site(prototype: &PortablePrototypeV1) -> bool {
    prototype.send_sites.iter().any(|site| site.actual_scalar_arguments.is_some())
}

/// An ordinary rest send uses the invocation's full selector, not just the
/// declared fixed prefix. Resolve the extension through the independently
/// checked signature and actual contribution census.
pub(super) fn scalar_selector_matches(snapshot: &telos_semantic::SemanticSnapshot, expression: &ExpressionAnalysis, selector: &str) -> bool {
    use telos_ast::ast::RestMode;
    use telos_common::selector::{Selector, SelectorDomain, SelectorSlot};
    let Some(candidate) = expression.actual_scalar_arguments.as_deref() else {
        return false;
    };
    if expression.callable.as_ref() != Some(&candidate.target) {
        return false;
    }
    let Some(signature) = snapshot.callable_signatures.get(&candidate.target) else {
        return false;
    };
    if !candidate.matches_module_lane(&snapshot.store, signature, expression.call_specialization.as_ref()) {
        return false;
    }
    let positional = signature.parameters.iter().any(|p| matches!(p.rest, RestMode::Positional | RestMode::Complete));
    let labeled = signature.parameters.iter().any(|p| matches!(p.rest, RestMode::Labeled | RestMode::Complete));
    if !(positional || labeled) {
        return false;
    }
    let Ok(domain) = SelectorDomain::try_with_rest(signature.selector.clone(), positional, labeled) else {
        return false;
    };
    let Ok(actual) = Selector::try_decode_exact(selector) else { return false };
    domain.contains(&actual)
        && actual.slots.len() == candidate.contributions.len()
        && actual.slots.iter().zip(candidate.contributions.iter()).all(|(physical, slot)| match physical {
            SelectorSlot::Positional => slot.label.is_none(),
            SelectorSlot::Label(label) => slot.label.as_deref() == Some(label.as_str()),
        })
}

/// A primitive syntax fact records a broad proper type, not the exact
/// source payload. This profile is intentionally independent of the formal
/// rest parameter type and does not widen singleton types.
pub(super) fn scalar_literal_source_key(store: &telos_semantic::types::store::TypeStore, expr: &ExpressionAnalysis) -> Option<telos_native_meta::UniverseKey> {
    use telos_native_meta::UniverseKey as K;
    use telos_semantic::types::{
        evidence::{EvidenceOrigin, EvidenceStatus},
        store::TypeData,
    };
    if expr.binding_read.is_some()
        || expr.callable.is_some()
        || expr.denotation.is_some()
        || expr.knowledge.origin() != Some(EvidenceOrigin::Syntax)
        || expr.knowledge.status() != Some(EvidenceStatus::Established)
    {
        return None;
    }
    let TypeData::Nominal { declaration } = store.get(expr.knowledge.ty()?) else {
        return None;
    };
    [K::Bool, K::Int, K::Float, K::Char, K::String, K::Symbol]
        .into_iter()
        .find(|key| declaration == &telos_semantic::core_surface::universe_declaration(*key))
}

/// Prove the canonical type independently from the producer's source span.
/// This is a type certificate, not a value-equality proof.
fn scalar_literal_type(
    image: &ExecutableImageV1,
    prototype: &PortablePrototypeV1,
    ip: usize,
    store: &telos_semantic::types::store::TypeStore,
    expr: &ExpressionAnalysis,
) -> bool {
    use telos_native_meta::UniverseKey as K;
    let key = match prototype.code.get(ip) {
        Some(Op::True {} | Op::False {}) => K::Bool,
        Some(Op::Constant { operand0 }) => match local_constant_index(prototype, *operand0).and_then(|index| image.constants.get(index)) {
            Some(ConstantRecipeV1::Boolean { .. }) => K::Bool,
            Some(ConstantRecipeV1::Integer { .. } | ConstantRecipeV1::BigInteger { .. }) => K::Int,
            Some(ConstantRecipeV1::Float { .. }) => K::Float,
            Some(ConstantRecipeV1::Character { .. }) => K::Char,
            Some(ConstantRecipeV1::String { .. }) => K::String,
            Some(ConstantRecipeV1::Symbol { .. }) => K::Symbol,
            _ => return false,
        },
        _ => return false,
    };
    scalar_literal_source_key(store, expr) == Some(key)
}

pub(super) fn scalar_parameter_source_matches(analysis: &CallableAnalysis, signature: Option<&CallableSemanticSignature>, expr: &ExpressionAnalysis) -> bool {
    let Some(binding) = expr.binding_read.and_then(|id| analysis.bindings.get(&id)) else {
        return false;
    };
    let Some(parameter) = binding.parameter.as_ref() else { return false };
    let Some(formal) = signature.and_then(|signature| signature.parameters.get(parameter.index as usize)) else {
        return false;
    };
    !binding.mutable
        && parameter.callable == analysis.callable
        && formal.id == *parameter
        && formal.rest == telos_ast::ast::RestMode::None
        && binding.declared_type().is_some()
        && binding.declared_type() == formal.declared_type.canonical_type()
        && expr.knowledge.ty() == binding.declared_type()
}

fn canonical_pack_lane_getter(signature: &CallableSemanticSignature, callable: &CallableId, name: &str) -> bool {
    use telos_native_meta::{NativeDispatch, NativeSignatureMode, UniverseKey};
    signature.callable == *callable
        && signature.owner == telos_semantic::core_surface::universe_declaration(UniverseKey::Tuple)
        && signature.selector.encode() == name
        && callable.side == telos_semantic::identity::DispatchSide::Instance
        && signature.parameters.is_empty()
        && signature.implementation == telos_common::modifier::ImplementationKind::Native
        && telos_native_surface::NATIVE_SURFACES.iter().any(|row| {
            row.owner() == UniverseKey::Tuple
                && row.side() == NativeDispatch::Instance
                && row.selector() == name
                && row.surface.key.arm.is_empty()
                && row.surface.signature_mode == NativeSignatureMode::Exact
                && signature.native_id == Some(row.id())
        })
}

fn exact_pack_literal(
    image: &ExecutableImageV1,
    prototype: &PortablePrototypeV1,
    ip: usize,
    literal: &telos_semantic::caller_contract::CheckedPackLiteral,
) -> bool {
    use telos_semantic::caller_contract::CheckedPackLiteral as L;
    match prototype.code.get(ip) {
        Some(Op::True {}) => *literal == L::Bool(true),
        Some(Op::False {}) => *literal == L::Bool(false),
        Some(Op::Constant { operand0 }) => {
            let Some(constant) = local_constant_index(prototype, *operand0).and_then(|index| image.constants.get(index)) else {
                return false;
            };
            match (literal, constant) {
                (L::Bool(expected), ConstantRecipeV1::Boolean { value }) => expected == value,
                (L::Int(expected), ConstantRecipeV1::Integer { bits }) => expected.as_ref() == (*bits as i64).to_string(),
                (L::Int(expected), ConstantRecipeV1::BigInteger { negative, magnitude }) => {
                    expected.as_ref()
                        == num_bigint::BigInt::from_bytes_le(if *negative { num_bigint::Sign::Minus } else { num_bigint::Sign::Plus }, magnitude).to_string()
                }
                (L::Float(expected), ConstantRecipeV1::Float { bits }) => expected == bits,
                (L::Char(expected), ConstantRecipeV1::Character { scalar }) => expected == scalar,
                (L::String(expected), ConstantRecipeV1::String { text }) | (L::Symbol(expected), ConstantRecipeV1::Symbol { text }) => {
                    expected.as_ref() == text
                }
                _ => false,
            }
        }
        _ => false,
    }
}

impl TupleFlows {
    pub(super) fn collect(image: &ExecutableImageV1, snapshot: &telos_semantic::SemanticSnapshot) -> Result<Self, ExecutableValidationError> {
        let roles = classify_prototype_activation_roles(image)?;
        let children = NestedPrototypeIndex::new(image);
        let mut activations = vec![None::<TupleActivation>; image.prototypes.len()];
        let mut flows = (0..image.prototypes.len()).map(|_| None).collect::<Vec<Option<TupleFlow>>>();
        let mut pending = VecDeque::new();

        // Analyze only lexical chains that can reach a Tuple obligation. A
        // parent frame may contain unrelated immutable reads; those must not
        // become admission requirements merely because a child captures from
        // the same frame.
        let mut needed = vec![false; image.prototypes.len()];
        let has_expression_tuple_slot =
            |prototype: &telos_compiler_artifact::executable::prototype::PortablePrototypeV1| {
                prototype.code.iter().enumerate().any(|(ip, op)| {
                    matches!(op, Op::GetTupleSlot { .. }) && !prototype.code[..ip].iter().any(|prev| matches!(prev, Op::MatchTupleShape { .. }))
                })
            };
        for (index, prototype) in image.prototypes.iter().enumerate() {
            let has_tuple_site = has_scalar_site(prototype)
                || prototype.has_checked_pack_call_environments()
                || prototype.send_sites.iter().any(|site| site.tuple_at.is_some())
                || has_expression_tuple_slot(prototype);
            if !has_tuple_site {
                continue;
            }
            let mut current = index;
            for _ in 0..image.prototypes.len() {
                let Some(mark) = needed.get_mut(current) else {
                    return Err(ExecutableValidationError::InvalidExecutableReference {
                        table: "Tuple lexical parent",
                        index: current,
                        detail: "Tuple prototype has an absent lexical parent".into(),
                    });
                };
                if *mark {
                    break;
                }
                *mark = true;
                match image.prototypes[current].owner {
                    PrototypeOwnerV1::Nested { parent, .. } => current = parent.0 as usize,
                    PrototypeOwnerV1::Callable { .. } | PrototypeOwnerV1::ModuleInitializer { .. } => break,
                }
            }
        }

        // A lexical root is eligible only when the admitted semantic snapshot
        // contains the exact checked body. Nested prototypes are activated
        // exclusively by reachable Closure instructions below.
        for (index, prototype) in image.prototypes.iter().enumerate() {
            if !needed[index] || matches!(prototype.owner, PrototypeOwnerV1::Nested { .. }) {
                continue;
            }
            let Some((_root, stable)) = crate::artifact::tuple_body_owner(image, index) else {
                continue;
            };
            let Ok(callable) = telos_semantic::metadata::stable_identity::from_stable_callable(&stable) else {
                continue;
            };
            if !snapshot.callable_analyses.contains_key(&callable) {
                continue;
            }
            activations[index] = Some(TupleActivation {
                upvalues: vec![Unknown; prototype.upvalues.len()],
                parameters: Vec::new(),
            });
            pending.push_back(index);
        }

        while let Some(index) = pending.pop_front() {
            let body = TupleBody::resolve(image, snapshot, index)?;
            let activation = activations[index].clone().ok_or_else(|| ExecutableValidationError::InvalidInstruction {
                prototype: index,
                instruction: 0,
                operand: "Tuple lexical activation authority",
                detail: "reachable Tuple prototype has no activation facts".into(),
            })?;
            let strict_reads = image.prototypes[index].send_sites.iter().any(|site| site.tuple_at.is_some())
                || image.prototypes[index].code.iter().any(|op| matches!(op, Op::GetTupleSlot { .. }));
            let (flow, effects) = TupleFlow::analyze_activation(
                image,
                index,
                roles[index],
                snapshot,
                body.analysis,
                body.signature,
                &activation,
                &children,
                strict_reads,
            )?;
            flows[index] = Some(flow);
            for (child, incoming) in effects {
                if needed.get(child).copied().unwrap_or(false) {
                    merge_tuple_activation(&mut activations, &mut pending, child, incoming)?;
                }
            }
        }

        for (index, prototype) in image.prototypes.iter().enumerate() {
            let has_tuple_site = has_scalar_site(prototype)
                || prototype.has_checked_pack_call_environments()
                || prototype.send_sites.iter().any(|site| site.tuple_at.is_some())
                || has_expression_tuple_slot(prototype);
            if has_tuple_site && flows[index].is_none() {
                return Err(ExecutableValidationError::InvalidInstruction {
                    prototype: index,
                    instruction: 0,
                    operand: "Tuple lexical activation authority",
                    detail: "Tuple-bearing prototype has no reachable authenticated lexical activation".into(),
                });
            }
        }
        Ok(Self { flows })
    }

    pub(super) fn flow(&self, index: usize) -> Option<&TupleFlow> {
        self.flows.get(index)?.as_ref()
    }
}

fn merge_tuple_activation(
    activations: &mut [Option<TupleActivation>],
    pending: &mut VecDeque<usize>,
    child: usize,
    incoming: TupleActivation,
) -> Result<(), ExecutableValidationError> {
    let Some(current) = activations.get_mut(child) else {
        return Err(ExecutableValidationError::InvalidExecutableReference {
            table: "Tuple closure activations",
            index: child,
            detail: "activation targets an absent prototype".into(),
        });
    };
    match current {
        None => {
            *current = Some(incoming);
            pending.push_back(child);
        }
        Some(existing) => {
            if existing.upvalues.len() != incoming.upvalues.len() || existing.parameters.len() != incoming.parameters.len() {
                return Err(ExecutableValidationError::InvalidClosureCapture {
                    child,
                    parent: child,
                    detail: "Tuple activation routes disagree on captured-cell or parameter count".into(),
                });
            }
            let merged = TupleActivation {
                upvalues: existing
                    .upvalues
                    .iter()
                    .zip(&incoming.upvalues)
                    .map(|(left, right)| join_provenance(left, right))
                    .collect(),
                parameters: existing
                    .parameters
                    .iter()
                    .zip(&incoming.parameters)
                    .map(|(left, right)| join_provenance(left, right))
                    .collect(),
            };
            if &merged != existing {
                *existing = merged;
                pending.push_back(child);
            }
        }
    }
    Ok(())
}

impl TupleFlow {
    pub(super) fn producer(&self, ip: usize, depth: usize) -> Option<usize> {
        let values = &self.states.get(ip)?.as_ref()?.values;
        match values.get(values.len().checked_sub(depth + 1)?)? {
            Exact(Origin::Produced(producer)) => Some(*producer),
            _ => None,
        }
    }

    pub(super) fn expression(&self, ip: usize) -> Option<ExpressionId> {
        self.expressions.get(ip).copied().flatten()
    }

    pub(super) fn proves(&self, ip: usize, depth: usize, id: ExpressionId) -> bool {
        let Some(values) = self.states.get(ip).and_then(|state| state.as_ref()).map(|state| &state.values) else {
            return false;
        };
        let Some(index) = values.len().checked_sub(depth + 1) else {
            return false;
        };
        match values.get(index) {
            Some(Exact(Origin::Produced(producer))) => self.expression(*producer) == Some(id),
            Some(Exact(Origin::MatchValue(actual))) => *actual == id,
            _ => false,
        }
    }

    /// Initial scalar proof profile: immutable entry parameter reads whose
    /// checked type equals the declared contract, or canonical primitive
    /// literals. Local refinements, arbitrary calls, and templates require
    /// independent evidence and cannot be admitted by a matching span alone.
    pub(super) fn proves_scalar(
        &self,
        image: &ExecutableImageV1,
        prototype: &PortablePrototypeV1,
        snapshot: &telos_semantic::SemanticSnapshot,
        body: &TupleBody<'_>,
        ip: usize,
        depth: usize,
        id: ExpressionId,
    ) -> bool {
        let Some(producer) = self.producer(ip, depth) else { return false };
        if self.expression(producer) != Some(id) {
            return false;
        }
        let Some(expr) = body.analysis.expressions.get(&id) else { return false };
        if scalar_literal_type(image, prototype, producer, &snapshot.store, expr) {
            return true;
        }
        if !matches!(
            prototype.code.get(producer),
            Some(Op::GetLocal { .. } | Op::GetLocalChecked { .. } | Op::GetUpvalue { .. } | Op::GetUpvalueChecked { .. })
        ) {
            return false;
        }
        scalar_parameter_source_matches(body.analysis, body.signature, expr)
    }

    /// A checked pack receiver must be the exact lexical module or a
    /// canonical finalized module read, preserved through scratch locals.
    pub(super) fn proves_module_receiver(
        &self,
        image: &ExecutableImageV1,
        prototype: &PortablePrototypeV1,
        body: &TupleBody<'_>,
        ip: usize,
        target: &CallableId,
        operands: usize,
    ) -> bool {
        let Some(producer) = self.producer(ip, operands) else {
            return false;
        };
        let Some(source) = image.source_maps.get(prototype.source.0 as usize) else {
            return false;
        };
        if source.module != to_stable_module(body.callable.module()) {
            return false;
        }
        match prototype.code.get(producer) {
            // The compiler lowers CurrentModule in a module function to
            // the hidden receiver slot, not a global lookup. Only the
            // direct lexical callable activation may supply this fact.
            // The installation pass separately authenticates that root.
            Some(Op::GetLocal { operand0: 0 }) => {
                target.module() == body.callable.module()
                    && body.callable.is_module_function()
                    && matches!(&prototype.owner, PrototypeOwnerV1::Callable { callable } if callable == &body.stable)
                    && self
                        .states
                        .get(producer)
                        .and_then(|state| state.as_ref())
                        .and_then(|state| state.values.first())
                        == Some(&Exact(Origin::Receiver))
            }
            Some(Op::GetGlobal { operand0 }) => target.module() == body.callable.module() && local_symbol(prototype, image, *operand0) == Some("__module__"),
            Some(Op::GetLinked { operand0 }) => image
                .modules
                .iter()
                .find(|module| module.identity == source.module)
                .and_then(|module| module.linked_reads.get(*operand0 as usize))
                .is_some_and(|read| {
                    matches!(read, PortableLinkedReadV1::Module { module }
                    if *module == to_stable_module(target.module()))
                }),
            _ => false,
        }
    }

    /// V74 pack producers. Bare V73 contributions still admit immutable
    /// entry reads, but a broad literal type is not exact source authority.
    pub(super) fn proves_checked_pack_producer(
        &self,
        image: &ExecutableImageV1,
        prototype: &PortablePrototypeV1,
        snapshot: &telos_semantic::SemanticSnapshot,
        body: &TupleBody<'_>,
        ip: usize,
        depth: usize,
        contribution: &telos_semantic::caller_contract::CheckedPackContribution,
    ) -> bool {
        use telos_semantic::caller_contract::{CheckedPackProducerProof as P, CheckedPackProjectionKind as K};
        let Some(mut producer) = self.producer(ip, depth) else {
            return false;
        };
        if self.expression(producer) != Some(contribution.producer) {
            return false;
        }
        let mut root = contribution.producer;
        match &contribution.proof {
            Some(P::Literal(literal)) => {
                let Some(expr) = body.analysis.expressions.get(&root) else {
                    return false;
                };
                return scalar_literal_type(image, prototype, producer, &snapshot.store, expr) && exact_pack_literal(image, prototype, producer, literal);
            }
            Some(P::LocalAlias { initializer }) => {
                let Some(read) = body.analysis.expressions.get(&root) else {
                    return false;
                };
                let Some(binding) = read.binding_read.and_then(|id| body.analysis.bindings.get(&id)) else {
                    return false;
                };
                let Some(init) = body.analysis.expressions.get(initializer) else {
                    return false;
                };
                let Some(Op::GetLocal { operand0 } | Op::GetLocalChecked { operand0, .. }) = prototype.code.get(producer) else {
                    return false;
                };
                let Some(Exact(Origin::LocalAlias(actual, init_ip))) = self
                    .states
                    .get(producer)
                    .and_then(|s| s.as_ref())
                    .and_then(|s| s.values.get(*operand0 as usize))
                else {
                    return false;
                };
                return *actual == binding.binding
                    && !binding.mutable
                    && binding.parameter.is_none()
                    && binding.version == 0
                    && binding.initialization == telos_semantic::checker::flow::InitializationState::DefinitelyInitialized
                    && binding.causal_invalidity == telos_semantic::checker::causal::CausalInvalidity::Clean
                    && matches!(
                        body.analysis.binding_origins.get(&binding.binding),
                        Some(telos_semantic::checker::analysis::CallableBindingOrigin::BodyLocal)
                    )
                    && binding.range.end <= init.range.start
                    && init.range.end <= read.range.start
                    && binding.current.ty() == read.knowledge.ty()
                    && init.knowledge.ty() == read.knowledge.ty()
                    && self.expression(*init_ip) == Some(*initializer)
                    && scalar_parameter_source_matches(body.analysis, body.signature, init);
            }
            Some(P::Projection { root: leaf, steps }) => {
                if steps.is_empty() || steps.len() > telos_semantic::caller_contract::MAX_CHECKED_PACK_PROJECTION_DEPTH {
                    return false;
                }
                for (index, step) in steps.iter().enumerate().rev() {
                    if self.expression(producer) != Some(step.expression) {
                        return false;
                    }
                    let inner = if index == 0 { *leaf } else { steps[index - 1].expression };
                    let Some(outer) = body.analysis.expressions.get(&step.expression) else {
                        return false;
                    };
                    let Some(receiver) = body.analysis.expressions.get(&inner) else {
                        return false;
                    };
                    let Some(callable) = outer.callable.as_ref() else {
                        return false;
                    };
                    let Some(signature) = snapshot.callable_signatures.get(callable) else {
                        return false;
                    };
                    let (arity, selector) = match prototype.code.get(producer) {
                        Some(Op::Invoke { operand0, operand1 } | Op::InvokeSpecialized { operand0, operand1, .. }) => {
                            (*operand0, local_symbol(prototype, image, *operand1))
                        }
                        _ => return false,
                    };
                    let receiver_depth = match step.kind {
                        K::Positionals | K::Labeled => {
                            let name = if step.kind == K::Positionals { "positionals" } else { "labeled" };
                            if arity != 0 || selector != Some(name) || !canonical_pack_lane_getter(signature, callable, name) {
                                return false;
                            }
                            let (Some(input), Some(output)) = (
                                receiver.knowledge.ty().and_then(|ty| snapshot.store.tuple_shape(ty)),
                                outer.knowledge.ty().and_then(|ty| snapshot.store.tuple_shape(ty)),
                            ) else {
                                return false;
                            };
                            if !input.is_closed() || !output.is_closed() {
                                return false;
                            }
                            let matches = if step.kind == K::Positionals {
                                input.positional_fixed == output.positional_fixed && output.labeled_fixed.is_empty()
                            } else {
                                input.labeled_fixed == output.labeled_fixed && output.positional_fixed.is_empty()
                            };
                            if !matches {
                                return false;
                            }
                            0
                        }
                        K::RangeSlice => {
                            // The package validation pipeline has already
                            // authenticated the mandatory slice descriptor,
                            // native arm, endpoint values, and key producer.
                            let Some(observation) = outer.tuple_at_source_observation.as_ref() else {
                                return false;
                            };
                            if arity != 1
                                || selector != Some("[_]")
                                || !observation.requires_executable_result()
                                || observation.contract().operation() != telos_semantic::core_surface::tuple_calls::CanonicalTupleCallOperation::RangeSlice
                                || observation.contract().callable() != callable
                                || observation.receiver_expression() != inner
                                || !self.proves(producer, 0, observation.key_expression())
                            {
                                return false;
                            }
                            let Ok(ordinals) = telos_semantic::artifact::export::callable_analysis_identity_ordinals(&body.callable, body.analysis) else {
                                return false;
                            };
                            let Some(ordinal) = ordinals.expression(step.expression) else {
                                return false;
                            };
                            if !prototype.send_sites.iter().any(|site| {
                                site.instruction as usize == producer
                                    && site.tuple_at.as_ref().is_some_and(|at| {
                                        at.expression == ordinal
                                            && at.operation == telos_compiler_artifact::executable::prototype::PortableTupleOperationV1::RangeSlice
                                    })
                            }) {
                                return false;
                            }
                            1
                        }
                    };
                    let Some(next) = self.producer(producer, receiver_depth) else {
                        return false;
                    };
                    if self.expression(next) != Some(inner) {
                        return false;
                    }
                    producer = next;
                }
                root = *leaf;
            }
            None => {}
        }
        let Some(expr) = body.analysis.expressions.get(&root) else {
            return false;
        };
        self.expression(producer) == Some(root)
            && matches!(
                prototype.code.get(producer),
                Some(Op::GetLocal { .. } | Op::GetLocalChecked { .. } | Op::GetUpvalue { .. } | Op::GetUpvalueChecked { .. })
            )
            && scalar_parameter_source_matches(body.analysis, body.signature, expr)
    }

    fn analyze_activation(
        image: &ExecutableImageV1,
        index: usize,
        roles: PrototypeActivationRoles,
        snapshot: &telos_semantic::SemanticSnapshot,
        analysis: &CallableAnalysis,
        signature: Option<&CallableSemanticSignature>,
        activation: &TupleActivation,
        children: &NestedPrototypeIndex,
        strict_reads: bool,
    ) -> Result<(Self, Vec<(usize, TupleActivation)>), ExecutableValidationError> {
        let prototype = &image.prototypes[index];
        let projection = prototype.code.iter().any(|op| matches!(op, Op::GetTupleSlot { .. }));
        let fail = |instruction, detail: &str| ExecutableValidationError::InvalidInstruction {
            prototype: index,
            instruction,
            operand: if projection {
                "Tuple projection authority"
            } else {
                "Tuple at native result authority"
            },
            detail: if projection {
                detail.into()
            } else {
                format!("mandatory Tuple at result sequence disagrees with checked producers: {detail}")
            },
        };

        // Track all frame slots captured by nested closures so neither
        // checked-pack authority nor `MatchScratch` can alias a captured cell.
        let mut captured_slots = BTreeSet::new();
        children.for_each_child(image, index, |_, child| {
            for capture in &child.upvalues {
                if let UpvalueCaptureV1::Local(slot) = capture {
                    captured_slots.insert(*slot as usize);
                }
            }
        });
        let has_pack_envs = prototype.has_checked_pack_call_environments();
        let mut entry = vec![Unknown; prototype_entry_slots(index, prototype)?];
        match prototype.owner {
            PrototypeOwnerV1::Callable { .. } => {
                let signature = signature.ok_or_else(|| fail(0, "missing signature"))?;
                if signature.parameters.len() != prototype.arity as usize
                    || roles.block_template
                    || !roles.non_block
                    || !prototype.upvalues.is_empty()
                    || entry.is_empty()
                {
                    return Err(fail(0, "unproved Tuple activation"));
                }
                // A captured receiver cell may be changed through an alias.
                // Do not grant checked pack receiver authority to that cell.
                if !(has_pack_envs && captured_slots.contains(&0)) {
                    entry[0] = Exact(Origin::Receiver);
                }
                for binding in analysis.bindings.values() {
                    if binding.mutable {
                        continue;
                    }
                    if let Some(parameter) = &binding.parameter {
                        if parameter.callable != analysis.callable {
                            continue;
                        }
                        let n = parameter.index as usize;
                        if has_pack_envs && captured_slots.contains(&(n + 1)) {
                            continue;
                        }
                        if let Some(slot) = entry.get_mut(n + 1)
                            && let Some(formal) = signature.parameters.get(n)
                            && formal.id == *parameter
                            && binding.declared_type() == formal.declared_type.canonical_type()
                        {
                            *slot = match slot {
                                Unknown => Exact(Origin::Binding(binding.binding)),
                                _ => ProvenanceFact::Conflict,
                            };
                        }
                    }
                }
            }
            PrototypeOwnerV1::Nested { .. } => {
                if !roles.block_template || roles.non_block || activation.upvalues.len() != prototype.upvalues.len() {
                    return Err(fail(0, "unproved Tuple block activation"));
                }
                // A lexical block retains source-level self and any checked
                // direct contextual block parameters proven at closure creation.
                if let Some(receiver) = entry.first_mut() {
                    *receiver = Exact(Origin::Receiver);
                }
                for (n, param_fact) in activation.parameters.iter().enumerate() {
                    if has_pack_envs && captured_slots.contains(&(n + 1)) {
                        continue;
                    }
                    if let Some(slot) = entry.get_mut(n + 1) {
                        *slot = param_fact.clone();
                    }
                }
            }
            PrototypeOwnerV1::ModuleInitializer { .. } => {
                if roles.block_template || !roles.non_block || !prototype.upvalues.is_empty() || !entry.is_empty() {
                    return Err(fail(0, "unproved Tuple module activation"));
                }
            }
        }

        let mut declarations = BTreeMap::new();
        for binding in analysis.bindings.values() {
            if binding.parameter.is_some() {
                continue;
            }
            let key = (binding.range.start as u64, binding.range.end as u64);
            if declarations.insert(key, Some(binding.binding)).is_some() {
                declarations.insert(key, None);
            }
        }

        let mut by_span = BTreeMap::new();
        for expr in analysis.expressions.values() {
            if !expr.status.is_ready() || expr.causal_invalidity != telos_semantic::checker::causal::CausalInvalidity::Clean {
                continue;
            }
            let span = (expr.range.start as u64, expr.range.end as u64);
            if by_span.insert(span, Some(expr.id)).is_some() {
                by_span.insert(span, None);
            }
        }

        let mut expressions = Vec::with_capacity(prototype.code.len());
        for (ip, op) in prototype.code.iter().enumerate() {
            let span_ip = if matches!(op, Op::InvokeLocal { .. } | Op::InvokeConst { .. }) {
                ip + 1
            } else {
                ip
            };
            let span = prototype.spans.get(span_ip).ok_or_else(|| fail(ip, "missing producer span"))?;
            let tuple_shape = match op {
                Op::BuildTuple { positional, labeled } => Some((u32::from(*positional), None::<&[String]>, usize::from(*labeled))),
                Op::BuildStaticTuple { spec } => {
                    use telos_compiler_artifact::executable::semantic::PortableAnonymousProductKindV1 as K;
                    image
                        .semantic_pools
                        .get(prototype.semantics.0 as usize)
                        .and_then(|pool| pool.anonymous_products.get(usize::from(*spec)))
                        .and_then(|product| match &product.kind {
                            K::Tuple { positional_len, labels } => Some((*positional_len, Some(labels.as_slice()), labels.len())),
                            _ => None,
                        })
                }
                _ => None,
            };
            let tuple_build = tuple_shape.is_some();
            let tuple_expr = tuple_shape.and_then(|(positional, static_labels, labeled)| {
                use telos_semantic::checker::analysis::{TupleConstructionContribution as Item, TupleConstructionLabelEvidence as Label};
                let mut matches = analysis.tuple_constructions.iter().filter_map(|(id, row)| {
                    let expr = analysis.expressions.get(id)?;
                    let labels_match = static_labels.is_none_or(|expected| {
                        let actual = row
                            .contributions
                            .iter()
                            .filter_map(|contribution| match contribution {
                                Item::Labeled {
                                    label: Label::Exact { symbol, key_expression: None },
                                    ..
                                } => Some(symbol.as_ref()),
                                _ => None,
                            })
                            .collect::<Vec<_>>();
                        actual.len() == expected.len() && actual.iter().zip(expected).all(|(actual, expected)| *actual == expected)
                    });
                    (row.source_expression == *id
                        && row.source_range.start as u64 == span.start
                        && row.source_range.end as u64 == span.end
                        && row.result_type == expr.knowledge.ty()
                        && row.contributions.len() == positional as usize + labeled
                        && row.contributions.iter().filter(|c| matches!(c, Item::Positional { .. })).count() == positional as usize
                        && row.contributions.iter().filter(|c| matches!(c, Item::Labeled { .. })).count() == labeled
                        && labels_match
                        && expr.status.is_ready()
                        && expr.causal_invalidity == telos_semantic::checker::causal::CausalInvalidity::Clean)
                        .then_some(expr)
                });
                let first = matches.next();
                if matches.next().is_some() { None } else { first }
            });
            let expr = if tuple_build {
                tuple_expr
            } else {
                by_span
                    .get(&(span.start, span.end))
                    .copied()
                    .flatten()
                    .and_then(|id| analysis.expressions.get(&id))
            };
            let checked = expr.filter(|expr| match op {
                Op::GetLocal { .. } | Op::GetLocalChecked { .. } | Op::GetUpvalue { .. } | Op::GetUpvalueChecked { .. } => expr.binding_read.is_some(),
                Op::GetSelf {} => expr.binding_read.is_none() && expr.callable.is_none(),
                Op::GetTupleSlot { .. } => analysis
                    .associated_resolutions
                    .get(&expr.id)
                    .is_some_and(|row| matches!(row.kind, telos_semantic::checker::AssociatedResolutionKind::TupleProjection { .. })),
                Op::Invoke { operand1, .. } | Op::InvokeSpecialized { operand1, .. } => local_symbol(prototype, image, *operand1).is_some_and(|selector| {
                    expr.callable.as_ref().is_some_and(|id| selector == id.selector.encode())
                        || (prototype
                            .send_sites
                            .binary_search_by_key(&(ip as u32), |site| site.instruction)
                            .ok()
                            .is_some_and(|index| prototype.send_sites[index].actual_scalar_arguments.is_some())
                            && scalar_selector_matches(snapshot, expr, selector))
                }),
                Op::True {} | Op::False {} => scalar_literal_type(image, prototype, ip, &snapshot.store, expr),
                Op::InvokeLocal {
                    operand1: arity,
                    operand2: selector,
                    ..
                }
                | Op::InvokeConst {
                    operand1: arity,
                    operand2: selector,
                    ..
                } => {
                    matches!(
                        prototype.code.get(ip + 1),
                        Some(Op::Invoke { operand0, operand1 }) if *operand0 == *arity && *operand1 == *selector
                    ) && expr
                        .callable
                        .as_ref()
                        .is_some_and(|id| local_symbol(prototype, image, *selector) == Some(id.selector.encode().as_str()))
                }
                Op::InvokeResolvedAssociated { .. } => expr.knowledge.ty().is_some(),
                Op::BuildTuple { .. } | Op::BuildStaticTuple { .. } => analysis.tuple_constructions.get(&expr.id).is_some(),
                Op::BuildRange { .. } => {
                    let range_decl = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Range);
                    expr.binding_read.is_none()
                        && expr.callable.is_none()
                        && expr.knowledge.ty().is_some_and(|ty| {
                            matches!(
                                snapshot.store.get(ty),
                                telos_semantic::types::store::TypeData::Nominal { declaration } if declaration == &range_decl
                            )
                        })
                }
                Op::GetLinked { operand0 } => expr.binding_read.is_some_and(|binding| {
                    let Some(telos_semantic::checker::analysis::CallableBindingOrigin::ModuleValue { symbol, .. }) = analysis.binding_origins.get(&binding)
                    else {
                        return false;
                    };
                    let Ok(owner) = prototype_module(image, index) else {
                        return false;
                    };
                    image
                        .modules
                        .iter()
                        .find(|module| &module.identity == owner)
                        .and_then(|module| module.linked_reads.get(*operand0 as usize))
                        .is_some_and(|read| {
                            matches!(read, PortableLinkedReadV1::StaticConstant { module, name }
                            if *module == to_stable_module(&symbol.module) && name == symbol.name.as_ref())
                        })
                }),
                Op::Constant { .. } | Op::LoadStaticConstant { .. } | Op::LoadTypeParameterClass { .. } => true,
                _ => false,
            });
            expressions.push(checked.map(|expr| expr.id));
        }

        let expression = |ip: usize| -> Option<&ExpressionAnalysis> { expressions.get(ip).copied().flatten().and_then(|id| analysis.expressions.get(&id)) };
        let mut effects = Vec::new();
        let states = run_provenance(image, index, prototype, roles, entry, |ip, state| {
            let span = &prototype.spans[ip];
            let declaration = declarations.get(&(span.start, span.end)).copied().flatten();
            let result = match prototype.code[ip] {
                Op::ReserveScratchLocal { operand0 } => {
                    let slot = operand0 as usize;
                    if let Some(id) = declaration {
                        (!(has_pack_envs && captured_slots.contains(&slot))).then_some(Exact(Origin::Reserved(id)))
                    } else if captured_slots.contains(&slot) {
                        None
                    } else if let Some(expr_id) = by_span.get(&(span.start, span.end)).copied().flatten()
                        && analysis.expressions.get(&expr_id).is_some_and(|expr| {
                            expr.callable.is_none() && expr.binding_read.is_none() && expr.denotation.is_none() && expr.knowledge.ty().is_some()
                        })
                    {
                        Some(Exact(Origin::MatchScratch(expr_id, false)))
                    } else {
                        has_pack_envs.then_some(Exact(Origin::Scratch))
                    }
                }
                Op::SetLocal { operand0 } => {
                    let slot = usize::from(operand0);
                    let value = state.values.last().cloned();
                    let target = state.values.get_mut(slot).ok_or_else(|| fail(ip, "invalid local"))?;
                    let pattern_binding = || {
                        let mut matches = analysis.bindings.values().filter(|binding| {
                            !binding.mutable
                                && span.start <= binding.range.start as u64
                                && span.end >= binding.range.end as u64
                                && binding
                                    .contract
                                    .as_ref()
                                    .is_some_and(|contract| matches!(contract.origin, telos_semantic::checker::binding::BindingContractOrigin::PatternBinding))
                        });
                        let first = matches.next()?;
                        matches.next().is_none().then_some(first.binding)
                    };
                    *target = match (&*target, declaration, value) {
                        (Exact(Origin::MatchScratch(expr_id, _)), None, Some(Exact(Origin::Produced(producer)))) => {
                            let valid_arm = analysis.expressions.get(expr_id).is_some_and(|join_expr| {
                                span.start >= join_expr.range.start as u64
                                    && span.end <= join_expr.range.end as u64
                                    && expression(producer).is_some_and(|arm_expr| {
                                        arm_expr.range.start >= join_expr.range.start
                                            && arm_expr.range.end <= join_expr.range.end
                                            && arm_expr.status.is_ready()
                                            && arm_expr.causal_invalidity == telos_semantic::checker::causal::CausalInvalidity::Clean
                                            && arm_expr.knowledge.ty().is_some()
                                    })
                            });
                            if valid_arm {
                                Exact(Origin::MatchScratch(*expr_id, true))
                            } else {
                                ProvenanceFact::Conflict
                            }
                        }
                        (Exact(Origin::MatchScratch(expr_id, _)), None, Some(Exact(Origin::MatchValue(arm_id)))) => {
                            let valid_arm = analysis.expressions.get(expr_id).is_some_and(|join_expr| {
                                span.start >= join_expr.range.start as u64
                                    && span.end <= join_expr.range.end as u64
                                    && analysis.expressions.get(&arm_id).is_some_and(|arm_expr| {
                                        arm_expr.range.start >= join_expr.range.start
                                            && arm_expr.range.end <= join_expr.range.end
                                            && arm_expr.status.is_ready()
                                            && arm_expr.causal_invalidity == telos_semantic::checker::causal::CausalInvalidity::Clean
                                            && arm_expr.knowledge.ty().is_some()
                                    })
                            });
                            if valid_arm {
                                Exact(Origin::MatchScratch(*expr_id, true))
                            } else {
                                ProvenanceFact::Conflict
                            }
                        }
                        (Exact(Origin::Scratch | Origin::ScratchValue(_)), _, Some(Exact(Origin::Produced(producer)))) => Exact(Origin::ScratchValue(producer)),
                        (Exact(Origin::Reserved(expected)), Some(actual), Some(Exact(Origin::Produced(producer)))) if *expected == actual => {
                            let binding = analysis.bindings.get(&actual).ok_or_else(|| fail(ip, "missing binding"))?;
                            if expression(producer).is_some_and(|init| {
                                init.range.start >= binding.range.end && binding.declared_type().is_none_or(|ty| init.knowledge.ty() == Some(ty))
                            }) {
                                if has_pack_envs
                                    && !captured_slots.contains(&slot)
                                    && !binding.mutable
                                    && binding.parameter.is_none()
                                    && expression(producer).is_some_and(|init| scalar_parameter_source_matches(analysis, signature, init))
                                    && matches!(prototype.code.get(producer), Some(Op::GetLocal { .. } | Op::GetLocalChecked { .. }))
                                {
                                    Exact(Origin::LocalAlias(actual, producer))
                                } else {
                                    Exact(Origin::Binding(actual))
                                }
                            } else {
                                Unknown
                            }
                        }
                        (Exact(Origin::Reserved(expected)), Some(actual), Some(Exact(Origin::MatchValue(expr_id)))) if *expected == actual => {
                            let binding = analysis.bindings.get(&actual).ok_or_else(|| fail(ip, "missing binding"))?;
                            if analysis.expressions.get(&expr_id).is_some_and(|init| {
                                init.range.start >= binding.range.end
                                    && binding.declared_type().is_none_or(|declared| {
                                        init.knowledge.ty().is_some_and(|init_ty| {
                                            init_ty == declared
                                                || telos_semantic::types::relation::is_subtype(
                                                    &mut (*snapshot.store).clone(),
                                                    snapshot.hierarchy.as_ref(),
                                                    init_ty,
                                                    declared,
                                                )
                                        })
                                    })
                            }) {
                                Exact(Origin::Binding(actual))
                            } else {
                                Unknown
                            }
                        }
                        (Exact(Origin::Reserved(expected)), _, _)
                            if analysis.bindings.get(expected).is_some_and(|binding| {
                                !binding.mutable
                                    && span.start <= binding.range.start as u64
                                    && span.end >= binding.range.end as u64
                                    && binding.contract.as_ref().is_some_and(|contract| {
                                        matches!(contract.origin, telos_semantic::checker::binding::BindingContractOrigin::PatternBinding)
                                    })
                            }) =>
                        {
                            Exact(Origin::Binding(*expected))
                        }
                        (ProvenanceFact::Conflict, _, _) if pattern_binding().is_some() => Exact(Origin::Binding(pattern_binding().unwrap())),
                        (Exact(Origin::Binding(actual)), _, _) if pattern_binding() == Some(*actual) => Exact(Origin::Binding(*actual)),
                        (Exact(Origin::Receiver), _, _) if strict_reads => return Err(fail(ip, "immutable slot overwritten")),
                        (Exact(Origin::Binding(id) | Origin::LocalAlias(id, _)), _, _)
                            if strict_reads && analysis.bindings.get(id).is_some_and(|b| !b.mutable) =>
                        {
                            return Err(fail(ip, "immutable slot overwritten"));
                        }
                        _ => Unknown,
                    };
                    None
                }
                Op::GetLocal { operand0 } | Op::GetLocalChecked { operand0, .. } => {
                    let slot = state.values.get(usize::from(operand0));
                    match (expression(ip).and_then(|e| e.binding_read), slot) {
                        (None, Some(Exact(Origin::Receiver)))
                            if operand0 == 0
                                && (has_pack_envs || has_scalar_site(prototype))
                                && matches!(prototype.code[ip], Op::GetLocal { .. })
                                && matches!(prototype.owner, PrototypeOwnerV1::Callable { .. })
                                && analysis.callable.is_module_function() =>
                        {
                            Some(Exact(Origin::Produced(ip)))
                        }
                        (None, Some(Exact(Origin::ScratchValue(producer)))) if has_pack_envs => Some(Exact(Origin::Produced(*producer))),
                        (None, Some(Exact(Origin::MatchScratch(expr_id, true))))
                            if matches!(prototype.code[ip], Op::GetLocal { .. })
                                && by_span.get(&(span.start, span.end)).copied().flatten() == Some(*expr_id) =>
                        {
                            Some(Exact(Origin::MatchValue(*expr_id)))
                        }
                        (Some(id), Some(Exact(Origin::Binding(actual)))) if id == *actual => Some(Exact(Origin::Produced(ip))),
                        (Some(id), Some(Exact(Origin::LocalAlias(actual, _)))) if id == *actual => Some(Exact(Origin::Produced(ip))),
                        (Some(id), Some(Exact(Origin::Binding(_) | Origin::LocalAlias(_, _) | Origin::Receiver)))
                            if strict_reads && analysis.bindings.get(&id).is_some_and(|b| !b.mutable) =>
                        {
                            return Err(fail(ip, "local does not identify the checked immutable binding"));
                        }
                        _ => None,
                    }
                }
                Op::GetUpvalue { operand0 } | Op::GetUpvalueChecked { operand0, .. } => {
                    let captured = activation.upvalues.get(usize::from(operand0));
                    match (expression(ip).and_then(|e| e.binding_read), captured) {
                        (Some(id), Some(Exact(Origin::Binding(actual)))) if id == *actual => Some(Exact(Origin::Produced(ip))),
                        (Some(id), Some(Exact(Origin::LocalAlias(actual, _)))) if id == *actual => Some(Exact(Origin::Produced(ip))),
                        (Some(id), Some(Exact(Origin::Binding(_) | Origin::LocalAlias(_, _) | Origin::Receiver)))
                            if strict_reads && analysis.bindings.get(&id).is_some_and(|b| !b.mutable) =>
                        {
                            return Err(fail(ip, "upvalue does not identify the checked immutable binding"));
                        }
                        _ => None,
                    }
                }
                Op::GetSelf {} if state.values.first() == Some(&Exact(Origin::Receiver)) => Some(Exact(Origin::Produced(ip))),
                Op::Closure { operand0 } => {
                    if let Some(constant) = local_constant_index(prototype, operand0)
                        && let Some(ConstantRecipeV1::ClosureTemplate { prototype: child, .. }) = image.constants.get(constant)
                    {
                        let child = child.0 as usize;
                        let child_prototype = image
                            .prototypes
                            .get(child)
                            .ok_or_else(|| ExecutableValidationError::InvalidExecutableReference {
                                table: "Tuple closure creation",
                                index: constant,
                                detail: format!("closure template refers to missing prototype {child}"),
                            })?;
                        if !matches!(child_prototype.owner, PrototypeOwnerV1::Nested { parent, .. }
                            if parent.0 as usize == index)
                        {
                            return Err(ExecutableValidationError::InvalidClosureCapture {
                                child,
                                parent: index,
                                detail: "Tuple closure template is not nested under its creating frame".into(),
                            });
                        }
                        // A scratch cell is not a source-declared immutable
                        // binding. Capturing it can expose an alias to a later
                        // write through a closure, even if the original operand
                        // has an identical type. Revoke the cell's authority
                        // before establishing the child's capture facts.
                        for descriptor in &child_prototype.upvalues {
                            if let UpvalueCaptureV1::Local(slot) = descriptor
                                && let Some(value) = state.values.get_mut(*slot as usize)
                                && (matches!(value, Exact(Origin::MatchScratch(..)))
                                    || (has_pack_envs && matches!(value, Exact(Origin::Scratch | Origin::ScratchValue(_)))))
                            {
                                *value = ProvenanceFact::Conflict;
                            }
                        }
                        let captures = child_prototype
                            .upvalues
                            .iter()
                            .map(|descriptor| {
                                if captured_cell_may_change(image, children, index, ip, *descriptor) {
                                    return Unknown;
                                }
                                let value = match descriptor {
                                    UpvalueCaptureV1::Local(slot) => state.values.get(*slot as usize).cloned().unwrap_or(Unknown),
                                    UpvalueCaptureV1::Upvalue(slot) => activation.upvalues.get(*slot as usize).cloned().unwrap_or(Unknown),
                                };
                                match value {
                                    Exact(Origin::Binding(id)) if analysis.bindings.get(&id).is_some_and(|binding| !binding.mutable) => {
                                        Exact(Origin::Binding(id))
                                    }
                                    _ => Unknown,
                                }
                            })
                            .collect();
                        let parameters = if child_prototype.parameters.rest.is_none() && child_prototype.arity > 0 {
                            let inner_closure_spans: Vec<(u64, u64)> = child_prototype
                                .code
                                .iter()
                                .enumerate()
                                .filter_map(|(inner_ip, inner_op)| {
                                    matches!(inner_op, Op::Closure { .. })
                                        .then(|| child_prototype.spans.get(inner_ip).map(|s| (s.start, s.end)))
                                        .flatten()
                                })
                                .collect();
                            let mut direct_params: Vec<_> = analysis
                                .bindings
                                .values()
                                .filter(|binding| {
                                    !binding.mutable
                                        && binding.parameter.is_none()
                                        && binding.causal_invalidity == telos_semantic::checker::causal::CausalInvalidity::Clean
                                        && binding.declared_type().is_some()
                                        && binding.contract.as_ref().is_some_and(|contract| {
                                            matches!(
                                                contract.origin,
                                                telos_semantic::checker::binding::BindingContractOrigin::ContextualBlockParameter
                                            )
                                        })
                                        && span.start <= binding.range.start as u64
                                        && binding.range.end as u64 <= span.end
                                        && !inner_closure_spans
                                            .iter()
                                            .any(|&(inner_start, inner_end)| inner_start <= binding.range.start as u64 && binding.range.end as u64 <= inner_end)
                                })
                                .collect();
                            direct_params.sort_by_key(|binding| (binding.range.start, binding.range.end));
                            let disjoint = direct_params.windows(2).all(|w| w[0].range.end <= w[1].range.start);
                            if disjoint && direct_params.len() == child_prototype.arity as usize {
                                direct_params.into_iter().map(|b| Exact(Origin::Binding(b.binding))).collect()
                            } else {
                                vec![Unknown; child_prototype.arity as usize]
                            }
                        } else {
                            vec![Unknown; child_prototype.arity as usize]
                        };
                        effects.push((
                            child,
                            TupleActivation {
                                upvalues: captures,
                                parameters,
                            },
                        ));
                    }
                    Some(Exact(Origin::Produced(ip)))
                }
                Op::Dup {} => state.values.last().cloned(),
                // These origins are not expression authority by themselves;
                // the checked-pack receiver verifier checks the exact target.
                Op::GetGlobal { operand0 }
                    if (prototype.has_checked_pack_call_environments() || has_scalar_site(prototype))
                        && local_symbol(prototype, image, operand0) == Some("__module__") =>
                {
                    Some(Exact(Origin::Produced(ip)))
                }
                Op::GetLinked { .. } if prototype.has_checked_pack_call_environments() => Some(Exact(Origin::Produced(ip))),
                Op::Invoke { .. } | Op::InvokeSpecialized { .. } | Op::Constant { .. } => Some(Exact(Origin::Produced(ip))),
                _ if expression(ip).is_some() => Some(Exact(Origin::Produced(ip))),
                _ => None,
            };
            Ok(result)
        })?;

        for (ip, op) in prototype.code.iter().enumerate() {
            if states[ip].is_none()
                && (matches!(op, Op::GetTupleSlot { .. })
                    || prototype
                        .send_sites
                        .iter()
                        .any(|site| site.instruction as usize == ip && (site.tuple_at.is_some() || site.actual_scalar_arguments.is_some())))
            {
                return Err(fail(ip, "checked instruction is unreachable"));
            }
        }
        Ok((Self { states, expressions }, effects))
    }
}
