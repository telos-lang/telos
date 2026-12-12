//! Type environment, specialization views, and lazy member projection.

use super::id::{RecordRowId, TypeId, TypeParameterId};
use super::instantiation::{GenericInstantiation, RowMaterializationMode, TypeMaterializationError, materialize_type};
use super::row::{AnonymousRecordRemainder, RecordRowField, RecordRowTail, SurfaceRowTail};
use super::store::{AnonymousTupleRemainder, CallableParameterType, CallableType, TupleTypeElement, TypeData, TypeStore};
use super::substitution::TypeSubstitution;
use crate::checker::analysis_map::{AnalysisMap, FrozenAnalysisMapMutation};
use crate::checker::analysis_set::{AnalysisSet, FrozenAnalysisSetMutation};
use crate::identity::CallableId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrozenTypeEnvironmentMutation {
    Bindings,
    ValueBindings,
    DynamicBindings,
    RowBindings,
}

/// An environment mapping type parameters and `Self` bindings for lazy specialization.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TypeEnvironment {
    pub bindings: AnalysisMap<TypeParameterId, TypeId>,
    pub value_bindings: AnalysisMap<TypeParameterId, crate::static_value::StaticValueId>,
    pub dynamic_bindings: AnalysisSet<TypeParameterId>,
    pub row_bindings: AnalysisMap<TypeParameterId, RecordRowId>,
    pub self_binding: Option<TypeId>,
}

impl TypeEnvironment {
    pub fn new() -> Self {
        Self::default()
    }

    fn ensure_source_mutable(&self) -> Result<(), FrozenTypeEnvironmentMutation> {
        if self.bindings.is_frozen() {
            return Err(FrozenTypeEnvironmentMutation::Bindings);
        }
        if self.value_bindings.is_frozen() {
            return Err(FrozenTypeEnvironmentMutation::ValueBindings);
        }
        if self.dynamic_bindings.is_frozen() {
            return Err(FrozenTypeEnvironmentMutation::DynamicBindings);
        }
        if self.row_bindings.is_frozen() {
            return Err(FrozenTypeEnvironmentMutation::RowBindings);
        }
        Ok(())
    }

