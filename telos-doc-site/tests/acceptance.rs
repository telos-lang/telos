//! Acceptance matrix of the site contract (`site-generation.md` §13).
//!
//! Every test names the invariant it pins. All inputs are synthetic
//! `PresentationSectionV1` values, so the suite runs in milliseconds and needs no
//! compiled Universe.

use std::collections::{BTreeMap, BTreeSet};
use telos_compiler_artifact::presentation::{
    DocumentationCoverageV1 as Coverage, DocumentationRetentionV1, PortableApiDeclarationShapeV1, PortableApiEntityRefV1, PortableApiGroupRoleV1,
    PortableApiMember, PortableApiMemberFlagsV1, PortableApiMemberKindV1, PortableApiReferenceKindV1, PortableApiReferenceV1, PortableApiRelationship,
    PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureElementV1, PortableApiSuperclassOriginV1, PortableApiSymbol, PortableApiSymbolKind,
    PortableApiTokenRoleV1, PortableApiVisibility, PortableDocDirectiveV1, PortableDocExampleModeV1, PortableDocExampleV1, PortableDocMemberSideV1,
    PortableDocReferenceV1, PortableDocumentationOwnerV1, PortableDocumentationRecordV1, PresentationSectionV1,
};
use telos_doc_site::{CompilerDiagnostic, PackageLabel, SiteError, SiteFiles, SiteInput, SiteLimits, SitePath, generate};
use telos_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableFieldRef, StableModuleRef, StableProjectRef, StableVariantRef,
};

fn module(parts: &[&str]) -> StableModuleRef {
    StableModuleRef {
        project: StableProjectRef::Builtin {
            namespace: "test".into(),
            version: "0".into(),
        },
        path: parts.iter().map(|part| Box::<str>::from(*part)).collect(),
    }
}

fn declaration(module_path: &[&str], path: &[&str]) -> StableDeclarationRef {
    StableDeclarationRef {
        module: module(module_path),
        path: path.iter().map(|part| Box::<str>::from(*part)).collect(),
    }
}

fn callable(decl: &StableDeclarationRef, side: StableDispatchSide, selector: &str) -> PortableDocumentationOwnerV1 {
    PortableDocumentationOwnerV1::Callable(StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(decl.clone()),
        side,
        selector: selector.into(),
    })
}

fn api_declaration(module_path: &[&str], path: &[&str]) -> PortableApiEntityRefV1 {
    PortableApiEntityRefV1::Declaration(declaration(module_path, path))
}

fn api_callable(decl: &StableDeclarationRef, side: StableDispatchSide, selector: &str) -> PortableApiEntityRefV1 {
    PortableApiEntityRefV1::Callable(StableCallableRef {
        owner: StableCallableOwnerRef::Declaration(decl.clone()),
        side,
        selector: selector.into(),
    })
}

fn api_metaclass(decl: StableDeclarationRef) -> PortableApiEntityRefV1 {
    PortableApiEntityRefV1::Metaclass(decl)
}

fn api_reference(entity: PortableApiEntityRefV1, display_name: &str, qualified_name: &str, kind: PortableApiReferenceKindV1) -> PortableApiReferenceV1 {
    PortableApiReferenceV1 {
        target: entity,
        display_name: display_name.into(),
        qualified_name: qualified_name.into(),
        kind,
    }
}

fn api_section(
    coverage: Coverage,
    mut symbols: Vec<PortableApiSymbol>,
    signatures: Vec<PortableApiSignature>,
    mut relationships: Vec<PortableApiRelationship>,
    records: Vec<PortableDocumentationRecordV1>,
) -> PresentationSectionV1 {
    let classes = symbols
        .iter()
        .filter(|symbol| symbol.kind == PortableApiSymbolKind::Class)
        .cloned()
        .collect::<Vec<_>>();
    let runtime_class = api_declaration(&["runtime"], &["Class"]);
    let runtime_meta = api_declaration(&["runtime"], &["Metaclass"]);
    let mut metaclass_for = BTreeMap::new();
    for class in &classes {
        let PortableApiEntityRefV1::Declaration(declaration) = &class.entity else {
            continue;
        };
        let metaclass = api_metaclass(declaration.clone());
        metaclass_for.insert(class.entity.clone(), metaclass.clone());
        symbols.push(PortableApiSymbol {
            entity: metaclass,
            id: format!("{}.class", class.id).into(),
            module: class.module.clone(),
            name: format!("{} class", class.name).into(),
            kind: PortableApiSymbolKind::Metaclass,
            visibility: class.visibility,
            documented: false,
            signature_id: None,
            summary: None,
            body_markdown: None,
            shape: PortableApiDeclarationShapeV1::Metaclass {
                instance_class: 0,
                effective_superclass: 0,
            },
            members: Box::new([]),
        });
    }
    for class in &classes {
        let Some(metaclass) = metaclass_for.get(&class.entity).cloned() else {
            continue;
        };
        relationships.push(PortableApiRelationship {
            source: class.id.clone(),
            target: format!("{}.class", class.id).into(),
            kind: PortableApiRelationshipKind::MetaclassOf,
            source_entity: class.entity.clone(),
            target_entity: metaclass.clone(),
        });
        let parent_class = relationships
            .iter()
            .find(|edge| edge.kind == PortableApiRelationshipKind::Inherits && edge.source_entity == class.entity)
            .map(|edge| edge.target_entity.clone());
        let parent_meta = parent_class
            .as_ref()
            .and_then(|parent| metaclass_for.get(parent))
            .cloned()
            .unwrap_or_else(|| runtime_class.clone());
        let parent_route = parent_class
            .as_ref()
            .and_then(|parent| classes.iter().find(|candidate| &candidate.entity == parent))
            .map(|parent| format!("{}.class", parent.id))
            .unwrap_or_else(|| "runtime.Class".into());
        relationships.push(PortableApiRelationship {
            source: format!("{}.class", class.id).into(),
            target: parent_route.into(),
            kind: PortableApiRelationshipKind::Inherits,
            source_entity: metaclass.clone(),
            target_entity: parent_meta.clone(),
        });
        relationships.push(PortableApiRelationship {
            source: format!("{}.class", class.id).into(),
            target: "runtime.Metaclass".into(),
            kind: PortableApiRelationshipKind::InstanceOf,
            source_entity: metaclass,
            target_entity: runtime_meta.clone(),
        });
    }
    let mut references = BTreeMap::<PortableApiEntityRefV1, PortableApiReferenceV1>::new();
    let mut insert = |entity: PortableApiEntityRefV1, display: String, qualified: String, kind: PortableApiReferenceKindV1| {
        references
            .entry(entity.clone())
            .or_insert_with(|| api_reference(entity, &display, &qualified, kind));
    };
    for symbol in &symbols {
        let kind = match symbol.kind {
            PortableApiSymbolKind::Module => PortableApiReferenceKindV1::Module,
            PortableApiSymbolKind::Metaclass => PortableApiReferenceKindV1::Declaration,
            PortableApiSymbolKind::Class
            | PortableApiSymbolKind::Trait
            | PortableApiSymbolKind::Data
            | PortableApiSymbolKind::TypeAlias
            | PortableApiSymbolKind::Constant
            | PortableApiSymbolKind::Function => PortableApiReferenceKindV1::Declaration,
        };
        insert(symbol.entity.clone(), symbol.name.to_string(), symbol.id.to_string(), kind);
        for member in symbol.members.iter() {
            insert(
                member.entity.clone(),
                member.name.to_string(),
                format!("{}#{}", symbol.id, member.name),
                PortableApiReferenceKindV1::Member,
            );
        }
    }
    for relationship in &relationships {
        for entity in [&relationship.source_entity, &relationship.target_entity] {
            let (display, qualified, kind) = match entity {
                PortableApiEntityRefV1::Metaclass(declaration) => (
                    declaration.path.last().map_or("Metaclass".to_owned(), |part| format!("{} class", part)),
                    format!("{:?}", declaration),
                    PortableApiReferenceKindV1::Declaration,
                ),
                PortableApiEntityRefV1::Declaration(declaration) => (
                    declaration.path.last().map_or(String::new(), ToString::to_string),
                    format!("{:?}", declaration),
                    PortableApiReferenceKindV1::Declaration,
                ),
                _ => ("entity".to_owned(), format!("{entity:?}"), PortableApiReferenceKindV1::Member),
            };
            insert(entity.clone(), display, qualified, kind);
        }
    }
    let references = references.into_values().collect::<Vec<_>>();
    let mut section = PresentationSectionV1::with_api_surface(DocumentationRetentionV1::All, coverage, symbols, signatures, relationships, records)
        .with_references(references);
    reindex_shapes(&mut section);
    section
}

