//! Portable, typed test-registration catalog.
//!
//! Unlike the class-oriented V1 catalog this wire product separates stable
//! logical identity (`StableTestId`) from build-generation identity
//! (`ArtifactIdentity`) and artifact-bound execution authority (`TestEntryId`),
//! while retaining primary registration kinds, callable shapes, and folded
//! common policies (`@tag`, `@timeout`, `@isolate`, `@skip`).

use crate::codec::{BinaryReader, BinaryWriter};
use crate::digest::{
    ArtifactDigest, ArtifactHasher, DOMAIN_SOURCE_TEST_ID, DOMAIN_TEST_ARTIFACT_IDENTITY, DOMAIN_TEST_ENTRY_ID, DOMAIN_TEST_ID, DOMAIN_TEST_ID_V2,
};
use crate::error::{ArtifactError, ValidationError};
use crate::limits::ValidationLimits;

pub const TEST_CATALOG_V2_SCHEMA_V1: u32 = 1;
pub const TEST_CATALOG_V2_SCHEMA_V2: u32 = 2;
pub const TEST_CATALOG_V2_SCHEMA_V3: u32 = 3;
/// Adds the standalone executable `Example` registration kind and distinct
/// package-example/package-benchmark target roles while retaining the V3
/// artifact identity and policy layout.
pub const TEST_CATALOG_V2_SCHEMA_V4: u32 = 4;
/// Adds optional module-level `@!suite("name")` reporting/filter override on
/// each catalog row while retaining V4 target roles, kinds, and identity layout.
pub const TEST_CATALOG_V2_SCHEMA_V5: u32 = 5;
const MAX_FIELD_BYTES: usize = 4096;
const MAX_SUITE_NAME_BYTES: usize = 128;
const MAX_TAGS_PER_TEST: usize = 256;

