//! Native primitives for reflection and modularity classes.

use crate::error::{PhResult, RuntimeError};
use crate::heap::{Object, RuntimeExportRef};
use crate::modules::reflection_cache::ReflectionCache;
use crate::value::Value;
use crate::vm::VM;
use telos_modules::package_info::PackageInfoDescriptor;

// ==========================================
// Module Primitives
// ==========================================

#[telos_native_macros::primitive(Module, "name")]
pub fn module_name(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let module = vm.heap.module(id);
    Ok(Value::symbol(module.name_sym))
}

#[telos_native_macros::primitive(Module, "__name__")]
pub fn module_hidden_name(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    module_name(vm, receiver, args)
}

#[telos_native_macros::primitive(Module, "namespace")]
pub fn module_namespace(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type { expected: "Module", found: receiver.type_name() })?;
    let root = { let module = vm.heap.module(id); module.root_package.or(module.package) };
    match root {
        Some(root) => {
            let descriptor = package_info_descriptor(vm, root);
            Ok(Value::symbol(vm.interner.intern(&descriptor.namespace)).wrap_some()?)
        }
        None => Ok(Value::none()),
    }
}

#[telos_native_macros::primitive(Module, "package")]
pub fn module_package(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let module = vm.heap.module(id);
    if let Some(pkg_ref) = module.package {
        Ok(Value::obj(pkg_ref).wrap_some()?)
    } else {
        Ok(Value::none())
    }
}

#[telos_native_macros::primitive(Module, "rootPackage")]
pub fn module_root_package(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let module = vm.heap.module(id);
    if let Some(root_ref) = module.root_package {
        Ok(Value::obj(root_ref).wrap_some()?)
    } else {
        Ok(Value::none())
    }
}

#[telos_native_macros::primitive(Module, "packageInfo")]
pub fn module_package_info(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type { expected: "Module", found: receiver.type_name() })?;
    let root = { let module = vm.heap.module(id); module.root_package.or(module.package) };
    match root {
        Some(root) => {
            let descriptor = package_info_descriptor(vm, root);
            Ok(ReflectionCache::get_or_create_package_info(vm, &descriptor)?.wrap_some()?)
        }
        None => Ok(Value::none()),
    }
}

#[telos_native_macros::primitive(Module, "exports")]
pub fn module_exports(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let table = ReflectionCache::get_or_create_export_table(vm, id)?;
    Ok(Value::obj(table))
}

#[telos_native_macros::primitive(Module, "__exports__")]
pub fn module_hidden_exports(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    module_exports(vm, receiver, args)
}

#[telos_native_macros::primitive(Module, "__export__(_)")]
pub fn module_export_by_name(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let table_ref = ReflectionCache::get_or_create_export_table(vm, id)?;
    let table_val = Value::obj(table_ref);
    export_table_get(vm, &table_val, args)
}

