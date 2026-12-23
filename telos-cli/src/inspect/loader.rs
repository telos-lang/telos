//! Lazy, budgeted decoding of `.telosc` container sections for inspection.

use std::cell::OnceCell;
use telos_compiler_artifact::BinaryReader;
use telos_compiler_artifact::container::TeloscContainerView;
use telos_compiler_artifact::executable::image::{ExecutableImageLimitsV1, ExecutableImageV1};
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::metadata::MetadataSectionV1;
use telos_compiler_artifact::module_world_v5::ModuleWorldV5;
use telos_compiler_artifact::module_world_v8::ModuleWorldV8;
use telos_compiler_artifact::presentation::PresentationSectionV1;
use telos_compiler_artifact::query::QueryImageV4;
use telos_compiler_artifact::section::SectionKind;
use telos_compiler_artifact::semantic::world::SemanticWorldV4;
use telos_type_meta::allocation::AllocationBudget;

/// Demand-driven section loader for a `.telosc` artifact.
pub struct ArtifactLoader<'a> {
    pub bytes: &'a [u8],
    pub limits: ValidationLimits,
    pub view: TeloscContainerView<'a>,
    module_world: OnceCell<Result<ModuleWorldV5, String>>,
    semantic_world: OnceCell<Result<SemanticWorldV4, String>>,
    query_image: OnceCell<Result<QueryImageV4, String>>,
    metadata: OnceCell<Result<MetadataSectionV1, String>>,
    presentation: OnceCell<Result<PresentationSectionV1, String>>,
    executable: OnceCell<Result<ExecutableImageV1, String>>,
}

impl<'a> ArtifactLoader<'a> {
    /// Creates a new loader around the container in `bytes`.
    pub fn new(bytes: &'a [u8], limits: ValidationLimits) -> Result<Self, String> {
        let view = TeloscContainerView::parse(bytes, &limits).map_err(|e| e.to_string())?;
        Ok(Self {
            bytes,
            limits,
            view,
            module_world: OnceCell::new(),
            semantic_world: OnceCell::new(),
            query_image: OnceCell::new(),
            metadata: OnceCell::new(),
            presentation: OnceCell::new(),
            executable: OnceCell::new(),
        })
    }

