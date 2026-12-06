//! Shared VM-independent runtime-intrinsic vocabulary (RIF-001).
//!
//! This module defines canonical semantic operation identities, physical fast
//! representation shapes, representation proofs, authority/coverage contracts,
//! structural descriptors, and trusted execution-lane contracts.
//!
//! It deliberately remains free of VM heap handles, runtime class IDs, world
//! generations, selector tables, and mutable cache state.

/// Semantic runtime-intrinsic operation identity.
///
/// Variants name canonical semantic operations rather than physical operand
/// lanes or selector spellings.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicOperation {
    NumberAdd,
    NumberSub,
    NumberMul,
    NumberLess,
    NumberLessEqual,
    NumberGreater,
    NumberGreaterEqual,
    NumberCompare,
    // Transitional: removed in PR C when prototype Bytecode::TryRuntimeIntrinsic is replaced
    NumberFloorDivide,
    // Transitional: removed in PR C when prototype Bytecode::TryRuntimeIntrinsic is replaced
    NumberRemainder,
}

/// Representation-independent stack contract of a runtime intrinsic operation.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeIntrinsicOperationDescriptor {
    pub operands: u8,
    pub result_count: u8,
}

/// Physical runtime value lane required for fast-path execution.
///
/// Describes runtime representation layout only; it is never a substitute for
/// semantic type authority.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicFastShape {
    ImmediateInt,
    ImmediateIntImmediateInt,
    Float,
    FloatFloat,
}

impl RuntimeIntrinsicFastShape {
    /// Number of runtime operand values consumed by this representation lane.
    pub const fn operand_count(self) -> u8 {
        match self {
            Self::ImmediateInt | Self::Float => 1,
            Self::ImmediateIntImmediateInt | Self::FloatFloat => 2,
        }
    }
}

/// Verifiable basis that permits unconditional (un-guarded) fast-lane execution.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeRepresentationGuaranteeBasis {
    /// Every semantic value admitted by this exact operation/callable domain
    /// has the requested physical representation under the current runtime ABI.
    CanonicalDomain,
}

/// Representation proof carried from semantic lowering into artifact admission
/// and executable materialization.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeRepresentationProof {
    Guarded(RuntimeIntrinsicFastShape),
    Guaranteed {
        shape: RuntimeIntrinsicFastShape,
        basis: RuntimeRepresentationGuaranteeBasis,
    },
}

impl RuntimeRepresentationProof {
    pub const fn shape(self) -> RuntimeIntrinsicFastShape {
        match self {
            Self::Guarded(shape) | Self::Guaranteed { shape, .. } => shape,
        }
    }

    pub const fn is_guarded(self) -> bool {
        matches!(self, Self::Guarded(_))
    }

    pub const fn is_guaranteed(self) -> bool {
        matches!(self, Self::Guaranteed { .. })
    }

    pub const fn guarantee_basis(self) -> Option<RuntimeRepresentationGuaranteeBasis> {
        match self {
            Self::Guarded(_) => None,
            Self::Guaranteed { basis, .. } => Some(basis),
        }
    }
}

/// Semantic authority class that justifies bypassing ordinary callable
/// activation.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicAuthoritySpec {
    ExactCallable,
}

/// Whether intrinsic execution covers only the fast representation lane or the
/// complete authorized semantic domain.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicCoverage {
    FastShapeOnly,
    CompleteSemanticDomain,
}

/// Exact-callable domain representation property used to validate
/// [`RuntimeRepresentationGuaranteeBasis::CanonicalDomain`].
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicDomainRepresentation {
    /// The exact callable's legal semantic domain can use more than one
    /// physical representation (for example `Int` = immediate `i64` or heap
    /// `LargeInt`), so fast lanes must remain guarded or enter a semantic slow
    /// lane.
    Variable,
    /// Every legal operand value for this exact callable domain has this
    /// physical representation under the current runtime ABI.
    Canonical(RuntimeIntrinsicFastShape),
}

/// Totality / decline guarantee of an exact execution lane.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicTotality {
    TotalOnFastShape,
    TotalOnSemanticDomain,
    Partial,
}

