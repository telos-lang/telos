//! Member projection for [`super::build_api_surface`].
//!
//! Each member carries a typed semantic target, an anchor that encodes its
//! full selector, and a signature rendered through [`SemanticTypePresenter`].

use std::collections::BTreeMap;

use phalcom_common::modifier::Visibility;
use phalcom_common::selector::{Selector, SelectorBase, SelectorKind};
use phalcom_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiBinderOwnerV1, PortableApiFoundationV1, PortableApiGroupRoleV1, PortableApiMember, PortableApiMemberFlagsV1,
    PortableApiMemberKindV1, PortableApiMutabilityV1, PortableApiReferenceKindV1, PortableApiReferenceV1, PortableApiRelationship, PortableApiRelationshipKind,
    PortableApiSignature, PortableApiSignatureElementV1, PortableApiSignatureShapeV1, PortableApiTargetV1, PortableApiTokenRoleV1, PortableApiTypeProvenanceV1,
    PortableDocMemberSideV1,
};

use crate::data_semantics::{DataProductContribution, DataShape};
use crate::declaration_type::{DeclaredTypeFact, DeclaredTypeState};
use crate::dispatch::{CallableSemanticKind, CallableSignature};
use crate::documentation::DocumentationOwnerId;
use crate::enum_semantics::{AlgebraicCasePayloadKind, VariantInfo};
use crate::identity::{CallableId, DeclarationId, DispatchSide};
use crate::metadata::stable_identity::{
    to_stable_callable, to_stable_data_component, to_stable_declaration, to_stable_field, to_stable_variant, to_stable_variant_field,
};
use crate::presentation::type_presenter::{BinderScope, ElementSink, ReferenceTableBuilder, SemanticTypePresenter, SignaturePresentationReport};
use crate::snapshot::SemanticSnapshot;
use crate::types::evidence::TypeKnowledge;
use crate::types::id::TypeId;
use crate::types::parameter::GenericSignature;
use crate::types::store::TypeData;
use phalcom_common::modifier::ImplementationKind;

/// A type to render inside a member signature.
#[derive(Clone, Copy)]
enum TypeSource<'a> {
    /// Checker-derived knowledge; callable positions render anything but `Known` as `Any`, a
    /// stored field omits its `: T` (AT-STOR-5).
    Known(&'a TypeKnowledge),
    /// Source-declared type fact.
    Declared(&'a DeclaredTypeFact),
}

impl TypeSource<'_> {
    fn provenance(self) -> PortableApiTypeProvenanceV1 {
        match self {
            Self::Known(TypeKnowledge::Known(_)) => PortableApiTypeProvenanceV1::CompilerInferred,
            Self::Known(_) => PortableApiTypeProvenanceV1::Unknown,
            Self::Declared(fact) => match fact.state {
                DeclaredTypeState::Known(_) => PortableApiTypeProvenanceV1::Declared,
                DeclaredTypeState::Dynamic(_) => PortableApiTypeProvenanceV1::Dynamic,
                DeclaredTypeState::Unknown(_) => PortableApiTypeProvenanceV1::Unknown,
            },
        }
    }

    /// Whether no type is known: the checker has none, or the declaration's own type fact is unknown.
    fn is_unknown(self) -> bool {
        match self {
            Self::Known(knowledge) => !matches!(knowledge, TypeKnowledge::Known(_)),
            Self::Declared(fact) => matches!(fact.state, DeclaredTypeState::Unknown(_)),
        }
    }

    fn emit(self, presenter: &mut SemanticTypePresenter<'_>, sink: &mut ElementSink) {
        match self {
            Self::Known(TypeKnowledge::Known(evidence)) => presenter.type_id(evidence.ty(), sink),
            Self::Declared(DeclaredTypeFact {
                state: DeclaredTypeState::Known(term),
                ..
            }) => presenter.type_term(term, sink),
            Self::Declared(DeclaredTypeFact {
                state: DeclaredTypeState::Unknown(_),
                ..
            }) => {
                presenter.report.fallback_placeholders += 1;
                emit_any(presenter, sink);
            }
            _ => emit_any(presenter, sink),
        }
    }
}

fn emit_any(presenter: &mut SemanticTypePresenter<'_>, sink: &mut ElementSink) {
    let index = presenter.references.intern(PortableApiReferenceV1 {
        target: PortableApiTargetV1::Foundation(PortableApiFoundationV1::Any),
        display_name: "Any".into(),
        qualified_name: "Any".into(),
        kind: PortableApiReferenceKindV1::Foundation,
    });
    sink.push_token(PortableApiTokenRoleV1::NominalType, "Any", Some(index));
}

fn intern_member_reference(presenter: &mut SemanticTypePresenter<'_>, target: PortableApiTargetV1, name: &str, kind: PortableApiReferenceKindV1) -> u32 {
    presenter.references.intern(PortableApiReferenceV1 {
        target,
        display_name: name.into(),
        qualified_name: name.into(),
        kind,
    })
}

fn is_operator(name: &str) -> bool {
    name.chars().next().is_some_and(|c| !c.is_alphanumeric() && c != '_')
}

fn selector_name(selector: &Selector) -> String {
    match &selector.base {
        SelectorBase::Named(name) => name.clone(),
        SelectorBase::Subscript => "[]".to_string(),
    }
}

fn side_parts(side: DispatchSide) -> (PortableDocMemberSideV1, &'static str) {
    match side {
        DispatchSide::Instance => (PortableDocMemberSideV1::Instance, "instance"),
        DispatchSide::Class => (PortableDocMemberSideV1::Class, "class"),
    }
}

