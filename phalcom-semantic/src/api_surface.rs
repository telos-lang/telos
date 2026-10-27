//! Compiler-owned semantic API surface projection.
//!
//! Enumerates documentable declarations directly from the canonical semantic
//! snapshot and renders their headers through [`SemanticTypePresenter`], so
//! every type mention in a signature carries a typed reference-table entry.
//! Member projection (fields, callables, variants) is layered on top in the
//! member tasks of the Slice A roadmap.

use std::collections::BTreeMap;

use phalcom_common::modifier::ImplementationKind;
use phalcom_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiDeclarationShapeV1, PortableApiFoundationV1, PortableApiGroupRoleV1, PortableApiReferenceKindV1,
    PortableApiReferenceV1, PortableApiRelationship, PortableApiRelationshipKind, PortableApiSignature, PortableApiSignatureShapeV1,
    PortableApiSuperclassOriginV1, PortableApiSymbol, PortableApiSymbolKind, PortableApiTargetV1, PortableApiTokenRoleV1, PortableApiVisibility,
};
use phalcom_modules::ModuleId;

mod members;
mod metaclass;

use crate::documentation::DocumentationOwnerId;
use crate::identity::DeclarationId;
use crate::metadata::stable_identity::to_stable_declaration;
use crate::presentation::type_presenter::{
    BinderScope, ElementSink, ReferenceTableBuilder, SemanticTypePresenter, SignaturePresentationReport, declaration_reference_kind,
    format_qualified_declaration,
};
use crate::snapshot::SemanticSnapshot;
use crate::types::parameter::{GenericConstraint, GenericSignature, TypeTerm};
use crate::types::store::TypeData;

/// Product of projecting semantic authority into portable API data.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ApiSurfaceProjection {
    /// Canonical, deduplicated reference table; every `reference` index in
    /// `symbols` and `signatures` points into it.
    pub references: Vec<PortableApiReferenceV1>,
    /// Module and declaration symbols, sorted by id.
    pub symbols: Vec<PortableApiSymbol>,
    /// Rendered signatures, sorted by id.
    pub signatures: Vec<PortableApiSignature>,
    /// Typed relationships between symbols.
    pub relationships: Vec<PortableApiRelationship>,
    /// Number of symbols eligible for documentation coverage.
    pub total_eligible: usize,
    /// Presentation fallbacks encountered while rendering; clean means none.
    pub report: SignaturePresentationReport,
}

/// Interns the declaration reference for `decl` and returns its raw index.
fn declaration_ref(snapshot: &SemanticSnapshot, refs: &mut ReferenceTableBuilder, decl: &DeclarationId) -> u32 {
    let stable = to_stable_declaration(decl);
    refs.intern(PortableApiReferenceV1 {
        display_name: decl.name.clone(),
        qualified_name: format_qualified_declaration(&stable),
        kind: declaration_reference_kind(snapshot, decl),
        target: PortableApiTargetV1::Declaration(stable),
    })
}

/// Interns the metaclass reference for `decl` and returns its raw index.
fn metaclass_ref(refs: &mut ReferenceTableBuilder, decl: &DeclarationId) -> u32 {
    let stable = to_stable_declaration(decl);
    let qualified = format_qualified_declaration(&stable);
    refs.intern(PortableApiReferenceV1 {
        display_name: format!("{} class", decl.name).into(),
        qualified_name: format!("{qualified} class").into(),
        kind: PortableApiReferenceKindV1::Metaclass,
        target: PortableApiTargetV1::Metaclass(stable),
    })
}

/// Generic signature of a declaration, whichever table owns it.
pub(self) fn declaration_generics<'a>(snapshot: &'a SemanticSnapshot, decl: &DeclarationId) -> Option<&'a GenericSignature> {
    snapshot
        .declarations
        .get(decl)
        .and_then(|info| info.generic_signature.as_ref())
        .or_else(|| snapshot.trait_headers.get(decl).and_then(|header| header.generic_signature.as_ref()))
        .or_else(|| snapshot.enum_semantics.enum_info(decl).and_then(|info| info.generic_signature.as_ref()))
        .or_else(|| snapshot.data_semantics.get(decl).and_then(|info| info.generic_signature.as_ref()))
}

