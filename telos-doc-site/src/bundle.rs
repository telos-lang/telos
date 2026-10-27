//! The `ApiDocBundle` projection (schema 1).
//!
//! A finished, renderer-ready view of the `PRESENTATION` records for `apps/telos-docs`: the
//! renderer never inspects source or resolves names (spec §4), so every link target is decided
//! here, through the same [`LinkIndex`] the static site uses. The projection is pure and
//! deterministic. Its shape is the zod schema in `apps/telos-docs/src/schema/api-docs.ts`.
//!
//! Compiler API signatures, relationships, and documentation are projected
//! from semantic presentation data. Stable entity refs accompany symbols,
//! members, signature targets, and relationship endpoints; retained
//! documentation records are joined to those entities by stable owner.

use crate::error::SiteError;
use crate::generate::SiteInput;
use crate::label::{OwnerKind, reference_label};
use crate::links::{LinkContext, LinkIndex, Resolution};
use crate::markdown::link_semantic_references;
use crate::model::{Entry, PageModel, SiteModel};
use crate::page::strip_summary;
use crate::path::SitePath;
use crate::placement::{MemberGroup, PageKey, Section, place};
use phalcom_compiler_artifact::presentation::{
    PortableApiEntityRefV1, PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureToken, PortableApiSymbolKind, PortableApiTokenKind,
    PortableApiSymbol, PortableDocDirectiveV1, PortableDocMemberSideV1, PortableDocReferenceV1, PortableDocumentationOwnerV1, PortableDocumentationRecordV1,
};
use phalcom_type_meta::identity::StableDispatchSide;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// The only bundle schema this crate writes.
pub const BUNDLE_SCHEMA: u32 = 2;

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

fn format_api_tokens(tokens: &[PortableApiSignatureToken], resolvable: &BTreeSet<&str>, page: &SitePath) -> Result<Value, SiteError> {
    let values = tokens
        .iter()
        .map(|t| {
            let mut map = Map::new();
            let kind_str = match t.kind {
                PortableApiTokenKind::Keyword => "keyword",
                PortableApiTokenKind::Identifier => "identifier",
                PortableApiTokenKind::Punctuation => "punctuation",
                PortableApiTokenKind::Type => "type",
                PortableApiTokenKind::TypeParameter => "typeParameter",
                PortableApiTokenKind::Parameter => "parameter",
                PortableApiTokenKind::Constraint => "constraint",
                PortableApiTokenKind::Modifier => "modifier",
                PortableApiTokenKind::Literal => "literal",
                PortableApiTokenKind::Operator => "operator",
                PortableApiTokenKind::Text => "text",
            };
            map.insert("kind".into(), json!(kind_str));
            map.insert("text".into(), json!(t.text.as_ref()));
            if let Some(target_entity) = &t.target_entity {
                map.insert("targetEntityKey".into(), json!(api_entity_key(target_entity, page)?));
            }
            // A bundle is self-contained: a target it does not publish (another
            // package, or a Universe declaration the toolchain carries without
            // documentation) is unlinked text, not a dangling link.
            if let Some(target) = t.target.as_deref().filter(|target| resolvable.contains(target)) {
                map.insert("target".into(), json!(target));
            }
            Ok(Value::Object(map))
        })
        .collect::<Result<Vec<_>, SiteError>>()?;
    Ok(Value::Array(values))
}

fn symbol_kind_name(kind: PortableApiSymbolKind) -> &'static str {
    match kind {
        PortableApiSymbolKind::Module => "module",
        PortableApiSymbolKind::Class => "class",
        PortableApiSymbolKind::Trait => "trait",
        PortableApiSymbolKind::Data => "data",
        PortableApiSymbolKind::Enum => "enum",
        PortableApiSymbolKind::TypeAlias => "alias",
        PortableApiSymbolKind::Function => "function",
        PortableApiSymbolKind::Method => "method",
        PortableApiSymbolKind::Property => "property",
        PortableApiSymbolKind::Variant => "variant",
        PortableApiSymbolKind::Field => "field",
        PortableApiSymbolKind::AssociatedType => "associatedType",
        PortableApiSymbolKind::TypeMember => "typeMember",
        PortableApiSymbolKind::StaticCase => "staticCase",
        PortableApiSymbolKind::Constant => "constant",
    }
}

