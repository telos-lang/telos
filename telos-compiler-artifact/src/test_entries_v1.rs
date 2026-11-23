//! Private direct-test entry authority.
//!
//! TEST_CATALOG_V2 is intentionally descriptive: it is safe to inspect for
//! listing and planning. This section is the executable half of that contract.
//! It binds an artifact-local TestEntryId to one exact StableCallableRef without
//! exposing display strings as invocation authority.

use crate::error::{ArtifactError, ValidationError};
use crate::limits::ValidationLimits;
use crate::module_world::{Decode, Wire};
use crate::test_catalog_v2::{
    ArtifactIdentity, StableTestId, TestCatalogSectionV2, TestEntryId, TestRegistrationKindV2,
};
use crate::{BinaryReader, BinaryWriter};
use std::collections::{BTreeMap, BTreeSet};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};
use telos_type_meta::identity::StableCallableRef;

pub const TEST_ENTRIES_SCHEMA_V1: u32 = 1;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestEntryAuthorityV1 {
    pub test_id: StableTestId,
    pub entry_id: TestEntryId,
    pub kind: TestRegistrationKindV2,
    pub parameter_count: u32,
    pub callable: StableCallableRef,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TestEntryAuthoritySectionV1 {
    pub artifact_identity: ArtifactIdentity,
    pub entries: Vec<TestEntryAuthorityV1>,
}

impl TestEntryAuthoritySectionV1 {
    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        if self.entries.len() > limits.max_semantic_entries_per_family {
            return Err(referential("test entry authority exceeds the semantic entry limit"));
        }
        let mut previous = None;
        let mut entry_ids = BTreeSet::new();
        for entry in &self.entries {
            if previous.is_some_and(|before| before >= entry.test_id) {
                return Err(referential("test entry authority is not in canonical TestId order"));
            }
            previous = Some(entry.test_id);
            if !entry_ids.insert(entry.entry_id) {
                return Err(referential("test entry authority carries a duplicate TestEntryId"));
            }
            match entry.kind {
                TestRegistrationKindV2::Test | TestRegistrationKindV2::Example | TestRegistrationKindV2::Bench
                    if entry.parameter_count != 0 =>
                {
                    return Err(referential("test/example/bench private entries must be nullary"));
                }
                TestRegistrationKindV2::Property if entry.parameter_count == 0 => {
                    return Err(referential("property private entries must carry generated parameters"));
                }
                _ => {}
            }
        }
        Ok(())
    }

    pub fn validate_against_catalog(
        &self,
        catalog: &TestCatalogSectionV2,
        limits: &ValidationLimits,
    ) -> Result<(), ArtifactError> {
        self.validate(limits)?;
        catalog.validate(limits)?;
        if self.artifact_identity != catalog.artifact_identity {
            return Err(referential("test entry authority artifact identity does not match TEST_CATALOG_V2"));
        }
        if self.entries.len() != catalog.registrations.len() {
            return Err(referential("test entry authority and TEST_CATALOG_V2 have different entry counts"));
        }
        let rows = catalog
            .registrations
            .iter()
            .map(|row| (row.test_id, row))
            .collect::<BTreeMap<_, _>>();
        for entry in &self.entries {
            let row = rows
                .get(&entry.test_id)
                .ok_or_else(|| referential("private test entry has no public catalog descriptor"))?;
            if row.entry_id != entry.entry_id || row.kind != entry.kind || row.parameter_count != entry.parameter_count {
                return Err(referential("private test entry disagrees with its public catalog descriptor"));
            }
        }
        Ok(())
    }

    /// Rebinds executable entry ids to an already-rebound public catalog.
    ///
    /// Logical TestId, kind, arity and stable callable authority must remain
    /// identical; only the artifact-local TestEntryId changes.
    pub fn rebind_to_catalog(
        &self,
        catalog: &TestCatalogSectionV2,
        limits: &ValidationLimits,
    ) -> Result<Self, ArtifactError> {
        self.validate(limits)?;
        catalog.validate(limits)?;
        if self.entries.len() != catalog.registrations.len() {
            return Err(referential("cannot rebind incomplete private test entry authority"));
        }
        let rows = catalog
            .registrations
            .iter()
            .map(|row| (row.test_id, row))
            .collect::<BTreeMap<_, _>>();
        let mut entries = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            let row = rows
                .get(&entry.test_id)
                .ok_or_else(|| referential("cannot rebind private test entry missing from the current catalog"))?;
            if row.kind != entry.kind || row.parameter_count != entry.parameter_count {
                return Err(referential("cannot rebind private test entry whose descriptor shape changed"));
            }
            entries.push(TestEntryAuthorityV1 {
                test_id: entry.test_id,
                entry_id: row.entry_id,
                kind: entry.kind,
                parameter_count: entry.parameter_count,
                callable: entry.callable.clone(),
            });
        }
        let rebound = Self {
            artifact_identity: catalog.artifact_identity,
            entries,
        };
        rebound.validate_against_catalog(catalog, limits)?;
        Ok(rebound)
    }

    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        self.validate(&ValidationLimits::default())?;
        let mut out = BinaryWriter::new();
        out.write_u32(TEST_ENTRIES_SCHEMA_V1);
        out.write_fixed(&self.artifact_identity.0);
        out.write_u32(
            u32::try_from(self.entries.len())
                .map_err(|_| referential("test entry authority count does not fit wire u32"))?,
        );
        for entry in &self.entries {
            out.write_fixed(&entry.test_id.0);
            out.write_fixed(&entry.entry_id.0);
            out.write_u8(entry.kind as u8);
            out.write_u32(entry.parameter_count);
            entry.callable.write(&mut out)?;
        }
        Ok(out.into_vec())
    }

    pub fn decode_with_allocation_budget(
        bytes: &[u8],
        limits: &ValidationLimits,
        transaction: &mut AllocationBudget,
    ) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes)
            .map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut section = transaction.child(section_limit);
        let decoded = {
            let mut input = Decode {
                reader: BinaryReader::new(bytes),
                limits: *limits,
                allocations: &mut section,
                items_left: limits.max_semantic_entries_per_family,
                depth: 0,
                semantic_world_schema: None,
            };
            let schema = input.reader.read_u32()?;
            if schema != TEST_ENTRIES_SCHEMA_V1 {
                return Err(referential("unsupported private test entry authority schema"));
            }
            let artifact_identity = ArtifactIdentity(input.reader.read_fixed::<32>()?);
            let count = input.reader.read_u32()? as usize;
            if count > limits.max_semantic_entries_per_family || count > input.items_left {
                return Err(ArtifactError::LimitExceeded("private test entry authority count exceeds limit".into()));
            }
            input.items_left -= count;
            let mut entries = input.allocations.vector::<TestEntryAuthorityV1>(count)?;
            for _ in 0..count {
                let test_id = StableTestId(input.reader.read_fixed::<16>()?);
                let entry_id = TestEntryId(input.reader.read_fixed::<16>()?);
                let kind = match input.reader.read_u8()? {
                    0 => TestRegistrationKindV2::Test,
                    1 => TestRegistrationKindV2::Property,
                    2 => TestRegistrationKindV2::Bench,
                    3 => TestRegistrationKindV2::Example,
                    _ => return Err(referential("invalid private test entry registration kind")),
                };
                let parameter_count = input.reader.read_u32()?;
                let callable = StableCallableRef::read(&mut input)?;
                entries.push(TestEntryAuthorityV1 {
                    test_id,
                    entry_id,
                    kind,
                    parameter_count,
                    callable,
                });
            }
            if input.reader.has_remaining() {
                return Err(referential("trailing private test entry authority bytes"));
            }
            Self {
                artifact_identity,
                entries,
            }
        };
        decoded.validate(limits)?;
        transaction.commit_child(section)?;
        Ok(decoded)
    }
}

