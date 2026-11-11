//! Centralized reflection object materialization, caching, and lifecycle management.

use crate::heap::reflection::*;
use crate::error::RuntimeError;
use crate::heap::{ObjRef, Object, RuntimeExportRef};
use crate::interner::Symbol;
use crate::product::finish_tuple;
use crate::value::Value;
use crate::vm::VM;
use telos_modules::identity::ModuleId;
use telos_modules::package_info::{PackageArtifactIdentity, PackageAuthorDescriptor, PackageInfoDescriptor, PackageRequirementDescriptor};
use std::collections::HashMap;

/// Cache for canonical, immutable reflection descriptors.
#[derive(Debug, Default)]
pub struct ReflectionCache {
    uris: HashMap<String, ObjRef>,
    module_identities: HashMap<String, ObjRef>,
    package_identities: HashMap<String, ObjRef>,
    project_identities: HashMap<String, ObjRef>,
    package_infos: HashMap<String, ObjRef>,
    project_manifests: HashMap<String, ObjRef>,
    export_tables: HashMap<ObjRef, ObjRef>,
    child_module_tables: HashMap<ObjRef, ObjRef>,
    projects: HashMap<String, ObjRef>,
}

impl ReflectionCache {
    fn tuple_value(vm: &mut VM, values: Vec<Value>) -> Value {
        finish_tuple(vm, values, Vec::new()).expect("reflection tuple storage construction")
    }

    /// Resolves a canonical source variant to its VM-local ADT identity.
    pub(crate) fn universe_variant_id(vm: &VM, owner: telos_native_meta::UniverseKey, variant_name: &str) -> Result<crate::adt::RuntimeVariantId, RuntimeError> {
        let selector = telos_common::selector::Selector::getter(variant_name)
            .map_err(|error| RuntimeError::Internal(format!("invalid canonical Universe variant `{variant_name}`: {error}")))?;
        let identity = telos_semantic::identity::VariantId::new(telos_semantic::core_surface::universe_declaration(owner), selector);
        vm.adt_registry
            .variant_by_semantic(&identity)
            .ok_or_else(|| RuntimeError::Internal(format!("canonical Universe variant {owner:?}::{variant_name} is not registered")))
    }

    /// Constructs a nullary canonical Universe ADT variant through the runtime registry.
    pub(crate) fn construct_universe_variant(
        vm: &mut VM,
        owner: telos_native_meta::UniverseKey,
        variant_name: &str,
    ) -> Result<Value, RuntimeError> {
        let variant = Self::universe_variant_id(vm, owner, variant_name)?;
        vm.construct_variant_value(variant, Vec::new())
    }

    /// Validates a canonical source-defined `Export` value and reads only its
    /// immutable lookup key. The key identifies live export state owned by the
    /// module; it is not itself authoritative for the exported value.
    pub(crate) fn export_lookup_key(vm: &VM, receiver: Value) -> Result<(ObjRef, Symbol, Value), RuntimeError> {
        let owner = telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Export);
        let declaration = vm
            .data_registry
            .declaration(&owner)
            .ok_or_else(|| RuntimeError::Internal("canonical Export data declaration is not registered".into()))?;
        let descriptor_id = declaration
            .fixed_descriptor
            .ok_or_else(|| RuntimeError::Internal("canonical Export data declaration has no fixed layout".into()))?;
        let descriptor = vm
            .data_registry
            .descriptor(descriptor_id)
            .ok_or_else(|| RuntimeError::Internal("canonical Export data declaration has no runtime descriptor".into()))?;
        if descriptor.semantic_owner != owner || descriptor.behavior_class != declaration.behavior_class {
            return Err(RuntimeError::Internal("canonical Export data descriptor does not match its declaration".into()));
        }

        let field_index = |name: &str| {
            declaration
                .components
                .iter()
                .find(|component| component.local_name.as_ref() == name)
                .map(|component| component.logical_index)
                .ok_or_else(|| RuntimeError::Internal(format!("canonical Export data declaration is missing `{name}`")))
        };
        if declaration.components.len() != 3 {
            return Err(RuntimeError::Internal("canonical Export data declaration has an unexpected field count".into()));
        }
        let name_index = field_index("name")?;
        let kind_index = field_index("kind")?;
        let module_index = field_index("module")?;

        let type_error = || RuntimeError::Type {
            expected: "Export",
            found: receiver.type_name(),
        };
        let data_ref = receiver.as_obj().ok_or_else(|| type_error())?;
        let data = vm.heap.as_data(data_ref).ok_or_else(|| type_error())?;
        if data.descriptor != descriptor_id {
            return Err(type_error());
        }

