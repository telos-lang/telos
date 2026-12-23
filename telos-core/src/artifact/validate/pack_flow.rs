//! Mutable argument-builder authority, independent of the executable recipe.
//! Only the compiler's linear scratch alias discipline is admitted. Mutation
//! traces must agree at every CFG join; arbitrary escape poisons the trace.
use super::tuple_flow::{TupleBody, TupleFlow};
use super::*;
use PortableInstructionV1 as Op;
use ProvenanceFact::{Conflict, Exact, Unknown};
use std::sync::Arc;
use telos_semantic::caller_contract::{CheckedPackArguments, CheckedPackContributionKind as K};

// Bound the initial admission profile independently of total bytecode size.
// Shared immutable traces avoid copying every event into every stack state.
// 255 is the physical selector arity limit; allow additional empty expansions
// and reserve/fill pairs, without allowing arbitrary trace growth.
const MAX_PACK_EVENTS: usize = 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
struct Builder {
    allocation: usize,
    events: Arc<Vec<usize>>,
}

pub(super) struct PackFlow {
    states: Vec<Option<ProvenanceState<Builder>>>,
}

fn top(state: &ProvenanceState<Builder>) -> Option<&Builder> {
    match state.values.last()? {
        Exact(builder) => Some(builder),
        _ => None,
    }
}

fn poison(state: &mut ProvenanceState<Builder>, allocation: Option<usize>) {
    for value in &mut state.values {
        if matches!(value, Exact(builder) if allocation.is_none_or(|id| builder.allocation == id)) {
            *value = Conflict;
        }
    }
}

fn mutation(op: &Op) -> bool {
    matches!(
        op,
        Op::PackPushPositional {}
            | Op::PackReserveStaticLabel { .. }
            | Op::PackReserveComputedLabel {}
            | Op::PackFillReservedLabel {}
            | Op::PackExpandLabels {}
            | Op::PackExpandComplete {}
            | Op::PackTryExpandTuplePositionals {}
    )
}

/// A positional structural probe has precisely one successful continuation.
/// No iterator fallback or branch around the failure boundary is admitted.
fn guarded_positional_probe(code: &[Op], ip: usize) -> bool {
    let Some(Op::JumpIfFalse { operand0: fail }) = code.get(ip + 1) else {
        return false;
    };
    let Some(Op::Jump { operand0: done }) = code.get(ip + 2) else {
        return false;
    };
    matches!(validate_branch_target(0, ip + 1, code.len(), *fail), Ok(target) if target == ip + 3)
        && matches!(validate_branch_target(0, ip + 2, code.len(), *done), Ok(target) if target == ip + 5)
        && matches!(code.get(ip + 3), Some(Op::GetLocal { .. }))
        && matches!(code.get(ip + 4), Some(Op::RaiseNonIterableStarOperand {}))
}

