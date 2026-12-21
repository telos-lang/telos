//! Source-independent operational template DTOs for checked static definitions (`PERF003.C2.P7.T7.B`).

use crate::module_world::{Decode, Wire, invalid, record, tagged};
use crate::semantic::static_value::ArtifactStaticValueId;
use crate::semantic::type_store::{ArtifactKindId, ArtifactTypeId, TypeMemberSelectorV1};
use crate::{ArtifactError, BinaryWriter, ValidationLimits};
use telos_type_meta::identity::{StableCallableRef, StableDeclarationRef, StableModuleRef, StableProjectRef, StableVariantRef};

tagged!(ProofPredicateGoalV1 {
    0 => Equivalent { left: ArtifactTypeId, right: ArtifactTypeId },
    1 => Subtype { lower: ArtifactTypeId, upper: ArtifactTypeId },
    2 => Conforms { key: super::world::GenericConformanceKeyV1 },
});

// V40 adds compiler-owned proper-type comparisons. Keep the existing
// binary operand representation and reject the new tags in older schemas.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaticBinaryOpV1 {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    NotEq,
    Less,
    LessEq,
    Greater,
    GreaterEq,
    And,
    Or,
    Same,
    TypeSubtype,
    TypeEquivalent,
    TypeUnion,
    TypeIntersection,
    TypeFormEqual,
}

impl Wire for StaticBinaryOpV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(match self {
            Self::Add => 0,
            Self::Sub => 1,
            Self::Mul => 2,
            Self::Div => 3,
            Self::Mod => 4,
            Self::BitAnd => 5,
            Self::BitOr => 6,
            Self::BitXor => 7,
            Self::Shl => 8,
            Self::Shr => 9,
            Self::Eq => 10,
            Self::NotEq => 11,
            Self::Less => 12,
            Self::LessEq => 13,
            Self::Greater => 14,
            Self::GreaterEq => 15,
            Self::And => 16,
            Self::Or => 17,
            Self::Same => 18,
            Self::TypeSubtype => 19,
            Self::TypeEquivalent => 20,
            Self::TypeFormEqual => 21,
            Self::TypeIntersection => 22,
            Self::TypeUnion => 23,
        });
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Add),
            1 => Ok(Self::Sub),
            2 => Ok(Self::Mul),
            3 => Ok(Self::Div),
            4 => Ok(Self::Mod),
            5 => Ok(Self::BitAnd),
            6 => Ok(Self::BitOr),
            7 => Ok(Self::BitXor),
            8 => Ok(Self::Shl),
            9 => Ok(Self::Shr),
            10 => Ok(Self::Eq),
            11 => Ok(Self::NotEq),
            12 => Ok(Self::Less),
            13 => Ok(Self::LessEq),
            14 => Ok(Self::Greater),
            15 => Ok(Self::GreaterEq),
            16 => Ok(Self::And),
            17 => Ok(Self::Or),
            18 => Ok(Self::Same),
            19 if input
                .semantic_world_schema
                .is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V40) =>
            {
                Ok(Self::TypeSubtype)
            }
            20 if input
                .semantic_world_schema
                .is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V40) =>
            {
                Ok(Self::TypeEquivalent)
            }
            21 if input
                .semantic_world_schema
                .is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V41) =>
            {
                Ok(Self::TypeFormEqual)
            }
            22 if input
                .semantic_world_schema
                .is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V42) =>
            {
                Ok(Self::TypeIntersection)
            }
            23 if input
                .semantic_world_schema
                .is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V44) =>
            {
                Ok(Self::TypeUnion)
            }
            _ => Err(invalid("invalid or unsupported StaticBinaryOpV1 tag")),
        })
    }
}

// V41 adds compiler-owned first-class type-form hashing. Gate the new
// unary tag so an older semantic-world label cannot claim this authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaticUnaryOpV1 {
    Neg,
    Not,
    BitNot,
    TypeFormHash,
}

impl Wire for StaticUnaryOpV1 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(match self {
            Self::Neg => 0,
            Self::Not => 1,
            Self::BitNot => 2,
            Self::TypeFormHash => 3,
        });
        Ok(())
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| match input.reader.read_u8()? {
            0 => Ok(Self::Neg),
            1 => Ok(Self::Not),
            2 => Ok(Self::BitNot),
            3 if input
                .semantic_world_schema
                .is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V41) =>
            {
                Ok(Self::TypeFormHash)
            }
            _ => Err(invalid("invalid or unsupported StaticUnaryOpV1 tag")),
        })
    }
}

