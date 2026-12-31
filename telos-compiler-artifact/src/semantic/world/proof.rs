//! Callable-local frozen proof graph and retained match/pattern authority.

use super::*;
use crate::semantic::type_store::FieldKeyV1;

record!(CallableProofScopeV1 { parent: Option<u32> });
tagged!(CallableRigidOriginV1 {
    0 => VariantParameter { variant: StableVariantRef, parameter: ArtifactTypeParameterId },
    1 => Synthetic,
});
record!(CallableRigidV1 {
    scope: u32,
    kind: ArtifactKindId,
    origin: CallableRigidOriginV1
});
record!(CallableProofGraphV1 { owner: StableCallableRef, scopes: Vec<CallableProofScopeV1>, rigids: Vec<CallableRigidV1> });
record!(StaticDefinitionProofGraphV1 { owner: StableDeclarationRef, scopes: Vec<CallableProofScopeV1>, rigids: Vec<CallableRigidV1> });
record!(CanonicalStaticPatternV1 {
    arm_index: u32,
    pattern: CallablePatternV1,
    bindings: Vec<StaticCallablePatternBindingV1>,
});

/// Independently owned pattern and local-proof table for a canonical static
/// definition program. Worlds prior to schema V39 carry no static-definition
/// patterns and decode as empty.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CanonicalStaticPatternTableV1 {
    pub local_proof_graph: Option<StaticDefinitionProofGraphV1>,
    pub patterns: Vec<CanonicalStaticPatternV1>,
}

impl Wire for CanonicalStaticPatternTableV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.local_proof_graph.write(out)?;
        self.patterns.write(out)?;
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        if input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V39) {
            return Ok(Self::default());
        }
        Ok(Self {
            local_proof_graph: Option::<StaticDefinitionProofGraphV1>::read(input)?,
            patterns: Vec::<CanonicalStaticPatternV1>::read(input)?,
        })
    }
}

#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableLocalTypeV1 {
    Canonical {
        ty: ArtifactTypeId,
    },
    Rigid {
        rigid: u32,
    },
    Applied {
        origin: Box<CallableLocalTypeV1>,
        arguments: Vec<CallableLocalTypeV1>,
    },
    ExactCase {
        variant: StableVariantRef,
        enum_type: Box<CallableLocalTypeV1>,
    },
    Union {
        members: Vec<CallableLocalTypeV1>,
    },
    Tuple {
        elements: Vec<CallableLocalTupleElementV1>,
    },
    Record {
        fields: Vec<CallableLocalRecordFieldV1>,
    },
    Callable {
        parameters: Vec<CallableLocalParameterV1>,
        return_type: Box<CallableLocalTypeV1>,
    },
    Intersection {
        members: Vec<CallableLocalTypeV1>,
    },
}

impl Wire for CallableLocalTypeV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Canonical { ty } => {
                out.write_u8(0);
                ty.write(out)?;
            }
            Self::Rigid { rigid } => {
                out.write_u8(1);
                rigid.write(out)?;
            }
            Self::Applied { origin, arguments } => {
                out.write_u8(2);
                origin.write(out)?;
                arguments.write(out)?;
            }
            Self::ExactCase { variant, enum_type } => {
                out.write_u8(3);
                variant.write(out)?;
                enum_type.write(out)?;
            }
            Self::Union { members } => {
                out.write_u8(4);
                members.write(out)?;
            }
            Self::Tuple { elements } => {
                out.write_u8(5);
                elements.write(out)?;
            }
            Self::Record { fields } => {
                out.write_u8(6);
                fields.write(out)?;
            }
            Self::Callable { parameters, return_type } => {
                out.write_u8(7);
                parameters.write(out)?;
                return_type.write(out)?;
            }
            Self::Intersection { members } => {
                out.write_u8(8);
                members.write(out)?;
            }
        }
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(match input.reader.read_u8()? {
                0 => Self::Canonical {
                    ty: ArtifactTypeId::read(input)?,
                },
                1 => Self::Rigid { rigid: u32::read(input)? },
                2 => Self::Applied {
                    origin: Box::<CallableLocalTypeV1>::read(input)?,
                    arguments: Vec::<CallableLocalTypeV1>::read(input)?,
                },
                3 => Self::ExactCase {
                    variant: StableVariantRef::read(input)?,
                    enum_type: Box::<CallableLocalTypeV1>::read(input)?,
                },
                4 => Self::Union {
                    members: Vec::<CallableLocalTypeV1>::read(input)?,
                },
                5 => Self::Tuple {
                    elements: Vec::<CallableLocalTupleElementV1>::read(input)?,
                },
                6 => Self::Record {
                    fields: Vec::<CallableLocalRecordFieldV1>::read(input)?,
                },
                7 => Self::Callable {
                    parameters: Vec::<CallableLocalParameterV1>::read(input)?,
                    return_type: Box::<CallableLocalTypeV1>::read(input)?,
                },
                8 if input.semantic_world_schema.is_none_or(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V43) => Self::Intersection {
                    members: Vec::<CallableLocalTypeV1>::read(input)?,
                },
                _ => {
                    return Err(crate::CodecError::CorruptedData("invalid CallableLocalTypeV1 tag for semantic-world schema".into()).into());
                }
            })
        })
    }
}
record!(CallableLocalTupleElementV1 { label: Option<Box<str>>, ty: CallableLocalTypeV1 });
record!(CallableLocalRecordFieldV1 {
    key: FieldKeyV1,
    ty: CallableLocalTypeV1
});
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallableLocalParameterV1 {
    pub label: Option<Box<str>>,
    pub ty: CallableLocalTypeV1,
    pub rest: u8,
}
impl Wire for CallableLocalParameterV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.label.write(out)?;
        self.ty.write(out)?;
        self.rest.write(out)
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            let label = Option::<Box<str>>::read(input)?;
            let ty = CallableLocalTypeV1::read(input)?;
            let rest = u8::read(input)?;
            if rest > 12 || (rest > 3 && input.semantic_world_schema.is_some_and(|schema| schema < SEMANTIC_WORLD_SCHEMA_V54)) {
                return Err(invalid("invalid local callable rest role for semantic world schema"));
            }
            Ok(Self { label, ty, rest })
        })
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallableLocalConstraintV1 {
    Subtype {
        lower: CallableLocalTypeV1,
        upper: CallableLocalTypeV1,
    },
    Equivalent {
        left: CallableLocalTypeV1,
        right: CallableLocalTypeV1,
    },
    Conforms {
        subject: CallableLocalTypeV1,
        declaration: StableDeclarationRef,
        arguments: Vec<CallableLocalTypeV1>,
    },
}

impl Wire for CallableLocalConstraintV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Subtype { lower, upper } => {
                out.write_u8(0);
                lower.write(out)?;
                upper.write(out)
            }
            Self::Equivalent { left, right } => {
                out.write_u8(1);
                left.write(out)?;
                right.write(out)
            }
            Self::Conforms {
                subject,
                declaration,
                arguments,
            } => {
                out.write_u8(2);
                subject.write(out)?;
                declaration.write(out)?;
                arguments.write(out)
            }
        }
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(match input.reader.read_u8()? {
                0 => Self::Subtype {
                    lower: CallableLocalTypeV1::read(input)?,
                    upper: CallableLocalTypeV1::read(input)?,
                },
                1 => Self::Equivalent {
                    left: CallableLocalTypeV1::read(input)?,
                    right: CallableLocalTypeV1::read(input)?,
                },
                2 if input.semantic_world_schema.is_none_or(|schema| schema >= SEMANTIC_WORLD_SCHEMA_V46) => Self::Conforms {
                    subject: CallableLocalTypeV1::read(input)?,
                    declaration: StableDeclarationRef::read(input)?,
                    arguments: Vec::<CallableLocalTypeV1>::read(input)?,
                },
                _ => return Err(crate::CodecError::CorruptedData("invalid CallableLocalConstraintV1 tag for semantic-world schema".into()).into()),
            })
        })
    }
}
tagged!(CallableProofConstraintV1 {
    0 => Equal { left: ArtifactTypeId, right: ArtifactTypeId },
    1 => Subtype { lower: ArtifactTypeId, upper: ArtifactTypeId },
    2 => HasMember { ty: ArtifactTypeId, selector: ExactSelectorV1 },
});
record!(CallableProofBindingV1 {
    parameter: ArtifactTypeParameterId,
    ty: ArtifactTypeId
});
record!(CallableLocalBindingV1 {
    parameter: ArtifactTypeParameterId,
    ty: CallableLocalTypeV1
});
record!(CallableBranchProofV1 {
    bindings: Vec<CallableProofBindingV1>, equalities: Vec<CallableProofConstraintV1>,
    local_bindings: Vec<CallableLocalBindingV1>, local_equalities: Vec<CallableLocalConstraintV1>,
});
record!(CallableCaseRigidV1 {
    parameter: ArtifactTypeParameterId,
    rigid: u32
});
record!(CallableCaseInstantiationV1 {
    variant: StableVariantRef, scope: u32, local_rigids: Vec<CallableCaseRigidV1>,
    payload_types: Vec<CallableLocalTypeV1>, result_type: CallableLocalTypeV1, constraints: Vec<CallableLocalConstraintV1>,
});

tagged!(CallableVariantSelectorV1 {
    0 => Exact { selector: ExactSelectorV1 },
    1 => Pattern { pattern: SelectorPatternSpecV1 },
    2 => WholeFamily,
});
/// Schema-gated big integer (`WireBigIntV1`) preserving exact sign and big-endian magnitude.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WireBigIntV1 {
    pub negative: bool,
    pub magnitude: Vec<u8>,
}

impl Wire for WireBigIntV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.negative.write(out)?;
        self.magnitude.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                negative: bool::read(input)?,
                magnitude: Vec::<u8>::read(input)?,
            })
        })
    }
}

tagged!(CallableGuardDispositionV1 {
    0 => ProvenTrue,
    1 => ProvenFalse,
    2 => RuntimeDependent,
});

record!(CallableMatchGuardV1 {
    guard_expr: Option<u32>,
    range: SpanV1,
    condition_knowledge: TypeKnowledgeV1,
    disposition: CallableGuardDispositionV1,
    proof: CallableBranchProofV1,
    invalidates_opaque_flow: bool,
    mutated_outer_bindings: Vec<u32>,
});

/// Optional arm guard carried by `CallableMatchArmV1` (V79+; decodes as `None` on `< V79`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableMatchGuardFieldV1(pub Option<CallableMatchGuardV1>);

impl Wire for CallableMatchGuardFieldV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v79_world {
            if self.0.is_some() {
                return Err(invalid("match arm guard requires semantic world schema V79"));
            }
            return Ok(());
        }
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        let guard = if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) {
            Option::<CallableMatchGuardV1>::read(input)?
        } else {
            None
        };
        Ok(Self(guard))
    }
}

/// Optional `checked_dynamic_boundary` flag on `CallablePatternSiteResolutionV1` (V79+).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CallableDynamicBoundaryFlagV1(pub bool);

impl Wire for CallableDynamicBoundaryFlagV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v79_world {
            if self.0 {
                return Err(invalid("checked_dynamic_boundary requires semantic world schema V79"));
            }
            return Ok(());
        }
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        let flag = if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) {
            bool::read(input)?
        } else {
            false
        };
        Ok(Self(flag))
    }
}

tagged!(CallableRestPlanV1 {
    0 => Discard,
    1 => Capture { remainder_type: TypeKnowledgeV1, pattern: Box<CallablePatternV1> },
});

tagged!(CallableMapPatternKeyV2 {
    0 => Symbol { value: Box<str> },
    1 => String { value: Box<str> },
    2 => Int { value: WireBigIntV1 },
    3 => Bool { value: bool },
});

record!(CallableMapEntryV2 {
    key: CallableMapPatternKeyV2,
    child: CallablePatternV1,
});

tagged!(CallableMapPatternModeV1 {
    0 => ExactEmpty,
    1 => AnyMap,
    2 => RequiredSubset,
});

record!(CallableOrAlternativeV1 {
    pattern: CallablePatternV1,
    usefulness: CallablePatternUsefulnessV1,
});

record!(CallableTuplePositionalEntryV2 {
    index: u32,
    component_index: Option<u32>,
    child: CallablePatternV1,
});

record!(CallableTupleLabeledEntryV2 {
    labeled_index: u32,
    label: Box<str>,
    component_index: Option<u32>,
    child: CallablePatternV1,
});

record!(CallableRecordFieldV2 {
    key: FieldKeyV1,
    field_type: TypeKnowledgeV1,
    child: CallablePatternV1,
});

tagged!(CallableMatchTestClassificationV1 {
    0 => AlwaysTrue,
    1 => AlwaysFalse,
    2 => RuntimeDependent,
    3 => Blocked,
});

record!(CallableMatchTestResolutionV1 {
    expression: u32,
    range: SpanV1,
    subject_expression: Option<u32>,
    subject: TypeKnowledgeV1,
    negated: bool,
    pattern: CallablePatternV1,
    classification: CallableMatchTestClassificationV1,
    blocked: Option<CallableBlockReasonV1>,
    positive_refinement: Option<ArtifactTypeId>,
    negative_refinement: Option<ArtifactTypeId>,
});

/// Dedicated V79 trailing table of `x matches P` / `x not matches P` resolutions (R10).
/// Decodes as empty on `< V79`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CallableMatchTestTableV1(pub Vec<CallableMatchTestResolutionV1>);

impl Wire for CallableMatchTestTableV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        if out.legacy_pre_v79_world {
            if !self.0.is_empty() {
                return Err(invalid("match_test_resolutions require semantic world schema V79"));
            }
            return Ok(());
        }
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        let rows = if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) {
            Vec::<CallableMatchTestResolutionV1>::read(input)?
        } else {
            Vec::new()
        };
        Ok(Self(rows))
    }
}