impl PackFlow {
    pub(super) fn collect(image: &ExecutableImageV1, index: usize, roles: PrototypeActivationRoles) -> Result<Self, ExecutableValidationError> {
        let prototype = &image.prototypes[index];
        let entry = vec![Unknown; prototype_entry_slots(index, prototype)?];
        // The trace contains instruction coordinates, so a path that executes
        // a mutation twice cannot grow an unbounded abstract history.
        let states = run_provenance(image, index, prototype, roles, entry, |ip, state| {
            let code = &prototype.code;
            let op = &code[ip];
            let result = match op {
                Op::NewArgumentPack {} | Op::NewTuplePack {} => {
                    if matches!((ip.checked_sub(1).and_then(|p| code.get(p)), code.get(ip + 1), code.get(ip + 2)),
                        (Some(Op::ReserveScratchLocal { operand0: reserve }), Some(Op::SetLocal { operand0: store }), Some(Op::Pop {})) if reserve == store)
                    {
                        Some(Exact(Builder {
                            allocation: ip,
                            events: Arc::new(Vec::new()),
                        }))
                    } else {
                        None
                    }
                }
                Op::SetLocal { operand0 } => {
                    let value = top(state).cloned();
                    let slot = usize::from(*operand0);
                    if let Some(builder) = value {
                        if ip == builder.allocation + 1 && matches!(code.get(ip + 1), Some(Op::Pop {})) {
                            state.values[slot] = Exact(builder);
                        } else {
                            poison(state, Some(builder.allocation));
                            state.values[slot] = Conflict;
                        }
                    } else {
                        state.values[slot] = Unknown;
                    }
                    None
                }
                Op::GetLocal { operand0 } | Op::GetLocalChecked { operand0, .. } => match state.values.get(usize::from(*operand0)).cloned() {
                    Some(Exact(builder)) => {
                        if code
                            .get(ip + 1)
                            .is_some_and(|next| mutation(next) || matches!(next, Op::InvokePack { .. } | Op::FinishTuplePack {} | Op::FinishPack {}))
                        {
                            Some(Exact(builder))
                        } else {
                            poison(state, Some(builder.allocation));
                            Some(Conflict)
                        }
                    }
                    _ => None,
                },
                op if mutation(op) => {
                    let Some(mut builder) = top(state).cloned() else {
                        // Unknown alias can be an escaped or merged builder.
                        poison(state, None);
                        return Ok(None);
                    };
                    let allocation = builder.allocation;
                    if builder.events.len() >= MAX_PACK_EVENTS
                        || builder.events.contains(&ip)
                        || matches!(op, Op::PackReserveComputedLabel {})
                        || matches!(op, Op::PackTryExpandTuplePositionals {}) && !guarded_positional_probe(code, ip)
                    {
                        poison(state, Some(allocation));
                    } else {
                        Arc::make_mut(&mut builder.events).push(ip);
                        for value in &mut state.values {
                            if matches!(value, Exact(old) if old.allocation == allocation) {
                                *value = Exact(builder.clone());
                            }
                        }
                    }
                    None
                }
                Op::InvokePack { .. } | Op::FinishTuplePack {} | Op::FinishPack {} => {
                    let allocation = top(state).map(|builder| builder.allocation);
                    poison(state, allocation);
                    None
                }
                Op::Closure { operand0 } => {
                    if let Some(ConstantRecipeV1::ClosureTemplate { prototype: child, .. }) =
                        local_constant_index(prototype, *operand0).and_then(|constant| image.constants.get(constant))
                        && let Some(child) = image.prototypes.get(child.0 as usize)
                    {
                        for capture in &child.upvalues {
                            if let UpvalueCaptureV1::Local(slot) = capture
                                && let Some(Exact(builder)) = state.values.get(*slot as usize)
                            {
                                let allocation = builder.allocation;
                                poison(state, Some(allocation));
                            }
                        }
                    }
                    None
                }
                Op::Pop {} => {
                    // The only admitted temporary drop is the compiler's
                    // store/pop initialization; other drops do not escape.
                    None
                }
                _ => {
                    // An exact builder cannot appear as a general operand:
                    // its only legal load is immediately before a mutator or
                    // consumer. In particular no generic calls, returns,
                    // heap stores or upvalue stores may receive that alias.
                    let height = state.values.len();
                    let transfer = instruction_stack_transfer(
                        image,
                        index,
                        prototype,
                        ip,
                        op,
                        &prototype.owner,
                        roles,
                        ReachableStackState {
                            height,
                            floor: prototype_entry_slots(index, prototype)?,
                        },
                    )?;
                    let pop = match transfer {
                        StackTransfer::Linear(delta) => delta.pop,
                        StackTransfer::Conditional { taken, fallthrough } => taken.pop.max(fallthrough.pop),
                    };
                    if !matches!(op, Op::ReserveScratchLocal { .. } | Op::ReleaseScratchLocal { .. }) {
                        let allocation = state.values[height.saturating_sub(pop)..]
                            .iter()
                            .find_map(|value| if let Exact(builder) = value { Some(builder.allocation) } else { None });
                        if let Some(allocation) = allocation {
                            poison(state, Some(allocation));
                        }
                    }
                    None
                }
            };
            Ok(result)
        })?;
        Ok(Self { states })
    }

    pub(super) fn validate_call(
        &self,
        image: &ExecutableImageV1,
        prototype: &PortablePrototypeV1,
        snapshot: &telos_semantic::SemanticSnapshot,
        body: &TupleBody<'_>,
        operands: &TupleFlow,
        ip: usize,
        shape: &CheckedPackArguments,
    ) -> Result<(), String> {
        let builder = self
            .states
            .get(ip)
            .and_then(Option::as_ref)
            .and_then(top)
            .ok_or_else(|| "pack builder is not a uniquely authenticated allocation".to_owned())?;
        let mut events = builder.events.iter().copied();
        for contribution in &shape.contributions {
            let first = events.next().ok_or("missing pack mutation")?;
            let producer_ip = match &contribution.kind {
                K::Positional if matches!(prototype.code[first], Op::PackPushPositional {}) => first,
                K::Labeled(label) => {
                    let Op::PackReserveStaticLabel { operand0 } = prototype.code[first] else {
                        return Err("missing static label reservation".into());
                    };
                    if local_symbol(prototype, image, operand0) != Some(label.as_ref()) {
                        return Err("wrong reserved label".into());
                    }
                    let fill = events.next().ok_or("missing reserved label fill")?;
                    if !matches!(prototype.code[fill], Op::PackFillReservedLabel {}) {
                        return Err("wrong label fill operation".into());
                    }
                    fill
                }
                K::ExpandPositionals
                    if matches!(prototype.code[first], Op::PackTryExpandTuplePositionals {}) && guarded_positional_probe(&prototype.code, first) =>
                {
                    first
                }
                K::ExpandLabels if matches!(prototype.code[first], Op::PackExpandLabels {}) => first,
                K::ExpandComplete if matches!(prototype.code[first], Op::PackExpandComplete {}) => first,
                _ => return Err("pack mutation differs from checked source contribution".into()),
            };
            // Independently authenticate the value consumed below the builder.
            // A literal needs its exact payload; a computed projection must
            // authenticate each edge back to an immutable entry read.
            if !operands.proves_checked_pack_producer(image, prototype, snapshot, body, producer_ip, 1, contribution) {
                return Err("pack operand is outside the authenticated producer profile or differs from the checked producer".into());
            }
        }
        if events.next().is_some() {
            return Err("additional mutation of the checked pack builder".into());
        }
        Ok(())
    }
}
