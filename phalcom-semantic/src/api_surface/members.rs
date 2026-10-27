//! Member projection for [`super::build_api_surface`].
//!
//! Each member carries a typed semantic target, an anchor that encodes its
//! full selector, and a signature rendered through [`SemanticTypePresenter`].

use std::collections::BTreeMap;

use phalcom_common::modifier::Visibility;
use phalcom_common::selector::{Selector, SelectorBase};
use phalcom_compiler_artifact::presentation::{
    DocumentationRetentionV1, PortableApiBinderOwnerV1, PortableApiFoundationV1, PortableApiGroupRoleV1, PortableApiMember, PortableApiMemberFlagsV1,
    PortableApiMemberKindV1, PortableApiMutabilityV1, PortableApiReferenceKindV1, PortableApiReferenceV1, PortableApiSignature, PortableApiSignatureShapeV1,
    PortableApiRelationship, PortableApiRelationshipKind, PortableApiTargetV1, PortableApiTokenRoleV1, PortableApiTypeProvenanceV1, PortableDocMemberSideV1,
};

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
            scope.extend_from_generic_signature(PortableApiBinderOwnerV1::Declaration(to_stable_declaration(self.owner)), generics, &self.snapshot.store);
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
        let contains_source = parent.clone().unwrap_or_else(|| PortableApiTargetV1::Declaration(to_stable_declaration(self.owner)));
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
            let sig = self.signature(&anchor, PortableApiSignatureShapeV1::Variant, |p, sink| variant_signature(p, sink, &name, variant));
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
            let variant_target = PortableApiTargetV1::Variant(to_stable_variant(variant_id));
            for (index, field) in variant.fields.iter().enumerate() {
                let anchor = format!("{}:variant:{index}", variant_id.selector.encode());
                let field_name = field.local_name.to_string();
                let source = TypeSource::Declared(&field.declared_type);
                let sig = self.signature(&anchor, PortableApiSignatureShapeV1::Component, |p, sink| component_signature(p, sink, &field_name, source));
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
        for component in info.components.iter() {
            let anchor = format!("{}:field", component.local_name);
            let name = component.local_name.to_string();
            let source = TypeSource::Declared(&component.declared_type);
            let sig = self.signature(&anchor, PortableApiSignatureShapeV1::Component, |p, sink| field_signature(p, sink, &name, false, source));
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
            let signature = self.signature(&anchor, PortableApiSignatureShapeV1::Declaration, |_, sink| associated_type_signature(sink, &name));
            let doc = snapshot.documentation.get(&DocumentationOwnerId::AssociatedType(requirement.requirement.clone()));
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
                let signature = self.signature(&anchor, PortableApiSignatureShapeV1::Callable, |p, sink| {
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
                        is_native: sig.kind == CallableSemanticKind::Native,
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
            let declared = snapshot.field_signatures.get(field_id).map(|field| &field.declared_type).filter(|fact| matches!(fact.state, DeclaredTypeState::Known(_)));
            let source = declared.map_or(TypeSource::Known(&knowledge), TypeSource::Declared);
            let name = field_name.to_string();
            let mutability = snapshot.field_signatures.get(field_id).map(|field| {
                if field.mutable { PortableApiMutabilityV1::Mutable } else { PortableApiMutabilityV1::Immutable }
            });
            let mutable = mutability == Some(PortableApiMutabilityV1::Mutable);
            let signature = self.signature(&anchor, PortableApiSignatureShapeV1::Storage, |p, sink| field_signature(p, sink, &name, mutable, source));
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
fn variant_signature(presenter: &mut SemanticTypePresenter<'_>, sink: &mut ElementSink, name: &str, variant: &VariantInfo) {
    sink.group(PortableApiGroupRoleV1::Variant, |sink| {
        sink.push_token(PortableApiTokenRoleV1::Member, name, None);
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
                sink.push_token(PortableApiTokenRoleV1::Parameter, label, None);
                sink.push_punctuation(":");
                sink.push_space();
                TypeSource::Declared(&field.declared_type).emit(presenter, sink);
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