#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallablePatternV1 {
    Wildcard,
    Char {
        value: u32,
    },
    Binding {
        binding: u32,
        name: Box<str>,
        knowledge: TypeKnowledgeV1,
    },
    TypeTest {
        binding: u32,
        name: Box<str>,
        knowledge: TypeKnowledgeV1,
        subject_type: ArtifactTypeId,
        target_type: ArtifactTypeId,
        classification: Result<CallableTypeTestClassificationV1, CallableBlockReasonV1>,
    },
    Variant {
        owner: Option<StableDeclarationRef>,
        family: Option<AssociatedFamilyIdentityV1>,
        owner_candidates: Vec<StableDeclarationRef>,
        selector: CallableVariantSelectorV1,
        candidates: Vec<CallableVariantCandidateV1>,
        blocked: Option<CallableBlockReasonV1>,
    },
    Or {
        alternatives: Vec<CallablePatternV1>,
    },
    /// Legacy positional-only tuple node. Its wire layout remains unchanged.
    Tuple {
        elements: Vec<CallablePatternV1>,
    },
    List {
        prefix: Vec<CallablePatternV1>,
        rest: Option<Box<CallablePatternV1>>,
    },
    Record {
        fields: Vec<CallableRecordPatternV1>,
    },
    Map {
        entries: Vec<CallableMapPatternV1>,
    },
    /// Coordinate-preserving tuple node, introduced in semantic-world V10.
    TupleCoordinates {
        entries: Vec<CallableTuplePatternEntryV1>,
    },
    Product {
        owner: StableDeclarationRef,
        ty: ArtifactTypeId,
        fields: Vec<CallableProductFieldV1>,
        blocked: Option<CallableBlockReasonV1>,
    },
    /// V79 normalized boolean literal pattern (`tag 12`).
    Bool {
        value: bool,
    },
    /// V79 normalized arbitrary-precision integer literal pattern (`tag 13`).
    Int {
        value: WireBigIntV1,
    },
    /// V79 normalized string literal pattern (`tag 14`).
    String {
        value: Box<str>,
    },
    /// V79 normalized symbol literal pattern (`tag 15`).
    Symbol {
        value: Box<str>,
    },
    /// V79 singleton unit `()` literal pattern (`tag 16`).
    Unit,
    /// V79 discrete integer range pattern (`tag 17`).
    IntRange {
        lower: Option<WireBigIntV1>,
        upper: Option<WireBigIntV1>,
        inclusive_upper: bool,
    },
    /// V79 Unicode scalar range pattern (`tag 18`).
    CharRange {
        min_scalar: u32,
        max_scalar: u32,
    },
    /// V79 exact `Selector` pattern (`tag 19`).
    ExactSelector {
        selector: ExactSelectorV1,
    },
    /// V79 wildcard/named/subscript `SelectorPattern` (`tag 20`).
    SelectorPattern {
        pattern: SelectorPatternSpecV2,
    },
    /// V79 general recursive positive type-test pattern `P is T` (`tag 21`).
    GeneralTypeTest {
        inner: Box<CallablePatternV1>,
        subject_type: Option<ArtifactTypeId>,
        target_type: Option<ArtifactTypeId>,
        target_carrier_expr: Option<u32>,
        narrowed_subject: TypeKnowledgeV1,
        classification: Result<CallableTypeTestClassificationV1, CallableBlockReasonV1>,
    },
    /// V79 two-lane ordered Tuple pattern (`tag 22`).
    TupleV2 {
        positionals: Vec<CallableTuplePositionalEntryV2>,
        pos_rest: Option<CallableRestPlanV1>,
        labeled: Vec<CallableTupleLabeledEntryV2>,
        lab_rest: Option<CallableRestPlanV1>,
        complete_rest: Option<CallableRestPlanV1>,
    },
    /// V79 unordered Record pattern with full `FieldKey` (`tag 23`).
    RecordV2 {
        fields: Vec<CallableRecordFieldV2>,
        rest: Option<CallableRestPlanV1>,
    },
    /// V79 canonical recognized Sequence pattern (`tag 24`).
    Sequence {
        owners: u8,
        prefix: Vec<CallablePatternV1>,
        rest: Option<CallableRestPlanV1>,
    },
    /// V79 canonical persistent Map pattern (`tag 25`).
    MapV2 {
        mode: CallableMapPatternModeV1,
        entries: Vec<CallableMapEntryV2>,
    },
    /// V79 usefulness-preserving OR pattern (`tag 26`).
    OrV2 {
        alternatives: Vec<CallableOrAlternativeV1>,
    },
}
impl Wire for CallablePatternV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Wildcard => out.write_u8(0),
            Self::Char { value } => {
                out.write_u8(1);
                value.write(out)?;
            }
            Self::Binding { binding, name, knowledge } => {
                out.write_u8(2);
                binding.write(out)?;
                name.write(out)?;
                knowledge.write(out)?;
            }
            Self::Variant {
                owner,
                family,
                owner_candidates,
                selector,
                candidates,
                blocked,
            } => {
                out.write_u8(3);
                owner.write(out)?;
                family.write(out)?;
                owner_candidates.write(out)?;
                selector.write(out)?;
                candidates.write(out)?;
                blocked.write(out)?;
            }
            Self::Or { alternatives } => {
                out.write_u8(4);
                alternatives.write(out)?;
            }
            Self::Tuple { elements } => {
                out.write_u8(5);
                elements.write(out)?;
            }
            Self::List { prefix, rest } => {
                out.write_u8(6);
                prefix.write(out)?;
                rest.write(out)?;
            }
            Self::Record { fields } => {
                out.write_u8(7);
                fields.write(out)?;
            }
            Self::Map { entries } => {
                out.write_u8(8);
                entries.write(out)?;
            }
            Self::TupleCoordinates { entries } => {
                out.write_u8(9);
                entries.write(out)?;
            }
            Self::Product { owner, ty, fields, blocked } => {
                out.write_u8(10);
                owner.write(out)?;
                ty.write(out)?;
                fields.write(out)?;
                blocked.write(out)?;
            }
            Self::TypeTest {
                binding,
                name,
                knowledge,
                subject_type,
                target_type,
                classification,
            } => {
                out.write_u8(11);
                binding.write(out)?;
                name.write(out)?;
                knowledge.write(out)?;
                subject_type.write(out)?;
                target_type.write(out)?;
                // V35 originally encoded blocked evidence as a false sentinel plus
                // a reason. Keep that byte layout, not that semantic representation.
                match classification {
                    Ok(checked) => {
                        checked.write(out)?;
                        Option::<CallableBlockReasonV1>::None.write(out)?;
                    }
                    Err(reason) => {
                        CallableTypeTestClassificationV1::ProvenFalse.write(out)?;
                        out.write_u8(1);
                        reason.write(out)?;
                    }
                }
            }
            Self::Bool { value } => {
                out.write_u8(12);
                value.write(out)?;
            }
            Self::Int { value } => {
                out.write_u8(13);
                value.write(out)?;
            }
            Self::String { value } => {
                out.write_u8(14);
                value.write(out)?;
            }
            Self::Symbol { value } => {
                out.write_u8(15);
                value.write(out)?;
            }
            Self::Unit => out.write_u8(16),
            Self::IntRange { lower, upper, inclusive_upper } => {
                out.write_u8(17);
                lower.write(out)?;
                upper.write(out)?;
                inclusive_upper.write(out)?;
            }
            Self::CharRange { min_scalar, max_scalar } => {
                out.write_u8(18);
                min_scalar.write(out)?;
                max_scalar.write(out)?;
            }
            Self::ExactSelector { selector } => {
                out.write_u8(19);
                selector.write(out)?;
            }
            Self::SelectorPattern { pattern } => {
                out.write_u8(20);
                pattern.write(out)?;
            }
            Self::GeneralTypeTest {
                inner,
                subject_type,
                target_type,
                target_carrier_expr,
                narrowed_subject,
                classification,
            } => {
                out.write_u8(21);
                inner.write(out)?;
                subject_type.write(out)?;
                target_type.write(out)?;
                target_carrier_expr.write(out)?;
                narrowed_subject.write(out)?;
                match classification {
                    Ok(checked) => {
                        checked.write(out)?;
                        Option::<CallableBlockReasonV1>::None.write(out)?;
                    }
                    Err(reason) => {
                        CallableTypeTestClassificationV1::ProvenFalse.write(out)?;
                        out.write_u8(1);
                        reason.write(out)?;
                    }
                }
            }
            Self::TupleV2 {
                positionals,
                pos_rest,
                labeled,
                lab_rest,
                complete_rest,
            } => {
                out.write_u8(22);
                positionals.write(out)?;
                pos_rest.write(out)?;
                labeled.write(out)?;
                lab_rest.write(out)?;
                complete_rest.write(out)?;
            }
            Self::RecordV2 { fields, rest } => {
                out.write_u8(23);
                fields.write(out)?;
                rest.write(out)?;
            }
            Self::Sequence { owners, prefix, rest } => {
                out.write_u8(24);
                owners.write(out)?;
                prefix.write(out)?;
                rest.write(out)?;
            }
            Self::MapV2 { mode, entries } => {
                out.write_u8(25);
                mode.write(out)?;
                entries.write(out)?;
            }
            Self::OrV2 { alternatives } => {
                out.write_u8(26);
                alternatives.write(out)?;
            }
        }
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(match input.reader.read_u8()? {
                0 => Self::Wildcard,
                1 => Self::Char { value: u32::read(input)? },
                2 => Self::Binding {
                    binding: u32::read(input)?,
                    name: Box::<str>::read(input)?,
                    knowledge: TypeKnowledgeV1::read(input)?,
                },
                3 => Self::Variant {
                    owner: Option::<StableDeclarationRef>::read(input)?,
                    family: Option::<AssociatedFamilyIdentityV1>::read(input)?,
                    owner_candidates: Vec::<StableDeclarationRef>::read(input)?,
                    selector: CallableVariantSelectorV1::read(input)?,
                    candidates: Vec::<CallableVariantCandidateV1>::read(input)?,
                    blocked: Option::<CallableBlockReasonV1>::read(input)?,
                },
                4 => Self::Or {
                    alternatives: Vec::<CallablePatternV1>::read(input)?,
                },
                5 => Self::Tuple {
                    elements: Vec::<CallablePatternV1>::read(input)?,
                },
                6 => Self::List {
                    prefix: Vec::<CallablePatternV1>::read(input)?,
                    rest: Option::<Box<CallablePatternV1>>::read(input)?,
                },
                7 => Self::Record {
                    fields: Vec::<CallableRecordPatternV1>::read(input)?,
                },
                8 => Self::Map {
                    entries: Vec::<CallableMapPatternV1>::read(input)?,
                },
                9 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V10) => Self::TupleCoordinates {
                    entries: Vec::<CallableTuplePatternEntryV1>::read(input)?,
                },
                10 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V33) => Self::Product {
                    owner: StableDeclarationRef::read(input)?,
                    ty: ArtifactTypeId::read(input)?,
                    fields: Vec::<CallableProductFieldV1>::read(input)?,
                    blocked: Option::<CallableBlockReasonV1>::read(input)?,
                },
                11 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V35) => Self::TypeTest {
                    binding: u32::read(input)?,
                    name: Box::<str>::read(input)?,
                    knowledge: TypeKnowledgeV1::read(input)?,
                    subject_type: ArtifactTypeId::read(input)?,
                    target_type: ArtifactTypeId::read(input)?,
                    classification: {
                        let checked = CallableTypeTestClassificationV1::read(input)?;
                        match Option::<CallableBlockReasonV1>::read(input)? {
                            None => Ok(checked),
                            Some(reason) if checked == CallableTypeTestClassificationV1::ProvenFalse => Err(reason),
                            Some(_) => return Err(crate::CodecError::CorruptedData("blocked type pattern also carries checked membership".into()).into()),
                        }
                    },
                },
                12 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::Bool { value: bool::read(input)? },
                13 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::Int {
                    value: WireBigIntV1::read(input)?,
                },
                14 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::String {
                    value: Box::<str>::read(input)?,
                },
                15 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::Symbol {
                    value: Box::<str>::read(input)?,
                },
                16 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::Unit,
                17 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::IntRange {
                    lower: Option::<WireBigIntV1>::read(input)?,
                    upper: Option::<WireBigIntV1>::read(input)?,
                    inclusive_upper: bool::read(input)?,
                },
                18 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::CharRange {
                    min_scalar: u32::read(input)?,
                    max_scalar: u32::read(input)?,
                },
                19 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::ExactSelector {
                    selector: ExactSelectorV1::read(input)?,
                },
                20 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::SelectorPattern {
                    pattern: SelectorPatternSpecV2::read(input)?,
                },
                21 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::GeneralTypeTest {
                    inner: Box::<CallablePatternV1>::read(input)?,
                    subject_type: Option::<ArtifactTypeId>::read(input)?,
                    target_type: Option::<ArtifactTypeId>::read(input)?,
                    target_carrier_expr: Option::<u32>::read(input)?,
                    narrowed_subject: TypeKnowledgeV1::read(input)?,
                    classification: {
                        let checked = CallableTypeTestClassificationV1::read(input)?;
                        match Option::<CallableBlockReasonV1>::read(input)? {
                            None => Ok(checked),
                            Some(reason) if checked == CallableTypeTestClassificationV1::ProvenFalse => Err(reason),
                            Some(_) => {
                                return Err(crate::CodecError::CorruptedData("blocked general type pattern also carries checked membership".into()).into());
                            }
                        }
                    },
                },
                22 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::TupleV2 {
                    positionals: Vec::<CallableTuplePositionalEntryV2>::read(input)?,
                    pos_rest: Option::<CallableRestPlanV1>::read(input)?,
                    labeled: Vec::<CallableTupleLabeledEntryV2>::read(input)?,
                    lab_rest: Option::<CallableRestPlanV1>::read(input)?,
                    complete_rest: Option::<CallableRestPlanV1>::read(input)?,
                },
                23 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::RecordV2 {
                    fields: Vec::<CallableRecordFieldV2>::read(input)?,
                    rest: Option::<CallableRestPlanV1>::read(input)?,
                },
                24 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::Sequence {
                    owners: u8::read(input)?,
                    prefix: Vec::<CallablePatternV1>::read(input)?,
                    rest: Option::<CallableRestPlanV1>::read(input)?,
                },
                25 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::MapV2 {
                    mode: CallableMapPatternModeV1::read(input)?,
                    entries: Vec::<CallableMapEntryV2>::read(input)?,
                },
                26 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V79) => Self::OrV2 {
                    alternatives: Vec::<CallableOrAlternativeV1>::read(input)?,
                },
                _ => return Err(crate::CodecError::CorruptedData("invalid CallablePatternV1 tag for semantic-world schema".into()).into()),
            })
        })
    }
}
tagged!(CallableTuplePatternCoordinateV1 {
    0 => Positional { index: u32 },
    1 => Labeled { label: Box<str> },
});
record!(CallableTuplePatternEntryV1 {
    coordinate: CallableTuplePatternCoordinateV1,
    component_index: Option<u32>,
    child: Box<CallablePatternV1>
});
record!(CallableVariantCandidateV1 { variant: StableVariantRef, exact_case: ArtifactTypeId, fields: Vec<CallableFieldPatternV1>, proof: CallableBranchProofV1, case_instantiation: Option<CallableCaseInstantiationV1> });
tagged!(CallableProductCoordinateV1 {
    0 => Positional { index: u32 },
    1 => Labeled { label: Box<str> },
    2 => Key { label: Box<str> },
});
record!(CallableProductFieldV1 {
    component: u32,
    coordinate: CallableProductCoordinateV1,
    ty: ArtifactTypeId,
    child: Box<CallablePatternV1>
});
record!(CallableFieldPatternV1 { variant: StableVariantRef, field: u32, field_type: TypeKnowledgeV1, local_type: Option<CallableLocalTypeV1>, child: Box<CallablePatternV1> });
record!(CallableRecordPatternV1 { label: Box<str>, child: Box<CallablePatternV1> });
tagged!(CallableMapPatternKeyV1 {
    0 => Symbol { value: Box<str> }, 1 => String { value: Box<str> }, 2 => Int { digits: Box<str>, radix: u32 },
});
record!(CallableMapPatternV1 { key: CallableMapPatternKeyV1, child: Box<CallablePatternV1> });
record!(CallablePatternBindingV1 { binding: u32, name: Box<str>, knowledge: TypeKnowledgeV1, local_type: Option<CallableLocalTypeV1>, source: SpanV1 });
tagged!(CallablePatternUsefulnessV1 { 0 => Useful, 1 => Redundant, 2 => Impossible });
tagged!(CallablePatternSpaceV1 {
    0 => Empty, 1 => Char { value: u32 }, 2 => Blocked { reason: CallableBlockReasonV1 }, 3 => Opaque { ty: ArtifactTypeId },
    4 => Union { members: Vec<CallablePatternSpaceV1> },
    5 => Variant { variant: StableVariantRef, exact_case: ArtifactTypeId, fields: Vec<CallablePatternSpaceV1> },
    6 => Tuple { elements: Vec<CallablePatternSpaceV1> }, 7 => List,
});
tagged!(CallableCoverageWitnessV1 {
    0 => Char { value: u32 }, 1 => Variant { variant: StableVariantRef, exact_case: ArtifactTypeId, fields: Vec<CallableCoverageWitnessV1> },
    2 => Tuple { elements: Vec<CallableCoverageWitnessV1> }, 3 => List { elements: Vec<CallableCoverageWitnessV1> },
    4 => Opaque { ty: ArtifactTypeId }, 5 => Wildcard,
});
tagged!(CallableExhaustivenessV1 { 0 => Proven, 1 => Missing { witnesses: Vec<CallableCoverageWitnessV1> }, 2 => Blocked { reason: CallableBlockReasonV1 } });
record!(CallableMatchArmV1 { arm_index: u32, pattern: CallablePatternV1, reachable_space: CallablePatternSpaceV1, residual_after: CallablePatternSpaceV1,
    bindings: Vec<CallablePatternBindingV1>, proof: CallableBranchProofV1, usefulness: CallablePatternUsefulnessV1, branch_result: TypeKnowledgeV1,
    guard: CallableMatchGuardFieldV1 });

