//! Portable executable prototype rows. References are decoded structurally;
//! cross-table and control-flow safety belongs to full-image validation.

use crate::executable::instruction::{PortableInstructionV1, PortableRuntimeTypeOperationV1};
use crate::module_world::{Decode, SpanV1, Wire};
use crate::{ArtifactError, BinaryReader, BinaryWriter, CodecError, ValidationLimits};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableImplRef, StableModuleRef, StableProjectRef, StableVariantRef,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrototypeId(pub u32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConstantId(pub u32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceMapId(pub u32);
/// Index into the artifact-local executable semantic-pool table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SemanticPoolId(pub u32);

macro_rules! id_wire {
    ($ty:ty) => {
        impl Wire for $ty {
            fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
                out.write_u32(self.0);
                Ok(())
            }
            fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
                Ok(Self(input.reader.read_u32()?))
            }
        }
    };
}
id_wire!(PrototypeId);
id_wire!(ConstantId);
id_wire!(SourceMapId);
id_wire!(SemanticPoolId);

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PrototypeOwnerV1 {
    ModuleInitializer { module: StableModuleRef },
    Callable { callable: StableCallableRef },
    Nested { parent: PrototypeId, ordinal: u32 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpvalueCaptureV1 {
    Local(u32),
    Upvalue(u32),
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestKindV1 {
    Positional,
    Labeled,
    Split,
    Complete,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParameterShapeV1 {
    pub fixed_positionals: u32,
    pub fixed_labels: Vec<String>,
    pub rest: Option<RestKindV1>,
}
/// Dispatch-boundary classification persisted for one send site.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortableSendSiteKindV1 {
    /// Statically proven site: caller and target contracts align, so no
    /// dynamic return-boundary check runs. Persisted from executable schema 10.
    Proven,
    /// Checked site whose caller contract is enforced at dispatch and return
    /// boundaries.
    Checked {
        /// Index into the prototype's `PortableSemanticPoolV1.data_constructions`
        /// naming the canonical `universe.message::Message` caller contract.
        construction: u32,
    },
}

impl PortableSendSiteKindV1 {
    /// Returns the caller-contract construction index of a checked site.
    pub fn checked_construction(&self) -> Option<u32> {
        match self {
            Self::Proven => None,
            Self::Checked { construction } => Some(*construction),
        }
    }
}

/// Canonical checked Tuple operation carried by executable schema V43+.
/// V40-V42 rows are adapted in memory as SafeIntegerLookup.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortableTupleOperationV1 {
    SafeIntegerLookup,
    SafeSymbolLookup,
    RaisingIntegerLookup,
    RaisingSymbolLookup,
    RangeSlice,
}

impl PortableTupleOperationV1 {
    fn tag(self) -> u8 {
        match self {
            Self::SafeIntegerLookup => 0,
            Self::SafeSymbolLookup => 1,
            Self::RaisingIntegerLookup => 2,
            Self::RaisingSymbolLookup => 3,
            Self::RangeSlice => 4,
        }
    }

    fn from_tag(tag: u8) -> Result<Self, ArtifactError> {
        match tag {
            0 => Ok(Self::SafeIntegerLookup),
            1 => Ok(Self::SafeSymbolLookup),
            2 => Ok(Self::RaisingIntegerLookup),
            3 => Ok(Self::RaisingSymbolLookup),
            4 => Ok(Self::RangeSlice),
            _ => Err(invalid("invalid checked Tuple operation tag")),
        }
    }
}

/// Exact integral Range key recipe roots for checked `RangeSlice` sites (V44+).
/// Each present bound indexes `semantic_pool.exact_value_types` (exact `StaticInt`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortableRangeKeyV1 {
    pub lower: Option<u32>,
    pub upper: Option<u32>,
    pub upper_inclusive: bool,
}

/// Checked Tuple lookup with independent recipe roots. A legacy safe-Int key
/// carries its signed integer bits before V42. V43 adds the exact operation
/// and an optional exact Symbol spelling used by labeled lookup. V44 adds an
/// optional exact Range key recipe used by `RangeSlice`.
/// Expression is a callable-local semantic ordinal, not a source offset.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableTupleAtSiteV1 {
    pub expression: u32,
    pub receiver_slot: u32,
    pub literal_bits: u64,
    pub receiver: u32,
    /// Exact Int key recipe root (equals `payload` for Symbol and `result` for RangeSlice).
    pub key: u32,
    pub payload: u32,
    pub result: u32,
    pub operation: PortableTupleOperationV1,
    /// Exact static Symbol spelling for labeled lookup.
    pub key_symbol: Option<String>,
    /// Exact integral Range bound recipes for `RangeSlice` (V44+).
    pub key_range: Option<PortableRangeKeyV1>,
}

/// Candidate evidence only; executable operand proof is a separate boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableActualScalarArgumentsV1 {
    pub expression: u32,
    pub contributions: Vec<PortableActualScalarArgumentV1>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableActualScalarArgumentV1 {
    pub producer: u32,
    pub label: Option<String>,
    pub recipe: Option<u32>,
}

/// One send-site boundary row of a prototype.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortableSendSiteV2 {
    /// Instruction index of the send opcode this row classifies.
    pub instruction: u32,
    /// Proven or checked boundary of that send.
    pub kind: PortableSendSiteKindV1,
    /// Index into the prototype semantic pool's exact type recipes.
    pub caller_surface: Option<u32>,
    /// Index into the prototype semantic pool's exact type recipes for `Site::Arguments` on a proven site.
    pub proven_arguments: Option<u32>,
    /// Index into the prototype semantic pool's exact type recipes for `Site::Result` on a proven site.
    pub proven_result: Option<u32>,
    pub tuple_at: Option<PortableTupleAtSiteV1>,
    pub actual_scalar_arguments: Option<PortableActualScalarArgumentsV1>,
}

/// One proxy-creation evidence row of a prototype.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortableProxyCreationSiteV1 {
    /// Instruction index of the creating send opcode.
    pub instruction: u32,
    /// Index into the prototype's `PortableSemanticPoolV1.proxy_creation_specs`.
    pub spec: u32,
}

/// One compiler-certified Family restriction evidence row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortableFamilyRestrictionSiteV1 {
    pub instruction: u32,
    /// Index into PortableSemanticPoolV1.family_restriction_specs.
    pub spec: u32,
}

/// One resolved associated-call environment row of a prototype.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortableResolvedCallEnvironmentSiteV1 {
    /// Instruction index of the `InvokeResolvedAssociated` opcode.
    pub instruction: u32,
    /// Index into the prototype's `PortableSemanticPoolV1.call_environments`.
    pub environment: u32,
}

/// One variant-construction specialization row of a prototype.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortableVariantConstructionSiteV1 {
    /// Instruction index of the `LoadVariantSingleton` or `ConstructVariant` opcode.
    pub instruction: u32,
    /// Index into the prototype's `PortableSemanticPoolV1.variant_constructions`.
    pub construction: u32,
}

/// A case-local trait operation at one exact bytecode instruction.
/// `operation` is the callable-local expression ordinal of the semantic
/// certificate, not an index into a side table or semantic pool.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortableCaseTraitSiteV1 {
    pub instruction: u32,
    pub operation: u32,
}

/// A producer instruction participating in the operand-provenance proof for a
/// case-local trait operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PortableCaseProvenanceAnchorV1 {
    pub instruction: u32,
    pub kind: PortableCaseAnchorKindV1,
}

/// The semantic role verified for a case-provenance anchor.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PortableCaseAnchorKindV1 {
    VariantTest {
        match_expression: u32,
        arm: u32,
    },
    Payload {
        match_expression: u32,
        arm: u32,
        binding: u32,
        field: u32,
    },
    BindingRead {
        expression: u32,
    },
    CheckedCall {
        expression: u32,
        case_local: u16,
        variant: u16,
    },
    BindingInitialization {
        binding: u32,
        producer_expression: u32,
    },
}

impl PortableCaseAnchorKindV1 {
    fn write(self, out: &mut BinaryWriter) {
        match self {
            Self::VariantTest { match_expression, arm } => {
                out.write_u8(0);
                out.write_u32(match_expression);
                out.write_u32(arm);
            }
            Self::Payload {
                match_expression,
                arm,
                binding,
                field,
            } => {
                out.write_u8(1);
                out.write_u32(match_expression);
                out.write_u32(arm);
                out.write_u32(binding);
                out.write_u32(field);
            }
            Self::BindingRead { expression } => {
                out.write_u8(2);
                out.write_u32(expression);
            }
            Self::CheckedCall {
                expression,
                case_local,
                variant,
            } => {
                out.write_u8(3);
                out.write_u32(expression);
                out.write_u16(case_local);
                out.write_u16(variant);
            }
            Self::BindingInitialization { binding, producer_expression } => {
                out.write_u8(4);
                out.write_u32(binding);
                out.write_u32(producer_expression);
            }
        }
    }

