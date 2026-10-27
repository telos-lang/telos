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
    PortableApiBinderOwnerV1, PortableApiDeclarationShapeV1, PortableApiEntityRefV1, PortableApiGroupRoleV1, PortableApiMemberKindV1, PortableApiMutabilityV1,
    PortableApiReferenceKindV1, PortableApiReferenceV1, PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureElementV1, PortableApiSymbol,
    PortableApiSymbolKind, PortableApiTokenRoleV1, PortableDocDirectiveV1, PortableDocReferenceV1, PortableDocumentationOwnerV1, PortableDocumentationRecordV1,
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

/// `(group, kind, side)` of a member entry in the bundle vocabulary.
fn classify(entry: &Entry<'_>, group: MemberGroup) -> (&'static str, &'static str, Option<&'static str>) {
    let side = |side: StableDispatchSide| match side {
        StableDispatchSide::Instance => "instance",
        StableDispatchSide::Class => "class",
    };
    match (&entry.record.owner, group) {
        (PortableDocumentationOwnerV1::Callable(callable), _) => ("methods", "method", Some(side(callable.side))),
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

fn format_api_tokens(
    elements: &[PortableApiSignatureElementV1],
    references: &[PortableApiReferenceV1],
    route_by_entity: &BTreeMap<PortableApiEntityRefV1, String>,
    page: &SitePath,
) -> Result<Value, SiteError> {
    let values = elements
        .iter()
        .map(|element| {
            let mut map = Map::new();
            match element {
                PortableApiSignatureElementV1::Atom { role, text, reference, anchor } => {
                    let kind = match role {
                        PortableApiTokenRoleV1::Keyword => "keyword",
                        PortableApiTokenRoleV1::Declaration | PortableApiTokenRoleV1::Member => "identifier",
                        PortableApiTokenRoleV1::NominalType | PortableApiTokenRoleV1::Receiver => "type",
                        PortableApiTokenRoleV1::TypeParameter => "typeParameter",
                        PortableApiTokenRoleV1::Kind => "constraint",
                        PortableApiTokenRoleV1::Parameter => "parameter",
                        PortableApiTokenRoleV1::Mutability => "modifier",
                        PortableApiTokenRoleV1::Operator => "operator",
                        PortableApiTokenRoleV1::Punctuation => "punctuation",
                        PortableApiTokenRoleV1::Literal => "literal",
                        PortableApiTokenRoleV1::Text => "text",
                    };
                    map.insert("kind".into(), json!(kind));
                    map.insert("text".into(), json!(text.as_ref()));
                    if let Some(anchor) = anchor {
                        map.insert("anchor".into(), json!(anchor.as_ref()));
                    }
                    if let Some(index) = reference {
                        let reference = references.get(*index as usize).ok_or_else(|| SiteError::Render {
                            page: page.clone(),
                            reason: "signature reference is out of range".into(),
                        })?;
                        let key = api_entity_key(&reference.target, page)?;
                        map.insert("targetEntityKey".into(), json!(key));
                        map.insert("ref".into(), json!(key));
                        if let Some(route) = route_by_entity.get(&reference.target) {
                            map.insert("target".into(), json!(route));
                        }
                    }
                }
                PortableApiSignatureElementV1::GroupStart(role) => {
                    map.insert("kind".into(), json!("groupStart"));
                    map.insert("text".into(), json!(""));
                    map.insert(
                        "group".into(),
                        json!(match role {
                            PortableApiGroupRoleV1::Declaration => "declaration",
                            PortableApiGroupRoleV1::GenericParameters => "genericParameters",
                            PortableApiGroupRoleV1::Parameters => "parameters",
                            PortableApiGroupRoleV1::ReturnType => "returnType",
                            PortableApiGroupRoleV1::WhereClause => "whereClause",
                            PortableApiGroupRoleV1::Constraint => "constraint",
                            PortableApiGroupRoleV1::Member => "member",
                        }),
                    );
                }
                PortableApiSignatureElementV1::GroupEnd => {
                    map.insert("kind".into(), json!("groupEnd"));
                    map.insert("text".into(), json!(""));
                }
                PortableApiSignatureElementV1::Break { flat } => {
                    map.insert("kind".into(), json!("break"));
                    map.insert("text".into(), json!(flat.as_ref()));
                }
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
        PortableApiSymbolKind::Metaclass => "metaclass",
        PortableApiSymbolKind::Trait => "trait",
        PortableApiSymbolKind::Data => "data",
        PortableApiSymbolKind::TypeAlias => "alias",
        PortableApiSymbolKind::Constant => "constant",
        PortableApiSymbolKind::Function => "function",
    }
}

fn member_group_and_kind_api(kind: PortableApiMemberKindV1) -> (&'static str, &'static str) {
    match kind {
        PortableApiMemberKindV1::InstanceField => ("fields", "field"),
        PortableApiMemberKindV1::VariantField => ("fields", "variantField"),
        PortableApiMemberKindV1::ClassField => ("classFields", "field"),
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

#[derive(Default)]
struct DerivedIndexes {
    by_entity: BTreeMap<PortableApiEntityRefV1, String>,
    symbol_by_entity: BTreeMap<PortableApiEntityRefV1, usize>,
    relationships_from: BTreeMap<PortableApiEntityRefV1, Vec<usize>>,
    relationships_to: BTreeMap<PortableApiEntityRefV1, Vec<usize>>,
    superclass: BTreeMap<PortableApiEntityRefV1, PortableApiEntityRefV1>,
    subclasses: BTreeMap<PortableApiEntityRefV1, BTreeSet<PortableApiEntityRefV1>>,
    conformances: BTreeMap<PortableApiEntityRefV1, BTreeSet<PortableApiEntityRefV1>>,
    conformers: BTreeMap<PortableApiEntityRefV1, BTreeSet<PortableApiEntityRefV1>>,
    refinements: BTreeMap<PortableApiEntityRefV1, BTreeSet<PortableApiEntityRefV1>>,
    refined_by: BTreeMap<PortableApiEntityRefV1, BTreeSet<PortableApiEntityRefV1>>,
    metaclass: BTreeMap<PortableApiEntityRefV1, PortableApiEntityRefV1>,
    instance_class: BTreeMap<PortableApiEntityRefV1, PortableApiEntityRefV1>,
    implementations: BTreeMap<PortableApiEntityRefV1, BTreeSet<PortableApiEntityRefV1>>,
    overrides: BTreeMap<PortableApiEntityRefV1, BTreeSet<PortableApiEntityRefV1>>,
}

fn derive_indexes(
    symbols: &[PortableApiSymbol],
    relationships: &[phalcom_compiler_artifact::presentation::PortableApiRelationship],
) -> Result<DerivedIndexes, SiteError> {
    let page = SitePath::new("api-docs.json", 200)?;
    let mut indexes = DerivedIndexes::default();
    for (symbol_index, symbol) in symbols.iter().enumerate() {
        if symbol.kind != PortableApiSymbolKind::Module {
            if indexes.by_entity.insert(symbol.entity.clone(), symbol.id.to_string()).is_some() {
                return Err(SiteError::Render {
                    page,
                    reason: format!("duplicate API entity {:?}", symbol.entity),
                });
            }
            indexes.symbol_by_entity.insert(symbol.entity.clone(), symbol_index);
        }
        for member in symbol.members.iter() {
            let route = format!("{}#{}", symbol.id, member.anchor);
            if indexes.by_entity.insert(member.entity.clone(), route).is_some() {
                return Err(SiteError::Render {
                    page,
                    reason: format!("duplicate API entity {:?}", member.entity),
                });
            }
        }
    }
    for (relationship_index, relationship) in relationships.iter().enumerate() {
        indexes
            .relationships_from
            .entry(relationship.source_entity.clone())
            .or_default()
            .push(relationship_index);
        indexes
            .relationships_to
            .entry(relationship.target_entity.clone())
            .or_default()
            .push(relationship_index);
        match relationship.kind {
            PortableApiRelationshipKind::Inherits => {
                if indexes
                    .superclass
                    .insert(relationship.source_entity.clone(), relationship.target_entity.clone())
                    .is_some()
                {
                    return Err(SiteError::Render {
                        page,
                        reason: format!("multiple superclass edges for {:?}", relationship.source_entity),
                    });
                }
                indexes
                    .subclasses
                    .entry(relationship.target_entity.clone())
                    .or_default()
                    .insert(relationship.source_entity.clone());
            }
            PortableApiRelationshipKind::ConformsTo => {
                indexes
                    .conformances
                    .entry(relationship.source_entity.clone())
                    .or_default()
                    .insert(relationship.target_entity.clone());
                indexes
                    .conformers
                    .entry(relationship.target_entity.clone())
                    .or_default()
                    .insert(relationship.source_entity.clone());
            }
            PortableApiRelationshipKind::Refines => {
                indexes
                    .refinements
                    .entry(relationship.source_entity.clone())
                    .or_default()
                    .insert(relationship.target_entity.clone());
                indexes
                    .refined_by
                    .entry(relationship.target_entity.clone())
                    .or_default()
                    .insert(relationship.source_entity.clone());
            }
            PortableApiRelationshipKind::MetaclassOf => {
                if indexes
                    .metaclass
                    .insert(relationship.source_entity.clone(), relationship.target_entity.clone())
                    .is_some()
                {
                    return Err(SiteError::Render {
                        page,
                        reason: format!("multiple metaclass edges for {:?}", relationship.source_entity),
                    });
                }
                indexes
                    .instance_class
                    .insert(relationship.target_entity.clone(), relationship.source_entity.clone());
            }
            PortableApiRelationshipKind::Implements => {
                indexes
                    .implementations
                    .entry(relationship.source_entity.clone())
                    .or_default()
                    .insert(relationship.target_entity.clone());
            }
            PortableApiRelationshipKind::Overrides => {
                indexes
                    .overrides
                    .entry(relationship.source_entity.clone())
                    .or_default()
                    .insert(relationship.target_entity.clone());
            }
            PortableApiRelationshipKind::Contains
            | PortableApiRelationshipKind::Requires
            | PortableApiRelationshipKind::InstanceOf
            | PortableApiRelationshipKind::Subtypes => {}
        }
    }
    Ok(indexes)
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
        PortableApiRelationshipKind::MetaclassOf => "metaclassOf",
        PortableApiRelationshipKind::InstanceOf => "instanceOf",
        PortableApiRelationshipKind::Subtypes => "subtypes",
    }
}

/// Builds the explorer's navigable graph from the same canonical API symbols and relationships
/// used by declaration pages. The renderer receives no inferred links of its own.
fn api_graph(
    symbols: &[PortableApiSymbol],
    references: &BTreeMap<PortableApiEntityRefV1, PortableApiReferenceV1>,
    relationships: &[phalcom_compiler_artifact::presentation::PortableApiRelationship],
    indexes: &DerivedIndexes,
    package: &str,
    page: &SitePath,
) -> Result<Value, SiteError> {
    let mut counts_by_id = BTreeMap::<&str, BTreeMap<&str, usize>>::new();
    for symbol in symbols {
        let is_trait = symbol.kind == PortableApiSymbolKind::Trait;
        for member in symbol.members.iter() {
            let key = match member.kind {
                PortableApiMemberKindV1::InstanceField => "storage",
                PortableApiMemberKindV1::ClassField => "storage",
                PortableApiMemberKindV1::Variant => "variants",
                PortableApiMemberKindV1::Method if is_trait => "requirements",
                PortableApiMemberKindV1::Method if member.dispatch_side == Some(StableDispatchSide::Class) => "classMethods",
                PortableApiMemberKindV1::Method => "instanceMethods",
                PortableApiMemberKindV1::DataComponent => "components",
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
                PortableApiSymbolKind::Metaclass => "metaclass",
                PortableApiSymbolKind::Trait => "trait",
                PortableApiSymbolKind::Data => "data",
                PortableApiSymbolKind::TypeAlias => "alias",
                PortableApiSymbolKind::Module => return None,
                PortableApiSymbolKind::Function => "function",
                PortableApiSymbolKind::Constant => "constant",
            };
            let mut node = Map::new();
            node.insert("id".into(), json!(symbol.id));
            let identity_key = match api_entity_key(&symbol.entity, page) {
                Ok(key) => key,
                Err(_) => return None,
            };
            node.insert("identityKey".into(), json!(identity_key));
            node.insert("kind".into(), json!(kind));
            node.insert("displayName".into(), json!(symbol.name));
            node.insert("qualifiedName".into(), json!(symbol.id));
            node.insert("module".into(), json!(symbol.module));
            node.insert("package".into(), json!(package));
            if let Some(counts) = counts_by_id.get(symbol.id.as_ref()) {
                if !counts.is_empty() {
                    node.insert("counts".into(), json!(counts));
                }
            }
            match symbol.kind {
                PortableApiSymbolKind::Class => {
                    let headline = match &symbol.shape {
                        PortableApiDeclarationShapeV1::Class {
                            effective_superclass: Some(_), ..
                        } => indexes
                            .superclass
                            .get(&symbol.entity)
                            .and_then(|entity| references.get(entity))
                            .map(|reference| format!("is {}", reference.qualified_name)),
                        _ => None,
                    }
                    .unwrap_or_else(|| "class".into());
                    node.insert("headline".into(), json!(headline));
                }
                PortableApiSymbolKind::Trait => {
                    node.insert("headline".into(), json!("trait"));
                }
                PortableApiSymbolKind::Data => {
                    node.insert("headline".into(), json!("data declaration"));
                }
                PortableApiSymbolKind::TypeAlias => {
                    node.insert("headline".into(), json!("type alias"));
                }
                _ => {}
            }
            Some(Value::Object(node))
        })
        .collect::<Vec<_>>();
    let mut nodes = nodes;
    for reference in references.values() {
        let PortableApiEntityRefV1::Foundation(foundation) = &reference.target else {
            continue;
        };
        let display_name = api_entity_display_name(&reference.target);
        let mut node = Map::new();
        node.insert("id".into(), json!(display_name));
        node.insert("identityKey".into(), json!(api_entity_key(&reference.target, page)?));
        node.insert("kind".into(), json!("foundation"));
        node.insert("displayName".into(), json!(display_name));
        node.insert("qualifiedName".into(), json!(api_entity_qualified_name(&reference.target)));
        node.insert("module".into(), json!([]));
        node.insert("package".into(), json!(package));
        let lattice = match foundation {
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Any => Some("top"),
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Never => Some("bottom"),
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Dynamic => Some("outside"),
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Unit | phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Type => {
                None
            }
        };
        if let Some(lattice) = lattice {
            node.insert("lattice".into(), json!(lattice));
        }
        nodes.push(Value::Object(node));
    }
    nodes.sort_by(|left, right| left["id"].as_str().cmp(&right["id"].as_str()));

    let mut edges = relationships
        .iter()
        .filter(|edge| {
            matches!(
                edge.kind,
                PortableApiRelationshipKind::Inherits
                    | PortableApiRelationshipKind::ConformsTo
                    | PortableApiRelationshipKind::Refines
                    | PortableApiRelationshipKind::MetaclassOf
                    | PortableApiRelationshipKind::InstanceOf
                    | PortableApiRelationshipKind::Subtypes
            )
        })
        .map(|edge| {
            Ok(json!({
                "source": edge.source.as_ref(),
                "target": edge.target.as_ref(),
                "kind": relationship_kind_name(edge.kind),
                "sourceEntityKey": api_entity_key(&edge.source_entity, page)?,
                "targetEntityKey": api_entity_key(&edge.target_entity, page)?,
            }))
        })
        .collect::<Result<Vec<_>, SiteError>>()?;
    edges.sort_by(|left, right| {
        left["kind"]
            .as_str()
            .cmp(&right["kind"].as_str())
            .then_with(|| left["sourceEntityKey"].as_str().cmp(&right["sourceEntityKey"].as_str()))
            .then_with(|| left["targetEntityKey"].as_str().cmp(&right["targetEntityKey"].as_str()))
    });
    let has_lattice = nodes.iter().any(|node| node["lattice"].is_string());
    let mut modes = Vec::new();
    if edges.iter().any(|edge| edge["kind"] == "inherits") {
        modes.push("object");
    }
    if edges.iter().any(|edge| matches!(edge["kind"].as_str(), Some("conformsTo" | "refines"))) {
        modes.push("traits");
    }
    if edges.iter().any(|edge| edge["kind"] == "subtypes") || has_lattice {
        modes.push("lattice");
    }
    if !edges.is_empty() {
        modes.push("combined");
    }
    Ok(json!({ "nodes": nodes, "edges": edges, "modes": modes }))
}

fn api_shape(shape: &PortableApiDeclarationShapeV1, references: &[PortableApiReferenceV1], page: &SitePath) -> Result<Value, SiteError> {
    let entity_key = |index: u32| -> Result<String, SiteError> {
        references
            .get(index as usize)
            .ok_or_else(|| SiteError::Render {
                page: page.clone(),
                reason: format!("declaration shape reference {index} is out of range"),
            })
            .and_then(|reference| api_entity_key(&reference.target, page))
    };
    Ok(match shape {
        PortableApiDeclarationShapeV1::Module => json!({ "kind": "module" }),
        PortableApiDeclarationShapeV1::Class {
            effective_superclass,
            superclass_origin,
            metaclass,
        } => json!({
            "kind": "class",
            "effectiveSuperclass": effective_superclass.map(&entity_key).transpose()?,
            "superclassOrigin": match superclass_origin {
                phalcom_compiler_artifact::presentation::PortableApiSuperclassOriginV1::Explicit => "explicit",
                phalcom_compiler_artifact::presentation::PortableApiSuperclassOriginV1::ImplicitObject => "implicitObject",
                phalcom_compiler_artifact::presentation::PortableApiSuperclassOriginV1::Root => "root",
            },
            "metaclass": entity_key(*metaclass)?,
        }),
        PortableApiDeclarationShapeV1::Metaclass {
            instance_class,
            effective_superclass,
        } => json!({
            "kind": "metaclass", "instanceClass": entity_key(*instance_class)?, "effectiveSuperclass": entity_key(*effective_superclass)?,
        }),
        PortableApiDeclarationShapeV1::DataProduct => json!({ "kind": "dataProduct" }),
        PortableApiDeclarationShapeV1::DataSum => json!({ "kind": "dataSum" }),
        PortableApiDeclarationShapeV1::Trait { refines } => json!({
            "kind": "trait", "refines": refines.iter().map(|index| entity_key(*index)).collect::<Result<Vec<_>, _>>()?,
        }),
        PortableApiDeclarationShapeV1::TypeAlias => json!({ "kind": "typeAlias" }),
        PortableApiDeclarationShapeV1::Constant => json!({ "kind": "constant" }),
        PortableApiDeclarationShapeV1::Function => json!({ "kind": "function" }),
    })
}

fn search_tokens(values: &[&str]) -> Vec<String> {
    let mut tokens = BTreeSet::new();
    for value in values {
        tokens.extend(
            value
                .split(|character: char| !character.is_alphanumeric())
                .filter(|token| !token.is_empty())
                .map(str::to_lowercase),
        );
    }
    tokens.into_iter().collect()
}

fn api_entity_key(entity: &PortableApiEntityRefV1, page: &SitePath) -> Result<String, SiteError> {
    serde_json::to_string(entity).map_err(|error| SiteError::Render {
        page: page.clone(),
        reason: error.to_string(),
    })
}

fn documentation_owner_for_api_entity(entity: &PortableApiEntityRefV1) -> Option<PortableDocumentationOwnerV1> {
    Some(match entity {
        PortableApiEntityRefV1::Module(reference) => PortableDocumentationOwnerV1::Module(reference.clone()),
        PortableApiEntityRefV1::Declaration(reference) | PortableApiEntityRefV1::Metaclass(reference) => {
            PortableDocumentationOwnerV1::Declaration(reference.clone())
        }
        PortableApiEntityRefV1::Callable(reference) => PortableDocumentationOwnerV1::Callable(reference.clone()),
        PortableApiEntityRefV1::Field(reference) => PortableDocumentationOwnerV1::Field(reference.clone()),
        PortableApiEntityRefV1::DataComponent(reference) => PortableDocumentationOwnerV1::DataComponent(reference.clone()),
        PortableApiEntityRefV1::Variant(reference) => PortableDocumentationOwnerV1::Variant(reference.clone()),
        PortableApiEntityRefV1::VariantField(reference) => PortableDocumentationOwnerV1::VariantField(reference.clone()),
        PortableApiEntityRefV1::TypeMember(reference) => PortableDocumentationOwnerV1::TypeMember(reference.clone()),
        PortableApiEntityRefV1::StaticDomain(reference) => PortableDocumentationOwnerV1::StaticDomainDeclaration(reference.clone()),
        PortableApiEntityRefV1::StaticCase { domain, selector } => PortableDocumentationOwnerV1::StaticCase(domain.clone(), selector.clone()),
        PortableApiEntityRefV1::ModuleBinding { module, name } => PortableDocumentationOwnerV1::ModuleBinding(module.clone(), name.clone()),
        PortableApiEntityRefV1::AssociatedType { .. }
        | PortableApiEntityRefV1::TypeParameter {
            owner: PortableApiBinderOwnerV1::Declaration(_),
            ..
        }
        | PortableApiEntityRefV1::TypeParameter {
            owner: PortableApiBinderOwnerV1::Callable(_),
            ..
        }
        | PortableApiEntityRefV1::Foundation(_) => return None,
    })
}

fn api_entity_target_index(input: &SiteInput<'_>, page: &SitePath) -> Result<BTreeMap<(PageKey, Option<String>), String>, SiteError> {
    let mut targets = BTreeMap::new();
    for symbol in &input.section.symbols {
        let Some(owner) = documentation_owner_for_api_entity(&symbol.entity) else {
            continue;
        };
        let placement = place(&owner);
        targets.insert((placement.page.clone(), placement.anchor), api_entity_key(&symbol.entity, page)?);
        for member in symbol.members.iter() {
            targets.insert((placement.page.clone(), Some(member.anchor.to_string())), api_entity_key(&member.entity, page)?);
        }
    }
    Ok(targets)
}

fn api_reference_kind_name(entity: &PortableApiEntityRefV1, known_kinds: &BTreeMap<PortableApiEntityRefV1, &'static str>) -> &'static str {
    if let Some(kind) = known_kinds.get(entity) {
        return kind;
    }
    match entity {
        PortableApiEntityRefV1::Module(_) | PortableApiEntityRefV1::ModuleBinding { .. } => "module",
        PortableApiEntityRefV1::Declaration(_) => "declaration",
        PortableApiEntityRefV1::Metaclass(_) => "metaclass",
        PortableApiEntityRefV1::TypeParameter { .. } => "typeParameter",
        PortableApiEntityRefV1::Foundation(_) => "foundation",
        PortableApiEntityRefV1::Callable(_) => "method",
        PortableApiEntityRefV1::Field(_) => "field",
        PortableApiEntityRefV1::DataComponent(_) => "component",
        PortableApiEntityRefV1::Variant(_) => "variant",
        PortableApiEntityRefV1::VariantField(_) => "variantField",
        PortableApiEntityRefV1::AssociatedType { .. } => "associatedType",
        PortableApiEntityRefV1::TypeMember(_) => "typeMember",
        PortableApiEntityRefV1::StaticDomain(_) | PortableApiEntityRefV1::StaticCase { .. } => "staticCase",
    }
}

fn api_entity_display_name(entity: &PortableApiEntityRefV1) -> String {
    match entity {
        PortableApiEntityRefV1::Module(module) => module.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join("."),
        PortableApiEntityRefV1::Declaration(declaration) | PortableApiEntityRefV1::Metaclass(declaration) => {
            declaration.path.last().map_or("".to_owned(), |part| part.to_string())
        }
        PortableApiEntityRefV1::Callable(callable) => callable.selector.to_string(),
        PortableApiEntityRefV1::Field(field) => field.name.to_string(),
        PortableApiEntityRefV1::DataComponent(component) => format!("component {}", component.index),
        PortableApiEntityRefV1::Variant(variant) => variant.selector.to_string(),
        PortableApiEntityRefV1::VariantField(field) => format!("field {}", field.index),
        PortableApiEntityRefV1::AssociatedType { name, .. } => name.to_string(),
        PortableApiEntityRefV1::TypeMember(member) => member.selector.to_string(),
        PortableApiEntityRefV1::TypeParameter { index, .. } => format!("parameter {index}"),
        PortableApiEntityRefV1::StaticDomain(_) => "static domain".to_owned(),
        PortableApiEntityRefV1::StaticCase { selector, .. } => selector.to_string(),
        PortableApiEntityRefV1::ModuleBinding { name, .. } => name.to_string(),
        PortableApiEntityRefV1::Foundation(foundation) => match foundation {
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Any => "Any",
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Never => "Never",
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Unit => "Unit",
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Dynamic => "Dynamic",
            phalcom_compiler_artifact::presentation::PortableApiFoundationV1::Type => "Type",
        }
        .to_owned(),
    }
}

fn api_entity_qualified_name(entity: &PortableApiEntityRefV1) -> String {
    match entity {
        PortableApiEntityRefV1::Module(module) => module.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join("."),
        PortableApiEntityRefV1::Declaration(declaration) | PortableApiEntityRefV1::Metaclass(declaration) => {
            let module = declaration.module.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join(".");
            let path = declaration.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join(".");
            if module.is_empty() { path } else { format!("{module}.{path}") }
        }
        PortableApiEntityRefV1::Callable(callable) => {
            let owner = match &callable.owner {
                phalcom_type_meta::identity::StableCallableOwnerRef::Declaration(owner) => {
                    api_entity_qualified_name(&PortableApiEntityRefV1::Declaration(owner.clone()))
                }
                phalcom_type_meta::identity::StableCallableOwnerRef::Variant(owner) => {
                    api_entity_qualified_name(&PortableApiEntityRefV1::Variant(owner.clone()))
                }
                phalcom_type_meta::identity::StableCallableOwnerRef::Conformance(owner) => format!("conformance {}", owner.local_id),
            };
            format!("{owner}::{}", callable.selector)
        }
        PortableApiEntityRefV1::Field(field) => format!(
            "{}::{}",
            api_entity_qualified_name(&PortableApiEntityRefV1::Declaration(field.owner.clone())),
            field.name
        ),
        PortableApiEntityRefV1::DataComponent(component) => format!(
            "{}#{}",
            api_entity_qualified_name(&PortableApiEntityRefV1::Declaration(component.owner.clone())),
            component.index
        ),
        PortableApiEntityRefV1::Variant(variant) => format!(
            "{}::{}",
            api_entity_qualified_name(&PortableApiEntityRefV1::Declaration(variant.owner.clone())),
            variant.selector
        ),
        PortableApiEntityRefV1::VariantField(field) => format!(
            "{}#{}",
            api_entity_qualified_name(&PortableApiEntityRefV1::Variant(field.variant.clone())),
            field.index
        ),
        PortableApiEntityRefV1::AssociatedType { owner, name } => {
            format!("{}::{name}", api_entity_qualified_name(&PortableApiEntityRefV1::Declaration(owner.clone())))
        }
        PortableApiEntityRefV1::TypeMember(member) => format!(
            "{}::{}",
            api_entity_qualified_name(&PortableApiEntityRefV1::Declaration(member.owner.clone())),
            member.selector
        ),
        PortableApiEntityRefV1::TypeParameter { index, .. } => format!("type parameter {index}"),
        PortableApiEntityRefV1::StaticDomain(domain) => format!("{domain:?}"),
        PortableApiEntityRefV1::StaticCase { domain, selector } => format!("{domain:?}::{selector}"),
        PortableApiEntityRefV1::ModuleBinding { module, name } => {
            format!("{}::{name}", module.path.iter().map(|part| part.as_ref()).collect::<Vec<_>>().join("."))
        }
        PortableApiEntityRefV1::Foundation(foundation) => api_entity_display_name(&PortableApiEntityRefV1::Foundation(*foundation)),
    }
}

fn complete_references(section: &phalcom_compiler_artifact::presentation::PresentationSectionV1) -> BTreeMap<PortableApiEntityRefV1, PortableApiReferenceV1> {
    let mut references = section
        .references
        .iter()
        .cloned()
        .map(|reference| (reference.target.clone(), reference))
        .collect::<BTreeMap<_, _>>();
    let mut insert = |entity: &PortableApiEntityRefV1, display_name: String| {
        references.entry(entity.clone()).or_insert_with(|| PortableApiReferenceV1 {
            target: entity.clone(),
            display_name: display_name.into(),
            qualified_name: api_entity_qualified_name(entity).into(),
            kind: match entity {
                PortableApiEntityRefV1::Module(_) | PortableApiEntityRefV1::ModuleBinding { .. } => PortableApiReferenceKindV1::Module,
                PortableApiEntityRefV1::Declaration(_) | PortableApiEntityRefV1::Metaclass(_) => PortableApiReferenceKindV1::Declaration,
                PortableApiEntityRefV1::TypeParameter { .. } => PortableApiReferenceKindV1::TypeParameter,
                PortableApiEntityRefV1::Foundation(_) => PortableApiReferenceKindV1::Foundation,
                _ => PortableApiReferenceKindV1::Member,
            },
        });
    };
    for symbol in &section.symbols {
        insert(&symbol.entity, symbol.name.to_string());
        for member in symbol.members.iter() {
            insert(&member.entity, member.name.to_string());
        }
    }
    for relationship in &section.relationships {
        insert(&relationship.source_entity, api_entity_display_name(&relationship.source_entity));
        insert(&relationship.target_entity, api_entity_display_name(&relationship.target_entity));
    }
    references
}

fn reference_index(
    references: &BTreeMap<PortableApiEntityRefV1, PortableApiReferenceV1>,
    route_by_entity: &BTreeMap<PortableApiEntityRefV1, String>,
    known_kinds: &BTreeMap<PortableApiEntityRefV1, &'static str>,
    package: &str,
    page: &SitePath,
) -> Result<Vec<Value>, SiteError> {
    references
        .values()
        .map(|reference| {
            let id = api_entity_key(&reference.target, page)?;
            let state = if route_by_entity.contains_key(&reference.target) {
                "local"
            } else {
                "external"
            };
            let mut value = json!({
                "id": id,
                "displayName": reference.display_name,
                "qualifiedName": reference.qualified_name,
                "kind": api_reference_kind_name(&reference.target, known_kinds),
                "state": state,
            });
            if state == "local" {
                value["package"] = json!(package);
            }
            Ok(value)
        })
        .collect()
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

struct RecordDocumentationView {
    params: Vec<Value>,
    type_params: Vec<Value>,
    raises: Vec<Value>,
    returns: Option<String>,
    examples: Vec<Value>,
    see_also: Vec<Value>,
}

fn record_documentation(record: Option<&PortableDocumentationRecordV1>, resolver: &ApiResolver<'_>) -> RecordDocumentationView {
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
    RecordDocumentationView {
        params,
        type_params,
        raises,
        returns,
        examples,
        see_also,
    }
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
    let constraints = constraints
        .into_iter()
        .map(|constraint| {
            Ok(json!({
                "owner": api_entity_key(&constraint.owner, &page)?, "ordinal": constraint.ordinal, "kind": constraint.kind,
            }))
        })
        .collect::<Result<Vec<Value>, SiteError>>()?;
    let roots = roots
        .into_iter()
        .map(|root| {
            Ok(json!({
                "owner": api_entity_key(&root.owner, &page)?, "role": root.role, "ordinal": root.ordinal, "value": root.value,
            }))
        })
        .collect::<Result<Vec<Value>, SiteError>>()?;
    let facts = facts
        .into_iter()
        .map(|fact| {
            Ok(json!({
                "owner": api_entity_key(&fact.owner, &page)?, "role": fact.role, "ordinal": fact.ordinal, "knowledge": fact.knowledge,
            }))
        })
        .collect::<Result<Vec<Value>, SiteError>>()?;
    let parameters = parameters
        .into_iter()
        .map(|parameter| {
            Ok(json!({
                "owner": api_entity_key(&parameter.owner, &page)?, "ordinal": parameter.ordinal, "local_name": parameter.local_name,
                "external_label": parameter.external_label, "rest": parameter.rest, "contract": parameter.contract,
            }))
        })
        .collect::<Result<Vec<Value>, SiteError>>()?;
    Ok(json!({ "graph": section.type_graph, "roots": roots, "facts": facts, "parameters": parameters, "constraints": constraints }))
}

fn generate_bundle_from_api_surface(input: &SiteInput<'_>) -> Result<Bundle, SiteError> {
    let json_page = SitePath::new("api-docs.json", 200)?;
    let signatures_by_id: BTreeMap<&str, &PortableApiSignature> = input.section.signatures.iter().map(|s| (s.id.as_ref(), s)).collect();
    let records_by_owner: BTreeMap<PortableDocumentationOwnerV1, &PortableDocumentationRecordV1> =
        input.section.records.iter().map(|record| (record.owner.clone(), record)).collect();
    let mut owners: Vec<_> = input.section.records.iter().map(|record| record.owner.clone()).collect();
    for symbol in &input.section.symbols {
        if let Some(owner) = documentation_owner_for_api_entity(&symbol.entity) {
            owners.push(owner);
        }
        owners.extend(symbol.members.iter().filter_map(|member| documentation_owner_for_api_entity(&member.entity)));
    }
    owners.sort();
    owners.dedup();
    let index = LinkIndex::build(owners.iter());
    let entity_targets = api_entity_target_index(input, &json_page)?;
    let indexes = derive_indexes(&input.section.symbols, &input.section.relationships)?;
    let route_by_entity = indexes.by_entity.clone();
    let references = complete_references(input.section);
    let mut known_kinds = BTreeMap::new();
    for symbol in &input.section.symbols {
        let kind = match symbol.kind {
            PortableApiSymbolKind::Module => "module",
            PortableApiSymbolKind::Class => "class",
            PortableApiSymbolKind::Metaclass => "metaclass",
            PortableApiSymbolKind::Trait => "trait",
            PortableApiSymbolKind::Data => "data",
            PortableApiSymbolKind::TypeAlias => "alias",
            PortableApiSymbolKind::Constant => "constant",
            PortableApiSymbolKind::Function => "function",
        };
        known_kinds.insert(symbol.entity.clone(), kind);
        for member in symbol.members.iter() {
            let kind = match member.kind {
                PortableApiMemberKindV1::InstanceField | PortableApiMemberKindV1::ClassField => "field",
                PortableApiMemberKindV1::VariantField => "variantField",
                PortableApiMemberKindV1::DataComponent => "component",
                PortableApiMemberKindV1::Variant => "variant",
                PortableApiMemberKindV1::Constructor => "constructor",
                PortableApiMemberKindV1::Method => "method",
                PortableApiMemberKindV1::Operator => "operator",
                PortableApiMemberKindV1::Property => "property",
                PortableApiMemberKindV1::AssociatedType => "associatedType",
                PortableApiMemberKindV1::TypeMember => "typeMember",
                PortableApiMemberKindV1::StaticCase => "staticCase",
            };
            known_kinds.insert(member.entity.clone(), kind);
        }
    }
    let reference_index = reference_index(&references, &route_by_entity, &known_kinds, &input.package.name, &json_page)?;
    let all_rels = input
        .section
        .relationships
        .iter()
        .map(|relationship| {
            Ok::<Value, SiteError>(json!({
                "source": relationship.source.as_ref(),
                "target": relationship.target.as_ref(),
                "kind": relationship_kind_name(relationship.kind),
                "sourceEntityKey": api_entity_key(&relationship.source_entity, &json_page)?,
                "targetEntityKey": api_entity_key(&relationship.target_entity, &json_page)?,
            }))
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut modules = Vec::new();
    let mut symbols: BTreeMap<String, Value> = BTreeMap::new();
    let mut search_documents = Vec::new();

    for sym in &input.section.symbols {
        if sym.kind == PortableApiSymbolKind::Module {
            let path_vec: Vec<&str> = sym.module.iter().map(|s| s.as_ref()).collect();
            let Some(owner) = documentation_owner_for_api_entity(&sym.entity) else {
                continue;
            };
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

        let Some(owner) = documentation_owner_for_api_entity(&sym.entity) else {
            continue;
        };
        let record = records_by_owner.get(&owner).copied();
        let context = LinkContext::of(&owner);
        let resolver = ApiResolver {
            index: &index,
            context: &context,
            entity_targets: &entity_targets,
        };
        let documentation = record_documentation(record, &resolver);
        let body = record
            .map(|record| resolver.markdown(&record.body_markdown))
            .unwrap_or_else(|| sym.body_markdown.as_deref().unwrap_or_default().to_owned());

        let sig_val = match sym.signature_id.as_deref().and_then(|id| signatures_by_id.get(id)) {
            Some(sig) => format_api_tokens(&sig.elements, &input.section.references, &route_by_entity, &json_page)?,
            None => identifier(&sym.name),
        };

        let mut members_val = Vec::new();
        let members_to_render = if sym.kind == PortableApiSymbolKind::Metaclass {
            indexes
                .instance_class
                .get(&sym.entity)
                .and_then(|class| indexes.symbol_by_entity.get(class))
                .and_then(|symbol_index| input.section.symbols.get(*symbol_index))
                .map(|class| {
                    class
                        .members
                        .iter()
                        .filter(|member| member.dispatch_side == Some(StableDispatchSide::Class))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        } else {
            sym.members.iter().collect::<Vec<_>>()
        };
        for m in members_to_render {
            let member_owner = documentation_owner_for_api_entity(&m.entity);
            let member_record = member_owner.as_ref().and_then(|owner| records_by_owner.get(owner)).copied();
            let member_context = LinkContext::of(member_owner.as_ref().unwrap_or(&owner));
            let member_resolver = ApiResolver {
                index: &index,
                context: &member_context,
                entity_targets: &entity_targets,
            };
            let member_documentation = record_documentation(member_record, &member_resolver);
            let (group, kind) = member_group_and_kind_api(m.kind);
            let m_sig = match m.signature_id.as_deref().and_then(|id| signatures_by_id.get(id)) {
                Some(sig) => format_api_tokens(&sig.elements, &input.section.references, &route_by_entity, &json_page)?,
                None => identifier(&m.name),
            };
            let side_str = m.dispatch_side.map(|s| match s {
                StableDispatchSide::Instance => "instance",
                StableDispatchSide::Class => "class",
            });
            let mut m_obj = Map::new();
            m_obj.insert("identityKey".into(), json!(api_entity_key(&m.entity, &json_page)?));
            if let Some(parent) = &m.parent {
                m_obj.insert("parentEntityKey".into(), json!(api_entity_key(parent, &json_page)?));
            }
            m_obj.insert("id".into(), json!(format!("{}#{}", sym.id, m.anchor)));
            m_obj.insert("anchor".into(), json!(m.anchor.as_ref()));
            m_obj.insert("group".into(), json!(group));
            m_obj.insert("kind".into(), json!(kind));
            if let Some(side) = side_str {
                m_obj.insert("side".into(), json!(side));
            }
            m_obj.insert("name".into(), json!(m.name.as_ref()));
            m_obj.insert("signature".into(), m_sig);
            if let Some(mutability) = m.mutability {
                m_obj.insert(
                    "mutability".into(),
                    json!(match mutability {
                        PortableApiMutabilityV1::Immutable => "immutable",
                        PortableApiMutabilityV1::Mutable => "mutable",
                    }),
                );
            }
            if let Some(provenance) = m.type_provenance {
                let provenance = match provenance {
                    phalcom_compiler_artifact::presentation::PortableApiTypeProvenanceV1::Declared => "declared",
                    phalcom_compiler_artifact::presentation::PortableApiTypeProvenanceV1::CompilerInferred => "compilerInferred",
                    phalcom_compiler_artifact::presentation::PortableApiTypeProvenanceV1::TrustedNative => "trustedNative",
                    phalcom_compiler_artifact::presentation::PortableApiTypeProvenanceV1::Generated => "generated",
                    phalcom_compiler_artifact::presentation::PortableApiTypeProvenanceV1::Unknown => "unknown",
                    phalcom_compiler_artifact::presentation::PortableApiTypeProvenanceV1::Dynamic => "dynamic",
                };
                m_obj.insert("typeProvenance".into(), json!(provenance));
            }
            m_obj.insert(
                "flags".into(),
                json!({ "abstract": m.flags.is_abstract, "final": m.flags.is_final, "native": m.flags.is_native, "primitive": m.flags.is_primitive }),
            );
            if let Some(deprecated) = &m.deprecated {
                m_obj.insert("deprecated".into(), json!(deprecated.as_ref()));
            }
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
            m_obj.insert("params".into(), json!(member_documentation.params));
            m_obj.insert("typeParamDocs".into(), json!(member_documentation.type_params));
            m_obj.insert("raises".into(), json!(member_documentation.raises));
            m_obj.insert("examples".into(), json!(member_documentation.examples));
            m_obj.insert("seeAlso".into(), json!(member_documentation.see_also));
            if let Some(returns) = member_documentation.returns {
                m_obj.insert("returns".into(), json!(returns));
            }
            members_val.push(Value::Object(m_obj));
        }

        let rels_val = indexes
            .relationships_from
            .get(&sym.entity)
            .into_iter()
            .flatten()
            .map(|relationship_index| all_rels[*relationship_index].clone())
            .collect::<Vec<_>>();

        let mut sym_obj = Map::new();
        sym_obj.insert("identityKey".into(), json!(api_entity_key(&sym.entity, &json_page)?));
        sym_obj.insert("id".into(), json!(sym.id.as_ref()));
        sym_obj.insert("module".into(), json!(sym.module.iter().map(|s| s.as_ref()).collect::<Vec<&str>>()));
        sym_obj.insert("name".into(), json!(sym.name.as_ref()));
        sym_obj.insert("kind".into(), json!(symbol_kind_name(sym.kind)));
        sym_obj.insert("shape".into(), api_shape(&sym.shape, &input.section.references, &json_page)?);
        let type_params = match &sym.entity {
            PortableApiEntityRefV1::Declaration(owner) => {
                let mut parameters = input
                    .section
                    .references
                    .iter()
                    .filter_map(|reference| match &reference.target {
                        PortableApiEntityRefV1::TypeParameter {
                            owner: PortableApiBinderOwnerV1::Declaration(parameter_owner),
                            index,
                        } if parameter_owner == owner => Some((*index, reference.display_name.as_ref())),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                parameters.sort_unstable_by_key(|(index, _)| *index);
                parameters.into_iter().map(|(_, name)| name).collect::<Vec<_>>()
            }
            _ => Vec::new(),
        };
        sym_obj.insert("typeParams".into(), json!(type_params));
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
        sym_obj.insert("params".into(), json!(documentation.params));
        sym_obj.insert("typeParamDocs".into(), json!(documentation.type_params));
        sym_obj.insert("raises".into(), json!(documentation.raises));
        if let Some(returns) = documentation.returns {
            sym_obj.insert("returns".into(), json!(returns));
        }
        sym_obj.insert("relationships".into(), Value::Array(rels_val));
        let symbol_summary = record
            .and_then(|record| record.summary.as_deref())
            .or(sym.summary.as_deref())
            .unwrap_or_default();
        search_documents.push(json!({
            "id": sym.id.as_ref(),
            "kind": symbol_kind_name(sym.kind),
            "displayName": sym.name.as_ref(),
            "qualifiedName": sym.id.as_ref(),
            "module": sym.module.iter().map(|part| part.as_ref()).collect::<Vec<_>>(),
            "summary": symbol_summary,
            "tokens": search_tokens(&[sym.name.as_ref(), sym.id.as_ref(), symbol_summary]),
        }));
        for member in &members_val {
            let name = member["name"].as_str().unwrap_or_default();
            let kind = member["kind"].as_str().unwrap_or_default();
            let summary = member["summary"].as_str().unwrap_or_default();
            let id = member["id"].as_str().unwrap_or_default();
            let qualified_name = format!("{}#{}", sym.id, name);
            search_documents.push(json!({
                "id": id,
                "kind": kind,
                "displayName": name,
                "qualifiedName": qualified_name,
                "module": sym.module.iter().map(|part| part.as_ref()).collect::<Vec<_>>(),
                "memberOf": sym.id.as_ref(),
                "summary": summary,
                "tokens": search_tokens(&[name, sym.name.as_ref(), sym.id.as_ref(), summary]),
            }));
        }
        sym_obj.insert("members".into(), Value::Array(members_val));
        sym_obj.insert("examples".into(), json!(documentation.examples));
        sym_obj.insert("seeAlso".into(), json!(documentation.see_also));

        symbols.insert(sym.id.to_string(), Value::Object(sym_obj));
    }

    search_documents.sort_by(|left, right| left["id"].as_str().cmp(&right["id"].as_str()));
    let graph = api_graph(
        &input.section.symbols,
        &references,
        &input.section.relationships,
        &indexes,
        &input.package.name,
        &json_page,
    )?;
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
        "referenceIndex": reference_index,
        "searchDocuments": search_documents,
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
