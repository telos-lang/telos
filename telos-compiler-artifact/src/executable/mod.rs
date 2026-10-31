//! Portable executable recipes, independent of live VM state.
//!
//! Instruction decoding is the first implemented boundary. Complete image
//! validation and VM materialization are separate prerequisites to execution.

pub mod compatibility;
pub mod constant;
pub mod image;
pub mod instruction;
pub mod module;
pub mod prototype;
pub mod semantic;
pub mod staging;

/// Legacy closed executable image schema. New readers continue to decode it.
pub const EXECUTABLE_SCHEMA_V1: u32 = 1;
/// Executable image schema that adds portable foreign detached-method references.
pub const EXECUTABLE_SCHEMA_V2: u32 = 2;
/// Previous portable instruction set, retained for explicit compatibility checks.
pub const PORTABLE_BYTECODE_ABI_V1: u32 = 1;
/// Portable instruction set including owner-local static-constant reads.
pub const PORTABLE_BYTECODE_ABI_V2: u32 = 2;
pub const EMITTER_ABI_V1: u32 = 1;
pub const VM_OPERAND_FRAME_ABI_V1: u32 = 1;
pub const NATIVE_RUNTIME_ABI_V1: u32 = 1;