fn reindex_shapes(section: &mut PresentationSectionV1) {
    let reference_index = section
        .references
        .iter()
        .enumerate()
        .map(|(index, reference)| (reference.target.clone(), index as u32))
        .collect::<BTreeMap<_, _>>();
    for symbol in &mut section.symbols {
        match symbol.kind {
            PortableApiSymbolKind::Class => {
                let metaclass_entity = section
                    .relationships
                    .iter()
                    .find(|edge| edge.kind == PortableApiRelationshipKind::MetaclassOf && edge.source_entity == symbol.entity)
                    .map(|edge| edge.target_entity.clone());
                let metaclass = metaclass_entity
                    .as_ref()
                    .and_then(|entity| reference_index.get(entity))
                    .copied()
                    .unwrap_or_default();
                let superclass = section
                    .relationships
                    .iter()
                    .find(|edge| edge.kind == PortableApiRelationshipKind::Inherits && edge.source_entity == symbol.entity)
                    .and_then(|edge| reference_index.get(&edge.target_entity))
                    .copied();
                symbol.shape = PortableApiDeclarationShapeV1::Class {
                    effective_superclass: superclass,
                    superclass_origin: if superclass.is_some() {
                        PortableApiSuperclassOriginV1::Explicit
                    } else {
                        PortableApiSuperclassOriginV1::Root
                    },
                    metaclass,
                };
            }
            PortableApiSymbolKind::Metaclass => {
                let instance_class = section
                    .relationships
                    .iter()
                    .find(|edge| edge.kind == PortableApiRelationshipKind::MetaclassOf && edge.target_entity == symbol.entity)
                    .and_then(|edge| reference_index.get(&edge.source_entity))
                    .copied()
                    .unwrap_or_default();
                let effective_superclass = section
                    .relationships
                    .iter()
                    .find(|edge| edge.kind == PortableApiRelationshipKind::Inherits && edge.source_entity == symbol.entity)
                    .and_then(|edge| reference_index.get(&edge.target_entity))
                    .copied()
                    .unwrap_or_default();
                symbol.shape = PortableApiDeclarationShapeV1::Metaclass {
                    instance_class,
                    effective_superclass,
                };
            }
            PortableApiSymbolKind::Trait => symbol.shape = PortableApiDeclarationShapeV1::Trait { refines: Box::new([]) },
            PortableApiSymbolKind::Data => {
                symbol.shape = if symbol.members.iter().any(|member| member.kind == PortableApiMemberKindV1::Variant) {
                    PortableApiDeclarationShapeV1::DataSum
                } else {
                    PortableApiDeclarationShapeV1::DataProduct
                }
            }
            PortableApiSymbolKind::TypeAlias => symbol.shape = PortableApiDeclarationShapeV1::TypeAlias,
            PortableApiSymbolKind::Constant => symbol.shape = PortableApiDeclarationShapeV1::Constant,
            PortableApiSymbolKind::Function => symbol.shape = PortableApiDeclarationShapeV1::Function,
            PortableApiSymbolKind::Module => symbol.shape = PortableApiDeclarationShapeV1::Module,
        }
    }
}

fn record(owner: PortableDocumentationOwnerV1, summary: Option<&str>, body: &str) -> PortableDocumentationRecordV1 {
    PortableDocumentationRecordV1 {
        owner,
        summary: summary.map(Into::into),
        body_markdown: body.into(),
        directives: Box::new([]),
        references: Box::new([]),
        examples: Box::new([]),
        source_relative_path: None,
    }
}

/// The `DOCUMENTED_COUNTER` shape of the CLI tests, plus a second module and an operator.
fn counter_records() -> Vec<PortableDocumentationRecordV1> {
    let counter = declaration(&["counter"], &["Counter"]);
    let mut value = record(
        callable(&counter, StableDispatchSide::Instance, "value"),
        Some("Reads the count."),
        "Reads the count.\n\nSee [`Counter`] and [`Counter::call(_)`].",
    );
    value.directives = Box::new([PortableDocDirectiveV1::Returns {
        description: "The current count.".into(),
    }]);
    let mut call = record(
        callable(&counter, StableDispatchSide::Class, "call(_)"),
        Some("Creates a counter."),
        "Creates a counter.",
    );
    call.directives = Box::new([
        PortableDocDirectiveV1::Param {
            authored_name: "n".into(),
            description: "The initial count.".into(),
        },
        PortableDocDirectiveV1::See {
            targets: Box::new([PortableDocReferenceV1::Member {
                owner: Some("Counter".into()),
                side: PortableDocMemberSideV1::Instance,
                selector: "value".into(),
            }]),
        },
    ]);
    call.examples = Box::new([PortableDocExampleV1 {
        language: "telos".into(),
        mode: Some(PortableDocExampleModeV1::NoRun),
        source: "let c = Counter(1)\n".into(),
    }]);
    vec![
        record(
            PortableDocumentationOwnerV1::Module(module(&["counter"])),
            Some("Counting helpers."),
            "Counting helpers.",
        ),
        record(
            PortableDocumentationOwnerV1::Declaration(counter.clone()),
            Some("A counter that starts at a fixed value."),
            "A counter that starts at a fixed value.\n\nCounts *up* from `start`; see [`Counter#value`].",
        ),
        value,
        call,
        record(callable(&counter, StableDispatchSide::Instance, "+"), Some("Adds."), "Adds."),
        record(
            PortableDocumentationOwnerV1::Field(StableFieldRef {
                owner: counter,
                side: StableDispatchSide::Instance,
                name: "n".into(),
            }),
            Some("The count."),
            "",
        ),
        record(
            PortableDocumentationOwnerV1::Declaration(declaration(&["util", "deep"], &["Outer", "Inner"])),
            Some("Nested."),
            "",
        ),
    ]
}

fn section(records: Vec<PortableDocumentationRecordV1>) -> PresentationSectionV1 {
    let documented = records.len() as u32;
    PresentationSectionV1::new(
        DocumentationRetentionV1::All,
        Coverage {
            documented_symbols: documented,
            total_symbols: documented + 1,
        },
        records,
    )
}

fn site(section: &PresentationSectionV1) -> SiteFiles {
    site_with(section, &[], SiteLimits::default()).expect("site")
}

fn site_with(section: &PresentationSectionV1, diagnostics: &[CompilerDiagnostic], limits: SiteLimits) -> Result<SiteFiles, SiteError> {
    generate(&SiteInput {
        package: PackageLabel {
            name: "counting".into(),
            version: "0.1.0".into(),
        },
        section,
        diagnostics,
        limits,
    })
}

fn text(files: &SiteFiles, path: &str) -> String {
    let path = SitePath::new(path, 200).unwrap();
    String::from_utf8(
        files
            .files
            .get(&path)
            .unwrap_or_else(|| panic!("no {path}; have {:?}", files.files.keys().map(SitePath::as_str).collect::<Vec<_>>()))
            .clone(),
    )
    .unwrap()
}

fn names(files: &SiteFiles) -> BTreeSet<String> {
    files.files.keys().map(|path| path.as_str().to_owned()).collect()
}

/// A small seeded shuffle; acceptance must be reproducible.
fn shuffled<T>(mut items: Vec<T>, seed: u64) -> Vec<T> {
    let mut state = seed | 1;
    for index in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        items.swap(index, (state % (index as u64 + 1)) as usize);
    }
    items
}

/// Every attribute value of `attribute` in `html`.
fn attribute_values<'a>(html: &'a str, attribute: &str) -> Vec<&'a str> {
    let needle = format!(" {attribute}=\"");
    let mut values = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find(&needle) {
        let after = &rest[start + needle.len()..];
        let end = after.find('"').expect("closed attribute");
        values.push(&after[..end]);
        rest = &after[end..];
    }
    values
}

/// Resolves `reference` against the page at `from`, as a browser would for a relative URL.
fn resolve(from: &str, reference: &str) -> (String, Option<String>) {
    let (path, fragment) = match reference.split_once('#') {
        Some((path, fragment)) => (path, Some(fragment.to_owned())),
        None => (reference, None),
    };
    if path.is_empty() {
        return (from.to_owned(), fragment);
    }
    let mut segments: Vec<&str> = from.split('/').collect();
    segments.pop();
    for part in path.split('/') {
        match part {
            ".." => {
                segments.pop().expect("link escapes the site root");
            }
            "." | "" => {}
            other => segments.push(other),
        }
    }
    (segments.join("/"), fragment)
}

/// `html` without its two fixed `<script src=…></script>` elements.
///
/// Panics on any other script element, or one with a body or a source other than the
/// two embedded assets: pages carry no inline and no authored script (`SITE-I2`, `SITE-I11`).
fn without_fixed_scripts(path: &str, html: &str) -> String {
    let mut rest = html;
    let mut out = String::new();
    while let Some(start) = rest.to_ascii_lowercase().find("<script") {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        let end = tail.find("</script>").unwrap_or_else(|| panic!("{path}: unclosed script"));
        let element = &tail[..end + "</script>".len()];
        let ok = element.starts_with("<script src=\"")
            && element.ends_with("\" defer=\"\"></script>")
            && ["nav.js", "site.js", "search-index.js", "search.js"]
                .iter()
                .any(|name| element.contains(&format!("assets/{name}\"")))
            && element.matches('<').count() == 2;
        assert!(ok, "{path}: unexpected script element {element}");
        rest = &tail[element.len()..];
    }
    out.push_str(rest);
    out
}

/// Every internal `href`/`src` resolves to a generated file, and every fragment to an `id` in it.
fn assert_links_resolve(files: &SiteFiles) {
    let ids: BTreeMap<String, BTreeSet<String>> = files
        .files
        .iter()
        .filter(|(path, _)| path.as_str().ends_with(".html"))
        .map(|(path, body)| {
            (
                path.as_str().to_owned(),
                attribute_values(std::str::from_utf8(body).unwrap(), "id")
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            )
        })
        .collect();
    for (path, body) in files.files.iter().filter(|(path, _)| path.as_str().ends_with(".html")) {
        let html = std::str::from_utf8(body).unwrap();
        for attribute in ["href", "src"] {
            for value in attribute_values(html, attribute) {
                if value.starts_with("http://") || value.starts_with("https://") || value.starts_with("mailto:") {
                    continue;
                }
                let (target, fragment) = resolve(path.as_str(), value);
                assert!(
                    files.files.contains_key(&SitePath::new(target.clone(), 400).unwrap()),
                    "{path}: {attribute}=\"{value}\" -> missing {target}"
                );
                if let Some(fragment) = fragment {
                    assert!(
                        ids[&target].contains(&fragment),
                        "{path}: {attribute}=\"{value}\" -> no id `{fragment}` in {target}"
                    );
                }
            }
        }
    }
}