/// Optional exact expression identity for the value evaluated before a match.
/// Older semantic worlds omit this trailing field and therefore cannot provide
/// portable case-provenance authority.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CallableMatchScrutineeExpressionV1(pub Option<u32>);

impl Wire for CallableMatchScrutineeExpressionV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.0.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        let expression = if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V49) {
            Option::<u32>::read(input)?
        } else {
            None
        };
        Ok(Self(expression))
    }
}

record!(CallableMatchResolutionV1 {
    expression: u32,
    scrutinee: TypeKnowledgeV1,
    initial_space: CallablePatternSpaceV1,
    arms: Vec<CallableMatchArmV1>,
    result: TypeKnowledgeV1,
    exhaustiveness: CallableExhaustivenessV1,
    scrutinee_expression: CallableMatchScrutineeExpressionV1
});
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CallablePatternSiteKindV1 {
    IfLet,
    WhileLet,
    ForLane,
    Declaration,
}
impl Wire for CallablePatternSiteKindV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(match self {
            Self::IfLet => 0,
            Self::WhileLet => 1,
            Self::ForLane => 2,
            Self::Declaration => 3,
        });
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        Ok(match input.reader.read_u8()? {
            0 => Self::IfLet,
            1 => Self::WhileLet,
            2 => Self::ForLane,
            3 if input.semantic_world_schema.is_some_and(|schema| schema >= super::SEMANTIC_WORLD_SCHEMA_V34) => Self::Declaration,
            _ => return Err(crate::CodecError::CorruptedData("invalid callable pattern site kind for semantic-world schema".into()).into()),
        })
    }
}
record!(CallablePatternSiteResolutionV1 { ordinal: u32, kind: CallablePatternSiteKindV1, range: SpanV1, subject: TypeKnowledgeV1, pattern: CallablePatternV1, bindings: Vec<CallablePatternBindingV1>, usefulness: CallablePatternUsefulnessV1, checked_dynamic_boundary: CallableDynamicBoundaryFlagV1 });

impl CallableAnalysisRecordV1 {
    /// Checks local proof closure without allocating scratch or materializing owners.
    pub fn validate_proof_graph(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        validate_proofs(None, CallableAnalysisValidationView::from(self).into(), limits).map(|_| ())
    }

    /// Also checks canonical type, kind, parameter, variant, and field owners.
    pub fn validate_proof_authority(
        &self,
        type_graph: &TypeGraphV1,
        structural_contracts: &StructuralPrimaryContractsV1,
        limits: &ValidationLimits,
    ) -> Result<(), ArtifactError> {
        validate_proofs(
            Some(ProofWorld {
                type_graph,
                structural: StructuralValidationAuthority::V1(structural_contracts),
                trait_surfaces: None,
            }),
            CallableAnalysisValidationView::from(self).into(),
            limits,
        )
        .map(|_| ())
    }
}

impl CallableAnalysisRecordV2 {
    /// Checks local proof closure without allocating scratch or materializing owners.
    pub fn validate_proof_graph(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        validate_proofs(None, CallableAnalysisValidationView::from(self).into(), limits).map(|_| ())
    }
}

#[derive(Clone, Copy)]
struct CallableAnalysisProofView<'a> {
    callable: &'a StableCallableRef,
    local_proof_graph: Option<&'a CallableProofGraphV1>,
    match_resolutions: &'a [CallableMatchResolutionV1],
    case_trait_dispatches: &'a [CallableCaseTraitDispatchV1],
    pattern_site_resolutions: &'a [CallablePatternSiteResolutionV1],
    expressions: &'a [CallableExpressionRowV1],
    bindings: &'a [CallableBindingRowV1],
}

impl<'a> From<CallableAnalysisValidationView<'a>> for CallableAnalysisProofView<'a> {
    fn from(record: CallableAnalysisValidationView<'a>) -> Self {
        Self {
            callable: record.callable,
            local_proof_graph: record.local_proof_graph,
            match_resolutions: record.match_resolutions,
            case_trait_dispatches: record.case_trait_dispatches,
            pattern_site_resolutions: record.pattern_site_resolutions,
            expressions: record.expressions,
            bindings: record.bindings,
        }
    }
}

#[derive(Clone, Copy)]
struct ProofWorld<'a> {
    type_graph: &'a TypeGraphV1,
    structural: StructuralValidationAuthority<'a>,
    trait_surfaces: Option<&'a [TraitSurfaceRecordV1]>,
}

impl ProofWorld<'_> {
    fn validate_denotation_type(&self, ty: ArtifactTypeId) -> Result<(), ArtifactError> {
        if ty.0 as usize >= self.type_graph.types.len() {
            return Err(invalid("callable proof canonical type is absent"));
        }
        Ok(())
    }
}

fn collect_case_candidates<'a>(pattern: &'a CallablePatternV1, variant: &StableVariantRef, candidates: &mut Vec<&'a CallableVariantCandidateV1>) {
    match pattern {
        CallablePatternV1::Variant { candidates: variants, .. } => {
            for candidate in variants {
                if &candidate.variant == variant && candidate.case_instantiation.is_some() {
                    candidates.push(candidate);
                }
                for field in &candidate.fields {
                    collect_case_candidates(&field.child, variant, candidates);
                }
            }
        }
        CallablePatternV1::Or { alternatives } | CallablePatternV1::Tuple { elements: alternatives } => {
            for child in alternatives {
                collect_case_candidates(child, variant, candidates);
            }
        }
        CallablePatternV1::List { prefix, rest } => {
            for child in prefix {
                collect_case_candidates(child, variant, candidates);
            }
            if let Some(rest) = rest {
                collect_case_candidates(rest, variant, candidates);
            }
        }
        CallablePatternV1::Record { fields } => {
            for field in fields {
                collect_case_candidates(&field.child, variant, candidates);
            }
        }
        CallablePatternV1::Map { entries } => {
            for entry in entries {
                collect_case_candidates(&entry.child, variant, candidates);
            }
        }
        CallablePatternV1::TupleCoordinates { entries } => {
            for entry in entries {
                collect_case_candidates(&entry.child, variant, candidates);
            }
        }
        CallablePatternV1::Product { fields, .. } => {
            for field in fields {
                collect_case_candidates(&field.child, variant, candidates);
            }
        }
        CallablePatternV1::GeneralTypeTest { inner, .. } => {
            collect_case_candidates(inner, variant, candidates);
        }
        CallablePatternV1::TupleV2 {
            positionals,
            pos_rest,
            labeled,
            lab_rest,
            complete_rest,
        } => {
            for entry in positionals {
                collect_case_candidates(&entry.child, variant, candidates);
            }
            for entry in labeled {
                collect_case_candidates(&entry.child, variant, candidates);
            }
            for rest in [pos_rest, lab_rest, complete_rest].into_iter().flatten() {
                if let CallableRestPlanV1::Capture { pattern, .. } = rest {
                    collect_case_candidates(pattern, variant, candidates);
                }
            }
        }
        CallablePatternV1::RecordV2 { fields, rest } => {
            for field in fields {
                collect_case_candidates(&field.child, variant, candidates);
            }
            if let Some(CallableRestPlanV1::Capture { pattern, .. }) = rest {
                collect_case_candidates(pattern, variant, candidates);
            }
        }
        CallablePatternV1::Sequence { prefix, rest, .. } => {
            for child in prefix {
                collect_case_candidates(child, variant, candidates);
            }
            if let Some(CallableRestPlanV1::Capture { pattern, .. }) = rest {
                collect_case_candidates(pattern, variant, candidates);
            }
        }
        CallablePatternV1::MapV2 { entries, .. } => {
            for entry in entries {
                collect_case_candidates(&entry.child, variant, candidates);
            }
        }
        CallablePatternV1::OrV2 { alternatives } => {
            for alt in alternatives {
                collect_case_candidates(&alt.pattern, variant, candidates);
            }
        }
        CallablePatternV1::Wildcard
        | CallablePatternV1::Char { .. }
        | CallablePatternV1::Bool { .. }
        | CallablePatternV1::Int { .. }
        | CallablePatternV1::String { .. }
        | CallablePatternV1::Symbol { .. }
        | CallablePatternV1::Unit
        | CallablePatternV1::IntRange { .. }
        | CallablePatternV1::CharRange { .. }
        | CallablePatternV1::ExactSelector { .. }
        | CallablePatternV1::SelectorPattern { .. }
        | CallablePatternV1::Binding { .. }
        | CallablePatternV1::TypeTest { .. } => {}
    }
}

fn universe_declaration(path: &[&str], name: &str) -> StableDeclarationRef {
    StableDeclarationRef {
        module: StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: telos_common::identity::BUILTIN_UNIVERSE.namespace.into(),
                version: telos_common::identity::BUILTIN_UNIVERSE.version.into(),
            },
            path: path.iter().map(|part| (*part).into()).collect::<Vec<_>>().into_boxed_slice(),
        },
        path: vec![name.into()].into_boxed_slice(),
    }
}

fn self_type_is_owner(proof_world: &ProofWorld<'_>, term: &crate::semantic::aggregates::TypeTermV1, owner: &StableDeclarationRef) -> bool {
    use crate::semantic::aggregates::TypeTermV1;
    use crate::semantic::type_store::{SelfRoleV1, TypeV1};

    let self_type = match term {
        TypeTermV1::SelfType { term } => Some(term),
        TypeTermV1::Canonical { ty } => proof_world.type_graph.types.get(ty.0 as usize).and_then(|entry| match &entry.form {
            TypeV1::SelfType { self_type } => Some(self_type),
            _ => None,
        }),
    };
    self_type.is_some_and(|self_type| self_type.owner == *owner && self_type.side == StableDispatchSide::Instance && self_type.role == SelfRoleV1::InstanceType)
}

fn canonical_nominal_declaration<'a>(proof_world: &ProofWorld<'a>, ty: ArtifactTypeId) -> Option<&'a StableDeclarationRef> {
    use crate::semantic::type_store::TypeV1;

    match &proof_world.type_graph.types.get(ty.0 as usize)?.form {
        TypeV1::Nominal { declaration } => Some(declaration),
        _ => None,
    }
}

