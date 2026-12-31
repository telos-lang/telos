//! Exhaustive adapters between the VM instruction set and portable wire code.
//!
//! These adapters relocate no objects. Table indices remain prototype-local;
//! the full executable validator must check them before VM installation.

use crate::bytecode::{Bytecode, FamilySpecKind, PackAccess, PackSendKind, RuntimeTypeOperation};
use crate::chunk::{ExecutableConditionalInvocation, ExecutableSemanticPool};
use crate::compiler::lib::CompilerError;
use telos_common::range::SourceRange;
use telos_compiler_artifact::executable::instruction::{
    PortableAccessV1, PortableBottomIntrinsicV1, PortableFamilyKindV1, PortableInstructionV1, PortableRuntimeTypeOperationV1, PortableSendKindV1,
};
use telos_semantic::bottom_intrinsic::BottomIntrinsic;

fn portable_intrinsic(value: BottomIntrinsic) -> PortableBottomIntrinsicV1 {
    match value {
        BottomIntrinsic::Unimplemented => PortableBottomIntrinsicV1::Unimplemented,
        BottomIntrinsic::Unsupported => PortableBottomIntrinsicV1::Unsupported,
        BottomIntrinsic::Unreachable => PortableBottomIntrinsicV1::Unreachable,
    }
}

fn runtime_intrinsic(value: PortableBottomIntrinsicV1) -> BottomIntrinsic {
    match value {
        PortableBottomIntrinsicV1::Unimplemented => BottomIntrinsic::Unimplemented,
        PortableBottomIntrinsicV1::Unsupported => BottomIntrinsic::Unsupported,
        PortableBottomIntrinsicV1::Unreachable => BottomIntrinsic::Unreachable,
    }
}

impl From<FamilySpecKind> for PortableFamilyKindV1 {
    fn from(value: FamilySpecKind) -> Self {
        match value {
            FamilySpecKind::Exact => Self::Exact,
            FamilySpecKind::Pattern => Self::Pattern,
        }
    }
}

impl From<PortableFamilyKindV1> for FamilySpecKind {
    fn from(value: PortableFamilyKindV1) -> Self {
        match value {
            PortableFamilyKindV1::Exact => Self::Exact,
            PortableFamilyKindV1::Pattern => Self::Pattern,
        }
    }
}

impl From<PackSendKind> for PortableSendKindV1 {
    fn from(value: PackSendKind) -> Self {
        match value {
            PackSendKind::Method => Self::Method,
            PackSendKind::SubscriptGet => Self::SubscriptGet,
            PackSendKind::SubscriptSet => Self::SubscriptSet,
        }
    }
}

impl From<PortableSendKindV1> for PackSendKind {
    fn from(value: PortableSendKindV1) -> Self {
        match value {
            PortableSendKindV1::Method => Self::Method,
            PortableSendKindV1::SubscriptGet => Self::SubscriptGet,
            PortableSendKindV1::SubscriptSet => Self::SubscriptSet,
        }
    }
}

impl From<PackAccess> for PortableAccessV1 {
    fn from(value: PackAccess) -> Self {
        match value {
            PackAccess::Ordinary => Self::Ordinary,
            PackAccess::CompilerInternal => Self::CompilerInternal,
        }
    }
}

impl From<PortableAccessV1> for PackAccess {
    fn from(value: PortableAccessV1) -> Self {
        match value {
            PortableAccessV1::Ordinary => Self::Ordinary,
            PortableAccessV1::CompilerInternal => Self::CompilerInternal,
        }
    }
}

