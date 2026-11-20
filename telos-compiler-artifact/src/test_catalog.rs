//! Optional `TEST_CATALOG` section: the compiler-issued runtime test catalog.
//!
//! The section lists every runtime test the compiler recognized in a package so
//! that a toolchain can enumerate, filter, and plan tests *without loading the
//! program or running any body* (testing spec `catalog-and-planning.md` §3–§5,
//! migration plan T2).
//!
//! Each entry carries two roles:
//!
//! * the public descriptor data (`test_id`, `display_name`, source module), and
//! * the private entry target (`module`, `owner`, `selector`, `occurrence`), a
//!   path-free canonical name of the callable the runtime would invoke.
//!
//! Nothing here is a callable capability: an entry is inert data, and an entry id
//! is only meaningful against the artifact whose `package_digest` the section
//! records. [`TestId`] values are recomputed during validation, so a forged or
//! stale identifier cannot pass.
//!
//! Prototype limits: targets are named by strings rather than portable
//! `StableCallableRef`s, `@tag`/policy descriptors are not carried yet, and the
//! only test kind is the library `@test` attribute.

use crate::codec::{BinaryReader, BinaryWriter};
use crate::digest::{ArtifactDigest, ArtifactHasher, DOMAIN_TEST_ID};
use crate::error::{ArtifactError, ValidationError};
use crate::limits::ValidationLimits;

/// Wire schema version of the `TEST_CATALOG` section.
pub const TEST_CATALOG_SCHEMA_V1: u32 = 1;

/// Longest string accepted in one catalog field.
const MAX_FIELD_BYTES: usize = 4096;

/// Opaque toolchain-owned identity of one runtime test (spec §1).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct TestId(pub [u8; 16]);

impl TestId {
    /// Derives the identity from the package digest and the test's canonical target.
    ///
    /// Display names are deliberately excluded: they are not the primary key.
    pub fn derive(package_digest: &[u8; 32], module: &str, owner: &str, selector: &str, occurrence: u32) -> Self {
        let mut hasher = ArtifactHasher::new_domain(DOMAIN_TEST_ID);
        hasher.write(package_digest);
        for part in [module, owner, selector] {
            hasher.write_u32(part.len() as u32);
            hasher.write(part.as_bytes());
        }
        hasher.write_u32(occurrence);
        let digest: ArtifactDigest = hasher.finalize();
        let mut id = [0u8; 16];
        id.copy_from_slice(&digest.as_bytes()[..16]);
        Self(id)
    }

    /// Lowercase hexadecimal rendering used in reports and plans.
    pub fn to_hex(&self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

/// One runtime test: public descriptor plus private entry target.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestCatalogEntryV1 {
    /// Artifact-local entry id; always the entry's position in the table.
    pub entry: u32,
    /// Compiler-issued test identity.
    pub test_id: TestId,
    /// Human-readable name, `<Class>::<method>`.
    pub display_name: String,
    /// Project-relative module path holding the declaring class, `/`-joined.
    pub module: String,
    /// Declaring class name.
    pub owner: String,
    /// Encoded selector of the test method.
    pub selector: String,
    /// Occurrence of the registering attribute on the method (0 for the first).
    pub occurrence: u32,
}

/// The `TEST_CATALOG` section.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestCatalogSectionV1 {
    /// Package digest the catalog was issued for; binds entry ids to one build.
    pub package_digest: [u8; 32],
    /// Entries in canonical order: by `(module, owner, selector, occurrence)`.
    pub tests: Vec<TestCatalogEntryV1>,
}

impl TestCatalogSectionV1 {
    /// Builds a canonical catalog from `(module, owner, selector, occurrence)` targets.
    ///
    /// Targets are sorted, deduplicated, and numbered, so the same package always
    /// yields byte-identical output.
    pub fn from_targets(package_digest: [u8; 32], targets: impl IntoIterator<Item = (String, String, String, u32)>) -> Self {
        let mut targets: Vec<_> = targets.into_iter().collect();
        targets.sort();
        targets.dedup();
        let tests = targets
            .into_iter()
            .enumerate()
            .map(|(index, (module, owner, selector, occurrence))| {
                let display_name = format!("{owner}::{}", selector.split(['(', '\u{1f}']).next().unwrap_or(&selector));
                TestCatalogEntryV1 {
                    entry: index as u32,
                    test_id: TestId::derive(&package_digest, &module, &owner, &selector, occurrence),
                    display_name,
                    module,
                    owner,
                    selector,
                    occurrence,
                }
            })
            .collect();
        Self { package_digest, tests }
    }

    /// Looks an entry up by id, requiring the id to match the recorded entry.
    ///
    /// This is the stale-plan check (spec §9): a plan made against another build
    /// carries ids that no longer resolve here, and is rejected instead of
    /// silently running a different entry.
    pub fn resolve(&self, entry: u32, test_id: TestId) -> Result<&TestCatalogEntryV1, ArtifactError> {
        let found = self
            .tests
            .get(entry as usize)
            .ok_or_else(|| ValidationError::ReferentialIntegrity(format!("stale test plan: entry {entry} is not in this artifact")))?;
        if found.test_id != test_id {
            return Err(ValidationError::ReferentialIntegrity(format!("stale test plan: entry {entry} is no longer test {}", test_id.to_hex())).into());
        }
        Ok(found)
    }

