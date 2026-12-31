//! Semantic primitive metadata and descriptor types.

use crate::types::{CallableTypeSpec, ParameterTupleSpec, TypeExprSpec};
use crate::universe::UniverseKey;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum NativeDispatch {
    Instance,
    Class,
}

pub use telos_common::modifier::Visibility as NativeVisibility;
pub use telos_common::modifier::Visibility;
pub use telos_common::runtime_intrinsic::{
    RuntimeIntrinsicCoverage, RuntimeIntrinsicDomainRepresentation, RuntimeIntrinsicExecutionLaneContract, RuntimeIntrinsicFastShape,
    RuntimeIntrinsicOperation, RuntimeIntrinsicOperationDescriptor, RuntimeIntrinsicTotality,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum NativeStability {
    Unspecified,
    Experimental,
    Stable,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum RaisesSpec {
    Unknown,
    Known(&'static [TypeExprSpec]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum NativeEffect {
    Mutation,
    Io,
    Scheduling,
    Reflection,
    Nondeterminism,
    Blocking,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum EffectSpec {
    Unknown,
    Pure,
    Known(&'static [NativeEffect]),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ReturnFlowSpec {
    Value,
    Receiver,
    Argument(usize),
    Never,
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum NativeIntrinsicId {
    BoolAnd,
    BoolOr,
    BoolNot,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum NativeTrust {
    Ordinary,
    Privileged,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum PrimitiveAbi {
    Value,
    Shape,
}

/// Describes what the native callable types mean for source binding.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum NativeSignatureMode {
    /// The native callable types are the semantic contract and must match the
    /// source declaration exactly.
    #[default]
    Exact,
    /// The native callable types describe only an erased host ABI boundary;
    /// an explicit canonical source declaration supplies language-level
    /// generic semantics.
    AbiErased,
}

/// Release metadata attached to one native declaration.
///
/// Kept as one value so every projection can preserve lifecycle information
/// without reinterpreting the individual optional fields.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct NativeLifecycleSpec {
    pub since: Option<&'static str>,
    pub deprecated_since: Option<&'static str>,
    pub replacement: Option<&'static str>,
}

impl NativeLifecycleSpec {
    pub const UNKNOWN: Self = Self {
        since: None,
        deprecated_since: None,
        replacement: None,
    };

    pub const fn is_consistent(self) -> bool {
        match self.replacement {
            Some(_) => self.deprecated_since.is_some(),
            None => true,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct PrimitiveKey {
    pub owner: UniverseKey,
    pub side: NativeDispatch,
    pub selector: &'static str,
    /// Exact typed-arm label within the dispatch entry named by
    /// `owner`/`side`/`selector`.
    ///
    /// Empty for the sole native binding of an entry. A non-empty label
    /// names one exact source callable of a multi-arm typed route; several
    /// rows may then share an entry, each carrying its own exact signature,
    /// result and effect contract. The label is identity only: a source arm
    /// binds to a row by exact signature, never by label spelling.
    pub arm: &'static str,
}

impl PrimitiveKey {
    pub const fn sort_key(&self) -> (UniverseKey, NativeDispatch, &'static str, &'static str) {
        (self.owner, self.side, self.selector, self.arm)
    }

    /// Whether this row binds one exact arm of a typed route entry.
    pub const fn is_typed_arm(&self) -> bool {
        !self.arm.is_empty()
    }
}

/// A native instance default belongs to the trait, independent of the
/// implementing value's class. The path is relative to the Universe project.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NativeTraitDefaultKey {
    pub module_path: &'static str,
    pub trait_name: &'static str,
    pub selector: &'static str,
}

/// Stable identity of a native module function in the canonical Universe.
///
/// `module_path` is relative to the canonical `universe` project (for example,
/// `math.float_kernel`). Together with the exact selector it identifies the
/// callable held by that module's synthetic behavior class. Module functions
/// always use instance dispatch and have one source callable per selector.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct NativeModuleFunctionKey {
    pub module_path: &'static str,
    pub selector: &'static str,
}

impl NativeModuleFunctionKey {
    pub const fn sort_key(&self) -> (&'static str, &'static str) {
        (self.module_path, self.selector)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
/// Execution provenance of a callable implementation. This is deliberately
/// separate from the language-level `telos | native | foreign` category.
pub enum ImplementationProvenance {
    Source,
    NativePrimitive,
    Generated,
    Abstract,
    External,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeSourceSpec {
    pub module_path: &'static str,
    pub rust_name: &'static str,
    pub file: &'static str,
    pub line: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TerminationSpec {
    #[default]
    Unknown,
    Terminates,
    MayDiverge,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NativeAnchorPolicy {
    #[default]
    Required,
    Hidden,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrimitiveSurfaceSpec {
    pub key: PrimitiveKey,
    pub visibility: NativeVisibility,
    pub stability: NativeStability,
    pub anchor: NativeAnchorPolicy,
    pub signature_mode: NativeSignatureMode,

    pub params: &'static ParameterTupleSpec,
    pub returns: &'static TypeExprSpec,
    pub callable: &'static CallableTypeSpec,

    pub raises: RaisesSpec,
    pub effects: EffectSpec,
    pub flow: ReturnFlowSpec,
    pub termination: TerminationSpec,

    pub since: Option<&'static str>,
    pub deprecated_since: Option<&'static str>,
    pub replacement: Option<&'static str>,

    pub lifecycle: NativeLifecycleSpec,

    pub intrinsic: Option<NativeIntrinsicId>,
    pub runtime_intrinsic: Option<RuntimeIntrinsicOperation>,
    pub trust: NativeTrust,
    pub docs: Option<&'static str>,
    pub conceptual: Option<&'static str>,
}
