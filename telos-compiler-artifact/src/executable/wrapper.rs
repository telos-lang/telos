//! Stable encoding for the first opt.runtime.source-wrapper-intrinsics forwarding-getter body evidence.
//! This is a digest helper, not a portable certificate row or authority grant.

use super::{compatibility::PortableNativeAnchorV1, constant::MethodRecipeV1, semantic::PortableRuntimeIntrinsicOperationV1};
use crate::{
    ArtifactError, BinaryWriter, ValidationLimits,
    digest::ArtifactDigest,
    module_world::{Decode, Wire, record},
};
use telos_type_meta::identity::StableCallableRef;

// A typed certificate payload, deliberately not yet admitted in an image
// schema. Wire integration must land atomically with CertifiedWrapper sites.
record!(PortableRuntimeIntrinsicWrapperCertificateV1 {
    callable: StableCallableRef,
    delegated_callable: StableCallableRef,
    operation: PortableRuntimeIntrinsicOperationV1,
    body_digest: [u8; 32],
    semantic_normalization_version: u32,
    compiler_normalization_version: u32,
});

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::BinaryReader;
    use telos_type_meta::{
        allocation::AllocationBudget,
        identity::{StableCallableOwnerRef, StableDeclarationRef, StableDispatchSide, StableModuleRef, StableProjectRef},
    };

    #[test]
    fn forwarding_certificate_wire_preserves_exact_identity_and_rejects_truncation() {
        let owner = StableCallableOwnerRef::Declaration(StableDeclarationRef {
            module: StableModuleRef {
                project: StableProjectRef::Builtin {
                    namespace: "universe".into(),
                    version: "0.1.0".into(),
                },
                path: vec!["collection".into(), "bytes".into()].into_boxed_slice(),
            },
            path: vec!["Bytes".into()].into_boxed_slice(),
        });
        let wrapper = StableCallableRef {
            owner: owner.clone(),
            side: StableDispatchSide::Instance,
            selector: "size".into(),
        };
        let delegated = StableCallableRef {
            owner,
            side: StableDispatchSide::Instance,
            selector: "rawSize".into(),
        };
        let cert = PortableRuntimeIntrinsicWrapperCertificateV1 {
            callable: wrapper,
            delegated_callable: delegated,
            operation: PortableRuntimeIntrinsicOperationV1::BytesSize,
            body_digest: [37; 32],
            semantic_normalization_version: 1,
            compiler_normalization_version: 1,
        };
        let mut writer = BinaryWriter::new();
        cert.write(&mut writer).unwrap();
        let bytes = writer.into_vec();
        for length in [bytes.len(), bytes.len() - 1, 0] {
            let mut budget = AllocationBudget::new(4096);
            let mut input = Decode {
                reader: BinaryReader::new(&bytes[..length]),
                limits: ValidationLimits::default(),
                allocations: &mut budget,
                items_left: 128,
                depth: 0,
                semantic_world_schema: None,
            };
            let decoded = PortableRuntimeIntrinsicWrapperCertificateV1::read(&mut input);
            if length == bytes.len() {
                assert_eq!(decoded.unwrap(), cert);
            } else {
                assert!(decoded.is_err());
            }
        }
    }
}
