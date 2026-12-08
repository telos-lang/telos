//! Query keys, input fingerprints, and product fingerprints.

use crate::identity::{CallableId, DeclarationId, FieldId, ModuleId};
use crate::types::type_member::TypeMemberDeclarationId;
use telos_common::selector::Selector;

/// 128-bit query fingerprint identifying query inputs, evidence, and products.
#[derive(Clone, Copy, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
///
/// Bytes are big-endian so `Ord` matches numeric order of [`Self::as_u128`].
pub struct QueryFingerprint(
    /// Raw big-endian digest bytes.
    pub [u8; 16],
);

impl QueryFingerprint {
    /// All-zero fingerprint; sentinel for absent or empty inputs.
    pub const ZERO: Self = Self([0u8; 16]);

    /// Wraps raw big-endian digest bytes.
    pub const fn new(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// Widens a legacy 64-bit fingerprint into the low eight bytes.
    pub const fn from_u64(v: u64) -> Self {
        let mut bytes = [0u8; 16];
        let be = v.to_be_bytes();
        bytes[8] = be[0];
        bytes[9] = be[1];
        bytes[10] = be[2];
        bytes[11] = be[3];
        bytes[12] = be[4];
        bytes[13] = be[5];
        bytes[14] = be[6];
        bytes[15] = be[7];
        Self(bytes)
    }

    /// Builds a fingerprint from a 128-bit digest value.
    pub const fn from_u128(v: u128) -> Self {
        Self(v.to_be_bytes())
    }

    /// Returns the digest as a 128-bit integer.
    pub const fn as_u128(&self) -> u128 {
        u128::from_be_bytes(self.0)
    }

    /// Returns the raw big-endian digest bytes.
    pub const fn as_bytes(&self) -> &[u8; 16] {
        &self.0
    }

    /// Returns the low 64 bits; lossy, for diagnostics and legacy callers only.
    pub const fn raw(&self) -> u64 {
        let mut b = [0u8; 8];
        b[0] = self.0[8];
        b[1] = self.0[9];
        b[2] = self.0[10];
        b[3] = self.0[11];
        b[4] = self.0[12];
        b[5] = self.0[13];
        b[6] = self.0[14];
        b[7] = self.0[15];
        u64::from_be_bytes(b)
    }
}

impl std::fmt::Debug for QueryFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "QueryFingerprint(")?;
        for b in &self.0 {
            write!(f, "{:02x}", b)?;
        }
        write!(f, ")")
    }
}

impl std::fmt::Display for QueryFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for b in &self.0 {
            write!(f, "{:02x}", b)?;
        }
        Ok(())
    }
}

/// Fingerprint representing the input parameters to a query evaluation.
#[derive(Clone, Copy, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct InputFingerprint(
    /// Underlying 128-bit fingerprint.
    pub QueryFingerprint,
);

impl InputFingerprint {
    /// All-zero fingerprint; sentinel for absent or empty inputs.
    pub const ZERO: Self = Self(QueryFingerprint::ZERO);

    /// Widens a legacy 64-bit fingerprint value.
    pub const fn new(value: u64) -> Self {
        Self(QueryFingerprint::from_u64(value))
    }

    /// Wraps a 128-bit query fingerprint.
    pub const fn from_fingerprint(fp: QueryFingerprint) -> Self {
        Self(fp)
    }

    /// Returns the underlying 128-bit fingerprint.
    pub const fn fingerprint(self) -> QueryFingerprint {
        self.0
    }

    /// Returns the low 64 bits; lossy, for diagnostics and legacy callers only.
    pub const fn raw(self) -> u64 {
        self.0.raw()
    }
}

impl std::fmt::Debug for InputFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "InputFingerprint({})", self.0)
    }
}

impl std::fmt::Display for InputFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<QueryFingerprint> for InputFingerprint {
    fn from(fp: QueryFingerprint) -> Self {
        Self(fp)
    }
}

impl From<InputFingerprint> for QueryFingerprint {
    fn from(fp: InputFingerprint) -> Self {
        fp.0
    }
}

/// Fingerprint representing the content or result of a computed query product.
#[derive(Clone, Copy, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ProductFingerprint(
    /// Underlying 128-bit fingerprint.
    pub QueryFingerprint,
);

impl ProductFingerprint {
    /// All-zero fingerprint; sentinel for absent or empty inputs.
    pub const ZERO: Self = Self(QueryFingerprint::ZERO);