    pub fn bind_param(&mut self, param: TypeParameterId, ty: TypeId) -> Result<(), FrozenTypeEnvironmentMutation> {
        self.ensure_source_mutable()?;
        self.value_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::ValueBindings)?;
        self.dynamic_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisSetMutation| FrozenTypeEnvironmentMutation::DynamicBindings)?;
        self.row_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::RowBindings)?;
        self.bindings
            .insert_source(param, ty)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::Bindings)?;
        Ok(())
    }

    pub fn bind_value(&mut self, param: TypeParameterId, value: crate::static_value::StaticValueId) -> Result<(), FrozenTypeEnvironmentMutation> {
        self.ensure_source_mutable()?;
        self.bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::Bindings)?;
        self.dynamic_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisSetMutation| FrozenTypeEnvironmentMutation::DynamicBindings)?;
        self.row_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::RowBindings)?;
        self.value_bindings
            .insert_source(param, value)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::ValueBindings)?;
        Ok(())
    }

    pub fn bind_dynamic(&mut self, param: TypeParameterId) -> Result<(), FrozenTypeEnvironmentMutation> {
        self.ensure_source_mutable()?;
        self.bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::Bindings)?;
        self.value_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::ValueBindings)?;
        self.row_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::RowBindings)?;
        self.dynamic_bindings
            .insert_source(param)
            .map_err(|FrozenAnalysisSetMutation| FrozenTypeEnvironmentMutation::DynamicBindings)?;
        Ok(())
    }

    pub fn is_dynamic(&self, param: TypeParameterId) -> bool {
        self.dynamic_bindings.contains(&param)
    }

    pub fn bind_row(&mut self, param: TypeParameterId, row: RecordRowId) -> Result<(), FrozenTypeEnvironmentMutation> {
        self.ensure_source_mutable()?;
        self.bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::Bindings)?;
        self.value_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::ValueBindings)?;
        self.dynamic_bindings
            .remove_source(&param)
            .map_err(|FrozenAnalysisSetMutation| FrozenTypeEnvironmentMutation::DynamicBindings)?;
        self.row_bindings
            .insert_source(param, row)
            .map_err(|FrozenAnalysisMapMutation| FrozenTypeEnvironmentMutation::RowBindings)?;
        Ok(())
    }

    /// Returns the one canonical argument category bound to `param`, if any.
    pub fn argument(&self, param: TypeParameterId) -> Option<super::store::StaticArgument> {
        self.bindings
            .get(&param)
            .copied()
            .map(super::store::StaticArgument::Term)
            .or_else(|| self.value_bindings.get(&param).copied().map(super::store::StaticArgument::Value))
            .or_else(|| self.dynamic_bindings.contains(&param).then_some(super::store::StaticArgument::DynamicType))
            .or_else(|| self.row_bindings.get(&param).copied().map(super::store::StaticArgument::RecordRow))
    }

    pub fn bind_self(&mut self, ty: TypeId) -> Result<(), FrozenTypeEnvironmentMutation> {
        self.ensure_source_mutable()?;
        self.self_binding = Some(ty);
        Ok(())
    }

    pub fn get_param(&self, param: TypeParameterId) -> Option<TypeId> {
        self.bindings.get(&param).copied()
    }

    pub fn get_value(&self, param: TypeParameterId) -> Option<crate::static_value::StaticValueId> {
        self.value_bindings.get(&param).copied()
    }

    pub fn get_row(&self, param: TypeParameterId) -> Option<RecordRowId> {
        self.row_bindings.get(&param).copied()
    }

    pub fn get_self(&self) -> Option<TypeId> {
        self.self_binding
    }

    pub fn is_empty(&self) -> bool {
        self.bindings.is_empty()
            && self.value_bindings.is_empty()
            && self.dynamic_bindings.is_empty()
            && self.row_bindings.is_empty()
            && self.self_binding.is_none()
    }

    pub fn to_substitution(&self) -> TypeSubstitution {
        let mut subst = TypeSubstitution::new();
        for (&p, &t) in &self.bindings {
            subst.bind(p, t);
        }
        for (&p, &v) in &self.value_bindings {
            subst.bind_value(p, v);
        }
        subst
    }

    pub fn to_generic_instantiation(&self) -> GenericInstantiation {
        let mut instantiation = GenericInstantiation::default();
        for (&parameter, &ty) in &self.bindings {
            instantiation.bind_type(parameter, ty);
        }
        for (&parameter, &val) in &self.value_bindings {
            instantiation.bind_value(parameter, val);
        }
        for (&parameter, &row) in &self.row_bindings {
            instantiation.bind_row(parameter, row);
        }
        for &parameter in &self.dynamic_bindings {
            instantiation.bind_dynamic(parameter);
        }
        instantiation
    }
}

/// A lazy view of a `TypeId` under a specialization `TypeEnvironment`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypeView {
    pub root: TypeId,
    pub environment: TypeEnvironment,
}

impl TypeView {
    pub fn new(root: TypeId, environment: TypeEnvironment) -> Self {
        Self { root, environment }
    }

    pub fn identity(root: TypeId) -> Self {
        Self {
            root,
            environment: TypeEnvironment::new(),
        }
    }

    /// Materializes this lazy view into a canonical `TypeId` in `store`.
    pub fn materialize(&self, store: &mut TypeStore) -> TypeId {
        if self.environment.is_empty() {
            return self.root;
        }
        materialize_view(store, self.root, &self.environment)
    }

    /// Materializes this view into knowledge-bearing `TypeKnowledge`.
    pub fn materialize_knowledge(&self, store: &mut TypeStore) -> crate::types::evidence::TypeKnowledge {
        if self.environment.is_empty() {
            return crate::types::evidence::TypeKnowledge::assumed(self.root, crate::types::evidence::EvidenceOrigin::CallableSignature);
        }
        if let TypeData::Parameter(param) = store.get(self.root) {
            if self.environment.is_dynamic(*param) {
                return crate::types::evidence::TypeKnowledge::Dynamic(crate::types::evidence::DynamicReason::ExplicitEscape);
            }
        }
        let materialized = self.materialize(store);
        crate::types::evidence::TypeKnowledge::assumed(materialized, crate::types::evidence::EvidenceOrigin::CallableSignature)
    }