#[telos_native_macros::primitive(Module, "__understands__(_)")]
pub fn module_understands(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    if args.is_empty() {
        return Err(RuntimeError::Arity {
            signature: "__understands__(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    }
    let name_sym = match args[0].symbol_value() {
        Some(s) => s,
        None => {
            if let Some(str_id) = args[0].as_obj() {
                if let Some(s) = vm.heap.as_string(str_id) {
                    vm.interner.intern(&s.value())
                } else {
                    return Ok(Value::bool(false));
                }
            } else {
                return Ok(Value::bool(false));
            }
        }
    };

    let (has_export, holder) = {
        let module = vm.heap.module(id);
        (module.exports.contains_key(&name_sym), module.behavior_class())
    };

    if has_export {
        return Ok(Value::bool(true));
    }

    let understands_method = crate::heap::lookup_method_in_hierarchy(&vm.heap, holder, name_sym)
        .is_some_and(|method| vm.authorize_method_access(method).is_ok());

    Ok(Value::bool(understands_method))
}

#[telos_native_macros::primitive(Module, "metadata")]
pub fn module_metadata(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let metadata = vm.heap.module(id).metadata.clone();
    Ok(ReflectionCache::construct_module_metadata(vm, metadata.as_deref())?)
}

#[telos_native_macros::primitive(Module, "__metadata__")]
pub fn module_hidden_metadata(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    module_metadata(vm, receiver, args)
}

#[telos_native_macros::primitive(Module, "dependencies")]
pub fn module_dependencies(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let reads = vm.heap.module(id).linked_reads.clone();
    let mut dep_values: Vec<Value> = Vec::new();
    for read in reads {
        let (dep_mod_ref, reason_name) = match read {
            crate::modules::RuntimeLinkedRead::Binding(binding) => (binding.module, "BindingRead"),
            crate::modules::RuntimeLinkedRead::StaticConstant(reference) => (reference.module, "StaticConstantRead"),
            crate::modules::RuntimeLinkedRead::Module(module) => (module, "ModuleRead"),
        };
        let phase = ReflectionCache::construct_universe_variant(vm, telos_native_meta::UniverseKey::DependencyPhase, "Runtime")?;
        let reason = ReflectionCache::construct_universe_variant(vm, telos_native_meta::UniverseKey::DependencyReason, reason_name)?;
        let dependency = vm.construct_registered_data_named(
            &telos_semantic::core_surface::universe_declaration(telos_native_meta::UniverseKey::ModuleDependency),
            [("module", Value::obj(dep_mod_ref)), ("phase", phase), ("reason", reason)],
        )?;
        dep_values.push(dependency);
    }
    crate::product::finish_tuple(vm, dep_values, Vec::new()).map_err(|error| crate::product::runtime_error(vm, "Module dependencies", error).into())
}

#[telos_native_macros::primitive(Module, "__dependencies__")]
pub fn module_hidden_dependencies(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    module_dependencies(vm, receiver, args)
}

#[telos_native_macros::primitive(Module, "uri")]
pub fn module_uri(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let path = vm.heap.module(id).path.clone();
    let uri_str = if path.starts_with('/') {
        format!("file://{path}")
    } else if path.starts_with("file:") || path.contains("://") {
        path
    } else {
        format!("file:///{path}")
    };
    let uri_obj = ReflectionCache::get_or_create_uri(vm, &uri_str);
    Ok(Value::obj(uri_obj))
}

#[telos_native_macros::primitive(Module, "__uri__")]
pub fn module_hidden_uri(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    module_uri(vm, receiver, args)
}

#[telos_native_macros::primitive(Module, "identity")]
pub fn module_identity(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let mod_id = vm.heap.module(id).id.clone();
    let id_obj = ReflectionCache::get_or_create_module_identity(vm, &mod_id);
    Ok(Value::obj(id_obj))
}

#[telos_native_macros::primitive(Module, "__id__")]
pub fn module_hidden_identity(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    module_identity(vm, receiver, args)
}

#[telos_native_macros::primitive(Module, "__path__")]
pub fn module_path(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let path = vm.heap.module(id).id.path.to_string();
    Ok(vm.alloc_string_value(path))
}

#[telos_native_macros::primitive(Module, "toString")]
pub fn module_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Module",
        found: receiver.type_name(),
    })?;
    let display_name = vm.heap.module(id).name.clone();
    let str_val = format!("<Module {}>", display_name);
    Ok(vm.alloc_string_value(str_val))
}

// ==========================================
// Package Primitives
// ==========================================

#[telos_native_macros::primitive(Package, "package")]
pub fn package_package(_vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    Ok(*receiver)
}

#[telos_native_macros::primitive(Package, "parentPackage")]
pub fn package_parent_package(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Package",
        found: receiver.type_name(),
    })?;
    let module = vm.heap.module(id);
    if let Some(pkg_ref) = module.package {
        if pkg_ref == id {
            // Root package has no parent
            Ok(Value::none())
        } else {
            Ok(Value::obj(pkg_ref).wrap_some()?)
        }
    } else {
        Ok(Value::none())
    }
}

