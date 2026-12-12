//! Closed straight-line proof shared by post-fusion compilation and admission.
//! Every non-tail result initializes a fresh local. No instruction can branch
//! into a producer pair, write the parameter, or replace the returned value.
use crate::bytecode::Bytecode;
use telos_compiler_artifact::executable::instruction::PortableInstructionV1 as Portable;

#[derive(PartialEq)]
pub(crate) enum Step {
    Load(u16),
    Receiver,
    Key,
    Unary,
    Invoke,
    Reserve(u16),
    Store(u16),
    Pop,
    Return,
    Branch(i32),
    Jump(i32),
    Unsupported,
}

impl From<&Bytecode> for Step {
    fn from(op: &Bytecode) -> Self {
        match op {
            Bytecode::GetSelf => Self::Receiver,
            Bytecode::GetLocal(slot) => Self::Load(*slot),
            Bytecode::Constant(_) | Bytecode::LoadStaticConstant(_) | Bytecode::LoadTypeParameterClass(_) => Self::Key,
            Bytecode::Invoke(0, _) | Bytecode::InvokeSpecialized(0, _, _) => Self::Unary,
            Bytecode::Invoke(1, _) | Bytecode::InvokeSpecialized(1, _, _) => Self::Invoke,
            Bytecode::ReserveScratchLocal(slot) => Self::Reserve(*slot),
            Bytecode::SetLocal(slot) => Self::Store(*slot),
            Bytecode::Pop => Self::Pop,
            Bytecode::JumpIfFalse(offset) => Self::Branch(*offset),
            Bytecode::Jump(offset) => Self::Jump(*offset),
            Bytecode::Return => Self::Return,
            _ => Self::Unsupported,
        }
    }
}

impl From<&Portable> for Step {
    fn from(op: &Portable) -> Self {
        match op {
            Portable::GetSelf {} => Self::Receiver,
            Portable::GetLocal { operand0 } => Self::Load(*operand0),
            Portable::Constant { .. } | Portable::LoadStaticConstant { .. } | Portable::LoadTypeParameterClass { .. } => Self::Key,
            Portable::Invoke { operand0: 0, .. } | Portable::InvokeSpecialized { operand0: 0, .. } => Self::Unary,
            Portable::Invoke { operand0: 1, .. } | Portable::InvokeSpecialized { operand0: 1, .. } => Self::Invoke,
            Portable::ReserveScratchLocal { operand0 } => Self::Reserve(*operand0),
            Portable::SetLocal { operand0 } => Self::Store(*operand0),
            Portable::Pop {} => Self::Pop,
            Portable::JumpIfFalse { operand0 } => Self::Branch(*operand0),
            Portable::Jump { operand0 } => Self::Jump(*operand0),
            Portable::Return {} => Self::Return,
            _ => Self::Unsupported,
        }
    }
}