    /// Widens a legacy 64-bit fingerprint value.
    pub const fn new(value: u64) -> Self {
        Self(QueryFingerprint::from_u64(value))
    }

    /// Wraps a 128-bit query fingerprint.
    pub const fn from_fingerprint(fp: QueryFingerprint) -> Self {
        Self(fp)
    }

    /// Returns the underlying 128-bit fingerprint.
    pub const fn fingerprint(self) -> QueryFingerprint {
        self.0
    }

    /// Returns the low 64 bits; lossy, for diagnostics and legacy callers only.
    pub const fn raw(self) -> u64 {
        self.0.raw()
    }
}

impl std::fmt::Debug for ProductFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ProductFingerprint({})", self.0)
    }
}

impl std::fmt::Display for ProductFingerprint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<QueryFingerprint> for ProductFingerprint {
    fn from(fp: QueryFingerprint) -> Self {
        Self(fp)
    }
}

impl From<ProductFingerprint> for QueryFingerprint {
    fn from(fp: ProductFingerprint) -> Self {
        fp.0
    }
}

/// Exact inherent-witness lookup owned by one admitted conformance
/// requirement. This identity is session-local/open-world; it is intentionally
/// not a portable artifact key.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EffectiveWitnessRouteKey {
    pub head: crate::identity::ConformanceHeadId,
    pub requirement: crate::traits::TraitRequirementId,
}

/// Strongly-typed key identifying a semantic database query product.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum QueryKey {
    ParsedModule(ModuleId),
    UnlinkedInterface(ModuleId),
    ResolvedImports(ModuleId),
    LinkedInterface(ModuleId),
    DeclarationShell(DeclarationId),
    SemanticComponent(ModuleId),
    DeclarationSurface(DeclarationId),
    TraitHeader(DeclarationId),
    TraitSurface(DeclarationId),
    ConformanceDispatch(crate::identity::ConformanceHeadId),
    /// Exact inherent witness route, including proven absence.
    EffectiveWitnessRoute(EffectiveWitnessRouteKey),
    TraitDispatchBucket(crate::trait_dispatch::TraitDispatchBucketKey),
    /// Source-owned, body-independent catalog whose fingerprint changes when
    /// this module can contribute a new/changed conformance candidate.
    ConformanceCandidateCatalog(ModuleId),
    /// Context-independent canonical proof query for one exact generic
    /// conformance proposition. Lexical assumptions are never part of this
    /// cached product; callers retain contextual evidence on their owner.
    GenericConformance(crate::generic_evidence::GenericConformanceKey),
    /// Canonical accepted source definition for one callable.
    CallableDefinition(CallableId),
    HierarchyEdge(DeclarationId),
    FieldSignature(FieldId),
    /// Canonical owner-scoped constructor/initializer path set.
    ConstructorInitialization(DeclarationId),
    CallableDeclarationContract(CallableId),
    CallableSignature(CallableId),
    CallableBody(CallableId),
    CallableEffects(CallableId),
    CallableControl(CallableId),
    CallableTermination(CallableId),
    CallableContracts(CallableId),
    /// Canonical semantic evidence for one executable attribute argument.
    AttributeArgument(crate::attribute_analysis::AttributeArgumentId),
    /// Canonical declaration-scoped attribute publication product.
    AttributePublication(DeclarationId),
    VerificationConditions(CallableId),
    SourceStructure(ModuleId),
    SourceFormalAttachment(CallableId),
    AdvisoryCallable(CallableId),
    AdvisoryModule(ModuleId),
    ModuleDiagnostics(ModuleId),
    ModuleMetadata(ModuleId),
    DataDeclaration(DeclarationId),
    EnumDeclaration(DeclarationId),
    EnumRequirements(DeclarationId),
    /// Checked source declaration for one type member, keyed by stable owner/selector identity.
    TypeMemberDeclaration(TypeMemberDeclarationId),
    /// Source-structural case membership, available before checked signatures.
    StaticDomainCaseCatalog(crate::identity::StaticDomainDeclarationId),
    /// Checked constructor contract for one stable static-case identity.
    StaticCaseSignature(crate::identity::StaticCaseId),
    /// Checked associated static-domain declaration, keyed independently of owner specialization.
    AssociatedStaticDomainDeclaration(crate::identity::AssociatedStaticDomainDeclarationId),
    AssociatedSurface(DeclarationId),
    ResolvedImport(telos_modules::identity::ImportSiteId),
    LinkedName(ModuleId, String),
    PublicExport(ModuleId, String),
    /// Aggregate index of all internal behavior routes owned by one module.
    ModuleBehaviorCatalog(ModuleId),
    /// Exact internal behavior route, including negative lookups, for one selector.
    ModuleBehaviorRoute(ModuleId, Selector),
    /// Canonical checked static definition product.
    StaticDefinition(DeclarationId),
    /// Canonical checked compile-time constant product.
    StaticConstant(crate::static_constant::StaticConstantId),
    /// Pre-type, source-only module binding identities and phases.
    ModuleStaticBindingCatalog(ModuleId),
    /// Checked ordinary module binding facts used by static-body analysis.
    ModuleStaticBindings(ModuleId),
    /// Ordinary-checker facts and evaluator layout for one static body.
    CheckedStaticBody(crate::static_definition::StaticBodyId),
    /// Session-local guarded-rule discovery, including empty selector sets.
    DerivedDispatchCandidates(Selector, crate::identity::DispatchSide),
    ConformanceDiscovery(crate::impls::ConformanceDiscoveryKey),
}