fn member_group_and_kind_api(kind: PortableApiSymbolKind, side: Option<PortableDocMemberSideV1>) -> (&'static str, &'static str) {
    match kind {
        PortableApiSymbolKind::Method => ("methods", "method"),
        PortableApiSymbolKind::Field => ("fields", "field"),
        PortableApiSymbolKind::Variant => ("variants", "variant"),
        PortableApiSymbolKind::Property => ("properties", "property"),
        PortableApiSymbolKind::AssociatedType => ("associatedTypes", "associatedType"),
        PortableApiSymbolKind::TypeMember => ("typeMembers", "typeMember"),
        PortableApiSymbolKind::StaticCase => ("staticCases", "staticCase"),
        _ => {
            if side.is_some() {
                ("methods", "method")
            } else {
                ("fields", "field")
            }
        }
    }
}

/// The sorted ids recorded under `key`, or none when the key has no edges.
fn sorted_ids<'a>(index: &BTreeMap<&'a str, BTreeSet<&'a str>>, key: &str) -> Vec<&'a str> {
    index.get(key).map(|ids| ids.iter().copied().collect()).unwrap_or_default()
}

fn relationship_kind_name(kind: PortableApiRelationshipKind) -> &'static str {
    match kind {
        PortableApiRelationshipKind::Contains => "contains",
        PortableApiRelationshipKind::Inherits => "inherits",
        PortableApiRelationshipKind::ConformsTo => "conformsTo",
        PortableApiRelationshipKind::Refines => "refines",
        PortableApiRelationshipKind::Requires => "requires",
        PortableApiRelationshipKind::Implements => "implements",
        PortableApiRelationshipKind::Overrides => "overrides",
    }
}

