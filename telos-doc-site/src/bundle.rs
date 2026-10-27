//! The `ApiDocBundle` projection (schema 2).
//!
//! A finished, renderer-ready view of the `PRESENTATION` records for `apps/telos-docs`: the
//! renderer never inspects source or resolves names (spec §4), so every link target is decided
//! here, through the same [`LinkIndex`] the static site uses. The projection is pure and
//! deterministic. Its shape is the zod schema in `apps/telos-docs/src/schema/api-docs.ts`.
//!
//! `PRESENTATION` records carry no type information, so a signature is the authored name or
//! selector as one identifier span and never contains a type link. Documented implementation
//! callables have no home in the schema yet and are counted in [`Bundle::omitted_implementations`].

use crate::doc_id::DocIds;
use crate::error::SiteError;
use crate::generate::SiteInput;
use crate::indexes::{Indexes, derive_indexes};
use crate::label::{OwnerKind, reference_label};
use crate::links::{LinkContext, LinkIndex, Resolution};
use crate::markdown::link_semantic_references;
use crate::model::{Entry, PageModel, SiteModel};
use crate::page::strip_summary;
use crate::placement::{MemberGroup, PageKey, Section};
use phalcom_compiler_artifact::presentation::{
    PortableApiDeclarationShapeV1, PortableApiFoundationV1, PortableApiGroupRoleV1, PortableApiMember, PortableApiMemberKindV1, PortableApiMutabilityV1,
    PortableApiReferenceKindV1, PortableApiReferenceV1, PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureElementV1, PortableApiSymbol,
    PortableApiSymbolKind, PortableApiTargetV1, PortableApiTokenRoleV1, PortableApiTypeProvenanceV1, PortableDocDirectiveV1, PortableDocMemberSideV1,
    PortableDocReferenceV1, PortableDocumentationOwnerV1, PortableDocumentationRecordV1, PresentationSectionV1,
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

#[derive(Default)]
struct ProjectedDirectives {
    params: Vec<Value>,
    type_params: Vec<Value>,
    returns: Option<String>,
    raises: Vec<Value>,
    see_also: Vec<Value>,
}

fn project_directives(record: Option<&PortableDocumentationRecordV1>, resolver: &Resolver<'_>) -> ProjectedDirectives {
    let mut projected = ProjectedDirectives::default();
    let Some(record) = record else { return projected };
    for directive in &record.directives {
        match directive {
            PortableDocDirectiveV1::Param { authored_name, description } => {
                projected.params.push(json!({
                    "name": authored_name,
                    "description": resolver.markdown(description),
                }));
            }
            PortableDocDirectiveV1::Returns { description } => projected.returns = Some(resolver.markdown(description)),
            PortableDocDirectiveV1::Raises { target, description } => {
                projected.raises.push(json!({
                    "reference": resolver.reference(target),
                    "description": resolver.markdown(description),
                }));
            }
            PortableDocDirectiveV1::TypeParam { authored_name, description } => {
                projected.type_params.push(json!({
                    "name": authored_name,
                    "description": resolver.markdown(description),
                }));
            }
            PortableDocDirectiveV1::See { targets } => {
                projected.see_also.extend(targets.iter().map(|target| resolver.reference(target)));
            }
        }
    }
    projected
}

fn project_record_directives(record: Option<&PortableDocumentationRecordV1>, index: &LinkIndex) -> ProjectedDirectives {
    let Some(record) = record else { return ProjectedDirectives::default() };
    let context = LinkContext::of(&record.owner);
    project_directives(Some(record), &Resolver { index, context: &context })
}

fn target_for_documentation_owner(owner: &PortableDocumentationOwnerV1) -> Option<PortableApiTargetV1> {
    match owner {
        PortableDocumentationOwnerV1::Declaration(declaration) => Some(PortableApiTargetV1::Declaration(declaration.clone())),
        PortableDocumentationOwnerV1::Callable(callable) => Some(PortableApiTargetV1::Callable(callable.clone())),
        PortableDocumentationOwnerV1::DataComponent(component) => Some(PortableApiTargetV1::DataComponent(component.clone())),
        PortableDocumentationOwnerV1::Variant(variant) => Some(PortableApiTargetV1::Variant(variant.clone())),
        PortableDocumentationOwnerV1::VariantField(field) => Some(PortableApiTargetV1::VariantField(field.clone())),
        _ => None,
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
    let directives = project_directives(Some(entry.record), resolver);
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
    value.insert("params".into(), json!(directives.params));
    value.insert("typeParamDocs".into(), json!(directives.type_params));
    value.insert("raises".into(), json!(directives.raises));
    value.insert("seeAlso".into(), json!(directives.see_also));
    if let Some(returns) = directives.returns {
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
    let directives = project_directives(record, &resolver);
    let mut type_params = Vec::new();
    let mut examples = Vec::new();
    if let Some(record) = record {
        for directive in &record.directives {
            match directive {
                PortableDocDirectiveV1::TypeParam { authored_name, .. } => type_params.push(authored_name.to_string()),
                PortableDocDirectiveV1::See { .. } => {}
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
    let mut projected = json!({
        "id": id,
        "module": module,
        "name": path.join("."),
        "kind": "declaration",
        "typeParams": type_params,
        "signature": identifier(&path.join(".")),
        "summary": summary_of(record),
        "body": body_of(record, &resolver),
        "params": directives.params,
        "typeParamDocs": directives.type_params,
        "raises": directives.raises,
        "members": members,
        "examples": examples,
        "seeAlso": directives.see_also,
    });
    if let Some(returns) = directives.returns {
        projected["returns"] = json!(returns);
    }
    projected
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
        "params": [],
        "raises": [],
        "members": [],
        "examples": entry.record.examples.iter().map(|example| json!({ "code": example.source })).collect::<Vec<_>>(),
        "seeAlso": [],
    }))
}

/// The bundle span kind a signature token role renders as.
fn token_kind_name(role: PortableApiTokenRoleV1) -> &'static str {
    match role {
        PortableApiTokenRoleV1::Keyword => "keyword",
        PortableApiTokenRoleV1::Declaration | PortableApiTokenRoleV1::Member | PortableApiTokenRoleV1::Receiver => "identifier",
        PortableApiTokenRoleV1::NominalType | PortableApiTokenRoleV1::Kind => "type",
        PortableApiTokenRoleV1::TypeParameter => "typeParameter",
        PortableApiTokenRoleV1::Parameter => "parameter",
        PortableApiTokenRoleV1::Mutability => "modifier",
        PortableApiTokenRoleV1::Operator => "operator",
        PortableApiTokenRoleV1::Punctuation => "punctuation",
        PortableApiTokenRoleV1::Literal => "literal",
        PortableApiTokenRoleV1::Space => "text",
    }
}

/// The symbol id of a declaration-level target; member-level targets have none.
fn target_symbol_id(target: &PortableApiTargetV1) -> Option<String> {
    match target {
        PortableApiTargetV1::Declaration(decl) | PortableApiTargetV1::Metaclass(decl) => {
            let module = decl.module.path.join(".");
            let path = decl.path.join(".");
            let id = match (module.is_empty(), path.is_empty()) {
                (true, _) => path,
                (false, true) => module,
                (false, false) => format!("{module}.{path}"),
            };
            Some(if matches!(target, PortableApiTargetV1::Metaclass(_)) {
                format!("{id}:class")
            } else {
                id
            })
        }
        _ => None,
    }
}

/// Flattens an element stream to spans. Groups and breaks stay as `groupStart`, `groupEnd` and
/// `break` spans so the renderer can wrap; a `break` reads as its flat text. A reference becomes a link only when the bundle publishes its target.
fn format_api_elements(
    elements: &[PortableApiSignatureElementV1],
    references: &[PortableApiReferenceV1],
    resolvable: &BTreeSet<&str>,
    ids: &DocIds,
    owner_id: Option<&str>,
) -> Value {
    Value::Array(
        elements
            .iter()
            .filter_map(|element| match element {
                PortableApiSignatureElementV1::Token { role, text, reference } => {
                    let mut map = Map::new();
                    map.insert("kind".into(), json!(token_kind_name(*role)));
                    map.insert("text".into(), json!(text.as_ref()));
                    // A bundle is self-contained: a target it does not publish (another
                    // package, or a Universe declaration the toolchain carries without
                    // documentation) is unlinked text, not a dangling link.
                    let referenced = reference.and_then(|index| references.get(index as usize));
                    // `ref` addresses the `referenceIndex` entry; every reference has one.
                    if let Some(id) = referenced.and_then(|reference| ids.of(&reference.target)) {
                        map.insert("ref".into(), json!(id));
                        if let Some(anchor) = owner_id.and_then(|owner| id.strip_prefix(&format!("{owner}#"))) {
                            map.insert("anchor".into(), json!(anchor));
                        }
                    }
                    let target = referenced
                        .and_then(|reference| target_symbol_id(&reference.target))
                        .filter(|id| resolvable.contains(id.as_str()));
                    if let Some(target) = target {
                        map.insert("target".into(), json!(target));
                    }
                    Some(Value::Object(map))
                }
                // Layout structure is kept so the renderer can wrap to its own width (spec 03 §7).
                PortableApiSignatureElementV1::Break { flat } => Some(json!({ "kind": "break", "text": flat.as_ref() })),
                PortableApiSignatureElementV1::GroupStart { role } => Some(json!({ "kind": "groupStart", "text": "", "group": group_role_name(*role) })),
                PortableApiSignatureElementV1::GroupEnd => Some(json!({ "kind": "groupEnd", "text": "" })),
            })
            .collect(),
    )
}

/// The wire name of a layout group role, as `wrap.ts` spells it.
fn group_role_name(role: PortableApiGroupRoleV1) -> &'static str {
    match role {
        PortableApiGroupRoleV1::Declaration => "declaration",
        PortableApiGroupRoleV1::GenericParameters => "genericParameters",
        PortableApiGroupRoleV1::GenericParameter => "genericParameter",
        PortableApiGroupRoleV1::Parameters => "parameters",
        PortableApiGroupRoleV1::Parameter => "parameter",
        PortableApiGroupRoleV1::Result => "result",
        PortableApiGroupRoleV1::WhereClause => "whereClause",
        PortableApiGroupRoleV1::Constraint => "constraint",
        PortableApiGroupRoleV1::ProductComponents => "productComponents",
        PortableApiGroupRoleV1::Component => "component",
        PortableApiGroupRoleV1::VariantList => "variantList",
        PortableApiGroupRoleV1::Variant => "variant",
        PortableApiGroupRoleV1::Payload => "payload",
        PortableApiGroupRoleV1::TypeArguments => "typeArguments",
        PortableApiGroupRoleV1::FunctionType => "functionType",
    }
}

/// The `referenceIndex` kind of a reference.
fn reference_kind_name(kind: PortableApiReferenceKindV1) -> &'static str {
    match kind {
        PortableApiReferenceKindV1::Module => "module",
        PortableApiReferenceKindV1::Class => "class",
        PortableApiReferenceKindV1::Metaclass => "metaclass",
        PortableApiReferenceKindV1::Trait => "trait",
        PortableApiReferenceKindV1::Data => "data",
        PortableApiReferenceKindV1::TypeAlias => "alias",
        PortableApiReferenceKindV1::Function => "function",
        PortableApiReferenceKindV1::Constant => "constant",
        PortableApiReferenceKindV1::Field => "field",
        PortableApiReferenceKindV1::DataComponent => "component",
        PortableApiReferenceKindV1::Variant => "variant",
        PortableApiReferenceKindV1::Method => "method",
        PortableApiReferenceKindV1::AssociatedType => "associatedType",
        PortableApiReferenceKindV1::TypeParameter => "typeParameter",
        PortableApiReferenceKindV1::Kind => "kind",
        PortableApiReferenceKindV1::Foundation => "foundation",
    }
}