fn validate_case_trait_requirement_profile(
    proof_world: &ProofWorld<'_>,
    certificate: &CallableCaseTraitDispatchV1,
    member: &TraitSurfaceMemberV1,
    operation: &CallableExpressionRowV1,
) -> Result<(), ArtifactError> {
    use crate::semantic::aggregates::{DeclaredTypeStateV1, TypeTermV1};
    use crate::semantic::type_store::TypeV1;

    if certificate.requirement.side != 0 || member.signature.generics.is_some() || member.signature.parameters.len() != 1 {
        return Err(invalid(
            "case-trait requirement is outside the supported instance-side nongeneric binary profile",
        ));
    }
    let equality_trait = universe_declaration(&["traits"], "Eq");
    if certificate.operator == CaseTraitOperatorV1::Equal
        && (certificate.trait_declaration != equality_trait || certificate.requirement.owner != equality_trait)
    {
        return Err(invalid("case equality certificate must name the canonical universe Eq requirement"));
    }
    let argument_term = match &member.signature.parameters[0].declared_type.state {
        DeclaredTypeStateV1::Known { term } => term,
        _ => return Err(invalid("case-trait requirement argument has no closed contract")),
    };
    let argument_matches_profile = if certificate.operator == CaseTraitOperatorV1::Equal {
        let any = universe_declaration(&["any"], "Any");
        matches!(argument_term, TypeTermV1::Canonical { ty } if proof_world
            .type_graph
            .types
            .get(ty.0 as usize)
            .is_some_and(|entry| matches!(&entry.form, TypeV1::Any))
            || canonical_nominal_declaration(proof_world, *ty) == Some(&any))
    } else {
        self_type_is_owner(proof_world, argument_term, &certificate.requirement.owner)
    };
    if !argument_matches_profile {
        return Err(invalid("case-trait requirement argument does not match its supported trait contract"));
    }
    let return_type = match &member.signature.declared_return.state {
        DeclaredTypeStateV1::Known {
            term: TypeTermV1::Canonical { ty },
        } => *ty,
        _ => return Err(invalid("case-trait requirement return type is not a closed nominal result")),
    };
    if !matches!(&operation.knowledge, TypeKnowledgeV1::Known { ty, .. } if *ty == return_type) {
        return Err(invalid("case-trait operation result disagrees with its requirement contract"));
    }
    let expected_selector = match certificate.operator {
        CaseTraitOperatorV1::LessThan => "<(_)",
        CaseTraitOperatorV1::LessThanOrEqual => "<=(_)",
        CaseTraitOperatorV1::GreaterThan => ">(_)",
        CaseTraitOperatorV1::GreaterThanOrEqual => ">=(_)",
        CaseTraitOperatorV1::Compare => "<=>(_)",
        CaseTraitOperatorV1::Equal => "==(_)",
    };
    if certificate.requirement.selector.as_ref() != expected_selector {
        return Err(invalid("case-trait requirement selector disagrees with its checked operator"));
    }
    let (result_path, result_name) = match certificate.requirement.selector.as_ref() {
        "<(_)" | "<=(_)" | ">(_)" | ">=(_)" | "==(_)" => (&["bool"][..], "Bool"),
        "<=>(_)" => (&["ordering"][..], "Ordering"),
        _ => return Err(invalid("case-trait requirement selector is not a supported operator")),
    };
    let expected_return = universe_declaration(result_path, result_name);
    if canonical_nominal_declaration(proof_world, return_type) != Some(&expected_return) {
        return Err(invalid("case-trait requirement return type disagrees with its checked operator"));
    }
    Ok(())
}

fn derive_case_trait_slot(
    proof_world: &ProofWorld<'_>,
    variant: &StableVariantRef,
    parameter: ArtifactTypeParameterId,
    trait_declaration: &StableDeclarationRef,
    requirement: &CallableRequirementIdentityV1,
) -> Result<Option<u16>, ArtifactError> {
    use crate::semantic::type_store::TypeV1;

    let parameter_type_index = proof_world
        .type_graph
        .types
        .iter()
        .position(|ty| matches!(&ty.form, TypeV1::Parameter { parameter: owner } if *owner == parameter))
        .ok_or_else(|| invalid("constructor parameter has no portable type form"))?;
    let parameter_type = ArtifactTypeId(u32::try_from(parameter_type_index).map_err(|_| invalid("constructor parameter type id exceeds portable range"))?);
    let owner_signature = proof_world
        .structural
        .enum_contracts()
        .iter()
        .find(|owner| owner.owner == variant.owner)
        .and_then(|owner| owner.generic_signature.as_ref());
    let variant_contract = proof_world
        .structural
        .variant_contracts()
        .iter()
        .find(|candidate| &candidate.variant == variant)
        .ok_or_else(|| invalid("case-trait variant has no structural contract"))?;
    let constructor_signature = variant_contract
        .constructor
        .as_ref()
        .and_then(|constructor| constructor.generic_signature.as_ref())
        .ok_or_else(|| invalid("case-trait variant has no constructor generic signature"))?;

    let keys = match portable_generic_evidence_layout(
        owner_signature.into_iter().chain(std::iter::once(constructor_signature)),
        proof_world.trait_surfaces,
        Some(proof_world.structural),
    )? {
        Some(keys) => keys,
        None => return Ok(None),
    };
    keys.iter()
        .position(|(subject, trait_ref, slot_requirement)| {
            matches!(subject, crate::semantic::aggregates::TypeTermV1::Canonical { ty } if *ty == parameter_type)
                && &trait_ref.declaration == trait_declaration
                && trait_ref.arguments.is_empty()
                && slot_requirement == requirement
        })
        .ok_or_else(|| invalid("case-trait requirement is absent from the portable evidence layout"))
        .and_then(|slot| {
            u16::try_from(slot)
                .map(Some)
                .map_err(|_| invalid("case-trait evidence slot exceeds u16 capacity"))
        })
}

type PortableEvidenceKey = (
    crate::semantic::aggregates::TypeTermV1,
    crate::semantic::aggregates::TraitRefV1,
    CallableRequirementIdentityV1,
);

fn portable_generic_evidence_layout<'a>(
    signatures: impl IntoIterator<Item = &'a GenericSignatureV1>,
    surfaces: Option<&[TraitSurfaceRecordV1]>,
    structural: Option<StructuralValidationAuthority<'_>>,
) -> Result<Option<Vec<PortableEvidenceKey>>, ArtifactError> {
    use crate::semantic::aggregates::GenericConstraintV1;

    let mut keys = Vec::new();
    for signature in signatures {
        for constraint in &signature.constraints {
            let GenericConstraintV1::Conforms { subject, trait_ref } = constraint else {
                continue;
            };
            let surface_index = surfaces.and_then(|surfaces| surfaces.binary_search_by(|surface| surface.declaration.cmp(&trait_ref.declaration)).ok());
            let Some(surface_index) = surface_index else {
                if structural.is_some_and(|authority| authority.is_upstream(&trait_ref.declaration)) {
                    // An upstream trait surface is not published in a package's
                    // local world; defer slot-index derivation to composed import
                    // and executable admission where prefix surfaces are loaded.
                    return Ok(None);
                }
                continue;
            };
            let surface = &surfaces.expect("surface index came from this table")[surface_index];
            for member in &surface.members {
                let key = (subject.clone(), trait_ref.clone(), member.requirement.clone());
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
    }
    Ok(Some(keys))
}

/// Exposes the validator's layout construction to cross-crate parity tests.
#[cfg(feature = "test-support")]
pub fn case_evidence_layout_for_test<'a>(
    signatures: impl IntoIterator<Item = &'a GenericSignatureV1>,
    surfaces: &[TraitSurfaceRecordV1],
) -> Vec<(
    crate::semantic::aggregates::TypeTermV1,
    crate::semantic::aggregates::TraitRefV1,
    CallableRequirementIdentityV1,
)> {
    portable_generic_evidence_layout(signatures, Some(surfaces), None)
        .expect("local test surfaces")
        .unwrap_or_default()
}

fn validate_case_trait_dispatch(
    proof_world: Option<ProofWorld<'_>>,
    record: CallableAnalysisProofView<'_>,
    certificate: &CallableCaseTraitDispatchV1,
    _limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    let mut matching = record
        .match_resolutions
        .iter()
        .filter(|resolution| resolution.expression == certificate.match_expression);
    let resolution = matching
        .next()
        .ok_or_else(|| invalid("case-trait certificate has no matching proof-graph match"))?;
    if matching.next().is_some() {
        return Err(invalid("case-trait certificate match identity is ambiguous"));
    }
    let mut arms = resolution.arms.iter().filter(|arm| arm.arm_index == certificate.arm_index);
    let arm = arms.next().ok_or_else(|| invalid("case-trait certificate references an absent match arm"))?;
    if arms.next().is_some() {
        return Err(invalid("case-trait certificate arm identity is ambiguous"));
    }
    let mut candidates = Vec::new();
    collect_case_candidates(&arm.pattern, &certificate.variant, &mut candidates);
    let [candidate] = candidates.as_slice() else {
        return Err(invalid("case-trait certificate does not resolve to one exact variant candidate"));
    };
    let case = candidate
        .case_instantiation
        .as_ref()
        .ok_or_else(|| invalid("case-trait certificate has no persisted case instantiation"))?;
    if case.variant != certificate.variant {
        return Err(invalid("case-trait certificate variant disagrees with its case instantiation"));
    }
    let mut bindings = case
        .local_rigids
        .iter()
        .filter(|binding| binding.parameter == certificate.constructor_parameter);
    let binding = bindings
        .next()
        .ok_or_else(|| invalid("case-trait constructor parameter has no case-rigid binding"))?;
    if bindings.next().is_some() {
        return Err(invalid("case-trait constructor parameter has duplicate case-rigid bindings"));
    }
    let graph = record
        .local_proof_graph
        .ok_or_else(|| invalid("case-trait certificate has no local proof graph"))?;
    let rigid = graph
        .rigids
        .get(binding.rigid as usize)
        .ok_or_else(|| invalid("case-trait certificate rigid is absent from the proof graph"))?;
    if rigid.scope != case.scope
        || !matches!(&rigid.origin, CallableRigidOriginV1::VariantParameter { variant, parameter }
            if variant == &certificate.variant && parameter == &certificate.constructor_parameter)
    {
        return Err(invalid("case-trait constructor parameter does not originate the exact case rigid"));
    }

    let Some(proof_world) = proof_world else {
        return Ok(());
    };
    let variant_contract = proof_world
        .structural
        .variant_contracts()
        .iter()
        .find(|variant| variant.variant == certificate.variant);
    let Some(variant_contract) = variant_contract else {
        if proof_world.structural.is_upstream(&certificate.variant.owner) {
            return Ok(());
        }
        return Err(invalid("case-trait variant is absent from structural authority"));
    };
    let constructor_signature = variant_contract
        .constructor
        .as_ref()
        .and_then(|constructor| constructor.generic_signature.as_ref())
        .ok_or_else(|| invalid("case-trait constructor parameter is not generic"))?;
    if !constructor_signature.parameters.contains(&certificate.constructor_parameter) {
        return Err(invalid("case-trait constructor parameter is not owned by the exact variant constructor"));
    }
    let conformance_count = case
        .constraints
        .iter()
        .filter(|constraint| {
            matches!(constraint,
            CallableLocalConstraintV1::Conforms {
                subject: CallableLocalTypeV1::Rigid { rigid: subject },
                declaration,
                arguments,
            } if *subject == binding.rigid && declaration == &certificate.trait_declaration && arguments.is_empty())
        })
        .count();
    if conformance_count != 1 {
        return Err(invalid("case-trait rigid does not carry exactly one matching local conformance"));
    }
    let surfaces = proof_world
        .trait_surfaces
        .ok_or_else(|| invalid("case-trait validation has no trait surfaces"))?;
    let Some(surface) = surfaces
        .binary_search_by(|surface| surface.declaration.cmp(&certificate.trait_declaration))
        .ok()
        .map(|index| &surfaces[index])
    else {
        // A package may open a case constrained by an upstream trait (such as
        // Universe's Eq or PartialOrd). Composed semantic import and executable
        // admission verify the surface and evidence slot against the prefix.
        if proof_world.structural.is_upstream(&certificate.trait_declaration) {
            return Ok(());
        }
        return Err(invalid("case-trait declaration has no portable trait surface"));
    };
    if !trait_surface_reaches_owner(surface, &certificate.requirement.owner) {
        return Err(invalid("case-trait requirement is not reachable through its selected trait surface"));
    }
    let member = find_trait_surface_member(surface, &certificate.requirement)
        .ok_or_else(|| invalid("case-trait requirement is absent from its canonical trait surface"))?;
    let operation = record
        .expressions
        .get(certificate.expression as usize)
        .ok_or_else(|| invalid("case-trait operation expression is absent"))?;
    validate_case_trait_requirement_profile(&proof_world, certificate, member, operation)?;
    if let Some(expected_slot) = derive_case_trait_slot(
        &proof_world,
        &certificate.variant,
        certificate.constructor_parameter,
        &certificate.trait_declaration,
        &certificate.requirement,
    )? && certificate.slot != expected_slot
    {
        return Err(invalid("case-trait evidence slot disagrees with the portable generic evidence layout"));
    }
    Ok(())
}

/// No scratch allocation: all references are into one record's local graph.
pub(super) fn validate_callable_proofs(
    world: Option<&SemanticWorldValidationView<'_>>,
    record: CallableAnalysisValidationView<'_>,
    limits: &ValidationLimits,
) -> Result<usize, ArtifactError> {
    validate_proofs(
        world.map(|world| ProofWorld {
            type_graph: world.type_graph,
            structural: world.structural,
            trait_surfaces: Some(world.trait_surfaces),
        }),
        record.into(),
        limits,
    )
}

#[derive(Clone, Copy)]
struct ProofGraphView<'a> {
    scopes: &'a [CallableProofScopeV1],
    rigids: &'a [CallableRigidV1],
}

impl<'a> From<&'a CallableProofGraphV1> for ProofGraphView<'a> {
    fn from(graph: &'a CallableProofGraphV1) -> Self {
        Self {
            scopes: &graph.scopes,
            rigids: &graph.rigids,
        }
    }
}

