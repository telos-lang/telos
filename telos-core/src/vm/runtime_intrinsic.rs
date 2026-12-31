//! Compact hot-path execution substrate for admitted runtime intrinsics (`opt.bytecode.bytecode-and-vm-execution`).
//!
//! Cold proof metadata (`ExecutableRuntimeIntrinsicProof`) lives in
//! `ExecutableSemanticPool.runtime_intrinsic_proofs`. Materialization resolves
//! each admitted proof once into a compact [`ResolvedRuntimeIntrinsic`] stored
//! in a parallel table on [`Chunk`].
//!
//! Successful scalar execution operates directly on the VM operand stack
//! without `Value::class()`, selector lookup, method lookup, callable/native
//! activation, `NativeMethodContext`, `InvocationLayout`, `ArgumentView`, or
//! argument `Vec` construction.

use crate::chunk::{Chunk, ExecutableRuntimeIntrinsicProof};
use crate::error::{PhResult, RuntimeError};
use crate::value::Value;
use crate::vm::VM;
use telos_common::runtime_intrinsic::{
    RuntimeIntrinsicCoverage, RuntimeIntrinsicExecutionLaneContract, RuntimeIntrinsicFastShape, RuntimeIntrinsicOperation, RuntimeRepresentationProof,
};

/// Compact VM-local resolved executor identity (`RIF-D010`, `RIF-D012`).
///
/// Executor identities are runtime-local and are never persisted into portable
/// artifacts.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[repr(u8)]
pub enum RuntimeIntrinsicExecutor {
    IntMulI64 = 0,
    IntAddI64,
    IntSubI64,
    IntLessI64,
    IntLessEqualI64,
    IntGreaterI64,
    IntGreaterEqualI64,
    IntCompareI64,
    FloatMul,
    FloatAdd,
    FloatSub,
    FloatLess,
    FloatLessEqual,
    FloatGreater,
    FloatGreaterEqual,
    FloatCompare,
    FloatIsFinite,
    FloatIsNaN,
    FloatIsInfinite,
    FloatAbs,
    BoolNot,
    CharCodePoint,
    CharUtf8Length,
    CharIsAscii,
    CharIsAsciiDigit,
    CharIsAsciiAlphabetic,
    CharIsAsciiLowercase,
    CharIsAsciiUppercase,
    CharIsAsciiAlphanumeric,
    CharIsAsciiHexDigit,
    CharIsWhitespace,
    CharIsControl,
    CharHash,
    IntFloorDivI64,
    IntModI64,
    OptionIsSome,
    OptionIsNone,
    StringByteCount,
    StringHash,
    StringByteAt,
    StringIsCharBoundary,
    StringRawEquals,
    ListLength,
    ArrayLength,
    VectorLength,
    SliceLength,
    TupleSize,
    TuplePositionalSize,
    TupleLabeledSize,
    TupleLabelAt,
    BytesSize,
    BytesRawAt,
    ListRawAt,
    ArrayRawAt,
    VectorRawAt,
    SliceRawAt,
    TupleAt,
}

impl RuntimeIntrinsicExecutor {
    #[inline]
    pub const fn operation(self) -> RuntimeIntrinsicOperation {
        match self {
            Self::IntMulI64 => RuntimeIntrinsicOperation::NumberMul,
            Self::IntAddI64 => RuntimeIntrinsicOperation::NumberAdd,
            Self::IntSubI64 => RuntimeIntrinsicOperation::NumberSub,
            Self::IntLessI64 => RuntimeIntrinsicOperation::NumberLess,
            Self::IntLessEqualI64 => RuntimeIntrinsicOperation::NumberLessEqual,
            Self::IntGreaterI64 => RuntimeIntrinsicOperation::NumberGreater,
            Self::IntGreaterEqualI64 => RuntimeIntrinsicOperation::NumberGreaterEqual,
            Self::IntCompareI64 => RuntimeIntrinsicOperation::NumberCompare,
            Self::FloatMul => RuntimeIntrinsicOperation::NumberMul,
            Self::FloatAdd => RuntimeIntrinsicOperation::NumberAdd,
            Self::FloatSub => RuntimeIntrinsicOperation::NumberSub,
            Self::FloatLess => RuntimeIntrinsicOperation::NumberLess,
            Self::FloatLessEqual => RuntimeIntrinsicOperation::NumberLessEqual,
            Self::FloatGreater => RuntimeIntrinsicOperation::NumberGreater,
            Self::FloatGreaterEqual => RuntimeIntrinsicOperation::NumberGreaterEqual,
            Self::FloatCompare => RuntimeIntrinsicOperation::NumberCompare,
            Self::FloatIsFinite => RuntimeIntrinsicOperation::FloatIsFinite,
            Self::FloatIsNaN => RuntimeIntrinsicOperation::FloatIsNaN,
            Self::FloatIsInfinite => RuntimeIntrinsicOperation::FloatIsInfinite,
            Self::FloatAbs => RuntimeIntrinsicOperation::FloatAbs,
            Self::BoolNot => RuntimeIntrinsicOperation::BoolNot,
            Self::CharCodePoint => RuntimeIntrinsicOperation::CharCodePoint,
            Self::CharUtf8Length => RuntimeIntrinsicOperation::CharUtf8Length,
            Self::CharIsAscii => RuntimeIntrinsicOperation::CharIsAscii,
            Self::CharIsAsciiDigit => RuntimeIntrinsicOperation::CharIsAsciiDigit,
            Self::CharIsAsciiAlphabetic => RuntimeIntrinsicOperation::CharIsAsciiAlphabetic,
            Self::CharIsAsciiLowercase => RuntimeIntrinsicOperation::CharIsAsciiLowercase,
            Self::CharIsAsciiUppercase => RuntimeIntrinsicOperation::CharIsAsciiUppercase,
            Self::CharIsAsciiAlphanumeric => RuntimeIntrinsicOperation::CharIsAsciiAlphanumeric,
            Self::CharIsAsciiHexDigit => RuntimeIntrinsicOperation::CharIsAsciiHexDigit,
            Self::CharIsWhitespace => RuntimeIntrinsicOperation::CharIsWhitespace,
            Self::CharIsControl => RuntimeIntrinsicOperation::CharIsControl,
            Self::CharHash => RuntimeIntrinsicOperation::CharHash,
            Self::IntFloorDivI64 => RuntimeIntrinsicOperation::NumberFloorDiv,
            Self::IntModI64 => RuntimeIntrinsicOperation::NumberMod,
            Self::OptionIsSome => RuntimeIntrinsicOperation::OptionIsSome,
            Self::OptionIsNone => RuntimeIntrinsicOperation::OptionIsNone,
            Self::StringByteCount => RuntimeIntrinsicOperation::StringByteCount,
            Self::StringHash => RuntimeIntrinsicOperation::StringHash,
            Self::StringByteAt => RuntimeIntrinsicOperation::StringByteAt,
            Self::StringIsCharBoundary => RuntimeIntrinsicOperation::StringIsCharBoundary,
            Self::StringRawEquals => RuntimeIntrinsicOperation::StringRawEquals,
            Self::ListLength => RuntimeIntrinsicOperation::ListLength,
            Self::ArrayLength => RuntimeIntrinsicOperation::ArrayLength,
            Self::VectorLength => RuntimeIntrinsicOperation::VectorLength,
            Self::SliceLength => RuntimeIntrinsicOperation::SliceLength,
            Self::TupleSize => RuntimeIntrinsicOperation::TupleSize,
            Self::TuplePositionalSize => RuntimeIntrinsicOperation::TuplePositionalSize,
            Self::TupleLabeledSize => RuntimeIntrinsicOperation::TupleLabeledSize,
            Self::TupleLabelAt => RuntimeIntrinsicOperation::TupleLabelAt,
            Self::BytesSize => RuntimeIntrinsicOperation::BytesSize,
            Self::BytesRawAt => RuntimeIntrinsicOperation::BytesRawAt,
            Self::ListRawAt => RuntimeIntrinsicOperation::ListRawAt,
            Self::ArrayRawAt => RuntimeIntrinsicOperation::ArrayRawAt,
            Self::VectorRawAt => RuntimeIntrinsicOperation::VectorRawAt,
            Self::SliceRawAt => RuntimeIntrinsicOperation::SliceRawAt,
            Self::TupleAt => RuntimeIntrinsicOperation::TupleAt,
        }
    }

    #[inline]
    pub const fn fast_shape(self) -> RuntimeIntrinsicFastShape {
        match self {
            Self::IntMulI64
            | Self::IntAddI64
            | Self::IntSubI64
            | Self::IntLessI64
            | Self::IntLessEqualI64
            | Self::IntGreaterI64
            | Self::IntGreaterEqualI64
            | Self::IntCompareI64
            | Self::IntFloorDivI64
            | Self::IntModI64 => RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            Self::FloatMul
            | Self::FloatAdd
            | Self::FloatSub
            | Self::FloatLess
            | Self::FloatLessEqual
            | Self::FloatGreater
            | Self::FloatGreaterEqual
            | Self::FloatCompare => RuntimeIntrinsicFastShape::FloatFloat,
            Self::FloatIsFinite | Self::FloatIsNaN | Self::FloatIsInfinite | Self::FloatAbs => RuntimeIntrinsicFastShape::Float,
            Self::BoolNot => RuntimeIntrinsicFastShape::Bool,
            Self::CharCodePoint
            | Self::CharUtf8Length
            | Self::CharIsAscii
            | Self::CharIsAsciiDigit
            | Self::CharIsAsciiAlphabetic
            | Self::CharIsAsciiLowercase
            | Self::CharIsAsciiUppercase
            | Self::CharIsAsciiAlphanumeric
            | Self::CharIsAsciiHexDigit
            | Self::CharIsWhitespace
            | Self::CharIsControl
            | Self::CharHash => RuntimeIntrinsicFastShape::Char,
            Self::OptionIsSome | Self::OptionIsNone => RuntimeIntrinsicFastShape::OptionCarrier,
            Self::StringByteCount | Self::StringHash => RuntimeIntrinsicFastShape::StringObject,
            Self::StringByteAt | Self::StringIsCharBoundary => RuntimeIntrinsicFastShape::StringObjectImmediateInt,
            Self::StringRawEquals => RuntimeIntrinsicFastShape::StringObjectStringObject,
            Self::ListLength => RuntimeIntrinsicFastShape::ListObject,
            Self::ArrayLength => RuntimeIntrinsicFastShape::ArrayObject,
            Self::VectorLength => RuntimeIntrinsicFastShape::VectorObject,
            Self::SliceLength => RuntimeIntrinsicFastShape::SliceObject,
            Self::TupleSize | Self::TuplePositionalSize | Self::TupleLabeledSize => RuntimeIntrinsicFastShape::TupleValue,
            Self::TupleLabelAt | Self::TupleAt => RuntimeIntrinsicFastShape::TupleValueImmediateInt,
            Self::BytesSize => RuntimeIntrinsicFastShape::BytesObject,
            Self::BytesRawAt => RuntimeIntrinsicFastShape::BytesObjectImmediateInt,
            Self::ListRawAt => RuntimeIntrinsicFastShape::ListObjectImmediateInt,
            Self::ArrayRawAt => RuntimeIntrinsicFastShape::ArrayObjectImmediateInt,
            Self::VectorRawAt => RuntimeIntrinsicFastShape::VectorObjectImmediateInt,
            Self::SliceRawAt => RuntimeIntrinsicFastShape::SliceObjectImmediateInt,
        }
    }

    #[inline]
    pub const fn expected_operands(self) -> u8 {
        self.operation().descriptor().operands
    }

    #[inline]
    pub const fn counter_name(self) -> &'static str {
        self.operation().name()
    }
}

/// Runtime-local operand acquisition plan (`RIF-D027`, `opt.bytecode.runtime-input-quickening`).
///
/// Baseline materialization always uses [`Self::Stack`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeIntrinsicInputPlan {
    Stack,
}

/// Cold, per-instruction operand plan. Kept separate from the resolved proof
/// table: identical proofs are interned and can occur at unrelated IPs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum IntrinsicProducerPlan {
    UnaryLocal(u16),
    BinaryLocalLocal(u16, u16),
    BinaryLocalConst(u16, u16),
    BinaryConstLocal(u16, u16),
}

impl IntrinsicProducerPlan {
    #[inline]
    fn local(stack: &[Value], offset: usize, slot: u16) -> Result<Value, RuntimeError> {
        offset
            .checked_add(usize::from(slot))
            .and_then(|index| stack.get(index))
            .copied()
            .ok_or_else(|| RuntimeError::Internal(format!("Local variable slot {slot} out of bounds")))
    }

    #[inline]
    fn constant(constants: &[Value], slot: u16) -> Result<Value, RuntimeError> {
        constants
            .get(usize::from(slot))
            .copied()
            .ok_or_else(|| RuntimeError::Internal("intrinsic constant out of bounds".into()))
    }

    /// Acquires the logical producer values without physically pushing them.
    /// This is the opt.bytecode.runtime-input-quickening hit-path equivalent of executing the adjacent
    /// GetLocal/Constant producers one by one.
    #[inline]
    pub(crate) fn acquire(self, stack: &[Value], stack_offset: usize, constants: &[Value]) -> Result<(Value, Option<Value>), RuntimeError> {
        let first = match self {
            Self::UnaryLocal(a) | Self::BinaryLocalLocal(a, _) | Self::BinaryLocalConst(a, _) => Self::local(stack, stack_offset, a)?,
            Self::BinaryConstLocal(a, _) => Self::constant(constants, a)?,
        };
        let second = match self {
            Self::UnaryLocal(_) => None,
            Self::BinaryLocalLocal(_, b) | Self::BinaryConstLocal(_, b) => Some(Self::local(stack, stack_offset, b)?),
            Self::BinaryLocalConst(_, b) => Some(Self::constant(constants, b)?),
        };
        Ok((first, second))
    }

    /// Reconstructs the exact logical producer stack on a guarded miss.
    #[allow(dead_code)]
    pub(crate) fn reconstruct(self, stack: &mut Vec<Value>, stack_offset: usize, constants: &[Value]) -> Result<(), RuntimeError> {
        let (first, second) = self.acquire(stack, stack_offset, constants)?;
        stack.push(first);
        if let Some(second) = second {
            stack.push(second);
        }
        Ok(())
    }

    #[inline]
    pub(crate) const fn operands(self) -> u8 {
        match self {
            Self::UnaryLocal(_) => 1,
            Self::BinaryLocalLocal(..) | Self::BinaryLocalConst(..) | Self::BinaryConstLocal(..) => 2,
        }
    }
}

/// A discovered plan, not an execution authorization. The branch consumer
/// is currently only JumpIfFalse (the live bytecode has no JumpIfTrue).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct IntrinsicTransformCandidate {
    pub head_ip: usize,
    pub intrinsic_ip: usize,
    pub site: u16,
    pub input: Option<IntrinsicProducerPlan>,
    pub miss_ip: Option<usize>,
    pub false_branch_ip: Option<usize>,
}

/// One activation-boundary representation check authorizing unchecked
/// extraction at one or more exact opt.proof.guaranteed-representation-proofs instruction sites.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RuntimeIntrinsicEntryGuard {
    pub slot: u16,
    pub shape: RuntimeIntrinsicFastShape,
}

impl Chunk {
    /// Runtime-local candidate discovery on an already-materialized chunk.
    /// No code mutation, no portable changes, no per-instruction VM overhead.
    pub(crate) fn intrinsic_transform_candidates(&self) -> Vec<IntrinsicTransformCandidate> {
        use crate::bytecode::Bytecode;
        if self.resolved_runtime_intrinsics.is_empty() {
            return Vec::new();
        }
        let cfg = self.control_flow_index();
        let barrier = |ip: usize| cfg.is_independent_entry(ip) || self.has_intrinsic_transform_metadata(ip);
        let target = |ip: usize, offset: i32| -> Option<usize> {
            let ip = i64::try_from(ip).ok()?.checked_add(1)?.checked_add(i64::from(offset))?;
            usize::try_from(ip).ok().filter(|&ip| ip < self.code.len())
        };
        let mut result = Vec::new();
        for (ip, instruction) in self.code.iter().copied().enumerate() {
            let (site, operands, miss_ip) = match instruction {
                Bytecode::TryRuntimeIntrinsic { site, operands, miss_offset } => {
                    let Some(miss) = target(ip, miss_offset) else {
                        continue;
                    };
                    (site, operands, Some(miss))
                }
                Bytecode::RuntimeIntrinsic { site, operands } => (site, operands, None),
                _ => continue,
            };
            let Some(resolved) = self.resolved_runtime_intrinsic(site) else {
                continue;
            };
            if operands != resolved.executor.expected_operands() || self.has_intrinsic_transform_metadata(ip) {
                continue;
            }
            let input = if resolved.flags.contains(RuntimeIntrinsicExecutionFlags::INPUT_QUICKENABLE) && !barrier(ip) {
                match operands {
                    1 if ip >= 1 && !self.has_intrinsic_transform_metadata(ip - 1) => match self.code[ip - 1] {
                        Bytecode::GetLocal(a) => Some(IntrinsicProducerPlan::UnaryLocal(a)),
                        _ => None,
                    },
                    2 if ip >= 2 && !barrier(ip - 1) && !self.has_intrinsic_transform_metadata(ip - 2) => match (self.code[ip - 2], self.code[ip - 1]) {
                        (Bytecode::GetLocal(a), Bytecode::GetLocal(b)) => Some(IntrinsicProducerPlan::BinaryLocalLocal(a, b)),
                        (Bytecode::GetLocal(a), Bytecode::Constant(b)) if usize::from(b) < self.constants.len() => {
                            Some(IntrinsicProducerPlan::BinaryLocalConst(a, b))
                        }
                        (Bytecode::Constant(a), Bytecode::GetLocal(b)) if usize::from(a) < self.constants.len() => {
                            Some(IntrinsicProducerPlan::BinaryConstLocal(a, b))
                        }
                        _ => None,
                    },
                    _ => None,
                }
            } else {
                None
            };
            // The runtime overlay never rewrites or removes the logical
            // JumpIfFalse. An independent predecessor may therefore still enter
            // that branch and execute it normally (notably the guarded cold
            // fallback rejoin). Branch-local semantic/provenance metadata still
            // blocks fusion because a RIF hit would physically skip that event.
            let branch_batch_safe = resolved.flags.contains(RuntimeIntrinsicExecutionFlags::BRANCH_FUSIBLE)
                && !resolved.flags.contains(RuntimeIntrinsicExecutionFlags::MAY_ALLOCATE)
                && !resolved.flags.contains(RuntimeIntrinsicExecutionFlags::MAY_RAISE)
                && !resolved.flags.contains(RuntimeIntrinsicExecutionFlags::MAY_DECLINE)
                && !resolved.flags.contains(RuntimeIntrinsicExecutionFlags::MAY_REENTER);
            let false_branch_ip = if branch_batch_safe && !self.has_intrinsic_transform_metadata(ip + 1) {
                match self.code.get(ip + 1) {
                    Some(Bytecode::JumpIfFalse(offset)) => target(ip + 1, *offset),
                    _ => None,
                }
            } else {
                None
            };
            if input.is_some() || false_branch_ip.is_some() {
                result.push(IntrinsicTransformCandidate {
                    head_ip: if input.is_some() { ip - usize::from(operands) } else { ip },
                    intrinsic_ip: ip,
                    site,
                    input,
                    miss_ip,
                    false_branch_ip,
                });
            }
        }
        result
    }

    /// Materializes per-IP runtime transform plans from validated logical
    /// bytecode. The plans are deliberately runtime-local and are discarded
    /// during artifact projection (`opt.bytecode.runtime-input-quickening`/`opt.bytecode.predicate-branch-fusion`).
    pub(crate) fn materialize_intrinsic_transform_plans(&mut self) -> Result<(), RuntimeError> {
        let plans = self.intrinsic_transform_candidates();
        if plans.is_empty() {
            self.intrinsic_transform_plans.clear();
            self.intrinsic_transform_for_ip.clear();
            return Ok(());
        }

        let mut per_ip = vec![u32::MAX; self.code.len()];
        for (index, plan) in plans.iter().enumerate() {
            let index = u32::try_from(index).map_err(|_| RuntimeError::Internal("runtime intrinsic transform plan overflow".into()))?;
            let Some(slot) = per_ip.get_mut(plan.head_ip) else {
                return Err(RuntimeError::Internal("runtime intrinsic transform head out of bounds".into()));
            };
            if *slot != u32::MAX {
                return Err(RuntimeError::Internal(format!(
                    "duplicate runtime intrinsic transform head at ip {}",
                    plan.head_ip
                )));
            }
            *slot = index;
        }
        self.intrinsic_transform_plans = plans;
        self.intrinsic_transform_for_ip = per_ip;
        Ok(())
    }

    /// Returns the runtime-only transform plan whose physical execution starts
    /// at `ip`, if materialization proved one.
    #[inline]
    pub(crate) fn intrinsic_transform_plan_at(&self, ip: usize) -> Option<IntrinsicTransformCandidate> {
        let index = *self.intrinsic_transform_for_ip.get(ip)?;
        if index == u32::MAX {
            return None;
        }
        self.intrinsic_transform_plans.get(index as usize).copied()
    }