#[telos_native_macros::primitive(Package, "__parent__")]
pub fn package_hidden_parent(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    package_parent_package(vm, receiver, args)
}

#[telos_native_macros::primitive(Package, "rootPackage")]
pub fn package_root_package(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Package",
        found: receiver.type_name(),
    })?;
    let module = vm.heap.module(id);
    let root_ref = module.root_package.unwrap_or(id);
    Ok(Value::obj(root_ref))
}

// Project facts come from the retained resolved project, never from reflected data.
fn package_info_descriptor(vm: &mut VM, root_ref: crate::heap::ObjRef) -> PackageInfoDescriptor {
    let project_sym = vm.interner.intern("__project__");
    let root = vm.heap.module(root_ref);
    if let Some(project) = root.get(project_sym).and_then(|value| value.without_some_wrappers().as_obj()) {
        if let Some(manifest) = &vm.heap.project(project).resolved_project.manifest {
            return PackageInfoDescriptor::from_manifest(manifest);
        }
    }
    match &root.id.project {
        telos_modules::ProjectIdentity::Universe => PackageInfoDescriptor::builtin_universe(None),
        telos_modules::ProjectIdentity::Resolved(_) | telos_modules::ProjectIdentity::Synthetic(_) => PackageInfoDescriptor::standalone(&root.name),
    }
}

#[telos_native_macros::primitive(Package, "packageInfo")]
pub fn package_package_info(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type { expected: "Package", found: receiver.type_name() })?;
    let root = vm.heap.module(id).root_package.unwrap_or(id);
    let descriptor = package_info_descriptor(vm, root);
    Ok(ReflectionCache::get_or_create_package_info(vm, &descriptor)?)
}

#[telos_native_macros::primitive(Package, "children")]
pub fn package_children(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Package",
        found: receiver.type_name(),
    })?;
    let table = ReflectionCache::get_or_create_child_module_table(vm, id);
    Ok(Value::obj(table))
}

#[telos_native_macros::primitive(Package, "__children__")]
pub fn package_hidden_children(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    package_children(vm, receiver, args)
}

#[telos_native_macros::primitive(Package, "isRoot")]
pub fn package_is_root(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Package",
        found: receiver.type_name(),
    })?;
    let module = vm.heap.module(id);
    let is_root = module.root_package.is_none_or(|r| r == id);
    Ok(Value::bool(is_root))
}

#[telos_native_macros::primitive(Package, "__version__")]
pub fn package_version(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type { expected: "Package", found: receiver.type_name() })?;
    let root = vm.heap.module(id).root_package.unwrap_or(id);
    match package_info_descriptor(vm, root).version {
        Some(version) => Ok(vm.alloc_string_value(version).wrap_some()?),
        None => Ok(Value::none()),
    }
}

#[telos_native_macros::primitive(Package, "__namespace__")]
pub fn package_namespace(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type { expected: "Package", found: receiver.type_name() })?;
    let root = vm.heap.module(id).root_package.unwrap_or(id);
    let descriptor = package_info_descriptor(vm, root);
    Ok(Value::symbol(vm.interner.intern(&descriptor.namespace)))
}

#[telos_native_macros::primitive(Package, "toString")]
pub fn package_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Package",
        found: receiver.type_name(),
    })?;
    let display_name = vm.heap.module(id).name.clone();
    let str_val = format!("<Package {}>", display_name);
    Ok(vm.alloc_string_value(str_val))
}

// ==========================================
// Project Primitives
// ==========================================

#[telos_native_macros::primitive(Project, "name")]
pub fn project_name(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Project",
        found: receiver.type_name(),
    })?;
    let name = vm.heap.project(id).name.clone();
    Ok(vm.alloc_string_value(name))
}

#[telos_native_macros::primitive(Project, "namespace")]
pub fn project_namespace(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Project",
        found: receiver.type_name(),
    })?;
    let ns = vm.heap.project(id).namespace;
    Ok(Value::symbol(ns))
}

