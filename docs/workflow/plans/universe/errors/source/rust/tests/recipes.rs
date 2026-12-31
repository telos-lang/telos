//! The AST and argument packs are real. Fixture evidence below stands in for
//! the semantic database. It cannot prove that a Telos program type-checks.
use std::{collections::BTreeSet, fmt::Write, path::Path};
use telos_ast::{ast::*, parse_source};
use telos_error_reference::{TypeId, Witness, recipe::*};

struct Env {
    names: Vec<String>,
    fields: Vec<Field>,
    other: bool,
}
impl Env {
    fn new(names: &[&str]) -> Self {
        let fields = names
            .iter()
            .enumerate()
            .map(|(i, _)| Field {
                id: Component(i as u64),
                ty: TypeId(4),
                error: Evidence::Direct {
                    proof: Witness(10),
                    existential: false,
                },
            })
            .collect();
        Self {
            names: names.iter().map(|s| s.to_string()).collect(),
            fields,
            other: false,
        }
    }
}
impl Semantics for Env {
    fn route(&self, a: &Attribute) -> Route {
        if self.other {
            return Route::Other;
        }
        match a.name.as_str() {
            "error" => Route::Recipe,
            "error.forward" => Route::Forward,
            _ => Route::Other,
        }
    }
    fn field(&self, name: &str) -> Option<Field> {
        self.names.iter().position(|n| n == name).map(|i| self.fields[i])
    }
    fn fields(&self) -> &[Field] {
        &self.fields
    }
    fn formatter(&self, _: Field, spec: Option<&str>) -> Option<Witness> {
        match spec {
            None => Some(Witness(1)),
            Some("#010x" | "#08x") => Some(Witness(2)),
            _ => None,
        }
    }
}
fn product(source: &str, env: &Env, manual: bool) -> Result<Option<Plan>, Problem> {
    let parsed = parse_source(source, 0).unwrap();
    let Statement::Data(d) = &parsed.statements[0] else { panic!("expected data") };
    bind(source, TypeId(5), Site::Product, &d.attributes, manual, env)
}