/// Expands one emitted chunk instruction into its portable form. An
/// `InvokeConditional` index is resolved through `pool`; an index outside
/// the side table is returned as `Err` rather than indexed unchecked.
pub(crate) fn portable_from_chunk_instruction(value: Bytecode, pool: &ExecutableSemanticPool) -> Result<PortableInstructionV1, u32> {
    Ok(match value {
        Bytecode::Constant(operand0) => PortableInstructionV1::Constant { operand0 },
        Bytecode::Nil => PortableInstructionV1::Nil {},
        Bytecode::True => PortableInstructionV1::True {},
        Bytecode::False => PortableInstructionV1::False {},
        Bytecode::Pop => PortableInstructionV1::Pop {},
        Bytecode::GetLocal(operand0) => PortableInstructionV1::GetLocal { operand0 },
        Bytecode::SetLocal(operand0) => PortableInstructionV1::SetLocal { operand0 },
        Bytecode::DefineGlobal(operand0) => PortableInstructionV1::DefineGlobal { operand0 },
        Bytecode::GetGlobal(operand0) => PortableInstructionV1::GetGlobal { operand0 },
        Bytecode::SetGlobal(operand0) => PortableInstructionV1::SetGlobal { operand0 },
        Bytecode::GetField(operand0) => PortableInstructionV1::GetField { operand0 },
        Bytecode::GetFieldChecked(operand0, operand1) => PortableInstructionV1::GetFieldChecked { operand0, operand1 },
        Bytecode::SetField(operand0) => PortableInstructionV1::SetField { operand0 },
        Bytecode::GetSelf => PortableInstructionV1::GetSelf {},
        Bytecode::Invoke(operand0, operand1) => PortableInstructionV1::Invoke { operand0, operand1 },
        Bytecode::InvokeSpecialized(operand0, operand1, operand2) => PortableInstructionV1::InvokeSpecialized { operand0, operand1, operand2 },
        Bytecode::InvokeTraitSelected { selection, arity } => PortableInstructionV1::InvokeTraitSelected { selection, arity },
        Bytecode::InvokeTraitRequirement { slot, arity } => PortableInstructionV1::InvokeTraitRequirement { slot, arity },
        Bytecode::InvokeCaseTraitRequirement { slot, case_local, variant } => PortableInstructionV1::InvokeCaseTraitRequirement { slot, case_local, variant },
        Bytecode::TryRuntimeIntrinsic { site, operands, miss_offset } => PortableInstructionV1::TryRuntimeIntrinsic { site, operands, miss_offset },
        Bytecode::RuntimeIntrinsic { site, operands } => PortableInstructionV1::RuntimeIntrinsic { site, operands },
        Bytecode::PackExistential(spec) => PortableInstructionV1::PackExistential { spec },
        Bytecode::PackExistentialChecked(spec) => PortableInstructionV1::PackExistentialChecked { spec },
        Bytecode::InvokeExistentialRequirement { spec, arity } => PortableInstructionV1::InvokeExistentialRequirement { spec, arity },
        Bytecode::BottomIntrinsic(kind) => PortableInstructionV1::BottomIntrinsic {
            kind: portable_intrinsic(kind),
        },
        Bytecode::ArmBilateralCandidate { arity, decline_offset } => PortableInstructionV1::ArmBilateralCandidate { arity, decline_offset },
        Bytecode::DisarmBilateralCandidate => PortableInstructionV1::DisarmBilateralCandidate {},
        Bytecode::RouteArm { rank, arm_count, slots } => PortableInstructionV1::RouteArm { rank, arm_count, slots },
        Bytecode::RouteArmSlot { slot, count } => PortableInstructionV1::RouteArmSlot { slot, count },
        Bytecode::MakeTraitBoundMethod(operand0) => PortableInstructionV1::MakeTraitBoundMethod { operand0 },
        Bytecode::MakeAssumedFamily(operand0) => PortableInstructionV1::MakeAssumedFamily { operand0 },
        Bytecode::MakeExistentialFamily(operand0) => PortableInstructionV1::MakeExistentialFamily { operand0 },
        Bytecode::MakeUnboundFamily {
            spec,
            kind,
            inventory,
            callable,
        } => PortableInstructionV1::MakeUnboundFamily {
            spec,
            kind: kind.into(),
            inventory,
            callable,
        },
        Bytecode::SuperSend(operand0, operand1) => PortableInstructionV1::SuperSend { operand0, operand1 },
        Bytecode::Class(operand0) => PortableInstructionV1::Class { operand0 },
        Bytecode::Method(operand0, operand1) => PortableInstructionV1::Method { operand0, operand1 },
        Bytecode::Return => PortableInstructionV1::Return {},
        Bytecode::ReturnNonLocal => PortableInstructionV1::ReturnNonLocal {},
        Bytecode::Closure(operand0) => PortableInstructionV1::Closure { operand0 },
        Bytecode::GetUpvalue(operand0) => PortableInstructionV1::GetUpvalue { operand0 },
        Bytecode::SetUpvalue(operand0) => PortableInstructionV1::SetUpvalue { operand0 },
        Bytecode::CloseUpvalue(operand0) => PortableInstructionV1::CloseUpvalue { operand0 },
        Bytecode::Jump(operand0) => PortableInstructionV1::Jump { operand0 },
        Bytecode::JumpIfFalse(operand0) => PortableInstructionV1::JumpIfFalse { operand0 },
        Bytecode::JumpIfNone(operand0) => PortableInstructionV1::JumpIfNone { operand0 },
        Bytecode::Loop(operand0) => PortableInstructionV1::Loop { operand0 },
        Bytecode::GuardBool(operand0) => PortableInstructionV1::GuardBool { operand0 },
        Bytecode::GuardBlock(operand0) => PortableInstructionV1::GuardBlock { operand0 },
        Bytecode::NewInstance => PortableInstructionV1::NewInstance {},
        Bytecode::Dup => PortableInstructionV1::Dup {},
        Bytecode::WrapSome => PortableInstructionV1::WrapSome {},
        Bytecode::GetLinked(operand0) => PortableInstructionV1::GetLinked { operand0 },
        Bytecode::LoadStaticConstant(operand0) => PortableInstructionV1::LoadStaticConstant { operand0 },
        Bytecode::MakeFamily { spec, kind } => PortableInstructionV1::MakeFamily { spec, kind: kind.into() },
        Bytecode::MakeAcquiredFamily { spec, kind, inventory } => PortableInstructionV1::MakeAcquiredFamily {
            spec,
            kind: kind.into(),
            inventory,
        },
        Bytecode::FinalizeClass => PortableInstructionV1::FinalizeClass {},
        Bytecode::InvokeLocal(operand0, operand1, operand2) => PortableInstructionV1::InvokeLocal { operand0, operand1, operand2 },
        Bytecode::InvokeConst(operand0, operand1, operand2) => PortableInstructionV1::InvokeConst { operand0, operand1, operand2 },
        Bytecode::GuardSymbol => PortableInstructionV1::GuardSymbol {},
        Bytecode::BuildTuple { positional, labeled } => PortableInstructionV1::BuildTuple { positional, labeled },
        Bytecode::BuildRecord { fields } => PortableInstructionV1::BuildRecord { fields },
        Bytecode::BuildStaticTuple { spec } => PortableInstructionV1::BuildStaticTuple { spec },
        Bytecode::BuildStaticRecord { spec } => PortableInstructionV1::BuildStaticRecord { spec },
        Bytecode::BeginMapLiteral => PortableInstructionV1::BeginMapLiteral {},
        Bytecode::MapLiteralInsertUnique => PortableInstructionV1::MapLiteralInsertUnique {},
        Bytecode::FinishMapLiteral => PortableInstructionV1::FinishMapLiteral {},
        Bytecode::BeginSetLiteral => PortableInstructionV1::BeginSetLiteral {},
        Bytecode::SetLiteralAdd => PortableInstructionV1::SetLiteralAdd {},
        Bytecode::FinishSetLiteral => PortableInstructionV1::FinishSetLiteral {},
        Bytecode::BuildRange {
            has_lower,
            has_upper,
            upper_inclusive,
        } => PortableInstructionV1::BuildRange {
            has_lower,
            has_upper,
            upper_inclusive,
        },
        Bytecode::InvokeCompilerInternal(operand0, operand1) => PortableInstructionV1::InvokeCompilerInternal { operand0, operand1 },
        Bytecode::BuildArray(operand0) => PortableInstructionV1::BuildArray { operand0 },
        Bytecode::BuildFrozenArray(operand0) => PortableInstructionV1::BuildFrozenArray { operand0 },
        Bytecode::BuildVector(operand0) => PortableInstructionV1::BuildVector { operand0 },
        Bytecode::CopyVector => PortableInstructionV1::CopyVector {},
        Bytecode::TypeTestClasses { count, negated } => PortableInstructionV1::TypeTestClasses { count, negated },
        Bytecode::TypeTestAnyOf { strict, negated } => PortableInstructionV1::TypeTestAnyOf { strict, negated },
        Bytecode::VectorExpandExactPositionals { vector, expected } => PortableInstructionV1::VectorExpandExactPositionals { vector, expected },
        Bytecode::FinishVectorLiteral(operand0) => PortableInstructionV1::FinishVectorLiteral { operand0 },
        Bytecode::BeginVectorLiteral => PortableInstructionV1::BeginVectorLiteral {},
        Bytecode::BeginArrayLiteral => PortableInstructionV1::BeginArrayLiteral {},
        Bytecode::ArrayLiteralAppend => PortableInstructionV1::ArrayLiteralAppend {},
        Bytecode::FinishArrayLiteral => PortableInstructionV1::FinishArrayLiteral {},
        Bytecode::ArrayTryExpandTuplePositionals => PortableInstructionV1::ArrayTryExpandTuplePositionals {},
        Bytecode::BuildList(operand0) => PortableInstructionV1::BuildList { operand0 },
        Bytecode::NewArgumentPack => PortableInstructionV1::NewArgumentPack {},
        Bytecode::NewTuplePack => PortableInstructionV1::NewTuplePack {},
        Bytecode::InvokeIntrinsic { spec, arity } => PortableInstructionV1::InvokeIntrinsic { spec, arity },
        Bytecode::InvokeIntrinsicPack { spec } => PortableInstructionV1::InvokeIntrinsicPack { spec },
        Bytecode::PackPushPositional => PortableInstructionV1::PackPushPositional {},
        Bytecode::PackReserveStaticLabel(operand0) => PortableInstructionV1::PackReserveStaticLabel { operand0 },
        Bytecode::PackReserveComputedLabel => PortableInstructionV1::PackReserveComputedLabel {},
        Bytecode::PackFillReservedLabel => PortableInstructionV1::PackFillReservedLabel {},
        Bytecode::PackExpandLabels => PortableInstructionV1::PackExpandLabels {},
        Bytecode::PackExpandComplete => PortableInstructionV1::PackExpandComplete {},
        Bytecode::PackTryExpandTuplePositionals => PortableInstructionV1::PackTryExpandTuplePositionals {},
        Bytecode::InvokePack { base_name, kind, access } => PortableInstructionV1::InvokePack {
            base_name,
            kind: kind.into(),
            access: access.into(),
        },
        Bytecode::SuperSendPack { base_name } => PortableInstructionV1::SuperSendPack { base_name },
        Bytecode::FinishTuplePack => PortableInstructionV1::FinishTuplePack {},
        Bytecode::FinishPack => PortableInstructionV1::FinishPack {},
        Bytecode::BuildStaticPack { spec } => PortableInstructionV1::BuildStaticPack { spec },
        Bytecode::BuildPack { positional, labeled } => PortableInstructionV1::BuildPack { positional, labeled },
        Bytecode::ReserveScratchLocal(operand0) => PortableInstructionV1::ReserveScratchLocal { operand0 },
        Bytecode::ReleaseScratchLocal(operand0) => PortableInstructionV1::ReleaseScratchLocal { operand0 },
        Bytecode::BeginListLiteral => PortableInstructionV1::BeginListLiteral {},
        Bytecode::ListLiteralAppend => PortableInstructionV1::ListLiteralAppend {},
        Bytecode::FinishListLiteral => PortableInstructionV1::FinishListLiteral {},
        Bytecode::ListTryExpandTuplePositionals => PortableInstructionV1::ListTryExpandTuplePositionals {},
        Bytecode::NewRecordLiteralBuilder => PortableInstructionV1::NewRecordLiteralBuilder {},
        Bytecode::RecordLiteralAppend => PortableInstructionV1::RecordLiteralAppend {},
        Bytecode::RecordLiteralExpandLabels => PortableInstructionV1::RecordLiteralExpandLabels {},
        Bytecode::FinishRecordLiteral => PortableInstructionV1::FinishRecordLiteral {},
        Bytecode::MapLiteralExpandLabels => PortableInstructionV1::MapLiteralExpandLabels {},
        Bytecode::GetEllipsis => PortableInstructionV1::GetEllipsis {},
        Bytecode::BilateralPreferReflected(operand0) => PortableInstructionV1::BilateralPreferReflected { operand0 },
        Bytecode::TryInvokeExact {
            arity,
            selector,
            missing_offset,
        } => PortableInstructionV1::TryInvokeExact {
            arity,
            selector,
            missing_offset,
        },
        Bytecode::JumpIfUnsupported(operand0) => PortableInstructionV1::JumpIfUnsupported { operand0 },
        Bytecode::ValidateOrdering { reverse } => PortableInstructionV1::ValidateOrdering { reverse },
        Bytecode::Same => PortableInstructionV1::Same {},
        Bytecode::RaiseUnsupported { operator, direct, reflected } => PortableInstructionV1::RaiseUnsupported { operator, direct, reflected },
        Bytecode::RaiseNonIterableStarOperand => PortableInstructionV1::RaiseNonIterableStarOperand {},
        Bytecode::Enum(operand0) => PortableInstructionV1::Enum { operand0 },
        Bytecode::VariantMethod { variant, selector } => PortableInstructionV1::VariantMethod { variant, selector },
        Bytecode::FinalizeEnum(operand0) => PortableInstructionV1::FinalizeEnum { operand0 },
        Bytecode::LoadVariantSingleton(operand0) => PortableInstructionV1::LoadVariantSingleton { operand0 },
        Bytecode::ConstructVariant { variant, arity } => PortableInstructionV1::ConstructVariant { variant, arity },
        Bytecode::MakeResolvedBoundMethod(operand0) => PortableInstructionV1::MakeResolvedBoundMethod { operand0 },
        Bytecode::InvokeResolvedAssociated { target, arity } => PortableInstructionV1::InvokeResolvedAssociated { target, arity },
        Bytecode::MakeAssociatedFamily(operand0) => PortableInstructionV1::MakeAssociatedFamily { operand0 },
        Bytecode::InvokeAssociatedFamilyStatic { operation, arity } => PortableInstructionV1::InvokeAssociatedFamilyStatic { operation, arity },
        Bytecode::InvokeAssociatedFamilyPack { candidates } => PortableInstructionV1::InvokeAssociatedFamilyPack { candidates },
        Bytecode::IsVariant(operand0) => PortableInstructionV1::IsVariant { operand0 },
        Bytecode::GetVariantPayload(operand0) => PortableInstructionV1::GetVariantPayload { operand0 },
        Bytecode::MatchInvariantFailure => PortableInstructionV1::MatchInvariantFailure {},
        Bytecode::InvokeSubscriptSetPack { base_name, access } => PortableInstructionV1::InvokeSubscriptSetPack {
            base_name,
            access: access.into(),
        },
        Bytecode::Data(operand0) => PortableInstructionV1::Data { operand0 },
        Bytecode::FinalizeData(operand0) => PortableInstructionV1::FinalizeData { operand0 },
        Bytecode::LoadDataSingleton(operand0) => PortableInstructionV1::LoadDataSingleton { operand0 },
        Bytecode::ConstructData { constructor, arity } => PortableInstructionV1::ConstructData { constructor, arity },
        Bytecode::GetDataComponent(operand0) => PortableInstructionV1::GetDataComponent { operand0 },
        Bytecode::GetTupleSlot { labeled, index } => PortableInstructionV1::GetTupleSlot { labeled, index },
        Bytecode::TryGetTupleLabel(operand0) => PortableInstructionV1::TryGetTupleLabel { operand0 },
        Bytecode::RestWindowCount(operand0) => PortableInstructionV1::RestWindowCount { operand0 },
        Bytecode::RestWindowPositionalCount(operand0) => PortableInstructionV1::RestWindowPositionalCount { operand0 },
        Bytecode::RestWindowLabeledCount(operand0) => PortableInstructionV1::RestWindowLabeledCount { operand0 },
        Bytecode::RestWindowAt(operand0) => PortableInstructionV1::RestWindowAt { operand0 },
        Bytecode::RestWindowLookup(operand0) => PortableInstructionV1::RestWindowLookup { operand0 },
        Bytecode::ReflectTupleCount => PortableInstructionV1::ReflectTupleCount {},
        Bytecode::ReflectTupleLookup => PortableInstructionV1::ReflectTupleLookup {},
        Bytecode::MatchIntRange {
            has_lower,
            has_upper,
            inclusive_upper,
        } => PortableInstructionV1::MatchIntRange {
            has_lower,
            has_upper,
            inclusive_upper,
        },
        Bytecode::MatchCharRange(range) => PortableInstructionV1::MatchCharRange {
            min_scalar: range.min_scalar(),
            max_scalar: range.max_scalar(),
        },
        Bytecode::MatchSelectorPattern(pattern) => PortableInstructionV1::MatchSelectorPattern { pattern },
        Bytecode::MatchTupleShape {
            min_pos,
            pos_open,
            min_lab,
            lab_open,
        } => PortableInstructionV1::MatchTupleShape {
            min_pos,
            pos_open,
            min_lab,
            lab_open,
        },
        Bytecode::CheckTupleLabelAt { index, label } => PortableInstructionV1::CheckTupleLabelAt { index, label },
        Bytecode::SliceTupleRest { pos_skip, lab_skip, mode } => PortableInstructionV1::SliceTupleRest { pos_skip, lab_skip, mode },
        Bytecode::MatchRecordShape { min_fields, open } => PortableInstructionV1::MatchRecordShape { min_fields, open },
        Bytecode::TryGetRecordField => PortableInstructionV1::TryGetRecordField {},
        Bytecode::SliceRecordRest(excluded_count) => PortableInstructionV1::SliceRecordRest { excluded_count },
        Bytecode::MatchSequenceShape { min_len, open, owner_mask } => PortableInstructionV1::MatchSequenceShape { min_len, open, owner_mask },
        Bytecode::GetSequenceElement(index) => PortableInstructionV1::GetSequenceElement { index },
        Bytecode::SliceSequenceRest(start) => PortableInstructionV1::SliceSequenceRest { start },
        Bytecode::MatchMapShape { empty_only } => PortableInstructionV1::MatchMapShape { empty_only },
        Bytecode::TryGetMapStaticKey => PortableInstructionV1::TryGetMapStaticKey {},
        Bytecode::ObserveSite(site) => return Err(site),
        Bytecode::GetDataProductSlot(operand0) => PortableInstructionV1::GetDataProductSlot { operand0 },
        Bytecode::InvokeConditional { arity, invocation } => {
            let descriptor = pool.conditional_invocation(invocation).ok_or(invocation)?;
            PortableInstructionV1::InvokeConditional {
                arity,
                selector: descriptor.selector,
                declaring_module: descriptor.declaring_module,
                declaring_name: descriptor.declaring_name,
                class_side: descriptor.class_side,
                fallback_method: descriptor.fallback_method,
                call_environment_recipe: descriptor.call_environment_recipe,
            }
        }
        Bytecode::MakeConditionalFamily { spec, kind, conditional } => PortableInstructionV1::MakeConditionalFamily {
            spec,
            kind: kind.into(),
            conditional,
        },
        Bytecode::UninitializedBinding => PortableInstructionV1::UninitializedBinding {},
        Bytecode::GetLocalChecked(operand0, operand1) => PortableInstructionV1::GetLocalChecked { operand0, operand1 },
        Bytecode::GetUpvalueChecked(operand0, operand1) => PortableInstructionV1::GetUpvalueChecked { operand0, operand1 },
        Bytecode::GetGlobalChecked(operand0) => PortableInstructionV1::GetGlobalChecked { operand0 },
        Bytecode::GuardFieldKey => PortableInstructionV1::GuardFieldKey {},
        Bytecode::RecordLiteralCheckKey => PortableInstructionV1::RecordLiteralCheckKey {},
        Bytecode::LoadTypeParameterClass(operand0) => PortableInstructionV1::LoadTypeParameterClass { operand0 },
        Bytecode::LoadCallKeySelector(operand0) => PortableInstructionV1::LoadCallKeySelector { operand0 },
        Bytecode::TypeTestSurface { index, negated } => PortableInstructionV1::TypeTestSurface { index, negated },
        Bytecode::TypeTestReified { index, negated } => PortableInstructionV1::TypeTestReified { index, negated },
        Bytecode::TypeTestRuntime { index, negated } => PortableInstructionV1::TypeTestRuntime { index, negated },
        Bytecode::RuntimeTestAsTest { index } => PortableInstructionV1::RuntimeTestAsTest { index },
        Bytecode::RuntimeTestAdmits { index } => PortableInstructionV1::RuntimeTestAdmits { index },
        Bytecode::RuntimeTestNarrow { index } => PortableInstructionV1::RuntimeTestNarrow { index },
        Bytecode::RetainRuntimeType(index) => PortableInstructionV1::RetainRuntimeType { index },
        Bytecode::ReifyTypeForm(index) => PortableInstructionV1::ReifyTypeForm { index },
        Bytecode::RuntimeTypeUnion => PortableInstructionV1::RuntimeTypeUnion {},
        Bytecode::RuntimeTypeIntersection => PortableInstructionV1::RuntimeTypeIntersection {},
        Bytecode::RuntimeTypeOp(operation) => PortableInstructionV1::RuntimeTypeOp {
            operation: match operation {
                RuntimeTypeOperation::Subtype => PortableRuntimeTypeOperationV1::Subtype,
                RuntimeTypeOperation::Equivalent => PortableRuntimeTypeOperationV1::Equivalent,
                RuntimeTypeOperation::Equal => PortableRuntimeTypeOperationV1::Equal,
                RuntimeTypeOperation::Hash => PortableRuntimeTypeOperationV1::Hash,
            },
        },
    })
}

