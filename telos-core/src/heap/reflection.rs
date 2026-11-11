//! Native heap object representations for reflection and modularity descriptors.

use crate::heap::ObjRef;
use crate::interner::Symbol;
use std::collections::HashMap;

/// A live project development environment (`Project`).
#[derive(Debug, Clone)]
pub struct ProjectObject {
    pub name: String,
    pub namespace: Symbol,
    pub manifest: ObjRef,
    pub root_package: ObjRef,
    pub dependencies: crate::value::Value,
    pub development_entry: Option<ObjRef>,
    pub identity: ObjRef,
}

/// Validated project development configuration (`ProjectManifest`).
#[derive(Debug, Clone)]
pub struct ProjectManifestObject {
    pub name: String,
    pub namespace: Symbol,
    pub version: Option<String>,
    pub authors: crate::value::Value,
    pub description: Option<String>,
    pub license: Option<String>,
    pub homepage: Option<ObjRef>,
    pub repository: Option<ObjRef>,
    pub source: String,
    pub entry: Option<String>,
    pub default_entry: Option<String>,
    pub dependency_declarations: crate::value::Value,
}

/// Durable descriptive metadata for a root package artifact (`PackageInfo`).
#[derive(Debug, Clone)]
pub struct PackageInfoObject {
    pub name: String,
    pub namespace: Symbol,
    pub version: Option<String>,
    pub authors: crate::value::Value,
    pub description: Option<String>,
    pub license: Option<String>,
    pub homepage: Option<ObjRef>,
    pub repository: Option<ObjRef>,
    pub requirements: crate::value::Value,
    pub default_entry: Option<String>,
    pub identity: ObjRef,
}

/// Resolved dependency inside an active development project (`ResolvedProjectDependency`).
#[derive(Debug, Clone)]
pub struct ResolvedProjectDependencyObject {
    pub alias: Symbol,
    pub requirement: Option<crate::value::Value>,
    pub package_info: ObjRef,
    pub root_package: ObjRef,
    pub origin: telos_modules::package_info::PackageOrigin,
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