/// Stable observability classification for every semantic database query.
///
/// Keep this mapping exhaustive with `QueryKey::kind`: adding a query key must
/// require an explicit classification here.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum QueryKind {
    ParsedModule,
    UnlinkedInterface,
    ResolvedImports,
    LinkedInterface,
    DeclarationShell,
    SemanticComponent,
    DeclarationSurface,
    TraitHeader,
    TraitSurface,
    ConformanceDispatch,
    EffectiveWitnessRoute,
    TraitDispatchBucket,
    ConformanceCandidateCatalog,
    GenericConformance,
    CallableDefinition,
    HierarchyEdge,
    FieldSignature,
    ConstructorInitialization,
    CallableDeclarationContract,
    CallableSignature,
    CallableBody,
    CallableEffects,
    CallableControl,
    CallableTermination,
    CallableContracts,
    AttributeArgument,
    AttributePublication,
    VerificationConditions,
    SourceStructure,
    SourceFormalAttachment,
    AdvisoryCallable,
    AdvisoryModule,
    ModuleDiagnostics,
    ModuleMetadata,
    DataDeclaration,
    EnumDeclaration,
    EnumRequirements,
    TypeMemberDeclaration,
    StaticDomainCaseCatalog,
    StaticCaseSignature,
    AssociatedStaticDomainDeclaration,
    AssociatedSurface,
    ResolvedImport,
    LinkedName,
    PublicExport,
    ModuleBehaviorCatalog,
    ModuleBehaviorRoute,
    StaticDefinition,
    StaticConstant,
    ModuleStaticBindingCatalog,
    ModuleStaticBindings,
    CheckedStaticBody,
    DerivedDispatchCandidates,
    ConformanceDiscovery,
}

impl QueryKind {
    /// Stable inventory used by artifact policy and query-metrics coverage.
    ///
    /// Keep this list in one-to-one correspondence with [`QueryKey::kind`].
    /// The artifact policy is also an exhaustive match, so adding a new query
    /// requires choosing its persistence disposition explicitly.
    pub const ALL: [Self; 54] = [
        Self::ParsedModule,
        Self::UnlinkedInterface,
        Self::ResolvedImports,
        Self::LinkedInterface,
        Self::DeclarationShell,
        Self::SemanticComponent,
        Self::DeclarationSurface,
        Self::TraitHeader,
        Self::TraitSurface,
        Self::ConformanceDispatch,
        Self::EffectiveWitnessRoute,
        Self::TraitDispatchBucket,
        Self::ConformanceCandidateCatalog,
        Self::GenericConformance,
        Self::CallableDefinition,
        Self::HierarchyEdge,
        Self::FieldSignature,
        Self::ConstructorInitialization,
        Self::CallableDeclarationContract,
        Self::CallableSignature,
        Self::CallableBody,
        Self::CallableEffects,
        Self::CallableControl,
        Self::CallableTermination,
        Self::CallableContracts,
        Self::AttributeArgument,
        Self::AttributePublication,
        Self::VerificationConditions,
        Self::SourceStructure,
        Self::SourceFormalAttachment,
        Self::AdvisoryCallable,
        Self::AdvisoryModule,
        Self::ModuleDiagnostics,
        Self::ModuleMetadata,
        Self::DataDeclaration,
        Self::EnumDeclaration,
        Self::EnumRequirements,
        Self::TypeMemberDeclaration,
        Self::StaticDomainCaseCatalog,
        Self::StaticCaseSignature,
        Self::AssociatedStaticDomainDeclaration,
        Self::AssociatedSurface,
        Self::ResolvedImport,
        Self::LinkedName,
        Self::PublicExport,
        Self::ModuleBehaviorCatalog,
        Self::ModuleBehaviorRoute,
        Self::StaticDefinition,
        Self::StaticConstant,
        Self::ModuleStaticBindingCatalog,
        Self::ModuleStaticBindings,
        Self::CheckedStaticBody,
        Self::DerivedDispatchCandidates,
        Self::ConformanceDiscovery,
    ];

