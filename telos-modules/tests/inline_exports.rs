use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::sync::Arc;
use telos_ast::parse;
use telos_common::selector::{Selector, SelectorKindPattern, SelectorSlot};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::module_world_v8::ModuleWorldV8;
use telos_modules::{
    AvailabilityContract, CanonicalExternalModuleWorld, ImportSurface, InterfaceBuilder, InterfaceError, LinkedModuleRouteTarget, ModuleBindingAccess,
    ModuleBindingSemantics, ModuleComponent, ModuleId, ModuleImportPhaseProduct, ModuleKind, ModuleLinker, ModulePath, ModuleTopology, ProjectUniverse,
    ResolvedProjectId, ResolverGeneration, ValidatedPackageAuthorityReceipt,
};
use telos_type_meta::allocation::AllocationBudget;
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::identity::{StableModuleRef, StableProjectRef};
use tempfile::TempDir;

fn parse_program(source: &str) -> telos_ast::ast::Program {
    let parsed = parse(source, 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
    parsed.program
}

fn build(source: &str) -> Result<telos_modules::UnlinkedModuleInterface, InterfaceError> {
    InterfaceBuilder::build(ModuleId::universe(ModulePath::root()), ModuleKind::Module, &parse_program(source))
}

fn load_v8_world_with_source_denied_inputs(root_source: String, codec_source: String) -> (CanonicalExternalModuleWorld, ModuleId, ModuleId, ModuleWorldV8) {
    let (loaded, root, codec, _, wire) = load_v8_world_with_extra_module(root_source, codec_source, None);
    (loaded, root, codec, wire)
}

fn load_v8_world_with_extra_module(
    root_source: String,
    codec_source: String,
    primitive_source: Option<String>,
) -> (CanonicalExternalModuleWorld, ModuleId, ModuleId, ModuleId, ModuleWorldV8) {
    fn package_manifest(root: &Path) -> std::path::PathBuf {
        let package_root = root.join("inline-exports-fixture");
        fs::create_dir_all(package_root.join("src")).expect("create package source root");
        fs::write(
            package_root.join("Archon.toml"),
            "[package]\nname = \"inline-exports-fixture\"\nnamespace = \"inline_exports_fixture\"\nversion = \"1.0.0\"\n[lib]\n",
        )
        .expect("write package manifest");
        fs::write(package_root.join("src/.telos"), "").expect("write package marker");
        package_root.join("Archon.toml")
    }

    let temp = TempDir::new().expect("create package fixture");
    let mut project_catalog = ProjectUniverse::new();
    let project_id = project_catalog
        .load_root(package_manifest(temp.path()))
        .expect("load persistent package project");
    let stable_project = StableProjectRef::Package {
        package: "inline-exports-fixture".into(),
        version: "1.0.0".into(),
        artifact_fingerprint: Fingerprint128([0x42; 16]),
    };
    let digest = ArtifactDigest([0x73; 32]);
    let receipt = ValidatedPackageAuthorityReceipt::from_trusted_resolver(stable_project.clone(), digest, project_id)
        .expect("package identity produces a resolver receipt");
    project_catalog
        .register_package_authority_receipt(&stable_project, receipt, Some(digest))
        .expect("register package authority");
    let project_catalog = Arc::new(project_catalog);

    let root = ModuleId {
        project: ResolvedProjectId::from_raw(project_id.raw()).into(),
        path: ModulePath::root(),
    };
    let codec = ModuleId {
        project: root.project,
        path: ModulePath::from_components(vec![ModuleComponent::from_identifier("codec").expect("valid module component")]),
    };
    let primitive = ModuleId {
        project: root.project,
        path: ModulePath::from_components(vec![ModuleComponent::from_identifier("primitive").expect("valid module component")]),
    };
    let mut interfaces = BTreeMap::from([
        (
            root.clone(),
            InterfaceBuilder::build(root.clone(), ModuleKind::Package, &parse_program(&root_source)).expect("root interface builds"),
        ),
        (
            codec.clone(),
            InterfaceBuilder::build(codec.clone(), ModuleKind::Module, &parse_program(&codec_source)).expect("codec interface builds"),
        ),
    ]);
    if let Some(source) = primitive_source.as_deref() {
        interfaces.insert(
            primitive.clone(),
            InterfaceBuilder::build(primitive.clone(), ModuleKind::Module, &parse_program(source)).expect("primitive interface builds"),
        );
    }
    let mut resolved = BTreeMap::from([((root.clone(), ".codec".to_owned()), codec.clone())]);
    if primitive_source.is_some() {
        resolved.insert((codec.clone(), ".primitive".to_owned()), primitive.clone());
    }
    let linker = ModuleLinker::new(Arc::clone(&project_catalog), interfaces.clone());
    let semantic = linker.link_semantic(root.clone(), &resolved).expect("module route links symbolically");
    let executable = linker
        .finalize_executable(semantic, &BTreeMap::<ModuleId, ModuleImportPhaseProduct>::new())
        .expect("executable module routes finalize");
    let linked = Arc::new(executable.as_program().clone());
    let interface_authority = interfaces
        .iter()
        .map(|(module, interface)| (module.clone(), Arc::new(interface.clone())))
        .collect::<BTreeMap<_, _>>();
    let topology = Arc::new(ModuleTopology::from_parts(
        ResolverGeneration(0),
        &project_catalog,
        &interfaces,
        &BTreeMap::new(),
    ));
    let world = CanonicalExternalModuleWorld::from_parts(linked.clone(), interface_authority, topology.clone()).expect("canonical world builds");
    let stable_module = |module: &ModuleId| StableModuleRef {
        project: stable_project.clone(),
        path: module
            .path
            .components()
            .iter()
            .map(|component| component.as_str().into())
            .collect::<Vec<Box<str>>>()
            .into_boxed_slice(),
    };
    let limits = ValidationLimits::default();
    let wire = telos_modules::compiler_artifact::project_package_module_world_v8(
        &world,
        &executable,
        &world,
        &stable_module,
        &AvailabilityContract::default(),
        &limits,
    )
    .expect("schema 8 package world projects");
    let encoded = wire.encode().expect("schema 8 package world encodes");
    let wire = ModuleWorldV8::decode(&encoded, &limits).expect("schema 8 package world decodes");

    // Only the package catalog remains for identity relocation. Route loading
    // receives the validated wire product and no source interfaces or linker.
    drop(root_source);
    drop(codec_source);
    drop(primitive_source);
    drop(linker);
    drop(executable);
    drop(linked);
    drop(interfaces);
    drop(topology);
    drop(world);
    let mut budget = AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).expect("section limit fits usize"));
    let loaded =
        telos_modules::compiler_artifact::load_module_world_v8_with_project_catalog_and_allocation_budget(&wire, &limits, &mut budget, project_catalog)
            .expect("schema 8 package world materializes without source inputs");
    drop(temp);
    (loaded, root, codec, primitive, wire)
}

