use std::fs;
use std::path::PathBuf;
use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::reflection_cache::ReflectionCache;
use telos_core::value::Value;
use telos_core::vm::VM;
use tempfile::TempDir;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("universe_v1")
        .join(name)
}

#[test]
fn test_project_reflection_contract() {
    let mut vm = VM::new();
    let fixture_dir = fixture_path("project_hierarchy");
    let selection = EntrySelection::Project(fixture_dir);
    let program = ProgramCompiler::compile_entry_selection(selection).expect("compile succeeds");
    vm.run_compiled(&program).expect("runs successfully");

    // Root package
    let root_id = program.modules.keys().find(|id| id.path.is_root()).expect("root package present");
    let root_obj = vm.module_registry.get(root_id).unwrap().object;

    // Read __project__ global
    let proj_sym = vm.interner.intern("__project__");
    let proj_val = vm.heap.module(root_obj).get(proj_sym).unwrap();
    assert!(proj_val.is_some());

    let proj_inner = Value::obj(proj_val.gc_obj_ref().expect("Project object"));

    // 1. Project fields
    let name_sym = vm.interner.intern("name");
    let namespace_sym = vm.interner.intern("namespace");
    let manifest_sym = vm.interner.intern("manifest");
    let root_pkg_sym = vm.interner.intern("rootPackage");
    let deps_sym = vm.interner.intern("dependencies");
    let _dev_entry_sym = vm.interner.intern("developmentEntry");
    let id_sym = vm.interner.intern("identity");

    let name_val = vm.send_dynamic(proj_inner, name_sym, &[]).expect("proj.name succeeds");
    assert_eq!(vm.heap.string(name_val.as_obj().unwrap()).as_str(), "Geometry Toolkit");

    let namespace_val = vm.send_dynamic(proj_inner, namespace_sym, &[]).expect("proj.namespace succeeds");
    assert_eq!(namespace_val.as_symbol().unwrap(), vm.interner.intern("geometry_toolkit"));

    let manifest_val = vm.send_dynamic(proj_inner, manifest_sym, &[]).expect("proj.manifest succeeds");
    assert!(manifest_val.is_obj());

    let root_pkg_val = vm.send_dynamic(proj_inner, root_pkg_sym, &[]).expect("proj.rootPackage succeeds");
    assert_eq!(root_pkg_val, Value::obj(root_obj));

    let deps_val = vm.send_dynamic(proj_inner, deps_sym, &[]).expect("proj.dependencies succeeds");
    assert!(deps_val.is_unit(), "empty dependencies tuple must normalize to Unit");

    let id_val = vm.send_dynamic(proj_inner, id_sym, &[]).expect("proj.identity succeeds");
    assert!(id_val.is_obj());

    // 2. ProjectManifest fields
    let m_name_val = vm.send_dynamic(manifest_val, name_sym, &[]).expect("manifest.name succeeds");
    assert_eq!(vm.heap.string(m_name_val.as_obj().unwrap()).as_str(), "Geometry Toolkit");

    let authors_sym = vm.interner.intern("authors");
    let authors_val = vm.send_dynamic(manifest_val, authors_sym, &[]).expect("manifest.authors succeeds");
    assert!(authors_val.is_unit(), "empty authors tuple must normalize to Unit");

    let source_sym = vm.interner.intern("source");
    let source_val = vm.send_dynamic(manifest_val, source_sym, &[]).expect("manifest.source succeeds");
    assert!(source_val.is_obj());

    let dep_decls_sym = vm.interner.intern("dependencyDeclarations");
    let dep_decls_val = vm
        .send_dynamic(manifest_val, dep_decls_sym, &[])
        .expect("manifest.dependencyDeclarations succeeds");
    assert!(dep_decls_val.is_unit(), "empty dependency declarations tuple must normalize to Unit");
}

#[test]
fn test_standalone_has_no_project() {
    let mut vm = VM::new();
    let fixture_dir = fixture_path("standalone_package");
    let selection = EntrySelection::Package(fixture_dir);
    let program = ProgramCompiler::compile_entry_selection(selection).expect("compile succeeds");
    vm.run_compiled(&program).expect("runs successfully");

    let root_id = program.modules.keys().find(|id| id.path.is_root()).expect("root package present");
    let root_obj = vm.module_registry.get(root_id).unwrap().object;

    let proj_sym = vm.interner.intern("__project__");
    let proj_val = vm.heap.module(root_obj).get(proj_sym).unwrap();
    assert!(proj_val.is_none());
}

fn send(vm: &mut VM, receiver: Value, selector: &str, arguments: &[Value]) -> Value {
    let selector_symbol = vm.interner.intern(selector);
    vm.send_dynamic(receiver, selector_symbol, arguments)
        .unwrap_or_else(|error| panic!("reflection send `{selector}` succeeds: {error}"))
}