#[telos_native_macros::primitive(Project, "manifest")]
pub fn project_manifest(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Project",
        found: receiver.type_name(),
    })?;
    let manifest = vm.heap.project(id).manifest;
    Ok(manifest)
}

#[telos_native_macros::primitive(Project, "rootPackage")]
pub fn project_root_package(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Project",
        found: receiver.type_name(),
    })?;
    let root = vm.heap.project(id).root_package;
    Ok(Value::obj(root))
}

#[telos_native_macros::primitive(Project, "dependencies")]
pub fn project_dependencies(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Project",
        found: receiver.type_name(),
    })?;
    let deps = vm.heap.project(id).dependencies;
    Ok(deps)
}

#[telos_native_macros::primitive(Project, "developmentEntry")]
pub fn project_development_entry(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Project",
        found: receiver.type_name(),
    })?;
    if let Some(entry) = vm.heap.project(id).development_entry {
        Ok(Value::obj(entry).wrap_some()?)
    } else {
        Ok(Value::none())
    }
}

#[telos_native_macros::primitive(Project, "identity")]
pub fn project_identity(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Project",
        found: receiver.type_name(),
    })?;
    let identity = vm.heap.project(id).identity;
    Ok(Value::obj(identity))
}

#[telos_native_macros::primitive(Project, "toString")]
pub fn project_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Project",
        found: receiver.type_name(),
    })?;
    let name = vm.heap.project(id).name.clone();
    let str_val = format!("<Project {}>", name);
    Ok(vm.alloc_string_value(str_val))
}

// ==========================================
// ExportTable & Export Primitives
// ==========================================

#[telos_native_macros::primitive(ExportTable, "names")]
pub fn export_table_names(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ExportTable",
        found: receiver.type_name(),
    })?;
    let tuple_ref = vm.heap.export_table(id).names_tuple;
    Ok(tuple_ref)
}

#[telos_native_macros::primitive(ExportTable, "keys")]
pub fn export_table_keys(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    export_table_names(vm, receiver, args)
}

#[telos_native_macros::primitive(ExportTable, "size")]
pub fn export_table_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ExportTable",
        found: receiver.type_name(),
    })?;
    let len = vm.heap.export_table(id).names.len() as i64;
    Ok(Value::int(len))
}

