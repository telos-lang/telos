//! Owner-qualified semantic variant keys for metadata and reflection.
//!
//! These keys contain live declaration coordinates; they are not self-contained
//! durable cross-project references. Portable owner conversion is implemented
//! separately in metadata and artifact identity modules.
//!
//! Architecture: `docs/spec/arch/semantic/foundations/semantic-identity.md`.

use crate::identity::DeclarationId;
use telos_common::selector::Selector;

/// Exact variant key in the established declaration-owner namespace.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StableVariantKey {
    pub owner: DeclarationId,
    pub selector: Selector,
}

impl StableVariantKey {
    pub fn new(owner: DeclarationId, selector: Selector) -> Self {
        Self { owner, selector }
    }
}

/// Named family key; deliberately excludes the exact selector shape.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StableVariantFamilyKey {
    pub owner: DeclarationId,
    pub base_name: Box<str>,
}

impl StableVariantFamilyKey {
    pub fn new(owner: DeclarationId, base_name: impl Into<Box<str>>) -> Self {
        Self {
            owner,
            base_name: base_name.into(),
        }
    }
}

/// Positional field key within an exact variant; payload reorder is significant.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StableVariantFieldKey {
    pub variant: StableVariantKey,
    pub index: u32,
}

impl StableVariantFieldKey {
    pub fn new(variant: StableVariantKey, index: u32) -> Self {
        Self { variant, index }
    }
}
