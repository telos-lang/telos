//! Normalization of rich native metadata specifications into canonical semantic types.

use super::application::TypeApplicationError;
use super::evidence::{EvidenceOrigin, TypeKnowledge, UnknownReason};
use super::id::TypeId;
use super::store::{TupleTypeElement, TypeStore};
use crate::declarations::DeclarationTypeTable;
use crate::identity::DeclarationId;
use crate::types::parameter::{GenericConstraint, GenericSignature, TypeParameterData, TypeParameterOwner, TypeTerm};
use std::collections::HashMap;
use telos_common::selector::{Selector, SelectorBase, SelectorSlot};
use telos_native_meta::types::TypeExprSpec;
use telos_native_meta::universe::UniverseKey;
use telos_native_meta::{GenericConstraintSpec, NativeAnchorPolicy, NativeDispatch, NativeSignatureMode, PrimitiveAbi, PrimitiveKey, ReturnFlowSpec};
use telos_native_surface::{NATIVE_SURFACES, NativeCatalogFingerprint, NativeSurfaceId, NativeSurfaceRecord, catalog_fingerprint, catalog_fingerprint_for};

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum NativeTypeResolutionError {
    #[error("unknown type parameter: {0}")]
    UnknownParameter(String),
    #[error("missing declaration type info for: {0:?}")]
    MissingDeclaration(DeclarationId),
    #[error("type application error: {0}")]
    Application(#[from] TypeApplicationError),
    #[error("unsupported native type expression")]
    Unsupported,
}

/// Structured failure while importing generated native metadata.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
pub enum NativeSurfaceImportError {
    #[error("native surface {key:?} has invalid selector: {details}")]
    InvalidSelector { key: PrimitiveKey, details: String },
    #[error("native surface {key:?} owner is missing from semantic declarations")]
    OwnerMissing { key: PrimitiveKey },
    #[error("native surface {key:?} selector/callable arity mismatch: {details}")]
    SelectorArityMismatch { key: PrimitiveKey, details: String },
    #[error("native surface {key:?} type lowering failed: {source}")]
    TypeLowering { key: PrimitiveKey, source: NativeTypeResolutionError },
    #[error("native surface {key:?} has unsupported metadata: {reason}")]
    UnsupportedMetadata { key: PrimitiveKey, reason: String },
}

/// Result of importing the VM-free native catalog into semantic dispatch.
#[derive(Clone, Debug)]
pub struct NativeSurfaceImportReport {
    pub imported_keys: Vec<NativeSurfaceId>,
    pub callable_signatures: Vec<(crate::identity::CallableId, crate::signature::CallableSemanticSignature)>,
    pub failures: Vec<NativeSurfaceImportError>,
    pub fingerprint: NativeCatalogFingerprint,
}

impl Default for NativeSurfaceImportReport {
    fn default() -> Self {
        Self {
            imported_keys: Vec::new(),
            callable_signatures: Vec::new(),
            failures: Vec::new(),
            fingerprint: catalog_fingerprint(),
        }
    }
}

/// Resolves a native [`TypeExprSpec`] into a canonical [`TypeId`] form within the given store.
pub fn resolve_native_type_form(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    parameters: &HashMap<&str, TypeId>,
    universe_resolver: &dyn Fn(UniverseKey) -> DeclarationId,
    spec: &TypeExprSpec,
) -> Result<TypeId, NativeTypeResolutionError> {
    resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, None, spec)
}