/// Builds the explorer's navigable graph from the same canonical API symbols and relationships
/// used by declaration pages. The renderer receives no inferred links of its own.
fn api_graph(symbols: &[PortableApiSymbol], relationships: &[Value], package: &str) -> Value {
    let mut counts_by_id = BTreeMap::<&str, BTreeMap<&str, usize>>::new();
    for symbol in symbols {
        let is_trait = symbol.kind == PortableApiSymbolKind::Trait;
        for member in symbol.members.iter() {
            let key = match member.kind {
                PortableApiSymbolKind::Field => "storage",
                PortableApiSymbolKind::Variant => "variants",
                PortableApiSymbolKind::Method if is_trait => "requirements",
                PortableApiSymbolKind::Method if member.side == Some(PortableDocMemberSideV1::Class) => "classMethods",
                PortableApiSymbolKind::Method => "instanceMethods",
                PortableApiSymbolKind::Data | PortableApiSymbolKind::Enum => "components",
                _ => continue,
            };
            *counts_by_id.entry(symbol.id.as_ref()).or_default().entry(key).or_default() += 1;
        }
    }

    let nodes = symbols
        .iter()
        .filter_map(|symbol| {
            let kind = match symbol.kind {
                PortableApiSymbolKind::Class => "class",
                PortableApiSymbolKind::Trait => "trait",
                PortableApiSymbolKind::Data | PortableApiSymbolKind::Enum => "data",
                PortableApiSymbolKind::TypeAlias => "alias",
                PortableApiSymbolKind::Module => return None,
                PortableApiSymbolKind::Function => "function",
                PortableApiSymbolKind::Method => "method",
                PortableApiSymbolKind::Property => "field",
                PortableApiSymbolKind::Variant => "variant",
                PortableApiSymbolKind::Field => "field",
                PortableApiSymbolKind::AssociatedType => "associatedType",
                PortableApiSymbolKind::TypeMember => "associatedType",
                PortableApiSymbolKind::StaticCase => "constant",
                PortableApiSymbolKind::Constant => "constant",
            };
            let mut node = Map::new();
            node.insert("id".into(), json!(symbol.id));
            node.insert("kind".into(), json!(kind));
            node.insert("displayName".into(), json!(symbol.name));
            node.insert("qualifiedName".into(), json!(symbol.id));
            node.insert("module".into(), json!(symbol.module));
            node.insert("package".into(), json!(package));
            if let Some(counts) = counts_by_id.get(symbol.id.as_ref()) {
                if !counts.is_empty() { node.insert("counts".into(), json!(counts)); }
            }
            match symbol.kind {
                PortableApiSymbolKind::Class => { node.insert("headline".into(), json!(symbol.superclass.as_deref().map(|parent| format!("is {}", parent)).unwrap_or_else(|| "class".into()))); }
                PortableApiSymbolKind::Trait => { node.insert("headline".into(), json!("trait")); }
                PortableApiSymbolKind::Data | PortableApiSymbolKind::Enum => { node.insert("headline".into(), json!("data declaration")); }
                PortableApiSymbolKind::TypeAlias => { node.insert("headline".into(), json!("type alias")); }
                _ => {}
            }
            if matches!(symbol.kind, PortableApiSymbolKind::Class | PortableApiSymbolKind::Trait | PortableApiSymbolKind::Data | PortableApiSymbolKind::Enum) {
                node.insert("lattice".into(), json!("inside"));
            }
            Some(Value::Object(node))
        })
        .collect::<Vec<_>>();
    let edges = relationships
        .iter()
        .filter(|edge| matches!(edge["kind"].as_str(), Some("inherits" | "conformsTo" | "refines" | "metaclassOf" | "instanceOf" | "subtypes")))
        .cloned()
        .collect::<Vec<_>>();
    let mut modes = Vec::new();
    if edges.iter().any(|edge| edge["kind"] == "inherits") { modes.push("object"); }
    if edges.iter().any(|edge| matches!(edge["kind"].as_str(), Some("conformsTo" | "refines"))) { modes.push("traits"); }
    if edges.iter().any(|edge| edge["kind"] == "subtypes") { modes.push("lattice"); }
    if !edges.is_empty() { modes.push("combined"); }
    json!({ "nodes": nodes, "edges": edges, "modes": modes })
}

fn api_entity_key(entity: &PortableApiEntityRefV1, page: &SitePath) -> Result<String, SiteError> {
    serde_json::to_string(entity).map_err(|error| SiteError::Render {
        page: page.clone(),
        reason: error.to_string(),
    })
}

fn documentation_owner_for_api_entity(entity: &PortableApiEntityRefV1) -> PortableDocumentationOwnerV1 {
    match entity {
        PortableApiEntityRefV1::Module(reference) => PortableDocumentationOwnerV1::Module(reference.clone()),
        PortableApiEntityRefV1::Declaration(reference) => PortableDocumentationOwnerV1::Declaration(reference.clone()),
        PortableApiEntityRefV1::Callable(reference) => PortableDocumentationOwnerV1::Callable(reference.clone()),
        PortableApiEntityRefV1::Field(reference) => PortableDocumentationOwnerV1::Field(reference.clone()),
        PortableApiEntityRefV1::DataComponent(reference) => PortableDocumentationOwnerV1::DataComponent(reference.clone()),
        PortableApiEntityRefV1::Variant(reference) => PortableDocumentationOwnerV1::Variant(reference.clone()),
    }
}

fn api_entity_target_index(input: &SiteInput<'_>, page: &SitePath) -> Result<BTreeMap<(PageKey, Option<String>), String>, SiteError> {
    let mut targets = BTreeMap::new();
    for symbol in &input.section.symbols {
        let owner = documentation_owner_for_api_entity(&symbol.entity);
        let placement = place(&owner);
        targets.insert((placement.page, placement.anchor), api_entity_key(&symbol.entity, page)?);
        for member in symbol.members.iter() {
            let owner = documentation_owner_for_api_entity(&member.entity);
            let placement = place(&owner);
            targets.insert((placement.page, placement.anchor), api_entity_key(&member.entity, page)?);
        }
    }
    Ok(targets)
}

