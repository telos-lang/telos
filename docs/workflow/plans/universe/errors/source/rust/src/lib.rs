//! Executable compiler and runtime kernels for the Telos error design.
//! IDs here stand for already resolved owner products. Never use a selector
//! spelling, runtime class name or transient inference variable as an ID.
#![forbid(unsafe_code)]

pub mod assist;
pub mod bridge;
pub mod control;
pub mod flow;
pub mod native;
pub mod recipe;
pub mod render;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TypeId(pub u64);
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Witness(pub u64);
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MemberId(pub u64);

pub const MAX_FRAMES: usize = 64;
pub const MAX_DISPLACED: usize = 8;
pub const MAX_NODES: usize = 64;
pub const MAX_LEVELS: usize = 32;
pub const MAX_BYTES: usize = 64 * 1024;