fn resolve_native_type_form_with_self(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    parameters: &HashMap<&str, TypeId>,
    universe_resolver: &dyn Fn(UniverseKey) -> DeclarationId,
    self_term: Option<&crate::types::parameter::SelfTypeTerm>,
    spec: &TypeExprSpec,
) -> Result<TypeId, NativeTypeResolutionError> {
    match spec {
        TypeExprSpec::Never => Ok(store.never()),
        TypeExprSpec::Universe(key) => {
            let decl = universe_resolver(*key);
            if let Some(mut form) = declarations.runtime_form(store, &decl) {
                while !store.is_proper_type(form) {
                    let kind_id = store.kind_of(form);
                    if let crate::types::kind::KindData::Arrow { parameters: ref params, .. } = store.get_kind(kind_id).clone() {
                        let object_decl = universe_resolver(UniverseKey::Object);
                        let Some(top) = declarations.form(&object_decl) else {
                            return Err(NativeTypeResolutionError::MissingDeclaration(object_decl));
                        };
                        let args = vec![top; params.len()];
                        if let Ok(applied) = store.apply_type_form(form, &args) {
                            form = applied;
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
                Ok(form)
            } else {
                Err(NativeTypeResolutionError::MissingDeclaration(decl))
            }
        }
        TypeExprSpec::Parameter(name) => {
            if let Some(&ty) = parameters.get(name) {
                Ok(ty)
            } else {
                Err(NativeTypeResolutionError::UnknownParameter((*name).into()))
            }
        }
        TypeExprSpec::Applied { origin, arguments } => {
            let origin_form = match origin {
                TypeExprSpec::Universe(key) => {
                    let decl = universe_resolver(*key);
                    declarations
                        .runtime_form(store, &decl)
                        .ok_or(NativeTypeResolutionError::MissingDeclaration(decl))?
                }
                _ => resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, self_term, origin)?,
            };
            let mut arg_forms = Vec::new();
            for arg in *arguments {
                arg_forms.push(resolve_native_type_form_with_self(
                    store,
                    declarations,
                    parameters,
                    universe_resolver,
                    self_term,
                    arg,
                )?);
            }
            store.apply_type_form(origin_form, &arg_forms).map_err(NativeTypeResolutionError::Application)
        }
        TypeExprSpec::Member { subject, name } => {
            let subject = resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, self_term, subject)?;
            resolve_native_member_type(store, declarations, subject, name)
        }
        TypeExprSpec::Union(members) => {
            let mut member_forms = Vec::new();
            for m in *members {
                let f = resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, self_term, m)?;
                if store.is_proper_type(f) {
                    member_forms.push(f);
                } else {
                    return Err(NativeTypeResolutionError::Unsupported);
                }
            }
            Ok(store.union(&member_forms))
        }
        TypeExprSpec::Tuple(tuple_spec) => {
            let mut elements = Vec::new();
            for pos in tuple_spec.positional {
                let f = resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, self_term, pos)?;
                if !store.is_proper_type(f) {
                    return Err(NativeTypeResolutionError::Unsupported);
                }
                elements.push(TupleTypeElement::unlabeled(f));
            }
            for labeled in tuple_spec.labeled {
                let f = resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, self_term, labeled.ty)?;
                if !store.is_proper_type(f) {
                    return Err(NativeTypeResolutionError::Unsupported);
                }
                elements.push(TupleTypeElement::labeled(labeled.label.into(), f));
            }
            Ok(store.tuple(elements.into_boxed_slice()))
        }
        TypeExprSpec::OpenCompletePack(elem) => {
            let elem_ty = resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, self_term, elem)?;
            if !store.is_proper_type(elem_ty) {
                return Err(NativeTypeResolutionError::Unsupported);
            }
            let remainder = super::store::AnonymousTupleRemainder::Typed(elem_ty);
            store
                .open_pack(Box::new([]), remainder, remainder)
                .map_err(|_| NativeTypeResolutionError::Unsupported)
        }
        TypeExprSpec::OpenTuple { positional_rest, labeled_rest } => {
            let pos_rem = match positional_rest {
                Some(ty) => {
                    let elem = resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, self_term, ty)?;
                    if !store.is_proper_type(elem) {
                        return Err(NativeTypeResolutionError::Unsupported);
                    }
                    super::store::AnonymousTupleRemainder::Typed(elem)
                }
                None => super::store::AnonymousTupleRemainder::None,
            };
            let lab_rem = match labeled_rest {
                Some(ty) => {
                    let elem = resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, self_term, ty)?;
                    if !store.is_proper_type(elem) {
                        return Err(NativeTypeResolutionError::Unsupported);
                    }
                    super::store::AnonymousTupleRemainder::Typed(elem)
                }
                None => super::store::AnonymousTupleRemainder::None,
            };
            store
                .try_open_tuple(Box::new([]), pos_rem, lab_rem)
                .map_err(|_| NativeTypeResolutionError::Unsupported)
        }
        TypeExprSpec::SelfType => self_term
            .cloned()
            .map(|term| store.self_type(term))
            .ok_or(NativeTypeResolutionError::Unsupported),
        TypeExprSpec::Unknown => Err(NativeTypeResolutionError::Unsupported),
    }
}

fn resolve_native_member_type(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    subject: TypeId,
    name: &str,
) -> Result<TypeId, NativeTypeResolutionError> {
    use crate::types::id::KindId;
    use crate::types::parameter::GenericParameterMode;
    use crate::types::store::TypeData;
    use crate::types::type_member::{
        ProjectionSubject, TypeLevelProjection, TypeMemberDeclarationId, TypeMemberSelector, canonical_intrinsic_owner_for_declaration,
        canonical_structural_owner_declaration, intrinsic_owner_for_type, lookup_intrinsic_type_operation,
    };

    let selector = TypeMemberSelector::named(name);
    let intrinsic_owner = match store.get(subject) {
        TypeData::SelfType(term) => canonical_intrinsic_owner_for_declaration(&term.owner).or_else(|| declarations.intrinsic_type_owner(&term.owner)),
        _ => intrinsic_owner_for_type(store, Some(declarations), subject),
    }
    .ok_or(NativeTypeResolutionError::Unsupported)?;
    let operation = lookup_intrinsic_type_operation(intrinsic_owner, &selector).ok_or(NativeTypeResolutionError::Unsupported)?;

    if matches!(
        operation,
        crate::types::type_member::IntrinsicTypeOperation::TuplePositionals | crate::types::type_member::IntrinsicTypeOperation::TupleLabeled
    ) && let TypeData::SelfType(term) = store.get(subject).clone()
    {
        let signature = declarations.generic_signature(&term.owner).ok_or(NativeTypeResolutionError::Unsupported)?;
        let [parameter] = signature.parameters.as_ref() else {
            return Err(NativeTypeResolutionError::Unsupported);
        };
        let data = store.type_parameter(*parameter);
        if data.kind != KindId::COMPLETE_TYPE_PACK || data.mode != GenericParameterMode::CompletePack {
            return Err(NativeTypeResolutionError::Unsupported);
        }
        let complete = store.parameter_form(*parameter);
        let projected = if operation == crate::types::type_member::IntrinsicTypeOperation::TuplePositionals {
            store.project_positionals(complete)
        } else {
            store.project_labeled(complete)
        }
        .map_err(|_| NativeTypeResolutionError::Unsupported)?;
        let empty_positionals = store.type_pack(Box::new([])).map_err(|_| NativeTypeResolutionError::Unsupported)?;
        let empty_labeled = store.labeled_type_pack(Box::new([])).map_err(|_| NativeTypeResolutionError::Unsupported)?;
        return if operation == crate::types::type_member::IntrinsicTypeOperation::TuplePositionals {
            store.tuple_from_packs(projected, empty_labeled)
        } else {
            store.tuple_from_packs(empty_positionals, projected)
        }
        .map_err(|_| NativeTypeResolutionError::Unsupported);
    }

    let (_, result_kind) = operation.signature_kinds(store);
    let source_declaration = canonical_structural_owner_declaration(intrinsic_owner).map(|owner| TypeMemberDeclarationId::new(owner, selector.clone()));
    Ok(store.type_member_projection(
        TypeLevelProjection {
            subject: ProjectionSubject::Type(subject),
            selector,
            arguments: Box::new([]),
            source_declaration,
            viewer: None,
        },
        result_kind,
    ))
}

