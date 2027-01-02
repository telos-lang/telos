//! Canonical global type-term graph.

use crate::fingerprint::Fingerprint128;
use crate::generic::{StableAssociatedTypeRequirementRef, StableTraitApplicationRef, StableTypeParameterRef};
use crate::identity::{StableDeclarationRef, StableDispatchSide};
use crate::kind::{KindNodeId, StaticDomainRef};
use crate::scalar::StaticInt;
use crate::scoped_type::TypeLambdaRef;
use serde::{Deserialize, Serialize};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct TypeNodeId(pub u32);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum SelfRoleRef {
    InstanceType,
    ReceiverValue,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct SelfTypeRef {
    pub owner: StableDeclarationRef,
    pub side: StableDispatchSide,
    pub role: SelfRoleRef,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum StructuralMemberPresenceRef {
    #[default]
    Required,
    Optional,
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum AnonymousTupleRemainderRef {
    #[default]
    None,
    Unconstrained,
    Typed(TypeNodeId),
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum AnonymousRecordRemainderRef {
    // Legacy implicit-key-domain forms.
    Unconstrained,
    Typed(TypeNodeId),
    /// Schema v20: retain the exact key domain.
    KeyedUnconstrained {
        key_type: TypeNodeId,
    },
    KeyedTyped {
        key_type: TypeNodeId,
        value_type: TypeNodeId,
    },
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct TupleElementRef {
    pub label: Option<Box<str>>,
    pub ty: TypeNodeId,
    #[serde(default)]
    pub presence: StructuralMemberPresenceRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize)]
pub struct RecordFieldRef {
    pub key: FieldKeyRef,
    pub ty: TypeNodeId,
    #[serde(default)]
    pub presence: StructuralMemberPresenceRef,
}

impl crate::budgeted::BudgetDecode for RecordFieldRef {
    fn decode(json: &mut crate::budgeted::Decoder<'_, '_>) -> Result<Self, crate::budgeted::DecodeError> {
        json.nested(|json| {
            let mut key: Option<FieldKeyRef> = None;
            let mut name: Option<Box<str>> = None;
            let mut ty: Option<TypeNodeId> = None;
            let mut presence: Option<StructuralMemberPresenceRef> = None;
            json.cursor.expect(b'{')?;
            let mut first = true;
            while let Some(k) = json.cursor.object_key(&mut first)? {
                if k.equals("key") {
                    key = Some(<FieldKeyRef as crate::budgeted::BudgetDecode>::decode(json)?);
                    continue;
                }
                if k.equals("name") {
                    name = Some(<Box<str> as crate::budgeted::BudgetDecode>::decode(json)?);
                    continue;
                }
                if k.equals("ty") {
                    ty = Some(<TypeNodeId as crate::budgeted::BudgetDecode>::decode(json)?);
                    continue;
                }
                if k.equals("presence") {
                    presence = Some(<StructuralMemberPresenceRef as crate::budgeted::BudgetDecode>::decode(json)?);
                    continue;
                }
                json.cursor.skip_value()?;
            }
            let key = match (key, name) {
                (Some(k), _) => k,
                (None, Some(name)) => FieldKeyRef::Symbol(name),
                (None, None) => return Err(crate::budgeted::DecodeError::Syntax("missing metadata field key")),
            };
            let ty = ty.ok_or(crate::budgeted::DecodeError::Syntax("missing metadata field ty"))?;
            let presence = presence.unwrap_or_default();
            Ok(RecordFieldRef { key, ty, presence })
        })
    }
}

impl<'de> Deserialize<'de> for RecordFieldRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct RawField {
            key: Option<FieldKeyRef>,
            name: Option<Box<str>>,
            ty: TypeNodeId,
            #[serde(default)]
            presence: StructuralMemberPresenceRef,
        }
        let raw = RawField::deserialize(deserializer)?;
        let key = match (raw.key, raw.name) {
            (Some(k), _) => k,
            (None, Some(name)) => FieldKeyRef::Symbol(name),
            (None, None) => return Err(serde::de::Error::missing_field("key")),
        };
        Ok(Self {
            key,
            ty: raw.ty,
            presence: raw.presence,
        })
    }
}

pub use crate::field_key::FieldKeyRef;

/// One field of a generalized Record type.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct GeneralRecordFieldRef {
    pub key: FieldKeyRef,
    pub ty: TypeNodeId,
    pub presence: StructuralMemberPresenceRef,
}

/// Canonical Record tail, retaining its key domain when anonymous.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum GeneralRecordTailRef {
    Closed,
    Parameter(StableTypeParameterRef),
    AnonymousUnconstrained { key_type: TypeNodeId },
    AnonymousTyped { key_type: TypeNodeId, value_type: TypeNodeId },
}

