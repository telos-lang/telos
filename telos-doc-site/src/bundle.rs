//! The `ApiDocBundle` projection (schema 1).
//!
//! A finished, renderer-ready view of the `PRESENTATION` records for `apps/telos-docs`: the
//! renderer never inspects source or resolves names (spec §4), so every link target is decided
//! here, through the same [`LinkIndex`] the static site uses. The projection is pure and
//! deterministic. Its shape is the zod schema in `apps/telos-docs/src/schema/api-docs.ts`.
//!
//! `PRESENTATION` records carry no type information, so a signature is the authored name or
//! selector as one identifier span and never contains a type link. Documented implementation
//! callables have no home in the schema yet and are counted in [`Bundle::omitted_implementations`].

use crate::error::SiteError;
use crate::generate::SiteInput;
use crate::label::{OwnerKind, reference_label};
use crate::links::{LinkContext, LinkIndex, Resolution};
use crate::markdown::link_semantic_references;
use crate::model::{Entry, PageModel, SiteModel};
use crate::page::strip_summary;
use crate::placement::{MemberGroup, PageKey, Section};
use phalcom_compiler_artifact::presentation::{PortableDocDirectiveV1, PortableDocReferenceV1, PortableDocumentationOwnerV1, PortableDocumentationRecordV1};
use phalcom_type_meta::identity::StableDispatchSide;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

/// The only bundle schema this crate writes.
pub const BUNDLE_SCHEMA: u32 = 1;

/// A projected bundle.
#[derive(Debug)]
pub struct Bundle {
    /// The pretty-printed JSON document, ending in a newline.
    pub json: String,
    /// Documented implementation callables the schema cannot place.
    pub omitted_implementations: usize,
}

fn dotted(module: &[String], path: &[String]) -> String {
    if module.is_empty() {
        path.join(".")
    } else {
        format!("{}.{}", module.join("."), path.join("."))
    }
}

fn identifier(text: &str) -> Value {
    json!([{ "kind": "identifier", "text": text }])
}

/// The symbol id a resolved target page has, when it is a declaration.
fn declaration_id(page: &PageKey) -> Option<String> {
    match page {
        PageKey::Declaration { module, path } => Some(dotted(module, path)),
        PageKey::Module(_) => None,
    }
}

struct Resolver<'a> {
    index: &'a LinkIndex,
    context: &'a LinkContext,
}

impl Resolver<'_> {
    fn text(&self, target: &str) -> Option<String> {
        match self.index.resolve_text(self.context, target) {
            Resolution::Target(found) => declaration_id(&found.page),
            Resolution::External(_) | Resolution::Unresolved(_) | Resolution::Ambiguous(_) => None,
        }
    }

    fn markdown(&self, text: &str) -> String {
        link_semantic_references(text, &|target| self.text(target))
    }

    fn reference(&self, reference: &PortableDocReferenceV1) -> Value {
        let label = reference_label(reference);
        match self.index.resolve_reference(self.context, reference) {
            Resolution::Target(found) => match declaration_id(&found.page) {
                Some(id) => json!({ "label": label, "target": id }),
                None => json!({ "label": label }),
            },
            Resolution::External(url) => json!({ "label": label, "url": url }),
            Resolution::Unresolved(_) | Resolution::Ambiguous(_) => json!({ "label": label }),
        }
    }
}

fn summary_of(record: Option<&PortableDocumentationRecordV1>) -> String {
    record.and_then(|record| record.summary.as_deref()).unwrap_or_default().to_owned()
}

fn body_of(record: Option<&PortableDocumentationRecordV1>, resolver: &Resolver<'_>) -> String {
    let Some(record) = record else { return String::new() };
    let body = record.body_markdown.trim();
    // A body that repeats its own summary is shown once, as on the static site.
    let body = match record.summary.as_deref().filter(|summary| !summary.is_empty()) {
        Some(summary) => strip_summary(body, summary),
        None => body,
    };
    resolver.markdown(body)
}

fn is_operator(selector: &str) -> bool {
    selector.chars().next().is_some_and(|first| !(first.is_alphanumeric() || first == '_'))
}