tagged!(OperationalTargetV1 {
    0 => Declaration { target: StableDeclarationRef },
    1 => DataConstructor { owner: StableDeclarationRef },
    2 => VariantConstructor { owner: StableDeclarationRef, selector: Box<str> },
});

// This op family is inline in SemanticWorldV4, so its new symbolic-goal tag is
// accepted in semantic-world schemas V10 and later.
macro_rules! operational_op_v1 {
    ($( $tag:literal => $variant:ident $( { $($field:ident: $ty:ty),* $(,)? } )? ),* $(,)?) => {
        #[allow(clippy::large_enum_variant)]
        #[derive(Clone, Debug, Eq, PartialEq)]
        pub enum OperationalOpV1 {
            $( $variant $( { $($field: $ty),* } )?, )*
            ProofPredicate { goal: ProofPredicateGoalV1, result_type: ArtifactTypeId },
        }

        impl Wire for OperationalOpV1 {
            fn collection_limit(limits: &ValidationLimits) -> usize {
                limits.max_semantic_entries_per_family
            }

            fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
                match self {
                    $(
                        Self::$variant $( { $($field),* } )? => {
                            out.write_u8($tag);
                            $( $( $field.write(out)?; )* )?
                        }
                    )*
                    Self::ProofPredicate { goal, result_type } => {
                        out.write_u8(24);
                        goal.write(out)?;
                        result_type.write(out)?;
                    }
                }
                Ok(())
            }

            fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
                input.nested(|input| match input.reader.read_u8()? {
                    $(
                        $tag if $tag < 25
                            || ($tag < 27 && input.semantic_world_schema.is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V26))
                            || ($tag == 27 && input.semantic_world_schema.is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V29))
                            || ($tag == 28 && input.semantic_world_schema.is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V32))
                            || ($tag == 29 && input.semantic_world_schema.is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V36))
                            || ($tag == 30 && input.semantic_world_schema.is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V38))
                            || ($tag == 31 && input.semantic_world_schema.is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V39))
                            || ($tag == 32 && input.semantic_world_schema.is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V45))
                            => Ok(Self::$variant $( { $($field: <$ty>::read(input)?),* } )?),
                    )*
                    24 if input.semantic_world_schema.is_some_and(|schema| schema >= super::world::SEMANTIC_WORLD_SCHEMA_V10) => Ok(Self::ProofPredicate {
                        goal: ProofPredicateGoalV1::read(input)?,
                        result_type: ArtifactTypeId::read(input)?,
                    }),
                    24 => Err(invalid("proof predicate operational op requires semantic-world schema V10")),
                    _ => Err($crate::CodecError::CorruptedData("invalid OperationalOpV1 tag".into()).into()),
                })
            }
        }
    };
}

operational_op_v1! {
    0 => Constant { value: ArtifactStaticValueId },
    1 => ReadParameter { index: u32 },
    2 => ReadLocal { slot: u32 },
    3 => WriteLocal { slot: u32, value: Box<OperationalOpV1> },
    4 => TypeForm { ty: ArtifactTypeId },
    5 => Binary { op: StaticBinaryOpV1, left: Box<OperationalOpV1>, right: Box<OperationalOpV1> },
    6 => Unary { op: StaticUnaryOpV1, operand: Box<OperationalOpV1> },
    7 => StaticApplication { application_ordinal: u32, arguments: Vec<OperationalOpV1> },
    8 => StaticConstruction { target: OperationalTargetV1, result_type: ArtifactTypeId, arguments: Vec<OperationalOpV1> },
    9 => MemberProjection { target: Box<OperationalOpV1>, member: Box<str> },
    10 => If { condition: Box<OperationalOpV1>, then_branch: Box<OperationalOpV1>, else_branch: Option<Box<OperationalOpV1>> },
    11 => Sequence { result_type: ArtifactTypeId, elements: Vec<OperationalOpV1> },
    12 => Tuple { elements: Vec<OperationalOpV1> },
    13 => Block { local_count: u32, statements: Vec<OperationalOpV1>, result: Option<Box<OperationalOpV1>> },
    14 => Return { value: Option<Box<OperationalOpV1>> },
    15 => ReadStaticConstant { module: StableModuleRef, name: String },
    16 => ReadReceiver,
    17 => Call { site: u32, receiver: Option<Box<OperationalOpV1>>, arguments: Vec<OperationalOpV1> },
    18 => ComponentProjection { target: Box<OperationalOpV1>, index: u32 },
    19 => While { condition: Box<OperationalOpV1>, body: Box<OperationalOpV1> },
    20 => Break,
    21 => Continue,
    22 => Match { scrutinee: Box<OperationalOpV1>, arms: Vec<OperationalMatchArmV1> },
    23 => Raise,
    25 => BoundFamily { provenance: u32, receiver: Box<OperationalOpV1>, receiver_type: ArtifactTypeId, family_type: ArtifactTypeId, spec: super::world::BehavioralFamilySpecV1, viewer: StableModuleRef, members: Vec<StableCallableRef> },
    26 => FamilyCall { provenance: u32, site: u32, family: Box<OperationalOpV1>, family_type: ArtifactTypeId, operation: super::world::FamilyOperationShapeV1, arguments: Vec<OperationalOpV1> },
    27 => TypeMemberProjection { subject: Box<OperationalOpV1>, selector: TypeMemberSelectorV1, arguments: Vec<OperationalOpV1> },
    28 => VariantSlotRead { variant: StableVariantRef, index: u32 },
    29 => Membership { subject: Box<OperationalOpV1>, target: ArtifactTypeId, negated: bool },
    30 => TypeValue { ty: ArtifactTypeId },
    31 => ReifyKindedResult { inner: Box<OperationalOpV1> },
    32 => DenoteTypeValue { inner: Box<OperationalOpV1>, expected_kind: ArtifactKindId },
}