fn tuple_at(vm: &mut VM, tuple: Value, index: i64) -> Value {
    send(vm, tuple, "at", &[Value::int(index)]).unwrap_some().expect("tuple index is present")
}

fn adt_variant_name(vm: &VM, variant: telos_core::adt::RuntimeVariantId) -> String {
    match &vm
        .adt_registry
        .variant_descriptor(variant)
        .expect("variant is registered")
        .semantic_id
        .selector
        .base
    {
        telos_common::selector::SelectorBase::Named(name) => name.to_string(),
        telos_common::selector::SelectorBase::Subscript => panic!("reflection variant has a named selector"),
    }
}

struct RegistryFixtureProvider {
    dependency_manifest: PathBuf,
}

impl telos_modules::manifest::DependencyProvider for RegistryFixtureProvider {
    fn resolve_package(
        &self,
        _package: &str,
        _version_requirement: &str,
    ) -> Result<telos_modules::manifest::ResolvedDependencySource, telos_modules::ProjectError> {
        Ok(telos_modules::manifest::ResolvedDependencySource {
            manifest_path: self.dependency_manifest.clone(),
        })
    }
}

#[test]
fn path_dependency_reflection_uses_the_resolved_project_snapshot() {
    let temporary = TempDir::new().expect("temporary project directory");
    let root = temporary.path().join("app");
    let dependency = temporary.path().join("engine");
    let root_source = root.join("src");
    let dependency_source = dependency.join("src");
    fs::create_dir_all(&root_source).expect("root source directory");
    fs::create_dir_all(&dependency_source).expect("dependency source directory");
    fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"Reflection App\"\nnamespace = \"reflection_app\"\nversion = \"0.1.0\"\n\n[lib]\n\n[[bin]]\nname = \"Reflection App\"\nentry = \"reflection_app.main\"\n\n[dependencies]\nengine = { path = \"../engine\" }\n",
    )
    .expect("root manifest");
    fs::write(
        dependency.join("Archon.toml"),
        "[package]\nname = \"Engine Library\"\nnamespace = \"engine_lib\"\nversion = \"0.2.0\"\n\n[lib]\n",
    )
    .expect("dependency manifest");
    fs::write(root_source.join(".telos"), "expose .main\n").expect("root package source");
    fs::write(dependency_source.join(".telos"), "expose .main\n").expect("dependency package source");
    fs::write(
        root_source.join("main.telos"),
        "import engine.main as engine_main\nlet result = engine_main.engine_value\nexport result\n",
    )
    .expect("root entry source");
    fs::write(dependency_source.join("main.telos"), "let engine_value = 7\nexport engine_value\n").expect("dependency source");

    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(root.clone())).expect("project compiles");
    let mut vm = VM::new();
    vm.run_compiled(&program).expect("project runs");

    let root_project = program
        .project_universe
        .projects()
        .iter()
        .find(|project| project.name == "Reflection App")
        .expect("root project snapshot exists");
    let root_module_id = telos_modules::ModuleId::resolved(root_project.id, telos_modules::ModulePath::root());
    let root_module = vm.module_registry.get(&root_module_id).expect("root package is materialized").object;
    let project_symbol = vm.interner.intern("__project__");
    let project_value = vm.heap.module(root_module).get(project_symbol).expect("project global exists");
    let project = Value::obj(project_value.gc_obj_ref().expect("project object"));

    let manifest = send(&mut vm, project, "manifest", &[]);
    let declarations = send(&mut vm, manifest, "dependencies", &[]);
    let declaration = tuple_at(&mut vm, declarations, 0);
    let declaration_ref = declaration.as_obj().expect("path dependency declaration is an ADT case");
    let telos_core::heap::Object::AdtCase(declaration_case) = vm.heap.get(declaration_ref) else {
        panic!("path dependency declaration has a variant payload")
    };
    let declaration_variant = vm
        .adt_registry
        .variant_descriptor(declaration_case.variant)
        .expect("path dependency variant is registered");
    assert_eq!(adt_variant_name(&vm, declaration_case.variant), "Path");
    let declaration_layout = vm
        .heap
        .product_layouts
        .get(declaration_variant.layout.expect("path declaration layout"))
        .expect("path declaration product layout");
    let source_uri = declaration_case.storage.load_component(declaration_layout, 1).expect("path source component");
    let source_uri_text = send(&mut vm, source_uri, "toString", &[]);
    let source_uri_text_ref = source_uri_text.as_obj().expect("Uri text is a String");
    let expected_uri = format!("file://{}", dependency.canonicalize().expect("canonical dependency path").display());
    assert_eq!(vm.heap.string(source_uri_text_ref).as_str(), expected_uri);

    let dependencies = send(&mut vm, project, "dependencies", &[]);
    let resolved_dependency = tuple_at(&mut vm, dependencies, 0);
    let alias = send(&mut vm, resolved_dependency, "alias", &[]);
    assert_eq!(alias.as_symbol().expect("dependency alias is a Symbol"), vm.interner.intern("engine"));
    assert!(
        send(&mut vm, resolved_dependency, "requirement", &[]).is_none(),
        "path dependencies have no registry requirement"
    );

    let package_info = send(&mut vm, resolved_dependency, "packageInfo", &[]);
    let package_name = send(&mut vm, package_info, "name", &[]);
    assert_eq!(
        vm.heap.string(package_name.as_obj().expect("package name is a String")).as_str(),
        "Engine Library"
    );

    let dependency_project_id = *root_project
        .dependencies
        .get(&telos_modules::ModuleComponent::from_identifier("engine").expect("valid dependency alias"))
        .expect("resolved project graph contains the dependency edge");
    let dependency_root_id = telos_modules::ModuleId::resolved(dependency_project_id, telos_modules::ModulePath::root());
    let dependency_root = vm.module_registry.get(&dependency_root_id).expect("dependency root is materialized").object;
    let reflected_root = send(&mut vm, resolved_dependency, "rootPackage", &[]);
    assert_eq!(reflected_root, Value::obj(dependency_root));

    let origin = send(&mut vm, resolved_dependency, "origin", &[]);
    let origin_variant = origin.as_adt_singleton().expect("package origin is typed data");
    let _origin_descriptor = vm
        .adt_registry
        .variant_descriptor(origin_variant)
        .expect("package origin variant is registered");
    assert_eq!(adt_variant_name(&vm, origin_variant), "Path");
}