#[test]
fn inline_binding_exports_include_each_destructured_name() {
    let interface = build(
        "export let (left, right) = (1, 2)\nexport const answer = 42\nexport class Widget {}\nexport data Signal()\nexport trait Printable {}\nexport type UserId = Int\n",
    )
    .expect("inline declaration exports build");

    for name in ["left", "right", "answer", "Widget", "Signal", "Printable", "UserId"] {
        assert!(interface.getter_route(name).is_some(), "missing inline export {name}");
    }
}

#[test]
fn inline_function_export_retains_only_its_exact_selector() {
    let interface = build("export fn lookup(_ value: Int) -> Int { value }\nfn lookup(mode: Int) -> Int { mode }\n")
        .expect("function exports are captured without linking");

    let lookup_sel = Selector::method("lookup", [SelectorSlot::Positional]).expect("selector");
    let export = interface.route(&lookup_sel).expect("lookup function export");
    assert_eq!(export.public_selector, lookup_sel);
}

#[test]
fn inline_and_explicit_exports_share_duplicate_validation() {
    for source in [
        "export const answer = 42\nexport answer\n",
        "export fn parse -> Int { 1 }\nexport parse\n",
    ] {
        assert!(
            matches!(build(source), Err(InterfaceError::DuplicateExportRoute { selector, .. }) if selector == "answer" || selector == "parse"),
            "expected duplicate export for {source:?}"
        );
    }
}