#[test]
fn holes_are_checked_with_the_telos_parser_and_emit_through_witnesses() {
    let s = r#"@error("expected \(a:#010x), got \(b:#010x)", code: "E_MAGIC", help: "check byte \(offset)") data Bad(a: Int,b: Int,offset: Int)"#;
    let p = product(s, &Env::new(&["a", "b", "offset"]), false).unwrap().unwrap();
    let refs = p.references().map(|(_, r)| &s[r.start..r.end]).collect::<Vec<_>>();
    assert_eq!(refs, ["a", "b", "offset"]);
    let DisplayPlan::Generated(t) = p.display else { panic!("display") };
    let mut out = String::new();
    t.emit(&mut out, |w, id, proof, spec| {
        assert_eq!(proof, Witness(2));
        assert_eq!(spec, Some("#010x"));
        write!(w, "{:#010x}", [0x54454c4f_u32, 42][id.0 as usize])
    })
    .unwrap();
    assert_eq!(out, "expected 0x54454c4f, got 0x0000002a");
}
#[test]
fn custom_display_and_forwarding_have_one_owner() {
    let env = Env::new(&["inner"]);
    let f = product("@error.forward(convert: true) data Wrap(inner: E)", &env, false).unwrap().unwrap();
    assert_eq!(f.convert_from, Some(TypeId(4)));
    assert_eq!(f.cause.unwrap().field, Component(0));
    assert_eq!(f.display, DisplayPlan::Forward);
    assert!(product("@error data E(x: Int)", &env, false).is_err());
    assert!(product("@error data E(x: Int)", &env, true).is_ok());
    assert!(product(r#"@error("text") data E(x: Int)"#, &env, true).is_err());
    let shadow = Env { other: true, ..env };
    assert!(product("@error data E(x: Int)", &shadow, false).unwrap().is_none());
}
#[test]
fn reject_impure_unknown_ambiguous_and_incompatible_recipes() {
    let env = Env::new(&["inner"]);
    for a in [
        r#"@error("")"#,
        "@error()",
        r#"@error("text", code: "a")"#,
        r#"@error("\(missing)")"#,
        r#"@error("\(inner:?)")"#,
        r#"@error("\(inner:#04x)")"#,
        r#"@error("\(inner)", cause: #inner)"#,
        r#"@error("failure",help: "\(inner)", cause: #inner)"#,
        r#"@error("failure", code: "X", code: "Y")"#,
        r#"@error("failure", retry: true)"#,
        r#"@error("failure", convert: true, cause: #inner)"#,
        r#"@error("\(inner.get())")"#,
        r#"@error("\(inner + 1)")"#,
        r#"@error("one") @error("two")"#,
        r#"@error.forward(code: "E")"#,
    ] {
        let s = format!("{a} data Wrap(inner: E)");
        assert!(product(&s, &env, false).is_err(), "accepted {s}");
    }
}
#[test]
fn optional_causes_and_explicit_conversion_are_different() {
    let mut env = Env::new(&["inner"]);
    env.fields[0].error = Evidence::Optional { inner: Witness(22) };
    let local = r#"@error("local", cause: #inner) data Wrap(inner: Option<E>)"#;
    let cause = product(local, &env, false).unwrap().unwrap().cause.unwrap();
    assert!(cause.optional);
    assert_eq!(cause.proof, Witness(22));
    let converting = "@error.forward(convert: true) data Wrap(inner: E)";
    assert!(product(converting, &env, false).is_err());
    env.fields[0].error = Evidence::Direct {
        proof: Witness(2),
        existential: true,
    };
    assert!(product(converting, &env, false).is_err());
    env.fields[0].error = Evidence::Missing;
    assert!(product(local, &env, false).is_err());
    assert!(product(converting, &Env::new(&["inner", "extra"]), false).is_err());
}

#[test]
fn atomic_publication_checks_completeness_uniqueness_and_removal() {
    let mut package = Package::default();
    let mut a = product(r#"@error("x", code: "E_DUP") data X()"#, &Env::new(&[]), false).unwrap().unwrap();
    let owner = TypeId(10);
    let at = a.at;
    let product = BTreeSet::from([Site::Product]);
    package.publish(owner, at, &product, vec![a.clone()]).unwrap();
    assert!(package.publish(TypeId(11), at, &product, vec![a.clone()]).unwrap_err().related.is_some());
    a.site = Site::Case(1);
    let sum = BTreeSet::from([a.site, Site::Case(2)]);
    assert!(package.publish(owner, at, &sum, vec![a.clone()]).is_err());
    assert_eq!(package.get(owner).unwrap()[0].site, Site::Product);
    let mut b = a.clone();
    b.site = Site::Case(2);
    b.code = None;
    a.convert_from = Some(TypeId(3));
    b.convert_from = a.convert_from;
    assert!(package.publish(owner, at, &sum, vec![a.clone(), b.clone()]).is_err());
    b.convert_from = None;
    package.publish(owner, at, &sum, vec![a, b]).unwrap();
    assert_eq!(package.get(owner).unwrap().len(), 2);
    package.publish(owner, at, &sum, vec![]).unwrap();
    assert_eq!(package.get(owner), None);
}

fn paths(dir: &Path, output: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            paths(&p, output);
        } else if p.to_string_lossy().ends_with(".telos") {
            output.push(p);
        }
    }
}

#[test]
fn parse_each_overlay_file_and_check_recipe_fields_case_coverage_and_package_codes() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut files = Vec::new();
    paths(&base.join("universe/src"), &mut files);
    assert!(files.len() >= 60);
    files.sort();
    let mut package = Package::default();
    let mut owners = 0;
    let mut recipes = 0;
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let parsed = parse_source(&text, 0).unwrap_or_else(|err| panic!("{} {err:?}", file.display()));
        for stmt in &parsed.statements {
            let Statement::Data(d) = stmt else { continue };
            owners += 1;
            let owner = TypeId(owners + 100);
            let mut expected = BTreeSet::new();
            let mut plans = Vec::new();
            let mut visit = |names: Vec<&str>, attrs: &[Attribute], site: Site| {
                expected.insert(site);
                let env = Env::new(&names);
                let manual = text.contains(&format!("impl Display for {} ", d.name));
                let plan = bind(&text, owner, site, attrs, manual, &env).unwrap_or_else(|err| panic!("{} {} {err:?}", file.display(), d.name));
                if let Some(plan) = plan {
                    plans.push(plan);
                }
            };
            match &d.shape {
                AlgebraicShapeSyntax::Product(p) => visit(p.components().iter().map(|c| c.local_name.as_str()).collect(), &d.attributes, Site::Product),
                AlgebraicShapeSyntax::Sum(sum) => {
                    assert!(!d.attributes.iter().any(|a| a.name == "error"), "sum-level recipe");
                    for (i, case) in sum.cases.iter().enumerate() {
                        let names = match &case.payload {
                            CasePayloadSyntax::Singleton => vec![],
                            CasePayloadSyntax::Tuple { parameters, .. } => parameters.iter().map(|p| p.name.as_str()).collect(),
                            CasePayloadSyntax::Record { components, .. } => components.iter().map(|c| c.local_name.as_str()).collect(),
                        };
                        visit(names, &case.attributes, Site::Case(i as u64));
                    }
                }
                _ => continue,
            }
            recipes += plans.len();
            package
                .publish(owner, d.range, &expected, plans)
                .unwrap_or_else(|err| panic!("{} {} {err:?}", file.display(), d.name));
        }
    }
    println!("parsed {owners} data types, checked {recipes} recipes");
    assert!(recipes > 40);
}