fn callable_source_modifiers(snapshot: &SemanticSnapshot, callable: &CallableId, native_fallback: bool) -> (ImplementationKind, bool) {
    let crate::identity::CallableOwnerId::Declaration(owner) = &callable.owner else {
        return (
            if native_fallback {
                ImplementationKind::Native
            } else {
                ImplementationKind::Phalcom
            },
            false,
        );
    };
    let source = snapshot.sources.get(&owner.module);
    let member = source.and_then(|unit| {
        unit.program.statements.iter().find_map(|statement| {
            let phalcom_ast::ast::Statement::Class(class) = statement else { return None };
            if class.name != owner.name.as_ref() {
                return None;
            }
            class.members.iter().find_map(|member| {
                use phalcom_ast::ast::ClassMember;
                let (name, is_static, kind, implementation, is_primitive, params) = match member {
                    ClassMember::Method(method) => (
                        method.name.as_str(),
                        method.is_static,
                        SelectorKind::Method,
                        method.implementation,
                        method.is_primitive,
                        method.params.as_slice(),
                    ),
                    ClassMember::Getter(getter) => (
                        getter.name.as_str(),
                        getter.is_static,
                        SelectorKind::Getter,
                        getter.implementation,
                        getter.is_primitive,
                        &[][..],
                    ),
                    ClassMember::Setter(setter) => (
                        setter.name.as_str(),
                        setter.is_static,
                        SelectorKind::Setter,
                        setter.implementation,
                        setter.is_primitive,
                        std::slice::from_ref(&setter.param),
                    ),
                    _ => return None,
                };
                let SelectorBase::Named(selector_name) = &callable.selector.base else {
                    return None;
                };
                if name != selector_name
                    || is_static != (callable.side == DispatchSide::Class)
                    || kind != callable.selector.kind
                    || params.len() != callable.selector.slots.len()
                {
                    return None;
                }
                let slots_match = params
                    .iter()
                    .zip(callable.selector.slots.iter())
                    .all(|(param, slot)| match (param.label.as_deref(), slot) {
                        (None, phalcom_common::selector::SelectorSlot::Positional) => true,
                        (Some(label), phalcom_common::selector::SelectorSlot::Label(slot_label)) => label == slot_label,
                        _ => false,
                    });
                slots_match.then_some((implementation, is_primitive))
            })
        })
    });
    member.map_or_else(
        || {
            (
                if native_fallback {
                    ImplementationKind::Native
                } else {
                    ImplementationKind::Phalcom
                },
                false,
            )
        },
        |modifiers| modifiers,
    )
}

fn source_data_definition<'a>(snapshot: &'a SemanticSnapshot, owner: &DeclarationId) -> Option<(&'a str, &'a phalcom_ast::ast::DataDef)> {
    let unit = snapshot.sources.get(&owner.module)?;
    let definition = unit.program.statements.iter().find_map(|statement| match statement {
        phalcom_ast::ast::Statement::Data(definition) if definition.name == owner.name.as_ref() => Some(definition),
        _ => None,
    })?;
    Some((&unit.text, definition))
}

fn source_component_type(snapshot: &SemanticSnapshot, owner: &DeclarationId, name: &str) -> Option<(String, phalcom_ast::ast::TypeAnnotation, Vec<String>)> {
    let (source, definition) = source_data_definition(snapshot, owner)?;
    let annotation = definition
        .product_shape()?
        .contributions()
        .iter()
        .find_map(|contribution| match contribution {
            phalcom_ast::ast::DataProductContributionSyntax::Component(component) if component.local_name == name => Some(component.annotation.clone()),
            _ => None,
        })?;
    let binders = definition.generic_parameters.iter().map(|parameter| parameter.name.clone()).collect();
    Some((source.to_owned(), annotation, binders))
}

fn source_variant_types(
    snapshot: &SemanticSnapshot,
    owner: &DeclarationId,
    name: &str,
) -> Option<(String, Vec<phalcom_ast::ast::TypeAnnotation>, Vec<String>)> {
    let (source, definition) = source_data_definition(snapshot, owner)?;
    let case = definition.sum_shape()?.cases.iter().find(|case| case.name == name)?;
    let annotations = match &case.payload {
        phalcom_ast::ast::CasePayloadSyntax::Tuple { parameters, .. } => parameters.iter().filter_map(|parameter| parameter.annotation.as_ref()?.as_type().cloned()).collect(),
        phalcom_ast::ast::CasePayloadSyntax::Record { components, .. } => components.iter().map(|component| component.annotation.clone()).collect(),
        phalcom_ast::ast::CasePayloadSyntax::Singleton => Vec::new(),
    };
    let binders = definition.generic_parameters.iter().map(|parameter| parameter.name.clone()).collect();
    Some((source.to_owned(), annotations, binders))
}

