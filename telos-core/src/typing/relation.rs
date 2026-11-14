//! Runtime adapters for the canonical semantic subtype relation.
//!
//! Metadata pools and VM overlays supply representations. The semantic engine
//! owns the relation, variance, and structural product/callable rules. A query
//! uses a fresh local arena so runtime handles never become published static IDs.

use std::collections::HashMap;
use crate::typing::{RuntimeTypeRef, RuntimeTypingRegistry, TypingContextData};
use crate::typing::overlay::{RuntimeOverlayTypeNode, RuntimeStaticArgument};
use crate::heap::Heap;
use telos_semantic::identity::DeclarationId;
use telos_semantic::types::{KindId, TypeId, TypeStore};
use telos_semantic::types::relation::MapTypeHierarchy;
use telos_semantic::types::store::{CallableParameterType, CallableType, StaticArgument, TupleTypeElement, TypeData};
use telos_type_meta::identity::StableDeclarationRef;
use telos_type_meta::type_node::{StaticArgumentRef, TypeNode};

/// Decides the shared subtype judgment for runtime-representable ground forms.
/// `None` retains an unsupported representation or incomplete proof explicitly.
pub(crate) fn subtype(
    context: &TypingContextData,
    registry: &RuntimeTypingRegistry,
    heap: &Heap,
    left: RuntimeTypeRef,
    right: RuntimeTypeRef,
) -> Option<bool> {
    let mut adapter = RuntimeTypes { context, registry, store: TypeStore::new(), memo: HashMap::new() };
    let mut hierarchy = MapTypeHierarchy::default();
    for loaded in registry.pools() {
        for parameter in loaded.bundle.parameters.iter() {
            if let telos_type_meta::generic::StableTypeParameterOwnerRef::Declaration(owner) = &parameter.id.owner {
                let owner = adapter.declaration(owner)?;
                let variance = match parameter.variance {
                    telos_type_meta::generic::VarianceRef::Covariant => telos_semantic::types::Variance::Covariant,
                    telos_type_meta::generic::VarianceRef::Contravariant => telos_semantic::types::Variance::Contravariant,
                    telos_type_meta::generic::VarianceRef::Invariant => telos_semantic::types::Variance::Invariant,
                };
                adapter.store.set_parameter_variance(owner, parameter.id.index, variance);
            }
        }
        for declaration in loaded.bundle.declarations.iter() {
            let Some(class) = registry.resolve_nominal(&declaration.declaration) else { continue };
            let Some(superclass) = heap.class(class).superclass else { continue };
            let Some(parent) = registry.declaration_for_nominal(superclass) else { continue };
            hierarchy.insert(adapter.declaration(&declaration.declaration)?, adapter.declaration(parent)?);
        }
    }
    let left = adapter.ty(left)?;
    let right = adapter.ty(right)?;
    let mut budget = telos_semantic::types::outcome::QueryBudget::default();
    let cancellation = telos_semantic::types::outcome::CancellationToken::new();
    match telos_semantic::types::relation::check_subtype_bounded(&mut adapter.store, &hierarchy, left, right, &mut budget, &cancellation) {
        telos_semantic::types::outcome::RelationOutcome::Proven { .. } => Some(true),
        telos_semantic::types::outcome::RelationOutcome::Refuted(_) => Some(false),
        _ => None,
    }
}

struct RuntimeTypes<'a> {
    context: &'a TypingContextData,
    registry: &'a RuntimeTypingRegistry,
    store: TypeStore,
    memo: HashMap<RuntimeTypeRef, TypeId>,
}

