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
    /// `universe.typing.type.Any`.
    pub any: DeclarationId,
    /// `universe.typing.type.Never`.
    pub never: DeclarationId,
    /// `universe.typing.type.Type`, the alias `TypeForm<Kind::Type>`.
    pub type_alias: DeclarationId,
    /// `universe.typing.type.TypeForm`.
    pub type_form: DeclarationId,
    /// `universe.typing.type.AnyForm`.
    pub any_form: DeclarationId,
    /// `universe.typing.domain.Kind`.
    pub kind: DeclarationId,
    /// `universe.typing.domain.Parameter`.
    pub parameter: DeclarationId,
    /// `universe.typing.domain.BinderMode`.
    pub binder_mode: DeclarationId,
    /// `universe.typing.domain.BoundType`.
    pub bound_type: DeclarationId,
    /// `universe.typing.type.SubtypeOf`.
    pub subtype_of: DeclarationId,
    /// `universe.typing.type.Testable`.
    pub testable: DeclarationId,
    /// `universe.typing.type.Meta`.
    pub meta: DeclarationId,
    /// `universe.typing.boundary.Boundary`.
    pub boundary: DeclarationId,
    /// `universe.typing.boundary.Dynamic`.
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
    /// `Testable<B>`.
    Testable,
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
    ModuleId::universe(ModulePath::from_components(vec![component("typing"), component(leaf)]))
}

impl TypingBuiltins {
    /// Builds the table from the canonical Universe declaration catalog; fails if any is missing.
    pub fn from_catalog(catalog: &UniverseSourceDeclarationCatalog) -> Result<Self, TypingBuiltinsError> {
        let find = |leaf: &'static str, name: &'static str| -> Result<DeclarationId, TypingBuiltinsError> {
            let module = typing_module(leaf);
            if catalog.contains_declaration(&module, name) {
                Ok(DeclarationId::new(module, name.into()))
            } else {
                Err(TypingBuiltinsError::Missing {
                    module: format!("universe.typing.{leaf}"),
                    name,
                })
            }
        };
        Ok(Self {
            any: find("types", "Any")?,
            never: find("types", "Never")?,
            type_alias: find("types", "Type")?,
            type_form: find("types", "TypeForm")?,
            any_form: find("types", "AnyForm")?,
            kind: find("domain", "Kind")?,
            parameter: find("domain", "Parameter")?,
            binder_mode: find("domain", "BinderMode")?,
            bound_type: find("domain", "BoundType")?,
            subtype_of: find("types", "SubtypeOf")?,
            testable: find("types", "Testable")?,
            meta: find("types", "Meta")?,
            boundary: find("boundary", "Boundary")?,
            dynamic: find("boundary", "Dynamic")?,
        })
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
            (&self.testable, TypingBuiltin::Testable),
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
        Self::build_source_canonical().ok()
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
