//! `.telosc` binary container encoding, decoding, and structural validation.

use crate::codec::{BinaryReader, BinaryWriter};
use crate::digest::{ArtifactDigest, ArtifactHasher, DOMAIN_ARTIFACT, DOMAIN_SECTION};
use crate::error::{ArtifactError, CodecError, ContainerError};
use crate::executable::staging::StagedExecutableSectionV1;
use crate::header::{TeloscCapabilities, TeloscHeaderV2};
use crate::limits::ValidationLimits;
use crate::section::{SECTION_DIRECTORY_ENTRY_SIZE, SectionDirectoryEntryV1, SectionFlags, SectionKind};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};

/// Builder for constructing deterministic `.telosc` container artifacts.
pub struct TeloscContainerBuilder {
    header: TeloscHeaderV2,
    sections: Vec<PendingSection>,
}

struct PendingSection {
    kind: SectionKind,
    schema_version: u32,
    flags: SectionFlags,
    data: Vec<u8>,
}

impl TeloscContainerBuilder {
    pub fn new(header: TeloscHeaderV2) -> Self {
        Self { header, sections: Vec::new() }
    }

    pub fn add_section(&mut self, kind: SectionKind, schema_version: u32, flags: SectionFlags, data: Vec<u8>) {
        self.sections.push(PendingSection {
            kind,
            schema_version,
            flags,
            data,
        });
    }

    /// Adds executable bytes to a compiler artifact as an explicitly
    /// non-authoritative staging section. The portable-executable capability
    /// remains unavailable until a later validator grants executable authority.
    pub fn stage_executable_section(&mut self, staged: StagedExecutableSectionV1) -> Result<(), ArtifactError> {
        if self.header.capabilities.contains(TeloscCapabilities::PORTABLE_EXECUTABLE) {
            return Err(ContainerError::UnvalidatedExecutableCapability.into());
        }
        if self.sections.iter().any(|section| section.kind == SectionKind::Executable) {
            return Err(ContainerError::DuplicateSection(SectionKind::Executable).into());
        }
        self.add_section(SectionKind::Executable, staged.schema_version(), SectionFlags::empty(), staged.into_payload());
        Ok(())
    }

    /// Assembles and serializes the complete container artifact.
    pub fn build(mut self) -> Result<Vec<u8>, ArtifactError> {
        // Sort sections canonically by SectionKind
        self.sections.sort_by_key(|s| s.kind.tag());

        self.header.section_count = self.sections.len() as u32;

        // First pass: encode dummy header to compute exact header length and artifact_digest_offset
        let mut dummy_writer = BinaryWriter::new();
        let _artifact_digest_offset = self.header.encode(&mut dummy_writer);
        let header_len = dummy_writer.len();

        let dir_len = self.sections.len() * SECTION_DIRECTORY_ENTRY_SIZE;
        let mut current_offset = (header_len + dir_len) as u64;

        // Compute directory entries and section digests
        let mut directory = Vec::with_capacity(self.sections.len());
        for sec in &self.sections {
            let encoded_len = sec.data.len() as u64;
            let decoded_len = encoded_len; // Uncompressed in v1
            let digest = ArtifactDigest::digest_domain(DOMAIN_SECTION, &sec.data);

            directory.push(SectionDirectoryEntryV1 {
                kind: sec.kind,
                schema_version: sec.schema_version,
                flags: sec.flags,
                offset: current_offset,
                encoded_len,
                decoded_len,
                digest,
            });

            current_offset += encoded_len;
        }

        // Serialize directory
        let mut dir_writer = BinaryWriter::with_capacity(dir_len);
        for entry in &directory {
            dir_writer.write_u32(entry.kind.tag());
            dir_writer.write_u32(entry.schema_version);
            dir_writer.write_u32(entry.flags.bits());
            dir_writer.write_u64(entry.offset);
            dir_writer.write_u64(entry.encoded_len);
            dir_writer.write_u64(entry.decoded_len);
            dir_writer.write_fixed(entry.digest.as_bytes());
        }
        let dir_bytes = dir_writer.into_vec();

        // Compute whole artifact digest
        // artifact_digest = digest(header with zeroed artifact_digest + directory + sections)
        let mut header_zeroed_writer = BinaryWriter::with_capacity(header_len);
        let mut zeroed_header = self.header.clone();
        zeroed_header.artifact_digest = ArtifactDigest::ZERO;
        zeroed_header.encode(&mut header_zeroed_writer);
        let header_zeroed_bytes = header_zeroed_writer.into_vec();

        let mut artifact_hasher = ArtifactHasher::new_domain(DOMAIN_ARTIFACT);
        artifact_hasher.write(&header_zeroed_bytes);
        artifact_hasher.write(&dir_bytes);
        for sec in &self.sections {
            artifact_hasher.write(&sec.data);
        }
        let final_artifact_digest = artifact_hasher.finalize();

        // Encode final header with the computed artifact_digest
        self.header.artifact_digest = final_artifact_digest;
        let mut final_header_writer = BinaryWriter::with_capacity(header_len);
        self.header.encode(&mut final_header_writer);
        let final_header_bytes = final_header_writer.into_vec();

        // Assemble full payload
        let total_size = header_len + dir_len + self.sections.iter().map(|s| s.data.len()).sum::<usize>();
        let mut output = Vec::with_capacity(total_size);
        output.extend_from_slice(&final_header_bytes);
        output.extend_from_slice(&dir_bytes);
        for sec in self.sections {
            output.extend_from_slice(&sec.data);
        }

        Ok(output)
    }
}

