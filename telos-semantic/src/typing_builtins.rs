//! Canonical declaration identities of the builtin classifiers (AD-3).
//!
//! The annotation resolver resolves `Never`, `Dynamic`, `Any`, and `Type` as ordinary
//! references and then classifies the resolved [`DeclarationId`] through
//! [`TypingBuiltins::classify`], so a user declaration that shadows a builtin spelling is
//! never mistaken for the builtin.

#![deny(missing_docs)]

use crate::identity::DeclarationId;
use std::sync::{Arc, OnceLock};
use telos_modules::builtin_interface::UniverseSourceDeclarationCatalog;
use telos_modules::{ModuleComponent, ModuleId, ModulePath};
use thiserror::Error;

static CANONICAL_TYPING_BUILTINS: OnceLock<Arc<TypingBuiltins>> = OnceLock::new();

/// Canonical declaration identities of the builtin classifiers.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypingBuiltins {
    /// `universe.type.type.Any`.
    pub any: DeclarationId,
    /// `universe.type.type.Never`.
    pub never: DeclarationId,
    /// `universe.type.type.Type`, the alias `TypeForm<Kind::Type>`.
    pub type_alias: DeclarationId,
    /// `universe.type.type.TypeForm`.
    pub type_form: DeclarationId,
    /// `universe.type.type.AnyForm`.
    pub any_form: DeclarationId,
    /// `universe.type.domain.Kind`.
    pub kind: DeclarationId,
    /// `universe.type.domain.Parameter`.
    pub parameter: DeclarationId,
    /// `universe.type.domain.BinderMode`.
    pub binder_mode: DeclarationId,
    /// `universe.type.domain.BoundType`.
    pub bound_type: DeclarationId,
    /// `universe.type.type.SubtypeOf`.
    pub subtype_of: DeclarationId,
    /// `universe.type.type.TestOf`.
    pub test_of: DeclarationId,
    /// `universe.type.type.Meta`.
    pub meta: DeclarationId,
    /// `universe.type.boundary.Boundary`.
    pub boundary: DeclarationId,
    /// `universe.type.boundary.Dynamic`.
    pub dynamic: DeclarationId,
}

/// One builtin classifier recognized by [`TypingBuiltins::classify`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TypingBuiltin {
    /// `Any`.
    Any,
    /// `Never`.
    Never,
    /// `Type`.
    TypeAlias,
    /// `TypeForm<K>`.
    TypeForm,
    /// `AnyForm`.
    AnyForm,
    /// `Kind`.
    Kind,
    /// `Parameter`.
    Parameter,
    /// `BinderMode`.
    BinderMode,
    /// `BoundType<L>`.
    BoundType,
    /// `SubtypeOf<B>`.
    SubtypeOf,
    /// `TestOf<B>`.
    TestOf,
    /// `Meta<C>`.
    Meta,
    /// `Boundary`.
    Boundary,
    /// `Dynamic`.
    Dynamic,
}

/// Failure to build [`TypingBuiltins`] from the Universe declaration catalog.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum TypingBuiltinsError {
    /// A required canonical declaration is absent from the catalog.
    #[error("canonical typing builtin `{module}.{name}` is missing from the Universe catalog")]
    Missing {
        /// Dotted module path of the expected declaration.
        module: String,
        /// Expected declaration name.
        name: &'static str,
    },
}

fn typing_module(leaf: &str) -> ModuleId {
    let component = |name: &str| ModuleComponent::from_identifier(name).expect("canonical Universe component");
    ModuleId::universe(ModulePath::from_components(vec![component("type"), component(leaf)]))
}

impl TypingBuiltins {
    /// Builds the table from the canonical Universe declaration catalog; fails if any is missing.
    pub fn from_catalog(catalog: &UniverseSourceDeclarationCatalog) -> Result<Self, TypingBuiltinsError> {
        Self::from_declaration_lookup(|module, name| catalog.contains_declaration(module, name))
    }

    fn from_declaration_lookup<F>(contains: F) -> Result<Self, TypingBuiltinsError>
    where
        F: Fn(&ModuleId, &str) -> bool,
    {
        let find = |leaf: &'static str, name: &'static str| -> Result<DeclarationId, TypingBuiltinsError> {
            let module = typing_module(leaf);
            if contains(&module, name) {
                Ok(DeclarationId::new(module, name.into()))
            } else {
                Err(TypingBuiltinsError::Missing {
                    module: format!("{module}"),
                    name,
                })
            }
        };
        Ok(Self {
            any: find("type", "Any")?,
            never: find("type", "Never")?,
            type_alias: find("type", "Type")?,
            type_form: find("type", "TypeForm")?,
            any_form: find("type", "AnyForm")?,
            kind: find("domain", "Kind")?,
            parameter: find("domain", "Parameter")?,
            binder_mode: find("domain", "BinderMode")?,
            bound_type: find("domain", "BoundType")?,
            subtype_of: find("type", "SubtypeOf")?,
            test_of: find("type", "TestOf")?,
            meta: find("type", "Meta")?,
            boundary: find("boundary", "Boundary")?,
            dynamic: find("boundary", "Dynamic")?,
        })
    }

