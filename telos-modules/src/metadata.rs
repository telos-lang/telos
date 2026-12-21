//! Inert module and package metadata attributes (`@!`).

use crate::error::InterfaceError;
use crate::source::ModuleKind;
use std::fmt;
use telos_ast::ast::{MetadataLiteral, ModuleMetadataAttribute as AstModuleMetadataAttribute};
use telos_common::range::SourceRange;
use telos_type_meta::allocation::{AllocationBudget, AllocationError};

/// Semantic target of a module/package header attribute.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetadataTarget {
    Module,
    Package,
    Project,
}

impl fmt::Display for MetadataTarget {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Module => write!(f, "module"),
            Self::Package => write!(f, "package"),
            Self::Project => write!(f, "project"),
        }
    }
}

/// A validated, inert module or package metadata attribute.
#[derive(Clone, Debug, PartialEq)]
pub struct ModuleMetadataAttribute {
    pub target: MetadataTarget,
    pub name: String,
    pub arguments: Vec<MetadataLiteral>,
    pub range: SourceRange,
}

/// Collection of metadata attributes attached to a module interface.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModuleMetadata {
    pub attributes: Vec<ModuleMetadataAttribute>,
}

impl ModuleMetadata {
    /// Clones retained metadata while charging its owned vectors and strings.
    pub fn clone_with_allocation_budget(&self, allocations: &mut AllocationBudget) -> Result<Self, AllocationError> {
        fn clone_literal(value: &MetadataLiteral, allocations: &mut AllocationBudget) -> Result<MetadataLiteral, AllocationError> {
            Ok(match value {
                MetadataLiteral::Unit => MetadataLiteral::Unit,
                MetadataLiteral::Bool(value) => MetadataLiteral::Bool(*value),
                MetadataLiteral::Int(value) => MetadataLiteral::Int(allocations.string(value)?),
                MetadataLiteral::Float(value) => MetadataLiteral::Float(*value),
                MetadataLiteral::String(value) => MetadataLiteral::String(allocations.string(value)?),
                MetadataLiteral::Symbol(value) => MetadataLiteral::Symbol(allocations.string(value)?),
                MetadataLiteral::Tuple(values) => {
                    let mut cloned = allocations.vector(values.len())?;
                    for value in values {
                        cloned.push(clone_literal(value, allocations)?);
                    }
                    MetadataLiteral::Tuple(cloned)
                }
                MetadataLiteral::Record(values) => {
                    let mut cloned = allocations.vector(values.len())?;
                    for (name, value) in values {
                        cloned.push((allocations.string(name)?, clone_literal(value, allocations)?));
                    }
                    MetadataLiteral::Record(cloned)
                }
            })
        }

        let mut attributes = allocations.vector(self.attributes.len())?;
        for attribute in &self.attributes {
            let mut arguments = allocations.vector(attribute.arguments.len())?;
            for argument in &attribute.arguments {
                arguments.push(clone_literal(argument, allocations)?);
            }
            attributes.push(ModuleMetadataAttribute {
                target: attribute.target,
                name: allocations.string(&attribute.name)?,
                arguments,
                range: attribute.range,
            });
        }
        Ok(Self { attributes })
    }

    /// Validates and constructs `ModuleMetadata` from AST attributes for the given file kind.
    pub fn from_ast(ast_attrs: &[AstModuleMetadataAttribute], kind: ModuleKind) -> Result<Self, InterfaceError> {
        Self::from_ast_with_testing_admission(ast_attrs, kind, false)
    }

    /// Validates and constructs `ModuleMetadata` from AST attributes, optionally
    /// admitting recognized module-test header constructions (`@!test`, `@!phase.*`,
    /// `@!mode.*`, etc.) when invoked from an authenticated testing/dev context.
    pub fn from_ast_with_testing_admission(
        ast_attrs: &[AstModuleMetadataAttribute],
        kind: ModuleKind,
        admit_testing_headers: bool,
    ) -> Result<Self, InterfaceError> {
        let target = match kind {
            ModuleKind::Package => MetadataTarget::Package,
            ModuleKind::Module => MetadataTarget::Module,
        };

        let mut attributes = Vec::new();
        for attr in ast_attrs {
            if attr.construction.is_some() {
                if admit_testing_headers
                    && kind == ModuleKind::Module
                    && crate::testing_header::is_recognized_testing_attribute(&attr.name)
                {
                    // Validated and authenticated separately via `RecoveredModuleTestPolicyRequest`.
                    // Do not downgrade constructed policies into inert `LiteralV1` metadata.
                    continue;
                }
                // A source construction cannot be downgraded to inert metadata
                // or serialized through LiteralV1. Until a validated policy
                // consumer admits it, reject rather than compile with defaults.
                return Err(InterfaceError::InvalidModuleMetadata {
                    name: attr.name.clone(),
                    reason: "header construction requires an admitted policy context".into(),
                    range: attr.range,
                });
            }
            // Unknown metadata is data, not semantics. Standardized semantic
            // attributes must be registered explicitly rather than inferred from spelling.
            attributes.push(ModuleMetadataAttribute {
                target,
                name: attr.name.clone(),
                arguments: attr.arguments.clone(),
                range: attr.range,
            });
        }

        Ok(Self { attributes })
    }
}