/// Traits a trait refines: its `Self |= Trait` generic constraints.
fn refined_traits(snapshot: &SemanticSnapshot, decl: &DeclarationId) -> Vec<DeclarationId> {
    let surface_generics = snapshot.trait_surfaces.get(decl).and_then(|surface| surface.generic_signature.as_ref());
    let Some(generics) = declaration_generics(snapshot, decl).or(surface_generics) else {
        return Vec::new();
    };
    let mut refined = Vec::new();
    for constraint in generics.constraints.iter() {
        let GenericConstraint::Conforms { subject, trait_ref } = constraint else {
            continue;
        };
        let owner = match subject {
            TypeTerm::SelfType(term) => Some(&term.owner),
            TypeTerm::Canonical(ty) => match snapshot.store.get(*ty) {
                TypeData::SelfType(term) => Some(&term.owner),
                _ => None,
            },
            TypeTerm::Infer(_) => None,
        };
        if owner == Some(decl) && !refined.contains(&trait_ref.declaration) {
            refined.push(trait_ref.declaration.clone());
        }
    }
    refined
}

/// Renders `keyword Name<params> [is Super] [where ...]` for one declaration.
fn declaration_header(
    snapshot: &SemanticSnapshot,
    decl: &DeclarationId,
    keyword: &str,
    superclass: Option<&DeclarationId>,
    refs: &mut ReferenceTableBuilder,
    report: &mut SignaturePresentationReport,
) -> Box<[phalcom_compiler_artifact::presentation::PortableApiSignatureElementV1]> {
    let generics = declaration_generics(snapshot, decl);
    let self_ref = declaration_ref(snapshot, refs, decl);
    let super_ref = superclass.map(|s| (s.name.clone(), declaration_ref(snapshot, refs, s)));

    let mut scope = BinderScope::empty();
    if let Some(generics) = generics {
        let owner = phalcom_compiler_artifact::presentation::PortableApiBinderOwnerV1::Declaration(to_stable_declaration(decl));
        scope.extend_from_generic_signature(owner, generics, &snapshot.store);
    }

    let mut sink = ElementSink::new();
    sink.group(PortableApiGroupRoleV1::Declaration, |sink| {
        let (implementation, is_primitive) = declaration_modifiers(snapshot, decl);
        if !implementation.is_phalcom() {
            sink.push_keyword(implementation.as_str());
            sink.push_space();
        }
        if is_primitive {
            sink.push_keyword("primitive");
            sink.push_space();
        }
        sink.push_keyword(keyword);
        sink.push_space();
        sink.push_token(PortableApiTokenRoleV1::Declaration, decl.name.clone(), Some(self_ref));
        let mut presenter = SemanticTypePresenter::new(&snapshot.store, snapshot, scope, refs, report);
        if let Some(generics) = generics {
            presenter.generic_parameters(generics, sink);
        }
        if let Some(alias) = snapshot.type_aliases.get(decl) {
            sink.push_space();
            sink.push_operator("=");
            sink.push_space();
            if let Some((source, annotation, binders)) = source_type_alias(snapshot, decl) {
                members::source_type_signature(sink, &source, &annotation, &binders);
            } else {
                presenter.type_id(alias.form, sink);
            }
        }
        if let Some((name, index)) = super_ref {
            sink.push_space();
            sink.push_keyword("is");
            sink.push_space();
            sink.push_token(PortableApiTokenRoleV1::NominalType, name, Some(index));
        }
        let mut where_sink = ElementSink::new();
        presenter.where_clause(generics, &mut where_sink);
        if !where_sink.is_empty() {
            sink.push_space();
            sink.extend(where_sink);
        }
    });
    sink.into_boxed_slice()
}

/// The source implementation modifier is presentation data: semantic shape detection alone
/// cannot distinguish `native data` and `intrinsic data` from their ordinary counterparts.
fn declaration_modifiers(snapshot: &SemanticSnapshot, decl: &DeclarationId) -> (ImplementationKind, bool) {
    snapshot
        .sources
        .get(&decl.module)
        .and_then(|unit| {
            unit.program.statements.iter().find_map(|statement| match statement {
                phalcom_ast::ast::Statement::Class(definition) if definition.name == decl.name.as_ref() => {
                    Some((definition.implementation, definition.is_primitive))
                }
                phalcom_ast::ast::Statement::Data(definition) if definition.name == decl.name.as_ref() => Some((definition.implementation, false)),
                phalcom_ast::ast::Statement::TypeDefinition(definition) if definition.name == decl.name.as_ref() => Some((definition.implementation, false)),
                #[allow(deprecated)]
                phalcom_ast::ast::Statement::TypeAlias(definition) if definition.name == decl.name.as_ref() => Some((definition.implementation, false)),
                _ => None,
            })
        })
        .unwrap_or((ImplementationKind::Phalcom, false))
}