#[test]
fn repeated_single_arm_inline_functions_are_behavior_collisions() {
    for (source, expected) in [
        ("export fn parse -> Int { 1 }\nexport fn parse -> Int { 2 }\n", "parse"),
        ("export fn parse() -> Int { 1 }\nexport fn parse() -> Int { 2 }\n", "parse()"),
        ("fn parse -> Int { 1 }\nfn parse -> Int { 2 }\n", "parse"),
    ] {
        let result = build(source);
        assert!(
            matches!(&result, Err(InterfaceError::DuplicateBehaviorSelector { selector, first_range, range }) if selector == expected && first_range != range),
            "expected single-arm behavior collision for {source:?}, got {result:?}"
        );
    }
}

#[test]
fn module_world_artifact_round_trip_preserves_inline_function_exports() {
    let module = ModuleId::universe_root();
    let parsed = parse("export fn parse(_ text: String) -> String { text }\n", 0);
    assert!(parsed.errors.is_empty(), "parse errors: {:?}", parsed.errors);
    let interface = InterfaceBuilder::build(module.clone(), ModuleKind::Package, &parsed.program).expect("interface builds");
    let interfaces = BTreeMap::from([(module.clone(), interface.clone())]);
    let projects = Arc::new(ProjectUniverse::new());
    let linked = Arc::new(
        ModuleLinker::new(Arc::clone(&projects), interfaces.clone())
            .link(module.clone(), &BTreeMap::new())
            .expect("module links"),
    );
    let topology = Arc::new(ModuleTopology::from_parts(ResolverGeneration(0), &projects, &interfaces, &BTreeMap::new()));
    let world = CanonicalExternalModuleWorld::from_parts(
        linked,
        interfaces
            .into_iter()
            .map(|(id, interface)| (id, Arc::new(interface)))
            .collect::<BTreeMap<_, _>>(),
        topology,
    )
    .expect("canonical world builds");

    let bytes = world.encode_artifact(&ValidationLimits::default()).expect("schema 7 artifact encodes");
    let restored = CanonicalExternalModuleWorld::decode_artifact(&bytes, &ValidationLimits::default()).expect("schema 7 artifact decodes");
    assert_eq!(restored.interfaces().get(&module).unwrap().routes, interface.routes,);
}

#[test]
fn v8_source_denied_exact_alias_reexport_materializes_canonical_function_target() {
    let (loaded, root, codec, _) = load_v8_world_with_source_denied_inputs(
        "export parse(_) as decode from .codec\n".to_owned(),
        "export fn parse(_ text: String) -> String { text }\n".to_owned(),
    );
    let public = Selector::method("decode", [SelectorSlot::Positional]).expect("public selector");
    let canonical = Selector::method("parse", [SelectorSlot::Positional]).expect("canonical selector");
    let route = loaded.linked().modules[&root].interface.routes.get(&public).expect("loaded alias route exists");

    assert_eq!(
        route.target,
        LinkedModuleRouteTarget::Function {
            module: codec,
            selector: canonical,
        },
        "the loaded alias must retain the canonical provider and selector"
    );
}

#[test]
fn v8_source_denied_pattern_reexport_materializes_each_canonical_function_target() {
    let (loaded, root, codec, _) = load_v8_world_with_source_denied_inputs(
        "export parse(...) as decode from .codec\n".to_owned(),
        "export fn parse(_ text: String) -> String { text }\nexport fn parse(_ left: Int, _ right: Int) -> Int { left }\n".to_owned(),
    );

    for slots in [vec![SelectorSlot::Positional], vec![SelectorSlot::Positional, SelectorSlot::Positional]] {
        let public = Selector::method("decode", slots.clone()).expect("public selector");
        let canonical = Selector::method("parse", slots).expect("canonical selector");
        let route = loaded.linked().modules[&root]
            .interface
            .routes
            .get(&public)
            .expect("loaded patterned alias route exists");
        assert_eq!(
            route.target,
            LinkedModuleRouteTarget::Function {
                module: codec.clone(),
                selector: canonical,
            },
            "each patterned alias must retain its canonical provider and selector"
        );
    }
}

