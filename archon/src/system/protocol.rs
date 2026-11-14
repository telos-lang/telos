//! Strict JSON wire protocol mirroring `apps/telos-system/src/lib/system-api.ts`.

use serde::{Deserialize, Serialize};
use serde_json::Value as JsonValue;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageChoiceDto {
    pub identity_key: String,
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentDto {
    pub environment_id: String,
    pub label: String,
    pub packages: Vec<PackageChoiceDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentCatalogDto {
    pub environments: Vec<EnvironmentDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateSessionRequestDto {
    pub environment_id: String,
    pub root_package_identity_key: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSessionDto {
    pub session_id: String,
    pub environment_id: String,
    pub root_package_identity_key: String,
    pub snapshot_version: String,
    pub runtime_version: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserModuleDto {
    pub identity_key: String,
    pub package_identity_key: String,
    pub path: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BrowserDeclarationKindDto {
    Class,
    Metaclass,
    Trait,
    DataProduct,
    DataSum,
    TypeAlias,
    Function,
    Constant,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserDeclarationDto {
    pub identity_key: String,
    pub package_identity_key: String,
    pub module_identity_key: String,
    pub name: String,
    pub kind: BrowserDeclarationKindDto,
}

#[derive(Debug, Clone, Serialize)]
pub enum SignatureUnknownReasonDto {
    NoTypeEvidence,
    MissingInitializer,
    UnannotatedDeclaration,
    DynamicMessageSend,
    OpaqueNative,
    RecursiveFixpoint,
    UncheckedExpression,
    SyntaxError,
    UnderconstrainedTypeVariable,
    InferenceConflict,
    InferenceAmbiguous,
    InferenceBlocked,
    InferenceCancelled,
    InferenceBudgetExceeded,
    SuppressedByInvalidCause,
    ExistentialEscape,
    UnresolvedName { name: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SignatureEvidenceDto {
    Declared {
        basis: String,
    },
    Inferred {
        status: Option<String>,
        origin: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SignatureTypeReferenceDto {
    pub declaration_identity_key: String,
    pub display_label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PublishedTypeFactDto {
    #[serde(rename_all = "camelCase")]
    Known {
        display_text: String,
        references: Vec<SignatureTypeReferenceDto>,
        evidence: SignatureEvidenceDto,
    },
    #[serde(rename_all = "camelCase")]
    Unknown {
        reason: SignatureUnknownReasonDto,
        #[serde(skip_serializing_if = "Option::is_none")]
        display_text: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        evidence: Option<SignatureEvidenceDto>,
    },
    #[serde(rename_all = "camelCase")]
    Dynamic {
        reason: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        display_text: Option<String>,
        #[serde(skip_serializing_if = "Option::is_none")]
        evidence: Option<SignatureEvidenceDto>,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SelectorBaseDto {
    Named { name: String },
    Subscript,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SelectorSlotDto {
    Positional,
    Label { name: String },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CallableSelectorDto {
    pub base: SelectorBaseDto,
    pub kind: String,
    pub slots: Vec<SelectorSlotDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum ParameterContractDto {
    Simple(String),
    Invalid {
        #[serde(rename = "Invalid")]
        invalid: InvalidReasonBoxDto,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct InvalidReasonBoxDto {
    pub reason: SignatureUnknownReasonDto,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CallableParameterViewDto {
    pub ordinal: usize,
    pub local_name: String,
    pub external_label: Option<String>,
    pub rest: String,
    pub contract: ParameterContractDto,
    pub declared_type: PublishedTypeFactDto,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contract_type: Option<PublishedTypeFactDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum ReturnValidationDto {
    Simple(String),
    Satisfied {
        #[serde(rename = "Satisfied")]
        status: String,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind")]
pub enum MemberSignatureViewDto {
    #[serde(rename = "callable", rename_all = "camelCase")]
    Callable {
        side: String,
        selector: CallableSelectorDto,
        parameters: Vec<CallableParameterViewDto>,
        declared_return: PublishedTypeFactDto,
        #[serde(skip_serializing_if = "Option::is_none")]
        inferred_return: Option<PublishedTypeFactDto>,
        return_validation: ReturnValidationDto,
    },
    #[serde(rename = "field", rename_all = "camelCase")]
    Field {
        side: String,
        mutable: bool,
        declared_type: PublishedTypeFactDto,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BrowserMemberKindDto {
    Field,
    VariantField,
    Constructor,
    Method,
    Operator,
    AssociatedType,
    Variant,
    Component,
    StaticCase,
    TypeMember,
    Property,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserMemberDto {
    pub identity_key: String,
    pub owner_identity_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_identity_key: Option<String>,
    pub package_identity_key: String,
    pub module_identity_key: String,
    pub name: String,
    pub kind: BrowserMemberKindDto,
    pub signature: Option<MemberSignatureViewDto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BrowserRelationKindDto {
    Contains,
    ClassInheritance,
    MetaclassInheritance,
    MetaclassOf,
    InstanceOf,
    ProperSubtype,
    TraitConformance,
    TraitRefinement,
    TraitRequirement,
    TraitImplementation,
    MemberOverride,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserRelationDto {
    pub source_identity_key: String,
    pub target_identity_key: String,
    pub kind: BrowserRelationKindDto,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserArtifactProductDto {
    pub identity_key: String,
    pub package_identity_key: String,
    pub kind: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserSnapshotDto {
    pub snapshot_version: String,
    pub packages: Vec<PackageChoiceDto>,
    pub modules: Vec<BrowserModuleDto>,
    pub declarations: Vec<BrowserDeclarationDto>,
    pub members: Vec<BrowserMemberDto>,
    pub relations: Vec<BrowserRelationDto>,
    pub artifact_products: Vec<BrowserArtifactProductDto>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum QueryRequestDto {
    #[serde(rename_all = "camelCase")]
    Semantic {
        expected_snapshot_version: String,
        query: SemanticQueryDto,
    },
    #[serde(rename_all = "camelCase")]
    Artifact {
        expected_snapshot_version: String,
        query: ArtifactProductQueryDto,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SemanticQueryDto {
    #[serde(rename_all = "camelCase")]
    DeclarationLookup {
        declaration_identity_key: String,
    },
    #[serde(rename_all = "camelCase")]
    MemberLookup {
        member_identity_key: String,
    },
    #[serde(rename_all = "camelCase")]
    RelationCheck {
        relation_kind: BrowserRelationKindDto,
        source_identity_key: String,
        target_identity_key: String,
    },
    #[serde(rename_all = "camelCase")]
    ConformanceCheck {
        type_identity_key: String,
        trait_identity_key: String,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ArtifactProductQueryDto {
    #[serde(rename_all = "camelCase")]
    ProductInspection {
        package_identity_key: String,
        product_identity_key: String,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum KnownQueryValueDto {
    #[serde(rename_all = "camelCase")]
    Declaration {
        declaration: BrowserDeclarationDto,
    },
    #[serde(rename_all = "camelCase")]
    Member {
        member: BrowserMemberDto,
    },
    #[serde(rename_all = "camelCase")]
    Relation {
        relation_kind: BrowserRelationKindDto,
        source_identity_key: String,
        target_identity_key: String,
        holds: bool,
    },
    #[serde(rename_all = "camelCase")]
    Conformance {
        type_identity_key: String,
        trait_identity_key: String,
        conforms: bool,
    },
    #[serde(rename_all = "camelCase")]
    ArtifactProduct {
        package_identity_key: String,
        product_identity_key: String,
        value: JsonValue,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum QueryResponseDto {
    #[serde(rename_all = "camelCase")]
    Known {
        snapshot_version: String,
        value: KnownQueryValueDto,
    },
    #[serde(rename_all = "camelCase")]
    Unknown {
        snapshot_version: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Unavailable {
        snapshot_version: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Blocked {
        snapshot_version: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Cancelled {
        snapshot_version: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    BudgetExceeded {
        snapshot_version: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EvaluateCellRequestDto {
    pub request_id: String,
    pub expected_runtime_version: String,
    pub source: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceRangeDto {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticDto {
    pub severity: String,
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub range: Option<SourceRangeDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum RuntimeScalarDto {
    Nil,
    Bool { value: bool },
    Int { value: String },
    Float { value: f64 },
    String { value: String, truncated: bool },
    Symbol { value: String },
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum RuntimeTruncationReasonDto {
    DepthLimit,
    ObjectLimit,
    SlotLimit,
    StringLimit,
    ByteLimit,
    UnsupportedRuntimeKind,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RuntimeValueDto {
    #[serde(rename_all = "camelCase")]
    Scalar { scalar: RuntimeScalarDto },
    #[serde(rename_all = "camelCase")]
    Reference {
        runtime_identity_key: String,
        class_runtime_identity_key: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        display_name: Option<String>,
    },
    #[serde(rename_all = "camelCase")]
    Truncated { reason: RuntimeTruncationReasonDto },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CellResultDto {
    Unit,
    #[serde(rename_all = "camelCase")]
    Value { value: RuntimeValueDto },
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "outcome", rename_all = "camelCase")]
pub enum CellResponseDto {
    #[serde(rename_all = "camelCase")]
    Succeeded {
        runtime_version: String,
        result: CellResultDto,
        diagnostics: Vec<DiagnosticDto>,
    },
    #[serde(rename_all = "camelCase")]
    Failed {
        runtime_version: String,
        diagnostics: Vec<DiagnosticDto>,
    },
    #[serde(rename_all = "camelCase")]
    Cancelled {
        runtime_version: String,
        diagnostics: Vec<DiagnosticDto>,
    },
    #[serde(rename_all = "camelCase")]
    BudgetExceeded {
        runtime_version: String,
        diagnostics: Vec<DiagnosticDto>,
    },
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeClassDto {
    pub runtime_identity_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declaration_identity_key: Option<String>,
    pub display_name: String,
    pub metaclass_runtime_identity_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub superclass_runtime_identity_key: Option<Option<String>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeOwnDataSlotDto {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub member_identity_key: Option<String>,
    pub value: RuntimeValueDto,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeObjectDto {
    pub runtime_identity_key: String,
    pub class_runtime_identity_key: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    pub own_data_slots: Vec<RuntimeOwnDataSlotDto>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeTruncationDto {
    pub object_limit_reached: bool,
    pub slot_limit_reached: bool,
    pub depth_limit_reached: bool,
    pub byte_limit_reached: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeSnapshotDto {
    pub runtime_version: String,
    pub loaded_classes: Vec<RuntimeClassDto>,
    pub objects: Vec<RuntimeObjectDto>,
    pub truncation: RuntimeTruncationDto,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ApiErrorCodeDto {
    InvalidRequest,
    StaleCatalog,
    StaleSnapshot,
    StaleRuntime,
    RequestIdConflict,
    UnknownSession,
    ResourceLimit,
    HostUnavailable,
    ForbiddenOrigin,
    InvalidHost,
    Internal,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiErrorInnerDto {
    pub code: ApiErrorCodeDto,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_snapshot_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_runtime_version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ApiErrorBodyDto {
    pub error: ApiErrorInnerDto,
}