fn source_type_alias(snapshot: &SemanticSnapshot, decl: &DeclarationId) -> Option<(String, phalcom_ast::ast::TypeAnnotation, Vec<String>)> {
    let unit = snapshot.sources.get(&decl.module)?;
    let definition = unit.program.statements.iter().find_map(|statement| match statement {
        phalcom_ast::ast::Statement::TypeDefinition(definition) if definition.name == decl.name.as_ref() => Some(definition),
        #[allow(deprecated)]
        phalcom_ast::ast::Statement::TypeAlias(definition) if definition.name == decl.name.as_ref() => Some(definition),
        _ => None,
    })?;
    let annotation = definition.type_form_body()?.clone();
    let binders = definition.generic_parameters().iter().map(|parameter| parameter.name.clone()).collect();
    Some((unit.text.to_string(), annotation, binders))
}

/// Projects module and declaration symbols from a compiler semantic snapshot.
pub fn build_api_surface(
    snapshot: &SemanticSnapshot,
    modules: &[ModuleId],
    retention: DocumentationRetentionV1,
    is_exported: &dyn Fn(&ModuleId, &str) -> bool,
) -> ApiSurfaceProjection {
    let mut symbols = Vec::new();
    let mut signatures = BTreeMap::<String, PortableApiSignature>::new();
    let mut relationships = Vec::new();
    let mut total_eligible = 0;
    let mut refs = ReferenceTableBuilder::new();
    let mut report = SignaturePresentationReport::new();
    let source_index = snapshot.source_index();
    // Proper types of the finite universe with their nominal parent, for the `Subtypes` lattice.
    let mut lattice: Vec<(PortableApiTargetV1, Option<PortableApiTargetV1>)> = Vec::new();

    for module_id in modules {
        let module_path = module_id.path.components().iter().map(|c| c.as_str().to_string()).collect::<Vec<_>>();
        let module_boxed = module_path.iter().map(|s| s.as_str().into()).collect::<Vec<Box<str>>>().into_boxed_slice();
        let module_id_str = module_path.join(".");

        let module_doc = snapshot.documentation.get(&DocumentationOwnerId::Module(module_id.clone()));
        if module_doc.is_some() || !module_id_str.is_empty() {
            total_eligible += 1;
            symbols.push(PortableApiSymbol {
                id: if module_id_str.is_empty() {
                    "root".into()
                } else {
                    module_id_str.clone().into()
                },
                module: module_boxed.clone(),
                name: module_path.last().cloned().unwrap_or_else(|| "root".into()).into(),
                kind: PortableApiSymbolKind::Module,
                shape: PortableApiDeclarationShapeV1::Module,
                visibility: PortableApiVisibility::Public,
                documented: module_doc.is_some(),
                signature_id: None,
                summary: module_doc.and_then(|d| d.summary.clone()),
                body_markdown: module_doc.map(|d| d.body_markdown.clone()),
                members: Box::new([]),
            });
        }

        let Some(source_module) = source_index.module(module_id) else {
            continue;
        };
        let module_stable = phalcom_type_meta::identity::StableDeclarationRef {
            module: crate::metadata::stable_identity::to_stable_module(module_id),
            path: Box::new([]),
        };
        let module_target = PortableApiTargetV1::Declaration(module_stable.clone());

        for decl_id in source_module.structure.declaration_sources.keys() {
            let decl_name = decl_id.name.as_ref();
            let exported = is_exported(module_id, decl_name);
            if retention == DocumentationRetentionV1::Public && !exported {
                continue;
            }
            total_eligible += 1;

            let symbol_id = if module_id_str.is_empty() {
                decl_name.to_string()
            } else {
                format!("{module_id_str}.{decl_name}")
            };
            let source_id = to_stable_declaration(decl_id);
            refs.intern(PortableApiReferenceV1 {
                display_name: module_path.last().cloned().unwrap_or_else(|| "root".into()).into(),
                qualified_name: format_qualified_declaration(&module_stable),
                kind: PortableApiReferenceKindV1::Module,
                target: module_target.clone(),
            });
            relationships.push(PortableApiRelationship {
                source: module_target.clone(),
                target: PortableApiTargetV1::Declaration(source_id.clone()),
                kind: PortableApiRelationshipKind::Contains,
            });
            let hierarchy_superclass = snapshot.hierarchy.superclass(decl_id);

            let (kind, shape, keyword) = if snapshot.trait_headers.get(decl_id).is_some() {
                let refined = refined_traits(snapshot, decl_id);
                let refines = refined.iter().map(|t| declaration_ref(snapshot, &mut refs, t)).collect::<Vec<_>>();
                for trait_decl in &refined {
                    relationships.push(PortableApiRelationship {
                        source: PortableApiTargetV1::Declaration(source_id.clone()),
                        target: PortableApiTargetV1::Declaration(to_stable_declaration(trait_decl)),
                        kind: PortableApiRelationshipKind::Refines,
                    });
                }
                (
                    PortableApiSymbolKind::Trait,
                    PortableApiDeclarationShapeV1::Trait {
                        refines: refines.into_boxed_slice(),
                    },
                    "trait",
                )
            } else if snapshot.type_aliases.get(decl_id).is_some() {
                (PortableApiSymbolKind::TypeAlias, PortableApiDeclarationShapeV1::TypeAlias, "type")
            } else if snapshot.enum_semantics.enum_info(decl_id).is_some() {
                (PortableApiSymbolKind::Data, PortableApiDeclarationShapeV1::DataSum, "data")
            } else if snapshot.data_semantics.get(decl_id).is_some() {
                (PortableApiSymbolKind::Data, PortableApiDeclarationShapeV1::DataProduct, "data")
            } else {
                let superclass = hierarchy_superclass;
                let origin = match superclass {
                    None => PortableApiSuperclassOriginV1::Root,
                    Some(_) if superclass_clause_written(snapshot, decl_id) => PortableApiSuperclassOriginV1::Explicit,
                    Some(_) => PortableApiSuperclassOriginV1::ImplicitObject,
                };
                let effective_superclass = superclass.map(|s| declaration_ref(snapshot, &mut refs, s));
                let metaclass = metaclass_ref(&mut refs, decl_id);
                (
                    PortableApiSymbolKind::Class,
                    PortableApiDeclarationShapeV1::Class {
                        effective_superclass,
                        superclass_origin: origin,
                        metaclass,
                    },
                    "class",
                )
            };
            // Only classes inherit; data and traits sit under Object implicitly.
            let superclass = if kind == PortableApiSymbolKind::Class { hierarchy_superclass } else { None };

            if matches!(kind, PortableApiSymbolKind::Class | PortableApiSymbolKind::Trait | PortableApiSymbolKind::Data) {
                lattice.push((
                    PortableApiTargetV1::Declaration(source_id.clone()),
                    superclass.map(|s| PortableApiTargetV1::Declaration(to_stable_declaration(s))),
                ));
            }
            if let Some(super_id) = superclass {
                relationships.push(PortableApiRelationship {
                    source: PortableApiTargetV1::Declaration(source_id.clone()),
                    target: PortableApiTargetV1::Declaration(to_stable_declaration(super_id)),
                    kind: PortableApiRelationshipKind::Inherits,
                });
            }
            if kind == PortableApiSymbolKind::Class && metaclass::has_class_object(decl_id, hierarchy_superclass) {
                relationships.push(PortableApiRelationship {
                    source: PortableApiTargetV1::Declaration(source_id.clone()),
                    target: PortableApiTargetV1::Metaclass(source_id.clone()),
                    kind: PortableApiRelationshipKind::MetaclassOf,
                });
            }
            for (_, contribution) in snapshot.conformance_index.iter() {
                if contribution.target.declaration() == decl_id {
                    declaration_ref(snapshot, &mut refs, &contribution.trait_ref.declaration);
                    relationships.push(PortableApiRelationship {
                        source: PortableApiTargetV1::Declaration(source_id.clone()),
                        target: PortableApiTargetV1::Declaration(to_stable_declaration(&contribution.trait_ref.declaration)),
                        kind: PortableApiRelationshipKind::ConformsTo,
                    });
                }
            }

            let decl_doc = snapshot.documentation.get(&DocumentationOwnerId::Declaration(decl_id.clone()));
            let sig_id: Box<str> = format!("sig:{symbol_id}").into();
            let elements = declaration_header(snapshot, decl_id, keyword, superclass, &mut refs, &mut report);
            signatures.insert(
                sig_id.to_string(),
                PortableApiSignature {
                    id: sig_id.clone(),
                    shape: PortableApiSignatureShapeV1::Declaration,
                    elements,
                },
            );

            let mut projector = members::MemberProjector {
                snapshot,
                owner: decl_id,
                symbol_id: &symbol_id,
                retention,
                refs: &mut refs,
                report: &mut report,
                signatures: &mut signatures,
                total_eligible: &mut total_eligible,
                members: Vec::new(),
                relationships: Vec::new(),
                next_parent: None,
            };
            projector.variants();
            projector.data_components();
            projector.associated_types();
            projector.trait_requirements();
            projector.surface_members();
            projector.implements();
            projector.append_data_shape_to_declaration(&sig_id);
            relationships.extend(projector.relationships);
            let members = projector.members;

            if kind == PortableApiSymbolKind::Class && metaclass::has_class_object(decl_id, hierarchy_superclass) {
                let visibility = if exported {
                    PortableApiVisibility::Public
                } else {
                    PortableApiVisibility::Internal
                };
                let projection = metaclass::metaclass_projection(snapshot, &mut refs, decl_id, hierarchy_superclass, &symbol_id, &module_boxed, visibility);
                relationships.extend(projection.relationships);
                signatures.insert(projection.signature.id.to_string(), projection.signature);
                symbols.push(projection.symbol);
            }

            symbols.push(PortableApiSymbol {
                id: symbol_id.into(),
                module: module_boxed.clone(),
                name: decl_name.into(),
                kind,
                shape,
                visibility: if exported {
                    PortableApiVisibility::Public
                } else {
                    PortableApiVisibility::Internal
                },
                documented: decl_doc.is_some(),
                signature_id: Some(sig_id),
                summary: decl_doc.and_then(|d| d.summary.clone()),
                body_markdown: decl_doc.map(|d| d.body_markdown.clone()),
                members: members.into_boxed_slice(),
            });
        }
    }

    if !lattice.is_empty() {
        // The bundle draws these as lattice nodes; `Dynamic` is interned so it can be shown as `outside`.
        for (foundation, name) in [
            (PortableApiFoundationV1::Any, "Any"),
            (PortableApiFoundationV1::Never, "Never"),
            (PortableApiFoundationV1::Dynamic, "Dynamic"),
        ] {
            refs.intern(PortableApiReferenceV1 {
                display_name: name.into(),
                qualified_name: name.into(),
                kind: PortableApiReferenceKindV1::Foundation,
                target: PortableApiTargetV1::Foundation(foundation),
            });
        }
    }
    relationships.extend(lattice_edges(&lattice));
    symbols.sort_by(|a, b| a.id.cmp(&b.id));
    relationships.sort();
    relationships.dedup();
    let mut signatures: Vec<PortableApiSignature> = signatures.into_values().collect();
    let references = refs.finish(&mut signatures, &mut symbols);

    ApiSurfaceProjection {
        references,
        symbols,
        signatures,
        relationships,
        total_eligible,
        report,
    }
}

