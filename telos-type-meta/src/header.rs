//! Metadata header, versions, profile, and features.

use crate::fingerprint::Fingerprint128;
use serde::{Deserialize, Serialize};

pub const MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION: u32 = 1;
/// Schema v18 adds exact callable parameter roles and rest contracts, exact rest lanes
/// (`RestModeRef::Positional`, `Labeled`, `Complete`), the declaration-owned
/// `StaticCallContractRef`, `declared_return_type`, and exact callable
/// `is_final`/`is_intrinsic` modifiers on callable records.
/// Current v18 producers publish all of these fields. Bundles older than v18 carry none of
/// them: absence means the fact is unavailable, never defaulted.
/// Schema v19 adds `ScopedTypeNode::TypeMemberProjection`, so type lambdas can carry
/// open projections such as `S::Surface::MapResults<F>`.
/// Schema v16 adds `StaticArgumentRef::Value`, so generic applications can carry static values
/// of the durable value table, and `TypeNode::Exact` for the singleton type of one such value.
/// Schema v17 adds canonical and scoped applications of Type-returning static definitions.
/// Schema v15 reshapes KindNode to classify by proper types (Row, Arrow over ParameterNode,
/// Bound, PackRepr, StaticDomain) and adds TypeNode::TypeForm and BoundType.
/// Schema v14 canonicalizes global Union structural fingerprints over stable
/// child fingerprints, independent of process-local TypeId order. Scoped
/// union ordering remains represented.
/// Schema v13 adds FieldKey heterogeneous Record keys, durable StaticValue DAGs, and static constants.
/// Legacy v12 string Record field names remain readable as Symbol FieldKeys.
/// Schema v12 encodes exact static integers as normalized decimal strings.
/// Legacy numeric integer terms remain readable.
/// Schema v11 preserves declaration, variant, and conformance callable ownership.
/// Legacy declaration-shaped callable owners remain readable.
/// Schema v10 adds structural member presence and anonymous Tuple/Record remainders;
/// v9 adds scoped heterogeneous `RecordFields` arguments; v8 adds a
/// typed static-domain catalog and v7 retains selected source member identity.
/// Schema v20 adds explicit key domains to canonical and scoped Record remainders.
/// Schema v21 adds selector-pattern values in type-member arguments.
/// Schema v22 adds canonical proper-type intersection nodes.
/// Schema v23 preserves the exact rest lane of canonical callable type parameters.
/// Schema v24 preserves exact rest lanes on scoped callable type parameters.
/// Schema v25 preserves explicit structural rest value roles.
/// Schema v26 distinguishes declared structural rest domains from legacy patterns.
/// Schema 27 adds private open kinded positional/labeled lane nodes.
/// Schema 28 retires proper Pack types (`V69` / `V45` / `ABI21` cutover).
/// Schema 29 adds `StaticValueNode::Range` for canonical numeric Range metadata.
/// Schema 30 adds `ScopedTypeNode::ExactCase` for parameterized exact-case aliases.
/// Schema 31 carries existential trait applications and their associated bindings.
/// Schema 32 preserves wildcard selector bases and kinds in pattern arguments.
pub const TYPE_METADATA_SCHEMA_VERSION: u32 = 32;
/// V2 qualifies nominal structural fingerprints by the complete stable declaration identity.
pub const SEMANTIC_MODEL_VERSION: u32 = 2;
pub const NATIVE_SURFACE_SCHEMA_VERSION: u32 = 2;

#[inline]
pub const fn supports_type_metadata_schema(version: u32) -> bool {
    version >= MIN_SUPPORTED_TYPE_METADATA_SCHEMA_VERSION && version <= TYPE_METADATA_SCHEMA_VERSION
}

/// Metadata retention profile.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum MetadataProfile {
    RuntimeMinimal,
    RuntimePublic,
    ToolingDebug,
    Proof,
}

/// Feature section identifier.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct FeatureSectionId(pub Box<str>);

/// Enabled features in this metadata artifact.
#[derive(Clone, Debug, Default, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct MetadataFeatures {
    pub type_lambdas: bool,
    pub record_rows: bool,
    #[serde(default)]
    pub static_domains: bool,
    pub runtime_type_constants: bool,
    pub source_occurrences: bool,
    #[serde(default)]
    pub static_values: bool,
    #[serde(default)]
    pub static_constants: bool,
    #[serde(default)]
    pub static_definitions: bool,
    pub advanced_sections: Box<[FeatureSectionId]>,
}

/// Producer identity (e.g. telosc).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct ProducerIdentity(pub Box<str>);

/// Artifact identity scheme.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub enum ArtifactIdentityScheme {
    V1Standard,
    SessionLocal,
}

/// Root metadata header.
#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize, telos_type_meta_derive::BudgetDecode)]
pub struct SemanticMetadataHeader {
    pub schema_version: u32,
    pub semantic_model_version: u32,
    pub producer: ProducerIdentity,
    pub producer_version: Box<str>,
    pub native_surface_schema_version: u32,
    pub profile: MetadataProfile,
    pub features: MetadataFeatures,
    pub identity_scheme: ArtifactIdentityScheme,
    pub source_fingerprint: Fingerprint128,
    pub interface_fingerprint: Fingerprint128,
}