impl<'a> From<&'a StaticDefinitionProofGraphV1> for ProofGraphView<'a> {
    fn from(graph: &'a StaticDefinitionProofGraphV1) -> Self {
        Self {
            scopes: &graph.scopes,
            rigids: &graph.rigids,
        }
    }
}

fn validate_proof_graph_entries(check: &mut ProofValidator<'_>, graph: ProofGraphView<'_>) -> Result<(), ArtifactError> {
    for (index, scope) in graph.scopes.iter().enumerate() {
        check.row(0)?;
        if scope.parent.is_some_and(|parent| parent as usize >= index) {
            return Err(invalid("callable proof scope parent is absent, cyclic, or noncanonical"));
        }
    }
    for rigid in graph.rigids {
        check.row(0)?;
        check.scope(rigid.scope)?;
        if let Some(world) = check.world {
            if rigid.kind.0 as usize >= world.type_graph.kinds.len() {
                return Err(invalid("callable proof rigid kind is absent"));
            }
            if let CallableRigidOriginV1::VariantParameter { variant, parameter } = &rigid.origin {
                check.variant(variant)?;
                let parameter = check.parameter(*parameter)?;
                if let Some(parameter) = parameter {
                    let local_variant = world.structural.variant_contracts().iter().find(|row| &row.variant == variant);
                    let constructor_owns_parameter = match local_variant {
                        Some(row) => row
                            .constructor
                            .as_ref()
                            .and_then(|constructor| constructor.generic_signature.as_ref())
                            .is_some_and(|signature| {
                                signature.parameters.contains(match &rigid.origin {
                                    CallableRigidOriginV1::VariantParameter { parameter, .. } => parameter,
                                    _ => unreachable!(),
                                })
                            }),
                        None => world.structural.is_upstream(&variant.owner),
                    };
                    if parameter.kind != rigid.kind || !constructor_owns_parameter {
                        return Err(invalid("callable proof rigid origin is not a parameter of its variant constructor"));
                    }
                }
            }
        }
    }
    Ok(())
}

fn mark_wire_pattern_bindings(pattern: &CallablePatternV1, seen: &mut [bool]) {
    match pattern {
        CallablePatternV1::Wildcard
        | CallablePatternV1::Char { .. }
        | CallablePatternV1::Bool { .. }
        | CallablePatternV1::Int { .. }
        | CallablePatternV1::String { .. }
        | CallablePatternV1::Symbol { .. }
        | CallablePatternV1::Unit
        | CallablePatternV1::IntRange { .. }
        | CallablePatternV1::CharRange { .. }
        | CallablePatternV1::ExactSelector { .. }
        | CallablePatternV1::SelectorPattern { .. } => {}
        CallablePatternV1::Binding { binding, .. } | CallablePatternV1::TypeTest { binding, .. } => {
            if let Some(slot) = seen.get_mut(*binding as usize) {
                *slot = true;
            }
        }
        CallablePatternV1::Variant { candidates, .. } => {
            for candidate in candidates {
                for field in &candidate.fields {
                    mark_wire_pattern_bindings(&field.child, seen);
                }
            }
        }
        CallablePatternV1::Or { alternatives } | CallablePatternV1::Tuple { elements: alternatives } => {
            for child in alternatives {
                mark_wire_pattern_bindings(child, seen);
            }
        }
        CallablePatternV1::List { prefix, rest } => {
            for child in prefix {
                mark_wire_pattern_bindings(child, seen);
            }
            if let Some(rest) = rest {
                mark_wire_pattern_bindings(rest, seen);
            }
        }
        CallablePatternV1::Record { fields } => {
            for field in fields {
                mark_wire_pattern_bindings(&field.child, seen);
            }
        }
        CallablePatternV1::Map { entries } => {
            for entry in entries {
                mark_wire_pattern_bindings(&entry.child, seen);
            }
        }
        CallablePatternV1::TupleCoordinates { entries } => {
            for entry in entries {
                mark_wire_pattern_bindings(&entry.child, seen);
            }
        }
        CallablePatternV1::Product { fields, .. } => {
            for field in fields {
                mark_wire_pattern_bindings(&field.child, seen);
            }
        }
        CallablePatternV1::GeneralTypeTest { inner, .. } => {
            mark_wire_pattern_bindings(inner, seen);
        }
        CallablePatternV1::TupleV2 {
            positionals,
            pos_rest,
            labeled,
            lab_rest,
            complete_rest,
        } => {
            for entry in positionals {
                mark_wire_pattern_bindings(&entry.child, seen);
            }
            for entry in labeled {
                mark_wire_pattern_bindings(&entry.child, seen);
            }
            for rest in [pos_rest, lab_rest, complete_rest].into_iter().flatten() {
                if let CallableRestPlanV1::Capture { pattern, .. } = rest {
                    mark_wire_pattern_bindings(pattern, seen);
                }
            }
        }
        CallablePatternV1::RecordV2 { fields, rest } => {
            for field in fields {
                mark_wire_pattern_bindings(&field.child, seen);
            }
            if let Some(CallableRestPlanV1::Capture { pattern, .. }) = rest {
                mark_wire_pattern_bindings(pattern, seen);
            }
        }
        CallablePatternV1::Sequence { prefix, rest, .. } => {
            for child in prefix {
                mark_wire_pattern_bindings(child, seen);
            }
            if let Some(CallableRestPlanV1::Capture { pattern, .. }) = rest {
                mark_wire_pattern_bindings(pattern, seen);
            }
        }
        CallablePatternV1::MapV2 { entries, .. } => {
            for entry in entries {
                mark_wire_pattern_bindings(&entry.child, seen);
            }
        }
        CallablePatternV1::OrV2 { alternatives } => {
            for alt in alternatives {
                mark_wire_pattern_bindings(&alt.pattern, seen);
            }
        }
    }
}

pub(super) fn validate_static_definition_patterns(
    world: &SemanticWorldValidationView<'_>,
    definition: &StaticDefinitionRecordV1,
    limits: &ValidationLimits,
    allocations: &mut AllocationBudget,
) -> Result<(), ArtifactError> {
    let program = &definition.canonical_program;
    let table = &program.pattern_table;
    if table.patterns.len() > limits.max_semantic_entries_per_family {
        return Err(invalid("canonical static program pattern table exceeds limits"));
    }
    let proof_world = ProofWorld {
        type_graph: world.type_graph,
        structural: world.structural,
        trait_surfaces: Some(world.trait_surfaces),
    };
    let graph_view = table.local_proof_graph.as_ref().map(ProofGraphView::from);
    if let Some(graph) = &table.local_proof_graph {
        if graph.owner != definition.id {
            return Err(invalid("static definition proof graph belongs to another declaration"));
        }
        let mut graph_check = ProofValidator {
            world: Some(proof_world),
            local_proof_graph: graph_view,
            binding_limit: 0,
            allow_runtime_carrier: false,
            limits,
            rows: 0,
        };
        validate_proof_graph_entries(&mut graph_check, graph.into())?;
    }
    let mut rows = 0usize;
    for row in &table.patterns {
        if row.bindings.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("canonical static pattern binding table exceeds limits"));
        }
        let mut slots = allocations.vector::<u32>(row.bindings.len()).map_err(ArtifactError::Allocation)?;
        for (index, binding) in row.bindings.iter().enumerate() {
            if usize::try_from(binding.binding).ok() != Some(index) {
                return Err(invalid("canonical static pattern binding ordinals are not dense and ordered"));
            }
            if binding.slot >= program.local_count {
                return Err(invalid("canonical static pattern binding slot exceeds local frame"));
            }
            slots.push(binding.slot);
        }
        slots.sort_unstable();
        if slots.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(invalid("canonical static pattern maps distinct bindings to the same local slot"));
        }
        let mut check = ProofValidator {
            world: Some(proof_world),
            local_proof_graph: graph_view,
            binding_limit: row.bindings.len(),
            allow_runtime_carrier: false,
            limits,
            rows,
        };
        check.pattern(&row.pattern, 0)?;
        rows = check.rows;
        let mut seen = allocations.vector::<bool>(row.bindings.len()).map_err(ArtifactError::Allocation)?;
        seen.resize(row.bindings.len(), false);
        mark_wire_pattern_bindings(&row.pattern, &mut seen);
        if seen.iter().any(|bound| !*bound) {
            return Err(invalid("canonical static pattern binding table contains an unreferenced binding"));
        }
    }
    Ok(())
}

fn validate_proofs(world: Option<ProofWorld<'_>>, record: CallableAnalysisProofView<'_>, limits: &ValidationLimits) -> Result<usize, ArtifactError> {
    let mut check = ProofValidator {
        world,
        local_proof_graph: record.local_proof_graph.map(ProofGraphView::from),
        binding_limit: record.bindings.len(),
        allow_runtime_carrier: true,
        limits,
        rows: 0,
    };
    if let Some(graph) = record.local_proof_graph {
        if &graph.owner != record.callable {
            return Err(invalid("callable proof graph belongs to another callable"));
        }
        validate_proof_graph_entries(&mut check, graph.into())?;
    }
    if record.match_resolutions.windows(2).any(|pair| pair[0].expression >= pair[1].expression) {
        return Err(invalid("callable match expressions are not canonical"));
    }
    for resolution in record.match_resolutions {
        check.row(0)?;
        if resolution.expression as usize >= record.expressions.len() {
            return Err(invalid("callable match references an absent expression"));
        }
        if resolution
            .scrutinee_expression
            .0
            .is_some_and(|expression| expression as usize >= record.expressions.len())
        {
            return Err(invalid("callable match references an absent scrutinee expression"));
        }
        check.knowledge(&resolution.scrutinee)?;
        check.space(&resolution.initial_space, 0)?;
        for (index, arm) in resolution.arms.iter().enumerate() {
            check.row(0)?;
            if arm.arm_index as usize != index {
                return Err(invalid("callable match arms are not dense and source ordered"));
            }
            check.pattern(&arm.pattern, 0)?;
            check.space(&arm.reachable_space, 0)?;
            check.space(&arm.residual_after, 0)?;
            check.bindings(&arm.bindings)?;
            check.proof(&arm.proof, None, 0)?;
            check.knowledge(&arm.branch_result)?;
        }
        check.knowledge(&resolution.result)?;
        match &resolution.exhaustiveness {
            CallableExhaustivenessV1::Proven => {}
            CallableExhaustivenessV1::Blocked { reason } => check.reason(reason)?,
            CallableExhaustivenessV1::Missing { witnesses } => {
                for witness in witnesses {
                    check.witness(witness, 0)?;
                }
            }
        }
    }
    for certificate in record.case_trait_dispatches {
        validate_case_trait_dispatch(world, record, certificate, limits)?;
    }
    for (index, site) in record.pattern_site_resolutions.iter().enumerate() {
        check.row(0)?;
        if site.ordinal as usize != index || site.range.start > site.range.end {
            return Err(invalid("callable pattern sites have invalid ordinals or ranges"));
        }
        let key = |site: &CallablePatternSiteResolutionV1| {
            (
                match site.kind {
                    CallablePatternSiteKindV1::IfLet => 0,
                    CallablePatternSiteKindV1::WhileLet => 1,
                    CallablePatternSiteKindV1::ForLane => 2,
                    CallablePatternSiteKindV1::Declaration => 3,
                },
                site.range.start,
                site.range.end,
            )
        };
        if index > 0 && key(&record.pattern_site_resolutions[index - 1]) >= key(site) {
            return Err(invalid("callable pattern site keys are not canonical"));
        }
        check.knowledge(&site.subject)?;
        check.pattern(&site.pattern, 0)?;
        check.bindings(&site.bindings)?;
        if site.kind == CallablePatternSiteKindV1::Declaration {
            validate_declaration_pattern_site(site)?;
        }
    }
    Ok(check.rows)
}

/// Declaration sites are not a general refutable-pattern execution lane.
/// Called only after ordinary recursive proof validation has enforced limits.
fn validate_declaration_pattern_site(site: &CallablePatternSiteResolutionV1) -> Result<(), ArtifactError> {
    let TypeKnowledgeV1::Known { ty, .. } = &site.subject else {
        return Err(invalid("declaration pattern has no established subject type"));
    };
    if site.usefulness != CallablePatternUsefulnessV1::Useful {
        return Err(invalid("declaration pattern lacks an irrefutable product root"));
    }
    if !matches!(&site.pattern, CallablePatternV1::Product { .. }) {
        // Unified irrefutable declaration patterns (MATCH001.C3: Or, Tuple,
        // Record, Variant, Sequence, Wildcard, Binding) are already validated
        // structurally by `ProofValidator::pattern`.
        return Ok(());
    }
    fn visit(pattern: &CallablePatternV1, expected: ArtifactTypeId, bindings: &[CallablePatternBindingV1], count: &mut usize) -> Result<(), ArtifactError> {
        match pattern {
            CallablePatternV1::Wildcard => Ok(()),
            CallablePatternV1::Binding { binding, name, knowledge } => {
                if !matches!(knowledge, TypeKnowledgeV1::Known { ty, .. } if *ty == expected)
                    || !bindings
                        .get(*count)
                        .is_some_and(|row| row.binding == *binding && row.name == *name && row.knowledge == *knowledge)
                {
                    return Err(invalid("declaration binding disagrees with product observation authority"));
                }
                *count += 1;
                Ok(())
            }
            CallablePatternV1::Product { ty, fields, blocked: None, .. } if *ty == expected => {
                for field in fields {
                    visit(&field.child, field.ty, bindings, count)?;
                }
                Ok(())
            }
            _ => Err(invalid("declaration pattern contains a refutable or blocked observation")),
        }
    }
    let mut count = 0;
    visit(&site.pattern, *ty, &site.bindings, &mut count)?;
    if count != site.bindings.len() {
        return Err(invalid("declaration site has unobserved bindings"));
    }
    Ok(())
}