/// Zero-copy read-only view of a validated `.telosc` container.
#[derive(Clone, Debug)]
pub struct TeloscContainerView<'a> {
    pub header: TeloscHeaderV2,
    pub directory: Vec<SectionDirectoryEntryV1>,
    raw_data: &'a [u8],
}

impl<'a> TeloscContainerView<'a> {
    /// Parses and strictly validates a container binary buffer against resource limits.
    pub fn parse(data: &'a [u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut allocations = AllocationBudget::new(section_limit);
        Self::parse_with_allocation_budget(data, limits, &mut allocations)
    }

    /// Parses a container while charging its owned directory to the load transaction.
    pub fn parse_with_allocation_budget(data: &'a [u8], limits: &ValidationLimits, transaction: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut allocations = transaction.child(section_limit);
        let view = Self::parse_inner(data, limits, &mut allocations)?;
        transaction.commit_child(allocations)?;
        Ok(view)
    }

    fn parse_inner(data: &'a [u8], limits: &ValidationLimits, allocations: &mut AllocationBudget) -> Result<Self, ArtifactError> {
        if data.len() as u64 > limits.max_artifact_bytes {
            return Err(ArtifactError::LimitExceeded(format!(
                "artifact size ({} bytes) exceeds limit of {} bytes",
                data.len(),
                limits.max_artifact_bytes
            )));
        }

        let mut reader = BinaryReader::new(data);
        let (header, artifact_digest_offset) = TeloscHeaderV2::decode_with_allocation_budget(&mut reader, limits, allocations)?;

        let dir_entry_count = header.section_count as usize;
        let dir_bytes_len = dir_entry_count
            .checked_mul(SECTION_DIRECTORY_ENTRY_SIZE)
            .ok_or_else(|| ArtifactError::LimitExceeded("section directory size overflow".into()))?;
        if reader.remaining() < dir_bytes_len {
            return Err(CodecError::UnexpectedEof.into());
        }

        let dir_start_pos = reader.position();
        let mut directory = allocations.vector::<SectionDirectoryEntryV1>(dir_entry_count)?;

        for _ in 0..dir_entry_count {
            let kind_tag = reader.read_u32()?;
            let kind = SectionKind::from_tag(kind_tag);
            let schema_version = reader.read_u32()?;
            let flags_bits = reader.read_u32()?;
            let flags = SectionFlags::from_bits(flags_bits).ok_or(ContainerError::UnsupportedSectionFlags(flags_bits))?;
            if flags.contains(SectionFlags::COMPRESSED) {
                return Err(ContainerError::UnsupportedSectionFlags(flags_bits).into());
            }
            let supported_schema = match kind {
                SectionKind::ModuleWorld => {
                    schema_version == crate::module_world::MODULE_WORLD_SCHEMA_V2
                        || schema_version == crate::module_world::MODULE_WORLD_SCHEMA_V3
                        || schema_version == crate::module_world::MODULE_WORLD_SCHEMA_V4
                        || schema_version == crate::module_world_v5::MODULE_WORLD_SCHEMA_V5
                        || schema_version == crate::module_world_v6::MODULE_WORLD_SCHEMA_V6
                        || schema_version == crate::module_world_v7::MODULE_WORLD_SCHEMA_V7
                        || schema_version == crate::module_world_v8::MODULE_WORLD_SCHEMA_V8
                }
                SectionKind::SemanticWorld => crate::semantic::world::semantic_world_schema_supported(schema_version),
                SectionKind::QueryImage => schema_version == crate::query::QUERY_IMAGE_SCHEMA_V4 || schema_version == crate::query::QUERY_IMAGE_SCHEMA_V5,
                SectionKind::Metadata => schema_version == crate::metadata::METADATA_SECTION_SCHEMA_V1,
                SectionKind::Presentation => schema_version == crate::presentation::PRESENTATION_SCHEMA_V2,
                SectionKind::Attributes => matches!(
                    schema_version,
                    crate::attribute::ATTRIBUTE_SECTION_SCHEMA_V1 | crate::attribute::ATTRIBUTE_SECTION_SCHEMA_V2 | crate::attribute::ATTRIBUTE_SECTION_SCHEMA_V3
                ),
                SectionKind::TestCatalogV2 => {
                    schema_version == crate::test_catalog_v2::TEST_CATALOG_V2_SCHEMA_V1
                        || schema_version == crate::test_catalog_v2::TEST_CATALOG_V2_SCHEMA_V2
                        || schema_version == crate::test_catalog_v2::TEST_CATALOG_V2_SCHEMA_V3
                        || schema_version == crate::test_catalog_v2::TEST_CATALOG_V2_SCHEMA_V4
                        || schema_version == crate::test_catalog_v2::TEST_CATALOG_V2_SCHEMA_V5
                }
                SectionKind::TestEntries => schema_version == crate::test_entries_v1::TEST_ENTRIES_SCHEMA_V1,
                SectionKind::CliSchema => {
                    schema_version == crate::cli_schema::CLI_SCHEMA_SCHEMA_V1 || schema_version == crate::cli_schema::CLI_SCHEMA_SCHEMA_V2
                }
                SectionKind::RegistrationEntries => schema_version == crate::registration_entries_v1::REGISTRATION_ENTRIES_SCHEMA_V1,
                SectionKind::Executable => {
                    schema_version == crate::executable::EXECUTABLE_SCHEMA_V1
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V2
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V3
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V4
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V5
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V6
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V7
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V8
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V9
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V10
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V11
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V12
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V13
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V14
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V15
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V16
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V17
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V18
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V19
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V20
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V21
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V22
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V23
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V24
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V25
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V26
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V27
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V28
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V29
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V30
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V31
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V32
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V33
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V34
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V35
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V36
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V37
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V38
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V39
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V40
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V41
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V42
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V43
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V44
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V45
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V46
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V47
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V48
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V49
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V50
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V51
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V52
                        || schema_version == crate::executable::EXECUTABLE_SCHEMA_V53
                }
                SectionKind::Unknown(_) => true,
                _ => schema_version == 1,
            };
            if !supported_schema {
                return Err(ContainerError::UnsupportedSectionSchema {
                    section: kind,
                    schema: schema_version,
                }
                .into());
            }
            let offset = reader.read_u64()?;
            let encoded_len = reader.read_u64()?;
            let decoded_len = reader.read_u64()?;
            let digest = ArtifactDigest(reader.read_fixed::<32>()?);

            // Duplicate section detection
            if directory.iter().any(|entry| entry.kind == kind) {
                return Err(ContainerError::DuplicateSection(kind).into());
            }

            // Unknown required section rejection
            if matches!(kind, SectionKind::Unknown(_)) && flags.contains(SectionFlags::REQUIRED) {
                return Err(ContainerError::UnknownRequiredSection { tag: kind.tag() }.into());
            }

            // Section budget violation
            if encoded_len > limits.max_encoded_section_bytes {
                return Err(ContainerError::SectionBudgetViolation {
                    section: kind,
                    size: encoded_len,
                    budget: limits.max_encoded_section_bytes,
                }
                .into());
            }

            // Offset + length overflow check
            let end = offset.checked_add(encoded_len).ok_or(ContainerError::OffsetOverflow {
                section: kind,
                offset,
                len: encoded_len,
            })?;

            if end > data.len() as u64 {
                return Err(ContainerError::OutOfFileSection {
                    section: kind,
                    end,
                    file_len: data.len() as u64,
                }
                .into());
            }

            directory.push(SectionDirectoryEntryV1 {
                kind,
                schema_version,
                flags,
                offset,
                encoded_len,
                decoded_len,
                digest,
            });
        }
        let dir_end_pos = reader.position();

        // Header and directory cannot overlap with any section
        for entry in &directory {
            if entry.offset < dir_end_pos as u64 {
                return Err(ContainerError::OffsetOverflow {
                    section: entry.kind,
                    offset: entry.offset,
                    len: entry.encoded_len,
                }
                .into());
            }
        }

        // Section count is tightly bounded, so pairwise checks avoid an
        // uncharged clone-and-sort scratch allocation.
        for (index, left) in directory.iter().enumerate() {
            for right in &directory[index + 1..] {
                let (first, second) = if left.offset <= right.offset { (left, right) } else { (right, left) };
                if first.offset + first.encoded_len > second.offset {
                    return Err(ContainerError::OverlappingSections {
                        first: first.kind,
                        second: second.kind,
                    }
                    .into());
                }
            }
        }

        // Section payload digest verification
        for entry in &directory {
            let sec_bytes = &data[entry.offset as usize..(entry.offset + entry.encoded_len) as usize];
            if entry.kind == SectionKind::Attributes && crate::attribute::attribute_section_schema(sec_bytes)? != entry.schema_version {
                return Err(CodecError::CorruptedData("ATTRIBUTES directory and payload schema disagree".into()).into());
            }
            let actual_digest = ArtifactDigest::digest_domain(DOMAIN_SECTION, sec_bytes);
            if actual_digest != entry.digest {
                return Err(ContainerError::SectionDigestMismatch {
                    section: entry.kind,
                    expected: entry.digest,
                    actual: actual_digest,
                }
                .into());
            }
        }

        // Verify required sections are present
        if !directory.iter().any(|entry| entry.kind == SectionKind::ModuleWorld) {
            return Err(ContainerError::MissingRequiredSection(SectionKind::ModuleWorld).into());
        }
        if !directory.iter().any(|entry| entry.kind == SectionKind::SemanticWorld) {
            return Err(ContainerError::MissingRequiredSection(SectionKind::SemanticWorld).into());
        }
        if header.capabilities.contains(TeloscCapabilities::CANONICAL_COMPILER_IMAGE_V1) && !directory.iter().any(|entry| entry.kind == SectionKind::QueryImage)
        {
            return Err(ContainerError::MissingRequiredSection(SectionKind::QueryImage).into());
        }
        if header.capabilities.contains(TeloscCapabilities::RUNTIME_PUBLIC_METADATA) && !directory.iter().any(|entry| entry.kind == SectionKind::Metadata) {
            return Err(ContainerError::MissingRequiredSection(SectionKind::Metadata).into());
        }

        if header.capabilities.contains(TeloscCapabilities::PORTABLE_EXECUTABLE) && !directory.iter().any(|entry| entry.kind == SectionKind::Executable) {
            return Err(ContainerError::MissingRequiredSection(SectionKind::Executable).into());
        }
        if header.capabilities.contains(TeloscCapabilities::PRESENTATION) && !directory.iter().any(|entry| entry.kind == SectionKind::Presentation) {
            return Err(ContainerError::MissingRequiredSection(SectionKind::Presentation).into());
        }
        if header.capabilities.contains(TeloscCapabilities::TEST_CATALOG) && !directory.iter().any(|entry| entry.kind == SectionKind::TestCatalog) {
            return Err(ContainerError::MissingRequiredSection(SectionKind::TestCatalog).into());
        }
        let has_attributes_section = directory.iter().any(|entry| entry.kind == SectionKind::Attributes);
        if header.capabilities.contains(TeloscCapabilities::ATTRIBUTE_PUBLICATION) && !has_attributes_section {
            return Err(ContainerError::MissingRequiredSection(SectionKind::Attributes).into());
        }
        let has_test_catalog_v2 = directory.iter().any(|entry| entry.kind == SectionKind::TestCatalogV2);
        let has_test_entries = directory.iter().any(|entry| entry.kind == SectionKind::TestEntries);
        if has_test_entries && !has_test_catalog_v2 {
            return Err(ContainerError::CapabilitySectionMismatch {
                section: SectionKind::TestEntries,
                reason: "private test entry authority requires TEST_CATALOG_V2",
            }
            .into());
        }
        if header.capabilities.contains(TeloscCapabilities::DIRECT_ENTRIES_V2)
            && (!header.capabilities.contains(TeloscCapabilities::PORTABLE_EXECUTABLE) || !has_test_catalog_v2 || !has_test_entries)
        {
            return Err(ContainerError::CapabilitySectionMismatch {
                section: SectionKind::TestEntries,
                reason: "DIRECT_ENTRIES_V2 requires PORTABLE_EXECUTABLE, TEST_CATALOG_V2, and TEST_ENTRIES_V1",
            }
            .into());
        }
        if has_attributes_section && !header.capabilities.contains(TeloscCapabilities::ATTRIBUTE_PUBLICATION) {
            return Err(ContainerError::CapabilitySectionMismatch {
                section: SectionKind::Attributes,
                reason: "ATTRIBUTES section requires TeloscCapabilities::ATTRIBUTE_PUBLICATION",
            }
            .into());
        }
        let has_cli_schema = directory.iter().any(|entry| entry.kind == SectionKind::CliSchema);
        if header.capabilities.contains(TeloscCapabilities::CLI_SCHEMA) && !has_cli_schema {
            return Err(ContainerError::MissingRequiredSection(SectionKind::CliSchema).into());
        }
        if has_cli_schema && !header.capabilities.contains(TeloscCapabilities::CLI_SCHEMA) {
            return Err(ContainerError::CapabilitySectionMismatch {
                section: SectionKind::CliSchema,
                reason: "CLI_SCHEMA section requires TeloscCapabilities::CLI_SCHEMA",
            }
            .into());
        }
        let has_reg_entries = directory.iter().any(|entry| entry.kind == SectionKind::RegistrationEntries);
        if header.capabilities.contains(TeloscCapabilities::REGISTRATION_ENTRIES) && !has_reg_entries {
            return Err(ContainerError::MissingRequiredSection(SectionKind::RegistrationEntries).into());
        }
        if has_reg_entries && !header.capabilities.contains(TeloscCapabilities::REGISTRATION_ENTRIES) {
            return Err(ContainerError::CapabilitySectionMismatch {
                section: SectionKind::RegistrationEntries,
                reason: "REGISTRATION_ENTRIES_V1 section requires TeloscCapabilities::REGISTRATION_ENTRIES",
            }
            .into());
        }

        // Verify whole-artifact digest
        let mut artifact_hasher = ArtifactHasher::new_domain(DOMAIN_ARTIFACT);
        // Header with artifact_digest bytes zeroed
        artifact_hasher.write(&data[0..artifact_digest_offset]);
        artifact_hasher.write(&[0u8; 32]);
        artifact_hasher.write(&data[artifact_digest_offset + 32..dir_start_pos]);
        // Directory bytes
        artifact_hasher.write(&data[dir_start_pos..dir_end_pos]);
        // Section bytes in directory order
        for entry in &directory {
            let sec_bytes = &data[entry.offset as usize..(entry.offset + entry.encoded_len) as usize];
            artifact_hasher.write(sec_bytes);
        }
        let computed_artifact_digest = artifact_hasher.finalize();
        if computed_artifact_digest != header.artifact_digest {
            return Err(ContainerError::ArtifactDigestMismatch {
                expected: header.artifact_digest,
                actual: computed_artifact_digest,
            }
            .into());
        }

        Ok(Self {
            header,
            directory,
            raw_data: data,
        })
    }

    pub fn header(&self) -> &TeloscHeaderV2 {
        &self.header
    }

    pub fn directory(&self) -> &[SectionDirectoryEntryV1] {
        &self.directory
    }

    pub fn get_section(&self, kind: SectionKind) -> Option<&'a [u8]> {
        let entry = self.directory.iter().find(|e| e.kind == kind)?;
        let start = entry.offset as usize;
        let end = start + entry.encoded_len as usize;
        Some(&self.raw_data[start..end])
    }

    pub fn require_section(&self, kind: SectionKind) -> Result<&'a [u8], ContainerError> {
        self.get_section(kind).ok_or(ContainerError::MissingRequiredSection(kind))
    }
}