pub const TEST_EXECUTION_PROTOCOL_V1: u32 = 1;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TestExecutionCapability {
    LegacyHarnessV1,
    CatalogPlanningV1,
    DirectEntriesV2,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SelectedTestEntryRequestV1 {
    pub stable_test_id: StableTestId,
    pub test_entry_id: TestEntryId,
    pub ordinal: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestExecutionRequestV1 {
    pub protocol_version: u32,
    pub run_identity: String,
    pub artifact_identity: ArtifactIdentity,
    pub target_identity: TestTargetIdentityV2,
    pub root_seed: i64,
    pub selected: Vec<SelectedTestEntryRequestV1>,
}

/// Schedule-independent deterministic per-instance seed derived solely from
/// root run seed, `StableTestId`, and execution ordinal.
pub fn derive_test_instance_seed(root_seed: i64, test_id: &StableTestId, ordinal: u64) -> u64 {
    let mut h = ArtifactHasher::new_domain("telos.telosc.test-instance-seed.v1");
    h.write(&root_seed.to_le_bytes());
    h.write(&test_id.0);
    h.write_u64(ordinal);
    let digest = h.finalize();
    u64::from_le_bytes(digest.as_bytes()[..8].try_into().expect("8-byte slice"))
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum TestRegistrationKindV2 {
    Test = 0,
    Property = 1,
    Bench = 2,
    Example = 3,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum TestIsolationV2 {
    InProcess = 0,
    VirtualMachine = 1,
    Subprocess = 2,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum TestTargetRoleV2 {
    LibraryUnit,
    BinaryUnit(String),
    Integration(String),
    Example(String),
    Bench(String),
}

impl TestTargetRoleV2 {
    fn write_hash(&self, h: &mut ArtifactHasher) {
        match self {
            Self::LibraryUnit => h.write_u8(0),
            Self::BinaryUnit(name) => {
                h.write_u8(1);
                h.write_u32(name.len() as u32);
                h.write(name.as_bytes());
            }
            Self::Integration(name) => {
                h.write_u8(2);
                h.write_u32(name.len() as u32);
                h.write(name.as_bytes());
            }
            Self::Example(name) => {
                h.write_u8(3);
                h.write_u32(name.len() as u32);
                h.write(name.as_bytes());
            }
            Self::Bench(name) => {
                h.write_u8(4);
                h.write_u32(name.len() as u32);
                h.write(name.as_bytes());
            }
        }
    }

    pub fn display_role(&self) -> String {
        match self {
            Self::LibraryUnit => "lib".to_string(),
            Self::BinaryUnit(name) => format!("bin:{name}"),
            Self::Integration(name) => format!("test:{name}"),
            Self::Example(name) => format!("example:{name}"),
            Self::Bench(name) => format!("bench:{name}"),
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TestTargetIdentityV2 {
    pub package_digest: [u8; 32],
    pub role: TestTargetRoleV2,
}

impl TestTargetIdentityV2 {
    fn write_hash(&self, h: &mut ArtifactHasher) {
        h.write(&self.package_digest);
        self.role.write_hash(h);
    }
}

/// Concrete build-generation identity of one cataloged artifact.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ArtifactIdentity(pub [u8; 32]);

impl ArtifactIdentity {
    #[allow(clippy::too_many_arguments)]
    pub fn derive_compiler(
        package_digest: &[u8; 32],
        target: &TestTargetIdentityV2,
        source_digest: &ArtifactDigest,
        interface_digest: &ArtifactDigest,
        semantic_digest: &ArtifactDigest,
        query_digest: &ArtifactDigest,
        metadata_digest: &ArtifactDigest,
        artifact_fingerprint: &[u8; 16],
    ) -> Self {
        let mut h = ArtifactHasher::new_domain(DOMAIN_TEST_ARTIFACT_IDENTITY);
        h.write_u8(0);
        h.write(package_digest);
        target.write_hash(&mut h);
        h.write(source_digest.as_bytes());
        h.write(interface_digest.as_bytes());
        h.write(semantic_digest.as_bytes());
        h.write(query_digest.as_bytes());
        h.write(metadata_digest.as_bytes());
        h.write(artifact_fingerprint);
        Self(*h.finalize().as_bytes())
    }

    pub fn with_executable(&self, executable_digest: &ArtifactDigest) -> Self {
        let mut h = ArtifactHasher::new_domain(DOMAIN_TEST_ARTIFACT_IDENTITY);
        h.write_u8(1);
        h.write(&self.0);
        h.write(executable_digest.as_bytes());
        Self(*h.finalize().as_bytes())
    }

    pub fn to_hex(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

/// Stable logical test identity independent of artifact bytes and occurrence order.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StableTestId(pub [u8; 16]);

impl StableTestId {
    pub fn derive(target: &TestTargetIdentityV2, kind: TestRegistrationKindV2, module: &str, owner: &str, selector: &str) -> Self {
        let mut h = ArtifactHasher::new_domain(DOMAIN_TEST_ID_V2);
        target.write_hash(&mut h);
        h.write_u8(kind as u8);
        for part in [module, owner, selector] {
            h.write_u32(part.len() as u32);
            h.write(part.as_bytes());
        }
        let digest: ArtifactDigest = h.finalize();
        let mut id = [0; 16];
        id.copy_from_slice(&digest.as_bytes()[..16]);
        Self(id)
    }

    /// Stable logical identity for one package-relative source/toolchain fixture.
    ///
    /// This deliberately shares the opaque TestId type with runtime
    /// registrations while using a separate hash domain, so the two lanes can
    /// participate in common history/sharding without ever colliding.
    pub fn derive_source(package: &str, version: &str, path: &[String]) -> Self {
        let package_digest = crate::identity::TeloscPackageIdentity::Package {
            package: package.into(),
            version: version.into(),
        }
        .digest();
        let mut h = ArtifactHasher::new_domain(DOMAIN_SOURCE_TEST_ID);
        h.write(package_digest.as_bytes());
        h.write_u32(u32::try_from(path.len()).expect("source test path depth fits u32"));
        for component in path {
            h.write_u32(u32::try_from(component.len()).expect("source test path component length fits u32"));
            h.write(component.as_bytes());
        }
        let digest = h.finalize();
        let mut id = [0; 16];
        id.copy_from_slice(&digest.as_bytes()[..16]);
        Self(id)
    }

    /// Lowercase hexadecimal rendering used by host-side planning, history, and listing.
    pub fn to_hex(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

/// Artifact-local execution entry identity bound to one concrete build generation.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TestEntryId(pub [u8; 16]);

impl TestEntryId {
    pub fn derive(artifact: &ArtifactIdentity, test_id: &StableTestId, adapter: &str) -> Self {
        let mut h = ArtifactHasher::new_domain(DOMAIN_TEST_ENTRY_ID);
        h.write(&artifact.0);
        h.write(&test_id.0);
        h.write_u32(adapter.len() as u32);
        h.write(adapter.as_bytes());
        let digest: ArtifactDigest = h.finalize();
        let mut id = [0; 16];
        id.copy_from_slice(&digest.as_bytes()[..16]);
        Self(id)
    }

    pub fn to_hex(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

/// Legacy V1/V2 registration digest helper retained for backward-compatible
/// decoding of older catalog payloads.
fn derive_legacy_registration_id(package: &[u8; 32], kind: TestRegistrationKindV2, module: &str, owner: &str, selector: &str, occurrence: u32) -> [u8; 16] {
    let mut h = ArtifactHasher::new_domain(DOMAIN_TEST_ID);
    h.write(package);
    h.write_u8(kind as u8);
    for part in [module, owner, selector] {
        h.write_u32(part.len() as u32);
        h.write(part.as_bytes());
    }
    h.write_u32(occurrence);
    let digest: ArtifactDigest = h.finalize();
    let mut id = [0; 16];
    id.copy_from_slice(&digest.as_bytes()[..16]);
    id
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestCatalogEntryInputV2 {
    pub kind: TestRegistrationKindV2,
    pub module: String,
    pub suite: Option<String>,
    pub owner: String,
    pub selector: String,
    pub occurrence: u32,
    pub parameter_count: u32,
    pub tags: Vec<String>,
    pub timeout_nanoseconds: Option<u64>,
    pub isolation: Option<TestIsolationV2>,
    pub skip_reason: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestCatalogEntryV2 {
    pub test_id: StableTestId,
    pub entry_id: TestEntryId,
    pub kind: TestRegistrationKindV2,
    pub module: String,
    pub suite: Option<String>,
    pub owner: String,
    pub selector: String,
    pub occurrence: u32,
    pub parameter_count: u32,
    pub tags: Vec<String>,
    pub timeout_nanoseconds: Option<u64>,
    pub isolation: Option<TestIsolationV2>,
    pub skip_reason: Option<String>,
}

impl TestCatalogEntryV2 {
    pub fn adapter_identity(&self) -> String {
        format!(
            "direct:v1:{}:{}:{}:{}:{}",
            self.kind as u8, self.module, self.owner, self.selector, self.parameter_count
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestCatalogSectionV2 {
    pub schema_version: u32,
    pub target: TestTargetIdentityV2,
    pub artifact_identity: ArtifactIdentity,
    pub registrations: Vec<TestCatalogEntryV2>,
}

impl TestCatalogSectionV2 {
    /// Reads the typed catalog from an artifact without decoding its program.
    pub fn read_from_artifact(bytes: &[u8], limits: &ValidationLimits) -> Result<Option<Self>, ArtifactError> {
        let view = crate::container::TeloscContainerView::parse(bytes, limits)?;
        view.get_section(crate::section::SectionKind::TestCatalogV2)
            .map(|payload| Self::decode(payload, limits))
            .transpose()
    }

    pub fn from_entries(package_digest: [u8; 32], entries: impl IntoIterator<Item = (TestRegistrationKindV2, String, String, String, u32, u32)>) -> Self {
        let target = TestTargetIdentityV2 {
            package_digest,
            role: TestTargetRoleV2::Integration("default".to_string()),
        };
        let artifact_identity = ArtifactIdentity(package_digest);
        Self::from_target_entries(
            target,
            artifact_identity,
            entries
                .into_iter()
                .map(|(kind, module, owner, selector, occurrence, parameter_count)| TestCatalogEntryInputV2 {
                    kind,
                    module,
                    suite: None,
                    owner,
                    selector,
                    occurrence,
                    parameter_count,
                    tags: Vec::new(),
                    timeout_nanoseconds: None,
                    isolation: None,
                    skip_reason: None,
                }),
        )
    }

    pub fn from_target_entries(
        target: TestTargetIdentityV2,
        artifact_identity: ArtifactIdentity,
        entries: impl IntoIterator<Item = TestCatalogEntryInputV2>,
    ) -> Self {
        let mut rows: Vec<_> = entries.into_iter().collect();
        rows.sort_by(|a, b| {
            (&a.module, &a.owner, &a.selector, a.occurrence, a.kind, a.parameter_count).cmp(&(
                &b.module,
                &b.owner,
                &b.selector,
                b.occurrence,
                b.kind,
                b.parameter_count,
            ))
        });
        rows.dedup();
        let registrations = rows
            .into_iter()
            .map(|mut input| {
                input.tags.sort();
                input.tags.dedup();
                let test_id = StableTestId::derive(&target, input.kind, &input.module, &input.owner, &input.selector);
                let mut entry = TestCatalogEntryV2 {
                    test_id,
                    entry_id: TestEntryId([0; 16]),
                    kind: input.kind,
                    module: input.module,
                    suite: input.suite,
                    owner: input.owner,
                    selector: input.selector,
                    occurrence: input.occurrence,
                    parameter_count: input.parameter_count,
                    tags: input.tags,
                    timeout_nanoseconds: input.timeout_nanoseconds,
                    isolation: input.isolation,
                    skip_reason: input.skip_reason,
                };
                entry.entry_id = TestEntryId::derive(&artifact_identity, &entry.test_id, &entry.adapter_identity());
                entry
            })
            .collect();
        Self {
            schema_version: TEST_CATALOG_V2_SCHEMA_V5,
            target,
            artifact_identity,
            registrations,
        }
    }

    /// Returns an equivalent catalog rebound to a new `artifact_identity`.
    ///
    /// V3+ catalogs carry an explicit artifact-local entry identity. Rebinding
    /// therefore preserves the logical TestId and rotates TestEntryId. V1/V2
    /// predate that split: their single package-bound registration id is both
    /// logical and executable identity, so rebinding must preserve the legacy
    /// schema and bytes rather than silently upgrading them.
    pub fn with_artifact_identity(&self, artifact_identity: ArtifactIdentity) -> Self {
        if self.schema_version < TEST_CATALOG_V2_SCHEMA_V3 {
            return self.clone();
        }
        let registrations = self
            .registrations
            .iter()
            .cloned()
            .map(|mut entry| {
                entry.entry_id = TestEntryId::derive(&artifact_identity, &entry.test_id, &entry.adapter_identity());
                entry
            })
            .collect();
        Self {
            schema_version: self.schema_version,
            target: self.target.clone(),
            artifact_identity,
            registrations,
        }
    }

    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.schema_version < TEST_CATALOG_V2_SCHEMA_V3
            && (!matches!(&self.target.role, TestTargetRoleV2::Integration(name) if name == "default")
                || self.artifact_identity != ArtifactIdentity(self.target.package_digest))
        {
            return Err(ValidationError::ReferentialIntegrity(
                "test catalog v2 legacy schemas require the implicit default integration target and package-bound artifact identity".into(),
            )
            .into());
        }
        if self.schema_version < TEST_CATALOG_V2_SCHEMA_V4 && matches!(&self.target.role, TestTargetRoleV2::Example(_) | TestTargetRoleV2::Bench(_)) {
            return Err(ValidationError::ReferentialIntegrity("test catalog v2 example/bench target roles require schema v4 or newer".into()).into());
        }
        match &self.target.role {
            TestTargetRoleV2::LibraryUnit => {}
            TestTargetRoleV2::BinaryUnit(name) | TestTargetRoleV2::Integration(name) | TestTargetRoleV2::Example(name) | TestTargetRoleV2::Bench(name) => {
                if name.is_empty() || name.len() > MAX_FIELD_BYTES {
                    return Err(ValidationError::ReferentialIntegrity("test catalog v2 target name is empty or too long".into()).into());
                }
            }
        }
        if self.registrations.len() > limits.max_semantic_entries_per_family {
            return Err(ValidationError::ReferentialIntegrity("test catalog v2 exceeds the entry limit".into()).into());
        }
        let mut previous = None;
        let mut callable_keys = std::collections::BTreeSet::new();
        let mut test_ids = std::collections::BTreeSet::new();
        let mut entry_ids = std::collections::BTreeSet::new();
        for row in &self.registrations {
            if row.kind == TestRegistrationKindV2::Example && self.schema_version < TEST_CATALOG_V2_SCHEMA_V4 {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 Example registrations require schema v4 or newer".into()).into());
            }
            match row.kind {
                TestRegistrationKindV2::Test | TestRegistrationKindV2::Example | TestRegistrationKindV2::Bench if row.parameter_count != 0 => {
                    return Err(ValidationError::ReferentialIntegrity("test catalog v2 test/example/bench registrations must be nullary".into()).into());
                }
                TestRegistrationKindV2::Property if row.parameter_count == 0 => {
                    return Err(ValidationError::ReferentialIntegrity(
                        "test catalog v2 property registrations must declare at least one generated parameter".into(),
                    )
                    .into());
                }
                _ => {}
            }
            let key = (&row.module, &row.owner, &row.selector, row.occurrence, row.kind, row.parameter_count);
            if previous.as_ref().is_some_and(|before| before >= &key) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 is not in canonical order".into()).into());
            }
            previous = Some(key);
            let callable_key = (&row.module, &row.owner, &row.selector);
            if !callable_keys.insert(callable_key) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 publishes a callable more than once".into()).into());
            }
            if !test_ids.insert(row.test_id) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries duplicate stable test ids".into()).into());
            }
            if !entry_ids.insert(row.entry_id) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries duplicate test entry ids".into()).into());
            }
            if self.schema_version >= TEST_CATALOG_V2_SCHEMA_V3 {
                if StableTestId::derive(&self.target, row.kind, &row.module, &row.owner, &row.selector) != row.test_id {
                    return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries a forged stable test id".into()).into());
                }
                if TestEntryId::derive(&self.artifact_identity, &row.test_id, &row.adapter_identity()) != row.entry_id {
                    return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries a forged test entry id".into()).into());
                }
            } else {
                let legacy = derive_legacy_registration_id(&self.target.package_digest, row.kind, &row.module, &row.owner, &row.selector, row.occurrence);
                if row.test_id.0 != legacy || row.entry_id.0 != legacy {
                    return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries a forged legacy registration id".into()).into());
                }
            }
            if self.schema_version < TEST_CATALOG_V2_SCHEMA_V2 && (!row.tags.is_empty() || row.timeout_nanoseconds.is_some()) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 schema v1 cannot carry tags or timeout policy".into()).into());
            }
            if self.schema_version < TEST_CATALOG_V2_SCHEMA_V3 && (row.isolation.is_some() || row.skip_reason.is_some()) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 schemas before v3 cannot carry isolation or skip policy".into()).into());
            }
            if self.schema_version < TEST_CATALOG_V2_SCHEMA_V5 && row.suite.is_some() {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 schemas before v5 cannot carry suite name override".into()).into());
            }
            if let Some(suite) = &row.suite
                && (suite.is_empty()
                    || suite.len() > MAX_SUITE_NAME_BYTES
                    || suite.trim() != suite
                    || suite.contains("::")
                    || suite.chars().any(char::is_control))
            {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries an invalid suite name".into()).into());
            }
            if row.tags.len() > MAX_TAGS_PER_TEST {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 exceeds the tag limit for one registration".into()).into());
            }
            if row.tags.iter().any(|tag| tag.is_empty() || tag.len() > MAX_FIELD_BYTES) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries an invalid tag".into()).into());
            }
            if row.tags.windows(2).any(|pair| pair[0] >= pair[1]) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 tags are not in canonical order".into()).into());
            }
            if row.timeout_nanoseconds == Some(0) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 timeout must be positive".into()).into());
            }
            if let Some(reason) = &row.skip_reason
                && (reason.is_empty() || reason.len() > MAX_FIELD_BYTES)
            {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 skip reason is empty or too long".into()).into());
            }
        }
        Ok(())
    }

    pub fn validate_for_package(&self, package_digest: [u8; 32], limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.target.package_digest != package_digest {
            return Err(ValidationError::IncompatibleWorld("test catalog v2 package digest does not match artifact header identity".into()).into());
        }
        self.validate(limits)
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.validate(&ValidationLimits::default())?;
        let schema = self.schema_version;
        let mut out = BinaryWriter::new();
        out.write_u32(schema);
        out.write_fixed(&self.target.package_digest);
        if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
            match &self.target.role {
                TestTargetRoleV2::LibraryUnit => out.write_u8(0),
                TestTargetRoleV2::BinaryUnit(name) => {
                    out.write_u8(1);
                    out.write_str(name);
                }
                TestTargetRoleV2::Integration(name) => {
                    out.write_u8(2);
                    out.write_str(name);
                }
                TestTargetRoleV2::Example(name) => {
                    out.write_u8(3);
                    out.write_str(name);
                }
                TestTargetRoleV2::Bench(name) => {
                    out.write_u8(4);
                    out.write_str(name);
                }
            }
            out.write_fixed(&self.artifact_identity.0);
        }
        out.write_vec(&self.registrations, |out, row| {
            if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
                out.write_fixed(&row.test_id.0);
                out.write_fixed(&row.entry_id.0);
            } else {
                out.write_fixed(&row.test_id.0);
            }
            out.write_u8(row.kind as u8);
            out.write_str(&row.module);
            out.write_str(&row.owner);
            out.write_str(&row.selector);
            out.write_u32(row.occurrence);
            out.write_u32(row.parameter_count);
            if schema >= TEST_CATALOG_V2_SCHEMA_V2 {
                out.write_vec(&row.tags, |out, tag| out.write_str(tag));
                out.write_optional(row.timeout_nanoseconds.as_ref(), |out, timeout| out.write_u64(*timeout));
            }
            if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
                out.write_optional(row.isolation.as_ref(), |out, isolation| out.write_u8(*isolation as u8));
                out.write_optional(row.skip_reason.as_ref(), |out, reason| out.write_str(reason));
            }
            if schema >= TEST_CATALOG_V2_SCHEMA_V5 {
                out.write_optional(row.suite.as_ref(), |out, suite| out.write_str(suite));
            }
        });
        Ok(out.into_vec())
    }

    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let mut input = BinaryReader::new(bytes);
        let schema = input.read_u32()?;
        if schema != TEST_CATALOG_V2_SCHEMA_V1
            && schema != TEST_CATALOG_V2_SCHEMA_V2
            && schema != TEST_CATALOG_V2_SCHEMA_V3
            && schema != TEST_CATALOG_V2_SCHEMA_V4
            && schema != TEST_CATALOG_V2_SCHEMA_V5
        {
            return Err(ValidationError::ReferentialIntegrity(format!("unsupported test catalog v2 schema {schema}")).into());
        }
        let package_digest = input.read_fixed::<32>()?;
        let role = if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
            match input.read_u8()? {
                0 => TestTargetRoleV2::LibraryUnit,
                1 => TestTargetRoleV2::BinaryUnit(input.read_str(MAX_FIELD_BYTES)?.to_owned()),
                2 => TestTargetRoleV2::Integration(input.read_str(MAX_FIELD_BYTES)?.to_owned()),
                3 if schema >= TEST_CATALOG_V2_SCHEMA_V4 => TestTargetRoleV2::Example(input.read_str(MAX_FIELD_BYTES)?.to_owned()),
                4 if schema >= TEST_CATALOG_V2_SCHEMA_V4 => TestTargetRoleV2::Bench(input.read_str(MAX_FIELD_BYTES)?.to_owned()),
                other => {
                    return Err(crate::CodecError::InvalidTag {
                        type_name: "TestTargetRoleV2",
                        tag: u32::from(other),
                    }
                    .into());
                }
            }
        } else {
            TestTargetRoleV2::Integration("default".to_string())
        };
        let target = TestTargetIdentityV2 { package_digest, role };
        let artifact_identity = if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
            ArtifactIdentity(input.read_fixed::<32>()?)
        } else {
            ArtifactIdentity(package_digest)
        };
        let registrations = input.read_vec(limits.max_semantic_entries_per_family, "test catalog v2 entries", |input| {
            let (test_id, entry_id) = if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
                (StableTestId(input.read_fixed::<16>()?), TestEntryId(input.read_fixed::<16>()?))
            } else {
                let legacy = input.read_fixed::<16>()?;
                (StableTestId(legacy), TestEntryId(legacy))
            };
            Ok(TestCatalogEntryV2 {
                test_id,
                entry_id,
                kind: match input.read_u8()? {
                    0 => TestRegistrationKindV2::Test,
                    1 => TestRegistrationKindV2::Property,
                    2 => TestRegistrationKindV2::Bench,
                    3 if schema >= TEST_CATALOG_V2_SCHEMA_V4 => TestRegistrationKindV2::Example,
                    other => {
                        return Err(crate::CodecError::InvalidTag {
                            type_name: "TestRegistrationKindV2",
                            tag: u32::from(other),
                        });
                    }
                },
                module: input.read_str(MAX_FIELD_BYTES)?.to_owned(),
                owner: input.read_str(MAX_FIELD_BYTES)?.to_owned(),
                selector: input.read_str(MAX_FIELD_BYTES)?.to_owned(),
                occurrence: input.read_u32()?,
                parameter_count: input.read_u32()?,
                tags: if schema >= TEST_CATALOG_V2_SCHEMA_V2 {
                    input.read_vec(MAX_TAGS_PER_TEST, "test catalog v2 tags", |input| {
                        Ok(input.read_str(MAX_FIELD_BYTES)?.to_owned())
                    })?
                } else {
                    Vec::new()
                },
                timeout_nanoseconds: if schema >= TEST_CATALOG_V2_SCHEMA_V2 {
                    input.read_optional(|input| input.read_u64())?
                } else {
                    None
                },
                isolation: if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
                    input.read_optional(|input| match input.read_u8()? {
                        0 => Ok(TestIsolationV2::InProcess),
                        1 => Ok(TestIsolationV2::VirtualMachine),
                        2 => Ok(TestIsolationV2::Subprocess),
                        other => Err(crate::CodecError::InvalidTag {
                            type_name: "TestIsolationV2",
                            tag: u32::from(other),
                        }),
                    })?
                } else {
                    None
                },
                skip_reason: if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
                    input.read_optional(|input| Ok(input.read_str(MAX_FIELD_BYTES)?.to_owned()))?
                } else {
                    None
                },
                suite: if schema >= TEST_CATALOG_V2_SCHEMA_V5 {
                    input.read_optional(|input| Ok(input.read_str(MAX_SUITE_NAME_BYTES)?.to_owned()))?
                } else {
                    None
                },
            })
        })?;
        let section = Self {
            schema_version: schema,
            target,
            artifact_identity,
            registrations,
        };
        section.validate(limits)?;
        Ok(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_preserves_kinds_policies_and_is_deterministic() {
        let target = TestTargetIdentityV2 {
            package_digest: [1; 32],
            role: TestTargetRoleV2::Integration("runtime".into()),
        };
        let section = TestCatalogSectionV2::from_target_entries(
            target,
            ArtifactIdentity([2; 32]),
            [
                TestCatalogEntryInputV2 {
                    kind: TestRegistrationKindV2::Property,
                    module: "m".into(),
                    suite: Some("props".into()),
                    owner: "M".into(),
                    selector: "p".into(),
                    occurrence: 0,
                    parameter_count: 2,
                    tags: vec!["slow".into(), "fast".into(), "fast".into()],
                    timeout_nanoseconds: Some(500),
                    isolation: Some(TestIsolationV2::Subprocess),
                    skip_reason: None,
                },
                TestCatalogEntryInputV2 {
                    kind: TestRegistrationKindV2::Test,
                    module: "m".into(),
                    suite: None,
                    owner: "M".into(),
                    selector: "t".into(),
                    occurrence: 0,
                    parameter_count: 0,
                    tags: vec![],
                    timeout_nanoseconds: None,
                    isolation: Some(TestIsolationV2::InProcess),
                    skip_reason: Some("pending".into()),
                },
            ],
        );
        let bytes = section.encode().unwrap();
        assert_eq!(TestCatalogSectionV2::decode(&bytes, &ValidationLimits::default()).unwrap(), section);
        assert_eq!(bytes, section.encode().unwrap());
    }

    #[test]
    fn legacy_schemas_roundtrip_without_silent_upgrade() {
        for schema in [TEST_CATALOG_V2_SCHEMA_V1, TEST_CATALOG_V2_SCHEMA_V2] {
            let package = [7; 32];
            let legacy = derive_legacy_registration_id(&package, TestRegistrationKindV2::Test, "m", "M", "t()", 0);
            let section = TestCatalogSectionV2 {
                schema_version: schema,
                target: TestTargetIdentityV2 {
                    package_digest: package,
                    role: TestTargetRoleV2::Integration("default".into()),
                },
                artifact_identity: ArtifactIdentity(package),
                registrations: vec![TestCatalogEntryV2 {
                    test_id: StableTestId(legacy),
                    entry_id: TestEntryId(legacy),
                    kind: TestRegistrationKindV2::Test,
                    module: "m".into(),
                    suite: None,
                    owner: "M".into(),
                    selector: "t()".into(),
                    occurrence: 0,
                    parameter_count: 0,
                    tags: Vec::new(),
                    timeout_nanoseconds: None,
                    isolation: None,
                    skip_reason: None,
                }],
            };
            let bytes = section.encode().unwrap();
            let decoded = TestCatalogSectionV2::decode(&bytes, &ValidationLimits::default()).unwrap();
            assert_eq!(decoded.schema_version, schema);
            assert_eq!(decoded, section);
            assert_eq!(
                section.with_artifact_identity(ArtifactIdentity([9; 32])),
                section,
                "legacy schemas have no independent artifact-local entry identity"
            );
        }
    }

    #[test]
    fn v3_rebind_preserves_schema_and_stable_test_id() {
        let target = TestTargetIdentityV2 {
            package_digest: [8; 32],
            role: TestTargetRoleV2::Integration("runtime".into()),
        };
        let mut section = TestCatalogSectionV2::from_target_entries(
            target,
            ArtifactIdentity([9; 32]),
            [TestCatalogEntryInputV2 {
                kind: TestRegistrationKindV2::Test,
                module: "m".into(),
                suite: None,
                owner: "M".into(),
                selector: "t()".into(),
                occurrence: 0,
                parameter_count: 0,
                tags: Vec::new(),
                timeout_nanoseconds: None,
                isolation: None,
                skip_reason: None,
            }],
        );
        section.schema_version = TEST_CATALOG_V2_SCHEMA_V3;
        let old_test = section.registrations[0].test_id;
        let old_entry = section.registrations[0].entry_id;
        let rebound = section.with_artifact_identity(ArtifactIdentity([10; 32]));
        assert_eq!(rebound.schema_version, TEST_CATALOG_V2_SCHEMA_V3);
        assert_eq!(rebound.registrations[0].test_id, old_test);
        assert_ne!(rebound.registrations[0].entry_id, old_entry);
        assert!(rebound.validate(&ValidationLimits::default()).is_ok());
    }

    #[test]
    fn source_test_id_is_stable_and_lane_separated() {
        let path = vec!["types".to_string(), "return-mismatch".to_string()];
        let first = StableTestId::derive_source("parse", "0.1.0", &path);
        assert_eq!(first, StableTestId::derive_source("parse", "0.1.0", &path));
        assert_ne!(first, StableTestId::derive_source("parse", "0.1.1", &path));
        assert_ne!(first, StableTestId::derive_source("parse", "0.1.0", &["types".into(), "other".into()]));

        let runtime_target = TestTargetIdentityV2 {
            package_digest: *crate::identity::TeloscPackageIdentity::Package {
                package: "parse".into(),
                version: "0.1.0".into(),
            }
            .digest()
            .as_bytes(),
            role: TestTargetRoleV2::Integration("types".into()),
        };
        assert_ne!(
            first,
            StableTestId::derive(&runtime_target, TestRegistrationKindV2::Test, "source", "types", "return-mismatch")
        );
    }

    #[test]
    fn stable_test_id_survives_artifact_rebuild_while_entry_id_rotates() {
        let target = TestTargetIdentityV2 {
            package_digest: [9; 32],
            role: TestTargetRoleV2::LibraryUnit,
        };
        let input = TestCatalogEntryInputV2 {
            kind: TestRegistrationKindV2::Test,
            module: "m".into(),
            suite: None,
            owner: "M".into(),
            selector: "t()".into(),
            occurrence: 0,
            parameter_count: 0,
            tags: vec![],
            timeout_nanoseconds: None,
            isolation: None,
            skip_reason: None,
        };
        let first = TestCatalogSectionV2::from_target_entries(target.clone(), ArtifactIdentity([10; 32]), [input.clone()]);
        let rebuilt = TestCatalogSectionV2::from_target_entries(target, ArtifactIdentity([11; 32]), [input]);
        assert_eq!(first.registrations[0].test_id, rebuilt.registrations[0].test_id);
        assert_ne!(first.registrations[0].entry_id, rebuilt.registrations[0].entry_id);
    }

    #[test]
    fn forged_stable_and_entry_identities_are_rejected() {
        let mut s = TestCatalogSectionV2::from_entries([0; 32], [(TestRegistrationKindV2::Test, "m".into(), "M".into(), "t".into(), 0, 0)]);
        s.registrations[0].test_id = StableTestId([0; 16]);
        assert!(s.validate(&ValidationLimits::default()).is_err());

        let mut s2 = TestCatalogSectionV2::from_entries([0; 32], [(TestRegistrationKindV2::Test, "m".into(), "M".into(), "t".into(), 0, 0)]);
        s2.registrations[0].entry_id = TestEntryId([0; 16]);
        assert!(s2.validate(&ValidationLimits::default()).is_err());
    }

    #[test]
    fn rejects_mixed_primary_kinds_for_one_callable() {
        let section = TestCatalogSectionV2::from_entries(
            [0; 32],
            [
                (TestRegistrationKindV2::Test, "m".into(), "M".into(), "run()".into(), 0, 0),
                (TestRegistrationKindV2::Property, "m".into(), "M".into(), "run()".into(), 0, 1),
            ],
        );
        assert!(section.validate(&ValidationLimits::default()).is_err());
    }

    #[test]
    fn binds_catalog_to_artifact_package_digest() {
        let section = TestCatalogSectionV2::from_entries([7; 32], std::iter::empty());
        assert!(section.validate_for_package([7; 32], &ValidationLimits::default()).is_ok());
        assert!(section.validate_for_package([8; 32], &ValidationLimits::default()).is_err());
    }

    #[test]
    fn instance_seed_is_deterministic_and_sensitive_to_identity_and_ordinal() {
        let id_a = StableTestId([1; 16]);
        let id_b = StableTestId([2; 16]);
        let s1 = derive_test_instance_seed(42, &id_a, 0);
        let s2 = derive_test_instance_seed(42, &id_a, 0);
        assert_eq!(s1, s2);
        assert_ne!(s1, derive_test_instance_seed(42, &id_a, 1));
        assert_ne!(s1, derive_test_instance_seed(42, &id_b, 0));
        assert_ne!(s1, derive_test_instance_seed(43, &id_a, 0));
    }
}