    fn read(input: &mut Decode<'_>, schema: u32) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::VariantTest {
                match_expression: input.reader.read_u32()?,
                arm: input.reader.read_u32()?,
            }),
            1 => Ok(Self::Payload {
                match_expression: input.reader.read_u32()?,
                arm: input.reader.read_u32()?,
                binding: input.reader.read_u32()?,
                field: input.reader.read_u32()?,
            }),
            2 => Ok(Self::BindingRead {
                expression: input.reader.read_u32()?,
            }),
            3 => Ok(Self::CheckedCall {
                expression: input.reader.read_u32()?,
                case_local: input.reader.read_u16()?,
                variant: input.reader.read_u16()?,
            }),
            4 if schema >= super::EXECUTABLE_SCHEMA_V32 => Ok(Self::BindingInitialization {
                binding: input.reader.read_u32()?,
                producer_expression: input.reader.read_u32()?,
            }),
            tag => Err(CodecError::InvalidTag {
                type_name: "PortableCaseAnchorKindV1",
                tag: u32::from(tag),
            }
            .into()),
        }
    }
}

const SEND_SITE_TAG_PROVEN: u8 = 0;
const SEND_SITE_TAG_CHECKED: u8 = 1;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortablePrototypeV1 {
    /// Nested template must inherit its enclosing lexical member context.
    pub needs_intrinsic_context: bool,
    pub owner: PrototypeOwnerV1,
    pub code: Vec<PortableInstructionV1>,
    pub constants: Vec<ConstantId>,
    pub max_slots: u32,
    pub arity: u32,
    pub upvalues: Vec<UpvalueCaptureV1>,
    pub parameters: ParameterShapeV1,
    pub name: String,
    pub local_names: Vec<String>,
    pub source: SourceMapId,
    pub semantics: SemanticPoolId,
    pub spans: Vec<SpanV1>,
    /// Send-site boundary rows, strictly sorted by instruction. Checked rows are
    /// present from executable schema 7; proven rows from schema 10.
    pub send_sites: Vec<PortableSendSiteV2>,
    /// Proxy-creation evidence rows, strictly sorted by instruction. Present
    /// from executable schema 11.
    pub proxy_creation_sites: Vec<PortableProxyCreationSiteV1>,
    /// Family restriction evidence rows, strictly sorted by instruction.
    /// Present from executable schema 21.
    pub family_restriction_sites: Vec<PortableFamilyRestrictionSiteV1>,
    /// Resolved associated-call environment rows, strictly sorted by
    /// instruction. Present from executable schema 12.
    pub resolved_call_environments: Vec<PortableResolvedCallEnvironmentSiteV1>,
    /// Variant-construction specialization rows, strictly sorted by
    /// instruction. Present from executable schema 13.
    pub variant_constructions: Vec<PortableVariantConstructionSiteV1>,
    /// Exact case-local trait-operation authority rows, strictly sorted by
    /// instruction. Present from executable schema 31.
    pub case_trait_sites: Vec<PortableCaseTraitSiteV1>,
    /// Operand-provenance producer anchors, strictly sorted by instruction.
    /// Present from executable schema 31.
    pub case_provenance_anchors: Vec<PortableCaseProvenanceAnchorV1>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ExecutablePrototypeLimitsV1 {
    pub max_code: usize,
    pub max_constants: usize,
    pub max_upvalues: usize,
    pub max_labels: usize,
    pub max_local_names: usize,
    pub max_spans: usize,
    pub max_send_sites: usize,
    pub max_proxy_creation_sites: usize,
    pub max_family_restriction_sites: usize,
    pub max_resolved_call_environments: usize,
    pub max_variant_constructions: usize,
    pub max_case_trait_sites: usize,
    pub max_case_provenance_anchors: usize,
    pub max_frame_slots: u32,
    pub max_string_bytes: usize,
}
impl Default for ExecutablePrototypeLimitsV1 {
    fn default() -> Self {
        Self {
            max_code: 1_000_000,
            max_constants: 1_000_000,
            max_upvalues: 65_536,
            max_labels: 65_536,
            max_local_names: 65_536,
            max_spans: 1_000_000,
            max_send_sites: 1_000_000,
            max_proxy_creation_sites: 1_000_000,
            max_family_restriction_sites: 1_000_000,
            max_resolved_call_environments: 1_000_000,
            max_variant_constructions: 1_000_000,
            max_case_trait_sites: 1_000_000,
            max_case_provenance_anchors: 1_000_000,
            max_frame_slots: 65_536,
            max_string_bytes: 16 * 1024 * 1024,
        }
    }
}

impl Wire for RestKindV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        out.write_u8(match self {
            Self::Positional => 0,
            Self::Labeled => 1,
            Self::Split => 2,
            Self::Complete => 3,
        });
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Positional),
            1 => Ok(Self::Labeled),
            2 => Ok(Self::Split),
            3 => Ok(Self::Complete),
            tag => Err(CodecError::InvalidTag {
                type_name: "RestKindV1",
                tag: u32::from(tag),
            }
            .into()),
        }
    }
}
impl Wire for UpvalueCaptureV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        match self {
            Self::Local(index) => {
                out.write_u8(0);
                out.write_u32(*index);
            }
            Self::Upvalue(index) => {
                out.write_u8(1);
                out.write_u32(*index);
            }
        }
        Ok(())
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        match input.reader.read_u8()? {
            0 => Ok(Self::Local(input.reader.read_u32()?)),
            1 => Ok(Self::Upvalue(input.reader.read_u32()?)),
            tag => Err(CodecError::InvalidTag {
                type_name: "UpvalueCaptureV1",
                tag: u32::from(tag),
            }
            .into()),
        }
    }
}
impl Wire for ParameterShapeV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.fixed_positionals.write(out)?;
        self.fixed_labels.write(out)?;
        match self.rest {
            None => 0u8.write(out),
            Some(rest) => {
                1u8.write(out)?;
                rest.write(out)
            }
        }
    }
    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        Ok(Self {
            fixed_positionals: u32::read(input)?,
            fixed_labels: Vec::<String>::read(input)?,
            rest: match u8::read(input)? {
                0 => None,
                1 => Some(RestKindV1::read(input)?),
                tag => {
                    return Err(CodecError::InvalidTag {
                        type_name: "ParameterShapeV1.rest",
                        tag: u32::from(tag),
                    }
                    .into());
                }
            },
        })
    }
}

fn invalid(message: impl Into<String>) -> ArtifactError {
    ArtifactError::LimitExceeded(message.into())
}
fn count(reader: &mut BinaryReader<'_>, cap: usize, minimum_item_bytes: usize, item: &'static str) -> Result<usize, ArtifactError> {
    let n = reader.read_u32()? as usize;
    if n > cap {
        return Err(CodecError::LimitExceeded { item, count: n, limit: cap }.into());
    }
    if n.checked_mul(minimum_item_bytes).is_none_or(|bytes| bytes > reader.remaining()) {
        return Err(CodecError::UnexpectedEof.into());
    }
    Ok(n)
}
fn read_string(input: &mut Decode<'_>, cap: usize) -> Result<String, ArtifactError> {
    let s = input.reader.read_str(cap.min(input.limits.max_string_bytes))?;
    Ok(input.allocations.string(s)?)
}
fn write_string(s: &str, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
    out.write_u32(u32::try_from(s.len()).map_err(|_| invalid("prototype string exceeds wire limit"))?);
    out.write_bytes(s.as_bytes());
    Ok(())
}

impl PortablePrototypeV1 {
    pub(crate) fn validate_structure(&self, caps: &ExecutablePrototypeLimitsV1, schema: u32) -> Result<(), ArtifactError> {
        validate_shape(self, caps, schema)
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.encode_for_schema(super::EXECUTABLE_SCHEMA_V32)
    }

    /// Reports whether any proven send-site row requires executable schema 10.
    pub fn has_proven_send_sites(&self) -> bool {
        self.send_sites.iter().any(|site| site.kind == PortableSendSiteKindV1::Proven)
    }

