//! Runtime typing registry, immutable metadata pools, typing contexts, descriptors, and reification.

pub mod capability;
pub mod conformance_environment;
pub mod context;
pub mod descriptor_materialize;
pub(crate) mod descriptor_project;
pub mod descriptor_plan;
pub mod environment;
pub(crate) mod generic_inference;
pub mod handle;
pub mod identity;
pub mod inspect;
pub mod loader;
pub mod membership;
pub mod overlay;
pub mod registry;
pub(crate) mod relation;
pub mod reify;
pub mod side_table;

pub use capability::*;
pub use conformance_environment::*;
pub use context::*;
pub use environment::*;
pub use handle::*;
pub use loader::*;
pub use overlay::*;
pub use registry::*;
pub use reify::*;
pub use side_table::*;
