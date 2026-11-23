//! Portable, typed test-registration catalog.
//!
//! Unlike the class-oriented V1 catalog this wire product keeps the primary
//! registration kind and callable shape, so module functions and property
//! registrations are not silently discarded.

use crate::codec::{BinaryReader, BinaryWriter};
use crate::digest::{ArtifactDigest, ArtifactHasher, DOMAIN_TEST_ID};
use crate::error::{ArtifactError, ValidationError};
use crate::limits::ValidationLimits;

pub const TEST_CATALOG_V2_SCHEMA_V1: u32 = 1;
pub const TEST_CATALOG_V2_SCHEMA_V2: u32 = 2;
pub const TEST_CATALOG_V2_SCHEMA_V3: u32 = 3;
const MAX_FIELD_BYTES: usize = 4096;
const MAX_TAGS_PER_TEST: usize = 256;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
#[repr(u8)]
pub enum TestRegistrationKindV2 {
    Test = 0,
    Property = 1,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct RegistrationIdV2(pub [u8; 16]);

impl RegistrationIdV2 {
    pub fn derive(package: &[u8; 32], kind: TestRegistrationKindV2, module: &str, owner: &str, selector: &str, occurrence: u32) -> Self {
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
        Self(id)
    }

    /// Lowercase hexadecimal rendering used by host-side planning and listing.
    pub fn to_hex(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestCatalogEntryV2 {
    pub registration_id: RegistrationIdV2,
    pub kind: TestRegistrationKindV2,
    pub module: String,
    pub owner: String,
    pub selector: String,
    pub occurrence: u32,
    pub parameter_count: u32,
    pub tags: Vec<String>,
    pub timeout_nanoseconds: Option<u64>,
    pub skip_reason: Option<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestCatalogSectionV2 {
    pub package_digest: [u8; 32],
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
        Self::from_entries_with_policy(
            package_digest,
            entries.into_iter().map(|(kind, module, owner, selector, occurrence, parameter_count)| {
                (kind, module, owner, selector, occurrence, parameter_count, Vec::new(), None, None)
            }),
        )
    }

    pub fn from_entries_with_policy(
        package_digest: [u8; 32],
        entries: impl IntoIterator<Item = (TestRegistrationKindV2, String, String, String, u32, u32, Vec<String>, Option<u64>, Option<String>)>,
    ) -> Self {
        let mut rows: Vec<_> = entries.into_iter().collect();
        rows.sort_by(|a, b| (&a.1, &a.2, &a.3, a.4, a.0, a.5).cmp(&(&b.1, &b.2, &b.3, b.4, b.0, b.5)));
        rows.dedup();
        let registrations = rows
            .into_iter()
            .map(|(kind, module, owner, selector, occurrence, parameter_count, mut tags, timeout_nanoseconds, skip_reason)| {
                tags.sort();
                tags.dedup();
                TestCatalogEntryV2 {
                    registration_id: RegistrationIdV2::derive(&package_digest, kind, &module, &owner, &selector, occurrence),
                    kind,
                    module,
                    owner,
                    selector,
                    occurrence,
                    parameter_count,
                    tags,
                    timeout_nanoseconds,
                    skip_reason,
                }
            })
            .collect();
        Self { package_digest, registrations }
    }

    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.registrations.len() > limits.max_semantic_entries_per_family {
            return Err(ValidationError::ReferentialIntegrity("test catalog v2 exceeds the entry limit".into()).into());
        }
        let mut previous = None;
        let mut callable_keys = std::collections::BTreeSet::new();
        for row in &self.registrations {
            let key = (&row.module, &row.owner, &row.selector, row.occurrence, row.kind, row.parameter_count);
            if previous.as_ref().is_some_and(|before| before >= &key) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 is not in canonical order".into()).into());
            }
            previous = Some(key);
            let callable_key = (&row.module, &row.owner, &row.selector);
            if !callable_keys.insert(callable_key) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 publishes a callable more than once".into()).into());
            }
            if RegistrationIdV2::derive(&self.package_digest, row.kind, &row.module, &row.owner, &row.selector, row.occurrence) != row.registration_id {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries a forged registration id".into()).into());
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
            if row.skip_reason.as_ref().is_some_and(|reason| reason.is_empty() || reason.len() > MAX_FIELD_BYTES) {
                return Err(ValidationError::ReferentialIntegrity("test catalog v2 carries an invalid skip reason".into()).into());
            }
        }
        Ok(())
    }