#[test]
fn v8_source_denied_transitive_alias_retains_generic_local_method_target() {
    let (loaded, root, codec, primitive, _) = load_v8_world_with_extra_module(
        "export parse(_) as decode from .codec\n".to_owned(),
        "export parse(_) from .primitive\n".to_owned(),
        Some("export fn parse<T>(_ value: T) -> T { value }\n".to_owned()),
    );
    let canonical = Selector::method("parse", [SelectorSlot::Positional]).expect("canonical generic Method selector");
    let public = Selector::method("decode", [SelectorSlot::Positional]).expect("public alias selector");

    let root_route = loaded.linked().modules[&root].interface.routes.get(&public).expect("root alias route exists");
    let codec_route = loaded.linked().modules[&codec]
        .interface
        .routes
        .get(&canonical)
        .expect("intermediate re-export route exists");
    let local_method = loaded.linked().modules[&primitive]
        .interface
        .routes
        .get(&canonical)
        .expect("generic local Method route exists");

    for route in [root_route, codec_route, local_method] {
        assert_eq!(
            route.target,
            LinkedModuleRouteTarget::Function {
                module: primitive.clone(),
                selector: canonical.clone(),
            },
            "the two-hop alias must retain the exact generic provider identity"
        );
    }
}

#[test]
fn v8_source_denied_external_stable_module_target_relocates_through_prefix_authority() {
    fn package_manifest(root: &Path, directory: &str, package: &str, namespace: &str) -> std::path::PathBuf {
        let package_root = root.join(directory);
        fs::create_dir_all(package_root.join("src")).expect("create package source root");
        fs::write(
            package_root.join("Archon.toml"),
            format!("[package]\nname = \"{package}\"\nnamespace = \"{namespace}\"\nversion = \"1.0.0\"\n[lib]\n"),
        )
        .expect("write package manifest");
        fs::write(package_root.join("src/.telos"), "").expect("write package marker");
        package_root.join("Archon.toml")
    }

    fn register_package(
        projects: &mut ProjectUniverse,
        package: &str,
        project: telos_modules::ResolvedProjectId,
        fingerprint: u8,
        digest: u8,
    ) -> StableProjectRef {
        let stable = StableProjectRef::Package {
            package: package.into(),
            version: "1.0.0".into(),
            artifact_fingerprint: Fingerprint128([fingerprint; 16]),
        };
        let digest = ArtifactDigest([digest; 32]);
        let receipt = ValidatedPackageAuthorityReceipt::from_trusted_resolver(stable.clone(), digest, project)
            .expect("stable package identity produces a resolver receipt");
        projects
            .register_package_authority_receipt(&stable, receipt, Some(digest))
            .expect("register trusted package authority");
        stable
    }

    let temp = TempDir::new().expect("create package fixtures");
    let mut project_catalog = ProjectUniverse::new();
    let local_project_id = project_catalog
        .load_root(package_manifest(temp.path(), "local", "inline-local", "inline_local"))
        .expect("load local package project");
    let provider_project_id = project_catalog
        .load_root(package_manifest(temp.path(), "provider", "inline-provider", "inline_provider"))
        .expect("load external provider project");
    let local_stable = register_package(&mut project_catalog, "inline-local", local_project_id, 0x11, 0x21);
    let provider_stable = register_package(&mut project_catalog, "inline-provider", provider_project_id, 0x12, 0x22);
    let project_catalog = Arc::new(project_catalog);

    let local = ModuleId {
        project: ResolvedProjectId::from_raw(local_project_id.raw()).into(),
        path: ModulePath::root(),
    };
    let provider = ModuleId {
        project: ResolvedProjectId::from_raw(provider_project_id.raw()).into(),
        path: ModulePath::root(),
    };
    let provider_source = "export fn parse<T>(_ value: T) -> T { value }\n".to_owned();
    let provider_interfaces = BTreeMap::from([(
        provider.clone(),
        InterfaceBuilder::build(provider.clone(), ModuleKind::Package, &parse_program(&provider_source)).expect("provider interface builds"),
    )]);
    let provider_linker = ModuleLinker::new(Arc::clone(&project_catalog), provider_interfaces.clone());
    let provider_linked = Arc::new(
        provider_linker
            .link(provider.clone(), &BTreeMap::new())
            .expect("external provider module links"),
    );
    let provider_topology = Arc::new(ModuleTopology::from_parts(
        ResolverGeneration(0),
        &project_catalog,
        &provider_interfaces,
        &BTreeMap::new(),
    ));
    let provider_interface_authority = provider_interfaces
        .iter()
        .map(|(module, interface)| (module.clone(), Arc::new(interface.clone())))
        .collect::<BTreeMap<_, _>>();
    let provider_world = Arc::new(
        CanonicalExternalModuleWorld::from_parts(provider_linked, provider_interface_authority, provider_topology).expect("external provider world builds"),
    );

    let root_source = "export parse(_) as decode from .codec\n".to_owned();
    let local_interfaces = BTreeMap::from([(
        local.clone(),
        InterfaceBuilder::build(local.clone(), ModuleKind::Package, &parse_program(&root_source)).expect("local root interface builds"),
    )]);
    let resolved = BTreeMap::from([((local.clone(), ".codec".to_owned()), provider.clone())]);
    let external_provider: Arc<dyn telos_modules::ExternalModuleAuthority> = provider_world.clone();
    let local_linker = ModuleLinker::new(Arc::clone(&project_catalog), local_interfaces.clone()).with_external_modules(external_provider);
    let semantic = local_linker
        .link_semantic(local.clone(), &resolved)
        .expect("external route resolves symbolically");
    let local_executable = local_linker
        .finalize_executable(semantic, &BTreeMap::<ModuleId, ModuleImportPhaseProduct>::new())
        .expect("local executable routes finalize");
    let local_linked = Arc::new(local_executable.as_program().clone());
    let local_topology = Arc::new(ModuleTopology::from_parts(
        ResolverGeneration(0),
        &project_catalog,
        &local_interfaces,
        &BTreeMap::new(),
    ));
    let local_interface_authority = local_interfaces
        .iter()
        .map(|(module, interface)| (module.clone(), Arc::new(interface.clone())))
        .collect::<BTreeMap<_, _>>();
    let local_world = CanonicalExternalModuleWorld::from_parts(local_linked, local_interface_authority, local_topology).expect("local package world builds");
    let stable_module = |module: &ModuleId| StableModuleRef {
        project: if module.project == local.project {
            local_stable.clone()
        } else {
            provider_stable.clone()
        },
        path: module
            .path
            .components()
            .iter()
            .map(|component| component.as_str().into())
            .collect::<Vec<Box<str>>>()
            .into_boxed_slice(),
    };
    let limits = ValidationLimits::default();
    let wire = telos_modules::compiler_artifact::project_package_module_world_v8(
        &local_world,
        &local_executable,
        provider_world.as_ref(),
        &stable_module,
        &AvailabilityContract::default(),
        &limits,
    )
    .expect("schema 8 records the external canonical target");
    let encoded = wire.encode().expect("schema 8 package world encodes");
    let wire = ModuleWorldV8::decode(&encoded, &limits).expect("schema 8 package world decodes");

    drop(root_source);
    drop(provider_source);
    drop(local_linker);
    drop(local_executable);
    drop(local_interfaces);
    drop(local_world);

    let mut budget = AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).expect("section limit fits usize"));
    let loaded = telos_modules::compiler_artifact::load_module_world_v8_with_prefix_authority(
        &wire,
        &limits,
        &mut budget,
        Arc::clone(&project_catalog),
        provider_world.as_ref(),
    )
    .expect("schema 8 materializes external target without local source");
    let route = loaded.linked().modules[&local]
        .interface
        .routes
        .get(&Selector::method("decode", [SelectorSlot::Positional]).expect("public alias selector"))
        .expect("external alias route exists");
    assert_eq!(
        route.target,
        LinkedModuleRouteTarget::Function {
            module: provider.clone(),
            selector: Selector::method("parse", [SelectorSlot::Positional]).expect("canonical selector"),
        },
        "the external target must resolve from its stable module identity, not local source"
    );
}