#[test]
fn counter_site_has_the_documented_file_set() {
    let files = site(&section(counter_records()));
    let expected: BTreeSet<String> = [
        "index.html",
        "diagnostics.html",
        "assets/site.css",
        "assets/site.js",
        "assets/nav.js",
        "assets/search-index.js",
        "assets/search.js",
        "modules/counter.html",
        "modules/util.deep.html",
        "types/counter.Counter.html",
        "types/util.deep.Outer.Inner.html",
    ]
    .iter()
    .map(|path| (*path).to_owned())
    .collect();
    assert_eq!(names(&files), expected);
    let overview = text(&files, "index.html");
    assert!(overview.contains("counting 0.1.0"));
    assert!(overview.contains("Counting helpers."));
    assert!(overview.contains("Retention: all."));
    let declaration = text(&files, "types/counter.Counter.html");
    assert!(declaration.contains("A counter that starts at a fixed value."));
    assert!(declaration.contains("id=\"callable.instance.value\""));
    assert!(declaration.contains("id=\"callable.class.call~28_~29\""));
    assert!(declaration.contains("id=\"callable.instance.~2B\""));
    assert!(declaration.contains("language-telos"));
    assert!(declaration.contains("no_run"));
    assert!(declaration.contains("The initial count."));
    assert!(declaration.contains("The current count."));
    // Class-side callables precede instance-side callables (contract §9).
    assert!(declaration.find("Class-side callables").unwrap() < declaration.find("Instance-side callables").unwrap());
}

#[test]
fn site_i3_generation_is_deterministic_and_independent_of_record_order() {
    let reference = site(&section(counter_records()));
    for seed in 1..=20u64 {
        let other = site(&section(shuffled(counter_records(), seed)));
        assert_eq!(reference.files, other.files, "seed {seed}");
        assert_eq!(reference.diagnostics, other.diagnostics, "seed {seed}");
    }
    assert_eq!(reference.files, site(&section(counter_records())).files);
}

#[test]
fn site_i4_urls_and_anchors_depend_only_on_owner_identity() {
    let all = site(&section(counter_records()));
    let mut fewer = counter_records();
    fewer.retain(|record| !matches!(&record.owner, PortableDocumentationOwnerV1::Field(_)));
    let fewer = site(&section(fewer));
    for path in ["types/counter.Counter.html", "modules/counter.html"] {
        assert!(all.files.contains_key(&SitePath::new(path, 200).unwrap()));
        assert!(fewer.files.contains_key(&SitePath::new(path, 200).unwrap()));
    }
    let with = text(&all, "types/counter.Counter.html");
    let without = text(&fewer, "types/counter.Counter.html");
    assert!(with.contains("id=\"callable.instance.value\"") && without.contains("id=\"callable.instance.value\""));
}

#[test]
fn every_internal_link_and_anchor_resolves() {
    assert_links_resolve(&site(&section(counter_records())));
}

#[test]
fn semantic_links_resolve_within_the_site_and_degrade_otherwise() {
    let mut records = counter_records();
    records.push(record(
        PortableDocumentationOwnerV1::Declaration(declaration(&["counter"], &["Odd"])),
        Some("Odd."),
        "Refers to [`Missing`] and [`Counter#nothing`] and [`counter.Counter`].",
    ));
    let files = site(&section(records));
    let value = text(&files, "types/counter.Counter.html");
    assert!(
        value.contains("<a class=\"semantic\" href=\"../types/counter.Counter.html\"><code>Counter</code></a>"),
        "{value}"
    );
    assert!(value.contains("href=\"../types/counter.Counter.html#callable.class.call~28_~29\""), "{value}");
    assert!(value.contains("href=\"../types/counter.Counter.html#callable.instance.value\""), "{value}");
    let odd = text(&files, "types/counter.Odd.html");
    assert!(odd.contains("class=\"unresolved\""), "{odd}");
    assert!(odd.contains("href=\"../types/counter.Counter.html\""), "{odd}");
    let codes: Vec<_> = files
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.code, diagnostic.owner.as_str()))
        .collect();
    assert_eq!(
        codes
            .iter()
            .filter(|(code, owner)| *code == "site.link.unresolved" && *owner == "counter.Odd")
            .count(),
        2,
        "{codes:?}"
    );
    assert!(text(&files, "diagnostics.html").contains("site.link.unresolved"));
    assert_links_resolve(&files);
}

#[test]
fn ambiguous_links_choose_nothing() {
    let records = vec![
        record(
            PortableDocumentationOwnerV1::Declaration(declaration(&["dup"], &["X"])),
            Some("A declaration."),
            "",
        ),
        record(
            PortableDocumentationOwnerV1::Binding(module(&["dup"]), "X".into()),
            Some("A binding."),
            "Both are named [`X`].",
        ),
    ];
    let files = site(&section(records));
    assert!(
        files.diagnostics.iter().any(|diagnostic| diagnostic.code == "site.link.ambiguous"),
        "{:?}",
        files.diagnostics
    );
    assert!(text(&files, "modules/dup.html").contains("class=\"unresolved\""));
    assert_links_resolve(&files);
}

#[test]
fn site_i2_hostile_documentation_yields_no_markup_or_unsafe_links() {
    let counter = declaration(&["counter"], &["Counter"]);
    let mut hostile = record(
        PortableDocumentationOwnerV1::Declaration(counter),
        Some("<script>alert('summary')</script> [x](javascript:alert(1))"),
        "<img src=x onerror=alert(1)>\n\n[click](JaVaScRiPt:alert(2)) <iframe src=//evil.example></iframe>\n\n```\"><script>alert(3)</script>\nx\n```\n\n![tracker](https://t.example/p.gif)",
    );
    hostile.directives = Box::new([
        PortableDocDirectiveV1::Param {
            authored_name: "<b onmouseover=1>".into(),
            description: "<script>alert(4)</script>".into(),
        },
        PortableDocDirectiveV1::See {
            targets: Box::new([PortableDocReferenceV1::ExternalUrl {
                label: "<x>".into(),
                url: "javascript:alert(5)".into(),
            }]),
        },
        PortableDocDirectiveV1::Raises {
            target: PortableDocReferenceV1::LexicalDeclaration { path: "<script>".into() },
            description: "\"><script>".into(),
        },
    ]);
    hostile.examples = Box::new([PortableDocExampleV1 {
        language: "\"><script>alert(6)</script>".into(),
        mode: None,
        source: "</code></pre><script>alert(7)</script>".into(),
    }]);
    let files = site(&section(vec![hostile]));
    for (path, body) in &files.files {
        if !path.as_str().ends_with(".html") {
            continue;
        }
        let html = without_fixed_scripts(path.as_str(), std::str::from_utf8(body).unwrap()).to_ascii_lowercase();
        // Authored `<` is always escaped, so every raw `<` starts a tag the generator wrote itself.
        for tag in html.split('<').skip(1).map(|rest| rest.split('>').next().unwrap()) {
            let name = tag.trim_start_matches('/').split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap();
            assert!(
                !matches!(name, "script" | "img" | "iframe" | "object" | "embed" | "style" | "form" | "svg"),
                "{path}: <{tag}>"
            );
            assert!(!tag.contains(" on"), "{path}: event handler in <{tag}>");
            assert!(!tag.contains("javascript:"), "{path}: <{tag}>");
        }
        assert!(!html.contains("tracker.example") && !html.contains("t.example"), "{path}");
    }
    assert_links_resolve(&files);
}

#[test]
fn site_i1_no_machine_local_paths() {
    let mut records = counter_records();
    records[0].source_relative_path = Some("/Users/someone/secret/counter.telos".into());
    records[1].source_relative_path = Some("src/counter.telos".into());
    let files = site(&section(records));
    for (path, body) in &files.files {
        let html = std::str::from_utf8(body).unwrap();
        assert!(
            !html.contains("/Users/") && !html.contains("secret") && !html.contains("counter.telos"),
            "{path}"
        );
    }
}

#[test]
fn modules_without_a_module_record_still_get_a_page() {
    let records = vec![record(
        PortableDocumentationOwnerV1::Declaration(declaration(&["only", "decl"], &["T"])),
        Some("T."),
        "",
    )];
    let files = site(&section(records));
    assert!(files.files.contains_key(&SitePath::new("modules/only.decl.html", 200).unwrap()));
    assert!(text(&files, "modules/only.decl.html").contains("<code>T</code>"));
    assert_links_resolve(&files);
}

#[test]
fn root_module_and_empty_sections_are_valid() {
    let root = site(&section(vec![record(
        PortableDocumentationOwnerV1::Declaration(declaration(&[], &["Root"])),
        Some("Root type."),
        "",
    )]));
    assert!(root.files.contains_key(&SitePath::new("modules/~root.html", 200).unwrap()));
    assert!(root.files.contains_key(&SitePath::new("types/~root.Root.html", 200).unwrap()));
    assert_links_resolve(&root);
    let empty = site(&section(Vec::new()));
    assert_eq!(
        names(&empty),
        [
            "assets/nav.js",
            "assets/search-index.js",
            "assets/search.js",
            "assets/site.css",
            "assets/site.js",
            "diagnostics.html",
            "index.html"
        ]
        .iter()
        .map(|s| (*s).to_owned())
        .collect()
    );
    assert_links_resolve(&empty);
}

#[test]
fn case_colliding_and_operator_names_keep_distinct_files() {
    let owners = ["Foo", "foo", "+", "~2B"];
    let records: Vec<_> = owners
        .iter()
        .map(|name| record(PortableDocumentationOwnerV1::Declaration(declaration(&["m"], &[name])), Some("d"), ""))
        .collect();
    let files = site(&section(records));
    let lowered: BTreeSet<String> = files.files.keys().map(|path| path.as_str().to_ascii_lowercase()).collect();
    assert_eq!(lowered.len(), files.files.len(), "paths must stay distinct on a case-insensitive file system");
    assert_links_resolve(&files);
}