/// Retains the authored type expression where semantic normalization would erase an alias or
/// reinterpret an expansion operand. References still use the semantic presenter when the source
/// annotation is unavailable.
pub(super) fn source_type_signature(sink: &mut ElementSink, source: &str, annotation: &phalcom_ast::ast::TypeAnnotation, binders: &[String]) {
    let range = annotation.range;
    let Some(expression) = source.get(range.start..range.end) else { return };
    let mut chars = expression.char_indices().peekable();
    let mut pending_space = false;
    while let Some((start, ch)) = chars.next() {
        if ch.is_whitespace() {
            pending_space = true;
            continue;
        }
        if pending_space && !sink.is_empty() {
            sink.push_space();
        }
        pending_space = false;
        if ch == '_' || ch.is_alphabetic() {
            let mut end = start + ch.len_utf8();
            while let Some(&(next, next_ch)) = chars.peek() {
                if next_ch == '_' || next_ch.is_alphanumeric() {
                    chars.next();
                    end = next + next_ch.len_utf8();
                } else {
                    break;
                }
            }
            let text = &expression[start..end];
            let role = if text == "Self" {
                PortableApiTokenRoleV1::Receiver
            } else if binders.iter().any(|binder| binder == text) {
                PortableApiTokenRoleV1::TypeParameter
            } else {
                PortableApiTokenRoleV1::NominalType
            };
            sink.push_token(role, text, None);
            continue;
        }
        let two = expression.get(start..start + 2);
        let (text, role, consumed) = match two {
            Some("::") => ("::", PortableApiTokenRoleV1::Punctuation, 2),
            Some("->") => ("->", PortableApiTokenRoleV1::Operator, 2),
            _ if ch == '|' || ch == '*' => {
                let mut end = start + ch.len_utf8();
                while let Some(&(next, next_ch)) = chars.peek() {
                    if next_ch == ch {
                        chars.next();
                        end = next + next_ch.len_utf8();
                    } else {
                        break;
                    }
                }
                (expression.get(start..end).unwrap_or("*"), PortableApiTokenRoleV1::Operator, 1)
            }
            _ if ch.is_ascii_digit() => (expression.get(start..start + ch.len_utf8()).unwrap_or("0"), PortableApiTokenRoleV1::Literal, 1),
            _ => (expression.get(start..start + ch.len_utf8()).unwrap_or("?"), PortableApiTokenRoleV1::Punctuation, 1),
        };
        if consumed == 2 {
            chars.next();
        }
        sink.push_token(role, text, None);
    }
}

/// One callable parameter ready to render.
struct ParamView<'a> {
    label: &'a str,
    ty: TypeSource<'a>,
}

/// Shared state for projecting the members of one declaration.
pub(super) struct MemberProjector<'a> {
    pub snapshot: &'a SemanticSnapshot,
    pub owner: &'a DeclarationId,
    pub symbol_id: &'a str,
    pub retention: DocumentationRetentionV1,
    pub refs: &'a mut ReferenceTableBuilder,
    pub report: &'a mut SignaturePresentationReport,
    pub signatures: &'a mut BTreeMap<String, PortableApiSignature>,
    pub total_eligible: &'a mut usize,
    pub members: Vec<PortableApiMember>,
    pub relationships: Vec<PortableApiRelationship>,
    /// Parent of the next pushed member (variant fields), consumed by `push`.
    pub next_parent: Option<PortableApiTargetV1>,
}

impl<'a> MemberProjector<'a> {
    fn edge(&mut self, source: PortableApiTargetV1, target: PortableApiTargetV1, kind: PortableApiRelationshipKind) {
        self.relationships.push(PortableApiRelationship { source, target, kind });
    }

    /// Target of a callable, interning a method reference unless this declaration defines it.
    fn callable_endpoint(&mut self, callable: &CallableId) -> PortableApiTargetV1 {
        let target = PortableApiTargetV1::Callable(to_stable_callable(callable));
        if !self.members.iter().any(|m| m.id == target) {
            let owner = match &callable.owner {
                crate::identity::CallableOwnerId::Declaration(d) => d.name.to_string(),
                _ => String::new(),
            };
            let name = selector_name(&callable.selector);
            self.refs.intern(PortableApiReferenceV1 {
                target: target.clone(),
                qualified_name: if owner.is_empty() { name.clone() } else { format!("{owner}.{name}") }.into(),
                display_name: name.into(),
                kind: PortableApiReferenceKindV1::Method,
            });
        }
        target
    }

