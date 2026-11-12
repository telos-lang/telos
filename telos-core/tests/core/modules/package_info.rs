use telos_core::modules::compile::{EntrySelection, ProgramCompiler};
use telos_core::modules::reflection_cache::ReflectionCache;
use telos_core::value::Value;
use telos_core::vm::VM;
use telos_modules::package_info::{PackageArtifactIdentity, PackageAuthorDescriptor, PackageInfoDescriptor, PackageRequirementDescriptor};
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("universe_v1")
        .join(name)
}

#[test]
fn package_info_cache_uses_artifact_identity() {
    let mut vm = VM::new();
    let program = ProgramCompiler::compile_entry_selection(EntrySelection::Project(fixture_path("project_hierarchy")))
        .expect("project compiles");
    vm.run_compiled(&program).expect("project runs");

    let mut first = PackageInfoDescriptor::standalone("same-name");
    first.identity = PackageArtifactIdentity::Standalone("same-name".into());
    let mut second = first.clone();
    second.identity = PackageArtifactIdentity::Synthetic("same-name".into());
    let value = ReflectionCache::get_or_create_package_info(&mut vm, &first).expect("first descriptor constructs");
    let repeated = ReflectionCache::get_or_create_package_info(&mut vm, &first).expect("same identity constructs");
    let distinct = ReflectionCache::get_or_create_package_info(&mut vm, &second).expect("distinct identity constructs");
    assert_eq!(value, repeated);
    assert_ne!(value, distinct);
}

