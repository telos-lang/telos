use std::fs;
use std::path::Path;
use std::sync::Arc;
use telos_modules::identity::ImportSiteId;
use telos_modules::{SourceId, SourceLocation, SourceRevision, WorkspaceModuleSession};
use tempfile::TempDir;

fn location(path: &Path) -> SourceLocation {
    SourceLocation {
        source_id: SourceId(path.to_string_lossy().into()),
        display_path: path.to_path_buf(),
    }
}

#[test]
fn twenty_imports_edit_one_resolves_one_reuses_nineteen() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("pkg");
    fs::create_dir_all(&root).unwrap();

    let mut pkg_content = String::new();
    for i in 1..=21 {
        let name = format!("m{:02}", i);
        let file = root.join(format!("{}.telos", name));
        fs::write(&file, format!("class C{} {{}}\nexport C{}\n", i, i)).unwrap();
        pkg_content.push_str(&format!("export C{}\n", i));
    }
    fs::write(root.join(".telos"), &pkg_content).unwrap();

    let mut main_content = String::new();
    for i in 1..=20 {
        main_content.push_str(&format!("import .m{:02} as M{:02}\n", i, i));
    }
    main_content.push_str("class Main {}\nexport Main\n");

    let main_file = root.join("main.telos");
    fs::write(&main_file, &main_content).unwrap();

    let mut session = WorkspaceModuleSession::new();
    session
        .set_overlay(location(&root.join(".telos")), Arc::from(pkg_content), SourceRevision(1))
        .unwrap();

    // Add 20 modules
    for i in 1..=20 {
        let file = root.join(format!("m{:02}.telos", i));
        session
            .set_overlay(location(&file), Arc::from(format!("class C{} {{}}\nexport C{}\n", i, i)), SourceRevision(1))
            .unwrap();
    }

    // Add main with 20 imports
    let initial_up = session
        .set_overlay(location(&main_file), Arc::from(main_content.clone()), SourceRevision(1))
        .unwrap();

    assert_eq!(initial_up.stats.imports_resolved, 20);
    assert_eq!(initial_up.stats.import_sites_reused, 0);

    // Edit 1 import path in main.telos: change import 20 from .m20 to .m21
    let mut edited_main = String::new();
    for i in 1..=19 {
        edited_main.push_str(&format!("import .m{:02} as M{:02}\n", i, i));
    }
    edited_main.push_str("import .m21 as M21\n");
    edited_main.push_str("class Main {}\nexport Main\n");

    // Add m21.telos first
    session
        .set_overlay(location(&root.join("m21.telos")), Arc::from("class C21 {}\nexport C21\n"), SourceRevision(1))
        .unwrap();

    // Now edit main.telos
    let edit_up = session.set_overlay(location(&main_file), Arc::from(edited_main), SourceRevision(2)).unwrap();

    // EXACT ACCEPTANCE CRITERIA:
    // "A module with 20 imports, editing 1 import path resolves exactly 1 import and reuses 19"
    assert_eq!(edit_up.stats.imports_resolved, 1, "exactly 1 import must be re-resolved");
    assert_eq!(edit_up.stats.import_resolutions_reused, 19, "19 imports must be reused");
    assert_eq!(edit_up.stats.import_sites_considered, 20);
    assert_eq!(edit_up.stats.import_sites_validated, 20);
    assert_eq!(edit_up.stats.import_sites_reused, 19);
}