/// Normalizes a native [`TypeExprSpec`] into canonical [`TypeKnowledge`].
pub fn normalize_native_type(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    parameters: &HashMap<&str, TypeId>,
    universe_resolver: &dyn Fn(UniverseKey) -> DeclarationId,
    spec: &TypeExprSpec,
) -> TypeKnowledge {
    #[cfg(feature = "perf-observability")]
    telos_observability::PerfContext::current_thread().record_counter(telos_observability::PerfCounter::TypeNormalizationCalls, 1);
    match resolve_native_type_form(store, declarations, parameters, universe_resolver, spec) {
        Ok(form) if store.is_proper_type(form) => TypeKnowledge::established(form, EvidenceOrigin::NativeSignature),
        _ => TypeKnowledge::Unknown(UnknownReason::OpaqueNative),
    }
}

fn import_native_type(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    parameters: &HashMap<&str, TypeId>,
    universe_resolver: &dyn Fn(UniverseKey) -> DeclarationId,
    key: PrimitiveKey,
    spec: &TypeExprSpec,
) -> Result<TypeKnowledge, NativeSurfaceImportError> {
    if matches!(spec, TypeExprSpec::Unknown) {
        return Ok(TypeKnowledge::Unknown(UnknownReason::OpaqueNative));
    }
    let decl = universe_resolver(key.owner);
    let side = match key.side {
        NativeDispatch::Instance => crate::identity::DispatchSide::Instance,
        NativeDispatch::Class => crate::identity::DispatchSide::Class,
    };
    let self_term = crate::types::parameter::SelfTypeTerm {
        owner: decl,
        side,
        role: crate::types::parameter::SelfRole::InstanceType,
    };
    let form = resolve_native_type_form_with_self(store, declarations, parameters, universe_resolver, Some(&self_term), spec)
        .map_err(|source| NativeSurfaceImportError::TypeLowering { key, source })?;
    if !store.is_proper_type(form) {
        return Err(NativeSurfaceImportError::TypeLowering {
            key,
            source: NativeTypeResolutionError::Unsupported,
        });
    }
    Ok(TypeKnowledge::established(form, EvidenceOrigin::NativeSignature))
}

fn import_native_generic_signature(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    universe_resolver: &dyn Fn(UniverseKey) -> DeclarationId,
    key: PrimitiveKey,
    callable: &crate::identity::CallableId,
    spec: &telos_native_meta::CallableTypeSpec,
) -> Result<(Option<GenericSignature>, HashMap<&'static str, TypeId>), NativeSurfaceImportError> {
    if spec.type_params.is_empty() && spec.constraints.is_empty() {
        return Ok((None, HashMap::new()));
    }

    let owner = TypeParameterOwner::Callable(callable.clone());
    let mut parameter_ids = Vec::with_capacity(spec.type_params.len());
    let mut parameter_forms = HashMap::with_capacity(spec.type_params.len());
    let mut parameter_kinds = Vec::with_capacity(spec.type_params.len());
    for (index, parameter) in spec.type_params.iter().enumerate() {
        let (kind, value_classifier) = crate::declarations::lower_kind_spec_with_classifier(store, &parameter.kind);
        let parameter_id = store
            .intern_type_parameter(TypeParameterData::new(owner.clone(), index as u32, parameter.name, kind).with_optional_value_classifier(value_classifier));
        let form = store.parameter_form(parameter_id);
        parameter_ids.push(parameter_id);
        parameter_kinds.push(kind);
        parameter_forms.insert(parameter.name, form);
    }

    let mut constraints = Vec::with_capacity(spec.constraints.len());
    for constraint in spec.constraints {
        let (relation, left, right) = match constraint {
            GenericConstraintSpec::Subtype { lower, upper } => (0_u8, *lower, *upper),
            GenericConstraintSpec::Equivalent { left, right } => (1_u8, *left, *right),
        };
        let lower = resolve_native_type_form(store, declarations, &parameter_forms, universe_resolver, left)
            .map_err(|source| NativeSurfaceImportError::TypeLowering { key, source })?;
        let upper = resolve_native_type_form(store, declarations, &parameter_forms, universe_resolver, right)
            .map_err(|source| NativeSurfaceImportError::TypeLowering { key, source })?;
        constraints.push(if relation == 0 {
            GenericConstraint::Subtype {
                lower: TypeTerm::Canonical(lower),
                upper: TypeTerm::Canonical(upper),
            }
        } else {
            let (left, right) = (TypeTerm::Canonical(lower), TypeTerm::Canonical(upper));
            let (left, right) = if crate::types::annotation::portable_term_cmp(store, &left, &right).is_le() {
                (left, right)
            } else {
                (right, left)
            };
            GenericConstraint::Equivalent { left, right }
        });
    }
    // Same canonical conjunction order as source `where` clauses, so native and
    // source contracts compare equal and neither depends on arena allocation.
    constraints.sort_by(|left, right| crate::types::annotation::portable_constraint_cmp(store, left, right));

    let constraint_shapes = constraints
        .iter()
        .map(|constraint| match constraint {
            GenericConstraint::Subtype { lower, upper } => format!("Subtype({}, {})", format_native_term(store, lower), format_native_term(store, upper)),
            GenericConstraint::Equivalent { left, right } => {
                format!("Equivalent({}, {})", format_native_term(store, left), format_native_term(store, right))
            }
            GenericConstraint::Conforms { subject, trait_ref } => {
                format!("Conforms({}, {:?})", format_native_term(store, subject), trait_ref.declaration)
            }
        })
        .map(String::into_boxed_str)
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let parameter_kind_shapes = parameter_kinds
        .iter()
        .map(|&kind| store.format_kind(kind).into_boxed_str())
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let signature = GenericSignature::with_constraints(owner, parameter_ids.into_boxed_slice(), constraints.into_boxed_slice())
        .with_parameter_metadata(
            parameter_kinds.into_boxed_slice(),
            vec![crate::types::variance::Variance::Invariant; spec.type_params.len()].into_boxed_slice(),
        )
        .with_parameter_kind_shapes(parameter_kind_shapes)
        .with_constraint_shapes(constraint_shapes);
    signature
        .validate_publishable(store)
        .map_err(|error| NativeSurfaceImportError::UnsupportedMetadata {
            key,
            reason: format!("generic callable signature is not publishable: {error:?}"),
        })?;

    Ok((Some(signature), parameter_forms))
}