    pub const fn count() -> usize {
        Self::ALL.len()
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ParsedModule => "parsed_module",
            Self::UnlinkedInterface => "unlinked_interface",
            Self::ResolvedImports => "resolved_imports",
            Self::LinkedInterface => "linked_interface",
            Self::DeclarationShell => "declaration_shell",
            Self::SemanticComponent => "semantic_component",
            Self::DeclarationSurface => "declaration_surface",
            Self::TraitHeader => "trait_header",
            Self::TraitSurface => "trait_surface",
            Self::ConformanceDispatch => "conformance_dispatch",
            Self::EffectiveWitnessRoute => "effective_witness_route",
            Self::TraitDispatchBucket => "trait_dispatch_bucket",
            Self::ConformanceCandidateCatalog => "conformance_candidate_catalog",
            Self::GenericConformance => "generic_conformance",
            Self::CallableDefinition => "callable_definition",
            Self::HierarchyEdge => "hierarchy_edge",
            Self::FieldSignature => "field_signature",
            Self::ConstructorInitialization => "constructor_initialization",
            Self::CallableDeclarationContract => "callable_declaration_contract",
            Self::CallableSignature => "callable_signature",
            Self::CallableBody => "callable_body",
            Self::CallableEffects => "callable_effects",
            Self::CallableControl => "callable_control",
            Self::CallableTermination => "callable_termination",
            Self::CallableContracts => "callable_contracts",
            Self::AttributeArgument => "attribute_argument",
            Self::AttributePublication => "attribute_publication",
            Self::VerificationConditions => "verification_conditions",
            Self::SourceStructure => "source_structure",
            Self::SourceFormalAttachment => "source_formal_attachment",
            Self::AdvisoryCallable => "advisory_callable",
            Self::AdvisoryModule => "advisory_module",
            Self::ModuleDiagnostics => "module_diagnostics",
            Self::ModuleMetadata => "module_metadata",
            Self::DataDeclaration => "data_declaration",
            Self::EnumDeclaration => "enum_declaration",
            Self::EnumRequirements => "enum_requirements",
            Self::TypeMemberDeclaration => "type_member_declaration",
            Self::StaticDomainCaseCatalog => "static_domain_case_catalog",
            Self::StaticCaseSignature => "static_case_signature",
            Self::AssociatedStaticDomainDeclaration => "associated_static_domain_declaration",
            Self::AssociatedSurface => "associated_surface",
            Self::ResolvedImport => "resolved_import",
            Self::LinkedName => "linked_name",
            Self::PublicExport => "public_export",
            Self::ModuleBehaviorCatalog => "module_behavior_catalog",
            Self::ModuleBehaviorRoute => "module_behavior_route",
            Self::StaticDefinition => "static_definition",
            Self::StaticConstant => "static_constant",
            Self::ModuleStaticBindingCatalog => "module_static_binding_catalog",
            Self::ModuleStaticBindings => "module_static_bindings",
            Self::CheckedStaticBody => "checked_static_body",
            Self::DerivedDispatchCandidates => "derived_dispatch_candidates",
            Self::ConformanceDiscovery => "conformance_discovery",
        }
    }
}

