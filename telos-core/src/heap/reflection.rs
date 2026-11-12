//! Native heap object representations for reflection and modularity descriptors.

use crate::heap::ObjRef;
use crate::interner::Symbol;
use std::collections::HashMap;

/// A live project development environment (`Project`).
#[derive(Debug, Clone)]
pub struct ProjectObject {
    pub name: String,
    pub namespace: Symbol,
    /// Resolved project authority retained for native queries.
    pub resolved_project: telos_modules::project::ResolvedProject,
    pub manifest: crate::value::Value,
    pub root_package: ObjRef,
    pub dependencies: crate::value::Value,
    pub development_entry: Option<ObjRef>,
    pub identity: ObjRef,
}

/// Reflective view of a module's public export surface (`ExportTable`).
#[derive(Debug, Clone)]
pub struct ExportTableObject {
    pub module: ObjRef,
    pub names: Vec<Symbol>,
    pub names_tuple: crate::value::Value,
    pub descriptors: HashMap<Symbol, crate::value::Value>,
}

/// Exposed child module table for a Package (`ChildModuleTable`).
#[derive(Debug, Clone)]
pub struct ChildModuleTableObject {
    pub package: ObjRef,
    pub names: Vec<Symbol>,
    pub names_tuple: crate::value::Value,
    pub children: HashMap<Symbol, ObjRef>,
}

/// Opaque module identity (`ModuleIdentity`).
#[derive(Debug, Clone)]
pub struct ModuleIdentityObject {
    pub id_str: String,
    pub uri: ObjRef,
}

/// Opaque package artifact identity (`PackageIdentity`).
#[derive(Debug, Clone)]
pub struct PackageIdentityObject {
    pub identity_str: String,
}

/// Opaque project identity (`ProjectIdentity`).
#[derive(Debug, Clone)]
pub struct ProjectIdentityObject {
    pub identity_str: String,
}

/// Canonical logical URI (`Uri`).
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct UriObject {
    pub uri_str: String,
}