    pub fn materialize_checked(&self, store: &mut TypeStore, row_mode: RowMaterializationMode) -> Result<TypeId, TypeMaterializationError> {
        let instantiation = self.environment.to_generic_instantiation();
        materialize_type(store, self.root, &instantiation, row_mode)
    }
}

/// Materializes a nested Record row reference under `env`, keeping the source
/// row when the materialized row has no canonical form.
fn materialize_view_row_id(store: &mut TypeStore, row_id: RecordRowId, env: &TypeEnvironment) -> RecordRowId {
    let (fields, tail) = materialize_view_row(store, row_id, env, &mut Vec::new());
    store.record_row_checked(fields, tail).unwrap_or(row_id)
}

/// Materializes a Record row's fields and tail under `env`.
///
/// Field types and anonymous tail payloads are specialized; a captured
/// `Parameter(R)` tail with a row binding in `env` is expanded into the bound
/// row's fields and tail. `visiting` guards against cyclic row bindings, which
/// leave the offending tail unexpanded.
fn materialize_view_row(
    store: &mut TypeStore,
    row_id: RecordRowId,
    env: &TypeEnvironment,
    visiting: &mut Vec<TypeParameterId>,
) -> (Vec<RecordRowField>, RecordRowTail) {
    let (fields, tail) = {
        let row = store.record_row(row_id);
        (row.fields.to_vec(), row.tail)
    };
    let mut fields: Vec<RecordRowField> = fields
        .into_iter()
        .map(|f| RecordRowField {
            key: f.key,
            ty: materialize_view(store, f.ty, env),
            presence: f.presence,
        })
        .collect();
    let tail = match tail {
        RecordRowTail::Closed => RecordRowTail::Closed,
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained { key_type }) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Unconstrained {
            key_type: materialize_view(store, key_type, env),
        }),
        RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed { key_type, value_type }) => RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
            key_type: materialize_view(store, key_type, env),
            value_type: materialize_view(store, value_type, env),
        }),
        RecordRowTail::Projection(projection) => RecordRowTail::Projection(materialize_view(store, projection, env)),
        RecordRowTail::Parameter(parameter) => match env.get_row(parameter) {
            Some(bound_row) if !visiting.contains(&parameter) => {
                visiting.push(parameter);
                let (bound_fields, bound_tail) = materialize_view_row(store, bound_row, env, visiting);
                visiting.pop();
                fields.extend(bound_fields);
                bound_tail
            }
            _ => RecordRowTail::Parameter(parameter),
        },
    };
    (fields, tail)
}

