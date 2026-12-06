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
    NumberFloorDiv,
    NumberMod,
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
    Bool,
    Char,
}

impl RuntimeIntrinsicFastShape {
    /// Number of runtime operand values consumed by this representation lane.
    pub const fn operand_count(self) -> u8 {
        match self {
            Self::ImmediateInt | Self::Float | Self::Bool | Self::Char => 1,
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
            "FloatIsFinite" => Some(Self::FloatIsFinite),
            "FloatIsNaN" => Some(Self::FloatIsNaN),
            "FloatIsInfinite" => Some(Self::FloatIsInfinite),
            "FloatAbs" => Some(Self::FloatAbs),
            "BoolNot" => Some(Self::BoolNot),
            "CharCodePoint" => Some(Self::CharCodePoint),
            "CharUtf8Length" => Some(Self::CharUtf8Length),
            "CharIsAscii" => Some(Self::CharIsAscii),
            "CharIsAsciiDigit" => Some(Self::CharIsAsciiDigit),
            "CharIsAsciiAlphabetic" => Some(Self::CharIsAsciiAlphabetic),
            "CharIsAsciiLowercase" => Some(Self::CharIsAsciiLowercase),
            "CharIsAsciiUppercase" => Some(Self::CharIsAsciiUppercase),
            "CharIsAsciiAlphanumeric" => Some(Self::CharIsAsciiAlphanumeric),
            "CharIsAsciiHexDigit" => Some(Self::CharIsAsciiHexDigit),
            "CharIsWhitespace" => Some(Self::CharIsWhitespace),
            "CharIsControl" => Some(Self::CharIsControl),
            "CharHash" => Some(Self::CharHash),
            "NumberFloorDiv" => Some(Self::NumberFloorDiv),
            "NumberMod" => Some(Self::NumberMod),
            _ => None,
        }
    }

    /// Canonical operation identifier name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::NumberAdd => "NumberAdd",
            Self::NumberSub => "NumberSub",
            Self::NumberMul => "NumberMul",
            Self::NumberLess => "NumberLess",
            Self::NumberLessEqual => "NumberLessEqual",
            Self::NumberGreater => "NumberGreater",
            Self::NumberGreaterEqual => "NumberGreaterEqual",
            Self::NumberCompare => "NumberCompare",
            Self::FloatIsFinite => "FloatIsFinite",
            Self::FloatIsNaN => "FloatIsNaN",
            Self::FloatIsInfinite => "FloatIsInfinite",
            Self::FloatAbs => "FloatAbs",
            Self::BoolNot => "BoolNot",
            Self::CharCodePoint => "CharCodePoint",
            Self::CharUtf8Length => "CharUtf8Length",
            Self::CharIsAscii => "CharIsAscii",
            Self::CharIsAsciiDigit => "CharIsAsciiDigit",
            Self::CharIsAsciiAlphabetic => "CharIsAsciiAlphabetic",
            Self::CharIsAsciiLowercase => "CharIsAsciiLowercase",
            Self::CharIsAsciiUppercase => "CharIsAsciiUppercase",
            Self::CharIsAsciiAlphanumeric => "CharIsAsciiAlphanumeric",
            Self::CharIsAsciiHexDigit => "CharIsAsciiHexDigit",
            Self::CharIsWhitespace => "CharIsWhitespace",
            Self::CharIsControl => "CharIsControl",
            Self::CharHash => "CharHash",
            Self::NumberFloorDiv => "NumberFloorDiv",
            Self::NumberMod => "NumberMod",
        }
    }

    /// Canonical identifier spelling for metadata emission and diagnostics.
    pub const fn metadata_ident(self) -> Option<&'static str> {
        Some(self.name())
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
            | Self::NumberCompare | Self::NumberFloorDiv | Self::NumberMod => RuntimeIntrinsicOperationDescriptor {
                operands: 2,
                result_count: 1,
            },
            Self::FloatIsFinite | Self::FloatIsNaN | Self::FloatIsInfinite | Self::FloatAbs | Self::BoolNot | Self::CharCodePoint | Self::CharUtf8Length | Self::CharIsAscii | Self::CharIsAsciiDigit | Self::CharIsAsciiAlphabetic | Self::CharIsAsciiLowercase | Self::CharIsAsciiUppercase | Self::CharIsAsciiAlphanumeric | Self::CharIsAsciiHexDigit | Self::CharIsWhitespace | Self::CharIsControl | Self::CharHash => RuntimeIntrinsicOperationDescriptor { operands: 1, result_count: 1 },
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
            (Op::NumberAdd | Op::NumberSub | Op::NumberMul | Op::NumberFloorDiv | Op::NumberMod, Shape::ImmediateIntImmediateInt, Cov::FastShapeOnly) => {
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
            (Op::FloatIsFinite | Op::FloatIsNaN | Op::FloatIsInfinite | Op::FloatAbs, Shape::Float, Cov::FastShapeOnly) => Some(RuntimeIntrinsicExecutionLaneContract {
                totality: Totality::TotalOnFastShape,
                may_allocate: false, may_raise: false, may_decline: false,
                requires_call_environment: false, requires_caller_authority: false, requires_native_context: false, may_reenter: false,
                supports_branch_fusion: !matches!(self, Op::FloatAbs), supports_input_quickening: true, supports_micro_run: true,
            }),
            (Op::BoolNot, Shape::Bool, Cov::FastShapeOnly) |
            (Op::CharCodePoint | Op::CharUtf8Length | Op::CharIsAscii | Op::CharIsAsciiDigit | Op::CharIsAsciiAlphabetic | Op::CharIsAsciiLowercase | Op::CharIsAsciiUppercase | Op::CharIsAsciiAlphanumeric | Op::CharIsAsciiHexDigit | Op::CharIsWhitespace | Op::CharIsControl | Op::CharHash, Shape::Char, Cov::FastShapeOnly) => Some(RuntimeIntrinsicExecutionLaneContract {
                totality: Totality::TotalOnFastShape,
                may_allocate: false, may_raise: false, may_decline: false,
                requires_call_environment: false, requires_caller_authority: false, requires_native_context: false, may_reenter: false,
                supports_branch_fusion: !matches!(self, Op::CharCodePoint | Op::CharUtf8Length | Op::CharHash),
                supports_input_quickening: true, supports_micro_run: true,
            }),
            _ => None,
        }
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
