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

/// Follow the lexical chain to the checked body. This recovers semantic
/// identity only. Installation and capture authority are checked separately.
fn tuple_body_owner(
    image: &telos_compiler_artifact::executable::image::ExecutableImageV1,
    mut index: usize,
) -> Option<(usize, telos_type_meta::identity::StableCallableRef)> {
    use telos_compiler_artifact::executable::prototype::PrototypeOwnerV1;
    use telos_type_meta::identity::{StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide};
    for _ in 0..image.prototypes.len() {
        match &image.prototypes.get(index)?.owner {
            PrototypeOwnerV1::Nested { parent, .. } => index = parent.0 as usize,
            PrototypeOwnerV1::Callable { callable } => return Some((index, callable.clone())),
            PrototypeOwnerV1::ModuleInitializer { module } => {
                return Some((
                    index,
                    StableCallableRef {
                        owner: StableCallableOwnerRef::Declaration(StableDeclarationRef {
                            module: module.clone(),
                            path: Box::new(["<main>".into()]),
                        }),
                        selector: "<main>".into(),
                        side: StableDispatchSide::Instance,
                    },
                ));
            }
        }
    }
    None
}