/// `(group, kind, side)` of a member entry in the bundle vocabulary.
fn classify(entry: &Entry<'_>, group: MemberGroup) -> (&'static str, &'static str, Option<&'static str>) {
    let side = |side: StableDispatchSide| match side {
        StableDispatchSide::Instance => "instance",
        StableDispatchSide::Class => "class",
    };
    match (&entry.record.owner, group) {
        (PortableDocumentationOwnerV1::Callable(callable), _) => {
            let kind = if is_operator(&format!("{}", callable.selector)) {
                ("operators", "operator")
            } else {
                ("methods", "method")
            };
            (kind.0, kind.1, Some(side(callable.side)))
        }
        (_, MemberGroup::TypeMember) => ("typeMembers", "typeMember", None),
        (_, MemberGroup::AssociatedType) => ("associatedTypes", "associatedType", None),
        (_, MemberGroup::Field) => ("fields", "field", None),
        (_, MemberGroup::DataComponent) => ("components", "component", None),
        (_, MemberGroup::Variant) => ("variants", "variant", None),
        (_, MemberGroup::StaticCase) => ("staticCases", "staticCase", None),
        (_, MemberGroup::ClassCallable) => ("methods", "method", Some("class")),
        (_, MemberGroup::InstanceCallable) => ("methods", "method", Some("instance")),
    }
}

/// The member name without its declaration prefix: `Counter#value` is `value`.
fn short_name(label: &str, declaration: &str) -> String {
    label
        .strip_prefix(declaration)
        .map(|rest| rest.trim_start_matches(['#', ':', '.']).to_owned())
        .filter(|rest| !rest.is_empty())
        .unwrap_or_else(|| label.to_owned())
}

fn member(entry: &Entry<'_>, group: MemberGroup, declaration: &str, resolver: &Resolver<'_>) -> Option<Value> {
    let anchor = entry.placement.anchor.as_deref()?;
    let (group_name, kind, side) = classify(entry, group);
    let name = short_name(&entry.label, declaration);
    let mut params = Vec::new();
    let mut returns = None;
    for directive in &entry.record.directives {
        match directive {
            PortableDocDirectiveV1::Param { authored_name, description } => {
                params.push(json!({ "name": authored_name, "description": description }));
            }
            PortableDocDirectiveV1::Returns { description } => returns = Some(description.to_string()),
            PortableDocDirectiveV1::TypeParam { .. } | PortableDocDirectiveV1::Raises { .. } | PortableDocDirectiveV1::See { .. } => {}
        }
    }
    let mut value = Map::new();
    value.insert("anchor".into(), json!(anchor));
    value.insert("group".into(), json!(group_name));
    value.insert("kind".into(), json!(kind));
    if let Some(side) = side {
        value.insert("side".into(), json!(side));
    }
    value.insert("name".into(), json!(name));
    value.insert("signature".into(), identifier(&name));
    value.insert("summary".into(), json!(summary_of(Some(entry.record))));
    value.insert("body".into(), json!(body_of(Some(entry.record), resolver)));
    value.insert("params".into(), Value::Array(params));
    if let Some(returns) = returns {
        value.insert("returns".into(), json!(returns));
    }
    Some(Value::Object(value))
}

