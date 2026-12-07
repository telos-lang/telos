//! Portable executable projection and relocation adapters.

mod canonicalize;
pub mod capture;
mod instruction;
pub(crate) mod materialize;
pub mod project;
mod semantic;
pub(crate) mod semantic_materialize;
pub(crate) mod validate;

pub use validate::ExecutableValidationFailure;
