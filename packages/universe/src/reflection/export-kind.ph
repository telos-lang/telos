//! Export classification.
//!
//! Classifies whether an exported name represents a discrete value/binding
//! or a re-exported child module.

/// Classification of a module export as a binding or a submodule.
native class ExportKind is Object {}

export ExportKind