    pub fn validate_for_package(&self, package_digest: [u8; 32], limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.package_digest != package_digest {
            return Err(ValidationError::IncompatibleWorld("test catalog v2 package digest does not match artifact header identity".into()).into());
        }
        self.validate(limits)
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.validate(&ValidationLimits::default())?;
        let mut out = BinaryWriter::new();
        out.write_u32(TEST_CATALOG_V2_SCHEMA_V3);
        out.write_fixed(&self.package_digest);
        out.write_vec(&self.registrations, |out, row| {
            out.write_fixed(&row.registration_id.0);
            out.write_u8(row.kind as u8);
            out.write_str(&row.module);
            out.write_str(&row.owner);
            out.write_str(&row.selector);
            out.write_u32(row.occurrence);
            out.write_u32(row.parameter_count);
            out.write_vec(&row.tags, |out, tag| out.write_str(tag));
            out.write_optional(row.timeout_nanoseconds.as_ref(), |out, timeout| out.write_u64(*timeout));
            out.write_optional(row.skip_reason.as_ref(), |out, reason| out.write_str(reason));
        });
        Ok(out.into_vec())
    }

    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let mut input = BinaryReader::new(bytes);
        let schema = input.read_u32()?;
        if schema != TEST_CATALOG_V2_SCHEMA_V1 && schema != TEST_CATALOG_V2_SCHEMA_V2 && schema != TEST_CATALOG_V2_SCHEMA_V3 {
            return Err(ValidationError::ReferentialIntegrity(format!("unsupported test catalog v2 schema {schema}")).into());
        }
        let package_digest = input.read_fixed::<32>()?;
        let registrations = input.read_vec(limits.max_semantic_entries_per_family, "test catalog v2 entries", |input| {
            Ok(TestCatalogEntryV2 {
                registration_id: RegistrationIdV2(input.read_fixed::<16>()?),
                kind: match input.read_u8()? {
                    0 => TestRegistrationKindV2::Test,
                    1 => TestRegistrationKindV2::Property,
                    other => {
                        return Err(crate::CodecError::InvalidTag {
                            type_name: "TestRegistrationKindV2",
                            tag: u32::from(other),
                        }
                        .into());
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
                skip_reason: if schema >= TEST_CATALOG_V2_SCHEMA_V3 {
                    input.read_optional(|input| Ok(input.read_str(MAX_FIELD_BYTES)?.to_owned()))?
                } else {
                    None
                },
            })
        })?;
        let section = Self { package_digest, registrations };
        section.validate(limits)?;
        Ok(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_preserves_kinds_and_is_deterministic() {
        let section = TestCatalogSectionV2::from_entries(
            [0; 32],
            [
                (TestRegistrationKindV2::Property, "m".into(), "M".into(), "p".into(), 0, 2),
                (TestRegistrationKindV2::Test, "m".into(), "M".into(), "t".into(), 0, 0),
            ],
        );
        let bytes = section.encode().unwrap();
        assert_eq!(TestCatalogSectionV2::decode(&bytes, &ValidationLimits::default()).unwrap(), section);
        assert_eq!(bytes, section.encode().unwrap());
    }
    #[test]
    fn forged_identity_is_rejected() {
        let mut s = TestCatalogSectionV2::from_entries([0; 32], [(TestRegistrationKindV2::Test, "m".into(), "M".into(), "t".into(), 0, 0)]);
        s.registrations[0].registration_id = RegistrationIdV2([0; 16]);
        assert!(s.validate(&ValidationLimits::default()).is_err());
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
}