/// The defining package of a reference target, when it names a declaration-owned entity.
fn defining_project(target: &PortableApiTargetV1) -> Option<&phalcom_type_meta::identity::StableProjectRef> {
    match target {
        PortableApiTargetV1::Declaration(d) | PortableApiTargetV1::Metaclass(d) | PortableApiTargetV1::AssociatedType { owner: d, .. } => {
            Some(&d.module.project)
        }
        _ => None,
    }
}

/// Longest `relationLine`; a hover card shows exactly one short relationship.
const RELATION_LINE_MAX: usize = 120;

/// The last path segment of a doc id: `collections.iteration.Iterator` becomes `Iterator`.
fn short_id(id: &str) -> &str {
    let id = id.rsplit("::").next().unwrap_or(id);
    id.rsplit('.').next().unwrap_or(id)
}

/// The one important relationship of a declaration, preformatted: its superclass, else the first
/// trait it conforms to, so a card reads `Subclass of Collection` or `Conforms to Iterator`.
fn relation_line(id: &str, derived: &Indexes) -> Option<String> {
    let line = if let Some(superclass) = derived.superclass.get(id) {
        format!("Subclass of {}", short_id(superclass))
    } else {
        format!("Conforms to {}", short_id(derived.conformances.get(id)?.iter().next()?))
    };
    Some(line.chars().take(RELATION_LINE_MAX).collect())
}

