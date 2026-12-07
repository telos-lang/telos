//! Compact hot-path execution substrate for admitted runtime intrinsics (`RIF-002`).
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
    RuntimeIntrinsicCoverage, RuntimeIntrinsicExecutionLaneContract, RuntimeIntrinsicFastShape, RuntimeIntrinsicOperation,
    RuntimeRepresentationProof,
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
    BytesSize,
    BytesRawAt,
    ListRawAt,
    ArrayRawAt,
    VectorRawAt,
    SliceRawAt,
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
            Self::BytesSize => RuntimeIntrinsicOperation::BytesSize,
            Self::BytesRawAt => RuntimeIntrinsicOperation::BytesRawAt,
            Self::ListRawAt => RuntimeIntrinsicOperation::ListRawAt,
            Self::ArrayRawAt => RuntimeIntrinsicOperation::ArrayRawAt,
            Self::VectorRawAt => RuntimeIntrinsicOperation::VectorRawAt,
            Self::SliceRawAt => RuntimeIntrinsicOperation::SliceRawAt,
        }
    }

    #[inline]
    pub const fn fast_shape(self) -> RuntimeIntrinsicFastShape {
        match self {
            Self::IntMulI64 | Self::IntAddI64 | Self::IntSubI64 | Self::IntLessI64 | Self::IntLessEqualI64 | Self::IntGreaterI64 | Self::IntGreaterEqualI64 | Self::IntCompareI64 | Self::IntFloorDivI64 | Self::IntModI64 => RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
            Self::FloatMul | Self::FloatAdd | Self::FloatSub | Self::FloatLess | Self::FloatLessEqual | Self::FloatGreater | Self::FloatGreaterEqual | Self::FloatCompare => RuntimeIntrinsicFastShape::FloatFloat,
            Self::FloatIsFinite | Self::FloatIsNaN | Self::FloatIsInfinite | Self::FloatAbs => RuntimeIntrinsicFastShape::Float,
            Self::BoolNot => RuntimeIntrinsicFastShape::Bool,
            Self::CharCodePoint | Self::CharUtf8Length | Self::CharIsAscii | Self::CharIsAsciiDigit | Self::CharIsAsciiAlphabetic | Self::CharIsAsciiLowercase | Self::CharIsAsciiUppercase | Self::CharIsAsciiAlphanumeric | Self::CharIsAsciiHexDigit | Self::CharIsWhitespace | Self::CharIsControl | Self::CharHash => RuntimeIntrinsicFastShape::Char,
            Self::OptionIsSome | Self::OptionIsNone => RuntimeIntrinsicFastShape::OptionCarrier,
            Self::StringByteCount | Self::StringHash => RuntimeIntrinsicFastShape::StringObject,
            Self::StringByteAt | Self::StringIsCharBoundary => RuntimeIntrinsicFastShape::StringObjectImmediateInt,
            Self::StringRawEquals => RuntimeIntrinsicFastShape::StringObjectStringObject,
            Self::ListLength => RuntimeIntrinsicFastShape::ListObject,
            Self::ArrayLength => RuntimeIntrinsicFastShape::ArrayObject,
            Self::VectorLength => RuntimeIntrinsicFastShape::VectorObject,
            Self::SliceLength => RuntimeIntrinsicFastShape::SliceObject,
            Self::TupleSize => RuntimeIntrinsicFastShape::TupleValue,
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

/// Runtime-local operand acquisition plan (`RIF-D027`, `RIF-011`).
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
    /// Replay the logical producer window on a miss. Local reads use the
    /// same frame-relative indexing and ordered stack semantics as GetLocal.
    /// This helper is also the reference implementation for future direct
    /// acquisition; it deliberately does not skip live execution boundaries.
    #[allow(dead_code)] // exercised by reference tests until RTO-008 authorizes execution
    pub(crate) fn reconstruct(self, stack: &mut Vec<Value>, stack_offset: usize, constants: &[Value]) -> Result<(), RuntimeError> {
        fn local(stack: &[Value], offset: usize, slot: u16) -> Result<Value, RuntimeError> {
            offset.checked_add(usize::from(slot)).and_then(|index| stack.get(index)).copied()
                .ok_or_else(|| RuntimeError::Internal(format!("Local variable slot {slot} out of bounds")))
        }
        fn constant(constants: &[Value], slot: u16) -> Result<Value, RuntimeError> {
            constants.get(usize::from(slot)).copied().ok_or_else(|| RuntimeError::Internal("intrinsic constant out of bounds".into()))
        }
        let first = match self {
            Self::UnaryLocal(a) | Self::BinaryLocalLocal(a, _) | Self::BinaryLocalConst(a, _) => local(stack, stack_offset, a)?,
            Self::BinaryConstLocal(a, _) => constant(constants, a)?,
        };
        stack.push(first);
        let second = match self {
            Self::UnaryLocal(_) => return Ok(()),
            Self::BinaryLocalLocal(_, b) | Self::BinaryConstLocal(_, b) => local(stack, stack_offset, b)?,
            Self::BinaryLocalConst(_, b) => constant(constants, b)?,
        };
        stack.push(second);
        Ok(())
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

/// Shared default-deny policy for physical dispatch elision. RTO-008 must
/// establish execution-control, reactor/GC and debugger legality before
/// enabling this hook. Candidate discovery alone cannot grant permission.
pub(crate) const fn intrinsic_batching_allowed() -> bool {
    false
}

impl Chunk {
    /// Runtime-local candidate discovery on an already-materialized chunk.
    /// No code mutation, no portable changes, no per-instruction VM overhead.
    pub(crate) fn intrinsic_transform_candidates(&self) -> Vec<IntrinsicTransformCandidate> {
        use crate::bytecode::Bytecode;
        if self.resolved_runtime_intrinsics.is_empty() { return Vec::new(); }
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
                    let Some(miss) = target(ip, miss_offset) else { continue; };
                    (site, operands, Some(miss))
                }
                Bytecode::RuntimeIntrinsic { site, operands } => (site, operands, None),
                _ => continue,
            };
            let Some(resolved) = self.resolved_runtime_intrinsic(site) else { continue; };
            if operands != resolved.executor.expected_operands() || self.has_intrinsic_transform_metadata(ip) {
                continue;
            }
            let input = if resolved.flags.contains(RuntimeIntrinsicExecutionFlags::INPUT_QUICKENABLE) && !barrier(ip) {
                match operands {
                    1 if ip >= 1 && !self.has_intrinsic_transform_metadata(ip - 1) => match self.code[ip-1] {
                        Bytecode::GetLocal(a) => Some(IntrinsicProducerPlan::UnaryLocal(a)),
                        _ => None,
                    },
                    2 if ip >= 2 && !barrier(ip - 1) && !self.has_intrinsic_transform_metadata(ip - 2) => match (self.code[ip-2], self.code[ip-1]) {
                        (Bytecode::GetLocal(a), Bytecode::GetLocal(b)) => Some(IntrinsicProducerPlan::BinaryLocalLocal(a,b)),
                        (Bytecode::GetLocal(a), Bytecode::Constant(b)) if usize::from(b) < self.constants.len() => Some(IntrinsicProducerPlan::BinaryLocalConst(a,b)),
                        (Bytecode::Constant(a), Bytecode::GetLocal(b)) if usize::from(a) < self.constants.len() => Some(IntrinsicProducerPlan::BinaryConstLocal(a,b)),
                        _ => None,
                    },
                    _ => None,
                }
            } else { None };
            let false_branch_ip = if resolved.flags.contains(RuntimeIntrinsicExecutionFlags::BRANCH_FUSIBLE)
                && !barrier(ip + 1) {
                match self.code.get(ip + 1) {
                    Some(Bytecode::JumpIfFalse(offset)) => target(ip + 1, *offset),
                    _ => None,
                }
            } else { None };
            if input.is_some() || false_branch_ip.is_some() {
                result.push(IntrinsicTransformCandidate {
                    head_ip: if input.is_some() { ip - usize::from(operands) } else { ip },
                    intrinsic_ip: ip, site, input, miss_ip, false_branch_ip,
                });
            }
        }
        result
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

/// Resolves one validated [`ExecutableRuntimeIntrinsicProof`] into its compact
/// hot [`ResolvedRuntimeIntrinsic`] using the trusted canonical registry and
/// exact execution-lane contract.
pub(crate) fn resolve_runtime_intrinsic(proof: &ExecutableRuntimeIntrinsicProof) -> Result<ResolvedRuntimeIntrinsic, RuntimeError> {
    let registry = telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry::canonical();
    let binding = match proof.authority {
        telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::ExactCallable => {
            registry.binding_for_callable(&proof.callable).ok_or_else(|| {
                RuntimeError::Internal(format!(
                    "runtime intrinsic proof references unregistered callable {:?}",
                    proof.callable
                ))
            })?
        }
        telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::CertifiedWrapper => {
            if !proof.representation.is_guarded() {
                return Err(RuntimeError::Internal(
                    "certified-wrapper runtime intrinsic proof must remain guarded".into(),
                ));
            }
            let cert = proof.wrapper_certificate.as_ref().ok_or_else(|| {
                RuntimeError::Internal("certified-wrapper runtime intrinsic proof is missing its wrapper certificate".into())
            })?;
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
        (RuntimeIntrinsicOperation::NumberAdd, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain) => RuntimeIntrinsicExecutor::IntAddI64,
        (RuntimeIntrinsicOperation::NumberSub, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain) => RuntimeIntrinsicExecutor::IntSubI64,
        (RuntimeIntrinsicOperation::NumberLess, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain) => RuntimeIntrinsicExecutor::IntLessI64,
        (RuntimeIntrinsicOperation::NumberLessEqual, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain) => RuntimeIntrinsicExecutor::IntLessEqualI64,
        (RuntimeIntrinsicOperation::NumberGreater, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain) => RuntimeIntrinsicExecutor::IntGreaterI64,
        (RuntimeIntrinsicOperation::NumberGreaterEqual, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain) => RuntimeIntrinsicExecutor::IntGreaterEqualI64,
        (RuntimeIntrinsicOperation::NumberCompare, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly | RuntimeIntrinsicCoverage::CompleteSemanticDomain) => RuntimeIntrinsicExecutor::IntCompareI64,
        (RuntimeIntrinsicOperation::NumberMul, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatMul,
        (RuntimeIntrinsicOperation::NumberAdd, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatAdd,
        (RuntimeIntrinsicOperation::NumberSub, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatSub,
        (RuntimeIntrinsicOperation::NumberLess, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatLess,
        (RuntimeIntrinsicOperation::NumberLessEqual, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatLessEqual,
        (RuntimeIntrinsicOperation::NumberGreater, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatGreater,
        (RuntimeIntrinsicOperation::NumberGreaterEqual, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatGreaterEqual,
        (RuntimeIntrinsicOperation::NumberCompare, RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatCompare,
        (RuntimeIntrinsicOperation::FloatIsFinite, RuntimeIntrinsicFastShape::Float, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatIsFinite,
        (RuntimeIntrinsicOperation::FloatIsNaN, RuntimeIntrinsicFastShape::Float, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatIsNaN,
        (RuntimeIntrinsicOperation::FloatIsInfinite, RuntimeIntrinsicFastShape::Float, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatIsInfinite,
        (RuntimeIntrinsicOperation::FloatAbs, RuntimeIntrinsicFastShape::Float, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::FloatAbs,
        (RuntimeIntrinsicOperation::BoolNot, RuntimeIntrinsicFastShape::Bool, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::BoolNot,
        (RuntimeIntrinsicOperation::CharCodePoint, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharCodePoint,
        (RuntimeIntrinsicOperation::CharUtf8Length, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharUtf8Length,
        (RuntimeIntrinsicOperation::CharIsAscii, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsAscii,
        (RuntimeIntrinsicOperation::CharIsAsciiDigit, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsAsciiDigit,
        (RuntimeIntrinsicOperation::CharIsAsciiAlphabetic, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsAsciiAlphabetic,
        (RuntimeIntrinsicOperation::CharIsAsciiLowercase, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsAsciiLowercase,
        (RuntimeIntrinsicOperation::CharIsAsciiUppercase, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsAsciiUppercase,
        (RuntimeIntrinsicOperation::CharIsAsciiAlphanumeric, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsAsciiAlphanumeric,
        (RuntimeIntrinsicOperation::CharIsAsciiHexDigit, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsAsciiHexDigit,
        (RuntimeIntrinsicOperation::CharIsWhitespace, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsWhitespace,
        (RuntimeIntrinsicOperation::CharIsControl, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharIsControl,
        (RuntimeIntrinsicOperation::CharHash, RuntimeIntrinsicFastShape::Char, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::CharHash,
        (RuntimeIntrinsicOperation::NumberFloorDiv, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::IntFloorDivI64,
        (RuntimeIntrinsicOperation::NumberMod, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::IntModI64,
        (RuntimeIntrinsicOperation::OptionIsSome, RuntimeIntrinsicFastShape::OptionCarrier, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::OptionIsSome,
        (RuntimeIntrinsicOperation::OptionIsNone, RuntimeIntrinsicFastShape::OptionCarrier, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::OptionIsNone,
        (RuntimeIntrinsicOperation::StringByteCount, RuntimeIntrinsicFastShape::StringObject, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::StringByteCount,
        (RuntimeIntrinsicOperation::StringHash, RuntimeIntrinsicFastShape::StringObject, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::StringHash,
        (RuntimeIntrinsicOperation::StringByteAt, RuntimeIntrinsicFastShape::StringObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::StringByteAt,
        (RuntimeIntrinsicOperation::StringIsCharBoundary, RuntimeIntrinsicFastShape::StringObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::StringIsCharBoundary,
        (RuntimeIntrinsicOperation::StringRawEquals, RuntimeIntrinsicFastShape::StringObjectStringObject, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::StringRawEquals,
        (RuntimeIntrinsicOperation::ListLength, RuntimeIntrinsicFastShape::ListObject, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::ListLength,
        (RuntimeIntrinsicOperation::ArrayLength, RuntimeIntrinsicFastShape::ArrayObject, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::ArrayLength,
        (RuntimeIntrinsicOperation::VectorLength, RuntimeIntrinsicFastShape::VectorObject, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::VectorLength,
        (RuntimeIntrinsicOperation::SliceLength, RuntimeIntrinsicFastShape::SliceObject, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::SliceLength,
        (RuntimeIntrinsicOperation::TupleSize, RuntimeIntrinsicFastShape::TupleValue, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::TupleSize,
        (RuntimeIntrinsicOperation::BytesSize, RuntimeIntrinsicFastShape::BytesObject, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::BytesSize,
        (RuntimeIntrinsicOperation::BytesRawAt, RuntimeIntrinsicFastShape::BytesObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::BytesRawAt,
        (RuntimeIntrinsicOperation::ListRawAt, RuntimeIntrinsicFastShape::ListObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::ListRawAt,
        (RuntimeIntrinsicOperation::ArrayRawAt, RuntimeIntrinsicFastShape::ArrayObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::ArrayRawAt,
        (RuntimeIntrinsicOperation::VectorRawAt, RuntimeIntrinsicFastShape::VectorObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::VectorRawAt,
        (RuntimeIntrinsicOperation::SliceRawAt, RuntimeIntrinsicFastShape::SliceObjectImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly) => RuntimeIntrinsicExecutor::SliceRawAt,
        _ => {
            return Err(RuntimeError::Internal(format!(
                "no runtime intrinsic executor implemented for ({:?}, {:?}, {:?})",
                proof.operation, shape, proof.coverage
            )));
        }
    };
    let mut flags = RuntimeIntrinsicExecutionFlags::from_lane_contract(proof.representation, proof.coverage, contract);
    if matches!(proof.authority, telos_common::runtime_intrinsic::RuntimeIntrinsicAuthoritySpec::CertifiedWrapper) {
        flags = RuntimeIntrinsicExecutionFlags(flags.bits() | RuntimeIntrinsicExecutionFlags::CERTIFIED_WRAPPER);
    }
    Ok(ResolvedRuntimeIntrinsic {
        executor,
        input_plan: RuntimeIntrinsicInputPlan::Stack,
        flags,
    })
}

impl VM {
    /// Conservative wrapper-elision legality policy (`RIF-006`).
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
    pub(crate) fn execute_try_runtime_intrinsic(
        &mut self,
        chunk: &Chunk,
        site: u16,
        operands: u8,
        miss_offset: i32,
    ) -> PhResult<()> {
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
        self.runtime_counters
            .runtime_intrinsic
            .record_attempt(resolved.executor.counter_name());

        if resolved.flags.is_certified_wrapper() && !self.wrapper_elision_is_legal() {
            #[cfg(feature = "runtime-counters")]
            {
                let op_name = resolved.executor.counter_name();
                self.runtime_counters
                    .runtime_intrinsic
                    .record_wrapper_policy_denial(op_name);
                self.runtime_counters
                    .runtime_intrinsic
                    .record_generic_fallback(op_name);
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
                    self.runtime_counters
                        .runtime_intrinsic
                        .record_representation_miss(op_name);
                    self.runtime_counters.runtime_intrinsic.record_generic_fallback(op_name);
                }
                self.apply_jump_offset(miss_offset);
            }
        }
        Ok(())
    }

    /// Out-of-line handler for unconditional [`Bytecode::RuntimeIntrinsic`].
    ///
    /// CanonicalDomain validates the callable domain, not arbitrary producer
    /// values in source-free bytecode. Until operand provenance is independently
    /// verified, the physical representation check remains mandatory. A
    /// mismatch is an invariant failure, never reinterpretation or redispatch.
    #[inline(never)]
    pub(crate) fn execute_runtime_intrinsic(&mut self, chunk: &Chunk, site: u16, operands: u8) -> PhResult<()> {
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
        self.runtime_counters
            .runtime_intrinsic
            .record_attempt(resolved.executor.counter_name());

        let outcome = self.execute_resolved_stack_intrinsic(resolved, operands)?;
        match outcome {
            RuntimeIntrinsicOutcome::Hit(result) => {
                let len = self.stack.len();
                let arity = usize::from(operands);
                self.stack[len - arity] = result;
                self.stack.truncate(len - arity + 1);
                #[cfg(feature = "runtime-counters")]
                self.runtime_counters
                    .runtime_intrinsic
                    .record_fast_hit(resolved.executor.counter_name());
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
    fn execute_resolved_stack_intrinsic(
        &mut self,
        resolved: ResolvedRuntimeIntrinsic,
        operands: u8,
    ) -> PhResult<RuntimeIntrinsicOutcome> {
        let arity = usize::from(operands);
        let len = self.stack.len();
        if len < arity {
            return Err(RuntimeError::Internal("runtime intrinsic stack underflow".into()).into());
        }
        match resolved.input_plan {
            RuntimeIntrinsicInputPlan::Stack => {
                if resolved.executor.fast_shape() == RuntimeIntrinsicFastShape::Float {
                    let Some(value) = self.stack[len - 1].as_raw_float() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                    let result = match resolved.executor {
                        RuntimeIntrinsicExecutor::FloatIsFinite => Value::bool(value.is_finite()),
                        RuntimeIntrinsicExecutor::FloatIsNaN => Value::bool(value.is_nan()),
                        RuntimeIntrinsicExecutor::FloatIsInfinite => Value::bool(value.is_infinite()),
                        RuntimeIntrinsicExecutor::FloatAbs => crate::primitive::float::float_abs_kernel(value),
                        _ => unreachable!("resolved unary Float lane must have unary executor"),
                    };
                    return Ok(RuntimeIntrinsicOutcome::Hit(result));
                }
                if resolved.executor.fast_shape() == RuntimeIntrinsicFastShape::Bool {
                    let Some(value) = self.stack[len - 1].as_raw_bool() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                    return Ok(RuntimeIntrinsicOutcome::Hit(Value::bool(!value)));
                }
                if resolved.executor.fast_shape() == RuntimeIntrinsicFastShape::Char {
                    let Some(value) = self.stack[len - 1].as_raw_char() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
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
                if !matches!(resolved.executor.fast_shape(), RuntimeIntrinsicFastShape::ImmediateIntImmediateInt | RuntimeIntrinsicFastShape::FloatFloat) {
                    return self.execute_structural_intrinsic(resolved.executor, arity);
                }
                let lhs = self.stack[len - 2];
                let rhs = self.stack[len - 1];
                if resolved.executor.fast_shape() == RuntimeIntrinsicFastShape::FloatFloat {
                    let Some((a,b)) = Value::as_raw_float_pair(lhs,rhs) else { return Ok(RuntimeIntrinsicOutcome::Miss); };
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
                let Some((a, b)) = Value::as_raw_int_pair(lhs, rhs) else {
                    return if resolved.flags.is_complete_domain() {
                        self.execute_complete_int_lane(resolved.executor,lhs,rhs)
                    } else { Ok(RuntimeIntrinsicOutcome::Miss) };
                };
                // Both operands remain rooted throughout allocating overflow promotion.
                let result = match resolved.executor {
                    RuntimeIntrinsicExecutor::IntMulI64 => crate::primitive::number::int_mul_i64_kernel(self, a, b)?,
                    RuntimeIntrinsicExecutor::IntAddI64 => crate::primitive::number::int_add_i64_kernel(self, a, b)?,
                    RuntimeIntrinsicExecutor::IntSubI64 => crate::primitive::number::int_sub_i64_kernel(self, a, b)?,
                    RuntimeIntrinsicExecutor::IntLessI64 => Value::bool(a < b),
                    RuntimeIntrinsicExecutor::IntLessEqualI64 => Value::bool(a <= b),
                    RuntimeIntrinsicExecutor::IntGreaterI64 => Value::bool(a > b),
                    RuntimeIntrinsicExecutor::IntGreaterEqualI64 => Value::bool(a >= b),
                    RuntimeIntrinsicExecutor::IntCompareI64 => crate::primitive::number::ordering_result(self, Some(a.cmp(&b)))?,
                    RuntimeIntrinsicExecutor::IntFloorDivI64 => crate::primitive::number::int_floor_div_i64_kernel(self,a,b)?,
                    RuntimeIntrinsicExecutor::IntModI64 => crate::primitive::number::int_mod_i64_kernel(self,a,b)?,
                    _ => unreachable!("resolved Int lane must have Int executor"),
                };
                Ok(RuntimeIntrinsicOutcome::Hit(result))
            }
        }
    }

    /// Cold borrowed semantic lane. The original operands stay rooted
    /// on the VM stack. Comparison never allocates, arithmetic publishes only
    /// a canonical normalized result after all operand borrows have ended.
    #[cold]
    #[inline(never)]
    fn execute_complete_int_lane(&mut self, executor: RuntimeIntrinsicExecutor, lhs: Value, rhs: Value) -> PhResult<RuntimeIntrinsicOutcome> {
        use crate::primitive::number::{borrowed_int_arithmetic, IntBinaryOp};
        let arithmetic = match executor {
            RuntimeIntrinsicExecutor::IntAddI64 => Some(IntBinaryOp::Add),
            RuntimeIntrinsicExecutor::IntSubI64 => Some(IntBinaryOp::Sub),
            RuntimeIntrinsicExecutor::IntMulI64 => Some(IntBinaryOp::Mul),
            _ => None,
        };
        if let Some(operation) = arithmetic {
            return match borrowed_int_arithmetic(self,lhs,rhs,operation) {
                Some(result) => result.map(RuntimeIntrinsicOutcome::SlowHit),
                None => Ok(RuntimeIntrinsicOutcome::Miss),
            };
        }
        let Some(order) = crate::primitive::number::borrowed_int_compare(self,lhs,rhs) else {
            return Ok(RuntimeIntrinsicOutcome::Miss);
        };
        let result = match executor {
            RuntimeIntrinsicExecutor::IntLessI64 => Value::bool(order.is_lt()),
            RuntimeIntrinsicExecutor::IntLessEqualI64 => Value::bool(!order.is_gt()),
            RuntimeIntrinsicExecutor::IntGreaterI64 => Value::bool(order.is_gt()),
            RuntimeIntrinsicExecutor::IntGreaterEqualI64 => Value::bool(!order.is_lt()),
            RuntimeIntrinsicExecutor::IntCompareI64 => crate::primitive::number::ordering_result(self,Some(order))?,
            _ => return Err(RuntimeError::Internal("unsupported complete Int comparison lane".into()).into()),
        };
        Ok(RuntimeIntrinsicOutcome::SlowHit(result))
    }

    #[inline(never)]
    fn execute_structural_intrinsic(&mut self, executor: RuntimeIntrinsicExecutor, arity: usize) -> PhResult<RuntimeIntrinsicOutcome> {
        let len = self.stack.len();
        let receiver = self.stack[len - arity];
        let structural = match executor {
            RuntimeIntrinsicExecutor::OptionIsSome | RuntimeIntrinsicExecutor::OptionIsNone => {
                crate::primitive::option::option_presence_kernel(self,receiver).map(|some| Value::bool(if executor == RuntimeIntrinsicExecutor::OptionIsSome { some } else { !some }))
            },
            RuntimeIntrinsicExecutor::StringByteCount => crate::primitive::string::string_byte_count_kernel(self,receiver),
            RuntimeIntrinsicExecutor::StringHash => crate::primitive::string::string_hash_kernel(self,receiver),
            RuntimeIntrinsicExecutor::ListLength => crate::primitive::list::list_raw_length_kernel(self,receiver),
            RuntimeIntrinsicExecutor::ArrayLength => crate::primitive::array::array_raw_length_kernel(self,receiver),
            RuntimeIntrinsicExecutor::VectorLength => crate::primitive::vector::vector_raw_length_kernel(self,receiver),
            RuntimeIntrinsicExecutor::SliceLength => crate::primitive::slice::slice_raw_length_kernel(self,receiver),
            RuntimeIntrinsicExecutor::TupleSize => crate::primitive::tuple::tuple_raw_size_kernel(self,receiver),
            RuntimeIntrinsicExecutor::BytesSize => crate::primitive::bytes::bytes_raw_size_kernel(self,receiver),
            RuntimeIntrinsicExecutor::BytesRawAt => {
                let Some(index) = self.stack[len - 1].as_int() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_bytes(*id).is_some()) else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                Some(crate::primitive::bytes::bytes_raw_at_immediate_kernel(self, id, index))
            }
            RuntimeIntrinsicExecutor::ListRawAt => {
                let Some(index) = self.stack[len - 1].as_int() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_list(*id).is_some()) else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                Some(crate::primitive::list::list_raw_at_immediate_kernel(self, id, index))
            }
            RuntimeIntrinsicExecutor::ArrayRawAt => {
                let Some(index) = self.stack[len - 1].as_int() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_array(*id).is_some()) else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                Some(crate::primitive::array::array_raw_at_immediate_kernel(self, id, index))
            }
            RuntimeIntrinsicExecutor::VectorRawAt => {
                let Some(index) = self.stack[len - 1].as_int() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_vector(*id).is_some()) else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                Some(crate::primitive::vector::vector_raw_at_immediate_kernel(self, id, index)?)
            }
            RuntimeIntrinsicExecutor::SliceRawAt => {
                let Some(index) = self.stack[len - 1].as_int() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                let Some(id) = receiver.as_obj().filter(|id| self.heap.as_slice(*id).is_some()) else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                Some(crate::primitive::slice::slice_raw_at_immediate_kernel(self, id, index)?)
            }
            RuntimeIntrinsicExecutor::StringByteAt | RuntimeIntrinsicExecutor::StringIsCharBoundary => {
                let Some(index) = self.stack[len-1].as_int() else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                let Some(string) = receiver.as_obj().and_then(|id| self.heap.as_string(id)) else { return Ok(RuntimeIntrinsicOutcome::Miss); };
                let result = if executor == RuntimeIntrinsicExecutor::StringByteAt {
                    crate::primitive::string::string_byte_at_index(string.as_str(),usize::try_from(index).ok())
                } else {
                    crate::primitive::string::string_is_char_boundary_index(string.as_str(),usize::try_from(index).ok())
                };
                crate::vm_counter!(self, string.borrowed_reads);
                Some(result)
            },
            RuntimeIntrinsicExecutor::StringRawEquals => {
                let rhs = self.stack[len-1];
                if receiver.as_obj().and_then(|id| self.heap.as_string(id)).is_none()
                    || rhs.as_obj().and_then(|id| self.heap.as_string(id)).is_none() {
                    return Ok(RuntimeIntrinsicOutcome::Miss);
                }
                Some(Value::bool(receiver.value_eq(&rhs,&self.heap)))
            },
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
    use crate::frame::CallContext;
    use crate::heap::{ClosureObject, Object};
    use crate::modules::semantic_lowering::BilateralOrientation;
    use crate::parameters::ParameterShape;
    use crate::error::VmDriveResult;
    use num_bigint::BigInt;
    use std::rc::Rc;
    use telos_common::runtime_intrinsic::{
        RuntimeIntrinsicAuthoritySpec, RuntimeIntrinsicCoverage, RuntimeIntrinsicFastShape, RuntimeIntrinsicOperation,
        RuntimeRepresentationProof,
    };
    use telos_ast::ast::SourceRange;
    use telos_semantic::runtime_intrinsic::RuntimeIntrinsicRegistry;

    #[test]
    fn intrinsic_candidates_preserve_cfg_provenance_and_miss_order() {
        let mut chunk = Chunk::new();
        let (callable, binding) = RuntimeIntrinsicRegistry::canonical().iter_callables()
            .find(|(_, binding)| binding.operation == RuntimeIntrinsicOperation::NumberLess).unwrap();
        let mut proof = number_mul_proof();
        proof.operation = binding.operation;
        proof.callable = callable.clone();
        proof.native_key = binding.native_key;
        chunk.executable_semantics.add_runtime_intrinsic_proof(proof, SourceRange::default()).unwrap();
        for instruction in [
            Bytecode::GetLocal(0),
            Bytecode::GetLocal(1),
            Bytecode::TryRuntimeIntrinsic { site: 0, operands: 2, miss_offset: 2 },
            Bytecode::JumpIfFalse(2),
            Bytecode::Return,
            Bytecode::Return,
            Bytecode::Return,
        ] {
            chunk.add_instruction(instruction,SourceRange::default());
        }
        chunk.materialize_runtime_intrinsics().unwrap();
        let original = chunk.code.clone();
        let candidates = chunk.intrinsic_transform_candidates();
        assert_eq!(candidates, vec![IntrinsicTransformCandidate {
            head_ip: 0, intrinsic_ip: 2, site: 0,
            input: Some(IntrinsicProducerPlan::BinaryLocalLocal(0,1)),
            miss_ip: Some(5), false_branch_ip: Some(6),
        }]);
        assert_eq!(chunk.code, original);
        assert!(!intrinsic_batching_allowed());
        let mut stack = vec![Value::int(99),Value::float(2.5),Value::int(3)];
        candidates[0].input.unwrap().reconstruct(&mut stack,1,&[]).unwrap();
        assert_eq!(stack, vec![Value::int(99),Value::float(2.5),Value::int(3),Value::float(2.5),Value::int(3)]);
        for (plan, expected) in [
            (IntrinsicProducerPlan::UnaryLocal(0), vec![Value::int(11)]),
            (IntrinsicProducerPlan::BinaryLocalConst(0,0),vec![Value::int(11),Value::int(42)]),
            (IntrinsicProducerPlan::BinaryConstLocal(0,0),vec![Value::int(42),Value::int(11)]),
        ] {
            let mut stack = vec![Value::int(11)];
            plan.reconstruct(&mut stack,0,&[Value::int(42)]).unwrap();
            assert_eq!(&stack[1..],expected.as_slice());
        }
        // Every relative target into an interior defeats that transform.
        let mut targeted = chunk.clone();
        targeted.code[4] = Bytecode::Jump(-4); // target second producer at 1
        assert_eq!(targeted.intrinsic_transform_candidates()[0].input,None);
        targeted.code[4] = Bytecode::Jump(-2); // target consumer at 3
        assert_eq!(targeted.intrinsic_transform_candidates()[0].false_branch_ip,None);
        targeted.code[4] = Bytecode::Return;
        targeted.resolved_call_environments.insert(2,0);
        assert!(targeted.intrinsic_transform_candidates().is_empty());
        targeted.resolved_call_environments.clear();
        targeted.portable_case_trait_sites.push(telos_compiler_artifact::executable::prototype::PortableCaseTraitSiteV1 { instruction:1, operation:0 });
        assert_eq!(targeted.intrinsic_transform_candidates()[0].input,None);
    }

    #[test]
    fn structural_intrinsic_kernels_cover_storage_and_option_carriers() {
        use RuntimeIntrinsicOperation as Op;
        let mut vm = VM::new();
        let list = vm.heap.alloc_list(vec![Value::int(1), Value::int(2)]);
        let array = vm.heap.alloc_array(vec![Value::int(3), Value::int(4)]);
        let vector = vm.heap.alloc_vector(vec![Value::int(5)]);
        let slice = vm.heap.alloc_slice_from_range(array, 0, 1).unwrap();
        let bytes = vm.heap.alloc_bytes(crate::heap::BytesObject::from_vec(vec![1,2,3]));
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
            (Op::StringRawEquals, vec![Value::obj(text),Value::obj(text)], Value::bool(true)),
            (Op::StringByteAt, vec![Value::obj(text),Value::int(1)], Value::int(195).wrap_some().unwrap()),
            (Op::StringIsCharBoundary, vec![Value::obj(text),Value::int(2)], Value::bool(false)),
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
            let (callable,binding) = RuntimeIntrinsicRegistry::canonical().iter_callables()
                .find(|(_, b)| b.operation == operation).expect("canonical structural binding");
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.representation = RuntimeRepresentationProof::Guarded(binding.supported_shapes[0]);
            proof.orientation = None;
            let resolved = resolve_runtime_intrinsic(&proof).unwrap();
            vm.stack = operands.clone();
            assert_eq!(vm.execute_resolved_stack_intrinsic(resolved, operands.len() as u8).unwrap(),RuntimeIntrinsicOutcome::Hit(expected),"{operation:?}");
            assert_eq!(vm.stack,operands,"kernel must not alter the operand window");
            vm.stack = vec![Value::int(123);operands.len()];
            assert_eq!(vm.execute_resolved_stack_intrinsic(resolved,operands.len() as u8).unwrap(),RuntimeIntrinsicOutcome::Miss,"{operation:?}");
        }
        // VectorRawAt and SliceRawAt raise on out-of-range immediate index and miss on non-Int index.
        for (operation, receiver) in [(Op::VectorRawAt, Value::obj(vector)), (Op::SliceRawAt, Value::obj(slice))] {
            let (callable, binding) = RuntimeIntrinsicRegistry::canonical().iter_callables()
                .find(|(_, b)| b.operation == operation).expect("canonical structural binding");
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.representation = RuntimeRepresentationProof::Guarded(binding.supported_shapes[0]);
            proof.orientation = None;
            let resolved = resolve_runtime_intrinsic(&proof).unwrap();
            vm.stack = vec![receiver, Value::int(9)];
            assert!(vm.execute_resolved_stack_intrinsic(resolved, 2).is_err(), "{operation:?} out-of-range must raise");
            vm.stack = vec![receiver, Value::float(0.0)];
            assert_eq!(vm.execute_resolved_stack_intrinsic(resolved, 2).unwrap(), RuntimeIntrinsicOutcome::Miss, "{operation:?} float index must miss");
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

    fn run_chunk(vm: &mut VM, chunk: Chunk) -> VmDriveResult<Value> {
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
        })));
        vm.stack.clear();
        vm.frames.clear();
        let frame = vm.new_call_frame(closure, CallContext::Module { module }, 0, 0, None);
        vm.frames.push(frame);
        vm.run_until(0)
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
        assert_eq!(crate::vm::intrinsic_test_probe::take(), Default::default(), "immediate hit cannot perform any generic structural work");
        assert_eq!(vm.heap.live_count(), before_op, "small Int multiplication must not allocate");
        #[cfg(feature = "runtime-counters")]
        assert_eq!(
            vm.heap.counters.total_allocations, allocations_before,
            "small Int multiplication must not allocate even transient heap objects"
        );
        assert_eq!(vm.stack.len(), 1);
        assert_eq!(vm.stack[0].as_int(), Some(-12345 * 6789));
    }

    #[test]
    fn canonical_domain_unconditional_execution_rejects_wrong_operand_carriers() {
        use telos_common::runtime_intrinsic::RuntimeRepresentationGuaranteeBasis as Basis;
        let mut vm = VM::new();
        for (operation, shape, valid, expected) in [
            (RuntimeIntrinsicOperation::BoolNot, RuntimeIntrinsicFastShape::Bool, Value::bool(false), Value::bool(true)),
            (RuntimeIntrinsicOperation::FloatIsFinite, RuntimeIntrinsicFastShape::Float, Value::float(2.5), Value::bool(true)),
            (RuntimeIntrinsicOperation::CharCodePoint, RuntimeIntrinsicFastShape::Char, Value::char('é'), Value::int(233)),
        ] {
            let (callable,binding) = RuntimeIntrinsicRegistry::canonical().iter_callables()
                .find(|(_, b)| b.operation == operation).unwrap();
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.orientation = None;
            proof.representation = RuntimeRepresentationProof::Guaranteed { shape, basis: Basis::CanonicalDomain };
            let mut chunk = Chunk::new();
            chunk.executable_semantics.add_runtime_intrinsic_proof(proof.clone(), SourceRange::default()).unwrap();
            chunk.materialize_runtime_intrinsics().unwrap();
            vm.stack = vec![Value::int(777),valid];
            vm.execute_runtime_intrinsic(&chunk,0,1).unwrap();
            assert_eq!(vm.stack,vec![Value::int(777),expected]);
            for outside in [Value::int(9),Value::none(),valid.wrap_some().unwrap()] {
                vm.stack = vec![Value::int(777),outside];
                let before = vm.stack.clone();
                let error = vm.execute_runtime_intrinsic(&chunk,0,1).expect_err("domain proof is not operand provenance");
                assert!(format!("{error:?}").contains("invalid runtime representation"));
                assert_eq!(vm.stack,before);
            }
            proof.representation = RuntimeRepresentationProof::Guaranteed { shape: RuntimeIntrinsicFastShape::ImmediateInt, basis: Basis::CanonicalDomain };
            assert!(resolve_runtime_intrinsic(&proof).is_err());
        }
        let mut proof = number_mul_proof();
        proof.representation = RuntimeRepresentationProof::Guaranteed { shape: RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, basis: Basis::CanonicalDomain };
        assert!(resolve_runtime_intrinsic(&proof).is_err());
    }

    #[test]
    fn complete_int_arithmetic_matches_canonical_kernel_and_normalizes_result() {
        use RuntimeIntrinsicOperation as Op;
        use telos_type_meta::int_kernel;
        let mut vm = VM::new();
        let numbers = [
            BigInt::from(i64::MIN), BigInt::from(-1), BigInt::from(0),
            BigInt::from(3), BigInt::from(i64::MAX),
            BigInt::from(i64::MAX) + 1u32, BigInt::from(i64::MIN) - 1u32,
            BigInt::from(1u32) << 256usize, -(BigInt::from(1u32) << 256usize),
        ];
        let values: Vec<_> = numbers.iter().map(|n| crate::value::normalize_bigint(n.clone(),&mut vm.heap)).collect();
        type Kernel = fn(&BigInt,&BigInt,usize) -> Result<BigInt,int_kernel::IntKernelError>;
        for (operation,kernel) in [(Op::NumberAdd,int_kernel::add as Kernel),(Op::NumberSub,int_kernel::subtract as Kernel),(Op::NumberMul,int_kernel::multiply as Kernel)] {
            let (callable,binding) = RuntimeIntrinsicRegistry::canonical().iter_callables()
                .find(|(_, b)| b.operation == operation && b.native_key.is_some_and(|key| key.arm == "Int")).unwrap();
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.coverage = RuntimeIntrinsicCoverage::CompleteSemanticDomain;
            let mut chunk = Chunk::new();
            chunk.executable_semantics.add_runtime_intrinsic_proof(proof,SourceRange::default()).unwrap();
            chunk.materialize_runtime_intrinsics().unwrap();
            for limit in [64,128,1024] {
                vm.numeric_policy.max_integer_bits = Some(limit);
                for (i,&a) in values.iter().enumerate() {
                    for (j,&b) in values.iter().enumerate() {
                        vm.stack.clear();
                        vm.stack.extend([Value::int(777),a,b]);
                        let expected = kernel(&numbers[i],&numbers[j],limit);
                        #[cfg(feature = "runtime-counters")]
                        vm.runtime_counters.reset();
                        #[cfg(feature = "runtime-counters")]
                        let allocs = vm.heap.counters.total_allocations;
                        let actual = vm.execute_try_runtime_intrinsic(&chunk,0,2,1);
                        match expected {
                            Ok(expected) => {
                                actual.unwrap();
                                assert_eq!(vm.stack.len(),2);
                                assert_eq!(vm.stack[0],Value::int(777));
                                let result = vm.stack[1];
                                let is_small = num_traits::ToPrimitive::to_i64(&expected);
                                if let Some(small) = is_small {
                                    assert_eq!(result,Value::int(small));
                                } else {
                                    assert_eq!(vm.heap.as_large_int(result.as_obj().unwrap()),Some(&expected));
                                }
                                #[cfg(feature = "runtime-counters")]
                                {
                                    let c = vm.runtime_counters.runtime_intrinsic.operation(operation.name()).unwrap();
                                    let immediate = a.as_int().is_some() && b.as_int().is_some();
                                    assert_eq!(c.fast_hits,u64::from(immediate));
                                    assert_eq!(c.slow_lane_hits,u64::from(!immediate));
                                    assert_eq!(c.generic_fallbacks,0);
                                    assert_eq!(c.allocations,u64::from(is_small.is_none()));
                                    assert_eq!(c.overflow_promotions,u64::from(immediate && is_small.is_none()));
                                    assert_eq!(vm.heap.counters.total_allocations - allocs,u64::from(is_small.is_none()));
                                }
                            }
                            Err(int_kernel::IntKernelError::BitLimit) => {
                                let err = actual.expect_err("semantic lane bit-limit failure must not miss");
                                assert!(format!("{err:?}").contains("limit") || format!("{err:?}").contains("bit"),"{err:?}");
                                #[cfg(feature = "runtime-counters")]
                                {
                                    let c = vm.runtime_counters.runtime_intrinsic.operation(operation.name()).unwrap();
                                    assert_eq!((c.fast_hits,c.slow_lane_hits,c.generic_fallbacks),(0,0,0));
                                }
                            }
                            Err(other) => panic!("unexpected oracle failure {other:?}"),
                        }
                        // Both heap operand magnitudes must remain unchanged.
                        for (value,original) in [(a,&numbers[i]),(b,&numbers[j])] {
                            if let Some(id) = value.as_obj() {
                                assert_eq!(vm.heap.as_large_int(id),Some(original));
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
            values.push((Value::obj(vm.heap.alloc(Object::LargeInt(number.clone()))),number));
            if let Some(small) = num_traits::ToPrimitive::to_i64(number) {
                values.push((Value::int(small),number));
            }
        }
        for operation in [Op::NumberLess, Op::NumberLessEqual, Op::NumberGreater, Op::NumberGreaterEqual, Op::NumberCompare] {
            let (callable,binding) = RuntimeIntrinsicRegistry::canonical().iter_callables()
                .find(|(_, b)| b.operation == operation).unwrap();
            let mut proof = number_mul_proof();
            proof.operation = operation;
            proof.callable = callable.clone();
            proof.native_key = binding.native_key;
            proof.coverage = RuntimeIntrinsicCoverage::CompleteSemanticDomain;
            proof.orientation = None;
            let mut chunk = Chunk::new();
            chunk.executable_semantics.add_runtime_intrinsic_proof(proof,SourceRange::default()).unwrap();
            chunk.materialize_runtime_intrinsics().unwrap();
            let resolved = chunk.resolved_runtime_intrinsic(0).unwrap();
            assert!(resolved.flags.is_guarded() && resolved.flags.is_complete_domain());
            #[cfg(feature = "runtime-counters")]
            vm.runtime_counters.reset();
            let mut fast = 0;
            let mut slow = 0;
            for &(a, ai) in &values {
                for &(b, bi) in &values {
                    let order = ai.cmp(bi);
                    let expected = match operation {
                        Op::NumberLess => Value::bool(order == Ordering::Less),
                        Op::NumberLessEqual => Value::bool(order != Ordering::Greater),
                        Op::NumberGreater => Value::bool(order == Ordering::Greater),
                        Op::NumberGreaterEqual => Value::bool(order != Ordering::Less),
                        Op::NumberCompare => crate::primitive::number::ordering_result(&vm,Some(order)).unwrap(),
                        _ => unreachable!(),
                    };
                    vm.stack.clear();
                    vm.stack.extend([Value::int(777),a,b]);
                    let live = vm.heap.live_count();
                    #[cfg(feature = "runtime-counters")]
                    let allocs = vm.heap.counters.total_allocations;
                    crate::vm::intrinsic_test_probe::take();
                    vm.execute_try_runtime_intrinsic(&chunk,0,2,1).unwrap();
                    assert_eq!(crate::vm::intrinsic_test_probe::take(),Default::default());
                    assert_eq!(vm.stack.as_slice(), &[Value::int(777),expected],"{operation:?}: {ai} vs {bi}");
                    assert_eq!(vm.heap.live_count(),live);
                    #[cfg(feature = "runtime-counters")]
                    assert_eq!(vm.heap.counters.total_allocations,allocs);
                    if a.as_int().is_some() && b.as_int().is_some() { fast += 1; } else { slow += 1; }
                }
            }
            #[cfg(feature = "runtime-counters")]
            {
                let c = vm.runtime_counters.runtime_intrinsic.operation(operation.name()).unwrap();
                assert_eq!(c.fast_hits,fast);
                assert_eq!(c.slow_lane_hits,slow);
                assert_eq!(c.attempts,fast + slow);
                assert_eq!(c.generic_fallbacks,0);
                assert_eq!(c.allocations,0);
            }
            // A raw Float and both immediate and heap-backed Some are outside
            // the guarded integer domain. Leave the complete operand window.
            for outside in [Value::float(3.0), Value::int(3).wrap_some().unwrap(), values[0].0.wrap_some().unwrap()] {
                for operands in [[outside,Value::int(7)],[Value::int(7),outside]] {
                    vm.stack = operands.to_vec();
                    assert_eq!(vm.execute_resolved_stack_intrinsic(resolved,2).unwrap(),RuntimeIntrinsicOutcome::Miss);
                    assert_eq!(vm.stack,operands);
                }
            }
        }
    }

    #[test]
    fn int_compare_publishes_exact_immediate_singletons_without_allocation() {
        let mut vm = VM::new();
        let (callable, binding) = RuntimeIntrinsicRegistry::canonical().iter_callables()
            .find(|(_, entry)| entry.operation == RuntimeIntrinsicOperation::NumberCompare)
            .expect("canonical NumberCompare binding");
        let mut proof = number_mul_proof();
        proof.operation = binding.operation;
        proof.callable = callable.clone();
        proof.native_key = binding.native_key;
        let mut chunk = Chunk::new();
        chunk.executable_semantics.add_runtime_intrinsic_proof(proof, SourceRange::default()).unwrap();
        chunk.materialize_runtime_intrinsics().unwrap();
        for (a,b,selector) in [(i64::MIN,i64::MAX,"less"),(-1,-1,"equal"),(i64::MAX,i64::MIN,"greater")] {
            let expected = crate::primitive::number::ordering_value(&mut vm, selector).unwrap();
            assert!(expected.is_adt_singleton());
            vm.stack.clear();
            vm.stack.extend([Value::int(a),Value::int(b)]);
            let live = vm.heap.live_count();
            #[cfg(feature = "runtime-counters")]
            let allocs = vm.heap.counters.total_allocations;
            crate::vm::intrinsic_test_probe::take();
            vm.execute_try_runtime_intrinsic(&chunk,0,2,1).unwrap();
            assert_eq!(crate::vm::intrinsic_test_probe::take(),Default::default());
            assert_eq!(vm.stack.as_slice(), &[expected]);
            assert_eq!(vm.heap.live_count(),live);
            #[cfg(feature = "runtime-counters")]
            assert_eq!(vm.heap.counters.total_allocations,allocs);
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
            vm.execute_try_runtime_intrinsic(&chunk, site, 2, 11)
                .expect("miss must succeed and branch");
            assert_eq!(crate::vm::intrinsic_test_probe::take(), Default::default(), "{label}: guard must not consult generic dispatch/class");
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
            Bytecode::TryRuntimeIntrinsic { site, operands: 2, miss_offset: 1 },
            Bytecode::Return,
            Bytecode::ReserveScratchLocal(1),
            Bytecode::ReserveScratchLocal(2),
            Bytecode::TryInvokeExact { arity: 1, selector, missing_offset: 3 },
            Bytecode::ReleaseScratchLocal(2),
            Bytecode::ReleaseScratchLocal(1),
            Bytecode::Jump(-7),
            Bytecode::Nil,
            Bytecode::Return,
        ] { chunk.add_instruction(op, span); }
        chunk.materialize_runtime_intrinsics().unwrap();
        let module = vm.create_module("rif_cold_world", "rif_cold_world");
        let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
            callable: Rc::new(Callable {
                chunk, max_slots: 8, num_upvalues: 0, upvalues: Vec::new(), arity: 0,
                parameter_shape: ParameterShape::closure(0, false),
                name_sym: vm.interner.intern("rif_cold_world"), local_names: Vec::new(),
            }),
            module, upvalues: Vec::new(), lexical_class: None, super_anchor: None,
            foreign_receiver_guard: None, needs_intrinsic_context: false, intrinsic_context: None,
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
        assert!(work.class > 0 && work.world_method_lookup > 0 && work.method_object > 0 && work.layout > 0 && work.native_context > 0, "positive cold structural control: {work:?}");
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
                Bytecode::TryRuntimeIntrinsic { site, operands: 2, miss_offset: 1 }, // 0
                Bytecode::Return, // 1
                Bytecode::ReserveScratchLocal(1), // 2
                Bytecode::ReserveScratchLocal(2),
                Bytecode::SetLocal(2), Bytecode::Pop,
                Bytecode::SetLocal(1), Bytecode::Pop,
                Bytecode::GetLocal(1), Bytecode::GetLocal(2),
                Bytecode::TryInvokeExact { arity: 1, selector: candidate, missing_offset: 3 }, // 10 -> 14
                Bytecode::ReleaseScratchLocal(2), Bytecode::ReleaseScratchLocal(1),
                Bytecode::Jump(-13), // 13 -> 1
                Bytecode::GetLocal(1), Bytecode::GetLocal(2),
                Bytecode::RaiseUnsupported { operator: direct, direct, reflected: direct }, // 16
            ] { chunk.add_instruction(op, span); }
            chunk.materialize_runtime_intrinsics().unwrap();
            let closure = vm.heap.alloc(Object::Closure(Box::new(ClosureObject {
                callable: Rc::new(Callable {
                    chunk, max_slots: 8, num_upvalues: 0, upvalues: Vec::new(), arity: 0,
                    parameter_shape: ParameterShape::closure(0, false),
                    name_sym: vm.interner.intern("rif_cold_error"), local_names: Vec::new(),
                }),
                module, upvalues: Vec::new(), lexical_class: None, super_anchor: None,
                foreign_receiver_guard: None, needs_intrinsic_context: false, intrinsic_context: None,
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
            .execution_lane_contract(
                bytes_binding,
                RuntimeIntrinsicFastShape::BytesObject,
                RuntimeIntrinsicCoverage::FastShapeOnly,
            )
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
