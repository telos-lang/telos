//! Runtime typing registry, immutable metadata pools, typing contexts, descriptors, and reification.

pub(crate) mod arm_contract;
pub mod capability;
pub mod conformance_environment;
pub mod context;
pub mod descriptor_materialize;
pub mod descriptor_plan;
pub(crate) mod descriptor_project;
pub mod environment;
pub(crate) mod generic_inference;
pub mod handle;
pub mod identity;
pub mod inspect;
pub mod loader;
pub mod membership;
pub mod overlay;
pub(crate) mod proxy_surface;
pub mod registry;
pub mod reify;
pub(crate) mod relation;
pub(crate) mod rest_specialization;
pub(crate) mod runtime_conformance;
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