fn symbol(module: &[String], path: &[String], page: &PageModel<'_>, index: &LinkIndex) -> Value {
    let id = dotted(module, path);
    let header = page.header.as_ref();
    let default_context = LinkContext {
        module: module.join("."),
        enclosing_declaration: Some(id.clone()),
    };
    let context = header.map_or(&default_context, |entry| &entry.context);
    let resolver = Resolver { index, context };
    let record = header.map(|entry| entry.record);
    let mut type_params = Vec::new();
    let mut see_also = Vec::new();
    let mut examples = Vec::new();
    if let Some(record) = record {
        for directive in &record.directives {
            match directive {
                PortableDocDirectiveV1::TypeParam { authored_name, .. } => type_params.push(authored_name.to_string()),
                PortableDocDirectiveV1::See { targets } => see_also.extend(targets.iter().map(|target| resolver.reference(target))),
                PortableDocDirectiveV1::Param { .. } | PortableDocDirectiveV1::Returns { .. } | PortableDocDirectiveV1::Raises { .. } => {}
            }
        }
        examples.extend(record.examples.iter().map(|example| json!({ "code": example.source })));
    }
    let members: Vec<Value> = page
        .members
        .iter()
        .filter_map(|entry| match entry.placement.section {
            Section::Member(group) => member(
                entry,
                group,
                &id,
                &Resolver {
                    index,
                    context: &entry.context,
                },
            ),
            Section::Header | Section::Binding | Section::Implementation => None,
        })
        .collect();
    json!({
        "id": id,
        "module": module,
        "name": path.join("."),
        "kind": "declaration",
        "typeParams": type_params,
        "signature": identifier(&path.join(".")),
        "summary": summary_of(record),
        "body": body_of(record, &resolver),
        "members": members,
        "examples": examples,
        "seeAlso": see_also,
    })
}

fn binding_symbol(entry: &Entry<'_>, module: &[String], index: &LinkIndex) -> Option<Value> {
    let (PortableDocumentationOwnerV1::Binding(_, name) | PortableDocumentationOwnerV1::ModuleBinding(_, name)) = &entry.record.owner else {
        return None;
    };
    let name = name.to_string();
    let resolver = Resolver {
        index,
        context: &entry.context,
    };
    let id = dotted(module, std::slice::from_ref(&name));
    Some(json!({
        "id": id,
        "module": module,
        "name": name,
        "kind": "constant",
        "typeParams": [],
        "signature": identifier(&name),
        "summary": summary_of(Some(entry.record)),
        "body": body_of(Some(entry.record), &resolver),
        "members": [],
        "examples": entry.record.examples.iter().map(|example| json!({ "code": example.source })).collect::<Vec<_>>(),
        "seeAlso": [],
    }))
}

/// Projects `input` into an `ApiDocBundle`.
///
/// Fails like [`generate`](crate::generate()) on duplicate owners and over-long anchors.
pub fn generate_bundle(input: &SiteInput<'_>) -> Result<Bundle, SiteError> {
    let model = SiteModel::build(&input.section.records, &input.limits)?;
    let index = LinkIndex::build(input.section.records.iter().map(|record| &record.owner));
    let mut modules = Vec::new();
    let mut symbols: BTreeMap<String, Value> = BTreeMap::new();
    let mut omitted_implementations = 0;
    for (key, page) in &model.pages {
        match key {
            PageKey::Module(path) => {
                let header = page.header.as_ref();
                let default_context = LinkContext {
                    module: path.join("."),
                    enclosing_declaration: None,
                };
                let resolver = Resolver {
                    index: &index,
                    context: header.map_or(&default_context, |entry| &entry.context),
                };
                let record = header.map(|entry| entry.record);
                modules.push(json!({ "path": path, "summary": summary_of(record), "body": body_of(record, &resolver) }));
                for binding in page.bindings.iter().filter(|entry| entry.kind == OwnerKind::Binding) {
                    if let Some(value) = binding_symbol(binding, path, &index) {
                        symbols.insert(value["id"].as_str().unwrap_or_default().to_owned(), value);
                    }
                }
                omitted_implementations += page.implementations.len();
            }
            PageKey::Declaration { module, path } => {
                let value = symbol(module, path, page, &index);
                symbols.insert(dotted(module, path), value);
            }
        }
    }
    let document = json!({
        "schema": BUNDLE_SCHEMA,
        "package": { "name": input.package.name, "version": input.package.version, "summary": "", "readme": "" },
        "coverage": {
            "documented": input.section.coverage.documented_symbols,
            "total": input.section.coverage.total_symbols,
        },
        "modules": modules,
        "symbols": symbols.into_values().collect::<Vec<_>>(),
    });
    let page = crate::path::SitePath::new("api-docs.json", 200)?;
    let mut json = serde_json::to_string_pretty(&document).map_err(|error| SiteError::Render {
        page,
        reason: error.to_string(),
    })?;
    json.push('\n');
    Ok(Bundle { json, omitted_implementations })
}
