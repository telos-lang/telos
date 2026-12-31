//! Protocol-neutral tooling products for pattern completion, missing-case plans, and match generation (Part 06).

pub mod patterns;
pub mod witness_format;
pub use patterns::*;
pub use witness_format::{format_coverage_witness, format_coverage_witnesses};
