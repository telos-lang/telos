//! Retained package documentation: embedding, retention filtering, optional
//! and source-free loading, and presentation-only authority (`DOCS003.C4`).

use std::path::Path;
use std::sync::Arc;
use telos_compiler_artifact::container::{TeloscContainerBuilder, TeloscContainerView};
use telos_compiler_artifact::digest::ArtifactDigest;
use telos_compiler_artifact::header::TeloscCapabilities;
use telos_compiler_artifact::limits::ValidationLimits;
use telos_compiler_artifact::module_world_v8::ModuleWorldV8;
use telos_compiler_artifact::presentation::{DocumentationRetentionV1, PortableApiEntityRefV1, PortableDocDirectiveV1, PortableDocumentationOwnerV1};
use telos_compiler_artifact::section::SectionKind;
use telos_core::modules::canonical_artifact::{
    LoadedUniverseArtifact, build_full_universe_telosc, load_universe_telosc, load_universe_telosc_from_bytes, write_full_universe_telosc,
};
use telos_core::modules::canonical_universe::canonical_universe_program;
use telos_core::modules::{
    ArtifactPresentationPolicy, PackageBuildOptions, build_full_package_telosc_with_options, load_artifact_presentation, load_package_telosc_from_bytes,
};
use telos_semantic::documentation::{DocumentationOwnerId, ResolvedDocDirective};
use telos_type_meta::fingerprint::Fingerprint128;
use telos_type_meta::identity::{StableDeclarationRef, StableModuleRef, StableProjectRef};

fn full_universe(limits: &ValidationLimits, scratch: &Path) -> Arc<LoadedUniverseArtifact> {
    let path = std::env::var_os("TELOS_TEST_FULL_TELOSC_PATH")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| scratch.join("universe.telosc"));
    if path.is_file() {
        return load_universe_telosc(&path, limits).expect("load reusable full Universe artifact");
    }
    let program = canonical_universe_program().expect("canonical universe program");
    let built = build_full_universe_telosc(program, limits).expect("build full Universe artifact");
    write_full_universe_telosc(&path, &built).expect("write reusable full Universe artifact");
    load_universe_telosc_from_bytes(&built.bytes, limits).expect("load full Universe artifact")
}

fn write_documented_package(root: &Path) -> std::path::PathBuf {
    let directory = root.join("docs");
    std::fs::create_dir_all(directory.join("src")).expect("create package source root");
    std::fs::write(
        directory.join("Archon.toml"),
        "[package]\nname = \"docs\"\nnamespace = \"docs\"\nversion = \"0.1.0\"\n[lib]\n[[bin]]\nname = \"docs\"\nentry = \"docs.main\"\n\n[dependencies]\n",
    )
    .expect("write manifest");
    let files = [
        (".telos", "expose .counter\nexpose .hidden\nexpose .main\n"),
        (
            "counter.telos",
            "//! Counting helpers.\n\n\
             /// A counter that starts at a fixed value.\n\
             ///\n\
             /// Use it to count things.\n\
             class Counter {\n  mut _n: Int\n\n  \
               /// Creates a counter.\n  ///\n  /// @param n The initial count.\n  \n  init Self.call(_ n: Int) {\n    _n = n\n  }\n\n  \
               /// Reads the count.\n  ///\n  /// @returns The current count.\n  value -> Int { _n }\n}\n\nexport Counter\n",
        ),
        (
            "hidden.telos",
            "/// Not exported from its module.\nclass Hidden {\n  /// Always zero.\n  zero -> Int { 0 }\n}\n",
        ),
        ("main.telos", "System.print(\"docs loaded\")\n"),
    ];
    for (name, text) in files {
        std::fs::write(directory.join("src").join(name), text).expect("write package source");
    }
    directory
}

fn section_payloads(bytes: &[u8], limits: &ValidationLimits) -> Vec<(SectionKind, Vec<u8>)> {
    let view = TeloscContainerView::parse(bytes, limits).expect("parse artifact");
    view.directory()
        .iter()
        .filter(|entry| entry.kind != SectionKind::Presentation)
        .map(|entry| (entry.kind, view.get_section(entry.kind).expect("section payload").to_vec()))
        .collect()
}