#[test]
fn real_utf8_attribute_projects_both_live_and_frozen_reports_from_the_decoder() {
    use telos_error_reference::{bridge::*, native::utf8, render::*};
    let source = include_str!("../../universe/src/text/errors.telos");
    let ast = parse_source(source, 0).unwrap();
    let decl = ast
        .statements
        .iter()
        .find_map(|s| match s {
            Statement::Data(d) if d.name == "Utf8Error" => Some(d),
            _ => None,
        })
        .unwrap();
    let env = Env::new(&["validUpTo", "errorLength"]);
    let plan = bind(source, TypeId(18), Site::Product, &decl.attributes, false, &env).unwrap().unwrap();
    let fault = utf8(&[0xc3, 0xa9, 0xff]).unwrap_err();
    struct Live(usize);
    impl LiveValue for Live {
        fn write_field(&self, id: Component, formatter: Witness, spec: Option<&str>, out: &mut dyn std::fmt::Write) -> Result<(), Fault> {
            assert_eq!((id, formatter, spec), (Component(0), Witness(1), None));
            write!(out, "{}", self.0).map_err(|_| Fault::GuestFormatter)
        }
        fn display(&self, _: &mut dyn std::fmt::Write) -> Result<(), Fault> {
            panic!("generated Display")
        }
        fn cause(&self, _: Cause) -> Result<Option<Id>, Fault> {
            panic!("leaf")
        }
    }
    let fields = std::collections::BTreeMap::from([(Component(0), SafeScalar::Count(fault.valid_up_to))]);
    let safe = SafeValue {
        name: "Utf8Error",
        fields: &fields,
        cause: None,
    };
    let frozen = frozen_node(54, &plan, &safe);
    let live = live_node(54, &plan, &Live(fault.valid_up_to)).unwrap();
    for node in [live, frozen] {
        let snap = Frozen::from([(Id(1), node)]);
        assert_eq!(
            render_diagnostic(Input::Frozen(&snap), Id(1), None, Options::default(), Destination::String).unwrap(),
            "error[E_TEXT_UTF8]: invalid UTF-8 sequence at byte 2\n  help: check the input encoding"
        );
    }
    let opaque = SafeValue {
        name: "Utf8Error",
        fields: &Default::default(),
        cause: None,
    };
    assert_eq!(frozen_node(54, &plan, &opaque).summary.as_deref(), Some("Utf8Error"));
}