fn referential(message: impl Into<String>) -> ArtifactError {
    ValidationError::ReferentialIntegrity(message.into()).into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use telos_type_meta::identity::{
        StableCallableOwnerRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef,
    };

    fn callable() -> StableCallableRef {
        StableCallableRef {
            owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
                module: StableModuleRef {
                    project: StableProjectRef::Builtin {
                        namespace: "universe".into(),
                        version: "0".into(),
                    },
                    path: Box::new(["tests".into()]),
                },
                path: Box::new(["Checks".into()]),
            }),
            side: StableDispatchSide::Instance,
            selector: "case".into(),
        }
    }

    #[test]
    fn private_entry_rebind_tracks_catalog_entry_rotation() {
        use crate::test_catalog_v2::{TestCatalogEntryInputV2, TestTargetIdentityV2, TestTargetRoleV2};

        let target = TestTargetIdentityV2 {
            package_digest: [5; 32],
            role: TestTargetRoleV2::LibraryUnit,
        };
        let catalog = TestCatalogSectionV2::from_target_entries(
            target,
            ArtifactIdentity([6; 32]),
            [TestCatalogEntryInputV2 {
                kind: TestRegistrationKindV2::Test,
                module: "m".into(),
                owner: "Checks".into(),
                selector: "case".into(),
                occurrence: 0,
                parameter_count: 0,
                tags: Vec::new(),
                timeout_nanoseconds: None,
                isolation: None,
                skip_reason: None,
            }],
        );
        let row = &catalog.registrations[0];
        let section = TestEntryAuthoritySectionV1 {
            artifact_identity: catalog.artifact_identity,
            entries: vec![TestEntryAuthorityV1 {
                test_id: row.test_id,
                entry_id: row.entry_id,
                kind: row.kind,
                parameter_count: row.parameter_count,
                callable: callable(),
            }],
        };
        section.validate_against_catalog(&catalog, &ValidationLimits::default()).unwrap();

        let rebound_catalog = catalog.with_artifact_identity(ArtifactIdentity([7; 32]));
        let rebound = section.rebind_to_catalog(&rebound_catalog, &ValidationLimits::default()).unwrap();
        assert_eq!(rebound.entries[0].test_id, section.entries[0].test_id);
        assert_ne!(rebound.entries[0].entry_id, section.entries[0].entry_id);
        assert_eq!(rebound.entries[0].callable, section.entries[0].callable);
    }

    #[test]
    fn private_entry_section_round_trips_with_stable_callable_authority() {
        let section = TestEntryAuthoritySectionV1 {
            artifact_identity: ArtifactIdentity([7; 32]),
            entries: vec![TestEntryAuthorityV1 {
                test_id: StableTestId([1; 16]),
                entry_id: TestEntryId([2; 16]),
                kind: TestRegistrationKindV2::Test,
                parameter_count: 0,
                callable: callable(),
            }],
        };
        let bytes = section.encode().unwrap();
        let mut budget = AllocationBudget::new(1 << 20);
        let decoded =
            TestEntryAuthoritySectionV1::decode_with_allocation_budget(&bytes, &ValidationLimits::default(), &mut budget).unwrap();
        assert_eq!(decoded, section);
    }
}