/// Trusted behavioral contract for one exact `(operation, shape, coverage)`
/// execution lane.
///
/// Behavioral flags are lane-specific and derived strictly from trusted
/// runtime/semantic metadata; portable artifacts never supply or override them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeIntrinsicExecutionLaneContract {
    pub totality: RuntimeIntrinsicTotality,

    pub may_allocate: bool,
    pub may_raise: bool,
    pub may_decline: bool,

    pub requires_call_environment: bool,
    pub requires_caller_authority: bool,
    pub requires_native_context: bool,

    pub may_reenter: bool,

    pub supports_branch_fusion: bool,
    pub supports_input_quickening: bool,
    pub supports_micro_run: bool,
}

impl RuntimeIntrinsicOperation {
    /// Parses a ratified `runtime_intrinsic = <Ident>` metadata identifier.
    ///
    /// Transitional prototype operations are intentionally excluded so they
    /// cannot enter canonical native surface metadata.
    pub fn from_metadata_ident(ident: &str) -> Option<Self> {
        match ident {
            "NumberAdd" => Some(Self::NumberAdd),
            "NumberSub" => Some(Self::NumberSub),
            "NumberMul" => Some(Self::NumberMul),
            "NumberLess" => Some(Self::NumberLess),
            "NumberLessEqual" => Some(Self::NumberLessEqual),
            "NumberGreater" => Some(Self::NumberGreater),
            "NumberGreaterEqual" => Some(Self::NumberGreaterEqual),
            "NumberCompare" => Some(Self::NumberCompare),
            _ => None,
        }
    }

    /// Canonical identifier spelling for metadata emission and diagnostics.
    pub const fn metadata_ident(self) -> Option<&'static str> {
        match self {
            Self::NumberAdd => Some("NumberAdd"),
            Self::NumberSub => Some("NumberSub"),
            Self::NumberMul => Some("NumberMul"),
            Self::NumberLess => Some("NumberLess"),
            Self::NumberLessEqual => Some("NumberLessEqual"),
            Self::NumberGreater => Some("NumberGreater"),
            Self::NumberGreaterEqual => Some("NumberGreaterEqual"),
            Self::NumberCompare => Some("NumberCompare"),
            Self::NumberFloorDivide | Self::NumberRemainder => None,
        }
    }

    /// Representation-independent structural stack contract of this operation.
    pub const fn descriptor(self) -> RuntimeIntrinsicOperationDescriptor {
        match self {
            Self::NumberAdd
            | Self::NumberSub
            | Self::NumberMul
            | Self::NumberLess
            | Self::NumberLessEqual
            | Self::NumberGreater
            | Self::NumberGreaterEqual
            | Self::NumberCompare
            | Self::NumberFloorDivide
            | Self::NumberRemainder => RuntimeIntrinsicOperationDescriptor {
                operands: 2,
                result_count: 1,
            },
        }
    }

    /// Trusted lane-specific execution contract for `(self, shape, coverage)`.
    ///
    /// Returns `None` if the `(operation, shape, coverage)` triple is not a
    /// supported execution lane.
    pub const fn lane_contract(
        self,
        shape: RuntimeIntrinsicFastShape,
        coverage: RuntimeIntrinsicCoverage,
    ) -> Option<RuntimeIntrinsicExecutionLaneContract> {
        use RuntimeIntrinsicCoverage as Cov;
        use RuntimeIntrinsicFastShape as Shape;
        use RuntimeIntrinsicOperation as Op;
        use RuntimeIntrinsicTotality as Totality;

        match (self, shape, coverage) {
            (Op::NumberAdd | Op::NumberSub | Op::NumberMul, Shape::ImmediateIntImmediateInt, Cov::FastShapeOnly) => {
                Some(RuntimeIntrinsicExecutionLaneContract {
                    totality: Totality::TotalOnFastShape,
                    may_allocate: true,
                    may_raise: true,
                    may_decline: false,
                    requires_call_environment: false,
                    requires_caller_authority: false,
                    requires_native_context: false,
                    may_reenter: false,
                    supports_branch_fusion: false,
                    supports_input_quickening: true,
                    supports_micro_run: false,
                })
            }
            (Op::NumberAdd | Op::NumberSub | Op::NumberMul, Shape::FloatFloat, Cov::FastShapeOnly) => {
                Some(RuntimeIntrinsicExecutionLaneContract {
                    totality: Totality::TotalOnFastShape,
                    may_allocate: false,
                    may_raise: false,
                    may_decline: false,
                    requires_call_environment: false,
                    requires_caller_authority: false,
                    requires_native_context: false,
                    may_reenter: false,
                    supports_branch_fusion: false,
                    supports_input_quickening: true,
                    supports_micro_run: true,
                })
            }
            (
                Op::NumberLess | Op::NumberLessEqual | Op::NumberGreater | Op::NumberGreaterEqual,
                Shape::ImmediateIntImmediateInt | Shape::FloatFloat,
                Cov::FastShapeOnly,
            ) => Some(RuntimeIntrinsicExecutionLaneContract {
                totality: Totality::TotalOnFastShape,
                may_allocate: false,
                may_raise: false,
                may_decline: false,
                requires_call_environment: false,
                requires_caller_authority: false,
                requires_native_context: false,
                may_reenter: false,
                supports_branch_fusion: true,
                supports_input_quickening: true,
                supports_micro_run: true,
            }),
            (Op::NumberCompare, Shape::ImmediateIntImmediateInt | Shape::FloatFloat, Cov::FastShapeOnly) => {
                Some(RuntimeIntrinsicExecutionLaneContract {
                    totality: Totality::TotalOnFastShape,
                    may_allocate: false,
                    may_raise: false,
                    may_decline: false,
                    requires_call_environment: false,
                    requires_caller_authority: false,
                    requires_native_context: false,
                    may_reenter: false,
                    supports_branch_fusion: false,
                    supports_input_quickening: true,
                    supports_micro_run: false,
                })
            }
            _ => None,
        }
    }
}

