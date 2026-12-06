//! Shared VM-independent runtime-intrinsic vocabulary (RIF-001 / RTO-003).

/// Semantic runtime-intrinsic operation identity.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicOperation {
    NumberMul,
    NumberAdd,
    NumberSub,
    NumberLess,
    NumberLessEqual,
    NumberGreater,
    NumberGreaterEqual,
    NumberFloorDivide,
    NumberRemainder,
}

/// Runtime representation lane required for fast-path execution.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RuntimeIntrinsicFastShape {
    ImmediateIntImmediateInt,
}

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