/// One `referenceIndex` entry per distinct doc id, sorted by id (spec 04 §3). Every reference a
/// signature token carries gets an entry: `local` when the bundle publishes the target,
/// otherwise `external`, which keeps both names and the defining package but links nowhere.
fn reference_index(
    section: &PresentationSectionV1,
    ids: &DocIds,
    resolvable: &BTreeSet<&str>,
    summaries: &BTreeMap<&str, &str>,
    compact: &dyn Fn(&str) -> Option<Value>,
    derived: &Indexes,
) -> Vec<Value> {
    let mut entries: BTreeMap<String, Value> = BTreeMap::new();
    for reference in &section.references {
        let Some(id) = ids.of(&reference.target) else { continue };
        let local = ids.is_published(&reference.target, resolvable);
        let mut entry = Map::new();
        entry.insert("id".into(), json!(id));
        entry.insert("displayName".into(), json!(reference.display_name.as_ref()));
        entry.insert("qualifiedName".into(), json!(reference.qualified_name.as_ref()));
        entry.insert("kind".into(), json!(reference_kind_name(reference.kind)));
        entry.insert("state".into(), json!(if local { "local" } else { "external" }));
        if let Some(project) = defining_project(&reference.target) {
            entry.insert("package".into(), json!(crate::doc_id::project_label(project)));
        }
        if local && let Some(summary) = summaries.get(id.as_str()).filter(|summary| !summary.is_empty()) {
            entry.insert("summary".into(), json!(summary));
        }
        if local {
            if let Some(signature) = compact(&id) {
                entry.insert("compactSignature".into(), signature);
            }
            if let Some(line) = relation_line(&id, derived) {
                entry.insert("relationLine".into(), json!(line));
            }
        }
        entries.entry(id).or_insert(Value::Object(entry));
    }
    entries.into_values().collect()
}