/// The covering `Subtypes` edges of the finite proper-type universe (docsite spec 06 §6.1, OQ-4).
///
/// `nodes` pairs each published class, trait and data declaration with its nominal parent.
/// Class inheritance gives `Child <: Parent`; conformance gives no edge. A node with no
/// published parent sits directly under `Any`, and a node with no published subtype sits
/// directly over `Never`, so every edge is a cover. `Dynamic` is a gradual boundary, not a
/// proper type, and gets no edge.
fn lattice_edges(nodes: &[(PortableApiTargetV1, Option<PortableApiTargetV1>)]) -> Vec<PortableApiRelationship> {
    let published: std::collections::BTreeSet<&PortableApiTargetV1> = nodes.iter().map(|(node, _)| node).collect();
    let mut has_subtype = std::collections::BTreeSet::new();
    let mut edges = Vec::new();
    let any = PortableApiTargetV1::Foundation(PortableApiFoundationV1::Any);
    let never = PortableApiTargetV1::Foundation(PortableApiFoundationV1::Never);
    for (node, parent) in nodes {
        let target = match parent {
            Some(parent) if published.contains(parent) => {
                has_subtype.insert(parent);
                parent.clone()
            }
            _ => any.clone(),
        };
        edges.push(PortableApiRelationship {
            source: node.clone(),
            target,
            kind: PortableApiRelationshipKind::Subtypes,
        });
    }
    if !nodes.is_empty() {
        for (node, _) in nodes {
            if !has_subtype.contains(node) {
                edges.push(PortableApiRelationship {
                    source: never.clone(),
                    target: node.clone(),
                    kind: PortableApiRelationshipKind::Subtypes,
                });
            }
        }
    }
    edges
}

/// Whether the class declaration's source wrote an `is` clause.
///
/// The hierarchy only records the effective superclass, so `class A` and
/// `class A is Object` are indistinguishable there; the parsed program is
/// the only place that still tells them apart.
fn superclass_clause_written(snapshot: &SemanticSnapshot, decl_id: &DeclarationId) -> bool {
    snapshot.sources.get(&decl_id.module).is_some_and(|unit| {
        unit.program.statements.iter().any(
            |statement| matches!(statement, phalcom_ast::ast::Statement::Class(class) if class.name == decl_id.name.as_ref() && class.superclass.is_some()),
        )
    })
}
