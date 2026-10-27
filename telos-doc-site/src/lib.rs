//! Static multi-page documentation site generated from Telosdoc `PRESENTATION` records.
//!
//! The crate is a pure presentation consumer (`TLD-I1`): it turns decoded
//! [`PresentationSectionV1`](phalcom_compiler_artifact::presentation::PresentationSectionV1)
//! records into an in-memory file set and performs no I/O. It never reads
//! source, never adds semantic authority, and never emits machine-local paths.
//! The contract and its invariants (`SITE-I1`…`SITE-I11`) live in
//! `docs/implementation-spec/telosdoc/site-generation.md`.

#![warn(missing_docs)]

pub mod bundle;
pub mod compose;
pub mod doc_id;
pub mod error;
pub mod generate;
mod highlight;
pub mod html;
pub mod indexes;
mod json;
pub mod label;
pub mod limits;
pub mod links;
pub mod markdown;
mod model;
mod nav;
mod page;
pub mod path;
pub mod placement;
pub mod route;
mod search;

pub use bundle::{Bundle, generate_bundle};
pub use compose::Dependency;
pub use error::SiteError;
pub use generate::{CompilerDiagnostic, PackageLabel, SiteDiagnostic, SiteFiles, SiteInput, generate, generate_composed};
pub use limits::SiteLimits;
pub use path::SitePath;