/// The documentation body without its leading summary paragraph, which the page shows on its own.
fn body_without_summary<'a>(body: Option<&'a str>, summary: Option<&str>) -> &'a str {
    match (body, summary) {
        (Some(body), Some(summary)) if !summary.is_empty() => strip_summary(body, summary),
        (Some(body), _) => body,
        (None, _) => "",
    }
}

/// One search document per symbol and member, sorted by doc id (spec 04 §9). `tokens` holds the
/// searchable names: the declaration, its members, and the type parameters of its header, so
/// search vocabulary equals link vocabulary.
fn search_documents(section: &PresentationSectionV1, signatures: &BTreeMap<&str, &PortableApiSignature>) -> Vec<Value> {
    let mut documents: BTreeMap<String, Value> = BTreeMap::new();
    for symbol in section.symbols.iter().filter(|s| s.kind != PortableApiSymbolKind::Module) {
        let mut tokens: BTreeSet<&str> = BTreeSet::new();
        tokens.insert(symbol.name.as_ref());
        tokens.extend(symbol.members.iter().map(|member| member.name.as_ref()));
        if let Some(signature) = symbol.signature_id.as_deref().and_then(|id| signatures.get(id)) {
            for element in signature.elements.iter() {
                if let PortableApiSignatureElementV1::Token {
                    role: PortableApiTokenRoleV1::TypeParameter,
                    text,
                    ..
                } = element
                {
                    tokens.insert(text.as_ref());
                }
            }
        }
        let module: Vec<&str> = symbol.module.iter().map(|part| part.as_ref()).collect();
        let mut document = Map::new();
        document.insert("id".into(), json!(symbol.id.as_ref()));
        document.insert("kind".into(), json!(symbol_kind_name(symbol)));
        document.insert("displayName".into(), json!(symbol.name.as_ref()));
        document.insert("qualifiedName".into(), json!(symbol.id.as_ref()));
        document.insert("module".into(), json!(module));
        if let Some(summary) = symbol.summary.as_deref().filter(|summary| !summary.is_empty()) {
            document.insert("summary".into(), json!(summary));
        }
        document.insert("tokens".into(), json!(tokens));
        documents.insert(symbol.id.to_string(), Value::Object(document));

        // A metaclass page re-homes members whose identity stays with the instance class.
        for member in symbol.members.iter().filter(|_| symbol.kind != PortableApiSymbolKind::Metaclass) {
            let id = format!("{}#{}", symbol.id, member.anchor);
            let (_, kind) = member_group_and_kind_api(member.kind);
            let mut document = Map::new();
            document.insert("id".into(), json!(id));
            document.insert("kind".into(), json!(kind));
            document.insert("displayName".into(), json!(member.name.as_ref()));
            document.insert("qualifiedName".into(), json!(format!("{}.{}", symbol.id, member.name)));
            document.insert("module".into(), json!(module));
            document.insert("memberOf".into(), json!(symbol.id.as_ref()));
            if let Some(summary) = member.summary.as_deref().filter(|summary| !summary.is_empty()) {
                document.insert("summary".into(), json!(summary));
            }
            document.insert("tokens".into(), json!([member.name.as_ref()]));
            documents.insert(id, Value::Object(document));
        }
    }
    documents.into_values().collect()
}

fn symbol_kind_name(symbol: &PortableApiSymbol) -> &'static str {
    match symbol.kind {
        PortableApiSymbolKind::Module => "module",
        PortableApiSymbolKind::Class => "class",
        PortableApiSymbolKind::Metaclass => "metaclass",
        PortableApiSymbolKind::Trait => "trait",
        PortableApiSymbolKind::Data if matches!(symbol.shape, PortableApiDeclarationShapeV1::DataSum) => "enum",
        PortableApiSymbolKind::Data => "data",
        PortableApiSymbolKind::TypeAlias => "alias",
        PortableApiSymbolKind::Function => "function",
        PortableApiSymbolKind::Constant => "constant",
    }
}