#[telos_native_macros::primitive(ExportTable, "contains(_)")]
pub fn export_table_contains(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ExportTable",
        found: receiver.type_name(),
    })?;
    if args.is_empty() {
        return Err(RuntimeError::Arity {
            signature: "contains(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    }
    let name_sym = match args[0].symbol_value() {
        Some(s) => s,
        None => {
            if let Some(str_id) = args[0].as_obj() {
                if let Some(s) = vm.heap.as_string(str_id) {
                    vm.interner.intern(&s.value())
                } else {
                    return Ok(Value::bool(false));
                }
            } else {
                return Ok(Value::bool(false));
            }
        }
    };
    let has = vm.heap.export_table(id).descriptors.contains_key(&name_sym);
    Ok(Value::bool(has))
}

#[telos_native_macros::primitive(ExportTable, "descriptor(_)")]
pub fn export_table_descriptor(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ExportTable",
        found: receiver.type_name(),
    })?;
    if args.is_empty() {
        return Err(RuntimeError::Arity {
            signature: "descriptor(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    }
    let name_sym = match args[0].symbol_value() {
        Some(s) => s,
        None => {
            if let Some(str_id) = args[0].as_obj() {
                if let Some(s) = vm.heap.as_string(str_id) {
                    vm.interner.intern(&s.value())
                } else {
                    return Ok(Value::none());
                }
            } else {
                return Ok(Value::none());
            }
        }
    };
    let desc_opt = vm.heap.export_table(id).descriptors.get(&name_sym).copied();
    if let Some(descriptor) = desc_opt {
        Ok(descriptor.wrap_some()?)
    } else {
        Ok(Value::none())
    }
}

#[telos_native_macros::primitive(ExportTable, "get(_)")]
pub fn export_table_get(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ExportTable",
        found: receiver.type_name(),
    })?;
    if args.is_empty() {
        return Err(RuntimeError::Arity {
            signature: "get(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    }
    let name_sym = match args[0].symbol_value() {
        Some(s) => s,
        None => {
            if let Some(str_id) = args[0].as_obj() {
                if let Some(s) = vm.heap.as_string(str_id) {
                    vm.interner.intern(&s.value())
                } else {
                    return Ok(Value::none());
                }
            } else {
                return Ok(Value::none());
            }
        }
    };

    let module_ref = vm.heap.export_table(id).module;
    let export_ref_opt = vm.heap.module(module_ref).exports.get(&name_sym).cloned();

    match export_ref_opt {
        Some(RuntimeExportRef::Binding(b)) => {
            let val = vm.heap.module(b.module).globals.get(b.slot as usize).copied().unwrap_or(Value::nil());
            Ok(val.wrap_some()?)
        }
        Some(RuntimeExportRef::StaticConstant(reference)) => Ok(vm.resolve_static_constant(reference)?.wrap_some()?),
        Some(RuntimeExportRef::Module(mod_obj)) => Ok(Value::obj(mod_obj).wrap_some()?),
        None => Ok(Value::none()),
    }
}

#[telos_native_macros::primitive(Export, "value")]
pub fn export_value(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let (module_ref, name, kind) = ReflectionCache::export_lookup_key(vm, *receiver)?;

    let export_ref_opt = vm.heap.module(module_ref).exports.get(&name).cloned();
    let Some(export_ref) = export_ref_opt else {
        return Err(RuntimeError::Internal(format!("Export '{}' not found in module exports", vm.interner.lookup(name))).into());
    };
    let expected_kind = match export_ref {
        RuntimeExportRef::Binding(_) | RuntimeExportRef::StaticConstant(_) => "Binding",
        RuntimeExportRef::Module(_) => "Module",
    };
    let expected_variant = ReflectionCache::universe_variant_id(vm, telos_native_meta::UniverseKey::ExportKind, expected_kind)?;
    if !vm.value_is_variant(kind, expected_variant) {
        return Err(
            RuntimeError::Internal(format!(
                "Export descriptor '{}' classification no longer matches its module entry",
                vm.interner.lookup(name)
            ))
            .into(),
        );
    }

    match export_ref {
        RuntimeExportRef::Binding(b) => {
            let val = vm.heap.module(b.module).globals.get(b.slot as usize).copied().unwrap_or(Value::nil());
            Ok(val)
        }
        RuntimeExportRef::StaticConstant(reference) => vm.resolve_static_constant(reference),
        RuntimeExportRef::Module(mod_obj) => Ok(Value::obj(mod_obj)),
    }
}

// ==========================================
// ChildModuleTable Primitives
// ==========================================

#[telos_native_macros::primitive(ChildModuleTable, "names")]
pub fn child_module_table_names(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ChildModuleTable",
        found: receiver.type_name(),
    })?;
    let tuple_ref = vm.heap.child_module_table(id).names_tuple;
    Ok(tuple_ref)
}

#[telos_native_macros::primitive(ChildModuleTable, "size")]
pub fn child_module_table_size(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ChildModuleTable",
        found: receiver.type_name(),
    })?;
    let len = vm.heap.child_module_table(id).names.len() as i64;
    Ok(Value::int(len))
}

