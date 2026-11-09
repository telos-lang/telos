//! Module-world schema 6 adds exact, unlinked module-function export routes.
//!
//! Schema 6 wraps schema 5 and carries a separate selector table. Function
//! routes remain outside name-based binding exports so consumers cannot widen
//! an exact selector into an overload family.

use crate::codec::{BinaryReader, BinaryWriter};
use crate::module_world::{ArtifactModuleId, Decode, SpanV1, Wire, invalid};
use crate::module_world_v5::{MODULE_WORLD_SCHEMA_V5, ModuleWorldV5};
use crate::{ArtifactError, ValidationError, ValidationLimits};
use telos_type_meta::allocation::{AllocationBudget, AllocationError};

/// Section schema number of [`ModuleWorldV6`].
pub const MODULE_WORLD_SCHEMA_V6: u32 = 6;

/// One exact selector exported by an inline `export fn` declaration.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionExportV1 {
    /// Local module row that owns this route.
    pub module: ArtifactModuleId,
    /// Public module-function base name.
    pub name: String,
    /// Canonical exact selector spelling, such as `parse` or `parse(_)`.
    pub selector: String,
    /// Source span of the inline `export` modifier.
    pub span: SpanV1,
}

impl Wire for FunctionExportV1 {
    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.module.write(out)?;
        self.name.write(out)?;
        self.selector.write(out)?;
        self.span.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                module: ArtifactModuleId::read(input)?,
                name: String::read(input)?,
                selector: String::read(input)?,
                span: SpanV1::read(input)?,
            })
        })
    }
}

/// Module world with separate, exact selector routes for inline function exports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModuleWorldV6 {
    /// Existing portable module world.
    pub module_world: ModuleWorldV5,
    /// Exact function routes, sorted by `(module, public name)`.
    pub function_exports: Vec<FunctionExportV1>,
}

impl Wire for ModuleWorldV6 {
    fn collection_limit(limits: &ValidationLimits) -> usize {
        limits.max_semantic_entries_per_family
    }

    fn write(&self, out: &mut BinaryWriter) -> Result<(), ArtifactError> {
        self.module_world.write(out)?;
        self.function_exports.write(out)
    }

    fn read(input: &mut Decode<'_>) -> Result<Self, ArtifactError> {
        input.nested(|input| {
            Ok(Self {
                module_world: ModuleWorldV5::read(input)?,
                function_exports: Vec::<FunctionExportV1>::read(input)?,
            })
        })
    }
}

impl From<ModuleWorldV5> for ModuleWorldV6 {
    fn from(module_world: ModuleWorldV5) -> Self {
        Self {
            module_world,
            function_exports: Vec::new(),
        }
    }
}

impl ModuleWorldV6 {
    /// Serializes schema 6.
    pub fn encode(&self) -> Result<Vec<u8>, ArtifactError> {
        let mut out = BinaryWriter::new();
        out.write_u32(MODULE_WORLD_SCHEMA_V6);
        self.write(&mut out)?;
        Ok(out.into_vec())
    }

    /// Decodes and validates schema 6 under a cumulative allocation budget.
    pub fn decode_with_allocation_budget(
        bytes: &[u8],
        limits: &ValidationLimits,
        transaction: &mut AllocationBudget,
    ) -> Result<Self, ArtifactError> {
        let section_limit = usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?;
        let mut section = transaction.child(section_limit);
        let world = {
            let mut input = Decode {
                reader: BinaryReader::new(bytes),
                limits: *limits,
                allocations: &mut section,
                items_left: limits.max_semantic_entries_per_family,
                depth: 0,
                semantic_world_schema: None,
            };
            let schema = input.reader.read_u32()?;
            if schema != MODULE_WORLD_SCHEMA_V6 {
                return Err(ValidationError::IncompatibleAbi {
                    kind: "module_world_schema",
                    found: schema,
                    expected: MODULE_WORLD_SCHEMA_V6,
                }
                .into());
            }
            let world = Self::read(&mut input)?;
            if input.reader.has_remaining() {
                return Err(invalid("trailing module-world payload bytes"));
            }
            world
        };
        world.validate(limits)?;
        transaction.commit_child(section).map_err(ArtifactError::Allocation)?;
        Ok(world)
    }

    /// Decodes schema 6 with a default section allocation budget.
    pub fn decode(bytes: &[u8], limits: &ValidationLimits) -> Result<Self, ArtifactError> {
        let mut budget = AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).map_err(|_| ArtifactError::Allocation(AllocationError::Overflow))?);
        Self::decode_with_allocation_budget(bytes, limits, &mut budget)
    }

    /// Decodes schemas 2 through 6, lifting older worlds with no function routes.
    pub fn decode_any_with_allocation_budget(
        bytes: &[u8],
        limits: &ValidationLimits,
        transaction: &mut AllocationBudget,
    ) -> Result<Self, ArtifactError> {
        let schema = BinaryReader::new(bytes).read_u32()?;
        if schema == MODULE_WORLD_SCHEMA_V6 {
            return Self::decode_with_allocation_budget(bytes, limits, transaction);
        }
        let world = ModuleWorldV5::decode_any_with_allocation_budget(bytes, limits, transaction)?;
        Ok(Self::from(world))
    }

    /// Validates the base world and the canonical exact selector side table.
    pub fn validate(&self, limits: &ValidationLimits) -> Result<(), ArtifactError> {
        self.module_world.validate(limits)?;
        if self.function_exports.len() > limits.max_semantic_entries_per_family {
            return Err(invalid("function export table exceeds its item budget"));
        }
        let mut previous: Option<(u32, &str)> = None;
        for export in &self.function_exports {
            let module = self
                .module_world
                .modules
                .get(export.module.0 as usize)
                .ok_or_else(|| invalid("function export references an absent local module"))?;
            if export.name.is_empty() || export.selector.is_empty() || export.span.start > export.span.end {
                return Err(invalid("function export has an empty name or selector, or a reversed source span"));
            }
            if !telos_common::selector::is_canonical_exact_selector(&export.selector) {
                return Err(invalid("function export selector is not canonical exact syntax"));
            }
            let base = export.selector.split_once('(').map_or(export.selector.as_str(), |(base, _)| base);
            let suffix = export.selector.strip_prefix(base).unwrap_or_default();
            if base != export.name || export.name.ends_with('=') || export.selector.starts_with('[') || suffix.starts_with("=(_") {
                return Err(invalid("function export name does not match a named getter or method selector"));
            }
            if module.exports.iter().any(|binding| binding.exported_name == export.name) {
                return Err(invalid("function export overlaps a binding export"));
            }
            let key = (export.module.0, export.name.as_str());
            if previous.is_some_and(|prior| prior >= key) {
                return Err(invalid("function exports are not uniquely sorted by module and name"));
            }
            previous = Some(key);
        }
        Ok(())
    }
}

/// Returns the schema number used by the immediately preceding module world.
pub const fn preceding_schema() -> u32 {
    MODULE_WORLD_SCHEMA_V5
}