    /// Derives the first opt.proof.guaranteed-representation-proofs zero-guard provenance slice.
    ///
    /// Eligibility is deliberately narrow and mechanically re-checkable after
    /// source removal: an unconditional unary canonical-domain intrinsic must
    /// consume the immediately preceding immutable entry-local read. Any local
    /// write, scratch insertion/removal that can shift the slot, independent
    /// entry into the intrinsic, or closure creation keeps the site on the
    /// defensive representation guard.
    /// Materializes checked-entry opt.proof.guaranteed-representation-proofs zero-guards for unary sites whose
    /// operand is an immutable entry local whose declared entry-slot domain
    /// independently matches the site's `Guaranteed(CanonicalDomain)` shape.
    pub(crate) fn materialize_runtime_intrinsic_entry_guards(&mut self, entry_slots: usize, entry_domain_evidence: &[Option<RuntimeIntrinsicFastShape>]) {
        use crate::bytecode::Bytecode;
        use telos_common::runtime_intrinsic::RuntimeRepresentationGuaranteeBasis;

        self.runtime_intrinsic_entry_guards.clear();
        self.runtime_intrinsic_unchecked_shape_for_ip.clear();
        if entry_slots == 0 || entry_domain_evidence.is_empty() || self.code.is_empty() {
            return;
        }

        // Single prepass: captured entry locals require alias-aware mutation
        // proof (keep zero-guard off when any Closure is present), and collect
        // mutated locals + minimum scratch-shift slot in O(N).
        let mut mutated_slots = std::collections::HashSet::new();
        let mut min_scratch_shift_slot: Option<u16> = None;
        for opcode in &self.code {
            match *opcode {
                Bytecode::Closure(_) => return,
                Bytecode::SetLocal(target) => {
                    mutated_slots.insert(target);
                }
                Bytecode::ReserveScratchLocal(target) | Bytecode::ReleaseScratchLocal(target) => {
                    min_scratch_shift_slot = Some(min_scratch_shift_slot.map_or(target, |prev| prev.min(target)));
                }
                _ => {}
            }
        }

        let cfg = self.control_flow_index();
        let mut per_ip = vec![None; self.code.len()];
        let mut guards = Vec::new();
        let mut seen_guards = std::collections::HashSet::new();

        for (ip, instruction) in self.code.iter().copied().enumerate() {
            let Bytecode::RuntimeIntrinsic { site, operands: 1 } = instruction else {
                continue;
            };
            if cfg.is_independent_entry(ip) || ip == 0 {
                continue;
            }
            let Some(proof) = self.executable_semantics.runtime_intrinsic_proofs.get(usize::from(site)) else {
                continue;
            };
            let RuntimeRepresentationProof::Guaranteed {
                shape,
                basis: RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
            } = proof.representation
            else {
                continue;
            };
            if !matches!(
                shape,
                RuntimeIntrinsicFastShape::Float | RuntimeIntrinsicFastShape::Bool | RuntimeIntrinsicFastShape::Char
            ) {
                continue;
            }
            let Bytecode::GetLocal(slot) = self.code[ip - 1] else {
                continue;
            };
            if usize::from(slot) >= entry_slots {
                continue;
            }
            let Some(Some(declared_shape)) = entry_domain_evidence.get(usize::from(slot)).copied() else {
                continue;
            };
            if declared_shape != shape {
                continue;
            }
            if mutated_slots.contains(&slot) || min_scratch_shift_slot.is_some_and(|min_slot| min_slot <= slot) {
                continue;
            }

            let guard = RuntimeIntrinsicEntryGuard { slot, shape };
            if seen_guards.insert((slot, shape)) {
                guards.push(guard);
            }
            per_ip[ip] = Some(shape);
        }

        if guards.is_empty() {
            return;
        }
        self.runtime_intrinsic_entry_guards = guards;
        self.runtime_intrinsic_unchecked_shape_for_ip = per_ip;
    }

    #[inline]
    pub(crate) fn runtime_intrinsic_unchecked_shape_at(&self, ip: usize) -> Option<RuntimeIntrinsicFastShape> {
        self.runtime_intrinsic_unchecked_shape_for_ip.get(ip).copied().flatten()
    }
}

/// Compact derived behavioral flags (`RIF-D035`, `RIF-D063`).
///
/// Always derived from the trusted exact execution-lane contract and validated
/// representation/coverage proof — never authored by portable artifacts.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct RuntimeIntrinsicExecutionFlags(u16);

impl RuntimeIntrinsicExecutionFlags {
    pub const GUARDED: u16 = 1 << 0;
    pub const COMPLETE_DOMAIN: u16 = 1 << 1;
    pub const MAY_ALLOCATE: u16 = 1 << 2;
    pub const MAY_RAISE: u16 = 1 << 3;
    pub const MAY_DECLINE: u16 = 1 << 4;
    pub const MAY_REENTER: u16 = 1 << 5;
    pub const BRANCH_FUSIBLE: u16 = 1 << 6;
    pub const INPUT_QUICKENABLE: u16 = 1 << 7;
    pub const MICRO_RUN_ELIGIBLE: u16 = 1 << 8;
    pub const CERTIFIED_WRAPPER: u16 = 1 << 9;

    #[inline]
    pub const fn from_lane_contract(
        representation: RuntimeRepresentationProof,
        coverage: RuntimeIntrinsicCoverage,
        contract: RuntimeIntrinsicExecutionLaneContract,
    ) -> Self {
        let mut bits = 0u16;
        if representation.is_guarded() {
            bits |= Self::GUARDED;
        }
        if matches!(coverage, RuntimeIntrinsicCoverage::CompleteSemanticDomain) {
            bits |= Self::COMPLETE_DOMAIN;
        }
        if contract.may_allocate {
            bits |= Self::MAY_ALLOCATE;
        }
        if contract.may_raise {
            bits |= Self::MAY_RAISE;
        }
        if contract.may_decline {
            bits |= Self::MAY_DECLINE;
        }
        if contract.may_reenter {
            bits |= Self::MAY_REENTER;
        }
        if contract.supports_branch_fusion {
            bits |= Self::BRANCH_FUSIBLE;
        }
        if contract.supports_input_quickening {
            bits |= Self::INPUT_QUICKENABLE;
        }
        if contract.supports_micro_run {
            bits |= Self::MICRO_RUN_ELIGIBLE;
        }
        Self(bits)
    }

    #[inline]
    pub const fn bits(self) -> u16 {
        self.0
    }

    #[inline]
    pub const fn contains(self, flag: u16) -> bool {
        (self.0 & flag) != 0
    }

    #[inline]
    pub const fn is_guarded(self) -> bool {
        self.contains(Self::GUARDED)
    }

    #[inline]
    pub const fn is_complete_domain(self) -> bool {
        self.contains(Self::COMPLETE_DOMAIN)
    }

    #[inline]
    pub const fn may_allocate(self) -> bool {
        self.contains(Self::MAY_ALLOCATE)
    }

    #[inline]
    pub const fn is_certified_wrapper(self) -> bool {
        self.contains(Self::CERTIFIED_WRAPPER)
    }
}

/// Compact hot-path execution entry materialized from an admitted
/// [`ExecutableRuntimeIntrinsicProof`] (`RIF-D011`).
///
/// Deliberately excludes `CallableId`, `PrimitiveKey`, selector strings,
/// source spans, and diagnostic metadata.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ResolvedRuntimeIntrinsic {
    pub executor: RuntimeIntrinsicExecutor,
    pub input_plan: RuntimeIntrinsicInputPlan,
    pub flags: RuntimeIntrinsicExecutionFlags,
}

/// Outcome of one runtime-intrinsic execution attempt.
///
/// Canonical kernel errors (numeric limits, allocation failures, etc.) return
/// `Err(...)` rather than `Miss`; overflow promotion returns `Ok(Hit(...))`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RuntimeIntrinsicOutcome {
    Hit(Value),
    SlowHit(Value),
    Miss,
}

/// Host-Boolean outcome used only by opt.bytecode.predicate-branch-fusion fused predicate consumers.
/// Keeping this separate prevents the fused path from constructing a Telos
/// `Value::bool` merely to decode it again for `JumpIfFalse`.
#[derive(Clone, Copy, Debug, PartialEq)]
enum RuntimeIntrinsicPredicateOutcome {
    Hit(bool),
    SlowHit(bool),
    Miss,
}