    fn from_snapshot(snapshot: &crate::snapshot::SemanticSnapshot) -> Result<Self, TypingBuiltinsError> {
        Self::from_declaration_lookup(|module, name| {
            let declaration = DeclarationId::new(module.clone(), name.into());
            snapshot.declarations.contains(&declaration)
                || snapshot.type_aliases.contains_key(&declaration)
                || snapshot.trait_headers.contains(&declaration)
                || snapshot
                    .static_constants
                    .get(&crate::static_constant::StaticConstantId::new(module.clone(), name))
                    .is_some()
        })
    }

    /// Initializes or validates the canonical table from an already loaded Universe snapshot.
    ///
    /// Artifact-backed compiler sessions must not recover these identities by parsing source:
    /// the snapshot is the authority available to that session.
    pub(crate) fn initialize_from_snapshot(snapshot: &crate::snapshot::SemanticSnapshot) {
        let built = Arc::new(Self::from_snapshot(snapshot).expect("canonical snapshot must contain every typing builtin"));
        let existing = CANONICAL_TYPING_BUILTINS.get_or_init(|| built.clone());
        assert_eq!(
            existing.as_ref(),
            built.as_ref(),
            "canonical typing builtin identities must agree with the loaded snapshot"
        );
    }

    /// Returns the process-wide table, building it from `catalog` on first use.
    pub fn canonical(catalog: &UniverseSourceDeclarationCatalog) -> Result<Arc<Self>, TypingBuiltinsError> {
        if let Some(existing) = CANONICAL_TYPING_BUILTINS.get() {
            return Ok(existing.clone());
        }
        let built = Arc::new(Self::from_catalog(catalog)?);
        Ok(CANONICAL_TYPING_BUILTINS.get_or_init(|| built).clone())
    }

    /// Classifies a resolved declaration; `None` for ordinary declarations.
    pub fn classify(&self, declaration: &DeclarationId) -> Option<TypingBuiltin> {
        let table = [
            (&self.any, TypingBuiltin::Any),
            (&self.never, TypingBuiltin::Never),
            (&self.type_alias, TypingBuiltin::TypeAlias),
            (&self.type_form, TypingBuiltin::TypeForm),
            (&self.any_form, TypingBuiltin::AnyForm),
            (&self.kind, TypingBuiltin::Kind),
            (&self.parameter, TypingBuiltin::Parameter),
            (&self.binder_mode, TypingBuiltin::BinderMode),
            (&self.bound_type, TypingBuiltin::BoundType),
            (&self.subtype_of, TypingBuiltin::SubtypeOf),
            (&self.test_of, TypingBuiltin::TestOf),
            (&self.meta, TypingBuiltin::Meta),
            (&self.boundary, TypingBuiltin::Boundary),
            (&self.dynamic, TypingBuiltin::Dynamic),
        ];
        table.into_iter().find(|(identity, _)| *identity == declaration).map(|(_, builtin)| builtin)
    }
}

impl TypingBuiltins {
    /// Returns the process-wide table, building it from Universe source on first use.
    pub fn shared() -> Option<Arc<Self>> {
        if let Some(existing) = CANONICAL_TYPING_BUILTINS.get() {
            return Some(existing.clone());
        }
        // A failed source build is deterministic; do not repeat the full catalog build per call.
        static SOURCE_BUILD_FAILED: OnceLock<TypingBuiltinsError> = OnceLock::new();
        if SOURCE_BUILD_FAILED.get().is_some() {
            return None;
        }
        match Self::build_source_canonical() {
            Ok(builtins) => Some(builtins),
            Err(error) => {
                let _ = SOURCE_BUILD_FAILED.set(error);
                None
            }
        }
    }

    /// Builds the canonical table by parsing the Universe source files.
    pub fn build_source_canonical() -> Result<Arc<Self>, TypingBuiltinsError> {
        let provider = telos_modules::builtin::UniverseSourceProvider::new();
        let catalog = UniverseSourceDeclarationCatalog::build(&provider).expect("canonical Universe source declaration catalog must build");
        Self::canonical(&catalog)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_catalog_resolves_every_builtin() {
        let builtins = TypingBuiltins::build_source_canonical().expect("every typing builtin resolves");
        assert_eq!(builtins.classify(&builtins.any), Some(TypingBuiltin::Any));
        assert_eq!(builtins.classify(&builtins.dynamic), Some(TypingBuiltin::Dynamic));
    }
}