#[test]
fn body_only_edit_zero_import_resolutions() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("pkg");
    fs::create_dir_all(&root).unwrap();

    fs::write(root.join(".telos"), "export A\nexport B\n").unwrap();
    let file_a = root.join("a.telos");
    let file_b = root.join("b.telos");

    fs::write(&file_b, "class B { foo() -> Int { 1 } }\nexport B\n").unwrap();
    fs::write(&file_a, "import .b as B\nclass A { bar() -> Int { 2 } }\nexport A\n").unwrap();

    let mut session = WorkspaceModuleSession::new();
    session
        .set_overlay(location(&root.join(".telos")), Arc::from("export A\nexport B\n"), SourceRevision(1))
        .unwrap();
    session
        .set_overlay(location(&file_b), Arc::from("class B { foo() -> Int { 1 } }\nexport B\n"), SourceRevision(1))
        .unwrap();
    session
        .set_overlay(
            location(&file_a),
            Arc::from("import .b as B\nclass A { bar() -> Int { 2 } }\nexport A\n"),
            SourceRevision(1),
        )
        .unwrap();

    // Body-only edit in b.telos
    let up_b = session
        .set_overlay(location(&file_b), Arc::from("class B { foo() -> Int { 2 } }\nexport B\n"), SourceRevision(2))
        .unwrap();

    // EXACT ACCEPTANCE CRITERIA:
    // "Body-only edit across multi-module session produces imports_resolved == 0"
    assert_eq!(up_b.stats.imports_resolved, 0, "body-only edit must resolve 0 imports");
    assert_eq!(up_b.stats.import_resolutions_recomputed, 0);
    assert_eq!(up_b.stats.import_sites_retained, 1);
    assert!(up_b.stats.import_sites_reused >= 1, "import sites must be reused");

    // Body-only edit in a.telos
    let up_a = session
        .set_overlay(
            location(&file_a),
            Arc::from("import .b as B\nclass A { bar() -> Int { 3 } }\nexport A\n"),
            SourceRevision(2),
        )
        .unwrap();

    assert_eq!(up_a.stats.interfaces_built, 1);
    assert!(Arc::ptr_eq(&up_b.interfaces, &up_a.interfaces));
    assert!(Arc::ptr_eq(&up_b.linked, &up_a.linked));
    assert!(Arc::ptr_eq(&up_b.import_products, &up_a.import_products));
    assert!(Arc::ptr_eq(&up_b.reverse_importers, &up_a.reverse_importers));
    assert!(Arc::ptr_eq(&up_b.sites_by_importer, &up_a.sites_by_importer));
    assert!(Arc::ptr_eq(&up_b.reverse_site_importers, &up_a.reverse_site_importers));
    assert_eq!(up_a.topology.generation.0, up_b.topology.generation.0 + 1);
    assert_eq!(up_a.stats.import_product_root_full_clones, 0);
    assert_eq!(up_a.stats.import_product_root_materializations, 0);
    assert_eq!(up_a.stats.linked_components_recomputed, 0);
    assert!(!up_a.module_graph_changed);
    assert_eq!(up_a.stats.imports_resolved, 0, "body-only edit must resolve 0 imports");
    assert_eq!(up_a.stats.import_resolutions_recomputed, 0);
    assert!(up_a.stats.import_sites_reused >= 1, "import sites must be reused");

    // Keep both old readers alive through a shifted import, a missing target
    // and recovery. Compare each published revision with independent discovery.
    let original = "import .b as B\nclass A { bar() -> Int { 3 } }\nexport A\n";
    let longer = original.replace("{ 3 }", "{ 300 }");
    let shifted = format!("\n{original}");
    let missing = shifted.replace(".b as B", ".absent as B");
    for (ordinal, text) in [longer.as_str(), &shifted, &missing, original].into_iter().enumerate() {
        let revision = SourceRevision(3 + ordinal as u64);
        let actual = session.set_overlay(location(&file_a), Arc::from(text), revision).unwrap();
        if ordinal == 0 {
            assert!(Arc::ptr_eq(&up_a.linked, &actual.linked));
            assert!(Arc::ptr_eq(&up_a.import_products, &actual.import_products));
            assert_eq!(actual.stats.linked_components_recomputed, 0);
        }
        let mut fresh = WorkspaceModuleSession::new();
        fresh
            .set_overlay(location(&root.join(".telos")), Arc::from("export A\nexport B\n"), SourceRevision(1))
            .unwrap();
        fresh
            .set_overlay(location(&file_b), Arc::from("class B { foo() -> Int { 2 } }\nexport B\n"), SourceRevision(2))
            .unwrap();
        let expected = fresh.set_overlay(location(&file_a), Arc::from(text), revision).unwrap();
        assert_eq!(actual.interfaces, expected.interfaces);
        assert_eq!(actual.import_products, expected.import_products);
        assert_eq!(actual.reverse_importers, expected.reverse_importers);
        assert_eq!(actual.sites_by_importer, expected.sites_by_importer);
        assert_eq!(actual.reverse_site_importers, expected.reverse_site_importers);
        assert_eq!(actual.diagnostics, expected.diagnostics);
        assert_eq!(actual.blocked_modules, expected.blocked_modules);
        assert_eq!(actual.linked.modules, expected.linked.modules);
        assert_eq!(actual.linked.initialization_order, expected.linked.initialization_order);
        assert_eq!(actual.topology.generation.0, up_a.topology.generation.0 + ordinal as u64 + 1);
        assert_eq!(up_b.import_products.len(), 1);
        assert!(up_a.import_products.values().all(|site| site.target.is_ok()));
    }
}

