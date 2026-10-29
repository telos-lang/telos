//! Build provenance and immutable local toolchain generation metadata.

mod build_info;
mod generation;
mod version;

pub use build_info::{BuildMetadata, BuildMetadataError, emit_cargo_build_metadata, format_epoch_utc, resolve_build_metadata, source_revision};
pub use generation::{
    ComponentPaths, GenerationDigests, GenerationError, GenerationManifest, GenerationVersions, InstalledGeneration, build_manifest,
    discover_generation_for_executable, load_generation, write_generation_manifest,
};
pub use version::render_version_report;