record!(OperationalMatchArmV1 {
    pattern: u32,
    body: OperationalOpV1,
});

#[derive(Clone, Copy)]
pub(crate) struct OperationalValidationContext<'a> {
    pub type_graph: &'a super::type_store::TypeGraphV1,
    pub trait_surfaces: &'a [super::world::TraitSurfaceRecordV1],
    pub(super) callable: Option<(super::world::CallableAnalysisValidationView<'a>, &'a [super::world::StaticCallableCallSiteV1])>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn validate_op(
    op: &OperationalOpV1,
    param_count: u32,
    local_count: u32,
    applications: &[super::world::CanonicalCheckedStaticApplicationV1],
    call_count: usize,
    pattern_count: usize,
    depth: usize,
    limits: &ValidationLimits,
    context: OperationalValidationContext<'_>,
) -> Result<(), ArtifactError> {
    if depth > limits.max_recursion_depth {
        return Err(invalid("operational template recursion depth exceeded"));
    }
    match op {
        OperationalOpV1::Constant { .. } => {}
        OperationalOpV1::ReadStaticConstant { module, name } => {
            validate_module(module, limits)?;
            if name.is_empty() || name.len() > limits.max_string_bytes {
                return Err(invalid("invalid static constant identity"));
            }
        }
        OperationalOpV1::ReadParameter { index } => {
            if *index >= param_count {
                return Err(invalid("operational parameter read out of range"));
            }
        }
        OperationalOpV1::ReadLocal { slot } => {
            if *slot >= local_count {
                return Err(invalid("operational local slot read out of range"));
            }
        }
        OperationalOpV1::WriteLocal { slot, value } => {
            if *slot >= local_count {
                return Err(invalid("operational local slot write out of range"));
            }
            validate_op(
                value,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::TypeForm { .. } => {}
        OperationalOpV1::TypeValue { ty } => validate_type_id(*ty, context.type_graph)?,
        OperationalOpV1::ReifyKindedResult { inner } => {
            validate_op(
                inner,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::DenoteTypeValue { inner, expected_kind } => {
            if expected_kind.0 as usize >= context.type_graph.kinds.len() {
                return Err(invalid("operational TypeForm denotation references an absent kind"));
            }
            validate_op(
                inner,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::Membership { subject, target, .. } => {
            validate_type_id(*target, context.type_graph)?;
            let entry = &context.type_graph.types[target.0 as usize];
            if !matches!(context.type_graph.kinds.get(entry.kind.0 as usize), Some(super::type_store::KindV1::Type)) {
                return Err(invalid("operational membership target is not a proper type"));
            }
            validate_op(
                subject,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::ProofPredicate { goal, result_type } => {
            validate_proof_goal(goal, *result_type, context, limits)?;
        }
        OperationalOpV1::Binary { left, right, .. } => {
            validate_op(
                left,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
            validate_op(
                right,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::Unary { operand, .. } => {
            validate_op(
                operand,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::StaticApplication {
            application_ordinal,
            arguments,
        } => {
            if arguments.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("static application argument budget exceeded"));
            }
            let row_index = usize::try_from(*application_ordinal).map_err(|_| invalid("static application ordinal exceeds address space"))?;
            let row = applications
                .get(row_index)
                .ok_or_else(|| invalid("operational static application references an absent checked row"))?;
            if row.ordinal != *application_ordinal || row.arguments.len() != arguments.len() {
                return Err(invalid("operational static application disagrees with its checked row"));
            }
            for (expected, actual) in row.arguments.iter().zip(arguments) {
                let agrees = match (expected, actual) {
                    (super::world::CanonicalStaticApplicationArgumentV1::KindedTerm { term, .. }, OperationalOpV1::TypeForm { ty }) => term == ty,
                    (
                        super::world::CanonicalStaticApplicationArgumentV1::KindedExpression { application_ordinal, .. },
                        OperationalOpV1::StaticApplication {
                            application_ordinal: actual_ordinal,
                            ..
                        },
                    ) => application_ordinal == actual_ordinal,
                    (super::world::CanonicalStaticApplicationArgumentV1::Value { .. }, _) => true,
                    _ => false,
                };
                if !agrees {
                    return Err(invalid("operational static argument disagrees with its checked row"));
                }
            }
            for arg in arguments {
                validate_op(
                    arg,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::StaticConstruction { target, arguments, .. } => {
            match target {
                OperationalTargetV1::Declaration { target } => validate_owner(target, limits)?,
                OperationalTargetV1::DataConstructor { owner } => validate_owner(owner, limits)?,
                OperationalTargetV1::VariantConstructor { owner, selector } => {
                    validate_owner(owner, limits)?;
                    if selector.is_empty() || selector.len() > limits.max_string_bytes {
                        return Err(invalid("invalid constructor selector"));
                    }
                }
            }
            if arguments.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("static construction argument budget exceeded"));
            }
            for arg in arguments {
                validate_op(
                    arg,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::MemberProjection { target, member } => {
            if member.is_empty() || member.len() > limits.max_string_bytes {
                return Err(invalid("invalid member projection name"));
            }
            validate_op(
                target,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::TypeMemberProjection { subject, selector, arguments } => {
            if let TypeMemberSelectorV1::Named { name } = selector
                && (name.is_empty() || name.len() > limits.max_string_bytes)
            {
                return Err(invalid("invalid type-member projection selector"));
            }
            if arguments.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("type-member projection argument budget exceeded"));
            }
            validate_op(
                subject,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
            for argument in arguments {
                validate_op(
                    argument,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::If {
            condition,
            then_branch,
            else_branch,
        } => {
            validate_op(
                condition,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
            validate_op(
                then_branch,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
            if let Some(eb) = else_branch {
                validate_op(
                    eb,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::Sequence { elements, .. } => {
            if elements.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("sequence element budget exceeded"));
            }
            for el in elements {
                validate_op(
                    el,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::Tuple { elements } => {
            if elements.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("tuple element budget exceeded"));
            }
            for el in elements {
                validate_op(
                    el,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::Block {
            local_count: block_locals,
            statements,
            result,
        } => {
            if *block_locals > local_count {
                return Err(invalid("operational block local count exceeds its static-definition frame"));
            }
            for s in statements {
                validate_op(s, param_count, local_count, applications, call_count, pattern_count, depth + 1, limits, context)?;
            }
            if let Some(res) = result {
                validate_op(
                    res,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::Return { value } => {
            if let Some(val) = value {
                validate_op(
                    val,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::ReadReceiver | OperationalOpV1::Break | OperationalOpV1::Continue | OperationalOpV1::Raise => {}
        OperationalOpV1::Call { site, receiver, arguments } => {
            if usize::try_from(*site).map_or(true, |index| index >= call_count) || arguments.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("operational call references an absent checked call row or exceeds its argument budget"));
            }
            if let Some(receiver) = receiver {
                validate_op(
                    receiver,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
            for argument in arguments {
                validate_op(
                    argument,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::BoundFamily {
            provenance,
            receiver,
            receiver_type,
            family_type,
            spec,
            viewer,
            members,
        } => {
            use super::world::{CallableReferenceResolutionKindV1, InvocationTargetV1, SemanticDenotationV1};
            let (analysis, _) = context
                .callable
                .ok_or_else(|| invalid("operational Family acquisition lacks a checked callable owner"))?;
            let owner_module = match &analysis.callable.owner {
                telos_type_meta::identity::StableCallableOwnerRef::Declaration(owner) => &owner.module,
                telos_type_meta::identity::StableCallableOwnerRef::Variant(owner) => &owner.owner.module,
                telos_type_meta::identity::StableCallableOwnerRef::Conformance(owner) => &owner.module,
            };
            if owner_module != viewer {
                return Err(invalid("operational Family acquisition viewer differs from its checked owner"));
            }
            let expression = analysis
                .expressions
                .get(*provenance as usize)
                .ok_or_else(|| invalid("operational Family acquisition references an absent expression"))?;
            let row = analysis
                .callable_reference_resolutions
                .binary_search_by_key(provenance, |row| row.expression)
                .ok()
                .map(|index| &analysis.callable_reference_resolutions[index])
                .ok_or_else(|| invalid("operational Family acquisition has no checked reference resolution"))?;
            let CallableReferenceResolutionKindV1::BoundFamily {
                family_type: checked_type,
                spec: checked_spec,
                members: checked_members,
            } = &row.kind
            else {
                return Err(invalid("operational Family acquisition references a different capability kind"));
            };
            let Some(SemanticDenotationV1::BehavioralFamily { family: denotation }) = &expression.denotation else {
                return Err(invalid("operational Family acquisition lacks behavioral denotation"));
            };
            if *checked_type != *family_type
                || checked_spec != spec
                || denotation.receiver_type != *receiver_type
                || &denotation.spec != spec
                || checked_members.len() != members.len()
                || checked_members.iter().zip(members).any(|(checked, member)| {
                    !matches!(&checked.target, InvocationTargetV1::Behavioral { callable } if callable == member)
                        || checked.conditional.is_some()
                        || checked.conditional_capability.is_some()
                        || checked.trait_dispatch.is_some()
                })
            {
                return Err(invalid("operational Family acquisition disagrees with checked capability authority"));
            }
            validate_type_id(*receiver_type, context.type_graph)?;
            validate_type_id(*family_type, context.type_graph)?;
            super::world::validate_behavioral_family_spec(spec, limits)?;
            validate_module(viewer, limits)?;
            if members.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("operational Family member inventory exceeds its limit"));
            }
            for member in members {
                if member.selector.is_empty() || member.selector.len() > limits.max_string_bytes {
                    return Err(invalid("operational Family member selector is invalid"));
                }
            }
            validate_op(
                receiver,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::FamilyCall {
            provenance,
            site,
            family,
            family_type,
            operation,
            arguments,
        } => {
            use super::world::{CallableFamilyApplicationKindV1, CallableFamilyApplicationSelectionV1, InvocationTargetV1, StaticCallableDispatchV1};
            let (analysis, calls) = context
                .callable
                .ok_or_else(|| invalid("operational Family activation lacks a checked callable owner"))?;
            let call = calls
                .get(*site as usize)
                .ok_or_else(|| invalid("operational Family activation has no checked call site"))?;
            let expression = analysis
                .expressions
                .get(*provenance as usize)
                .ok_or_else(|| invalid("operational Family activation references an absent expression"))?;
            let row = analysis
                .family_applications
                .binary_search_by_key(provenance, |row| row.expression)
                .ok()
                .map(|index| &analysis.family_applications[index])
                .ok_or_else(|| invalid("operational Family activation has no checked application resolution"))?;
            // Explicitly selected operations carry the same exact invocation
            // authority as the older unqualified static application row.
            // The world validator independently checks selector/operation shape.
            let (checked_operation, callable, result_type) = match &row.selection {
                CallableFamilyApplicationSelectionV1::Static {
                    operation,
                    target: Some(InvocationTargetV1::Behavioral { callable }),
                    result_type,
                    ..
                }
                | CallableFamilyApplicationSelectionV1::StaticSelected {
                    operation,
                    target: Some(InvocationTargetV1::Behavioral { callable }),
                    result_type,
                    ..
                } => (operation, callable, result_type),
                _ => return Err(invalid("operational Family activation has no exact behavioral application")),
            };
            if row.kind != CallableFamilyApplicationKindV1::Behavioral
                || row.family_type != *family_type
                || checked_operation != operation
                || callable != &call.target
                || call.result_type != Some(*result_type)
                || call.source != expression.range
                || !matches!(call.dispatch, StaticCallableDispatchV1::Exact)
                || call.conditional_capability.is_some()
            {
                return Err(invalid("operational Family activation disagrees with checked application authority"));
            }
            if *site as usize >= call_count || arguments.len() > limits.max_semantic_entries_per_family {
                return Err(invalid(
                    "operational Family activation references an absent call row or exceeds its argument budget",
                ));
            }
            validate_type_id(*family_type, context.type_graph)?;
            super::world::validate_family_operation_shape(operation, limits)?;
            validate_op(
                family,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
            for argument in arguments {
                validate_op(
                    argument,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
        OperationalOpV1::VariantSlotRead { variant, index } => {
            use super::world::CallableAssociatedResolutionKindV1;
            let (analysis, _) = context.callable.ok_or_else(|| invalid("variant slot read requires a checked callable owner"))?;
            if analysis.callable.side != telos_type_meta::identity::StableDispatchSide::Instance
                || !matches!(&analysis.callable.owner, telos_type_meta::identity::StableCallableOwnerRef::Variant(owner) if owner == variant)
                || !analysis.associated_resolutions.iter().any(|resolution| {
                    matches!(&resolution.kind, CallableAssociatedResolutionKindV1::VariantSlotRead {
                        variant: checked_variant, index: checked_index, ..
                    } if checked_variant == variant && checked_index == index)
                })
            {
                return Err(invalid("operational variant slot read lacks matching semantic field authority"));
            }
        }
        OperationalOpV1::ComponentProjection { target, .. } => {
            validate_op(
                target,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::While { condition, body } => {
            validate_op(
                condition,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
            validate_op(
                body,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
        }
        OperationalOpV1::Match { scrutinee, arms } => {
            if arms.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("operational match arm budget exceeded"));
            }
            validate_op(
                scrutinee,
                param_count,
                local_count,
                applications,
                call_count,
                pattern_count,
                depth + 1,
                limits,
                context,
            )?;
            for arm in arms {
                if usize::try_from(arm.pattern).map_or(true, |index| index >= pattern_count) {
                    return Err(invalid("operational match references an absent checked pattern row"));
                }
                validate_op(
                    &arm.body,
                    param_count,
                    local_count,
                    applications,
                    call_count,
                    pattern_count,
                    depth + 1,
                    limits,
                    context,
                )?;
            }
        }
    }
    Ok(())
}

fn validate_proof_goal(
    goal: &ProofPredicateGoalV1,
    result_type: ArtifactTypeId,
    context: OperationalValidationContext<'_>,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    validate_type_id(result_type, context.type_graph)?;
    if !is_bool_type(result_type, context.type_graph) {
        return Err(invalid("proof predicate result type is not the canonical Bool type"));
    }
    match goal {
        ProofPredicateGoalV1::Equivalent { left, right } => {
            validate_type_id(*left, context.type_graph)?;
            validate_type_id(*right, context.type_graph)?;
        }
        ProofPredicateGoalV1::Subtype { lower, upper } => {
            validate_type_id(*lower, context.type_graph)?;
            validate_type_id(*upper, context.type_graph)?;
        }
        ProofPredicateGoalV1::Conforms { key } => {
            validate_type_term(&key.subject, context.type_graph, limits)?;
            validate_owner(&key.trait_ref.declaration, limits)?;
            if key.trait_ref.arguments.len() > limits.max_semantic_entries_per_family {
                return Err(invalid("proof predicate trait argument budget exceeded"));
            }
            for argument in &key.trait_ref.arguments {
                validate_type_id(*argument, context.type_graph)?;
            }

            let surface = context
                .trait_surfaces
                .binary_search_by(|surface| surface.declaration.cmp(&key.trait_ref.declaration))
                .ok()
                .map(|index| &context.trait_surfaces[index]);
            let structural = is_structural_classifier_declaration(&key.trait_ref.declaration);
            if surface.is_none() && !structural {
                return Err(invalid("proof predicate conformance goal has no nominal trait surface"));
            }
            if let Some(surface) = surface {
                let expected_arity = surface.generic_signature.as_ref().map_or(0, |signature| signature.parameters.len());
                if key.trait_ref.arguments.len() != expected_arity {
                    return Err(invalid("proof predicate conformance goal has the wrong trait argument arity"));
                }
            }
        }
    }
    Ok(())
}

fn validate_type_term(
    term: &super::aggregates::TypeTermV1,
    type_graph: &super::type_store::TypeGraphV1,
    limits: &ValidationLimits,
) -> Result<(), ArtifactError> {
    match term {
        super::aggregates::TypeTermV1::Canonical { ty } => validate_type_id(*ty, type_graph),
        super::aggregates::TypeTermV1::SelfType { term } => validate_owner(&term.owner, limits),
    }
}

fn validate_type_id(ty: ArtifactTypeId, type_graph: &super::type_store::TypeGraphV1) -> Result<(), ArtifactError> {
    if usize::try_from(ty.0).map_or(true, |index| index >= type_graph.types.len()) {
        return Err(invalid("proof predicate references an absent canonical type"));
    }
    Ok(())
}

fn is_bool_type(ty: ArtifactTypeId, type_graph: &super::type_store::TypeGraphV1) -> bool {
    let Some(entry) = usize::try_from(ty.0).ok().and_then(|index| type_graph.types.get(index)) else {
        return false;
    };
    let super::type_store::TypeV1::Nominal { declaration } = &entry.form else {
        return false;
    };
    is_universe_declaration(declaration, &["bool"], "Bool")
}

fn is_structural_classifier_declaration(declaration: &StableDeclarationRef) -> bool {
    if !is_universe_project(&declaration.module.project) || declaration.module.path.iter().map(AsRef::as_ref).ne(["reflection", "structural"]) {
        return false;
    }
    declaration.path.len() == 1 && matches!(declaration.path[0].as_ref(), "Product" | "OrderedProduct" | "UnorderedProduct" | "Sum")
}

fn is_universe_declaration(declaration: &StableDeclarationRef, module: &[&str], name: &str) -> bool {
    is_universe_project(&declaration.module.project)
        && declaration.module.path.iter().map(AsRef::as_ref).eq(module.iter().copied())
        && declaration.path.len() == 1
        && declaration.path[0].as_ref() == name
}

fn is_universe_project(project: &StableProjectRef) -> bool {
    matches!(
        project,
        StableProjectRef::Builtin { namespace, version }
            if namespace.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.namespace
                && version.as_ref() == telos_common::identity::BUILTIN_UNIVERSE.version
    )
}

pub(crate) fn validate_module(module: &StableModuleRef, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    crate::identity::validate_persistent_project_ref(&module.project, limits)?;
    let valid_project_strings = |value: &str| !value.is_empty() && value.len() <= limits.max_string_bytes;
    let project_strings_are_valid = match &module.project {
        StableProjectRef::Builtin { namespace, version } => valid_project_strings(namespace) && valid_project_strings(version),
        StableProjectRef::Package { package, version, .. } => valid_project_strings(package) && valid_project_strings(version),
        StableProjectRef::SourceArtifact { logical_uri, .. } => valid_project_strings(logical_uri),
        StableProjectRef::Session { .. } => return Err(invalid("session project identity is not persistent")),
    };
    if !project_strings_are_valid
        || module.path.len() > limits.max_semantic_entries_per_family
        || module.path.iter().any(|part| part.is_empty() || part.len() > limits.max_string_bytes)
    {
        return Err(invalid("invalid or oversized static constant module identity"));
    }
    Ok(())
}

fn validate_owner(value: &StableDeclarationRef, limits: &ValidationLimits) -> Result<(), ArtifactError> {
    crate::identity::validate_persistent_project_ref(&value.module.project, limits)?;
    if value.module.path.is_empty() || value.path.is_empty() {
        return Err(invalid("structural owner identity has an empty path"));
    }
    for segment in value.module.path.iter().chain(value.path.iter()) {
        if segment.is_empty() || segment.len() > limits.max_string_bytes {
            return Err(invalid("empty or oversized structural owner path segment"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod membership_tests {
    use super::*;
    use crate::BinaryReader;
    use crate::semantic::type_store::{ArtifactKindId, KindV1, TypeEntryV1, TypeGraphV1, TypeV1};
    use crate::semantic::world::{SEMANTIC_WORLD_SCHEMA_V35, SEMANTIC_WORLD_SCHEMA_V36};
    use telos_type_meta::allocation::AllocationBudget;

    #[test]
    fn operational_membership_is_gated_at_v36() {
        let op = OperationalOpV1::Membership {
            subject: Box::new(OperationalOpV1::ReadParameter { index: 0 }),
            target: ArtifactTypeId(1),
            negated: true,
        };
        let mut writer = BinaryWriter::new();
        op.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for schema in [SEMANTIC_WORLD_SCHEMA_V35, SEMANTIC_WORLD_SCHEMA_V36] {
            let mut allocations = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = OperationalOpV1::read(&mut input);
            if schema == SEMANTIC_WORLD_SCHEMA_V35 {
                assert!(decoded.is_err());
            } else {
                assert_eq!(decoded.unwrap(), op);
                assert!(!input.reader.has_remaining());
            }
        }
    }

    #[test]
    fn operational_type_value_is_gated_at_v38() {
        use crate::semantic::world::{SEMANTIC_WORLD_SCHEMA_V37, SEMANTIC_WORLD_SCHEMA_V38};
        let op = OperationalOpV1::TypeValue { ty: ArtifactTypeId(7) };
        let mut writer = BinaryWriter::new();
        op.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for schema in [SEMANTIC_WORLD_SCHEMA_V37, SEMANTIC_WORLD_SCHEMA_V38] {
            let mut allocations = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = OperationalOpV1::read(&mut input);
            if schema == SEMANTIC_WORLD_SCHEMA_V37 {
                assert!(decoded.is_err());
            } else {
                assert_eq!(decoded.unwrap(), op);
                assert!(!input.reader.has_remaining());
            }
        }
    }

    #[test]
    fn static_type_union_is_gated_at_v44() {
        use crate::semantic::world::{SEMANTIC_WORLD_SCHEMA_V43, SEMANTIC_WORLD_SCHEMA_V44};

        let op = StaticBinaryOpV1::TypeUnion;
        let mut writer = BinaryWriter::new();
        op.write(&mut writer).unwrap();
        let bytes = writer.into_vec();

        for schema in [SEMANTIC_WORLD_SCHEMA_V43, SEMANTIC_WORLD_SCHEMA_V44] {
            let mut allocations = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = StaticBinaryOpV1::read(&mut input);
            if schema == SEMANTIC_WORLD_SCHEMA_V43 {
                assert!(decoded.is_err(), "V43 must reject the V44 TypeUnion static operation");
            } else {
                assert_eq!(decoded.unwrap(), op);
                assert!(!input.reader.has_remaining());
            }
        }
    }

    #[test]
    fn operational_type_denotation_is_gated_at_v45() {
        use crate::semantic::world::{SEMANTIC_WORLD_SCHEMA_V44, SEMANTIC_WORLD_SCHEMA_V45};

        let op = OperationalOpV1::DenoteTypeValue {
            inner: Box::new(OperationalOpV1::TypeValue { ty: ArtifactTypeId(0) }),
            expected_kind: ArtifactKindId(0),
        };
        let mut writer = BinaryWriter::new();
        op.write(&mut writer).unwrap();
        let bytes = writer.into_vec();

        for schema in [SEMANTIC_WORLD_SCHEMA_V44, SEMANTIC_WORLD_SCHEMA_V45] {
            let mut allocations = AllocationBudget::new(1 << 20);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes),
                limits: ValidationLimits::default(),
                allocations: &mut allocations,
                items_left: 100,
                depth: 0,
                semantic_world_schema: Some(schema),
            };
            let decoded = OperationalOpV1::read(&mut input);
            if schema == SEMANTIC_WORLD_SCHEMA_V44 {
                assert!(decoded.is_err(), "V44 must reject the V45 TypeForm denotation op");
            } else {
                assert_eq!(decoded.unwrap(), op);
                assert!(!input.reader.has_remaining());
            }
        }
    }

    #[test]
    fn operational_membership_validates_proper_target_and_subject() {
        let graph = TypeGraphV1 {
            types: vec![
                TypeEntryV1 {
                    kind: ArtifactKindId(0),
                    form: TypeV1::Any,
                },
                TypeEntryV1 {
                    kind: ArtifactKindId(1),
                    form: TypeV1::Any,
                },
            ],
            kinds: vec![KindV1::Type, KindV1::TypePack],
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
        let context = OperationalValidationContext {
            type_graph: &graph,
            trait_surfaces: &[],
            callable: None,
        };
        let limits = ValidationLimits::default();
        for (ty, valid) in [(0, true), (1, true), (2, false)] {
            let op = OperationalOpV1::TypeValue { ty: ArtifactTypeId(ty) };
            assert_eq!(validate_op(&op, 1, 0, &[], 0, 0, 0, &limits, context).is_ok(), valid);
        }
        for (target, parameter, valid) in [(0, 0, true), (1, 0, false), (2, 0, false), (0, 1, false)] {
            let op = OperationalOpV1::Membership {
                subject: Box::new(OperationalOpV1::ReadParameter { index: parameter }),
                target: ArtifactTypeId(target),
                negated: false,
            };
            assert_eq!(validate_op(&op, 1, 0, &[], 0, 0, 0, &limits, context).is_ok(), valid);
        }
    }
}