// Transitional: removed in PR C when prototype Bytecode::TryRuntimeIntrinsic is replaced
/// Resolved hot-path executor identity combining operation and fast shape.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum RuntimeIntrinsicExecutor {
    IntMulI64 = 0,
    IntAddI64 = 1,
    IntSubI64 = 2,
    IntLessI64 = 3,
    IntLessEqualI64 = 4,
    IntGreaterI64 = 5,
    IntGreaterEqualI64 = 6,
    IntFloorDivI64 = 7,
    IntModI64 = 8,
}

// Transitional: removed in PR C when prototype Bytecode::TryRuntimeIntrinsic is replaced
impl RuntimeIntrinsicExecutor {
    pub const fn operation(self) -> RuntimeIntrinsicOperation {
        match self {
            Self::IntMulI64 => RuntimeIntrinsicOperation::NumberMul,
            Self::IntAddI64 => RuntimeIntrinsicOperation::NumberAdd,
            Self::IntSubI64 => RuntimeIntrinsicOperation::NumberSub,
            Self::IntLessI64 => RuntimeIntrinsicOperation::NumberLess,
            Self::IntLessEqualI64 => RuntimeIntrinsicOperation::NumberLessEqual,
            Self::IntGreaterI64 => RuntimeIntrinsicOperation::NumberGreater,
            Self::IntGreaterEqualI64 => RuntimeIntrinsicOperation::NumberGreaterEqual,
            Self::IntFloorDivI64 => RuntimeIntrinsicOperation::NumberFloorDivide,
            Self::IntModI64 => RuntimeIntrinsicOperation::NumberRemainder,
        }
    }