        let name_value = vm.get_data_component(receiver, name_index)?;
        let name = name_value.symbol_value().ok_or_else(|| RuntimeError::Type {
            expected: "Symbol",
            found: name_value.type_name(),
        })?;
        let kind = vm.get_data_component(receiver, kind_index)?;
        let module_value = vm.get_data_component(receiver, module_index)?;
        let module_ref = module_value
            .as_obj()
            .filter(|module_ref| matches!(vm.heap.get(*module_ref), Object::Module(_)))
            .ok_or_else(|| RuntimeError::Type {
                expected: "Module",
                found: module_value.type_name(),
            })?;

        Ok((module_ref, name, kind))
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Traces all cached object references during garbage collection.
    pub fn trace(&self, push: &mut impl FnMut(ObjRef)) {
        for obj in self.uris.values() {
            push(*obj);
        }
        for obj in self.module_identities.values() {
            push(*obj);
        }
        for obj in self.package_identities.values() {
            push(*obj);
        }
        for obj in self.project_identities.values() {
            push(*obj);
        }
        for obj in self.package_infos.values() {
            push(*obj);
        }
        for obj in self.project_manifests.values() {
            push(*obj);
        }
        for obj in self.export_tables.values() {
            push(*obj);
        }
        for obj in self.child_module_tables.values() {
            push(*obj);
        }
        for obj in self.projects.values() {
            push(*obj);
        }
    }

    /// Gets or creates a canonical [`UriObject`].
    pub fn get_or_create_uri(vm: &mut VM, uri_str: &str) -> ObjRef {
        if let Some(obj) = vm.reflection_cache.uris.get(uri_str) {
            return *obj;
        }
        let obj = vm.heap.alloc(Object::Uri(Box::new(UriObject { uri_str: uri_str.to_string() })));
        vm.reflection_cache.uris.insert(uri_str.to_string(), obj);
        obj
    }

    /// Gets or creates a canonical [`ModuleIdentityObject`].
    pub fn get_or_create_module_identity(vm: &mut VM, id: &ModuleId) -> ObjRef {
        let key = format!("mod:{id}");
        if let Some(obj) = vm.reflection_cache.module_identities.get(&key) {
            return *obj;
        }
        let uri = Self::get_or_create_uri(vm, &key);
        let obj = vm
            .heap
            .alloc(Object::ModuleIdentity(Box::new(ModuleIdentityObject { id_str: key.clone(), uri })));
        vm.reflection_cache.module_identities.insert(key, obj);
        obj
    }

    /// Gets or creates a canonical [`PackageIdentityObject`].
    pub fn get_or_create_package_identity(vm: &mut VM, identity: &PackageArtifactIdentity) -> ObjRef {
        let key = identity.to_string();
        if let Some(obj) = vm.reflection_cache.package_identities.get(&key) {
            return *obj;
        }
        let obj = vm
            .heap
            .alloc(Object::PackageIdentity(Box::new(PackageIdentityObject { identity_str: key.clone() })));
        vm.reflection_cache.package_identities.insert(key, obj);
        obj
    }

    /// Gets or creates a canonical [`ProjectIdentityObject`].
    pub fn get_or_create_project_identity(vm: &mut VM, identity_str: &str) -> ObjRef {
        if let Some(obj) = vm.reflection_cache.project_identities.get(identity_str) {
            return *obj;
        }
        let obj = vm.heap.alloc(Object::ProjectIdentity(Box::new(ProjectIdentityObject {
            identity_str: identity_str.to_string(),
        })));
        vm.reflection_cache.project_identities.insert(identity_str.to_string(), obj);
        obj
    }