#[test]
fn site_i10_each_limit_trips_with_its_typed_error() {
    let section = section(counter_records());
    let trips = |limits: SiteLimits, name: &str| match site_with(&section, &[], limits) {
        Err(SiteError::LimitExceeded { limit, .. }) => assert_eq!(limit, name),
        Err(SiteError::InvalidPath { .. }) if name == "max_path_bytes" => {}
        other => panic!("{name}: expected a limit error, got {other:?}"),
    };
    trips(
        SiteLimits {
            max_pages: 3,
            ..SiteLimits::default()
        },
        "max_pages",
    );
    trips(
        SiteLimits {
            max_page_bytes: 200,
            ..SiteLimits::default()
        },
        "max_page_bytes",
    );
    trips(
        SiteLimits {
            max_total_bytes: 2_000,
            ..SiteLimits::default()
        },
        "max_total_bytes",
    );
    trips(
        SiteLimits {
            max_path_bytes: 14,
            ..SiteLimits::default()
        },
        "max_path_bytes",
    );
    trips(
        SiteLimits {
            max_anchor_bytes: 8,
            ..SiteLimits::default()
        },
        "max_anchor_bytes",
    );
    trips(
        SiteLimits {
            max_search_entries: 3,
            ..SiteLimits::default()
        },
        "max_search_entries",
    );
}

#[test]
fn duplicate_owner_records_are_rejected() {
    let mut records = counter_records();
    records.push(records[0].clone());
    assert!(matches!(
        site_with(&section(records), &[], SiteLimits::default()),
        Err(SiteError::Render { .. })
    ));
}

#[test]
fn compiler_diagnostics_are_shown_sorted_and_without_source_paths() {
    let diagnostic = |line| CompilerDiagnostic {
        module: "counter".into(),
        line,
        column: 1,
        code: "telosdoc.dangling".into(),
        severity: "warning".into(),
        message: "documentation is not attached to anything".into(),
    };
    let files = site_with(&section(counter_records()), &[diagnostic(9), diagnostic(2)], SiteLimits::default()).unwrap();
    let page = text(&files, "diagnostics.html");
    assert!(page.find("counter:2:1").unwrap() < page.find("counter:9:1").unwrap());
    assert!(text(&files, "index.html").contains(">2</a>"), "index shows the diagnostic count");
}

#[test]
fn every_page_is_a_self_contained_offline_document() {
    let files = site(&section(counter_records()));
    for (path, body) in &files.files {
        if !path.as_str().ends_with(".html") {
            continue;
        }
        let html = std::str::from_utf8(body).unwrap();
        assert!(html.starts_with("<!doctype html>\n<html lang=\"en\">"), "{path}");
        assert!(
            html.contains("Content-Security-Policy") && html.contains("default-src &#39;none&#39;"),
            "{path}"
        );
        let stripped = without_fixed_scripts(path.as_str(), html);
        assert!(!stripped.contains("<script"), "{path}: no script beyond the two fixed assets");
        assert!(
            html.contains("script-src &#39;self&#39;") && !html.contains("unsafe-inline") && !html.contains("unsafe-eval"),
            "{path}"
        );
        for value in attribute_values(html, "href").into_iter().chain(attribute_values(html, "src")) {
            assert!(
                !value.starts_with('/') && !value.starts_with("//"),
                "{path}: root-relative or scheme-relative URL {value}"
            );
        }
    }
    let css = text(&files, "assets/site.css");
    assert!(!css.contains("http:") && !css.contains("https:") && !css.contains("@import") && !css.contains("url("));
}

/// Not a gate: `cargo test -p telos-doc-site --test acceptance --release -- --ignored --nocapture scale_probe`
/// prints generation time and output size for a synthetic 5,500-record section.
#[test]
#[ignore = "measurement, not a gate; timings on a shared machine are indicative only"]
fn scale_probe() {
    let mut records = Vec::new();
    for module_index in 0..25 {
        let module_name = format!("m{module_index}");
        for declaration_index in 0..20 {
            let decl = declaration(&[&module_name], &[&format!("T{declaration_index}")]);
            records.push(record(
                PortableDocumentationOwnerV1::Declaration(decl.clone()),
                Some("A synthetic declaration used to measure generation."),
                "A synthetic declaration used to measure generation.\n\nWith a *second* paragraph, `code`, and a [`T0`] link.\n\n- one\n- two\n",
            ));
            for member in 0..10 {
                let side = if member % 2 == 0 {
                    StableDispatchSide::Instance
                } else {
                    StableDispatchSide::Class
                };
                let mut entry = record(
                    callable(&decl, side, &format!("member{member}(_)")),
                    Some("Does a thing."),
                    "Does a thing, in some detail.\n\nSee [`#member0(_)`].",
                );
                entry.directives = Box::new([PortableDocDirectiveV1::Param {
                    authored_name: "x".into(),
                    description: "An input.".into(),
                }]);
                records.push(entry);
            }
        }
    }
    let count = records.len();
    let section = section(records);
    let start = std::time::Instant::now();
    let files = site(&section);
    let elapsed = start.elapsed();
    let bytes: usize = files.files.values().map(Vec::len).sum();
    println!(
        "scale_probe: {count} records -> {} files, {bytes} bytes, {elapsed:?}, {} site diagnostics",
        files.files.len(),
        files.diagnostics.len()
    );
    // Page weight of the no-script sidebar against its cap (ARTF004.C1.P2 amendment 1).
    for cap in [0, 5, 10, 25] {
        let limits = SiteLimits {
            max_fallback_modules: cap,
            ..SiteLimits::default()
        };
        let sized = site_with(&section, &[], limits).unwrap();
        let total: usize = sized.files.values().map(Vec::len).sum();
        let nav = sized.files[&SitePath::new("assets/nav.js", 200).unwrap()].len();
        println!("  max_fallback_modules={cap}: {total} bytes total, nav.js {nav} bytes");
    }
}

#[test]
fn nested_member_kinds_land_on_their_declaration_pages() {
    let option = declaration(&["opt"], &["Option"]);
    let some = StableVariantRef {
        owner: option.clone(),
        selector: "Some".into(),
    };
    let records = vec![
        record(PortableDocumentationOwnerV1::Declaration(option.clone()), Some("An option."), ""),
        record(PortableDocumentationOwnerV1::Variant(some.clone()), Some("Has a value."), ""),
        record(
            PortableDocumentationOwnerV1::Callable(StableCallableRef {
                owner: StableCallableOwnerRef::Variant(some),
                side: StableDispatchSide::Instance,
                selector: "map(_)".into(),
            }),
            Some("Maps."),
            "",
        ),
        record(PortableDocumentationOwnerV1::VariantFamily(option.clone(), "Opt".into()), Some("A family."), ""),
        record(PortableDocumentationOwnerV1::Binding(module(&["opt"]), "helper".into()), Some("A helper."), ""),
    ];
    let files = site(&section(records));
    let page = text(&files, "types/opt.Option.html");
    let variant = page.find("id=\"variant.Some\"").expect("variant");
    let variant_callable = page.find("id=\"variant.Some.callable.instance.map~28_~29\"").expect("variant callable");
    assert!(variant < variant_callable, "a variant's callables follow the variant");
    assert!(page.contains("id=\"family.Opt\""));
    assert!(text(&files, "modules/opt.html").contains("id=\"binding.helper\""));
    assert_links_resolve(&files);
}

// ---- ARTF004.C1.P2.T1: navigation ------------------------------------------

/// Every `"href":"…"` value of `assets/nav.js`.
fn nav_hrefs(files: &SiteFiles) -> BTreeSet<String> {
    let script = text(files, "assets/nav.js");
    let mut hrefs = BTreeSet::new();
    let mut rest = script.as_str();
    while let Some(start) = rest.find("\"href\":\"") {
        let after = &rest[start + 8..];
        let end = after.find('"').expect("closed href");
        hrefs.insert(after[..end].to_owned());
        rest = &after[end..];
    }
    hrefs
}

/// Paths of every module and declaration page.
fn page_paths(files: &SiteFiles) -> BTreeSet<String> {
    names(files)
        .into_iter()
        .filter(|path| path.starts_with("modules/") || path.starts_with("types/"))
        .collect()
}

fn module_records(count: usize) -> Vec<PortableDocumentationRecordV1> {
    (0..count)
        .map(|index| {
            record(
                PortableDocumentationOwnerV1::Declaration(declaration(&[&format!("m{index:02}")], &["T"])),
                Some("A type."),
                "",
            )
        })
        .collect()
}

#[test]
fn t1_nav_data_lists_exactly_the_module_and_declaration_pages() {
    let files = site(&section(counter_records()));
    assert_eq!(nav_hrefs(&files), page_paths(&files), "nav hrefs are the Router's paths, no more and no fewer");
    let script = text(&files, "assets/nav.js");
    assert!(script.starts_with("window.TELOSDOC_NAV={\"schema\":1,\"modules\":["), "{script}");
    assert!(script.ends_with("]};\n"));
    assert!(script.contains("\"path\":[\"util\",\"deep\"]") && script.contains("\"path\":[\"Outer\",\"Inner\"]"));
}

#[test]
fn t1_root_module_and_dotted_names_appear_in_nav_data() {
    let files = site(&section(vec![
        record(PortableDocumentationOwnerV1::Declaration(declaration(&[], &["Root"])), Some("r"), ""),
        record(PortableDocumentationOwnerV1::Declaration(declaration(&["a"], &["x.y"])), Some("d"), ""),
    ]));
    let script = text(&files, "assets/nav.js");
    assert!(script.contains("{\"path\":[],\"href\":\"modules/~root.html\""), "{script}");
    assert!(script.contains("\"path\":[\"x.y\"]"), "a dot inside a name is data, not a separator: {script}");
    assert_eq!(nav_hrefs(&files), page_paths(&files));
}