#[test]
fn registry_project_manifest_preserves_package_and_requirement() {
    let temporary = TempDir::new().expect("temporary project directory");
    let root = temporary.path().join("app");
    let dependency = temporary.path().join("engine");
    fs::create_dir_all(root.join("src")).expect("root source directory");
    fs::create_dir_all(dependency.join("src")).expect("dependency source directory");
    fs::write(
        root.join("Archon.toml"),
        "[package]\nname = \"Registry App\"\nnamespace = \"registry_app\"\nversion = \"0.1.0\"\n\n[lib]\n\n[dependencies]\nengine = { package = \"engine-core\", version = \"^1.2\" }\n",
    )
    .expect("root manifest");
    let dependency_manifest = dependency.join("Archon.toml");
    fs::write(
        &dependency_manifest,
        "[package]\nname = \"engine-core\"\nnamespace = \"engine_core\"\nversion = \"1.3.0\"\n\n[lib]\n",
    )
    .expect("dependency manifest");
    fs::write(root.join("src/.telos"), "").expect("root package source");
    fs::write(dependency.join("src/.telos"), "").expect("dependency package source");

    let provider = RegistryFixtureProvider { dependency_manifest };
    let mut projects = telos_modules::ProjectUniverse::new();
    let project_id = projects
        .load_root_with_provider(&root, &provider)
        .expect("project graph resolves registry dependency");
    let project = projects.get_project(project_id).expect("resolved project snapshot exists");

    let mut vm = VM::new();
    let manifest = ReflectionCache::construct_project_manifest(&mut vm, project).expect("project manifest materializes");
    let declarations = send(&mut vm, manifest, "dependencies", &[]);
    let declaration = tuple_at(&mut vm, declarations, 0);
    let declaration_ref = declaration.as_obj().expect("registry dependency declaration is an ADT case");
    let telos_core::heap::Object::AdtCase(declaration_case) = vm.heap.get(declaration_ref) else {
        panic!("registry dependency declaration has a variant payload")
    };
    assert_eq!(adt_variant_name(&vm, declaration_case.variant), "Registry");
    let descriptor = vm
        .adt_registry
        .variant_descriptor(declaration_case.variant)
        .expect("registry dependency variant is registered");
    let layout = vm
        .heap
        .product_layouts
        .get(descriptor.layout.expect("registry dependency layout"))
        .expect("registry dependency product layout");
    let alias = declaration_case.storage.load_component(layout, 0).expect("dependency alias");
    let package = declaration_case.storage.load_component(layout, 1).expect("dependency package name");
    let requirement = declaration_case.storage.load_component(layout, 2).expect("dependency requirement");
    assert_eq!(alias.as_symbol().expect("dependency alias is a Symbol"), vm.interner.intern("engine"));
    assert_eq!(vm.heap.string(package.as_obj().expect("package is a String")).as_str(), "engine-core");
    assert_eq!(vm.heap.string(requirement.as_obj().expect("requirement is a String")).as_str(), "^1.2");
}