#[test]
fn test_package_reflection_contract() {
    let mut vm = VM::new();
    let fixture_dir = fixture_path("project_hierarchy");
    let selection = EntrySelection::Project(fixture_dir);
    let program = ProgramCompiler::compile_entry_selection(selection).expect("compile succeeds");
    vm.run_compiled(&program).expect("runs successfully");

    // Root package
    let root_id = program.modules.keys().find(|id| id.path.is_root()).expect("root package present");
    let root_obj = vm.module_registry.get(root_id).unwrap().object;
    let root_val = Value::obj(root_obj);

    // 1. isRoot, parentPackage, rootPackage
    let is_root_sym = vm.interner.intern("isRoot");
    let parent_pkg_sym = vm.interner.intern("parentPackage");
    let root_pkg_sym = vm.interner.intern("rootPackage");

    let is_root_val = vm.send_dynamic(root_val, is_root_sym, &[]).expect("isRoot send succeeds");
    assert_eq!(is_root_val.as_bool(), Some(true));

    let parent_val = vm.send_dynamic(root_val, parent_pkg_sym, &[]).expect("parentPackage send succeeds");
    assert!(parent_val.is_none());

    let root_pkg_val = vm.send_dynamic(root_val, root_pkg_sym, &[]).expect("rootPackage send succeeds");
    assert_eq!(root_pkg_val, Value::obj(root_obj));

    // 2. children and ChildModuleTable
    let children_sym = vm.interner.intern("children");
    let children_val = vm.send_dynamic(root_val, children_sym, &[]).expect("children send succeeds");
    assert!(children_val.is_obj());

    let names_sym = vm.interner.intern("names");
    let names_val = vm.send_dynamic(children_val, names_sym, &[]).expect("names send succeeds");
    assert!(names_val.is_obj());

    let contains_sym = vm.interner.intern("contains(_)");
    let child_sym = Value::symbol(vm.interner.intern("package_a"));
    let contains_val = vm.send_dynamic(children_val, contains_sym, &[child_sym]).expect("contains send succeeds");
    assert_eq!(contains_val.as_bool(), Some(true));

    let get_sym = vm.interner.intern("get(_)");
    let get_val = vm.send_dynamic(children_val, get_sym, &[child_sym]).expect("get send succeeds");
    assert!(get_val.is_some());

    // 3. dunder methods: __parent__, __children__, __version__, __namespace__
    let dunder_parent_sym = vm.interner.intern("__parent__");
    let dunder_children_sym = vm.interner.intern("__children__");
    let dunder_version_sym = vm.interner.intern("__version__");
    let dunder_namespace_sym = vm.interner.intern("__namespace__");

    let dunder_parent_val = vm.send_dynamic(root_val, dunder_parent_sym, &[]).expect("__parent__ succeeds");
    assert_eq!(dunder_parent_val, parent_val);

    let dunder_children_val = vm.send_dynamic(root_val, dunder_children_sym, &[]).expect("__children__ succeeds");
    assert_eq!(dunder_children_val, children_val);

    let dunder_version_val = vm.send_dynamic(root_val, dunder_version_sym, &[]).expect("__version__ succeeds");
    assert!(dunder_version_val.is_none());

    let dunder_namespace_val = vm.send_dynamic(root_val, dunder_namespace_sym, &[]).expect("__namespace__ succeeds");
    assert_eq!(dunder_namespace_val.as_symbol().unwrap(), vm.interner.intern("geometry_toolkit"));

    // 4. packageInfo fields
    let pkg_info_sym = vm.interner.intern("packageInfo");
    let pkg_info_val = vm.send_dynamic(root_val, pkg_info_sym, &[]).expect("packageInfo send succeeds");
    let _info_obj = pkg_info_val.as_obj().expect("PackageInfo object");

    let info_name_sym = vm.interner.intern("name");
    let info_name_val = vm.send_dynamic(pkg_info_val, info_name_sym, &[]).expect("info.name succeeds");
    assert_eq!(vm.heap.string(info_name_val.as_obj().unwrap()).as_str(), "Geometry Toolkit");

    let info_authors_sym = vm.interner.intern("authors");
    let info_authors_val = vm.send_dynamic(pkg_info_val, info_authors_sym, &[]).expect("info.authors succeeds");
    assert!(info_authors_val.is_unit(), "empty authors tuple must normalize to Unit");

    let info_identity_sym = vm.interner.intern("identity");
    let info_identity_val = vm.send_dynamic(pkg_info_val, info_identity_sym, &[]).expect("info.identity succeeds");
    assert!(info_identity_val.is_obj());

    // Immutable reflection leaves are source-defined data values. Observe
    // every public component through ordinary sends instead of heap payloads.
    let author = ReflectionCache::get_or_create_package_author(
        &mut vm,
        &PackageAuthorDescriptor {
            name: "Ada Lovelace".to_owned(),
            email: Some("ada@example.test".to_owned()),
            url: Some("https://example.test/ada".to_owned()),
        },
    )
    .expect("PackageAuthor data value constructs");
    let author_name_selector = vm.interner.intern("name");
    let author_email_selector = vm.interner.intern("email");
    let author_url_selector = vm.interner.intern("url");
    let to_string_selector = vm.interner.intern("toString");
    let name = vm.send_dynamic(author, author_name_selector, &[]).expect("author.name send succeeds");
    assert_eq!(vm.heap.string(name.as_obj().expect("name is String")).as_str(), "Ada Lovelace");
    let email = vm.send_dynamic(author, author_email_selector, &[]).expect("author.email send succeeds");
    let email = email.unwrap_some().expect("email is Some");
    assert_eq!(vm.heap.string(email.as_obj().expect("email is String")).as_str(), "ada@example.test");
    let url = vm.send_dynamic(author, author_url_selector, &[]).expect("author.url send succeeds");
    let url = url.unwrap_some().expect("url is Some");
    let url = vm.send_dynamic(url, to_string_selector, &[]).expect("Uri.toString send succeeds");
    assert_eq!(vm.heap.string(url.as_obj().expect("URL string")).as_str(), "https://example.test/ada");

    let requirement = ReflectionCache::get_or_create_package_requirement(
        &mut vm,
        &PackageRequirementDescriptor {
            alias: "core".into(),
            package: "acme-core".to_owned(),
            version_requirement: "^2.4".to_owned(),
            optional: true,
        },
    )
    .expect("PackageRequirement data value constructs");
    let requirement_alias_selector = vm.interner.intern("alias");
    let requirement_package_selector = vm.interner.intern("package");
    let requirement_version_selector = vm.interner.intern("versionRequirement");
    let requirement_optional_selector = vm.interner.intern("optional");
    let alias = vm
        .send_dynamic(requirement, requirement_alias_selector, &[])
        .expect("requirement.alias send succeeds");
    assert_eq!(alias.as_symbol(), Ok(vm.interner.intern("core")));
    let package = vm
        .send_dynamic(requirement, requirement_package_selector, &[])
        .expect("requirement.package send succeeds");
    assert_eq!(vm.heap.string(package.as_obj().expect("package is String")).as_str(), "acme-core");
    let version = vm
        .send_dynamic(requirement, requirement_version_selector, &[])
        .expect("requirement.versionRequirement send succeeds");
    assert_eq!(vm.heap.string(version.as_obj().expect("version is String")).as_str(), "^2.4");
    let optional = vm
        .send_dynamic(requirement, requirement_optional_selector, &[])
        .expect("requirement.optional send succeeds");
    assert_eq!(optional.as_bool(), Some(true));
}
