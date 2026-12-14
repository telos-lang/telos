//! Shared VM-independent runtime-intrinsic vocabulary (opt.proof.runtime-intrinsic-identity-and-proof).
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
    OptionCarrier,
    StringObject,
    StringObjectImmediateInt,
    StringObjectStringObject,
    ListObject,
    ArrayObject,
    VectorObject,
    SliceObject,
    TupleValue,
    TupleValueImmediateInt,
    BytesObject,
    BytesObjectImmediateInt,
    ListObjectImmediateInt,
    ArrayObjectImmediateInt,
    VectorObjectImmediateInt,
    SliceObjectImmediateInt,
}

impl RuntimeIntrinsicFastShape {
    /// Number of runtime operand values consumed by this representation lane.
    pub const fn operand_count(self) -> u8 {
        match self {
            Self::ImmediateInt
            | Self::Float
            | Self::Bool
            | Self::Char
            | Self::OptionCarrier
            | Self::StringObject
            | Self::ListObject
            | Self::ArrayObject
            | Self::VectorObject
            | Self::SliceObject
            | Self::TupleValue
            | Self::BytesObject => 1,
            Self::ImmediateIntImmediateInt
            | Self::FloatFloat
            | Self::StringObjectImmediateInt
            | Self::StringObjectStringObject
            | Self::BytesObjectImmediateInt
            | Self::ListObjectImmediateInt
            | Self::ArrayObjectImmediateInt
            | Self::VectorObjectImmediateInt
            | Self::SliceObjectImmediateInt
            | Self::TupleValueImmediateInt => 2,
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
    CertifiedWrapper,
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
    pub ignores_owner_specialization: bool,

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
            "OptionIsSome" => Some(Self::OptionIsSome),
            "OptionIsNone" => Some(Self::OptionIsNone),
            "StringByteCount" => Some(Self::StringByteCount),
            "StringHash" => Some(Self::StringHash),
            "StringByteAt" => Some(Self::StringByteAt),
            "StringIsCharBoundary" => Some(Self::StringIsCharBoundary),
            "StringRawEquals" => Some(Self::StringRawEquals),
            "ListLength" => Some(Self::ListLength),
            "ArrayLength" => Some(Self::ArrayLength),
            "VectorLength" => Some(Self::VectorLength),
            "SliceLength" => Some(Self::SliceLength),
            "TupleSize" => Some(Self::TupleSize),
            "TuplePositionalSize" => Some(Self::TuplePositionalSize),
            "TupleLabeledSize" => Some(Self::TupleLabeledSize),
            "TupleLabelAt" => Some(Self::TupleLabelAt),
            "BytesSize" => Some(Self::BytesSize),
            "BytesRawAt" => Some(Self::BytesRawAt),
            "ListRawAt" => Some(Self::ListRawAt),
            "ArrayRawAt" => Some(Self::ArrayRawAt),
            "VectorRawAt" => Some(Self::VectorRawAt),
            "SliceRawAt" => Some(Self::SliceRawAt),
            "TupleAt" => Some(Self::TupleAt),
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
            Self::OptionIsSome => "OptionIsSome",
            Self::OptionIsNone => "OptionIsNone",
            Self::StringByteCount => "StringByteCount",
            Self::StringHash => "StringHash",
            Self::StringByteAt => "StringByteAt",
            Self::StringIsCharBoundary => "StringIsCharBoundary",
            Self::StringRawEquals => "StringRawEquals",
            Self::ListLength => "ListLength",
            Self::ArrayLength => "ArrayLength",
            Self::VectorLength => "VectorLength",
            Self::SliceLength => "SliceLength",
            Self::TupleSize => "TupleSize",
            Self::TuplePositionalSize => "TuplePositionalSize",
            Self::TupleLabeledSize => "TupleLabeledSize",
            Self::TupleLabelAt => "TupleLabelAt",
            Self::BytesSize => "BytesSize",
            Self::BytesRawAt => "BytesRawAt",
            Self::ListRawAt => "ListRawAt",
            Self::ArrayRawAt => "ArrayRawAt",
            Self::VectorRawAt => "VectorRawAt",
            Self::SliceRawAt => "SliceRawAt",
            Self::TupleAt => "TupleAt",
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
            | Self::NumberCompare
            | Self::NumberFloorDiv
            | Self::NumberMod
            | Self::StringByteAt
            | Self::StringIsCharBoundary
            | Self::StringRawEquals
            | Self::BytesRawAt
            | Self::ListRawAt
            | Self::ArrayRawAt
            | Self::VectorRawAt
            | Self::SliceRawAt
            | Self::TupleLabelAt
            | Self::TupleAt => RuntimeIntrinsicOperationDescriptor { operands: 2, result_count: 1 },
            Self::FloatIsFinite
            | Self::FloatIsNaN
            | Self::FloatIsInfinite
            | Self::FloatAbs
            | Self::BoolNot
            | Self::CharCodePoint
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
            | Self::CharHash
            | Self::OptionIsSome
            | Self::OptionIsNone
            | Self::StringByteCount
            | Self::StringHash
            | Self::ListLength
            | Self::ArrayLength
            | Self::VectorLength
            | Self::SliceLength
            | Self::TupleSize
            | Self::TuplePositionalSize
            | Self::TupleLabeledSize
            | Self::BytesSize => RuntimeIntrinsicOperationDescriptor { operands: 1, result_count: 1 },
        }
    }

