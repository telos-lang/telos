//! Stable encoding for the first RIF-006 forwarding-getter body evidence.
//! This is a digest helper, not a portable certificate row or authority grant.

use super::{compatibility::PortableNativeAnchorV1, constant::MethodRecipeV1};
use crate::{ArtifactError, BinaryWriter, digest::ArtifactDigest, module_world::Wire};
use telos_type_meta::identity::StableCallableRef;

/// Encode only normalized, relocation-independent body evidence.
/// Callers must independently validate the closed forwarding grammar and
/// callable authority. Changes to the grammar require a new version.
pub fn forwarding_getter_body_digest(
    semantic_version: u32,
    compiler_version: u32,
    wrapper: &StableCallableRef,
    delegated: &StableCallableRef,
    operation: &str,
    recipe: &MethodRecipeV1,
    anchor: &PortableNativeAnchorV1,
) -> Result<ArtifactDigest, ArtifactError> {
    let mut bytes = BinaryWriter::new();
    semantic_version.write(&mut bytes)?;
    compiler_version.write(&mut bytes)?;
    wrapper.write(&mut bytes)?;
    delegated.write(&mut bytes)?;
    operation.to_owned().write(&mut bytes)?;
    anchor.binding_key.write(&mut bytes)?;
    recipe.signature.write(&mut bytes)?;
    recipe.origin.write(&mut bytes)?;
    recipe.visibility.write(&mut bytes)?;
    recipe.holder.write(&mut bytes)?;
    recipe.access_owner.write(&mut bytes)?;
    recipe.attributes_frozen.write(&mut bytes)?;
    anchor.owner.write(&mut bytes)?;
    anchor.signature.write(&mut bytes)?;
    anchor.contract_identity.write(&mut bytes)?;
    Ok(ArtifactDigest::digest_domain("telos.rif.wrapper.forwarding-getter.body.v1", bytes.as_slice()))
}
