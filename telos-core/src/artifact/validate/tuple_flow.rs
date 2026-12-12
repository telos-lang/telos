//! Source-free operand authority for checked calls and structural projections.
//! A slot denotes a lexical binding, a stack operand denotes an instruction.
//! Neither an equal value type nor a source span alone proves a read.
use super::*;
use telos_semantic::checker::analysis::{CallableAnalysis, ExpressionAnalysis};
use telos_semantic::identity::{BindingId, ExpressionId};
use PortableInstructionV1 as Op;
use ProvenanceFact::{Exact, Unknown};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Origin {
    Binding(BindingId),
    Reserved(BindingId),
    Produced(usize),
    Receiver,
}

pub(super) struct TupleFlow {
    states: Vec<Option<ProvenanceState<Origin>>>,
    expressions: Vec<Option<ExpressionId>>,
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
        self.producer(ip, depth).and_then(|producer| self.expression(producer)) == Some(id)
    }

    pub(super) fn analyze(
        image: &ExecutableImageV1,
        index: usize,
        roles: PrototypeActivationRoles,
        snapshot: &telos_semantic::SemanticSnapshot,
        analysis: &CallableAnalysis,
    ) -> Result<Self, ExecutableValidationError> {
        let prototype = &image.prototypes[index];
        let projection = prototype.code.iter().any(|op| matches!(op, Op::GetTupleSlot { .. }));
        let fail = |instruction, detail: &str| ExecutableValidationError::InvalidInstruction {
            prototype: index, instruction,
            operand: if projection { "Tuple projection authority" } else { "Tuple at native result authority" },
            detail: if projection { detail.into() } else {
                format!("mandatory Tuple at result sequence disagrees with checked producers: {detail}")
            },
        };
        let signature = snapshot.callable_signatures.get(&analysis.callable)
            .ok_or_else(|| fail(0, "missing signature"))?;
        let mut entry = vec![Unknown; prototype_entry_slots(index, prototype)?];
        if signature.parameters.len() != prototype.arity as usize || roles.block_template || !roles.non_block
            || !prototype.upvalues.is_empty() || entry.is_empty() {
            return Err(fail(0, "unproved Tuple activation"));
        }
        entry[0] = Exact(Origin::Receiver);
        let mut declarations = BTreeMap::new();
        for binding in analysis.bindings.values() {
            if binding.mutable { continue; }
            if let Some(parameter) = &binding.parameter {
                if parameter.callable != analysis.callable { continue; }
                let n = parameter.index as usize;
                if let Some(slot) = entry.get_mut(n + 1)
                    && let Some(formal) = signature.parameters.get(n)
                    && formal.id == *parameter && binding.declared_type() == formal.declared_type.canonical_type()
                {
                    *slot = match slot { Unknown => Exact(Origin::Binding(binding.binding)), _ => ProvenanceFact::Conflict };
                }
            } else {
                let key = (binding.range.start as u64, binding.range.end as u64);
                if declarations.insert(key, Some(binding.binding)).is_some() { declarations.insert(key, None); }
            }
        }
        let mut by_span = BTreeMap::new();
        for expr in analysis.expressions.values() {
            if !expr.status.is_ready() || expr.causal_invalidity != telos_semantic::checker::causal::CausalInvalidity::Clean { continue; }
            let span = (expr.range.start as u64, expr.range.end as u64);
            if by_span.insert(span, Some(expr.id)).is_some() { by_span.insert(span, None); }
        }
        let mut expressions = Vec::with_capacity(prototype.code.len());
        for (ip, op) in prototype.code.iter().enumerate() {
            let span = prototype.spans.get(ip).ok_or_else(|| fail(ip, "missing producer span"))?;
            let expr = by_span.get(&(span.start, span.end)).copied().flatten().and_then(|id| analysis.expressions.get(&id));
            let checked = expr.filter(|expr| match op {
                Op::GetLocal { .. } | Op::GetLocalChecked { .. } | Op::GetUpvalue { .. } | Op::GetUpvalueChecked { .. } =>
                    expr.binding_read.is_some(),
                Op::GetSelf {} => expr.binding_read.is_none() && expr.callable.is_none(),
                Op::GetTupleSlot { .. } => analysis.associated_resolutions.get(&expr.id).is_some_and(|row|
                    matches!(row.kind, telos_semantic::checker::AssociatedResolutionKind::TupleProjection { .. })),
                Op::Invoke { operand1, .. } | Op::InvokeSpecialized { operand1, .. } =>
                    expr.callable.as_ref().is_some_and(|id| local_symbol(prototype, image, *operand1) == Some(id.selector.encode().as_str())),
                Op::BuildTuple { positional, labeled } => analysis.tuple_constructions.get(&expr.id).is_some_and(|row| {
                    use telos_semantic::checker::analysis::TupleConstructionContribution as Item;
                    row.result_type == expr.knowledge.ty()
                        && row.contributions.len() == usize::from(*positional) + usize::from(*labeled)
                        && row.contributions.iter().filter(|c| matches!(c, Item::Positional { .. })).count() == usize::from(*positional)
                        && row.contributions.iter().filter(|c| matches!(c, Item::Labeled { .. })).count() == usize::from(*labeled)
                }),
                Op::Constant { .. } | Op::LoadStaticConstant { .. } | Op::LoadTypeParameterClass { .. } => true,
                _ => false,
            });
            expressions.push(checked.map(|expr| expr.id));
        }

        let expression = |ip: usize| -> Option<&ExpressionAnalysis> {
            expressions.get(ip).copied().flatten().and_then(|id| analysis.expressions.get(&id))
        };
        let states = run_provenance(image, index, prototype, roles, entry, |ip, state| {
            let span = &prototype.spans[ip];
            let declaration = declarations.get(&(span.start, span.end)).copied().flatten();
            let result = match prototype.code[ip] {
                Op::ReserveScratchLocal { .. } => declaration.map(|id| Exact(Origin::Reserved(id))),
                Op::SetLocal { operand0 } => {
                    let slot = usize::from(operand0);
                    let value = state.values.last().cloned();
                    let target = state.values.get_mut(slot).ok_or_else(|| fail(ip, "invalid local"))?;
                    *target = match (&*target, declaration, value) {
                        (Exact(Origin::Reserved(expected)), Some(actual), Some(Exact(Origin::Produced(producer)))) if *expected == actual => {
                            let binding = &analysis.bindings.get(&actual).ok_or_else(|| fail(ip, "missing binding"))?;
                            if expression(producer).is_some_and(|init| init.range.start >= binding.range.end
                                && binding.declared_type().is_none_or(|ty| init.knowledge.ty() == Some(ty))) {
                                Exact(Origin::Binding(actual))
                            } else { Unknown }
                        }
                        (Exact(Origin::Receiver | Origin::Binding(_)), _, _) => return Err(fail(ip, "immutable slot overwritten")),
                        _ => Unknown,
                    };
                    None
                }
                Op::GetLocal { operand0 } | Op::GetLocalChecked { operand0, .. } => {
                    let slot = state.values.get(usize::from(operand0));
                    match (expression(ip).and_then(|e| e.binding_read), slot) {
                        (Some(id), Some(Exact(Origin::Binding(actual)))) if id == *actual => Some(Exact(Origin::Produced(ip))),
                        (Some(id), _) if analysis.bindings.get(&id).is_some_and(|b| !b.mutable) =>
                            return Err(fail(ip, "local does not identify the checked immutable binding")),
                        _ => None,
                    }
                }
                Op::GetSelf {} if state.values.first() == Some(&Exact(Origin::Receiver)) => Some(Exact(Origin::Produced(ip))),
                Op::Dup {} => state.values.last().cloned(),
                Op::Invoke { .. } | Op::InvokeSpecialized { .. } | Op::Constant { .. } => Some(Exact(Origin::Produced(ip))),
                _ if expression(ip).is_some() => Some(Exact(Origin::Produced(ip))),
                _ => None,
            };
            Ok(result)
        })?;
        for (ip, op) in prototype.code.iter().enumerate() {
            if states[ip].is_none() && (matches!(op, Op::GetTupleSlot { .. }) ||
                prototype.send_sites.iter().any(|site| site.instruction as usize == ip && site.tuple_at.is_some())) {
                return Err(fail(ip, "checked instruction is unreachable"));
            }
        }
        Ok(Self { states, expressions })
    }
}