struct ProofValidator<'a> {
    world: Option<ProofWorld<'a>>,
    local_proof_graph: Option<ProofGraphView<'a>>,
    binding_limit: usize,
    allow_runtime_carrier: bool,
    limits: &'a ValidationLimits,
    rows: usize,
}
impl ProofValidator<'_> {
    fn row(&mut self, depth: usize) -> Result<(), ArtifactError> {
        self.rows = self.rows.checked_add(1).ok_or_else(|| invalid("callable proof row overflow"))?;
        if depth > self.limits.max_recursion_depth || self.rows > self.limits.max_semantic_entries_per_family {
            return Err(invalid("callable proof nesting or row limit exceeded"));
        }
        Ok(())
    }
    fn text(&self, text: &str) -> Result<(), ArtifactError> {
        if text.len() > self.limits.max_string_bytes {
            Err(invalid("callable proof string limit exceeded"))
        } else {
            Ok(())
        }
    }
    fn ty(&self, ty: ArtifactTypeId) -> Result<(), ArtifactError> {
        self.world.map_or(Ok(()), |world| world.validate_denotation_type(ty))
    }
    fn parameter(&self, id: ArtifactTypeParameterId) -> Result<Option<&crate::semantic::type_store::ParameterV1>, ArtifactError> {
        self.world
            .map(|world| {
                world
                    .type_graph
                    .parameters
                    .get(id.0 as usize)
                    .ok_or_else(|| invalid("callable proof parameter is absent"))
            })
            .transpose()
    }
    fn variant(&self, variant: &StableVariantRef) -> Result<(), ArtifactError> {
        if self.world.is_some_and(|world| {
            !world.structural.is_upstream(&variant.owner) && !world.structural.variant_contracts().iter().any(|row| &row.variant == variant)
        }) {
            return Err(invalid("callable proof variant owner is absent"));
        }
        Ok(())
    }
    fn exact_case(&self, variant: &StableVariantRef, ty: ArtifactTypeId) -> Result<(), ArtifactError> {
        self.variant(variant)?;
        self.ty(ty)?;
        if let Some(world) = self.world {
            let matches = world.type_graph.types.get(ty.0 as usize).is_some_and(|entry| {
                matches!(&entry.form, crate::semantic::type_store::TypeV1::ExactCase { variant: id, .. }
                    if world.type_graph.variants.get(id.0 as usize) == Some(variant))
            });
            if !matches {
                return Err(invalid("callable pattern exact-case type belongs to another variant"));
            }
        }
        Ok(())
    }
    fn scope(&self, ordinal: u32) -> Result<(), ArtifactError> {
        if self.local_proof_graph.is_none_or(|graph| ordinal as usize >= graph.scopes.len()) {
            return Err(invalid("callable proof scope is absent"));
        }
        Ok(())
    }
    fn rigid(&self, ordinal: u32, scope: Option<u32>) -> Result<(), ArtifactError> {
        let graph = self.local_proof_graph.ok_or_else(|| invalid("callable proof rigid has no owning graph"))?;
        let rigid = graph.rigids.get(ordinal as usize).ok_or_else(|| invalid("callable proof rigid is absent"))?;
        if let Some(mut current) = scope {
            let mut visible = false;
            for _ in 0..graph.scopes.len() {
                if current == rigid.scope {
                    visible = true;
                    break;
                }
                let Some(parent) = graph.scopes.get(current as usize).and_then(|scope| scope.parent) else {
                    break;
                };
                current = parent;
            }
            if !visible {
                return Err(invalid("callable proof rigid is not visible from its scope"));
            }
        }
        Ok(())
    }
    fn reason(&self, reason: &CallableBlockReasonV1) -> Result<(), ArtifactError> {
        self.world
            .map_or(Ok(()), |world| validate_callable_block_reason(reason, world.type_graph, self.limits))
    }
    fn knowledge(&mut self, knowledge: &TypeKnowledgeV1) -> Result<(), ArtifactError> {
        if let TypeKnowledgeV1::Known { ty, provenance, .. } = knowledge {
            self.ty(*ty)?;
            for range in &provenance.ranges {
                self.row(0)?;
                if range.start > range.end {
                    return Err(invalid("callable pattern evidence range is inverted"));
                }
            }
            for text in &provenance.descriptions {
                self.row(0)?;
                self.text(text)?;
            }
        }
        if let TypeKnowledgeV1::Unknown {
            reason: UnknownReasonV1::UnresolvedName { name },
        } = knowledge
        {
            self.text(name)?;
        }
        Ok(())
    }
    fn local(&mut self, term: &CallableLocalTypeV1, scope: Option<u32>, depth: usize) -> Result<(), ArtifactError> {
        self.row(depth)?;
        match term {
            CallableLocalTypeV1::Canonical { ty } => self.ty(*ty)?,
            CallableLocalTypeV1::Rigid { rigid } => self.rigid(*rigid, scope)?,
            CallableLocalTypeV1::Applied { origin, arguments } => {
                self.local(origin, scope, depth + 1)?;
                for term in arguments {
                    self.local(term, scope, depth + 1)?;
                }
            }
            CallableLocalTypeV1::ExactCase { variant, enum_type } => {
                self.variant(variant)?;
                self.local(enum_type, scope, depth + 1)?;
            }
            CallableLocalTypeV1::Union { members } | CallableLocalTypeV1::Intersection { members } => {
                for term in members {
                    self.local(term, scope, depth + 1)?;
                }
            }
            CallableLocalTypeV1::Tuple { elements } => {
                for element in elements {
                    if let Some(label) = &element.label {
                        self.text(label)?;
                    }
                    self.local(&element.ty, scope, depth + 1)?;
                }
            }
            CallableLocalTypeV1::Record { fields } => {
                for field in fields {
                    match &field.key {
                        FieldKeyV1::Symbol { value } | FieldKeyV1::String { value } => self.text(value)?,
                        FieldKeyV1::Int { decimal } => {
                            self.text(decimal)?;
                            crate::semantic::static_value::validate_decimal(decimal)?;
                        }
                        FieldKeyV1::Bool { .. } => {}
                    }
                    self.local(&field.ty, scope, depth + 1)?;
                }
            }
            CallableLocalTypeV1::Callable { parameters, return_type } => {
                for parameter in parameters {
                    if parameter.rest > 12 {
                        return Err(invalid("callable local parameter rest mode is invalid"));
                    }
                    if let Some(label) = &parameter.label {
                        self.text(label)?;
                    }
                    self.local(&parameter.ty, scope, depth + 1)?;
                }
                self.local(return_type, scope, depth + 1)?;
            }
        }
        Ok(())
    }
    fn constraint(&mut self, constraint: &CallableLocalConstraintV1, scope: Option<u32>, depth: usize) -> Result<(), ArtifactError> {
        self.row(depth)?;
        let (left, right) = match constraint {
            CallableLocalConstraintV1::Subtype { lower, upper } => (lower, upper),
            CallableLocalConstraintV1::Equivalent { left, right } => (left, right),
            CallableLocalConstraintV1::Conforms {
                subject,
                declaration,
                arguments,
            } => {
                for component in declaration.path.iter().chain(declaration.module.path.iter()) {
                    self.text(component)?;
                }
                if let Some(world) = self.world
                    && let Some(surfaces) = world.trait_surfaces
                {
                    match surfaces.binary_search_by(|surface| surface.declaration.cmp(declaration)) {
                        Ok(index) => {
                            let signature = surfaces[index].generic_signature.as_ref();
                            if signature.map_or(0, |signature| signature.parameters.len()) != arguments.len() {
                                return Err(invalid("callable local conformance trait arity mismatch"));
                            }
                        }
                        Err(_) if !world.structural.is_upstream(declaration) => {
                            return Err(invalid("callable local conformance trait owner is absent"));
                        }
                        Err(_) => {}
                    }
                }
                self.local(subject, scope, depth + 1)?;
                for argument in arguments {
                    self.local(argument, scope, depth + 1)?;
                }
                return Ok(());
            }
        };
        self.local(left, scope, depth + 1)?;
        self.local(right, scope, depth + 1)
    }
    fn proof(&mut self, proof: &CallableBranchProofV1, scope: Option<u32>, depth: usize) -> Result<(), ArtifactError> {
        self.row(depth)?;
        if proof.bindings.windows(2).any(|pair| pair[0].parameter >= pair[1].parameter)
            || proof.local_bindings.windows(2).any(|pair| pair[0].parameter >= pair[1].parameter)
        {
            return Err(invalid("callable proof bindings are not canonical"));
        }
        for binding in &proof.bindings {
            self.row(depth)?;
            self.parameter(binding.parameter)?;
            self.ty(binding.ty)?;
        }
        for equality in &proof.equalities {
            self.row(depth)?;
            match equality {
                CallableProofConstraintV1::Equal { left, right } => {
                    self.ty(*left)?;
                    self.ty(*right)?;
                }
                CallableProofConstraintV1::Subtype { lower, upper } => {
                    self.ty(*lower)?;
                    self.ty(*upper)?;
                }
                CallableProofConstraintV1::HasMember { ty, selector } => {
                    self.ty(*ty)?;
                    validate_static_case_selector(selector, self.limits)?;
                }
            }
        }
        for binding in &proof.local_bindings {
            self.row(depth)?;
            self.parameter(binding.parameter)?;
            self.local(&binding.ty, scope, depth + 1)?;
        }
        for constraint in &proof.local_equalities {
            self.constraint(constraint, scope, depth + 1)?;
        }
        Ok(())
    }
    fn bindings(&mut self, bindings: &[CallablePatternBindingV1]) -> Result<(), ArtifactError> {
        for (index, binding) in bindings.iter().enumerate() {
            self.row(0)?;
            if binding.binding as usize >= self.binding_limit
                || bindings[..index].iter().any(|other| other.binding == binding.binding)
                || binding.source.start > binding.source.end
            {
                return Err(invalid("callable pattern binding is absent, duplicated, or has an inverted range"));
            }
            self.text(&binding.name)?;
            self.knowledge(&binding.knowledge)?;
            if let Some(term) = &binding.local_type {
                self.local(term, None, 0)?;
            }
        }
        Ok(())
    }
    fn pattern(&mut self, pattern: &CallablePatternV1, depth: usize) -> Result<(), ArtifactError> {
        self.row(depth)?;
        match pattern {
            CallablePatternV1::Wildcard => {}
            CallablePatternV1::Char { value } => {
                if char::from_u32(*value).is_none() {
                    return Err(invalid("callable pattern character is invalid"));
                }
            }
            CallablePatternV1::Binding { binding, name, knowledge } => {
                if *binding as usize >= self.binding_limit {
                    return Err(invalid("callable pattern binding references another owner"));
                }
                self.text(name)?;
                self.knowledge(knowledge)?;
            }
            CallablePatternV1::TypeTest {
                binding,
                name,
                knowledge,
                subject_type,
                target_type,
                classification,
            } => {
                if *binding as usize >= self.binding_limit {
                    return Err(invalid("callable type-pattern binding references another owner"));
                }
                self.text(name)?;
                self.knowledge(knowledge)?;
                self.ty(*subject_type)?;
                self.ty(*target_type)?;
                match classification {
                    Err(reason) => self.reason(reason)?,
                    Ok(CallableTypeTestClassificationV1::ProvenTrue | CallableTypeTestClassificationV1::ProvenFalse) => {}
                    Ok(CallableTypeTestClassificationV1::NominalAncestry { classes }) => {
                        if classes.is_empty() {
                            return Err(invalid("runtime type-pattern nominal ancestry is empty"));
                        }
                        if let Some(world) = self.world {
                            for class in classes {
                                if !world.structural.has_declaration_or_upstream(class) {
                                    return Err(invalid("runtime type-pattern class is absent"));
                                }
                            }
                        }
                    }
                    Ok(CallableTypeTestClassificationV1::Reified { target, .. }) => {
                        self.ty(*target)?;
                        if *target != *target_type {
                            return Err(invalid("reified type-pattern target disagrees with formed target"));
                        }
                    }
                    Ok(CallableTypeTestClassificationV1::Surface { classes, surfaces, .. }) => {
                        if surfaces.is_empty() {
                            return Err(invalid("runtime type-pattern surface classification is empty"));
                        }
                        if let Some(world) = self.world {
                            for class in classes {
                                if !world.structural.has_declaration_or_upstream(class) {
                                    return Err(invalid("runtime type-pattern surface class is absent"));
                                }
                            }
                        }
                        for surface in surfaces {
                            self.ty(*surface)?;
                        }
                    }
                    Ok(CallableTypeTestClassificationV1::RuntimeCarrier {
                        binding: target_binding,
                        carrier_type,
                        bound,
                        viewer,
                    }) => {
                        if !self.allow_runtime_carrier {
                            return Err(invalid("runtime carrier type pattern is not permitted in a static definition"));
                        }
                        if *target_binding as usize >= self.binding_limit {
                            return Err(invalid("runtime type-pattern carrier binding references another owner"));
                        }
                        self.ty(*carrier_type)?;
                        self.ty(*bound)?;
                        if *bound != *target_type {
                            return Err(invalid("runtime type-pattern carrier bound disagrees with target type"));
                        }
                        let _ = viewer;
                    }
                }
            }
            CallablePatternV1::Variant {
                owner,
                family,
                owner_candidates,
                selector,
                candidates,
                blocked,
            } => {
                if let Some(world) = self.world {
                    for owner in owner.iter().chain(owner_candidates) {
                        if !world.structural.has_declaration_or_upstream(owner) {
                            return Err(invalid("callable pattern declaration owner is absent"));
                        }
                    }
                }
                if family
                    .as_ref()
                    .is_some_and(|family| owner.as_ref() != Some(&family.owner) || !matches!(&family.selector, TypeMemberSelectorV1::Named { .. }))
                {
                    return Err(invalid("callable pattern family belongs to another declaration or has an invalid selector"));
                }
                for _ in owner_candidates {
                    self.row(depth)?;
                }
                match selector {
                    CallableVariantSelectorV1::Exact { selector } => validate_static_case_selector(selector, self.limits)?,
                    CallableVariantSelectorV1::Pattern { pattern } => {
                        validate_selector_base(&pattern.base, self.limits)?;
                        validate_selector_slots(&pattern.prefix, self.limits)?;
                        validate_selector_slots(&pattern.suffix, self.limits)?;
                    }
                    CallableVariantSelectorV1::WholeFamily => {}
                }
                if let Some(reason) = blocked {
                    self.reason(reason)?;
                }
                for (index, candidate) in candidates.iter().enumerate() {
                    self.row(depth)?;
                    if candidates[..index]
                        .iter()
                        .any(|other| other.variant == candidate.variant && other.exact_case == candidate.exact_case)
                    {
                        return Err(invalid("callable pattern variant candidate is duplicated"));
                    }
                    self.exact_case(&candidate.variant, candidate.exact_case)?;
                    if owner.as_ref().is_some_and(|owner| owner != &candidate.variant.owner) {
                        return Err(invalid("callable pattern candidate belongs to another owner"));
                    }
                    let scope = candidate.case_instantiation.as_ref().map(|case| case.scope);
                    if let Some(case) = &candidate.case_instantiation {
                        self.row(depth)?;
                        self.scope(case.scope)?;
                        if case.variant != candidate.variant || case.local_rigids.windows(2).any(|pair| pair[0].parameter >= pair[1].parameter) {
                            return Err(invalid("callable case instantiation owner or binder order is invalid"));
                        }
                        for binder in &case.local_rigids {
                            self.row(depth)?;
                            self.parameter(binder.parameter)?;
                            self.rigid(binder.rigid, Some(case.scope))?;
                            let rigid = &self.local_proof_graph.expect("scope validated").rigids[binder.rigid as usize];
                            if rigid.scope != case.scope
                                || !matches!(&rigid.origin, CallableRigidOriginV1::VariantParameter { variant, parameter } if variant == &case.variant && parameter == &binder.parameter)
                            {
                                return Err(invalid("callable case binder disagrees with its rigid definition"));
                            }
                        }
                        for payload in &case.payload_types {
                            self.local(payload, scope, depth + 1)?;
                        }
                        self.local(&case.result_type, scope, depth + 1)?;
                        for constraint in &case.constraints {
                            self.constraint(constraint, scope, depth + 1)?;
                        }
                    }
                    self.proof(&candidate.proof, scope, depth + 1)?;
                    for (index, field) in candidate.fields.iter().enumerate() {
                        self.row(depth)?;
                        if field.variant != candidate.variant || candidate.fields[..index].iter().any(|other| other.field == field.field) {
                            return Err(invalid("callable field pattern owner or ordinal is invalid"));
                        }
                        if let Some(world) = self.world {
                            if !world.structural.is_upstream(&field.variant.owner)
                                && !world
                                    .structural
                                    .variant_contracts()
                                    .iter()
                                    .any(|variant| variant.variant == field.variant && (field.field as usize) < variant.fields.len())
                            {
                                return Err(invalid("callable field pattern is absent from its variant"));
                            }
                        }
                        self.knowledge(&field.field_type)?;
                        if let Some(term) = &field.local_type {
                            self.local(term, scope, depth + 1)?;
                        }
                        self.pattern(&field.child, depth + 1)?;
                    }
                }
            }
            CallablePatternV1::Or { alternatives } | CallablePatternV1::Tuple { elements: alternatives } => {
                for pattern in alternatives {
                    self.pattern(pattern, depth + 1)?;
                }
            }
            CallablePatternV1::Product { owner, ty, fields, blocked } => {
                self.ty(*ty)?;
                if let Some(world) = self.world {
                    use crate::semantic::type_store::TypeV1;
                    let form = &world.type_graph.types[ty.0 as usize].form;
                    let origin = match form {
                        TypeV1::Applied { origin, .. } => {
                            &world
                                .type_graph
                                .types
                                .get(origin.0 as usize)
                                .ok_or_else(|| invalid("product pattern origin is absent"))?
                                .form
                        }
                        _ => form,
                    };
                    if !matches!(origin, TypeV1::Nominal { declaration } if declaration == owner) {
                        return Err(invalid("product pattern type does not name its owner"));
                    }
                    if let Some(info) = world.structural.data_contracts().iter().find(|info| &info.owner == owner) {
                        use crate::semantic::aggregates::{DataProductContributionV1, DataShapeV1};
                        if (info.static_data.is_some()
                            || info
                                .shape_contributions
                                .iter()
                                .any(|item| matches!(item, DataProductContributionV1::Expansion { .. })))
                            && blocked.is_none()
                        {
                            return Err(invalid("unsupported product pattern declaration"));
                        }
                        if blocked.is_none() && fields.len() > info.components.iter().filter(|field| !field.local_name.starts_with('_')).count() {
                            return Err(invalid("product pattern exceeds observable projection fields"));
                        }
                        for field in fields {
                            let component = info
                                .components
                                .get(field.component as usize)
                                .filter(|component| !component.local_name.starts_with('_'))
                                .ok_or_else(|| invalid("product pattern component is not observable"))?;
                            let coordinate_matches = match (&info.shape, &field.coordinate) {
                                (DataShapeV1::Tuple, CallableProductCoordinateV1::Positional { index }) => {
                                    component.external_label.is_none()
                                        && *index as usize
                                            == info.components[..field.component as usize]
                                                .iter()
                                                .filter(|c| c.external_label.is_none() && !c.local_name.starts_with('_'))
                                                .count()
                                }
                                (DataShapeV1::Tuple, CallableProductCoordinateV1::Labeled { label }) => {
                                    component.external_label.as_deref() == Some(label.as_ref())
                                }
                                (DataShapeV1::Record, CallableProductCoordinateV1::Key { label }) => {
                                    component.external_label.as_deref().unwrap_or(&component.local_name) == label.as_ref()
                                }
                                _ => false,
                            };
                            if !coordinate_matches {
                                return Err(invalid("product pattern coordinate does not identify its component"));
                            }
                        }
                    } else if !world.structural.is_upstream(owner) {
                        return Err(invalid("product pattern owner is absent"));
                    }
                }
                if let Some(reason) = blocked {
                    self.reason(reason)?;
                }
                for (index, field) in fields.iter().enumerate() {
                    self.row(depth)?;
                    if fields[..index]
                        .iter()
                        .any(|prior| prior.component == field.component || prior.coordinate == field.coordinate)
                    {
                        return Err(invalid("product pattern coordinate is duplicated"));
                    }
                    match &field.coordinate {
                        CallableProductCoordinateV1::Positional { .. } => {}
                        CallableProductCoordinateV1::Labeled { label } | CallableProductCoordinateV1::Key { label } => self.text(label)?,
                    }
                    self.ty(field.ty)?;
                    self.pattern(&field.child, depth + 1)?;
                }
            }
            CallablePatternV1::TupleCoordinates { entries } => {
                for (index, entry) in entries.iter().enumerate() {
                    self.row(depth)?;
                    if entries[..index]
                        .iter()
                        .any(|prior| prior.coordinate == entry.coordinate || entry.component_index.is_some() && prior.component_index == entry.component_index)
                    {
                        return Err(invalid("callable tuple pattern coordinate or component index is duplicated"));
                    }
                    match &entry.coordinate {
                        CallableTuplePatternCoordinateV1::Positional { index } => {
                            if entry.component_index.is_some_and(|component| component != *index) {
                                return Err(invalid("callable positional tuple component index disagrees with its coordinate"));
                            }
                        }
                        CallableTuplePatternCoordinateV1::Labeled { label } => {
                            self.text(label)?;
                            if label.is_empty() {
                                return Err(invalid("callable labeled tuple pattern has an empty label"));
                            }
                        }
                    }
                    if let Some(component) = entry.component_index
                        && component as usize >= self.limits.max_semantic_entries_per_family
                    {
                        return Err(invalid("callable tuple component index exceeds the semantic entry limit"));
                    }
                    self.pattern(&entry.child, depth + 1)?;
                }
            }
            CallablePatternV1::List { prefix, rest } => {
                for pattern in prefix {
                    self.pattern(pattern, depth + 1)?;
                }
                if let Some(pattern) = rest {
                    self.pattern(pattern, depth + 1)?;
                }
            }
            CallablePatternV1::Record { fields } => {
                for field in fields {
                    self.text(&field.label)?;
                    self.pattern(&field.child, depth + 1)?;
                }
            }
            CallablePatternV1::Map { entries } => {
                for entry in entries {
                    match &entry.key {
                        CallableMapPatternKeyV1::Symbol { value } | CallableMapPatternKeyV1::String { value } => self.text(value)?,
                        CallableMapPatternKeyV1::Int { digits, radix } => {
                            self.text(digits)?;
                            if !(2..=36).contains(radix) || digits.is_empty() {
                                return Err(invalid("callable map pattern integer is invalid"));
                            }
                        }
                    }
                    self.pattern(&entry.child, depth + 1)?;
                }
            }
            CallablePatternV1::Bool { .. } | CallablePatternV1::Unit => {}
            CallablePatternV1::Int { .. } | CallablePatternV1::IntRange { .. } => {}
            CallablePatternV1::String { value } | CallablePatternV1::Symbol { value } => {
                self.text(value)?;
            }
            CallablePatternV1::CharRange { min_scalar, max_scalar } => {
                if min_scalar > max_scalar || char::from_u32(*min_scalar).is_none() || char::from_u32(*max_scalar).is_none() {
                    return Err(invalid("callable char range pattern bounds are invalid"));
                }
            }
            CallablePatternV1::ExactSelector { .. } | CallablePatternV1::SelectorPattern { .. } => {}
            CallablePatternV1::GeneralTypeTest {
                inner,
                subject_type,
                target_type,
                narrowed_subject,
                ..
            } => {
                if let Some(ty) = subject_type {
                    self.ty(*ty)?;
                }
                if let Some(ty) = target_type {
                    self.ty(*ty)?;
                }
                self.knowledge(narrowed_subject)?;
                self.pattern(inner, depth + 1)?;
            }
            CallablePatternV1::TupleV2 {
                positionals,
                pos_rest,
                labeled,
                lab_rest,
                complete_rest,
            } => {
                for entry in positionals {
                    self.row(depth)?;
                    self.pattern(&entry.child, depth + 1)?;
                }
                for entry in labeled {
                    self.row(depth)?;
                    self.text(&entry.label)?;
                    self.pattern(&entry.child, depth + 1)?;
                }
                for rest in [pos_rest, lab_rest, complete_rest].into_iter().flatten() {
                    if let CallableRestPlanV1::Capture { remainder_type, pattern } = rest {
                        self.knowledge(remainder_type)?;
                        self.pattern(pattern, depth + 1)?;
                    }
                }
            }
            CallablePatternV1::RecordV2 { fields, rest } => {
                for field in fields {
                    self.row(depth)?;
                    self.knowledge(&field.field_type)?;
                    self.pattern(&field.child, depth + 1)?;
                }
                if let Some(CallableRestPlanV1::Capture { remainder_type, pattern }) = rest {
                    self.knowledge(remainder_type)?;
                    self.pattern(pattern, depth + 1)?;
                }
            }
            CallablePatternV1::Sequence { owners, prefix, rest } => {
                if !(*owners >= 1 && *owners <= 7) {
                    return Err(invalid("callable sequence pattern owner mask must be in 1..=7"));
                }
                for child in prefix {
                    self.pattern(child, depth + 1)?;
                }
                if let Some(CallableRestPlanV1::Capture { remainder_type, pattern }) = rest {
                    self.knowledge(remainder_type)?;
                    self.pattern(pattern, depth + 1)?;
                }
            }
            CallablePatternV1::MapV2 { entries, .. } => {
                for entry in entries {
                    self.row(depth)?;
                    if let CallableMapPatternKeyV2::Symbol { value } | CallableMapPatternKeyV2::String { value } = &entry.key {
                        self.text(value)?;
                    }
                    self.pattern(&entry.child, depth + 1)?;
                }
            }
            CallablePatternV1::OrV2 { alternatives } => {
                for alt in alternatives {
                    self.pattern(&alt.pattern, depth + 1)?;
                }
            }
        }
        Ok(())
    }
    fn space(&mut self, space: &CallablePatternSpaceV1, depth: usize) -> Result<(), ArtifactError> {
        self.row(depth)?;
        match space {
            CallablePatternSpaceV1::Empty | CallablePatternSpaceV1::List => {}
            CallablePatternSpaceV1::Char { value } => {
                if char::from_u32(*value).is_none() {
                    return Err(invalid("callable pattern-space character is invalid"));
                }
            }
            CallablePatternSpaceV1::Blocked { reason } => self.reason(reason)?,
            CallablePatternSpaceV1::Opaque { ty } => self.ty(*ty)?,
            CallablePatternSpaceV1::Union { members } | CallablePatternSpaceV1::Tuple { elements: members } => {
                for space in members {
                    self.space(space, depth + 1)?;
                }
            }
            CallablePatternSpaceV1::Variant { variant, exact_case, fields } => {
                self.exact_case(variant, *exact_case)?;
                for space in fields {
                    self.space(space, depth + 1)?;
                }
            }
        }
        Ok(())
    }
    fn witness(&mut self, witness: &CallableCoverageWitnessV1, depth: usize) -> Result<(), ArtifactError> {
        self.row(depth)?;
        match witness {
            CallableCoverageWitnessV1::Wildcard => {}
            CallableCoverageWitnessV1::Char { value } => {
                if char::from_u32(*value).is_none() {
                    return Err(invalid("callable coverage character is invalid"));
                }
            }
            CallableCoverageWitnessV1::Opaque { ty } => self.ty(*ty)?,
            CallableCoverageWitnessV1::Tuple { elements } | CallableCoverageWitnessV1::List { elements } => {
                for witness in elements {
                    self.witness(witness, depth + 1)?;
                }
            }
            CallableCoverageWitnessV1::Variant { variant, exact_case, fields } => {
                self.exact_case(variant, *exact_case)?;
                for witness in fields {
                    self.witness(witness, depth + 1)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn match_scrutinee_expression_is_gated_at_v49() {
        let expected = CallableMatchScrutineeExpressionV1(Some(42));
        let mut writer = BinaryWriter::new();
        expected.write(&mut writer).unwrap();
        let bytes = writer.into_vec();

        for (schema, expected_value) in [
            (super::super::SEMANTIC_WORLD_SCHEMA_V48, None::<u32>),
            (super::super::SEMANTIC_WORLD_SCHEMA_V49, Some(42u32)),
        ] {
            let mut budget = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut budget,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = CallableMatchScrutineeExpressionV1::read(&mut input).unwrap();
            assert_eq!(decoded.0, expected_value, "schema V{schema} scrutinee authority");
            if schema == super::super::SEMANTIC_WORLD_SCHEMA_V48 {
                assert!(input.reader.has_remaining(), "V48 must leave the V49-only field unread");
            } else {
                assert!(!input.reader.has_remaining());
            }
        }
    }

    #[test]
    fn declaration_pattern_site_tag_is_gated_at_v34() {
        let mut writer = BinaryWriter::new();
        CallablePatternSiteKindV1::Declaration.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for schema in [super::super::SEMANTIC_WORLD_SCHEMA_V33, super::super::SEMANTIC_WORLD_SCHEMA_V34] {
            let mut budget = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut budget,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = CallablePatternSiteKindV1::read(&mut input);
            if schema < super::super::SEMANTIC_WORLD_SCHEMA_V34 {
                assert!(decoded.is_err());
            } else {
                assert_eq!(decoded.unwrap(), CallablePatternSiteKindV1::Declaration);
            }
        }
    }

    #[test]
    fn type_test_pattern_tag_is_gated_at_v35() {
        let pattern = CallablePatternV1::TypeTest {
            binding: 0,
            name: "value".into(),
            knowledge: TypeKnowledgeV1::Known {
                ty: ArtifactTypeId(1),
                status: EvidenceStatusV1::Established,
                origin: EvidenceOriginV1::PatternDecomposition,
                provenance: EvidenceSetV1 {
                    ranges: Vec::new(),
                    descriptions: Vec::new(),
                },
            },
            subject_type: ArtifactTypeId(1),
            target_type: ArtifactTypeId(2),
            classification: Ok(CallableTypeTestClassificationV1::ProvenTrue),
        };
        let mut writer = BinaryWriter::new();
        pattern.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for schema in [super::super::SEMANTIC_WORLD_SCHEMA_V34, super::super::SEMANTIC_WORLD_SCHEMA_V35] {
            let mut budget = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut budget,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = CallablePatternV1::read(&mut input);
            if schema < super::super::SEMANTIC_WORLD_SCHEMA_V35 {
                assert!(decoded.is_err(), "schema V{schema} must reject type-test patterns");
            } else {
                assert_eq!(decoded.unwrap(), pattern);
                assert!(!input.reader.has_remaining());
            }
        }
    }

    #[test]
    fn blocked_type_test_pattern_round_trips_without_checked_membership() {
        let pattern = CallablePatternV1::TypeTest {
            binding: 0,
            name: "value".into(),
            knowledge: TypeKnowledgeV1::Known {
                ty: ArtifactTypeId(1),
                status: EvidenceStatusV1::Established,
                origin: EvidenceOriginV1::PatternDecomposition,
                provenance: EvidenceSetV1 {
                    ranges: Vec::new(),
                    descriptions: Vec::new(),
                },
            },
            subject_type: ArtifactTypeId(1),
            target_type: ArtifactTypeId(1),
            classification: Err(CallableBlockReasonV1::SuppressedDependency),
        };
        let mut writer = BinaryWriter::new();
        pattern.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        let mut budget = AllocationBudget::new(1 << 20);
        let mut input = Decode {
            reader: BinaryReader::new(&bytes),
            limits: ValidationLimits::default(),
            allocations: &mut budget,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(super::super::SEMANTIC_WORLD_SCHEMA_V35),
        };
        assert_eq!(CallablePatternV1::read(&mut input).unwrap(), pattern);
        assert!(!input.reader.has_remaining());

        // Reject an artifact that combines positive proof and blocked evidence.
        // Last three bytes: false tag, Some tag, SuppressedDependency tag.
        let mut malformed = bytes.clone();
        let classification_tag = malformed.len() - 3;
        assert_eq!(&malformed[classification_tag..], &[1, 1, 9]);
        malformed[classification_tag] = 0;
        let mut budget = AllocationBudget::new(1 << 20);
        let mut input = Decode {
            reader: BinaryReader::new(&malformed),
            limits: ValidationLimits::default(),
            allocations: &mut budget,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(super::super::SEMANTIC_WORLD_SCHEMA_V35),
        };
        assert!(CallablePatternV1::read(&mut input).is_err());
    }

    #[test]
    fn tuple_coordinate_pattern_accepts_every_supported_schema_since_v10() {
        let pattern = CallablePatternV1::TupleCoordinates {
            entries: vec![CallableTuplePatternEntryV1 {
                coordinate: CallableTuplePatternCoordinateV1::Labeled { label: "value".into() },
                component_index: Some(0),
                child: Box::new(CallablePatternV1::Wildcard),
            }],
        };
        let mut writer = BinaryWriter::new();
        pattern.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for schema in super::super::SEMANTIC_WORLD_SCHEMA_V8..=super::super::SEMANTIC_WORLD_SCHEMA_CURRENT {
            let mut budget = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut budget,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = CallablePatternV1::read(&mut input);
            if schema < super::super::SEMANTIC_WORLD_SCHEMA_V10 {
                assert!(decoded.is_err(), "schema V{schema} must reject coordinate patterns");
            } else {
                assert_eq!(decoded.unwrap(), pattern, "schema V{schema}");
                assert!(!input.reader.has_remaining());
            }
        }
    }

    #[test]
    fn structural_rest_role_local_proof_wire_requires_v54() {
        for rest in 4..=12 {
            let parameter = CallableLocalParameterV1 {
                label: None,
                ty: CallableLocalTypeV1::Canonical { ty: ArtifactTypeId(0) },
                rest,
            };
            let mut writer = BinaryWriter::new();
            parameter.write(&mut writer).unwrap();
            let bytes = writer.into_vec();
            for schema in [SEMANTIC_WORLD_SCHEMA_V53, SEMANTIC_WORLD_SCHEMA_V54] {
                let mut budget = AllocationBudget::new(1 << 20);
                let mut input = Decode {
                    reader: BinaryReader::new(&bytes),
                    limits: ValidationLimits::default(),
                    allocations: &mut budget,
                    items_left: 100,
                    depth: 0,
                    semantic_world_schema: Some(schema),
                };
                let result = CallableLocalParameterV1::read(&mut input);
                if schema == SEMANTIC_WORLD_SCHEMA_V53 {
                    assert!(result.is_err());
                } else {
                    assert_eq!(result.unwrap(), parameter);
                }
            }
        }
    }

    #[test]
    fn callable_proof_local_term_codec_preserves_nested_shapes_and_keys() {
        let leaf = CallableLocalTypeV1::Rigid { rigid: 2 };
        let term = CallableLocalTypeV1::Callable {
            parameters: vec![CallableLocalParameterV1 {
                label: Some("arg".into()),
                rest: 3,
                ty: CallableLocalTypeV1::Applied {
                    origin: Box::new(CallableLocalTypeV1::Canonical { ty: ArtifactTypeId(19) }),
                    arguments: vec![leaf.clone()],
                },
            }],
            return_type: Box::new(CallableLocalTypeV1::Tuple {
                elements: vec![CallableLocalTupleElementV1 {
                    label: None,
                    ty: CallableLocalTypeV1::Record {
                        fields: vec![
                            CallableLocalRecordFieldV1 {
                                key: FieldKeyV1::Symbol { value: "name".into() },
                                ty: leaf.clone(),
                            },
                            CallableLocalRecordFieldV1 {
                                key: FieldKeyV1::Int {
                                    decimal: "123456789012345678901234567890".into(),
                                },
                                ty: CallableLocalTypeV1::Union {
                                    members: vec![leaf, CallableLocalTypeV1::Canonical { ty: ArtifactTypeId(23) }],
                                },
                            },
                        ],
                    },
                }],
            }),
        };
        let mut writer = BinaryWriter::new();
        term.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        let mut budget = AllocationBudget::new(1 << 20);
        let mut decode = Decode {
            reader: BinaryReader::new(&bytes),
            limits: ValidationLimits::default(),
            allocations: &mut budget,
            items_left: 1000,
            depth: 0,
            semantic_world_schema: None,
        };
        let restored = CallableLocalTypeV1::read(&mut decode).unwrap();
        assert_eq!(restored, term);
        assert_eq!(decode.reader.remaining(), 0);
        let mut writer = BinaryWriter::new();
        restored.write(&mut writer).unwrap();
        assert_eq!(writer.into_vec(), bytes);
        let mut short = AllocationBudget::new(budget.requested() - 1);
        let mut decode = Decode {
            reader: BinaryReader::new(&bytes),
            limits: ValidationLimits::default(),
            allocations: &mut short,
            items_left: 1000,
            depth: 0,
            semantic_world_schema: None,
        };
        assert!(CallableLocalTypeV1::read(&mut decode).is_err());
    }

    #[test]
    fn callable_local_conformance_tag_is_gated_at_v46() {
        use telos_type_meta::identity::{StableModuleRef, StableProjectRef};

        let rigid = CallableLocalTypeV1::Rigid { rigid: 0 };
        let old = CallableLocalConstraintV1::Equivalent {
            left: rigid.clone(),
            right: rigid.clone(),
        };
        let new = CallableLocalConstraintV1::Conforms {
            subject: rigid.clone(),
            declaration: StableDeclarationRef {
                module: StableModuleRef {
                    project: StableProjectRef::Builtin {
                        namespace: "universe".into(),
                        version: "0.1.0".into(),
                    },
                    path: Box::new(["test".into()]),
                },
                path: Box::new(["Evidence".into()]),
            },
            arguments: vec![rigid],
        };
        for (constraint, introduces_tag) in [(old, false), (new, true)] {
            let mut writer = BinaryWriter::new();
            constraint.write(&mut writer).unwrap();
            let bytes = writer.into_vec();
            for schema in [SEMANTIC_WORLD_SCHEMA_V45, SEMANTIC_WORLD_SCHEMA_V46] {
                let mut budget = AllocationBudget::new(1 << 20);
                let mut input = Decode {
                    reader: BinaryReader::new(&bytes),
                    limits: ValidationLimits::default(),
                    allocations: &mut budget,
                    items_left: 100,
                    depth: 0,
                    semantic_world_schema: Some(schema),
                };
                let decoded = CallableLocalConstraintV1::read(&mut input);
                if introduces_tag && schema == SEMANTIC_WORLD_SCHEMA_V45 {
                    assert!(decoded.is_err());
                } else {
                    assert_eq!(decoded.unwrap(), constraint);
                    assert!(!input.reader.has_remaining());
                }
            }
        }
    }

    #[test]
    fn callable_local_intersection_tag_is_gated_at_v43() {
        let term = CallableLocalTypeV1::Intersection {
            members: vec![
                CallableLocalTypeV1::Rigid { rigid: 1 },
                CallableLocalTypeV1::Canonical { ty: ArtifactTypeId(2) },
            ],
        };
        let mut writer = BinaryWriter::new();
        term.write(&mut writer).unwrap();
        let bytes = writer.into_vec();

        for schema in [super::super::SEMANTIC_WORLD_SCHEMA_V42, super::super::SEMANTIC_WORLD_SCHEMA_V43] {
            let mut budget = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut budget,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = CallableLocalTypeV1::read(&mut input);
            if schema < super::super::SEMANTIC_WORLD_SCHEMA_V43 {
                assert!(decoded.is_err(), "schema V{schema} must reject local intersection");
            } else {
                assert_eq!(decoded.unwrap(), term);
                assert!(!input.reader.has_remaining());
            }
        }
    }

    #[test]
    fn runtime_carrier_type_test_tag_is_gated_at_v37_and_validated_in_patterns() {
        use telos_type_meta::identity::{StableModuleRef, StableProjectRef};

        let viewer = StableModuleRef {
            project: StableProjectRef::Builtin {
                namespace: "universe".into(),
                version: "0.1.0".into(),
            },
            path: Box::new(["test".into()]),
        };
        let carrier = CallableTypeTestClassificationV1::RuntimeCarrier {
            binding: 0,
            carrier_type: ArtifactTypeId(2),
            bound: ArtifactTypeId(1),
            viewer,
        };
        let mut writer = BinaryWriter::new();
        carrier.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for schema in [super::super::SEMANTIC_WORLD_SCHEMA_V36, super::super::SEMANTIC_WORLD_SCHEMA_V37] {
            let mut budget = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut budget,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = CallableTypeTestClassificationV1::read(&mut input);
            if schema < super::super::SEMANTIC_WORLD_SCHEMA_V37 {
                assert!(decoded.is_err(), "schema V{schema} must reject RuntimeCarrier classification");
            } else {
                assert_eq!(decoded.unwrap(), carrier);
                assert!(!input.reader.has_remaining());
            }
        }

        // RuntimeCarrier type patterns decode under V37 and retain their classification.
        let pattern = CallablePatternV1::TypeTest {
            binding: 0,
            name: "value".into(),
            knowledge: TypeKnowledgeV1::Known {
                ty: ArtifactTypeId(1),
                status: EvidenceStatusV1::Established,
                origin: EvidenceOriginV1::PatternDecomposition,
                provenance: EvidenceSetV1 {
                    ranges: Vec::new(),
                    descriptions: Vec::new(),
                },
            },
            subject_type: ArtifactTypeId(1),
            target_type: ArtifactTypeId(1),
            classification: Ok(carrier),
        };
        let mut writer = BinaryWriter::new();
        pattern.write(&mut writer).unwrap();
        let pattern_bytes = writer.into_vec();
        let mut budget = AllocationBudget::new(1 << 20);
        let mut input = Decode {
            reader: BinaryReader::new(&pattern_bytes),
            limits: ValidationLimits::default(),
            allocations: &mut budget,
            items_left: 100,
            depth: 0,
            semantic_world_schema: Some(super::super::SEMANTIC_WORLD_SCHEMA_V37),
        };
        let decoded_pattern = CallablePatternV1::read(&mut input).expect("wire decode succeeds under V37");
        assert!(matches!(
            decoded_pattern,
            CallablePatternV1::TypeTest {
                classification: Ok(CallableTypeTestClassificationV1::RuntimeCarrier { .. }),
                ..
            }
        ));
    }
}