#[test]
fn t1_nav_data_is_ascii_and_independent_of_record_order() {
    let mut records = counter_records();
    records.push(record(
        PortableDocumentationOwnerV1::Declaration(declaration(&["naïve", "日本"], &["Ünï"])),
        Some("Unicode."),
        "",
    ));
    let reference = site(&section(records.clone()));
    assert!(text(&reference, "assets/nav.js").is_ascii());
    for seed in 1..=8 {
        let shuffled = site(&section(shuffled(records.clone(), seed)));
        assert_eq!(text(&shuffled, "assets/nav.js"), text(&reference, "assets/nav.js"), "seed {seed}");
        assert_eq!(text(&shuffled, "modules/counter.html"), text(&reference, "modules/counter.html"), "seed {seed}");
    }
}

#[test]
fn t1_fallback_sidebar_is_bounded_and_keeps_the_current_module() {
    let files = site(&section(module_records(40)));
    let limit = SiteLimits::default().max_fallback_modules;
    assert_eq!(limit, 10);
    let listed = |path: &str| -> Vec<String> {
        let html = text(&files, path);
        let start = html.find("id=\"sidebar-tree\"").expect("sidebar");
        let end = start + html[start..].find("</nav>").unwrap();
        html[start..end]
            .split("<li>")
            .skip(1)
            .map(|item| item.split("</li>").next().unwrap().to_owned())
            .collect()
    };
    let first = listed("modules/m00.html");
    assert_eq!(first.len(), limit, "{first:?}");
    assert!(first[0].contains("aria-current=\"page\""), "the current module is marked");
    assert!(text(&files, "modules/m00.html").contains("All 40 modules"));
    let last = listed("modules/m39.html");
    assert_eq!(last.len(), limit + 1, "a current module outside the prefix is added");
    assert!(last.last().unwrap().contains("aria-current=\"page\"") && last.last().unwrap().contains("m39"));
    let overview = listed("index.html");
    assert_eq!(overview.len(), limit);
    assert!(
        !overview.iter().any(|item| item.contains("aria-current")),
        "no module is current on the overview"
    );
    // A small site lists everything and offers no "All N modules" link.
    let small = site(&section(counter_records()));
    assert!(!text(&small, "index.html").contains("All "));
    // The page-weight cap can be tightened.
    let tight = site_with(
        &section(module_records(5)),
        &[],
        SiteLimits {
            max_fallback_modules: 2,
            ..SiteLimits::default()
        },
    )
    .unwrap();
    assert!(text(&tight, "index.html").contains("All 5 modules"));
    assert_links_resolve(&files);
}

#[test]
fn t1_every_page_carries_the_same_sidebar_scaffold() {
    let files = site(&section(counter_records()));
    for (path, body) in files.files.iter().filter(|(path, _)| path.as_str().ends_with(".html")) {
        let html = std::str::from_utf8(body).unwrap();
        let prefix = "../".repeat(path.as_str().matches('/').count());
        assert!(html.contains("<a class=\"skip-link\" href=\"#main\">"), "{path}");
        assert!(html.contains("<main id=\"main\">"), "{path}");
        assert!(html.contains(&format!("data-root=\"{prefix}\" data-current=\"{path}\"")), "{path}");
        assert!(html.contains(&format!("<script src=\"{prefix}assets/nav.js\" defer=\"\"></script>")), "{path}");
        assert!(
            html.find("assets/nav.js").unwrap() < html.find("assets/site.js").unwrap(),
            "{path}: data loads before its loader"
        );
        assert_eq!(html.matches("<h1>").count(), 1, "{path}: one h1");
    }
}

#[test]
fn t1_on_this_page_lists_every_member_section_and_links_resolve() {
    let files = site(&section(counter_records()));
    let page = text(&files, "types/counter.Counter.html");
    let start = page.find("class=\"page-toc\"").expect("on this page");
    let toc = &page[start..start + page[start..].find("</nav>").unwrap()];
    assert!(
        toc.contains("Instance-side callables") && toc.contains("Class-side callables") && toc.contains("Fields"),
        "{toc}"
    );
    assert_eq!(
        toc.matches("href=\"#").count(),
        page.matches("<section class=\"entry\"").count(),
        "one link per member section"
    );
    assert_links_resolve(&files);
    // Pages with nothing anchored have no list.
    assert!(!text(&files, "types/util.deep.Outer.Inner.html").contains("page-toc"));
}

#[test]
fn t1_module_bindings_are_listed_on_this_page() {
    let files = site(&section(vec![
        record(PortableDocumentationOwnerV1::Binding(module(&["opt"]), "helper".into()), Some("A helper."), ""),
        record(PortableDocumentationOwnerV1::Binding(module(&["opt"]), "other".into()), Some("Another."), ""),
    ]));
    let page = text(&files, "modules/opt.html");
    let start = page.find("class=\"page-toc\"").expect("on this page");
    let toc = &page[start..start + page[start..].find("</nav>").unwrap()];
    assert!(toc.contains("Bindings") && !toc.contains("Implementations"), "{toc}");
    assert_eq!(toc.matches("href=\"#").count(), 2, "{toc}");
    assert_links_resolve(&files);
    // A module page without anchored members has no list.
    let bare = site(&section(counter_records()));
    assert!(!text(&bare, "modules/counter.html").contains("page-toc"));
}

#[test]
fn t1_pager_links_neighbouring_declarations_in_canonical_order() {
    let records = ["Zed", "Alpha", "Mid"]
        .iter()
        .map(|name| record(PortableDocumentationOwnerV1::Declaration(declaration(&["m"], &[name])), Some("d"), ""))
        .collect();
    let files = site(&section(records));
    let alpha = text(&files, "types/m.Alpha.html");
    let mid = text(&files, "types/m.Mid.html");
    let zed = text(&files, "types/m.Zed.html");
    assert!(!alpha.contains("rel=\"prev\"") && alpha.contains("rel=\"next\" href=\"../types/m.Mid.html\""));
    assert!(mid.contains("rel=\"prev\" href=\"../types/m.Alpha.html\"") && mid.contains("rel=\"next\" href=\"../types/m.Zed.html\""));
    assert!(zed.contains("rel=\"prev\" href=\"../types/m.Mid.html\"") && !zed.contains("rel=\"next\""));
    assert_links_resolve(&files);
    // A module's single declaration has no neighbours, hence no pager.
    let single = site(&section(counter_records()));
    assert!(!text(&single, "types/counter.Counter.html").contains("class=\"pager\""));
}

#[test]
fn t1_overview_shows_coverage_meter_and_declaration_kind_badges() {
    let files = site(&section(counter_records()));
    let overview = text(&files, "index.html");
    assert!(
        overview.contains("<meter min=\"0\" max=\"8\" value=\"7\" aria-label=\"Documentation coverage\">7 of 8 symbols documented (87%)</meter>"),
        "{overview}"
    );
    let module_page = text(&files, "modules/counter.html");
    let row = module_page.find("Counter</code></a>").expect("declaration row");
    assert!(
        module_page[row..].starts_with("Counter</code></a> <span class=\"kind\">"),
        "{}",
        &module_page[row..row + 120]
    );
    // Nothing counted: no meter.
    let empty = site(&PresentationSectionV1::new(
        DocumentationRetentionV1::All,
        Coverage {
            documented_symbols: 0,
            total_symbols: 0,
        },
        Vec::new(),
    ));
    assert!(!text(&empty, "index.html").contains("<meter"));
    // A count above the total cannot overflow the meter.
    let over = site(&PresentationSectionV1::new(
        DocumentationRetentionV1::All,
        Coverage {
            documented_symbols: 9,
            total_symbols: 4,
        },
        Vec::new(),
    ));
    assert!(text(&over, "index.html").contains("max=\"4\" value=\"4\""));
}

#[test]
fn t1_hostile_names_cannot_leave_nav_data_or_the_sidebar() {
    let hostile = "</script><img src=x onerror=alert(1)>\"'&\u{2028}";
    let files = site(&section(vec![record(
        PortableDocumentationOwnerV1::Declaration(declaration(&[hostile], &[hostile])),
        Some("d"),
        "",
    )]));
    let script = text(&files, "assets/nav.js");
    assert!(
        script.is_ascii() && !script.contains('<') && !script.contains('>') && !script.contains('&') && !script.contains('\''),
        "{script}"
    );
    assert!(script.contains("\\u003c/script\\u003e"));
    for (path, body) in files.files.iter().filter(|(path, _)| path.as_str().ends_with(".html")) {
        let html = without_fixed_scripts(path.as_str(), std::str::from_utf8(body).unwrap());
        assert!(!html.contains("<img") && !html.contains("</script"), "{path}");
    }
    assert_links_resolve(&files);
}

#[test]
fn t1_loader_has_no_markup_sinks_and_ships_verbatim() {
    let source = include_str!("../assets/site.js");
    assert!(source.len() <= 6 * 1024, "{} bytes", source.len());
    for forbidden in [
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        "document.write",
        "eval(",
        "new Function",
        "setTimeout(\"",
        "fetch(",
        "XMLHttpRequest",
        "import(",
        "location",
        "createContextualFragment",
        "srcdoc",
    ] {
        assert!(!source.contains(forbidden), "loader uses {forbidden}");
    }
    assert!(source.contains("textContent"));
    let files = site(&section(counter_records()));
    assert_eq!(text(&files, "assets/site.js"), source);
}

// ---- ARTF004.C1.P2.T2: search index ----------------------------------------

/// One parsed `assets/search-index.js` entry.
#[derive(Debug, PartialEq)]
struct IndexEntry {
    title: String,
    kind: String,
    path: String,
    anchor: Option<String>,
    summary: String,
}