#[test]
fn retained_documentation_loads_source_free_and_never_affects_other_sections() {
    let limits = ValidationLimits::default();
    let scratch = tempfile::tempdir().expect("scratch directory");
    let universe = full_universe(&limits, scratch.path());
    let root = scratch.path().join("packages");
    let package = write_documented_package(&root);

    let build = |documentation| {
        build_full_package_telosc_with_options(&package, &universe, &[], &limits, &PackageBuildOptions { documentation })
            .unwrap_or_else(|error| panic!("build with {documentation:?} documentation: {error}"))
            .bytes
    };
    let none = build(DocumentationRetentionV1::None);
    let all = build(DocumentationRetentionV1::All);
    let public = build(DocumentationRetentionV1::Public);

    // Retention None writes no section and no capability.
    let none_view = TeloscContainerView::parse(&none, &limits).unwrap();
    assert!(!none_view.header().capabilities.contains(TeloscCapabilities::PRESENTATION));
    assert!(none_view.get_section(SectionKind::Presentation).is_none());
    let all_view = TeloscContainerView::parse(&all, &limits).unwrap();
    assert!(all_view.header().capabilities.contains(TeloscCapabilities::PRESENTATION));
    assert_eq!(all_view.directory().len(), none_view.directory().len() + 1);

    // TLD-I1: every other section, including executable bytecode, and every
    // semantic digest are bitwise identical regardless of retention.
    assert_eq!(section_payloads(&none, &limits), section_payloads(&all, &limits));
    assert_eq!(section_payloads(&none, &limits), section_payloads(&public, &limits));
    {
        let (a, b) = (none_view.header(), all_view.header());
        assert_eq!(a.interface_digest, b.interface_digest);
        assert_eq!(a.semantic_digest, b.semantic_digest);
        assert_eq!(a.query_digest, b.query_digest);
        assert_eq!(a.metadata_digest, b.metadata_digest);
        assert_eq!(a.package_identity, b.package_identity);
    }

    // TLD-I8: documentation comes back with no package source on disk.
    std::fs::remove_dir_all(&root).expect("remove package source");

    assert!(
        load_artifact_presentation(&none, ArtifactPresentationPolicy::Documentation, &limits)
            .unwrap()
            .is_none()
    );
    assert!(load_artifact_presentation(&all, ArtifactPresentationPolicy::Ignore, &limits).unwrap().is_none());

    let all_section = load_artifact_presentation(&all, ArtifactPresentationPolicy::Documentation, &limits)
        .unwrap()
        .expect("All retention carries a section");
    let public_section = load_artifact_presentation(&public, ArtifactPresentationPolicy::Documentation, &limits)
        .unwrap()
        .expect("Public retention carries a section");
    assert_eq!(all_section.retention, DocumentationRetentionV1::All);
    assert_eq!(public_section.retention, DocumentationRetentionV1::Public);
    assert!(all_section.type_graph.is_some(), "retained signatures must carry their source-free type graph");
    assert!(
        all_section
            .type_roots
            .iter()
            .any(|root| matches!(root.role, telos_compiler_artifact::presentation::SignatureRootRoleV1::ParameterDeclared)),
        "callable parameter roots must survive artifact loading"
    );
    let parameter = all_section
        .parameters
        .iter()
        .find(|parameter| parameter.local_name == "n")
        .expect("source-free constructor parameter");
    assert_eq!(parameter.external_label, None);
    assert!(all_section.type_facts.iter().any(|fact| fact.owner == parameter.owner
        && fact.ordinal == parameter.ordinal
        && matches!(fact.role, telos_compiler_artifact::presentation::SignatureRootRoleV1::ParameterDeclared)
        && matches!(
            fact.knowledge,
            telos_compiler_artifact::presentation::SignatureFactKnowledgeV1::Declared {
                state: telos_compiler_artifact::presentation::SignatureTypeStateV1::Canonical,
                basis: telos_compiler_artifact::presentation::SignatureDeclaredBasisV1::SourceAnnotation,
            }
        )));

    // Admission is checked against the artifact's module world, including
    // external projects, even when the package source is no longer present.
    let view = TeloscContainerView::parse(&all, &limits).unwrap();
    let mut module_world = ModuleWorldV8::decode(view.require_section(SectionKind::ModuleWorld).unwrap(), &limits).unwrap();
    let legacy_payload = module_world.module_world.encode().unwrap();
    let world = &mut module_world.module_world.module_world;
    let dependency = StableProjectRef::Package {
        package: "documentation-dependency".into(),
        version: "1.0.0".into(),
        artifact_fingerprint: Fingerprint128::ZERO,
    };
    let mut targeted = all_section.clone();
    let reference_index = targeted
        .signatures
        .iter()
        .flat_map(|signature| signature.elements.iter())
        .find_map(|element| match element {
            telos_compiler_artifact::presentation::PortableApiSignatureElementV1::Atom { reference: Some(index), .. } => Some(*index),
            _ => None,
        })
        .expect("signature reference");
    targeted.references[reference_index as usize].target = PortableApiEntityRefV1::Declaration(StableDeclarationRef {
        module: StableModuleRef {
            project: dependency.clone(),
            path: Box::new(["dependency".into()]),
        },
        path: Box::new(["Element".into()]),
    });
    let presentation = targeted.encode().unwrap();
    let rebuild = |module_world: &[u8]| {
        let mut header = view.header().clone();
        header.artifact_digest = ArtifactDigest::ZERO;
        let mut builder = TeloscContainerBuilder::new(header);
        for entry in view.directory() {
            let payload = match entry.kind {
                SectionKind::Presentation => presentation.clone(),
                SectionKind::ModuleWorld => module_world.to_vec(),
                _ => view.get_section(entry.kind).unwrap().to_vec(),
            };
            builder.add_section(entry.kind, entry.schema_version, entry.flags, payload);
        }
        builder.build().unwrap()
    };
    let schema_mismatch = rebuild(&legacy_payload);
    assert!(
        load_artifact_presentation(&schema_mismatch, ArtifactPresentationPolicy::Documentation, &limits).is_err(),
        "documentation loading rejects a module-world payload whose schema differs from its section directory"
    );
    let unlisted = rebuild(view.require_section(SectionKind::ModuleWorld).unwrap());
    assert!(load_artifact_presentation(&unlisted, ArtifactPresentationPolicy::Documentation, &limits).is_err());
    assert!(
        load_artifact_presentation(&unlisted, ArtifactPresentationPolicy::Ignore, &limits)
            .unwrap()
            .is_none()
    );
    world.external_projects.push(dependency);
    world.external_projects.sort_unstable();
    world.refresh_portable_topology_fingerprint().unwrap();
    let admitted = rebuild(&module_world.encode().unwrap());
    load_artifact_presentation(&admitted, ArtifactPresentationPolicy::Documentation, &limits).expect("admitted dependency target");

    let summary_of = |section: &telos_compiler_artifact::presentation::PresentationSectionV1, pick: &dyn Fn(&PortableDocumentationOwnerV1) -> bool| {
        section
            .records
            .iter()
            .find(|record| pick(&record.owner))
            .and_then(|record| record.summary.clone())
    };
    let is_declaration = |name: &'static str| move |owner: &PortableDocumentationOwnerV1| matches!(owner, PortableDocumentationOwnerV1::Declaration(d) if d.path[..] == [name.into()]);
    assert_eq!(
        summary_of(&all_section, &is_declaration("Counter")).as_deref(),
        Some("A counter that starts at a fixed value.")
    );
    assert_eq!(
        summary_of(&all_section, &is_declaration("Hidden")).as_deref(),
        Some("Not exported from its module.")
    );
    assert_eq!(
        summary_of(&public_section, &is_declaration("Counter")).as_deref(),
        Some("A counter that starts at a fixed value.")
    );
    assert!(
        summary_of(&public_section, &is_declaration("Hidden")).is_none(),
        "Public retention must drop unexported declarations"
    );
    assert_eq!(
        summary_of(
            &public_section,
            &|owner| matches!(owner, PortableDocumentationOwnerV1::Module(m) if m.path[..] == ["counter".into()])
        )
        .as_deref(),
        Some("Counting helpers.")
    );
    assert!(all_section.records.len() > public_section.records.len());
    assert!(public_section.coverage.documented_symbols <= public_section.coverage.total_symbols);
    assert_eq!(all_section.coverage.documented_symbols as usize, all_section.records.len());
    // The API surface reads the same documentation as the records, not an empty package index.
    let counter_symbol = all_section
        .symbols
        .iter()
        .find(|symbol| symbol.name.as_ref() == "Counter")
        .expect("Counter symbol");
    assert!(counter_symbol.documented);
    assert_eq!(counter_symbol.summary.as_deref(), Some("A counter that starts at a fixed value."));

    let constructor_params = all_section
        .records
        .iter()
        .filter(|record| matches!(record.owner, PortableDocumentationOwnerV1::Callable(_)))
        .flat_map(|record| record.directives.iter())
        .filter_map(|directive| match directive {
            PortableDocDirectiveV1::Param { authored_name, description } => Some((authored_name.to_string(), description.to_string())),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(constructor_params, vec![("n".to_owned(), "The initial count.".to_owned())]);

    // Resolution back to canonical owners, from the loaded package alone.
    let loaded = load_package_telosc_from_bytes(&all, &universe, &[], &limits).expect("load package");
    assert!(loaded.documentation(&all, ArtifactPresentationPolicy::Ignore, &limits).unwrap().is_none());
    let index = loaded
        .documentation(&all, ArtifactPresentationPolicy::Documentation, &limits)
        .expect("resolve documentation")
        .expect("documentation index");
    assert_eq!(index.len(), all_section.records.len());
    let (counter_owner, counter) = index
        .iter()
        .find(|(owner, _)| matches!(owner, DocumentationOwnerId::Declaration(d) if d.name.as_ref() == "Counter"))
        .expect("Counter record");
    assert_eq!(counter.summary.as_deref(), Some("A counter that starts at a fixed value."));
    assert!(counter.body_markdown.contains("Use it to count things."));
    let returns_value = index.iter().any(|(owner, record)| {
        matches!(owner, DocumentationOwnerId::Callable(_))
            && record
                .directives
                .iter()
                .any(|d| matches!(d, ResolvedDocDirective::Returns(r) if r.description.as_ref() == "The current count."))
    });
    assert!(returns_value, "`value` keeps its @returns directive");
    let counter_module = telos_semantic::artifact::documentation::owner_module(counter_owner).expect("Counter has a module");
    assert!(index.for_module(&counter_module).count() >= 2, "module index covers artifact-origin records");

    // TLD-I6: a corrupt presentation payload is invisible unless asked for.
    let view = TeloscContainerView::parse(&all, &limits).unwrap();
    let mut header = view.header().clone();
    header.artifact_digest = ArtifactDigest::ZERO;
    let mut builder = TeloscContainerBuilder::new(header);
    for entry in view.directory() {
        let payload = if entry.kind == SectionKind::Presentation {
            vec![0xff; 16]
        } else {
            view.get_section(entry.kind).unwrap().to_vec()
        };
        builder.add_section(entry.kind, entry.schema_version, entry.flags, payload);
    }
    let corrupt = builder.build().expect("rebuild with corrupt presentation");
    assert!(
        load_artifact_presentation(&corrupt, ArtifactPresentationPolicy::Ignore, &limits)
            .unwrap()
            .is_none()
    );
    assert!(load_artifact_presentation(&corrupt, ArtifactPresentationPolicy::Documentation, &limits).is_err());
    load_package_telosc_from_bytes(&corrupt, &universe, &[], &limits).expect("package loading never decodes PRESENTATION");
}