    /// Validates density, canonical order, uniqueness, and that every id is
    /// the one the compiler would derive for the entry's target.
    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.tests.len() > limits.max_semantic_entries_per_family {
            return Err(ValidationError::ReferentialIntegrity("test catalog exceeds the entry limit".into()).into());
        }
        let mut previous: Option<(&str, &str, &str, u32)> = None;
        for (index, test) in self.tests.iter().enumerate() {
            if test.entry as usize != index {
                return Err(ValidationError::ReferentialIntegrity(format!("test catalog entry {index} is numbered {}", test.entry)).into());
            }
            let key = (test.module.as_str(), test.owner.as_str(), test.selector.as_str(), test.occurrence);
            if previous.is_some_and(|before| before >= key) {
                return Err(ValidationError::ReferentialIntegrity("test catalog entries are not in canonical order".into()).into());
            }
            previous = Some(key);
            let expected = TestId::derive(&self.package_digest, &test.module, &test.owner, &test.selector, test.occurrence);
            if expected != test.test_id {
                return Err(ValidationError::ReferentialIntegrity(format!("test catalog entry {index} carries a forged test id")).into());
            }
        }
        Ok(())
    }

    /// Reads the catalog of a `.telosc` artifact without decoding any other section.
    ///
    /// Returns `None` when the artifact carries no `TEST_CATALOG` section.
    pub fn read_from_artifact(bytes: &[u8], limits: &ValidationLimits) -> Result<Option<Self>, ArtifactError> {
        let view = crate::container::TeloscContainerView::parse(bytes, limits)?;
        view.get_section(crate::section::SectionKind::TestCatalog)
            .map(|payload| Self::decode(payload, limits))
            .transpose()
    }

    /// Encodes the section after validating it.
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.validate(&ValidationLimits::default())?;
        let mut out = BinaryWriter::new();
        out.write_u32(TEST_CATALOG_SCHEMA_V1);
        out.write_fixed(&self.package_digest);
        out.write_vec(&self.tests, |out, test| {
            out.write_u32(test.entry);
            out.write_fixed(&test.test_id.0);
            out.write_str(&test.display_name);
            out.write_str(&test.module);
            out.write_str(&test.owner);
            out.write_str(&test.selector);
            out.write_u32(test.occurrence);
        });
        Ok(out.into_vec())
    }

    /// Decodes and validates a section.
    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let mut input = BinaryReader::new(bytes);
        let schema = input.read_u32()?;
        if schema != TEST_CATALOG_SCHEMA_V1 {
            return Err(ValidationError::ReferentialIntegrity(format!("unsupported test catalog schema {schema}")).into());
        }
        let package_digest = input.read_fixed::<32>()?;
        let tests = input.read_vec(limits.max_semantic_entries_per_family, "test catalog entries", |input| {
            Ok(TestCatalogEntryV1 {
                entry: input.read_u32()?,
                test_id: TestId(input.read_fixed::<16>()?),
                display_name: input.read_str(MAX_FIELD_BYTES)?.to_owned(),
                module: input.read_str(MAX_FIELD_BYTES)?.to_owned(),
                owner: input.read_str(MAX_FIELD_BYTES)?.to_owned(),
                selector: input.read_str(MAX_FIELD_BYTES)?.to_owned(),
                occurrence: input.read_u32()?,
            })
        })?;
        let section = Self { package_digest, tests };
        section.validate(limits)?;
        Ok(section)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TestCatalogSectionV1 {
        TestCatalogSectionV1::from_targets(
            [7; 32],
            [
                ("tests/main".to_owned(), "Checks".to_owned(), "b".to_owned(), 0),
                ("tests/main".to_owned(), "Checks".to_owned(), "a".to_owned(), 0),
            ],
        )
    }

    #[test]
    fn roundtrips_and_numbers_entries_in_canonical_order() {
        let section = sample();
        assert_eq!(section.tests[0].selector, "a");
        assert_eq!(section.tests[1].entry, 1);
        let bytes = section.encode().unwrap();
        assert_eq!(TestCatalogSectionV1::decode(&bytes, &ValidationLimits::default()).unwrap(), section);
    }

    #[test]
    fn ids_depend_on_the_package_but_not_the_display_name() {
        let first = sample();
        let other = TestCatalogSectionV1::from_targets([8; 32], [("tests/main".to_owned(), "Checks".to_owned(), "a".to_owned(), 0)]);
        assert_ne!(first.tests[0].test_id, other.tests[0].test_id);
    }

    #[test]
    fn a_forged_id_is_rejected() {
        let mut section = sample();
        section.tests[0].test_id = TestId([0; 16]);
        assert!(section.validate(&ValidationLimits::default()).is_err());
    }

    #[test]
    fn a_stale_entry_is_rejected() {
        let section = sample();
        let id = section.tests[0].test_id;
        assert!(section.resolve(0, id).is_ok());
        assert!(section.resolve(0, section.tests[1].test_id).is_err());
        assert!(section.resolve(9, id).is_err());
    }
}
