//! Declaration records, superclasses, aliases, callables, and fields.

use crate::generic::{GenericParameterModeRef, GenericSignatureRecordId};
use crate::identity::{SourceSpanRef, StableCallableRef, StableDeclarationRef, StableFieldRef, StableStaticDomainDeclarationRef};
use crate::kind::KindNodeId;
use crate::type_node::TypeNodeId;
use serde::{Deserialize, Serialize};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct DeclarationRecordId(pub u32);

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct DeclarationTypeFlags {
    pub is_abstract: bool,
    pub is_final: bool,
    pub is_trait: bool,
}

/// Stable phase of a canonical algebraic declaration.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum AlgebraicPhaseRef {
    Runtime,
    TypeOnly,
}

/// Stable product/sum shape of a canonical algebraic declaration.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum AlgebraicShapeRef {
    Product,
    Sum,
}

/// Stable algebraic declaration facts retained alongside the nominal declaration.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct AlgebraicDeclarationRecord {
    pub phase: AlgebraicPhaseRef,
    pub shape: AlgebraicShapeRef,
}

/// One parameter of the declaration that owns a static domain. Associated
/// domain specializations validate their owner environment against this
/// ordered parameter shape.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct StaticDomainParameterRecord {
    pub kind: KindNodeId,
    pub mode: GenericParameterModeRef,
}

/// One stable constructor/case declaration in a static domain.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct StaticDomainCaseRecord {
    pub name: Box<str>,
    pub parameter_kinds: Box<[KindNodeId]>,
}