#[test]
fn v8_source_denied_selective_import_preserves_exact_pattern_and_accessor_syntax() {
    let (loaded, root, _, _) = load_v8_world_with_source_denied_inputs(
        "from .codec import (value, value=(_) as setValue, parse(_) as parseOne, parse(...) as parseFamily)\n".to_owned(),
        concat!(
            "export let mut value = 1\n",
            "export fn parse(_ text: String) -> String { text }\n",
            "export fn parse(_ left: String, _ right: String) -> String { left }\n",
        )
        .to_owned(),
    );
    let interface = loaded.interfaces().get(&root).expect("loaded root interface exists");
    let ImportSurface::Selective(selective) = &interface.imports[0] else {
        panic!("expected the selective import syntax to survive materialization");
    };

    assert_eq!(
        selective.items[0].selector.normalize().expect("Getter selector normalizes"),
        telos_ast::ast::NormalizedSelectorSpec::Exact(Selector::getter("value").expect("Getter selector"))
    );
    assert_eq!(
        selective.items[1].selector.normalize().expect("Setter selector normalizes"),
        telos_ast::ast::NormalizedSelectorSpec::Exact(Selector::setter("value").expect("Setter selector"))
    );
    assert_eq!(selective.items[1].alias.as_ref().map(|alias| alias.name.as_str()), Some("setValue"));
    assert_eq!(
        selective.items[2].selector.normalize().expect("exact Method selector normalizes"),
        telos_ast::ast::NormalizedSelectorSpec::Exact(Selector::method("parse", [SelectorSlot::Positional]).expect("one-slot Method selector"))
    );
    assert!(matches!(
        selective.items[3].selector.normalize().expect("pattern selector normalizes"),
        telos_ast::ast::NormalizedSelectorSpec::Pattern(pattern)
            if pattern.kind == SelectorKindPattern::Exact(telos_common::selector::SelectorKind::Method)
    ));
    assert_eq!(selective.items[3].alias.as_ref().map(|alias| alias.name.as_str()), Some("parseFamily"));
}