    /// Trusted lane-specific execution contract for `(self, shape, coverage)`.
    ///
    /// Returns `None` if the `(operation, shape, coverage)` triple is not a
    /// supported execution lane.
    pub const fn lane_contract(self, shape: RuntimeIntrinsicFastShape, coverage: RuntimeIntrinsicCoverage) -> Option<RuntimeIntrinsicExecutionLaneContract> {
        use RuntimeIntrinsicCoverage as Cov;
        use RuntimeIntrinsicFastShape as Shape;
        use RuntimeIntrinsicOperation as Op;
        use RuntimeIntrinsicTotality as Totality;

        match (self, shape, coverage) {
            (Op::NumberAdd | Op::NumberSub | Op::NumberMul, Shape::ImmediateIntImmediateInt, Cov::CompleteSemanticDomain) => {
                Some(RuntimeIntrinsicExecutionLaneContract {
                    totality: Totality::TotalOnSemanticDomain,
                    may_allocate: true,
                    may_raise: true,
                    may_decline: false,
                    requires_call_environment: false,
                    requires_caller_authority: false,
                    requires_native_context: false,
                    may_reenter: false,
                    ignores_owner_specialization: false,
                    supports_branch_fusion: false,
                    supports_input_quickening: true,
                    supports_micro_run: false,
                })
            }
            // Complete coverage of the guarded Int x Int domain, not the
            // wider Number callable surface. Other carriers still miss.
            (
                Op::NumberLess | Op::NumberLessEqual | Op::NumberGreater | Op::NumberGreaterEqual | Op::NumberCompare,
                Shape::ImmediateIntImmediateInt,
                Cov::CompleteSemanticDomain,
            ) => Some(RuntimeIntrinsicExecutionLaneContract {
                totality: Totality::TotalOnSemanticDomain,
                may_allocate: false,
                may_raise: false,
                may_decline: false,
                requires_call_environment: false,
                requires_caller_authority: false,
                requires_native_context: false,
                may_reenter: false,
                ignores_owner_specialization: false,
                supports_branch_fusion: !matches!(self, Op::NumberCompare),
                supports_input_quickening: true,
                supports_micro_run: false,
            }),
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
                    ignores_owner_specialization: false,
                    supports_branch_fusion: false,
                    supports_input_quickening: true,
                    supports_micro_run: false,
                })
            }
            (Op::NumberAdd | Op::NumberSub | Op::NumberMul, Shape::FloatFloat, Cov::FastShapeOnly) => Some(RuntimeIntrinsicExecutionLaneContract {
                totality: Totality::TotalOnFastShape,
                may_allocate: false,
                may_raise: false,
                may_decline: false,
                requires_call_environment: false,
                requires_caller_authority: false,
                requires_native_context: false,
                may_reenter: false,
                ignores_owner_specialization: false,
                supports_branch_fusion: false,
                supports_input_quickening: true,
                supports_micro_run: true,
            }),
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
                ignores_owner_specialization: false,
                supports_branch_fusion: true,
                supports_input_quickening: true,
                supports_micro_run: true,
            }),
            (Op::NumberCompare, Shape::ImmediateIntImmediateInt | Shape::FloatFloat, Cov::FastShapeOnly) => Some(RuntimeIntrinsicExecutionLaneContract {
                totality: Totality::TotalOnFastShape,
                may_allocate: false,
                may_raise: false,
                may_decline: false,
                requires_call_environment: false,
                requires_caller_authority: false,
                requires_native_context: false,
                may_reenter: false,
                ignores_owner_specialization: false,
                supports_branch_fusion: false,
                supports_input_quickening: true,
                supports_micro_run: false,
            }),
            (Op::FloatIsFinite | Op::FloatIsNaN | Op::FloatIsInfinite | Op::FloatAbs, Shape::Float, Cov::FastShapeOnly) => {
                Some(RuntimeIntrinsicExecutionLaneContract {
                    totality: Totality::TotalOnFastShape,
                    may_allocate: false,
                    may_raise: false,
                    may_decline: false,
                    requires_call_environment: false,
                    requires_caller_authority: false,
                    requires_native_context: false,
                    may_reenter: false,
                    ignores_owner_specialization: false,
                    supports_branch_fusion: !matches!(self, Op::FloatAbs),
                    supports_input_quickening: true,
                    supports_micro_run: true,
                })
            }
            (Op::BoolNot, Shape::Bool, Cov::FastShapeOnly)
            | (
                Op::CharCodePoint
                | Op::CharUtf8Length
                | Op::CharIsAscii
                | Op::CharIsAsciiDigit
                | Op::CharIsAsciiAlphabetic
                | Op::CharIsAsciiLowercase
                | Op::CharIsAsciiUppercase
                | Op::CharIsAsciiAlphanumeric
                | Op::CharIsAsciiHexDigit
                | Op::CharIsWhitespace
                | Op::CharIsControl
                | Op::CharHash,
                Shape::Char,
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
                ignores_owner_specialization: false,
                supports_branch_fusion: !matches!(self, Op::CharCodePoint | Op::CharUtf8Length | Op::CharHash),
                supports_input_quickening: true,
                supports_micro_run: true,
            }),
            (Op::OptionIsSome | Op::OptionIsNone, Shape::OptionCarrier, Cov::FastShapeOnly)
            | (Op::StringByteCount | Op::StringHash, Shape::StringObject, Cov::FastShapeOnly)
            | (Op::StringByteAt | Op::StringIsCharBoundary, Shape::StringObjectImmediateInt, Cov::FastShapeOnly)
            | (Op::StringRawEquals, Shape::StringObjectStringObject, Cov::FastShapeOnly)
            | (Op::ListLength, Shape::ListObject, Cov::FastShapeOnly)
            | (Op::ArrayLength, Shape::ArrayObject, Cov::FastShapeOnly)
            | (Op::VectorLength, Shape::VectorObject, Cov::FastShapeOnly)
            | (Op::SliceLength, Shape::SliceObject, Cov::FastShapeOnly)
            | (Op::TupleSize | Op::TuplePositionalSize | Op::TupleLabeledSize, Shape::TupleValue, Cov::FastShapeOnly)
            | (Op::BytesSize, Shape::BytesObject, Cov::FastShapeOnly)
            | (Op::BytesRawAt, Shape::BytesObjectImmediateInt, Cov::FastShapeOnly)
            | (Op::ListRawAt, Shape::ListObjectImmediateInt, Cov::FastShapeOnly)
            | (Op::ArrayRawAt, Shape::ArrayObjectImmediateInt, Cov::FastShapeOnly) => Some(RuntimeIntrinsicExecutionLaneContract {
                totality: Totality::TotalOnFastShape,
                may_allocate: false,
                may_raise: false,
                may_decline: false,
                requires_call_environment: false,
                requires_caller_authority: false,
                requires_native_context: false,
                may_reenter: false,
                ignores_owner_specialization: matches!(
                    self,
                    Op::OptionIsSome
                        | Op::OptionIsNone
                        | Op::ListLength
                        | Op::ArrayLength
                        | Op::VectorLength
                        | Op::SliceLength
                        | Op::TupleSize
                        | Op::TuplePositionalSize
                        | Op::TupleLabeledSize
                        | Op::ListRawAt
                        | Op::ArrayRawAt
                ),
                supports_branch_fusion: matches!(self, Op::OptionIsSome | Op::OptionIsNone | Op::StringIsCharBoundary | Op::StringRawEquals),
                supports_input_quickening: true,
                supports_micro_run: false,
            }),
            (Op::VectorRawAt, Shape::VectorObjectImmediateInt, Cov::FastShapeOnly)
            | (Op::SliceRawAt, Shape::SliceObjectImmediateInt, Cov::FastShapeOnly)
            | (Op::TupleLabelAt, Shape::TupleValueImmediateInt, Cov::FastShapeOnly)
            | (Op::TupleAt, Shape::TupleValueImmediateInt, Cov::FastShapeOnly) => Some(RuntimeIntrinsicExecutionLaneContract {
                totality: Totality::TotalOnFastShape,
                may_allocate: false,
                may_raise: true,
                may_decline: false,
                requires_call_environment: false,
                requires_caller_authority: false,
                requires_native_context: false,
                may_reenter: false,
                ignores_owner_specialization: true,
                supports_branch_fusion: false,
                supports_input_quickening: true,
                supports_micro_run: false,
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
            .lane_contract(RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly)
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
            .lane_contract(RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::FastShapeOnly)
            .expect("NumberMul Float fast lane must exist");
        assert_eq!(float_lane.totality, RuntimeIntrinsicTotality::TotalOnFastShape);
        assert!(!float_lane.may_allocate, "Float multiply never allocates");
        assert!(!float_lane.may_raise, "Float multiply never raises");
        assert!(!float_lane.may_decline);
        assert!(!float_lane.may_reenter);
        assert!(float_lane.supports_micro_run);

        let complete = RuntimeIntrinsicOperation::NumberMul
            .lane_contract(
                RuntimeIntrinsicFastShape::ImmediateIntImmediateInt,
                RuntimeIntrinsicCoverage::CompleteSemanticDomain,
            )
            .expect("complete guarded integer domain");
        assert_eq!(complete.totality, RuntimeIntrinsicTotality::TotalOnSemanticDomain);
        assert!(complete.may_allocate && complete.may_raise && !complete.may_decline);
        assert_eq!(
            RuntimeIntrinsicOperation::NumberMul.lane_contract(RuntimeIntrinsicFastShape::FloatFloat, RuntimeIntrinsicCoverage::CompleteSemanticDomain,),
            None
        );
        assert_eq!(
            RuntimeIntrinsicOperation::NumberMul.lane_contract(RuntimeIntrinsicFastShape::ImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly,),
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
            for shape in [RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicFastShape::FloatFloat] {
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
            .lane_contract(RuntimeIntrinsicFastShape::ImmediateIntImmediateInt, RuntimeIntrinsicCoverage::FastShapeOnly)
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
        assert_eq!(guaranteed.guarantee_basis(), Some(RuntimeRepresentationGuaranteeBasis::CanonicalDomain));
    }

    #[test]
    fn owner_specialization_irrelevance_is_narrowly_scoped() {
        for (op, shape) in [
            (RuntimeIntrinsicOperation::OptionIsSome, RuntimeIntrinsicFastShape::OptionCarrier),
            (RuntimeIntrinsicOperation::OptionIsNone, RuntimeIntrinsicFastShape::OptionCarrier),
            (RuntimeIntrinsicOperation::ListLength, RuntimeIntrinsicFastShape::ListObject),
            (RuntimeIntrinsicOperation::ArrayLength, RuntimeIntrinsicFastShape::ArrayObject),
            (RuntimeIntrinsicOperation::VectorLength, RuntimeIntrinsicFastShape::VectorObject),
            (RuntimeIntrinsicOperation::SliceLength, RuntimeIntrinsicFastShape::SliceObject),
            (RuntimeIntrinsicOperation::TupleSize, RuntimeIntrinsicFastShape::TupleValue),
        ] {
            let contract = op
                .lane_contract(shape, RuntimeIntrinsicCoverage::FastShapeOnly)
                .expect("owner-specialization-irrelevant lane");
            assert!(contract.ignores_owner_specialization, "{op:?} should ignore owner specialization");
        }
        for (op, shape) in [
            (RuntimeIntrinsicOperation::NumberAdd, RuntimeIntrinsicFastShape::ImmediateIntImmediateInt),
            (RuntimeIntrinsicOperation::BytesSize, RuntimeIntrinsicFastShape::BytesObject),
            (RuntimeIntrinsicOperation::StringByteCount, RuntimeIntrinsicFastShape::StringObject),
        ] {
            let contract = op.lane_contract(shape, RuntimeIntrinsicCoverage::FastShapeOnly).expect("lane contract");
            assert!(!contract.ignores_owner_specialization, "{op:?} must not ignore owner specialization");
        }
    }
}