fn format_native_term(store: &TypeStore, term: &TypeTerm) -> String {
    match term {
        TypeTerm::Canonical(ty) => store.format_type(*ty),
        TypeTerm::SelfType(self_term) => format!("Self<{:?}:{:?}:{:?}>", self_term.owner, self_term.side, self_term.role),
        TypeTerm::Infer(variable) => format!("Infer<{variable:?}>"),
    }
}

/// Imports one exact native catalog row as the canonical signature of the
/// source callable `local` of its entry.
///
/// A sole binding is always the entry's primary callable. A typed-arm row is
/// imported under the source callable it is being compared with, so the
/// comparison is between two signatures of the same callable identity.
pub(crate) fn native_signature_for_callable(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    record: &NativeSurfaceRecord,
    local: crate::identity::CallableLocalId,
) -> Result<crate::signature::CallableSemanticSignature, NativeSurfaceImportError> {
    let universe_resolver = |key: UniverseKey| -> DeclarationId { crate::core_surface::universe_declaration(key) };
    let decl = crate::core_surface::universe_declaration(record.owner());
    let side = match record.side() {
        NativeDispatch::Instance => crate::identity::DispatchSide::Instance,
        NativeDispatch::Class => crate::identity::DispatchSide::Class,
    };
    let descriptor_selector = Selector::try_decode_exact(record.selector()).map_err(|error| NativeSurfaceImportError::InvalidSelector {
        key: record.surface.key,
        details: error.to_string(),
    })?;
    let callable_spec = record.callable();

    // Rest selectors use a runtime family spelling (`call(***)`) but the
    // canonical semantic selector contains only fixed slots; the rest
    // parameter is carried by the signature shape below.  This is the
    // same identity projection used for source declarations and lets
    // native/source conformance compare the actual callable contract.
    let selector = if callable_spec.params.rest.is_some() {
        match &descriptor_selector.base {
            SelectorBase::Named(name) if descriptor_selector.kind == telos_common::selector::SelectorKind::Method => {
                let mut fixed_slots = Vec::with_capacity(callable_spec.params.positional.len() + callable_spec.params.labeled.len());
                fixed_slots.extend(std::iter::repeat_n(SelectorSlot::Positional, callable_spec.params.positional.len()));
                fixed_slots.extend(
                    callable_spec
                        .params
                        .labeled
                        .iter()
                        .map(|parameter| SelectorSlot::Label(parameter.label.to_string())),
                );
                Selector::method(name.clone(), fixed_slots).map_err(|error| NativeSurfaceImportError::InvalidSelector {
                    key: record.surface.key,
                    details: error.to_string(),
                })?
            }
            _ => descriptor_selector.clone(),
        }
    } else {
        descriptor_selector.clone()
    };

    let callable_id = crate::identity::CallableId::new(decl.clone(), selector.clone(), side).with_local(local);
    let (generic_signature, parameter_forms) =
        import_native_generic_signature(store, declarations, &universe_resolver, record.surface.key, &callable_id, callable_spec)?;
    let mut parameters = Vec::new();

    for (index, p_spec) in callable_spec.params.positional.iter().enumerate() {
        let knowledge = import_native_type(store, declarations, &parameter_forms, &universe_resolver, record.surface.key, p_spec)?;
        let name = if index == 0 { "other" } else { "arg" };
        parameters.push(crate::signature::CallableParameterSemantic::new(
            crate::identity::CallableParameterId::new(callable_id.clone(), index as u32),
            name,
            crate::declaration_type::DeclaredTypeFact::from_knowledge_with_basis(&knowledge, crate::declaration_type::DeclaredTypeBasis::NativeSignature),
        ));
    }

    for labeled in callable_spec.params.labeled {
        let knowledge = import_native_type(store, declarations, &parameter_forms, &universe_resolver, record.surface.key, labeled.ty)?;
        let index = parameters.len() as u32;
        parameters.push(
            crate::signature::CallableParameterSemantic::new(
                crate::identity::CallableParameterId::new(callable_id.clone(), index),
                labeled.label,
                crate::declaration_type::DeclaredTypeFact::from_knowledge_with_basis(&knowledge, crate::declaration_type::DeclaredTypeBasis::NativeSignature),
            )
            .with_label(labeled.label),
        );
    }

    if let Some(rest) = callable_spec.params.rest {
        let knowledge = rest
            .ty
            .map(|ty| import_native_type(store, declarations, &parameter_forms, &universe_resolver, record.surface.key, ty))
            .transpose()?
            .unwrap_or(TypeKnowledge::Unknown(UnknownReason::OpaqueNative));
        let index = parameters.len() as u32;
        parameters.push(
            crate::signature::CallableParameterSemantic::new(
                crate::identity::CallableParameterId::new(callable_id.clone(), index),
                "rest",
                crate::declaration_type::DeclaredTypeFact::from_knowledge_with_basis(&knowledge, crate::declaration_type::DeclaredTypeBasis::NativeSignature),
            )
            .with_rest(telos_ast::ast::RestMode::Complete),
        );
    }

    let return_knowledge = match record.flow() {
        ReturnFlowSpec::Receiver => {
            let self_ty = store.self_type(crate::types::parameter::SelfTypeTerm {
                owner: decl.clone(),
                side,
                role: crate::types::parameter::SelfRole::InstanceType,
            });
            TypeKnowledge::established(self_ty, EvidenceOrigin::NativeSignature)
        }
        ReturnFlowSpec::Never => TypeKnowledge::established(store.never(), EvidenceOrigin::NativeSignature),
        ReturnFlowSpec::Argument(index) => {
            parameters
                .get(index)
                .map(|parameter| parameter.declared_type.to_knowledge())
                .ok_or_else(|| NativeSurfaceImportError::UnsupportedMetadata {
                    key: record.surface.key,
                    reason: format!("return flow references missing parameter {index}"),
                })?
        }
        _ => import_native_type(
            store,
            declarations,
            &parameter_forms,
            &universe_resolver,
            record.surface.key,
            callable_spec.return_type,
        )?,
    };

    // A primary class-side `call()` whose native contract returns the
    // receiver's instance type preserves the declaration constructor
    // basis. This keeps generic parameters owner-relative during class
    // application instead of treating the result as an opaque native
    // value.
    let is_class_constructor =
        side == crate::identity::DispatchSide::Class && selector.encode() == "call()" && matches!(record.flow(), ReturnFlowSpec::Receiver);
    let declared_return_basis = if is_class_constructor {
        crate::declaration_type::DeclaredTypeBasis::ConstructorSemantics
    } else {
        crate::declaration_type::DeclaredTypeBasis::NativeSignature
    };

    Ok(crate::signature::CallableSemanticSignature {
        callable: callable_id.clone(),
        owner: decl.clone(),
        side,
        selector: selector.clone(),
        generics: generic_signature,
        parameters: parameters.into_boxed_slice(),
        declared_return: crate::declaration_type::DeclaredTypeFact::from_knowledge_with_basis(&return_knowledge, declared_return_basis),
        return_validation: crate::signature::ReturnContractValidation::NotApplicable,
        inferred_return: None,
        source: None,
        implementation: telos_common::modifier::ImplementationKind::Native,
        native_id: Some(record.id()),
        effects: record.effects(),
        raises: record.raises(),
        flow: record.flow(),
        lifecycle: record.lifecycle(),
        // Catalog rows carry no source `const` declaration. Static authority
        // for `const native` is established by the S05 static registry.
        static_call_contract: crate::signature::StaticCallContract::RuntimeOrdinary,
        is_final: false,
        is_intrinsic: false,
    })
}