/// `(group, kind)` of a member in the bundle vocabulary. Variant payload fields are fields.
fn member_group_and_kind_api(kind: PortableApiMemberKindV1) -> (&'static str, &'static str) {
    match kind {
        PortableApiMemberKindV1::InstanceField | PortableApiMemberKindV1::ClassField | PortableApiMemberKindV1::VariantField => ("fields", "field"),
        PortableApiMemberKindV1::DataComponent => ("components", "component"),
        PortableApiMemberKindV1::Variant => ("variants", "variant"),
        PortableApiMemberKindV1::Constructor => ("constructors", "constructor"),
        PortableApiMemberKindV1::Method => ("methods", "method"),
        PortableApiMemberKindV1::Operator => ("operators", "operator"),
        PortableApiMemberKindV1::Property => ("properties", "property"),
        PortableApiMemberKindV1::AssociatedType => ("associatedTypes", "associatedType"),
        PortableApiMemberKindV1::TypeMember => ("typeMembers", "typeMember"),
        PortableApiMemberKindV1::StaticCase => ("staticCases", "staticCase"),
    }
}

/// The wire name of a relationship kind, or none when the bundle schema has no such edge.
fn relationship_kind_name(kind: PortableApiRelationshipKind) -> Option<&'static str> {
    Some(match kind {
        PortableApiRelationshipKind::Contains => "contains",
        PortableApiRelationshipKind::Inherits => "inherits",
        PortableApiRelationshipKind::ConformsTo => "conformsTo",
        PortableApiRelationshipKind::Refines => "refines",
        PortableApiRelationshipKind::Requires => "requires",
        PortableApiRelationshipKind::Implements => "implements",
        PortableApiRelationshipKind::Overrides => "overrides",
        PortableApiRelationshipKind::MetaclassOf => "metaclassOf",
        PortableApiRelationshipKind::InstanceOf => "instanceOf",
        PortableApiRelationshipKind::Subtypes => "subtypes",
    })
}

/// One member of a symbol page, owned by `owner` (the id its doc id is built from).
fn member_value(
    owner: &str,
    m: &PortableApiMember,
    spans: &dyn Fn(Option<&str>, &str, &str) -> Value,
    documentation: Option<&PortableDocumentationRecordV1>,
    doc_index: &LinkIndex,
) -> Value {
    let (group, kind) = member_group_and_kind_api(m.kind);
    let directives = project_record_directives(documentation, doc_index);
    let mut m_obj = Map::new();
    m_obj.insert("id".into(), json!(format!("{owner}#{}", m.anchor)));
    m_obj.insert("anchor".into(), json!(m.anchor.as_ref()));
    m_obj.insert("group".into(), json!(group));
    m_obj.insert("kind".into(), json!(kind));
    if let Some(side) = m.dispatch_side {
        m_obj.insert("side".into(), json!(if side == PortableDocMemberSideV1::Class { "class" } else { "instance" }));
    }
    m_obj.insert("name".into(), json!(m.name.as_ref()));
    m_obj.insert("signature".into(), spans(m.signature_id.as_deref(), &m.name, owner));
    m_obj.insert("summary".into(), json!(m.summary.as_deref().unwrap_or_default()));
    m_obj.insert("body".into(), json!(body_without_summary(m.body_markdown.as_deref(), m.summary.as_deref())));
    if let Some(deprecated) = &m.deprecated {
        m_obj.insert("deprecated".into(), json!(deprecated.as_ref()));
    }
    match m.mutability {
        Some(PortableApiMutabilityV1::Mutable) => m_obj.insert("mutability".into(), json!("mutable")),
        Some(PortableApiMutabilityV1::Immutable) => m_obj.insert("mutability".into(), json!("immutable")),
        None => None,
    };
    if let Some(provenance) = m.type_provenance {
        m_obj.insert(
            "typeProvenance".into(),
            json!(match provenance {
                PortableApiTypeProvenanceV1::Declared => "declared",
                PortableApiTypeProvenanceV1::CompilerInferred => "compilerInferred",
                PortableApiTypeProvenanceV1::TrustedNative => "trustedNative",
                PortableApiTypeProvenanceV1::Generated => "generated",
                PortableApiTypeProvenanceV1::Unknown => "unknown",
                PortableApiTypeProvenanceV1::Dynamic => "dynamic",
            }),
        );
    }
    m_obj.insert("params".into(), json!(directives.params));
    m_obj.insert("typeParamDocs".into(), json!(directives.type_params));
    m_obj.insert("raises".into(), json!(directives.raises));
    m_obj.insert("seeAlso".into(), json!(directives.see_also));
    if let Some(returns) = directives.returns {
        m_obj.insert("returns".into(), json!(returns));
    }
    Value::Object(m_obj)
}

