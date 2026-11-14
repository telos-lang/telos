//! Kind models distinguishing value types from type constructors.

use super::id::{KindId, StaticDomainId, TypeId, TypeParameterId};

/// Canonical interned kind of a type-level entity (Type-Level and Static Domains §5).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum KindData {
    /// `Kind::Type`: proper types.
    Type,
    /// `Kind::SelectorRow`: structural protocol selector rows.
    SelectorRow,
    /// `Kind::Row(field)`: unordered Record field rows whose field values have classifier `field`.
    Row { field: TypeId },
    /// `Kind::Arrow(parameters, result)`: a type-level function over classifiers.
    Arrow { parameters: Box<[ParameterClassifier]>, result: TypeId },
    /// `Kind::Bound(level)`: the kind given by an earlier arrow parameter classified by `Kind`.
    /// Legal only inside the parameters and result of an arrow (DOM-BOUND-CLOSED). Phase 3.
    Bound { level: u32 },
    /// Internal: the kind denoted by a body-scope generic parameter whose classifier is `Kind`.
    /// Never converted to a `Kind` value and never exported; replaced by `Bound` when the
    /// enclosing declaration's arrow is built.
    Parameter(TypeParameterId),
    /// Internal: the representation kind of a TypePack-family node that encodes a static pack
    /// value whose elements are type-level entities of classifier `element`.
    PackRepr { lane: PackLane, element: TypeId },
    /// Legacy static-term domain, kept only until P2 phase 2b deletes `TypeData::ConstInt`
    /// and `TypeData::StaticData`.
    StaticDomain(StaticDomainId),
}

/// One arrow parameter: how arguments are collected and the classifier of each element.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ParameterClassifier {
    /// Mode specifying how arguments are captured.
    pub mode: BinderMode,
    /// Proper type classifying each element of this parameter.
    pub element: TypeId,
}

impl ParameterClassifier {
    /// Creates a single parameter classifier.
    pub const fn single(element: TypeId) -> Self {
        Self {
            mode: BinderMode::Single,
            element,
        }
    }
}

/// Mirror of `universe.type.domain.BinderMode`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BinderMode {
    /// Single parameter: `T`.
    Single,
    /// Positional variadic capture: `*Ts`.
    Positional,
    /// Labeled variadic capture: `**Ls`.
    Labeled,
    /// Complete variadic capture: `***Es`.
    Complete,
    /// Field row capture: `**Fs`.
    Fields,
}

/// Lane of an internal pack representation node.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PackLane {
    /// Positional lane.
    Positional,
    /// Labeled lane.
    Labeled,
    /// Complete lane.
    Complete,
}

/// Kind application error conditions.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum KindApplicationError {
    /// Kind is not applicable.
    #[error("kind is not applicable: {kind:?}")]
    NotApplicable { kind: KindId },
    /// Supplied argument count exceeds accepted parameters.
    #[error("too many kind arguments: supplied {supplied}, accepted {accepted}")]
    TooManyArguments { supplied: usize, accepted: usize },
    /// Argument kind mismatch.
    #[error("argument kind mismatch at index {index}: expected {expected:?}, actual {actual:?}")]
    ArgumentKindMismatch { index: usize, expected: KindId, actual: KindId },
    /// Argument value not in classifier.
    #[error("argument value not in classifier at index {index}: expected {expected:?}")]
    ValueNotInClassifier { index: usize, expected: TypeId },
}