impl RuntimeTypes<'_> {
    fn declaration(&self, declaration: &StableDeclarationRef) -> Option<DeclarationId> {
        let [name] = declaration.path.as_ref() else { return None };
        let module = self.registry.runtime_module_identity(&declaration.module).cloned()
            .or_else(|| telos_semantic::metadata::stable_identity::from_stable_module(&declaration.module).ok())?;
        Some(DeclarationId::new(module, name.clone()))
    }

    fn ty(&mut self, ty: RuntimeTypeRef) -> Option<TypeId> {
        if let Some(known) = self.memo.get(&ty) { return Some(*known) }
        // Published type graphs are acyclic. A bound also protects malformed overlays.
        if self.memo.len() >= 65536 { return None }
        let result = match ty {
            RuntimeTypeRef::Base { pool, node } => {
                let form = self.registry.get_pool(pool)?.bundle.types.get(node.0 as usize)?.form.clone();
                let child = |node| RuntimeTypeRef::Base { pool, node };
                match form {
                    TypeNode::Any => self.store.any(),
                    TypeNode::Never => self.store.never(),
                    TypeNode::Unit => self.store.unit(),
                    TypeNode::Nominal { declaration } => { let owner = self.declaration(&declaration)?; self.store.nominal_type(owner) }
                    TypeNode::Applied { origin, arguments } => {
                        let origin = self.ty(child(origin))?;
                        let arguments = arguments.iter().map(|argument| match argument {
                            StaticArgumentRef::Term(ty) => self.ty(child(*ty)).map(StaticArgument::Term),
                            _ => None,
                        }).collect::<Option<Box<[_]>>>()?;
                        self.store.intern_with_kind(TypeData::Applied { origin, arguments }, KindId::TYPE)
                    }
                    TypeNode::Union(members) => {
                        let members = members.iter().map(|member| self.ty(child(*member))).collect::<Option<Vec<_>>>()?;
                        self.store.union(&members)
                    }
                    TypeNode::Tuple(elements) => {
                        let elements = elements.iter().map(|element| {
                            Some(TupleTypeElement { label: element.label.clone(), ty: self.ty(child(element.ty))? })
                        }).collect::<Option<Box<[_]>>>()?;
                        self.store.tuple(elements)
                    }
                    TypeNode::Pack(pack) if pack.positional_remainder == telos_type_meta::type_node::AnonymousTupleRemainderRef::None
                        && pack.labeled_remainder == telos_type_meta::type_node::AnonymousTupleRemainderRef::None => {
                        let elements = pack.elements.iter().map(|element| {
                            Some(TupleTypeElement { label: element.label.clone(), ty: self.ty(child(element.ty))? })
                        }).collect::<Option<Box<[_]>>>()?;
                        self.store.pack(elements).ok()?
                    }
                    TypeNode::Record(fields) => {
                        let fields = fields.iter().map(|field| Some(telos_semantic::types::row::RecordRowField {
                            key: telos_semantic::metadata::stable_identity::from_field_key_ref(&field.key),
                            ty: self.ty(child(field.ty))?,
                            presence: match field.presence {
                                telos_type_meta::type_node::StructuralMemberPresenceRef::Required => telos_semantic::types::store::StructuralMemberPresence::Required,
                                telos_type_meta::type_node::StructuralMemberPresenceRef::Optional => telos_semantic::types::store::StructuralMemberPresence::Optional,
                            },
                        })).collect::<Option<Vec<_>>>()?;
                        self.store.record_row_type_checked(fields, telos_semantic::types::row::RecordRowTail::Closed).ok()?
                    }
                    TypeNode::Callable(callable) => {
                        let parameters = callable.parameters.iter().map(|parameter| Some(CallableParameterType {
                            label: parameter.label.clone(), ty: self.ty(child(parameter.ty))?,
                            rest: if parameter.rest { telos_ast::ast::RestMode::Positional } else { telos_ast::ast::RestMode::None },
                        })).collect::<Option<Box<[_]>>>()?;
                        let return_type = self.ty(child(callable.return_type))?;
                        self.store.callable(CallableType { parameters, return_type })
                    }
                    TypeNode::ConstInt(value) => self.store.exact_int(value),
                    _ => return None,
                }
            }
            RuntimeTypeRef::Overlay(id) => match self.context.overlay.type_node(id)?.clone() {
                RuntimeOverlayTypeNode::Nominal { class } => {
                    let declaration = self.declaration(self.registry.declaration_for_nominal(class)?)?;
                    self.store.nominal_type(declaration)
                }
                RuntimeOverlayTypeNode::Applied { origin, arguments } => {
                    let origin = self.ty(origin)?;
                    let arguments = arguments.iter().map(|argument| match argument {
                        RuntimeStaticArgument::Term(ty) => self.ty(*ty).map(StaticArgument::Term),
                        _ => None,
                    }).collect::<Option<Box<[_]>>>()?;
                    self.store.intern_with_kind(TypeData::Applied { origin, arguments }, KindId::TYPE)
                }
                RuntimeOverlayTypeNode::Union(members) => {
                    let members = members.iter().map(|member| self.ty(*member)).collect::<Option<Vec<_>>>()?;
                    self.store.union(&members)
                }
                RuntimeOverlayTypeNode::Tuple(elements) | RuntimeOverlayTypeNode::Pack(elements) => {
                    let pack = matches!(self.context.overlay.type_node(id), Some(RuntimeOverlayTypeNode::Pack(_)));
                    let elements = elements.iter().map(|element| Some(TupleTypeElement {
                        label: element.label.clone(), ty: self.ty(element.ty)?,
                    })).collect::<Option<Box<[_]>>>()?;
                    if pack { self.store.pack(elements).ok()? } else { self.store.tuple(elements) }
                }
                RuntimeOverlayTypeNode::Callable { parameters, return_type } => {
                    let parameters = parameters.iter().map(|parameter| Some(CallableParameterType {
                        label: parameter.label.clone(), ty: self.ty(parameter.ty)?,
                        rest: if parameter.rest { telos_ast::ast::RestMode::Positional } else { telos_ast::ast::RestMode::None },
                    })).collect::<Option<Box<[_]>>>()?;
                    let return_type = self.ty(return_type)?;
                    self.store.callable(CallableType { parameters, return_type })
                }
                RuntimeOverlayTypeNode::Record(fields) => {
                    let fields = fields.iter().map(|field| Some(telos_semantic::types::row::RecordRowField {
                        key: field.key.clone(), ty: self.ty(field.ty)?,
                        presence: telos_semantic::types::store::StructuralMemberPresence::Required,
                    })).collect::<Option<Vec<_>>>()?;
                    self.store.record_row_type_checked(fields, telos_semantic::types::row::RecordRowTail::Closed).ok()?
                }
                RuntimeOverlayTypeNode::Special(name) if &*name == "Any" => self.store.any(),
                RuntimeOverlayTypeNode::Special(name) if &*name == "Never" => self.store.never(),
                RuntimeOverlayTypeNode::Special(name) if &*name == "Unit" => self.store.unit(),
                _ => return None,
            },
        };
        self.memo.insert(ty, result);
        Some(result)
    }
}