/// The nonzero member counts of a graph node (spec 04 §7). `requirements` are a trait's methods.
fn member_counts(is_trait: bool, members: &[&PortableApiMember]) -> Map<String, Value> {
    let mut counts: BTreeMap<&str, u64> = BTreeMap::new();
    for m in members {
        let side_is_class = m.dispatch_side == Some(PortableDocMemberSideV1::Class);
        let key = match m.kind {
            PortableApiMemberKindV1::InstanceField | PortableApiMemberKindV1::ClassField => "storage",
            PortableApiMemberKindV1::DataComponent => "components",
            PortableApiMemberKindV1::Variant => "variants",
            PortableApiMemberKindV1::Method | PortableApiMemberKindV1::Operator if is_trait && !side_is_class => "requirements",
            PortableApiMemberKindV1::Method | PortableApiMemberKindV1::Operator if side_is_class => "classMethods",
            PortableApiMemberKindV1::Method | PortableApiMemberKindV1::Operator => "instanceMethods",
            _ => continue,
        };
        *counts.entry(key).or_default() += 1;
    }
    counts.into_iter().map(|(key, count)| (key.to_owned(), json!(count))).collect()
}

/// The explorer graph (spec 04 §7): the finite declared-and-foundational universe with the edges
/// between its nodes. `lattice` is what the compiler published; the renderer never decides it.
fn graph(
    input: &SiteInput<'_>,
    ids: &DocIds,
    resolvable: &BTreeSet<&str>,
    derived: &Indexes,
    counts: &BTreeMap<String, Map<String, Value>>,
    edges: &[Value],
) -> Value {
    let section = &input.section;
    let mut nodes: BTreeMap<String, Value> = BTreeMap::new();
    for symbol in section.symbols.iter().filter(|s| resolvable.contains(s.id.as_ref())) {
        let (kind, lattice, headline) = match (symbol.kind, &symbol.shape) {
            (PortableApiSymbolKind::Class, _) => (
                "class",
                Some("inside"),
                derived.superclass.get(symbol.id.as_ref()).map(|id| format!("is {}", short_id(id))),
            ),
            (PortableApiSymbolKind::Metaclass, _) => (
                "metaclass",
                None,
                derived.superclass.get(symbol.id.as_ref()).map(|id| format!("is {}", short_id(id))),
            ),
            (PortableApiSymbolKind::Trait, _) => ("trait", Some("inside"), Some("trait".to_owned())),
            (PortableApiSymbolKind::Data, PortableApiDeclarationShapeV1::DataSum) => ("data", Some("inside"), Some("data · sum".to_owned())),
            (PortableApiSymbolKind::Data, _) => ("data", Some("inside"), Some("data · product".to_owned())),
            (PortableApiSymbolKind::TypeAlias, _) => ("alias", None, Some("type alias".to_owned())),
            _ => continue,
        };
        let mut node = Map::new();
        node.insert("id".into(), json!(symbol.id.as_ref()));
        node.insert("kind".into(), json!(kind));
        node.insert("displayName".into(), json!(symbol.name.as_ref()));
        node.insert("qualifiedName".into(), json!(symbol.id.as_ref()));
        node.insert("module".into(), json!(symbol.module.iter().map(|part| part.as_ref()).collect::<Vec<&str>>()));
        node.insert("package".into(), json!(input.package.name));
        if let Some(counts) = counts.get(symbol.id.as_ref()).filter(|counts| !counts.is_empty()) {
            node.insert("counts".into(), Value::Object(counts.clone()));
        }
        if let Some(headline) = headline {
            node.insert("headline".into(), json!(headline));
        }
        if let Some(lattice) = lattice {
            node.insert("lattice".into(), json!(lattice));
        }
        nodes.insert(symbol.id.to_string(), Value::Object(node));
    }
    let has_lattice = section.relationships.iter().any(|rel| rel.kind == PortableApiRelationshipKind::Subtypes);
    if has_lattice {
        for (foundation, name, lattice) in [
            (PortableApiFoundationV1::Any, "Any", "top"),
            (PortableApiFoundationV1::Never, "Never", "bottom"),
            (PortableApiFoundationV1::Dynamic, "Dynamic", "outside"),
        ] {
            let Some(id) = ids.of(&PortableApiTargetV1::Foundation(foundation)) else {
                continue;
            };
            nodes.insert(
                id.clone(),
                json!({ "id": id, "kind": "foundation", "displayName": name, "qualifiedName": name, "module": [], "package": "builtin", "lattice": lattice }),
            );
        }
    }
    const GRAPH_KINDS: [&str; 6] = ["inherits", "conformsTo", "refines", "metaclassOf", "instanceOf", "subtypes"];
    let edges: Vec<&Value> = edges
        .iter()
        .filter(|edge| {
            GRAPH_KINDS.contains(&edge["kind"].as_str().unwrap_or_default())
                && nodes.contains_key(edge["source"].as_str().unwrap_or_default())
                && nodes.contains_key(edge["target"].as_str().unwrap_or_default())
        })
        .collect();
    json!({ "nodes": nodes.into_values().collect::<Vec<_>>(), "edges": edges, "modes": ["object", "lattice", "traits", "combined"] })
}