    /// Constructs a source-defined `PackageAuthor` product value.
    pub fn get_or_create_package_author(vm: &mut VM, author: &PackageAuthorDescriptor) -> Result<Value, RuntimeError> {
        let name = vm.alloc_string_value(author.name.clone());
        let email = match &author.email {
            Some(email) => vm.alloc_string_value(email.clone()).wrap_some()?,
            None => Value::none(),
        };
        let url = match &author.url {
            Some(url) => Value::obj(Self::get_or_create_uri(vm, url)).wrap_some()?,
            None => Value::none(),
        };

        vm.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::PackageAuthor),
            [("name", name), ("email", email), ("url", url)],
        )
    }

    /// Constructs a source-defined `PackageRequirement` product value.
    pub fn get_or_create_package_requirement(vm: &mut VM, req: &PackageRequirementDescriptor) -> Result<Value, RuntimeError> {
        let alias = vm.interner.intern(&req.alias);
        let package = vm.alloc_string_value(req.package.clone());
        let version_requirement = vm.alloc_string_value(req.version_requirement.clone());

        vm.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::PackageRequirement),
            [
                ("alias", Value::symbol(alias)),
                ("package", package),
                ("versionRequirement", version_requirement),
                ("optional", Value::bool(req.optional)),
            ],
        )
    }

    /// Gets or creates a canonical [`PackageInfoObject`].
    pub fn get_or_create_package_info(vm: &mut VM, desc: &PackageInfoDescriptor) -> Result<ObjRef, RuntimeError> {
        let key = desc.identity.to_string();
        if let Some(obj) = vm.reflection_cache.package_infos.get(&key) {
            return Ok(*obj);
        }

        let namespace = vm.interner.intern(&desc.namespace);
        let mut author_refs = Vec::with_capacity(desc.authors.len());
        for author in &desc.authors {
            author_refs.push(Self::get_or_create_package_author(vm, author)?);
        }
        let authors = Self::tuple_value(vm, author_refs);

        let homepage = desc.homepage.as_ref().map(|u| Self::get_or_create_uri(vm, u));
        let repository = desc.repository.as_ref().map(|u| Self::get_or_create_uri(vm, u));

        let mut req_refs = Vec::with_capacity(desc.requirements.len());
        for requirement in &desc.requirements {
            req_refs.push(Self::get_or_create_package_requirement(vm, requirement)?);
        }
        let requirements = Self::tuple_value(vm, req_refs);

        let identity_obj = Self::get_or_create_package_identity(vm, &desc.identity);

        let info_obj = vm.heap.alloc(Object::PackageInfo(Box::new(PackageInfoObject {
            name: desc.name.to_string(),
            namespace,
            version: desc.version.as_ref().map(|v| v.to_string()),
            authors,
            description: desc.description.clone(),
            license: desc.license.clone(),
            homepage,
            repository,
            requirements,
            default_entry: desc.default_entry.clone(),
            identity: identity_obj,
        })));

        vm.reflection_cache.package_infos.insert(key, info_obj);
        Ok(info_obj)
    }

    /// Gets or creates a canonical `ProjectManifest` object.
    pub fn get_or_create_project_manifest(
        vm: &mut VM,
        manifest: &telos_modules::manifest::ValidatedProjectManifest,
    ) -> Result<ObjRef, RuntimeError> {
        let key = manifest.name.to_string();
        if let Some(obj) = vm.reflection_cache.project_manifests.get(&key) {
            return Ok(*obj);
        }

        let namespace = vm.interner.intern(manifest.namespace.as_str());
        let homepage = manifest.homepage.as_ref().map(|hp| Self::get_or_create_uri(vm, hp));
        let repository = manifest.repository.as_ref().map(|repo| Self::get_or_create_uri(vm, repo));

        let mut author_refs: Vec<Value> = Vec::new();
        for author_str in &manifest.authors {
            let author_desc = telos_modules::package_info::PackageAuthorDescriptor::parse(author_str);
            author_refs.push(Self::get_or_create_package_author(vm, &author_desc)?);
        }
        let authors = Self::tuple_value(vm, author_refs);

        let mut dep_decl_refs: Vec<Value> = Vec::new();
        for (comp, (alias, spec)) in &manifest.dependencies {
            let req_desc = match spec {
                telos_modules::manifest::DependencySpec::Registry { package, requirement } => telos_modules::package_info::PackageRequirementDescriptor {
                    alias: comp.as_str().to_string().into_boxed_str(),
                    package: package.as_str().to_owned(),
                    version_requirement: requirement.to_string(),
                    optional: false,
                },
                telos_modules::manifest::DependencySpec::Path { .. } => telos_modules::package_info::PackageRequirementDescriptor {
                    alias: comp.as_str().to_string().into_boxed_str(),
                    package: alias.clone(),
                    version_requirement: "*".to_string(),
                    optional: false,
                },
            };
            dep_decl_refs.push(Self::get_or_create_package_requirement(vm, &req_desc)?);
        }
        let dependency_declarations = Self::tuple_value(vm, dep_decl_refs);

        let manifest_obj = vm.heap.alloc(Object::ProjectManifest(Box::new(ProjectManifestObject {
            name: manifest.name.to_string(),
            namespace,
            version: manifest.version.clone(),
            authors,
            description: manifest.description.clone(),
            license: manifest.license.clone(),
            homepage,
            repository,
            source: manifest.source.display().to_string(),
            entry: manifest.entry.clone(),
            default_entry: manifest.default_entry.clone(),
            dependency_declarations,
        })));

        vm.reflection_cache.project_manifests.insert(key, manifest_obj);
        Ok(manifest_obj)
    }

    /// Gets or creates a canonical `ExportTable` object for the given module/package.
    pub fn get_or_create_export_table(vm: &mut VM, module_ref: ObjRef) -> Result<ObjRef, RuntimeError> {
        if let Some(obj) = vm.reflection_cache.export_tables.get(&module_ref) {
            return Ok(*obj);
        }

        let mut names: Vec<Symbol> = vm.heap.module(module_ref).exports.keys().copied().collect();
        // Deterministic sort by string representation
        names.sort_by_cached_key(|s| vm.interner.lookup(*s).to_string());

        let export_kinds: Vec<(Symbol, &'static str)> = {
            let module_obj = vm.heap.module(module_ref);
            names
                .iter()
                .map(|name| {
                    let export_ref = module_obj.exports.get(name).expect("export exists");
                    let kind_name = match export_ref {
                        RuntimeExportRef::Binding(_) | RuntimeExportRef::StaticConstant(_) => "Binding",
                        RuntimeExportRef::Module(_) => "Module",
                    };
                    (*name, kind_name)
                })
                .collect()
        };

        let mut descriptors = HashMap::new();
        for (name, kind_name) in export_kinds {
            let kind = Self::construct_universe_variant(vm, telos_native_meta::UniverseKey::ExportKind, kind_name)?;
            let descriptor = vm.construct_registered_data_named(
                &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::Export),
                [("name", Value::symbol(name)), ("kind", kind), ("module", Value::obj(module_ref))],
            )?;
            descriptors.insert(name, descriptor);
        }

        let names_values: Vec<Value> = names.iter().map(|s| Value::symbol(*s)).collect();
        let names_tuple = Self::tuple_value(vm, names_values);

        let table_obj = vm.heap.alloc(Object::ExportTable(Box::new(ExportTableObject {
            module: module_ref,
            names,
            names_tuple,
            descriptors,
        })));

        vm.reflection_cache.export_tables.insert(module_ref, table_obj);
        Ok(table_obj)
    }

    /// Gets or creates a canonical `ChildModuleTable` object for the given package.
    pub fn get_or_create_child_module_table(vm: &mut VM, package_ref: ObjRef) -> ObjRef {
        if let Some(obj) = vm.reflection_cache.child_module_tables.get(&package_ref) {
            return *obj;
        }

        let pkg_id = vm.heap.module(package_ref).id.clone();
        let mut child_entries: Vec<(Symbol, ObjRef)> = Vec::new();

        // Query loaded modules in registry that are direct children of this package
        for (mod_id, record) in vm.module_registry.iter() {
            if mod_id.project == pkg_id.project {
                if let Some(parent_path) = mod_id.path.parent() {
                    if parent_path == pkg_id.path {
                        if let Some(child_comp) = mod_id.path.components().last() {
                            let sym = vm.interner.intern(child_comp.as_str());
                            child_entries.push((sym, record.object));
                        }
                    }
                }
            }
        }

        // Deterministic sort by name
        child_entries.sort_by_cached_key(|(s, _)| vm.interner.lookup(*s).to_string());

        let names: Vec<Symbol> = child_entries.iter().map(|(s, _)| *s).collect();
        let mut children = HashMap::new();
        for (s, obj) in &child_entries {
            children.insert(*s, *obj);
        }

        let names_values: Vec<Value> = names.iter().map(|s| Value::symbol(*s)).collect();
        let names_tuple = Self::tuple_value(vm, names_values);

        let table_obj = vm.heap.alloc(Object::ChildModuleTable(Box::new(ChildModuleTableObject {
            package: package_ref,
            names,
            names_tuple,
            children,
        })));

        vm.reflection_cache.child_module_tables.insert(package_ref, table_obj);
        table_obj
    }

    /// Gets or creates a canonical [`ProjectObject`].
    #[allow(clippy::too_many_arguments)]
    pub fn get_or_create_project(
        vm: &mut VM,
        name: &str,
        namespace_sym: Symbol,
        manifest_ref: ObjRef,
        root_package_ref: ObjRef,
        dependencies_tuple: Value,
        development_entry: Option<ObjRef>,
        identity_ref: ObjRef,
    ) -> ObjRef {
        if let Some(obj) = vm.reflection_cache.projects.get(name) {
            return *obj;
        }

        let proj_obj = vm.heap.alloc(Object::Project(Box::new(ProjectObject {
            name: name.to_string(),
            namespace: namespace_sym,
            manifest: manifest_ref,
            root_package: root_package_ref,
            dependencies: dependencies_tuple,
            development_entry,
            identity: identity_ref,
        })));

        vm.reflection_cache.projects.insert(name.to_string(), proj_obj);
        proj_obj
    }
}