#[test]
fn export_only_edit_zero_import_resolutions() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("pkg");
    fs::create_dir_all(&root).unwrap();

    fs::write(root.join(".telos"), "export A\nexport B\n").unwrap();
    let file_a = root.join("a.telos");
    let file_b = root.join("b.telos");

    fs::write(&file_b, "class B1 {}\nexport B1\n").unwrap();
    fs::write(&file_a, "import .b as B\nclass A {}\nexport A\n").unwrap();

    let mut session = WorkspaceModuleSession::new();
    session
        .set_overlay(location(&root.join(".telos")), Arc::from("export A\nexport B\n"), SourceRevision(1))
        .unwrap();
    session
        .set_overlay(location(&file_b), Arc::from("class B1 {}\nexport B1\n"), SourceRevision(1))
        .unwrap();
    session
        .set_overlay(location(&file_a), Arc::from("import .b as B\nclass A {}\nexport A\n"), SourceRevision(1))
        .unwrap();

    // Export-only edit in b.telos: adding a new export class B2
    let up = session
        .set_overlay(
            location(&file_b),
            Arc::from("class B1 {}\nclass B2 {}\nexport B1\nexport B2\n"),
            SourceRevision(2),
        )
        .unwrap();

    // EXACT ACCEPTANCE CRITERIA:
    // "Export-only edit across multi-module session produces imports_resolved == 0 for all dependent modules"
    assert_eq!(
        up.stats.imports_resolved, 0,
        "export-only edit must not re-resolve unchanged imports in dependents"
    );
    assert!(up.stats.import_sites_reused >= 1, "import sites must be reused");
}