fn generate_bundle_from_api_surface(input: &SiteInput<'_>) -> Result<Bundle, SiteError> {
    let section = &input.section;
    let signatures_by_id: BTreeMap<&str, &PortableApiSignature> = section.signatures.iter().map(|s| (s.id.as_ref(), s)).collect();
    // Module symbols are not in the bundle's symbol list, so they are never link targets.
    let resolvable: BTreeSet<&str> = section
        .symbols
        .iter()
        .filter(|s| s.kind != PortableApiSymbolKind::Module)
        .map(|s| s.id.as_ref())
        .collect();
    let local_project = section.relationships.iter().find_map(|rel| match &rel.source {
        PortableApiTargetV1::Declaration(declaration) => Some(declaration.module.project.clone()),
        _ => None,
    });
    let ids = DocIds::new(local_project, &section.symbols);
    let doc_index = LinkIndex::build(section.records.iter().map(|record| &record.owner));
    let documentation_by_id: BTreeMap<String, &PortableDocumentationRecordV1> = section
        .records
        .iter()
        .filter_map(|record| {
            let target = target_for_documentation_owner(&record.owner)?;
            Some((ids.of(&target)?, record))
        })
        .collect();
    let spans = |signature_id: Option<&str>, fallback: &str, owner_id: &str| match signature_id.and_then(|id| signatures_by_id.get(id)) {
        Some(sig) => format_api_elements(&sig.elements, &section.references, &resolvable, &ids, Some(owner_id)),
        None => identifier(fallback),
    };

    // The signature a hover card previews: the defining symbol's or member's own element stream.
    let mut signature_of: BTreeMap<String, &str> = BTreeMap::new();
    for symbol in section.symbols.iter().filter(|s| s.kind != PortableApiSymbolKind::Module) {
        if let Some(signature) = symbol.signature_id.as_deref() {
            signature_of.insert(symbol.id.to_string(), signature);
        }
        for member in symbol.members.iter() {
            if let Some(signature) = member.signature_id.as_deref() {
                signature_of.insert(format!("{}#{}", symbol.id, member.anchor), signature);
            }
        }
    }
    let compact = |id: &str| {
        let signature = signatures_by_id.get(signature_of.get(id).copied()?)?;
        Some(format_api_elements(
            &signature.elements,
            &section.references,
            &resolvable,
            &ids,
            id.split('#').next(),
        ))
    };

    // Only edges between published declarations reach the bundle; member-level edges stay in the
    // artifact.
    let endpoint = |target: &PortableApiTargetV1| match target {
        PortableApiTargetV1::Declaration(_) | PortableApiTargetV1::Metaclass(_) => target_symbol_id(target).filter(|id| resolvable.contains(id.as_str())),
        PortableApiTargetV1::Foundation(_) => ids.of(target),
        _ => None,
    };
    let mut edges: Vec<(String, String, PortableApiRelationshipKind)> = Vec::new();
    for rel in &section.relationships {
        if let (Some(source), Some(target)) = (endpoint(&rel.source), endpoint(&rel.target)) {
            edges.push((source, target, rel.kind));
        }
    }

    // Canonical order (spec 04 §10): the section may list edges in any order.
    edges.sort_by(|a, b| (&a.0, &a.1, relationship_kind_name(a.2)).cmp(&(&b.0, &b.1, relationship_kind_name(b.2))));
    edges.dedup();
    let mut relationships_by_source: BTreeMap<&str, Vec<Value>> = BTreeMap::new();
    let mut all_rels = Vec::new();
    for (source, target, kind) in &edges {
        let Some(name) = relationship_kind_name(*kind) else { continue };
        let value = json!({ "source": source, "target": target, "kind": name });
        relationships_by_source.entry(source.as_str()).or_default().push(value.clone());
        all_rels.push(value);
    }
    // The inverse and derived maps come from one function over the raw edges (spec 04 §6).
    let derived = derive_indexes(&section.relationships, &ids);
    let sorted = |map: &BTreeMap<String, BTreeSet<String>>, id: &str| map.get(id).map(|set| set.iter().cloned().collect::<Vec<_>>()).unwrap_or_default();

    let classes: BTreeMap<&str, &PortableApiSymbol> = section.symbols.iter().map(|s| (s.id.as_ref(), s)).collect();
    let mut counts_by_symbol: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    let summaries: BTreeMap<&str, &str> = section
        .symbols
        .iter()
        .filter_map(|s| s.summary.as_deref().map(|summary| (s.id.as_ref(), summary)))
        .collect();
    let mut modules = Vec::new();
    let mut symbols: BTreeMap<String, Value> = BTreeMap::new();

    for sym in &section.symbols {
        if sym.kind == PortableApiSymbolKind::Module {
            let path_vec: Vec<&str> = sym.module.iter().map(|s| s.as_ref()).collect();
            modules.push(json!({
                "path": path_vec,
                "summary": sym.summary.as_deref().unwrap_or_default(),
                "body": sym.body_markdown.as_deref().unwrap_or_default(),
            }));
            continue;
        }

        let sig_val = spans(sym.signature_id.as_deref(), &sym.name, &sym.id);

        // A metaclass page lists the instance class's class-side members under their own ids.
        let (member_owner, mut sorted_members): (&str, Vec<&PortableApiMember>) = if sym.kind == PortableApiSymbolKind::Metaclass {
            let instance = sym.id.strip_suffix(":class").unwrap_or(&sym.id);
            let members = classes
                .get(instance)
                .map(|class| {
                    class
                        .members
                        .iter()
                        .filter(|m| m.dispatch_side == Some(PortableDocMemberSideV1::Class))
                        .collect()
                })
                .unwrap_or_default();
            (instance, members)
        } else {
            (sym.id.as_ref(), sym.members.iter().collect())
        };
        sorted_members.sort_by(|a, b| a.anchor.cmp(&b.anchor));
        counts_by_symbol.insert(sym.id.to_string(), member_counts(sym.kind == PortableApiSymbolKind::Trait, &sorted_members));
        let members_val: Vec<Value> = sorted_members
            .into_iter()
            .map(|m| {
                let documentation = ids.of(&m.id).and_then(|id| documentation_by_id.get(&id).copied());
                member_value(member_owner, m, &spans, documentation, &doc_index)
            })
            .collect();

        let id = sym.id.as_ref();
        let documentation = documentation_by_id.get(id).copied();
        let directives = project_record_directives(documentation, &doc_index);
        let mut sym_obj = Map::new();
        sym_obj.insert("id".into(), json!(id));
        sym_obj.insert("module".into(), json!(sym.module.iter().map(|s| s.as_ref()).collect::<Vec<&str>>()));
        sym_obj.insert("name".into(), json!(sym.name.as_ref()));
        sym_obj.insert("kind".into(), json!(symbol_kind_name(sym)));
        // Generic parameters are part of the signature element stream, not a separate list.
        sym_obj.insert("typeParams".into(), json!([]));
        sym_obj.insert("signature".into(), sig_val);
        sym_obj.insert("summary".into(), json!(sym.summary.as_deref().unwrap_or_default()));
        sym_obj.insert("body".into(), json!(body_without_summary(sym.body_markdown.as_deref(), sym.summary.as_deref())));
        sym_obj.insert("params".into(), json!(directives.params));
        sym_obj.insert("typeParamDocs".into(), json!(directives.type_params));
        sym_obj.insert("raises".into(), json!(directives.raises));
        sym_obj.insert("seeAlso".into(), json!(directives.see_also));
        if let Some(returns) = directives.returns {
            sym_obj.insert("returns".into(), json!(returns));
        }
        if let Some(sc) = derived.superclass.get(id) {
            sym_obj.insert("superclass".into(), json!(sc));
        }
        if let Some(metaclass) = derived.metaclass.get(id) {
            sym_obj.insert("metaclass".into(), json!(metaclass));
        }
        sym_obj.insert("conformances".into(), json!(sorted(&derived.conformances, id)));
        sym_obj.insert("subclasses".into(), json!(sorted(&derived.subclasses, id)));
        sym_obj.insert("implementedBy".into(), json!(sorted(&derived.implemented_by, id)));
        sym_obj.insert("relationships".into(), Value::Array(relationships_by_source.remove(id).unwrap_or_default()));
        sym_obj.insert("members".into(), Value::Array(members_val));
        sym_obj.insert("examples".into(), json!([]));

        symbols.insert(sym.id.to_string(), Value::Object(sym_obj));
    }

    modules.sort_by(|a, b| a["path"].to_string().cmp(&b["path"].to_string()));
    let document = json!({
        "schema": BUNDLE_SCHEMA,
        "package": { "name": input.package.name, "version": input.package.version, "summary": "", "readme": "" },
        "coverage": {
            "documented": input.section.coverage.documented_symbols,
            "total": input.section.coverage.total_symbols,
        },
        "modules": modules,
        "symbols": symbols.into_values().collect::<Vec<_>>(),
        "graph": graph(input, &ids, &resolvable, &derived, &counts_by_symbol, &all_rels),
        "relationships": all_rels,
        "referenceIndex": reference_index(section, &ids, &resolvable, &summaries, &compact, &derived),
        "searchDocuments": search_documents(section, &signatures_by_id),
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
