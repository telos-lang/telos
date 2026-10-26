//! Acceptance matrix of the site contract (`site-generation.md` §13).
//!
//! Every test names the invariant it pins. All inputs are synthetic
//! `PresentationSectionV1` values, so the suite runs in milliseconds and needs no
//! compiled Universe.

use phalcom_compiler_artifact::presentation::{
    DocumentationCoverageV1 as Coverage, DocumentationRetentionV1, PortableDocDirectiveV1, PortableDocExampleModeV1, PortableDocExampleV1,
    PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1, PortableDocumentationRecordV1, PresentationSectionV1,
};
use phalcom_type_meta::identity::{
    StableCallableOwnerRef, StableCallableRef, StableDeclarationRef, StableDispatchSide, StableFieldRef, StableModuleRef, StableProjectRef, StableVariantRef,
};
use std::collections::{BTreeMap, BTreeSet};
use telos_doc_site::{CompilerDiagnostic, PackageLabel, SiteError, SiteFiles, SiteInput, SiteLimits, SitePath, generate};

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
        let html = std::str::from_utf8(body).unwrap().to_ascii_lowercase();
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
    records[0].source_relative_path = Some("/Users/someone/secret/counter.ph".into());
    records[1].source_relative_path = Some("src/counter.ph".into());
    let files = site(&section(records));
    for (path, body) in &files.files {
        let html = std::str::from_utf8(body).unwrap();
        assert!(!html.contains("/Users/") && !html.contains("secret") && !html.contains("counter.ph"), "{path}");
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
        ["assets/site.css", "diagnostics.html", "index.html"].iter().map(|s| (*s).to_owned()).collect()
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
        assert!(!html.contains("<script"), "{path}: P1 pages contain no script");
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