fn entity_link_href(identity_key: &str) -> String {
    let mut encoded = String::with_capacity(identity_key.len());
    for byte in identity_key.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("https://telosdoc.invalid/api-entity/{encoded}")
}

struct ApiResolver<'a> {
    index: &'a LinkIndex,
    context: &'a LinkContext,
    entity_targets: &'a BTreeMap<(PageKey, Option<String>), String>,
}

impl ApiResolver<'_> {
    fn markdown(&self, text: &str) -> String {
        link_semantic_references(text, &|target| match self.index.resolve_text(self.context, target) {
            Resolution::Target(found) => self.entity_targets.get(&(found.page, found.anchor)).map(|key| entity_link_href(key)),
            Resolution::External(_) | Resolution::Unresolved(_) | Resolution::Ambiguous(_) => None,
        })
    }

    fn reference(&self, reference: &PortableDocReferenceV1) -> Value {
        let label = reference_label(reference);
        match self.index.resolve_reference(self.context, reference) {
            Resolution::Target(found) => {
                let mut value = Map::new();
                value.insert("label".into(), json!(label));
                if let Some(identity_key) = self.entity_targets.get(&(found.page.clone(), found.anchor.clone())) {
                    value.insert("targetEntityKey".into(), json!(identity_key));
                }
                if let Some(target) = declaration_id(&found.page) {
                    value.insert("target".into(), json!(target));
                }
                Value::Object(value)
            }
            Resolution::External(url) => json!({ "label": label, "url": url }),
            Resolution::Unresolved(_) | Resolution::Ambiguous(_) => json!({ "label": label }),
        }
    }
}

fn record_documentation(
    record: Option<&PortableDocumentationRecordV1>,
    resolver: &ApiResolver<'_>,
) -> (Vec<Value>, Vec<Value>, Vec<Value>, Option<String>, Vec<Value>, Vec<Value>) {
    let mut params = Vec::new();
    let mut type_params = Vec::new();
    let mut raises = Vec::new();
    let mut see_also = Vec::new();
    let mut returns = None;
    if let Some(record) = record {
        for directive in record.directives.iter() {
            match directive {
                PortableDocDirectiveV1::Param { authored_name, description } => {
                    params.push(json!({ "name": authored_name, "description": description }));
                }
                PortableDocDirectiveV1::TypeParam { authored_name, description } => {
                    type_params.push(json!({ "name": authored_name, "description": description }));
                }
                PortableDocDirectiveV1::Returns { description } => returns = Some(description.to_string()),
                PortableDocDirectiveV1::Raises { target, description } => {
                    let mut value = resolver.reference(target);
                    if let Some(object) = value.as_object_mut() {
                        object.insert("description".into(), json!(description));
                    }
                    raises.push(value);
                }
                PortableDocDirectiveV1::See { targets } => see_also.extend(targets.iter().map(|target| resolver.reference(target))),
            }
        }
    }
    let examples = record
        .map(|record| {
            record
                .examples
                .iter()
                .map(|example| {
                    let mode = example.mode.map(|mode| match mode {
                        phalcom_compiler_artifact::presentation::PortableDocExampleModeV1::Run => "run",
                        phalcom_compiler_artifact::presentation::PortableDocExampleModeV1::NoRun => "noRun",
                        phalcom_compiler_artifact::presentation::PortableDocExampleModeV1::CompileFail => "compileFail",
                        phalcom_compiler_artifact::presentation::PortableDocExampleModeV1::Ignore => "ignore",
                    });
                    let mut value = Map::new();
                    value.insert("code".into(), json!(example.source));
                    value.insert("language".into(), json!(example.language));
                    if let Some(mode) = mode {
                        value.insert("mode".into(), json!(mode));
                    }
                    Value::Object(value)
                })
                .collect()
        })
        .unwrap_or_default();
    (params, type_params, raises, returns, examples, see_also)
}