/// Reads the fixed-order JSON of the index; every string is ASCII with `\uXXXX` escapes.
fn index_entries(files: &SiteFiles) -> Vec<IndexEntry> {
    let script = text(files, "assets/search-index.js");
    let body = script
        .strip_prefix("window.TELOSDOC_INDEX={\"schema\":1,\"entries\":[")
        .and_then(|rest| rest.strip_suffix("]};\n"))
        .expect("index framing");
    let mut chars = body.chars().peekable();
    let mut strings = Vec::new();
    let mut entries = Vec::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                let mut value = String::new();
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => match chars.next().unwrap() {
                            'u' => {
                                let hex: String = (0..4).map(|_| chars.next().unwrap()).collect();
                                value.push(char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap_or('\u{fffd}'));
                            }
                            'n' => value.push('\n'),
                            other => value.push(other),
                        },
                        other => value.push(other),
                    }
                }
                strings.push(Some(value));
            }
            'n' => {
                for _ in 0..3 {
                    chars.next();
                }
                strings.push(None);
            }
            _ => {}
        }
    }
    // Keys and values alternate: key, value x5 per entry.
    for chunk in strings.chunks(10) {
        let value = |index: usize| chunk[index * 2 + 1].clone();
        entries.push(IndexEntry {
            title: value(0).unwrap(),
            kind: value(1).unwrap(),
            path: value(2).unwrap(),
            anchor: value(3),
            summary: value(4).unwrap(),
        });
    }
    entries
}

#[test]
fn t2_index_covers_pages_and_anchored_members_and_resolves() {
    let files = site(&section(counter_records()));
    let entries = index_entries(&files);
    let pages = page_paths(&files);
    let page_entries: BTreeSet<&str> = entries.iter().filter(|e| e.anchor.is_none()).map(|e| e.path.as_str()).collect();
    assert_eq!(page_entries, pages.iter().map(String::as_str).collect::<BTreeSet<_>>());
    assert!(entries.iter().any(|e| e.anchor.is_some()), "members are indexed");
    for entry in &entries {
        let html = text(&files, &entry.path);
        if let Some(anchor) = &entry.anchor {
            assert!(html.contains(&format!("id=\"{anchor}\"")), "{entry:?}");
        }
    }
    let counter = entries.iter().find(|e| e.path == "types/counter.Counter.html" && e.anchor.is_none()).unwrap();
    assert_eq!(counter.summary, "A counter that starts at a fixed value.");
}

#[test]
fn t2_index_is_ascii_inert_and_independent_of_record_order() {
    let reference = site(&section(counter_records()));
    let script = text(&reference, "assets/search-index.js");
    assert!(script.is_ascii());
    let data = script.strip_prefix("window.TELOSDOC_INDEX=").unwrap();
    for forbidden in ['<', '>', '&', '\''] {
        assert!(!data.contains(forbidden), "{forbidden}");
    }
    for seed in 1..=8 {
        let other = site(&section(shuffled(counter_records(), seed)));
        assert_eq!(text(&other, "assets/search-index.js"), script, "seed {seed}");
    }
}

#[test]
fn t2_summaries_carry_no_markup_and_respect_the_bound() {
    let hostile = "**b** <script>alert(1)</script> [l](javascript:alert(1)) \u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}";
    let records = vec![record(
        PortableDocumentationOwnerV1::Declaration(declaration(&["m"], &["T"])),
        Some(hostile),
        "",
    )];
    for max in [0usize, 7, 20, 240] {
        let files = site_with(
            &section(records.clone()),
            &[],
            SiteLimits {
                max_search_summary_bytes: max,
                ..SiteLimits::default()
            },
        )
        .unwrap();
        for entry in index_entries(&files) {
            assert!(entry.summary.len() <= max, "{max}: {entry:?}");
            assert!(!entry.summary.contains('<') && !entry.summary.contains("**"), "{entry:?}");
        }
    }
}

// ---- ApiDocBundle projection -----------------------------------------------

fn bundle_of(records: Vec<PortableDocumentationRecordV1>) -> serde_json::Value {
    let section = section(records);
    let input = SiteInput {
        package: PackageLabel {
            name: "counting".into(),
            version: "0.1.0".into(),
        },
        section: &section,
        diagnostics: &[],
        limits: SiteLimits::default(),
    };
    serde_json::from_str(&telos_doc_site::generate_bundle(&input).unwrap().json).unwrap()
}

#[test]
fn bundle_projects_symbols_members_and_resolved_links() {
    let bundle = bundle_of(counter_records());
    assert_eq!(bundle["schema"], 2);
    assert_eq!(bundle["package"]["name"], "counting");
    let symbols = bundle["symbols"].as_array().unwrap();
    let ids: Vec<&str> = symbols.iter().map(|s| s["id"].as_str().unwrap()).collect();
    assert!(ids.windows(2).all(|pair| pair[0] < pair[1]), "sorted, unique: {ids:?}");
    let counter = symbols.iter().find(|s| s["id"] == "counter.Counter").unwrap();
    assert_eq!(counter["summary"], "A counter that starts at a fixed value.");
    let value = counter["members"].as_array().unwrap().iter().find(|m| m["name"] == "value").unwrap();
    assert_eq!(value["side"], "instance");
    assert_eq!(value["group"], "methods");
    assert_eq!(value["returns"], "The current count.");
    assert!(value["body"].as_str().unwrap().contains("[`Counter`](counter.Counter)"), "{value}");
    let anchors: BTreeSet<&str> = counter["members"].as_array().unwrap().iter().map(|m| m["anchor"].as_str().unwrap()).collect();
    assert_eq!(anchors.len(), counter["members"].as_array().unwrap().len());
}

#[test]
fn bundle_is_independent_of_record_order() {
    let reference = bundle_of(counter_records());
    for seed in 1..=8 {
        assert_eq!(bundle_of(shuffled(counter_records(), seed)), reference, "seed {seed}");
    }
}

fn class_symbol(name: &str, _superclass: Option<&str>, _conformances: &[&str]) -> PortableApiSymbol {
    PortableApiSymbol {
        entity: api_declaration(&["shapes"], &[name]),
        id: format!("shapes.{name}").into(),
        module: vec!["shapes".into()].into_boxed_slice(),
        name: name.into(),
        kind: PortableApiSymbolKind::Class,
        visibility: PortableApiVisibility::Public,
        documented: false,
        signature_id: None,
        summary: None,
        body_markdown: None,
        shape: PortableApiDeclarationShapeV1::Class {
            effective_superclass: None,
            superclass_origin: PortableApiSuperclassOriginV1::Root,
            metaclass: 0,
        },
        members: Vec::new().into_boxed_slice(),
    }
}

#[test]
fn bundle_derives_inverse_subclass_and_conformer_links() {
    let trait_symbol = PortableApiSymbol {
        kind: PortableApiSymbolKind::Trait,
        ..class_symbol("Shape", None, &[])
    };
    let symbols = vec![
        class_symbol("Base", None, &[]),
        class_symbol("Derived", Some("shapes.Base"), &["shapes.Shape"]),
        class_symbol("Circle", None, &["shapes.Shape"]),
        trait_symbol,
    ];
    let relationships = vec![
        PortableApiRelationship {
            source: "shapes.Derived".into(),
            target: "shapes.Base".into(),
            kind: PortableApiRelationshipKind::Inherits,
            source_entity: api_declaration(&["shapes"], &["Derived"]),
            target_entity: api_declaration(&["shapes"], &["Base"]),
        },
        PortableApiRelationship {
            source: "shapes.Derived".into(),
            target: "shapes.Shape".into(),
            kind: PortableApiRelationshipKind::ConformsTo,
            source_entity: api_declaration(&["shapes"], &["Derived"]),
            target_entity: api_declaration(&["shapes"], &["Shape"]),
        },
        PortableApiRelationship {
            source: "shapes.Circle".into(),
            target: "shapes.Shape".into(),
            kind: PortableApiRelationshipKind::ConformsTo,
            source_entity: api_declaration(&["shapes"], &["Circle"]),
            target_entity: api_declaration(&["shapes"], &["Shape"]),
        },
    ];
    let section = api_section(
        Coverage {
            documented_symbols: 0,
            total_symbols: 4,
        },
        symbols,
        Vec::new(),
        relationships,
        Vec::new(),
    );
    let input = SiteInput {
        package: PackageLabel {
            name: "shapes".into(),
            version: "0.1.0".into(),
        },
        section: &section,
        diagnostics: &[],
        limits: SiteLimits::default(),
    };

    let bundle: serde_json::Value = serde_json::from_str(&telos_doc_site::generate_bundle(&input).unwrap().json).unwrap();
    let symbols = bundle["symbols"].as_array().unwrap();
    let find = |id: &str| symbols.iter().find(|s| s["id"] == id).unwrap().clone();

    let derived = find("shapes.Derived");
    assert!(
        derived["relationships"]
            .as_array()
            .unwrap()
            .iter()
            .any(|edge| { edge["kind"] == "inherits" && edge["targetEntityKey"] == serde_json::to_string(&api_declaration(&["shapes"], &["Base"])).unwrap() })
    );
    assert!(
        derived["relationships"].as_array().unwrap().iter().any(|edge| {
            edge["kind"] == "conformsTo" && edge["targetEntityKey"] == serde_json::to_string(&api_declaration(&["shapes"], &["Shape"])).unwrap()
        })
    );
    assert!(
        find("shapes.Circle")["relationships"].as_array().unwrap().iter().any(|edge| {
            edge["kind"] == "conformsTo" && edge["targetEntityKey"] == serde_json::to_string(&api_declaration(&["shapes"], &["Shape"])).unwrap()
        })
    );
    assert!(find("shapes.Base").get("subclasses").is_none());
    assert!(find("shapes.Shape").get("implementedBy").is_none());
}