fn materialize_view(store: &mut TypeStore, ty: TypeId, env: &TypeEnvironment) -> TypeId {
    match store.get(ty).clone() {
        TypeData::Parameter(param) => {
            if let Some(replacement) = env.get_param(param) {
                replacement
            } else {
                ty
            }
        }
        TypeData::SelfType(_term) => {
            if let Some(self_ty) = env.get_self() {
                self_ty
            } else {
                ty
            }
        }
        TypeData::AssociatedProjection(projection) => {
            let subject = materialize_view(store, projection.subject, env);
            let arguments = projection
                .trait_ref
                .arguments
                .iter()
                .map(|&argument| materialize_view(store, argument, env))
                .collect::<Vec<_>>()
                .into_boxed_slice();
            store.associated_projection(
                subject,
                crate::traits::TraitRef::new(projection.trait_ref.declaration, arguments),
                projection.requirement,
            )
        }
        TypeData::TypeMemberProjection(projection) => {
            let kind = store.kind_of(ty);
            let subject = match &projection.subject {
                super::type_member::ProjectionSubject::Type(sub_ty) => super::type_member::ProjectionSubject::Type(materialize_view(store, *sub_ty, env)),
                super::type_member::ProjectionSubject::RecordRow(row_id) => {
                    super::type_member::ProjectionSubject::RecordRow(materialize_view_row_id(store, *row_id, env))
                }
            };
            let arguments = projection
                .arguments
                .iter()
                .map(|arg| match arg {
                    super::type_member::TypeMemberArgument::Type(arg_ty) => super::type_member::TypeMemberArgument::Type(materialize_view(store, *arg_ty, env)),
                    super::type_member::TypeMemberArgument::Const(c) => super::type_member::TypeMemberArgument::Const(c.clone()),
                    super::type_member::TypeMemberArgument::RecordRow(row_id) => {
                        super::type_member::TypeMemberArgument::RecordRow(materialize_view_row_id(store, *row_id, env))
                    }
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            store.type_member_projection(
                super::type_member::TypeLevelProjection {
                    subject,
                    selector: projection.selector.clone(),
                    arguments,
                    source_declaration: projection.source_declaration.clone(),
                    viewer: projection.viewer.clone(),
                },
                kind,
            )
        }
        TypeData::Applied { origin, arguments } => {
            let subst_origin = materialize_view(store, origin, env);
            let subst_args = arguments
                .iter()
                .map(|argument| match argument {
                    super::store::StaticArgument::Term(arg) => {
                        if let TypeData::Parameter(param) = store.get(*arg) {
                            if env.is_dynamic(*param) {
                                return super::store::StaticArgument::DynamicType;
                            }
                            if let Some(value) = env.get_value(*param) {
                                return super::store::StaticArgument::Value(value);
                            }
                        }
                        super::store::StaticArgument::Term(materialize_view(store, *arg, env))
                    }
                    super::store::StaticArgument::RecordRow(row) => super::store::StaticArgument::RecordRow(materialize_view_row_id(store, *row, env)),
                    super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                    super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                })
                .collect::<Vec<_>>();
            store.apply_static_form(subst_origin, &subst_args).unwrap_or(ty)
        }
        TypeData::StaticApplication {
            definition,
            arguments,
            result_kind,
        } => {
            let arguments = arguments
                .iter()
                .map(|arg| match arg {
                    super::store::StaticArgument::Term(arg) => {
                        if let TypeData::Parameter(param) = store.get(*arg) {
                            if env.is_dynamic(*param) {
                                return super::store::StaticArgument::DynamicType;
                            }
                            if let Some(value) = env.get_value(*param) {
                                return super::store::StaticArgument::Value(value);
                            }
                        }
                        super::store::StaticArgument::Term(materialize_view(store, *arg, env))
                    }
                    super::store::StaticArgument::RecordRow(row) => super::store::StaticArgument::RecordRow(materialize_view_row_id(store, *row, env)),
                    super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                    super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            store.intern_with_kind(
                TypeData::StaticApplication {
                    definition,
                    arguments,
                    result_kind,
                },
                result_kind,
            )
        }
        TypeData::ExactCase { variant, enum_type } => {
            let subst_enum = materialize_view(store, enum_type, env);
            let variant_id = store.variant_identity(variant).clone();
            store.exact_case_type(&variant_id, subst_enum).unwrap_or(ty)
        }
        TypeData::Union(members) => {
            let subst_members: Vec<TypeId> = members.iter().map(|&m| materialize_view(store, m, env)).collect();
            store.union(&subst_members)
        }
        TypeData::Intersection(members) => {
            let subst_members: Vec<TypeId> = members.iter().map(|&m| materialize_view(store, m, env)).collect();
            store.intersection(&subst_members)
        }
        TypeData::Tuple(elems) => {
            let subst_elems: Vec<TupleTypeElement> = elems
                .elements
                .iter()
                .map(|e| TupleTypeElement {
                    label: e.label.clone(),
                    ty: materialize_view(store, e.ty, env),
                })
                .collect();
            let positional_remainder = match elems.positional_remainder {
                AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainder::Typed(materialize_view(store, t, env)),
                remainder => remainder,
            };
            let labeled_remainder = match elems.labeled_remainder {
                AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainder::Typed(materialize_view(store, t, env)),
                remainder => remainder,
            };
            store.open_tuple(subst_elems.into_boxed_slice(), positional_remainder, labeled_remainder)
        }
        TypeData::Record(row_id) => {
            let mut visiting = Vec::new();
            let (fields, tail) = materialize_view_row(store, row_id, env, &mut visiting);
            match store.record_row_type_checked(fields, tail) {
                Ok(materialized) => materialized,
                // A bound row whose fields collide with the captured row's own
                // fields has no canonical merge; keep the source shape rather
                // than fabricate one.
                Err(_) => ty,
            }
        }
        TypeData::Surface(row_id) | TypeData::SurfaceRow(row_id) | TypeData::RecursiveSurface(row_id) => {
            let kind_tag = store.get(ty).clone();
            let mapped = store
                .map_surface_row(
                    row_id,
                    |s, child| Ok::<TypeId, ()>(materialize_view(s, child, env)),
                    |_, param| {
                        Ok(match env.bindings.get(&param) {
                            Some(bound) => SurfaceRowTail::Projection(*bound),
                            None => SurfaceRowTail::Parameter(param),
                        })
                    },
                )
                .expect("infallible surface view materialization");
            match kind_tag {
                TypeData::Surface(_) => store.surface_from_row(mapped),
                TypeData::SurfaceRow(_) => store.surface_row_type(mapped),
                TypeData::RecursiveSurface(_) => store.recursive_surface(mapped),
                _ => unreachable!(),
            }
        }
        TypeData::SurfaceSelf(_) => ty,
        TypeData::Callable(call) => {
            let params: Vec<CallableParameterType> = call
                .parameters
                .iter()
                .map(|p| CallableParameterType {
                    label: p.label.clone(),
                    ty: materialize_view(store, p.ty, env),
                    rest: p.rest,
                    rest_value: p.rest_value,
                })
                .collect();
            let return_type = materialize_view(store, call.return_type, env);
            store.callable(CallableType {
                parameters: params.into_boxed_slice(),
                return_type,
            })
        }
        TypeData::Family(fid) => {
            let family = store.get_family(fid).clone();
            let subst_members: Vec<crate::types::family::FamilyMemberType> = family
                .members
                .iter()
                .map(|m| crate::types::family::FamilyMemberType {
                    operation: m.operation.clone(),
                    member_kind: m.member_kind,
                    ty: materialize_view(store, m.ty, env),
                })
                .collect();
            store.family_type(subst_members).unwrap_or(ty)
        }
        TypeData::Lambda(lambda_id) => {
            let substitution = env.to_substitution();
            if substitution.is_empty() {
                ty
            } else {
                store.substitute_type_lambda(lambda_id, &substitution)
            }
        }
        TypeData::TypePack(elements) => {
            let subst_elements: Vec<TypeId> = elements.iter().map(|&elem| materialize_view(store, elem, env)).collect();
            store.type_pack(subst_elements.into_boxed_slice()).unwrap_or(ty)
        }
        TypeData::OpenTypePack { fixed, remainder } => {
            let fixed = fixed.iter().map(|&elem| materialize_view(store, elem, env)).collect::<Vec<_>>();
            let remainder = match remainder {
                AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainder::Typed(materialize_view(store, t, env)),
                remainder => remainder,
            };
            store.open_type_pack(fixed.into_boxed_slice(), remainder).unwrap_or(ty)
        }
        TypeData::LabeledTypePack(elements) => {
            let subst_elements: Vec<crate::types::store::LabeledTypePackElement> = elements
                .iter()
                .map(|elem| crate::types::store::LabeledTypePackElement {
                    label: elem.label.clone(),
                    element: materialize_view(store, elem.element, env),
                })
                .collect();
            store.labeled_type_pack(subst_elements.into_boxed_slice()).unwrap_or(ty)
        }
        TypeData::OpenLabeledTypePack { fixed, remainder } => {
            let fixed = fixed
                .iter()
                .map(|elem| crate::types::store::LabeledTypePackElement {
                    label: elem.label.clone(),
                    element: materialize_view(store, elem.element, env),
                })
                .collect::<Vec<_>>();
            let remainder = match remainder {
                AnonymousTupleRemainder::Typed(t) => AnonymousTupleRemainder::Typed(materialize_view(store, t, env)),
                remainder => remainder,
            };
            store.open_labeled_type_pack(fixed.into_boxed_slice(), remainder).unwrap_or(ty)
        }
        TypeData::Pack(pack) => {
            let subst_elements: Vec<super::store::PackTypeElement> = pack
                .elements
                .iter()
                .map(|elem| super::store::PackTypeElement {
                    label: elem.label.clone(),
                    ty: materialize_view(store, elem.ty, env),
                })
                .collect();
            let pos_rem = match pack.positional_remainder {
                super::store::AnonymousTupleRemainder::Typed(t) => super::store::AnonymousTupleRemainder::Typed(materialize_view(store, t, env)),
                rem => rem,
            };
            let lab_rem = match pack.labeled_remainder {
                super::store::AnonymousTupleRemainder::Typed(t) => super::store::AnonymousTupleRemainder::Typed(materialize_view(store, t, env)),
                rem => rem,
            };
            store.open_pack(subst_elements.into_boxed_slice(), pos_rem, lab_rem).unwrap_or(ty)
        }
        TypeData::PackFromPacks { positionals, labeled } => {
            let subst_pos = materialize_view(store, positionals, env);
            let subst_lab = materialize_view(store, labeled, env);
            store.pack_from_packs(subst_pos, subst_lab).unwrap_or(ty)
        }
        TypeData::TupleFromPacks { positionals, labeled } => {
            let subst_pos = materialize_view(store, positionals, env);
            let subst_lab = materialize_view(store, labeled, env);
            store.tuple_from_packs(subst_pos, subst_lab).unwrap_or(ty)
        }
        TypeData::CallableFromPacks {
            positionals,
            labeled,
            return_type,
        } => {
            let subst_pos = materialize_view(store, positionals, env);
            let subst_lab = materialize_view(store, labeled, env);
            let subst_ret = materialize_view(store, return_type, env);
            store.callable_from_packs(subst_pos, subst_lab, subst_ret).unwrap_or(ty)
        }
        TypeData::CompleteTypePack { positionals, labeled } => {
            let positionals = materialize_view(store, positionals, env);
            let labeled = materialize_view(store, labeled, env);
            store.complete_type_pack(positionals, labeled).unwrap_or(ty)
        }
        TypeData::TypePackConcat(segments) => {
            let segments = segments.iter().map(|&segment| materialize_view(store, segment, env)).collect::<Vec<_>>();
            store.type_pack_concat(&segments).unwrap_or(ty)
        }
        TypeData::LabeledTypePackConcat(segments) => {
            let segments = segments.iter().map(|&segment| materialize_view(store, segment, env)).collect::<Vec<_>>();
            store.labeled_type_pack_concat(&segments).unwrap_or(ty)
        }
        TypeData::StaticData(term) => {
            let arguments = term
                .arguments
                .iter()
                .map(|argument| match argument {
                    super::store::StaticArgument::Term(argument) => super::store::StaticArgument::Term(materialize_view(store, *argument, env)),
                    super::store::StaticArgument::RecordRow(row) => super::store::StaticArgument::RecordRow(materialize_view_row_id(store, *row, env)),
                    super::store::StaticArgument::DynamicType => super::store::StaticArgument::DynamicType,
                    super::store::StaticArgument::Value(value) => super::store::StaticArgument::Value(*value),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice();
            store.static_data(term.domain, term.constructor, arguments).unwrap_or(ty)
        }
        TypeData::ConstInt(_) | TypeData::Exact(_) => ty,
        TypeData::Existential { trait_ref, associated } => store.map_existential(&trait_ref, &associated, |store, ty| materialize_view(store, ty, env)),
        TypeData::Never
        | TypeData::Unit
        | TypeData::Any
        | TypeData::Nominal { .. }
        | TypeData::StaticDomainForm { .. }
        | TypeData::ClassObject { .. }
        | TypeData::TypeForm(_)
        | TypeData::BoundType(_) => ty,
    }
}

/// A specialized view over a callable member.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpecializedCallableView {
    pub callable: CallableId,
    pub environment: TypeEnvironment,
}

/// A specialized member view (method or field).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpecializedMemberView {
    pub callable: Option<CallableId>,
    pub environment: TypeEnvironment,
}

#[cfg(test)]
mod tests {
    use super::{FrozenTypeEnvironmentMutation, TypeEnvironment};
    use crate::checker::analysis_map::AnalysisMap;
    use crate::checker::analysis_set::AnalysisSet;
    use crate::types::id::{RecordRowId, TypeId, TypeParameterId};
    use telos_type_meta::allocation::AllocationBudget;

    #[test]
    fn source_environment_bindings_preserve_single_argument_category() {
        let parameter = TypeParameterId(1);
        let mut environment = TypeEnvironment::new();
        environment.bind_param(parameter, TypeId(2)).unwrap();
        assert_eq!(environment.argument(parameter), Some(crate::types::store::StaticArgument::Term(TypeId(2))));
        environment.bind_dynamic(parameter).unwrap();
        assert_eq!(environment.argument(parameter), Some(crate::types::store::StaticArgument::DynamicType));
        environment.bind_row(parameter, RecordRowId(3)).unwrap();
        assert_eq!(
            environment.argument(parameter),
            Some(crate::types::store::StaticArgument::RecordRow(RecordRowId(3)))
        );
    }

    #[test]
    fn a_frozen_nested_environment_collection_rejects_binding_without_partial_mutation() {
        let parameter = TypeParameterId(1);
        let mut allocations = AllocationBudget::new(4096);
        let mut entries = allocations.vector(1).unwrap();
        entries.push(parameter);
        let dynamic_bindings = AnalysisSet::from_budgeted_entries(entries, &mut allocations).unwrap();
        let mut environment = TypeEnvironment {
            bindings: AnalysisMap::from([(parameter, TypeId(2))]),
            value_bindings: AnalysisMap::new(),
            dynamic_bindings,
            row_bindings: AnalysisMap::new(),
            self_binding: None,
        };

        assert_eq!(environment.bind_dynamic(parameter), Err(FrozenTypeEnvironmentMutation::DynamicBindings));
        assert_eq!(environment.argument(parameter), Some(crate::types::store::StaticArgument::Term(TypeId(2))));
        assert_eq!(environment.bind_self(TypeId(4)), Err(FrozenTypeEnvironmentMutation::DynamicBindings));
        assert_eq!(environment.get_self(), None);
    }

    struct Fixture {
        store: crate::types::store::TypeStore,
        t: TypeParameterId,
        r: TypeParameterId,
        int: TypeId,
        key: TypeId,
    }

    fn fixture() -> Fixture {
        use crate::identity::DeclarationId;
        use crate::types::id::KindId;
        use crate::types::parameter::{TypeParameterData, TypeParameterOwner};
        use telos_modules::ModuleId;

        let owner = DeclarationId::new(ModuleId::universe_root(), "MaterializeOwner".into());
        let mut store = crate::types::store::TypeStore::new();
        let int = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "IntLike".into()));
        let key = store.nominal_type(DeclarationId::new(ModuleId::universe_root(), "KeyLike".into()));
        let t = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(owner.clone()), 0, "T", KindId::TYPE));
        let r = store.intern_type_parameter(TypeParameterData::new(TypeParameterOwner::Declaration(owner), 1, "R", KindId::RECORD_ROW));
        Fixture { store, t, r, int, key }
    }

    fn tuple_data(store: &crate::types::store::TypeStore, ty: TypeId) -> crate::types::store::TupleType {
        match store.get(ty) {
            crate::types::store::TypeData::Tuple(tuple) => tuple.clone(),
            other => panic!("expected an open Tuple, got {other:?}"),
        }
    }

    /// INC-004: both materializers must keep tuple remainders open and
    /// specialize typed remainder payloads instead of closing the tuple.
    #[test]
    fn materialization_preserves_and_specializes_open_tuple_remainders() {
        use super::TypeView;
        use crate::types::instantiation::RowMaterializationMode;
        use crate::types::store::AnonymousTupleRemainder;

        let Fixture { mut store, t, int, .. } = fixture();
        let t_ty = store.parameter_form(t);
        let open = store.open_tuple(Box::new([]), AnonymousTupleRemainder::Typed(t_ty), AnonymousTupleRemainder::Unconstrained);
        let mut environment = TypeEnvironment::new();
        environment.bind_param(t, int).unwrap();
        let expected = store.open_tuple(Box::new([]), AnonymousTupleRemainder::Typed(int), AnonymousTupleRemainder::Unconstrained);

        let view = TypeView::new(open, environment);
        let lazy = view.materialize(&mut store);
        let checked = view.materialize_checked(&mut store, RowMaterializationMode::PreserveUnboundStableTail).unwrap();
        assert_ne!(lazy, store.unit());
        assert_eq!(lazy, expected);
        assert_eq!(checked, expected);
        let tuple = tuple_data(&store, lazy);
        assert_eq!(tuple.positional_remainder, AnonymousTupleRemainder::Typed(int));
        assert_eq!(tuple.labeled_remainder, AnonymousTupleRemainder::Unconstrained);

        let closed = store.tuple(Box::new([]));
        assert_eq!(TypeView::new(closed, TypeEnvironment::new()).materialize(&mut store), store.unit());
    }

    /// INC-005: a captured row tail expands through the environment's row
    /// binding, and typed anonymous tail payloads are specialized by both
    /// materializers.
    #[test]
    fn materialization_expands_bound_row_tails_and_specializes_anonymous_payloads() {
        use super::TypeView;
        use crate::field_key::FieldKey;
        use crate::types::instantiation::RowMaterializationMode;
        use crate::types::row::{AnonymousRecordRemainder, RecordRowField, RecordRowTail};

        let Fixture { mut store, t, r, int, key } = fixture();
        let t_ty = store.parameter_form(t);

        let typed_tail = store
            .record_row_type_checked(
                vec![RecordRowField::required(FieldKey::symbol("a"), t_ty)],
                RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                    key_type: key,
                    value_type: t_ty,
                }),
            )
            .unwrap();
        let expected_typed = store
            .record_row_type_checked(
                vec![RecordRowField::required(FieldKey::symbol("a"), int)],
                RecordRowTail::Anonymous(AnonymousRecordRemainder::Typed {
                    key_type: key,
                    value_type: int,
                }),
            )
            .unwrap();
        let mut environment = TypeEnvironment::new();
        environment.bind_param(t, int).unwrap();
        let view = TypeView::new(typed_tail, environment.clone());
        assert_eq!(view.materialize(&mut store), expected_typed);
        assert_eq!(
            view.materialize_checked(&mut store, RowMaterializationMode::RequireSolvedTail).unwrap(),
            expected_typed
        );

        let bound_row = store
            .record_row_checked(vec![RecordRowField::required(FieldKey::symbol("b"), t_ty)], RecordRowTail::Closed)
            .unwrap();
        let captured = store
            .record_row_type_checked(vec![RecordRowField::required(FieldKey::symbol("a"), int)], RecordRowTail::Parameter(r))
            .unwrap();
        let expected_captured = store
            .record_row_type_checked(
                vec![
                    RecordRowField::required(FieldKey::symbol("a"), int),
                    RecordRowField::required(FieldKey::symbol("b"), int),
                ],
                RecordRowTail::Closed,
            )
            .unwrap();
        environment.bind_row(r, bound_row).unwrap();
        let view = TypeView::new(captured, environment);
        assert_eq!(view.materialize(&mut store), expected_captured);
        assert_eq!(
            view.materialize_checked(&mut store, RowMaterializationMode::RequireSolvedTail).unwrap(),
            expected_captured
        );

        // A captured tail without a binding stays captured.
        assert_eq!(TypeView::new(captured, TypeEnvironment::new()).materialize(&mut store), captured);
    }
}