    /// Renders a signature with the owner's generics in scope and registers it.
    fn signature(
        &mut self,
        anchor: &str,
        shape: PortableApiSignatureShapeV1,
        build: impl FnOnce(&mut SemanticTypePresenter<'_>, &mut ElementSink),
    ) -> Box<str> {
        let id: Box<str> = format!("{}#{anchor}", self.symbol_id).into();
        let mut scope = BinderScope::empty();
        if let Some(generics) = super::declaration_generics(self.snapshot, self.owner) {
            scope.extend_from_generic_signature(
                PortableApiBinderOwnerV1::Declaration(to_stable_declaration(self.owner)),
                generics,
                &self.snapshot.store,
            );
        }
        let mut sink = ElementSink::new();
        {
            let mut presenter = SemanticTypePresenter::new(&self.snapshot.store, self.snapshot, scope, self.refs, self.report);
            build(&mut presenter, &mut sink);
        }
        self.signatures.insert(
            id.to_string(),
            PortableApiSignature {
                id: id.clone(),
                shape,
                elements: sink.into_boxed_slice(),
            },
        );
        id
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        id: PortableApiTargetV1,
        anchor: String,
        name: String,
        kind: PortableApiMemberKindV1,
        side: Option<PortableDocMemberSideV1>,
        mutability: Option<PortableApiMutabilityV1>,
        signature_id: Box<str>,
        provenance: PortableApiTypeProvenanceV1,
        flags: PortableApiMemberFlagsV1,
        doc: Option<&crate::documentation::DocumentationRecord>,
    ) {
        *self.total_eligible += 1;
        let parent = self.next_parent.take();
        let contains_source = parent
            .clone()
            .unwrap_or_else(|| PortableApiTargetV1::Declaration(to_stable_declaration(self.owner)));
        self.edge(contains_source, id.clone(), PortableApiRelationshipKind::Contains);
        self.members.push(PortableApiMember {
            id,
            anchor: anchor.into(),
            name: name.into(),
            kind,
            dispatch_side: side,
            mutability,
            parent,
            signature_id: Some(signature_id),
            type_provenance: Some(provenance),
            deprecated: None,
            flags,
            summary: doc.and_then(|d| d.summary.clone()),
            body_markdown: doc.map(|d| d.body_markdown.clone()),
        });
    }

    /// Enum variants, one anchored member each, in declaration order.
    pub fn variants(&mut self) {
        let snapshot = self.snapshot;
        let Some(info) = snapshot.enum_semantics.enum_info(self.owner) else {
            return;
        };
        for variant_id in info.variants.iter() {
            let Some(variant) = snapshot.enum_semantics.variant_info(variant_id) else {
                continue;
            };
            let name = selector_name(&variant_id.selector);
            let anchor = format!("{}:variant", variant_id.selector.encode());
            let variant_target = PortableApiTargetV1::Variant(to_stable_variant(variant_id));
            let source_types = source_variant_types(snapshot, self.owner, &name);
            let sig = self.signature(&anchor, PortableApiSignatureShapeV1::Variant, |p, sink| {
                let reference = intern_member_reference(p, variant_target.clone(), &name, PortableApiReferenceKindV1::Variant);
                variant_signature(p, sink, &name, variant, reference, source_types.as_ref())
            });
            let doc = snapshot.documentation.get(&DocumentationOwnerId::Variant(variant_id.clone()));
            self.push(
                PortableApiTargetV1::Variant(to_stable_variant(variant_id)),
                anchor,
                name,
                PortableApiMemberKindV1::Variant,
                None,
                None,
                sig,
                PortableApiTypeProvenanceV1::Declared,
                PortableApiMemberFlagsV1::default(),
                doc,
            );
            for (index, field) in variant.fields.iter().enumerate() {
                let anchor = format!("{}:variant:{index}", variant_id.selector.encode());
                let field_name = field.local_name.to_string();
                let source = TypeSource::Declared(&field.declared_type);
                let sig = self.signature(&anchor, PortableApiSignatureShapeV1::Component, |p, sink| {
                    component_signature(p, sink, &field_name, source)
                });
                let doc = snapshot.documentation.get(&DocumentationOwnerId::VariantField(field.id.clone()));
                self.next_parent = Some(variant_target.clone());
                self.push(
                    PortableApiTargetV1::VariantField(to_stable_variant_field(&field.id)),
                    anchor,
                    field_name,
                    PortableApiMemberKindV1::VariantField,
                    None,
                    Some(PortableApiMutabilityV1::Immutable),
                    sig,
                    source.provenance(),
                    PortableApiMemberFlagsV1::default(),
                    doc,
                );
            }
        }
    }

    /// Stored components of a product data declaration.
    pub fn data_components(&mut self) {
        let snapshot = self.snapshot;
        let Some(info) = snapshot.data_semantics.get(self.owner) else {
            return;
        };
        let shape = info.shape;
        for component in info.components.iter() {
            let anchor = format!("{}:field", component.local_name);
            let name = component.local_name.to_string();
            let source = TypeSource::Declared(&component.declared_type);
            let external_label = component.external_label.as_deref();
            let target = PortableApiTargetV1::DataComponent(to_stable_data_component(&component.id));
            let source_type = source_component_type(snapshot, self.owner, &name);
            let sig = self.signature(&anchor, PortableApiSignatureShapeV1::Component, |p, sink| {
                let reference = intern_member_reference(p, target.clone(), &name, PortableApiReferenceKindV1::DataComponent);
                data_component_signature(p, sink, &name, external_label, shape, source, reference, source_type.as_ref())
            });
            let doc = snapshot.documentation.get(&DocumentationOwnerId::DataComponent(component.id.clone()));
            self.push(
                PortableApiTargetV1::DataComponent(to_stable_data_component(&component.id)),
                anchor,
                name,
                PortableApiMemberKindV1::DataComponent,
                None,
                Some(PortableApiMutabilityV1::Immutable),
                sig,
                source.provenance(),
                PortableApiMemberFlagsV1::default(),
                doc,
            );
        }
    }

    /// Combines the semantic header with the declaration's ordered data shape so the renderer can
    /// show one complete, linked declaration instead of a header plus a detached member section.
    pub fn append_data_shape_to_declaration(&mut self, declaration_signature_id: &str) {
        let Some(declaration) = self.signatures.get(declaration_signature_id).cloned() else {
            return;
        };
        let mut body = ElementSink::new();
        let mut inline = false;
        let source_product = source_data_definition(self.snapshot, self.owner).map(|(source, definition)| {
            (
                source.to_owned(),
                definition.generic_parameters.iter().map(|parameter| parameter.name.clone()).collect::<Vec<_>>(),
                definition.product_shape().map(|shape| shape.contributions().to_vec()).unwrap_or_default(),
            )
        });

        if let Some(info) = self.snapshot.data_semantics.get(self.owner) {
            let (open, close, role) = match info.shape {
                DataShape::Tuple => ("(", ")", PortableApiGroupRoleV1::Parameters),
                DataShape::Record => ("{", "}", PortableApiGroupRoleV1::ProductComponents),
            };
            inline = info.shape == DataShape::Tuple;
            body.group(role, |body| {
                body.push_punctuation(open);
                if !inline {
                    body.break_flat("\n");
                }
                let mut first = true;
                for (index, contribution) in info.shape_template.contributions.iter().enumerate() {
                    if !first {
                        body.push_punctuation(",");
                        body.break_flat(if inline { " " } else { "\n" });
                    }
                    first = false;
                    match contribution {
                        DataProductContribution::Component(component) => {
                            let target = PortableApiTargetV1::DataComponent(to_stable_data_component(&component.id));
                            self.append_member_signature(body, &target);
                        }
                        DataProductContribution::Expansion(expansion) => {
                            let mode = expansion.mode;
                            let operand = &expansion.operand;
                            let source_operand = source_product.as_ref().and_then(|(source, binders, contributions)| {
                                match contributions.get(index)? {
                                    phalcom_ast::ast::DataProductContributionSyntax::Expansion(expansion) => {
                                        Some((source.as_str(), expansion.operand.clone(), binders.as_slice()))
                                    }
                                    _ => None,
                                }
                            });
                            let signature_id = self.signature(
                                &format!("{}#shape-expansion:{}", self.symbol_id, body.len()),
                                PortableApiSignatureShapeV1::Component,
                                |presenter, sink| {
                                    sink.group(PortableApiGroupRoleV1::Component, |sink| {
                                        sink.push_operator(match mode {
                                            phalcom_ast::ast::ExpansionMode::Positional => "*",
                                            phalcom_ast::ast::ExpansionMode::Labeled => "**",
                                            phalcom_ast::ast::ExpansionMode::Complete => "***",
                                        });
                                        if let Some((source, annotation, binders)) = source_operand {
                                            source_type_signature(sink, source, &annotation, binders);
                                        } else if let DeclaredTypeState::Known(term) = &operand.state {
                                            presenter.type_term(term, sink);
                                        }
                                    });
                                },
                            );
                            if let Some(signature) = self.signatures.get(signature_id.as_ref()) {
                                body.extend_elements(&signature.elements);
                            }
                        }
                    }
                }
                if !inline {
                    body.break_flat("\n");
                }
                body.push_punctuation(close);
            });
        } else if let Some(info) = self.snapshot.enum_semantics.enum_info(self.owner) {
            body.group(PortableApiGroupRoleV1::VariantList, |body| {
                body.push_punctuation("{");
                body.break_flat("\n");
                for (index, variant_id) in info.variants.iter().enumerate() {
                    if index > 0 {
                        body.break_flat("\n");
                    }
                    let target = PortableApiTargetV1::Variant(to_stable_variant(variant_id));
                    self.append_member_signature(body, &target);
                }
                body.break_flat("\n");
                body.push_punctuation("}");
            });
        } else {
            return;
        }

        if let Some(signature) = self.signatures.get_mut(declaration_signature_id) {
            let mut elements = declaration.elements.into_vec();
            let Some(PortableApiSignatureElementV1::GroupEnd) = elements.pop() else {
                return;
            };
            if !inline {
                elements.push(PortableApiSignatureElementV1::Break { flat: "\n".into() });
            }
            elements.extend(body.into_boxed_slice().iter().cloned());
            elements.push(PortableApiSignatureElementV1::GroupEnd);
            signature.elements = elements.into_boxed_slice();
        }
    }

    fn append_member_signature(&self, sink: &mut ElementSink, target: &PortableApiTargetV1) {
        let Some(signature_id) = self
            .members
            .iter()
            .find(|member| &member.id == target)
            .and_then(|member| member.signature_id.as_deref())
        else {
            return;
        };
        if let Some(signature) = self.signatures.get(signature_id) {
            sink.extend_elements(&signature.elements);
        }
    }

    /// Trait requirements; each is abstract unless it has a default body.
    pub fn trait_requirements(&mut self) {
        let snapshot = self.snapshot;
        let Some(surface) = snapshot.trait_surfaces.get(self.owner) else {
            return;
        };
        for (_, requirement) in surface.members.iter() {
            let signature = &requirement.signature;
            let (side, side_name) = side_parts(requirement.callable.side);
            let anchor = format!("{}:{side_name}", requirement.callable.selector.encode());
            let name = selector_name(&requirement.callable.selector);
            let params: Vec<ParamView<'_>> = signature
                .parameters
                .iter()
                .map(|p| ParamView {
                    label: p.external_label.as_deref().unwrap_or("_"),
                    ty: TypeSource::Declared(&p.declared_type),
                })
                .collect();
            let ret = Some(TypeSource::Declared(&signature.declared_return));
            let sig = self.signature(&anchor, PortableApiSignatureShapeV1::Callable, |p, sink| {
                callable_signature(p, sink, &name, signature.generics.as_ref(), &requirement.callable, &params, ret)
            });
            let doc = snapshot.documentation.get(&DocumentationOwnerId::Callable(requirement.callable.clone()));
            let kind = if is_operator(&name) {
                PortableApiMemberKindV1::Operator
            } else {
                PortableApiMemberKindV1::Method
            };
            self.edge(
                PortableApiTargetV1::Declaration(to_stable_declaration(self.owner)),
                PortableApiTargetV1::Callable(to_stable_callable(&requirement.callable)),
                PortableApiRelationshipKind::Requires,
            );
            self.push(
                PortableApiTargetV1::Callable(to_stable_callable(&requirement.callable)),
                anchor,
                name,
                kind,
                Some(side),
                None,
                sig,
                PortableApiTypeProvenanceV1::Declared,
                PortableApiMemberFlagsV1 {
                    is_abstract: !requirement.default_present,
                    ..PortableApiMemberFlagsV1::default()
                },
                doc,
            );
        }
    }

    /// Associated types declared by a trait, anchored `<name>:assoc`.
    pub fn associated_types(&mut self) {
        let snapshot = self.snapshot;
        let Some(surface) = snapshot.trait_surfaces.get(self.owner) else {
            return;
        };
        for requirement in surface.associated_types.values() {
            let name = requirement.name.to_string();
            let anchor = format!("{name}:assoc");
            let target = PortableApiTargetV1::AssociatedType {
                owner: to_stable_declaration(self.owner),
                name: requirement.name.clone(),
            };
            let signature = self.signature(&anchor, PortableApiSignatureShapeV1::Declaration, |_, sink| {
                associated_type_signature(sink, &name)
            });
            let doc = snapshot
                .documentation
                .get(&DocumentationOwnerId::AssociatedType(requirement.requirement.clone()));
            self.edge(
                PortableApiTargetV1::Declaration(to_stable_declaration(self.owner)),
                target.clone(),
                PortableApiRelationshipKind::Requires,
            );
            self.push(
                target,
                anchor,
                name,
                PortableApiMemberKindV1::AssociatedType,
                None,
                None,
                signature,
                PortableApiTypeProvenanceV1::Declared,
                PortableApiMemberFlagsV1 {
                    is_abstract: true,
                    ..PortableApiMemberFlagsV1::default()
                },
                doc,
            );
        }
    }

    /// Ordinary callables and fields of the declaration's class and instance surfaces.
    pub fn surface_members(&mut self) {
        let snapshot = self.snapshot;
        let Some(surface) = snapshot.surfaces.get(self.owner) else {
            return;
        };
        let public_only = self.retention == DocumentationRetentionV1::Public;
        for (dispatch_side, side_surface) in [(DispatchSide::Instance, &surface.instance), (DispatchSide::Class, &surface.class)] {
            let (side, side_name) = side_parts(dispatch_side);
            for (selector, sig) in side_surface.callable_signatures.iter() {
                if public_only && side_surface.callable_visibility.get(selector).copied().unwrap_or_default() != Visibility::Public {
                    continue;
                }
                let Some(callable_id) = side_surface.callables_by_selector.get(selector).cloned() else {
                    continue;
                };
                let anchor = format!("{}:{side_name}", selector.encode());
                let name = selector_name(selector);
                let params: Vec<ParamView<'_>> = sig
                    .parameters
                    .iter()
                    .map(|p| ParamView {
                        label: p.external_label.as_deref().unwrap_or("_"),
                        ty: TypeSource::Known(&p.ty),
                    })
                    .collect();
                let ret = Some(TypeSource::Known(&sig.return_type));
                let (implementation, is_primitive) = callable_source_modifiers(snapshot, &callable_id, sig.kind == CallableSemanticKind::Native);
                let is_native = implementation == ImplementationKind::Native;
                let signature = self.signature(&anchor, PortableApiSignatureShapeV1::Callable, |p, sink| {
                    if !implementation.is_phalcom() {
                        sink.push_keyword(implementation.as_str());
                        sink.push_space();
                    }
                    if is_primitive {
                        sink.push_keyword("primitive");
                        sink.push_space();
                    }
                    callable_signature(p, sink, &name, sig.generics.as_ref(), &callable_id, &params, ret)
                });
                let doc = snapshot.documentation.get(&DocumentationOwnerId::Callable(callable_id.clone()));
                let kind = callable_kind(sig, &name);
                if let Some(overridden) = self.overridden_callable(selector, dispatch_side, &callable_id) {
                    let source = PortableApiTargetV1::Callable(to_stable_callable(&callable_id));
                    let target = self.callable_endpoint(&overridden);
                    self.edge(source, target, PortableApiRelationshipKind::Overrides);
                }
                self.push(
                    PortableApiTargetV1::Callable(to_stable_callable(&callable_id)),
                    anchor,
                    name,
                    kind,
                    Some(side),
                    None,
                    signature,
                    TypeSource::Known(&sig.return_type).provenance(),
                    PortableApiMemberFlagsV1 {
                        is_native,
                        is_primitive,
                        ..PortableApiMemberFlagsV1::default()
                    },
                    doc,
                );
            }
        }

        for (field_name, field_id) in surface.instance.fields_by_name.iter() {
            if public_only && surface.instance.field_visibility.get(field_name).copied().unwrap_or_default() != Visibility::Public {
                continue;
            }
            let anchor = format!("{field_name}:field");
            let knowledge = surface
                .instance
                .get_field(field_name)
                .cloned()
                .unwrap_or(TypeKnowledge::Unknown(crate::types::evidence::UnknownReason::NoTypeEvidence));
            // An authored annotation is `Declared`; anything else is what the checker inferred.
            let declared = snapshot
                .field_signatures
                .get(field_id)
                .map(|field| &field.declared_type)
                .filter(|fact| matches!(fact.state, DeclaredTypeState::Known(_)));
            let source = declared.map_or(TypeSource::Known(&knowledge), TypeSource::Declared);
            let name = field_name.to_string();
            let mutability = snapshot.field_signatures.get(field_id).map(|field| {
                if field.mutable {
                    PortableApiMutabilityV1::Mutable
                } else {
                    PortableApiMutabilityV1::Immutable
                }
            });
            let mutable = mutability == Some(PortableApiMutabilityV1::Mutable);
            let signature = self.signature(&anchor, PortableApiSignatureShapeV1::Storage, |p, sink| {
                field_signature(p, sink, &name, mutable, source)
            });
            let doc = snapshot.documentation.get(&DocumentationOwnerId::Field(field_id.clone()));
            self.push(
                PortableApiTargetV1::Field(to_stable_field(field_id)),
                anchor,
                name,
                PortableApiMemberKindV1::InstanceField,
                Some(PortableDocMemberSideV1::Instance),
                mutability,
                signature,
                source.provenance(),
                PortableApiMemberFlagsV1::default(),
                doc,
            );
        }
    }
}

impl MemberProjector<'_> {
    /// Nearest ancestor callable with the same selector and side, if any.
    fn overridden_callable(&self, selector: &Selector, side: DispatchSide, own: &CallableId) -> Option<CallableId> {
        let mut current = self.snapshot.hierarchy.superclass(self.owner);
        let mut guard = 0;
        while let Some(ancestor) = current {
            guard += 1;
            if guard > 256 {
                return None;
            }
            if let Some(surface) = self.snapshot.surfaces.get(ancestor) {
                let side_surface = if side == DispatchSide::Instance { &surface.instance } else { &surface.class };
                if let Some(found) = side_surface.callables_by_selector.get(selector) {
                    return (found != own).then(|| found.clone());
                }
            }
            current = self.snapshot.hierarchy.superclass(ancestor);
        }
        None
    }