#[test]
fn bundle_drops_signature_targets_it_cannot_resolve() {
    let mut base = class_symbol("Base", None, &[]);
    base.signature_id = Some("sig:shapes.Base".into());
    let section = api_section(
        Coverage {
            documented_symbols: 0,
            total_symbols: 1,
        },
        vec![base],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    );
    let mut section = section;
    let local = api_declaration(&["shapes"], &["Base"]);
    let external = api_declaration(&["universe", "errors"], &["Error"]);
    section
        .references
        .push(api_reference(local.clone(), "Base", "shapes.Base", PortableApiReferenceKindV1::Declaration));
    section.references.push(api_reference(
        external.clone(),
        "Error",
        "universe.diagnostic.Error",
        PortableApiReferenceKindV1::Declaration,
    ));
    section.references.sort_by(|left, right| left.target.cmp(&right.target));
    section.references.dedup_by(|left, right| left.target == right.target);
    let reference_index = |entity: &PortableApiEntityRefV1| section.references.iter().position(|reference| &reference.target == entity).unwrap() as u32;
    let signature = PortableApiSignature {
        id: "sig:shapes.Base".into(),
        elements: vec![
            PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Declaration),
            PortableApiSignatureElementV1::Atom {
                role: PortableApiTokenRoleV1::NominalType,
                text: "Local".into(),
                reference: Some(reference_index(&local)),
                anchor: None,
            },
            PortableApiSignatureElementV1::Atom {
                role: PortableApiTokenRoleV1::NominalType,
                text: "Error".into(),
                reference: Some(reference_index(&external)),
                anchor: None,
            },
            PortableApiSignatureElementV1::GroupEnd,
        ]
        .into_boxed_slice(),
    };
    section.signatures.push(signature);
    reindex_shapes(&mut section);
    let input = SiteInput {
        package: PackageLabel {
            name: "shapes".into(),
            version: "0.1.0".into(),
        },
        section: &section,
        diagnostics: &[],
        limits: SiteLimits::default(),
    };

    let bundle: serde_json::Value = serde_json::from_str(&telos_doc_site::generate_bundle(&input).unwrap().json).unwrap();
    let tokens = bundle["symbols"][0]["signature"].as_array().unwrap();
    let local = tokens.iter().find(|token| token["text"] == "Local").unwrap();
    let external = tokens.iter().find(|token| token["text"] == "Error").unwrap();
    assert_eq!(local["target"], "shapes.Base", "a target the bundle publishes stays linked");
    assert!(external.get("target").is_none(), "an external target is a typed reference, not a dangling link");
    assert!(external["ref"].as_str().is_some(), "external references remain available to the hover index");
}

#[test]
fn bundle_projects_rich_compiler_api_surface() {
    use telos_compiler_artifact::presentation::PortableApiBinderOwnerV1;
    let declaration = declaration(&["counter"], &["Counter"]);
    let entity = api_declaration(&["counter"], &["Counter"]);
    let callable = api_callable(&declaration, StableDispatchSide::Instance, "count");
    let sym_class = PortableApiSymbol {
        entity: entity.clone(),
        id: "counter.Counter".into(),
        module: vec!["counter".into()].into_boxed_slice(),
        name: "Counter".into(),
        kind: PortableApiSymbolKind::Class,
        visibility: PortableApiVisibility::Public,
        documented: false,
        signature_id: Some("sig:counter.Counter".into()),
        summary: None,
        body_markdown: None,
        shape: PortableApiDeclarationShapeV1::Class {
            effective_superclass: None,
            superclass_origin: PortableApiSuperclassOriginV1::Root,
            metaclass: 0,
        },
        members: vec![PortableApiMember {
            entity: callable.clone(),
            parent: Some(entity.clone()),
            anchor: "count:instance".into(),
            name: "count".into(),
            kind: PortableApiMemberKindV1::Method,
            dispatch_side: Some(StableDispatchSide::Instance),
            mutability: None,
            type_provenance: None,
            signature_id: Some("sig:counter.Counter#count:instance".into()),
            flags: PortableApiMemberFlagsV1::default(),
            deprecated: None,
            summary: Some("Returns count.".into()),
            body_markdown: None,
        }]
        .into_boxed_slice(),
    };
    let rel_inherits = PortableApiRelationship {
        source: "counter.Counter".into(),
        target: "core.Object".into(),
        kind: PortableApiRelationshipKind::Inherits,
        source_entity: entity.clone(),
        target_entity: api_declaration(&["core"], &["Object"]),
    };

    let rel_conforms = PortableApiRelationship {
        source: "counter.Counter".into(),
        target: "core.Comparable".into(),
        kind: PortableApiRelationshipKind::ConformsTo,
        source_entity: entity.clone(),
        target_entity: api_declaration(&["core"], &["Comparable"]),
    };
    let mut section = api_section(
        Coverage {
            documented_symbols: 1,
            total_symbols: 2,
        },
        vec![sym_class],
        Vec::new(),
        vec![rel_inherits, rel_conforms],
        vec![],
    );
    let type_parameter = PortableApiEntityRefV1::TypeParameter {
        owner: PortableApiBinderOwnerV1::Declaration(declaration.clone()),
        index: 0,
    };
    let int_type = api_declaration(&["core"], &["Int"]);
    section.references.push(api_reference(
        type_parameter.clone(),
        "T",
        "counter.Counter.T",
        PortableApiReferenceKindV1::TypeParameter,
    ));
    section
        .references
        .push(api_reference(int_type.clone(), "Int", "core.Int", PortableApiReferenceKindV1::Type));
    section.references.sort_by(|left, right| left.target.cmp(&right.target));
    section.references.dedup_by(|left, right| left.target == right.target);
    reindex_shapes(&mut section);
    let reference_index = |entity: &PortableApiEntityRefV1| section.references.iter().position(|reference| &reference.target == entity).unwrap() as u32;
    section.signatures = vec![
        PortableApiSignature {
            id: "sig:counter.Counter".into(),
            elements: vec![
                PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Declaration),
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::Keyword,
                    text: "class ".into(),
                    reference: None,
                    anchor: None,
                },
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::Declaration,
                    text: "Counter".into(),
                    reference: Some(reference_index(&entity)),
                    anchor: None,
                },
                PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::GenericParameters),
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::TypeParameter,
                    text: "T".into(),
                    reference: Some(reference_index(&type_parameter)),
                    anchor: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
                PortableApiSignatureElementV1::GroupEnd,
            ]
            .into_boxed_slice(),
        },
        PortableApiSignature {
            id: "sig:counter.Counter#count:instance".into(),
            elements: vec![
                PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Member),
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::Declaration,
                    text: "count".into(),
                    reference: Some(reference_index(&callable)),
                    anchor: None,
                },
                PortableApiSignatureElementV1::GroupStart(PortableApiGroupRoleV1::Parameters),
                PortableApiSignatureElementV1::GroupEnd,
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::Punctuation,
                    text: " -> ".into(),
                    reference: None,
                    anchor: None,
                },
                PortableApiSignatureElementV1::Atom {
                    role: PortableApiTokenRoleV1::NominalType,
                    text: "Int".into(),
                    reference: Some(reference_index(&int_type)),
                    anchor: None,
                },
                PortableApiSignatureElementV1::GroupEnd,
            ]
            .into_boxed_slice(),
        },
    ];

    let input = SiteInput {
        package: PackageLabel {
            name: "counting".into(),
            version: "0.1.0".into(),
        },
        section: &section,
        diagnostics: &[],
        limits: SiteLimits::default(),
    };

    let bundle: serde_json::Value = serde_json::from_str(&telos_doc_site::generate_bundle(&input).unwrap().json).unwrap();
    assert_eq!(bundle["schema"], 2);
    assert_eq!(bundle["package"]["name"], "counting");
    assert_eq!(bundle["coverage"]["documented"], 1);
    assert_eq!(bundle["coverage"]["total"], 2);

    let symbols = bundle["symbols"].as_array().unwrap();
    let counter = symbols.iter().find(|s| s["id"] == "counter.Counter").unwrap();
    assert!(counter["identityKey"].as_str().is_some_and(|key| key.contains("Declaration")));
    assert_eq!(counter["kind"], "class");
    assert_eq!(counter["shape"]["kind"], "class");
    assert_eq!(counter["typeParams"].as_array().unwrap(), &vec![serde_json::json!("T")]);
    assert!(counter.get("superclass").is_none());
    assert!(counter.get("conformances").is_none());

    // Check signature tokens
    let tokens = counter["signature"].as_array().unwrap();
    assert!(tokens.iter().any(|token| token["kind"] == "keyword" && token["text"] == "class "));
    assert!(tokens.iter().any(|token| token["kind"] == "typeParameter" && token["text"] == "T"));

    // Check members
    let members = counter["members"].as_array().unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0]["name"], "count");
    assert_eq!(members[0]["group"], "methods");
    assert_eq!(members[0]["kind"], "method");
    assert!(members[0]["identityKey"].as_str().is_some_and(|key| key.contains("Callable")));
    let method_tokens = members[0]["signature"].as_array().unwrap();
    // `core.Int` is not a symbol of this bundle, so the type is unlinked text.
    assert!(method_tokens.last().unwrap().get("target").is_none());
    assert_eq!(method_tokens.iter().find(|token| token["text"] == "Int").unwrap()["text"], "Int");

    // Check relationships
    let relationships = counter["relationships"].as_array().unwrap();
    assert!(relationships.len() >= 3);
    assert_eq!(relationships[0]["kind"], "inherits");
    assert_eq!(relationships[0]["target"], "core.Object");
    assert!(relationships[0]["sourceEntityKey"].as_str().is_some());
    assert!(relationships[0]["targetEntityKey"].as_str().is_some());
    assert_eq!(relationships[1]["kind"], "conformsTo");
    assert_eq!(relationships[1]["target"], "core.Comparable");
}

// ---- ARTF004.C1.P2.T3: search UI -------------------------------------------

#[test]
fn t3_search_script_has_no_markup_sinks_and_ships_verbatim() {
    let source = include_str!("../assets/search.js");
    assert!(source.len() <= 6 * 1024, "{} bytes", source.len());
    for forbidden in [
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        "document.write",
        "eval(",
        "new Function",
        "fetch(",
        "XMLHttpRequest",
        "import(",
        "location",
        "createContextualFragment",
        "srcdoc",
    ] {
        assert!(!source.contains(forbidden), "search.js uses {forbidden}");
    }
    assert!(source.contains("textContent"));
    let files = site(&section(counter_records()));
    assert_eq!(text(&files, "assets/search.js"), source);
    for (path, body) in files.files.iter().filter(|(path, _)| path.as_str().ends_with(".html")) {
        let html = std::str::from_utf8(body).unwrap();
        assert!(
            html.find("assets/search-index.js").unwrap() < html.find("assets/search.js").unwrap(),
            "{path}: index loads before its reader"
        );
    }
}