#[test]
fn v8_source_denied_reexport_preserves_getter_setter_routes_and_canonical_targets() {
    let (loaded, root, codec, _) = load_v8_world_with_source_denied_inputs(
        "export value, setValue=(_) from .codec\n".to_owned(),
        "export let mut value = 1\nexport value=(_) as setValue\n".to_owned(),
    );
    let routes = &loaded.linked().modules[&root].interface.routes;
    let getter = routes.get(&Selector::getter("value").expect("Getter selector")).expect("Getter route exists");
    let setter = routes
        .get(&Selector::setter("setValue").expect("aliased Setter selector"))
        .expect("Setter route exists");

    assert!(matches!(
        &getter.target,
        LinkedModuleRouteTarget::Binding { symbol, access: ModuleBindingAccess::Get, .. }
            if symbol.module == codec && symbol.name.as_ref() == "value"
    ));
    assert!(matches!(
        &setter.target,
        LinkedModuleRouteTarget::Binding { symbol, access: ModuleBindingAccess::Set, .. }
            if symbol.module == codec && symbol.name.as_ref() == "value"
    ));
}

#[test]
fn v8_source_denied_static_constant_route_keeps_lazy_binding_authority() {
    let (loaded, root, codec, _) = load_v8_world_with_source_denied_inputs("export token from .codec\n".to_owned(), "export const token = 73\n".to_owned());
    let route = loaded.linked().modules[&root]
        .interface
        .routes
        .get(&Selector::getter("token").expect("Getter selector"))
        .expect("static constant Getter route exists");

    assert!(matches!(
        &route.target,
        LinkedModuleRouteTarget::Binding {
            symbol,
            semantics: ModuleBindingSemantics::StaticConstant,
            access: ModuleBindingAccess::Get,
        } if symbol.module == codec && symbol.name.as_ref() == "token"
    ));
}