    /// `Implements` edges from this declaration's witnesses to the trait requirements they satisfy.
    pub fn implements(&mut self) {
        let snapshot = self.snapshot;
        for (impl_id, contribution) in snapshot.conformance_index.iter() {
            if contribution.target.declaration() != self.owner {
                continue;
            }
            let (Some(plan), Some(surface)) = (
                snapshot.conformance_witness_plans.get(impl_id),
                snapshot.trait_surfaces.get(&contribution.trait_ref.declaration),
            ) else {
                continue;
            };
            for (requirement_id, selection) in plan.requirements.iter() {
                let witness = match selection {
                    crate::impls::RequirementSelectionTemplate::ConformanceCallable { callable }
                    | crate::impls::RequirementSelectionTemplate::InherentCallable { callable, .. } => callable,
                    _ => continue,
                };
                let Some(requirement) = surface.members.get(requirement_id) else {
                    continue;
                };
                let source = self.callable_endpoint(witness);
                let target = self.callable_endpoint(&requirement.callable);
                self.edge(source, target, PortableApiRelationshipKind::Implements);
            }
        }
    }
}

fn callable_kind(sig: &CallableSignature, name: &str) -> PortableApiMemberKindV1 {
    if sig.kind == CallableSemanticKind::Constructor {
        PortableApiMemberKindV1::Constructor
    } else if is_operator(name) {
        PortableApiMemberKindV1::Operator
    } else {
        PortableApiMemberKindV1::Method
    }
}