// ---- ARTF004.C1.P2.T4: composition -----------------------------------------

fn composed(primary: &PresentationSectionV1, deps: &[telos_doc_site::Dependency<'_>]) -> SiteFiles {
    telos_doc_site::generate_composed(
        &SiteInput {
            package: PackageLabel {
                name: "app".into(),
                version: "1.0.0".into(),
            },
            section: primary,
            diagnostics: &[],
            limits: SiteLimits::default(),
        },
        deps,
    )
    .expect("composed site")
}

fn dependency<'a>(name: &str, namespace: &str, section: Option<&'a PresentationSectionV1>) -> telos_doc_site::Dependency<'a> {
    telos_doc_site::Dependency {
        package: PackageLabel {
            name: name.into(),
            version: "2.0.0".into(),
        },
        namespace: namespace.into(),
        section,
    }
}

#[test]
fn t4_dependencies_are_subtrees_and_qualified_links_cross_into_them() {
    let dep_a = section(counter_records());
    let dep_b = section(counter_records());
    let primary = section(vec![record(
        PortableDocumentationOwnerV1::Declaration(declaration(&["app"], &["Main"])),
        Some("Entry."),
        "Uses [`liba.counter.Counter`] and [`counter.Counter`] and [`libb.nothing.Else`].",
    )]);
    let files = composed(
        &primary,
        &[
            dependency("liba", "liba", Some(&dep_a)),
            dependency("libb", "libb", Some(&dep_b)),
            dependency("libc", "libc", None),
        ],
    );
    let names: Vec<_> = files.files.keys().map(|p| p.as_str().to_owned()).collect();
    assert!(names.iter().any(|n| n == "deps/liba-2~2E0~2E0/index.html"), "{names:?}");
    assert!(
        files
            .files
            .contains_key(&SitePath::new("deps/libb-2~2E0~2E0/types/counter.Counter.html", 200).unwrap())
    );
    assert!(!files.files.keys().any(|path| path.as_str().starts_with("deps/libc")));
    let page = text(&files, "types/app.Main.html");
    assert!(page.contains("href=\"../deps/liba-2~2E0~2E0/types/counter.Counter.html\""), "{page}");
    assert!(!page.contains("deps/libb-2~2E0~2E0/types"), "same module path stays in its own dependency");
    assert!(page.contains("counter.Counter"), "an unqualified name is never searched in dependencies");
    let index = text(&files, "index.html");
    assert!(index.contains("libc 2.0.0") && index.contains("no documentation retained"));
    assert_links_resolve(&files);
}

// ---- ARTF004.C1.P2.T6: accessibility structure -----------------------------

#[test]
fn t6_pages_have_lang_unique_ids_no_empty_links_and_a_collapsible_sidebar() {
    let files = site(&section(counter_records()));
    for (path, body) in files.files.iter().filter(|(path, _)| path.as_str().ends_with(".html")) {
        let html = std::str::from_utf8(body).unwrap();
        assert!(html.contains("<html lang=\"en\">"), "{path}");
        let mut ids = BTreeSet::new();
        let mut rest = html;
        while let Some(at) = rest.find(" id=\"") {
            let tail = &rest[at + 5..];
            let end = tail.find('"').unwrap();
            assert!(ids.insert(tail[..end].to_owned()), "{path}: duplicate id {}", &tail[..end]);
            rest = &tail[end..];
        }
        for (at, _) in html.match_indices("</a>") {
            assert!(
                !html[..at].ends_with('>') || html[..at].rfind('<').is_some_and(|open| !html[open..at].starts_with("<a ")),
                "{path}: empty link"
            );
        }
        assert!(
            html.contains("<details class=\"sidebar-details\" open=\"\"><summary>Modules</summary>"),
            "{path}: sidebar disclosure"
        );
        for landmark in ["<header", "<nav", "<main", "<footer"] {
            assert!(html.contains(landmark), "{path}: {landmark}");
        }
    }
}

#[test]
fn bundle_retains_source_free_signature_graph_and_roots() {
    use telos_compiler_artifact::presentation::{
        SignatureConstraintKindV1, SignatureConstraintTermV1, SignatureConstraintV1, SignatureDeclaredBasisV1, SignatureFactKnowledgeV1, SignatureGraphRefV1,
        SignatureParameterContractV1, SignatureParameterV1, SignatureRestModeV1, SignatureRootRoleV1, SignatureTypeFactV1, SignatureTypeRootV1,
        SignatureTypeStateV1, SignatureUnknownReasonV1,
    };
    use telos_compiler_artifact::semantic::type_store::{ArtifactKindId, ArtifactTypeId, KindV1, TypeEntryV1, TypeGraphV1, TypeV1};
    let owner = api_declaration(&["shapes"], &["Object"]);
    let mut section = api_section(Coverage::default(), vec![class_symbol("Object", None, &[])], vec![], vec![], vec![]);
    section.type_graph = Some(TypeGraphV1 {
        types: vec![TypeEntryV1 {
            kind: ArtifactKindId(0),
            form: TypeV1::Nominal {
                declaration: declaration(&["shapes"], &["Base"]),
            },
        }],
        kinds: vec![KindV1::Type],
        parameters: vec![],
        current_parameters: vec![],
        rows: vec![],
        families: vec![],
        variants: vec![],
        static_domains: vec![],
        static_constructors: vec![],
        scoped: vec![],
        lambdas: vec![],
        variance_overrides: vec![],
        values: Default::default(),
    });
    section.type_roots.push(SignatureTypeRootV1 {
        owner: owner.clone(),
        role: SignatureRootRoleV1::Superclass,
        ordinal: 0,
        value: SignatureGraphRefV1::Type(ArtifactTypeId(0)),
    });
    section.type_roots.push(SignatureTypeRootV1 {
        owner: owner.clone(),
        role: SignatureRootRoleV1::Constraint,
        ordinal: 0,
        value: SignatureGraphRefV1::Type(ArtifactTypeId(0)),
    });
    section.constraints.push(SignatureConstraintV1 {
        owner: owner.clone(),
        ordinal: 0,
        kind: SignatureConstraintKindV1::Conforms {
            subject: SignatureConstraintTermV1::Inference,
            trait_owner: declaration(&["shapes"], &["Shape"]),
            arguments: vec![0],
        },
    });
    let callable = api_callable(&declaration(&["shapes"], &["Object"]), StableDispatchSide::Instance, "get(_)");
    section.symbols[0].members = Box::new([PortableApiMember {
        entity: callable.clone(),
        parent: Some(owner.clone()),
        anchor: "get".into(),
        name: "get".into(),
        kind: PortableApiMemberKindV1::Method,
        dispatch_side: Some(StableDispatchSide::Instance),
        mutability: None,
        type_provenance: None,
        signature_id: None,
        flags: PortableApiMemberFlagsV1::default(),
        deprecated: None,
        summary: None,
        body_markdown: None,
    }]);
    section
        .references
        .push(api_reference(callable.clone(), "get", "shapes.Object#get", PortableApiReferenceKindV1::Member));
    section.references.sort_by(|left, right| left.target.cmp(&right.target));
    section.references.dedup_by(|left, right| left.target == right.target);
    reindex_shapes(&mut section);
    for role in [SignatureRootRoleV1::ParameterDeclared, SignatureRootRoleV1::ParameterContract] {
        section.type_facts.push(SignatureTypeFactV1 {
            owner: callable.clone(),
            role,
            ordinal: 0,
            knowledge: SignatureFactKnowledgeV1::Declared {
                state: SignatureTypeStateV1::Unknown {
                    reason: SignatureUnknownReasonV1::NoTypeEvidence,
                },
                basis: SignatureDeclaredBasisV1::Unspecified,
            },
        });
    }
    section.parameters.push(SignatureParameterV1 {
        owner: callable,
        ordinal: 0,
        local_name: "index".into(),
        external_label: Some("at".into()),
        rest: SignatureRestModeV1::None,
        contract: SignatureParameterContractV1::Fixed,
    });
    let bytes = section.encode().unwrap();
    let limits = telos_compiler_artifact::limits::ValidationLimits::default();
    let mut budget = telos_type_meta::allocation::AllocationBudget::new(8 * 1024 * 1024);
    let section = PresentationSectionV1::decode_with_allocation_budget(&bytes, &limits, &mut budget).unwrap();
    let input = SiteInput {
        package: PackageLabel {
            name: "shapes".into(),
            version: "0.1.0".into(),
        },
        section: &section,
        diagnostics: &[],
        limits: SiteLimits::default(),
    };
    let bundle: serde_json::Value = serde_json::from_str(&telos_doc_site::generate_bundle(&input).unwrap().json).unwrap();
    assert_eq!(bundle["signatureTypes"]["roots"][0]["role"], "Superclass");
    assert_eq!(bundle["signatureTypes"]["roots"][0]["value"]["Type"], 0);
    assert_eq!(bundle["signatureTypes"]["constraints"][0]["kind"]["Conforms"]["arguments"][0], 0);
    assert_eq!(bundle["signatureTypes"]["parameters"][0]["local_name"], "index");
    assert_eq!(bundle["signatureTypes"]["parameters"][0]["external_label"], "at");
    assert_eq!(
        bundle["signatureTypes"]["facts"][0]["knowledge"]["Declared"]["state"]["Unknown"]["reason"],
        "NoTypeEvidence"
    );
    assert_eq!(
        bundle["signatureTypes"]["graph"]["types"][0]["form"]["Nominal"]["declaration"]["path"][0],
        "Base"
    );
}