/// Binds one source `native` callable to the typed-arm catalog row whose
/// exact contract it declares.
///
/// Returns `Ok(None)` when the callable's entry has no typed-arm rows, so the
/// caller continues with the sole-binding rules. Otherwise exactly one row
/// must match the source signature parameter-for-parameter and in its
/// result; the label of a row never participates. A broad row is never
/// accepted for a narrower arm: no match, or more than one, is a mismatch.
pub(crate) fn bind_native_typed_arm(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    signature: &crate::signature::CallableSemanticSignature,
) -> Result<Option<&'static NativeSurfaceRecord>, String> {
    let encoded = signature.selector.encode();
    let candidates = NATIVE_SURFACES
        .iter()
        .filter(|record| {
            record.surface.key.is_typed_arm()
                && record.selector() == encoded
                && crate::core_surface::universe_declaration(record.owner()) == signature.owner
                && match record.side() {
                    NativeDispatch::Instance => signature.side == crate::identity::DispatchSide::Instance,
                    NativeDispatch::Class => signature.side == crate::identity::DispatchSide::Class,
                }
        })
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Ok(None);
    }
    let mut bound = None;
    let mut nearest = None;
    for record in candidates {
        let native = native_signature_for_callable(store, declarations, record, signature.callable.local)
            .map_err(|error| format!("typed native arm `{}` cannot be imported: {error:?}", record.surface.key.arm))?;
        match signature.native_contract_mismatch_with_store(&native, Some(store)) {
            None if bound.is_some() => return Err("more than one exact native arm matches this signature".into()),
            None => bound = Some(record),
            Some(reason) => nearest = nearest.or(Some(reason)),
        }
    }
    match bound {
        Some(record) => Ok(Some(record)),
        None => Err(format!(
            "no exact native arm has this signature ({})",
            nearest.unwrap_or_else(|| "no candidate".into())
        )),
    }
}

/// Registers declaration surfaces and dispatch signatures dynamically from the canonical native surface catalog.
pub fn register_native_surfaces(
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    _resolver: &dyn crate::types::annotation::TypeResolver,
    _current_module: &crate::identity::ModuleId,
    dispatch: &mut crate::dispatch::SurfaceDispatchResolver,
) -> Result<NativeSurfaceImportReport, NativeSurfaceImportError> {
    register_native_surfaces_with_fingerprint(NATIVE_SURFACES, catalog_fingerprint(), store, declarations, dispatch)
}