/// Preserves the presentation-owned graph and its semantic signature records.
fn signature_types(section: &phalcom_compiler_artifact::presentation::PresentationSectionV1) -> Result<Value, SiteError> {
    let page = SitePath::new("api-docs.json", 200)?;
    let mut roots: Vec<_> = section.type_roots.iter().collect();
    roots.sort_unstable();
    let mut facts: Vec<_> = section.type_facts.iter().collect();
    facts.sort_unstable_by(|a, b| (&a.owner, a.role, a.ordinal).cmp(&(&b.owner, b.role, b.ordinal)));
    let mut parameters: Vec<_> = section.parameters.iter().collect();
    parameters.sort_unstable_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
    let mut constraints: Vec<_> = section.constraints.iter().collect();
    constraints.sort_unstable_by(|a, b| (&a.owner, a.ordinal).cmp(&(&b.owner, b.ordinal)));
    let constraints = constraints.into_iter().map(|constraint| Ok(json!({
        "owner": api_entity_key(&constraint.owner, &page)?, "ordinal": constraint.ordinal, "kind": constraint.kind,
    }))).collect::<Result<Vec<Value>, SiteError>>()?;
    let roots = roots.into_iter().map(|root| Ok(json!({
        "owner": api_entity_key(&root.owner, &page)?, "role": root.role, "ordinal": root.ordinal, "value": root.value,
    }))).collect::<Result<Vec<Value>, SiteError>>()?;
    let facts = facts.into_iter().map(|fact| Ok(json!({
        "owner": api_entity_key(&fact.owner, &page)?, "role": fact.role, "ordinal": fact.ordinal, "knowledge": fact.knowledge,
    }))).collect::<Result<Vec<Value>, SiteError>>()?;
    let parameters = parameters.into_iter().map(|parameter| Ok(json!({
        "owner": api_entity_key(&parameter.owner, &page)?, "ordinal": parameter.ordinal, "local_name": parameter.local_name,
        "external_label": parameter.external_label, "rest": parameter.rest, "contract": parameter.contract,
    }))).collect::<Result<Vec<Value>, SiteError>>()?;
    Ok(json!({ "graph": section.type_graph, "roots": roots, "facts": facts, "parameters": parameters, "constraints": constraints }))
}