#[telos_native_macros::primitive(ChildModuleTable, "contains(_)")]
pub fn child_module_table_contains(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ChildModuleTable",
        found: receiver.type_name(),
    })?;
    if args.is_empty() {
        return Err(RuntimeError::Arity {
            signature: "contains(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    }
    let name_sym = match args[0].symbol_value() {
        Some(s) => s,
        None => {
            if let Some(str_id) = args[0].as_obj() {
                if let Some(s) = vm.heap.as_string(str_id) {
                    vm.interner.intern(&s.value())
                } else {
                    return Ok(Value::bool(false));
                }
            } else {
                return Ok(Value::bool(false));
            }
        }
    };
    let has = vm.heap.child_module_table(id).children.contains_key(&name_sym);
    Ok(Value::bool(has))
}

#[telos_native_macros::primitive(ChildModuleTable, "get(_)")]
pub fn child_module_table_get(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ChildModuleTable",
        found: receiver.type_name(),
    })?;
    if args.is_empty() {
        return Err(RuntimeError::Arity {
            signature: "get(_)",
            expected: 1,
            found: args.len(),
        }
        .into());
    }
    let name_sym = match args[0].symbol_value() {
        Some(s) => s,
        None => {
            if let Some(str_id) = args[0].as_obj() {
                if let Some(s) = vm.heap.as_string(str_id) {
                    vm.interner.intern(&s.value())
                } else {
                    return Ok(Value::none());
                }
            } else {
                return Ok(Value::none());
            }
        }
    };
    let child_opt = vm.heap.child_module_table(id).children.get(&name_sym).copied();
    if let Some(child_ref) = child_opt {
        Ok(Value::obj(child_ref).wrap_some()?)
    } else {
        Ok(Value::none())
    }
}

// ==========================================
// Uri, Identity, Author, Requirement, Dependency
// ==========================================

#[telos_native_macros::primitive(Uri, "toString")]
pub fn uri_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Uri",
        found: receiver.type_name(),
    })?;
    let uri_str = vm.heap.uri(id).uri_str.clone();
    Ok(vm.alloc_string_value(uri_str))
}

#[telos_native_macros::primitive(Uri, "==(_)")]
pub fn uri_eq(vm: &mut VM, receiver: &Value, args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "Uri",
        found: receiver.type_name(),
    })?;
    if args.is_empty() {
        return Ok(Value::bool(false));
    }
    if let Some(other_id) = args[0].as_obj() {
        if matches!(vm.heap.get(other_id), Object::Uri(_)) {
            let a = vm.heap.uri(id).uri_str.clone();
            let b = vm.heap.uri(other_id).uri_str.clone();
            return Ok(Value::bool(a == b));
        }
    }
    Ok(Value::bool(false))
}

#[telos_native_macros::primitive(ModuleIdentity, "uri")]
pub fn module_identity_uri(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ModuleIdentity",
        found: receiver.type_name(),
    })?;
    let uri = vm.heap.module_identity(id).uri;
    Ok(Value::obj(uri))
}

#[telos_native_macros::primitive(ModuleIdentity, "toString")]
pub fn module_identity_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ModuleIdentity",
        found: receiver.type_name(),
    })?;
    let id_str = vm.heap.module_identity(id).id_str.clone();
    Ok(vm.alloc_string_value(id_str))
}

#[telos_native_macros::primitive(PackageIdentity, "toString")]
pub fn package_identity_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "PackageIdentity",
        found: receiver.type_name(),
    })?;
    let id_str = vm.heap.package_identity(id).identity_str.clone();
    Ok(vm.alloc_string_value(id_str))
}

#[telos_native_macros::primitive(ProjectIdentity, "toString")]
pub fn project_identity_to_string(vm: &mut VM, receiver: &Value, _args: &[Value]) -> PhResult<Value> {
    let id = receiver.as_obj().ok_or_else(|| RuntimeError::Type {
        expected: "ProjectIdentity",
        found: receiver.type_name(),
    })?;
    let id_str = vm.heap.project_identity(id).identity_str.clone();
    Ok(vm.alloc_string_value(id_str))
}

#[cfg(test)]
mod module_reflection_tests {
    use super::*;

    #[test]
    fn standalone_module_package_info_is_none() {
        let mut vm = VM::new_kernel();
        let module = vm.create_module("standalone", "<test>");

        let package_info = module_package_info(&mut vm, &Value::obj(module), &[]).expect("standalone Module.packageInfo reflection must succeed");

        assert!(package_info.is_none(), "a genuinely standalone Module must not fabricate PackageInfo");
    }
}