/// `type Name`
fn associated_type_signature(sink: &mut ElementSink, name: &str) {
    sink.group(PortableApiGroupRoleV1::Declaration, |sink| {
        sink.push_keyword("type");
        sink.push_space();
        sink.push_token(PortableApiTokenRoleV1::Member, name, None);
    });
}

/// `[mut ]name: T`; immutable fields render bare, as written in source. An unknown type omits
/// `: T` rather than inventing `Any`.
fn field_signature(presenter: &mut SemanticTypePresenter<'_>, sink: &mut ElementSink, name: &str, mutable: bool, ty: TypeSource<'_>) {
    sink.group(PortableApiGroupRoleV1::Declaration, |sink| {
        if mutable {
            sink.push_keyword("mut");
            sink.push_space();
        }
        sink.push_token(PortableApiTokenRoleV1::Member, name, None);
        if ty.is_unknown() {
            return;
        }
        sink.push_punctuation(":");
        sink.push_space();
        ty.emit(presenter, sink);
    });
}

/// Source-shaped declaration of one data product component.
fn data_component_signature(
    presenter: &mut SemanticTypePresenter<'_>,
    sink: &mut ElementSink,
    name: &str,
    external_label: Option<&str>,
    shape: DataShape,
    ty: TypeSource<'_>,
    reference: u32,
    source_type: Option<&(String, phalcom_ast::ast::TypeAnnotation, Vec<String>)>,
) {
    sink.group(PortableApiGroupRoleV1::Component, |sink| {
        if shape == DataShape::Tuple {
            let label = external_label.unwrap_or("_");
            sink.push_token(PortableApiTokenRoleV1::Parameter, label, Some(reference));
            if label != name {
                sink.push_space();
                sink.push_token(PortableApiTokenRoleV1::Parameter, name, Some(reference));
            }
        } else {
            sink.push_token(PortableApiTokenRoleV1::Member, name, Some(reference));
        }
        sink.push_punctuation(":");
        sink.push_space();
        if let Some((source, annotation, binders)) = source_type {
            source_type_signature(sink, source, annotation, binders);
        } else {
            ty.emit(presenter, sink);
        }
    });
}

