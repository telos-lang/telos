//! Portable canonical type graph. All graph ID families are distinct types.
use crate::module_world::{Decode, Wire, invalid, record, tagged};
use crate::semantic::static_value::{ArtifactStaticValueId, StaticValueEdge, StaticValueGraphV1};
use crate::semantic::world::StableConformanceHeadRefV1;
use crate::{ArtifactError, BinaryReader, BinaryWriter, ValidationLimits};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::*;

pub const TYPE_GRAPH_SCHEMA_V1: u32 = 1;
pub const TYPE_GRAPH_SCHEMA_V2: u32 = 2;
/// Type graphs that embed their paired static values (P2 T5): value arguments and `exact(v)`.
pub const TYPE_GRAPH_SCHEMA_V3: u32 = 3;
/// Type graphs whose parameter rows carry the binder's value classifier
/// (`N: Int`, `Sel: Selector`), so imported binders keep their meaning.
pub const TYPE_GRAPH_SCHEMA_V4: u32 = 4;
/// Selector-pattern type-member arguments.
pub const TYPE_GRAPH_SCHEMA_V5: u32 = 5;
/// Graphs embedding static bound Family values.
pub const TYPE_GRAPH_SCHEMA_V6: u32 = 6;
/// Graphs embedding static `SelectorPattern` values.
pub const TYPE_GRAPH_SCHEMA_V7: u32 = 7;
/// Graphs with canonical proper-type intersection nodes.
pub const TYPE_GRAPH_SCHEMA_V8: u32 = 8;
/// Scoped callable types with exact rest modes.
pub const TYPE_GRAPH_SCHEMA_V9: u32 = 9;
/// Structural callable value-contract roles.
pub const TYPE_GRAPH_SCHEMA_V10: u32 = 10;
/// Explicit declared structural rest domains.
pub const TYPE_GRAPH_SCHEMA_V11: u32 = 11;
/// Scoped open proper Tuple terms, retaining independent remainder children.
pub const TYPE_GRAPH_SCHEMA_V12: u32 = 12;
/// Private open positional/labeled kinded lanes for variadic inference.
pub const TYPE_GRAPH_SCHEMA_V13: u32 = 13;
/// Wildcard selector patterns (`TypeMemberSelectorV1::Any`, `SelectorKindPatternV1::Any`).
pub const TYPE_GRAPH_SCHEMA_V14: u32 = 14;
pub const TYPE_GRAPH_SCHEMA_CURRENT: u32 = TYPE_GRAPH_SCHEMA_V14;
macro_rules! graph_id {
    ($($name:ident),* $(,)?) => { $(
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, serde::Serialize)]
        pub struct $name(pub u32);
        impl Wire for $name {
            fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> { self.0.write(out) }
            fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> { Ok(Self(u32::read(input)?)) }
        }
    )* };
}
graph_id!(
    ArtifactTypeId,
    ArtifactKindId,
    ArtifactTypeParameterId,
    ArtifactScopedTypeId,
    ArtifactTypeLambdaId,
    ArtifactRecordRowId,
    ArtifactFamilyTypeId,
    ArtifactVariantTypeId,
    ArtifactStaticDomainId,
    ArtifactStaticConstructorId
);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum CanonicalRootFamilyTag {
    DeclarationShell = 1,
    HierarchyAndAlias = 2,
    GenericSignature = 3,
    ConstructorContract = 4,
    DataContract = 5,
    EnumContract = 6,
    VariantContract = 7,
    ParameterCurrentSlot = 8,
    CallableSignature = 9,
    SurfaceAndDispatch = 10,
    TraitAndConformance = 11,
    TypeMemberAndDomain = 12,
    StaticDefAndBinding = 13,
    CallableAnalysis = 14,
    SelectedQueryRoot = 15,
    StaticValue = 16,
    CallableDefinition = 17,
}

impl Wire for CanonicalRootFamilyTag {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(*self as u8);
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            1 => Ok(Self::DeclarationShell),
            2 => Ok(Self::HierarchyAndAlias),
            3 => Ok(Self::GenericSignature),
            4 => Ok(Self::ConstructorContract),
            5 => Ok(Self::DataContract),
            6 => Ok(Self::EnumContract),
            7 => Ok(Self::VariantContract),
            8 => Ok(Self::ParameterCurrentSlot),
            9 => Ok(Self::CallableSignature),
            10 => Ok(Self::SurfaceAndDispatch),
            11 => Ok(Self::TraitAndConformance),
            12 => Ok(Self::TypeMemberAndDomain),
            13 => Ok(Self::StaticDefAndBinding),
            14 => Ok(Self::CallableAnalysis),
            15 => Ok(Self::SelectedQueryRoot),
            16 => Ok(Self::StaticValue),
            17 => Ok(Self::CallableDefinition),
            _ => Err(invalid("invalid CanonicalRootFamilyTag")),
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum StableOwnerRef {
    Declaration(StableDeclarationRef),
    Callable(StableCallableRef),
    Impl(StableImplRef),
    Module(StableModuleRef),
    TypeMember(StableTypeMemberRef),
    Variant(StableVariantRef),
    ConformanceHead(StableConformanceHeadRefV1),
}

impl Wire for StableOwnerRef {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Declaration(decl) => {
                out.write_u8(0);
                decl.write(out)
            }
            Self::Callable(callable) => {
                out.write_u8(1);
                callable.write(out)
            }
            Self::Impl(imp) => {
                out.write_u8(2);
                imp.write(out)
            }
            Self::Module(module) => {
                out.write_u8(3);
                module.write(out)
            }
            Self::TypeMember(tm) => {
                out.write_u8(4);
                tm.write(out)
            }
            Self::Variant(v) => {
                out.write_u8(5);
                v.write(out)
            }
            Self::ConformanceHead(head) => {
                out.write_u8(6);
                head.write(out)
            }
        }
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Declaration(StableDeclarationRef::read(input)?)),
            1 => Ok(Self::Callable(StableCallableRef::read(input)?)),
            2 => Ok(Self::Impl(StableImplRef::read(input)?)),
            3 => Ok(Self::Module(StableModuleRef::read(input)?)),
            4 => Ok(Self::TypeMember(StableTypeMemberRef::read(input)?)),
            5 => Ok(Self::Variant(StableVariantRef::read(input)?)),
            6 => Ok(Self::ConformanceHead(StableConformanceHeadRefV1::read(input)?)),
            _ => Err(invalid("invalid StableOwnerRef tag")),
        })
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CanonicalTypeRootKey {
    pub family_tag: CanonicalRootFamilyTag,
    pub owner: StableOwnerRef,
    pub product_subkey: u32,
}

impl Wire for CanonicalTypeRootKey {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.family_tag.write(out)?;
        self.owner.write(out)?;
        self.product_subkey.write(out)?;
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                family_tag: CanonicalRootFamilyTag::read(input)?,
                owner: StableOwnerRef::read(input)?,
                product_subkey: u32::read(input)?,
            })
        })
    }
}