use telos_common::range::SourceRange;
use telos_semantic::checker::analysis::CallableAnalysis;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LocalRead {
    pub(crate) slot: u16,
    pub(crate) range: SourceRange,
    pub(crate) condition: bool,
    pub(crate) declaration: SourceRange,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum KeyProducer {
    Literal,
    Signed(&'static str),
    Module(String),
    Parameter(u32),
}

impl KeyProducer {
    pub(crate) fn checked(store: &telos_semantic::types::store::TypeStore, row: &telos_semantic::core_surface::tuple_calls::TupleAtSourceObservation) -> Option<Self> {
        use telos_semantic::core_surface::tuple_calls::{TupleAtSourceKey, TupleAtKeyOrigin};
        if let TupleAtSourceKey::Dependent(term) = row.key() {
            let telos_semantic::types::store::TypeData::Parameter(id) = store.get(*term) else { return None; };
            return Some(Self::Parameter(store.try_type_parameter(*id)?.index));
        }
        let TupleAtSourceKey::Exact { origin, .. } = row.key() else { return None };
        match origin {
            TupleAtKeyOrigin::Literal => Some(Self::Literal),
            TupleAtKeyOrigin::SignedLiteral(op) => match op.selector.encode().as_str() {
                "+" => Some(Self::Signed("+")),
                "-" => Some(Self::Signed("-")),
                _ => None,
            },
            TupleAtKeyOrigin::ModuleConstant(id) => Some(Self::Module(id.name().to_string())),
            _ => None,
        }
    }

    pub(crate) fn parameter(owner: &telos_type_meta::identity::StableCallableRef, index: u32) -> telos_type_meta::StableTypeParameterRef {
        telos_type_meta::StableTypeParameterRef {
            owner: telos_type_meta::generic::StableTypeParameterOwnerRef::Callable(owner.clone()),
            index,
        }
    }

    pub(crate) fn magnitude(&self, value: Option<i64>) -> Option<i64> {
        let value = value?;
        if matches!(self, Self::Signed("-")) { value.checked_neg() } else { Some(value) }
    }
}

/// Project lexical declarations in source order. A read must name the
/// binding in the gap immediately before its initializer, even if several
/// initializers have identical result types. Never infer identity from type.
pub(crate) fn local_reads(analysis: &CallableAnalysis, parameters: usize) -> Option<Vec<LocalRead>> {
    let mut calls: Vec<_> = analysis.expressions.values()
        .filter(|expr| expr.tuple_at_source_observation.is_some()).collect();
    calls.sort_unstable_by_key(|expr| expr.range.start);
    let end = calls.last()?.range.end;
    let mut tail: Vec<_> = analysis.expressions.values().filter(|expr| expr.range.start >= end).collect();
    if tail.is_empty() { return Some(Vec::new()); }
    // A conditional tail has a single outer expression containing the
    // condition and both reads. Lexical block nodes carry no binding.
    let conditional = tail.iter().any(|outer| outer.binding_read.is_none()
        && tail.iter().filter(|inner| inner.binding_read.is_some()
            && inner.range.start >= outer.range.start && inner.range.end <= outer.range.end).take(3).count() == 3);
    if conditional {
        tail.retain(|expr| expr.binding_read.is_some());
        if tail.len() != 3 { return None; }
    }
    tail.sort_unstable_by_key(|expr| expr.range.start);
    // A flow join advances every binding revision, including immutable
    // parameters and locals. This profile permits exactly one terminal
    // join and proves both instruction paths contain reads only.
    let final_version = if conditional { 1 } else { 0 };
    let mut slots = std::collections::BTreeMap::new();
    for binding in analysis.bindings.values().filter(|b| b.parameter.is_none()
        && matches!(analysis.binding_origins.get(&b.binding), Some(telos_semantic::checker::analysis::CallableBindingOrigin::BodyLocal))) {
        if binding.range.start < analysis.body_range.start || binding.range.end > end { continue; }
        let index = calls.partition_point(|call| call.range.end <= binding.range.start);
        if index >= calls.len() || binding.range.end > calls[index].range.start { continue; }
        if binding.mutable || binding.version != final_version || slots.insert(index, binding.binding).is_some() {
            return None;
        }
    }
    if slots.len() != calls.len() { return None; }
    let by_binding: std::collections::BTreeMap<_, _> = slots.into_iter().map(|(i, id)| (id, i)).collect();
    tail.into_iter().enumerate().map(|(position, expr)| {
        let id = expr.binding_read?;
        let declared = analysis.bindings.get(&id)?;
        if declared.binding != id || !expr.status.is_ready()
            || expr.knowledge.ty().is_none()
            || declared.range.end > expr.range.start
        { return None; }
        let condition = conditional && position == 0;
        let slot = if condition {
            let binding = declared;
            let parameter = binding.parameter.as_ref()?;
            if parameter.callable != analysis.callable || binding.mutable || binding.version != final_version
                || parameter.index as usize >= parameters { return None; }
            u16::try_from(parameter.index.checked_add(1)?).ok()?
        } else {
            u16::try_from(*by_binding.get(&id)? + 1 + parameters).ok()?
        };
        Some(LocalRead { slot, range: expr.range, condition, declaration: declared.range })
    }).collect()
}

/// Locate the two disjoint arms of a conditional ending at Return.
/// The caller must prove that each arm consumes no incoming operands and
/// produces exactly one result. No other edge may enter either arm.
pub(crate) fn terminal_choice<'a, T: 'a>(code: &'a [T]) -> Option<(usize, usize)>
where
    Step: From<&'a T>,
{
    let Step::Load(_) = Step::from(code.first()?) else { return None; };
    let Step::Branch(skip) = Step::from(code.get(1)?) else { return None; };
    let second = 2usize.checked_add(usize::try_from(skip).ok()?)?;
    let jump = second.checked_sub(1)?;
    let Step::Jump(skip) = Step::from(code.get(jump)?) else { return None; };
    let join = second.checked_add(usize::try_from(skip).ok()?)?;
    (jump > 2 && join > second && join == code.len() - 1 && Step::from(code.last()?) == Step::Return)
        .then_some((jump, join))
}

/// Match each semantic call to its actual invoke in evaluation order.
/// The caller authenticates constant values and descriptors separately.
pub(crate) fn proves<'a, T: 'a>(code: &'a [T], parameters: usize, calls: usize, reads: &[LocalRead], mut span_matches: impl FnMut(usize, SourceRange) -> bool, mut matches_site: impl FnMut(usize, usize) -> bool) -> bool
where
    Step: From<&'a T>,
{
    use Step::*;
    // Build the declaration correspondence once. Repeated reads must
    // agree on the same source declaration and may never alias a parameter.
    let mut declarations = std::collections::BTreeMap::new();
    for read in reads {
        let is_parameter = usize::from(read.slot) <= parameters;
        if read.condition != is_parameter || read.slot == 0 { return false; }
        if !read.condition && declarations.insert(read.slot, read.declaration).is_some_and(|old| old != read.declaration) {
            return false;
        }
    }
    let mut ops = code.iter().map(Step::from).enumerate().peekable();
    for index in 0..calls {
        let receiver = match ops.next() {
            Some((_, Load(slot))) => slot > 0 && usize::from(slot) <= parameters,
            Some((_, Receiver)) => parameters == 0 && calls == 1 && reads.is_empty(),
            _ => false,
        };
        if !receiver || !matches!(ops.next(), Some((_, Key))) {
            return false;
        }
        if matches!(ops.peek(), Some((_, Unary))) { ops.next(); }
        let Some((ip, Invoke)) = ops.next() else { return false };
        if !matches_site(index, ip) {
            return false;
        }
        if index + 1 == calls && reads.is_empty() {
            return matches!(ops.next(), Some((_, Return))) && ops.next().is_none();
        }
        let Ok(slot) = u16::try_from(index + 1 + parameters) else { return false };
        let Some((reservation, Reserve(reserved))) = ops.next() else { return false };
        if reserved != slot || declarations.remove(&slot).is_some_and(|range| !span_matches(reservation, range))
            || !matches!(ops.next(), Some((_, Store(s))) if s == slot)
            || !matches!(ops.next(), Some((_, Pop)))
        {
            return false;
        }
    }
    if !declarations.is_empty() { return false; }
    // Both paths leave precisely one authenticated local on the stack.
    // The false edge skips the first load and its jump. The true edge
    // skips only the second load. Neither can reach an initializer again.
    if let [guard, yes, no] = reads && guard.condition {
        let Some((start, _)) = ops.peek() else { return false; };
        if terminal_choice(&code[*start..]) != Some((3, 5)) { return false; }
        return matches!(ops.next(), Some((ip, Load(slot))) if slot == guard.slot && span_matches(ip, guard.range))
            && matches!(ops.next(), Some((_, Branch(_))))
            && matches!(ops.next(), Some((ip, Load(slot))) if slot == yes.slot && span_matches(ip, yes.range))
            && matches!(ops.next(), Some((_, Jump(_))))
            && matches!(ops.next(), Some((ip, Load(slot))) if slot == no.slot && span_matches(ip, no.range))
            && matches!(ops.next(), Some((_, Return)))
            && ops.next().is_none();
    }
    for (index, read) in reads.iter().enumerate() {
        if !matches!(ops.next(), Some((ip, Load(slot))) if slot == read.slot && span_matches(ip, read.range)) {
            return false;
        }
        if index + 1 < reads.len() && !matches!(ops.next(), Some((_, Pop))) {
            return false;
        }
    }
    !reads.is_empty() && matches!(ops.next(), Some((_, Return))) && ops.next().is_none()
}