/// Resolves one validated [`ExecutableRuntimeIntrinsicProof`] into its compact
/// hot [`ResolvedRuntimeIntrinsic`] using the trusted canonical registry and
/// exact execution-lane contract.
pub(crate) fn resolve_runtime_intrinsic(proof: &ExecutableRuntimeIntrinsicProof) -> Result<ResolvedRuntimeIntrinsic, RuntimeError> {
    let registry = telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry::canonical();
    let binding = match proof.authority {
        telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::ExactCallable => registry
            .binding_for_callable(&proof.callable)
            .ok_or_else(|| RuntimeError::Internal(format!("runtime intrinsic proof references unregistered callable {:?}", proof.callable)))?,
        telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::CertifiedWrapper => {
            if !proof.representation.is_guarded() {
                return Err(RuntimeError::Internal("certified-wrapper runtime intrinsic proof must remain guarded".into()));
            }
            let cert = proof
                .wrapper_certificate
                .as_ref()
                .ok_or_else(|| RuntimeError::Internal("certified-wrapper runtime intrinsic proof is missing its wrapper certificate".into()))?;
            let cert_wrapper = crate::artifact::semantic_materialize::materialize_runtime_intrinsic_callable(&cert.callable)
                .map_err(|e| RuntimeError::Internal(e.to_string()))?;
            if cert_wrapper != proof.callable {
                return Err(RuntimeError::Internal(
                    "certified-wrapper runtime intrinsic proof callable disagrees with certificate".into(),
                ));
            }
            let delegated = crate::artifact::semantic_materialize::materialize_runtime_intrinsic_callable(&cert.delegated_callable)
                .map_err(|e| RuntimeError::Internal(e.to_string()))?;
            registry.binding_for_callable(&delegated).ok_or_else(|| {
                RuntimeError::Internal(format!(
                    "certified-wrapper runtime intrinsic proof delegated callable {:?} is unregistered",
                    delegated
                ))
            })?
        }
    };
    if binding.operation != proof.operation {
        return Err(RuntimeError::Internal(format!(
            "runtime intrinsic proof operation {:?} disagrees with canonical binding {:?}",
            proof.operation, binding.operation
        )));
    }
    if binding.native_key != proof.native_key {
        return Err(RuntimeError::Internal(format!(
            "runtime intrinsic proof native key {:?} disagrees with canonical binding {:?}",
            proof.native_key, binding.native_key
        )));
    }
    let shape = proof.representation.shape();
    if let RuntimeRepresentationProof::Guaranteed {
        shape: guaranteed_shape,
        basis: telos_common::runtime_intrinsic::RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
    } = proof.representation
    {
        if !binding.proves_canonical_domain(guaranteed_shape) {
            return Err(RuntimeError::Internal(format!(
                "runtime intrinsic proof claims CanonicalDomain guarantee for {:?}, but binding domain is {:?}",
                guaranteed_shape, binding.domain_representation
            )));
        }
    }
    let contract = registry.execution_lane_contract(binding, shape, proof.coverage).ok_or_else(|| {
        RuntimeError::Internal(format!(
            "runtime intrinsic proof has no trusted execution-lane contract for ({:?}, {:?}, {:?})",
            proof.operation, shape, proof.coverage
        ))
    })?;
    let executor = match (proof.operation, shape, proof.coverage) {
        (
            RuntimeIntrinsicOperation::NumberMul,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain,
        ) => RuntimeIntrinsicExecutor::IntMulI64,
        (
            RuntimeIntrinsicOperation::NumberAdd,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain,
        ) => RuntimeIntrinsicExecutor::IntAddI64,
        (
            RuntimeIntrinsicOperation::NumberSub,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain,
        ) => RuntimeIntrinsicExecutor::IntSubI64,
        (
            RuntimeIntrinsicOperation::NumberLess,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain,
        ) => RuntimeIntrinsicExecutor::IntLessI64,
        (
            RuntimeIntrinsicOperation::NumberLessEqual,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain,
        ) => RuntimeIntrinsicExecutor::IntLessEqualI64,
        (
            RuntimeIntrinsicOperation::NumberGreater,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain,
        ) => RuntimeIntrinsicExecutor::IntGreaterI64,
        (
            RuntimeIntrinsicOperation::NumberGreaterEqual,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain,
        ) => RuntimeIntrinsicExecutor::IntGreaterEqualI64,
        (
            RuntimeIntrinsicOperation::NumberCompare,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain,
        ) => RuntimeIntrinsicExecutor::IntCompareI64,
        (RuntimeIntrinsicOperation::NumberMul, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatMul
        }
        (RuntimeIntrinsicOperation::NumberAdd, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatAdd
        }
        (RuntimeIntrinsicOperation::NumberSub, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatSub
        }
        (RuntimeIntrinsicOperation::NumberLess, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatLess
        }
        (RuntimeIntrinsicOperation::NumberLessEqual, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatLessEqual
        }
        (RuntimeIntrinsicOperation::NumberGreater, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatGreater
        }
        (RuntimeIntrinsicOperation::NumberGreaterEqual, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatGreaterEqual
        }
        (RuntimeIntrinsicOperation::NumberCompare, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatCompare
        }
        (RuntimeIntrinsicOperation::FloatIsFinite, RuntimeIntrinsicFastShape::Float, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatIsFinite
        }
        (RuntimeIntrinsicOperation::FloatIsNaN, RuntimeIntrinsicFastShape::Float, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatIsNaN
        }
        (RuntimeIntrinsicOperation::FloatIsInfinite, RuntimeIntrinsicFastShape::Float, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::FloatIsInfinite
        }
        (RuntimeIntrinsicOperation::FloatAbs, RuntimeIntrinsicFastShape::Float, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatAbs,
        (RuntimeIntrinsicOperation::BoolNot, RuntimeIntrinsicFastShape::Bool, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::BoolNot,
        (RuntimeIntrinsicOperation::CharCodePoint, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharCodePoint
        }
        (RuntimeIntrinsicOperation::CharUtf8Length, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharUtf8Length
        }
        (RuntimeIntrinsicOperation::CharIsAscii, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsAscii
        }
        (RuntimeIntrinsicOperation::CharIsAsciiDigit, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsAsciiDigit
        }
        (RuntimeIntrinsicOperation::CharIsAsciiAlphabetic, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsAsciiAlphabetic
        }
        (RuntimeIntrinsicOperation::CharIsAsciiLowercase, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsAsciiLowercase
        }
        (RuntimeIntrinsicOperation::CharIsAsciiUppercase, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsAsciiUppercase
        }
        (RuntimeIntrinsicOperation::CharIsAsciiAlphanumeric, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsAsciiAlphanumeric
        }
        (RuntimeIntrinsicOperation::CharIsAsciiHexDigit, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsAsciiHexDigit
        }
        (RuntimeIntrinsicOperation::CharIsWhitespace, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsWhitespace
        }
        (RuntimeIntrinsicOperation::CharIsControl, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::CharIsControl
        }
        (RuntimeIntrinsicOperation::CharHash, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharHash,
        (RuntimeIntrinsicOperation::NumberFloorDiv, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::IntFloorDivI64
        }
        (RuntimeIntrinsicOperation::NumberMod, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::IntModI64
        }
        (RuntimeIntrinsicOperation::OptionIsSome, RuntimeIntrinsicFastShape::OptionCarrier, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::OptionIsSome
        }
        (RuntimeIntrinsicOperation::OptionIsNone, RuntimeIntrinsicFastShape::OptionCarrier, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::OptionIsNone
        }
        (RuntimeIntrinsicOperation::StringByteCount, RuntimeIntrinsicFastShape::StringObject, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::StringByteCount
        }
        (RuntimeIntrinsicOperation::StringHash, RuntimeIntrinsicFastShape::StringObject, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::StringHash
        }
        (RuntimeIntrinsicOperation::StringByteAt, RuntimeIntrinsicFastShape::StringObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::StringByteAt
        }
        (RuntimeIntrinsicOperation::StringIsCharBoundary, RuntimeIntrinsicFastShape::StringObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::StringIsCharBoundary
        }
        (RuntimeIntrinsicOperation::StringRawEquals, RuntimeIntrinsicFastShape::StringObjectStringObject, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::StringRawEquals
        }
        (RuntimeIntrinsicOperation::ListLength, RuntimeIntrinsicFastShape::ListObject, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::ListLength
        }
        (RuntimeIntrinsicOperation::ArrayLength, RuntimeIntrinsicFastShape::ArrayObject, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::ArrayLength
        }
        (RuntimeIntrinsicOperation::VectorLength, RuntimeIntrinsicFastShape::VectorObject, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::VectorLength
        }
        (RuntimeIntrinsicOperation::SliceLength, RuntimeIntrinsicFastShape::SliceObject, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::SliceLength
        }
        (RuntimeIntrinsicOperation::TupleSize, RuntimeIntrinsicFastShape::TupleValue, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::TupleSize
        }
        (RuntimeIntrinsicOperation::TuplePositionalSize, RuntimeIntrinsicFastShape::TupleValue, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::TuplePositionalSize
        }
        (RuntimeIntrinsicOperation::TupleLabeledSize, RuntimeIntrinsicFastShape::TupleValue, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::TupleLabeledSize
        }
        (RuntimeIntrinsicOperation::TupleLabelAt, RuntimeIntrinsicFastShape::TupleValueImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::TupleLabelAt
        }
        (RuntimeIntrinsicOperation::BytesSize, RuntimeIntrinsicFastShape::BytesObject, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::BytesSize
        }
        (RuntimeIntrinsicOperation::BytesRawAt, RuntimeIntrinsicFastShape::BytesObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::BytesRawAt
        }
        (RuntimeIntrinsicOperation::ListRawAt, RuntimeIntrinsicFastShape::ListObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::ListRawAt
        }
        (RuntimeIntrinsicOperation::ArrayRawAt, RuntimeIntrinsicFastShape::ArrayObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::ArrayRawAt
        }
        (RuntimeIntrinsicOperation::VectorRawAt, RuntimeIntrinsicFastShape::VectorObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::VectorRawAt
        }
        (RuntimeIntrinsicOperation::SliceRawAt, RuntimeIntrinsicFastShape::SliceObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::SliceRawAt
        }
        (RuntimeIntrinsicOperation::TupleAt, RuntimeIntrinsicFastShape::TupleValueImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => {
            RuntimeIntrinsicExecutor::TupleAt
        }
        _ => {
            return Err(RuntimeError::Internal(format!(
                "no runtime intrinsic executor implemented for ({:?}, {:?}, {:?})",
                proof.operation, shape, proof.coverage
            )));
        }
    };
    let mut flags = RuntimeIntrinsicExecutionFlags::from_lane_contract(proof.representation, proof.coverage, contract);
    if matches!(
        proof.authority,
        telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::CertifiedWrapper
    ) {
        flags = RuntimeIntrinsicExecutionFlags(flags.bits() | RuntimeIntrinsicExecutionFlags::CERTIFIED_WRAPPER);
    }
    Ok(ResolvedRuntimeIntrinsic {
        executor,
        input_plan: RuntimeIntrinsicInputPlan::Stack,
        flags,
    })
}

impl VM {
    /// Checks the physical carrier requirements that authorize opt.proof.guaranteed-representation-proofs
    /// zero-guard extraction for this activation. The compiler/loader only
    /// publishes these checks for immutable entry-local producers, so one
    /// successful activation check remains valid for the frame lifetime.
    pub(crate) fn validate_runtime_intrinsic_entry_guards(&mut self, frame: &crate::frame::CallFrame) -> PhResult<()> {
        let closure = self.heap.closure(frame.closure);
        let guard_count = closure.callable.chunk.runtime_intrinsic_entry_guards.len();
        if guard_count == 0 {
            return Ok(());
        }
        #[cfg(feature = "runtime-counters")]
        {
            let authorized = closure.callable.chunk.runtime_intrinsic_unchecked_site_count() as u64;
            self.runtime_counters.runtime_intrinsic.record_rif_entry_guard_authorized_sites(authorized);
        }
        for guard_index in 0..guard_count {
            let guard = self.heap.closure(frame.closure).callable.chunk.runtime_intrinsic_entry_guards[guard_index];
            #[cfg(feature = "runtime-counters")]
            self.runtime_counters.runtime_intrinsic.record_rif_entry_guard_check();
            let index = frame
                .stack_offset
                .checked_add(usize::from(guard.slot))
                .ok_or_else(|| RuntimeError::Internal("runtime intrinsic entry-guard slot overflow".into()))?;
            let value = self
                .stack
                .get(index)
                .copied()
                .ok_or_else(|| RuntimeError::Internal(format!("runtime intrinsic entry-guard slot {} is absent", guard.slot)))?;
            let (ok, expected) = match guard.shape {
                RuntimeIntrinsicFastShape::Float => (value.as_raw_float().is_some(), "Float"),
                RuntimeIntrinsicFastShape::Bool => (value.as_raw_bool().is_some(), "Bool"),
                RuntimeIntrinsicFastShape::Char => (value.as_raw_char().is_some(), "Char"),
                _ => {
                    return Err(RuntimeError::Internal(format!(
                        "unsupported opt.proof.guaranteed-representation-proofs entry-guard shape {:?}",
                        guard.shape
                    ))
                    .into());
                }
            };
            if !ok {
                #[cfg(feature = "runtime-counters")]
                self.runtime_counters.runtime_intrinsic.record_rif_entry_guard_failure();
                return Err(RuntimeError::Type {
                    expected,
                    found: value.type_name(),
                }
                .into());
            }
        }
        Ok(())
    }

    /// Shared RTO-008 legality contract for physically retiring multiple
    /// nonallocating/nonreentrant logical bytecodes under one dispatch service
    /// boundary (`opt.bytecode.runtime-input-quickening`/`opt.bytecode.predicate-branch-fusion`).
    ///
    /// The current contract is deliberately narrow: the normal dispatch-loop
    /// safepoint has just run, and batching is legal only when nothing requires
    /// another exact per-opcode service point inside the short run. Active host
    /// execution control, GC stress, a pending collection, reactor activity,
    /// and per-opcode tracing/histogram modes therefore all deny batching.
    #[inline]
    pub(crate) fn intrinsic_batching_allowed(&self) -> bool {
        if cfg!(feature = "vm-trace") || cfg!(feature = "opcode-histogram") {
            return false;
        }
        self.execution_control.is_none() && !self.heap.gc_pending() && !self.heap.gc_stress_enabled() && !self.reactor.has_pending_progress()
    }

    /// Executes one materialized opt.bytecode.runtime-input-quickening/opt.bytecode.predicate-branch-fusion runtime transform.
    ///
    /// opt.bytecode.runtime-input-quickening may acquire adjacent local/constant producers directly. opt.bytecode.predicate-branch-fusion
    /// may additionally consume an adjacent JumpIfFalse without publishing
    /// the predicate result to the Telos operand stack. Guarded misses always
    /// preserve the exact logical stack expected by the existing cold fallback.
    #[inline(never)]
    pub(crate) fn execute_intrinsic_transform(&mut self, chunk: &Chunk, plan: IntrinsicTransformCandidate, stack_offset: usize) -> PhResult<Option<usize>> {
        crate::vm_counter!(self, frame.transform_heads);
        if !self.intrinsic_batching_allowed() {
            #[cfg(feature = "runtime-counters")]
            {
                let counts = &mut self.runtime_counters.frame;
                if cfg!(any(feature = "vm-trace", feature = "opcode-histogram")) {
                    counts.denied_observer += 1;
                } else if self.execution_control.is_some() {
                    counts.denied_controller += 1;
                } else if self.heap.gc_pending() || self.heap.gc_stress_enabled() {
                    counts.denied_gc += 1;
                } else {
                    counts.denied_reactor += 1;
                }
            }
            return Ok(None);
        }
        if plan.input.is_none() && plan.false_branch_ip.is_none() {
            return Ok(None);
        }

        let resolved = chunk
            .resolved_runtime_intrinsic(plan.site)
            .ok_or_else(|| RuntimeError::Internal(format!("runtime intrinsic transform site {} out of bounds", plan.site)))?;
        if resolved.flags.contains(RuntimeIntrinsicExecutionFlags::MAY_REENTER) {
            return Ok(None);
        }

        let operands = resolved.executor.expected_operands();
        let acquired_directly = plan.input.is_some();
        let (first, second) = if let Some(input) = plan.input {
            if input.operands() != operands {
                return Err(RuntimeError::Internal(format!(
                    "runtime intrinsic transform operand count {} mismatches executor {:?}",
                    input.operands(),
                    resolved.executor
                ))
                .into());
            }
            input.acquire(&self.stack, stack_offset, &chunk.constants)?
        } else {
            let arity = usize::from(operands);
            let len = self.stack.len();
            if len < arity || arity == 0 || arity > 2 {
                return Err(RuntimeError::Internal("runtime intrinsic transform stack underflow or invalid arity".into()).into());
            }
            (self.stack[len - arity], (arity == 2).then(|| self.stack[len - 1]))
        };

        #[cfg(feature = "runtime-counters")]
        {
            let op_name = resolved.executor.counter_name();
            self.runtime_counters.runtime_intrinsic.record_attempt(op_name);
            if acquired_directly {
                self.runtime_counters.runtime_intrinsic.record_quickened_site(op_name);
            }
        }

        if resolved.flags.is_certified_wrapper() && !self.wrapper_elision_is_legal() {
            let Some(miss_ip) = plan.miss_ip else {
                return Err(RuntimeError::Internal("unconditional certified-wrapper transform has no fallback".into()).into());
            };
            if acquired_directly {
                self.stack.push(first);
                if let Some(second) = second {
                    self.stack.push(second);
                }
            }
            #[cfg(feature = "runtime-counters")]
            {
                let op_name = resolved.executor.counter_name();
                self.runtime_counters.runtime_intrinsic.record_wrapper_policy_denial(op_name);
                self.runtime_counters.runtime_intrinsic.record_generic_fallback(op_name);
            }
            return Ok(Some(miss_ip));
        }

        // Ordinary dispatch pre-increments frame.ip before executing an
        // opcode, and traceback/source attribution therefore reads ip - 1.
        // Publish the intrinsic's logical post-fetch IP before its semantic
        // kernel can raise so a quickened error is blamed on the intrinsic
        // call site rather than the first skipped producer.
        let logical_after_intrinsic = plan
            .intrinsic_ip
            .checked_add(1)
            .ok_or_else(|| RuntimeError::Internal("runtime intrinsic IP overflow".into()))?;
        let frame = self
            .frames
            .last_mut()
            .ok_or_else(|| RuntimeError::Internal("runtime intrinsic transform without active frame".into()))?;
        frame.ip = logical_after_intrinsic;

        let unchecked_shape = chunk.runtime_intrinsic_unchecked_shape_at(plan.intrinsic_ip);
        #[cfg(feature = "runtime-counters")]
        if unchecked_shape.is_some() {
            self.runtime_counters
                .runtime_intrinsic
                .record_guaranteed_guard_elision(resolved.executor.counter_name());
        }

        if let Some(false_target) = plan.false_branch_ip {
            if !resolved.flags.contains(RuntimeIntrinsicExecutionFlags::BRANCH_FUSIBLE) {
                return Err(RuntimeError::Internal(format!(
                    "runtime intrinsic transform {:?} carries an unauthorized branch fusion",
                    resolved.executor
                ))
                .into());
            }
            let predicate_outcome = if let Some(shape) = unchecked_shape {
                RuntimeIntrinsicPredicateOutcome::Hit(self.execute_guaranteed_predicate_unchecked(resolved.executor, shape, first)?)
            } else {
                self.execute_resolved_predicate_intrinsic(resolved, first, second)?
            };
            match predicate_outcome {
                RuntimeIntrinsicPredicateOutcome::Hit(predicate) | RuntimeIntrinsicPredicateOutcome::SlowHit(predicate) => {
                    if plan.miss_ip.is_none() && matches!(predicate_outcome, RuntimeIntrinsicPredicateOutcome::SlowHit(_)) {
                        return Err(RuntimeError::Internal(format!(
                            "unconditional runtime intrinsic transform {:?} entered a semantic slow lane",
                            resolved.executor
                        ))
                        .into());
                    }
                    #[cfg(feature = "runtime-counters")]
                    {
                        let op_name = resolved.executor.counter_name();
                        if matches!(predicate_outcome, RuntimeIntrinsicPredicateOutcome::SlowHit(_)) {
                            self.runtime_counters.runtime_intrinsic.record_slow_lane_hit(op_name);
                        } else {
                            self.runtime_counters.runtime_intrinsic.record_fast_hit(op_name);
                        }
                        self.runtime_counters.runtime_intrinsic.record_branch_fusion(op_name);
                    }
                    if !acquired_directly {
                        let len = self.stack.len();
                        self.stack.truncate(len - usize::from(operands));
                    }
                    let fallthrough = plan
                        .intrinsic_ip
                        .checked_add(2)
                        .ok_or_else(|| RuntimeError::Internal("runtime intrinsic fused branch IP overflow".into()))?;
                    return Ok(Some(if predicate { fallthrough } else { false_target }));
                }
                RuntimeIntrinsicPredicateOutcome::Miss => {
                    let Some(miss_ip) = plan.miss_ip else {
                        return Err(RuntimeError::Internal(format!(
                            "unconditional runtime intrinsic transform {:?} encountered invalid runtime representation",
                            resolved.executor
                        ))
                        .into());
                    };
                    if acquired_directly {
                        self.stack.push(first);
                        if let Some(second) = second {
                            self.stack.push(second);
                        }
                    }
                    #[cfg(feature = "runtime-counters")]
                    {
                        let op_name = resolved.executor.counter_name();
                        self.runtime_counters.runtime_intrinsic.record_representation_miss(op_name);
                        self.runtime_counters.runtime_intrinsic.record_generic_fallback(op_name);
                    }
                    return Ok(Some(miss_ip));
                }
            }
        }

        let outcome = if let Some(shape) = unchecked_shape {
            RuntimeIntrinsicOutcome::Hit(self.execute_guaranteed_unary_value_unchecked(resolved.executor, shape, first)?)
        } else {
            self.execute_resolved_value_intrinsic(resolved, first, second)?
        };
        match outcome {
            RuntimeIntrinsicOutcome::Hit(result) | RuntimeIntrinsicOutcome::SlowHit(result) => {
                if plan.miss_ip.is_none() && matches!(outcome, RuntimeIntrinsicOutcome::SlowHit(_)) {
                    return Err(RuntimeError::Internal(format!(
                        "unconditional runtime intrinsic transform {:?} entered a semantic slow lane",
                        resolved.executor
                    ))
                    .into());
                }

                #[cfg(feature = "runtime-counters")]
                {
                    let op_name = resolved.executor.counter_name();
                    if matches!(outcome, RuntimeIntrinsicOutcome::SlowHit(_)) {
                        self.runtime_counters.runtime_intrinsic.record_slow_lane_hit(op_name);
                    } else {
                        self.runtime_counters.runtime_intrinsic.record_fast_hit(op_name);
                    }
                    if resolved.flags.is_certified_wrapper() {
                        self.runtime_counters.runtime_intrinsic.record_wrapper_elision(op_name);
                    }
                    if resolved.flags.may_allocate() && result.is_obj() {
                        if matches!(outcome, RuntimeIntrinsicOutcome::Hit(_)) {
                            self.runtime_counters.runtime_intrinsic.record_overflow_promotion(op_name);
                        }
                        self.runtime_counters.runtime_intrinsic.record_allocation(op_name);
                    }
                }

                debug_assert!(acquired_directly, "non-branch transform must own direct producers");
                self.stack.push(result);
                Ok(Some(plan.intrinsic_ip + 1))
            }
            RuntimeIntrinsicOutcome::Miss => {
                let Some(miss_ip) = plan.miss_ip else {
                    return Err(RuntimeError::Internal(format!(
                        "unconditional runtime intrinsic transform {:?} encountered invalid runtime representation",
                        resolved.executor
                    ))
                    .into());
                };
                if acquired_directly {
                    self.stack.push(first);
                    if let Some(second) = second {
                        self.stack.push(second);
                    }
                }
                #[cfg(feature = "runtime-counters")]
                {
                    let op_name = resolved.executor.counter_name();
                    self.runtime_counters.runtime_intrinsic.record_representation_miss(op_name);
                    self.runtime_counters.runtime_intrinsic.record_generic_fallback(op_name);
                }
                Ok(Some(miss_ip))
            }
        }
    }

    /// Conservative wrapper-elision legality policy (`opt.runtime.source-wrapper-intrinsics`).
    ///
    /// Eliding a certified forwarding wrapper removes its source frame and
    /// instruction-level execution-control safepoints. Deny elision whenever
    /// cooperative execution control (step budget, allocation budget, deadline,
    /// or cancellation) is active so ordinary wrapper boundaries remain exact.
    #[inline]
    pub(crate) fn wrapper_elision_is_legal(&self) -> bool {
        self.execution_control.is_none()
    }

    /// Out-of-line handler for [`Bytecode::TryRuntimeIntrinsic`].
    ///
    /// Keeps the main `run_until_inner` match arm microscopic (`RIF-D013`).
    #[inline(never)]
    pub(crate) fn execute_try_runtime_intrinsic(&mut self, chunk: &Chunk, site: u16, operands: u8, miss_offset: i32) -> PhResult<()> {
        let resolved = chunk.resolved_runtime_intrinsic(site).ok_or_else(|| {
            RuntimeError::Internal(format!(
                "TryRuntimeIntrinsic site index {site} out of bounds (len {})",
                chunk.resolved_runtime_intrinsics.len()
            ))
        })?;
        if operands != resolved.executor.expected_operands() {
            return Err(RuntimeError::Internal(format!(
                "TryRuntimeIntrinsic operand count {operands} mismatches executor {:?} (expected {})",
                resolved.executor,
                resolved.executor.expected_operands()
            ))
            .into());
        }
        #[cfg(feature = "runtime-counters")]
        self.runtime_counters.runtime_intrinsic.record_attempt(resolved.executor.counter_name());

        if resolved.flags.is_certified_wrapper() && !self.wrapper_elision_is_legal() {
            #[cfg(feature = "runtime-counters")]
            {
                let op_name = resolved.executor.counter_name();
                self.runtime_counters.runtime_intrinsic.record_wrapper_policy_denial(op_name);
                self.runtime_counters.runtime_intrinsic.record_generic_fallback(op_name);
            }
            self.apply_jump_offset(miss_offset);
            return Ok(());
        }

        let outcome = self.execute_resolved_stack_intrinsic(resolved, operands)?;
        match outcome {
            RuntimeIntrinsicOutcome::Hit(result) | RuntimeIntrinsicOutcome::SlowHit(result) => {
                let len = self.stack.len();
                let arity = usize::from(operands);
                self.stack[len - arity] = result;
                self.stack.truncate(len - arity + 1);
                #[cfg(feature = "runtime-counters")]
                {
                    let op_name = resolved.executor.counter_name();
                    if matches!(outcome, RuntimeIntrinsicOutcome::SlowHit(_)) {
                        self.runtime_counters.runtime_intrinsic.record_slow_lane_hit(op_name);
                    } else {
                        self.runtime_counters.runtime_intrinsic.record_fast_hit(op_name);
                    }
                    if resolved.flags.is_certified_wrapper() {
                        self.runtime_counters.runtime_intrinsic.record_wrapper_elision(op_name);
                    }
                    if resolved.flags.may_allocate() && result.is_obj() {
                        if matches!(outcome, RuntimeIntrinsicOutcome::Hit(_)) {
                            self.runtime_counters.runtime_intrinsic.record_overflow_promotion(op_name);
                        }
                        self.runtime_counters.runtime_intrinsic.record_allocation(op_name);
                    }
                }
            }
            RuntimeIntrinsicOutcome::Miss => {
                #[cfg(feature = "runtime-counters")]
                {
                    let op_name = resolved.executor.counter_name();
                    self.runtime_counters.runtime_intrinsic.record_representation_miss(op_name);
                    self.runtime_counters.runtime_intrinsic.record_generic_fallback(op_name);
                }
                self.apply_jump_offset(miss_offset);
            }
        }
        Ok(())
    }

    /// Checked helper for unconditional `Bytecode::RuntimeIntrinsic`.
    ///
    /// Direct unit tests and any caller without exact instruction provenance
    /// always retain the defensive physical representation check.
    #[inline(never)]
    #[allow(dead_code)]
    pub(crate) fn execute_runtime_intrinsic(&mut self, chunk: &Chunk, site: u16, operands: u8) -> PhResult<()> {
        self.execute_runtime_intrinsic_with_provenance(chunk, None, site, operands)
    }

    /// Dispatch-loop entry for unconditional runtime intrinsics. The exact
    /// instruction IP is required before opt.proof.guaranteed-representation-proofs may consume an activation-
    /// checked entry-local proof and elide the per-hit carrier guard.
    #[inline(never)]
    pub(crate) fn execute_runtime_intrinsic_at(&mut self, chunk: &Chunk, instruction_ip: usize, site: u16, operands: u8) -> PhResult<()> {
        let unchecked_shape = chunk.runtime_intrinsic_unchecked_shape_at(instruction_ip);
        self.execute_runtime_intrinsic_with_provenance(chunk, unchecked_shape, site, operands)
    }

    fn execute_runtime_intrinsic_with_provenance(
        &mut self,
        chunk: &Chunk,
        unchecked_shape: Option<RuntimeIntrinsicFastShape>,
        site: u16,
        operands: u8,
    ) -> PhResult<()> {
        let resolved = chunk.resolved_runtime_intrinsic(site).ok_or_else(|| {
            RuntimeError::Internal(format!(
                "RuntimeIntrinsic site index {site} out of bounds (len {})",
                chunk.resolved_runtime_intrinsics.len()
            ))
        })?;
        if resolved.flags.is_guarded() || resolved.flags.is_certified_wrapper() {
            return Err(RuntimeError::Internal(format!(
                "unconditional RuntimeIntrinsic site {site} references guarded or wrapper-elision executor {:?}",
                resolved.executor
            ))
            .into());
        }
        if operands != resolved.executor.expected_operands() {
            return Err(RuntimeError::Internal(format!(
                "RuntimeIntrinsic operand count {operands} mismatches executor {:?} (expected {})",
                resolved.executor,
                resolved.executor.expected_operands()
            ))
            .into());
        }
        #[cfg(feature = "runtime-counters")]
        self.runtime_counters.runtime_intrinsic.record_attempt(resolved.executor.counter_name());

        let outcome = if let Some(shape) = unchecked_shape {
            #[cfg(feature = "runtime-counters")]
            self.runtime_counters
                .runtime_intrinsic
                .record_guaranteed_guard_elision(resolved.executor.counter_name());
            RuntimeIntrinsicOutcome::Hit(self.execute_guaranteed_unary_unchecked(resolved, operands, shape)?)
        } else {
            self.execute_resolved_stack_intrinsic(resolved, operands)?
        };
        match outcome {
            RuntimeIntrinsicOutcome::Hit(result) => {
                let len = self.stack.len();
                let arity = usize::from(operands);
                self.stack[len - arity] = result;
                self.stack.truncate(len - arity + 1);
                #[cfg(feature = "runtime-counters")]
                self.runtime_counters.runtime_intrinsic.record_fast_hit(resolved.executor.counter_name());
                Ok(())
            }
            RuntimeIntrinsicOutcome::Miss | RuntimeIntrinsicOutcome::SlowHit(_) => Err(RuntimeError::Internal(format!(
                "unconditional RuntimeIntrinsic site {site} ({:?}) encountered invalid runtime representation",
                resolved.executor
            ))
            .into()),
        }
    }

    #[inline]
    fn execute_guaranteed_unary_unchecked(&mut self, resolved: ResolvedRuntimeIntrinsic, operands: u8, shape: RuntimeIntrinsicFastShape) -> PhResult<Value> {
        if operands != 1 || resolved.executor.fast_shape() != shape {
            return Err(RuntimeError::Internal(format!(
                "opt.proof.guaranteed-representation-proofs unchecked site shape {:?}/arity {operands} disagrees with executor {:?}",
                shape, resolved.executor
            ))
            .into());
        }
        let value = *self
            .stack
            .last()
            .ok_or_else(|| RuntimeError::Internal("opt.proof.guaranteed-representation-proofs unchecked runtime intrinsic stack underflow".into()))?;
        self.execute_guaranteed_unary_value_unchecked(resolved.executor, shape, value)
    }

    #[inline]
    fn execute_guaranteed_unary_value_unchecked(
        &mut self,
        executor: RuntimeIntrinsicExecutor,
        shape: RuntimeIntrinsicFastShape,
        value: Value,
    ) -> PhResult<Value> {
        let result = match shape {
            RuntimeIntrinsicFastShape::Float => {
                let value = value.as_raw_float_unchecked();
                match executor {
                    RuntimeIntrinsicExecutor::FloatIsFinite => Value::bool(value.is_finite()),
                    RuntimeIntrinsicExecutor::FloatIsNaN => Value::bool(value.is_nan()),
                    RuntimeIntrinsicExecutor::FloatIsInfinite => Value::bool(value.is_infinite()),
                    RuntimeIntrinsicExecutor::FloatAbs => crate::primitive::float::float_abs_kernel(value),
                    _ => {
                        return Err(RuntimeError::Internal(format!(
                            "opt.proof.guaranteed-representation-proofs Float entry proof attached to non-unary-Float executor {executor:?}"
                        ))
                        .into());
                    }
                }
            }
            RuntimeIntrinsicFastShape::Bool => {
                let value = value.as_raw_bool_unchecked();
                match executor {
                    RuntimeIntrinsicExecutor::BoolNot => Value::bool(!value),
                    _ => {
                        return Err(RuntimeError::Internal(format!(
                            "opt.proof.guaranteed-representation-proofs Bool entry proof attached to non-Bool executor {executor:?}"
                        ))
                        .into());
                    }
                }
            }
            RuntimeIntrinsicFastShape::Char => {
                let value = value.as_raw_char_unchecked();
                match executor {
                    RuntimeIntrinsicExecutor::CharCodePoint => Value::int(value as u32 as i64),
                    RuntimeIntrinsicExecutor::CharUtf8Length => Value::int(value.len_utf8() as i64),
                    RuntimeIntrinsicExecutor::CharIsAscii => Value::bool(value.is_ascii()),
                    RuntimeIntrinsicExecutor::CharIsAsciiDigit => Value::bool(value.is_ascii_digit()),
                    RuntimeIntrinsicExecutor::CharIsAsciiAlphabetic => Value::bool(value.is_ascii_alphabetic()),
                    RuntimeIntrinsicExecutor::CharIsAsciiLowercase => Value::bool(value.is_ascii_lowercase()),
                    RuntimeIntrinsicExecutor::CharIsAsciiUppercase => Value::bool(value.is_ascii_uppercase()),
                    RuntimeIntrinsicExecutor::CharIsAsciiAlphanumeric => Value::bool(value.is_ascii_alphanumeric()),
                    RuntimeIntrinsicExecutor::CharIsAsciiHexDigit => Value::bool(value.is_ascii_hexdigit()),
                    RuntimeIntrinsicExecutor::CharIsWhitespace => Value::bool(value.is_whitespace()),
                    RuntimeIntrinsicExecutor::CharIsControl => Value::bool(value.is_control()),
                    RuntimeIntrinsicExecutor::CharHash => Value::int(value as u32 as i64),
                    _ => {
                        return Err(RuntimeError::Internal(format!(
                            "opt.proof.guaranteed-representation-proofs Char entry proof attached to non-Char executor {executor:?}"
                        ))
                        .into());
                    }
                }
            }
            _ => {
                return Err(RuntimeError::Internal(format!(
                    "opt.proof.guaranteed-representation-proofs unchecked extraction does not support shape {shape:?}"
                ))
                .into());
            }
        };
        Ok(result)
    }

    #[inline]
    fn execute_guaranteed_predicate_unchecked(&mut self, executor: RuntimeIntrinsicExecutor, shape: RuntimeIntrinsicFastShape, value: Value) -> PhResult<bool> {
        let result = match shape {
            RuntimeIntrinsicFastShape::Float => {
                let value = value.as_raw_float_unchecked();
                match executor {
                    RuntimeIntrinsicExecutor::FloatIsFinite => value.is_finite(),
                    RuntimeIntrinsicExecutor::FloatIsNaN => value.is_nan(),
                    RuntimeIntrinsicExecutor::FloatIsInfinite => value.is_infinite(),
                    _ => {
                        return Err(RuntimeError::Internal(format!(
                            "opt.proof.guaranteed-representation-proofs Float branch proof attached to non-predicate executor {executor:?}"
                        ))
                        .into());
                    }
                }
            }
            RuntimeIntrinsicFastShape::Bool => {
                let value = value.as_raw_bool_unchecked();
                match executor {
                    RuntimeIntrinsicExecutor::BoolNot => !value,
                    _ => {
                        return Err(RuntimeError::Internal(format!(
                            "opt.proof.guaranteed-representation-proofs Bool branch proof attached to non-predicate executor {executor:?}"
                        ))
                        .into());
                    }
                }
            }
            RuntimeIntrinsicFastShape::Char => {
                let value = value.as_raw_char_unchecked();
                match executor {
                    RuntimeIntrinsicExecutor::CharIsAscii => value.is_ascii(),
                    RuntimeIntrinsicExecutor::CharIsAsciiDigit => value.is_ascii_digit(),
                    RuntimeIntrinsicExecutor::CharIsAsciiAlphabetic => value.is_ascii_alphabetic(),
                    RuntimeIntrinsicExecutor::CharIsAsciiLowercase => value.is_ascii_lowercase(),
                    RuntimeIntrinsicExecutor::CharIsAsciiUppercase => value.is_ascii_uppercase(),
                    RuntimeIntrinsicExecutor::CharIsAsciiAlphanumeric => value.is_ascii_alphanumeric(),
                    RuntimeIntrinsicExecutor::CharIsAsciiHexDigit => value.is_ascii_hexdigit(),
                    RuntimeIntrinsicExecutor::CharIsWhitespace => value.is_whitespace(),
                    RuntimeIntrinsicExecutor::CharIsControl => value.is_control(),
                    _ => {
                        return Err(RuntimeError::Internal(format!(
                            "opt.proof.guaranteed-representation-proofs Char branch proof attached to non-predicate executor {executor:?}"
                        ))
                        .into());
                    }
                }
            }
            _ => {
                return Err(RuntimeError::Internal(format!(
                    "opt.proof.guaranteed-representation-proofs unchecked predicate extraction does not support shape {shape:?}"
                ))
                .into());
            }
        };
        Ok(result)
    }

    #[inline]
    fn execute_resolved_stack_intrinsic(&mut self, resolved: ResolvedRuntimeIntrinsic, operands: u8) -> PhResult<RuntimeIntrinsicOutcome> {
        if !matches!(resolved.input_plan, RuntimeIntrinsicInputPlan::Stack) {
            return Err(RuntimeError::Internal("stack intrinsic referenced a non-stack input plan".into()).into());
        }
        let arity = usize::from(operands);
        let len = self.stack.len();
        if len < arity || arity == 0 || arity > 2 {
            return Err(RuntimeError::Internal("runtime intrinsic stack underflow or invalid arity".into()).into());
        }
        let first = self.stack[len - arity];
        let second = (arity == 2).then(|| self.stack[len - 1]);
        self.execute_resolved_value_intrinsic(resolved, first, second)
    }

    /// Shared value-level executor used by ordinary stack execution and
    /// opt.bytecode.runtime-input-quickening direct local/constant acquisition. The semantic kernel is
    /// therefore single-sourced regardless of physical producer plan.
    #[inline]
    fn execute_resolved_value_intrinsic(
        &mut self,
        resolved: ResolvedRuntimeIntrinsic,
        first: Value,
        second: Option<Value>,
    ) -> PhResult<RuntimeIntrinsicOutcome> {
        let shape = resolved.executor.fast_shape();

        if shape == RuntimeIntrinsicFastShape::Float {
            let Some(value) = first.as_raw_float() else {
                return Ok(RuntimeIntrinsicOutcome::Miss);
            };
            let result = match resolved.executor {
                RuntimeIntrinsicExecutor::FloatIsFinite => Value::bool(value.is_finite()),
                RuntimeIntrinsicExecutor::FloatIsNaN => Value::bool(value.is_nan()),
                RuntimeIntrinsicExecutor::FloatIsInfinite => Value::bool(value.is_infinite()),
                RuntimeIntrinsicExecutor::FloatAbs => crate::primitive::float::float_abs_kernel(value),
                _ => unreachable!("resolved unary Float lane must have unary executor"),
            };
            return Ok(RuntimeIntrinsicOutcome::Hit(result));
        }

        if shape == RuntimeIntrinsicFastShape::Bool {
            let Some(value) = first.as_raw_bool() else {
                return Ok(RuntimeIntrinsicOutcome::Miss);
            };
            return Ok(RuntimeIntrinsicOutcome::Hit(Value::bool(!value)));
        }

        if shape == RuntimeIntrinsicFastShape::Char {
            let Some(value) = first.as_raw_char() else {
                return Ok(RuntimeIntrinsicOutcome::Miss);
            };
            let result = match resolved.executor {
                RuntimeIntrinsicExecutor::CharCodePoint => Value::int(value as u32 as i64),
                RuntimeIntrinsicExecutor::CharUtf8Length => Value::int(value.len_utf8() as i64),
                RuntimeIntrinsicExecutor::CharIsAscii => Value::bool(value.is_ascii()),
                RuntimeIntrinsicExecutor::CharIsAsciiDigit => Value::bool(value.is_ascii_digit()),
                RuntimeIntrinsicExecutor::CharIsAsciiAlphabetic => Value::bool(value.is_ascii_alphabetic()),
                RuntimeIntrinsicExecutor::CharIsAsciiLowercase => Value::bool(value.is_ascii_lowercase()),
                RuntimeIntrinsicExecutor::CharIsAsciiUppercase => Value::bool(value.is_ascii_uppercase()),
                RuntimeIntrinsicExecutor::CharIsAsciiAlphanumeric => Value::bool(value.is_ascii_alphanumeric()),
                RuntimeIntrinsicExecutor::CharIsAsciiHexDigit => Value::bool(value.is_ascii_hexdigit()),
                RuntimeIntrinsicExecutor::CharIsWhitespace => Value::bool(value.is_whitespace()),
                RuntimeIntrinsicExecutor::CharIsControl => Value::bool(value.is_control()),
                RuntimeIntrinsicExecutor::CharHash => Value::int(value as u32 as i64),
                _ => unreachable!("resolved Char lane must have Char executor"),
            };
            return Ok(RuntimeIntrinsicOutcome::Hit(result));
        }

        if !matches!(
            shape,
            RuntimeIntrinsicFastShape::ImmediateIntImmediateInt | RuntimeIntrinsicFastShape::FloatFloat
        ) {
            return self.execute_structural_intrinsic_values(resolved.executor, first, second);
        }

        let rhs = second.ok_or_else(|| RuntimeError::Internal("binary runtime intrinsic is missing rhs operand".into()))?;
        if shape == RuntimeIntrinsicFastShape::FloatFloat {
            let Some((a, b)) = Value::as_raw_float_pair(first, rhs) else {
                return Ok(RuntimeIntrinsicOutcome::Miss);
            };
            let result = match resolved.executor {
                RuntimeIntrinsicExecutor::FloatMul => Value::float(a * b),
                RuntimeIntrinsicExecutor::FloatAdd => Value::float(a + b),
                RuntimeIntrinsicExecutor::FloatSub => Value::float(a - b),
                RuntimeIntrinsicExecutor::FloatLess => Value::bool(a < b),
                RuntimeIntrinsicExecutor::FloatLessEqual => Value::bool(a <= b),
                RuntimeIntrinsicExecutor::FloatGreater => Value::bool(a > b),
                RuntimeIntrinsicExecutor::FloatGreaterEqual => Value::bool(a >= b),
                RuntimeIntrinsicExecutor::FloatCompare => crate::primitive::number::ordering_result(self, a.partial_cmp(&b))?,
                _ => unreachable!("resolved Float lane must have Float executor"),
            };
            return Ok(RuntimeIntrinsicOutcome::Hit(result));
        }

        let Some((a, b)) = Value::as_raw_int_pair(first, rhs) else {
            return if resolved.flags.is_complete_domain() {
                self.execute_complete_int_lane(resolved.executor, first, rhs)
            } else {
                Ok(RuntimeIntrinsicOutcome::Miss)
            };
        };
        let result = match resolved.executor {
            RuntimeIntrinsicExecutor::IntMulI64 => crate::primitive::number::int_mul_i64_kernel(self, a, b)?,
            RuntimeIntrinsicExecutor::IntAddI64 => crate::primitive::number::int_add_i64_kernel(self, a, b)?,
            RuntimeIntrinsicExecutor::IntSubI64 => crate::primitive::number::int_sub_i64_kernel(self, a, b)?,
            RuntimeIntrinsicExecutor::IntLessI64 => Value::bool(a < b),
            RuntimeIntrinsicExecutor::IntLessEqualI64 => Value::bool(a <= b),
            RuntimeIntrinsicExecutor::IntGreaterI64 => Value::bool(a > b),
            RuntimeIntrinsicExecutor::IntGreaterEqualI64 => Value::bool(a >= b),
            RuntimeIntrinsicExecutor::IntCompareI64 => crate::primitive::number::ordering_result(self, Some(a.cmp(&b)))?,
            RuntimeIntrinsicExecutor::IntFloorDivI64 => crate::primitive::number::int_floor_div_i64_kernel(self, a, b)?,
            RuntimeIntrinsicExecutor::IntModI64 => crate::primitive::number::int_mod_i64_kernel(self, a, b)?,
            _ => unreachable!("resolved Int lane must have Int executor"),
        };
        Ok(RuntimeIntrinsicOutcome::Hit(result))
    }

    /// Host-bool predicate executor for opt.bytecode.predicate-branch-fusion. This mirrors the canonical
    /// predicate semantics used by `execute_resolved_value_intrinsic` but never
    /// constructs or publishes a Telos Bool value.
    #[inline]
    fn execute_resolved_predicate_intrinsic(
        &mut self,
        resolved: ResolvedRuntimeIntrinsic,
        first: Value,
        second: Option<Value>,
    ) -> PhResult<RuntimeIntrinsicPredicateOutcome> {
        use RuntimeIntrinsicPredicateOutcome as Outcome;

        let predicate = match resolved.executor {
            RuntimeIntrinsicExecutor::IntLessI64
            | RuntimeIntrinsicExecutor::IntLessEqualI64
            | RuntimeIntrinsicExecutor::IntGreaterI64
            | RuntimeIntrinsicExecutor::IntGreaterEqualI64 => {
                let rhs = second.ok_or_else(|| RuntimeError::Internal("binary predicate intrinsic is missing rhs operand".into()))?;
                if let Some((lhs, rhs)) = Value::as_raw_int_pair(first, rhs) {
                    let value = match resolved.executor {
                        RuntimeIntrinsicExecutor::IntLessI64 => lhs < rhs,
                        RuntimeIntrinsicExecutor::IntLessEqualI64 => lhs <= rhs,
                        RuntimeIntrinsicExecutor::IntGreaterI64 => lhs > rhs,
                        RuntimeIntrinsicExecutor::IntGreaterEqualI64 => lhs >= rhs,
                        _ => unreachable!(),
                    };
                    return Ok(Outcome::Hit(value));
                }
                if !resolved.flags.is_complete_domain() {
                    return Ok(Outcome::Miss);
                }
                let Some(order) = crate::primitive::number::borrowed_int_compare(self, first, rhs) else {
                    return Ok(Outcome::Miss);
                };
                let value = match resolved.executor {
                    RuntimeIntrinsicExecutor::IntLessI64 => order.is_lt(),
                    RuntimeIntrinsicExecutor::IntLessEqualI64 => !order.is_gt(),
                    RuntimeIntrinsicExecutor::IntGreaterI64 => order.is_gt(),
                    RuntimeIntrinsicExecutor::IntGreaterEqualI64 => !order.is_lt(),
                    _ => unreachable!(),
                };
                return Ok(Outcome::SlowHit(value));
            }
            RuntimeIntrinsicExecutor::FloatLess
            | RuntimeIntrinsicExecutor::FloatLessEqual
            | RuntimeIntrinsicExecutor::FloatGreater
            | RuntimeIntrinsicExecutor::FloatGreaterEqual => {
                let rhs = second.ok_or_else(|| RuntimeError::Internal("binary predicate intrinsic is missing rhs operand".into()))?;
                let Some((lhs, rhs)) = Value::as_raw_float_pair(first, rhs) else {
                    return Ok(Outcome::Miss);
                };
                match resolved.executor {
                    RuntimeIntrinsicExecutor::FloatLess => lhs < rhs,
                    RuntimeIntrinsicExecutor::FloatLessEqual => lhs <= rhs,
                    RuntimeIntrinsicExecutor::FloatGreater => lhs > rhs,
                    RuntimeIntrinsicExecutor::FloatGreaterEqual => lhs >= rhs,
                    _ => unreachable!(),
                }
            }
            RuntimeIntrinsicExecutor::FloatIsFinite | RuntimeIntrinsicExecutor::FloatIsNaN | RuntimeIntrinsicExecutor::FloatIsInfinite => {
                let Some(value) = first.as_raw_float() else {
                    return Ok(Outcome::Miss);
                };
                match resolved.executor {
                    RuntimeIntrinsicExecutor::FloatIsFinite => value.is_finite(),
                    RuntimeIntrinsicExecutor::FloatIsNaN => value.is_nan(),
                    RuntimeIntrinsicExecutor::FloatIsInfinite => value.is_infinite(),
                    _ => unreachable!(),
                }
            }
            RuntimeIntrinsicExecutor::BoolNot => {
                let Some(value) = first.as_raw_bool() else {
                    return Ok(Outcome::Miss);
                };
                !value
            }
            RuntimeIntrinsicExecutor::CharIsAscii
            | RuntimeIntrinsicExecutor::CharIsAsciiDigit
            | RuntimeIntrinsicExecutor::CharIsAsciiAlphabetic
            | RuntimeIntrinsicExecutor::CharIsAsciiLowercase
            | RuntimeIntrinsicExecutor::CharIsAsciiUppercase
            | RuntimeIntrinsicExecutor::CharIsAsciiAlphanumeric
            | RuntimeIntrinsicExecutor::CharIsAsciiHexDigit
            | RuntimeIntrinsicExecutor::CharIsWhitespace
            | RuntimeIntrinsicExecutor::CharIsControl => {
                let Some(value) = first.as_raw_char() else {
                    return Ok(Outcome::Miss);
                };
                match resolved.executor {
                    RuntimeIntrinsicExecutor::CharIsAscii => value.is_ascii(),
                    RuntimeIntrinsicExecutor::CharIsAsciiDigit => value.is_ascii_digit(),
                    RuntimeIntrinsicExecutor::CharIsAsciiAlphabetic => value.is_ascii_alphabetic(),
                    RuntimeIntrinsicExecutor::CharIsAsciiLowercase => value.is_ascii_lowercase(),
                    RuntimeIntrinsicExecutor::CharIsAsciiUppercase => value.is_ascii_uppercase(),
                    RuntimeIntrinsicExecutor::CharIsAsciiAlphanumeric => value.is_ascii_alphanumeric(),
                    RuntimeIntrinsicExecutor::CharIsAsciiHexDigit => value.is_ascii_hexdigit(),
                    RuntimeIntrinsicExecutor::CharIsWhitespace => value.is_whitespace(),
                    RuntimeIntrinsicExecutor::CharIsControl => value.is_control(),
                    _ => unreachable!(),
                }
            }
            RuntimeIntrinsicExecutor::OptionIsSome | RuntimeIntrinsicExecutor::OptionIsNone => {
                let Some(is_some) = crate::primitive::option::option_presence_kernel(self, first) else {
                    return Ok(Outcome::Miss);
                };
                if resolved.executor == RuntimeIntrinsicExecutor::OptionIsSome {
                    is_some
                } else {
                    !is_some
                }
            }
            RuntimeIntrinsicExecutor::StringIsCharBoundary => {
                let Some(index) = second.and_then(Value::as_int) else {
                    return Ok(Outcome::Miss);
                };
                let Some(string) = first.as_obj().and_then(|id| self.heap.as_string(id)) else {
                    return Ok(Outcome::Miss);
                };
                crate::vm_counter!(self, string.borrowed_reads);
                usize::try_from(index).ok().is_some_and(|offset| string.as_str().is_char_boundary(offset))
            }
            RuntimeIntrinsicExecutor::StringRawEquals => {
                let Some(rhs) = second else {
                    return Ok(Outcome::Miss);
                };
                if first.as_obj().and_then(|id| self.heap.as_string(id)).is_none() || rhs.as_obj().and_then(|id| self.heap.as_string(id)).is_none() {
                    return Ok(Outcome::Miss);
                }
                first.value_eq(&rhs, &self.heap)
            }
            _ => {
                return Err(RuntimeError::Internal(format!(
                    "runtime intrinsic {:?} is marked branch-fusible but has no host-bool kernel",
                    resolved.executor
                ))
                .into());
            }
        };
        Ok(Outcome::Hit(predicate))
    }

    /// Cold borrowed semantic lane. The original operands stay rooted
    /// on the VM stack. Comparison never allocates, arithmetic publishes only
    /// a canonical normalized result after all operand borrows have ended.
    #[cold]
    #[inline(never)]
    fn execute_complete_int_lane(&mut self, executor: RuntimeIntrinsicExecutor, lhs: Value, rhs: Value) -> PhResult<RuntimeIntrinsicOutcome> {
        use crate::primitive::number::{IntBinaryOp, borrowed_int_arithmetic};
        let arithmetic = match executor {
            RuntimeIntrinsicExecutor::IntAddI64 => Some(IntBinaryOp::Add),
            RuntimeIntrinsicExecutor::IntSubI64 => Some(IntBinaryOp::Sub),
            RuntimeIntrinsicExecutor::IntMulI64 => Some(IntBinaryOp::Mul),
            _ => None,
        };
        if let Some(operation) = arithmetic {
            return match borrowed_int_arithmetic(self, lhs, rhs, operation) {
                Some(result) => result.map(RuntimeIntrinsicOutcome::SlowHit),
                None => Ok(RuntimeIntrinsicOutcome::Miss),
            };
        }
        let Some(order) = crate::primitive::number::borrowed_int_compare(self, lhs, rhs) else {
            return Ok(RuntimeIntrinsicOutcome::Miss);
        };
        let result = match executor {
            RuntimeIntrinsicExecutor::IntLessI64 => Value::bool(order.is_lt()),
            RuntimeIntrinsicExecutor::IntLessEqualI64 => Value::bool(!order.is_gt()),
            RuntimeIntrinsicExecutor::IntGreaterI64 => Value::bool(order.is_gt()),
            RuntimeIntrinsicExecutor::IntGreaterEqualI64 => Value::bool(!order.is_lt()),
            RuntimeIntrinsicExecutor::IntCompareI64 => crate::primitive::number::ordering_result(self, Some(order))?,
            _ => return Err(RuntimeError::Internal("unsupported complete Int comparison lane".into()).into()),
        };
        Ok(RuntimeIntrinsicOutcome::SlowHit(result))
    }

    #[inline(never)]
    fn execute_structural_intrinsic_values(
        &mut self,
        executor: RuntimeIntrinsicExecutor,
        receiver: Value,
        argument: Option<Value>,
    ) -> PhResult<RuntimeIntrinsicOutcome> {
        let structural = match executor {
            RuntimeIntrinsicExecutor::OptionIsSome | RuntimeIntrinsicExecutor::OptionIsNone => crate::primitive::option::option_presence_kernel(self, receiver)
                .map(|some| Value::bool(if executor == RuntimeIntrinsicExecutor::OptionIsSome { some } else { !some })),
            RuntimeIntrinsicExecutor::StringByteCount => crate::primitive::string::string_byte_count_kernel(self, receiver),
            RuntimeIntrinsicExecutor::StringHash => crate::primitive::string::string_hash_kernel(self, receiver),
            RuntimeIntrinsicExecutor::ListLength => crate::primitive::list::list_raw_length_kernel(self, receiver),
            RuntimeIntrinsicExecutor::ArrayLength => crate::primitive::array::array_raw_length_kernel(self, receiver),
            RuntimeIntrinsicExecutor::VectorLength => crate::primitive::vector::vector_raw_length_kernel(self, receiver),
            RuntimeIntrinsicExecutor::SliceLength => crate::primitive::slice::slice_raw_length_kernel(self, receiver),
            RuntimeIntrinsicExecutor::TupleSize => crate::primitive::tuple::tuple_raw_size_kernel(self, receiver),
            RuntimeIntrinsicExecutor::TuplePositionalSize => crate::primitive::tuple::tuple_raw_positional_size_kernel(self, receiver),
            RuntimeIntrinsicExecutor::TupleLabeledSize => crate::primitive::tuple::tuple_raw_labeled_size_kernel(self, receiver),
            RuntimeIntrinsicExecutor::TupleLabelAt => {
                let Some(index) = argument.and_then(Value::as_int) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                match crate::primitive::tuple::tuple_raw_label_at_immediate_kernel(self, receiver, index)? {
                    Some(symbol) => Some(symbol),
                    None => return Ok(RuntimeIntrinsicOutcome::Miss),
                }
            }
            RuntimeIntrinsicExecutor::TupleAt => {
                let Some(index) = argument.and_then(Value::as_int) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                match crate::primitive::tuple::tuple_at_immediate_kernel(self, receiver, index)? {
                    Some(value) => {
                        crate::vm_counter!(self, tuple.tuple_at_intrinsic_hits);
                        Some(value)
                    }
                    None => return Ok(RuntimeIntrinsicOutcome::Miss),
                }
            }
            RuntimeIntrinsicExecutor::BytesSize => crate::primitive::bytes::bytes_raw_size_kernel(self, receiver),
            RuntimeIntrinsicExecutor::BytesRawAt => {
                let Some(index) = argument.and_then(Value::as_int) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_bytes(*id).is_some()) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                Some(crate::primitive::bytes::bytes_raw_at_immediate_kernel(self, id, index))
            }
            RuntimeIntrinsicExecutor::ListRawAt => {
                let Some(index) = argument.and_then(Value::as_int) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_list(*id).is_some()) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                Some(crate::primitive::list::list_raw_at_immediate_kernel(self, id, index))
            }
            RuntimeIntrinsicExecutor::ArrayRawAt => {
                let Some(index) = argument.and_then(Value::as_int) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_array(*id).is_some()) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                Some(crate::primitive::array::array_raw_at_immediate_kernel(self, id, index))
            }
            RuntimeIntrinsicExecutor::VectorRawAt => {
                let Some(index) = argument.and_then(Value::as_int) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_vector(*id).is_some()) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                Some(crate::primitive::vector::vector_raw_at_immediate_kernel(self, id, index)?)
            }
            RuntimeIntrinsicExecutor::SliceRawAt => {
                let Some(index) = argument.and_then(Value::as_int) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_slice(*id).is_some()) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                Some(crate::primitive::slice::slice_raw_at_immediate_kernel(self, id, index)?)
            }
            RuntimeIntrinsicExecutor::StringByteAt | RuntimeIntrinsicExecutor::StringIsCharBoundary => {
                let Some(index) = argument.and_then(Value::as_int) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                let Some(string) = receiver.as_obj().and_then(|id| self.heap.as_string(id)) else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                let result = if executor == RuntimeIntrinsicExecutor::StringByteAt {
                    crate::primitive::string::string_byte_at_index(string.as_str(), usize::try_from(index).ok())
                } else {
                    crate::primitive::string::string_is_char_boundary_index(string.as_str(), usize::try_from(index).ok())
                };
                crate::vm_counter!(self, string.borrowed_reads);
                Some(result)
            }
            RuntimeIntrinsicExecutor::StringRawEquals => {
                let Some(rhs) = argument else {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                };
                if receiver.as_obj().and_then(|id| self.heap.as_string(id)).is_none() || rhs.as_obj().and_then(|id| self.heap.as_string(id)).is_none() {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                }
                Some(Value::bool(receiver.value_eq(&rhs, &self.heap)))
            }
            _ => return Err(RuntimeError::Internal("unknown structural intrinsic executor".into()).into()),
        };
        Ok(structural.map_or(RuntimeIntrinsicOutcome::Miss, RuntimeIntrinsicOutcome::Hit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bytecode::Bytecode;
    use crate::callable::Callable;
    use crate::chunk::{Chunk, ExecutableRuntimeIntrinsicProof};
    use crate::error::VmDriveResult;
    use crate::frame::CallContext;
    use crate::heap::{ClosureObject, Object};
    use crate::modules::semantic_lowering::BilateralOrientation;
    use crate::parameters::ParameterShape;
    use num_bigint::BigInt;
    use std::rc::Rc;
    use telos_ast::ast::SourceRange;
    use telos_common::runtime_intrinsic::{
        RuntimeIntrinsicAuthoritySpec, RuntimeIntrinsicCoverage, RuntimeIntrinsicFastShape, RuntimeIntrinsicOperation, RuntimeRepresentationProof,
    };
    use telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry;

    #[test]
    fn intrinsic_candidates_preserve_cfg_provenance_and_miss_order() {
        let mut chunk = Chunk::new();
        let (callable, binding) = RuntimeIntrinsicRegistry::canonical()
            .iter_callables()
            .find(|(_, binding)| binding.operation == RuntimeIntrinsicOperation::NumberLess)
            .unwrap();
        let mut proof = number_mul_proof();
        proof.operation = binding.operation;
        proof.callable = callable.clone();
        proof.native_key = binding.native_key;
        chunk.executable_semantics.add_runtime_intrinsic_proof(proof, SourceRange::default()).unwrap();
        for instruction in [
            Bytecode::GetLocal(0),
            Bytecode::GetLocal(1),
            Bytecode::TryRuntimeIntrinsic {
                site: 0,
                operands: 2,
                miss_offset: 2,
            },
            Bytecode::JumpIfFalse(2),
            Bytecode::Return,
            Bytecode::Return,
            Bytecode::Return,
        ] {
            chunk.add_instruction(instruction, SourceRange::default());
        }
        chunk.materialize_runtime_intrinsics().unwrap();
        let original = chunk.code.clone();
        let candidates = chunk.intrinsic_transform_candidates();
        assert_eq!(
            candidates,
            vec![IntrinsicTransformCandidate {
                head_ip: 0,
                intrinsic_ip: 2,
                site: 0,
                input: Some(IntrinsicProducerPlan::BinaryLocalLocal(0, 1)),
                miss_ip: Some(5),
                false_branch_ip: Some(6),
            }]
        );
        assert_eq!(chunk.code, original);
        let mut stack = vec![Value::int(99), Value::float(2.5), Value::int(3)];
        candidates[0].input.unwrap().reconstruct(&mut stack, 1, &[]).unwrap();
        assert_eq!(stack, vec![Value::int(99), Value::float(2.5), Value::int(3), Value::float(2.5), Value::int(3)]);
        for (plan, expected) in [
            (IntrinsicProducerPlan::UnaryLocal(0), vec![Value::int(11)]),
            (IntrinsicProducerPlan::BinaryLocalConst(0, 0), vec![Value::int(11), Value::int(42)]),
            (IntrinsicProducerPlan::BinaryConstLocal(0, 0), vec![Value::int(42), Value::int(11)]),
        ] {
            let mut stack = vec![Value::int(11)];
            plan.reconstruct(&mut stack, 0, &[Value::int(42)]).unwrap();
            assert_eq!(&stack[1..], expected.as_slice());
        }
        // Producer-interior entries defeat input quickening. The real branch
        // remains independently executable under the runtime overlay.
        let mut targeted = chunk.clone();
        targeted.code[4] = Bytecode::Jump(-4); // target second producer at 1
        assert_eq!(targeted.intrinsic_transform_candidates()[0].input, None);
        targeted.code[4] = Bytecode::Jump(-2); // independently enter consumer at 3
        assert_eq!(
            targeted.intrinsic_transform_candidates()[0].false_branch_ip,
            Some(6),
            "runtime overlay leaves the real branch intact for independent predecessors"
        );
        targeted.code[4] = Bytecode::Return;
        targeted.resolved_call_environments.insert(2, 0);
        assert!(targeted.intrinsic_transform_candidates().is_empty());
        targeted.resolved_call_environments.clear();
        targeted
            .portable_case_trait_sites
            .push(telos_compiler_artifact::executable::prototype::PortableCaseTraitSiteV1 { instruction: 1, operation: 0 });
        assert_eq!(targeted.intrinsic_transform_candidates()[0].input, None);
    }

    #[test]
    fn intrinsic_batching_policy_denies_active_execution_control_and_reactor_sources() {
        use crate::vm::execution_control::{ExecutionBudget, ExecutionCancellation};
        use std::time::Duration;

        let mut vm = VM::new();
        vm.force_gc();
        assert!(vm.intrinsic_batching_allowed(), "ordinary unbounded VM should admit a short batch");

        vm.set_execution_control(ExecutionBudget::default(), ExecutionCancellation::new());
        assert!(
            !vm.intrinsic_batching_allowed(),
            "active execution control requires every logical service point"
        );
        vm.clear_execution_control();
        assert!(vm.intrinsic_batching_allowed());

        let token = vm.reactor.register_timer(crate::heap::ObjRef::from_opaque_u64(7), Duration::from_secs(60));
        assert!(!vm.intrinsic_batching_allowed(), "active reactor progress requires ordinary service cadence");
        assert!(vm.reactor.registry.cancel(token));
        assert!(vm.intrinsic_batching_allowed());

        vm.heap.set_gc_stress_interval_for_test(Some(1));
        assert!(!vm.intrinsic_batching_allowed(), "GC stress requires every logical dispatch safepoint");
        vm.heap.set_gc_stress_interval_for_test(None);
        assert!(vm.intrinsic_batching_allowed());
    }

    #[test]
    fn structural_intrinsic_kernels_cover_storage_and_option_carriers() {
        use RuntimeIntrinsicOperation as Op;
        let mut vm = VM::new();
        let list = vm.heap.alloc_list(vec![Value::int(1), Value::int(2)]);
        let array = vm.heap.alloc_array(vec![Value::int(3), Value::int(4)]);
        let vector = vm.heap.alloc_vector(vec![Value::int(5)]);
        let slice = vm.heap.alloc_slice_from_range(array, 0, 1).unwrap();
        let bytes = vm.heap.alloc_bytes(crate::heap::BytesObject::from_vec(vec![1, 2, 3]));
        let text = vm.heap.alloc_string("aé😀".into());
        let boxed = vm.heap.alloc_option_some(Value::none(), None);
        let cases = [
            (Op::ListLength, vec![Value::obj(list)], Value::int(2)),
            (Op::ArrayLength, vec![Value::obj(array)], Value::int(2)),
            (Op::VectorLength, vec![Value::obj(vector)], Value::int(1)),
            (Op::SliceLength, vec![Value::obj(slice)], Value::int(1)),
            (Op::BytesSize, vec![Value::obj(bytes)], Value::int(3)),
            (Op::TupleSize, vec![Value::unit()], Value::int(0)),
            (Op::StringByteCount, vec![Value::obj(text)], Value::int(7)),
            (Op::StringRawEquals, vec![Value::obj(text), Value::obj(text)], Value::bool(true)),
            (Op::StringByteAt, vec![Value::obj(text), Value::int(1)], Value::int(195).wrap_some().unwrap()),
            (Op::StringIsCharBoundary, vec![Value::obj(text), Value::int(2)], Value::bool(false)),
            (Op::OptionIsSome, vec![Value::obj(boxed)], Value::bool(true)),
            (Op::OptionIsSome, vec![Value::none()], Value::bool(false)),
            (Op::OptionIsNone, vec![Value::int(7).wrap_some().unwrap()], Value::bool(false)),
            (Op::BytesRawAt, vec![Value::obj(bytes), Value::int(1)], Value::int(2)),
            (Op::BytesRawAt, vec![Value::obj(bytes), Value::int(-1)], Value::int(3)),
            (Op::BytesRawAt, vec![Value::obj(bytes), Value::int(9)], vm.none_value()),
            (Op::ListRawAt, vec![Value::obj(list), Value::int(0)], Value::int(1)),
            (Op::ListRawAt, vec![Value::obj(list), Value::int(-1)], Value::int(2)),
            (Op::ListRawAt, vec![Value::obj(list), Value::int(9)], vm.none_value()),
            (Op::ArrayRawAt, vec![Value::obj(array), Value::int(1)], Value::int(4)),
            (Op::ArrayRawAt, vec![Value::obj(array), Value::int(-2)], Value::int(3)),
            (Op::ArrayRawAt, vec![Value::obj(array), Value::int(9)], vm.none_value()),
            (Op::VectorRawAt, vec![Value::obj(vector), Value::int(0)], Value::int(5)),
            (Op::VectorRawAt, vec![Value::obj(vector), Value::int(-1)], Value::int(5)),
            (Op::SliceRawAt, vec![Value::obj(slice), Value::int(0)], Value::int(3)),
            (Op::SliceRawAt, vec![Value::obj(slice), Value::int(-1)], Value::int(3)),
        ];
        for (operation, operands, expected) in cases {
            let (callable, binding) = RuntimeIntrinsicRegistry::canonical()
                .iter_callables()
                .find(|(_, b)| b.operation == operation)
                .expect("canonical structural binding");
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.representation = RuntimeRepresentationProof::Guarded(binding.supported_shapes[0]);
            proof.orientation = None;
            let resolved = resolve_runtime_intrinsic(&proof).unwrap();
            vm.stack = operands.clone();
            assert_eq!(
                vm.execute_resolved_stack_intrinsic(resolved, operands.len() as u8).unwrap(),
                RuntimeIntrinsicOutcome::Hit(expected),
                "{operation:?}"
            );
            assert_eq!(vm.stack, operands, "kernel must not alter the operand window");
            vm.stack = vec![Value::int(123); operands.len()];
            assert_eq!(
                vm.execute_resolved_stack_intrinsic(resolved, operands.len() as u8).unwrap(),
                RuntimeIntrinsicOutcome::Miss,
                "{operation:?}"
            );
        }
        // VectorRawAt and SliceRawAt raise on out-of-range immediate index and miss on non-Int index.
        for (operation, receiver) in [(Op::VectorRawAt, Value::obj(vector)), (Op::SliceRawAt, Value::obj(slice))] {
            let (callable, binding) = RuntimeIntrinsicRegistry::canonical()
                .iter_callables()
                .find(|(_, b)| b.operation == operation)
                .expect("canonical structural binding");
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.representation = RuntimeRepresentationProof::Guarded(binding.supported_shapes[0]);
            proof.orientation = None;
            let resolved = resolve_runtime_intrinsic(&proof).unwrap();
            vm.stack = vec![receiver, Value::int(9)];
            assert!(
                vm.execute_resolved_stack_intrinsic(resolved, 2).is_err(),
                "{operation:?} out-of-range must raise"
            );
            vm.stack = vec![receiver, Value::float(0.0)];
            assert_eq!(
                vm.execute_resolved_stack_intrinsic(resolved, 2).unwrap(),
                RuntimeIntrinsicOutcome::Miss,
                "{operation:?} float index must miss"
            );
        }
    }

    fn number_mul_proof() -> ExecutableRuntimeIntrinsicProof {
        let registry = RuntimeIntrinsicRegistry::canonical();
        let (callable, binding) = registry
            .iter_callables()
            .find(|(_, entry)| entry.operation == RuntimeIntrinsicOperation::NumberMul && entry.native_key.is_some_and(|key| key.arm == "Int"))
            .expect("canonical NumberMul binding");
        ExecutableRuntimeIntrinsicProof {
            operation: RuntimeIntrinsicOperation::NumberMul,
            callable: callable.clone(),
            representation: RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::ImmediateIntImmediateInt),
            authority: RuntimeIntrinsicAuthoritySpec::ExactCallable,
            coverage: RuntimeIntrinsicCoverage::FastShapeOnly,
            native_key: binding.native_key,
            orientation: Some(BilateralOrientation::Direct),
            wrapper_certificate: None,
        }
    }

    fn bool_not_proof() -> ExecutableRuntimeIntrinsicProof {
        let registry = RuntimeIntrinsicRegistry::canonical();
        let (callable, binding) = registry
            .iter_callables()
            .find(|(_, entry)| entry.operation == RuntimeIntrinsicOperation::BoolNot)
            .expect("canonical BoolNot binding");
        ExecutableRuntimeIntrinsicProof {
            operation: RuntimeIntrinsicOperation::BoolNot,
            callable: callable.clone(),
            representation: RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::Bool),
            authority: RuntimeIntrinsicAuthoritySpec::ExactCallable,
            coverage: RuntimeIntrinsicCoverage::FastShapeOnly,
            native_key: binding.native_key,
            orientation: None,
            wrapper_certificate: None,
        }
    }

    fn guaranteed_bool_not_proof() -> ExecutableRuntimeIntrinsicProof {
        let mut proof = bool_not_proof();
        proof.representation = RuntimeRepresentationProof::Guaranteed {
            shape: RuntimeIntrinsicFastShape::Bool,
            basis: telos_common::runtime_intrinsic::RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
        };
        proof
    }

    fn number_less_proof() -> ExecutableRuntimeIntrinsicProof {
        let registry = RuntimeIntrinsicRegistry::canonical();
        let (callable, binding) = registry
            .iter_callables()
            .find(|(_, entry)| {
                entry.operation == RuntimeIntrinsicOperation::NumberLess
                    && entry.supported_shapes.contains(&RuntimeIntrinsicFastShape::ImmediateIntImmediateInt)
            })
            .expect("canonical NumberLess Int-capable binding");
        ExecutableRuntimeIntrinsicProof {
            operation: RuntimeIntrinsicOperation::NumberLess,
            callable: callable.clone(),
            representation: RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::ImmediateIntImmediateInt),
            authority: RuntimeIntrinsicAuthoritySpec::ExactCallable,
            coverage: RuntimeIntrinsicCoverage::FastShapeOnly,
            native_key: binding.native_key,
            orientation: Some(BilateralOrientation::Direct),
            wrapper_certificate: None,
        }
    }

    fn float_less_proof() -> ExecutableRuntimeIntrinsicProof {
        let registry = RuntimeIntrinsicRegistry::canonical();
        let (callable, binding) = registry
            .iter_callables()
            .find(|(_, entry)| {
                entry.operation == RuntimeIntrinsicOperation::NumberLess && entry.supported_shapes.contains(&RuntimeIntrinsicFastShape::FloatFloat)
            })
            .expect("canonical NumberLess Float binding");
        ExecutableRuntimeIntrinsicProof {
            operation: RuntimeIntrinsicOperation::NumberLess,
            callable: callable.clone(),
            representation: RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::FloatFloat),
            authority: RuntimeIntrinsicAuthoritySpec::ExactCallable,
            coverage: RuntimeIntrinsicCoverage::FastShapeOnly,
            native_key: binding.native_key,
            orientation: Some(BilateralOrientation::Direct),
            wrapper_certificate: None,
        }
    }

    fn run_chunk_with_locals(vm: &mut VM, chunk: Chunk, locals: &[Value]) -> VmDriveResult<Value> {
        let module = vm.create_module("rif_vm_test", "rif_vm_test");
        let callable = Rc::new(Callable {
            chunk,
            max_slots: 8,
            num_upvalues: 0,
            upvalues: Vec::new(),
            arity: 0,
            parameter_shape: ParameterShape::closure(0, false),
            name_sym: vm.interner.intern("rif_test"),
            local_names: Vec::new(),
        });
        let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable,
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
            bilateral_capture: None,
        })));
        vm.stack.clear();
        vm.stack.extend_from_slice(locals);
        vm.frames.clear();
        let frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        vm.frames.push(frame);
        vm.run_until(0)
    }

    fn run_chunk(vm: &mut VM, chunk: Chunk) -> VmDriveResult<Value> {
        run_chunk_with_locals(vm, chunk, &[])
    }

    fn build_quickened_local_mul_chunk(miss_marker: Value) -> Chunk {
        let mut chunk = Chunk::new();
        let site = chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(number_mul_proof(), SourceRange::default())
            .expect("site 0");
        let marker = chunk.add_constant(miss_marker, SourceRange::default()).expect("marker");
        for instruction in [
            Bytecode::GetLocal(0),
            Bytecode::GetLocal(1),
            Bytecode::TryRuntimeIntrinsic {
                site,
                operands: 2,
                miss_offset: 1,
            },
            Bytecode::Return,
            Bytecode::Pop,
            Bytecode::Pop,
            Bytecode::Constant(marker),
            Bytecode::Return,
        ] {
            chunk.add_instruction(instruction, SourceRange::default());
        }
        chunk
            .materialize_runtime_intrinsics()
            .expect("materialize opt.bytecode.runtime-input-quickening plan");
        assert_eq!(
            chunk.intrinsic_transform_plan_at(0).and_then(|plan| plan.input),
            Some(IntrinsicProducerPlan::BinaryLocalLocal(0, 1))
        );
        chunk
    }

    fn build_quickened_mixed_mul_chunk(local_first: bool) -> Chunk {
        let mut chunk = Chunk::new();
        let site = chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(number_mul_proof(), SourceRange::default())
            .expect("site 0");
        let constant = chunk
            .add_constant(Value::int(if local_first { 7 } else { 6 }), SourceRange::default())
            .expect("constant operand");
        let marker = chunk.add_constant(Value::int(-1), SourceRange::default()).expect("marker");
        let producers = if local_first {
            [Bytecode::GetLocal(0), Bytecode::Constant(constant)]
        } else {
            [Bytecode::Constant(constant), Bytecode::GetLocal(0)]
        };
        for instruction in [
            producers[0],
            producers[1],
            Bytecode::TryRuntimeIntrinsic {
                site,
                operands: 2,
                miss_offset: 1,
            },
            Bytecode::Return,
            Bytecode::Pop,
            Bytecode::Pop,
            Bytecode::Constant(marker),
            Bytecode::Return,
        ] {
            chunk.add_instruction(instruction, SourceRange::default());
        }
        chunk
            .materialize_runtime_intrinsics()
            .expect("materialize mixed opt.bytecode.runtime-input-quickening plan");
        let plan = chunk.intrinsic_transform_plan_at(0).expect("mixed producer plan");
        assert_eq!(
            plan.input,
            Some(if local_first {
                IntrinsicProducerPlan::BinaryLocalConst(0, constant)
            } else {
                IntrinsicProducerPlan::BinaryConstLocal(constant, 0)
            })
        );
        chunk
    }

    fn build_quickened_bool_not_chunk() -> Chunk {
        let mut chunk = Chunk::new();
        let site = chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(bool_not_proof(), SourceRange::default())
            .expect("site 0");
        let marker = chunk.add_constant(Value::bool(false), SourceRange::default()).expect("marker");
        for instruction in [
            Bytecode::GetLocal(0),
            Bytecode::TryRuntimeIntrinsic {
                site,
                operands: 1,
                miss_offset: 1,
            },
            Bytecode::Return,
            Bytecode::Pop,
            Bytecode::Constant(marker),
            Bytecode::Return,
        ] {
            chunk.add_instruction(instruction, SourceRange::default());
        }
        chunk
            .materialize_runtime_intrinsics()
            .expect("materialize unary opt.bytecode.runtime-input-quickening plan");
        assert_eq!(
            chunk.intrinsic_transform_plan_at(0).and_then(|plan| plan.input),
            Some(IntrinsicProducerPlan::UnaryLocal(0))
        );
        chunk
    }

    #[test]
    fn input_quickening_all_input_plan_shapes_execute_directly() {
        let mut vm = VM::new();
        vm.force_gc();

        let local_const = build_quickened_mixed_mul_chunk(true);
        assert_eq!(
            run_chunk_with_locals(&mut vm, local_const, &[Value::int(6)])
                .expect("local/constant quickening")
                .as_int(),
            Some(42)
        );

        let const_local = build_quickened_mixed_mul_chunk(false);
        assert_eq!(
            run_chunk_with_locals(&mut vm, const_local, &[Value::int(7)])
                .expect("constant/local quickening")
                .as_int(),
            Some(42)
        );

        let unary = build_quickened_bool_not_chunk();
        assert_eq!(
            run_chunk_with_locals(&mut vm, unary, &[Value::bool(true)])
                .expect("unary local quickening")
                .as_bool(),
            Some(false)
        );
    }

    #[test]
    fn input_quickening_input_quickening_hit_and_miss_preserve_logical_stack_semantics() {
        let mut vm = VM::new();
        vm.force_gc();

        let hit = build_quickened_local_mul_chunk(Value::int(-1));
        assert_eq!(
            run_chunk_with_locals(&mut vm, hit, &[Value::int(6), Value::int(7)])
                .expect("quickened hit")
                .as_int(),
            Some(42)
        );

        let miss = build_quickened_local_mul_chunk(Value::int(-1));
        assert_eq!(
            run_chunk_with_locals(&mut vm, miss, &[Value::float(6.0), Value::int(7)])
                .expect("quickened miss fallback")
                .as_int(),
            Some(-1)
        );
    }

    #[test]
    fn input_quickening_quickened_error_publishes_intrinsic_logical_ip() {
        let mut vm = VM::new();
        vm.force_gc();
        vm.numeric_policy.max_integer_bits = Some(64);
        let chunk = build_quickened_local_mul_chunk(Value::int(-1));
        let error = run_chunk_with_locals(&mut vm, chunk, &[Value::int(i64::MAX), Value::int(i64::MAX)])
            .expect_err("numeric limit must propagate from the quickened intrinsic");
        assert!(format!("{error:?}").contains("bit") || format!("{error:?}").contains("limit") || format!("{error:?}").contains("overflow"));
        assert_eq!(
            vm.frames.last().map(|frame| frame.ip),
            Some(3),
            "traceback convention must observe intrinsic_ip + 1"
        );
    }

    #[test]
    #[cfg(feature = "runtime-counters")]
    fn input_quickening_input_quickening_records_physical_execution_and_policy_denial() {
        use crate::vm::execution_control::{ExecutionBudget, ExecutionCancellation};

        let mut vm = VM::new();
        vm.force_gc();
        vm.runtime_counters.reset();
        let chunk = build_quickened_local_mul_chunk(Value::int(-1));
        assert_eq!(
            run_chunk_with_locals(&mut vm, chunk, &[Value::int(6), Value::int(7)])
                .expect("quickened hit")
                .as_int(),
            Some(42)
        );
        let op = vm.runtime_counters.runtime_intrinsic.operation("NumberMul").expect("NumberMul counters");
        assert_eq!(op.quickened_sites, 1);
        assert_eq!(op.fast_hits, 1);
        assert_eq!(op.generic_fallbacks, 0);
        assert_eq!(vm.runtime_counters.frame.transform_heads, 1);
        assert_eq!(vm.runtime_counters.frame.denied_controller, 0);
        assert_eq!(vm.runtime_counters.frame.producers_bypassed, 2);
        let quickened_dispatch_iterations = vm.runtime_counters.frame.dispatch_iterations;

        vm.runtime_counters.reset();
        vm.set_execution_control(ExecutionBudget::default(), ExecutionCancellation::new());
        let chunk = build_quickened_local_mul_chunk(Value::int(-1));
        assert_eq!(
            run_chunk_with_locals(&mut vm, chunk, &[Value::int(6), Value::int(7)])
                .expect("ordinary guarded hit under execution control")
                .as_int(),
            Some(42)
        );
        vm.clear_execution_control();
        let op = vm.runtime_counters.runtime_intrinsic.operation("NumberMul").expect("NumberMul counters");
        assert_eq!(op.quickened_sites, 0);
        assert_eq!(op.fast_hits, 1);
        assert_eq!(vm.runtime_counters.frame.denied_controller, 1);
        assert_eq!(vm.runtime_counters.frame.producers_bypassed, 0);
        assert_eq!(
            vm.runtime_counters.frame.dispatch_iterations,
            quickened_dispatch_iterations + 2,
            "binary local/local quickening must remove exactly two producer dispatch iterations"
        );
    }

    fn build_fused_less_chunk(use_locals: bool) -> Chunk {
        let mut chunk = Chunk::new();
        let site = chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(number_less_proof(), SourceRange::default())
            .expect("site 0");
        let true_value = chunk.add_constant(Value::int(1), SourceRange::default()).expect("true");
        let false_value = chunk.add_constant(Value::int(0), SourceRange::default()).expect("false");
        let miss_value = chunk.add_constant(Value::int(-1), SourceRange::default()).expect("miss");
        let lhs = chunk.add_constant(Value::int(2), SourceRange::default()).expect("lhs");
        let rhs = chunk.add_constant(Value::int(3), SourceRange::default()).expect("rhs");

        let producers = if use_locals {
            [Bytecode::GetLocal(0), Bytecode::GetLocal(1)]
        } else {
            [Bytecode::Constant(lhs), Bytecode::Constant(rhs)]
        };
        for instruction in [
            producers[0],
            producers[1],
            Bytecode::TryRuntimeIntrinsic {
                site,
                operands: 2,
                miss_offset: 5,
            },
            Bytecode::JumpIfFalse(2),
            Bytecode::Constant(true_value),
            Bytecode::Return,
            Bytecode::Constant(false_value),
            Bytecode::Return,
            Bytecode::Pop,
            Bytecode::Pop,
            Bytecode::Constant(miss_value),
            Bytecode::Return,
        ] {
            chunk.add_instruction(instruction, SourceRange::default());
        }
        chunk
            .materialize_runtime_intrinsics()
            .expect("materialize opt.bytecode.predicate-branch-fusion plan");

        let expected_head = if use_locals { 0 } else { 2 };
        let plan = chunk.intrinsic_transform_plan_at(expected_head).expect("fused predicate plan");
        assert_eq!(plan.intrinsic_ip, 2);
        assert_eq!(plan.false_branch_ip, Some(6));
        assert_eq!(plan.miss_ip, Some(8));
        assert_eq!(plan.input, use_locals.then_some(IntrinsicProducerPlan::BinaryLocalLocal(0, 1)));
        chunk
    }

    fn build_fused_float_less_chunk() -> Chunk {
        let mut chunk = Chunk::new();
        let site = chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(float_less_proof(), SourceRange::default())
            .expect("site 0");
        let true_value = chunk.add_constant(Value::int(1), SourceRange::default()).expect("true");
        let false_value = chunk.add_constant(Value::int(0), SourceRange::default()).expect("false");
        let miss_value = chunk.add_constant(Value::int(-1), SourceRange::default()).expect("miss");
        for instruction in [
            Bytecode::GetLocal(0),
            Bytecode::GetLocal(1),
            Bytecode::TryRuntimeIntrinsic {
                site,
                operands: 2,
                miss_offset: 5,
            },
            Bytecode::JumpIfFalse(2),
            Bytecode::Constant(true_value),
            Bytecode::Return,
            Bytecode::Constant(false_value),
            Bytecode::Return,
            Bytecode::Pop,
            Bytecode::Pop,
            Bytecode::Constant(miss_value),
            Bytecode::Return,
        ] {
            chunk.add_instruction(instruction, SourceRange::default());
        }
        chunk
            .materialize_runtime_intrinsics()
            .expect("materialize Float opt.bytecode.predicate-branch-fusion plan");
        chunk
    }

    #[test]
    fn predicate_branch_fusion_float_branch_fusion_preserves_ieee_predicate_semantics() {
        let mut vm = VM::new();
        vm.force_gc();
        for (lhs, rhs, expected) in [
            (f64::NAN, 1.0, 0),
            (-0.0, 0.0, 0),
            (f64::NEG_INFINITY, f64::INFINITY, 1),
            (0.0, f64::from_bits(1), 1),
        ] {
            let chunk = build_fused_float_less_chunk();
            assert_eq!(
                run_chunk_with_locals(&mut vm, chunk, &[Value::float(lhs), Value::float(rhs)])
                    .expect("fused Float branch")
                    .as_int(),
                Some(expected),
                "lhs={lhs:?}, rhs={rhs:?}"
            );
        }
    }

    #[test]
    fn predicate_branch_fusion_host_bool_kernels_cover_fusible_catalog_and_large_int_slow_lane() {
        fn resolved(executor: RuntimeIntrinsicExecutor) -> ResolvedRuntimeIntrinsic {
            ResolvedRuntimeIntrinsic {
                executor,
                input_plan: RuntimeIntrinsicInputPlan::Stack,
                flags: RuntimeIntrinsicExecutionFlags(RuntimeIntrinsicExecutionFlags::BRANCH_FUSIBLE),
            }
        }

        let mut vm = VM::new();
        vm.force_gc();

        assert_eq!(
            vm.execute_resolved_predicate_intrinsic(resolved(RuntimeIntrinsicExecutor::BoolNot), Value::bool(true), None)
                .unwrap(),
            RuntimeIntrinsicPredicateOutcome::Hit(false)
        );
        assert_eq!(
            vm.execute_resolved_predicate_intrinsic(resolved(RuntimeIntrinsicExecutor::CharIsAsciiAlphabetic), Value::char('A'), None,)
                .unwrap(),
            RuntimeIntrinsicPredicateOutcome::Hit(true)
        );
        assert_eq!(
            vm.execute_resolved_predicate_intrinsic(resolved(RuntimeIntrinsicExecutor::FloatIsNaN), Value::float(f64::NAN), None,)
                .unwrap(),
            RuntimeIntrinsicPredicateOutcome::Hit(true)
        );

        let some = Value::obj(vm.heap.alloc_option_some(Value::int(7), None));
        assert_eq!(
            vm.execute_resolved_predicate_intrinsic(resolved(RuntimeIntrinsicExecutor::OptionIsSome), some, None)
                .unwrap(),
            RuntimeIntrinsicPredicateOutcome::Hit(true)
        );
        assert_eq!(
            vm.execute_resolved_predicate_intrinsic(resolved(RuntimeIntrinsicExecutor::OptionIsNone), Value::none(), None)
                .unwrap(),
            RuntimeIntrinsicPredicateOutcome::Hit(true)
        );

        let left = Value::obj(vm.heap.alloc_string("aé".into()));
        let equal = Value::obj(vm.heap.alloc_string("aé".into()));
        assert_eq!(
            vm.execute_resolved_predicate_intrinsic(resolved(RuntimeIntrinsicExecutor::StringIsCharBoundary), left, Some(Value::int(2)),)
                .unwrap(),
            RuntimeIntrinsicPredicateOutcome::Hit(false)
        );
        assert_eq!(
            vm.execute_resolved_predicate_intrinsic(resolved(RuntimeIntrinsicExecutor::StringRawEquals), left, Some(equal))
                .unwrap(),
            RuntimeIntrinsicPredicateOutcome::Hit(true)
        );

        let mut complete = number_less_proof();
        complete.coverage = RuntimeIntrinsicCoverage::CompleteSemanticDomain;
        let complete = resolve_runtime_intrinsic(&complete).expect("complete-domain NumberLess");
        let large = Value::obj(vm.heap.alloc(Object::LargeInt(BigInt::from(1i128 << 80))));
        let larger = Value::obj(vm.heap.alloc(Object::LargeInt(BigInt::from((1i128 << 80) + 1))));
        assert_eq!(
            vm.execute_resolved_predicate_intrinsic(complete, large, Some(larger)).unwrap(),
            RuntimeIntrinsicPredicateOutcome::SlowHit(true)
        );
    }

    #[test]
    fn predicate_branch_fusion_predicate_branch_fusion_preserves_true_false_and_guarded_miss() {
        let mut vm = VM::new();
        vm.force_gc();

        let true_chunk = build_fused_less_chunk(true);
        assert_eq!(
            run_chunk_with_locals(&mut vm, true_chunk, &[Value::int(2), Value::int(3)])
                .expect("fused true branch")
                .as_int(),
            Some(1)
        );

        let false_chunk = build_fused_less_chunk(true);
        assert_eq!(
            run_chunk_with_locals(&mut vm, false_chunk, &[Value::int(4), Value::int(3)])
                .expect("fused false branch")
                .as_int(),
            Some(0)
        );

        let miss_chunk = build_fused_less_chunk(true);
        assert_eq!(
            run_chunk_with_locals(&mut vm, miss_chunk, &[Value::float(2.0), Value::int(3)])
                .expect("fused guarded miss")
                .as_int(),
            Some(-1)
        );
    }

    #[test]
    #[cfg(feature = "runtime-counters")]
    fn predicate_branch_fusion_branch_only_and_composed_plans_record_physical_fusion() {
        let mut vm = VM::new();
        vm.force_gc();

        vm.runtime_counters.reset();
        let composed = build_fused_less_chunk(true);
        assert_eq!(
            run_chunk_with_locals(&mut vm, composed, &[Value::int(2), Value::int(3)])
                .expect("composed fusion")
                .as_int(),
            Some(1)
        );
        let op = vm.runtime_counters.runtime_intrinsic.operation("NumberLess").expect("NumberLess counters");
        assert_eq!(op.quickened_sites, 1);
        assert_eq!(op.branch_fusions, 1);
        assert_eq!(op.fast_hits, 1);

        vm.runtime_counters.reset();
        let branch_only = build_fused_less_chunk(false);
        assert_eq!(run_chunk(&mut vm, branch_only).expect("branch-only fusion").as_int(), Some(1));
        let op = vm.runtime_counters.runtime_intrinsic.operation("NumberLess").expect("NumberLess counters");
        assert_eq!(op.quickened_sites, 0);
        assert_eq!(op.branch_fusions, 1);
        assert_eq!(op.fast_hits, 1);
        let fused_branch_dispatch_iterations = vm.runtime_counters.frame.dispatch_iterations;

        use crate::vm::execution_control::{ExecutionBudget, ExecutionCancellation};
        vm.runtime_counters.reset();
        vm.set_execution_control(ExecutionBudget::default(), ExecutionCancellation::new());
        let denied = build_fused_less_chunk(false);
        assert_eq!(
            run_chunk(&mut vm, denied).expect("unfused execution under active execution control").as_int(),
            Some(1)
        );
        vm.clear_execution_control();
        let op = vm.runtime_counters.runtime_intrinsic.operation("NumberLess").expect("NumberLess counters");
        assert_eq!(op.quickened_sites, 0);
        assert_eq!(op.branch_fusions, 0);
        assert_eq!(op.fast_hits, 1);
        assert_eq!(
            vm.runtime_counters.frame.dispatch_iterations,
            fused_branch_dispatch_iterations + 1,
            "predicate/branch fusion must remove exactly the JumpIfFalse dispatch iteration"
        );
    }

    /// Builds a chunk that pushes `lhs`, `rhs`, executes `TryRuntimeIntrinsic { site: 0, operands: 2, miss_offset: 1 }`:
    /// - On Hit: returns the produced value directly.
    /// - On Miss: drops `rhs` and `lhs` and returns `miss_marker`.
    fn build_try_mul_chunk(lhs: Value, rhs: Value, miss_marker: Value) -> Chunk {
        let mut chunk = Chunk::new();
        let site = chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(number_mul_proof(), SourceRange::default())
            .expect("site 0");
        assert_eq!(site, 0);
        let c_lhs = chunk.add_constant(lhs, SourceRange::default()).expect("c_lhs");
        let c_rhs = chunk.add_constant(rhs, SourceRange::default()).expect("c_rhs");
        let c_marker = chunk.add_constant(miss_marker, SourceRange::default()).expect("c_marker");
        // 0: Constant(lhs)
        // 1: Constant(rhs)
        // 2: TryRuntimeIntrinsic { site: 0, operands: 2, miss_offset: 1 } -> hit falls through to 3; miss jumps to 4
        // 3: Return
        // 4: Pop (rhs)
        // 5: Pop (lhs)
        // 6: Constant(miss_marker)
        // 7: Return
        chunk.add_instruction(Bytecode::Constant(c_lhs), SourceRange::default());
        chunk.add_instruction(Bytecode::Constant(c_rhs), SourceRange::default());
        chunk.add_instruction(
            Bytecode::TryRuntimeIntrinsic {
                site,
                operands: 2,
                miss_offset: 1,
            },
            SourceRange::default(),
        );
        chunk.add_instruction(Bytecode::Return, SourceRange::default());
        chunk.add_instruction(Bytecode::Pop, SourceRange::default());
        chunk.add_instruction(Bytecode::Pop, SourceRange::default());
        chunk.add_instruction(Bytecode::Constant(c_marker), SourceRange::default());
        chunk.add_instruction(Bytecode::Return, SourceRange::default());
        chunk.materialize_runtime_intrinsics().expect("materialize");
        chunk
    }

    #[test]
    fn int_mul_fast_hit_executes_without_allocation_and_matches_exact_product() {
        let mut vm = VM::new();
        let chunk = build_try_mul_chunk(Value::int(6), Value::int(7), Value::int(-1));
        let result = run_chunk(&mut vm, chunk).expect("fast hit");
        assert_eq!(result.as_int(), Some(42));

        // Verify zero heap allocations directly across execute_try_runtime_intrinsic.
        let mut chunk2 = Chunk::new();
        chunk2
            .executable_semantics
            .add_runtime_intrinsic_proof(number_mul_proof(), SourceRange::default())
            .unwrap();
        chunk2.materialize_runtime_intrinsics().unwrap();
        let before_op = vm.heap.live_count();
        #[cfg(feature = "runtime-counters")]
        let allocations_before = vm.heap.counters.total_allocations;
        vm.stack.clear();
        vm.stack.push(Value::int(-12345));
        vm.stack.push(Value::int(6789));
        crate::vm::intrinsic_test_probe::take();
        vm.execute_try_runtime_intrinsic(&chunk2, 0, 2, 1).expect("direct hit");
        assert_eq!(
            crate::vm::intrinsic_test_probe::take(),
            Default::default(),
            "immediate hit cannot perform any generic structural work"
        );
        assert_eq!(vm.heap.live_count(), before_op, "small Int multiplication must not allocate");
        #[cfg(feature = "runtime-counters")]
        assert_eq!(
            vm.heap.counters.total_allocations, allocations_before,
            "small Int multiplication must not allocate even transient heap objects"
        );
        assert_eq!(vm.stack.len(), 1);
        assert_eq!(vm.stack[0].as_int(), Some(-12345 * 6789));
    }

    fn build_guaranteed_bool_entry_chunk() -> Chunk {
        let mut chunk = Chunk::new();
        let site = chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(guaranteed_bool_not_proof(), SourceRange::default())
            .expect("guaranteed BoolNot site");
        for instruction in [Bytecode::GetLocal(1), Bytecode::RuntimeIntrinsic { site, operands: 1 }, Bytecode::Return] {
            chunk.add_instruction(instruction, SourceRange::default());
        }
        chunk.materialize_runtime_intrinsics().expect("materialize guaranteed BoolNot");
        chunk.materialize_runtime_intrinsic_entry_guards(2, &[None, Some(RuntimeIntrinsicFastShape::Bool)]);
        chunk
    }

    #[test]
    fn entry_domain_local_provenance_is_narrow_and_fail_closed() {
        let bool_evidence = [None, Some(RuntimeIntrinsicFastShape::Bool)];
        let good = build_guaranteed_bool_entry_chunk();
        assert_eq!(
            good.runtime_intrinsic_entry_guards,
            vec![RuntimeIntrinsicEntryGuard {
                slot: 1,
                shape: RuntimeIntrinsicFastShape::Bool,
            }]
        );
        assert_eq!(good.runtime_intrinsic_unchecked_shape_at(1), Some(RuntimeIntrinsicFastShape::Bool));

        let mut no_evidence = good.clone();
        no_evidence.materialize_runtime_intrinsic_entry_guards(2, &[]);
        assert!(no_evidence.runtime_intrinsic_entry_guards.is_empty());
        assert_eq!(no_evidence.runtime_intrinsic_unchecked_shape_at(1), None);

        let mut dynamic_slot = good.clone();
        dynamic_slot.materialize_runtime_intrinsic_entry_guards(2, &[None, None]);
        assert!(dynamic_slot.runtime_intrinsic_entry_guards.is_empty());
        assert_eq!(dynamic_slot.runtime_intrinsic_unchecked_shape_at(1), None);

        let mut mismatched_shape = good.clone();
        mismatched_shape.materialize_runtime_intrinsic_entry_guards(2, &[None, Some(RuntimeIntrinsicFastShape::Float)]);
        assert!(mismatched_shape.runtime_intrinsic_entry_guards.is_empty());
        assert_eq!(mismatched_shape.runtime_intrinsic_unchecked_shape_at(1), None);

        let mut wrong_slot_evidence = good.clone();
        wrong_slot_evidence.materialize_runtime_intrinsic_entry_guards(2, &[Some(RuntimeIntrinsicFastShape::Bool), None]);
        assert!(wrong_slot_evidence.runtime_intrinsic_entry_guards.is_empty());
        assert_eq!(wrong_slot_evidence.runtime_intrinsic_unchecked_shape_at(1), None);

        let mut constant = good.clone();
        let constant_index = constant.add_constant(Value::bool(true), SourceRange::default()).expect("constant");
        constant.code[0] = Bytecode::Constant(constant_index);
        constant.materialize_runtime_intrinsic_entry_guards(2, &bool_evidence);
        assert!(constant.runtime_intrinsic_entry_guards.is_empty());
        assert_eq!(constant.runtime_intrinsic_unchecked_shape_at(1), None);

        let mut mutable = good.clone();
        mutable.code[2] = Bytecode::SetLocal(1);
        mutable.materialize_runtime_intrinsic_entry_guards(2, &bool_evidence);
        assert!(mutable.runtime_intrinsic_entry_guards.is_empty());

        let mut shifted = good.clone();
        shifted.code[2] = Bytecode::ReserveScratchLocal(1);
        shifted.materialize_runtime_intrinsic_entry_guards(2, &bool_evidence);
        assert!(shifted.runtime_intrinsic_entry_guards.is_empty());

        let mut captured = good.clone();
        captured.code[2] = Bytecode::Closure(0);
        captured.materialize_runtime_intrinsic_entry_guards(2, &bool_evidence);
        assert!(captured.runtime_intrinsic_entry_guards.is_empty());

        let mut non_entry = good.clone();
        non_entry.code[0] = Bytecode::GetLocal(2);
        non_entry.materialize_runtime_intrinsic_entry_guards(2, &bool_evidence);
        assert!(non_entry.runtime_intrinsic_entry_guards.is_empty());

        let mut independently_entered = good.clone();
        independently_entered.code.insert(0, Bytecode::Jump(1));
        independently_entered.materialize_runtime_intrinsic_entry_guards(2, &bool_evidence);
        assert!(independently_entered.runtime_intrinsic_entry_guards.is_empty());
    }

    #[test]
    fn entry_domain_guard_rejects_wrong_host_carrier_before_frame_execution() {
        let chunk = build_guaranteed_bool_entry_chunk();
        let mut vm = VM::new();
        let module = vm.create_module("entry_domain_guard", "<test>");
        let callable = Rc::new(Callable {
            chunk,
            max_slots: 2,
            num_upvalues: 0,
            upvalues: Vec::new(),
            arity: 1,
            parameter_shape: ParameterShape::closure(1, false),
            name_sym: vm.interner.intern("entry_domain"),
            local_names: Vec::new(),
        });
        let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable,
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
            bilateral_capture: None,
        })));

        vm.stack = vec![Value::obj(module), Value::int(1)];
        let bad_frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        let error = vm.push_frame(bad_frame).expect_err("wrong host carrier must fail at frame entry");
        assert!(
            matches!(
                error,
                crate::error::PhError::Runtime(RuntimeError::Type {
                    expected: "Bool",
                    found: "int"
                })
            ),
            "unexpected opt.proof.guaranteed-representation-proofs entry error: {error:?}"
        );
        assert!(vm.frames.is_empty());

        vm.stack = vec![Value::obj(module), Value::bool(true)];
        let frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        vm.push_frame(frame).expect("valid Bool carrier");
        #[cfg(feature = "runtime-counters")]
        vm.runtime_counters.reset();
        let result = vm.run_until(0).expect("execute zero-guard BoolNot");
        assert_eq!(result.as_bool(), Some(false));
        #[cfg(feature = "runtime-counters")]
        {
            let counts = vm.runtime_counters.runtime_intrinsic.operation("BoolNot").expect("BoolNot counters");
            assert_eq!(counts.attempts, 1);
            assert_eq!(counts.fast_hits, 1);
            assert_eq!(counts.guaranteed_guard_elisions, 1);
            assert_eq!(counts.representation_misses, 0);
        }
    }

    #[test]
    fn entry_domain_guard_guest_call_unwind_restores_caller_stack_and_frames() {
        use crate::modules::compile::{EntrySelection, ProgramCompiler};
        use std::sync::Arc;

        let source = r#"
fn runHarness(_ f: Dynamic) -> Int {
  let sentinel = 42
  let mut caught = false
  try {
    f(1, 2, 3)
  } on Error err {
    caught = true
  }
  if caught { sentinel } else { 0 }
}
"#;
        let program = ProgramCompiler::compile_entry_selection(EntrySelection::Inline(Arc::from(source))).expect("compile T3 harness");
        let mut vm = VM::new();
        vm.run_compiled(&program).expect("run T3 harness setup");

        let module = vm.module_registry.get(&program.entry).expect("entry module info").object;
        let chunk = build_guaranteed_bool_entry_chunk();
        let callable = Rc::new(Callable {
            chunk,
            max_slots: 3,
            num_upvalues: 0,
            upvalues: Vec::new(),
            arity: 1,
            parameter_shape: ParameterShape::closure(1, true),
            name_sym: vm.interner.intern("guarded_rest"),
            local_names: Vec::new(),
        });
        let guarded_closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable,
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
            bilateral_capture: None,
        })));

        let run_callable = program.modules[&program.entry]
            .lowering
            .detached_methods
            .values()
            .find(|spec| spec.callable.selector.encode() == "runHarness(_)")
            .expect("runHarness callable")
            .callable
            .clone();
        let result = vm
            .invoke_callable(&run_callable, None, &[Value::obj(guarded_closure)])
            .expect("guest catch must recover from opt.proof.guaranteed-representation-proofs entry-guard TypeError");
        assert_eq!(result.as_int(), Some(42));
        assert!(vm.frames.is_empty(), "all frames must be unwound after send completes");
        assert!(vm.stack.is_empty(), "caller stack must be clean after send completes");
    }

    #[test]
    fn canonical_domain_unconditional_execution_rejects_wrong_operand_carriers() {
        use telos_common::runtime_intrinsic::RuntimeRepresentationGuaranteeBasis as Basis;
        let mut vm = VM::new();
        for (operation, shape, valid, expected) in [
            (
                RuntimeIntrinsicOperation::BoolNot,
                RuntimeIntrinsicFastShape::Bool,
                Value::bool(false),
                Value::bool(true),
            ),
            (
                RuntimeIntrinsicOperation::FloatIsFinite,
                RuntimeIntrinsicFastShape::Float,
                Value::float(2.5),
                Value::bool(true),
            ),
            (
                RuntimeIntrinsicOperation::CharCodePoint,
                RuntimeIntrinsicFastShape::Char,
                Value::char('é'),
                Value::int(233),
            ),
        ] {
            let (callable, binding) = RuntimeIntrinsicRegistry::canonical()
                .iter_callables()
                .find(|(_, b)| b.operation == operation)
                .unwrap();
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.orientation = None;
            proof.representation = RuntimeRepresentationProof::Guaranteed {
                shape,
                basis: Basis::CanonicalDomain,
            };
            let mut chunk = Chunk::new();
            chunk
                .executable_semantics
                .add_runtime_intrinsic_proof(proof.clone(), SourceRange::default())
                .unwrap();
            chunk.materialize_runtime_intrinsics().unwrap();
            vm.stack = vec![Value::int(777), valid];
            vm.execute_runtime_intrinsic(&chunk, 0, 1).unwrap();
            assert_eq!(vm.stack, vec![Value::int(777), expected]);
            for outside in [Value::int(9), Value::none(), valid.wrap_some().unwrap()] {
                vm.stack = vec![Value::int(777), outside];
                let before = vm.stack.clone();
                let error = vm.execute_runtime_intrinsic(&chunk, 0, 1).expect_err("domain proof is not operand provenance");
                assert!(format!("{error:?}").contains("invalid runtime representation"));
                assert_eq!(vm.stack, before);
            }
            proof.representation = RuntimeRepresentationProof::Guaranteed {
                shape: RuntimeIntrinsicFastShape::ImmediateInt,
                basis: Basis::CanonicalDomain,
            };
            assert!(resolve_runtime_intrinsic(&proof).is_err());
        }
        let mut proof = number_mul_proof();
        proof.representation = RuntimeRepresentationProof::Guaranteed {
            shape: RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            basis: Basis::CanonicalDomain,
        };
        assert!(resolve_runtime_intrinsic(&proof).is_err());
    }

    #[test]
    fn complete_int_arithmetic_matches_canonical_kernel_and_normalizes_result() {
        use RuntimeIntrinsicOperation as Op;
        use telos_type_meta::int_kernel;
        let mut vm = VM::new();
        let numbers = [
            BigInt::from(i64::MIN),
            BigInt::from(-1),
            BigInt::from(0),
            BigInt::from(3),
            BigInt::from(i64::MAX),
            BigInt::from(i64::MAX) + 1u32,
            BigInt::from(i64::MIN) - 1u32,
            BigInt::from(1u32) << 256usize,
            -(BigInt::from(1u32) << 256usize),
        ];
        let values: Vec<_> = numbers.iter().map(|n| crate::value::normalize_bigint(n.clone(), &mut vm.heap)).collect();
        type Kernel = fn(&BigInt, &BigInt, usize) -> Result<BigInt, int_kernel::IntKernelError>;
        for (operation, kernel) in [
            (Op::NumberAdd, int_kernel::add as Kernel),
            (Op::NumberSub, int_kernel::subtract as Kernel),
            (Op::NumberMul, int_kernel::multiply as Kernel),
        ] {
            let (callable, binding) = RuntimeIntrinsicRegistry::canonical()
                .iter_callables()
                .find(|(_, b)| b.operation == operation && b.native_key.is_some_and(|key| key.arm == "Int"))
                .unwrap();
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.coverage = RuntimeIntrinsicCoverage::CompleteSemanticDomain;
            let mut chunk = Chunk::new();
            chunk.executable_semantics.add_runtime_intrinsic_proof(proof, SourceRange::default()).unwrap();
            chunk.materialize_runtime_intrinsics().unwrap();
            for limit in [64, 128, 1024] {
                vm.numeric_policy.max_integer_bits = Some(limit);
                for (i, &a) in values.iter().enumerate() {
                    for (j, &b) in values.iter().enumerate() {
                        vm.stack.clear();
                        vm.stack.extend([Value::int(777), a, b]);
                        let expected = kernel(&numbers[i], &numbers[j], limit);
                        #[cfg(feature = "runtime-counters")]
                        vm.runtime_counters.reset();
                        #[cfg(feature = "runtime-counters")]
                        let allocs = vm.heap.counters.total_allocations;
                        let actual = vm.execute_try_runtime_intrinsic(&chunk, 0, 2, 1);
                        match expected {
                            Ok(expected) => {
                                actual.unwrap();
                                assert_eq!(vm.stack.len(), 2);
                                assert_eq!(vm.stack[0], Value::int(777));
                                let result = vm.stack[1];
                                let is_small = num_traits::ToPrimitive::to_i64(&expected);
                                if let Some(small) = is_small {
                                    assert_eq!(result, Value::int(small));
                                } else {
                                    assert_eq!(vm.heap.as_large_int(result.as_obj().unwrap()), Some(&expected));
                                }
                                #[cfg(feature = "runtime-counters")]
                                {
                                    let c = vm.runtime_counters.runtime_intrinsic.operation(operation.name()).unwrap();
                                    let immediate = a.as_int().is_some() && b.as_int().is_some();
                                    assert_eq!(c.fast_hits, u64::from(immediate));
                                    assert_eq!(c.slow_lane_hits, u64::from(!immediate));
                                    assert_eq!(c.generic_fallbacks, 0);
                                    assert_eq!(c.allocations, u64::from(is_small.is_none()));
                                    assert_eq!(c.overflow_promotions, u64::from(immediate && is_small.is_none()));
                                    assert_eq!(vm.heap.counters.total_allocations - allocs, u64::from(is_small.is_none()));
                                }
                            }
                            Err(int_kernel::IntKernelError::BitLimit) => {
                                let err = actual.expect_err("semantic lane bit-limit failure must not miss");
                                assert!(format!("{err:?}").contains("limit") || format!("{err:?}").contains("bit"), "{err:?}");
                                #[cfg(feature = "runtime-counters")]
                                {
                                    let c = vm.runtime_counters.runtime_intrinsic.operation(operation.name()).unwrap();
                                    assert_eq!((c.fast_hits, c.slow_lane_hits, c.generic_fallbacks), (0, 0, 0));
                                }
                            }
                            Err(other) => panic!("unexpected oracle failure {other:?}"),
                        }
                        // Both heap operand magnitudes must remain unchanged.
                        for (value, original) in [(a, &numbers[i]), (b, &numbers[j])] {
                            if let Some(id) = value.as_obj() {
                                assert_eq!(vm.heap.as_large_int(id), Some(original));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn complete_int_comparison_preserves_all_carriers_and_allocates_nothing() {
        use RuntimeIntrinsicOperation as Op;
        use std::cmp::Ordering;
        let mut vm = VM::new();
        // Include a noncanonical, deliberately unnormalized heap Int to
        // ensure mixed comparisons do not assume every heap Int exceeds i64.
        let integers = [
            BigInt::from(i64::MIN) - 1u32,
            BigInt::from(i64::MIN),
            BigInt::from(-1),
            BigInt::from(0),
            BigInt::from(1),
            BigInt::from(i64::MAX),
            BigInt::from(i64::MAX) + 1u32,
            BigInt::from(1u32) << 4096usize,
            -(BigInt::from(1u32) << 4096usize),
        ];
        let mut values = vec![];
        for number in &integers {
            values.push((Value::obj(vm.heap.alloc(Object::LargeInt(number.clone()))), number));
            if let Some(small) = num_traits::ToPrimitive::to_i64(number) {
                values.push((Value::int(small), number));
            }
        }
        for operation in [
            Op::NumberLess,
            Op::NumberLessEqual,
            Op::NumberGreater,
            Op::NumberGreaterEqual,
            Op::NumberCompare,
        ] {
            let (callable, binding) = RuntimeIntrinsicRegistry::canonical()
                .iter_callables()
                .find(|(_, b)| b.operation == operation)
                .unwrap();
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.coverage = RuntimeIntrinsicCoverage::CompleteSemanticDomain;
            proof.orientation = None;
            let mut chunk = Chunk::new();
            chunk.executable_semantics.add_runtime_intrinsic_proof(proof, SourceRange::default()).unwrap();
            chunk.materialize_runtime_intrinsics().unwrap();
            let resolved = chunk.resolved_runtime_intrinsic(0).unwrap();
            assert!(resolved.flags.is_guarded() && resolved.flags.is_complete_domain());
            #[cfg(feature = "runtime-counters")]
            vm.runtime_counters.reset();
            #[cfg(feature = "runtime-counters")]
            let mut fast = 0;
            #[cfg(feature = "runtime-counters")]
            let mut slow = 0;
            for &(a, ai) in &values {
                for &(b, bi) in &values {
                    let order = ai.cmp(bi);
                    let expected = match operation {
                        Op::NumberLess => Value::bool(order == Ordering::Less),
                        Op::NumberLessEqual => Value::bool(order != Ordering::Greater),
                        Op::NumberGreater => Value::bool(order == Ordering::Greater),
                        Op::NumberGreaterEqual => Value::bool(order != Ordering::Less),
                        Op::NumberCompare => crate::primitive::number::ordering_result(&vm, Some(order)).unwrap(),
                        _ => unreachable!(),
                    };
                    vm.stack.clear();
                    vm.stack.extend([Value::int(777), a, b]);
                    let live = vm.heap.live_count();
                    #[cfg(feature = "runtime-counters")]
                    let allocs = vm.heap.counters.total_allocations;
                    crate::vm::intrinsic_test_probe::take();
                    vm.execute_try_runtime_intrinsic(&chunk, 0, 2, 1).unwrap();
                    assert_eq!(crate::vm::intrinsic_test_probe::take(), Default::default());
                    assert_eq!(vm.stack.as_slice(), &[Value::int(777), expected], "{operation:?}: {ai} vs {bi}");
                    assert_eq!(vm.heap.live_count(), live);
                    #[cfg(feature = "runtime-counters")]
                    assert_eq!(vm.heap.counters.total_allocations, allocs);
                    #[cfg(feature = "runtime-counters")]
                    if a.as_int().is_some() && b.as_int().is_some() {
                        fast += 1;
                    } else {
                        slow += 1;
                    }
                }
            }
            #[cfg(feature = "runtime-counters")]
            {
                let c = vm.runtime_counters.runtime_intrinsic.operation(operation.name()).unwrap();
                assert_eq!(c.fast_hits, fast);
                assert_eq!(c.slow_lane_hits, slow);
                assert_eq!(c.attempts, fast + slow);
                assert_eq!(c.generic_fallbacks, 0);
                assert_eq!(c.allocations, 0);
            }
            // A raw Float and both immediate and heap-backed Some are outside
            // the guarded integer domain. Leave the complete operand window.
            for outside in [Value::float(3.0), Value::int(3).wrap_some().unwrap(), values[0].0.wrap_some().unwrap()] {
                for operands in [[outside, Value::int(7)], [Value::int(7), outside]] {
                    vm.stack = operands.to_vec();
                    assert_eq!(vm.execute_resolved_stack_intrinsic(resolved, 2).unwrap(), RuntimeIntrinsicOutcome::Miss);
                    assert_eq!(vm.stack, operands);
                }
            }
        }
    }

    #[test]
    fn int_compare_publishes_exact_immediate_singletons_without_allocation() {
        let mut vm = VM::new();
        let (callable, binding) = RuntimeIntrinsicRegistry::canonical()
            .iter_callables()
            .find(|(_, entry)| entry.operation == RuntimeIntrinsicOperation::NumberCompare)
            .expect("canonical NumberCompare binding");
        let mut proof = number_mul_proof();
        proof.operation = binding.operation;
        proof.callable = callable.clone();
        proof.native_key = binding.native_key;
        let mut chunk = Chunk::new();
        chunk.executable_semantics.add_runtime_intrinsic_proof(proof, SourceRange::default()).unwrap();
        chunk.materialize_runtime_intrinsics().unwrap();
        for (a, b, selector) in [(i64::MIN, i64::MAX, "less"), (-1, -1, "equal"), (i64::MAX, i64::MIN, "greater")] {
            let expected = crate::primitive::number::ordering_value(&mut vm, selector).unwrap();
            assert!(expected.is_adt_singleton());
            vm.stack.clear();
            vm.stack.extend([Value::int(a), Value::int(b)]);
            let live = vm.heap.live_count();
            #[cfg(feature = "runtime-counters")]
            let allocs = vm.heap.counters.total_allocations;
            crate::vm::intrinsic_test_probe::take();
            vm.execute_try_runtime_intrinsic(&chunk, 0, 2, 1).unwrap();
            assert_eq!(crate::vm::intrinsic_test_probe::take(), Default::default());
            assert_eq!(vm.stack.as_slice(), &[expected]);
            assert_eq!(vm.heap.live_count(), live);
            #[cfg(feature = "runtime-counters")]
            assert_eq!(vm.heap.counters.total_allocations, allocs);
        }
    }

    #[test]
    fn int_mul_overflow_promotes_directly_without_fallback_and_enforces_bit_limit() {
        let mut vm = VM::new();
        let chunk = build_try_mul_chunk(Value::int(i64::MAX), Value::int(i64::MAX), Value::int(-1));
        let result = run_chunk(&mut vm, chunk).expect("overflow promotion should succeed on hit lane");
        let obj = result.as_obj().expect("overflow result must be promoted LargeInt");
        let expected = BigInt::from(i64::MAX) * BigInt::from(i64::MAX);
        assert_eq!(vm.heap.large_int(obj), &expected);

        // Enforcing max_integer_bits = 64 must propagate error directly (NOT jump to miss_offset).
        vm.numeric_policy.max_integer_bits = Some(64);
        let chunk_err = build_try_mul_chunk(Value::int(i64::MAX), Value::int(i64::MAX), Value::int(-1));
        let err = run_chunk(&mut vm, chunk_err).expect_err("bit-limit overflow must raise rather than miss");
        assert!(
            format!("{err:?}").contains("bit") || format!("{err:?}").contains("overflow") || format!("{err:?}").contains("limit"),
            "expected numeric bit-limit error, got {err:?}"
        );
    }

    #[test]
    fn int_mul_miss_preserves_stack_operands_unchanged_for_non_raw_int_values() {
        let mut vm = VM::new();
        let large_int = Value::obj(vm.heap.alloc(Object::LargeInt(BigInt::from(1i128 << 80))));
        let some_int = Value::int(5).wrap_some().expect("wrap Some(Int)");
        let float_val = Value::float(2.5);
        let str_val = Value::obj(vm.heap.alloc_string("not-an-int".into()));

        let carrier = Value::existential(vm.heap.alloc(Object::Existential(Box::new(crate::heap::ExistentialCarrierObject {
            underlying: Value::int(5),
            evidence: crate::typing::conformance_environment::RuntimeExistentialEvidenceId::EMPTY,
        }))));
        let cases = [
            ("Existential lhs", carrier, Value::int(3)),
            ("Existential rhs", Value::int(3), carrier),
            ("LargeInt lhs", large_int, Value::int(3)),
            ("LargeInt rhs", Value::int(3), large_int),
            ("Some(Int) lhs", some_int, Value::int(3)),
            ("Some(Int) rhs", Value::int(3), some_int),
            ("Float lhs", float_val, Value::int(3)),
            ("Float rhs", Value::int(3), float_val),
            ("Object lhs", str_val, Value::int(3)),
        ];

        for (label, lhs, rhs) in cases {
            let mut chunk = Chunk::new();
            let site = chunk
                .executable_semantics
                .add_runtime_intrinsic_proof(number_mul_proof(), SourceRange::default())
                .unwrap();
            chunk.materialize_runtime_intrinsics().unwrap();
            // Push a dummy frame so apply_jump_offset can advance ip.
            let module = vm.create_module("rif_miss", "rif_miss");
            let callable = Rc::new(Callable {
                chunk: chunk.clone(),
                max_slots: 4,
                num_upvalues: 0,
                upvalues: Vec::new(),
                arity: 0,
                parameter_shape: ParameterShape::closure(0, false),
                name_sym: vm.interner.intern("miss_check"),
                local_names: Vec::new(),
            });
            let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
                callable,
                module,
                upvalues: Vec::new(),
                lexical_class: None,
                super_anchor: None,
                foreign_receiver_guard: None,
                needs_intrinsic_context: false,
                intrinsic_context: None,
                bilateral_capture: None,
            })));
            vm.frames.clear();
            let mut frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
            frame.ip = 3;
            vm.frames.push(frame);
            vm.stack.clear();
            vm.stack.push(Value::int(999)); // sentinel below operands
            vm.stack.push(lhs);
            vm.stack.push(rhs);

            crate::vm::intrinsic_test_probe::take();
            vm.execute_try_runtime_intrinsic(&chunk, site, 2, 11).expect("miss must succeed and branch");
            assert_eq!(
                crate::vm::intrinsic_test_probe::take(),
                Default::default(),
                "{label}: guard must not consult generic dispatch/class"
            );
            assert_eq!(vm.frames.last().unwrap().ip, 14, "{label}: ip must advance by miss_offset");
            assert_eq!(
                vm.stack,
                vec![Value::int(999), lhs, rhs],
                "{label}: stack must remain completely unchanged on miss"
            );

            // End-to-end chunk run must return miss_marker (9999).
            let end_to_end = build_try_mul_chunk(lhs, rhs, Value::int(9999));
            let res = run_chunk(&mut vm, end_to_end).expect("end-to-end miss");
            assert_eq!(res.as_int(), Some(9999), "{label}: must take miss branch");
        }
    }

    /// The cold reservation must clear an old lease *before* candidate lookup,
    /// and move open captures above the inserted slots in both directions.
    /// A synthetic chunk intentionally feeds a non-Int receiver to the guard;
    /// this exercises the interpreter contract, not semantic admission.
    #[test]
    fn deferred_miss_clears_stale_world_and_relocates_open_capture() {
        use crate::heap::{ClassObject, InstanceObject, Upvalue};
        use crate::method::{MethodKind, MethodObject, PrimitiveFn, Signature, SignatureKind};

        let mut vm = VM::new();
        let class = vm.heap.alloc_class(ClassObject::bare("RifColdWorld"));
        let selector = vm.get_or_intern("*(_)");
        let signature = Signature::new(selector, SignatureKind::Method(1), 1);
        let old = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            signature.clone(),
            MethodKind::Primitive(PrimitiveFn::Legacy(|_, _, _| Ok(Value::int(11)))),
        ))));
        vm.heap.class_mut(class).add_method(selector, old);
        vm.publish_dispatch_class(class);
        let receiver = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(class, 0))));
        let mut chunk = Chunk::new();
        let span = SourceRange::default();
        let site = chunk.executable_semantics.add_runtime_intrinsic_proof(number_mul_proof(), span).unwrap();
        let selector = chunk.add_constant(Value::symbol(selector), span).unwrap();
        // The initial stack is [local, captured local, receiver, argument].
        // Insert scratch below the captured local, call the new world, then
        // release both slots and rejoin the hot Return.
        for op in [
            Bytecode::TryRuntimeIntrinsic {
                site,
                operands: 2,
                miss_offset: 1,
            },
            Bytecode::Return,
            Bytecode::ReserveScratchLocal(1),
            Bytecode::ReserveScratchLocal(2),
            Bytecode::TryInvokeExact {
                arity: 1,
                selector,
                missing_offset: 3,
            },
            Bytecode::ReleaseScratchLocal(2),
            Bytecode::ReleaseScratchLocal(1),
            Bytecode::Jump(-7),
            Bytecode::Nil,
            Bytecode::Return,
        ] {
            chunk.add_instruction(op, span);
        }
        chunk.materialize_runtime_intrinsics().unwrap();
        let module = vm.create_module("rif_cold_world", "rif_cold_world");
        let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable: Rc::new(Callable {
                chunk,
                max_slots: 8,
                num_upvalues: 0,
                upvalues: Vec::new(),
                arity: 0,
                parameter_shape: ParameterShape::closure(0, false),
                name_sym: vm.interner.intern("rif_cold_world"),
                local_names: Vec::new(),
            }),
            module,
            upvalues: Vec::new(),
            lexical_class: None,
            super_anchor: None,
            foreign_receiver_guard: None,
            needs_intrinsic_context: false,
            intrinsic_context: None,
            bilateral_capture: None,
        })));
        vm.stack.extend([Value::int(99), Value::int(123), receiver, Value::int(3)]);
        let captured = vm.heap.alloc(Object::Upvalue(Upvalue::Open { fiber: vm.current, slot: 1 }));
        vm.open_upvalues.insert(1, captured);
        let frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        vm.frames.push(frame);
        let lease = vm.begin_bilateral_dispatch_world(span);
        let replacement = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            signature,
            MethodKind::Primitive(PrimitiveFn::Legacy(|vm, _, _| {
                let cell = *vm.open_upvalues.get(&3).expect("capture shifted by both reservations");
                assert!(matches!(vm.heap.upvalue(cell), Upvalue::Open { slot: 3, .. }));
                assert_eq!(vm.stack[3].as_int(), Some(123));
                vm.stack[3] = Value::int(321);
                Ok(Value::int(42))
            })),
        ))));
        let symbol = vm.get_or_intern("*(_)");
        vm.heap.class_mut(class).add_method(symbol, replacement);
        vm.publish_dispatch_class(class);
        assert!(!vm.dispatch_world_capture_is_current(&lease));
        assert_eq!(vm.capture_dispatch_world_for_send_site(span).generation(), lease.generation());
        crate::vm::intrinsic_test_probe::take();
        let result = vm.run_until(0).expect("cold miss must invoke current world");
        let work = crate::vm::intrinsic_test_probe::take();
        assert!(
            work.class > 0 && work.world_method_lookup > 0 && work.method_object > 0 && work.layout > 0 && work.native_context > 0,
            "positive cold structural control: {work:?}"
        );
        assert_eq!(result.as_int(), Some(42));
        assert!(matches!(vm.heap.upvalue(captured), Upvalue::Closed(value) if value.as_int() == Some(321)));
        assert!(vm.open_upvalues.is_empty());
        assert!(vm.bilateral_dispatch_world.is_none());
    }

    /// Execute the actual miss/spill/reload bytecode on non-admitted synthetic
    /// operands. Exhaustion must clear the lease before producing its error;
    /// an ordinary candidate error must propagate (not decline) and unwind
    /// the relocated capture. The enclosing frame survives both transfers.
    #[test]
    fn deferred_miss_exhaustion_and_error_unwind_release_world() {
        use crate::heap::{ClassObject, InstanceObject, Upvalue};
        use crate::method::{MethodKind, MethodObject, PrimitiveFn, Signature, SignatureKind};

        let mut vm = VM::new();
        let module = vm.create_module("rif_cold_error", "rif_cold_error");
        let parent = vm.compile_closure(module, "42\n").expect("parent closure");
        let parent = vm.new_call_frame(parent, CallContext::Module { module }, 0, 0, None);
        vm.frames.push(parent);
        vm.stack.push(Value::int(777));
        let parent_cell = vm.heap.alloc(Object::Upvalue(Upvalue::Open { fiber: vm.current, slot: 0 }));
        vm.open_upvalues.insert(0, parent_cell);
        let class = vm.heap.alloc_class(ClassObject::bare("RifColdError"));
        let raising_selector = vm.get_or_intern("rifRaise(_)");
        let method = vm.heap.alloc(Object::Method(Box::new(MethodObject::new_single(
            Signature::new(raising_selector, SignatureKind::Method(1), 1),
            MethodKind::Primitive(PrimitiveFn::Legacy(|vm, _, _| {
                assert!(vm.bilateral_dispatch_world.is_some());
                let cell = *vm.open_upvalues.get(&4).expect("relocated child capture");
                assert!(matches!(vm.heap.upvalue(cell), Upvalue::Open { slot: 4, .. }));
                vm.stack[4] = Value::int(321);
                Err(RuntimeError::Message("RIF ordinary candidate error".into()).into())
            })),
        ))));
        vm.heap.class_mut(class).add_method(raising_selector, method);
        vm.publish_dispatch_class(class);
        let raising_receiver = Value::obj(vm.heap.alloc(Object::Instance(InstanceObject::new(class, 0))));
        let string_receiver = vm.alloc_string_value("cold miss".into());
        let missing = vm.get_or_intern("rifMissing(_)");
        let multiply = vm.get_or_intern("*(_)");
        for (raises, receiver, candidate) in [(false, string_receiver, missing), (true, raising_receiver, raising_selector)] {
            let mut chunk = Chunk::new();
            let span = SourceRange::default();
            let site = chunk.executable_semantics.add_runtime_intrinsic_proof(number_mul_proof(), span).unwrap();
            let candidate = chunk.add_constant(Value::symbol(candidate), span).unwrap();
            let direct = chunk.add_constant(Value::symbol(multiply), span).unwrap();
            // Frame offset 1; slot 1 is inserted below an existing capture.
            // Reserve/spill/reload exactly like compiler cold lowering.
            for op in [
                Bytecode::TryRuntimeIntrinsic {
                    site,
                    operands: 2,
                    miss_offset: 1,
                }, // 0
                Bytecode::Return,                 // 1
                Bytecode::ReserveScratchLocal(1), // 2
                Bytecode::ReserveScratchLocal(2),
                Bytecode::SetLocal(2),
                Bytecode::Pop,
                Bytecode::SetLocal(1),
                Bytecode::Pop,
                Bytecode::GetLocal(1),
                Bytecode::GetLocal(2),
                Bytecode::TryInvokeExact {
                    arity: 1,
                    selector: candidate,
                    missing_offset: 3,
                }, // 10 -> 14
                Bytecode::ReleaseScratchLocal(2),
                Bytecode::ReleaseScratchLocal(1),
                Bytecode::Jump(-13), // 13 -> 1
                Bytecode::GetLocal(1),
                Bytecode::GetLocal(2),
                Bytecode::RaiseUnsupported {
                    operator: direct,
                    direct,
                    reflected: direct,
                }, // 16
            ] {
                chunk.add_instruction(op, span);
            }
            chunk.materialize_runtime_intrinsics().unwrap();
            let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
                callable: Rc::new(Callable {
                    chunk,
                    max_slots: 8,
                    num_upvalues: 0,
                    upvalues: Vec::new(),
                    arity: 0,
                    parameter_shape: ParameterShape::closure(0, false),
                    name_sym: vm.interner.intern("rif_cold_error"),
                    local_names: Vec::new(),
                }),
                module,
                upvalues: Vec::new(),
                lexical_class: None,
                super_anchor: None,
                foreign_receiver_guard: None,
                needs_intrinsic_context: false,
                intrinsic_context: None,
                bilateral_capture: None,
            })));
            vm.stack.extend([Value::int(99), Value::int(123), receiver, Value::int(3)]);
            let captured = vm.heap.alloc(Object::Upvalue(Upvalue::Open { fiber: vm.current, slot: 2 }));
            vm.open_upvalues.insert(2, captured);
            let frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 1, None);
            vm.frames.push(frame);
            let error = vm.run_until(1).expect_err("cold path must propagate an error");
            if raises {
                assert!(error.to_string().contains("RIF ordinary candidate error"), "{error:?}");
                assert!(vm.bilateral_dispatch_world.is_some(), "owner remains live until unwound");
            } else {
                assert!(error.to_string().contains("unsupported operands"), "{error:?}");
                assert!(vm.bilateral_dispatch_world.is_none(), "exhaustion ends the operation before raising");
            }
            assert!(vm.native_candidate_boundary.is_none());
            assert!(vm.pending_candidate_probe.is_none());
            vm.unwind_to(1, 1);
            assert!(vm.bilateral_dispatch_world.is_none());
            assert_eq!(vm.stack, vec![Value::int(777)]);
            assert_eq!(vm.frames.len(), 1);
            assert_eq!(vm.open_upvalues.len(), 1);
            assert_eq!(vm.open_upvalues.get(&0), Some(&parent_cell));
            assert!(matches!(vm.heap.upvalue(captured), Upvalue::Closed(value) if value.as_int() == Some(if raises {321} else {123})));
        }
    }

    #[test]
    fn runtime_intrinsic_rejects_malformed_site_operand_mismatch_and_guarded_unconditional() {
        let mut vm = VM::new();
        let mut chunk = Chunk::new();
        chunk
            .executable_semantics
            .add_runtime_intrinsic_proof(number_mul_proof(), SourceRange::default())
            .unwrap();
        chunk.materialize_runtime_intrinsics().unwrap();
        vm.stack.clear();
        vm.stack.push(Value::int(2));
        vm.stack.push(Value::int(3));

        // Out-of-bounds site index.
        assert!(vm.execute_try_runtime_intrinsic(&chunk, 1, 2, 0).is_err());
        assert!(vm.execute_runtime_intrinsic(&chunk, 1, 2).is_err());

        // Operand count mismatch.
        assert!(vm.execute_try_runtime_intrinsic(&chunk, 0, 1, 0).is_err());

        // Unconditional RuntimeIntrinsic must reject a Guarded site.
        assert!(vm.execute_runtime_intrinsic(&chunk, 0, 2).is_err());
    }

    #[cfg(feature = "runtime-counters")]
    #[test]
    fn runtime_counters_record_zero_dispatch_overhead_on_fast_hit() {
        let mut vm = VM::new();
        vm.runtime_counters = Default::default();
        let chunk = build_try_mul_chunk(Value::int(9), Value::int(8), Value::int(-1));
        let res = run_chunk(&mut vm, chunk).expect("hit");
        assert_eq!(res.as_int(), Some(72));
        let op = vm
            .runtime_counters
            .runtime_intrinsic
            .by_operation
            .get("NumberMul")
            .expect("NumberMul counter entry");
        assert_eq!(op.attempts, 1);
        assert_eq!(op.fast_hits, 1);
        assert_eq!(op.representation_misses, 0);
        assert_eq!(op.generic_fallbacks, 0);
        assert_eq!(op.overflow_promotions, 0);
        assert_eq!(vm.runtime_counters.frame.native_activations, 0);
    }

    #[cfg(feature = "runtime-counters")]
    #[test]
    fn wrapper_elision_policy_denies_active_execution_control_without_representation_miss() {
        use crate::vm::execution_control::{ExecutionBudget, ExecutionCancellation};

        let mut vm = VM::new();
        let bytes = vm.heap.alloc_bytes(crate::heap::BytesObject::from_vec(vec![10, 20, 30]));
        let bytes_val = Value::obj(bytes);

        let mut chunk = Chunk::new();
        let registry = RuntimeIntrinsicRegistry::canonical();
        let bytes_binding = registry
            .iter_callables()
            .find(|(_, entry)| entry.operation == RuntimeIntrinsicOperation::BytesSize)
            .expect("BytesSize binding")
            .1;
        let contract = registry
            .execution_lane_contract(bytes_binding, RuntimeIntrinsicFastShape::BytesObject, RuntimeIntrinsicCoverage::FastShapeOnly)
            .expect("BytesSize contract");
        let base_flags = RuntimeIntrinsicExecutionFlags::from_lane_contract(
            RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::BytesObject),
            RuntimeIntrinsicCoverage::FastShapeOnly,
            contract,
        );
        let wrapper_flags = RuntimeIntrinsicExecutionFlags(base_flags.bits() | RuntimeIntrinsicExecutionFlags::CERTIFIED_WRAPPER);
        chunk.resolved_runtime_intrinsics.push(ResolvedRuntimeIntrinsic {
            executor: RuntimeIntrinsicExecutor::BytesSize,
            input_plan: RuntimeIntrinsicInputPlan::Stack,
            flags: wrapper_flags,
        });
        chunk.constants = vec![bytes_val, Value::int(99)];
        chunk.code = vec![
            Bytecode::Constant(0),
            Bytecode::TryRuntimeIntrinsic {
                site: 0,
                operands: 1,
                miss_offset: 1,
            },
            Bytecode::Return,
            Bytecode::Return,
        ];

        // 1. Without execution control, wrapper elision succeeds and records wrapper_elisions.
        vm.runtime_counters = Default::default();
        let res = run_chunk(&mut vm, chunk.clone()).expect("hit");
        assert_eq!(res.as_int(), Some(3));
        let op = vm.runtime_counters.runtime_intrinsic.operation("BytesSize").expect("BytesSize");
        assert_eq!(op.attempts, 1);
        assert_eq!(op.fast_hits, 1);
        assert_eq!(op.wrapper_elisions, 1);
        assert_eq!(op.wrapper_policy_denials, 0);
        assert_eq!(op.representation_misses, 0);
        assert_eq!(op.generic_fallbacks, 0);

        // 2. With active execution control, wrapper elision is denied and falls back without counting a representation miss.
        vm.set_execution_control(
            ExecutionBudget {
                max_steps: Some(100),
                ..Default::default()
            },
            ExecutionCancellation::new(),
        );
        vm.runtime_counters = Default::default();
        let fallback_res = run_chunk(&mut vm, chunk.clone()).expect("miss fallback");
        assert_eq!(fallback_res, bytes_val, "miss must leave original operand intact on stack");
        let op = vm.runtime_counters.runtime_intrinsic.operation("BytesSize").expect("BytesSize");
        assert_eq!(op.attempts, 1);
        assert_eq!(op.fast_hits, 0);
        assert_eq!(op.wrapper_elisions, 0);
        assert_eq!(op.wrapper_policy_denials, 1);
        assert_eq!(op.representation_misses, 0);
        assert_eq!(op.generic_fallbacks, 1);

        // 3. With execution control cleared and wrong carrier, counts representation_misses (not policy denial).
        vm.clear_execution_control();
        vm.runtime_counters = Default::default();
        let mut wrong_chunk = chunk.clone();
        wrong_chunk.code[0] = Bytecode::Constant(1);
        let wrong_carrier = Value::int(99);
        let miss_res = run_chunk(&mut vm, wrong_chunk).expect("wrong carrier miss");
        assert_eq!(miss_res, wrong_carrier);
        let op = vm.runtime_counters.runtime_intrinsic.operation("BytesSize").expect("BytesSize");
        assert_eq!(op.attempts, 1);
        assert_eq!(op.wrapper_policy_denials, 0);
        assert_eq!(op.representation_misses, 1);
        assert_eq!(op.generic_fallbacks, 1);

        // 4. Unconditional RuntimeIntrinsic must reject CERTIFIED_WRAPPER.
        vm.stack = vec![bytes_val];
        assert!(vm.execute_runtime_intrinsic(&chunk, 0, 1).is_err());
    }
}