    /// Returns the decoded [`ModuleWorldV5`] if present in the artifact.
    pub fn module_world(&self) -> Result<&ModuleWorldV5, &str> {
        self.module_world
            .get_or_init(|| {
                let bytes = self
                    .view
                    .get_section(SectionKind::ModuleWorld)
                    .ok_or_else(|| "ModuleWorld section not present in artifact".to_string())?;
                let available = usize::try_from(self.limits.max_decoded_section_bytes).map_err(|_| "allocation overflow".to_string())?;
                let mut budget = AllocationBudget::new(available);
                let payload_schema = BinaryReader::new(bytes).read_u32().map_err(|error| error.to_string())?;
                let directory_schema = self
                    .module_world_schema()
                    .ok_or_else(|| "ModuleWorld schema missing from section directory".to_string())?;
                if payload_schema != directory_schema {
                    return Err(format!(
                        "ModuleWorld payload schema {payload_schema} does not match directory schema {directory_schema}"
                    ));
                }
                ModuleWorldV8::decode_any_with_allocation_budget(bytes, &self.limits, &mut budget)
                    .map(|world| world.module_world.module_world)
                    .map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(|s| s.as_str())
    }

    /// Returns the schema version recorded for the module-world section.
    ///
    /// This is useful when inspection consumers work with the common V5 view:
    /// older schemas remain decodable to that view, but do not carry schema-8
    /// linked-route authority.
    pub fn module_world_schema(&self) -> Option<u32> {
        self.view
            .directory()
            .iter()
            .find(|entry| entry.kind == SectionKind::ModuleWorld)
            .map(|entry| entry.schema_version)
    }

    /// Returns the decoded [`SemanticWorldV4`] if present in the artifact.
    pub fn semantic_world(&self) -> Result<&SemanticWorldV4, &str> {
        self.semantic_world
            .get_or_init(|| {
                let bytes = self
                    .view
                    .get_section(SectionKind::SemanticWorld)
                    .ok_or_else(|| "SemanticWorld section not present in artifact".to_string())?;
                let mut budget = self.limits.max_decoded_section_bytes;
                SemanticWorldV4::decode_with_budget(bytes, &self.limits, &mut budget).map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(|s| s.as_str())
    }

    /// Returns the decoded [`QueryImageV4`] if present in the artifact.
    pub fn query_image(&self) -> Result<&QueryImageV4, &str> {
        self.query_image
            .get_or_init(|| {
                let bytes = self
                    .view
                    .get_section(SectionKind::QueryImage)
                    .ok_or_else(|| "QueryImage section not present in artifact".to_string())?;
                let mut budget = self.limits.max_decoded_section_bytes;
                QueryImageV4::decode_with_budget(bytes, &self.limits, &mut budget).map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(|s| s.as_str())
    }

    /// Returns the decoded [`MetadataSectionV1`] if present in the artifact.
    pub fn metadata(&self) -> Result<&MetadataSectionV1, &str> {
        self.metadata
            .get_or_init(|| {
                let bytes = self
                    .view
                    .get_section(SectionKind::Metadata)
                    .ok_or_else(|| "Metadata section not present in artifact".to_string())?;
                let mut budget = self.limits.max_decoded_section_bytes;
                MetadataSectionV1::decode_with_budget(bytes, &self.limits, &mut budget).map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(|s| s.as_str())
    }

    /// Returns the decoded [`PresentationSectionV1`] if present in the artifact.
    pub fn presentation(&self) -> Result<&PresentationSectionV1, &str> {
        self.presentation
            .get_or_init(|| {
                let bytes = self
                    .view
                    .get_section(SectionKind::Presentation)
                    .ok_or_else(|| "Presentation section not present in artifact".to_string())?;
                let mut allocations = AllocationBudget::new(32 * 1024 * 1024);
                PresentationSectionV1::decode_with_allocation_budget(bytes, &self.limits, &mut allocations).map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(|s| s.as_str())
    }

    pub fn cli_schema_version(&self) -> Option<u32> {
        self.view
            .directory()
            .iter()
            .find(|e| e.kind == SectionKind::CliSchema)
            .map(|e| e.schema_version)
    }
    /// Returns the decoded [`telos_compiler_artifact::cli_schema::CliSchemaSectionV2`]
    /// if the artifact carries a `CLI_SCHEMA` section, or `Ok(None)` when absent.
    pub fn cli_schema(&self) -> Result<Option<telos_compiler_artifact::cli_schema::CliSchemaSectionV2>, String> {
        let Some(bytes) = self.view.get_section(SectionKind::CliSchema) else {
            return Ok(None);
        };
        if !self.cli_schema_version().is_some_and(|v| bytes.starts_with(&v.to_le_bytes())) {
            return Err("CLI_SCHEMA directory and payload versions disagree".into());
        }
        let limits = telos_compiler_artifact::cli_schema::CliSchemaLimitsV1::default();
        let mut allocations = AllocationBudget::new(32 * 1024 * 1024);
        telos_compiler_artifact::cli_schema::CliSchemaSectionV2::decode(bytes, &limits, &mut allocations)
            .map(Some)
            .map_err(|e| e.to_string())
    }

    /// Returns the decoded [`ExecutableImageV1`] if present in the artifact.
    pub fn executable(&self) -> Result<&ExecutableImageV1, &str> {
        self.executable
            .get_or_init(|| {
                let bytes = self
                    .view
                    .get_section(SectionKind::Executable)
                    .ok_or_else(|| "Executable section not present in artifact".to_string())?;
                let caps = ExecutableImageLimitsV1::default();
                let mut budget = AllocationBudget::new(32 * 1024 * 1024);
                ExecutableImageV1::decode(bytes, &self.limits, &caps, &mut budget).map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(|s| s.as_str())
    }
}