fn generate_bundle_from_api_surface(input: &SiteInput<'_>) -> Result<Bundle, SiteError> {
    let json_page = SitePath::new("api-docs.json", 200)?;
    let signatures_by_id: BTreeMap<&str, &PortableApiSignature> = input.section.signatures.iter().map(|s| (s.id.as_ref(), s)).collect();
    let records_by_owner: BTreeMap<PortableDocumentationOwnerV1, &PortableDocumentationRecordV1> =
        input.section.records.iter().map(|record| (record.owner.clone(), record)).collect();
    let mut owners: Vec<_> = input.section.records.iter().map(|record| record.owner.clone()).collect();
    for symbol in &input.section.symbols {
        owners.push(documentation_owner_for_api_entity(&symbol.entity));
        owners.extend(symbol.members.iter().map(|member| documentation_owner_for_api_entity(&member.entity)));
    }
    owners.sort();
    owners.dedup();
    let index = LinkIndex::build(owners.iter());
    let entity_targets = api_entity_target_index(input, &json_page)?;
    // Module symbols are not in the bundle's symbol list, so they are never link targets.
    let resolvable: BTreeSet<&str> = input
        .section
        .symbols
        .iter()
        .filter(|s| s.kind != PortableApiSymbolKind::Module)
        .map(|s| s.id.as_ref())
        .collect();

    let mut relationships_by_source: BTreeMap<&str, Vec<&phalcom_compiler_artifact::presentation::PortableApiRelationship>> = BTreeMap::new();
    for rel in &input.section.relationships {
        relationships_by_source.entry(rel.source.as_ref()).or_default().push(rel);
    }

    // Inverse edges are derived once from the canonical relationship list: a
    // superclass lists its direct subclasses, and a trait lists its conformers.
    let mut subclasses_by_superclass: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut conformers_by_trait: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    let mut subclasses_by_superclass_entity: BTreeMap<PortableApiEntityRefV1, BTreeMap<&str, PortableApiEntityRefV1>> = BTreeMap::new();
    let mut conformers_by_trait_entity: BTreeMap<PortableApiEntityRefV1, BTreeMap<&str, PortableApiEntityRefV1>> = BTreeMap::new();
    for rel in &input.section.relationships {
        match rel.kind {
            PortableApiRelationshipKind::Inherits => {
                subclasses_by_superclass.entry(rel.target.as_ref()).or_default().insert(rel.source.as_ref());
                subclasses_by_superclass_entity
                    .entry(rel.target_entity.clone())
                    .or_default()
                    .insert(rel.source.as_ref(), rel.source_entity.clone());
            }
            PortableApiRelationshipKind::ConformsTo => {
                conformers_by_trait.entry(rel.target.as_ref()).or_default().insert(rel.source.as_ref());
                conformers_by_trait_entity
                    .entry(rel.target_entity.clone())
                    .or_default()
                    .insert(rel.source.as_ref(), rel.source_entity.clone());
            }
            _ => {}
        }
    }

    let mut modules = Vec::new();
    let mut symbols: BTreeMap<String, Value> = BTreeMap::new();

    for sym in &input.section.symbols {
        if sym.kind == PortableApiSymbolKind::Module {
            let path_vec: Vec<&str> = sym.module.iter().map(|s| s.as_ref()).collect();
            let owner = documentation_owner_for_api_entity(&sym.entity);
            let record = records_by_owner.get(&owner).copied();
            let context = LinkContext::of(&owner);
            let resolver = ApiResolver {
                index: &index,
                context: &context,
                entity_targets: &entity_targets,
            };
            modules.push(json!({
                "path": path_vec,
                "identityKey": api_entity_key(&sym.entity, &json_page)?,
                "summary": record.and_then(|record| record.summary.as_deref()).or(sym.summary.as_deref()).unwrap_or_default(),
                "body": record.map(|record| resolver.markdown(&record.body_markdown)).unwrap_or_else(|| sym.body_markdown.as_deref().unwrap_or_default().to_owned()),
            }));
            continue;
        }

        let owner = documentation_owner_for_api_entity(&sym.entity);
        let record = records_by_owner.get(&owner).copied();
        let context = LinkContext::of(&owner);
        let resolver = ApiResolver {
            index: &index,
            context: &context,
            entity_targets: &entity_targets,
        };
        let (params, type_param_docs, raises, returns, examples, see_also) = record_documentation(record, &resolver);
        let body = record
            .map(|record| resolver.markdown(&record.body_markdown))
            .unwrap_or_else(|| sym.body_markdown.as_deref().unwrap_or_default().to_owned());

        let sig_val = match sym.signature_id.as_deref().and_then(|id| signatures_by_id.get(id)) {
            Some(sig) => format_api_tokens(&sig.tokens, &resolvable, &json_page)?,
            None => identifier(&sym.name),
        };

        let mut members_val = Vec::new();
        for m in sym.members.iter() {
            let member_owner = documentation_owner_for_api_entity(&m.entity);
            let member_record = records_by_owner.get(&member_owner).copied();
            let member_context = LinkContext::of(&member_owner);
            let member_resolver = ApiResolver {
                index: &index,
                context: &member_context,
                entity_targets: &entity_targets,
            };
            let (member_params, member_type_param_docs, member_raises, member_returns, member_examples, member_see_also) =
                record_documentation(member_record, &member_resolver);
            let (group, kind) = member_group_and_kind_api(m.kind, m.side);
            let m_sig = match m.signature_id.as_deref().and_then(|id| signatures_by_id.get(id)) {
                Some(sig) => format_api_tokens(&sig.tokens, &resolvable, &json_page)?,
                None => identifier(&m.name),
            };
            let side_str = m.side.map(|s| match s {
                PortableDocMemberSideV1::Instance => "instance",
                PortableDocMemberSideV1::Class => "class",
            });
            let mut m_obj = Map::new();
            m_obj.insert("identityKey".into(), json!(api_entity_key(&m.entity, &json_page)?));
            m_obj.insert("id".into(), json!(format!("{}#{}", sym.id, m.anchor)));
            m_obj.insert("anchor".into(), json!(m.anchor.as_ref()));
            m_obj.insert("group".into(), json!(group));
            m_obj.insert("kind".into(), json!(kind));
            if let Some(side) = side_str {
                m_obj.insert("side".into(), json!(side));
            }
            m_obj.insert("name".into(), json!(m.name.as_ref()));
            m_obj.insert("signature".into(), m_sig);
            m_obj.insert(
                "summary".into(),
                json!(
                    member_record
                        .and_then(|record| record.summary.as_deref())
                        .or(m.summary.as_deref())
                        .unwrap_or_default()
                ),
            );
            m_obj.insert(
                "body".into(),
                json!(
                    member_record.map(|record| member_resolver.markdown(&record.body_markdown)).unwrap_or_else(|| m
                        .body_markdown
                        .as_deref()
                        .unwrap_or_default()
                        .to_owned())
                ),
            );
            m_obj.insert("params".into(), json!(member_params));
            m_obj.insert("typeParamDocs".into(), json!(member_type_param_docs));
            m_obj.insert("raises".into(), json!(member_raises));
            m_obj.insert("examples".into(), json!(member_examples));
            m_obj.insert("seeAlso".into(), json!(member_see_also));
            if let Some(returns) = member_returns {
                m_obj.insert("returns".into(), json!(returns));
            }
            members_val.push(Value::Object(m_obj));
        }

        let mut rels_val = Vec::new();
        if let Some(rels) = relationships_by_source.get(sym.id.as_ref()) {
            for r in rels {
                rels_val.push(json!({
                    "source": r.source.as_ref(),
                    "target": r.target.as_ref(),
                    "kind": relationship_kind_name(r.kind),
                    "sourceEntityKey": api_entity_key(&r.source_entity, &json_page)?,
                    "targetEntityKey": api_entity_key(&r.target_entity, &json_page)?,
                }));
            }
        }

        let mut sym_obj = Map::new();
        sym_obj.insert("identityKey".into(), json!(api_entity_key(&sym.entity, &json_page)?));
        sym_obj.insert("id".into(), json!(sym.id.as_ref()));
        sym_obj.insert("module".into(), json!(sym.module.iter().map(|s| s.as_ref()).collect::<Vec<&str>>()));
        sym_obj.insert("name".into(), json!(sym.name.as_ref()));
        sym_obj.insert("kind".into(), json!(symbol_kind_name(sym.kind)));
        sym_obj.insert("typeParams".into(), json!(sym.type_params.iter().map(|s| s.as_ref()).collect::<Vec<&str>>()));
        sym_obj.insert("signature".into(), sig_val);
        sym_obj.insert(
            "summary".into(),
            json!(
                record
                    .and_then(|record| record.summary.as_deref())
                    .or(sym.summary.as_deref())
                    .unwrap_or_default()
            ),
        );
        sym_obj.insert("body".into(), json!(body));
        sym_obj.insert("params".into(), json!(params));
        sym_obj.insert("typeParamDocs".into(), json!(type_param_docs));
        sym_obj.insert("raises".into(), json!(raises));
        if let Some(returns) = returns {
            sym_obj.insert("returns".into(), json!(returns));
        }
        if let Some(sc) = &sym.superclass {
            sym_obj.insert("superclass".into(), json!(sc.as_ref()));
        }
        sym_obj.insert("conformances".into(), json!(sym.conformances.iter().map(|s| s.as_ref()).collect::<Vec<&str>>()));
        sym_obj.insert("subclasses".into(), json!(sorted_ids(&subclasses_by_superclass, sym.id.as_ref())));
        sym_obj.insert("implementedBy".into(), json!(sorted_ids(&conformers_by_trait, sym.id.as_ref())));
        let subclass_entity_keys = subclasses_by_superclass_entity
            .get(&sym.entity)
            .into_iter()
            .flat_map(|entities| entities.values())
            .map(|entity| api_entity_key(entity, &json_page))
            .collect::<Result<Vec<_>, _>>()?;
        let conformer_entity_keys = conformers_by_trait_entity
            .get(&sym.entity)
            .into_iter()
            .flat_map(|entities| entities.values())
            .map(|entity| api_entity_key(entity, &json_page))
            .collect::<Result<Vec<_>, _>>()?;
        sym_obj.insert("subclassEntityKeys".into(), json!(subclass_entity_keys));
        sym_obj.insert("implementedByEntityKeys".into(), json!(conformer_entity_keys));
        let superclass_entity_key = input
            .section
            .relationships
            .iter()
            .find(|rel| rel.source_entity == sym.entity && rel.kind == PortableApiRelationshipKind::Inherits)
            .map(|rel| api_entity_key(&rel.target_entity, &json_page))
            .transpose()?;
        if let Some(key) = superclass_entity_key {
            sym_obj.insert("superclassEntityKey".into(), json!(key));
        }
        let conformance_entity_keys = input
            .section
            .relationships
            .iter()
            .filter(|rel| rel.source_entity == sym.entity && rel.kind == PortableApiRelationshipKind::ConformsTo)
            .map(|rel| api_entity_key(&rel.target_entity, &json_page))
            .collect::<Result<Vec<_>, _>>()?;
        sym_obj.insert("conformanceEntityKeys".into(), json!(conformance_entity_keys));
        sym_obj.insert("relationships".into(), Value::Array(rels_val));
        sym_obj.insert("members".into(), Value::Array(members_val));
        sym_obj.insert("examples".into(), json!(examples));
        sym_obj.insert("seeAlso".into(), json!(see_also));

        symbols.insert(sym.id.to_string(), Value::Object(sym_obj));
    }

    let all_rels: Vec<Value> = input
        .section
        .relationships
        .iter()
        .map(|r| {
            Ok::<Value, SiteError>(json!({
                "source": r.source.as_ref(),
                "target": r.target.as_ref(),
                "kind": relationship_kind_name(r.kind),
                "sourceEntityKey": api_entity_key(&r.source_entity, &json_page)?,
                "targetEntityKey": api_entity_key(&r.target_entity, &json_page)?,
            }))
        })
        .collect::<Result<_, _>>()?;

    let graph = api_graph(&input.section.symbols, &all_rels, &input.package.name);
    let document = json!({
        "schema": BUNDLE_SCHEMA,
        "signatureTypes": signature_types(input.section)?,
        "package": { "name": input.package.name, "version": input.package.version, "summary": "", "readme": "" },
        "coverage": {
            "documented": input.section.coverage.documented_symbols,
            "total": input.section.coverage.total_symbols,
        },
        "modules": modules,
        "symbols": symbols.into_values().collect::<Vec<_>>(),
        "relationships": all_rels,
        "graph": graph,
    });
    let page = crate::path::SitePath::new("api-docs.json", 200)?;
    let mut json = serde_json::to_string_pretty(&document).map_err(|error| SiteError::Render {
        page,
        reason: error.to_string(),
    })?;
    json.push('\n');
    Ok(Bundle {
        json,
        omitted_implementations: 0,
    })
}

/// Projects `input` into an `ApiDocBundle`.
///
/// Fails like [`generate`](crate::generate()) on duplicate owners and over-long anchors.
pub fn generate_bundle(input: &SiteInput<'_>) -> Result<Bundle, SiteError> {
    if !input.section.symbols.is_empty() {
        return generate_bundle_from_api_surface(input);
    }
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
        "signatureTypes": signature_types(input.section)?,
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