impl Bytecode {
    /// Lowers one validated portable instruction into a chunk opcode. An
    /// `InvokeConditional` descriptor is appended to `pool`'s side table and
    /// the opcode carries its index.
    pub(crate) fn from_portable_instruction(value: PortableInstructionV1, pool: &mut ExecutableSemanticPool, span: SourceRange) -> Result<Self, CompilerError> {
        Ok(match value {
            PortableInstructionV1::Constant { operand0 } => Self::Constant(operand0),
            PortableInstructionV1::Nil {} => Self::Nil,
            PortableInstructionV1::True {} => Self::True,
            PortableInstructionV1::False {} => Self::False,
            PortableInstructionV1::Pop {} => Self::Pop,
            PortableInstructionV1::GetLocal { operand0 } => Self::GetLocal(operand0),
            PortableInstructionV1::SetLocal { operand0 } => Self::SetLocal(operand0),
            PortableInstructionV1::DefineGlobal { operand0 } => Self::DefineGlobal(operand0),
            PortableInstructionV1::GetGlobal { operand0 } => Self::GetGlobal(operand0),
            PortableInstructionV1::SetGlobal { operand0 } => Self::SetGlobal(operand0),
            PortableInstructionV1::GetField { operand0 } => Self::GetField(operand0),
            PortableInstructionV1::GetFieldChecked { operand0, operand1 } => Self::GetFieldChecked(operand0, operand1),
            PortableInstructionV1::SetField { operand0 } => Self::SetField(operand0),
            PortableInstructionV1::GetSelf {} => Self::GetSelf,
            PortableInstructionV1::Invoke { operand0, operand1 } => Self::Invoke(operand0, operand1),
            PortableInstructionV1::InvokeSpecialized { operand0, operand1, operand2 } => Self::InvokeSpecialized(operand0, operand1, operand2),
            PortableInstructionV1::InvokeTraitSelected { selection, arity } => Self::InvokeTraitSelected { selection, arity },
            PortableInstructionV1::InvokeTraitRequirement { slot, arity } => Self::InvokeTraitRequirement { slot, arity },
            PortableInstructionV1::InvokeCaseTraitRequirement { slot, case_local, variant } => Self::InvokeCaseTraitRequirement { slot, case_local, variant },
            PortableInstructionV1::TryRuntimeIntrinsic { site, operands, miss_offset } => Self::TryRuntimeIntrinsic { site, operands, miss_offset },
            PortableInstructionV1::RuntimeIntrinsic { site, operands } => Self::RuntimeIntrinsic { site, operands },
            PortableInstructionV1::PackExistential { spec } => Self::PackExistential(spec),
            PortableInstructionV1::PackExistentialChecked { spec } => Self::PackExistentialChecked(spec),
            PortableInstructionV1::InvokeExistentialRequirement { spec, arity } => Self::InvokeExistentialRequirement { spec, arity },
            PortableInstructionV1::BottomIntrinsic { kind } => Self::BottomIntrinsic(runtime_intrinsic(kind)),
            PortableInstructionV1::ArmBilateralCandidate { arity, decline_offset } => Self::ArmBilateralCandidate { arity, decline_offset },
            PortableInstructionV1::DisarmBilateralCandidate {} => Self::DisarmBilateralCandidate,
            PortableInstructionV1::RouteArm { rank, arm_count, slots } => Self::RouteArm { rank, arm_count, slots },
            PortableInstructionV1::RouteArmSlot { slot, count } => Self::RouteArmSlot { slot, count },
            PortableInstructionV1::MakeTraitBoundMethod { operand0 } => Self::MakeTraitBoundMethod(operand0),
            PortableInstructionV1::MakeAssumedFamily { operand0 } => Self::MakeAssumedFamily(operand0),
            PortableInstructionV1::MakeExistentialFamily { operand0 } => Self::MakeExistentialFamily(operand0),
            PortableInstructionV1::MakeUnboundFamily {
                spec,
                kind,
                inventory,
                callable,
            } => Self::MakeUnboundFamily {
                spec,
                kind: kind.into(),
                inventory,
                callable,
            },
            PortableInstructionV1::SuperSend { operand0, operand1 } => Self::SuperSend(operand0, operand1),
            PortableInstructionV1::Class { operand0 } => Self::Class(operand0),
            PortableInstructionV1::Method { operand0, operand1 } => Self::Method(operand0, operand1),
            PortableInstructionV1::Return {} => Self::Return,
            PortableInstructionV1::ReturnNonLocal {} => Self::ReturnNonLocal,
            PortableInstructionV1::Closure { operand0 } => Self::Closure(operand0),
            PortableInstructionV1::GetUpvalue { operand0 } => Self::GetUpvalue(operand0),
            PortableInstructionV1::SetUpvalue { operand0 } => Self::SetUpvalue(operand0),
            PortableInstructionV1::CloseUpvalue { operand0 } => Self::CloseUpvalue(operand0),
            PortableInstructionV1::Jump { operand0 } => Self::Jump(operand0),
            PortableInstructionV1::JumpIfFalse { operand0 } => Self::JumpIfFalse(operand0),
            PortableInstructionV1::JumpIfNone { operand0 } => Self::JumpIfNone(operand0),
            PortableInstructionV1::Loop { operand0 } => Self::Loop(operand0),
            PortableInstructionV1::GuardBool { operand0 } => Self::GuardBool(operand0),
            PortableInstructionV1::GuardBlock { operand0 } => Self::GuardBlock(operand0),
            PortableInstructionV1::NewInstance {} => Self::NewInstance,
            PortableInstructionV1::Dup {} => Self::Dup,
            PortableInstructionV1::WrapSome {} => Self::WrapSome,
            PortableInstructionV1::GetLinked { operand0 } => Self::GetLinked(operand0),
            PortableInstructionV1::LoadStaticConstant { operand0 } => Self::LoadStaticConstant(operand0),
            PortableInstructionV1::MakeFamily { spec, kind } => Self::MakeFamily { spec, kind: kind.into() },
            PortableInstructionV1::MakeAcquiredFamily { spec, kind, inventory } => Self::MakeAcquiredFamily {
                spec,
                kind: kind.into(),
                inventory,
            },
            PortableInstructionV1::FinalizeClass {} => Self::FinalizeClass,
            PortableInstructionV1::InvokeLocal { operand0, operand1, operand2 } => Self::InvokeLocal(operand0, operand1, operand2),
            PortableInstructionV1::InvokeConst { operand0, operand1, operand2 } => Self::InvokeConst(operand0, operand1, operand2),
            PortableInstructionV1::GuardSymbol {} => Self::GuardSymbol,
            PortableInstructionV1::BuildTuple { positional, labeled } => Self::BuildTuple { positional, labeled },
            PortableInstructionV1::BuildRecord { fields } => Self::BuildRecord { fields },
            PortableInstructionV1::BuildStaticTuple { spec } => Self::BuildStaticTuple { spec },
            PortableInstructionV1::BuildStaticRecord { spec } => Self::BuildStaticRecord { spec },
            PortableInstructionV1::BeginMapLiteral {} => Self::BeginMapLiteral,
            PortableInstructionV1::MapLiteralInsertUnique {} => Self::MapLiteralInsertUnique,
            PortableInstructionV1::FinishMapLiteral {} => Self::FinishMapLiteral,
            PortableInstructionV1::BeginSetLiteral {} => Self::BeginSetLiteral,
            PortableInstructionV1::SetLiteralAdd {} => Self::SetLiteralAdd,
            PortableInstructionV1::FinishSetLiteral {} => Self::FinishSetLiteral,
            PortableInstructionV1::BuildRange {
                has_lower,
                has_upper,
                upper_inclusive,
            } => Self::BuildRange {
                has_lower,
                has_upper,
                upper_inclusive,
            },
            PortableInstructionV1::InvokeCompilerInternal { operand0, operand1 } => Self::InvokeCompilerInternal(operand0, operand1),
            PortableInstructionV1::BuildArray { operand0 } => Self::BuildArray(operand0),
            PortableInstructionV1::BuildFrozenArray { operand0 } => Self::BuildFrozenArray(operand0),
            PortableInstructionV1::BuildVector { operand0 } => Self::BuildVector(operand0),
            PortableInstructionV1::CopyVector {} => Self::CopyVector,
            PortableInstructionV1::TypeTestClasses { count, negated } => Self::TypeTestClasses { count, negated },
            PortableInstructionV1::TypeTestAnyOf { strict, negated } => Self::TypeTestAnyOf { strict, negated },
            PortableInstructionV1::VectorExpandExactPositionals { vector, expected } => Self::VectorExpandExactPositionals { vector, expected },
            PortableInstructionV1::FinishVectorLiteral { operand0 } => Self::FinishVectorLiteral(operand0),
            PortableInstructionV1::BeginVectorLiteral {} => Self::BeginVectorLiteral,
            PortableInstructionV1::BeginArrayLiteral {} => Self::BeginArrayLiteral,
            PortableInstructionV1::ArrayLiteralAppend {} => Self::ArrayLiteralAppend,
            PortableInstructionV1::FinishArrayLiteral {} => Self::FinishArrayLiteral,
            PortableInstructionV1::ArrayTryExpandTuplePositionals {} => Self::ArrayTryExpandTuplePositionals,
            PortableInstructionV1::BuildList { operand0 } => Self::BuildList(operand0),
            PortableInstructionV1::NewArgumentPack {} => Self::NewArgumentPack,
            PortableInstructionV1::NewTuplePack {} => Self::NewTuplePack,
            PortableInstructionV1::InvokeIntrinsic { spec, arity } => Self::InvokeIntrinsic { spec, arity },
            PortableInstructionV1::InvokeIntrinsicPack { spec } => Self::InvokeIntrinsicPack { spec },
            PortableInstructionV1::PackPushPositional {} => Self::PackPushPositional,
            PortableInstructionV1::PackReserveStaticLabel { operand0 } => Self::PackReserveStaticLabel(operand0),
            PortableInstructionV1::PackReserveComputedLabel {} => Self::PackReserveComputedLabel,
            PortableInstructionV1::PackFillReservedLabel {} => Self::PackFillReservedLabel,
            PortableInstructionV1::PackExpandLabels {} => Self::PackExpandLabels,
            PortableInstructionV1::PackExpandComplete {} => Self::PackExpandComplete,
            PortableInstructionV1::PackTryExpandTuplePositionals {} => Self::PackTryExpandTuplePositionals,
            PortableInstructionV1::InvokePack { base_name, kind, access } => Self::InvokePack {
                base_name,
                kind: kind.into(),
                access: access.into(),
            },
            PortableInstructionV1::SuperSendPack { base_name } => Self::SuperSendPack { base_name },
            PortableInstructionV1::FinishTuplePack {} => Self::FinishTuplePack,
            PortableInstructionV1::FinishPack {} => Self::FinishPack,
            PortableInstructionV1::BuildStaticPack { spec } => Self::BuildStaticPack { spec },
            PortableInstructionV1::BuildPack { positional, labeled } => Self::BuildPack { positional, labeled },
            PortableInstructionV1::ReserveScratchLocal { operand0 } => Self::ReserveScratchLocal(operand0),
            PortableInstructionV1::ReleaseScratchLocal { operand0 } => Self::ReleaseScratchLocal(operand0),
            PortableInstructionV1::BeginListLiteral {} => Self::BeginListLiteral,
            PortableInstructionV1::ListLiteralAppend {} => Self::ListLiteralAppend,
            PortableInstructionV1::FinishListLiteral {} => Self::FinishListLiteral,
            PortableInstructionV1::ListTryExpandTuplePositionals {} => Self::ListTryExpandTuplePositionals,
            PortableInstructionV1::NewRecordLiteralBuilder {} => Self::NewRecordLiteralBuilder,
            PortableInstructionV1::RecordLiteralAppend {} => Self::RecordLiteralAppend,
            PortableInstructionV1::RecordLiteralExpandLabels {} => Self::RecordLiteralExpandLabels,
            PortableInstructionV1::FinishRecordLiteral {} => Self::FinishRecordLiteral,
            PortableInstructionV1::MapLiteralExpandLabels {} => Self::MapLiteralExpandLabels,
            PortableInstructionV1::GetEllipsis {} => Self::GetEllipsis,
            PortableInstructionV1::BilateralPreferReflected { operand0 } => Self::BilateralPreferReflected(operand0),
            PortableInstructionV1::TryInvokeExact {
                arity,
                selector,
                missing_offset,
            } => Self::TryInvokeExact {
                arity,
                selector,
                missing_offset,
            },
            PortableInstructionV1::JumpIfUnsupported { operand0 } => Self::JumpIfUnsupported(operand0),
            PortableInstructionV1::ValidateOrdering { reverse } => Self::ValidateOrdering { reverse },
            PortableInstructionV1::Same {} => Self::Same,
            PortableInstructionV1::RaiseUnsupported { operator, direct, reflected } => Self::RaiseUnsupported { operator, direct, reflected },
            PortableInstructionV1::RaiseNonIterableStarOperand {} => Self::RaiseNonIterableStarOperand,
            PortableInstructionV1::Enum { operand0 } => Self::Enum(operand0),
            PortableInstructionV1::VariantMethod { variant, selector } => Self::VariantMethod { variant, selector },
            PortableInstructionV1::FinalizeEnum { operand0 } => Self::FinalizeEnum(operand0),
            PortableInstructionV1::LoadVariantSingleton { operand0 } => Self::LoadVariantSingleton(operand0),
            PortableInstructionV1::ConstructVariant { variant, arity } => Self::ConstructVariant { variant, arity },
            PortableInstructionV1::MakeResolvedBoundMethod { operand0 } => Self::MakeResolvedBoundMethod(operand0),
            PortableInstructionV1::InvokeResolvedAssociated { target, arity } => Self::InvokeResolvedAssociated { target, arity },
            PortableInstructionV1::MakeAssociatedFamily { operand0 } => Self::MakeAssociatedFamily(operand0),
            PortableInstructionV1::InvokeAssociatedFamilyStatic { operation, arity } => Self::InvokeAssociatedFamilyStatic { operation, arity },
            PortableInstructionV1::InvokeAssociatedFamilyPack { candidates } => Self::InvokeAssociatedFamilyPack { candidates },
            PortableInstructionV1::IsVariant { operand0 } => Self::IsVariant(operand0),
            PortableInstructionV1::GetVariantPayload { operand0 } => Self::GetVariantPayload(operand0),
            PortableInstructionV1::MatchInvariantFailure {} => Self::MatchInvariantFailure,
            PortableInstructionV1::InvokeSubscriptSetPack { base_name, access } => Self::InvokeSubscriptSetPack {
                base_name,
                access: access.into(),
            },
            PortableInstructionV1::Data { operand0 } => Self::Data(operand0),
            PortableInstructionV1::FinalizeData { operand0 } => Self::FinalizeData(operand0),
            PortableInstructionV1::LoadDataSingleton { operand0 } => Self::LoadDataSingleton(operand0),
            PortableInstructionV1::ConstructData { constructor, arity } => Self::ConstructData { constructor, arity },
            PortableInstructionV1::GetDataComponent { operand0 } => Self::GetDataComponent(operand0),
            PortableInstructionV1::GetTupleSlot { labeled, index } => Self::GetTupleSlot { labeled, index },
            PortableInstructionV1::TryGetTupleLabel { operand0 } => Self::TryGetTupleLabel(operand0),
            PortableInstructionV1::RestWindowCount { operand0 } => Self::RestWindowCount(operand0),
            PortableInstructionV1::RestWindowPositionalCount { operand0 } => Self::RestWindowPositionalCount(operand0),
            PortableInstructionV1::RestWindowLabeledCount { operand0 } => Self::RestWindowLabeledCount(operand0),
            PortableInstructionV1::RestWindowAt { operand0 } => Self::RestWindowAt(operand0),
            PortableInstructionV1::RestWindowLookup { operand0 } => Self::RestWindowLookup(operand0),
            PortableInstructionV1::ReflectTupleCount {} => Self::ReflectTupleCount,
            PortableInstructionV1::ReflectTupleLookup {} => Self::ReflectTupleLookup,
            PortableInstructionV1::MatchIntRange {
                has_lower,
                has_upper,
                inclusive_upper,
            } => Self::MatchIntRange {
                has_lower,
                has_upper,
                inclusive_upper,
            },
            PortableInstructionV1::MatchCharRange { min_scalar, max_scalar } => {
                Self::MatchCharRange(crate::bytecode::PackedCharRange::new(min_scalar, max_scalar))
            }
            PortableInstructionV1::MatchSelectorPattern { pattern } => Self::MatchSelectorPattern(pattern),
            PortableInstructionV1::MatchTupleShape {
                min_pos,
                pos_open,
                min_lab,
                lab_open,
            } => Self::MatchTupleShape {
                min_pos,
                pos_open,
                min_lab,
                lab_open,
            },
            PortableInstructionV1::CheckTupleLabelAt { index, label } => Self::CheckTupleLabelAt { index, label },
            PortableInstructionV1::SliceTupleRest { pos_skip, lab_skip, mode } => Self::SliceTupleRest { pos_skip, lab_skip, mode },
            PortableInstructionV1::MatchRecordShape { min_fields, open } => Self::MatchRecordShape { min_fields, open },
            PortableInstructionV1::TryGetRecordField {} => Self::TryGetRecordField,
            PortableInstructionV1::SliceRecordRest { excluded_count } => Self::SliceRecordRest(excluded_count),
            PortableInstructionV1::MatchSequenceShape { min_len, open, owner_mask } => Self::MatchSequenceShape { min_len, open, owner_mask },
            PortableInstructionV1::GetSequenceElement { index } => Self::GetSequenceElement(index),
            PortableInstructionV1::SliceSequenceRest { start } => Self::SliceSequenceRest(start),
            PortableInstructionV1::MatchMapShape { empty_only } => Self::MatchMapShape { empty_only },
            PortableInstructionV1::TryGetMapStaticKey {} => Self::TryGetMapStaticKey,
            PortableInstructionV1::GetDataProductSlot { operand0 } => Self::GetDataProductSlot(operand0),
            PortableInstructionV1::InvokeConditional {
                arity,
                selector,
                declaring_module,
                declaring_name,
                class_side,
                fallback_method,
                call_environment_recipe,
            } => {
                let invocation = pool.add_conditional_invocation(
                    ExecutableConditionalInvocation {
                        selector,
                        declaring_module,
                        declaring_name,
                        class_side,
                        fallback_method,
                        call_environment_recipe,
                    },
                    span,
                )?;
                Self::InvokeConditional { arity, invocation }
            }
            PortableInstructionV1::MakeConditionalFamily { spec, kind, conditional } => Self::MakeConditionalFamily {
                spec,
                kind: kind.into(),
                conditional,
            },
            PortableInstructionV1::UninitializedBinding {} => Self::UninitializedBinding,
            PortableInstructionV1::GetLocalChecked { operand0, operand1 } => Self::GetLocalChecked(operand0, operand1),
            PortableInstructionV1::GetUpvalueChecked { operand0, operand1 } => Self::GetUpvalueChecked(operand0, operand1),
            PortableInstructionV1::GetGlobalChecked { operand0 } => Self::GetGlobalChecked(operand0),
            PortableInstructionV1::GuardFieldKey {} => Self::GuardFieldKey,
            PortableInstructionV1::RecordLiteralCheckKey {} => Self::RecordLiteralCheckKey,
            PortableInstructionV1::LoadTypeParameterClass { operand0 } => Self::LoadTypeParameterClass(operand0),
            PortableInstructionV1::LoadCallKeySelector { operand0 } => Self::LoadCallKeySelector(operand0),
            PortableInstructionV1::TypeTestSurface { index, negated } => Self::TypeTestSurface { index, negated },
            PortableInstructionV1::TypeTestReified { index, negated } => Self::TypeTestReified { index, negated },
            PortableInstructionV1::TypeTestRuntime { index, negated } => Self::TypeTestRuntime { index, negated },
            PortableInstructionV1::RuntimeTestAsTest { index } => Self::RuntimeTestAsTest { index },
            PortableInstructionV1::RuntimeTestAdmits { index } => Self::RuntimeTestAdmits { index },
            PortableInstructionV1::RuntimeTestNarrow { index } => Self::RuntimeTestNarrow { index },
            PortableInstructionV1::RetainRuntimeType { index } => Self::RetainRuntimeType(index),
            PortableInstructionV1::ReifyTypeForm { index } => Self::ReifyTypeForm(index),
            PortableInstructionV1::RuntimeTypeUnion {} => Self::RuntimeTypeUnion,
            PortableInstructionV1::RuntimeTypeIntersection {} => Self::RuntimeTypeIntersection,
            PortableInstructionV1::RuntimeTypeOp { operation } => Self::RuntimeTypeOp(match operation {
                PortableRuntimeTypeOperationV1::Subtype => RuntimeTypeOperation::Subtype,
                PortableRuntimeTypeOperationV1::Equivalent => RuntimeTypeOperation::Equivalent,
                PortableRuntimeTypeOperationV1::Equal => RuntimeTypeOperation::Equal,
                PortableRuntimeTypeOperationV1::Hash => RuntimeTypeOperation::Hash,
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::portable_from_chunk_instruction;
    use crate::bytecode::Bytecode;
    use crate::chunk::{ExecutableConditionalInvocation, ExecutableSemanticPool};
    use telos_common::range::SourceRange;
    use telos_compiler_artifact::executable::instruction::PortableInstructionV1;

    fn descriptor() -> ExecutableConditionalInvocation {
        ExecutableConditionalInvocation {
            selector: 3,
            declaring_module: 4,
            declaring_name: 5,
            class_side: true,
            fallback_method: 6,
            call_environment_recipe: 2,
        }
    }

    #[test]
    fn reified_type_test_instruction_round_trips() {
        let mut pool = ExecutableSemanticPool::new();
        let instruction = Bytecode::TypeTestReified { index: 7, negated: true };
        let portable = portable_from_chunk_instruction(instruction, &pool).expect("self-contained opcode");
        assert_eq!(portable, PortableInstructionV1::TypeTestReified { index: 7, negated: true });
        assert_eq!(
            Bytecode::from_portable_instruction(portable, &mut pool, SourceRange::default()).unwrap(),
            instruction
        );
    }

    #[test]
    fn runtime_test_carrier_instructions_round_trip() {
        let mut pool = ExecutableSemanticPool::new();
        for (instruction, expected) in [
            (
                Bytecode::TypeTestRuntime { index: 3, negated: false },
                PortableInstructionV1::TypeTestRuntime { index: 3, negated: false },
            ),
            (
                Bytecode::TypeTestRuntime { index: 4, negated: true },
                PortableInstructionV1::TypeTestRuntime { index: 4, negated: true },
            ),
            (Bytecode::RuntimeTestAsTest { index: 5 }, PortableInstructionV1::RuntimeTestAsTest { index: 5 }),
            (Bytecode::RuntimeTestAdmits { index: 6 }, PortableInstructionV1::RuntimeTestAdmits { index: 6 }),
            (Bytecode::RuntimeTestNarrow { index: 7 }, PortableInstructionV1::RuntimeTestNarrow { index: 7 }),
        ] {
            let portable = portable_from_chunk_instruction(instruction, &pool).expect("self-contained carrier opcode");
            assert_eq!(portable, expected);
            assert_eq!(
                Bytecode::from_portable_instruction(portable, &mut pool, SourceRange::default()).unwrap(),
                instruction
            );
        }
    }

    #[test]
    fn runtime_type_union_instruction_round_trips() {
        let mut pool = ExecutableSemanticPool::new();
        let instruction = Bytecode::RuntimeTypeUnion;
        let portable = portable_from_chunk_instruction(instruction, &pool).expect("self-contained opcode");
        assert_eq!(portable, PortableInstructionV1::RuntimeTypeUnion {});
        assert_eq!(
            Bytecode::from_portable_instruction(portable, &mut pool, SourceRange::default()).unwrap(),
            instruction
        );
    }

    #[test]
    fn runtime_type_intersection_instruction_round_trips() {
        let mut pool = ExecutableSemanticPool::new();
        let instruction = Bytecode::RuntimeTypeIntersection;
        let portable = portable_from_chunk_instruction(instruction, &pool).expect("self-contained opcode");
        assert_eq!(portable, PortableInstructionV1::RuntimeTypeIntersection {});
        assert_eq!(
            Bytecode::from_portable_instruction(portable, &mut pool, SourceRange::default()).unwrap(),
            instruction
        );
    }

    #[test]
    fn reify_type_form_instruction_round_trips() {
        let mut pool = ExecutableSemanticPool::new();
        let instruction = Bytecode::ReifyTypeForm(7);
        let portable = portable_from_chunk_instruction(instruction, &pool).expect("self-contained opcode");
        assert_eq!(portable, PortableInstructionV1::ReifyTypeForm { index: 7 });
        assert_eq!(
            Bytecode::from_portable_instruction(portable, &mut pool, SourceRange::default()).unwrap(),
            instruction
        );
    }

    #[test]
    fn retain_runtime_type_instruction_round_trips() {
        let mut pool = ExecutableSemanticPool::new();
        let instruction = Bytecode::RetainRuntimeType(7);
        let portable = portable_from_chunk_instruction(instruction, &pool).expect("self-contained opcode");
        assert_eq!(portable, PortableInstructionV1::RetainRuntimeType { index: 7 });
        assert_eq!(
            Bytecode::from_portable_instruction(portable, &mut pool, SourceRange::default()).unwrap(),
            instruction
        );
    }

    #[test]
    fn local_static_constant_instruction_round_trips() {
        let pool = ExecutableSemanticPool::new();
        let instruction = Bytecode::LoadStaticConstant(7);
        let portable = portable_from_chunk_instruction(instruction, &pool).expect("self-contained opcode");
        assert_eq!(portable, PortableInstructionV1::LoadStaticConstant { operand0: 7 });
        let mut target = ExecutableSemanticPool::new();
        assert_eq!(
            Bytecode::from_portable_instruction(portable, &mut target, SourceRange::default()).unwrap(),
            instruction
        );
    }

    #[test]
    fn runtime_intrinsic_instructions_round_trip() {
        let pool = ExecutableSemanticPool::new();
        let mut target = ExecutableSemanticPool::new();

        let try_inst = Bytecode::TryRuntimeIntrinsic {
            site: 3,
            operands: 2,
            miss_offset: 17,
        };
        let portable_try = portable_from_chunk_instruction(try_inst, &pool).expect("self-contained TryRuntimeIntrinsic");
        assert_eq!(
            portable_try,
            PortableInstructionV1::TryRuntimeIntrinsic {
                site: 3,
                operands: 2,
                miss_offset: 17,
            }
        );
        assert_eq!(
            Bytecode::from_portable_instruction(portable_try, &mut target, SourceRange::default()).unwrap(),
            try_inst
        );

        let uncond_inst = Bytecode::RuntimeIntrinsic { site: 5, operands: 1 };
        let portable_uncond = portable_from_chunk_instruction(uncond_inst, &pool).expect("self-contained RuntimeIntrinsic");
        assert_eq!(portable_uncond, PortableInstructionV1::RuntimeIntrinsic { site: 5, operands: 1 });
        assert_eq!(
            Bytecode::from_portable_instruction(portable_uncond, &mut target, SourceRange::default()).unwrap(),
            uncond_inst
        );
    }

    #[test]
    fn invoke_conditional_expands_and_rebuilds_its_side_table_entry() {
        let mut source = ExecutableSemanticPool::new();
        let invocation = source.add_conditional_invocation(descriptor(), SourceRange::default()).unwrap();
        let instruction = Bytecode::InvokeConditional { arity: 2, invocation };

        let portable = portable_from_chunk_instruction(instruction, &source).expect("indexed descriptor");
        assert_eq!(
            portable,
            PortableInstructionV1::InvokeConditional {
                arity: 2,
                selector: 3,
                declaring_module: 4,
                declaring_name: 5,
                class_side: true,
                fallback_method: 6,
                call_environment_recipe: 2,
            }
        );

        let mut target = ExecutableSemanticPool::new();
        let rebuilt = Bytecode::from_portable_instruction(portable, &mut target, SourceRange::default()).unwrap();
        assert_eq!(rebuilt, Bytecode::InvokeConditional { arity: 2, invocation: 0 });
        assert_eq!(target.conditional_invocation(0), Some(&descriptor()));
    }

    #[test]
    fn invalid_conditional_index_is_an_error_not_a_panic() {
        let pool = ExecutableSemanticPool::new();
        let instruction = Bytecode::InvokeConditional { arity: 0, invocation: 9 };
        assert_eq!(portable_from_chunk_instruction(instruction, &pool), Err(9));
        assert!(pool.conditional_invocation(9).is_none());
    }
}