#[test]
fn negative_resolution_survives_unrelated_and_invalidates_on_candidate() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("pkg");
    fs::create_dir_all(&root).unwrap();

    fs::write(root.join(".telos"), "export A\nexport B\nexport C\n").unwrap();
    let file_a = root.join("a.telos");
    let file_b = root.join("b.telos");
    let file_c = root.join("c.telos");

    // a imports missing .c
    fs::write(&file_a, "import .c as C\nclass A {}\nexport A\n").unwrap();

    let mut session = WorkspaceModuleSession::new();
    session
        .set_overlay(location(&root.join(".telos")), Arc::from("export A\nexport B\nexport C\n"), SourceRevision(1))
        .unwrap();

    let init_up = session
        .set_overlay(location(&file_a), Arc::from("import .c as C\nclass A {}\nexport A\n"), SourceRevision(1))
        .unwrap();

    assert_eq!(init_up.stats.imports_resolved, 1);
    let a_mod = session.module_for_source(&location(&file_a).source_id).unwrap().clone();
    assert!(session.diagnostics().contains_key(&a_mod));

    // EVIDENCE 4:
    // Adding unrelated b.telos when import was for missing c.telos
    // Produces imports_resolved == 0, negative resolution reused.
    let unrelated_up = session
        .set_overlay(location(&file_b), Arc::from("class B {}\nexport B\n"), SourceRevision(1))
        .unwrap();

    assert_eq!(
        unrelated_up.stats.imports_resolved, 0,
        "unrelated module addition must not re-resolve absent import"
    );
    assert_eq!(unrelated_up.stats.negative_resolutions_reused, 1, "negative resolution must be reused");
    assert!(session.diagnostics().contains_key(&a_mod));

    // EVIDENCE 5:
    // Adding c.telos re-resolves the site that was waiting for c.
    let relevant_up = session
        .set_overlay(location(&file_c), Arc::from("class C {}\nexport C\n"), SourceRevision(1))
        .unwrap();

    assert_eq!(
        relevant_up.stats.imports_resolved, 1,
        "adding candidate module must re-resolve the waiting site"
    );
    let a_diags = session.diagnostics().get(&a_mod).cloned().unwrap_or_default();
    assert!(a_diags.is_empty(), "a.telos must now resolve without error: {:?}", a_diags);
}

#[test]
fn prefix_provenance_compound_imports() {
    let temp = TempDir::new().unwrap();
    let root = temp.path().join("pkg");
    let sub = root.join("sub");
    fs::create_dir_all(&sub).unwrap();

    fs::write(root.join(".telos"), "export Sub\nexport Main\n").unwrap();
    fs::write(sub.join(".telos"), "export Leaf\n").unwrap();
    fs::write(sub.join("leaf.telos"), "class Leaf {}\nexport Leaf\n").unwrap();

    let main_file = root.join("main.telos");
    fs::write(&main_file, "import .sub.leaf as Leaf\nclass Main {}\nexport Main\n").unwrap();

    let mut session = WorkspaceModuleSession::new();
    session
        .set_overlay(location(&root.join(".telos")), Arc::from("export Sub\nexport Main\n"), SourceRevision(1))
        .unwrap();
    session
        .set_overlay(location(&sub.join(".telos")), Arc::from("export Leaf\n"), SourceRevision(1))
        .unwrap();
    session
        .set_overlay(location(&sub.join("leaf.telos")), Arc::from("class Leaf {}\nexport Leaf\n"), SourceRevision(1))
        .unwrap();
    let main_up = session
        .set_overlay(
            location(&main_file),
            Arc::from("import .sub.leaf as Leaf\nclass Main {}\nexport Main\n"),
            SourceRevision(1),
        )
        .unwrap();

    assert_eq!(main_up.stats.imports_resolved, 1);
    let main_mod = session.module_for_source(&location(&main_file).source_id).unwrap().clone();
    let site = ImportSiteId::new(main_mod.clone(), telos_modules::identity::ImportSiteLocalId::new(0));

    let product = session.import_product(&site).expect("import product exists for site 0");
    assert!(product.target.is_ok());

    assert!(!product.prefixes.is_empty(), "compound import must record prefixes");
    let prefix_names: Vec<_> = product.prefixes.iter().map(|p| p.prefix.as_str()).collect();
    assert!(prefix_names.contains(&".sub"), "prefixes must include '.sub': {:?}", prefix_names);

    let mut delta = telos_modules::topology::TopologyDelta::default();
    assert!(!delta.resolution_product_may_have_changed(product));

    let sub_pkg_mod = product.prefixes.iter().find(|p| p.prefix == ".sub").unwrap().module.clone();
    delta.removed_modules.insert(sub_pkg_mod);
    assert!(
        delta.resolution_product_may_have_changed(product),
        "removal of intermediate prefix module must invalidate product"
    );
}