/// Declaration catalog for a nominal or associated static domain. Associated
/// owner arguments remain on `StaticDomainRef`; this record describes the
/// declaration shared by all specializations.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct StaticDomainDeclarationRecord {
    pub declaration: StableStaticDomainDeclarationRef,
    pub owner_parameters: Box<[StaticDomainParameterRecord]>,
    pub cases: Box<[StaticDomainCaseRecord]>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct DeclarationTypeRecord {
    pub declaration: StableDeclarationRef,
    pub form: TypeNodeId,
    pub kind: KindNodeId,
    pub generic_signature: Option<GenericSignatureRecordId>,
    pub superclass_template: Option<TypeNodeId>,
    pub instance_callables: Box<[StableCallableRef]>,
    pub class_callables: Box<[StableCallableRef]>,
    pub instance_fields: Box<[StableFieldRef]>,
    pub class_fields: Box<[StableFieldRef]>,
    pub flags: DeclarationTypeFlags,
    #[serde(default)]
    pub algebraic: Option<AlgebraicDeclarationRecord>,
    pub source: Option<SourceSpanRef>,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct AliasRecordId(pub u32);

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct TypeAliasRecord {
    pub declaration: StableDeclarationRef,
    pub generic_signature: Option<GenericSignatureRecordId>,
    pub target: TypeNodeId,
    pub source: Option<SourceSpanRef>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum PublishedTypeAuthority {
    DeclaredAnnotation,
    TrustedNative,
    GeneratedDeclaration,
    CompilerInferred,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum DynamicReasonRef {
    ExplicitEscape,
    UncheckedBoundary,
    UnsupportedNative,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum UnknownReasonRef {
    UnannotatedDeclaration,
    InferenceFailed,
    OpaqueNative,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum MetadataUnavailableReason {
    StrippedByProfile,
    UnloadedModule,
    IncompatibleModel,
    DynamicReplacement,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum PublishedTypeSlot {
    Known { form: TypeNodeId, authority: PublishedTypeAuthority },
    Dynamic { reason: DynamicReasonRef },
    Unknown { reason: UnknownReasonRef },
    Unavailable { reason: MetadataUnavailableReason },
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct CallableRecordId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum RestModeRef {
    None,
    /// Legacy (schema < 18) positional lane. Current exports use [`RestModeRef::Positional`].
    Anonymous,
    /// Legacy (schema < 18) labeled-or-complete lane. Current exports use the exact lane.
    Named,
    /// Schema 18: positional rest lane.
    Positional,
    /// Schema 18: labeled rest lane.
    Labeled,
    /// Schema 18: complete (positional and labeled) rest lane.
    Complete,
}

impl RestModeRef {
    /// Whether the mode is only expressible in schema 18 or newer.
    pub const fn requires_schema_18(self) -> bool {
        matches!(self, Self::Positional | Self::Labeled | Self::Complete)
    }
}

/// Structural callable rest value role. The parameter type is the operand;
/// this tag distinguishes a repeated element from the entire captured Pack.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum RestValueKindRef {
    Unconstrained,
    Element,
    Lane,
}

/// Exact value contract attached to a schema-18 rest parameter.
///
/// This is separate from `CallableParameterRecord.ty`: the latter is retained
/// for the legacy declared-type projection, while a rest parameter can instead
/// constrain the whole captured lane or be explicitly unconstrained.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum RestContractRef {
    /// No element or lane restriction was declared.
    Unconstrained,
    /// Every captured value is governed by this element contract.
    Element(PublishedTypeSlot),
    /// The captured lane itself has this exact type-form contract.
    Lane(TypeNodeId),
    /// Source carried a rest annotation whose semantic operand was invalid.
    Invalid,
}

/// Exact semantic role of one schema-18 callable parameter.
///
/// Setter/subscript assigned values are not ordinary positional slots, and rest
/// parameters carry both their lane and contract. Keeping this role explicit
/// avoids reconstructing semantics from selector spelling at reflection time.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum CallableParameterRoleRef {
    Positional,
    Labeled,
    Assigned,
    Rest { mode: RestModeRef, contract: RestContractRef },
}

/// Declaration-owned static-call contract of a callable (schema 18).
///
/// Records only the declared contract; static eligibility is a separate computed property.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum StaticCallContractRef {
    /// The callable carries no `const` declaration.
    RuntimeOrdinary,
    /// The callable is declared `const`.
    DeclaredConst,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct CallableParameterRecord {
    pub index: u32,
    pub local_name: Box<str>,
    pub external_label: Option<Box<str>>,
    pub rest: RestModeRef,
    /// Exact parameter role added by schema 18. Older bundles decode this as
    /// unavailable rather than guessing from labels or selector spelling.
    #[serde(default)]
    pub role: Option<CallableParameterRoleRef>,
    pub ty: PublishedTypeSlot,
    pub source: Option<SourceSpanRef>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct CallableSemanticRecord {
    pub callable: StableCallableRef,
    pub generic_signature: Option<GenericSignatureRecordId>,
    pub parameters: Box<[CallableParameterRecord]>,
    pub return_type: PublishedTypeSlot,
    /// Declaration-owned return requirement (schema 18). `None` means unavailable
    /// on bundles older than 18; it is never reconstructed from `return_type`,
    /// which may carry a compiler-inferred result.
    #[serde(default)]
    pub declared_return_type: Option<PublishedTypeSlot>,
    /// Declaration-owned static-call contract (schema 18). `None` means unavailable.
    #[serde(default)]
    pub static_call_contract: Option<StaticCallContractRef>,
    /// Exact final-member declaration flag (schema 18). `None` means unavailable
    /// on older bundles; consumers must not silently default unavailable to false.
    #[serde(default)]
    pub is_final: Option<bool>,
    /// Exact compiler-owned intrinsic declaration flag (schema 18). `None` means
    /// unavailable on older bundles.
    #[serde(default)]
    pub is_intrinsic: Option<bool>,
    pub source: Option<SourceSpanRef>,
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct FieldRecordId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum FieldMutabilityRef {
    Immutable,
    Mutable,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct FieldSemanticRecord {
    pub field: StableFieldRef,
    pub mutability: FieldMutabilityRef,
    pub ty: PublishedTypeSlot,
    pub source: Option<SourceSpanRef>,
}