impl QueryKey {
    pub const fn kind(&self) -> QueryKind {
        match self {
            Self::ParsedModule(_) => QueryKind::ParsedModule,
            Self::UnlinkedInterface(_) => QueryKind::UnlinkedInterface,
            Self::ResolvedImports(_) => QueryKind::ResolvedImports,
            Self::LinkedInterface(_) => QueryKind::LinkedInterface,
            Self::DeclarationShell(_) => QueryKind::DeclarationShell,
            Self::SemanticComponent(_) => QueryKind::SemanticComponent,
            Self::DeclarationSurface(_) => QueryKind::DeclarationSurface,
            Self::TraitHeader(_) => QueryKind::TraitHeader,
            Self::TraitSurface(_) => QueryKind::TraitSurface,
            Self::ConformanceDispatch(_) => QueryKind::ConformanceDispatch,
            Self::EffectiveWitnessRoute(_) => QueryKind::EffectiveWitnessRoute,
            Self::TraitDispatchBucket(_) => QueryKind::TraitDispatchBucket,
            Self::ConformanceCandidateCatalog(_) => QueryKind::ConformanceCandidateCatalog,
            Self::GenericConformance(_) => QueryKind::GenericConformance,
            Self::CallableDefinition(_) => QueryKind::CallableDefinition,
            Self::HierarchyEdge(_) => QueryKind::HierarchyEdge,
            Self::FieldSignature(_) => QueryKind::FieldSignature,
            Self::ConstructorInitialization(_) => QueryKind::ConstructorInitialization,
            Self::CallableDeclarationContract(_) => QueryKind::CallableDeclarationContract,
            Self::CallableSignature(_) => QueryKind::CallableSignature,
            Self::CallableBody(_) => QueryKind::CallableBody,
            Self::CallableEffects(_) => QueryKind::CallableEffects,
            Self::CallableControl(_) => QueryKind::CallableControl,
            Self::CallableTermination(_) => QueryKind::CallableTermination,
            Self::CallableContracts(_) => QueryKind::CallableContracts,
            Self::AttributeArgument(_) => QueryKind::AttributeArgument,
            Self::AttributePublication(_) => QueryKind::AttributePublication,
            Self::VerificationConditions(_) => QueryKind::VerificationConditions,
            Self::SourceStructure(_) => QueryKind::SourceStructure,
            Self::SourceFormalAttachment(_) => QueryKind::SourceFormalAttachment,
            Self::AdvisoryCallable(_) => QueryKind::AdvisoryCallable,
            Self::AdvisoryModule(_) => QueryKind::AdvisoryModule,
            Self::ModuleDiagnostics(_) => QueryKind::ModuleDiagnostics,
            Self::ModuleMetadata(_) => QueryKind::ModuleMetadata,
            Self::DataDeclaration(_) => QueryKind::DataDeclaration,
            Self::EnumDeclaration(_) => QueryKind::EnumDeclaration,
            Self::EnumRequirements(_) => QueryKind::EnumRequirements,
            Self::TypeMemberDeclaration(_) => QueryKind::TypeMemberDeclaration,
            Self::StaticDomainCaseCatalog(_) => QueryKind::StaticDomainCaseCatalog,
            Self::StaticCaseSignature(_) => QueryKind::StaticCaseSignature,
            Self::AssociatedStaticDomainDeclaration(_) => QueryKind::AssociatedStaticDomainDeclaration,
            Self::AssociatedSurface(_) => QueryKind::AssociatedSurface,
            Self::ResolvedImport(_) => QueryKind::ResolvedImport,
            Self::LinkedName(_, _) => QueryKind::LinkedName,
            Self::PublicExport(_, _) => QueryKind::PublicExport,
            Self::ModuleBehaviorCatalog(_) => QueryKind::ModuleBehaviorCatalog,
            Self::ModuleBehaviorRoute(_, _) => QueryKind::ModuleBehaviorRoute,
            Self::StaticDefinition(_) => QueryKind::StaticDefinition,
            Self::StaticConstant(_) => QueryKind::StaticConstant,
            Self::ModuleStaticBindingCatalog(_) => QueryKind::ModuleStaticBindingCatalog,
            Self::ModuleStaticBindings(_) => QueryKind::ModuleStaticBindings,
            Self::CheckedStaticBody(_) => QueryKind::CheckedStaticBody,
            Self::DerivedDispatchCandidates(..) => QueryKind::DerivedDispatchCandidates,
            Self::ConformanceDiscovery(_) => QueryKind::ConformanceDiscovery,
        }
    }

    pub fn clone_with_allocation_budget(
        &self,
        allocations: &mut telos_type_meta::allocation::AllocationBudget,
    ) -> Result<Self, telos_type_meta::allocation::AllocationError> {
        allocations.reserve_bytes(std::mem::size_of::<Self>())?;
        Ok(self.clone())
    }
}
