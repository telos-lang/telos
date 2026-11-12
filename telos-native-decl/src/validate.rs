use crate::DeclError;
use crate::normalized::NormalizedPrimitiveDecl;
use telos_common::selector::Selector;
use telos_native_meta::{NativeSignatureMode, PrimitiveAbi};

pub fn validate_decl(decl: &NormalizedPrimitiveDecl) -> Result<(), DeclError> {
    let selector = Selector::try_decode_exact(&decl.key.selector).map_err(|error| DeclError::InvalidSelector(error.to_string()))?;
    let canonical_rest_spelling = decl.key.selector.replace("***", "_");
    if selector.encode() != decl.key.selector && selector.encode() != canonical_rest_spelling {
        return Err(DeclError::InvalidSelector(format!("noncanonical spelling `{}`", decl.key.selector)));
    }
    if decl.fields.iter().any(|field| field.name == "arm") {
        let label_ok = !decl.key.arm.is_empty() && decl.key.arm.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if !label_ok {
            return Err(DeclError::InvalidMetadata(format!(
                "typed arm label `{}` must be a non-empty ASCII identifier",
                decl.key.arm
            )));
        }
        if decl.signature_mode != NativeSignatureMode::Exact {
            return Err(DeclError::InvalidMetadata("typed arm bindings require an exact native signature".into()));
        }
        if decl.types.is_none() {
            return Err(DeclError::InvalidMetadata("typed arm bindings require a `types` contract".into()));
        }
    }
    if decl.replacement.is_some() && decl.deprecated_since.is_none() {
        return Err(DeclError::InvalidMetadata("replacement requires deprecated_since".into()));
    }
    if decl.signature_mode == NativeSignatureMode::AbiErased && decl.abi != PrimitiveAbi::Shape {
        return Err(DeclError::InvalidMetadata("abi_erased native signatures require `abi = shape`".into()));
    }
    Ok(())
}