tagged!(#[derive(serde::Serialize)] VarianceV1 { 0 => Covariant, 1 => Contravariant, 2 => Invariant });
tagged!(#[derive(serde::Serialize)] ParameterModeV1 { 0 => Single, 1 => PositionalPack, 2 => LabeledPack, 3 => CompletePack });
tagged!(#[derive(serde::Serialize)] ParameterOwnerV1 { 0 => Declaration { owner: StableDeclarationRef }, 1 => Callable { owner: StableCallableRef }, 2 => Impl { owner: StableImplRef } });
/// One type-parameter binder row.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ParameterV1 {
    pub owner: ParameterOwnerV1,
    pub index: u32,
    pub name: String,
    pub kind: ArtifactKindId,
    /// Value domain of a Type-kinded value binder (`N: Int`, `Sel: Selector`).
    pub value_classifier: Option<ArtifactTypeId>,
    pub variance: VarianceV1,
    pub mode: ParameterModeV1,
}
impl Wire for ParameterV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_parameters
    }
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.owner.write(out)?;
        self.index.write(out)?;
        self.name.write(out)?;
        self.kind.write(out)?;
        self.value_classifier.write(out)?;
        self.variance.write(out)?;
        self.mode.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        // Standalone graphs are V4-only. Semantic worlds before V19 embed
        // parameter rows without a value classifier.
        let has_value_classifier = input
            .semantic_world_schema
            .is_none_or(|schema| schema >= crate::semantic::world::SEMANTIC_WORLD_SCHEMA_V19);
        input.nested(|input| {
            Ok(Self {
                owner: ParameterOwnerV1::read(input)?,
                index: u32::read(input)?,
                name: String::read(input)?,
                kind: ArtifactKindId::read(input)?,
                value_classifier: if has_value_classifier { Option::<ArtifactTypeId>::read(input)? } else { None },
                variance: VarianceV1::read(input)?,
                mode: ParameterModeV1::read(input)?,
            })
        })
    }
}
record!(
    #[derive(serde::Serialize)]
    VarianceOverrideV1 {
        owner: StableDeclarationRef,
        index: u32,
        variance: VarianceV1
    }
);
tagged!(#[derive(serde::Serialize)] StaticArgumentV1 { 0 => Term { term: ArtifactTypeId }, 1 => RecordRow { row: ArtifactRecordRowId }, 2 => DynamicType, 3 => Value { value: ArtifactStaticValueId } });
tagged!(#[derive(serde::Serialize)] StaticDomainV1 { 0 => ConstInt, 1 => Nominal { declaration: StableDeclarationRef }, 2 => Associated { declaration: StableAssociatedStaticDomainDeclarationRef, arguments: Vec<StaticArgumentV1> } });
record!(#[derive(serde::Serialize)] StaticConstructorV1 { domain: ArtifactStaticDomainId, declaration: StableDeclarationRef, case_name: String, parameter_kinds: Vec<ArtifactKindId> });
tagged!(#[derive(serde::Serialize)] PackLaneV1 { 0 => Positionals, 1 => Labeled, 2 => Complete });
tagged!(#[derive(serde::Serialize)] BinderModeV1 { 0 => Single, 1 => Positional, 2 => Labeled, 3 => Complete, 4 => Fields });
record!(
    #[derive(serde::Serialize)]
    ParameterClassifierV1 {
        mode: BinderModeV1,
        element: ArtifactTypeId
    }
);
tagged!(#[derive(serde::Serialize)] KindV1 limit max_kind_nodes {
    0 => Type,
    1 => Row { field: ArtifactTypeId },
    2 => Arrow { parameters: Vec<ParameterClassifierV1>, result: ArtifactTypeId },
    3 => Bound { level: u32 },
    4 => PackRepr { lane: PackLaneV1, element: ArtifactTypeId },
    5 => StaticDomain { domain: ArtifactStaticDomainId },
    6 => RecordRow,
    7 => TypePack,
    8 => LabeledTypePack,
    9 => CompleteTypePack,
    10 => LegacyArrow { parameters: Vec<ArtifactKindId>, result: ArtifactKindId },
    11 => SelectorRow,
});
tagged!(#[derive(serde::Serialize)] PresenceV1 { 0 => Required, 1 => Optional });
tagged!(#[derive(serde::Serialize)] FieldKeyV1 { 0 => Symbol { value: String }, 1 => String { value: String }, 2 => Int { decimal: String }, 3 => Bool { value: bool } });
record!(
    #[derive(serde::Serialize)]
    FieldV1 {
        key: FieldKeyV1,
        ty: ArtifactTypeId,
        presence: PresenceV1
    }
);
tagged!(#[derive(serde::Serialize)] RowTailV1 { 0 => Closed, 1 => Unconstrained { key_type: ArtifactTypeId }, 2 => Typed { key_type: ArtifactTypeId, value_type: ArtifactTypeId }, 3 => Parameter { parameter: ArtifactTypeParameterId }, 4 => Projection { ty: ArtifactTypeId } });
record!(#[derive(serde::Serialize)] RowV1 { fields: Vec<FieldV1>, tail: RowTailV1 });
tagged!(#[derive(serde::Serialize)] TupleRemainderV1 { 0 => None, 1 => Unconstrained, 2 => Typed { ty: ArtifactTypeId } });
record!(#[derive(serde::Serialize)] TupleElementV1 { label: Option<String>, ty: ArtifactTypeId });
record!(#[derive(serde::Serialize)] TupleV1 { elements: Vec<TupleElementV1>, positionals: TupleRemainderV1, labeled: TupleRemainderV1 });
record!(
    #[derive(serde::Serialize)]
    LabeledTypeV1 {
        label: String,
        ty: ArtifactTypeId
    }
);
tagged!(#[derive(serde::Serialize)] RestValueKindV1 { 0 => Unconstrained, 1 => Element, 2 => Lane });
tagged!(#[derive(serde::Serialize)] RestModeV1 {
    0 => None, 1 => Positional, 2 => Labeled, 3 => Complete,
    4 => PositionalContract { value: RestValueKindV1 },
    5 => LabeledContract { value: RestValueKindV1 },
    6 => CompleteContract { value: RestValueKindV1 },
});
impl RestModeV1 {
    fn declared_shape(&self) -> Option<telos_common::selector::RestParameterShape> {
        use telos_common::selector::RestParameterShape as S;
        match self {
            Self::None => Some(S::Fixed),
            Self::PositionalContract { .. } => Some(S::Positional),
            Self::LabeledContract { .. } => Some(S::Labeled),
            Self::CompleteContract { .. } => Some(S::Complete),
            _ => None,
        }
    }
    pub fn value_kind(&self) -> Option<telos_type_meta::declaration::RestValueKindRef> {
        let value = match self {
            Self::PositionalContract { value } | Self::LabeledContract { value } | Self::CompleteContract { value } => value,
            _ => return None,
        };
        use telos_type_meta::declaration::RestValueKindRef as R;
        Some(match value {
            RestValueKindV1::Unconstrained => R::Unconstrained,
            RestValueKindV1::Element => R::Element,
            RestValueKindV1::Lane => R::Lane,
        })
    }
}
record!(#[derive(serde::Serialize)] CallableParameterV1 { label: Option<String>, ty: ArtifactTypeId, rest: RestModeV1 });
record!(#[derive(serde::Serialize)] CallableV1 { parameters: Vec<CallableParameterV1>, result: ArtifactTypeId });
tagged!(#[derive(serde::Serialize)] SelectorKindV1 { 0 => Getter, 1 => Setter, 2 => Method, 3 => SubscriptGet, 4 => SubscriptSet });
tagged!(#[derive(serde::Serialize)] SelectorSlotV1 { 0 => Positional, 1 => Label { name: String } });
record!(#[derive(serde::Serialize)] OperationV1 { kind: SelectorKindV1, slots: Vec<SelectorSlotV1> });
tagged!(#[derive(serde::Serialize)] FamilyMemberKindV1 { 0 => Value, 1 => Callable });
record!(
    #[derive(serde::Serialize)]
    FamilyMemberV1 {
        operation: OperationV1,
        kind: FamilyMemberKindV1,
        ty: ArtifactTypeId
    }
);
record!(#[derive(serde::Serialize)] FamilyV1 { members: Vec<FamilyMemberV1> });
tagged!(#[derive(serde::Serialize)] SelfRoleV1 { 0 => InstanceType, 1 => ReceiverValue });
record!(
    #[derive(serde::Serialize)]
    SelfTypeV1 {
        owner: StableDeclarationRef,
        side: StableDispatchSide,
        role: SelfRoleV1
    }
);
record!(
    #[derive(serde::Serialize)]
    ExistentialBindingV1 {
        requirement_owner: StableDeclarationRef,
        requirement_index: u32,
        ty: ArtifactTypeId
    }
);
record!(#[derive(serde::Serialize)] AssociatedProjectionV1 { subject: ArtifactTypeId, trait_owner: StableDeclarationRef, trait_arguments: Vec<ArtifactTypeId>, requirement_owner: StableDeclarationRef, requirement_index: u32 });
tagged!(#[derive(serde::Serialize)] TypeMemberSelectorV1 { 0 => Named { name: String }, 1 => Subscript, 3 => Any });
tagged!(#[derive(serde::Serialize)] SelectorKindPatternV1 { 0 => AnyNamed, 1 => NamedAccessors, 2 => AnySubscript, 3 => Exact { kind: SelectorKindV1 }, 4 => Any });
record!(#[derive(serde::Serialize)] SelectorPatternArgumentV1 { base: TypeMemberSelectorV1, kind: SelectorKindPatternV1, prefix: Vec<SelectorSlotV1>, suffix: Vec<SelectorSlotV1>, has_gap: bool });
tagged!(#[derive(serde::Serialize)] ProjectionSubjectV1 { 0 => Type { ty: ArtifactTypeId }, 1 => RecordRow { row: ArtifactRecordRowId } });
tagged!(#[derive(serde::Serialize)] TypeMemberArgumentV1 { 0 => Type { ty: ArtifactTypeId }, 1 => ConstInt { decimal: String }, 2 => RecordRow { row: ArtifactRecordRowId }, 3 => SelectorPattern { pattern: SelectorPatternArgumentV1 } });
record!(#[derive(serde::Serialize)] TypeProjectionV1 { subject: ProjectionSubjectV1, selector: TypeMemberSelectorV1, arguments: Vec<TypeMemberArgumentV1>, source: Option<StableTypeMemberRef>, viewer: Option<StableModuleRef> });
record!(
    #[derive(serde::Serialize)]
    SurfaceRouteArmV1 {
        signature: ArtifactTypeId,
        is_final: bool,
        routable: bool
    }
);
record!(#[derive(serde::Serialize)] SurfaceRowEntryV1 { selector_encoded: String, optional: bool, arms: Vec<SurfaceRouteArmV1> });
record!(#[derive(serde::Serialize)] SurfaceRestEntryV1 { pattern_encoded: String, optional: bool, arms: Vec<SurfaceRouteArmV1> });
tagged!(#[derive(serde::Serialize)] SurfaceRowTailV1 {
    0 => Closed,
    1 => Open,
    2 => Parameter { parameter: ArtifactTypeParameterId },
    3 => Projection { ty: ArtifactTypeId }
});
record!(#[derive(serde::Serialize)] SurfaceRowV1 {
    entries: Vec<SurfaceRowEntryV1>,
    rest_entries: Vec<SurfaceRestEntryV1>,
    tail: SurfaceRowTailV1
});
tagged!(#[derive(serde::Serialize)] TypeV1 {
    0 => Never, 1 => Unit, 2 => ClassObject { declaration: StableDeclarationRef }, 3 => Nominal { declaration: StableDeclarationRef },
    4 => StaticDomainForm { domain: ArtifactStaticDomainId }, 5 => Applied { origin: ArtifactTypeId, arguments: Vec<StaticArgumentV1> },
    6 => ExactCase { variant: ArtifactVariantTypeId, enum_type: ArtifactTypeId }, 7 => Union { members: Vec<ArtifactTypeId> },
    8 => Tuple { tuple: TupleV1 }, 9 => Record { row: ArtifactRecordRowId }, 10 => TypePack { members: Vec<ArtifactTypeId> },
    11 => LabeledTypePack { members: Vec<LabeledTypeV1> }, 12 => CompleteTypePack { positionals: ArtifactTypeId, labeled: ArtifactTypeId },
    13 => TypePackConcat { members: Vec<ArtifactTypeId> }, 14 => LabeledTypePackConcat { members: Vec<ArtifactTypeId> },
    15 => TupleFromPacks { positionals: ArtifactTypeId, labeled: ArtifactTypeId }, 16 => Pack { pack: TupleV1 },
    17 => PackFromPacks { positionals: ArtifactTypeId, labeled: ArtifactTypeId }, 18 => CallableFromPacks { positionals: ArtifactTypeId, labeled: ArtifactTypeId, result: ArtifactTypeId },
    19 => Callable { callable: CallableV1 }, 20 => Family { family: ArtifactFamilyTypeId }, 21 => Parameter { parameter: ArtifactTypeParameterId },
    22 => Lambda { lambda: ArtifactTypeLambdaId }, 23 => SelfType { self_type: SelfTypeV1 }, 24 => AssociatedProjection { projection: AssociatedProjectionV1 },
    25 => TypeMemberProjection { projection: TypeProjectionV1 }, 26 => ConstInt { decimal: String },
    27 => StaticData { domain: ArtifactStaticDomainId, constructor: ArtifactStaticConstructorId, arguments: Vec<StaticArgumentV1> },
    28 => TypeForm { kind: ArtifactKindId }, 29 => BoundType { level: u32 },
    30 => Any, 31 => Exact { value: ArtifactStaticValueId },
    32 => StaticApplication { definition: StableDeclarationRef, arguments: Vec<ArtifactTypeId>, result_kind: ArtifactKindId },
    33 => Existential { trait_owner: StableDeclarationRef, trait_arguments: Vec<ArtifactTypeId>, associated: Vec<ExistentialBindingV1> },
    34 => Surface { row: SurfaceRowV1 },
    35 => SurfaceRow { row: SurfaceRowV1 },
    36 => RecursiveSurface { row: SurfaceRowV1 },
    37 => SurfaceSelf { binder: u32 },
    38 => StaticApplicationArgs { definition: StableDeclarationRef, arguments: Vec<StaticArgumentV1>, result_kind: ArtifactKindId },
    39 => Intersection { members: Vec<ArtifactTypeId> },
    40 => OpenTypePack { fixed: Vec<ArtifactTypeId>, remainder: TupleRemainderV1 },
    41 => OpenLabeledTypePack { fixed: Vec<LabeledTypeV1>, remainder: TupleRemainderV1 },
});
record!(#[derive(serde::Serialize)] TypeEntryV1 limit max_type_nodes { kind: ArtifactKindId, form: TypeV1 });
record!(#[derive(serde::Serialize)] ScopedElementV1 { label: Option<String>, ty: ArtifactScopedTypeId });
record!(
    #[derive(serde::Serialize)]
    ScopedFieldV1 {
        key: FieldKeyV1,
        ty: ArtifactScopedTypeId,
        presence: PresenceV1
    }
);
tagged!(#[derive(serde::Serialize)] ScopedRemainderV1 { 0 => None, 1 => Unconstrained, 2 => Typed { ty: ArtifactScopedTypeId } });
record!(#[derive(serde::Serialize)] ScopedPackV1 { elements: Vec<ScopedElementV1>, positionals: ScopedRemainderV1, labeled: ScopedRemainderV1 });
tagged!(#[derive(serde::Serialize)] ScopedRowTailV1 { 0 => Closed, 1 => Bound { depth: u32, index: u32 }, 2 => Parameter { parameter: ArtifactTypeParameterId }, 3 => Unconstrained { key_type: ArtifactScopedTypeId }, 4 => Typed { key_type: ArtifactScopedTypeId, value_type: ArtifactScopedTypeId }, 5 => Projection { ty: ArtifactTypeId } });
record!(#[derive(serde::Serialize)] ScopedRowV1 { fields: Vec<ScopedFieldV1>, tail: ScopedRowTailV1 });
record!(#[derive(serde::Serialize)] ScopedParameterV1 { label: Option<String>, ty: ArtifactScopedTypeId, rest: bool });
record!(#[derive(serde::Serialize)] ScopedCallableV1 { parameters: Vec<ScopedParameterV1>, result: ArtifactScopedTypeId });
record!(#[derive(serde::Serialize)] ScopedExactParameterV1 { label: Option<String>, ty: ArtifactScopedTypeId, rest: RestModeV1 });
record!(#[derive(serde::Serialize)] ScopedExactCallableV1 { parameters: Vec<ScopedExactParameterV1>, result: ArtifactScopedTypeId });
record!(
    #[derive(serde::Serialize)]
    ScopedLabeledTypeV1 {
        label: String,
        ty: ArtifactScopedTypeId
    }
);
tagged!(#[derive(serde::Serialize)] ScopedProjectionSubjectV1 { 0 => Type { ty: ArtifactScopedTypeId }, 1 => RecordRow { row: ArtifactScopedTypeId } });
tagged!(#[derive(serde::Serialize)] ScopedTypeMemberArgumentV1 { 0 => Type { ty: ArtifactScopedTypeId }, 1 => ConstInt { decimal: String }, 2 => RecordRow { row: ArtifactScopedTypeId }, 3 => SelectorPattern { pattern: SelectorPatternArgumentV1 } });
record!(#[derive(serde::Serialize)] ScopedTypeProjectionV1 { subject: ScopedProjectionSubjectV1, selector: TypeMemberSelectorV1, arguments: Vec<ScopedTypeMemberArgumentV1>, source: Option<StableTypeMemberRef>, viewer: Option<StableModuleRef>, result_kind: ArtifactKindId });
record!(
    #[derive(serde::Serialize)]
    ScopedSurfaceRouteArmV1 {
        signature: ArtifactScopedTypeId,
        is_final: bool,
        routable: bool
    }
);
record!(#[derive(serde::Serialize)] ScopedSurfaceRowEntryV1 { selector_encoded: String, optional: bool, arms: Vec<ScopedSurfaceRouteArmV1> });
record!(#[derive(serde::Serialize)] ScopedSurfaceRestEntryV1 { pattern_encoded: String, optional: bool, arms: Vec<ScopedSurfaceRouteArmV1> });
tagged!(#[derive(serde::Serialize)] ScopedSurfaceRowTailV1 {
    0 => Closed,
    1 => Open,
    2 => Bound { depth: u32, index: u32 },
    3 => Parameter { parameter: ArtifactTypeParameterId },
    4 => Projection { ty: ArtifactScopedTypeId }
});
record!(#[derive(serde::Serialize)] ScopedSurfaceRowV1 {
    entries: Vec<ScopedSurfaceRowEntryV1>,
    rest_entries: Vec<ScopedSurfaceRestEntryV1>,
    tail: ScopedSurfaceRowTailV1
});
tagged!(#[derive(serde::Serialize)] ScopedStaticArgumentV1 {
    0 => Term { ty: ArtifactScopedTypeId },
    1 => RecordRow { row: ArtifactRecordRowId },
    2 => DynamicType,
    3 => Value { value: ArtifactStaticValueId },
});
tagged!(#[derive(serde::Serialize)] ScopedTypeV1 limit max_type_nodes {
    0 => Bound { depth: u32, index: u32 }, 1 => Free { ty: ArtifactTypeId },
    2 => Applied { origin: ArtifactScopedTypeId, arguments: Vec<ArtifactScopedTypeId> }, 3 => Union { members: Vec<ArtifactScopedTypeId> },
    4 => Tuple { elements: Vec<ScopedElementV1> }, 5 => Record { fields: Vec<ScopedFieldV1> },
    6 => OpenRecord { row: ScopedRowV1 }, 7 => RecordRow { row: ScopedRowV1 }, 8 => Callable { callable: ScopedCallableV1 },
    9 => Pack { pack: ScopedPackV1 }, 10 => TypePack { members: Vec<ArtifactScopedTypeId> },
    11 => LabeledTypePack { members: Vec<ScopedLabeledTypeV1> }, 12 => CompleteTypePack { positionals: ArtifactScopedTypeId, labeled: ArtifactScopedTypeId },
    13 => TypePackConcat { members: Vec<ArtifactScopedTypeId> }, 14 => LabeledTypePackConcat { members: Vec<ArtifactScopedTypeId> },
    15 => TupleFromPacks { positionals: ArtifactScopedTypeId, labeled: ArtifactScopedTypeId }, 16 => PackFromPacks { positionals: ArtifactScopedTypeId, labeled: ArtifactScopedTypeId },
    17 => CallableFromPacks { positionals: ArtifactScopedTypeId, labeled: ArtifactScopedTypeId, result: ArtifactScopedTypeId },
    18 => PackProjection { subject: ArtifactScopedTypeId, lane: PackLaneV1 }, 19 => Lambda { lambda: ArtifactTypeLambdaId },
    20 => StaticApplication { definition: StableDeclarationRef, arguments: Vec<ArtifactScopedTypeId>, result_kind: ArtifactKindId },
    21 => TypeMemberProjection { projection: ScopedTypeProjectionV1 },
    22 => Surface { row: ScopedSurfaceRowV1 },
    23 => SurfaceRow { row: ScopedSurfaceRowV1 },
    24 => RecursiveSurface { row: ScopedSurfaceRowV1 },
    25 => SurfaceSelf { binder: u32 },
    26 => StaticApplicationArgs { definition: StableDeclarationRef, arguments: Vec<ScopedStaticArgumentV1>, result_kind: ArtifactKindId },
    27 => CallableExact { callable: ScopedExactCallableV1 },
    28 => OpenTuple { tuple: ScopedPackV1 },
    29 => OpenTypePack { fixed: Vec<ArtifactScopedTypeId>, remainder: ScopedRemainderV1 },
    30 => OpenLabeledTypePack { fixed: Vec<ScopedLabeledTypeV1>, remainder: ScopedRemainderV1 },
    31 => ExactCase { variant: ArtifactVariantTypeId, enum_type: ArtifactScopedTypeId },
});
record!(#[derive(serde::Serialize)] LambdaV1 limit max_type_nodes { parameter_kinds: Vec<ArtifactKindId>, parameter_modes: Vec<ParameterModeV1>, body: ArtifactScopedTypeId, result_kind: ArtifactKindId });
record!(#[derive(serde::Serialize)] TypeGraphV1 {
    types: Vec<TypeEntryV1>, kinds: Vec<KindV1>, parameters: Vec<ParameterV1>, current_parameters: Vec<ArtifactTypeParameterId>, rows: Vec<RowV1>, families: Vec<FamilyV1>,
    variants: Vec<StableVariantRef>, static_domains: Vec<StaticDomainV1>, static_constructors: Vec<StaticConstructorV1>,
    scoped: Vec<ScopedTypeV1>, lambdas: Vec<LambdaV1>, variance_overrides: Vec<VarianceOverrideV1>,
    values: StaticValueGraphV1,
});
impl TypeGraphV1 {
    pub fn uses_selector_pattern_arguments(&self) -> bool {
        self.types.iter().any(|ty| matches!(&ty.form, TypeV1::TypeMemberProjection { projection } if projection.arguments.iter().any(|arg| matches!(arg, TypeMemberArgumentV1::SelectorPattern { .. }))))
            || self.scoped.iter().any(|ty| matches!(ty, ScopedTypeV1::TypeMemberProjection { projection } if projection.arguments.iter().any(|arg| matches!(arg, ScopedTypeMemberArgumentV1::SelectorPattern { .. }))))
    }
    pub fn uses_static_application_args(&self) -> bool {
        self.types.iter().any(|ty| matches!(&ty.form, TypeV1::StaticApplicationArgs { .. }))
            || self.scoped.iter().any(|ty| matches!(ty, ScopedTypeV1::StaticApplicationArgs { .. }))
    }
    pub fn uses_declared_rest_domains(&self) -> bool {
        use telos_common::selector::SurfaceRestDomain;
        self.types.iter().any(|ty| match &ty.form {
            TypeV1::Surface { row } | TypeV1::SurfaceRow { row } | TypeV1::RecursiveSurface { row } => row
                .rest_entries
                .iter()
                .any(|e| e.pattern_encoded.starts_with(SurfaceRestDomain::DECLARED_PREFIX)),
            _ => false,
        }) || self.scoped.iter().any(|ty| match ty {
            ScopedTypeV1::Surface { row } | ScopedTypeV1::SurfaceRow { row } | ScopedTypeV1::RecursiveSurface { row } => row
                .rest_entries
                .iter()
                .any(|e| e.pattern_encoded.starts_with(SurfaceRestDomain::DECLARED_PREFIX)),
            _ => false,
        })
    }

    pub fn uses_structural_rest_values(&self) -> bool {
        self.types
            .iter()
            .any(|ty| matches!(&ty.form, TypeV1::Callable { callable } if callable.parameters.iter().any(|p| p.rest.value_kind().is_some())))
            || self
                .scoped
                .iter()
                .any(|ty| matches!(ty, ScopedTypeV1::CallableExact { callable } if callable.parameters.iter().any(|p| p.rest.value_kind().is_some())))
    }
    pub fn uses_scoped_open_tuples(&self) -> bool {
        self.scoped.iter().any(|ty| matches!(ty, ScopedTypeV1::OpenTuple { .. }))
    }
    pub fn uses_open_kinded_lanes(&self) -> bool {
        self.types
            .iter()
            .any(|ty| matches!(&ty.form, TypeV1::OpenTypePack { .. } | TypeV1::OpenLabeledTypePack { .. }))
            || self
                .scoped
                .iter()
                .any(|ty| matches!(ty, ScopedTypeV1::OpenTypePack { .. } | ScopedTypeV1::OpenLabeledTypePack { .. }))
    }
    pub fn uses_wildcard_selector_patterns(&self) -> bool {
        let is_wildcard = |pattern: &SelectorPatternArgumentV1| {
            matches!(pattern.base, TypeMemberSelectorV1::Any) || matches!(pattern.kind, SelectorKindPatternV1::Any)
        };
        self.types.iter().any(|ty| match &ty.form {
            TypeV1::TypeMemberProjection { projection } => {
                matches!(projection.selector, TypeMemberSelectorV1::Any)
                    || projection.arguments.iter().any(|arg| matches!(arg, TypeMemberArgumentV1::SelectorPattern { pattern } if is_wildcard(pattern)))
            }
            _ => false,
        }) || self.scoped.iter().any(|ty| match ty {
            ScopedTypeV1::TypeMemberProjection { projection } => {
                matches!(projection.selector, TypeMemberSelectorV1::Any)
                    || projection.arguments.iter().any(|arg| matches!(arg, ScopedTypeMemberArgumentV1::SelectorPattern { pattern } if is_wildcard(pattern)))
            }
            _ => false,
        })
    }
    pub fn uses_exact_scoped_callables(&self) -> bool {
        self.scoped.iter().any(|ty| matches!(ty, ScopedTypeV1::CallableExact { .. }))
    }
    pub fn uses_intersection(&self) -> bool {
        self.types.iter().any(|ty| matches!(&ty.form, TypeV1::Intersection { .. }))
    }
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut out = BinaryWriter::new();
        out.write_u32(TYPE_GRAPH_SCHEMA_CURRENT);
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    /// Encodes the graph and collects the stable projects referenced by its nodes.
    pub fn encode_with_project_inventory(&self) -> Result<(Vec<u8>, std::collections::BTreeSet<StableProjectRef>), ArtifactError> {
        let mut out = BinaryWriter::collecting_project_refs();
        out.write_u32(TYPE_GRAPH_SCHEMA_CURRENT);
        self.write(&mut out)?;
        Ok(out.into_vec_and_project_refs())
    }
    /// Collects stable project identities without retaining a second graph encoding.
    pub fn collect_project_refs(&self) -> Result<std::collections::BTreeSet<StableProjectRef>, ArtifactError> {
        let mut out = BinaryWriter::inventory_project_refs();
        self.write(&mut out)?;
        Ok(out.into_project_refs())
    }
    /// Checks stable project identities while streaming the graph without an allocation.
    pub fn validate_project_admission(&self, admit: &dyn Fn(&StableProjectRef) -> bool) -> Result<(), ArtifactError> {
        let mut out = BinaryWriter::checking_project_refs(admit);
        self.write(&mut out)?;
        if out.rejected_project() {
            return Err(invalid("type graph references an unlisted or non-persistent project"));
        }
        Ok(())
    }
    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let allocation_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| invalid("type graph allocation limit exceeds address space"))?;
        let mut allocations = AllocationBudget::new(allocation_limit);
        Self::decode_with_allocation_budget(bytes, limits, &mut allocations)
    }

    /// Decodes a type graph using the caller's cumulative allocation budget.
    /// Checks graph-local indices, structural cycles, and binders reachable from type roots.
    /// Consumers with separately mapped lambda roots must validate those roots too.
    pub fn decode_with_allocation_budget(bytes: &[u8], limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        if bytes.len() as u64 > limits.max_decoded_section_bytes {
            return Err(invalid("type graph byte budget exceeded"));
        }
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| invalid("type graph allocation limit exceeds address space"))?;
        let mut section_budget = allocations.child(section_limit);
        let graph = {
            let mut input = Decode {
                reader: BinaryReader::new(bytes),
                limits: *limits,
                allocations: &mut section_budget,
                items_left: limits.max_semantic_entries_per_family,
                depth: 0,
                semantic_world_schema: None,
            };
            let schema = input.reader.read_u32()?;
            // V1 and V2 graphs have no paired value section, and V3 parameter
            // rows have no value classifier; neither layout can be read as V4.
            if schema != TYPE_GRAPH_SCHEMA_V4
                && schema != TYPE_GRAPH_SCHEMA_V5
                && schema != TYPE_GRAPH_SCHEMA_V6
                && schema != TYPE_GRAPH_SCHEMA_V7
                && schema != TYPE_GRAPH_SCHEMA_V8
                && schema != TYPE_GRAPH_SCHEMA_V9
                && schema != TYPE_GRAPH_SCHEMA_V10
                && schema != TYPE_GRAPH_SCHEMA_V11
                && schema != TYPE_GRAPH_SCHEMA_V12
                && schema != TYPE_GRAPH_SCHEMA_V13
                && schema != TYPE_GRAPH_SCHEMA_V14
            {
                return Err(invalid("unsupported type graph schema"));
            }
            let graph = Self::read(&mut input)?;
            if schema < TYPE_GRAPH_SCHEMA_V5 && graph.uses_selector_pattern_arguments() {
                return Err(invalid("selector-pattern type-member arguments require type graph schema V5"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V6 && graph.values.uses_bound_family() {
                return Err(invalid("static Family values require type graph schema V6"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V7 && graph.values.uses_selector_pattern() {
                return Err(invalid("static selector pattern values require type graph schema V7"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V8 && graph.uses_intersection() {
                return Err(invalid("intersection type nodes require type graph schema V8"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V12 && graph.uses_scoped_open_tuples() {
                return Err(invalid("scoped open Tuple terms require type graph schema V12"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V13 && graph.uses_open_kinded_lanes() {
                return Err(invalid("open kinded lane terms require type graph schema V13"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V14 && graph.uses_wildcard_selector_patterns() {
                return Err(invalid("wildcard selector patterns require type graph schema V14"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V11 && graph.uses_declared_rest_domains() {
                return Err(invalid("declared structural rest domains require type graph schema V11"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V10 && graph.uses_structural_rest_values() {
                return Err(invalid("structural rest value contracts require type graph schema V10"));
            }
            if schema < TYPE_GRAPH_SCHEMA_V9 && graph.uses_exact_scoped_callables() {
                return Err(invalid("exact scoped callable modes require type graph schema V9"));
            }
            if input.reader.has_remaining() {
                return Err(invalid("trailing type graph bytes"));
            }
            graph.validate(limits)?;
            graph.validate_graph_cycles(input.allocations)?;
            graph.validate_scoped_binders(limits, input.allocations)?;
            graph
        };
        allocations.commit_child(section_budget).map_err(ArtifactError::Allocation)?;
        Ok(graph)
    }
    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.kinds.len() > limits.max_kind_nodes
            || self.scoped.len() > limits.max_type_nodes
            || self.lambdas.len() > limits.max_type_nodes
            || self.types.len() > limits.max_type_nodes
            || self.parameters.len() > limits.max_parameters
        {
            return Err(invalid("type graph node budget exceeded"));
        }
        self.values.validate(limits)?;
        if self.values.uses_range() {
            return Err(invalid("native Range is not admitted as a type-graph value"));
        }
        use telos_common::selector::SurfaceRestDomain;
        let declared = |encoded: &str| -> Result<Option<telos_common::selector::SelectorDomain>, ArtifactError> {
            if !encoded.starts_with(SurfaceRestDomain::DECLARED_PREFIX) {
                return Ok(None);
            }
            match SurfaceRestDomain::try_decode(encoded) {
                Ok(SurfaceRestDomain::Declared(domain)) => Ok(Some(domain)),
                _ => Err(invalid("malformed declared structural rest domain")),
            }
        };
        for ty in &self.types {
            if let TypeV1::Surface { row } | TypeV1::SurfaceRow { row } | TypeV1::RecursiveSurface { row } = &ty.form {
                for entry in &row.rest_entries {
                    let Some(domain) = declared(&entry.pattern_encoded)? else { continue };
                    if entry.arms.is_empty() {
                        return Err(invalid("declared rest domain has no arms"));
                    }
                    for arm in &entry.arms {
                        let Some(TypeV1::Callable { callable }) = self.types.get(arm.signature.0 as usize).map(|entry| &entry.form) else {
                            return Err(invalid("declared rest domain requires a callable arm"));
                        };
                        if !domain.matches_parameter_layout(callable.parameters.iter().map(|p| (p.label.as_deref(), p.rest.declared_shape()))) {
                            return Err(invalid("declared rest domain disagrees with callable layout or rest role"));
                        }
                    }
                }
            }
        }
        for ty in &self.scoped {
            if let ScopedTypeV1::Surface { row } | ScopedTypeV1::SurfaceRow { row } | ScopedTypeV1::RecursiveSurface { row } = ty {
                for entry in &row.rest_entries {
                    let Some(domain) = declared(&entry.pattern_encoded)? else { continue };
                    if entry.arms.is_empty() {
                        return Err(invalid("declared scoped rest domain has no arms"));
                    }
                    for arm in &entry.arms {
                        let valid = match self.scoped.get(arm.signature.0 as usize) {
                            Some(ScopedTypeV1::CallableExact { callable }) => {
                                domain.matches_parameter_layout(callable.parameters.iter().map(|p| (p.label.as_deref(), p.rest.declared_shape())))
                            }
                            Some(ScopedTypeV1::Free { ty }) => match self.types.get(ty.0 as usize).map(|entry| &entry.form) {
                                Some(TypeV1::Callable { callable }) => {
                                    domain.matches_parameter_layout(callable.parameters.iter().map(|p| (p.label.as_deref(), p.rest.declared_shape())))
                                }
                                _ => false,
                            },
                            _ => false,
                        };
                        if !valid {
                            return Err(invalid("declared scoped rest domain disagrees with callable layout or rest role"));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Checks graph-local indices. This does not establish acyclicity or binder validity.
    pub fn validate_indices(&self) -> Result<(), ArtifactError> {
        self.visit_indices(|_, _, _, _| Ok(()))
    }

    fn visit_indices(&self, mut edge: impl FnMut(&'static str, usize, &'static str, usize) -> Result<(), ArtifactError>) -> Result<(), ArtifactError> {
        let mut source;
        macro_rules! index {
            ($id:expr, $field:ident) => {{
                if ($id).0 as usize >= self.$field.len() {
                    return Err(invalid(concat!("invalid type graph ", stringify!($field), " index")));
                }
                if let Some((family, ordinal)) = source {
                    edge(family, ordinal, stringify!($field), ($id).0 as usize)?;
                }
            }};
        }
        macro_rules! value {
            ($id:expr) => {{
                if ($id).0 as usize >= self.values.values.len() {
                    return Err(invalid("invalid type graph values index"));
                }
                if let Some((family, ordinal)) = source {
                    edge(family, ordinal, "values", ($id).0 as usize)?;
                }
            }};
        }
        macro_rules! types {
            ($items:expr) => {
                for id in $items {
                    index!(id, types);
                }
            };
        }
        macro_rules! scoped {
            ($items:expr) => {
                for id in $items {
                    index!(id, scoped);
                }
            };
        }
        macro_rules! args {
            ($items:expr) => {
                for arg in $items {
                    match arg {
                        StaticArgumentV1::Term { term } => index!(term, types),
                        StaticArgumentV1::RecordRow { row } => index!(row, rows),
                        StaticArgumentV1::DynamicType => {}
                        StaticArgumentV1::Value { value } => value!(value),
                    }
                }
            };
        }
        macro_rules! tuple {
            ($tuple:expr) => {{
                for element in &$tuple.elements {
                    index!(element.ty, types);
                }
                for remainder in [&$tuple.positionals, &$tuple.labeled] {
                    if let TupleRemainderV1::Typed { ty } = remainder {
                        index!(ty, types);
                    }
                }
            }};
        }
        for (ordinal, kind) in self.kinds.iter().enumerate() {
            source = Some(("kinds", ordinal));
            match kind {
                KindV1::Row { field } => index!(field, types),
                KindV1::PackRepr { element, .. } => index!(element, types),
                KindV1::Arrow { parameters, result } => {
                    for p in parameters {
                        index!(&p.element, types);
                    }
                    index!(result, types);
                }
                KindV1::LegacyArrow { parameters, result } => {
                    for id in parameters {
                        index!(id, kinds);
                    }
                    index!(result, kinds);
                }
                KindV1::StaticDomain { domain } => index!(domain, static_domains),
                _ => {}
            }
        }
        for (ordinal, parameter) in self.parameters.iter().enumerate() {
            source = Some(("parameters", ordinal));
            index!(parameter.kind, kinds);
            if let Some(classifier) = parameter.value_classifier {
                index!(classifier, types);
            }
        }
        source = None;
        for id in &self.current_parameters {
            index!(id, parameters);
        }
        for (ordinal, row) in self.rows.iter().enumerate() {
            source = Some(("rows", ordinal));
            for field in &row.fields {
                index!(field.ty, types);
            }
            match &row.tail {
                RowTailV1::Closed => {}
                RowTailV1::Unconstrained { key_type } => index!(key_type, types),
                RowTailV1::Typed { key_type, value_type } => {
                    index!(key_type, types);
                    index!(value_type, types);
                }
                RowTailV1::Parameter { parameter } => index!(parameter, parameters),
                RowTailV1::Projection { ty } => index!(ty, types),
            }
        }
        for (ordinal, family) in self.families.iter().enumerate() {
            source = Some(("families", ordinal));
            for member in &family.members {
                index!(member.ty, types);
            }
        }
        for (ordinal, domain) in self.static_domains.iter().enumerate() {
            source = Some(("static_domains", ordinal));
            if let StaticDomainV1::Associated { arguments, .. } = domain {
                args!(arguments);
            }
        }
        for (ordinal, constructor) in self.static_constructors.iter().enumerate() {
            source = Some(("static_constructors", ordinal));
            index!(constructor.domain, static_domains);
            for kind in &constructor.parameter_kinds {
                index!(kind, kinds);
            }
        }
        for (ordinal, entry) in self.types.iter().enumerate() {
            source = Some(("types", ordinal));
            index!(entry.kind, kinds);
            match &entry.form {
                TypeV1::Never
                | TypeV1::Unit
                | TypeV1::Any
                | TypeV1::ClassObject { .. }
                | TypeV1::Nominal { .. }
                | TypeV1::SelfType { .. }
                | TypeV1::ConstInt { .. }
                | TypeV1::BoundType { .. } => {}
                TypeV1::TypeForm { kind } => index!(kind, kinds),
                TypeV1::Exact { value } => value!(value),
                TypeV1::StaticDomainForm { domain } => index!(domain, static_domains),
                TypeV1::Applied { origin, arguments } => {
                    index!(origin, types);
                    args!(arguments);
                }
                TypeV1::ExactCase { variant, enum_type } => {
                    index!(variant, variants);
                    index!(enum_type, types);
                }
                TypeV1::Union { members }
                | TypeV1::Intersection { members }
                | TypeV1::TypePack { members }
                | TypeV1::TypePackConcat { members }
                | TypeV1::LabeledTypePackConcat { members } => {
                    types!(members)
                }
                TypeV1::Tuple { tuple: value } | TypeV1::Pack { pack: value } => tuple!(value),
                TypeV1::Record { row } => index!(row, rows),
                TypeV1::Surface { row } | TypeV1::SurfaceRow { row } | TypeV1::RecursiveSurface { row } => {
                    for entry in &row.entries {
                        for arm in &entry.arms {
                            index!(arm.signature, types);
                        }
                    }
                    for rest in &row.rest_entries {
                        for arm in &rest.arms {
                            index!(arm.signature, types);
                        }
                    }
                    match &row.tail {
                        SurfaceRowTailV1::Closed | SurfaceRowTailV1::Open => {}
                        SurfaceRowTailV1::Parameter { parameter } => index!(parameter, parameters),
                        SurfaceRowTailV1::Projection { ty } => index!(ty, types),
                    }
                }
                TypeV1::SurfaceSelf { .. } => {}
                TypeV1::OpenTypePack { fixed, remainder } => {
                    types!(fixed);
                    if let TupleRemainderV1::Typed { ty } = remainder {
                        index!(ty, types);
                    }
                }
                TypeV1::LabeledTypePack { members } => {
                    for member in members {
                        index!(member.ty, types);
                    }
                }
                TypeV1::OpenLabeledTypePack { fixed, remainder } => {
                    for member in fixed {
                        index!(member.ty, types);
                    }
                    if let TupleRemainderV1::Typed { ty } = remainder {
                        index!(ty, types);
                    }
                }
                TypeV1::CompleteTypePack { positionals, labeled }
                | TypeV1::TupleFromPacks { positionals, labeled }
                | TypeV1::PackFromPacks { positionals, labeled } => {
                    index!(positionals, types);
                    index!(labeled, types);
                }
                TypeV1::CallableFromPacks { positionals, labeled, result } => {
                    index!(positionals, types);
                    index!(labeled, types);
                    index!(result, types);
                }
                TypeV1::Callable { callable } => {
                    for parameter in &callable.parameters {
                        index!(parameter.ty, types);
                    }
                    index!(callable.result, types);
                }
                TypeV1::Family { family } => index!(family, families),
                TypeV1::Parameter { parameter } => index!(parameter, parameters),
                TypeV1::Lambda { lambda } => index!(lambda, lambdas),
                TypeV1::StaticApplication { arguments, result_kind, .. } => {
                    types!(arguments);
                    index!(result_kind, kinds);
                }
                TypeV1::StaticApplicationArgs { arguments, result_kind, .. } => {
                    args!(arguments);
                    index!(result_kind, kinds);
                }
                TypeV1::AssociatedProjection { projection } => {
                    index!(projection.subject, types);
                    types!(&projection.trait_arguments);
                }
                TypeV1::Existential {
                    trait_arguments, associated, ..
                } => {
                    types!(trait_arguments);
                    for binding in associated {
                        index!(binding.ty, types);
                    }
                }
                TypeV1::TypeMemberProjection { projection } => {
                    if matches!(projection.selector, TypeMemberSelectorV1::Any) {
                        return Err(invalid("type-member projection requires a concrete selector"));
                    }
                    match &projection.subject {
                        ProjectionSubjectV1::Type { ty } => index!(ty, types),
                        ProjectionSubjectV1::RecordRow { row } => index!(row, rows),
                    }
                    for argument in &projection.arguments {
                        match argument {
                            TypeMemberArgumentV1::Type { ty } => index!(ty, types),
                            TypeMemberArgumentV1::RecordRow { row } => index!(row, rows),
                            TypeMemberArgumentV1::ConstInt { .. } | TypeMemberArgumentV1::SelectorPattern { .. } => {}
                        }
                    }
                }
                TypeV1::StaticData {
                    domain,
                    constructor,
                    arguments,
                } => {
                    index!(domain, static_domains);
                    index!(constructor, static_constructors);
                    args!(arguments);
                }
            }
        }
        for (ordinal, lambda) in self.lambdas.iter().enumerate() {
            source = Some(("lambdas", ordinal));
            if lambda.parameter_kinds.len() != lambda.parameter_modes.len() {
                return Err(invalid("type graph lambda parameter kind and mode counts differ"));
            }
            for kind in &lambda.parameter_kinds {
                index!(kind, kinds);
            }
            index!(lambda.result_kind, kinds);
            index!(lambda.body, scoped);
        }
        for (ordinal, node) in self.scoped.iter().enumerate() {
            source = Some(("scoped", ordinal));
            match node {
                ScopedTypeV1::Bound { .. } => {}
                ScopedTypeV1::Free { ty } => index!(ty, types),
                ScopedTypeV1::Applied { origin, arguments } => {
                    index!(origin, scoped);
                    scoped!(arguments);
                }
                ScopedTypeV1::Union { members }
                | ScopedTypeV1::TypePack { members }
                | ScopedTypeV1::TypePackConcat { members }
                | ScopedTypeV1::LabeledTypePackConcat { members } => scoped!(members),
                ScopedTypeV1::Tuple { elements } => {
                    for element in elements {
                        index!(element.ty, scoped);
                    }
                }
                ScopedTypeV1::Record { fields } => {
                    for field in fields {
                        index!(field.ty, scoped);
                    }
                }
                ScopedTypeV1::OpenRecord { row } | ScopedTypeV1::RecordRow { row } => {
                    for field in &row.fields {
                        index!(field.ty, scoped);
                    }
                    match &row.tail {
                        ScopedRowTailV1::Closed | ScopedRowTailV1::Bound { .. } => {}
                        ScopedRowTailV1::Parameter { parameter } => index!(parameter, parameters),
                        ScopedRowTailV1::Unconstrained { key_type } => index!(key_type, scoped),
                        ScopedRowTailV1::Typed { key_type, value_type } => {
                            index!(key_type, scoped);
                            index!(value_type, scoped);
                        }
                        ScopedRowTailV1::Projection { ty } => index!(ty, types),
                    }
                }
                ScopedTypeV1::Callable { callable } => {
                    for parameter in &callable.parameters {
                        index!(parameter.ty, scoped);
                    }
                    index!(callable.result, scoped);
                }
                ScopedTypeV1::CallableExact { callable } => {
                    for parameter in &callable.parameters {
                        index!(parameter.ty, scoped);
                    }
                    index!(callable.result, scoped);
                }
                ScopedTypeV1::Pack { pack } | ScopedTypeV1::OpenTuple { tuple: pack } => {
                    for element in &pack.elements {
                        index!(element.ty, scoped);
                    }
                    for remainder in [&pack.positionals, &pack.labeled] {
                        if let ScopedRemainderV1::Typed { ty } = remainder {
                            index!(ty, scoped);
                        }
                    }
                }
                ScopedTypeV1::OpenTypePack { fixed, remainder } => {
                    scoped!(fixed);
                    if let ScopedRemainderV1::Typed { ty } = remainder {
                        index!(ty, scoped);
                    }
                }
                ScopedTypeV1::LabeledTypePack { members } => {
                    for member in members {
                        index!(member.ty, scoped);
                    }
                }
                ScopedTypeV1::OpenLabeledTypePack { fixed, remainder } => {
                    for member in fixed {
                        index!(member.ty, scoped);
                    }
                    if let ScopedRemainderV1::Typed { ty } = remainder {
                        index!(ty, scoped);
                    }
                }
                ScopedTypeV1::CompleteTypePack { positionals, labeled }
                | ScopedTypeV1::TupleFromPacks { positionals, labeled }
                | ScopedTypeV1::PackFromPacks { positionals, labeled } => {
                    index!(positionals, scoped);
                    index!(labeled, scoped);
                }
                ScopedTypeV1::CallableFromPacks { positionals, labeled, result } => {
                    index!(positionals, scoped);
                    index!(labeled, scoped);
                    index!(result, scoped);
                }
                ScopedTypeV1::PackProjection { subject, .. } => index!(subject, scoped),
                ScopedTypeV1::Lambda { lambda } => index!(lambda, lambdas),
                ScopedTypeV1::StaticApplication { arguments, result_kind, .. } => {
                    scoped!(arguments);
                    index!(result_kind, kinds);
                }
                ScopedTypeV1::StaticApplicationArgs { arguments, result_kind, .. } => {
                    for argument in arguments {
                        match argument {
                            ScopedStaticArgumentV1::Term { ty } => index!(ty, scoped),
                            ScopedStaticArgumentV1::RecordRow { row } => index!(row, rows),
                            ScopedStaticArgumentV1::DynamicType => {}
                            ScopedStaticArgumentV1::Value { value } => value!(value),
                        }
                    }
                    index!(result_kind, kinds);
                }
                ScopedTypeV1::TypeMemberProjection { projection } => {
                    if matches!(projection.selector, TypeMemberSelectorV1::Any) {
                        return Err(invalid("type-member projection requires a concrete selector"));
                    }
                    match projection.subject {
                        ScopedProjectionSubjectV1::Type { ty } => index!(ty, scoped),
                        ScopedProjectionSubjectV1::RecordRow { row } => index!(row, scoped),
                    }
                    for argument in &projection.arguments {
                        match argument {
                            ScopedTypeMemberArgumentV1::Type { ty } => index!(ty, scoped),
                            ScopedTypeMemberArgumentV1::RecordRow { row } => index!(row, scoped),
                            ScopedTypeMemberArgumentV1::ConstInt { .. } | ScopedTypeMemberArgumentV1::SelectorPattern { .. } => {}
                        }
                    }
                    index!(projection.result_kind, kinds);
                }
                ScopedTypeV1::Surface { row } | ScopedTypeV1::SurfaceRow { row } | ScopedTypeV1::RecursiveSurface { row } => {
                    for entry in &row.entries {
                        for arm in &entry.arms {
                            index!(arm.signature, scoped);
                        }
                    }
                    for entry in &row.rest_entries {
                        for arm in &entry.arms {
                            index!(arm.signature, scoped);
                        }
                    }
                    match &row.tail {
                        ScopedSurfaceRowTailV1::Closed | ScopedSurfaceRowTailV1::Open | ScopedSurfaceRowTailV1::Bound { .. } => {}
                        ScopedSurfaceRowTailV1::Parameter { parameter } => index!(parameter, parameters),
                        ScopedSurfaceRowTailV1::Projection { ty } => index!(ty, scoped),
                    }
                }
                ScopedTypeV1::SurfaceSelf { .. } => {}
                ScopedTypeV1::ExactCase { variant, enum_type } => {
                    index!(variant, variants);
                    index!(enum_type, scoped);
                }
            }
        }
        // Paired values may mention types, so their edges join the type graph's cycle check.
        let (value_count, type_count) = (self.values.values.len(), self.types.len());
        self.values.visit_value_edges(|ordinal, target| match target {
            StaticValueEdge::Value(child) if (child.0 as usize) < value_count => edge("values", ordinal, "values", child.0 as usize),
            StaticValueEdge::Type(ty) if (ty.0 as usize) < type_count => edge("values", ordinal, "types", ty.0 as usize),
            _ => Err(invalid("invalid type graph paired value edge")),
        })?;
        Ok(())
    }

    /// Reports whether `root` transitively mentions `target` anywhere in this
    /// validated type graph.
    pub fn contains_parameter(&self, root: ArtifactTypeId, target: ArtifactTypeParameterId) -> bool {
        use std::collections::BTreeSet;
        enum Work {
            Type(ArtifactTypeId),
            Row(ArtifactRecordRowId),
            Family(ArtifactFamilyTypeId),
            Lambda(ArtifactTypeLambdaId),
            Scoped(ArtifactScopedTypeId),
        }

        let mut work = vec![Work::Type(root)];
        let mut seen_types = BTreeSet::new();
        let mut seen_rows = BTreeSet::new();
        let mut seen_families = BTreeSet::new();
        let mut seen_lambdas = BTreeSet::new();
        let mut seen_scoped = BTreeSet::new();

        while let Some(item) = work.pop() {
            match item {
                Work::Type(id) => {
                    if !seen_types.insert(id) {
                        continue;
                    }
                    let Some(entry) = self.types.get(id.0 as usize) else {
                        continue;
                    };
                    match &entry.form {
                        TypeV1::Parameter { parameter } => {
                            if *parameter == target {
                                return true;
                            }
                        }
                        TypeV1::Never
                        | TypeV1::Unit
                        | TypeV1::Any
                        | TypeV1::ClassObject { .. }
                        | TypeV1::Nominal { .. }
                        | TypeV1::SelfType { .. }
                        | TypeV1::ConstInt { .. }
                        | TypeV1::BoundType { .. }
                        | TypeV1::TypeForm { .. }
                        | TypeV1::Exact { .. }
                        | TypeV1::StaticDomainForm { .. }
                        | TypeV1::SurfaceSelf { .. } => {}
                        TypeV1::Applied { origin, arguments } => {
                            work.push(Work::Type(*origin));
                            for arg in arguments {
                                match arg {
                                    StaticArgumentV1::Term { term } => work.push(Work::Type(*term)),
                                    StaticArgumentV1::RecordRow { row } => work.push(Work::Row(*row)),
                                    StaticArgumentV1::DynamicType | StaticArgumentV1::Value { .. } => {}
                                }
                            }
                        }
                        TypeV1::ExactCase { enum_type, .. } => work.push(Work::Type(*enum_type)),
                        TypeV1::Union { members }
                        | TypeV1::Intersection { members }
                        | TypeV1::TypePack { members }
                        | TypeV1::TypePackConcat { members }
                        | TypeV1::LabeledTypePackConcat { members } => {
                            work.extend(members.iter().copied().map(Work::Type));
                        }
                        TypeV1::Tuple { tuple: value } | TypeV1::Pack { pack: value } => {
                            work.extend(value.elements.iter().map(|e| Work::Type(e.ty)));
                            for rem in [&value.positionals, &value.labeled] {
                                if let TupleRemainderV1::Typed { ty } = rem {
                                    work.push(Work::Type(*ty));
                                }
                            }
                        }
                        TypeV1::Record { row } => work.push(Work::Row(*row)),
                        TypeV1::Surface { row } | TypeV1::SurfaceRow { row } | TypeV1::RecursiveSurface { row } => {
                            for entry in &row.entries {
                                work.extend(entry.arms.iter().map(|arm| Work::Type(arm.signature)));
                            }
                            for rest in &row.rest_entries {
                                work.extend(rest.arms.iter().map(|arm| Work::Type(arm.signature)));
                            }
                            match &row.tail {
                                SurfaceRowTailV1::Closed | SurfaceRowTailV1::Open => {}
                                SurfaceRowTailV1::Parameter { parameter } => {
                                    if *parameter == target {
                                        return true;
                                    }
                                }
                                SurfaceRowTailV1::Projection { ty } => work.push(Work::Type(*ty)),
                            }
                        }
                        TypeV1::OpenTypePack { fixed, remainder } => {
                            work.extend(fixed.iter().copied().map(Work::Type));
                            if let TupleRemainderV1::Typed { ty } = remainder {
                                work.push(Work::Type(*ty));
                            }
                        }
                        TypeV1::LabeledTypePack { members } => {
                            work.extend(members.iter().map(|m| Work::Type(m.ty)));
                        }
                        TypeV1::OpenLabeledTypePack { fixed, remainder } => {
                            work.extend(fixed.iter().map(|m| Work::Type(m.ty)));
                            if let TupleRemainderV1::Typed { ty } = remainder {
                                work.push(Work::Type(*ty));
                            }
                        }
                        TypeV1::CompleteTypePack { positionals, labeled }
                        | TypeV1::TupleFromPacks { positionals, labeled }
                        | TypeV1::PackFromPacks { positionals, labeled } => {
                            work.push(Work::Type(*positionals));
                            work.push(Work::Type(*labeled));
                        }
                        TypeV1::CallableFromPacks { positionals, labeled, result } => {
                            work.push(Work::Type(*positionals));
                            work.push(Work::Type(*labeled));
                            work.push(Work::Type(*result));
                        }
                        TypeV1::Callable { callable } => {
                            work.extend(callable.parameters.iter().map(|p| Work::Type(p.ty)));
                            work.push(Work::Type(callable.result));
                        }
                        TypeV1::Family { family } => work.push(Work::Family(*family)),
                        TypeV1::Lambda { lambda } => work.push(Work::Lambda(*lambda)),
                        TypeV1::StaticApplication { arguments, .. } => {
                            work.extend(arguments.iter().copied().map(Work::Type));
                        }
                        TypeV1::StaticApplicationArgs { arguments, .. } | TypeV1::StaticData { arguments, .. } => {
                            for arg in arguments {
                                match arg {
                                    StaticArgumentV1::Term { term } => work.push(Work::Type(*term)),
                                    StaticArgumentV1::RecordRow { row } => work.push(Work::Row(*row)),
                                    StaticArgumentV1::DynamicType | StaticArgumentV1::Value { .. } => {}
                                }
                            }
                        }
                        TypeV1::AssociatedProjection { projection } => {
                            work.push(Work::Type(projection.subject));
                            work.extend(projection.trait_arguments.iter().copied().map(Work::Type));
                        }
                        TypeV1::Existential {
                            trait_arguments, associated, ..
                        } => {
                            work.extend(trait_arguments.iter().copied().map(Work::Type));
                            work.extend(associated.iter().map(|b| Work::Type(b.ty)));
                        }
                        TypeV1::TypeMemberProjection { projection } => {
                            match &projection.subject {
                                ProjectionSubjectV1::Type { ty } => work.push(Work::Type(*ty)),
                                ProjectionSubjectV1::RecordRow { row } => work.push(Work::Row(*row)),
                            }
                            for arg in &projection.arguments {
                                match arg {
                                    TypeMemberArgumentV1::Type { ty } => work.push(Work::Type(*ty)),
                                    TypeMemberArgumentV1::RecordRow { row } => work.push(Work::Row(*row)),
                                    TypeMemberArgumentV1::ConstInt { .. } | TypeMemberArgumentV1::SelectorPattern { .. } => {}
                                }
                            }
                        }
                    }
                }
                Work::Row(id) => {
                    if !seen_rows.insert(id) {
                        continue;
                    }
                    let Some(row) = self.rows.get(id.0 as usize) else {
                        continue;
                    };
                    work.extend(row.fields.iter().map(|f| Work::Type(f.ty)));
                    match &row.tail {
                        RowTailV1::Closed => {}
                        RowTailV1::Unconstrained { key_type } => work.push(Work::Type(*key_type)),
                        RowTailV1::Typed { key_type, value_type } => {
                            work.push(Work::Type(*key_type));
                            work.push(Work::Type(*value_type));
                        }
                        RowTailV1::Parameter { parameter } => {
                            if *parameter == target {
                                return true;
                            }
                        }
                        RowTailV1::Projection { ty } => work.push(Work::Type(*ty)),
                    }
                }
                Work::Family(id) => {
                    if !seen_families.insert(id) {
                        continue;
                    }
                    if let Some(family) = self.families.get(id.0 as usize) {
                        work.extend(family.members.iter().map(|m| Work::Type(m.ty)));
                    }
                }
                Work::Lambda(id) => {
                    if !seen_lambdas.insert(id) {
                        continue;
                    }
                    if let Some(lambda) = self.lambdas.get(id.0 as usize) {
                        work.push(Work::Scoped(lambda.body));
                    }
                }
                Work::Scoped(id) => {
                    if !seen_scoped.insert(id) {
                        continue;
                    }
                    let Some(node) = self.scoped.get(id.0 as usize) else {
                        continue;
                    };
                    match node {
                        ScopedTypeV1::Bound { .. } | ScopedTypeV1::SurfaceSelf { .. } => {}
                        ScopedTypeV1::ExactCase { enum_type, .. } => work.push(Work::Scoped(*enum_type)),
                        ScopedTypeV1::Free { ty } => work.push(Work::Type(*ty)),
                        ScopedTypeV1::Applied { origin, arguments } => {
                            work.push(Work::Scoped(*origin));
                            work.extend(arguments.iter().copied().map(Work::Scoped));
                        }
                        ScopedTypeV1::Union { members }
                        | ScopedTypeV1::TypePack { members }
                        | ScopedTypeV1::TypePackConcat { members }
                        | ScopedTypeV1::LabeledTypePackConcat { members } => {
                            work.extend(members.iter().copied().map(Work::Scoped));
                        }
                        ScopedTypeV1::Tuple { elements } => {
                            work.extend(elements.iter().map(|e| Work::Scoped(e.ty)));
                        }
                        ScopedTypeV1::Record { fields } => {
                            work.extend(fields.iter().map(|f| Work::Scoped(f.ty)));
                        }
                        ScopedTypeV1::OpenRecord { row } | ScopedTypeV1::RecordRow { row } => {
                            work.extend(row.fields.iter().map(|f| Work::Scoped(f.ty)));
                            match &row.tail {
                                ScopedRowTailV1::Closed | ScopedRowTailV1::Bound { .. } => {}
                                ScopedRowTailV1::Parameter { parameter } => {
                                    if *parameter == target {
                                        return true;
                                    }
                                }
                                ScopedRowTailV1::Unconstrained { key_type } => work.push(Work::Scoped(*key_type)),
                                ScopedRowTailV1::Typed { key_type, value_type } => {
                                    work.push(Work::Scoped(*key_type));
                                    work.push(Work::Scoped(*value_type));
                                }
                                ScopedRowTailV1::Projection { ty } => work.push(Work::Type(*ty)),
                            }
                        }
                        ScopedTypeV1::Callable { callable } => {
                            work.extend(callable.parameters.iter().map(|p| Work::Scoped(p.ty)));
                            work.push(Work::Scoped(callable.result));
                        }
                        ScopedTypeV1::CallableExact { callable } => {
                            work.extend(callable.parameters.iter().map(|p| Work::Scoped(p.ty)));
                            work.push(Work::Scoped(callable.result));
                        }
                        ScopedTypeV1::Pack { pack } | ScopedTypeV1::OpenTuple { tuple: pack } => {
                            work.extend(pack.elements.iter().map(|e| Work::Scoped(e.ty)));
                            for rem in [&pack.positionals, &pack.labeled] {
                                if let ScopedRemainderV1::Typed { ty } = rem {
                                    work.push(Work::Scoped(*ty));
                                }
                            }
                        }
                        ScopedTypeV1::OpenTypePack { fixed, remainder } => {
                            work.extend(fixed.iter().copied().map(Work::Scoped));
                            if let ScopedRemainderV1::Typed { ty } = remainder {
                                work.push(Work::Scoped(*ty));
                            }
                        }
                        ScopedTypeV1::LabeledTypePack { members } => {
                            work.extend(members.iter().map(|m| Work::Scoped(m.ty)));
                        }
                        ScopedTypeV1::OpenLabeledTypePack { fixed, remainder } => {
                            work.extend(fixed.iter().map(|m| Work::Scoped(m.ty)));
                            if let ScopedRemainderV1::Typed { ty } = remainder {
                                work.push(Work::Scoped(*ty));
                            }
                        }
                        ScopedTypeV1::CompleteTypePack { positionals, labeled }
                        | ScopedTypeV1::TupleFromPacks { positionals, labeled }
                        | ScopedTypeV1::PackFromPacks { positionals, labeled } => {
                            work.push(Work::Scoped(*positionals));
                            work.push(Work::Scoped(*labeled));
                        }
                        ScopedTypeV1::CallableFromPacks { positionals, labeled, result } => {
                            work.push(Work::Scoped(*positionals));
                            work.push(Work::Scoped(*labeled));
                            work.push(Work::Scoped(*result));
                        }
                        ScopedTypeV1::PackProjection { subject, .. } => work.push(Work::Scoped(*subject)),
                        ScopedTypeV1::Lambda { lambda } => work.push(Work::Lambda(*lambda)),
                        ScopedTypeV1::StaticApplication { arguments, .. } => {
                            work.extend(arguments.iter().copied().map(Work::Scoped));
                        }
                        ScopedTypeV1::StaticApplicationArgs { arguments, .. } => {
                            for arg in arguments {
                                match arg {
                                    ScopedStaticArgumentV1::Term { ty } => work.push(Work::Scoped(*ty)),
                                    ScopedStaticArgumentV1::RecordRow { row } => work.push(Work::Row(*row)),
                                    ScopedStaticArgumentV1::DynamicType | ScopedStaticArgumentV1::Value { .. } => {}
                                }
                            }
                        }
                        ScopedTypeV1::TypeMemberProjection { projection } => {
                            match projection.subject {
                                ScopedProjectionSubjectV1::Type { ty } => work.push(Work::Scoped(ty)),
                                ScopedProjectionSubjectV1::RecordRow { row } => work.push(Work::Scoped(row)),
                            }
                            for arg in &projection.arguments {
                                match arg {
                                    ScopedTypeMemberArgumentV1::Type { ty } => work.push(Work::Scoped(*ty)),
                                    ScopedTypeMemberArgumentV1::RecordRow { row } => work.push(Work::Scoped(*row)),
                                    ScopedTypeMemberArgumentV1::ConstInt { .. } | ScopedTypeMemberArgumentV1::SelectorPattern { .. } => {}
                                }
                            }
                        }
                        ScopedTypeV1::Surface { row } | ScopedTypeV1::SurfaceRow { row } | ScopedTypeV1::RecursiveSurface { row } => {
                            for entry in &row.entries {
                                work.extend(entry.arms.iter().map(|arm| Work::Scoped(arm.signature)));
                            }
                            for entry in &row.rest_entries {
                                work.extend(entry.arms.iter().map(|arm| Work::Scoped(arm.signature)));
                            }
                            match &row.tail {
                                ScopedSurfaceRowTailV1::Closed | ScopedSurfaceRowTailV1::Open | ScopedSurfaceRowTailV1::Bound { .. } => {}
                                ScopedSurfaceRowTailV1::Parameter { parameter } => {
                                    if *parameter == target {
                                        return true;
                                    }
                                }
                                ScopedSurfaceRowTailV1::Projection { ty } => work.push(Work::Scoped(*ty)),
                            }
                        }
                    }
                }
            }
        }
        false
    }

    /// Checked scoped Tuple shape publication, shared by decoded and direct
    /// graph relocation paths. Scratch storage is allocation-budgeted.
    pub fn validate_scoped_tuple_topology(&self, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        for node in &self.scoped {
            let elements = match node {
                ScopedTypeV1::Tuple { elements } => {
                    if elements.is_empty() {
                        return Err(invalid("noncanonical empty scoped Tuple; rebuild artifact"));
                    }
                    elements
                }
                ScopedTypeV1::OpenTuple { tuple } => {
                    if matches!(tuple.positionals, ScopedRemainderV1::None) && matches!(tuple.labeled, ScopedRemainderV1::None) {
                        return Err(invalid("noncanonical closed scoped OpenTuple; rebuild artifact"));
                    }
                    for tail in [&tuple.positionals, &tuple.labeled] {
                        if let ScopedRemainderV1::Typed { ty } = tail {
                            let child = self.scoped.get(ty.0 as usize).ok_or_else(|| invalid("scoped Tuple tail out of bounds"))?;
                            if let ScopedTypeV1::Free { ty } = child
                                && matches!(self.types.get(ty.0 as usize).map(|entry| &entry.form), Some(TypeV1::Never))
                            {
                                return Err(invalid("noncanonical bottom scoped Tuple tail; rebuild artifact"));
                            }
                        }
                    }
                    &tuple.elements
                }
                _ => continue,
            };
            u32::try_from(elements.len()).map_err(|_| invalid("scoped Tuple arity exceeds coordinate capacity"))?;
            let mut labels = allocations
                .vector::<&str>(elements.iter().filter(|e| e.label.is_some()).count())
                .map_err(ArtifactError::Allocation)?;
            let mut labeled = false;
            for element in elements {
                match element.label.as_deref() {
                    Some(label) => {
                        labeled = true;
                        labels.push(label);
                    }
                    None if labeled => return Err(invalid("positional scoped Tuple component follows a labeled component")),
                    None => {}
                }
            }
            labels.sort_unstable();
            if labels.windows(2).any(|pair| pair[0] == pair[1]) {
                return Err(invalid("duplicate scoped Tuple label"));
            }
        }
        Ok(())
    }

    /// Rejects structural cycles across all graph-local reference families.
    pub fn validate_graph_cycles(&self, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        self.validate_scoped_tuple_topology(allocations)?;
        let families = [
            ("types", self.types.len()),
            ("kinds", self.kinds.len()),
            ("parameters", self.parameters.len()),
            ("rows", self.rows.len()),
            ("families", self.families.len()),
            ("variants", self.variants.len()),
            ("static_domains", self.static_domains.len()),
            ("static_constructors", self.static_constructors.len()),
            ("scoped", self.scoped.len()),
            ("lambdas", self.lambdas.len()),
            ("values", self.values.values.len()),
        ];
        let mut offsets = [0usize; 11];
        let mut count = 0usize;
        for (index, (_, size)) in families.iter().enumerate() {
            offsets[index] = count;
            count = count.checked_add(*size).ok_or_else(|| invalid("type graph node count overflow"))?;
        }
        let global = |name: &str, ordinal: usize| -> Result<usize, ArtifactError> {
            let family = families
                .iter()
                .position(|(candidate, _)| *candidate == name)
                .ok_or_else(|| invalid("unknown type graph family"))?;
            offsets[family].checked_add(ordinal).ok_or_else(|| invalid("type graph node index overflow"))
        };
        let mut edges = Vec::<(usize, usize)>::new();
        self.visit_indices(|source_family, source, target_family, target| {
            if edges.len() == edges.capacity() {
                let growth = edges.len().max(64);
                allocations.grow_vector_exact(&mut edges, growth).map_err(ArtifactError::Allocation)?;
            }
            edges.push((global(source_family, source)?, global(target_family, target)?));
            Ok(())
        })?;
        edges.sort_unstable();
        let mut states = allocations.vector::<u8>(count).map_err(ArtifactError::Allocation)?;
        states.resize(count, 0);
        let mut stack = allocations.vector::<(usize, usize)>(count).map_err(ArtifactError::Allocation)?;
        for root in 0..count {
            if states[root] != 0 {
                continue;
            }
            states[root] = 1;
            stack.push((root, edges.partition_point(|(source, _)| *source < root)));
            while let Some((node, position)) = stack.last_mut() {
                if let Some((_, target)) = edges.get(*position).filter(|(source, _)| source == node) {
                    *position += 1;
                    match states[*target] {
                        0 => {
                            states[*target] = 1;
                            stack.push((*target, edges.partition_point(|(source, _)| *source < *target)));
                        }
                        1 => return Err(invalid("cyclic structural type graph")),
                        _ => {}
                    }
                } else {
                    states[*node] = 2;
                    stack.pop();
                }
            }
        }
        Ok(())
    }

    /// Checks binder references in closed type-lambda roots, with bounded work.
    /// Cycles outside scoped lambda bodies require separate validation.
    pub fn validate_scoped_binders(&self, limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<(), ArtifactError> {
        self.validate_scoped_binders_with_lambda_roots(limits, allocations, &[])
    }

    /// Checks explicitly selected closed lambda roots in addition to type roots.
    /// Nested lambdas retain their enclosing binder context.
    pub fn validate_scoped_binders_with_lambda_roots(
        &self,
        limits: &ValidationLimits,
        allocations: &mut AllocationBudget,
        roots: &[ArtifactTypeLambdaId],
    ) -> Result<(), ArtifactError> {
        self.validate_indices()?;
        if roots.iter().any(|root| root.0 as usize >= self.lambdas.len()) {
            return Err(invalid("invalid type graph lambda root index"));
        }
        if roots.is_empty() && !self.types.iter().any(|entry| matches!(entry.form, TypeV1::Lambda { .. })) {
            return Ok(());
        }
        // A scoped node has no independent kind field: its result kind is
        // determined by its lexical binder environment and constructor.
        #[derive(Clone, Copy)]
        enum ScopedKind {
            Known(ArtifactKindId, usize),
            Lambda(ArtifactTypeLambdaId, usize),
            Proper,
            NonProper,
        }
        struct Validator<'a, 'b> {
            graph: &'a TypeGraphV1,
            limits: &'a ValidationLimits,
            allocations: &'b mut AllocationBudget,
            calls: usize,
            context: Vec<ArtifactTypeLambdaId>,
            completed: Vec<(ArtifactScopedTypeId, Vec<ArtifactTypeLambdaId>)>,
        }
        impl Validator<'_, '_> {
            fn bound_kind(&self, depth: u32, index: u32) -> Result<ArtifactKindId, ArtifactError> {
                self.context
                    .iter()
                    .rev()
                    .nth(depth as usize)
                    .and_then(|lambda| self.graph.lambdas[lambda.0 as usize].parameter_kinds.get(index as usize))
                    .copied()
                    .ok_or_else(|| invalid("out-of-scope type graph lambda binder"))
            }
            fn bound(&self, depth: u32, index: u32) -> Result<(), ArtifactError> {
                self.bound_kind(depth, index).map(|_| ())
            }
            fn lambda(&mut self, id: ArtifactTypeLambdaId, depth: usize) -> Result<(), ArtifactError> {
                // Only active ancestors form a cycle. Sibling bodies may share a lambda.
                if self.context.contains(&id) {
                    return Err(ArtifactError::Validation(crate::ValidationError::ReferentialIntegrity(format!(
                        "scoped lambda dependency cycle at {id:?}"
                    ))));
                }
                if self.context.len() >= self.limits.max_recursion_depth {
                    return Err(invalid("type graph lambda binder depth exceeded"));
                }
                let lambda = &self.graph.lambdas[id.0 as usize];
                self.context.push(id);
                let result = self.walk(lambda.body, depth);
                self.context.pop();
                result
            }
            fn charge(&mut self, depth: usize) -> Result<(), ArtifactError> {
                if depth >= self.limits.max_recursion_depth {
                    return Err(invalid("type graph scoped kind depth exceeded"));
                }
                self.calls = self.calls.checked_add(1).ok_or_else(|| invalid("type graph scoped work overflow"))?;
                if self.calls > self.limits.max_semantic_entries_per_family {
                    return Err(invalid("type graph scoped work budget exceeded"));
                }
                Ok(())
            }
            // Only result-kind classification is needed here. Full application
            // argument fitting remains the semantic formation authority.
            fn scoped_kind(&mut self, id: ArtifactScopedTypeId, depth: usize) -> Result<ScopedKind, ArtifactError> {
                use ScopedKind as K;
                self.charge(depth)?;
                Ok(match &self.graph.scoped[id.0 as usize] {
                    ScopedTypeV1::Bound { depth, index } => K::Known(self.bound_kind(*depth, *index)?, 0),
                    ScopedTypeV1::Free { ty } => K::Known(self.graph.types[ty.0 as usize].kind, 0),
                    ScopedTypeV1::Applied { origin, arguments } => {
                        let count = arguments.len();
                        let origin = self.scoped_kind(*origin, depth + 1)?;
                        if count == 0 {
                            return Ok(origin);
                        }
                        match origin {
                            K::Known(kind, consumed) => {
                                let applied = consumed.checked_add(count).ok_or_else(|| invalid("scoped application arity overflow"))?;
                                match &self.graph.kinds[kind.0 as usize] {
                                    KindV1::Arrow { parameters, result } if applied == parameters.len() => match self.graph.types[result.0 as usize].form {
                                        TypeV1::TypeForm { kind } => K::Known(kind, 0),
                                        _ => K::Proper,
                                    },
                                    KindV1::Arrow { parameters, .. } if applied < parameters.len() => K::Known(kind, applied),
                                    KindV1::LegacyArrow { parameters, result } if applied == parameters.len() => K::Known(*result, 0),
                                    KindV1::LegacyArrow { parameters, .. } if applied < parameters.len() => K::Known(kind, applied),
                                    _ => return Err(invalid("invalid scoped Tuple payload application")),
                                }
                            }
                            K::Lambda(lambda, consumed) => {
                                let lambda_data = &self.graph.lambdas[lambda.0 as usize];
                                let applied = consumed.checked_add(count).ok_or_else(|| invalid("scoped application arity overflow"))?;
                                if applied == lambda_data.parameter_kinds.len() {
                                    K::Known(lambda_data.result_kind, 0)
                                } else if applied < lambda_data.parameter_kinds.len() {
                                    K::Lambda(lambda, applied)
                                } else {
                                    return Err(invalid("invalid scoped Tuple lambda application"));
                                }
                            }
                            _ => return Err(invalid("nonconstructor scoped Tuple payload application")),
                        }
                    }
                    ScopedTypeV1::Lambda { lambda } => {
                        let data = &self.graph.lambdas[lambda.0 as usize];
                        if data.parameter_kinds.is_empty() {
                            K::Known(data.result_kind, 0)
                        } else {
                            K::Lambda(*lambda, 0)
                        }
                    }
                    ScopedTypeV1::StaticApplication { result_kind, .. } | ScopedTypeV1::StaticApplicationArgs { result_kind, .. } => K::Known(*result_kind, 0),
                    ScopedTypeV1::TypeMemberProjection { projection } => K::Known(projection.result_kind, 0),
                    ScopedTypeV1::TypePack { .. }
                    | ScopedTypeV1::OpenTypePack { .. }
                    | ScopedTypeV1::LabeledTypePack { .. }
                    | ScopedTypeV1::OpenLabeledTypePack { .. }
                    | ScopedTypeV1::CompleteTypePack { .. }
                    | ScopedTypeV1::TypePackConcat { .. }
                    | ScopedTypeV1::LabeledTypePackConcat { .. }
                    | ScopedTypeV1::RecordRow { .. }
                    | ScopedTypeV1::PackProjection { .. }
                    | ScopedTypeV1::SurfaceRow { .. } => K::NonProper,
                    ScopedTypeV1::Union { .. }
                    | ScopedTypeV1::Tuple { .. }
                    | ScopedTypeV1::OpenTuple { .. }
                    | ScopedTypeV1::Record { .. }
                    | ScopedTypeV1::OpenRecord { .. }
                    | ScopedTypeV1::Callable { .. }
                    | ScopedTypeV1::CallableExact { .. }
                    | ScopedTypeV1::Pack { .. }
                    | ScopedTypeV1::TupleFromPacks { .. }
                    | ScopedTypeV1::PackFromPacks { .. }
                    | ScopedTypeV1::CallableFromPacks { .. }
                    | ScopedTypeV1::Surface { .. }
                    | ScopedTypeV1::RecursiveSurface { .. }
                    | ScopedTypeV1::SurfaceSelf { .. }
                    | ScopedTypeV1::ExactCase { .. } => K::Proper,
                })
            }
            fn proper_tuple_child(&mut self, id: ArtifactScopedTypeId, depth: usize) -> Result<(), ArtifactError> {
                match self.scoped_kind(id, depth)? {
                    ScopedKind::Proper => Ok(()),
                    ScopedKind::Known(kind, 0) if matches!(self.graph.kinds[kind.0 as usize], KindV1::Type) => Ok(()),
                    _ => Err(invalid("scoped Tuple payload must have kind Type in its lexical binder context")),
                }
            }
            fn walk(&mut self, id: ArtifactScopedTypeId, depth: usize) -> Result<(), ArtifactError> {
                if depth >= self.limits.max_recursion_depth {
                    return Err(invalid("type graph scoped depth exceeded"));
                }
                if self
                    .completed
                    .binary_search_by(|(node, context)| node.cmp(&id).then_with(|| context.cmp(&self.context)))
                    .is_ok()
                {
                    return Ok(());
                }
                self.calls = self.calls.checked_add(1).ok_or_else(|| invalid("type graph scoped work overflow"))?;
                if self.calls > self.limits.max_semantic_entries_per_family {
                    return Err(invalid("type graph scoped work budget exceeded"));
                }
                let next = depth + 1;
                match &self.graph.scoped[id.0 as usize] {
                    ScopedTypeV1::Bound { depth, index } => self.bound(*depth, *index)?,
                    ScopedTypeV1::Free { .. } => {}
                    ScopedTypeV1::Applied { origin, arguments } => {
                        self.walk(*origin, next)?;
                        for id in arguments {
                            self.walk(*id, next)?;
                        }
                    }
                    ScopedTypeV1::Union { members }
                    | ScopedTypeV1::TypePack { members }
                    | ScopedTypeV1::TypePackConcat { members }
                    | ScopedTypeV1::LabeledTypePackConcat { members } => {
                        for id in members {
                            self.walk(*id, next)?;
                        }
                    }
                    ScopedTypeV1::Tuple { elements } => {
                        for element in elements {
                            self.proper_tuple_child(element.ty, next)?;
                            self.walk(element.ty, next)?;
                        }
                    }
                    ScopedTypeV1::Record { fields } => {
                        for field in fields {
                            self.walk(field.ty, next)?;
                        }
                    }
                    ScopedTypeV1::OpenRecord { row } | ScopedTypeV1::RecordRow { row } => {
                        for field in &row.fields {
                            self.walk(field.ty, next)?;
                        }
                        match &row.tail {
                            ScopedRowTailV1::Bound { depth, index } => self.bound(*depth, *index)?,
                            ScopedRowTailV1::Unconstrained { key_type } => self.walk(*key_type, next)?,
                            ScopedRowTailV1::Typed { key_type, value_type } => {
                                self.walk(*key_type, next)?;
                                self.walk(*value_type, next)?;
                            }
                            ScopedRowTailV1::Closed | ScopedRowTailV1::Parameter { .. } | ScopedRowTailV1::Projection { .. } => {}
                        }
                    }
                    ScopedTypeV1::Callable { callable } => {
                        for parameter in &callable.parameters {
                            self.walk(parameter.ty, next)?;
                        }
                        self.walk(callable.result, next)?;
                    }
                    ScopedTypeV1::CallableExact { callable } => {
                        for parameter in &callable.parameters {
                            self.walk(parameter.ty, next)?;
                        }
                        self.walk(callable.result, next)?;
                    }
                    ScopedTypeV1::Pack { pack } | ScopedTypeV1::OpenTuple { tuple: pack } => {
                        let is_tuple = matches!(self.graph.scoped[id.0 as usize], ScopedTypeV1::OpenTuple { .. });
                        for element in &pack.elements {
                            if is_tuple {
                                self.proper_tuple_child(element.ty, next)?;
                            }
                            self.walk(element.ty, next)?;
                        }
                        for tail in [&pack.positionals, &pack.labeled] {
                            if let ScopedRemainderV1::Typed { ty } = tail {
                                if is_tuple {
                                    self.proper_tuple_child(*ty, next)?;
                                }
                                self.walk(*ty, next)?;
                            }
                        }
                    }
                    ScopedTypeV1::OpenTypePack { fixed, remainder } => {
                        for member in fixed {
                            self.proper_tuple_child(*member, next)?;
                            self.walk(*member, next)?;
                        }
                        if let ScopedRemainderV1::Typed { ty } = remainder {
                            self.proper_tuple_child(*ty, next)?;
                            self.walk(*ty, next)?;
                        }
                    }
                    ScopedTypeV1::LabeledTypePack { members } => {
                        for member in members {
                            self.walk(member.ty, next)?;
                        }
                    }
                    ScopedTypeV1::OpenLabeledTypePack { fixed, remainder } => {
                        for member in fixed {
                            self.proper_tuple_child(member.ty, next)?;
                            self.walk(member.ty, next)?;
                        }
                        if let ScopedRemainderV1::Typed { ty } = remainder {
                            self.proper_tuple_child(*ty, next)?;
                            self.walk(*ty, next)?;
                        }
                    }
                    ScopedTypeV1::CompleteTypePack { positionals, labeled }
                    | ScopedTypeV1::TupleFromPacks { positionals, labeled }
                    | ScopedTypeV1::PackFromPacks { positionals, labeled } => {
                        self.walk(*positionals, next)?;
                        self.walk(*labeled, next)?;
                    }
                    ScopedTypeV1::CallableFromPacks { positionals, labeled, result } => {
                        self.walk(*positionals, next)?;
                        self.walk(*labeled, next)?;
                        self.walk(*result, next)?;
                    }
                    ScopedTypeV1::PackProjection { subject, .. } => self.walk(*subject, next)?,
                    ScopedTypeV1::Lambda { lambda } => self.lambda(*lambda, next)?,
                    ScopedTypeV1::StaticApplication { arguments, .. } => {
                        for argument in arguments {
                            self.walk(*argument, next)?;
                        }
                    }
                    ScopedTypeV1::StaticApplicationArgs { arguments, .. } => {
                        for argument in arguments {
                            if let ScopedStaticArgumentV1::Term { ty } = argument {
                                self.walk(*ty, next)?;
                            }
                        }
                    }
                    ScopedTypeV1::TypeMemberProjection { projection } => {
                        match projection.subject {
                            ScopedProjectionSubjectV1::Type { ty } => self.walk(ty, next)?,
                            ScopedProjectionSubjectV1::RecordRow { row } => self.walk(row, next)?,
                        }
                        for argument in &projection.arguments {
                            match argument {
                                ScopedTypeMemberArgumentV1::Type { ty } => self.walk(*ty, next)?,
                                ScopedTypeMemberArgumentV1::RecordRow { row } => self.walk(*row, next)?,
                                ScopedTypeMemberArgumentV1::ConstInt { .. } | ScopedTypeMemberArgumentV1::SelectorPattern { .. } => {}
                            }
                        }
                    }
                    ScopedTypeV1::Surface { row } | ScopedTypeV1::SurfaceRow { row } | ScopedTypeV1::RecursiveSurface { row } => {
                        for entry in &row.entries {
                            for arm in &entry.arms {
                                self.walk(arm.signature, next)?;
                            }
                        }
                        for entry in &row.rest_entries {
                            for arm in &entry.arms {
                                self.walk(arm.signature, next)?;
                            }
                        }
                        match &row.tail {
                            ScopedSurfaceRowTailV1::Bound { depth, index } => self.bound(*depth, *index)?,
                            ScopedSurfaceRowTailV1::Projection { ty } => self.walk(*ty, next)?,
                            ScopedSurfaceRowTailV1::Closed | ScopedSurfaceRowTailV1::Open | ScopedSurfaceRowTailV1::Parameter { .. } => {}
                        }
                    }
                    ScopedTypeV1::SurfaceSelf { .. } => {}
                    ScopedTypeV1::ExactCase { enum_type, .. } => self.walk(*enum_type, next)?,
                }
                let mut context = self.allocations.vector(self.context.len()).map_err(ArtifactError::Allocation)?;
                context.extend_from_slice(&self.context);
                self.allocations.grow_vector_exact(&mut self.completed, 1).map_err(ArtifactError::Allocation)?;
                if let Err(position) = self
                    .completed
                    .binary_search_by(|(node, existing)| node.cmp(&id).then_with(|| existing.cmp(&context)))
                {
                    self.completed.insert(position, (id, context));
                }
                Ok(())
            }
        }
        let context = allocations.vector(limits.max_recursion_depth).map_err(ArtifactError::Allocation)?;
        let mut validator = Validator {
            graph: self,
            limits,
            allocations,
            calls: 0,
            context,
            completed: Vec::new(),
        };
        for entry in &self.types {
            if let TypeV1::Lambda { lambda } = &entry.form {
                validator.lambda(*lambda, 0)?;
            }
        }
        for root in roots {
            validator.lambda(*root, 0)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selector_pattern_rejects_unknown_base_and_kind_tags() {
        for (bytes, expected) in [
            (&[2u8][..], "invalid TypeMemberSelectorV1 tag"),
            (&[3, 5][..], "invalid SelectorKindPatternV1 tag"),
        ] {
            let limits = ValidationLimits::default();
            let mut allocations = AllocationBudget::new(1024);
            let mut input = Decode {
                reader: BinaryReader::new(bytes),
                limits,
                allocations: &mut allocations,
                items_left: limits.max_semantic_entries_per_family,
                depth: 0,
                semantic_world_schema: None,
            };
            let error = SelectorPatternArgumentV1::read(&mut input).unwrap_err();
            assert!(error.to_string().contains(expected), "{error}");
        }
    }

    #[test]
    fn older_graph_schema_rejects_embedded_bound_family() {
        use crate::semantic::static_value::{ArtifactStaticValueId, StaticValueGraphV1, StaticValueV1};
        use crate::semantic::world::{BehavioralFamilySpecV1, ExactSelectorV1, SelectorKindV1 as WorldSelectorKind};
        let mut graph = TypeGraphV1 {
            types: vec![],
            kinds: vec![],
            parameters: vec![],
            current_parameters: vec![],
            rows: vec![],
            families: vec![],
            variants: vec![],
            static_domains: vec![],
            static_constructors: vec![],
            scoped: vec![],
            lambdas: vec![],
            variance_overrides: vec![],
            values: StaticValueGraphV1::default(),
        };
        graph.values.values.push(StaticValueV1::BoundFamily {
            allocation_module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "test".into(),
                    version: "1".into(),
                },
                path: Box::new([]),
            },
            allocation_owner: telos_type_meta::Fingerprint128::ZERO,
            allocation_revision: telos_type_meta::Fingerprint128::ZERO,
            ordinal: 0,
            receiver: ArtifactStaticValueId(0),
            receiver_type: ArtifactTypeId(0),
            family_type: ArtifactTypeId(0),
            spec: BehavioralFamilySpecV1::Exact {
                selector: ExactSelectorV1 {
                    base: TypeMemberSelectorV1::Named { name: "render".into() },
                    kind: WorldSelectorKind::Getter,
                    slots: vec![],
                },
            },
            viewer: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "test".into(),
                    version: "1".into(),
                },
                path: Box::new([]),
            },
            members: vec![],
        });
        let mut bytes = graph.encode().unwrap();
        bytes[..4].copy_from_slice(&TYPE_GRAPH_SCHEMA_V5.to_le_bytes());
        let error = TypeGraphV1::decode(&bytes, &ValidationLimits::default()).unwrap_err();
        assert!(error.to_string().contains("schema V6"), "{error}");
    }

    #[test]
    fn open_kinded_lanes_require_type_graph_schema_v13() {
        let graph = TypeGraphV1 {
            kinds: vec![KindV1::Type, KindV1::TypePack, KindV1::LabeledTypePack],
            types: vec![
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::Unit,
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(1),
                    form: TypeV1::OpenTypePack {
                        fixed: vec![ArtifactTypeId(0)],
                        remainder: TupleRemainderV1::Typed { ty: ArtifactTypeId(0) },
                    },
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(2),
                    form: TypeV1::OpenLabeledTypePack {
                        fixed: vec![LabeledTypeV1 {
                            label: "field".into(),
                            ty: ArtifactTypeId(0),
                        }],
                        remainder: TupleRemainderV1::Unconstrained,
                    },
                },
            ],
            parameters: vec![],
            current_parameters: vec![],
            rows: vec![],
            families: vec![],
            variants: vec![],
            static_domains: vec![],
            static_constructors: vec![],
            scoped: vec![],
            lambdas: vec![],
            variance_overrides: vec![],
            values: Default::default(),
        };
        assert!(graph.uses_open_kinded_lanes());

        let bytes = graph.encode().expect("V14 open-lane graph");
        assert_eq!(&bytes[..4], &TYPE_GRAPH_SCHEMA_V14.to_le_bytes());
        assert_eq!(TypeGraphV1::decode(&bytes, &ValidationLimits::default()).unwrap(), graph);

        let mut legacy = bytes;
        legacy[..4].copy_from_slice(&TYPE_GRAPH_SCHEMA_V12.to_le_bytes());
        let error = TypeGraphV1::decode(&legacy, &ValidationLimits::default()).unwrap_err();
        assert!(error.to_string().contains("schema V13"), "{error}");
    }

    #[test]
    fn tuple_scoped_wire_requires_proper_payload_in_each_context() {
        let mut graph = TypeGraphV1 {
            kinds: vec![
                KindV1::Type,
                KindV1::TypePack,
                KindV1::LegacyArrow {
                    parameters: vec![ArtifactKindId(0)],
                    result: ArtifactKindId(0),
                },
                KindV1::LegacyArrow {
                    parameters: vec![ArtifactKindId(0)],
                    result: ArtifactKindId(1),
                },
                KindV1::LegacyArrow {
                    parameters: vec![ArtifactKindId(0), ArtifactKindId(0)],
                    result: ArtifactKindId(0),
                },
            ],
            types: vec![
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::Unit,
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(2),
                    form: TypeV1::Lambda {
                        lambda: ArtifactTypeLambdaId(0),
                    },
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(1),
                    form: TypeV1::TypePack { members: vec![] },
                },
            ],
            scoped: vec![
                ScopedTypeV1::Bound { depth: 0, index: 0 },
                ScopedTypeV1::Free { ty: ArtifactTypeId(0) },
                ScopedTypeV1::Applied {
                    origin: ArtifactScopedTypeId(0),
                    arguments: vec![ArtifactScopedTypeId(1)],
                },
                ScopedTypeV1::OpenTuple {
                    tuple: ScopedPackV1 {
                        elements: vec![],
                        positionals: ScopedRemainderV1::Typed { ty: ArtifactScopedTypeId(2) },
                        labeled: ScopedRemainderV1::Unconstrained,
                    },
                },
            ],
            lambdas: vec![LambdaV1 {
                parameter_kinds: vec![ArtifactKindId(2)],
                parameter_modes: vec![ParameterModeV1::Single],
                body: ArtifactScopedTypeId(3),
                result_kind: ArtifactKindId(0),
            }],
            parameters: vec![],
            current_parameters: vec![],
            rows: vec![],
            families: vec![],
            variants: vec![],
            static_domains: vec![],
            static_constructors: vec![],
            variance_overrides: vec![],
            values: Default::default(),
        };
        let limits = ValidationLimits::default();
        let check = |graph: &TypeGraphV1| TypeGraphV1::decode(&graph.encode().unwrap(), &limits);
        assert!(check(&graph).is_ok(), "saturated Type-returning application");
        for kind in [1, 3, 4] {
            graph.lambdas[0].parameter_kinds[0] = ArtifactKindId(kind);
            assert!(check(&graph).is_err(), "nonconstructor, nonproper result, or residual arrow kind {kind}");
        }
        graph.lambdas[0].parameter_kinds[0] = ArtifactKindId(2);
        graph.scoped[2] = ScopedTypeV1::Free { ty: ArtifactTypeId(2) };
        assert!(check(&graph).is_err(), "free TypePack is not a Tuple payload");
        graph.scoped[2] = ScopedTypeV1::Bound { depth: 0, index: 0 };
        graph.lambdas[0].parameter_kinds[0] = ArtifactKindId(0);
        assert!(check(&graph).is_ok());
        graph.lambdas.push(LambdaV1 {
            parameter_kinds: vec![ArtifactKindId(1)],
            parameter_modes: vec![ParameterModeV1::Single],
            body: ArtifactScopedTypeId(3),
            result_kind: ArtifactKindId(0),
        });
        graph.types.push(TypeEntryV1 {
            kind: ArtifactKindId(2),
            form: TypeV1::Lambda {
                lambda: ArtifactTypeLambdaId(1),
            },
        });
        assert!(check(&graph).is_err(), "same-width binder context must not reuse a proper-kind result");
    }

    #[test]
    fn graph_decode_charges_the_callers_shared_budget() {
        let graph = TypeGraphV1 {
            types: Vec::new(),
            kinds: vec![KindV1::Type; 16],
            parameters: Vec::new(),
            current_parameters: Vec::new(),
            rows: Vec::new(),
            families: Vec::new(),
            variants: Vec::new(),
            static_domains: Vec::new(),
            static_constructors: Vec::new(),
            scoped: Vec::new(),
            lambdas: Vec::new(),
            variance_overrides: Vec::new(),
            values: Default::default(),
        };
        let bytes = graph.encode().unwrap();
        let limits = ValidationLimits::default();
        let mut budget = AllocationBudget::new(1024 * 1024);
        assert_eq!(TypeGraphV1::decode_with_allocation_budget(&bytes, &limits, &mut budget).unwrap(), graph);
        let remaining = budget.remaining();
        assert!(remaining < 1024 * 1024);
        let mut insufficient = AllocationBudget::new(1);
        assert!(TypeGraphV1::decode_with_allocation_budget(&bytes, &limits, &mut insufficient).is_err());
        assert_eq!(insufficient.remaining(), 1, "a failed decode does not commit its child budget");
        TypeGraphV1::decode_with_allocation_budget(&bytes, &limits, &mut budget).unwrap();
        assert!(budget.remaining() < remaining, "successive graphs share the caller's budget");

        let project = StableProjectRef::Builtin {
            namespace: "inventory-test".into(),
            version: "1".into(),
        };
        let mut with_nominal = graph;
        with_nominal.types.push(TypeEntryV1 {
            kind: ArtifactKindId(0),
            form: TypeV1::Nominal {
                declaration: StableDeclarationRef {
                    module: StableModuleRef {
                        project: project.clone(),
                        path: Box::new(["module".into()]),
                    },
                    path: Box::new(["Thing".into()]),
                },
            },
        });
        let (encoded, projects) = with_nominal.encode_with_project_inventory().unwrap();
        assert_eq!(encoded, with_nominal.encode().unwrap());
        assert_eq!(projects, [project].into_iter().collect());
        assert!(with_nominal.validate_indices().is_ok());

        let mut bad_type = with_nominal.clone();
        bad_type.types[0].form = TypeV1::Applied {
            origin: ArtifactTypeId(1),
            arguments: Vec::new(),
        };
        assert!(bad_type.validate_indices().is_err());
        assert!(TypeGraphV1::decode(&bad_type.encode().unwrap(), &limits).is_err());
        let mut bad_row = with_nominal.clone();
        bad_row.types[0].form = TypeV1::Record { row: ArtifactRecordRowId(0) };
        assert!(bad_row.validate_indices().is_err());
        bad_row.rows.push(RowV1 {
            fields: vec![FieldV1 {
                key: FieldKeyV1::Symbol { value: "self".into() },
                ty: ArtifactTypeId(0),
                presence: PresenceV1::Required,
            }],
            tail: RowTailV1::Closed,
        });
        assert!(bad_row.validate_indices().is_ok());
        assert!(TypeGraphV1::decode(&bad_row.encode().unwrap(), &limits).is_err());
        let mut bad_lambda = with_nominal.clone();
        bad_lambda.types[0].form = TypeV1::Lambda {
            lambda: ArtifactTypeLambdaId(0),
        };
        assert!(bad_lambda.validate_indices().is_err());
        let mut bad_kind = with_nominal.clone();
        bad_kind.types[0].kind = ArtifactKindId(16);
        assert!(bad_kind.validate_indices().is_err());

        let mut kind_graph = with_nominal.clone();
        kind_graph.kinds[1] = KindV1::LegacyArrow {
            parameters: vec![ArtifactKindId(0)],
            result: ArtifactKindId(0),
        };
        assert!(TypeGraphV1::decode(&kind_graph.encode().unwrap(), &limits).is_ok());
        kind_graph.kinds[1] = KindV1::LegacyArrow {
            parameters: vec![ArtifactKindId(1)],
            result: ArtifactKindId(0),
        };
        assert!(TypeGraphV1::decode(&kind_graph.encode().unwrap(), &limits).is_err());

        let mut lambda_graph = with_nominal;
        lambda_graph.types[0].form = TypeV1::Lambda {
            lambda: ArtifactTypeLambdaId(0),
        };
        lambda_graph.scoped.push(ScopedTypeV1::Bound { depth: 0, index: 0 });
        lambda_graph.lambdas.push(LambdaV1 {
            parameter_kinds: vec![ArtifactKindId(0)],
            parameter_modes: vec![ParameterModeV1::Single],
            body: ArtifactScopedTypeId(0),
            result_kind: ArtifactKindId(0),
        });
        assert_eq!(TypeGraphV1::decode(&lambda_graph.encode().unwrap(), &limits).unwrap(), lambda_graph);
        let mut shared = lambda_graph.clone();
        for index in 1..16 {
            shared.scoped.push(ScopedTypeV1::Union {
                members: vec![ArtifactScopedTypeId(index - 1), ArtifactScopedTypeId(index - 1)],
            });
        }
        shared.lambdas[0].body = ArtifactScopedTypeId(15);
        let bounded = ValidationLimits {
            max_semantic_entries_per_family: 20,
            ..limits
        };
        let mut shared_budget = AllocationBudget::new(1024 * 1024);
        assert!(shared.validate_scoped_binders(&bounded, &mut shared_budget).is_ok());
        let mut nested = lambda_graph.clone();
        nested.scoped[0] = ScopedTypeV1::Lambda {
            lambda: ArtifactTypeLambdaId(1),
        };
        nested.scoped.push(ScopedTypeV1::Bound { depth: 1, index: 0 });
        nested.lambdas.push(LambdaV1 {
            parameter_kinds: vec![ArtifactKindId(0)],
            parameter_modes: vec![ParameterModeV1::Single],
            body: ArtifactScopedTypeId(1),
            result_kind: ArtifactKindId(0),
        });
        assert_eq!(TypeGraphV1::decode(&nested.encode().unwrap(), &limits).unwrap(), nested);
        let mut direct_root = nested.clone();
        direct_root.types.clear();
        let mut root_budget = AllocationBudget::new(1024 * 1024);
        assert!(
            direct_root
                .validate_scoped_binders_with_lambda_roots(&limits, &mut root_budget, &[ArtifactTypeLambdaId(0)])
                .is_ok()
        );
        let mut root_budget = AllocationBudget::new(1024 * 1024);
        assert!(
            direct_root
                .validate_scoped_binders_with_lambda_roots(&limits, &mut root_budget, &[ArtifactTypeLambdaId(1)])
                .is_err()
        );
        let mut root_budget = AllocationBudget::new(1024 * 1024);
        assert!(
            direct_root
                .validate_scoped_binders_with_lambda_roots(&limits, &mut root_budget, &[ArtifactTypeLambdaId(2)])
                .is_err()
        );
        nested.scoped[1] = ScopedTypeV1::Bound { depth: 2, index: 0 };
        assert!(TypeGraphV1::decode(&nested.encode().unwrap(), &limits).is_err());
        lambda_graph.scoped[0] = ScopedTypeV1::Bound { depth: 0, index: 1 };
        assert!(TypeGraphV1::decode(&lambda_graph.encode().unwrap(), &limits).is_err());
        lambda_graph.scoped[0] = ScopedTypeV1::Lambda {
            lambda: ArtifactTypeLambdaId(0),
        };
        assert!(TypeGraphV1::decode(&lambda_graph.encode().unwrap(), &limits).is_err());
    }
}