/// Generalized Record projection used for semantic fingerprints before the
/// metadata schema adopts the new wire form.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct GeneralRecordTypeRef {
    pub fields: Box<[GeneralRecordFieldRef]>,
    pub tail: GeneralRecordTailRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct OpenTupleTypeRef {
    pub elements: Box<[TupleElementRef]>,
    #[serde(default)]
    pub positional_remainder: AnonymousTupleRemainderRef,
    #[serde(default)]
    pub labeled_remainder: AnonymousTupleRemainderRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct AnonymousRecordTypeRef {
    pub fields: Box<[RecordFieldRef]>,
    pub remainder: AnonymousRecordRemainderRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct CallableParamRef {
    pub label: Option<Box<str>>,
    pub ty: TypeNodeId,
    pub rest: bool,
    /// v23: exact source-owned rest lane. Legacy boolean-only rest
    /// parameters have no usable lane authority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest_mode: Option<crate::declaration::RestModeRef>,
    /// v25: exact rest value role; absent legacy roles certify no value contract.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest_value: Option<crate::declaration::RestValueKindRef>,
}

impl CallableParamRef {
    /// None means the legacy representation cannot authenticate a rest lane.
    pub fn exact_rest_mode(&self) -> Option<crate::declaration::RestModeRef> {
        use crate::declaration::RestModeRef as R;
        match (self.rest, self.rest_mode) {
            (false, None) => Some(R::None),
            (true, Some(mode @ (R::Positional | R::Labeled | R::Complete))) => Some(mode),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct CallableTypeRef {
    pub parameters: Box<[CallableParamRef]>,
    pub return_type: TypeNodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct OpenRecordTypeRef {
    pub fields: Box<[RecordFieldRef]>,
    pub tail: StableTypeParameterRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct LabeledTypePackElementRef {
    pub label: Box<str>,
    pub element: TypeNodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum TypeMemberSelectorRef {
    Named(Box<str>),
    Subscript,
    Any,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum SelectorKindRef {
    Getter,
    Setter,
    Method,
    SubscriptGet,
    SubscriptSet,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum SelectorKindPatternRef {
    AnyNamed,
    NamedAccessors,
    AnySubscript,
    Exact(SelectorKindRef),
    Any,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum SelectorSlotRef {
    Positional,
    Label(Box<str>),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct SelectorPatternRef {
    pub base: TypeMemberSelectorRef,
    pub kind: SelectorKindPatternRef,
    pub prefix: Box<[SelectorSlotRef]>,
    pub suffix: Box<[SelectorSlotRef]>,
    pub has_gap: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum TypeMemberArgumentRef {
    Type(TypeNodeId),
    ConstInt(StaticInt),
    SelectorPattern(SelectorPatternRef),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct TypeMemberProjectionRef {
    pub subject: TypeNodeId,
    pub selector: TypeMemberSelectorRef,
    pub arguments: Box<[TypeMemberArgumentRef]>,
    /// Stable source member identity for source-selected projections. New
    /// public source-authored intrinsic projections retain this field; `None`
    /// remains accepted for older metadata and internal synthetic projections.
    #[serde(default)]
    pub source_declaration: Option<crate::identity::StableTypeMemberRef>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct StaticConstructorRef {
    pub declaration: StableDeclarationRef,
    pub case_name: Box<str>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum StaticArgumentRef {
    Term(TypeNodeId),
    RecordRow(RecordRowRef),
    /// In-process query projection; versioned metadata bundles reject it.
    GeneralRecordRow(GeneralRecordTypeRef),
    DynamicType,
    /// A static value of the bundle's value table, e.g. the `3` of `Vector<Float, 3>`.
    Value(crate::static_value::StaticValueNodeId),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct RecordRowRef {
    pub fields: Box<[RecordFieldRef]>,
    #[serde(default)]
    pub tail: Option<crate::generic::StableTypeParameterRef>,
    #[serde(default)]
    pub remainder: Option<AnonymousRecordRemainderRef>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct StaticDataRef {
    pub domain: StaticDomainRef,
    pub constructor: StaticConstructorRef,
    pub arguments: Box<[StaticArgumentRef]>,
}

/// Application of a Type-returning static definition with type-form arguments.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct StaticTypeApplicationRef {
    pub definition: crate::identity::StableDeclarationRef,
    pub arguments: Box<[TypeNodeId]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct PackTypeRef {
    pub elements: Box<[TupleElementRef]>,
    #[serde(default)]
    pub positional_remainder: AnonymousTupleRemainderRef,
    #[serde(default)]
    pub labeled_remainder: AnonymousTupleRemainderRef,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct SurfaceRouteArmRef {
    pub signature: TypeNodeId,
    #[serde(default)]
    pub is_final: bool,
    #[serde(default)]
    pub routable: bool,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct SurfaceRowEntryRef {
    pub selector: Box<str>,
    #[serde(default)]
    pub optional: bool,
    pub arms: Box<[SurfaceRouteArmRef]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct SurfaceRestEntryRef {
    /// Legacy pattern text or the schema-26 declared rest-domain encoding.
    pub pattern: Box<str>,
    #[serde(default)]
    pub optional: bool,
    pub arms: Box<[SurfaceRouteArmRef]>,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum SurfaceRowTailRef {
    Closed,
    Open,
    Parameter(StableTypeParameterRef),
    Projection(TypeNodeId),
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct SurfaceRowRef {
    pub entries: Box<[SurfaceRowEntryRef]>,
    #[serde(default)]
    pub rest_entries: Box<[SurfaceRestEntryRef]>,
    pub tail: SurfaceRowTailRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct ExistentialBindingRef {
    pub requirement: StableAssociatedTypeRequirementRef,
    pub ty: TypeNodeId,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum TypeNode {
    Never,
    Unit,
    Any,
    ConstInt(StaticInt),
    StaticData(StaticDataRef),
    Nominal {
        declaration: StableDeclarationRef,
    },
    Applied {
        origin: TypeNodeId,
        arguments: Box<[StaticArgumentRef]>,
    },
    TypeForm(crate::kind::KindNodeId),
    BoundType(u32),
    Union(Box<[TypeNodeId]>),
    /// Canonical flat proper-type intersection. Schema v22+.
    Intersection(Box<[TypeNodeId]>),
    Tuple(Box<[TupleElementRef]>),
    Record(Box<[RecordFieldRef]>),
    GeneralRecord(GeneralRecordTypeRef),
    Callable(CallableTypeRef),
    Parameter(StableTypeParameterRef),
    SelfType(SelfTypeRef),
    TypeLambda(TypeLambdaRef),
    OpenRecord(OpenRecordTypeRef),
    AssociatedProjection {
        subject: TypeNodeId,
        trait_application: StableTraitApplicationRef,
        requirement: StableAssociatedTypeRequirementRef,
    },
    TypePack(Box<[TypeNodeId]>),
    /// Private open positional kinded lane retained for variadic inference.
    OpenTypePack {
        fixed: Box<[TypeNodeId]>,
        remainder: AnonymousTupleRemainderRef,
    },
    LabeledTypePack(Box<[LabeledTypePackElementRef]>),
    /// Private open labeled kinded lane retained for variadic inference.
    OpenLabeledTypePack {
        fixed: Box<[LabeledTypePackElementRef]>,
        remainder: AnonymousTupleRemainderRef,
    },
    CompleteTypePack {
        positionals: TypeNodeId,
        labeled: TypeNodeId,
    },
    TypePackConcat(Box<[TypeNodeId]>),
    LabeledTypePackConcat(Box<[TypeNodeId]>),
    TupleFromPacks {
        positionals: TypeNodeId,
        labeled: TypeNodeId,
    },
    CallableFromPacks {
        positionals: TypeNodeId,
        labeled: TypeNodeId,
        return_type: TypeNodeId,
    },
    TypeMemberProjection(TypeMemberProjectionRef),
    OpenTuple(OpenTupleTypeRef),
    AnonymousRecord(AnonymousRecordTypeRef),
    Pack(PackTypeRef),
    PackFromPacks {
        positionals: TypeNodeId,
        labeled: TypeNodeId,
    },
    /// The singleton type `exact(v)` of one value of the bundle's value table.
    Exact(crate::static_value::StaticValueNodeId),
    /// Symbolic application of a Type-returning static definition.
    StaticApplication(StaticTypeApplicationRef),
    /// Structural behavioral surface `protocol { ... }`.
    Surface(SurfaceRowRef),
    /// Recursive structural behavioral surface (`mu` binder around a surface row).
    RecursiveSurface(SurfaceRowRef),
    /// De Bruijn index referencing an enclosing `RecursiveSurface`.
    SurfaceSelf(u32),
    /// Exact enum variant case type (`ExactCase<Variant, Enum>`).
    ExactCase {
        variant: crate::identity::StableVariantRef,
        enum_type: TypeNodeId,
    },
    /// A proper type describing a trait requirement. No witness is implied.
    Existential {
        trait_application: StableTraitApplicationRef,
        associated: Box<[ExistentialBindingRef]>,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct TypeNodeEntry {
    pub kind: KindNodeId,
    pub form: TypeNode,
    pub structural_fingerprint: Fingerprint128,
}