    /// Reports whether any case-provenance anchor requires executable schema 32.
    pub fn has_binding_initialization_anchors(&self) -> bool {
        self.case_provenance_anchors
            .iter()
            .any(|anchor| matches!(anchor.kind, PortableCaseAnchorKindV1::BindingInitialization { .. }))
    }

    pub fn has_checked_pack_call_environments(&self) -> bool {
        self.resolved_call_environments
            .iter()
            .any(|site| matches!(self.code.get(site.instruction as usize), Some(PortableInstructionV1::InvokePack { .. })))
    }

    pub(crate) fn encode_for_schema(&self, schema: u32) -> Result<Vec<u8>, ArtifactError> {
        if schema < super::EXECUTABLE_SCHEMA_V47 && self.has_checked_pack_call_environments() {
            return Err(invalid("checked pack call environments require executable schema 47"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V46 && self.send_sites.iter().any(|site| site.actual_scalar_arguments.is_some()) {
            return Err(invalid("actual scalar argument candidates require executable schema 46"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V41 && self.code.iter().any(|op| matches!(op, PortableInstructionV1::GetTupleSlot { .. })) {
            return Err(invalid("Tuple projection requires schema 41"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V40 && self.send_sites.iter().any(|site| site.tuple_at.is_some()) {
            return Err(invalid("checked Tuple at result sites require executable schema 40"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V14 && self.send_sites.iter().any(|site| site.caller_surface.is_some()) {
            return Err(invalid("caller surfaces require executable schema 14"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V15
            && self
                .send_sites
                .iter()
                .any(|site| site.proven_arguments.is_some() || site.proven_result.is_some())
        {
            return Err(invalid("proven site contracts require executable schema 15"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V4 && self.needs_intrinsic_context {
            return Err(invalid("intrinsic context metadata requires executable schema 4"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V7 && !self.send_sites.is_empty() {
            return Err(invalid("send-site caller contracts require executable schema 7"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V10 && self.has_proven_send_sites() {
            return Err(invalid("proven send-site rows require executable schema 10"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V11 && !self.proxy_creation_sites.is_empty() {
            return Err(invalid("proxy-creation site rows require executable schema 11"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V21 && !self.family_restriction_sites.is_empty() {
            return Err(invalid("Family restriction site rows require executable schema 21"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V12 && !self.resolved_call_environments.is_empty() {
            return Err(invalid("resolved call-environment rows require executable schema 12"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V13 && !self.variant_constructions.is_empty() {
            return Err(invalid("variant-construction rows require executable schema 13"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V31 && (!self.case_trait_sites.is_empty() || !self.case_provenance_anchors.is_empty()) {
            return Err(invalid("case-trait site and provenance rows require executable schema 31"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V32 && self.has_binding_initialization_anchors() {
            return Err(invalid("binding-initialization provenance anchors require executable schema 32"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V8
            && self
                .code
                .iter()
                .any(|instruction| matches!(instruction, PortableInstructionV1::TypeTestReified { .. }))
        {
            return Err(invalid("reified type-test instructions require executable schema 8"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V27
            && self
                .code
                .iter()
                .any(|instruction| matches!(instruction, PortableInstructionV1::RuntimeTypeIntersection {}))
        {
            return Err(invalid("RuntimeTypeIntersection requires executable schema 27"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V26
            && self.code.iter().any(|instruction| {
                matches!(
                    instruction,
                    PortableInstructionV1::RuntimeTypeOp {
                        operation: PortableRuntimeTypeOperationV1::Equal | PortableRuntimeTypeOperationV1::Hash
                    }
                )
            })
        {
            return Err(invalid("TypeForm equality/hash RuntimeTypeOp requires executable schema 26"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V25
            && self
                .code
                .iter()
                .any(|instruction| matches!(instruction, PortableInstructionV1::RuntimeTypeOp { .. }))
        {
            return Err(invalid("RuntimeTypeOp requires executable schema 25"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V24
            && self
                .code
                .iter()
                .any(|instruction| matches!(instruction, PortableInstructionV1::RuntimeTypeUnion {}))
        {
            return Err(invalid("RuntimeTypeUnion requires executable schema 24"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V23
            && self
                .code
                .iter()
                .any(|instruction| matches!(instruction, PortableInstructionV1::ReifyTypeForm { .. }))
        {
            return Err(invalid("ReifyTypeForm requires executable schema 23"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V22
            && self.code.iter().any(|instruction| {
                matches!(
                    instruction,
                    PortableInstructionV1::TypeTestRuntime { .. }
                        | PortableInstructionV1::RuntimeTestAsTest { .. }
                        | PortableInstructionV1::RuntimeTestAdmits { .. }
                        | PortableInstructionV1::RuntimeTestNarrow { .. }
                )
            })
        {
            return Err(invalid("runtime test carrier instructions require executable schema 22"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V9
            && self
                .code
                .iter()
                .any(|instruction| matches!(instruction, PortableInstructionV1::RetainRuntimeType { .. }))
        {
            return Err(invalid("exact value type retention instructions require executable schema 9"));
        }
        let caps = ExecutablePrototypeLimitsV1::default();
        validate_shape(self, &caps, schema)?;
        validate_owner_string_limits(&self.owner, caps.max_string_bytes)?;
        let mut out = BinaryWriter::new();
        match &self.owner {
            PrototypeOwnerV1::ModuleInitializer { module } => {
                out.write_u8(0);
                module.write(&mut out)?;
            }
            PrototypeOwnerV1::Callable { callable } => {
                out.write_u8(1);
                callable.write(&mut out)?;
            }
            PrototypeOwnerV1::Nested { parent, ordinal } => {
                out.write_u8(2);
                out.write_u32(parent.0);
                out.write_u32(*ordinal);
            }
        }
        put_count(self.code.len(), &mut out)?;
        for op in &self.code {
            op.write_to(&mut out);
        }
        put_count(self.constants.len(), &mut out)?;
        for id in &self.constants {
            out.write_u32(id.0);
        }
        out.write_u32(self.max_slots);
        out.write_u32(self.arity);
        put_count(self.upvalues.len(), &mut out)?;
        for capture in &self.upvalues {
            match capture {
                UpvalueCaptureV1::Local(n) => {
                    out.write_u8(0);
                    out.write_u32(*n);
                }
                UpvalueCaptureV1::Upvalue(n) => {
                    out.write_u8(1);
                    out.write_u32(*n);
                }
            }
        }
        out.write_u32(self.parameters.fixed_positionals);
        put_count(self.parameters.fixed_labels.len(), &mut out)?;
        for label in &self.parameters.fixed_labels {
            write_string(label, &mut out)?;
        }
        match self.parameters.rest {
            None => out.write_u8(0),
            Some(rest) => {
                out.write_u8(1);
                rest.write(&mut out)?;
            }
        }
        write_string(&self.name, &mut out)?;
        put_count(self.local_names.len(), &mut out)?;
        for name in &self.local_names {
            write_string(name, &mut out)?;
        }
        out.write_u32(self.source.0);
        out.write_u32(self.semantics.0);
        put_count(self.spans.len(), &mut out)?;
        for span in &self.spans {
            out.write_u64(span.start);
            out.write_u64(span.end);
        }
        if schema >= super::EXECUTABLE_SCHEMA_V4 {
            out.write_u8(u8::from(self.needs_intrinsic_context));
        }
        if schema >= super::EXECUTABLE_SCHEMA_V10 {
            put_count(self.send_sites.len(), &mut out)?;
            for site in &self.send_sites {
                out.write_u32(site.instruction);
                match site.kind {
                    PortableSendSiteKindV1::Proven => out.write_u8(SEND_SITE_TAG_PROVEN),
                    PortableSendSiteKindV1::Checked { construction } => {
                        out.write_u8(SEND_SITE_TAG_CHECKED);
                        out.write_u32(construction);
                    }
                }
                if schema >= super::EXECUTABLE_SCHEMA_V14 {
                    let fields = [site.caller_surface, site.proven_arguments, site.proven_result];
                    let count = if schema >= super::EXECUTABLE_SCHEMA_V15 { 3 } else { 1 };
                    for opt in fields[..count].iter().copied() {
                        match opt {
                            None => out.write_u8(0),
                            Some(index) => {
                                out.write_u8(1);
                                out.write_u32(index);
                            }
                        }
                    }
                }
                if schema >= super::EXECUTABLE_SCHEMA_V40 {
                    match site.tuple_at.as_ref() {
                        None => out.write_u8(0),
                        Some(row) => {
                            out.write_u8(1);
                            out.write_u32(row.expression);
                            out.write_u32(row.receiver_slot);
                            if schema < super::EXECUTABLE_SCHEMA_V42 {
                                out.write_u64(row.literal_bits);
                            }
                            for root in [row.receiver, row.key, row.payload, row.result] {
                                out.write_u32(root);
                            }
                            if schema >= super::EXECUTABLE_SCHEMA_V43 {
                                out.write_u8(row.operation.tag());
                                match row.key_symbol.as_deref() {
                                    None => out.write_u8(0),
                                    Some(symbol) => {
                                        out.write_u8(1);
                                        write_string(symbol, &mut out)?;
                                    }
                                }
                            }
                            if schema >= super::EXECUTABLE_SCHEMA_V44 {
                                match row.key_range {
                                    None => out.write_u8(0),
                                    Some(range) => {
                                        out.write_u8(1);
                                        match range.lower {
                                            None => out.write_u8(0),
                                            Some(idx) => {
                                                out.write_u8(1);
                                                out.write_u32(idx);
                                            }
                                        }
                                        match range.upper {
                                            None => out.write_u8(0),
                                            Some(idx) => {
                                                out.write_u8(1);
                                                out.write_u32(idx);
                                            }
                                        }
                                        out.write_u8(u8::from(range.upper_inclusive));
                                    }
                                }
                            }
                        }
                    }
                }
                if schema >= super::EXECUTABLE_SCHEMA_V46 {
                    match &site.actual_scalar_arguments {
                        None => out.write_u8(0),
                        Some(row) => {
                            out.write_u8(1);
                            out.write_u32(row.expression);
                            put_count(row.contributions.len(), &mut out)?;
                            for slot in &row.contributions {
                                out.write_u32(slot.producer);
                                match slot.label.as_deref() {
                                    None => out.write_u8(0),
                                    Some(label) => {
                                        out.write_u8(1);
                                        write_string(label, &mut out)?;
                                    }
                                }
                                match slot.recipe {
                                    None => out.write_u8(0),
                                    Some(recipe) => {
                                        out.write_u8(1);
                                        out.write_u32(recipe);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else if schema >= super::EXECUTABLE_SCHEMA_V7 {
            // Schemas 7 to 9 carry checked rows only, as (instruction, construction) pairs.
            put_count(self.send_sites.len(), &mut out)?;
            for site in &self.send_sites {
                let construction = site
                    .kind
                    .checked_construction()
                    .ok_or_else(|| invalid("proven send-site rows require executable schema 10"))?;
                out.write_u32(site.instruction);
                out.write_u32(construction);
            }
        }
        if schema >= super::EXECUTABLE_SCHEMA_V11 {
            put_count(self.proxy_creation_sites.len(), &mut out)?;
            for site in &self.proxy_creation_sites {
                out.write_u32(site.instruction);
                out.write_u32(site.spec);
            }
        }
        if schema >= super::EXECUTABLE_SCHEMA_V21 {
            put_count(self.family_restriction_sites.len(), &mut out)?;
            for site in &self.family_restriction_sites {
                out.write_u32(site.instruction);
                out.write_u32(site.spec);
            }
        }
        if schema >= super::EXECUTABLE_SCHEMA_V12 {
            put_count(self.resolved_call_environments.len(), &mut out)?;
            for site in &self.resolved_call_environments {
                out.write_u32(site.instruction);
                out.write_u32(site.environment);
            }
        }
        if schema >= super::EXECUTABLE_SCHEMA_V13 {
            put_count(self.variant_constructions.len(), &mut out)?;
            for site in &self.variant_constructions {
                out.write_u32(site.instruction);
                out.write_u32(site.construction);
            }
        }
        if schema >= super::EXECUTABLE_SCHEMA_V31 {
            put_count(self.case_trait_sites.len(), &mut out)?;
            for site in &self.case_trait_sites {
                out.write_u32(site.instruction);
                out.write_u32(site.operation);
            }
            put_count(self.case_provenance_anchors.len(), &mut out)?;
            for anchor in &self.case_provenance_anchors {
                out.write_u32(anchor.instruction);
                anchor.kind.write(&mut out);
            }
        }
        Ok(out.into_vec())
    }

    /// Decodes one standalone row transactionally. A containing image must
    /// still validate prototype/constant/source-map domains and capture edges.
    pub fn decode(bytes: &[u8], common: &ValidationLimits, caps: &ExecutablePrototypeLimitsV1, budget: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        Self::decode_for_schema(bytes, common, caps, budget, super::EXECUTABLE_SCHEMA_V32)
    }

    pub(crate) fn decode_for_schema(
        bytes: &[u8],
        common: &ValidationLimits,
        caps: &ExecutablePrototypeLimitsV1,
        budget: &mut AllocationBudget,
        schema: u32,
    ) -> Result<Self, ArtifactError> {
        let mut transaction = budget.clone();
        let result = decode_inner(bytes, common, caps, &mut transaction, schema)?;
        *budget = transaction;
        Ok(result)
    }
}
fn put_count(n: usize, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
    out.write_u32(u32::try_from(n).map_err(|_| invalid("prototype count exceeds wire limit"))?);
    Ok(())
}
fn decode_inner(
    bytes: &[u8],
    common: &ValidationLimits,
    caps: &ExecutablePrototypeLimitsV1,
    budget: &mut AllocationBudget,
    schema: u32,
) -> Result<PortablePrototypeV1, ArtifactError> {
    let mut decode_limits = *common;
    decode_limits.max_string_bytes = decode_limits.max_string_bytes.min(caps.max_string_bytes);
    let mut input = Decode {
        reader: BinaryReader::new(bytes),
        limits: decode_limits,
        allocations: budget,
        items_left: usize::MAX,
        depth: 0,
        semantic_world_schema: None,
    };
    let owner = match input.reader.read_u8()? {
        0 => PrototypeOwnerV1::ModuleInitializer {
            module: StableModuleRef::read(&mut input)?,
        },
        1 => PrototypeOwnerV1::Callable {
            callable: StableCallableRef::read(&mut input)?,
        },
        2 => PrototypeOwnerV1::Nested {
            parent: PrototypeId(input.reader.read_u32()?),
            ordinal: input.reader.read_u32()?,
        },
        tag => {
            return Err(CodecError::InvalidTag {
                type_name: "PrototypeOwnerV1",
                tag: u32::from(tag),
            }
            .into());
        }
    };
    let code_n = count(&mut input.reader, caps.max_code, 2, "prototype code")?;
    let mut code = input.allocations.vector(code_n)?;
    for _ in 0..code_n {
        code.push(PortableInstructionV1::read_from(&mut input.reader)?);
    }
    let const_n = count(&mut input.reader, caps.max_constants, 4, "prototype constants")?;
    let mut constants = input.allocations.vector(const_n)?;
    for _ in 0..const_n {
        constants.push(ConstantId(input.reader.read_u32()?));
    }
    let max_slots = input.reader.read_u32()?;
    let arity = input.reader.read_u32()?;
    let up_n = count(&mut input.reader, caps.max_upvalues, 5, "prototype upvalues")?;
    let mut upvalues = input.allocations.vector(up_n)?;
    for _ in 0..up_n {
        upvalues.push(match input.reader.read_u8()? {
            0 => UpvalueCaptureV1::Local(input.reader.read_u32()?),
            1 => UpvalueCaptureV1::Upvalue(input.reader.read_u32()?),
            tag => {
                return Err(CodecError::InvalidTag {
                    type_name: "UpvalueCaptureV1",
                    tag: u32::from(tag),
                }
                .into());
            }
        });
    }
    let fixed_positionals = input.reader.read_u32()?;
    let labels_n = count(&mut input.reader, caps.max_labels, 4, "prototype labels")?;
    let mut fixed_labels = input.allocations.vector(labels_n)?;
    for _ in 0..labels_n {
        fixed_labels.push(read_string(&mut input, caps.max_string_bytes)?);
    }
    let rest = match input.reader.read_u8()? {
        0 => None,
        1 => Some(RestKindV1::read(&mut input)?),
        tag => {
            return Err(CodecError::InvalidTag {
                type_name: "RestKindV1",
                tag: u32::from(tag),
            }
            .into());
        }
    };
    let name = read_string(&mut input, caps.max_string_bytes)?;
    let locals_n = count(&mut input.reader, caps.max_local_names, 4, "prototype local names")?;
    let mut local_names = input.allocations.vector(locals_n)?;
    for _ in 0..locals_n {
        local_names.push(read_string(&mut input, caps.max_string_bytes)?);
    }
    let source = SourceMapId(input.reader.read_u32()?);
    let semantics = SemanticPoolId(input.reader.read_u32()?);
    let spans_n = count(&mut input.reader, caps.max_spans, 16, "prototype spans")?;
    let mut spans = input.allocations.vector(spans_n)?;
    for _ in 0..spans_n {
        spans.push(SpanV1 {
            start: input.reader.read_u64()?,
            end: input.reader.read_u64()?,
        });
    }
    let needs_intrinsic_context = if schema >= super::EXECUTABLE_SCHEMA_V4 {
        match input.reader.read_u8()? {
            0 => false,
            1 => true,
            _ => return Err(CodecError::CorruptedData("invalid intrinsic context metadata".into()).into()),
        }
    } else {
        false
    };
    let send_sites = if schema >= super::EXECUTABLE_SCHEMA_V10 {
        let count = count(&mut input.reader, caps.max_send_sites, 5, "prototype send sites")?;
        let mut sites = input.allocations.vector(count)?;
        for _ in 0..count {
            let instruction = input.reader.read_u32()?;
            let kind = match input.reader.read_u8()? {
                SEND_SITE_TAG_PROVEN => PortableSendSiteKindV1::Proven,
                SEND_SITE_TAG_CHECKED => PortableSendSiteKindV1::Checked {
                    construction: input.reader.read_u32()?,
                },
                tag => {
                    return Err(CodecError::InvalidTag {
                        type_name: "PortableSendSiteKindV1",
                        tag: u32::from(tag),
                    }
                    .into());
                }
            };
            let (caller_surface, proven_arguments, proven_result) = if schema >= super::EXECUTABLE_SCHEMA_V14 {
                let mut read_opt = |label: &'static str| -> Result<Option<u32>, ArtifactError> {
                    match input.reader.read_u8()? {
                        0 => Ok(None),
                        1 => Ok(Some(input.reader.read_u32()?)),
                        _ => Err(invalid(label)),
                    }
                };
                let surface = read_opt("invalid caller-surface presence tag")?;
                if schema >= super::EXECUTABLE_SCHEMA_V15 {
                    (
                        surface,
                        read_opt("invalid proven-arguments presence tag")?,
                        read_opt("invalid proven-result presence tag")?,
                    )
                } else {
                    (surface, None, None)
                }
            } else {
                (None, None, None)
            };
            let tuple_at = if schema >= super::EXECUTABLE_SCHEMA_V40 {
                match input.reader.read_u8()? {
                    0 => None,
                    1 => {
                        let expression = input.reader.read_u32()?;
                        let receiver_slot = input.reader.read_u32()?;
                        let literal_bits = if schema < super::EXECUTABLE_SCHEMA_V42 { input.reader.read_u64()? } else { 0 };
                        let receiver = input.reader.read_u32()?;
                        let key = input.reader.read_u32()?;
                        let payload = input.reader.read_u32()?;
                        let result = input.reader.read_u32()?;
                        let (operation, key_symbol) = if schema >= super::EXECUTABLE_SCHEMA_V43 {
                            let operation = PortableTupleOperationV1::from_tag(input.reader.read_u8()?)?;
                            let key_symbol = match input.reader.read_u8()? {
                                0 => None,
                                1 => Some(read_string(&mut input, caps.max_string_bytes)?),
                                _ => return Err(invalid("invalid checked Tuple Symbol key presence")),
                            };
                            (operation, key_symbol)
                        } else {
                            (PortableTupleOperationV1::SafeIntegerLookup, None)
                        };
                        let key_range = if schema >= super::EXECUTABLE_SCHEMA_V44 {
                            match input.reader.read_u8()? {
                                0 => None,
                                1 => {
                                    let lower = match input.reader.read_u8()? {
                                        0 => None,
                                        1 => Some(input.reader.read_u32()?),
                                        _ => return Err(invalid("invalid checked Tuple Range lower presence")),
                                    };
                                    let upper = match input.reader.read_u8()? {
                                        0 => None,
                                        1 => Some(input.reader.read_u32()?),
                                        _ => return Err(invalid("invalid checked Tuple Range upper presence")),
                                    };
                                    let upper_inclusive = match input.reader.read_u8()? {
                                        0 => false,
                                        1 => true,
                                        _ => return Err(invalid("invalid checked Tuple Range inclusive flag")),
                                    };
                                    Some(PortableRangeKeyV1 { lower, upper, upper_inclusive })
                                }
                                _ => return Err(invalid("invalid checked Tuple Range key presence")),
                            }
                        } else {
                            None
                        };
                        Some(PortableTupleAtSiteV1 {
                            expression,
                            receiver_slot,
                            literal_bits,
                            receiver,
                            key,
                            payload,
                            result,
                            operation,
                            key_symbol,
                            key_range,
                        })
                    }
                    _ => return Err(invalid("invalid checked Tuple at site presence")),
                }
            } else {
                None
            };
            let actual_scalar_arguments = if schema >= super::EXECUTABLE_SCHEMA_V46 {
                match input.reader.read_u8()? {
                    0 => None,
                    1 => {
                        let expression = input.reader.read_u32()?;
                        let n = self::count(&mut input.reader, usize::from(u8::MAX), 6, "actual scalar argument slots")?;
                        let mut contributions = input.allocations.vector(n)?;
                        for _ in 0..n {
                            let producer = input.reader.read_u32()?;
                            let label = match input.reader.read_u8()? {
                                0 => None,
                                1 => Some(read_string(&mut input, caps.max_string_bytes)?),
                                _ => return Err(invalid("invalid scalar argument label presence")),
                            };
                            let recipe = match input.reader.read_u8()? {
                                0 => None,
                                1 => Some(input.reader.read_u32()?),
                                _ => return Err(invalid("invalid scalar argument recipe presence")),
                            };
                            contributions.push(PortableActualScalarArgumentV1 { producer, label, recipe });
                        }
                        Some(PortableActualScalarArgumentsV1 { expression, contributions })
                    }
                    _ => return Err(invalid("invalid actual scalar argument candidate presence")),
                }
            } else {
                None
            };
            sites.push(PortableSendSiteV2 {
                instruction,
                kind,
                caller_surface,
                proven_arguments,
                proven_result,
                tuple_at,
                actual_scalar_arguments,
            });
        }
        sites
    } else if schema >= super::EXECUTABLE_SCHEMA_V7 {
        // Schemas 7 to 9 persisted checked caller contracts only.
        let count = count(&mut input.reader, caps.max_send_sites, 8, "prototype send sites")?;
        let mut sites = input.allocations.vector(count)?;
        for _ in 0..count {
            let instruction = input.reader.read_u32()?;
            let construction = input.reader.read_u32()?;
            sites.push(PortableSendSiteV2 {
                instruction,
                kind: PortableSendSiteKindV1::Checked { construction },
                caller_surface: None,
                proven_arguments: None,
                proven_result: None,
                tuple_at: None,
                actual_scalar_arguments: None,
            });
        }
        sites
    } else {
        Vec::new()
    };
    let proxy_creation_sites = if schema >= super::EXECUTABLE_SCHEMA_V11 {
        let count = count(&mut input.reader, caps.max_proxy_creation_sites, 8, "prototype proxy-creation sites")?;
        let mut sites = input.allocations.vector(count)?;
        for _ in 0..count {
            let instruction = input.reader.read_u32()?;
            let spec = input.reader.read_u32()?;
            sites.push(PortableProxyCreationSiteV1 { instruction, spec });
        }
        sites
    } else {
        Vec::new()
    };
    let family_restriction_sites = if schema >= super::EXECUTABLE_SCHEMA_V21 {
        let count = count(&mut input.reader, caps.max_family_restriction_sites, 8, "prototype Family restriction sites")?;
        let mut sites = input.allocations.vector(count)?;
        for _ in 0..count {
            let instruction = input.reader.read_u32()?;
            let spec = input.reader.read_u32()?;
            sites.push(PortableFamilyRestrictionSiteV1 { instruction, spec });
        }
        sites
    } else {
        Vec::new()
    };
    let resolved_call_environments = if schema >= super::EXECUTABLE_SCHEMA_V12 {
        let count = count(
            &mut input.reader,
            caps.max_resolved_call_environments,
            8,
            "prototype resolved call environments",
        )?;
        let mut sites = input.allocations.vector(count)?;
        for _ in 0..count {
            let instruction = input.reader.read_u32()?;
            let environment = input.reader.read_u32()?;
            sites.push(PortableResolvedCallEnvironmentSiteV1 { instruction, environment });
        }
        sites
    } else {
        Vec::new()
    };
    let variant_constructions = if schema >= super::EXECUTABLE_SCHEMA_V13 {
        let count = count(&mut input.reader, caps.max_variant_constructions, 8, "prototype variant constructions")?;
        let mut sites = input.allocations.vector(count)?;
        for _ in 0..count {
            let instruction = input.reader.read_u32()?;
            let construction = input.reader.read_u32()?;
            sites.push(PortableVariantConstructionSiteV1 { instruction, construction });
        }
        sites
    } else {
        Vec::new()
    };
    let case_trait_sites = if schema >= super::EXECUTABLE_SCHEMA_V31 {
        let count = count(&mut input.reader, caps.max_case_trait_sites, 8, "prototype case-trait sites")?;
        let mut sites = input.allocations.vector(count)?;
        for _ in 0..count {
            sites.push(PortableCaseTraitSiteV1 {
                instruction: input.reader.read_u32()?,
                operation: input.reader.read_u32()?,
            });
        }
        sites
    } else {
        Vec::new()
    };
    let case_provenance_anchors = if schema >= super::EXECUTABLE_SCHEMA_V31 {
        let count = count(&mut input.reader, caps.max_case_provenance_anchors, 9, "prototype case provenance anchors")?;
        let mut anchors = input.allocations.vector(count)?;
        for _ in 0..count {
            anchors.push(PortableCaseProvenanceAnchorV1 {
                instruction: input.reader.read_u32()?,
                kind: PortableCaseAnchorKindV1::read(&mut input, schema)?,
            });
        }
        anchors
    } else {
        Vec::new()
    };
    if input.reader.has_remaining() {
        return Err(CodecError::CorruptedData("trailing prototype bytes".into()).into());
    }
    let row = PortablePrototypeV1 {
        needs_intrinsic_context,
        owner,
        code,
        constants,
        max_slots,
        arity,
        upvalues,
        parameters: ParameterShapeV1 {
            fixed_positionals,
            fixed_labels,
            rest,
        },
        name,
        local_names,
        source,
        semantics,
        spans,
        send_sites,
        proxy_creation_sites,
        family_restriction_sites,
        resolved_call_environments,
        variant_constructions,
        case_trait_sites,
        case_provenance_anchors,
    };
    validate_shape(&row, caps, schema)?;
    Ok(row)
}
fn instruction_accepts_send_site_contract(instruction: &PortableInstructionV1, schema: u32) -> bool {
    matches!(
        instruction,
        PortableInstructionV1::Invoke { .. }
            | PortableInstructionV1::InvokeSpecialized { .. }
            | PortableInstructionV1::SuperSend { .. }
            | PortableInstructionV1::InvokePack { .. }
            | PortableInstructionV1::SuperSendPack { .. }
            | PortableInstructionV1::InvokeAssociatedFamilyPack { .. }
            | PortableInstructionV1::InvokeSubscriptSetPack { .. }
            | PortableInstructionV1::TryInvokeExact { .. }
    ) || (schema >= super::EXECUTABLE_SCHEMA_V53
        && matches!(
            instruction,
            PortableInstructionV1::InvokeTraitSelected { .. }
                | PortableInstructionV1::InvokeTraitRequirement { .. }
                | PortableInstructionV1::InvokeExistentialRequirement { .. }
        ))
}

fn instruction_is_case_trait_site(instruction: &PortableInstructionV1) -> bool {
    matches!(instruction, PortableInstructionV1::InvokeCaseTraitRequirement { .. })
}

fn instruction_accepts_case_anchor(anchor: &PortableCaseProvenanceAnchorV1, instruction: &PortableInstructionV1) -> bool {
    match (anchor.kind, instruction) {
        (PortableCaseAnchorKindV1::VariantTest { .. }, PortableInstructionV1::IsVariant { .. }) => true,
        (PortableCaseAnchorKindV1::Payload { field, .. }, PortableInstructionV1::GetVariantPayload { operand0 }) => u32::from(*operand0) == field,
        (PortableCaseAnchorKindV1::BindingRead { .. }, PortableInstructionV1::GetLocal { .. }) => true,
        (PortableCaseAnchorKindV1::BindingInitialization { .. }, PortableInstructionV1::SetLocal { .. }) => true,
        (
            PortableCaseAnchorKindV1::CheckedCall { .. },
            PortableInstructionV1::Invoke { .. }
            | PortableInstructionV1::SuperSend { .. }
            | PortableInstructionV1::InvokeLocal { .. }
            | PortableInstructionV1::InvokeConst { .. }
            | PortableInstructionV1::InvokeCompilerInternal { .. }
            | PortableInstructionV1::InvokePack { .. }
            | PortableInstructionV1::SuperSendPack { .. }
            | PortableInstructionV1::TryInvokeExact { .. }
            | PortableInstructionV1::InvokeResolvedAssociated { .. }
            | PortableInstructionV1::InvokeAssociatedFamilyStatic { .. }
            | PortableInstructionV1::InvokeAssociatedFamilyPack { .. }
            | PortableInstructionV1::InvokeSubscriptSetPack { .. }
            | PortableInstructionV1::InvokeConditional { .. }
            | PortableInstructionV1::InvokeSpecialized { .. }
            | PortableInstructionV1::InvokeTraitSelected { .. }
            | PortableInstructionV1::InvokeTraitRequirement { .. }
            | PortableInstructionV1::InvokeExistentialRequirement { .. },
        ) => true,
        _ => false,
    }
}

fn validate_shape(row: &PortablePrototypeV1, caps: &ExecutablePrototypeLimitsV1, schema: u32) -> Result<(), ArtifactError> {
    if row.code.iter().any(|op| matches!(op, PortableInstructionV1::GetTupleSlot { .. }))
        && (schema < super::EXECUTABLE_SCHEMA_V41 || schema < super::EXECUTABLE_SCHEMA_V42 && !matches!(row.owner, PrototypeOwnerV1::Callable { .. }))
    {
        return Err(invalid("Tuple projection requires callable-owned schema 41"));
    }
    if row.code.len() > caps.max_code
        || row.constants.len() > caps.max_constants
        || row.upvalues.len() > caps.max_upvalues
        || row.parameters.fixed_labels.len() > caps.max_labels
        || row.local_names.len() > caps.max_local_names
        || row.spans.len() > caps.max_spans
        || row.send_sites.len() > caps.max_send_sites
        || row.proxy_creation_sites.len() > caps.max_proxy_creation_sites
        || row.family_restriction_sites.len() > caps.max_family_restriction_sites
        || row.resolved_call_environments.len() > caps.max_resolved_call_environments
        || row.variant_constructions.len() > caps.max_variant_constructions
        || row.case_trait_sites.len() > caps.max_case_trait_sites
        || row.case_provenance_anchors.len() > caps.max_case_provenance_anchors
    {
        return Err(invalid("prototype count exceeds executable limit"));
    }
    if row.max_slots > caps.max_frame_slots || row.max_slots > 65_536 {
        return Err(invalid("prototype frame exceeds 65536 slots"));
    }
    if row.spans.len() != row.code.len() {
        return Err(invalid("prototype spans must parallel code"));
    }
    if row.spans.iter().any(|s| s.start > s.end) {
        return Err(invalid("prototype span has reversed range"));
    }
    if row.send_sites.iter().any(|site| site.instruction as usize >= row.code.len()) {
        return Err(invalid("prototype send-site contract instruction is out of bounds"));
    }
    if row
        .send_sites
        .iter()
        .any(|site| !instruction_accepts_send_site_contract(&row.code[site.instruction as usize], schema))
    {
        return Err(invalid("prototype send-site contract is attached to a non-send instruction"));
    }
    for site in &row.send_sites {
        if let Some(actual) = &site.actual_scalar_arguments {
            let arity = match row.code.get(site.instruction as usize) {
                Some(PortableInstructionV1::Invoke { operand0, .. } | PortableInstructionV1::InvokeSpecialized { operand0, .. }) => usize::from(*operand0),
                _ => return Err(invalid("actual scalar candidates require ordinary fixed-shape sends")),
            };
            if schema < super::EXECUTABLE_SCHEMA_V46
                || site.kind != PortableSendSiteKindV1::Proven
                || site.tuple_at.is_some()
                || arity != actual.contributions.len()
            {
                return Err(invalid("invalid actual scalar argument candidate profile"));
            }
            let mut producers = std::collections::BTreeSet::new();
            let mut labels = std::collections::BTreeSet::new();
            let mut saw_label = false;
            for slot in &actual.contributions {
                if slot.producer == actual.expression || !producers.insert(slot.producer) {
                    return Err(invalid("duplicate or self-referential scalar argument producer"));
                }
                if let Some(label) = &slot.label {
                    saw_label = true;
                    if label.is_empty() || label.len() > caps.max_string_bytes || !labels.insert(label.as_str()) {
                        return Err(invalid("invalid or duplicate scalar argument label"));
                    }
                } else if saw_label {
                    return Err(invalid("scalar positional contribution follows labeled lane"));
                }
            }
        }
        if let Some(at) = site.tuple_at.as_ref() {
            // This is only a structural admission profile. The semantic
            // validator separately proves the exact receiver expression,
            // covering implementation binder, and callable installation.
            let instance_receiver = at.receiver_slot == 0
                && row.arity == 0
                && row.parameters.fixed_positionals == 0
                && row.parameters.fixed_labels.is_empty()
                && row.parameters.rest.is_none()
                && matches!(&row.owner, PrototypeOwnerV1::Callable { callable }
                    if callable.side == telos_type_meta::identity::StableDispatchSide::Instance
                    && matches!(&callable.owner, StableCallableOwnerRef::Declaration(owner)
                        if matches!(&owner.module.project, StableProjectRef::Builtin { namespace, version }
                            if namespace.as_ref() == "universe" && version.as_ref() == "0.1.0")
                        && owner.module.path.len() == 1 && owner.module.path[0].as_ref() == "tuple"
                        && owner.path.len() == 1 && owner.path[0].as_ref() == "Tuple"))
                && matches!(row.code.first(), Some(PortableInstructionV1::GetSelf {}));
            let operation_shape = match at.operation {
                PortableTupleOperationV1::SafeIntegerLookup => at.key_symbol.is_none() && at.key_range.is_none(),
                PortableTupleOperationV1::RaisingIntegerLookup => schema >= super::EXECUTABLE_SCHEMA_V43 && at.key_symbol.is_none() && at.key_range.is_none(),
                PortableTupleOperationV1::SafeSymbolLookup | PortableTupleOperationV1::RaisingSymbolLookup => {
                    schema >= super::EXECUTABLE_SCHEMA_V43 && at.key_symbol.is_some() && at.key_range.is_none() && at.key == at.payload && at.literal_bits == 0
                }
                PortableTupleOperationV1::RangeSlice => {
                    schema >= super::EXECUTABLE_SCHEMA_V44
                        && at.key_symbol.is_none()
                        && at.key_range.is_some_and(|r| !r.upper_inclusive || r.upper.is_some())
                        && at.payload == at.result
                        && at.key == at.result
                        && at.literal_bits == 0
                }
            };
            if schema < super::EXECUTABLE_SCHEMA_V40
                || schema < super::EXECUTABLE_SCHEMA_V42 && (!matches!(row.owner, PrototypeOwnerV1::Callable { .. }) || at.receiver_slot == u32::MAX)
                || !operation_shape
                || site.kind != PortableSendSiteKindV1::Proven
                || site.proven_arguments.is_none()
                || site.proven_result.is_none()
                || site.caller_surface.is_none()
                || (at.receiver_slot == 0 && !instance_receiver)
                || !matches!(
                    row.code.get(site.instruction as usize),
                    Some(PortableInstructionV1::Invoke { operand0: 1, .. } | PortableInstructionV1::InvokeSpecialized { operand0: 1, .. })
                )
            {
                return Err(invalid(format!(
                    "invalid checked Tuple at site profile: schema={schema} owner={:?} site={site:?} instruction={:?}",
                    row.owner,
                    row.code.get(site.instruction as usize)
                )));
            }
        }
    }
    if row.send_sites.windows(2).any(|pair| pair[0].instruction >= pair[1].instruction) {
        return Err(invalid("prototype send-site contracts must be strictly sorted by instruction"));
    }
    if row.proxy_creation_sites.iter().any(|site| site.instruction as usize >= row.code.len()) {
        return Err(invalid("prototype proxy-creation site instruction is out of bounds"));
    }
    if row
        .proxy_creation_sites
        .iter()
        .any(|site| !instruction_accepts_send_site_contract(&row.code[site.instruction as usize], 0))
    {
        return Err(invalid("prototype proxy-creation site is attached to a non-send instruction"));
    }
    if row.proxy_creation_sites.windows(2).any(|pair| pair[0].instruction >= pair[1].instruction) {
        return Err(invalid("prototype proxy-creation sites must be strictly sorted by instruction"));
    }
    if row.family_restriction_sites.iter().any(|site| site.instruction as usize >= row.code.len()) {
        return Err(invalid("prototype Family restriction site instruction is out of bounds"));
    }
    if row
        .family_restriction_sites
        .iter()
        .any(|site| !instruction_accepts_send_site_contract(&row.code[site.instruction as usize], 0))
    {
        return Err(invalid("prototype Family restriction site is attached to a non-send instruction"));
    }
    if row.family_restriction_sites.windows(2).any(|pair| pair[0].instruction >= pair[1].instruction) {
        return Err(invalid("prototype Family restriction sites must be strictly sorted by instruction"));
    }
    if row.resolved_call_environments.iter().any(|site| {
        !matches!(
            row.code.get(site.instruction as usize),
            Some(
                PortableInstructionV1::InvokeResolvedAssociated { .. }
                    | PortableInstructionV1::SuperSend { .. }
                    | PortableInstructionV1::ConstructVariant { .. }
            )
        ) && !(schema >= super::EXECUTABLE_SCHEMA_V47 && matches!(row.code.get(site.instruction as usize), Some(PortableInstructionV1::InvokePack { .. })))
    }) {
        return Err(invalid(
            "prototype resolved call-environment row must be attached to an invocation or direct variant construction",
        ));
    }
    if row.resolved_call_environments.windows(2).any(|pair| pair[0].instruction >= pair[1].instruction) {
        return Err(invalid("prototype resolved call-environment rows must be strictly sorted by instruction"));
    }
    if row.variant_constructions.iter().any(|site| {
        !matches!(
            row.code.get(site.instruction as usize),
            Some(PortableInstructionV1::LoadVariantSingleton { .. } | PortableInstructionV1::ConstructVariant { .. })
        )
    }) {
        return Err(invalid(
            "prototype variant-construction row is not attached to a LoadVariantSingleton or ConstructVariant instruction",
        ));
    }
    if row.variant_constructions.windows(2).any(|pair| pair[0].instruction >= pair[1].instruction) {
        return Err(invalid("prototype variant-construction rows must be strictly sorted by instruction"));
    }
    if schema >= super::EXECUTABLE_SCHEMA_V31 {
        let has_case_rows = !row.case_trait_sites.is_empty() || !row.case_provenance_anchors.is_empty();
        let has_case_opcode = row.code.iter().any(instruction_is_case_trait_site);
        if (has_case_rows || has_case_opcode) && !matches!(&row.owner, PrototypeOwnerV1::Callable { .. }) {
            return Err(invalid("case-trait metadata requires a callable-owned prototype"));
        }
        if row.case_trait_sites.iter().any(|site| site.instruction as usize >= row.code.len()) {
            return Err(invalid("prototype case-trait site instruction is out of bounds"));
        }
        if row.case_trait_sites.windows(2).any(|pair| pair[0].instruction >= pair[1].instruction) {
            return Err(invalid("prototype case-trait sites must be strictly sorted by instruction"));
        }
        if row
            .case_trait_sites
            .iter()
            .any(|site| !row.code.get(site.instruction as usize).is_some_and(instruction_is_case_trait_site))
        {
            return Err(invalid("prototype case-trait site is attached to a non-case-trait instruction"));
        }
        let mut site_rows = row.case_trait_sites.iter();
        for (instruction, _) in row.code.iter().enumerate().filter(|(_, opcode)| instruction_is_case_trait_site(opcode)) {
            let instruction = u32::try_from(instruction).map_err(|_| invalid("prototype case-trait instruction exceeds wire range"))?;
            if site_rows.next().is_none_or(|site| site.instruction != instruction) {
                return Err(invalid("prototype case-trait site rows must exactly cover case-trait instructions"));
            }
        }
        if site_rows.next().is_some() {
            return Err(invalid("prototype case-trait site rows must exactly cover case-trait instructions"));
        }
        if !row.case_provenance_anchors.is_empty() && row.case_trait_sites.is_empty() {
            return Err(invalid("case-provenance anchors require at least one case-trait site"));
        }
        if row.case_provenance_anchors.iter().any(|anchor| anchor.instruction as usize >= row.code.len()) {
            return Err(invalid("prototype case-provenance anchor instruction is out of bounds"));
        }
        if row.case_provenance_anchors.windows(2).any(|pair| pair[0].instruction >= pair[1].instruction) {
            return Err(invalid("prototype case-provenance anchors must be unique and strictly sorted by instruction"));
        }
        if row.case_provenance_anchors.iter().any(|anchor| {
            row.code
                .get(anchor.instruction as usize)
                .is_none_or(|instruction| !instruction_accepts_case_anchor(anchor, instruction))
        }) {
            return Err(invalid("prototype case-provenance anchor is attached to an incompatible instruction"));
        }
        if schema < super::EXECUTABLE_SCHEMA_V32 && row.has_binding_initialization_anchors() {
            return Err(invalid("binding-initialization provenance anchors require executable schema 32"));
        }
    }
    if row.name.len() > caps.max_string_bytes
        || row
            .local_names
            .iter()
            .chain(&row.parameters.fixed_labels)
            .any(|s| s.len() > caps.max_string_bytes)
    {
        return Err(invalid("prototype string exceeds executable limit"));
    }
    Ok(())
}

fn validate_owner_string_limits(owner: &PrototypeOwnerV1, cap: usize) -> Result<(), ArtifactError> {
    fn check(value: &str, cap: usize) -> Result<(), ArtifactError> {
        if value.len() > cap {
            Err(invalid("prototype owner string exceeds executable limit"))
        } else {
            Ok(())
        }
    }
    fn project(value: &StableProjectRef, cap: usize) -> Result<(), ArtifactError> {
        match value {
            StableProjectRef::Builtin { namespace, version } => {
                check(namespace, cap)?;
                check(version, cap)
            }
            StableProjectRef::Package { package, version, .. } => {
                check(package, cap)?;
                check(version, cap)
            }
            StableProjectRef::SourceArtifact { logical_uri, .. } => check(logical_uri, cap),
            StableProjectRef::Session { .. } => Ok(()),
        }
    }
    fn module(value: &StableModuleRef, cap: usize) -> Result<(), ArtifactError> {
        project(&value.project, cap)?;
        for segment in value.path.iter() {
            check(segment, cap)?;
        }
        Ok(())
    }
    fn declaration(value: &StableDeclarationRef, cap: usize) -> Result<(), ArtifactError> {
        module(&value.module, cap)?;
        for segment in value.path.iter() {
            check(segment, cap)?;
        }
        Ok(())
    }
    fn variant(value: &StableVariantRef, cap: usize) -> Result<(), ArtifactError> {
        declaration(&value.owner, cap)?;
        check(&value.selector, cap)
    }
    fn implementation(value: &StableImplRef, cap: usize) -> Result<(), ArtifactError> {
        module(&value.module, cap)
    }
    fn callable_owner(value: &StableCallableOwnerRef, cap: usize) -> Result<(), ArtifactError> {
        match value {
            StableCallableOwnerRef::Declaration(value) => declaration(value, cap),
            StableCallableOwnerRef::Variant(value) => variant(value, cap),
            StableCallableOwnerRef::Conformance(value) => implementation(value, cap),
        }
    }
    fn callable(value: &StableCallableRef, cap: usize) -> Result<(), ArtifactError> {
        callable_owner(&value.owner, cap)?;
        check(&value.selector, cap)
    }

    match owner {
        PrototypeOwnerV1::ModuleInitializer { module: value } => module(value, cap),
        PrototypeOwnerV1::Callable { callable: value } => callable(value, cap),
        PrototypeOwnerV1::Nested { .. } => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tuple_at_hidden_receiver_profile_is_canonical_and_nullary() {
        use telos_type_meta::identity::StableDispatchSide;
        let callable = StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
                module: StableModuleRef {
                    project: StableProjectRef::Builtin {
                        namespace: "universe".into(),
                        version: "0.1.0".into(),
                    },
                    path: Box::new(["tuple".into()]),
                },
                path: Box::new(["Tuple".into()]),
            }),
            side: StableDispatchSide::Instance,
            selector: "first".into(),
        };
        let row = PortablePrototypeV1 {
            needs_intrinsic_context: false,
            owner: PrototypeOwnerV1::Callable { callable: callable.clone() },
            code: vec![
                PortableInstructionV1::GetSelf {},
                PortableInstructionV1::Constant { operand0: 0 },
                PortableInstructionV1::Invoke { operand0: 1, operand1: 1 },
                PortableInstructionV1::Return {},
            ],
            constants: vec![ConstantId(0), ConstantId(1)],
            max_slots: 3,
            arity: 0,
            upvalues: vec![],
            parameters: ParameterShapeV1 {
                fixed_positionals: 0,
                fixed_labels: vec![],
                rest: None,
            },
            name: "first".into(),
            local_names: vec![],
            source: SourceMapId(0),
            semantics: SemanticPoolId(0),
            spans: vec![SpanV1 { start: 0, end: 1 }; 4],
            send_sites: vec![PortableSendSiteV2 {
                instruction: 2,
                kind: PortableSendSiteKindV1::Proven,
                caller_surface: Some(0),
                proven_arguments: Some(1),
                proven_result: Some(2),
                actual_scalar_arguments: None,
                tuple_at: Some(PortableTupleAtSiteV1 {
                    expression: 0,
                    receiver_slot: 0,
                    literal_bits: 0,
                    receiver: 3,
                    key: 4,
                    payload: 5,
                    result: 6,
                    operation: PortableTupleOperationV1::SafeIntegerLookup,
                    key_symbol: None,
                    key_range: None,
                }),
            }],
            proxy_creation_sites: vec![],
            family_restriction_sites: vec![],
            resolved_call_environments: vec![],
            variant_constructions: vec![],
            case_trait_sites: vec![],
            case_provenance_anchors: vec![],
        };
        let caps = ExecutablePrototypeLimitsV1::default();
        let schema = crate::executable::EXECUTABLE_SCHEMA_V40;
        assert!(validate_shape(&row, &caps, schema).is_ok());
        for mutation in 0..4 {
            let mut hostile = row.clone();
            match mutation {
                0 => {
                    let mut forged = callable.clone();
                    let StableCallableOwnerRef::Declaration(owner) = &mut forged.owner else {
                        unreachable!()
                    };
                    owner.path = Box::new(["Other".into()]);
                    hostile.owner = PrototypeOwnerV1::Callable { callable: forged };
                }
                1 => {
                    let mut forged = callable.clone();
                    forged.side = StableDispatchSide::Class;
                    hostile.owner = PrototypeOwnerV1::Callable { callable: forged };
                }
                2 => {
                    hostile.arity = 1;
                    hostile.parameters.fixed_positionals = 1;
                }
                3 => hostile.code[0] = PortableInstructionV1::GetLocal { operand0: 0 },
                _ => unreachable!(),
            }
            assert!(validate_shape(&hostile, &caps, schema).is_err(), "hostile slot-zero profile {mutation}");
        }
        assert!(validate_shape(&row, &caps, crate::executable::EXECUTABLE_SCHEMA_V39).is_err());
    }

    #[test]
    fn v31_decoder_rejects_binding_initialization_anchor_tag() {
        let mut writer = BinaryWriter::new();
        PortableCaseAnchorKindV1::BindingInitialization {
            binding: 1,
            producer_expression: 2,
        }
        .write(&mut writer);
        let bytes = writer.into_vec();

        let limits = ValidationLimits::default();
        let mut budget = AllocationBudget::new(1024);
        let mut input = Decode {
            reader: BinaryReader::new(&bytes),
            limits,
            allocations: &mut budget,
            items_left: 16,
            depth: 0,
            semantic_world_schema: None,
        };
        assert!(matches!(
            PortableCaseAnchorKindV1::read(&mut input, crate::executable::EXECUTABLE_SCHEMA_V31),
            Err(ArtifactError::Codec(CodecError::InvalidTag {
                type_name: "PortableCaseAnchorKindV1",
                tag: 4,
            }))
        ));

        let mut input_v32 = Decode {
            reader: BinaryReader::new(&bytes),
            limits,
            allocations: &mut budget,
            items_left: 16,
            depth: 0,
            semantic_world_schema: None,
        };
        assert_eq!(
            PortableCaseAnchorKindV1::read(&mut input_v32, crate::executable::EXECUTABLE_SCHEMA_V32).unwrap(),
            PortableCaseAnchorKindV1::BindingInitialization {
                binding: 1,
                producer_expression: 2,
            }
        );
    }
}