/// `name<G>(label: T, ...) -> R where ...`; dispatch side is member metadata, not signature text.
#[allow(clippy::too_many_arguments)]
fn callable_signature(
    presenter: &mut SemanticTypePresenter<'_>,
    sink: &mut ElementSink,
    name: &str,
    generics: Option<&GenericSignature>,
    callable: &CallableId,
    params: &[ParamView<'_>],
    ret: Option<TypeSource<'_>>,
) {
    if let Some(generics) = generics {
        let owner = PortableApiBinderOwnerV1::Callable(to_stable_callable(callable));
        presenter.scope.extend_from_generic_signature(owner, generics, presenter.store);
    }
    sink.group(PortableApiGroupRoleV1::Declaration, |sink| {
        let role = if is_operator(name) {
            PortableApiTokenRoleV1::Operator
        } else {
            PortableApiTokenRoleV1::Member
        };
        sink.push_token(role, name, None);
        if let Some(generics) = generics {
            presenter.generic_parameters(generics, sink);
        }
        sink.group(PortableApiGroupRoleV1::Parameters, |sink| {
            sink.push_punctuation("(");
            for (i, param) in params.iter().enumerate() {
                if i > 0 {
                    sink.push_punctuation(",");
                    sink.break_flat(" ");
                }
                sink.group(PortableApiGroupRoleV1::Parameter, |sink| {
                    sink.push_token(PortableApiTokenRoleV1::Parameter, param.label, None);
                    sink.push_punctuation(":");
                    sink.push_space();
                    param.ty.emit(presenter, sink);
                });
            }
            sink.push_punctuation(")");
        });
        if let Some(ret) = ret {
            if !returns_unit(presenter, ret) {
                sink.group(PortableApiGroupRoleV1::Result, |sink| {
                    sink.push_space();
                    sink.push_operator("->");
                    sink.push_space();
                    ret.emit(presenter, sink);
                });
            }
        }
        let mut where_sink = ElementSink::new();
        presenter.where_clause(generics, &mut where_sink);
        if !where_sink.is_empty() {
            sink.push_space();
            sink.extend(where_sink);
        }
    });
}

/// Whether the return type is absent or `Unit`, so no `->` is shown.
fn returns_unit(presenter: &SemanticTypePresenter<'_>, ret: TypeSource<'_>) -> bool {
    let ty: Option<TypeId> = match ret {
        TypeSource::Known(TypeKnowledge::Known(evidence)) => Some(evidence.ty()),
        TypeSource::Declared(DeclaredTypeFact {
            state: DeclaredTypeState::Known(crate::types::parameter::TypeTerm::Canonical(ty)),
            ..
        }) => Some(*ty),
        TypeSource::Known(_) => return true,
        TypeSource::Declared(_) => return true,
    };
    ty.is_some_and(|ty| matches!(presenter.store.get(ty), TypeData::Unit))
}

/// `Name`, `Name(label: T)`, or `Name { field: T }` for a record payload.
fn variant_signature(
    presenter: &mut SemanticTypePresenter<'_>,
    sink: &mut ElementSink,
    name: &str,
    variant: &VariantInfo,
    reference: u32,
    source_types: Option<&(String, Vec<phalcom_ast::ast::TypeAnnotation>, Vec<String>)>,
) {
    sink.group(PortableApiGroupRoleV1::Variant, |sink| {
        sink.push_token(PortableApiTokenRoleV1::Member, name, Some(reference));
        let record = variant.payload_kind == AlgebraicCasePayloadKind::Record;
        let (open, close) = match variant.payload_kind {
            AlgebraicCasePayloadKind::Singleton => return,
            AlgebraicCasePayloadKind::Record => ("{", "}"),
            AlgebraicCasePayloadKind::Tuple | AlgebraicCasePayloadKind::ExplicitEmpty => ("(", ")"),
        };
        if record {
            sink.push_space();
        }
        sink.group(PortableApiGroupRoleV1::Payload, |sink| {
            sink.push_punctuation(open);
            if record {
                sink.push_space();
            }
            for (i, field) in variant.fields.iter().enumerate() {
                if i > 0 {
                    sink.push_punctuation(",");
                    sink.break_flat(" ");
                }
                let label = if record {
                    field.local_name.as_ref()
                } else {
                    field.external_label.as_deref().unwrap_or("_")
                };
                let field_name = field.local_name.to_string();
                let field_target = PortableApiTargetV1::VariantField(to_stable_variant_field(&field.id));
                let field_reference = intern_member_reference(presenter, field_target, &field_name, PortableApiReferenceKindV1::Field);
                sink.push_token(PortableApiTokenRoleV1::Parameter, label, Some(field_reference));
                if !record && label != field.local_name.as_ref() {
                    sink.push_space();
                    sink.push_token(PortableApiTokenRoleV1::Parameter, field.local_name.clone(), Some(field_reference));
                }
                sink.push_punctuation(":");
                sink.push_space();
                if let Some((source, annotations, binders)) = source_types
                    && let Some(annotation) = annotations.get(i)
                {
                    source_type_signature(sink, source, annotation, binders);
                } else {
                    TypeSource::Declared(&field.declared_type).emit(presenter, sink);
                }
            }
            if record {
                sink.push_space();
            }
            sink.push_punctuation(close);
        });
    });
}

/// `name: T`
fn component_signature(presenter: &mut SemanticTypePresenter<'_>, sink: &mut ElementSink, name: &str, ty: TypeSource<'_>) {
    sink.group(PortableApiGroupRoleV1::Component, |sink| {
        sink.push_token(PortableApiTokenRoleV1::Member, name, None);
        sink.push_punctuation(":");
        sink.push_space();
        ty.emit(presenter, sink);
    });
}