#[test]
fn parse_telos_integration_programs() {
    let mut files = vec![];
    paths(&Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("universe/tests"), &mut files);
    assert!(files.len() >= 2);
    for file in files {
        let s = std::fs::read_to_string(&file).unwrap();
        parse_source(&s, 0).unwrap_or_else(|err| panic!("{} {err:?}", file.display()));
    }
}

#[test]
fn parse_the_assembled_package_when_requested() {
    let Some(package) = std::env::var_os("TELOS_ERROR_PACKAGE") else {
        // The standalone crate checks the overlay even without verify.py.
        let mut overlay = vec![];
        paths(&Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("universe"), &mut overlay);
        assert!(overlay.iter().any(|p| p.ends_with("diagnostic/error.telos")));
        return;
    };
    let mut files = vec![];
    paths(Path::new(&package), &mut files);
    assert!(files.len() >= 248);
    for path in &files {
        parse_source(&std::fs::read_to_string(path).unwrap(), 0).unwrap_or_else(|err| panic!("{} {err:?}", path.display()));
    }
    println!("parsed all {} Telos files in the assembled package", files.len());
}

#[test]
fn bound_rename_edits_only_the_holes_and_symbol_name_and_refuses_stale_ranges() {
    use telos_error_reference::assist::*;
    let source = r#"@error("inner at \(index)", help: "see \(index)", cause: #inner) data Bad(index: Int,inner: E)"#;
    let env = Env::new(&["index", "inner"]);
    let plan = product(source, &env, false).unwrap().unwrap();
    let rename = |field, old: &str, new: &str| {
        let mut out = source.to_owned();
        for r in rename_sites(source, &plan, field, old).unwrap() {
            out.replace_range(r.start..r.end, new);
        }
        out
    };
    let changed = rename(Component(1), "inner", "source");
    assert!(changed.contains("cause: #source"));
    assert!(changed.contains("inner at"));
    assert_eq!(rename(Component(0), "index", "pos").matches(r"\(pos)").count(), 2);
    assert_eq!(rename_sites("changed", &plan, Component(1), "inner"), Err(EditError::StaleSnapshot));
    assert_eq!(hover(&plan).fields, [Component(0), Component(1)]);
}
#[test]
fn completion_filters_public_formatters_and_conversion_candidates() {
    use telos_error_reference::assist::*;
    let env = Env::new(&["inner"]);
    let mut cursor = Cursor {
        has_template: true,
        ..Default::default()
    };
    assert!(forward_available(&env));
    let labels = remaining_labels(TypeId(5), &env, &cursor, |_, _| true);
    assert!(labels.contains(&Label::Convert) && labels.contains(&Label::Cause));
    assert!(!remaining_labels(TypeId(5), &env, &cursor, |_, _| false).contains(&Label::Convert));
    cursor.interpolated.insert(Component(0));
    assert_eq!(
        remaining_labels(TypeId(5), &env, &cursor, |_, _| true),
        BTreeSet::from([Label::Code, Label::Help])
    );
    assert_eq!(hole_choices(&env, None, Some("#010x")), [Component(0)]);
    assert!(hole_choices(&env, None, Some("#?")).is_empty());
    assert!(hole_choices(&env, Some(Component(0)), None).is_empty());
}

#[test]
fn stored_components_cannot_shadow_generated_members() {
    let generated = r#"@error("oops") data Bad(message: String)"#;
    let manual = r#"@error data Bad(message: String)"#;
    let env = Env::new(&["message"]);
    assert!(product(generated, &env, false).is_err());
    assert!(product(manual, &env, true).is_ok());
    let conflict = r#"@error("bad",cause: #cause) data Bad(cause: E)"#;
    assert!(product(conflict, &Env::new(&["cause"]), false).is_err());
}