    pub const fn fast_shape(self) -> RuntimeIntrinsicFastShape {
        RuntimeIntrinsicFastShape::ImmediateIntImmediateInt
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structural_descriptors_match_binary_numeric_operations() {
        for op in [
            RuntimeIntrinsicOperation::NumberAdd,
            RuntimeIntrinsicOperation::NumberSub,
            RuntimeIntrinsicOperation::NumberMul,
            RuntimeIntrinsicOperation::NumberLess,
            RuntimeIntrinsicOperation::NumberLessEqual,
            RuntimeIntrinsicOperation::NumberGreater,
            RuntimeIntrinsicOperation::NumberGreaterEqual,
            RuntimeIntrinsicOperation::NumberCompare,
        ] {
            let desc = op.descriptor();
            assert_eq!(desc.operands, 2);
            assert_eq!(desc.result_count, 1);
            let ident = op.metadata_ident().expect("ratified operation has metadata ident");
            assert_eq!(RuntimeIntrinsicOperation::from_metadata_ident(ident), Some(op));
        }

        assert_eq!(RuntimeIntrinsicOperation::from_metadata_ident("NumberFloorDivide"), None);
        assert_eq!(RuntimeIntrinsicOperation::from_metadata_ident("NumberRemainder"), None);
        assert_eq!(RuntimeIntrinsicOperation::from_metadata_ident("UnknownOp"), None);
    }

    #[test]
    fn number_mul_lane_contracts_distinguish_int_and_float_allocation_and_raising() {
        let int_lane = RuntimeIntrinsicOperation::NumberMul
            .lane_contract(
                RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
                RuntimeIntrinsicCoverage::FastShapeOnly,
            )
            .expect("NumberMul immediate Int fast lane must exist");
        assert_eq!(int_lane.totality, RuntimeIntrinsicTotality::TotalOnFastShape);
        assert!(int_lane.may_allocate, "Int overflow promotion may allocate LargeInt");
        assert!(int_lane.may_raise, "Int overflow promotion enforces max_integer_bits");
        assert!(!int_lane.may_decline);
        assert!(!int_lane.requires_call_environment);
        assert!(!int_lane.requires_caller_authority);
        assert!(!int_lane.requires_native_context);
        assert!(!int_lane.may_reenter);
        assert!(!int_lane.supports_branch_fusion);
        assert!(int_lane.supports_input_quickening);
        assert!(!int_lane.supports_micro_run);

        let float_lane = RuntimeIntrinsicOperation::NumberMul
            .lane_contract(
                RuntimeIntrinsicFastShape::FloatFloat,
                RuntimeIntrinsicCoverage::FastShapeOnly,
            )
            .expect("NumberMul Float fast lane must exist");
        assert_eq!(float_lane.totality, RuntimeIntrinsicTotality::TotalOnFastShape);
        assert!(!float_lane.may_allocate, "Float multiply never allocates");
        assert!(!float_lane.may_raise, "Float multiply never raises");
        assert!(!float_lane.may_decline);
        assert!(!float_lane.may_reenter);
        assert!(float_lane.supports_micro_run);

        assert_eq!(
            RuntimeIntrinsicOperation::NumberMul.lane_contract(
                RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
                RuntimeIntrinsicCoverage::CompleteSemanticDomain,
            ),
            None
        );
        assert_eq!(
            RuntimeIntrinsicOperation::NumberMul.lane_contract(
                RuntimeIntrinsicFastShape::ImmediateInt,
                RuntimeIntrinsicCoverage::FastShapeOnly,
            ),
            None
        );
    }

    #[test]
    fn comparison_predicates_support_branch_fusion_without_allocation() {
        for op in [
            RuntimeIntrinsicOperation::NumberLess,
            RuntimeIntrinsicOperation::NumberLessEqual,
            RuntimeIntrinsicOperation::NumberGreater,
            RuntimeIntrinsicOperation::NumberGreaterEqual,
        ] {
            for shape in [
                RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
                RuntimeIntrinsicFastShape::FloatFloat,
            ] {
                let contract = op
                    .lane_contract(shape, RuntimeIntrinsicCoverage::FastShapeOnly)
                    .expect("comparison fast lane must exist");
                assert!(!contract.may_allocate);
                assert!(!contract.may_raise);
                assert!(contract.supports_branch_fusion);
                assert!(contract.supports_micro_run);
            }
        }

        let compare = RuntimeIntrinsicOperation::NumberCompare
            .lane_contract(
                RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
                RuntimeIntrinsicCoverage::FastShapeOnly,
            )
            .expect("NumberCompare fast lane must exist");
        assert!(!compare.may_allocate);
        assert!(!compare.supports_branch_fusion);
    }

    #[test]
    fn representation_proof_accessors_preserve_shape_and_basis() {
        let guarded = RuntimeRepresentationProof::Guarded(RuntimeIntrinsicFastShape::ImmediateIntImmediateInt);
        assert_eq!(guarded.shape(), RuntimeIntrinsicFastShape::ImmediateIntImmediateInt);
        assert!(guarded.is_guarded());
        assert!(!guarded.is_guaranteed());
        assert_eq!(guarded.guarantee_basis(), None);

        let guaranteed = RuntimeRepresentationProof::Guaranteed {
            shape: RuntimeIntrinsicFastShape::Float,
            basis: RuntimeRepresentationGuaranteeBasis::CanonicalDomain,
        };
        assert_eq!(guaranteed.shape(), RuntimeIntrinsicFastShape::Float);
        assert!(!guaranteed.is_guarded());
        assert!(guaranteed.is_guaranteed());
        assert_eq!(
            guaranteed.guarantee_basis(),
            Some(RuntimeRepresentationGuaranteeBasis::CanonicalDomain)
        );
    }
}