#[test]
fn v8_selector_only_import_edit_changes_new_fingerprints_but_keeps_legacy_product_hash() {
    let source = "from .codec import parse(_, ...)\n";
    let original = build(source).expect("selector import interface builds");
    let mut edited = original.clone();
    let ImportSurface::Selective(selective) = &mut edited.imports[0] else {
        panic!("expected selective import");
    };
    let telos_ast::ast::SelectorSpecSyntax::Pattern(selector) = &mut selective.items[0].selector else {
        panic!("expected patterned selector");
    };
    selector.kind = SelectorKindPattern::AnyNamed;

    assert_eq!(
        telos_modules::fingerprint::interface_fingerprint(&original),
        telos_modules::fingerprint::interface_fingerprint(&edited),
        "V2-V7 persisted interface hash keeps its historical selector-blind meaning"
    );
    assert_ne!(
        telos_modules::fingerprint::unlinked_interface_input_fingerprint(&original),
        telos_modules::fingerprint::unlinked_interface_input_fingerprint(&edited),
        "source-input fingerprints include selector structure under the new domain"
    );
    assert_ne!(
        telos_modules::fingerprint::interface_fingerprint_v8(&original),
        telos_modules::fingerprint::interface_fingerprint_v8(&edited),
        "schema-8 persisted interface hashes include selector structure"
    );
}

#[test]
fn schema7_lift_preserves_legacy_fingerprint_and_fails_closed_without_v8_selector_authority() {
    let (loaded, _root, _, mut current) = load_v8_world_with_source_denied_inputs("from .codec import value\n".to_owned(), "export let value = 1\n".to_owned());
    let mut legacy_fingerprints = Vec::new();
    for ((module, _), row) in loaded.linked().modules.iter().zip(current.module_world.module_world.modules.iter_mut()) {
        let fingerprint = telos_modules::fingerprint::interface_fingerprint(loaded.interfaces().get(module).expect("loaded interface exists")).raw();
        legacy_fingerprints.push(fingerprint);
        row.interface_fingerprint = fingerprint;
    }
    current
        .module_world
        .module_world
        .refresh_portable_topology_fingerprint()
        .expect("legacy schema fingerprint refreshes after restoring historical values");

    let legacy_bytes = current.module_world.encode().expect("schema 7 fixture encodes");
    let limits = ValidationLimits::default();
    let mut inspect_budget = AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).expect("limit fits usize"));
    let lifted =
        ModuleWorldV8::decode_any_with_allocation_budget(&legacy_bytes, &limits, &mut inspect_budget).expect("schema 7 remains decodable for inspection");
    assert_eq!(
        lifted
            .module_world
            .module_world
            .modules
            .iter()
            .map(|row| row.interface_fingerprint)
            .collect::<Vec<_>>(),
        legacy_fingerprints,
        "schema-7 decode preserves every historical interface fingerprint value"
    );
    assert!(lifted.linked_routes.is_empty());
    assert!(lifted.selector_imports.is_empty());

    let mut load_budget = AllocationBudget::new(usize::try_from(limits.max_decoded_section_bytes).expect("limit fits usize"));
    assert!(
        telos_modules::compiler_artifact::load_module_world_v8_with_project_catalog_and_allocation_budget(
            &lifted,
            &limits,
            &mut load_budget,
            Arc::new(ProjectUniverse::new()),
        )
        .is_err(),
        "a lifted schema-7 import must not be guessed into schema-8 selector or route authority"
    );
}