/// Registers an explicit native record slice. The catalog-backed wrapper is
/// used by production bootstrap; this entry point keeps import behavior
/// testable for native/generated parity without adding a second semantic
/// registration path.
pub fn register_native_surfaces_from_records(
    native_records: &[NativeSurfaceRecord],
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    dispatch: &mut crate::dispatch::SurfaceDispatchResolver,
) -> Result<NativeSurfaceImportReport, NativeSurfaceImportError> {
    let fingerprint = catalog_fingerprint_for(native_records);
    register_native_surfaces_with_fingerprint(native_records, fingerprint, store, declarations, dispatch)
}

fn register_native_surfaces_with_fingerprint(
    native_records: &[NativeSurfaceRecord],
    fingerprint: NativeCatalogFingerprint,
    store: &mut TypeStore,
    declarations: &DeclarationTypeTable,
    dispatch: &mut crate::dispatch::SurfaceDispatchResolver,
) -> Result<NativeSurfaceImportReport, NativeSurfaceImportError> {
    use crate::surface::DeclarationSurface;

    let _universe_resolver = |key: UniverseKey| -> DeclarationId { crate::core_surface::universe_declaration(key) };

    let mut surfaces_by_decl: HashMap<DeclarationId, DeclarationSurface> = HashMap::new();
    let mut report = NativeSurfaceImportReport {
        fingerprint,
        ..NativeSurfaceImportReport::default()
    };
    let mut records: Vec<_> = native_records.iter().collect();
    records.sort_by_key(|record| record.surface.key.sort_key());

    for record in records {
        if record.surface.anchor == telos_native_meta::NativeAnchorPolicy::Hidden {
            continue;
        }

        let decl = crate::core_surface::universe_declaration(record.owner());
        let runtime_form = declarations.runtime_form(store, &decl);
        if runtime_form.is_none() {
            return Err(NativeSurfaceImportError::OwnerMissing { key: record.surface.key });
        }

        if let Some(t_self) = runtime_form {
            dispatch.register_type(t_self, decl.clone());
        }

        let side = match record.side() {
            NativeDispatch::Instance => crate::identity::DispatchSide::Instance,
            NativeDispatch::Class => crate::identity::DispatchSide::Class,
        };

        let descriptor_selector = Selector::try_decode_exact(record.selector()).map_err(|error| NativeSurfaceImportError::InvalidSelector {
            key: record.surface.key,
            details: error.to_string(),
        })?;
        let callable_spec = record.callable();

        let declared_arity = callable_spec.params.positional.len() + callable_spec.params.labeled.len();
        let selector_arity = match descriptor_selector.kind {
            telos_common::selector::SelectorKind::Getter => 0,
            telos_common::selector::SelectorKind::Setter => 1,
            telos_common::selector::SelectorKind::Method | telos_common::selector::SelectorKind::SubscriptGet => descriptor_selector.slots.len(),
            telos_common::selector::SelectorKind::SubscriptSet => descriptor_selector.slots.len() + 1,
        };
        if declared_arity != selector_arity && callable_spec.params.rest.is_none() {
            return Err(NativeSurfaceImportError::SelectorArityMismatch {
                key: record.surface.key,
                details: format!("selector has {selector_arity} slots but metadata has {declared_arity} parameters"),
            });
        }

        // An ABI-erased native row is only the runtime boundary descriptor.
        // Its Object slots are not a source-language callable contract, so it
        // must not become a semantic surface or signature-table fallback. The
        // required source anchor publishes the canonical generic signature.
        if record.surface.signature_mode == NativeSignatureMode::AbiErased {
            let object_type = |ty: &TypeExprSpec| matches!(ty, TypeExprSpec::Universe(UniverseKey::Object));
            let object_slots = callable_spec.params.rest.is_none()
                && callable_spec.params.positional.iter().all(object_type)
                && callable_spec.params.labeled.iter().all(|parameter| object_type(parameter.ty));
            if record.abi != PrimitiveAbi::Shape
                || record.anchor() != NativeAnchorPolicy::Required
                || !callable_spec.type_params.is_empty()
                || !callable_spec.constraints.is_empty()
                || callable_spec.params != record.params()
                || callable_spec.return_type != record.returns()
                || !object_slots
                || !object_type(callable_spec.return_type)
            {
                return Err(NativeSurfaceImportError::UnsupportedMetadata {
                    key: record.surface.key,
                    reason: "ABI-erased signature requires a required Shape anchor with fixed Object slots/result and no native generics".into(),
                });
            }
            report.imported_keys.push(record.id());
            continue;
        }

        // Exact typed-arm rows are not a selector-level surface. Each binds
        // one source callable of a typed route; the source declaration
        // publishes the arm's signature and `bind_native_typed_arm` attaches
        // the row whose exact contract it matches.
        if record.surface.key.is_typed_arm() {
            report.imported_keys.push(record.id());
            continue;
        }

        let canonical_signature = native_signature_for_callable(store, declarations, record, crate::identity::CallableLocalId::PRIMARY)?;
        let callable_id = canonical_signature.callable.clone();

        let projection = crate::checker::declaration_signature::project_semantic_signature(&canonical_signature);
        surfaces_by_decl
            .entry(decl.clone())
            .or_insert_with(|| DeclarationSurface::new(Some(decl.clone())))
            .add_callable(side, projection);
        report.imported_keys.push(record.id());
        report.callable_signatures.push((callable_id, canonical_signature));
    }

    for (decl, surface) in surfaces_by_decl {
        dispatch.register_surface(decl, surface);
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::declarations::bootstrap_universe_declarations;
    use crate::dispatch::SurfaceDispatchResolver;
    use crate::types::id::KindId;
    use crate::types::parameter::TypeParameterOwner;
    use crate::types::store::TypeStore;
    use telos_native_meta::{
        CallableTypeSpec, GenericConstraintSpec, KindSpec, NativeAnchorPolicy, NativeLifecycleSpec, NativeStability, NativeTrust, PrimitiveAbi,
        PrimitiveSurfaceSpec, TypeParameterSpec,
    };
    use telos_native_surface::{NativeMemberKind, NativeReturnShape, catalog_fingerprint_for};

    static GENERIC_PARAMETER_TYPE: TypeExprSpec = TypeExprSpec::Parameter("T");
    static OBJECT_TYPE: TypeExprSpec = TypeExprSpec::Universe(UniverseKey::Object);
    static GENERIC_TYPE_PARAMETER: TypeParameterSpec = TypeParameterSpec {
        name: "T",
        kind: KindSpec::Type,
    };
    static GENERIC_PARAMETERS: telos_native_meta::ParameterTupleSpec = telos_native_meta::ParameterTupleSpec {
        positional: &[GENERIC_PARAMETER_TYPE],
        labeled: &[],
        rest: None,
    };
    static GENERIC_CONSTRAINTS: [GenericConstraintSpec; 1] = [GenericConstraintSpec::Subtype {
        lower: &GENERIC_PARAMETER_TYPE,
        upper: &OBJECT_TYPE,
    }];
    static GENERIC_CALLABLE: CallableTypeSpec = CallableTypeSpec {
        type_params: &[GENERIC_TYPE_PARAMETER],
        params: &GENERIC_PARAMETERS,
        return_type: &GENERIC_PARAMETER_TYPE,
        constraints: &GENERIC_CONSTRAINTS,
    };
    static GENERIC_RECORD: NativeSurfaceRecord = NativeSurfaceRecord {
        surface: PrimitiveSurfaceSpec {
            key: PrimitiveKey {
                owner: UniverseKey::Object,
                side: NativeDispatch::Instance,
                selector: "identity(_)",
                arm: "",
            },
            visibility: telos_native_meta::NativeVisibility::Public,
            stability: NativeStability::Stable,
            anchor: NativeAnchorPolicy::Required,
            signature_mode: telos_native_meta::NativeSignatureMode::Exact,
            params: &GENERIC_PARAMETERS,
            returns: &GENERIC_PARAMETER_TYPE,
            callable: &GENERIC_CALLABLE,
            raises: telos_native_meta::RaisesSpec::Unknown,
            effects: telos_native_meta::EffectSpec::Pure,
            flow: ReturnFlowSpec::Value,
            termination: telos_native_meta::TerminationSpec::Unknown,
            since: None,
            deprecated_since: None,
            replacement: None,
            lifecycle: NativeLifecycleSpec::UNKNOWN,
            intrinsic: None,
            runtime_intrinsic: None,
            trust: NativeTrust::Ordinary,
            docs: None,
            conceptual: None,
        },
        kind: NativeMemberKind::Method,
        abi: PrimitiveAbi::Value,
        return_shape: NativeReturnShape::Unknown,
    };

    #[test]
    fn generic_native_surface_imports_callable_owned_signature_and_constraints() {
        let mut store = TypeStore::new();
        let resolver = crate::core_surface::universe_declaration;
        let declarations = bootstrap_universe_declarations(&mut store, &resolver);
        let mut dispatch = SurfaceDispatchResolver::new();
        let report = register_native_surfaces_from_records(&[GENERIC_RECORD], &mut store, &declarations, &mut dispatch).expect("native import");

        let mut changed_surface = GENERIC_RECORD.surface;
        changed_surface.docs = Some("changed test documentation");
        let changed_record = NativeSurfaceRecord {
            surface: changed_surface,
            ..GENERIC_RECORD
        };
        let changed_records = [changed_record];
        let changed_fingerprint = catalog_fingerprint_for(&changed_records);
        let changed_report =
            register_native_surfaces_from_records(&changed_records, &mut store, &declarations, &mut dispatch).expect("modified native catalog imports");

        let (callable, signature) = report.callable_signatures.first().expect("imported callable");
        let generics = signature.generics.as_ref().expect("generic native signature");
        assert_eq!(generics.owner, TypeParameterOwner::Callable(callable.clone()));
        assert_eq!(generics.parameters.len(), 1);
        assert_eq!(generics.constraints.len(), 1);
        assert_eq!(store.type_parameter(generics.parameters[0]).owner, generics.owner);
        assert_eq!(
            signature.parameters[0].declared_type.to_knowledge().ty(),
            signature.declared_return.to_knowledge().ty()
        );
        assert_eq!(report.fingerprint, catalog_fingerprint_for(&[GENERIC_RECORD]));
        assert_eq!(changed_report.fingerprint, changed_fingerprint);
        assert_ne!(changed_report.fingerprint, report.fingerprint);
        assert_eq!(callable.owner, crate::core_surface::universe_declaration(UniverseKey::Object));
    }

    #[test]
    fn tuple_native_member_metadata_lowers_to_canonical_dependent_returns() {
        use crate::types::store::TypeData;
        use crate::types::type_member::{ProjectionSubject, TypeLevelProjection, TypeMemberDeclarationId, TypeMemberSelector};

        static SELF: TypeExprSpec = TypeExprSpec::SelfType;
        static SELF_ELEMENT: TypeExprSpec = TypeExprSpec::Member {
            subject: &SELF,
            name: "Element",
        };
        static SELF_LABELED: TypeExprSpec = TypeExprSpec::Member {
            subject: &SELF,
            name: "Labeled",
        };
        static SELF_LABELED_ELEMENT: TypeExprSpec = TypeExprSpec::Member {
            subject: &SELF_LABELED,
            name: "Element",
        };

        let mut store = TypeStore::new();
        let resolver = crate::core_surface::universe_declaration;
        let declarations = bootstrap_universe_declarations(&mut store, &resolver);
        let tuple = resolver(UniverseKey::Tuple);
        let key = PrimitiveKey {
            owner: UniverseKey::Tuple,
            side: NativeDispatch::Instance,
            selector: "[_]",
            arm: "test",
        };
        let parameters = HashMap::new();

        let element = import_native_type(&mut store, &declarations, &parameters, &resolver, key, &SELF_ELEMENT)
            .expect("Self::Element metadata")
            .ty()
            .expect("canonical Element type");
        let self_ty = store.self_type(crate::types::parameter::SelfTypeTerm {
            owner: tuple.clone(),
            side: crate::identity::DispatchSide::Instance,
            role: crate::types::parameter::SelfRole::InstanceType,
        });
        let element_selector = TypeMemberSelector::named("Element");
        let expected_element = store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(self_ty),
                selector: element_selector.clone(),
                arguments: Box::new([]),
                source_declaration: Some(TypeMemberDeclarationId::new(tuple.clone(), element_selector.clone())),
                viewer: None,
            },
            KindId::TYPE,
        );
        assert_eq!(element, expected_element);

        let labeled_element = import_native_type(&mut store, &declarations, &parameters, &resolver, key, &SELF_LABELED_ELEMENT)
            .expect("Self::Labeled::Element metadata")
            .ty()
            .expect("canonical labeled Element type");
        let signature = declarations.generic_signature(&tuple).expect("Tuple generic signature");
        let [complete_parameter] = signature.parameters.as_ref() else {
            panic!("Tuple must have one complete-pack parameter")
        };
        let complete = store.parameter_form(*complete_parameter);
        let labeled = store.project_labeled(complete).expect("Tuple labeled lane");
        let empty_positionals = store.type_pack(Box::new([])).unwrap();
        let labeled_tuple = store.tuple_from_packs(empty_positionals, labeled).expect("labeled-only Tuple");
        let expected_labeled_element = store.type_member_projection(
            TypeLevelProjection {
                subject: ProjectionSubject::Type(labeled_tuple),
                selector: element_selector.clone(),
                arguments: Box::new([]),
                source_declaration: Some(TypeMemberDeclarationId::new(tuple, element_selector)),
                viewer: None,
            },
            KindId::TYPE,
        );
        assert_eq!(labeled_element, expected_labeled_element);
        assert!(matches!(store.get(labeled_tuple), TypeData::TupleFromPacks { .. }));
    }

    #[test]
    fn intrinsic_tuple_native_import_uses_runtime_owner_projection() {
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        let tuple = crate::core_surface::universe_declaration(UniverseKey::Tuple);
        let mut tuple_info = declarations.get(&tuple).expect("canonical Tuple declaration").clone();
        let semantic_only_form = store.unit();
        tuple_info.form = semantic_only_form;
        let mut declarations = declarations;
        declarations.replace_authoritative(tuple_info);
        let runtime_form = declarations.runtime_form(&mut store, &tuple).expect("Tuple runtime projection");
        assert_ne!(runtime_form, semantic_only_form);

        let mut dispatch = SurfaceDispatchResolver::new();
        let resolver = crate::types::annotation::SimpleTypeResolver::new();
        let report = register_native_surfaces(&mut store, &declarations, &resolver, &crate::identity::ModuleId::universe_root(), &mut dispatch)
            .expect("native catalog imports through the runtime projection");

        assert_eq!(report.fingerprint, catalog_fingerprint());
        assert!(
            report.callable_signatures.iter().any(|(callable, _)| callable.owner == tuple),
            "canonical Tuple native methods retain the Tuple declaration owner"
        );
        assert_eq!(dispatch.declaration_for_type(runtime_form), Some(&tuple));
        assert_eq!(dispatch.declaration_for_type(semantic_only_form), None);
    }

    #[test]
    fn intrinsic_family_keeps_its_static_contract_separate_from_runtime_form() {
        let mut store = TypeStore::new();
        let declarations = bootstrap_universe_declarations(&mut store, &crate::core_surface::universe_declaration);
        for (key, parameter_kind, parameter_mode) in [
            (
                UniverseKey::Tuple,
                KindId::COMPLETE_TYPE_PACK,
                super::super::parameter::GenericParameterMode::CompletePack,
            ),
            (
                UniverseKey::Record,
                KindId::RECORD_ROW,
                super::super::parameter::GenericParameterMode::LabeledPack,
            ),
        ] {
            let declaration = crate::core_surface::universe_declaration(key);
            let semantic_form = declarations.form(&declaration).expect("intrinsic semantic family");
            let runtime_form = declarations.runtime_form(&mut store, &declaration).expect("runtime owner projection");
            assert_eq!(store.kind_of(semantic_form), store.arrow_kind_from_kinds(&[parameter_kind], KindId::TYPE));
            assert_eq!(
                declarations.form(&declaration),
                Some(semantic_form),
                "runtime projection must not replace the family form"
            );
            assert_eq!(store.kind_of(runtime_form), KindId::TYPE);
            assert_ne!(semantic_form, runtime_form);
            let signature = declarations.generic_signature(&declaration).expect("generic family contract");
            assert_eq!(signature.parameters.len(), 1);
            assert_eq!(signature.parameter_modes.as_ref(), &[parameter_mode]);
            assert_eq!(store.type_parameter(signature.parameters[0]).kind, parameter_kind);
        }
    }
}
